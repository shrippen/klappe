//! A project folder as a whole, for archiving and throwing away: its files as bytes, a free
//! name beside it, and the system trash.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::StoreError;
use crate::files::{self, io_err};

/// Names tried beside a folder before `free_sibling` gives up: `a.zip`, `a (2).zip` ...
const MAX_COPIES: u32 = 1000;

/// Extension of a folder set aside.
const ASIDE_EXT: &str = "alt";

/// Outside files a save replaced or removed, a folder per save; the user's to delete.
const REPLACED_DIR: &str = ".verdraengt";

/// Every file below `dir` (the hidden backup too) as path inside the folder with `/` and
/// bytes, sorted by path.
pub fn read_files(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
    let mut found = Vec::new();
    collect(dir, "", &mut found)?;
    found.sort_by(|a, b| a.0.cmp(&b.0));

    Ok(found)
}

fn collect(dir: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), StoreError> {
    for entry in fs::read_dir(dir).map_err(|e| io_err(dir, e))? {
        let entry = entry.map_err(|e| io_err(dir, e))?;
        let path = entry.path();
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if path.is_dir() {
            collect(&path, &format!("{name}/"), out)?;
            continue;
        }

        out.push((name, fs::read(&path).map_err(|e| io_err(&path, e))?));
    }

    Ok(())
}

/// How many files lie below `dir` and their bytes in all, without reading them.
pub fn folder_size(dir: &Path) -> Result<(usize, u64), StoreError> {
    let mut count = 0;
    let mut bytes = 0;
    for entry in fs::read_dir(dir).map_err(|e| io_err(dir, e))? {
        let entry = entry.map_err(|e| io_err(dir, e))?;
        let path = entry.path();
        if path.is_dir() {
            let (inner_count, inner_bytes) = folder_size(&path)?;
            count += inner_count;
            bytes += inner_bytes;
            continue;
        }

        count += 1;
        bytes += entry.metadata().map_err(|e| io_err(&path, e))?.len();
    }

    Ok((count, bytes))
}

/// `<dir>.<ext>` beside `dir`, or `<dir> (2).<ext>`, `(3)` ... when that is taken.
pub fn free_sibling(dir: &Path, ext: &str) -> Result<PathBuf, StoreError> {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let first = dir.with_file_name(format!("{name}.{ext}"));
    if !first.exists() {
        return Ok(first);
    }

    for n in 2..=MAX_COPIES {
        let next = dir.with_file_name(format!("{name} ({n}).{ext}"));
        if !next.exists() {
            return Ok(next);
        }
    }

    Err(io_err(
        &first,
        std::io::Error::new(std::io::ErrorKind::AlreadyExists, "no free name"),
    ))
}

/// The first `N` from 1 for which `<dir>/<stem>-<N><ext>` is not there, with that path.
pub fn free_numbered(dir: &Path, stem: &str, ext: &str) -> Result<(u32, PathBuf), StoreError> {
    for n in 1..=MAX_COPIES {
        let path = dir.join(format!("{stem}-{n}{ext}"));
        if !path.exists() {
            return Ok((n, path));
        }
    }

    Err(io_err(
        dir,
        std::io::Error::new(std::io::ErrorKind::AlreadyExists, "no free name"),
    ))
}

/// Renames the folder `dir` to a free name beside it (`<dir>.alt`, `<dir> (2).alt` ...) and
/// returns that name; for a copy that must not be overwritten or deleted.
pub fn set_aside(dir: &Path) -> Result<PathBuf, StoreError> {
    let aside = free_sibling(dir, ASIDE_EXT)?;
    files::rename(dir, &aside)?;

    Ok(aside)
}

/// Writes `files` (path inside the project with `/`, bytes) as they are into a new folder
/// `<dir>/.verdraengt/<at>/`, `<at>-2`, `<at>-3` ... when taken: no copy is ever written over.
/// Without files no folder is made.
pub fn keep_replaced(dir: &Path, at: &str, files: &[(&str, &[u8])]) -> Result<(), StoreError> {
    if files.is_empty() {
        return Ok(());
    }
    files::require_dir(dir)?;
    let root = dir.join(REPLACED_DIR);
    fs::create_dir_all(&root).map_err(|e| io_err(&root, e))?;
    let folder = new_folder(&root, at)?;

    for (name, bytes) in files {
        let path = folder.join(name);
        files::write_atomic(&path, bytes)?;
        // The originals go next: the copies must outlast a power cut.
        files::sync_dir(path.parent().unwrap_or(&folder));
    }
    for made in [folder.as_path(), root.as_path(), dir] {
        files::sync_dir(made);
    }

    Ok(())
}

