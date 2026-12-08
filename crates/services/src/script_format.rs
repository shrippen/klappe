//! The file formats the screenplay is written to and what each lacks (DB-72, K-07, K-09).

use std::path::Path;

use crate::catalog::Language;
use crate::error::ServiceError;
use klappe_script::{FadeInLoss, FadeInWriteLoss, FdxLoss, Script};

/// One file format of the screenplay: what a surface offers and asks for before it writes.
/// The book itself stays Fountain; `Session::write_script` writes a copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptFormat {
    /// Final Draft (DB-72).
    Fdx,
    /// Fade In, the Open Screenplay XML in a ZIP archive (K-07).
    FadeIn,
    /// Open Screenplay, the same XML without the archive (K-09).
    Osf,
}

impl ScriptFormat {
    /// Every format, in the order a menu offers them.
    pub const ALL: [ScriptFormat; 3] = [ScriptFormat::Fdx, ScriptFormat::FadeIn, ScriptFormat::Osf];

    /// How surfaces and the catalogue (`script.<name>`, `…Pick`, `…Filter`, `…Saved`, `…Lost`)
    /// call the format.
    pub(crate) fn name(self) -> &'static str {
        match self {
            ScriptFormat::Fdx => "fdx",
            ScriptFormat::FadeIn => "fadeIn",
            ScriptFormat::Osf => "osf",
        }
    }

    /// The format `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }

    /// The extension of the file written.
    pub fn extension(self) -> &'static str {
        match self {
            ScriptFormat::Fdx => "fdx",
            ScriptFormat::FadeIn => "fadein",
            ScriptFormat::Osf => "osf",
        }
    }

    /// The format a file is read as by its extension, whatever its case; `None` for a Fountain
    /// file and any other text. An `.xml` is Open Screenplay if its root says so.
    pub fn of_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?;
        let osf_xml = extension.eq_ignore_ascii_case(OSF_XML_EXTENSION);

        Self::ALL.into_iter().find(|f| {
            osf_xml && *f == ScriptFormat::Osf || extension.eq_ignore_ascii_case(f.extension())
        })
    }

    /// Reads the file `path` as this format into a screenplay and what did not pass into it
    /// (Final Draft counts only `styles`). An `.xml` must have the Open Screenplay root, a `.osf`
    /// is read as the XML of a Fade In file.
    pub(crate) fn read(self, path: &Path) -> Result<(Script, FadeInLoss), ServiceError> {
        match self {
            ScriptFormat::Fdx => {
                let text = klappe_store::load_script_file(path)?;
                let (script, loss) = klappe_script::read_fdx(&text)
                    .map_err(|e| ServiceError::BadFdx(e.to_string()))?;
                let styles = FadeInLoss {
                    styles: loss.styles,
                    ..Default::default()
                };

                Ok((script, styles))
            }
            ScriptFormat::FadeIn => {
                let xml = klappe_store::load_fadein_file(path)?;

                klappe_script::read_fadein(&xml).map_err(|e| ServiceError::BadFadeIn(e.to_string()))
            }
            ScriptFormat::Osf => {
                let xml = klappe_store::load_script_file(path)?;
                // A `.osf` names its format; an `.xml` may be any XML, so its root must say so.
                let is_xml = path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(OSF_XML_EXTENSION));
                let read = if is_xml {
                    klappe_script::read_osf(&xml)
                } else {
                    klappe_script::read_fadein(&xml)
                };

                read.map_err(|e| ServiceError::NotOsf(e.to_string()))
            }
        }
    }

    /// The catalogue text that says the file was saved ("Final-Draft-Datei gespeichert: {path}").
    pub fn saved_key(self) -> &'static str {
        match self {
            ScriptFormat::Fdx => "script.fdxSaved",
            ScriptFormat::FadeIn => "script.fadeInSaved",
            ScriptFormat::Osf => "script.osfSaved",
        }
    }

    /// The catalogue text that opens the line on what the file lacks ("Nicht in der
    /// FDX-Datei: {list}").
    fn lost_key(self) -> &'static str {
        match self {
            ScriptFormat::Fdx => "script.fdxLost",
            ScriptFormat::FadeIn => "script.fadeInLost",
            ScriptFormat::Osf => "script.osfLost",
        }
    }
}

/// The extension of an unpacked Open Screenplay XML that is not named `.osf`.
pub(crate) const OSF_XML_EXTENSION: &str = "xml";

