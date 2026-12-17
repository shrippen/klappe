//! The folder template of sorting (D-68, M4): folders with placeholders, then the file name.
//!
//! ```text
//! {tag}/{rolle}/{datei}  +  DT01, Ton  ->  folder DT01/Ton
//! ```
//!
//! The file keeps its name: `{datei}` only ends the template and may be left out.

const SEPARATOR: char = '/';
const HIDDEN_PREFIX: char = '.';
/// What some system does not take in a file name, or reads as a folder.
const FORBIDDEN: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const REPLACEMENT: &str = "-";
const FILE: &str = "{datei}";

/// A value a template asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Placeholder {
    /// The name of the shooting day, e.g. `DT01`.
    Day,
    Date,
    Scene,
    Shot,
    Take,
    Role,
    Camera,
    Source,
    /// The folder the recording lies in now; the only one that may be empty.
    Folder,
}

/// The placeholders as a template writes them.
const NAMES: &[(&str, Placeholder)] = &[
    ("{tag}", Placeholder::Day),
    ("{datum}", Placeholder::Date),
    ("{szene}", Placeholder::Scene),
    ("{shot}", Placeholder::Shot),
    ("{take}", Placeholder::Take),
    ("{rolle}", Placeholder::Role),
    ("{kamera}", Placeholder::Camera),
    ("{quelle}", Placeholder::Source),
    ("{pfad}", Placeholder::Folder),
];

/// Why a text is no template.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    #[error("unknown placeholder {0}")]
    Unknown(String),
    #[error("a `{{` without `}}`")]
    Unclosed,
    /// `{datei}` before the end or with text beside it: the name of a file does not change.
    #[error("{{datei}} only ends the template, alone after a `/`")]
    FileInside,
    /// A folder that is hidden, `..` or has a character some system does not take.
    #[error("not a folder name: {0}")]
    BadFolder(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text(String),
    Value(Placeholder),
}

/// A template, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderTemplate {
    /// The folders, outermost first.
    folders: Vec<Vec<Piece>>,
}

impl FolderTemplate {
    pub fn parse(text: &str) -> Result<Self, TemplateError> {
        let text = text.trim();
        let mut names: Vec<&str> = text.split(SEPARATOR).collect();
        if names.last().is_some_and(|last| last.trim() == FILE) {
            names.pop();
        }

        let mut folders = Vec::new();
        for name in names {
            if name.contains(FILE) {
                return Err(TemplateError::FileInside);
            }
            let pieces = pieces(name)?;
            if !pieces.is_empty() {
                folders.push(pieces);
            }
        }

        Ok(FolderTemplate { folders })
    }

    /// The folder for a recording, `/`-separated, with the value `value` gives for each
    /// placeholder. The placeholders without a value if there are any.
    pub(crate) fn folder(
        &self,
        value: &dyn Fn(Placeholder) -> Option<String>,
    ) -> Result<String, Vec<Placeholder>> {
        let mut lacking = Vec::new();
        let mut path: Vec<String> = Vec::new();
        for folder in &self.folders {
            let mut name = String::new();
            for piece in folder {
                let placeholder = match piece {
                    Piece::Text(text) => {
                        name.push_str(text);
                        continue;
                    }
                    Piece::Value(placeholder) => *placeholder,
                };
                match value(placeholder) {
                    Some(text) if placeholder == Placeholder::Folder => name.push_str(&text),
                    Some(text) => name.push_str(&plain(&text)),
                    None if !lacking.contains(&placeholder) => lacking.push(placeholder),
                    None => {}
                }
            }
            path.push(name);
        }
        if !lacking.is_empty() {
            return Err(lacking);
        }

        // `{pfad}` brings folders of its own, or none.
        let folders: Vec<&str> = path
            .iter()
            .flat_map(|p| p.split(SEPARATOR))
            .map(trimmed)
            .filter(|p| !p.is_empty())
            .collect();
        Ok(folders.join("/"))
    }
}

/// One folder of the template as text and placeholders.
fn pieces(name: &str) -> Result<Vec<Piece>, TemplateError> {
    let mut found = Vec::new();
    let mut text = String::new();
    let mut rest = name;
    while let Some(open) = rest.find('{') {
        text.push_str(&rest[..open]);
        let tail = &rest[open..];
        let close = tail.find('}').ok_or(TemplateError::Unclosed)?;
        let word = &tail[..=close];
        let placeholder = NAMES
            .iter()
            .find(|(known, _)| *known == word)
            .map(|(_, placeholder)| *placeholder)
            .ok_or_else(|| TemplateError::Unknown(word.to_string()))?;
        if !text.is_empty() {
            found.push(Piece::Text(std::mem::take(&mut text)));
        }
        found.push(Piece::Value(placeholder));
        rest = &tail[close + 1..];
    }
    text.push_str(rest);
    if !text.is_empty() {
        found.push(Piece::Text(text));
    }

    // Only the template's own text is checked: values are made plain when they are filled in.
    let bad = found.iter().enumerate().any(|(at, piece)| match piece {
        Piece::Text(text) => {
            (at == 0 && text.trim_start().starts_with(HIDDEN_PREFIX))
                || text.contains(FORBIDDEN)
                || text.contains(char::is_control)
        }
        Piece::Value(_) => false,
    });
    if bad {
        return Err(TemplateError::BadFolder(name.to_string()));
    }

    Ok(found)
}

/// A value as part of a folder name: `12/A` becomes `12-A`, and nothing is hidden.
fn plain(value: &str) -> String {
    let name: String = value.chars().filter(|c| !c.is_control()).collect();

    name.replace(FORBIDDEN, REPLACEMENT)
        .trim_start_matches([HIDDEN_PREFIX, ' '])
        .to_string()
}

/// Windows drops spaces and dots at the end of a name: so does the template, everywhere.
fn trimmed(name: &str) -> &str {
    name.trim_start().trim_end_matches([' ', '.'])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name that would hide the folder once its space is gone.
    #[test]
    fn a_value_never_hides_a_folder() {
        let template = FolderTemplate::parse("{quelle}").unwrap();

        for name in [" .git", ". .git", ".git"] {
            let folder = template.folder(&|_| Some(name.to_string())).unwrap();
            assert_eq!(folder, "git", "{name:?}");
        }
    }
}
