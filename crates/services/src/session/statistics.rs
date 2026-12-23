//! The statistics (DB-53) and the dialogue of one character (DB-52): who says how much, where
//! the book is shot and when, how long it is. Counted over the scenes in the book; a cue that
//! no character of the project answers to has no row, as in the cast.
//!
//! ```text
//! book scenes ─► replies (cue + brackets + lines) ─┬─► per character, share of words
//!             │                                    └─► one character's rows
//!             └► length in eighths ─► per place, per time of day
//!
//! book scenes ─► words and characters per kind ─► per scene, the book's figures
//!             └► text ─► most frequent words (`words.rs`)
//!
//! book scenes ─► characters in each + replies ─► by gender (`gender_table.rs`)
//! ```

// A child, so it reads the replies without opening them to the session.
#[path = "gender_table.rs"]
mod gender_table;

use std::collections::HashMap;

use klappe_export::ReportTable;
use klappe_model::{Character, Scene};
use klappe_script::{length_text, plain_text, Element};
use serde::Serialize;

use super::uses::time_of;
use super::words::most_frequent;
use super::Session;
use crate::error::ServiceError;
use crate::versions::text_language;
use crate::Language;

const NUMBER_SEPARATOR: &str = "  ";
/// The place of the table with a row per scene in `statistic_tables`.
pub(super) const SCENE_TABLE: usize = 5;
const WORD_SEPARATOR: &str = " ";
const PERCENT: f64 = 100.0;
/// A share shows one decimal; a German one with a comma.
const SHARE_DECIMALS: usize = 1;
const GERMAN_DECIMAL: char = ',';
const HALF: usize = 2;
const PERCENT_WHOLE: usize = 100;

/// A stretch of a reply: the bracket that opens it (empty for the first) and what is said
/// after it, without marks and notes.
#[derive(Default)]
struct Part {
    bracket: String,
    text: String,
}

/// What a character says in a row: its cue and the stretches under it.
struct Reply<'a> {
    scene: &'a Scene,
    /// The number of the scene as printed.
    number: String,
    character: &'a Character,
    parts: Vec<Part>,
}

impl Reply<'_> {
    /// A bracket opens a new stretch, unless the stretch before it has said nothing yet.
    fn add_bracket(&mut self, text: &str) {
        let bracket = format!("({text})");
        match self.parts.last_mut() {
            Some(last) if last.text.is_empty() && !last.bracket.is_empty() => {
                last.bracket = format!("{}{WORD_SEPARATOR}{bracket}", last.bracket);
            }
            _ => self.parts.push(Part {
                bracket,
                text: String::new(),
            }),
        }
    }

    fn add_text(&mut self, text: &str) {
        if self.parts.is_empty() {
            self.parts.push(Part::default());
        }
        if let Some(last) = self.parts.last_mut() {
            if !last.text.is_empty() {
                last.text.push_str(WORD_SEPARATOR);
            }
            last.text.push_str(text);
        }
    }

    fn words(&self) -> usize {
        self.parts
            .iter()
            .map(|p| p.text.split_whitespace().count())
            .sum()
    }
}

/// A character of the dialogue choice: who speaks in the book, and how often.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DialogueFigure {
    pub id: String,
    pub name: String,
    pub replies: usize,
}

/// What a character said, over the whole book.
#[derive(Default)]
struct Tally<'a> {
    /// The number of the scene of the first reply.
    first: &'a str,
    scenes: Vec<&'a str>,
    replies: usize,
    words: usize,
}

impl Session {
    /// The characters with a reply in the book, most replies first, then by name; for the
    /// choice before the dialogue report.
    pub fn dialogue_figures(&self) -> Vec<DialogueFigure> {
        let replies = self.replies();
        let mut figures: Vec<DialogueFigure> = self
            .project
            .characters
            .iter()
            .map(|c| DialogueFigure {
                id: c.id.clone(),
                name: c.name.clone(),
                replies: replies.iter().filter(|r| r.character.id == c.id).count(),
            })
            .filter(|f| f.replies > 0)
            .collect();
        figures.sort_by(|a, b| b.replies.cmp(&a.replies).then_with(|| a.name.cmp(&b.name)));

        figures
    }

    /// The id of the character `given` names: its id, its name or an alias, in any case.
    pub fn figure_named(&self, given: &str) -> Option<String> {
        let characters = &self.project.characters;
        let found = characters
            .iter()
            .find(|c| c.id == given)
            .or_else(|| characters.iter().find(|c| c.is_called(given)));

        found.map(|c| c.id.clone())
    }

