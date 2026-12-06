//! Folder template: where a card file lands below a target.
//!
//! `{datum}/{karte}/{pfad}` + `A001/clip.mov` modified 2026-12-06
//! becomes `2026-12-06/CARD/A001/clip.mov`.

use crate::error::AbzugError;
use std::path::{Component, Path, PathBuf};

/// The template when none is given.
pub const DEFAULT: &str = "{karte}/{pfad}";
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
}

/// Splits on `/` and `\` (a folder separator on Windows), drops empty and `.` parts, refuses
/// `..` and absolute paths (a leading separator or a drive such as `C:`). A colon elsewhere is
/// part of a name (on Linux and macOS; on Windows a part with a drive is refused).
fn relative_path(text: &str) -> Result<PathBuf, AbzugError> {
    let bad = |why: &str| AbzugError::Template(format!("{why}: {text}"));
    let drive = text.as_bytes().get(1) == Some(&b':')
        && text.as_bytes().first().is_some_and(u8::is_ascii_alphabetic);
    if text.starts_with(SEPARATOR) || text.starts_with('\\') || drive {
        return Err(bad("absolute path"));
    }
    let mut out = PathBuf::new();
    let parts = text.split([SEPARATOR, '\\']);
    for part in parts.filter(|p| !p.is_empty() && *p != ".") {
        if part == ".." {
            return Err(bad("`..` in path"));
        }
        // On Windows `B:1` is a drive and would replace the path pushed so far.
        let plain = Path::new(part)
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
        if !plain {
            return Err(bad("absolute part in path"));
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
        let t = Template::parse(DEFAULT).unwrap();
        assert_eq!(
            t.render(&facts("A001")).unwrap(),
            PathBuf::from("CARD/A001/clip.mov")
        );
    }

    #[test]
    fn empty_pfad_collapses() {
        let t = Template::parse(DEFAULT).unwrap();
        assert_eq!(
            t.render(&facts("")).unwrap(),
            PathBuf::from("CARD/clip.mov")
        );
    }

    #[test]
    fn datum_template() {
        let t = Template::parse("{datum}/{karte}/{pfad}").unwrap();
        assert_eq!(
            t.render(&facts("A")).unwrap(),
            PathBuf::from("2026-12-06/CARD/A/clip.mov")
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

    /// `..` behind a backslash climbs out of the target on Windows.
    #[test]
    fn rejects_dotdot_behind_a_backslash() {
        let t = Template::parse("{karte}/{pfad}").unwrap();
        let mut f = facts("A");
        f.karte = "..\\..\\x".into();
        assert!(t.render(&f).is_err());
    }

    /// A colon is a letter of a file name on Linux; only a drive at the start is absolute.
    #[test]
    fn a_colon_in_a_name_is_kept() {
        let t = Template::parse("{karte}/{pfad}").unwrap();
        let mut f = facts("A");
        f.datei = "Take 3: alt.wav".into();
        assert_eq!(
            t.render(&f).unwrap(),
            PathBuf::from("CARD/A/Take 3: alt.wav")
        );
        assert!(Template::parse("C:/{pfad}")
            .unwrap()
            .render(&facts("A"))
            .is_err());
    }

    #[test]
    fn rejects_unknown_placeholder() {
        assert!(Template::parse("{nope}").is_err());
        assert!(Template::parse("{karte").is_err());
    }
}
