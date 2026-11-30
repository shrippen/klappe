//! The window's side of the assistant's tools (MCP, D-65): a thread takes the calls from the
//! socket, and each is answered on the Qt thread, where the session lives.
//!
//! ```text
//!  socket ─► thread per connection ─► qt.queue(answer on the session) ─► channel ─► socket
//! ```

use super::qobject;
use core::pin::Pin;
use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc;

impl qobject::Controller {
    pub(super) fn serve_assistant(self: Pin<&mut Self>) {
        let Some(path) = klappe_mcp::socket_path() else {
            return;
        };
        // Another window serves, or the folder is not writable: this one stays without.
        let Ok(listener) = klappe_mcp::listen(&path) else {
            return;
        };

        let qt = self.qt_thread();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let qt = qt.clone();
                std::thread::spawn(move || serve(stream, qt));
            }
        });
    }
}

/// Answers the calls of one connection, a line each, until it closes or the window is gone.
fn serve(stream: UnixStream, qt: CxxQtThread<qobject::Controller>) {
    let mut out = &stream;

    for call in BufReader::new(&stream).lines().map_while(Result::ok) {
        let (send, take) = mpsc::channel();
        let asked = qt.queue(move |this| {
            let answer = klappe_mcp::answer(this.rust().session.as_ref(), &call);
            let _ = send.send(answer);
        });
        let Ok(answer) = asked.map_err(drop).and_then(|()| take.recv().map_err(drop)) else {
            return;
        };
        if writeln!(out, "{answer}").is_err() {
            return;
        }
    }
}
