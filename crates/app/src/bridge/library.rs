//! The object library: save to, import and export.

use super::export::saved_text;
use super::qobject;
use crate::fileurl;
use crate::object;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::error_text;
use klappe_services::{Field, Language, ServiceError};
use std::path::Path;

/// What `importLibrary` and `exportLibrary` pass on: the `kind` the window sends.
#[derive(Clone, Copy)]
enum Passed {
    Objects,
    Templates,
}

const KIND_TEMPLATES: &str = "templates";

impl Passed {
    /// Anything but `templates` means the objects, as before the templates had files too.
    fn of(kind: &str) -> Self {
        match kind {
            KIND_TEMPLATES => Self::Templates,
            _ => Self::Objects,
        }
    }

    /// The text key of `what`: `library.imported`, `template.imported` ...
    fn key(self, what: &str) -> String {
        match self {
            Self::Objects => format!("library.{what}"),
            Self::Templates => format!("template.{what}"),
        }
    }
}

impl qobject::Controller {
    pub(super) fn save_to_library(mut self: Pin<&mut Self>, name: &QString) -> bool {
        let language = self.rust().language;
        let name = name.to_string();
        let location = {
            let this = self.as_ref();
            // The set the plan on view is drawn on (DB-51).
            let plan = this.rust().session.as_ref().and_then(|s| s.plan());
            plan.map(|plan| plan.location.clone())
        };
        let selected = self.rust().selected.only();
        let Some(edit) = object::library_edit(selected, location.as_deref(), &name) else {
            return false;
        };

        if !self.as_mut().commit_project(Ok(edit)) {
            return false;
        }

        // The edit cleared the status line; the result goes there.
        let saved = language
            .text("library.saved")
            .replace("{name}", name.trim());
        self.as_mut().say(saved);
        true
    }

    pub(super) fn edit_library_item(
        self: Pin<&mut Self>,
        kind: &QString,
        name: &QString,
        group: &QString,
    ) -> bool {
        let edit =
            object::library_rename_edit(&kind.to_string(), &name.to_string(), &group.to_string());

        let blank = ServiceError::BadValue {
            field: Field::Name,
            value: String::new(),
        };

        self.commit_project(edit.ok_or(blank))
    }

    pub(super) fn remove_library_item(self: Pin<&mut Self>, kind: &QString) -> bool {
        let edit = object::library_remove_edit(&kind.to_string());

        self.commit_project(Ok(edit))
    }

    pub(super) fn import_library(mut self: Pin<&mut Self>, path: &QString, kind: &QString) -> bool {
        let language = self.rust().language;
        let kind = Passed::of(&kind.to_string());
        let path = fileurl::to_path(&path.to_string());
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        let result = match kind {
            Passed::Objects => s.import_library(&path),
            Passed::Templates => s.import_templates(&path),
        };
        let (message, ok) = match result {
            Ok(0) => (language.text(&kind.key("importedNone")), true),
            Ok(count) => {
                let text = language.text(&kind.key("imported"));
                (text.replace("{count}", &count.to_string()), true)
            }
            Err(e) => (error_text(language, &e), false),
        };
        self.as_mut().changed();
        self.as_mut().refresh();
        self.as_mut().say(message);
        ok
    }

    pub(super) fn export_library(mut self: Pin<&mut Self>, path: &QString, kind: &QString) -> bool {
        let language = self.rust().language;
        let kind = Passed::of(&kind.to_string());
        let path = fileurl::to_path(&path.to_string());
        let Some(path) = self.as_mut().named_file(path, "toml") else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        let result = match kind {
            Passed::Objects => s.export_library(&path),
            Passed::Templates => s.export_templates(&path),
        };

        self.say_export(&path, result, |count| {
            exported_text(language, kind, count, &path)
        })
    }
}

/// "2 object(s) saved: …" for `count` of `kind` written to `path`.
fn exported_text(language: Language, kind: Passed, count: usize, path: &Path) -> String {
    let text = saved_text(language, &kind.key("exported"), path);

    text.replace("{count}", &count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The header elides the folder alone, so the file name stands before it.
    #[test]
    fn exported_names_file_then_folder() {
        let path = Path::new("/home/a/filme/sehr-langer-ordner/objekte.toml");

        assert_eq!(
            exported_text(Language::German, Passed::Objects, 2, path),
            "2 Objekt(e) gespeichert: objekte.toml in /home/a/filme/sehr-langer-ordner"
        );
        assert_eq!(
            exported_text(Language::English, Passed::Templates, 3, path),
            "3 template(s) saved: objekte.toml in /home/a/filme/sehr-langer-ordner"
        );
    }
}