    /// The replies of the book scenes in book order.
    fn replies(&self) -> Vec<Reply<'_>> {
        let scenes = self.script.scenes();
        let numbers = self.printed_numbers();
        let mut out = Vec::new();

        for (entry, scene) in self.book_scenes() {
            let Some(view) = self.book_scene_of(entry).and_then(|b| scenes.get(b)) else {
                continue;
            };

            self.replies_in(scene, numbers.of(scene), view.elements, &mut out);
        }

        out
    }

    /// Reads one scene: a cue opens a reply and the brackets and dialogue after it belong to
    /// it, until a line of another kind. With dual dialogue the second cue follows the first
    /// one's lines, so each of the two gets its own reply.
    fn replies_in<'a>(
        &'a self,
        scene: &'a Scene,
        number: String,
        elements: &[Element],
        out: &mut Vec<Reply<'a>>,
    ) {
        let mut open = false;

        for element in elements {
            match element {
                Element::Character { name, .. } => {
                    let named = self.project.characters.iter().find(|c| c.is_called(name));
                    open = named.is_some();
                    if let Some(character) = named {
                        out.push(Reply {
                            scene,
                            number: number.clone(),
                            character,
                            parts: Vec::new(),
                        });
                    }
                }
                Element::Parenthetical(text) if open => {
                    let said = plain_text(text);
                    if let Some(reply) = out.last_mut().filter(|_| !said.is_empty()) {
                        reply.add_bracket(&said);
                    }
                }
                Element::Dialogue(text) if open => {
                    if let Some(reply) = out.last_mut() {
                        reply.add_text(&plain_text(text));
                    }
                }
                // These stand between lines without ending a reply.
                Element::Note(_) | Element::Section { .. } | Element::Synopsis(_) => {}
                Element::PageBreak | Element::Parenthetical(_) | Element::Dialogue(_) => {}
                _ => open = false,
            }
        }
    }

    /// The statistics: the length of the book, the characters, the places and the times of
    /// day, the genders if any is stated. The table of the scenes is at `SCENE_TABLE`.
    pub(super) fn statistic_tables(&self, language: Language) -> Vec<ReportTable> {
        let t = |k: &str| language.text(k);
        let scene_head = t("report.scenes");
        let length_head = t("report.length");
        let (places, times) = self.length_rows(language);

        let mut tables = vec![
            ReportTable {
                title: t("report.statLength"),
                head: vec![t("report.pages"), t("report.minutes")],
                rows: vec![self.total_length(language)],
            },
            ReportTable {
                title: t("report.figures"),
                head: vec![
                    t("report.figure"),
                    t("report.dialogueScenes"),
                    t("report.replies"),
                    t("report.words"),
                    t("report.share"),
                ],
                rows: self.figure_rows(language),
            },
            ReportTable {
                title: t("report.statPlaces"),
                head: vec![t("report.place"), scene_head.clone(), length_head.clone()],
                rows: places,
            },
            ReportTable {
                title: t("report.statTimes"),
                head: vec![t("report.time"), scene_head, length_head],
                rows: times,
            },
            self.appearance_table(language),
            self.scene_table(language),
            self.book_table(language),
        ];
        tables.extend(self.gender_tables(language));
        tables.push(self.words_table(language));

        tables
    }

    /// The whole screenplay in pages and estimated minutes, as the layout has it (DB-32);
    /// the minutes are rounded up from half a minute and never 0 for a book with text.
    fn total_length(&self, language: Language) -> Vec<String> {
        let Some(pages) = self.script_pages() else {
            return vec![String::new(); 2];
        };
        let minutes = match pages.minutes > 0.0 {
            true => pages.minutes.round().max(1.0),
            false => 0.0,
        };

        vec![
            pages.length.clone(),
            language
                .text("tui.minutes")
                .replace("{count}", &format!("{minutes:.0}")),
        ]
    }

    /// A row per character with a reply: scenes with dialogue, replies, words and the share of
    /// all words; most words first, then by name.
    fn figure_rows(&self, language: Language) -> Vec<Vec<String>> {
        let replies = self.replies();
        let mut tallies: HashMap<&str, Tally> = HashMap::new();
        for reply in &replies {
            let tally = tallies.entry(&reply.character.id).or_default();
            if !tally.scenes.contains(&reply.scene.id.as_str()) {
                tally.scenes.push(&reply.scene.id);
            }
            tally.replies += 1;
            tally.words += reply.words();
        }

        let all_words: usize = tallies.values().map(|t| t.words).sum();
        let mut rows: Vec<(&Character, Tally)> = self
            .project
            .characters
            .iter()
            .filter_map(|c| Some((c, tallies.remove(c.id.as_str())?)))
            .collect();
        rows.sort_by(|(a, x), (b, y)| {
            let by_words = y.words.cmp(&x.words);

            by_words
                .then_with(|| y.replies.cmp(&x.replies))
                .then_with(|| a.name.cmp(&b.name))
        });

        rows.into_iter()
            .map(|(c, t)| {
                vec![
                    c.name.clone(),
                    t.scenes.len().to_string(),
                    t.replies.to_string(),
                    t.words.to_string(),
                    share_text(t.words, all_words, language),
                ]
            })
            .collect()
    }

    /// The scenes and their length by place and by time of day, each in the order of first
    /// appearance in the book; a scene without either is counted under "none".
    fn length_rows(&self, language: Language) -> (Vec<Vec<String>>, Vec<Vec<String>>) {
        let eighths = self.scene_eighths();
        let (places, _) = self.shot_scenes();
        let (mut by_place, mut by_time) = (Groups::default(), Groups::default());

        for (entry, scene) in self.book_scenes() {
            let length = eighths.get(&scene.id).copied().unwrap_or_default();
            let place = places.get(entry).copied().flatten();
            let time = time_of(&scene.heading);

            by_place.add(
                place.map(|p| p.id.as_str()).unwrap_or_default(),
                place.map_or_else(|| language.text("report.noPlace"), |p| p.name.clone()),
                length,
            );
            by_time.add(
                &time.to_uppercase(),
                if time.is_empty() {
                    language.text("report.noTime")
                } else {
                    time
                },
                length,
            );
        }

        (by_place.rows(), by_time.rows())
    }

    /// The scenes of the book with what they hold, in book order.
    fn scene_stats(&self) -> Vec<SceneStat<'_>> {
        let eighths = self.scene_eighths();
        let replies = self.replies();
        let scenes = self.script.scenes();
        let numbers = self.printed_numbers();
        let mut out = Vec::new();

        for (entry, scene) in self.book_scenes() {
            let mut count = SceneCount {
                replies: replies.iter().filter(|r| r.scene.id == scene.id).count(),
                ..SceneCount::default()
            };
            let view = self.book_scene_of(entry).and_then(|b| scenes.get(b));
            if let Some(view) = view {
                if let Some(heading) = view.heading {
                    count.add(heading, Use::Other);
                }
                view.elements.iter().for_each(|e| count.add_element(e));
            }

            out.push(SceneStat {
                scene,
                number: numbers.of(scene),
                eighths: eighths.get(&scene.id).copied().unwrap_or_default(),
                count,
            });
        }

        out
    }

    /// A row per character with a reply, in the order of its first one: where it first
    /// appears, scenes with speech, replies and spoken words.
    fn appearance_table(&self, language: Language) -> ReportTable {
        let t = |k: &str| language.text(k);
        let replies = self.replies();
        let mut order: Vec<&Character> = Vec::new();
        let mut tallies: HashMap<&str, Tally> = HashMap::new();

        for reply in &replies {
            let tally = tallies.entry(&reply.character.id).or_default();
            if tally.replies == 0 {
                tally.first = &reply.number;
                order.push(reply.character);
            }
            if !tally.scenes.contains(&reply.scene.id.as_str()) {
                tally.scenes.push(&reply.scene.id);
            }
            tally.replies += 1;
            tally.words += reply.words();
        }

        let rows = order
            .iter()
            .map(|c| {
                let tally = &tallies[c.id.as_str()];

                vec![
                    c.name.clone(),
                    tally.first.to_owned(),
                    tally.scenes.len().to_string(),
                    tally.replies.to_string(),
                    tally.words.to_string(),
                ]
            })
            .collect();

        ReportTable {
            title: t("report.statAppearances"),
            head: vec![
                t("report.figure"),
                t("report.firstAppearance"),
                t("report.dialogueScenes"),
                t("report.replies"),
                t("report.speechWords"),
            ],
            rows,
        }
    }

    /// A row per scene: number, heading as printed, length, replies and the share of speech
    /// in the words of speech and action.
    fn scene_table(&self, language: Language) -> ReportTable {
        let t = |k: &str| language.text(k);
        let rows = self
            .scene_stats()
            .iter()
            .map(|s| {
                let c = &s.count;

                vec![
                    s.number.clone(),
                    plain_text(&s.scene.heading),
                    length_text(s.eighths),
                    c.replies.to_string(),
                    percent(c.speech, c.speech + c.action).to_string(),
                ]
            })
            .collect();

        ReportTable {
            title: t("report.scenes"),
            head: vec![
                t("field.number"),
                t("report.heading"),
                t("report.length"),
                t("report.replies"),
                t("report.speechShare"),
            ],
            rows,
        }
    }

    /// The book in figures: scenes, their lengths, words and characters.
    fn book_table(&self, language: Language) -> ReportTable {
        let t = |k: &str| language.text(k);
        let stats = self.scene_stats();
        let sum = |f: fn(&SceneCount) -> usize| stats.iter().map(|s| f(&s.count)).sum::<usize>();
        let (speech, action) = (sum(|c| c.speech), sum(|c| c.action));
        let mut lengths: Vec<usize> = stats.iter().map(|s| s.eighths).collect();
        lengths.sort_unstable();

        // The first scene wins a tie.
        let longest = stats.iter().rev().max_by_key(|s| s.eighths);
        let shortest = stats.iter().min_by_key(|s| s.eighths);
        let with_number = |s: Option<&SceneStat>| match s {
            Some(s) => format!("{} ({})", length_text(s.eighths), s.number),
            None => String::new(),
        };
        let rows = [
            ("report.bookScenes", stats.len().to_string()),
            (
                "report.bookSilent",
                stats
                    .iter()
                    .filter(|s| s.count.speech == 0)
                    .count()
                    .to_string(),
            ),
            ("report.bookLongest", with_number(longest)),
            ("report.bookShortest", with_number(shortest)),
            ("report.bookMedian", length_text(median(&lengths))),
            ("report.bookWords", sum(|c| c.words).to_string()),
            ("report.bookActionWords", action.to_string()),
            ("report.bookSpeechWords", speech.to_string()),
            (
                "report.speechShare",
                percent(speech, speech + action).to_string(),
            ),
            ("report.bookChars", sum(|c| c.chars).to_string()),
        ]
        .into_iter()
        .map(|(key, value)| vec![t(key), value])
        .collect();

        ReportTable {
            title: t("report.statBook"),
            head: vec![t("report.measure"), t("report.value")],
            rows,
        }
    }

    /// The most frequent words of the text of the book scenes, in the language of the project.
    fn words_table(&self, language: Language) -> ReportTable {
        let stats = self.scene_stats();
        let texts: Vec<&str> = stats.iter().map(|s| s.count.text.as_str()).collect();
        let words = text_language(&self.project.script, language);
        let rows = most_frequent(&texts, &self.project.characters, words)
            .into_iter()
            .map(|(word, count)| vec![word, count.to_string()])
            .collect();

        ReportTable {
            title: language.text("report.statWords"),
            head: vec![language.text("report.word"), language.text("report.count")],
            rows,
        }
    }

    /// Scene, bracket and text of every stretch of the replies of the character `figure`, in
    /// book order; a bracket in the middle of a reply opens a row of its own. The ids are the
    /// scene of each row.
    pub(super) fn dialogue_table(
        &self,
        figure: &str,
        language: Language,
    ) -> Result<(ReportTable, Vec<String>), ServiceError> {
        let character = self
            .project
            .character(figure)
            .ok_or_else(|| ServiceError::NoCharacter(figure.to_owned()))?;
        let (rows, scenes): (Vec<_>, Vec<_>) = self
            .replies()
            .iter()
            .filter(|r| r.character.id == character.id)
            .flat_map(|r| {
                let heading = plain_text(&r.scene.heading);
                let scene = format!("{}{NUMBER_SEPARATOR}{heading}", r.number);

                r.parts.iter().map(move |p| {
                    let row = vec![scene.trim().to_owned(), p.bracket.clone(), p.text.clone()];

                    (row, r.scene.id.clone())
                })
            })
            .unzip();

        let table = ReportTable {
            title: format!("{} – {}", language.text("report.dialog"), character.name),
            head: vec![
                language.text("report.scene"),
                language.text("report.bracket"),
                language.text("report.speech"),
            ],
            rows,
        };

        Ok((table, scenes))
    }
}

