//! Writes frames as an MP4 (H.264) through an installed `ffmpeg` (LH-84): the frames go to
//! its standard input as raw RGB, so no file but the video is written.
//!
//! ```text
//! Frame ─► ffmpeg stdin (rawvideo rgb24) ─► scale, pad, yuv420p ─► libx264 ─► <path>.part ─► <path>
//! ```

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};

use crate::error::ExportError;

/// The program that writes the video; found on `PATH`.
pub const FFMPEG: &str = "ffmpeg";
const PART_EXTENSION: &str = "part";
const RGB_CHANNELS: usize = 3;

/// The video: its size (both even, as yuv420p needs) and its frame rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoSpec {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

/// Whether `program` starts; a missing one is the common case, so asking costs one `-version`.
pub fn video_program_found(program: &str) -> bool {
    Command::new(program)
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// A running `ffmpeg`. The video goes to `<path>.part` and is renamed when it is whole, so a
/// failed export leaves no half video under the name the user chose.
#[derive(Debug)]
pub struct VideoWriter {
    child: Child,
    stdin: Option<ChildStdin>,
    part: PathBuf,
    path: PathBuf,
    frame_bytes: usize,
}

impl VideoWriter {
    /// Starts `program` for frames of `input` pixels, scaled to fit `spec` and centred on
    /// `pad` (RGB, the paper). `NoVideoProgram` if it is not installed.
    pub fn start(
        program: &str,
        path: &Path,
        spec: VideoSpec,
        input: (u32, u32),
        pad: [u8; RGB_CHANNELS],
    ) -> Result<Self, ExportError> {
        let part = path.with_extension(format!(
            "{}.{PART_EXTENSION}",
            path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
        ));
        let filter = format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease,\
             pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=0x{:02x}{:02x}{:02x},format=yuv420p",
            pad[0],
            pad[1],
            pad[2],
            w = spec.width,
            h = spec.height
        );
        let mut command = Command::new(program);
        command
            .args([
                "-y",
                "-loglevel",
                "error",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgb24",
            ])
            .args(["-s", &format!("{}x{}", input.0, input.1)])
            .args(["-framerate", &spec.fps.to_string(), "-i", "-"])
            .args(["-vf", &filter, "-c:v", "libx264", "-pix_fmt", "yuv420p"])
            .args(["-f", "mp4"])
            .arg(file_url(&part))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        let mut child = command.spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => ExportError::NoVideoProgram(program.to_owned()),
            _ => ExportError::Video(e.to_string()),
        })?;
        let stdin = child.stdin.take();

        Ok(Self {
            child,
            stdin,
            part,
            path: path.to_owned(),
            frame_bytes: input.0 as usize * input.1 as usize * RGB_CHANNELS,
        })
    }

    /// Hands on the next frame, `3 * width * height` bytes as given to `start`.
    pub fn push(&mut self, rgb: &[u8]) -> Result<(), ExportError> {
        if rgb.len() != self.frame_bytes {
            self.abort();
            return Err(ExportError::Video("frame of another size".to_owned()));
        }

        let written = self.stdin.as_mut().map(|s| s.write_all(rgb));
        if let Some(Err(_)) = written {
            // ffmpeg stopped reading: its own message says why.
            return Err(self.fail());
        }

        Ok(())
    }

    /// Ends the input and waits until the video is written; then it has its name.
    pub fn finish(mut self) -> Result<(), ExportError> {
        drop(self.stdin.take());
        let status = self
            .child
            .wait()
            .map_err(|e| ExportError::Video(e.to_string()))?;
        if !status.success() {
            return Err(self.fail());
        }

        std::fs::rename(&self.part, &self.path).map_err(|e| ExportError::Video(e.to_string()))
    }

    /// Gives up: stops the program and removes the part file; returns what it said, or how it
    /// ended when it said nothing (`signal: 9 (SIGKILL)`).
    fn abort(&mut self) -> String {
        drop(self.stdin.take());
        let _ = self.child.kill();
        let mut said = String::new();
        if let Some(mut err) = self.child.stderr.take() {
            let _ = err.read_to_string(&mut said);
        }
        let status = self.child.wait();
        let _ = std::fs::remove_file(&self.part);

        let said = said.trim();
        match status {
            Ok(status) if said.is_empty() => status.to_string(),
            _ => said.to_owned(),
        }
    }

    fn fail(&mut self) -> ExportError {
        ExportError::Video(self.abort())
    }
}

