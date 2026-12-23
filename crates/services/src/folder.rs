//! What the start page does to a project's folder without opening it: rename, move, archive,
//! trash. The open project does the same through `Session` (`session/folder.rs`).
//!
//! ```text
//! archive: store::folder_size ──► export::zip_fits (refuses a folder too big)
//!          store::read_files ──► export::zip_files ──► store::write_atomic (<folder>.zip)
//!                                                  └──► store::move_to_trash (the folder)
//! ```

use std::path::{Path, PathBuf};

use crate::export_format::file_stem;
use crate::session::check_title;
use crate::ServiceError;

const ARCHIVE_EXT: &str = "zip";
const PROJECT_EXT: &str = "klappe";

/// What `rename_project` did.
#[derive(Debug)]
pub struct Renamed {
    /// The project's folder now, `dir` when its name stays.
    pub dir: PathBuf,
    /// Why the title could not be saved in `dir`, after the folder had been renamed.
    pub unsaved: Option<ServiceError>,
}

/// Gives the project in `dir` the title `title` and its folder the name `<title>.klappe`
/// beside it (`<title> (2).klappe` if that is taken; the title cleaned like a file name,
/// `file_stem`). A project that does not load, or a folder that cannot be renamed, is an error
/// and nothing has changed. Once the folder is renamed, `Renamed::dir` is the new one in every
/// case, also when the title cannot be saved in it (`unsaved`).
pub fn rename_project(dir: &Path, title: &str) -> Result<Renamed, ServiceError> {
    let title = check_title(title)?;

    let mut loaded = crate::load::load_project(dir)?;
    let renamed = name_folder(dir, title)?;
    loaded.project.title = title.to_owned();
    let unsaved = klappe_store::save(&renamed, &loaded.project, None)
        .err()
        .map(ServiceError::from);

    Ok(Renamed {
        dir: renamed,
        unsaved,
    })
}

/// Moves the folder `dir` below `parent` under its own name (`<name> (2).klappe` if that is
/// taken there). Returns the new folder, which is `dir` when `parent` is where it is.
pub fn move_project(dir: &Path, parent: &Path) -> Result<PathBuf, ServiceError> {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let same = parent.join(name.as_ref());
    if is_same(&same, dir) {
        return Ok(dir.to_owned());
    }

    let target = match same.exists() {
        true => {
            let stem = name
                .strip_suffix(&format!(".{PROJECT_EXT}"))
                .unwrap_or(&name);
            klappe_store::free_sibling(&parent.join(stem), PROJECT_EXT)?
        }
        false => same,
    };
    move_tracked(dir, &target)?;

    Ok(target)
}

/// Moves the folder `dir` to `target` with this machine's sync files of it (D-73: they are
/// named by the folder's path). The folder has moved once this returns `Ok`; a sync file that
/// cannot follow leaves the project unlinked, as the window then shows, and is no error of the
/// move.
fn move_tracked(dir: &Path, target: &Path) -> Result<(), ServiceError> {
    let key = klappe_store::sync_key(dir).ok();
    klappe_store::move_folder(dir, target)?;

    if let Some(key) = key {
        let _ = klappe_store::move_sync_files(&key, target);
    }
    Ok(())
}