/// What a stretch of text is for the counts: spoken (dialogue and brackets), action, or
/// something else that is printed (heading, cue, transition, centered text, lyrics).
#[derive(Clone, Copy)]
enum Use {
    Speech,
    Action,
    Other,
}

/// Words and characters (with spaces) of one scene, and its replies.
#[derive(Default)]
struct SceneCount {
    replies: usize,
    speech: usize,
    action: usize,
    words: usize,
    chars: usize,
    /// The text as printed, for the most frequent words.
    text: String,
}

impl SceneCount {
    /// Counts `text` as printed: without notes and emphasis marks.
    fn add(&mut self, text: &str, kind: Use) {
        let plain = plain_text(text);

        self.count(&plain, kind);
        self.list(&plain);
    }

    /// The text is for the most frequent words.
    fn list(&mut self, plain: &str) {
        self.text.push_str(plain);
        self.text.push_str(WORD_SEPARATOR);
    }

    fn count(&mut self, plain: &str, kind: Use) {
        let words = plain.split_whitespace().count();

        self.words += words;
        self.chars += plain.chars().count();
        match kind {
            Use::Speech => self.speech += words,
            Use::Action => self.action += words,
            Use::Other => {}
        }
    }

    /// Notes, synopses, sections and page breaks are no text of the book.
    fn add_element(&mut self, element: &Element) {
        match element {
            Element::Action(t) => self.add(t, Use::Action),
            Element::Dialogue(t) | Element::Parenthetical(t) => self.add(t, Use::Speech),
            Element::Transition(t) | Element::Centered(t) | Element::Lyrics(t) => {
                self.add(t, Use::Other);
            }
            Element::Character {
                name, extension, ..
            } => match extension {
                Some(ext) => {
                    // The extension counts as text, but is no word of the book.
                    self.count(
                        &plain_text(&format!("{} ({})", &**name, &**ext)),
                        Use::Other,
                    );
                    self.list(&plain_text(name));
                }
                None => self.add(name, Use::Other),
            },
            _ => {}
        }
    }
}

