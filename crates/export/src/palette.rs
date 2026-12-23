//! Kante's colours, parsed once from the embedded `palette.json`
//! (`scripts/sync-kante.sh` copies it from Kante unchanged).

use std::collections::HashMap;
use std::sync::OnceLock;

use klappe_model::RevisionColor;
use serde_json::Value;

use crate::error::ExportError;

const PALETTE_JSON: &str = include_str!("../kante/palette.json");

/// Print uses `Light` (Kante's "Leinen"); `Dark` is the screen palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// `#rrggbb`, as SVG wants it.
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// 0..1 per channel, as PDF wants it.
    pub fn unit(self) -> [f64; 3] {
        [self.r, self.g, self.b].map(|c| f64::from(c) / f64::from(u8::MAX))
    }

    /// `share` of this colour over `ground`: 1 keeps it, 0 is the ground.
    pub fn faded(self, ground: Rgb, share: f64) -> Rgb {
        let share = share.clamp(0.0, 1.0);
        let channel = |from: u8, to: u8| {
            (f64::from(from) * share + f64::from(to) * (1.0 - share)).round() as u8
        };

        Rgb {
            r: channel(self.r, ground.r),
            g: channel(self.g, ground.g),
            b: channel(self.b, ground.b),
        }
    }

    fn parse(text: &str) -> Option<Rgb> {
        let digits = text.strip_prefix('#').filter(|d| d.len() == 6)?;
        let channel = |i: usize| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok();

        Some(Rgb {
            r: channel(0)?,
            g: channel(2)?,
            b: channel(4)?,
        })
    }
}

#[derive(Debug)]
pub(crate) struct Palette {
    /// The page.
    pub paper: Rgb,
    /// Walls, text, outlines.
    pub foreground: Rgb,
    /// Quiet outlines (set objects, frame).
    pub muted: Rgb,
    /// Set object fill.
    pub surface: Rgb,
    semantic: HashMap<String, Rgb>,
}

impl Palette {
    pub fn semantic(&self, name: &str) -> Result<Rgb, ExportError> {
        self.semantic
            .get(name)
            .copied()
            .ok_or_else(|| ExportError::Palette(format!("no semantic colour {name}")))
    }
}

/// The tones a screenplay highlights speeches with (K-15), in the order they are given out:
/// light ones, black text reads well on them. From the light strip colours (yellow, blue,
/// green) and the exposure scale (pink).
const HIGHLIGHTS: [(&[&str], &str); 4] = [
    (&["strip", "light"], "ext-day"),
    (&["strip", "light"], "int-night"),
    (&["strip", "light"], "ext-night"),
    (&["exposure"], "pink"),
];

/// The colour of the `nth` highlighted figure, from the first again when they run out; `None`
/// only for a palette that lacks one.
pub(crate) fn highlight(nth: usize) -> Option<[u8; 3]> {
    highlight_once(nth.checked_rem(highlights().len())?)
}

/// The `nth` tone, `None` past the last.
pub(crate) fn highlight_once(nth: usize) -> Option<[u8; 3]> {
    let tone = highlights().get(nth)?;

    Some([tone.r, tone.g, tone.b])
}

/// The colour of a revision on paper (K-52), from Kante's `revision` group: the readings for
/// dark screens, as they are the colours of the papers themselves;
/// `None` only for a palette that lacks it.
pub(crate) fn revision(color: RevisionColor) -> Option<[u8; 3]> {
    static ROOT: OnceLock<Value> = OnceLock::new();

    // White comes back after the ninth: only its light reading, a grey, shows on paper.
    let reading = match color {
        RevisionColor::White => "light",
        _ => "dark",
    };
    let root = ROOT.get_or_init(|| serde_json::from_str(PALETTE_JSON).unwrap_or_default());
    let text = root
        .get("revision")?
        .get(reading)?
        .get(color.name())?
        .as_str()?;
    let tone = Rgb::parse(text)?;

    Some([tone.r, tone.g, tone.b])
}

fn highlights() -> &'static [Rgb] {
    static TONES: OnceLock<Vec<Rgb>> = OnceLock::new();

    TONES.get_or_init(|| highlight_tones(PALETTE_JSON))
}

fn highlight_tones(json: &str) -> Vec<Rgb> {
    let root: Value = serde_json::from_str(json).unwrap_or_default();
    let tone = |(path, key): &(&[&str], &str)| {
        let group = path.iter().try_fold(&root, |v, name| v.get(name))?;

        group.get(key).and_then(Value::as_str).and_then(Rgb::parse)
    };

    HIGHLIGHTS.iter().filter_map(tone).collect()
}

#[derive(Debug)]
struct Palettes {
    light: Palette,
    dark: Palette,
}

static PALETTES: OnceLock<Result<Palettes, String>> = OnceLock::new();

pub(crate) fn palette(theme: Theme) -> Result<&'static Palette, ExportError> {
    let parsed = PALETTES.get_or_init(|| parse_all(PALETTE_JSON));
    let palettes = parsed
        .as_ref()
        .map_err(|e| ExportError::Palette(e.clone()))?;

    Ok(match theme {
        Theme::Light => &palettes.light,
        Theme::Dark => &palettes.dark,
    })
}

fn parse_all(json: &str) -> Result<Palettes, String> {
    let root: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let light = root.get("light").ok_or("no light palette")?;

    Ok(Palettes {
        light: parse_one(light, ToneKind::Flat)?,
        dark: parse_one(&root, ToneKind::Bright)?,
    })
}

/// Light colours are plain strings; dark ones come as bright/neutral/faded.
#[derive(Clone, Copy)]
enum ToneKind {
    Flat,
    Bright,
}

fn parse_one(v: &Value, kind: ToneKind) -> Result<Palette, String> {
    let colour = |group: &str, key: &str| -> Result<Rgb, String> {
        v.get(group)
            .and_then(|g| g.get(key))
            .and_then(Value::as_str)
            .and_then(Rgb::parse)
            .ok_or_else(|| format!("bad colour {group}.{key}"))
    };

    let mut semantic = HashMap::new();
    let table = v
        .get("semantic")
        .and_then(Value::as_object)
        .ok_or("no semantic colours")?;
    for (name, tones) in table {
        let text = match kind {
            ToneKind::Flat => tones.as_str(),
            ToneKind::Bright => tones.get("bright").and_then(Value::as_str),
        };
        // Entries like "blue-hover" are not hues; skip what does not parse.
        if let Some(rgb) = text.and_then(Rgb::parse) {
            semantic.insert(name.clone(), rgb);
        }
    }

    Ok(Palette {
        paper: colour("backgrounds", "bg-panel")?,
        foreground: colour("foregrounds", "fg0")?,
        muted: colour("foregrounds", "fg3")?,
        surface: colour("backgrounds", "bg2")?,
        semantic,
    })
}
