//! Writing aids on Fountain: what the elements of a screenplay are named so far (for
//! completion) and the suggestions for the line being typed. Surfaces show them; the
//! rules live here. The element flow of Enter and Tab is in `flow.rs`.

use klappe_model::{same_character_name, WordList};

use std::borrow::Cow;

use crate::bare::Bare;
use crate::flow::{Gap, Slot};
use crate::parse::{
    builtin_prefix, heading_prefix, DUAL_MARK, FORCE_CHARACTER, FORCE_HEADING, FORCE_TRANSITION,
    NUMBER_MARK,
};
use crate::{Element, Located, TextKind};

#[path = "assist_words.rs"]
mod own_words;

use own_words::{begins_transition, prefix_stage, transition_stage, with_own};

pub use own_words::is_built_in_word;

/// Scene heading prefixes offered; the forced German ones start with the `.` that makes a
/// heading of any line.
const PREFIXES: [&str; 8] = [
    "INT.",
    "EXT.",
    "INT./EXT.",
    "I/E",
    "EST.",
    ".INNEN",
    ".AUSSEN",
    ".INNEN/AUSSEN",
];
/// Times of day offered after the location, German first.
const TIMES: [&str; 20] = [
    "TAG",
    "NACHT",
    "MORGEN",
    "ABEND",
    "DÄMMERUNG",
    "MORGENDÄMMERUNG",
    "ABENDDÄMMERUNG",
    "SPÄTER",
    "KONTINUIERLICH",
    "GLEICHZEITIG",
    "DAY",
    "NIGHT",
    "MORNING",
    "EVENING",
    "DAWN",
    "DUSK",
    "LATER",
    "CONTINUOUS",
    "SAME",
    "MOMENTS LATER",
];
/// Extensions of a cue, between the parentheses.
const EXTENSIONS: [&str; 7] = ["OFF", "V.O.", "O.S.", "O.C.", "CONT'D", "WEITER", "FORTS."];
/// Between the location and the time of a heading.
const SEPARATORS: [&str; 3] = [" - ", " – ", " — "];
/// What a suggestion for a location puts behind it, so the time of day can follow.
const LOCATION_END: &str = " - ";
const OPEN: char = '(';
const CLOSE: char = ')';
const CENTER_END: char = '<';
/// Between two extensions of one cue, as the parser keeps them.
const EXTENSION_JOIN: &str = ") (";

/// What the screenplay already names, for completion.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vocabulary {
    /// Line and name of every cue, in text order.
    cues: Vec<(usize, String)>,
    places: Vec<(usize, String)>,
    times: Vec<(usize, String)>,
    prefixes: Vec<(usize, String)>,
    extensions: Vec<(usize, String)>,
    transitions: Vec<(usize, String)>,
}

/// The words most frequent first, the earlier one first among equals; the words of line
/// `skip` do not count (the line being typed would suggest itself). Words that `same` calls
/// equal count as one, the first spelling shown.
fn ranked(
    words: &[(usize, String)],
    skip: Option<usize>,
    same: fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut counted: Vec<(&str, usize)> = Vec::new();

    for (_, word) in words.iter().filter(|(line, _)| Some(*line) != skip) {
        match counted.iter_mut().find(|(known, _)| same(known, word)) {
            Some(entry) => entry.1 += 1,
            None => counted.push((word, 1)),
        }
    }
    counted.sort_by_key(|(_, n)| std::cmp::Reverse(*n));

    counted.into_iter().map(|(w, _)| w.to_owned()).collect()
}

/// Places and times of day are the same in any case, umlauts included.
fn same_lower(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// A heading's text without its notes, cut into location and time of day.
fn split_heading(heading: &str) -> (Cow<'_, str>, Option<Cow<'_, str>>) {
    let bare = Bare::heading(heading);
    if bare.text().len() == heading.len() {
        let (place, time) = cut_heading(heading);
        return (place.into(), time.map(Into::into));
    }

    let (place, time) = cut_heading(bare.text().trim());

    (place.to_owned().into(), time.map(|t| t.to_owned().into()))
}

/// A heading's text cut into location and time of day, without its prefix.
fn cut_heading(text: &str) -> (&str, Option<&str>) {
    // The prefix is found in lower case, whose bytes differ from the text's (`ẞ` is `ß`): cut
    // the same number of chars from the original.
    let prefix = heading_prefix(text).unwrap_or(0);
    let rest = text
        .char_indices()
        .nth(prefix)
        .map_or("", |(at, _)| &text[at..]);
    let rest = rest
        .strip_prefix(FORCE_HEADING)
        .unwrap_or(rest)
        .trim_start();

    // `INT. - TAG`: the location is empty.
    let dashed = SEPARATORS
        .iter()
        .find_map(|s| rest.strip_prefix(s.trim_start()));
    if let Some(time) = dashed {
        return ("", Some(time.trim()));
    }

    let cut = SEPARATORS
        .iter()
        .filter_map(|s| rest.rfind(s).map(|at| (at, s.len())))
        .max_by_key(|(at, _)| *at);
    match cut {
        Some((at, len)) => (rest[..at].trim(), Some(rest[at + len..].trim())),
        None => (rest.trim(), None),
    }
}

/// The time of day of a heading (`TAG` of `INT. SAAL - TAG`); `None` without one.
pub fn heading_time(text: &str) -> Option<Cow<'_, str>> {
    split_heading(text).1.filter(|time| !time.is_empty())
}

