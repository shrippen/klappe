use std::path::Path;

use super::export::write_file;
use super::Session;
use crate::catalog::Language;
use crate::error::ServiceError;
use klappe_script::FadeInWriteLoss;

/// The entry of a Fade In file that holds the screenplay.
const DOCUMENT: &str = "document.xml";

impl Session {
    /// Writes the screenplay as a Fade In file (K-07) and says what Fade In has no place for.
    pub fn export_script_fadein(&self, path: &Path) -> Result<FadeInWriteLoss, ServiceError> {
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        let script = klappe_script::parse(self.script_text());
        let (uuid, draft) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        let (xml, mut loss) =
            klappe_script::write_fadein(&script, &uuid.to_string(), &draft.to_string());
        // The parser has cut the boneyards from the script already.
        loss.boneyards = klappe_script::boneyard_count(self.script_text());
        let archive = klappe_export::zip_files(&[(DOCUMENT, xml.as_bytes())])?;
        write_file(&self.dir, path, archive)?;

        Ok(loss)
    }
}

/// What `export_script_fadein` left out, as one line ("Nicht in der Fade-In-Datei: Notizen 2");
/// empty when nothing was.
pub fn fadein_loss_text(language: Language, loss: &FadeInWriteLoss) -> String {
    let counted = [
        ("script.fdxSections", loss.sections),
        ("script.fdxSynopses", loss.synopses),
        ("script.fdxNotes", loss.notes),
        ("script.fdxLyrics", loss.lyrics),
        ("script.fdxBoneyards", loss.boneyards),
        ("script.fdxBreaks", loss.page_breaks),
        ("script.fadeInTitle", loss.title_fields),
    ];
    let parts: Vec<String> = counted
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(key, count)| language.text(key).replace("{count}", &count.to_string()))
        .collect();
    if parts.is_empty() {
        return String::new();
    }

    language
        .text("script.fadeInLost")
        .replace("{list}", &parts.join(", "))
}
