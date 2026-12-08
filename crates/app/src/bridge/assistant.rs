//! The window's side of the assistant's tools (MCP, D-65): a thread takes the calls from the
//! socket, and each is answered on the Qt thread, where the session lives.
//!
//! ```text
//!  socket ─► thread per connection ─► qt.queue(answer on the session) ─► channel ─► socket
//! ```
//!
//! A second window waits until the first one's socket is gone, then serves itself.

use super::units::{chars_before, units_at};
use super::view::shown_view;
use super::{q, qobject};
use core::pin::Pin;
use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use klappe_services::Session;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

/// How often a window waits for the socket while another window holds it.
const RETRY: Duration = Duration::from_secs(2);

impl qobject::Controller {
    pub(super) fn serve_assistant(self: Pin<&mut Self>) {
        let Some(path) = klappe_mcp::socket_path() else {
            return;
        };

        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let Some(listener) = wait_for_socket(&path, &qt) else {
                return;
            };
            for stream in listener.incoming().flatten() {
                if !alive(&qt) {
                    break;
                }
                let qt = qt.clone();
                std::thread::spawn(move || serve(stream, qt));
            }
            // The window is gone: the socket goes too, so another window can take it.
            let _ = std::fs::remove_file(&path);
        });
    }
}

impl qobject::Controller {
    /// Answers one call on the session. What an edit changed, or a scene or plan it showed, is
    /// pushed to the window the way an edit from the window is. A change of the screenplay is
    /// made by the editor (`assistantEditsScript`), so its undo takes it back; the answer then
    /// says whether the session's text is the changed one.
    fn answer_call(mut self: Pin<&mut Self>, call: &str) -> String {
        // Typing the editor has not sent yet: the tools see the text as it stands.
        self.as_mut().assistant_calls();

        let edits = |this: &Self| this.rust().session.as_ref().map(Session::edits);
        // A tool that only looks (the camera's picture) shows its scene and plan too.
        let view = |this: &Self| this.rust().session.as_ref().map(shown_view);
        let before = (edits(&self), view(&self));
        let answer = klappe_mcp::answer(self.as_mut().session(), call);

        let edited = edits(&self) != before.0;
        if edited {
            self.as_mut().changed();
        }
        if edited || view(&self) != before.1 {
            self.as_mut().refresh();
        }
        if let Some(edit) = answer.script() {
            let text = self
                .rust()
                .session
                .as_ref()
                .map_or("", Session::script_text);
            let at = |byte: usize| {
                i32::try_from(units_at(text, chars_before(text, byte))).unwrap_or(i32::MAX)
            };
            let (from, to) = (at(edit.from), at(edit.to));
            let put = q(&edit.put);
            self.as_mut().assistant_edits_script(from, to, &put);
        }

        let script = self.rust().session.as_ref().map(Session::script_text);
        answer.reply(script)
    }
}

/// Listens at `path`. While another window serves there, tries again until that one is gone
/// or this one is; `None` when this window is gone or the folder refuses.
fn wait_for_socket(path: &Path, qt: &CxxQtThread<qobject::Controller>) -> Option<UnixListener> {
    loop {
        match klappe_mcp::listen(path) {
            Ok(listener) => return Some(listener),
            Err(e) if e.kind() == ErrorKind::AddrInUse && alive(qt) => std::thread::sleep(RETRY),
            Err(_) => return None,
        }
    }
}

/// Whether the window still takes calls.
fn alive(qt: &CxxQtThread<qobject::Controller>) -> bool {
    qt.queue(|_| {}).is_ok()
}

/// Answers the calls of one connection, a line each, until it closes or the window is gone.
fn serve(stream: UnixStream, qt: CxxQtThread<qobject::Controller>) {
    let mut out = &stream;

    for call in BufReader::new(&stream).lines().map_while(Result::ok) {
        let (send, take) = mpsc::channel();
        let asked = qt.queue(move |this| {
            let _ = send.send(this.answer_call(&call));
        });
        let Ok(answer) = asked.map_err(drop).and_then(|()| take.recv().map_err(drop)) else {
            return;
        };
        if writeln!(out, "{answer}").is_err() {
            return;
        }
    }
}
