use std::path::Path;

use super::export::write_file;
use super::Session;
use crate::catalog::Language;
use crate::error::ServiceError;
use klappe_script::FdxLoss;

impl Session {
    /// Writes the screenplay as a Final Draft file (DB-72) and says what FDX has no place for.
    pub fn export_script_fdx(&self, path: &Path) -> Result<FdxLoss, ServiceError> {
        let script = self.script_to_export()?;
        let (xml, mut loss) = klappe_script::write_fdx(&script);
        // The parser has cut the boneyards from the script already.
        loss.boneyards = klappe_script::boneyard_count(self.script_text());
        write_file(&self.dir, path, xml.into_bytes())?;

        Ok(loss)
    }
}

impl Session {
    /// The parsed screenplay for a file format; no screenplay, no file.
    pub(super) fn script_to_export(&self) -> Result<klappe_script::Script, ServiceError> {
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        Ok(klappe_script::parse(self.script_text()))
    }
}

/// What `export_script_fdx` left out, as one line ("Nicht in der FDX-Datei: Notizen 2");
/// empty when nothing was.
pub fn fdx_loss_text(language: Language, loss: &FdxLoss) -> String {
    let counted = [
        ("script.lossSections", loss.sections),
        ("script.lossSynopses", loss.synopses),
        ("script.lossNotes", loss.notes),
        ("script.lossLyrics", loss.lyrics),
        ("script.lossBoneyards", loss.boneyards),
        ("script.lossBreaks", loss.page_breaks),
        ("script.fdxStyles", loss.styles),
    ];

    loss_line(language, "script.fdxLost", &counted)
}

/// The counts above 0 as words, in one line behind the catalogue text `lost_key` ("Nicht in
/// der FDX-Datei: Notizen 2"); empty when nothing was left out.
pub(super) fn loss_line(language: Language, lost_key: &str, counted: &[(&str, usize)]) -> String {
    let parts: Vec<String> = counted
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(key, count)| language.text(key).replace("{count}", &count.to_string()))
        .collect();
    if parts.is_empty() {
        return String::new();
    }

    language.text(lost_key).replace("{list}", &parts.join(", "))
}