/// Makes the folder `<root>/<name>`, or `<name>-2` ...; one that is there is never taken.
fn new_folder(root: &Path, name: &str) -> Result<PathBuf, StoreError> {
    for n in 1..=MAX_COPIES {
        let folder = match n {
            1 => root.join(name),
            _ => root.join(format!("{name}-{n}")),
        };
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io_err(&folder, e)),
        }
    }

    Err(io_err(root, std::io::ErrorKind::AlreadyExists.into()))
}

/// Moves the folder `from` to `to`, a path that is not taken. Across file systems a rename
/// cannot do it: the folder is copied, then `from` goes to the trash. A copy or a trash that
/// fails removes the copy again, so nothing is lost or doubled. A symbolic link is copied as
/// a link (refused where the system has none to make).
pub fn move_folder(from: &Path, to: &Path) -> Result<(), StoreError> {
    let Err(e) = fs::rename(from, to) else {
        return Ok(());
    };
    if e.kind() != std::io::ErrorKind::CrossesDevices {
        return Err(io_err(to, e));
    }

    // Only what this call made is cleaned up: a `to` that was there is not ours.
    fs::create_dir(to).map_err(|e| io_err(to, e))?;
    if let Err(e) = copy_tree(from, to) {
        let _ = fs::remove_dir_all(to);

        return Err(e);
    }
    if let Err(e) = move_to_trash(from) {
        // The copy goes only while the original folder is still there. Only its being there is
        // checked, not what a trash that failed halfway may have taken from it.
        if from.is_dir() {
            let _ = fs::remove_dir_all(to);
        }

        return Err(e);
    }

    Ok(())
}

/// Copies what is in `from` into the folder `to`, which exists.
fn copy_tree(from: &Path, to: &Path) -> Result<(), StoreError> {
    for entry in fs::read_dir(from).map_err(|e| io_err(from, e))? {
        let entry = entry.map_err(|e| io_err(from, e))?;
        let path = entry.path();
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|e| io_err(&path, e))?;
        if kind.is_symlink() {
            copy_link(&path, &target)?;
            continue;
        }
        if kind.is_dir() {
            fs::create_dir(&target).map_err(|e| io_err(&target, e))?;
            copy_tree(&path, &target)?;
            continue;
        }

        fs::copy(&path, &target).map_err(|e| io_err(&path, e))?;
    }

    Ok(())
}

#[cfg(unix)]
fn copy_link(from: &Path, to: &Path) -> Result<(), StoreError> {
    let target = fs::read_link(from).map_err(|e| io_err(from, e))?;

    std::os::unix::fs::symlink(target, to).map_err(|e| io_err(to, e))
}

#[cfg(not(unix))]
fn copy_link(from: &Path, _to: &Path) -> Result<(), StoreError> {
    Err(io_err(
        from,
        std::io::Error::new(std::io::ErrorKind::Unsupported, "symbolic link"),
    ))
}

/// Moves `dir` to the system trash (freedesktop, Windows recycle bin, macOS trash).
#[cfg(not(target_os = "android"))]
pub fn move_to_trash(dir: &Path) -> Result<(), StoreError> {
    trash::delete(dir).map_err(|e| StoreError::Trash {
        path: dir.to_owned(),
        message: e.to_string(),
    })
}

/// Android has no system trash (Klappe Companion reads projects there, E-19): refused.
#[cfg(target_os = "android")]
pub fn move_to_trash(dir: &Path) -> Result<(), StoreError> {
    const NO_TRASH: &str = "no system trash on Android";

    Err(StoreError::Trash {
        path: dir.to_owned(),
        message: NO_TRASH.to_owned(),
    })
}
