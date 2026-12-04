//! The timeline and the links of the script lines.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TrackKind {
    Cut,
    Figure,
    /// A set object with a way (LH-24).
    Object,
    Camera,
    Light,
}

/// One lane of the timeline (design B: cut order, figures, objects with a way, cameras,
/// lights).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Track {
    pub kind: TrackKind,
    /// Character, object, camera or light id; `cut` for the cut order.
    pub id: String,
    pub name: String,
    /// Kante label colour (`KanteStyle.labels`), `""` for text colour.
    pub label: String,
    pub shown: bool,
    /// Number of the cut order's lane, from 1; `None` for the other tracks.
    pub lane: Option<usize>,
    /// Name of the layer whose lock keeps the track from being dragged.
    pub layer: &'static str,
    /// The track of the selected element; the window sets it, the session does not know the
    /// selection.
    pub selected: bool,
    pub segments: Vec<Segment>,
    pub markers: Vec<Marker>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Segment {
    pub from_s: f64,
    pub to_s: f64,
    pub text: String,
    /// Shot id for cut segments, else empty.
    pub key: String,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Marker {
    pub at_s: f64,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LinkKind {
    Mark,
    Shot,
}

impl LinkKind {
    /// The kind a surface names by the word its chip carried (`mark`, `shot`); the same serde
    /// name both ways, so a new kind needs no second list.
    pub fn parse(word: &str) -> Option<LinkKind> {
        serde_json::from_value(serde_json::Value::String(word.to_owned())).ok()
    }
}

/// A link of a script line, shown as a chip beside it ("E · M2", "12.3").
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chip {
    pub kind: LinkKind,
    pub text: String,
    /// Character id (marks) or shot id (shots).
    pub target: String,
    pub label: String,
    /// The mark's place in its track (0-based); 0 for a shot.
    pub index: usize,
    /// When it happens: the mark's arrival or the shot's start.
    pub at_s: f64,
}

/// One element of the current scene's script with its links.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScriptLine {
    /// Index within the scene, as `ScriptLink::element`.
    pub index: usize,
    /// `action`, `character`, `parenthetical`, `dialogue`, `transition` or `other`.
    pub kind: &'static str,
    pub text: String,
    pub chips: Vec<Chip>,
    /// The line the playback is at: the last linked line whose time has come.
    pub current: bool,
    /// Id of the character a cue names (D-08); empty for any other line.
    pub character: String,
}

/// The links of the project to the scenes of the book, by each scene's place among the
/// headings (0 is the first heading).
#[derive(Debug, Default)]
pub struct BookLinks {
    pub(crate) scenes: HashMap<usize, SceneLinks>,
    /// Every heading of the text the links were read from, also those without a scene.
    pub(crate) headings: Vec<crate::session::HeadingKey>,
}

/// What one scene of the book is linked to.
#[derive(Debug, Default)]
pub struct SceneLinks {
    /// Shots and figures of its first plan; `None` without a plan.
    pub counts: Option<(usize, usize)>,
    /// The chips of its elements, by index within the scene (`ScriptLine::index`).
    pub(crate) chips: HashMap<usize, Vec<Chip>>,
}

impl SceneLinks {
    /// The shots and marks linked to the element at this index of the scene.
    pub fn chips(&self, index: usize) -> &[Chip] {
        self.chips.get(&index).map_or(&[], Vec::as_slice)
    }
}