/// A book scene with its counts and length.
struct SceneStat<'a> {
    scene: &'a Scene,
    /// The number of the scene as printed.
    number: String,
    eighths: usize,
    count: SceneCount,
}

/// `part` of `whole` in percent, rounded; 0 for no whole.
fn percent(part: usize, whole: usize) -> usize {
    match whole {
        0 => 0,
        _ => (part * PERCENT_WHOLE + whole / HALF) / whole,
    }
}

/// The middle of the sorted `values`; for an even number the mean of the two in the middle,
/// rounded up. 0 for none.
fn median(values: &[usize]) -> usize {
    let mid = values.len() / HALF;
    match values.len() % HALF {
        _ if values.is_empty() => 0,
        0 => (values[mid - 1] + values[mid]).div_ceil(HALF),
        _ => values[mid],
    }
}

/// Scenes and eighths by a key, in the order the keys first came.
#[derive(Default)]
struct Groups {
    /// Key, shown name, scenes, eighths.
    entries: Vec<(String, String, usize, usize)>,
}

impl Groups {
    fn add(&mut self, key: &str, name: String, eighths: usize) {
        let at = self.entries.iter().position(|e| e.0 == key);
        let entry = match at {
            Some(i) => &mut self.entries[i],
            None => {
                self.entries.push((key.to_owned(), name, 0, 0));
                let last = self.entries.len() - 1;

                &mut self.entries[last]
            }
        };

        entry.2 += 1;
        entry.3 += eighths;
    }

    fn rows(&self) -> Vec<Vec<String>> {
        self.entries
            .iter()
            .map(|(_, name, scenes, eighths)| {
                vec![name.clone(), scenes.to_string(), length_text(*eighths)]
            })
            .collect()
    }
}

/// `part` of `whole` in percent with one decimal, `0.0` for no whole.
fn share_text(part: usize, whole: usize, language: Language) -> String {
    let share = match whole {
        0 => 0.0,
        _ => part as f64 * PERCENT / whole as f64,
    };
    let text = format!("{share:.SHARE_DECIMALS$}");

    match language {
        Language::German => text.replace('.', &GERMAN_DECIMAL.to_string()),
        Language::English => text,
    }
}
