//! The recipients of a screenplay and one PDF for each of them (K-16).

use std::path::{Path, PathBuf};

use super::export::write_export;
use super::team::fold_name;
use super::Session;
use crate::error::ServiceError;
use crate::recipients::{
    check_printable, cleaned, file_names, Existing, Recipient, RecipientProblem,
};
use crate::script_pages::ScriptPrint;
use crate::script_part::PrintPart;

impl Session {
    /// Everyone of the team, the cast with it, each once, by name. No contact data.
    pub fn recipients(&self) -> Vec<Recipient> {
        let team = &self.project.team;
        let mut persons: Vec<_> = team.persons.iter().collect();
        persons.sort_by_cached_key(|p| fold_name(&p.name));

        persons
            .into_iter()
            .map(|person| {
                let roles: Vec<&str> = self
                    .project
                    .characters
                    .iter()
                    .filter(|c| {
                        let casting = team.casting(&c.id);

                        casting.and_then(|k| k.fixed.as_ref()) == Some(&person.id)
                    })
                    .map(|c| c.name.as_str())
                    .collect();
                let note = match roles.is_empty() {
                    true => person.function.clone(),
                    false => roles.join(", "),
                };

                Recipient {
                    name: person.name.clone(),
                    note,
                }
            })
            .collect()
    }

    /// Writes `part` once for every name of `names` into the folder `dir`, the name as its
    /// watermark: `<title> - <name>.pdf`. The screenplay is laid out once. Returns the files.
    pub fn export_recipient_pdfs(
        &mut self,
        dir: &Path,
        names: &[String],
        (print, part): (&ScriptPrint, &PrintPart),
        existing: Existing,
    ) -> Result<Vec<PathBuf>, ServiceError> {
        let names = cleaned(names);
        if names.is_empty() {
            return Err(refused(RecipientProblem::NoName));
        }
        check_printable(&names)?;
        let mut sheet = self.print_sheet(print, part)?;

        let paths: Vec<PathBuf> = file_names(&self.project.title, &names)
            .into_iter()
            .map(|file| dir.join(file))
            .collect();
        let found: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
        if existing == Existing::Keep && !found.is_empty() {
            return Err(refused(RecipientProblem::Exist(found)));
        }

        for (i, (name, path)) in names.into_iter().zip(&paths).enumerate() {
            sheet.watermark = Some(name);
            let bytes = klappe_export::script_pdf(&sheet);
            let Err(error) = write_export(&self.dir, path, bytes, existing) else {
                continue;
            };

            return Err(refused(RecipientProblem::Partly {
                written: paths[..i].to_vec(),
                unwritten: paths[i..].to_vec(),
                source: Box::new(error),
            }));
        }

        Ok(paths)
    }
}

fn refused(problem: RecipientProblem) -> ServiceError {
    ServiceError::Recipients(problem)
}
