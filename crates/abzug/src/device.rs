//! This machine's device id: 8 lowercase hex digits, made once, kept in the config folder.

use crate::error::{io_at, AbzugError};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::{env, fs};

const ID_LEN: usize = 8;
const APP_DIR: &str = "klappe";
const FILE_NAME: &str = "geraet";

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

/// The id kept in `<config>/klappe/geraet`; created when missing.
pub(crate) fn device_id() -> Result<String, AbzugError> {
    device_id_in(&config_dir()?)
}

fn device_id_in(config: &Path) -> Result<String, AbzugError> {
    let dir = config.join(APP_DIR);
    let file = dir.join(FILE_NAME);
    match fs::read_to_string(&file) {
        Ok(text) if valid(text.trim()) => return Ok(text.trim().to_string()),
        Ok(_) => {
            return Err(AbzugError::Report {
                path: file,
                reason: format!("not {ID_LEN} lowercase hex digits"),
            });
        }
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(io_at(&file)(err)),
        Err(_) => {}
    }
    let id = random_id();
    fs::create_dir_all(&dir).map_err(io_at(&dir))?;
    fs::write(&file, format!("{id}\n")).map_err(io_at(&file))?;
    Ok(id)
}

const FALLBACK_HOST: &str = "localhost";
const HOST_FILES: [&str; 2] = ["/proc/sys/kernel/hostname", "/etc/hostname"];

/// This machine's name for the ASC MHL: the environment's (`COMPUTERNAME` on Windows,
/// `HOSTNAME` where the shell exports it), else the system's file on Linux.
pub(crate) fn hostname() -> String {
    let named = ["COMPUTERNAME", "HOSTNAME"]
        .iter()
        .filter_map(|name| env::var(name).ok())
        .chain(
            HOST_FILES
                .iter()
                .filter_map(|file| fs::read_to_string(file).ok()),
        )
        .map(|name| name.trim().to_string())
        .find(|name| !name.is_empty());
    named.unwrap_or_else(|| FALLBACK_HOST.to_string())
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
        let first = device_id_in(&base).unwrap();
        assert!(valid(&first));
        assert_eq!(device_id_in(&base).unwrap(), first);
        let _ = fs::remove_dir_all(&base);
    }
}
