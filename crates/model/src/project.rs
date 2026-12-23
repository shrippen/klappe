use serde::{Deserialize, Serialize};

use crate::autocorrect::Autocorrect;
use crate::blocked::Blocked;
use crate::breakdown::{Element, Look, Sheet, Strand};
use crate::format_checks::FormatChecks;
use crate::library::LibraryItem;
use crate::page_lines::PageLines;
use crate::paper::PaperSetup;
use crate::place::capitals;
use crate::plan::FloorPlan;
use crate::register::{BookState, Kind, Print, SceneKey};
use crate::role_profile::RoleProfile;
use crate::saved_view::SavedView;
use crate::schedule::{LineTemplate, Schedule};
use crate::script_setup::ScriptSetup;
use crate::set::SetPlan;
use crate::shot::Numbering;
use crate::site::{Site, SunTime};
use crate::team::Team;
use crate::template::Template;
use crate::vfx::VfxPoint;
use crate::word_lists::WordLists;

/// One film: everything every module works on.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub title: String,
    pub characters: Vec<Character>,
    /// Cues of the book that are no character (`ALLE`, `STIMME`), so they are not asked
    /// about again (DB-50).
    pub not_figures: Vec<String>,
    pub locations: Vec<Location>,
    pub scenes: Vec<Scene>,
    /// The project's own objects (LH-12), next to the built-in library.
    pub library: Vec<LibraryItem>,
    /// The project's own templates (LH-07), next to the built-in ones.
    pub templates: Vec<Template>,
    /// The saved views of the plan (LH-119).
    pub views: Vec<SavedView>,
    /// The breakdown's elements (DB-60); a scene's sheet names them by id.
    pub elements: Vec<Element>,
    /// The persons, the casting and the contacts.
    pub team: Team,
    /// The characters' looks (DB-60); a scene's sheet names them by id.
    pub looks: Vec<Look>,
    /// The threads of the story (K-43) in the order they are shown; a sheet names them by id.
    pub strands: Vec<Strand>,
    /// The versions of the shooting schedule, sorted by id.
    pub schedules: Vec<Schedule>,
    /// The id of the version call sheets and reports take. One place, so that there are
    /// never two; an id no version has means none is active.
    pub active_schedule: Option<String>,
    /// The schedule's free lines kept to insert again, in the order they were kept.
    pub line_templates: Vec<LineTemplate>,
    /// The sheet the plan was last exported on; the export dialog starts from it.
    pub paper: PaperSetup,
    /// How the shots are numbered (LH-76).
    pub numbering: Numbering,
    /// How the screenplay is paged and printed (DB-30, DB-31).
    pub script: ScriptSetup,
    /// Which format checks run (K-23).
    pub format_checks: FormatChecks,
    /// What typing in the screenplay corrects (K-25).
    pub autocorrect: Autocorrect,
    /// The project's own words for suggestions and headings (K-24).
    pub words: WordLists,
    /// The project's own VFX checklist (LH-125); `None` is the standard list, which is not
    /// copied into the project until the project changes it.
    pub vfx: Option<Vec<VfxPoint>>,
    /// The running head and foot of the screenplay PDF (K-38).
    pub page_lines: PageLines,
}

impl Project {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            characters: Vec::new(),
            not_figures: Vec::new(),
            locations: Vec::new(),
            scenes: Vec::new(),
            library: Vec::new(),
            templates: Vec::new(),
            views: Vec::new(),
            elements: Vec::new(),
            team: Team::default(),
            looks: Vec::new(),
            strands: Vec::new(),
            schedules: Vec::new(),
            active_schedule: None,
            line_templates: Vec::new(),
            paper: PaperSetup::default(),
            numbering: Numbering::default(),
            script: ScriptSetup::default(),
            format_checks: FormatChecks::default(),
            autocorrect: Autocorrect::default(),
            words: WordLists::default(),
            vfx: None,
            page_lines: PageLines::default(),
        }
    }

    /// Whether the cue is settled: a character is called so, or it was marked as no figure.
    pub fn knows_cue(&self, cue: &str) -> bool {
        self.characters.iter().any(|c| c.is_called(cue))
            || self.not_figures.iter().any(|n| same_character_name(n, cue))
    }

    pub fn character(&self, id: &str) -> Option<&Character> {
        self.characters.iter().find(|c| c.id == id)
    }

    pub fn location(&self, id: &str) -> Option<&Location> {
        self.locations.iter().find(|l| l.id == id)
    }

    pub fn scene(&self, id: &str) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == id)
    }
}

