//! The project's settings on the command line, those of the project form in the window
//! (DN-05, DB-31, DB-33, LH-76): shown, and set where options ask for it.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::Args;
use klappe_services::{
    error_text, Language, LineSlack, Numbering, SceneContinued, SceneNumbering, ScriptLanguage,
    ScriptPaper, ScriptSetup, ScriptWords, Session,
};

use crate::autocorrect::{autocorrect_lines, AutocorrectArgs};
use crate::open::open_project;
use crate::page_lines::{settings_lines, PageLineArgs};
use crate::{language_of, refuse, script_paper_arg, LanguageArg};

/// The first scene numbers the window offers.
const FIRST_SCENES: std::ops::RangeInclusive<i64> = 1..=9999;

/// How a switch is written on the command line and in the output.
const ON: &str = "on";
const OFF: &str = "off";

/// Printed for a setting that was never chosen.
const UNSET: &str = "-";

/// The flags of `settings`; without a setting to change it only shows them.
#[derive(Debug, Args)]
pub(crate) struct SettingsArgs {
    /// The project folder.
    #[arg(long)]
    project: PathBuf,
    /// The project's language (DN-05): the words at a page break and of OMITTED headings.
    #[arg(long, value_parser = script_language_arg())]
    script_language: Option<ScriptLanguage>,
    /// The words at a page break: `local` (WEITER, FORTS.) or `international` (MORE,
    /// CONT'D); `international` only for a German project.
    #[arg(long, value_parser = words_arg())]
    words: Option<ScriptWords>,
    /// The paper the screenplay is paged for.
    #[arg(long, value_parser = script_paper_arg)]
    script_paper: Option<ScriptPaper>,
    /// (CONT'D) also when a character speaks again after action (DB-31): on or off.
    #[arg(long, value_parser = switch_arg())]
    contd_after_action: Option<bool>,
    /// A row may run two characters over its width so that a last word does not wrap alone
    /// (K-41): on or off.
    #[arg(long, value_parser = line_slack_arg())]
    line_slack: Option<LineSlack>,
    /// (CONTINUED) and CONTINUED: where a scene runs over a page break (K-40): on or off.
    /// Locked pages keep what they were locked with.
    #[arg(long, value_parser = scene_continued_arg())]
    scene_continued: Option<SceneContinued>,
    /// Who sets the scene numbers (DB-33): `automatic` (in order from --first-scene) or
    /// `locked` (no number changes; a new scene gets 12A). The text follows with the next save.
    #[arg(long, value_parser = scene_numbering_arg())]
    scene_numbering: Option<SceneNumbering>,
    /// The number of the first scene while the numbers are automatic.
    #[arg(long, value_parser = clap::value_parser!(u32).range(FIRST_SCENES))]
    first_scene: Option<u32>,
    /// How new shots are numbered (LH-76): `scene` (12.3), `camera` (12A.3) or `group` (12.3A).
    #[arg(long, value_parser = shot_numbering_arg())]
    shot_numbering: Option<Numbering>,
    #[command(flatten)]
    page_lines: PageLineArgs,
    #[command(flatten)]
    autocorrect: AutocorrectArgs,
    /// Language of the messages; the system's if left out.
    #[arg(long, value_enum)]
    language: Option<LanguageArg>,
}

/// The settings to change; `None` keeps the project's.
struct Changes {
    language: Option<ScriptLanguage>,
    words: Option<ScriptWords>,
    paper: Option<ScriptPaper>,
    contd: Option<bool>,
    line_slack: Option<LineSlack>,
    scene_continued: Option<SceneContinued>,
    scene_numbering: Option<SceneNumbering>,
    first_scene: Option<u32>,
    shot_numbering: Option<Numbering>,
}

impl SettingsArgs {
    pub(crate) fn run(self) -> ExitCode {
        let language = language_of(self.language);
        let changes = Changes {
            language: self.script_language,
            words: self.words,
            paper: self.script_paper,
            contd: self.contd_after_action,
            line_slack: self.line_slack,
            scene_continued: self.scene_continued,
            scene_numbering: self.scene_numbering,
            first_scene: self.first_scene,
            shot_numbering: self.shot_numbering,
        };

        let flags = (&changes, &self.page_lines, &self.autocorrect);
        match settings(&self.project, flags, language) {
            Ok(text) => {
                print!("{text}");

                ExitCode::SUCCESS
            }
            Err(message) => refuse(message),
        }
    }
}

