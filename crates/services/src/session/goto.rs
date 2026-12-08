//! "Go to" (K-48): where a scene, a page or a minute of the screenplay lies, worded for the
//! window's bar. The input is read by `klappe_script::read_wish`; the places come from the
//! last layout (`paginate`).
//!
//! ```text
//! "12"      ─►  Scene 12 · INT. HAUS - TAG        line of the heading
//! "S. 30"   ─►  Page 30 · Scene 41                line of the page's first line
//! "42 min"  ─►  Minute 42 · Scene 38              scene whose running sum reaches 42:00
//! ```

use klappe_script::{outline, read_wish, same_number, EntryKind, Wish};

use super::Session;
use crate::catalog::Language;
use crate::script_pages::ScriptPages;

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

/// The line the pages' `page` starts at, `None` for a page the layout does not have.
fn page_line(pages: &ScriptPages, page: usize) -> Option<usize> {
    if page == 1 {
        return Some(0);
    }

    pages.breaks.iter().find(|b| b.page == page).map(|b| b.line)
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
            Wish::Page(page) => self.page_aim(&stops, page, language),
            Wish::Minute(seconds) => minute_aim(&stops, seconds, language),
        }
    }

    fn page_aim(&self, stops: &[Stop], page: usize, language: Language) -> Goto {
        let t = |key: &str| language.text(key);
        let pages = self.script_pages();
        let Some(line) = pages.and_then(|p| page_line(p, page)) else {
            let count = pages.map_or(0, |p| p.pages);

            return Goto::Refused(
                t("goto.noPage")
                    .replace("{page}", &page.to_string())
                    .replace("{pages}", &count.to_string()),
            );
        };
        let scene = stops.iter().rev().find(|s| s.line <= line);
        let text = match scene {
            Some(s) => t("goto.pageScene").replace("{scene}", &s.number),
            None => t("goto.page"),
        };

        Goto::Found(Spot {
            line,
            page,
            text: text.replace("{page}", &page.to_string()),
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
                .replace("{end}", &clock_exact(end)),
        );
    };

    Goto::Found(Spot {
        line: stop.line,
        page: stop.page,
        text: t("goto.minute")
            .replace("{minute}", &clock(seconds))
            .replace("{scene}", &stop.number),
    })
}

/// `seconds` as `m:ss`.
fn clock_exact(seconds: u32) -> String {
    format!(
        "{}:{:02}",
        seconds / SECONDS_PER_MINUTE,
        seconds % SECONDS_PER_MINUTE
    )
}
