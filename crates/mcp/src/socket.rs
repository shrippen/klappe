//! Where the window listens: a socket in the user's runtime folder, which only the user can
//! open (the folder is 0700, the socket 0600). Neither the network nor a browser reaches it.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

const RUNTIME_DIR_VAR: &str = "XDG_RUNTIME_DIR";
const SOCKET_NAME: &str = "klappe-mcp.sock";
const LOCK_EXTENSION: &str = "lock";
/// Read and write for the user, nothing for anyone else.
const USER_ONLY: u32 = 0o600;

/// `$XDG_RUNTIME_DIR/klappe-mcp.sock`; `None` without that folder, and then there is no socket.
pub fn socket_path() -> Option<PathBuf> {
    std::env::var_os(RUNTIME_DIR_VAR).map(|dir| PathBuf::from(dir).join(SOCKET_NAME))
}

/// Listens at `path` for the pipe. Fails with `AddrInUse` while another window serves there;
/// a socket left by a window that is gone is replaced. A lock file beside it keeps two windows
/// that start together from both taking it.
pub fn listen(path: &Path) -> io::Result<UnixListener> {
    let lock = std::fs::File::create(path.with_extension(LOCK_EXTENSION))?;
    lock.lock()?;

    if UnixStream::connect(path).is_ok() {
        return Err(io::ErrorKind::AddrInUse.into());
    }
    if path.exists() {
        std::fs::remove_file(path)?;
    }

    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(USER_ONLY))?;

    Ok(listener)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder of this run for a test's socket; removed when the guard goes.
    struct Fresh(PathBuf);

    impl Drop for Fresh {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn fresh(name: &str) -> (Fresh, PathBuf) {
        let dir = std::env::temp_dir().join(format!("klappe-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_default();
        let path = dir.join(SOCKET_NAME);

        (Fresh(dir), path)
    }

    #[test]
    fn only_the_user_may_open_the_socket() {
        let (_dir, path) = fresh("socket-mode");
        let _listener = listen(&path);

        let mode = std::fs::metadata(&path).map(|m| m.permissions().mode() & 0o777);
        assert_eq!(mode.ok(), Some(USER_ONLY));
    }

    #[test]
    fn a_second_window_does_not_take_the_socket() {
        let (_dir, path) = fresh("socket-second");
        let first = listen(&path);
        assert!(first.is_ok());

        let second = listen(&path).map(|_| ()).map_err(|e| e.kind());
        assert_eq!(second, Err(io::ErrorKind::AddrInUse));
    }

    /// Windows that start together: one serves, the others find it taken.
    #[test]
    fn of_windows_starting_together_one_serves() {
        const WINDOWS: usize = 64;
        let (_dir, path) = fresh("socket-together");
        let together = std::sync::Arc::new(std::sync::Barrier::new(WINDOWS));
        let starts: Vec<_> = (0..WINDOWS)
            .map(|_| {
                let (path, together) = (path.clone(), together.clone());
                std::thread::spawn(move || {
                    together.wait();
                    listen(&path)
                })
            })
            .collect();

        let listeners: Vec<_> = starts.into_iter().filter_map(|t| t.join().ok()).collect();
        let serving = listeners.iter().filter(|l| l.is_ok()).count();

        assert_eq!(serving, 1);
        assert!(UnixStream::connect(&path).is_ok());
    }

    #[test]
    fn a_socket_left_behind_is_replaced() {
        let (_dir, path) = fresh("socket-stale");
        drop(listen(&path));
        assert!(path.exists());

        assert!(listen(&path).is_ok());
    }
}