/// Opens `project`, changes what `changes` asks for and words the settings as they stand.
fn settings(
    project: &Path,
    (changes, page_lines, autocorrect): (&Changes, &PageLineArgs, &AutocorrectArgs),
    language: Language,
) -> Result<String, String> {
    let mut session = open_project(project, language)?;
    if changes.is_empty() && page_lines.is_empty() && autocorrect.is_empty() {
        return Ok(settings_text(&session, language));
    }

    // Asked for international words in an English project: refused. Words chosen before
    // become local when the project turns English, as in the window.
    let (setup, numbering) = changes.applied(&session);
    let international = changes.words == Some(ScriptWords::International);
    if international && setup.language == Some(ScriptLanguage::En) {
        return Err(language.text("cli.wordsGermanOnly"));
    }
    // Head and foot alone write only themselves: the settings stay as the file has them.
    let settings = match changes.is_empty() {
        true => Ok(()),
        false => session.keep_settings(setup, numbering),
    };
    settings
        .and_then(|()| page_lines.keep(&mut session, language))
        .and_then(|()| autocorrect.keep(&mut session))
        .map_err(|e| error_text(language, &e))?;

    Ok(settings_text(&session, language))
}

impl Changes {
    fn is_empty(&self) -> bool {
        let Changes {
            language,
            words,
            paper,
            contd,
            line_slack,
            scene_continued,
            scene_numbering,
            first_scene,
            shot_numbering,
        } = self;

        language.is_none()
            && words.is_none()
            && paper.is_none()
            && contd.is_none()
            && line_slack.is_none()
            && scene_continued.is_none()
            && scene_numbering.is_none()
            && first_scene.is_none()
            && shot_numbering.is_none()
    }

    /// The project's settings with these changes.
    fn applied(&self, session: &Session) -> (ScriptSetup, Numbering) {
        let project = session.project();
        let now = project.script;
        let setup = ScriptSetup {
            language: self.language.or(now.language),
            words: self.words.unwrap_or(now.words),
            paper: self.paper.unwrap_or(now.paper),
            contd_after_action: self.contd.unwrap_or(now.contd_after_action),
            line_slack: self.line_slack.unwrap_or(now.line_slack),
            scene_numbering: self.scene_numbering.unwrap_or(now.scene_numbering),
            first_scene: self.first_scene.unwrap_or(now.first_scene),
            scene_continued: self.scene_continued.unwrap_or(now.scene_continued),
        };

        (setup, self.shot_numbering.unwrap_or(project.numbering))
    }
}

/// One line per setting, its option's name and value, as the options take them:
/// `scene-numbering<TAB>automatic`.
fn settings_text(session: &Session, language: Language) -> String {
    let project = session.project();
    let script = project.script;
    let lines = [
        (
            "script-language",
            script.language.map_or(UNSET, ScriptLanguage::name),
        ),
        ("words", script.words.name()),
        ("script-paper", script.paper.name()),
        ("contd-after-action", switch_name(script.contd_after_action)),
        ("line-slack", script.line_slack.name()),
        ("scene-continued", script.scene_continued.name()),
        ("scene-numbering", script.scene_numbering.name()),
        ("first-scene", &script.first_scene.to_string()),
        ("shot-numbering", project.numbering.name()),
    ];

    let page_lines = session.page_lines(language);
    lines
        .iter()
        .chain(&settings_lines(&page_lines))
        .chain(&autocorrect_lines(project.autocorrect))
        .map(|(name, value)| format!("{name}\t{value}\n"))
        .collect()
}

pub(crate) fn switch_name(on: bool) -> &'static str {
    match on {
        true => ON,
        false => OFF,
    }
}

fn script_language_arg() -> impl TypedValueParser<Value = ScriptLanguage> {
    let names = [ScriptLanguage::De, ScriptLanguage::En].map(ScriptLanguage::name);

    PossibleValuesParser::new(names)
        .try_map(|name| ScriptLanguage::from_name(&name).ok_or("unknown language"))
}

fn words_arg() -> impl TypedValueParser<Value = ScriptWords> {
    let names = [ScriptWords::Local, ScriptWords::International].map(ScriptWords::name);

    PossibleValuesParser::new(names).map(ScriptWords::from)
}

pub(crate) fn switch_arg() -> impl TypedValueParser<Value = bool> {
    PossibleValuesParser::new([ON, OFF]).map(|name| name == ON)
}

fn line_slack_arg() -> impl TypedValueParser<Value = LineSlack> {
    PossibleValuesParser::new(LineSlack::ALL.map(LineSlack::name)).map(LineSlack::from)
}

fn scene_continued_arg() -> impl TypedValueParser<Value = SceneContinued> {
    PossibleValuesParser::new(SceneContinued::ALL.map(SceneContinued::name))
        .map(SceneContinued::from)
}

fn scene_numbering_arg() -> impl TypedValueParser<Value = SceneNumbering> {
    let names = [SceneNumbering::Automatic, SceneNumbering::Locked].map(SceneNumbering::name);

    PossibleValuesParser::new(names).map(SceneNumbering::from)
}

fn shot_numbering_arg() -> impl TypedValueParser<Value = Numbering> {
    PossibleValuesParser::new(Numbering::ALL.map(Numbering::name))
        .try_map(|name| Numbering::from_name(&name).ok_or("unknown numbering"))
}