/// `path` as ffmpeg reads it: `file:` makes a name with a `:` or a leading `-` a file, not a
/// protocol or an option.
fn file_url(path: &Path) -> std::ffi::OsString {
    let mut url = std::ffi::OsString::from("file:");
    url.push(path);

    url
}

impl Drop for VideoWriter {
    /// A writer dropped before `finish` (an error on the way, or a cancel) leaves no part file:
    /// the program is stopped even before it made one, else it would write it on.
    fn drop(&mut self) {
        if self.stdin.is_some() || self.part.exists() {
            self.abort();
        }
    }
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Mutex;

    /// Held while a test writes a script and starts it. A child forked meanwhile by another
    /// test inherits the script's open write handle until its own exec, and starting the
    /// script then fails with ETXTBSY ("Text file busy").
    static SCRIPT_START: Mutex<()> = Mutex::new(());

    /// A folder of the test's own: the process id keeps two test runs at once (two worktrees,
    /// CI beside a local run) out of each other's files.
    fn test_dir(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("klappe-video-{name}-{}", std::process::id()))
    }

    /// Writes `script` as an executable `name` in `dir` and starts a writer on it.
    fn start_script(
        dir: &Path,
        name: &str,
        script: &str,
        path: &Path,
        spec: VideoSpec,
    ) -> VideoWriter {
        let _guard = SCRIPT_START
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let program = dir.join(name);
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        VideoWriter::start(program.to_str().unwrap(), path, spec, (2, 2), [0; 3]).unwrap()
    }

    /// A program that dies by a signal says nothing; the message still names how it ended.
    #[test]
    fn a_signalled_program_is_named() {
        let dir = test_dir("signal");
        std::fs::create_dir_all(&dir).unwrap();
        let spec = VideoSpec {
            width: 2,
            height: 2,
            fps: 1,
        };

        let mut writer = start_script(
            &dir,
            "dies",
            "#!/bin/sh\nkill -KILL $$\n",
            &dir.join("out.mp4"),
            spec,
        );
        let result = writer.push(&[0; 12]).and_then(|()| writer.finish());

        let message = result.unwrap_err().to_string();
        assert!(message.contains("signal"), "{message}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A stopped export (the writer dropped before `finish`, as a cancel does) removes the
    /// part file the program had begun, and the video's own name stays free.
    #[test]
    fn a_stopped_writer_removes_its_part_file() {
        let dir = test_dir("stop");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Stands in for ffmpeg: copies its input to the file named last (`file:<path>`).
        let script = "#!/bin/sh\nfor last; do :; done\ncat > \"${last#file:}\"\n";
        let spec = VideoSpec {
            width: 2,
            height: 2,
            fps: 1,
        };
        let path = dir.join("out.mp4");
        let part = dir.join("out.mp4.part");

        let mut writer = start_script(&dir, "copies", script, &path, spec);
        writer.push(&[7; 12]).unwrap();
        let began = std::time::Instant::now();
        while std::fs::metadata(&part).map_or(0, |m| m.len()) == 0
            && began.elapsed() < std::time::Duration::from_secs(5)
        {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(part.exists(), "the program began the part file");
        drop(writer);

        assert!(!part.exists());
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A writer stopped before the program made its part file stops the program too: else it
    /// would make the file after the stop and leave it behind.
    #[test]
    fn a_writer_stopped_early_leaves_no_late_part_file() {
        let dir = test_dir("early");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Stands in for a slow ffmpeg: makes the file named last only after a while.
        let script = "#!/bin/sh\nfor last; do :; done\nsleep 0.3\ncat > \"${last#file:}\"\n";
        let spec = VideoSpec {
            width: 2,
            height: 2,
            fps: 1,
        };
        let path = dir.join("out.mp4");
        let part = dir.join("out.mp4.part");

        let mut writer = start_script(&dir, "slow", script, &path, spec);
        writer.push(&[7; 12]).unwrap();
        drop(writer);
        std::thread::sleep(std::time::Duration::from_millis(600));

        assert!(!part.exists());
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
