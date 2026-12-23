use serde::{Deserialize, Deserializer, Serialize};

/// The language of the project (DN-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptLanguage {
    De,
    En,
}

impl ScriptLanguage {
    pub const ALL: [ScriptLanguage; 2] = [ScriptLanguage::De, ScriptLanguage::En];

    pub fn name(self) -> &'static str {
        match self {
            ScriptLanguage::De => "de",
            ScriptLanguage::En => "en",
        }
    }

    /// The language `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.name() == name)
    }
}

/// The paper the screenplay is paged for (F-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum ScriptPaper {
    #[default]
    A4,
    Letter,
}

impl ScriptPaper {
    pub const ALL: [ScriptPaper; 2] = [ScriptPaper::A4, ScriptPaper::Letter];

    /// The paper `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            ScriptPaper::A4 => "a4",
            ScriptPaper::Letter => "letter",
        }
    }
}

impl From<String> for ScriptPaper {
    /// Any other text is A4, as for the plan's paper.
    fn from(name: String) -> Self {
        match name.as_str() {
            "letter" => ScriptPaper::Letter,
            _ => ScriptPaper::A4,
        }
    }
}

impl From<ScriptPaper> for String {
    fn from(paper: ScriptPaper) -> Self {
        paper.name().to_owned()
    }
}

/// Which words mark a dialogue broken over a page (F-04): `(MORE)` and `(CONT'D)` or
/// `(WEITER)` and `(FORTS.)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum ScriptWords {
    /// The words of the project's language.
    #[default]
    Local,
    /// `(MORE)` and `(CONT'D)`, also in a German project.
    International,
}

impl ScriptWords {
    pub const ALL: [ScriptWords; 2] = [ScriptWords::Local, ScriptWords::International];

    pub fn name(self) -> &'static str {
        match self {
            ScriptWords::Local => "local",
            ScriptWords::International => "international",
        }
    }
}

impl From<String> for ScriptWords {
    /// Any other text is the words of the language.
    fn from(name: String) -> Self {
        match name.as_str() {
            "international" => ScriptWords::International,
            _ => ScriptWords::Local,
        }
    }
}

impl From<ScriptWords> for String {
    fn from(words: ScriptWords) -> Self {
        words.name().to_owned()
    }
}

/// Whether a line may run past its width to keep the last word of a paragraph from standing
/// alone on a row (K-41).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum LineSlack {
    #[default]
    Off,
    On,
}

impl LineSlack {
    pub const ALL: [LineSlack; 2] = [LineSlack::Off, LineSlack::On];

    pub fn name(self) -> &'static str {
        match self {
            LineSlack::Off => "off",
            LineSlack::On => "on",
        }
    }
}

impl From<String> for LineSlack {
    /// Any other text is off: the norm width holds unless asked.
    fn from(name: String) -> Self {
        match name.as_str() {
            "on" => LineSlack::On,
            _ => LineSlack::Off,
        }
    }
}

impl From<LineSlack> for String {
    fn from(slack: LineSlack) -> Self {
        slack.name().to_owned()
    }
}

fn is_slack_off(slack: &LineSlack) -> bool {
    *slack == LineSlack::Off
}

/// Whether a scene that runs over a page break is marked at both pages: `(CONTINUED)` below
/// and `CONTINUED:` above (K-40).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum SceneContinued {
    #[default]
    On,
    Off,
}

impl SceneContinued {
    pub const ALL: [SceneContinued; 2] = [SceneContinued::On, SceneContinued::Off];

    pub fn name(self) -> &'static str {
        match self {
            SceneContinued::On => "on",
            SceneContinued::Off => "off",
        }
    }
}

impl From<String> for SceneContinued {
    /// Any other text is on, as a missing one is.
    fn from(name: String) -> Self {
        match name.as_str() {
            "off" => SceneContinued::Off,
            _ => SceneContinued::On,
        }
    }
}

impl From<SceneContinued> for String {
    fn from(continued: SceneContinued) -> Self {
        continued.name().to_owned()
    }
}

