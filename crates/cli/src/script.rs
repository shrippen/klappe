//! The screenplay's outputs on the command line: the PDF, the Final Draft file, the Fade In file and the sides.

use std::path::Path;
use std::process::ExitCode;

use klappe_services::{
    error_text, lint_lines, treatment_missing_text, HeaderLine, Language, PrintNotes, PrintPart,
    Revisions, SceneNumbers, ScriptFormat, ScriptPaper, ScriptPrint,
};

use crate::open::open_project;
use crate::refuse;

/// The flags of `script-pdf` that shape the print.
#[derive(Debug, clap::Args)]
pub(crate) struct PrintFlags {
    /// Print the scene numbers at both sides of the headings.
    #[arg(long)]
    pub(crate) scene_numbers: bool,
    /// Print title and draft date at the top of every page.
    #[arg(long)]
    pub(crate) header: bool,
    /// Mark what changed since the last locked version: `*` in the margin and the next
    /// revision's colour above the page number.
    #[arg(long)]
    pub(crate) revisions: bool,
    /// Print only the pages that carry a revision mark (DB-43), under their locked
    /// numbers, without a title page; implies --revisions.
    #[arg(long)]
    pub(crate) changed_pages: bool,
    /// Lay a colour under the speeches of this character (K-15); repeat for more, each
    /// gets its own.
    #[arg(long, value_name = "NAME")]
    pub(crate) highlight: Vec<String>,
    /// Print the notes `[[…]]` small in the right margin, the text at 85 % (K-17).
    #[arg(long)]
    pub(crate) notes: bool,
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
        highlight: flags.highlight,
        notes: match flags.notes {
            true => PrintNotes::Margin,
            false => PrintNotes::Off,
        },
        revisions: if flags.changed_pages {
            Revisions::ChangedPages
        } else if flags.revisions {
            Revisions::On
        } else {
            Revisions::Off
        },
    }
}

/// What `--scenes` or `--pages` ask for (K-12); the whole book without them.
pub(crate) fn part_of(scenes: Option<String>, pages: Option<String>) -> PrintPart {
    match (scenes, pages) {
        (Some(list), _) => PrintPart::Scenes(list),
        (None, Some(list)) => PrintPart::Pages(list),
        (None, None) => PrintPart::Book,
    }
}

/// Writes the screenplay; `paper` replaces the project's for this one PDF.
pub(crate) fn script_pdf(
    project: &Path,
    out: &Path,
    paper: Option<ScriptPaper>,
    (print, part): (&ScriptPrint, &PrintPart),
) -> ExitCode {
    let written = write_script_pdf(project, out, paper, (print, part));

    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

fn write_script_pdf(
    project: &Path,
    out: &Path,
    paper: Option<ScriptPaper>,
    (print, part): (&ScriptPrint, &PrintPart),
) -> Result<(), String> {
    let mut session = open_project(project, print.language)?;
    if let Some(paper) = paper {
        // Only in memory: the CLI saves nothing.
        let mut setup = session.project().script;
        setup.paper = paper;
        session.set_script_setup(setup);
    }

    session
        .export_part_pdf(out, print, part)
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
pub(crate) fn sides_pdf(
    project: &Path,
    (figure, highlight): (&str, Vec<String>),
    out: &Path,
    language: Language,
) -> ExitCode {
    let print = ScriptPrint {
        highlight,
        notes: PrintNotes::Off,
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

pub(crate) fn script_file(
    format: ScriptFormat,
    project: &Path,
    out: &Path,
    language: Language,
) -> ExitCode {
    match write_script_file(format, project, out, language) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(message),
    }
}

/// Writes the screenplay as `format` and notes on stderr what the file lacks.
fn write_script_file(
    format: ScriptFormat,
    project: &Path,
    out: &Path,
    language: Language,
) -> Result<(), String> {
    let session = open_project(project, language)?;

    let loss = session
        .write_script(format, out)
        .map_err(|e| error_text(language, &e))?;
    let note = loss.text(language);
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
            highlight: Vec::new(),
            notes: PrintNotes::Off,
        };

        let written = write_script_pdf(
            &project,
            &out,
            Some(ScriptPaper::Letter),
            (&print, &PrintPart::Book),
        );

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

        let written = write_script_file(ScriptFormat::Fdx, &project, &out, Language::English);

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

        let written = write_script_file(ScriptFormat::FadeIn, &project, &out, Language::English);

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

        let written = write_script_file(ScriptFormat::Osf, &project, &out, Language::English);

        assert_eq!(written, Ok(()));
        let text = std::fs::read_to_string(&out).unwrap_or_default();
        let _ = std::fs::remove_file(&out);
        // No archive: the file is the XML itself.
        assert!(text.starts_with("<?xml"));
        assert!(text.contains("<document type=\"Open Screenplay Format document\""));
        assert!(text.contains("<style basestyle=\"Scene Heading\"/>"));
    }
}
