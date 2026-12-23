//! The screenplay's print dialog (D-81, `ScriptPdfDialog.qml`): its preview and its files. Both
//! take the same request, one JSON object:
//!
//! ```text
//! { "paper": "a4", "numbers": true, "revisions": true, "strip": false, "scope": "scenes",
//!   "selection": "1, 3",
//!   "highlight": ["ANNA"], "recipients": ["Bert"], "lines": null | { "top_left": …  } }
//! ```

use super::{offered_url, saved_text, SCRIPT_EXTENSION};
use crate::bridge::drehbuch::print_json;
use crate::bridge::{q, qobject};
use crate::fileurl;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{
    error_text, highlight_colors, Existing, Language, PageLines, PrintOrder, PrintPart,
    RecipientProblem, RevisionStrip, Revisions, SceneNumbers, ScriptPaper, ScriptPrint,
    ServiceError, SheetPage,
};
use serde::Deserialize;
use serde_json::json;

/// What the dialog asks for; anything missing is off.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Request {
    paper: String,
    numbers: bool,
    revisions: bool,
    strip: bool,
    scope: String,
    selection: String,
    highlight: Vec<String>,
    recipients: Vec<String>,
    lines: Option<PageLines>,
}

impl Request {
    /// An unreadable request is the plain book.
    fn read(json: &QString) -> Self {
        serde_json::from_str(&json.to_string()).unwrap_or_default()
    }

    /// An unknown paper is the project's (`paper`).
    fn order(self, language: Language, paper: ScriptPaper) -> PrintOrder {
        let revisions = match (self.scope.as_str(), self.revisions) {
            ("changed", _) => Revisions::ChangedPages,
            (_, true) => Revisions::On,
            _ => Revisions::Off,
        };
        let scene_numbers = match self.numbers {
            true => SceneNumbers::Shown,
            false => SceneNumbers::Hidden,
        };
        let revision_strip = match self.strip {
            true => RevisionStrip::On,
            false => RevisionStrip::Off,
        };

        PrintOrder {
            print: ScriptPrint {
                scene_numbers,
                language,
                revisions,
                watermark: None,
                highlight: self.highlight,
                revision_strip,
            },
            part: print_part(&self.scope, self.selection),
            paper: ScriptPaper::from_name(&self.paper).unwrap_or(paper),
            lines: self.lines,
            recipients: self.recipients,
        }
    }
}

/// What the dialog's `scope` and `selection` ask for; anything else is the whole book.
fn print_part(scope: &str, selection: String) -> PrintPart {
    match scope {
        "scenes" => PrintPart::Scenes(selection),
        "pages" => PrintPart::Pages(selection),
        "sides" => PrintPart::Sides(selection),
        _ => PrintPart::Book,
    }
}

/// The page the preview goes to after `old` became `new`: the one `shown` if something changed
/// on it, else the first that changed, else still `shown`. Nothing shown: the first.
fn page_to_show(old: &[SheetPage], new: &[SheetPage], shown: Option<usize>) -> usize {
    let Some(shown) = shown else {
        return 0;
    };
    let shown = shown.min(new.len().saturating_sub(1));
    let differs = |i: &usize| old.get(*i) != new.get(*i);
    if differs(&shown) {
        return shown;
    }

    (0..new.len()).find(differs).unwrap_or(shown)
}

impl qobject::Controller {
    pub(in crate::bridge) fn preview_script(
        mut self: Pin<&mut Self>,
        request: &QString,
        shown: i32,
    ) -> QString {
        let language = self.rust().language;
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };
        let order = Request::read(request).order(language, s.project().script.paper);
        let pages = match s.preview_pages(&order) {
            Ok(pages) => pages,
            Err(e) => return q(&json!({ "error": error_text(language, &e) }).to_string()),
        };

        let tools = &mut self.as_mut().rust_mut().get_mut().tools;
        let page = page_to_show(&tools.printed, &pages, usize::try_from(shown).ok());
        let count = pages.len();
        tools.printed = pages;

        q(&json!({ "error": "", "pages": count, "page": page }).to_string())
    }

    pub(in crate::bridge) fn preview_page(&self, index: i32) -> QString {
        let pages = &self.rust().tools.printed;
        let index = usize::try_from(index).unwrap_or_default();
        let page = pages.get(index).map_or(&[][..], std::slice::from_ref);

        q(&print_json(page))
    }

    pub(in crate::bridge) fn recipient_list(mut self: Pin<&mut Self>) -> QString {
        let recipients = self
            .as_mut()
            .session()
            .map(|s| s.recipients())
            .unwrap_or_default();
        let rows: Vec<_> = recipients
            .into_iter()
            .map(|r| json!({ "name": r.name, "note": r.note }))
            .collect();

        q(&json!(rows).to_string())
    }

    pub(in crate::bridge) fn highlight_colors(&self) -> QString {
        let colors: Vec<_> = highlight_colors()
            .into_iter()
            .map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
            .collect();

        q(&json!(colors).to_string())
    }

    pub(in crate::bridge) fn print_target(mut self: Pin<&mut Self>, request: &QString) -> QString {
        let language = self.rust().language;
        let folder = self.rust().output_folder.clone();
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };
        let order = Request::read(request).order(language, s.project().script.paper);
        let (count, path) = s.order_target(&order);
        let url = offered_url(&path, folder.as_deref()).to_string();

        q(&json!({ "count": count, "url": url }).to_string())
    }

    pub(in crate::bridge) fn export_script(
        mut self: Pin<&mut Self>,
        request: &QString,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let path = fileurl::to_path(&path.to_string());
        let Some(path) = self.as_mut().named_file(path, SCRIPT_EXTENSION) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };
        let order = Request::read(request).order(language, s.project().script.paper);
        let result = s.export_order(&path, &order);

        // The sheet was set and the screenplay laid out again; the project view shows both.
        self.as_mut().refresh();
        self.say_export(&path, result, |()| {
            saved_text(language, "script.pdfSaved", &path)
        })
    }

    pub(in crate::bridge) fn export_script_folder(
        mut self: Pin<&mut Self>,
        request: &QString,
        folder: &QString,
        existing: &QString,
    ) -> QString {
        let language = self.rust().language;
        let folder = fileurl::to_path(&folder.to_string());
        let existing = match existing.to_string().as_str() {
            "overwrite" => Existing::Overwrite,
            _ => Existing::Keep,
        };
        let Some(s) = self.as_mut().session() else {
            return q(&outcome(false, Vec::new()));
        };
        let order = Request::read(request).order(language, s.project().script.paper);
        let written = match s.export_order_to(&folder, &order, existing) {
            Err(ServiceError::Recipients(RecipientProblem::Exist(found))) => {
                let names = found
                    .iter()
                    .filter_map(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
                    .collect();

                return q(&outcome(false, names));
            }
            result => result,
        };

        self.as_mut().refresh();
        let first = written.as_ref().ok().and_then(|files| files.first());
        let first = first.cloned().unwrap_or(folder);
        let done = self.say_export(&first, written, |files| {
            language
                .text("script.pdfsSaved")
                .replace("{count}", &files.len().to_string())
        });

        q(&outcome(done, Vec::new()))
    }
}

/// What became of an output into a folder; `exist` names the files in the way.
fn outcome(done: bool, exist: Vec<String>) -> String {
    json!({ "done": done, "exist": exist }).to_string()
}

#[cfg(test)]
mod tests;