/// A role in the script, project-wide (LH-03).
///
/// The default is for tests; code that makes one names every field, so that a new one is not
/// forgotten.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Character {
    /// Stable id, e.g. `elisabeth`; names may change, ids do not.
    pub id: String,
    pub name: String,
    /// Short label drawn in the figure, e.g. `E`.
    pub short: String,
    pub color: FigureColor,
    /// How many people the character stands for (LH-23): a group such as the guests moves
    /// as one figure. `None` is a single person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u32>,
    /// Diameter of the body on the plan in metres (LH-25): a child, a horse, a carriage.
    /// `None` is the standard figure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_m: Option<f64>,
    /// Other names the book calls the character by (DB-50), e.g. `LIESL` for `Elisabeth`;
    /// the answers to an unknown cue. Not the name: renaming keeps them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// What a casting reads about the role (K-60). Last: TOML writes a table after the keys.
    #[serde(default, skip_serializing_if = "RoleProfile::is_empty")]
    pub profile: RoleProfile,
}

/// Whether two names are the same character name: compared as the cues over the lines are,
/// in capitals (`ß` and `ẞ` agree with `SS`), so two characters of one name would merge their
/// cues.
pub fn same_character_name(a: &str, b: &str) -> bool {
    character_key(a) == character_key(b)
}

/// The name as `same_character_name` compares it: equal keys are the same name, so a set of
/// keys finds a name at once.
pub fn character_key(name: &str) -> String {
    capitals(name.trim())
}

/// A group has two to 999 people; one person is a figure, more would not fit the label.
pub const MIN_GROUP: u32 = 2;
pub const MAX_GROUP: u32 = 999;

/// A figure is between 10 cm (a cat) and 20 m (a float) across.
pub const MIN_FIGURE_M: f64 = 0.1;
pub const MAX_FIGURE_M: f64 = 20.0;

/// Whether `size_m` is a diameter a figure may have; also excludes NaN.
pub fn is_figure_size_m(size_m: f64) -> bool {
    (MIN_FIGURE_M..=MAX_FIGURE_M).contains(&size_m)
}

impl Character {
    /// Whether the book's cue `cue` names this character: by its name or an alias.
    pub fn is_called(&self, cue: &str) -> bool {
        same_character_name(&self.name, cue)
            || self.aliases.iter().any(|a| same_character_name(a, cue))
    }

    /// The name with the head count of a group: `Gäste (12)`.
    pub fn title(&self) -> String {
        match self.group {
            Some(count) => format!("{} ({count})", self.name),
            None => self.name.clone(),
        }
    }
}

/// The colour a figure is drawn in. A role, not a hex value: one of Kante's label colours
/// (`KanteStyle.labels`), so both themes stay readable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FigureColor {
    #[default]
    Purple,
    Blue,
    Green,
    Yellow,
    Orange,
    Red,
    Cyan,
}

impl FigureColor {
    /// Every colour, in Kante's order of labels (the order the tool bar and forms offer).
    pub const ALL: [FigureColor; 7] = [
        FigureColor::Red,
        FigureColor::Orange,
        FigureColor::Yellow,
        FigureColor::Green,
        FigureColor::Cyan,
        FigureColor::Blue,
        FigureColor::Purple,
    ];