/// The counts above 0 worded by their catalogue key ("Notizen 2, Hervorhebungen 1") and joined;
/// empty when all are 0.
pub(crate) fn counted_list(counted: &[(&str, usize)], language: Language) -> String {
    counted
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(key, count)| language.text(key).replace("{count}", &count.to_string()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a screenplay file written by `Session::write_script` has no place for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptLoss {
    format: ScriptFormat,
    /// The catalogue key of each kind, with how many of it were left out.
    counted: Vec<(&'static str, usize)>,
}

impl ScriptLoss {
    pub(crate) fn fdx(loss: &FdxLoss) -> Self {
        ScriptLoss {
            format: ScriptFormat::Fdx,
            counted: vec![
                ("script.lossSections", loss.sections),
                ("script.lossSynopses", loss.synopses),
                ("script.lossNotes", loss.notes),
                ("script.lossLyrics", loss.lyrics),
                ("script.lossBoneyards", loss.boneyards),
                ("script.lossBreaks", loss.page_breaks),
                ("script.fdxStyles", loss.styles),
            ],
        }
    }

    /// The loss of the Open Screenplay XML, in the file of `format` (Fade In or OSF).
    pub(crate) fn xml(format: ScriptFormat, loss: &FadeInWriteLoss) -> Self {
        ScriptLoss {
            format,
            counted: vec![
                ("script.lossSections", loss.sections),
                ("script.lossSynopses", loss.synopses),
                ("script.lossNotes", loss.notes),
                ("script.lossLyrics", loss.lyrics),
                ("script.lossBoneyards", loss.boneyards),
                ("script.lossBreaks", loss.page_breaks),
                ("script.fadeInTitle", loss.title_fields),
                ("script.fadeInDual", loss.dual_voices),
            ],
        }
    }

    /// The counts above 0 as one line ("Nicht in der FDX-Datei: Notizen 2"); empty when nothing
    /// was left out.
    pub fn text(&self, language: Language) -> String {
        let list = counted_list(&self.counted, language);
        if list.is_empty() {
            return String::new();
        }

        language
            .text(self.format.lost_key())
            .replace("{list}", &list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extension_names_the_format() {
        for (name, format) in [
            ("a.fdx", Some(ScriptFormat::Fdx)),
            ("a.FADEIN", Some(ScriptFormat::FadeIn)),
            ("a.osf", Some(ScriptFormat::Osf)),
            ("a.xml", Some(ScriptFormat::Osf)),
            ("a.fountain", None),
            ("a", None),
        ] {
            assert_eq!(ScriptFormat::of_path(Path::new(name)), format, "{name}");
        }
    }

    #[test]
    fn the_name_names_the_format() {
        for format in ScriptFormat::ALL {
            assert_eq!(ScriptFormat::from_name(format.name()), Some(format));
        }
        assert_eq!(ScriptFormat::from_name("pdf"), None);
    }

    #[test]
    fn fdx_counts_are_worded() {
        let loss = FdxLoss {
            styles: 2,
            notes: 1,
            ..Default::default()
        };

        assert_eq!(
            ScriptLoss::fdx(&loss).text(Language::English),
            "Not in the FDX file: notes 1, emphasis 2"
        );
        assert_eq!(
            ScriptLoss::fdx(&loss).text(Language::German),
            "Nicht in der FDX-Datei: Notizen 1, Hervorhebungen 2"
        );
        assert_eq!(
            ScriptLoss::fdx(&Default::default()).text(Language::German),
            ""
        );
    }

    #[test]
    fn xml_counts_are_worded_by_file() {
        let loss = FadeInWriteLoss {
            dual_voices: 2,
            ..Default::default()
        };

        assert_eq!(
            ScriptLoss::xml(ScriptFormat::FadeIn, &loss).text(Language::German),
            "Nicht in der Fade-In-Datei: Doppeldialog ohne erste Stimme 2"
        );
        assert_eq!(
            ScriptLoss::xml(ScriptFormat::FadeIn, &loss).text(Language::English),
            "Not in the Fade In file: dual dialogue without a first voice 2"
        );
        assert_eq!(
            ScriptLoss::xml(ScriptFormat::Osf, &loss).text(Language::English),
            "Not in the OSF file: dual dialogue without a first voice 2"
        );
    }
}
