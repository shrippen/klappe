//! Folder template: where a card file lands below a target.
//!
//! `{datum}/{karte}/{pfad}` + `A001/clip.mov` modified 2026-12-06
//! becomes `2026-12-06/CARD/A001/clip.mov`.

use crate::error::AbzugError;
use std::path::PathBuf;

const DEFAULT: &str = "{karte}/{pfad}";
const SEPARATOR: char = '/';

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Lit(String),
    Datum,
    Karte,
    Pfad,
    Datei,
}

/// What a template fills in for one file.
#[derive(Debug, Clone)]
pub struct FileFacts {
    /// Local modification date, YYYY-MM-DD.
    pub datum: String,
    /// Card label.
    pub karte: String,
    /// The file's folder on the card, `/`-separated, may be empty.
    pub pfad: String,
    pub datei: String,
}

/// A parsed folder template.
#[derive(Debug, Clone)]
pub struct Template {
    parts: Vec<Part>,
}

impl Template {
    /// The default template `{karte}/{pfad}`.
    pub fn standard() -> Self {
        Self::parse(DEFAULT).unwrap_or(Self { parts: Vec::new() })
    }

    /// Parses `text`; appends `{datei}` when it has none.
    pub fn parse(text: &str) -> Result<Self, AbzugError> {
        let mut parts = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            if open > 0 {
                parts.push(Part::Lit(rest[..open].to_string()));
            }
            let after = &rest[open..];
            let Some(close) = after.find('}') else {
                return Err(AbzugError::Template(format!("unclosed `{{` in {text}")));
            };
            parts.push(match &after[..=close] {
                "{datum}" => Part::Datum,
                "{karte}" => Part::Karte,
                "{pfad}" => Part::Pfad,
                "{datei}" => Part::Datei,
                other => {
                    return Err(AbzugError::Template(format!("unknown placeholder {other}")));
                }
            });
            rest = &after[close + 1..];
        }
        if !rest.is_empty() {
            parts.push(Part::Lit(rest.to_string()));
        }
        if !parts.contains(&Part::Datei) {
            // The file name always ends the path, so a template of folders alone works.
            if !matches!(parts.last(), Some(Part::Lit(l)) if l.ends_with(SEPARATOR)) {
                parts.push(Part::Lit(SEPARATOR.to_string()));
            }
            parts.push(Part::Datei);
        }
        Ok(Self { parts })
    }

    fn fill(part: &Part, facts: &FileFacts) -> String {
        match part {
            Part::Lit(text) => text.clone(),
            Part::Datum => facts.datum.clone(),
            Part::Karte => facts.karte.clone(),
            Part::Pfad => facts.pfad.clone(),
            Part::Datei => facts.datei.clone(),
        }
    }

    /// The file's relative path below a target; rejects `..` and absolute results.
    pub fn render(&self, facts: &FileFacts) -> Result<PathBuf, AbzugError> {
        let text: String = self.parts.iter().map(|p| Self::fill(p, facts)).collect();
        relative_path(&text)
    }

    /// The folder all of a card's files share below a target: the template up to the
    /// first `{pfad}` or `{datei}`, minus a partial last folder. Holds the manifest.
    pub fn card_root(&self, facts: &FileFacts) -> Result<PathBuf, AbzugError> {
        let mut head = String::new();
        for part in &self.parts {
            if matches!(part, Part::Pfad | Part::Datei) {
                break;
            }
            head.push_str(&Self::fill(part, facts));
        }
        let Some(cut) = head.rfind(SEPARATOR) else {
            return Ok(PathBuf::new());
        };
        head.truncate(cut);
        if head.is_empty() {
            return Ok(PathBuf::new());
        }
        relative_path(&head)
    }
}

/// Splits on `/`, drops empty and `.` parts, refuses `..` and absolute paths.
fn relative_path(text: &str) -> Result<PathBuf, AbzugError> {
    let bad = |why: &str| AbzugError::Template(format!("{why}: {text}"));
    if text.starts_with(SEPARATOR) || text.starts_with('\\') || text.contains(':') {
        return Err(bad("absolute path"));
    }
    let mut out = PathBuf::new();
    for part in text.split(SEPARATOR).filter(|p| !p.is_empty() && *p != ".") {
        if part == ".." {
            return Err(bad("`..` in path"));
        }
        out.push(part);
    }
    if out.as_os_str().is_empty() {
        return Err(bad("empty path"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(pfad: &str) -> FileFacts {
        FileFacts {
            datum: "2026-12-06".into(),
            karte: "CARD".into(),
            pfad: pfad.into(),
            datei: "clip.mov".into(),
        }
    }

    #[test]
    fn default_template() {
        let t = Template::standard();
        assert_eq!(
            t.render(&facts("A001")).unwrap(),
            PathBuf::from("CARD/A001/clip.mov")
        );
    }

    #[test]
    fn empty_pfad_collapses() {
        let t = Template::standard();
        assert_eq!(
            t.render(&facts("")).unwrap(),
            PathBuf::from("CARD/clip.mov")
        );
    }

    #[test]
    fn datum_template_and_root() {
        let t = Template::parse("{datum}/{karte}/{pfad}").unwrap();
        assert_eq!(
            t.render(&facts("A")).unwrap(),
            PathBuf::from("2026-12-06/CARD/A/clip.mov")
        );
        assert_eq!(
            t.card_root(&facts("A")).unwrap(),
            PathBuf::from("2026-12-06/CARD")
        );
    }

    #[test]
    fn explicit_datei() {
        let t = Template::parse("{karte}/{datei}").unwrap();
        assert_eq!(
            t.render(&facts("A")).unwrap(),
            PathBuf::from("CARD/clip.mov")
        );
    }

    #[test]
    fn root_is_empty_without_folder() {
        let t = Template::parse("{karte}_{pfad}").unwrap();
        assert_eq!(t.card_root(&facts("A")).unwrap(), PathBuf::new());
    }

    #[test]
    fn rejects_dotdot_and_absolute() {
        let t = Template::parse("{karte}/{pfad}").unwrap();
        let mut f = facts("A");
        f.karte = "..".into();
        assert!(t.render(&f).is_err());
        let abs = Template::parse("/etc/{pfad}").unwrap();
        assert!(abs.render(&facts("A")).is_err());
        let up = Template::parse("../{karte}").unwrap();
        assert!(up.render(&facts("A")).is_err());
    }

    #[test]
    fn rejects_unknown_placeholder() {
        assert!(Template::parse("{nope}").is_err());
        assert!(Template::parse("{karte").is_err());
    }
}