/// Whether both paths lead to one folder, by links too; the paths as written when one cannot
/// be resolved.
fn is_same(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Whether the folder `dir` is called `<stem>.klappe` or `<stem> (N).klappe` already: a name
/// this rule gave is kept, not moved on to the next number.
fn has_name(dir: &Path, stem: &str) -> bool {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let Some(rest) = name.strip_prefix(stem) else {
        return false;
    };
    let Some(rest) = rest.strip_suffix(&format!(".{PROJECT_EXT}")) else {
        return false;
    };
    let number = rest.strip_prefix(" (").and_then(|r| r.strip_suffix(')'));

    rest.is_empty()
        || number.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Whether the folder `dir` is named as `rename_project` would name it after `title`.
pub fn folder_named(dir: &Path, title: &str) -> bool {
    has_name(dir, &file_stem(title.trim()))
}

/// Renames the folder `dir` after `title` (checked); `dir` itself when it has that name.
pub(crate) fn name_folder(dir: &Path, title: &str) -> Result<PathBuf, ServiceError> {
    let stem = file_stem(title);
    if has_name(dir, &stem) {
        return Ok(dir.to_owned());
    }

    let target = name_target(dir, &stem, is_own_entry)?;
    move_tracked(dir, &target)?;

    Ok(target)
}

/// The path beside `dir` it gets for `stem`: a free one, but `dir`'s own name where that only
/// differs in case (macOS, Windows: `film.klappe` becomes `Film.klappe`, `film (2).klappe`
/// becomes `Film (2).klappe`).
fn name_target(
    dir: &Path,
    stem: &str,
    is_own: fn(&Path, &Path) -> bool,
) -> Result<PathBuf, ServiceError> {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if let Some(rest) = name.to_lowercase().strip_prefix(&stem.to_lowercase()) {
        let wanted = dir.with_file_name(format!("{stem}{rest}"));
        if has_name(&wanted, stem) && is_own(&wanted, dir) {
            return Ok(wanted);
        }
    }

    Ok(klappe_store::free_sibling(
        &dir.with_file_name(stem),
        PROJECT_EXT,
    )?)
}

/// Whether `wanted` is the folder `dir` itself, not a link to it: a folder cannot take a link's
/// place.
fn is_own_entry(wanted: &Path, dir: &Path) -> bool {
    !wanted.is_symlink() && is_same(wanted, dir)
}

/// Packs the folder `dir` into `<dir>.zip` beside it (`<dir> (2).zip` if that is taken), then
/// moves the folder to the trash. The archive holds the folder's name as its one top entry.
/// Returns the archive; a folder that cannot go to the trash stays beside its archive. A folder
/// of 4 GiB or more, or of more than 65535 files, is refused (`ZipTooBig`) and left alone.
pub fn archive_project(dir: &Path) -> Result<PathBuf, ServiceError> {
    // Asked before anything is read: a huge folder must not fill the memory first.
    let (count, bytes) = klappe_store::folder_size(dir)?;
    klappe_export::zip_fits(count, bytes)?;

    let root = dir.file_name().unwrap_or_default().to_string_lossy();
    let files: Vec<(String, Vec<u8>)> = klappe_store::read_files(dir)?
        .into_iter()
        .map(|(name, bytes)| (format!("{root}/{name}"), bytes))
        .collect();
    let entries: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();

    let target = klappe_store::free_sibling(dir, ARCHIVE_EXT)?;
    klappe_store::write_atomic(&target, &klappe_export::zip_files(&entries)?)?;
    klappe_store::move_to_trash(dir)?;

    Ok(target)
}

/// Moves the folder `dir` to the system trash.
pub fn trash_project(dir: &Path) -> Result<(), ServiceError> {
    klappe_store::move_to_trash(dir)?;

    Ok(())
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// An empty folder of the test `name` with `film.klappe` in it; both paths.
    fn film_folder(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("klappe-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("film.klappe");
        std::fs::create_dir_all(&dir).unwrap();

        (root, dir)
    }

    /// Where the file system ignores case (macOS, Windows), `Film.klappe` is `film.klappe`
    /// itself: the folder gets that name, not `Film (2).klappe`. Here a file with that name
    /// stands in, taken for the folder.
    #[test]
    fn a_name_in_other_case_is_the_folder_itself() {
        let (root, dir) = film_folder("case");
        std::fs::write(root.join("Film.klappe"), "").unwrap();

        let target = name_target(&dir, "Film", |_, _| true).unwrap();

        assert_eq!(target, root.join("Film.klappe"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The same with a number: `film (2).klappe` titled "Film" keeps its 2, not `Film (3)`.
    #[test]
    fn a_numbered_name_in_other_case_is_the_folder_itself() {
        let (root, dir) = film_folder("case-number");
        let numbered = root.join("film (2).klappe");
        std::fs::create_dir(&numbered).unwrap();
        for taken in ["Film.klappe", "Film (2).klappe"] {
            std::fs::write(root.join(taken), "").unwrap();
        }
        let _ = std::fs::remove_dir(&dir);

        let target = name_target(&numbered, "Film", |_, _| true).unwrap();

        assert_eq!(target, root.join("Film (2).klappe"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A link to the folder is another entry: the folder moves beside it.
    #[test]
    fn a_link_in_other_case_is_not_the_folder() {
        let (root, dir) = film_folder("case-link");
        std::os::unix::fs::symlink(&dir, root.join("Film.klappe")).unwrap();

        let target = name_folder(&dir, "Film").unwrap();

        assert_eq!(target, root.join("Film (2).klappe"));
        assert!(target.is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }
}
