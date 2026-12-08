//! "Go to" (K-48): where a scene, a page or a minute of the screenplay lies, worded for the
//! window's bar. The input is read by `klappe_script::read_wish`; the places come from the
//! last layout (`paginate`).
//!
//! ```text
//! "12"      ─►  Scene 12 · INT. HAUS - TAG        line of the heading
//! "S. 30"   ─►  Page 30 · Scene 41                line of the page's first line
//! "42 min"  ─►  Minute 42 · Scene 38              scene whose running sum reaches 42:00
//! ```

use klappe_script::{outline, read_wish, same_number, title_page_lines, EntryKind, Wish};

use super::Session;
use crate::catalog::Language;
use crate::sheet_time::show_prestop;

/// Seconds of one eighth of a page: a page is a minute.
const EIGHTH_SECONDS: f64 = 7.5;

const SECONDS_PER_MINUTE: u32 = 60;

/// Where "go to" lands and what the bar says about it.
#[derive(Debug, Clone, PartialEq)]
pub enum Goto {
    /// Nothing typed.
    Idle,
    /// Nothing to go to; the reason.
    Refused(String),
    Found(Spot),
}

/// A place in the screenplay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spot {
    /// The text line (from 0) to put the cursor at.
    pub line: usize,
    /// The page it lies on, from 1; 0 without a layout.
    pub page: usize,
    /// `Scene 12 · INT. HAUS - TAG`, `Page 30 · Scene 41`, `Minute 42 · Scene 38`.
    pub text: String,
}

/// A scene of the book as "go to" counts it.
struct Stop {
    number: String,
    heading: String,
    line: usize,
    page: usize,
    seconds: f64,
}

/// `seconds` as `42` minutes, or `42:30`.
fn clock(seconds: u32) -> String {
    match seconds % SECONDS_PER_MINUTE {
        0 => (seconds / SECONDS_PER_MINUTE).to_string(),
        rest => format!("{}:{rest:02}", seconds / SECONDS_PER_MINUTE),
    }
}

/// The text of `key` with the scene filled in: its number, or its heading with the text of
/// `<key>Head` when the book gave it no number.
fn with_scene(language: Language, key: &str, stop: &Stop) -> String {
    if stop.number.is_empty() {
        return language
            .text(&format!("{key}Head"))
            .replace("{scene}", &stop.heading);
    }

    language.text(key).replace("{scene}", &stop.number)
}

impl Session {
    /// The scenes with a heading in the text, in order, with their length in seconds: the
    /// pre-stop of their sheet, else their length in the last layout.
    fn stops(&self) -> Vec<Stop> {
        let entries = outline(self.script_text());
        let scenes: Vec<_> = entries
            .iter()
            .filter(|e| e.kind == EntryKind::Scene)
            .collect();
        let numbered = scenes.iter().any(|e| e.number.is_some());
        let pages = self.script_pages();
        let prestops: Vec<_> = self
            .heading_lines()
            .into_iter()
            .zip(&self.project.scenes)
            .filter_map(|(line, entry)| Some((line?, entry.sheet.prestop_s?)))
            .collect();

        scenes
            .iter()
            .enumerate()
            .map(|(at, e)| {
                let span = pages.and_then(|p| p.scenes.iter().find(|s| s.line == e.line));
                let layout = span.map_or(0.0, |s| s.eighths as f64 * EIGHTH_SECONDS);
                let prestop = prestops.iter().find(|(line, _)| *line == e.line);
                // A book that was never numbered has its scenes counted.
                let number = match (&e.number, numbered) {
                    (Some(number), _) => number.clone(),
                    (None, false) => (at + 1).to_string(),
                    (None, true) => String::new(),
                };

                Stop {
                    number,
                    heading: e.text.clone(),
                    line: e.line,
                    page: span.map_or(0, |s| s.page),
                    seconds: prestop.map_or(layout, |(_, s)| f64::from(*s)),
                }
            })
            .collect()
    }

    /// Where `input` goes to, worded in `language`.
    pub fn goto(&self, input: &str, language: Language) -> Goto {
        if input.trim().is_empty() {
            return Goto::Idle;
        }

        let t = |key: &str| language.text(key);
        let Some(wish) = read_wish(input) else {
            return Goto::Refused(t("goto.unclear"));
        };
        let stops = self.stops();
        if stops.is_empty() {
            return Goto::Refused(t("goto.empty"));
        }

        match wish {
            Wish::Scene(number) => scene_aim(&stops, &number, language),
            Wish::Page(page) => self.page_aim(&stops, &page, language),
            Wish::Minute(seconds) => minute_aim(&stops, seconds, language),
        }
    }

    /// The first line of page 1: below the title page, at its first text.
    fn first_line(&self) -> usize {
        let text = self.script_text();
        let from = title_page_lines(text);

        text.lines()
            .enumerate()
            .skip(from)
            .find(|(_, line)| !line.trim().is_empty())
            .map_or(from, |(at, _)| at)
    }

    /// The pages as printed: `(place in the row, label, first line)`.
    fn printed_pages(&self) -> Vec<(usize, String, usize)> {
        let Some(pages) = self.script_pages() else {
            return Vec::new();
        };
        let first = (1, "1".to_owned(), self.first_line());

        std::iter::once(first)
            .chain(
                pages
                    .breaks
                    .iter()
                    .map(|b| (b.page, b.label.clone(), b.line)),
            )
            .collect()
    }

    /// `page` is the number as printed: `3`, `2A`. The spot's page is its place in the row,
    /// which the print view counts by.
    fn page_aim(&self, stops: &[Stop], page: &str, language: Language) -> Goto {
        let t = |key: &str| language.text(key);
        let printed = self.printed_pages();
        let Some((place, label, line)) = printed.iter().find(|(_, l, _)| same_number(l, page))
        else {
            let count = self.script_pages().map_or(0, |p| p.pages);

            return Goto::Refused(
                t("goto.noPage")
                    .replace("{page}", page)
                    .replace("{pages}", &count.to_string()),
            );
        };
        let text = match stops.iter().rev().find(|s| s.line <= *line) {
            Some(stop) => with_scene(language, "goto.pageScene", stop),
            None => t("goto.page"),
        };

        Goto::Found(Spot {
            line: *line,
            page: *place,
            text: text.replace("{page}", label),
        })
    }
}

fn scene_aim(stops: &[Stop], number: &str, language: Language) -> Goto {
    let t = |key: &str| language.text(key);
    let Some(stop) = stops.iter().find(|s| same_number(&s.number, number)) else {
        return Goto::Refused(t("goto.noScene").replace("{scene}", number));
    };

    Goto::Found(Spot {
        line: stop.line,
        page: stop.page,
        text: t("goto.scene")
            .replace("{scene}", &stop.number)
            .replace("{heading}", &stop.heading),
    })
}

/// The scene in which the running sum of the lengths reaches `seconds`.
fn minute_aim(stops: &[Stop], seconds: u32, language: Language) -> Goto {
    let t = |key: &str| language.text(key);
    let mut sum = 0.0;
    let reached = stops.iter().find(|s| {
        sum += s.seconds;

        sum >= f64::from(seconds)
    });
    let Some(stop) = reached else {
        // The sum is whole seconds or half; the end is shown to the second below.
        let end = sum.floor() as u32;

        return Goto::Refused(
            t("goto.pastEnd")
                .replace("{minute}", &clock(seconds))
                .replace("{end}", &show_prestop(Some(end))),
        );
    };

    Goto::Found(Spot {
        line: stop.line,
        page: stop.page,
        text: with_scene(language, "goto.minute", stop).replace("{minute}", &clock(seconds)),
    })
}
