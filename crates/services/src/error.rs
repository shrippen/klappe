use klappe_store::StoreError;
use thiserror::Error;

use crate::field::Field;
use crate::session::Layer;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error(transparent)]
    Store(klappe_store::StoreError),
    #[error("no scene {0}")]
    NoScene(String),
    /// The entry has no open question, or the scene is none of its candidates.
    #[error("no open decision for scene {0}")]
    NoDecision(String),
    /// The dialog line of a place question is not there.
    #[error("no answer {0} to the place question")]
    NoPlaceAnswer(usize),
    #[error("no plan {0}")]
    NoPlan(String),
    #[error("there is no backup")]
    NoBackup,
    /// The project's folder is not there any more (renamed or moved by another program).
    #[error("{} is gone", .0.display())]
    FolderGone(std::path::PathBuf),
    #[error("no shot {0}")]
    NoShot(String),
    /// What an edit names is no longer in the plan.
    #[error("the element is gone")]
    Gone,
    /// The scene's location is missing, so its set cannot change.
    #[error("no location {0}")]
    NoLocation(String),
    /// The scene is shot nowhere yet (DB-51): neither it nor its scripted location has a
    /// shooting location, so a plan has no set.
    #[error("the scene has no shooting location")]
    NotShot,
    /// A shot needs a camera, and the plan has none.
    #[error("the plan has no camera")]
    NoCamera,
    #[error("every camera letter is taken")]
    NoFreeCamera,
    /// By label and shot number, as the user knows them.
    #[error("camera {camera} is used by shot {shot}")]
    CameraInUse { camera: String, shot: String },
    /// The edit touches a layer the user has locked.
    #[error("the layer {0:?} is locked")]
    Locked(Layer),
    #[error("no character {0}")]
    NoCharacter(String),
    /// The new name of a rename is a cue the book still asks about (DB-50).
    #[error("the book asks about {0}")]
    NameAsked(String),
    /// The new name of a rename is another name of the same character.
    #[error("{0} is another name of the character")]
    NameIsOwnAlias(String),
    /// The new name cannot be written as a cue (`Anna (jung)` reads as `Anna` with an extension).
    #[error("{0} cannot be a cue")]
    NameNotCue(String),
    /// The new name of a rename is the one the character has.
    #[error("the character is called {0} already")]
    NameUnchanged(String),
    #[error("no element {0}")]
    NoElement(String),
    #[error("no person {0}")]
    NoPerson(String),
    /// Another character has the cast number.
    #[error("cast number {0} is taken")]
    CastNumberTaken(u32),
    #[error("no look {0}")]
    NoLook(String),
    /// No version of the shooting schedule has the id.
    #[error("no shooting schedule {0}")]
    NoSchedule(String),
    /// The version has no shooting day of the id.
    #[error("no shooting day {0}")]
    NoDay(String),
    /// Only costume and make-up elements belong to a look; holds the element's name.
    #[error("element {0} is neither costume nor make-up")]
    NotLookElement(String),
    /// Scene numbers are unique within a project.
    #[error("scene number {0} is taken")]
    NumberTaken(String),
    /// A scripted location cannot go while scene headings name it (D-21).
    #[error("{headings} heading(s) name the scripted location")]
    PlaceInUse { headings: usize },
    /// A character cannot go while a plan uses it.
    #[error("character {id} appears in {plans} plan(s)")]
    CharacterInUse { id: String, plans: usize },
    /// No point of that id in the VFX checklist (LH-125).
    #[error("no VFX point {0}")]
    NoVfxPoint(String),
    /// A point cannot go while shots need it.
    #[error("VFX point {id} is needed by {shots} shot(s)")]
    VfxPointInUse { id: String, shots: usize },
    /// Only a point the shot needs can be done.
    #[error("VFX point {0} is not needed by the shot")]
    VfxNotNeeded(String),
    /// A scene keeps at least one plan.
    #[error("{0} is the scene's last plan")]
    LastPlan(String),
    /// An area keeps at least three points.
    #[error("an area needs at least 3 points")]
    FewPoints,
    /// A plan cannot go while it holds shots: they would go with it.
    #[error("plan {id} holds {shots} shot(s)")]
    PlanHasShots { id: String, shots: usize },
    /// Names are unique where they tell entries apart: plans of a scene, versions, elements
    /// of a category, looks of a character, versions of the schedule.
    #[error("name {0} is taken")]
    NameTaken(String),
    /// A version has the camera of its base: only the base's camera is changed.
    #[error("shot {0} is a version: it has the camera of its base")]
    VersionCamera(String),
    /// A new project needs an empty (or missing) folder.
    #[error("{} is not empty", .0.display())]
    NotEmpty(std::path::PathBuf),
    /// There is nothing to pass on: the project has no own objects (or templates, for a
    /// template file).
    #[error("the project has nothing of its own to pass on")]
    EmptyLibrary,
    /// A plan without marks has no frames to write (LH-83).
    #[error("the plan has no marks")]
    NoMarks,
    /// The video was stopped before it was whole (LH-84).
    #[error("the video was stopped")]
    Cancelled,
    /// A plan of no duration has no video (LH-84).
    #[error("the plan has no duration")]
    NoDuration,
    /// The stretch chosen for a video ends before it starts, or lies outside the plan (LH-84).
    #[error("the chosen stretch of the plan is empty")]
    EmptyRange,
    /// The plan has no shot (or camera) to write a page for (LH-87).
    #[error("the plan has no shots or cameras")]
    NoPages,
    /// A view has nothing to show: 3D not open yet, or no camera with marks (LH-86).
    #[error("there is no picture")]
    NoPicture,
    /// The project has no screenplay to page or print (DB-70).
    #[error("the project has no screenplay")]
    NoScript,
    /// A file to import is no Final Draft file; holds what is wrong with it (DB-72).
    #[error("not a Final Draft file: {0}")]
    BadFdx(String),
    /// A file to import is no Fade In file; holds what is wrong with it (K-02).
    #[error("not a Fade In file: {0}")]
    BadFadeIn(String),
    /// A `.osf` or `.xml` file to import is no Open Screenplay file; holds what is wrong (K-09).
    #[error("not an Open Screenplay file: {0}")]
    NotOsf(String),
    #[error("no version {0}")]
    NoVersion(String),
    /// No version is locked yet, so there is nothing to compare the book with (DB-41).
    #[error("no version is locked")]
    NoVersions,
    /// No page carries a revision mark, so a print of the changed pages would be empty (DB-43).
    #[error("no page has changed")]
    NoChangedPages,
    /// The book has changed pages, but none among the scenes or pages asked for (K-12).
    #[error("no selected page has changed since the locked version")]
    NoChangedPicked,
    /// The last version was locked before pages were kept, so its pages cannot be told apart
    /// (DB-43).
    #[error("the version has no locked pages")]
    NoLockedPages,
    /// The version of this name has no locked pages, so no page can be told its colour (K-52).
    #[error("version {0} has no locked pages")]
    NoVersionPages(String),
    /// A list of scene or page numbers to print has an item that is no number or range, or a
    /// range that runs backwards; holds the item, empty for no item at all (K-12).
    #[error("not a number or range: {0}")]
    BadPick(String),
    /// A list of scene or page numbers names one the book does not have (K-12).
    #[error("no such number: {0}")]
    UnknownPick(String),
    /// The character is in the project or the book, but speaks nowhere, so it has no sides
    /// (DB-62).
    #[error("{0} has no dialogue")]
    NoDialogue(String),
    #[error("a version needs a name")]
    EmptyVersionName,
    /// A report has no scene to list: none is in the book.
    #[error("no scenes in the book")]
    NoBookScenes,
    /// The reports by shooting day have no version of the schedule with a day (N-24).
    #[error("no shooting day in the schedule")]
    NoShootDays,
    /// A plan with no figure and no camera has nothing to file as a template.
    #[error("the plan has no figure and no camera")]
    EmptyTemplate,
    /// Nothing selected can be copied (a mark, figure, door or path handle has no copy).
    #[error("the selection cannot be copied")]
    NotCopyable,
    #[error("bad value for {}: {value}", field.name())]
    BadValue { field: Field, value: String },
    #[error(transparent)]
    Export(#[from] klappe_export::ExportError),
    /// The material management refused (D-68).
    #[error(transparent)]
    Material(crate::material::MaterialProblem),
    /// The WebDAV sync refused (D-73).
    #[error(transparent)]
    Sync(crate::abgleich::SyncProblem),
    /// The data from the set: a file that cannot be read, or an edit refused.
    #[error(transparent)]
    SetData(crate::set_data::SetProblem),
    /// The example's old copy was set aside, then the fresh one could not be written.
    #[error("{source}; the old copy is at {}", .aside.display())]
    ExampleAside {
        aside: std::path::PathBuf,
        source: Box<ServiceError>,
    },
    #[error("cannot write {path}: {source}")]
    Write {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    /// The export per recipient refused or stopped (K-16).
    #[error(transparent)]
    Recipients(crate::recipients::RecipientProblem),
}

/// The folder that is gone has its own error, which the surface words alone.
impl From<StoreError> for ServiceError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::FolderGone { path } => ServiceError::FolderGone(path),
            other => ServiceError::Store(other),
        }
    }
}

/// A failed write of the store as the user knows it: "cannot write <path>". Other store
/// errors stay what they are.
pub(crate) fn write_failed(error: StoreError) -> ServiceError {
    match error {
        StoreError::Io { path, source } => ServiceError::Write { path, source },
        other => ServiceError::from(other),
    }
}