/// The location of a scene heading without prefix (`INT.`, `INNEN`), time of day (`TAG`) and
/// scene number: `INT. SÄNGERSAAL – TAG #12#` has the location `SÄNGERSAAL`.
pub fn heading_place(heading: &str) -> Cow<'_, str> {
    split_heading(heading).0
}

/// Where a heading says the scene is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Interior,
    Exterior,
    /// `INT./EXT.`, `I/E`.
    Both,
}

/// The setting of a heading's prefix; `None` without a prefix and for `EST.`.
pub fn heading_setting(heading: &str) -> Option<Setting> {
    let setting = match builtin_prefix(Bare::heading(heading).text().trim())? {
        "int" | "innen" => Setting::Interior,
        "ext" | "aussen" | "außen" => Setting::Exterior,
        "est" => return None,
        _ => Setting::Both,
    };

    Some(setting)
}

/// Whether the heading says the scene is outdoors only: `EXT.`, `AUSSEN`; `INT./EXT.` is both.
pub fn heading_outdoor(heading: &str) -> bool {
    matches!(
        builtin_prefix(Bare::heading(heading).text().trim()),
        Some("ext" | "aussen" | "außen")
    )
}

impl Vocabulary {
    /// Reads the names from the elements of a located screenplay.
    pub fn from_located(located: &[Located]) -> Self {
        let mut vocab = Self::default();

        for item in located {
            let line = item.lines.first().copied().unwrap_or(0);
            match &item.element {
                Element::Character {
                    name, extension, ..
                } => {
                    vocab.cues.push((line, name.to_string()));
                    let groups = extension.iter().flat_map(|e| e.split(EXTENSION_JOIN));
                    vocab
                        .extensions
                        .extend(groups.map(|e| (line, e.to_owned())));
                }
                Element::Transition(text) => {
                    let text = Bare::of(text).text().to_owned();
                    vocab.transitions.push((line, text));
                }
                Element::SceneHeading { text, .. } => {
                    if let Some(length) = heading_prefix(text) {
                        let prefix = text.chars().take(length).collect();
                        vocab.prefixes.push((line, prefix));
                    }
                    let (place, time) = split_heading(text);
                    if !place.is_empty() {
                        vocab.places.push((line, place.into_owned()));
                    }
                    if let Some(time) = time.filter(|t| !t.is_empty()) {
                        vocab.times.push((line, time.into_owned()));
                    }
                }
                _ => {}
            }
        }

        vocab
    }

    /// Cue names, most frequent first.
    pub fn characters(&self) -> Vec<String> {
        ranked(&self.cues, None, same_character_name)
    }

    pub fn locations(&self) -> Vec<String> {
        ranked(&self.places, None, same_lower)
    }

    /// In a conversation the other one: the last speaker above `line` who is not the one
    /// who spoke last. `None` before two have spoken.
    pub fn other_speaker(&self, line: usize) -> Option<&str> {
        let mut above = self.cues.iter().rev().filter(|(at, _)| *at < line);
        let last = &above.next()?.1;

        above
            .find(|(_, name)| !same_character_name(name, last))
            .map(|(_, name)| name.as_str())
    }
}

/// Which element the line being typed is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    Heading,
    Cue,
    Transition,
    /// Anything else: only a line that has become a heading, a forced cue or a transition
    /// gets suggestions.
    Line,
}

impl Context {
    /// What suggestions the element `slot` of a line gets: a place for a heading, a name for a
    /// cue, else only what the line itself shows.
    pub fn of_slot(slot: Option<Slot>) -> Self {
        match slot {
            Some(Slot::Heading) => Self::Heading,
            Some(Slot::Character) => Self::Cue,
            Some(Slot::Transition) => Self::Transition,
            _ => Self::Line,
        }
    }
}

/// What part of the line a suggestion completes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Prefix,
    Location,
    Time,
    Name,
    Extension,
    Transition,
}

