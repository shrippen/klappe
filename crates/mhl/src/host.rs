//! This machine's name.

use std::{env, fs};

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