    /// The name the file format uses, e.g. `purple`; also Kante's label name.
    pub fn name(self) -> &'static str {
        match self {
            FigureColor::Purple => "purple",
            FigureColor::Blue => "blue",
            FigureColor::Green => "green",
            FigureColor::Yellow => "yellow",
            FigureColor::Orange => "orange",
            FigureColor::Red => "red",
            FigureColor::Cyan => "cyan",
        }
    }

    /// The colour `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }
}

/// A place with a set: the Sängersaal, the castle yard (LH-02).
///
/// The default is for tests; code that makes one names every field, so that a new one is not
/// forgotten.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Location {
    pub id: String,
    pub name: String,
    /// What the production notes down about it (K-61, D-80).
    #[serde(flatten)]
    pub profile: LocationProfile,
    /// Its photos in the order shown: files of the project's `fotos/`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photos: Vec<String>,
    /// When it cannot be had (N-51).
    #[serde(default, rename = "sperrzeit", skip_serializing_if = "Vec::is_empty")]
    pub blocked: Vec<Blocked>,
    /// Where it lies and how the plan is turned to the compass (LH-52); `None` without sun.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<Site>,
    #[serde(default)]
    pub set: SetPlan,
}

/// The profile of a shooting location: every field is optional and left out of the file when
/// empty. Phone and mail of the contact stay in `kontakte.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LocationProfile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<LocationKind>,
    /// May run over several lines.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub address: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The id of the person of the team to ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<String>,
}

/// A built set in a studio, or a place found as it is (`Motiv`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LocationKind {
    Studio,
    Motive,
}

impl LocationKind {
    pub const ALL: [LocationKind; 2] = [LocationKind::Studio, LocationKind::Motive];

    /// The name the file format uses; also the end of the text key `locationKind.<name>`.
    pub fn name(self) -> &'static str {
        match self {
            LocationKind::Studio => "studio",
            LocationKind::Motive => "motive",
        }
    }
}

/// An entry of the register of what is shot (DATENMODELL §3): a scene of the script at one
/// location (LH-01), or a content item (`kind`). Floor plans and shots hang on its id.
///
/// The project folder keeps the register (id, kind, number, heading, state, prints) in
/// `szenen.toml` and the rest in `szenen/<id>.json` (FORMAT.md).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    /// Random and stable; never made from the number.
    pub id: String,
    pub kind: Kind,
    /// Scene number as in the script, e.g. `12` or `12A`.
    pub number: String,
    /// Scene heading, e.g. `INT. SÄNGERSAAL – TAG`; the title of a content item.
    pub heading: String,
    pub state: BookState,
    /// What the book held of this entry when it was last saved.
    pub prints: Vec<Print>,
    /// Scenes of the book the user said this entry is not, so they are not asked about again.
    pub refused: Vec<SceneKey>,
    /// The shooting location of this scene when it differs from its scripted location's
    /// (DB-51); `None` follows the scripted location.
    pub location: Option<String>,
    /// When it is shot (LH-52); `None` shows no sun.
    pub sun: Option<SunTime>,
    /// What the production notes down for the scene (DB-60).
    pub sheet: Sheet,
    pub plans: Vec<FloorPlan>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Character names compare as cues do: case and outer spaces are style.
    #[test]
    fn character_names_compare_as_cues() {
        assert!(same_character_name("Anna", "ANNA"));
        assert!(same_character_name(" anna ", "Anna"));
        assert!(!same_character_name("Anna", "Anna 2"));
        assert!(same_character_name("WEISS", "Weiß"));
        assert!(same_character_name("WEIẞ", "Weiß"));
    }

    /// `name` is what the file holds, `from_name` reads it back, and `ALL` has no colour twice.
    #[test]
    fn names_are_the_file_names() {
        for color in FigureColor::ALL {
            let json = serde_json::to_string(&color).unwrap();
            assert_eq!(json, format!("\"{}\"", color.name()));
            assert_eq!(FigureColor::from_name(color.name()), Some(color));
        }
        assert_eq!(FigureColor::from_name("magenta"), None);

        let mut names: Vec<_> = FigureColor::ALL.iter().map(|c| c.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), FigureColor::ALL.len());
    }
}