fn is_continued_on(continued: &SceneContinued) -> bool {
    *continued == SceneContinued::On
}

/// A language that is not `de` or `en` counts as not chosen.
fn lenient_language<'de, D: Deserializer<'de>>(d: D) -> Result<Option<ScriptLanguage>, D::Error> {
    let name = Option::<String>::deserialize(d)?;

    Ok(name.and_then(|n| ScriptLanguage::from_name(&n)))
}

fn write_language<S: serde::Serializer>(
    language: &Option<ScriptLanguage>,
    s: S,
) -> Result<S::Ok, S::Error> {
    language.map(ScriptLanguage::name).serialize(s)
}

/// Who sets the scene numbers (DB-33): Klappe follows the book, or the numbers stay as they
/// are and only new scenes get one (12A). A project without the key is locked, so a script
/// from before the setting is never renumbered unasked; a new project says `automatic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum SceneNumbering {
    /// Sequential from the first number; changes with the book.
    Automatic,
    /// No number changes; a new scene is numbered between its neighbours, a struck one stays
    /// as "OMITTED".
    #[default]
    Locked,
}

impl SceneNumbering {
    pub const ALL: [SceneNumbering; 2] = [SceneNumbering::Automatic, SceneNumbering::Locked];

    pub fn name(self) -> &'static str {
        match self {
            SceneNumbering::Automatic => "automatic",
            SceneNumbering::Locked => "locked",
        }
    }
}

impl From<String> for SceneNumbering {
    /// Any other text is locked: a number is never changed on a guess.
    fn from(name: String) -> Self {
        match name.as_str() {
            "automatic" => SceneNumbering::Automatic,
            _ => SceneNumbering::Locked,
        }
    }
}

impl From<SceneNumbering> for String {
    fn from(numbers: SceneNumbering) -> Self {
        numbers.name().to_owned()
    }
}

/// The number the first scene gets while numbers are automatic.
const DEFAULT_FIRST_SCENE: u32 = 1;

fn default_first_scene() -> u32 {
    DEFAULT_FIRST_SCENE
}

fn is_default_numbering(numbering: &SceneNumbering) -> bool {
    *numbering == SceneNumbering::default()
}

fn is_default_first(first: &u32) -> bool {
    *first == DEFAULT_FIRST_SCENE
}

/// How the screenplay is paged and printed; `[script]` in `projekt.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptSetup {
    /// The project's language; `None` until chosen: the surface's language then decides.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lenient_language",
        serialize_with = "write_language"
    )]
    pub language: Option<ScriptLanguage>,
    /// The words at a page break; the language's own unless chosen otherwise.
    #[serde(default, skip_serializing_if = "is_local")]
    pub words: ScriptWords,
    #[serde(default)]
    pub paper: ScriptPaper,
    /// `(CONT'D)` also when a character speaks again after action (DB-31).
    #[serde(default)]
    pub contd_after_action: bool,
    /// A row may run two characters over its width for a last word (K-41).
    #[serde(default, skip_serializing_if = "is_slack_off")]
    pub line_slack: LineSlack,
    /// Who sets the scene numbers (DB-33).
    #[serde(default, skip_serializing_if = "is_default_numbering")]
    pub scene_numbering: SceneNumbering,
    /// The number of the first scene while they are automatic.
    #[serde(
        default = "default_first_scene",
        skip_serializing_if = "is_default_first"
    )]
    pub first_scene: u32,
    /// Scenes over a page break are marked (K-40).
    #[serde(default, skip_serializing_if = "is_continued_on")]
    pub scene_continued: SceneContinued,
}

impl Default for ScriptSetup {
    fn default() -> Self {
        Self {
            language: None,
            words: ScriptWords::default(),
            paper: ScriptPaper::default(),
            contd_after_action: false,
            line_slack: LineSlack::Off,
            scene_numbering: SceneNumbering::default(),
            first_scene: DEFAULT_FIRST_SCENE,
            scene_continued: SceneContinued::On,
        }
    }
}

fn is_local(words: &ScriptWords) -> bool {
    *words == ScriptWords::Local
}