/// One thing to put in place of the line from `Suggestions::from` on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestions {
    pub stage: Stage,
    /// Character column the replaced text starts at; it runs to the end of the line.
    pub from: usize,
    pub options: Vec<String>,
}

impl Suggestions {
    /// The option that is marked at once, so Enter takes it: the first; none for transitions
    /// of a line without `>`, which may be anything in capitals.
    pub fn preselected(&self, line: &str) -> Option<usize> {
        let guessed =
            self.stage == Stage::Transition && !line.trim_start().starts_with(FORCE_TRANSITION);

        (!guessed).then_some(0)
    }
}

impl Stage {
    /// Whether taking a suggestion of this stage ends the element: the writer goes on
    /// with the next one (a time of day ends a heading, a name or extension a cue).
    pub fn finishes(self) -> bool {
        matches!(
            self,
            Self::Time | Self::Name | Self::Extension | Self::Transition
        )
    }

    /// The element that follows a finished stage and the gap before it: a time ends a heading,
    /// a name or extension a cue.
    pub fn next_element(self) -> (Slot, Gap) {
        match self {
            Self::Time => Slot::Heading.after_enter(),
            Self::Transition => Slot::Transition.after_enter(),
            _ => Slot::Character.after_enter(),
        }
    }
}

/// Words of `pool` that begin with `typed`, in any case. An exact hit means the writer is done:
/// nothing is offered then.
fn matching<'a>(pool: impl Iterator<Item = &'a str>, typed: &str) -> Vec<String> {
    let typed = typed.to_lowercase();
    let mut out: Vec<String> = Vec::new();

    for word in pool {
        let lower = word.to_lowercase();
        if lower == typed {
            return Vec::new();
        }
        let known = out.iter().any(|o| o.to_lowercase() == lower);
        if lower.starts_with(&typed) && !known {
            out.push(word.to_owned());
        }
    }

    out
}

fn chars_before(line: &str, byte: usize) -> usize {
    line[..byte].chars().count()
}

/// Suggestions for the end of `line`, or `None` when there are none.
///
/// `line` is the text as typed; `line_no` places it in the screenplay for the conversation.
pub fn suggest(
    vocab: &Vocabulary,
    line: &str,
    line_no: usize,
    ctx: Context,
) -> Option<Suggestions> {
    let trimmed = line.trim_start();
    let ctx = context_of(trimmed, ctx);
    let skip = line.len() - trimmed.len() + line_marker(trimmed, ctx);
    let body = &line[skip..];
    if body.contains(NUMBER_MARK) || body.contains(DUAL_MARK) {
        return None;
    }

    let suggestions = match ctx {
        Context::Heading => heading_stage(vocab, line, line_no),
        Context::Cue => cue_stage(vocab, line, skip, line_no),
        Context::Transition => transition_stage(vocab, line, line_no),
        Context::Line => None,
    }?;

    (!suggestions.options.is_empty()).then_some(suggestions)
}

/// The element a line is: the one Enter or Tab opened it as (`pending`) while the reader sees
/// plain text there (blank or action), a heading only while `row` still looks like one;
/// otherwise what the reader says, `kind`.
pub fn line_slot(kind: TextKind, pending: Option<Slot>, row: &str) -> Option<Slot> {
    let plain = matches!(kind, TextKind::Blank | TextKind::Action);
    let Some(open) = pending.filter(|_| plain) else {
        return kind.slot();
    };
    if open == Slot::Heading && !heading_like(row) {
        return kind.slot();
    }

    Some(open)
}

/// Whether a line that Enter or Tab opened as a heading is still one: empty, or the start of a
/// prefix. Prose typed there is an action and gets no heading suggestions.
pub fn heading_like(text: &str) -> bool {
    let prefix = suggest(&Vocabulary::default(), text, 0, Context::Heading)
        .is_some_and(|s| s.stage == Stage::Prefix);

    text.trim().is_empty() || prefix
}

/// Whether `line` of context `ctx` can get suggestions at all; cheaper than reading the
/// vocabulary for a line of plain text.
pub fn can_suggest(line: &str, ctx: Context) -> bool {
    context_of(line.trim_start(), ctx) != Context::Line
}

/// Bytes of the line that are the forcing character of the element.
fn line_marker(trimmed: &str, ctx: Context) -> usize {
    let forced = match ctx {
        Context::Heading => FORCE_HEADING,
        Context::Cue => FORCE_CHARACTER,
        Context::Transition | Context::Line => return 0,
    };

    usize::from(trimmed.starts_with(forced))
}

