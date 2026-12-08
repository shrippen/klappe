//! The screenplay's outputs on the command line: the PDF, the Final Draft file, the Fade In file and the sides.

use std::path::Path;
use std::process::ExitCode;

use klappe_services::{
    error_text, fadein_loss_text, fdx_loss_text, lint_lines, osf_loss_text, treatment_missing_text,
    HeaderLine, Language, Revisions, SceneNumbers, ScriptPaper, ScriptPrint,
};

use crate::open::open_project;
use crate::refuse;

/// The flags of `script-pdf` that switch something on.
pub(crate) struct PrintFlags {
    pub(crate) scene_numbers: bool,
    pub(crate) header: bool,
    pub(crate) revisions: bool,
    pub(crate) changed_pages: bool,
}

/// What `script-pdf` prints, from its flags.
pub(crate) fn print_of(language: Language, flags: PrintFlags) -> ScriptPrint {
    ScriptPrint {
        scene_numbers: if flags.scene_numbers {
            SceneNumbers::Shown
        } else {
            SceneNumbers::Hidden
        },
        header: if flags.header {
            HeaderLine::Title
        } else {
            HeaderLine::Off
        },
        language,
        revisions: if flags.changed_pages {
            Revisions::ChangedPages
        } else if flags.revisions {
            Revisions::On
        } else {
            Revisions::Off
        },
    }
}
/// Writes the screenplay; `paper` replaces the project's for this one PDF.
pub(crate) fn script_pdf(
    project: &Path,
    out: &Path,
    paper: Option<ScriptPaper>,
    print: &ScriptPrint,
) -> ExitCode {
    let written = write_script_pdf(project, out, paper, print);

    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

fn write_script_pdf(
    project: &Path,
    out: &Path,
    paper: Option<ScriptPaper>,
    print: &ScriptPrint,
) -> Result<(), String> {
    let mut session = open_project(project, print.language)?;
    if let Some(paper) = paper {
        // Only in memory: the CLI saves nothing.
        let mut setup = session.project().script;
        setup.paper = paper;
        session.set_script_setup(setup);
    }

    session
        .export_script_pdf(out, print)
        .map_err(|e| error_text(print.language, &e))
}

/// Writes the treatment; `paper` replaces the project's for this one PDF. The scenes left out for
/// want of a synopsis are named on stderr.
pub(crate) fn treatment_pdf(
    project: &Path,
    out: &Path,
    paper: Option<ScriptPaper>,
    language: Language,
) -> ExitCode {
    match write_treatment_pdf(project, out, paper, language) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

fn write_treatment_pdf(
    project: &Path,
    out: &Path,
    paper: Option<ScriptPaper>,
    language: Language,
) -> Result<(), String> {
    let session = open_project(project, language)?;
    let paper = paper.unwrap_or(session.project().script.paper);

    let missing = session
        .export_treatment_pdf(out, paper)
        .map_err(|e| error_text(language, &e))?;
    let note = treatment_missing_text(language, &missing);
    if !note.is_empty() {
        eprintln!("{note}");
    }

    Ok(())
}

/// Writes the sides of `figure`; the scene numbers are always printed.
pub(crate) fn sides_pdf(project: &Path, figure: &str, out: &Path, language: Language) -> ExitCode {
    let print = ScriptPrint {
        scene_numbers: SceneNumbers::Shown,
        header: HeaderLine::Off,
        language,
        revisions: Revisions::Off,
    };
    let written = open_project(project, language).and_then(|mut session| {
        session
            .export_sides_pdf(out, figure, &print)
            .map_err(|e| error_text(language, &e))
    });

    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

pub(crate) fn script_fdx(project: &Path, out: &Path, language: Language) -> ExitCode {
    match write_script_fdx(project, out, language) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

/// Writes the screenplay as FDX and notes on stderr what the file lacks.
fn write_script_fdx(project: &Path, out: &Path, language: Language) -> Result<(), String> {
    let session = open_project(project, language)?;

    let loss = session
        .export_script_fdx(out)
        .map_err(|e| error_text(language, &e))?;
    let note = fdx_loss_text(language, &loss);
    if !note.is_empty() {
        eprintln!("{note}");
    }

    Ok(())
}

pub(crate) fn script_fadein(project: &Path, out: &Path, language: Language) -> ExitCode {
    match write_script_fadein(project, out, language) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

/// Writes the screenplay as Fade In and notes on stderr what the file lacks.
fn write_script_fadein(project: &Path, out: &Path, language: Language) -> Result<(), String> {
    let session = open_project(project, language)?;

    let loss = session
        .export_script_fadein(out)
        .map_err(|e| error_text(language, &e))?;
    let note = fadein_loss_text(language, &loss);
    if !note.is_empty() {
        eprintln!("{note}");
    }

    Ok(())
}

pub(crate) fn script_osf(project: &Path, out: &Path, language: Language) -> ExitCode {
    match write_script_osf(project, out, language) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

/// Writes the screenplay as an Open Screenplay file and notes on stderr what it lacks.
fn write_script_osf(project: &Path, out: &Path, language: Language) -> Result<(), String> {
    let session = open_project(project, language)?;

    let loss = session
        .export_script_osf(out)
        .map_err(|e| error_text(language, &e))?;
    let note = osf_loss_text(language, &loss);
    if !note.is_empty() {
        eprintln!("{note}");
    }

    Ok(())
}

/// Exit code of `script-check` when it found problems; 1 stays for errors.
const FOUND: u8 = 2;

/// Prints the format problems of the screenplay, one per line; exits with `FOUND` when there
/// are any.
pub(crate) fn script_check(project: &Path, language: Language) -> ExitCode {
    let lines = match open_project(project, language) {
        Ok(session) => lint_lines(
            language,
            session.script_text(),
            &session.project().format_checks,
        ),
        Err(message) => return refuse(message),
    };

    if lines.is_empty() {
        println!("{}", language.text("lint.clean"));
        return ExitCode::SUCCESS;
    }

    for line in lines {
        println!("{line}");
    }

    ExitCode::from(FOUND)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screenplay_goes_to_a_pdf() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
        let out =
            std::env::temp_dir().join(format!("klappe-cli-script-{}.pdf", std::process::id()));
        let print = ScriptPrint {
            scene_numbers: SceneNumbers::Shown,
            header: HeaderLine::Off,
            language: Language::English,
            revisions: Revisions::Off,
        };

        let written = write_script_pdf(&project, &out, Some(ScriptPaper::Letter), &print);

        assert_eq!(written, Ok(()));
        let bytes = std::fs::read(&out).unwrap_or_default();
        let _ = std::fs::remove_file(&out);
        assert!(bytes.starts_with(b"%PDF"));
        assert!(String::from_utf8_lossy(&bytes).contains("/MediaBox [0 0 612 792]"));
    }

    #[test]
    fn the_screenplay_goes_to_an_fdx_file() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
        let out =
            std::env::temp_dir().join(format!("klappe-cli-script-{}.fdx", std::process::id()));

        let written = write_script_fdx(&project, &out, Language::English);

        assert_eq!(written, Ok(()));
        let text = std::fs::read_to_string(&out).unwrap_or_default();
        let _ = std::fs::remove_file(&out);
        assert!(text.contains("<FinalDraft DocumentType=\"Script\""));
        assert!(text.contains("Type=\"Scene Heading\""));
    }

    #[test]
    fn the_screenplay_goes_to_a_fade_in_file() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
        let out =
            std::env::temp_dir().join(format!("klappe-cli-script-{}.fadein", std::process::id()));

        let written = write_script_fadein(&project, &out, Language::English);

        assert_eq!(written, Ok(()));
        let bytes = std::fs::read(&out).unwrap_or_default();
        let _ = std::fs::remove_file(&out);
        // The entry is stored, not packed: its text is in the archive as it is.
        let text = String::from_utf8_lossy(&bytes);
        assert!(bytes.starts_with(b"PK"));
        assert!(text.contains("document.xml"));
        assert!(text.contains("<document type=\"Open Screenplay Format document\""));
        assert!(text.contains("<style basestyle=\"Scene Heading\"/>"));
    }

    #[test]
    fn the_screenplay_goes_to_an_open_screenplay_file() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
        let out =
            std::env::temp_dir().join(format!("klappe-cli-script-{}.osf", std::process::id()));

        let written = write_script_osf(&project, &out, Language::English);

        assert_eq!(written, Ok(()));
        let text = std::fs::read_to_string(&out).unwrap_or_default();
        let _ = std::fs::remove_file(&out);
        // No archive: the file is the XML itself.
        assert!(text.starts_with("<?xml"));
        assert!(text.contains("<document type=\"Open Screenplay Format document\""));
        assert!(text.contains("<style basestyle=\"Scene Heading\"/>"));
    }
}
