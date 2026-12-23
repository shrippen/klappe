//! The head and foot of the screenplay PDF among the project's settings (K-38). Placeholders
//! are written in the words of `--language` (`{seite}`) or as the file keeps them (`{page}`).

use clap::Args;
use klappe_services::{Language, PageLines, Session};

use crate::settings::{switch_arg, switch_name};

/// The flags of `settings` for the head and foot; an empty text clears a field.
#[derive(Debug, Args)]
pub(crate) struct PageLineArgs {
    /// Head of every screenplay page, left, e.g. "{title}"; also {version}, {date}, {page},
    /// {pages} (the last page's number) and {scene}.
    #[arg(long, allow_hyphen_values = true)]
    header_left: Option<String>,
    /// Head, centred.
    #[arg(long, allow_hyphen_values = true)]
    header_center: Option<String>,
    /// Head, right; "{page}." unless chosen otherwise.
    #[arg(long, allow_hyphen_values = true)]
    header_right: Option<String>,
    /// Foot, left.
    #[arg(long, allow_hyphen_values = true)]
    footer_left: Option<String>,
    /// Foot, centred.
    #[arg(long, allow_hyphen_values = true)]
    footer_center: Option<String>,
    /// Foot, right.
    #[arg(long, allow_hyphen_values = true)]
    footer_right: Option<String>,
    /// Head and foot on the first page too: on or off.
    #[arg(long, value_parser = switch_arg())]
    first_page_lines: Option<bool>,
}

impl PageLineArgs {
    pub(crate) fn is_empty(&self) -> bool {
        let PageLineArgs {
            header_left,
            header_center,
            header_right,
            footer_left,
            footer_center,
            footer_right,
            first_page_lines,
        } = self;
        let texts = [
            header_left,
            header_center,
            header_right,
            footer_left,
            footer_center,
            footer_right,
        ];

        texts.iter().all(|t| t.is_none()) && first_page_lines.is_none()
    }

    /// Writes the fields asked for into the project.
    pub(crate) fn keep(
        &self,
        session: &mut Session,
        language: Language,
    ) -> Result<(), klappe_services::ServiceError> {
        if self.is_empty() {
            return Ok(());
        }

        let mut lines = session.page_lines(language);
        let asked = [
            &self.header_left,
            &self.header_center,
            &self.header_right,
            &self.footer_left,
            &self.footer_center,
            &self.footer_right,
        ];
        for (field, asked) in lines.fields_mut().into_iter().zip(asked) {
            if let Some(text) = asked {
                field.clone_from(text);
            }
        }
        lines.first_page = self.first_page_lines.unwrap_or(lines.first_page);

        session.keep_page_lines(language, lines)
    }
}

/// The lines of `settings_text`, in the order of the flags.
pub(crate) fn settings_lines(lines: &PageLines) -> [(&'static str, &str); 7] {
    [
        ("header-left", &lines.top_left),
        ("header-center", &lines.top_center),
        ("header-right", &lines.top_right),
        ("footer-left", &lines.bottom_left),
        ("footer-center", &lines.bottom_center),
        ("footer-right", &lines.bottom_right),
        ("first-page-lines", switch_name(lines.first_page)),
    ]
}
