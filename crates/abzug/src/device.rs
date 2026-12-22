//! This machine's device id: 8 lowercase hex digits, made once, kept in the config folder.
//! An unusable file is replaced and kept beside as `geraet.unbrauchbar`; one that cannot be
//! read is an error, the id in it may be good. Klappe does the same (`store/`).

use crate::error::{io_at, AbzugError};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::{env, fs};

const ID_LEN: usize = 8;
const APP_DIR: &str = "klappe";
const FILE_NAME: &str = "geraet";
const KEPT_NAME: &str = "geraet.unbrauchbar";

/// The config folder: `$XDG_CONFIG_HOME`, else the system's (`%APPDATA%` on Windows,
/// `~/Library/Application Support` on macOS, `~/.config` elsewhere).
fn config_dir() -> Result<PathBuf, AbzugError> {
    let var = |name: &str| env::var_os(name).filter(|v| !v.is_empty());
    if let Some(dir) = var("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(dir));
    }
    if cfg!(windows) {
        return var("APPDATA")
            .map(PathBuf::from)
            .ok_or(AbzugError::NoConfigDir);
    }
    let home = PathBuf::from(var("HOME").ok_or(AbzugError::NoConfigDir)?);
    if cfg!(target_os = "macos") {
        return Ok(home.join("Library/Application Support"));
    }
    Ok(home.join(".config"))
}

/// A random id; the std hasher's keys come from the operating system.
fn random_id() -> String {
    let bits = RandomState::new().build_hasher().finish();
    format!("{:08x}", bits & u64::from(u32::MAX))
}

fn valid(id: &str) -> bool {
    id.len() == ID_LEN
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The id kept in `<config>/klappe/geraet`; created when missing. Says on stderr when an
/// unusable file was replaced.
pub(crate) fn device_id() -> Result<String, AbzugError> {
    let (id, kept) = device_id_in(&config_dir()?)?;
    if let Some(kept) = kept {
        eprintln!(
            "klappe-abzug: the device id was unusable; made a new one, the old file is kept as {}",
            kept.display()
        );
    }

    Ok(id)
}

/// The id and, when an unusable file was replaced, where its copy is.
fn device_id_in(config: &Path) -> Result<(String, Option<PathBuf>), AbzugError> {
    let dir = config.join(APP_DIR);
    let file = dir.join(FILE_NAME);
    let found = match fs::read(&file) {
        Ok(bytes) => Some(bytes),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => return Err(io_at(&file)(err)),
    };
    let text = found.as_deref().and_then(|b| std::str::from_utf8(b).ok());
    if let Some(id) = text.map(str::trim).filter(|id| valid(id)) {
        return Ok((id.to_string(), None));
    }

    let id = random_id();
    fs::create_dir_all(&dir).map_err(io_at(&dir))?;
    let mut kept = None;
    if let Some(bytes) = found {
        let copy = dir.join(KEPT_NAME);
        fs::write(&copy, bytes).map_err(io_at(&copy))?;
        kept = Some(copy);
    }
    fs::write(&file, format!("{id}\n")).map_err(io_at(&file))?;

    Ok((id, kept))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_is_made_once() {
        // Under ~/.cache/claude, not /tmp (tmpfs), where there is a home (not on Windows CI).
        let base = env::var_os("HOME")
            .map_or_else(env::temp_dir, |h| PathBuf::from(h).join(".cache/claude"))
            .join("klappe-abzug-tests")
            .join(format!("dev-{}", random_id()));
        let (first, kept) = device_id_in(&base).unwrap();
        assert!(valid(&first) && kept.is_none());
        assert_eq!(device_id_in(&base).unwrap(), (first, None));
        let _ = fs::remove_dir_all(&base);
    }
}
