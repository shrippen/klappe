use std::path::Path;

use super::export::write_file;
use super::script_fdx::loss_line;
use super::Session;
use crate::catalog::Language;
use crate::error::ServiceError;
use crate::script_pages::size;
use klappe_script::FadeInWriteLoss;

/// The entry of a Fade In file that holds the screenplay.
const DOCUMENT: &str = "document.xml";

impl Session {
    /// Writes the screenplay as a Fade In file (K-07), on the project's paper, and says what Fade
    /// In has no place for.
    pub fn export_script_fadein(&self, path: &Path) -> Result<FadeInWriteLoss, ServiceError> {
        let (xml, loss) = self.script_xml()?;
        let archive = klappe_export::zip_files(&[(DOCUMENT, xml.as_bytes())])?;
        write_file(&self.dir, path, archive)?;

        Ok(loss)
    }

    /// Writes the screenplay as a plain Open Screenplay file (K-09): the XML of a Fade In
    /// file without the archive, as Trelby and others keep it. Loses what a Fade In file does.
    pub fn export_script_osf(&self, path: &Path) -> Result<FadeInWriteLoss, ServiceError> {
        let (xml, loss) = self.script_xml()?;
        write_file(&self.dir, path, xml.into_bytes())?;

        Ok(loss)
    }

    /// The screenplay as Open Screenplay XML, on the project's paper, and what it lacks.
    fn script_xml(&self) -> Result<(String, FadeInWriteLoss), ServiceError> {
        let script = self.script_to_export()?;
        let paper = size(&self.project.script);
        let (uuid, draft) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        let (xml, mut loss) =
            klappe_script::write_fadein(&script, &uuid.to_string(), &draft.to_string(), paper);
        // The parser has cut the boneyards from the script already.
        loss.boneyards = klappe_script::boneyard_count(self.script_text());

        Ok((xml, loss))
    }
}

/// What `export_script_fadein` left out, as one line ("Nicht in der Fade-In-Datei: Notizen 2");
/// empty when nothing was.
pub fn fadein_loss_text(language: Language, loss: &FadeInWriteLoss) -> String {
    loss_text(language, "script.fadeInLost", loss)
}

/// `fadein_loss_text` for a plain Open Screenplay file ("Nicht in der OSF-Datei: …").
pub fn osf_loss_text(language: Language, loss: &FadeInWriteLoss) -> String {
    loss_text(language, "script.osfLost", loss)
}

fn loss_text(language: Language, lost_key: &str, loss: &FadeInWriteLoss) -> String {
    let counted = [
        ("script.lossSections", loss.sections),
        ("script.lossSynopses", loss.synopses),
        ("script.lossNotes", loss.notes),
        ("script.lossLyrics", loss.lyrics),
        ("script.lossBoneyards", loss.boneyards),
        ("script.lossBreaks", loss.page_breaks),
        ("script.fadeInTitle", loss.title_fields),
        ("script.fadeInDual", loss.dual_voices),
    ];

    loss_line(language, lost_key, &counted)
}
