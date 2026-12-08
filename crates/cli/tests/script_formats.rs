//! `klappe-cli script-fdx`, `script-fadein` and `script-osf` (DB-72, K-07, K-09).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use klappe_services::{Language, OnOutside, Session};

/// A screenplay with a note before any paragraph, which none of the three formats keeps.
const BOOK: &str = "[[Vorweg]]\n\nINT. SAAL – TAG\n\nALPHA\nHallo.\n\n";

/// A command, the file it writes and what the file must hold, the note on what it lacks.
const FORMATS: [(&str, &str, &str, &str); 3] = [
    (
        "script-fdx",
        "fdx",
        "<FinalDraft DocumentType=\"Script\"",
        "Not in the FDX file: notes 1",
    ),
    (
        "script-fadein",
        "fadein",
        "document.xml",
        "Not in the Fade In file: notes 1",
    ),
    (
        "script-osf",
        "osf",
        "<document type=\"Open Screenplay Format document\"",
        "Not in the OSF file: notes 1",
    ),
];

fn project(name: &str, script: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(script);
    s.save(OnOutside::Ask).unwrap();

    dir
}

fn run(command: &str, dir: &Path, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args([command, "--language", "en", "--project"])
        .arg(dir)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap()
}

#[test]
fn each_format_writes_its_file() {
    for (command, extension, content, _) in FORMATS {
        let name = format!("cli-{command}");
        let dir = project(&name, BOOK);
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.{extension}"));
        let _ = std::fs::remove_file(&out);

        let output = run(command, &dir, &out);

        assert!(
            output.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let bytes = std::fs::read(&out).unwrap();
        assert!(
            String::from_utf8_lossy(&bytes).contains(content),
            "{command}"
        );
    }
}

#[test]
fn each_format_says_what_it_lacks() {
    for (command, extension, _, lost) in FORMATS {
        let name = format!("cli-{command}-lost");
        let dir = project(&name, BOOK);
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.{extension}"));

        let output = run(command, &dir, &out);

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(stderr.trim(), lost, "{command}");
    }
}

#[test]
fn a_file_that_lacks_nothing_is_silent() {
    for (command, extension, _, _) in FORMATS {
        let name = format!("cli-{command}-whole");
        let dir = project(&name, "INT. SAAL – TAG\n\nALPHA\nHallo.\n\n");
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.{extension}"));

        let output = run(command, &dir, &out);

        assert!(output.status.success(), "{command}");
        assert!(output.stderr.is_empty(), "{command}");
    }
}

#[test]
fn no_screenplay_is_refused_in_words() {
    for (command, extension, _, _) in FORMATS {
        let name = format!("cli-{command}-none");
        let dir = project(&name, "");
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.{extension}"));
        let _ = std::fs::remove_file(&out);

        let output = run(command, &dir, &out);

        assert!(!output.status.success(), "{command}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("The project has no script."),
            "{command}"
        );
        assert!(!out.exists(), "{command}");
    }
}
