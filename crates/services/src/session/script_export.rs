use std::path::Path;

use super::export::write_file;
use super::Session;
use crate::error::ServiceError;
use crate::scene_number::printed_numbers;
use crate::script_format::{ScriptFormat, ScriptLoss};
use crate::script_pages::{size, SceneNumbers};
use klappe_script::{DocxNotes, DocxSetup, FadeInWriteLoss};

/// The entry of a Fade In file that holds the screenplay.
const DOCUMENT: &str = "document.xml";

impl Session {
    /// Writes the screenplay to `path` as `format` (DB-72, K-07, K-09) and says what the file has
    /// no place for. No screenplay, no file.
    pub fn write_script(
        &self,
        format: ScriptFormat,
        path: &Path,
    ) -> Result<ScriptLoss, ServiceError> {
        let script = self.script_to_export()?;
        let (bytes, loss) = match format {
            ScriptFormat::Fdx => {
                let (xml, mut loss) = klappe_script::write_fdx(&script);
                // The parser has cut the boneyards from the script already.
                loss.boneyards = klappe_script::boneyard_count(self.script_text());

                (xml.into_bytes(), ScriptLoss::fdx(&loss))
            }
            ScriptFormat::FadeIn => {
                let (xml, loss) = self.script_xml(&script);
                let archive = klappe_export::zip_files(&[(DOCUMENT, xml.as_bytes())])?;

                (archive, ScriptLoss::xml(format, &loss))
            }
            // The XML of a Fade In file without the archive, as Trelby and others keep it.
            ScriptFormat::Osf => {
                let (xml, loss) = self.script_xml(&script);

                (xml.into_bytes(), ScriptLoss::xml(format, &loss))
            }
        };
        write_file(&self.dir, path, bytes)?;

        Ok(loss)
    }

    /// Writes the screenplay to `path` as a Word file (K-13), on the project's paper, with the
    /// scene numbers the PDF prints if asked for. No screenplay, no file.
    pub fn write_word(
        &self,
        path: &Path,
        numbers: SceneNumbers,
        notes: DocxNotes,
    ) -> Result<(), ServiceError> {
        self.script_to_export()?;
        let text = self.script_text();
        let numbers: Vec<String> = match numbers {
            SceneNumbers::Hidden => Vec::new(),
            SceneNumbers::Shown => printed_numbers(&klappe_script::parse_located(text))
                .into_iter()
                .map(|p| p.number)
                .collect(),
        };
        let setup = DocxSetup {
            paper: size(&self.project.script),
            numbers: &numbers,
            notes,
        };
        let parts = klappe_script::write_docx(text, &setup);
        let files: Vec<(&str, &[u8])> = parts
            .iter()
            .map(|(name, xml)| (*name, xml.as_bytes()))
            .collect();

        write_file(&self.dir, path, klappe_export::zip_files(&files)?)
    }

    /// The parsed screenplay for a file format; no screenplay, no file.
    fn script_to_export(&self) -> Result<klappe_script::Script, ServiceError> {
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        Ok(klappe_script::parse(self.script_text()))
    }

    /// `script` as Open Screenplay XML, on the project's paper, and what it lacks.
    fn script_xml(&self, script: &klappe_script::Script) -> (String, FadeInWriteLoss) {
        let paper = size(&self.project.script);
        let (uuid, draft) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        let (xml, mut loss) =
            klappe_script::write_fadein(script, &uuid.to_string(), &draft.to_string(), paper);
        // The parser has cut the boneyards from the script already.
        loss.boneyards = klappe_script::boneyard_count(self.script_text());

        (xml, loss)
    }
}