/// A line of no known element becomes one when it starts with a heading prefix or `@`.
fn context_of(trimmed: &str, ctx: Context) -> Context {
    if ctx != Context::Line {
        return ctx;
    }
    if trimmed.starts_with(FORCE_CHARACTER) {
        return Context::Cue;
    }

    let heading = heading_prefix(trimmed).is_some();
    if heading || trimmed.starts_with(FORCE_HEADING) && !trimmed.starts_with("..") {
        return Context::Heading;
    }

    let centered = trimmed.trim_end().ends_with(CENTER_END);
    let forced = trimmed.starts_with(FORCE_TRANSITION) && !centered;
    if forced || begins_transition(trimmed) {
        return Context::Transition;
    }

    Context::Line
}

fn heading_stage(vocab: &Vocabulary, line: &str, line_no: usize) -> Option<Suggestions> {
    // The forcing dot belongs to the German prefixes, so it is part of what is typed.
    let lead = line.len() - line.trim_start().len();
    let typed = &line[lead..];

    let Some(space) = typed.find(' ') else {
        return Some(prefix_stage(vocab, line, line_no, lead));
    };

    let after = lead + space + 1;
    let rest = &line[after..];
    let separated = SEPARATORS
        .iter()
        .filter_map(|s| rest.rfind(s).map(|at| (at, s.len())))
        .max_by_key(|(at, _)| *at);

    let Some((at, len)) = separated else {
        let place = rest.trim_start();
        let places = ranked(&vocab.places, Some(line_no), same_lower);
        let options = matching(places.iter().map(String::as_str), place.trim_end())
            .into_iter()
            .map(|l| format!("{l}{LOCATION_END}"))
            .collect();
        return Some(Suggestions {
            stage: Stage::Location,
            from: chars_before(line, line.len() - place.len()),
            options,
        });
    };

    let used = ranked(&vocab.times, Some(line_no), same_lower);
    let pool = with_own(used, &TIMES, WordList::Times);
    Some(Suggestions {
        stage: Stage::Time,
        from: chars_before(line, after + at + len),
        options: matching(pool.iter().map(String::as_str), rest[at + len..].trim_end()),
    })
}

fn cue_stage(vocab: &Vocabulary, line: &str, skip: usize, line_no: usize) -> Option<Suggestions> {
    let body = &line[skip..];
    let name_from = skip + (body.len() - body.trim_start().len());

    if let Some(open) = body.rfind(OPEN).filter(|_| !body.contains(CLOSE)) {
        let typed = body[open + 1..].trim_end();
        let used = ranked(&vocab.extensions, Some(line_no), same_lower);
        let pool = with_own(used, &EXTENSIONS, WordList::Extensions);
        let options = matching(pool.iter().map(String::as_str), typed)
            .into_iter()
            .map(|e| format!("{OPEN}{e}{CLOSE}"))
            .collect();
        return Some(Suggestions {
            stage: Stage::Extension,
            from: chars_before(line, skip + open),
            options,
        });
    }
    if body.contains(CLOSE) {
        return None;
    }

    let typed = line[name_from..].trim_end();
    let options = if typed.is_empty() {
        vocab
            .other_speaker(line_no)
            .map(str::to_owned)
            .into_iter()
            .collect()
    } else {
        // Matched spelling by spelling (`WEIS` starts `WEISS`, not `WEIẞ`), then one per character.
        let names = ranked(&vocab.cues, Some(line_no), same_lower);
        let mut options: Vec<String> = Vec::new();
        for name in matching(names.iter().map(String::as_str), typed) {
            if !options.iter().any(|o| same_character_name(o, &name)) {
                options.push(name);
            }
        }

        options
    };

    Some(Suggestions {
        stage: Stage::Name,
        from: chars_before(line, name_from),
        options,
    })
}

#[cfg(test)]
mod setting_tests {
    use super::*;

    #[test]
    fn prefixes_name_the_setting() {
        let cases = [
            ("INT. SAAL - TAG", Some(Setting::Interior)),
            ("INNEN KÜCHE - TAG", Some(Setting::Interior)),
            ("EXT. HOF - NACHT", Some(Setting::Exterior)),
            ("AUSSEN. HOF", Some(Setting::Exterior)),
            ("INT./EXT. WAGEN - TAG", Some(Setting::Both)),
            ("I/E WAGEN", Some(Setting::Both)),
            ("INNEN/AUSSEN BAD", Some(Setting::Both)),
            ("EST. BURG - TAG", None),
            ("GARTEN - TAG", None),
        ];

        for (heading, setting) in cases {
            assert_eq!(heading_setting(heading), setting, "{heading}");
        }
    }
}

#[cfg(test)]
#[path = "assist_tests.rs"]
mod tests;
