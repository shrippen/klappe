//! What the screenplay outline shows beside each entry (DB-20, DB-21): its length from the
//! last page layout, its printed number and the key a folded section is remembered by. The
//! window and the terminal take them from here and only show and fold.

use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, HashSet};

use klappe_script::{length_text, Entry, EntryKind};

use crate::script_pages::{SceneSpan, ScriptPages};

/// What the outline shows for one entry, in the order of the entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineInfo {
    /// A scene's own length, a section's total of its scenes; empty without a layout, for
    /// a scene the layout does not know yet and for a synopsis.
    pub length: String,
    /// The number a scene is printed with: its own, else its place among the headings; `None`
    /// for sections and synopses.
    pub number: Option<String>,
    /// What a folded section is remembered by: its level and title, from the second like
    /// section on with a number (`1Akt I#2`), which changes when a like section before it
    /// comes or goes. Renaming it opens it. Empty for scenes and synopses.
    pub key: String,
}

/// The page span of the scene of `entry` in the last layout: by position while the layout
/// has as many scenes as the text, else by the heading's line (typing since).
fn span_of<'a>(pages: &'a ScriptPages, scenes: usize, entry: &Entry) -> Option<&'a SceneSpan> {
    if pages.scenes.len() == scenes {
        return pages.scenes.get(entry.scene?);
    }

    pages.scenes.iter().find(|s| s.line == entry.line)
}

/// The key of `entry`, not one of `taken`: the list's rows are told apart by it.
fn key_of(entry: &Entry, taken: &mut HashSet<String>) -> String {
    let EntryKind::Section(level) = entry.kind else {
        return String::new();
    };
    let plain = format!("{level}{}", entry.text);

    // Counted on past a title that itself ends like a number.
    let mut key = plain.clone();
    let mut nth = 1;
    while !taken.insert(key.clone()) {
        nth += 1;
        key = format!("{plain}#{nth}");
    }
    key
}

/// The length, the number and the fold key of every entry of `entries`, by index.
pub fn outline_info(entries: &[Entry], pages: Option<&ScriptPages>) -> Vec<OutlineInfo> {
    let scenes = entries.iter().filter(|e| e.scene.is_some()).count();
    let spans: Vec<Option<&SceneSpan>> = entries
        .iter()
        .map(|e| pages.and_then(|p| span_of(p, scenes, e)))
        .collect();

    let mut headings = 0;
    let mut keys = HashSet::new();

    entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let length = match e.kind {
                EntryKind::Scene => spans[i].map(|s| s.length.clone()).unwrap_or_default(),
                EntryKind::Section(_) => section_length(entries, &spans, e),
                EntryKind::Synopsis => String::new(),
            };

            let number = (e.kind == EntryKind::Scene).then(|| {
                headings += 1;
                e.number.clone().unwrap_or_else(|| headings.to_string())
            });

            OutlineInfo {
                length,
                number,
                key: key_of(e, &mut keys),
            }
        })
        .collect()
}

/// What `refold` keeps between two states of an outline; the default knows nothing.
#[derive(Debug, Default, PartialEq)]
pub struct FoldMemory {
    /// The sections last seen, by level and title, each group in text order.
    seen: HashMap<Title, Vec<Like>>,
    /// Folded sections with scenes whose title is gone, for now or for good. A heading being
    /// typed in front of one hides its title until Enter.
    lost: Vec<(Title, Like)>,
}

type Title = (usize, String);

/// One of the sections with the same level and title, with what its scenes are known by.
#[derive(Debug, PartialEq)]
struct Like {
    key: String,
    ids: Vec<String>,
    headings: Vec<String>,
}

/// The sections of `entries`; `ids` holds the register's id of a scene by its heading line.
fn like_sections(entries: &[Entry], ids: &HashMap<usize, String>) -> HashMap<Title, Vec<Like>> {
    let mut groups: HashMap<_, Vec<_>> = HashMap::new();
    let mut taken = HashSet::new();

    for section in entries {
        let EntryKind::Section(level) = section.kind else {
            continue;
        };
        let inside =
            |e: &&Entry| e.scene.is_some() && e.line > section.line && e.line < section.end;
        let scenes: Vec<&Entry> = entries.iter().filter(inside).collect();
        let group = groups.entry((level, section.text.clone())).or_default();

        group.push(Like {
            key: key_of(section, &mut taken),
            ids: scenes
                .iter()
                .filter_map(|e| ids.get(&e.line).cloned())
                .collect(),
            headings: scenes.iter().map(|e| e.text.clone()).collect(),
        });
    }
    groups
}

/// How many of `was` are in `now`, each counted once.
fn shared(was: &[String], now: &[String]) -> usize {
    let mut left: Vec<&String> = now.iter().collect();

    was.iter()
        .filter(|w| {
            let found = left.iter().position(|n| n == w);
            found.map(|i| left.swap_remove(i)).is_some()
        })
        .count()
}

/// Shared ids count before shared headings.
fn shared_scenes(was: &Like, now: &Like) -> (usize, usize) {
    (
        shared(&was.ids, &now.ids),
        shared(&was.headings, &now.headings),
    )
}

/// Whether both start with the same scene, by id, else by heading.
fn same_start(was: &Like, now: &Like) -> bool {
    match (was.ids.first(), now.ids.first()) {
        (Some(w), Some(n)) => w == n,
        _ => was
            .headings
            .first()
            .is_some_and(|w| now.headings.first() == Some(w)),
    }
}

/// The same first scene counts before shared ones: a section's heading stands before it, so
/// of a section split in two (`Akt: x y z` to `Akt: x`, `Akt: y z`) it is the first part.
fn likeness(was: &Like, now: &Like) -> (bool, usize, usize) {
    let (ids, headings) = shared_scenes(was, now);

    (same_start(was, now), ids, headings)
}

/// Which of `now` each of `was` is, as `(was, now)`, and how many of these pairs share
/// scenes: those come first, the most alike before others, the nearer place on a tie. The
/// rest goes by order.
fn same_sections(was: &[Like], now: &[Like]) -> (Vec<(usize, usize)>, usize) {
    let mut alike = Vec::new();
    for (i, w) in was.iter().enumerate() {
        for (j, n) in now.iter().enumerate() {
            let score = likeness(w, n);
            if score != (false, 0, 0) {
                alike.push((Reverse(score), i.abs_diff(j), i, j));
            }
        }
    }
    alike.sort_unstable();

    let mut pairs = Vec::new();
    let mut free_was: BTreeSet<usize> = (0..was.len()).collect();
    let mut free_now: BTreeSet<usize> = (0..now.len()).collect();
    for (_, _, i, j) in alike {
        if free_was.contains(&i) && free_now.contains(&j) {
            free_was.remove(&i);
            free_now.remove(&j);
            pairs.push((i, j));
        }
    }

    let by_scenes = pairs.len();
    pairs.extend(free_was.into_iter().zip(free_now));
    (pairs, by_scenes)
}

impl FoldMemory {
    /// The keys of `now` that fold the sections of `title` that were folded; `gone` takes the
    /// keys that no longer mean the section they were set on.
    fn carry(
        &mut self,
        title: &Title,
        sections: &HashMap<Title, Vec<Like>>,
        collapsed: &HashSet<String>,
        gone: &mut HashSet<String>,
    ) -> Vec<String> {
        let now = sections.get(title).map_or(&[][..], Vec::as_slice);
        let was = self.seen.remove(title).unwrap_or_default();
        let (pairs, by_scenes) = same_sections(&was, now);
        let mut folded: Vec<String> = pairs
            .iter()
            .filter(|&&(i, _)| collapsed.contains(&was[i].key))
            .map(|&(_, j)| now[j].key.clone())
            .collect();

        // A lost section is back: its scenes stand under the title again, more of them than
        // under any other one of its level (deeper and higher ones hold them by nesting).
        let known: HashSet<usize> = pairs[..by_scenes].iter().map(|&(_, j)| j).collect();
        self.lost.retain(|(lost_title, lost)| {
            let others = sections
                .iter()
                .filter(|(other, _)| other.0 == lost_title.0 && *other != lost_title);
            let elsewhere = others
                .flat_map(|(_, group)| group)
                .map(|s| shared_scenes(lost, s))
                .max()
                .unwrap_or_default();
            let back = now.iter().enumerate().find(|(j, n)| {
                lost_title == title && !known.contains(j) && shared_scenes(lost, n) > elsewhere
            });
            folded.extend(back.map(|(_, n)| n.key.clone()));
            back.is_none()
        });

        // Keys change only for a title seen before and still there: without a section of it,
        // the key of an empty one stays, for when it returns.
        if !was.is_empty() && !now.is_empty() {
            gone.extend(was.iter().chain(now).map(|s| s.key.clone()));
        }
        let paired: HashSet<usize> = pairs.iter().map(|&(i, _)| i).collect();
        for (i, section) in was.into_iter().enumerate() {
            let folded_away = !paired.contains(&i) && collapsed.contains(&section.key);
            if folded_away && !section.headings.is_empty() {
                gone.insert(section.key.clone());
                self.lost.push((title.clone(), section));
            }
        }

        folded
    }
}

/// The keys of the folded sections as `entries` name them, after `memory` saw the outline they
/// were set on. Sections with the same title are known by their scenes (`ids`: the register's
/// id of a scene by its heading line, else its heading), then by their order.
pub fn refold(
    collapsed: &HashSet<String>,
    memory: &mut FoldMemory,
    entries: &[Entry],
    ids: &HashMap<usize, String>,
) -> HashSet<String> {
    if collapsed.is_empty() && memory.lost.is_empty() {
        *memory = FoldMemory::default();
        return HashSet::new();
    }
    let mut now = like_sections(entries, ids);
    let titles: HashSet<Title> = memory.seen.keys().chain(now.keys()).cloned().collect();
    let mut gone = HashSet::new();
    let mut folded = Vec::new();

    for title in &titles {
        folded.extend(memory.carry(title, &now, collapsed, &mut gone));
    }
    memory.seen = std::mem::take(&mut now);

    let untouched = collapsed.iter().filter(|k| !gone.contains(*k));
    untouched.cloned().chain(folded).collect()
}

/// The total of the scenes inside `section`, empty when none is laid out.
fn section_length(entries: &[Entry], spans: &[Option<&SceneSpan>], section: &Entry) -> String {
    let total: usize = entries
        .iter()
        .zip(spans)
        .filter(|(e, _)| e.scene.is_some() && e.line > section.line && e.line < section.end)
        .filter_map(|(_, span)| span.map(|s| s.eighths))
        .sum();

    match total {
        0 => String::new(),
        _ => length_text(total),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_script::outline;

    const BOOK: &str = "# Akt I\n\n= Es beginnt.\n\nINT. SAAL - TAG\n\nSie kommt an.\n\nEXT. HOF - NACHT\n\nEr geht.\n";

    fn pages(scenes: Vec<SceneSpan>) -> ScriptPages {
        ScriptPages {
            breaks: vec![],
            scenes,
            pages: 1,
            eighths: 9,
            minutes: 1.0,
            length: String::new(),
        }
    }

    fn span(line: usize, eighths: usize, length: &str) -> SceneSpan {
        SceneSpan {
            line,
            page: 1,
            eighths,
            length: length.into(),
        }
    }

    fn lengths(pages: Option<&ScriptPages>) -> Vec<String> {
        let info = outline_info(&outline(BOOK), pages);

        info.into_iter().map(|i| i.length).collect()
    }

    /// A section totals its scenes, a scene shows its own, a synopsis none.
    #[test]
    fn a_section_totals_its_scenes() {
        let laid = pages(vec![span(4, 4, "4/8"), span(8, 5, "5/8")]);

        assert_eq!(lengths(Some(&laid)), ["1 1/8", "", "4/8", "5/8"]);
    }

    /// Without a layout nothing has a length.
    #[test]
    fn no_layout_no_length() {
        assert_eq!(lengths(None), ["", "", "", ""]);
    }

    /// With another scene count than the text, a scene is found by its heading line.
    #[test]
    fn a_stale_layout_is_matched_by_line() {
        let laid = pages(vec![span(8, 5, "5/8")]);

        assert_eq!(lengths(Some(&laid)), ["5/8", "", "", "5/8"]);
    }

    /// Only sections have a key: their level and title.
    #[test]
    fn only_sections_have_a_key() {
        let keys: Vec<_> = outline_info(&outline(BOOK), None)
            .into_iter()
            .map(|i| i.key)
            .collect();

        assert_eq!(keys, ["1Akt I", "", "", ""]);
    }

    /// Like sections are told apart by a running number, also from a title that looks like one.
    #[test]
    fn like_sections_have_their_own_key() {
        let text = "# Akt I\n\n# Akt I#2\n\n# Akt I\n\n# Akt I\n\n## Akt I\n";

        let keys: Vec<_> = outline_info(&outline(text), None)
            .into_iter()
            .map(|i| i.key)
            .collect();

        assert_eq!(
            keys,
            ["1Akt I", "1Akt I#2", "1Akt I#3", "1Akt I#4", "2Akt I"]
        );
    }

    /// Outline text written short: `A` is the section "Akt", `B` "Bild", `C` "Teil" one level
    /// down, `x` a scene `INT. x`.
    fn book(parts: &str) -> Vec<Entry> {
        let text: String = parts
            .split_whitespace()
            .map(|p| match p {
                "A" => "# Akt\n\n".to_string(),
                "B" => "# Bild\n\n".to_string(),
                "C" => "## Teil\n\n".to_string(),
                _ => format!("INT. {p}\n\n"),
            })
            .collect();

        outline(&text)
    }

    /// The keys folded after the book went through `states`.
    fn through(keys: &[&str], states: &[&str]) -> Vec<String> {
        let mut keys = keys.iter().map(|k| k.to_string()).collect();
        let mut memory = FoldMemory::default();
        for state in states {
            keys = refold(&keys, &mut memory, &book(state), &HashMap::new());
        }

        let mut out: Vec<_> = keys.into_iter().collect();
        out.sort();
        out
    }

    fn folded(keys: &[&str], before: &str, after: &str) -> Vec<String> {
        through(keys, &[before, after])
    }

    const FIRST: &str = "1Akt";
    const SECOND: &str = "1Akt#2";
    const THIRD: &str = "1Akt#3";

    #[test]
    fn a_third_like_section_before_leaves_the_folded_one_folded() {
        assert_eq!(folded(&[FIRST], "A x A y", "A z A x A y"), [SECOND]);
        assert_eq!(folded(&[SECOND], "A x A y", "A A x A y"), [THIRD]);
        // A key left over from an earlier section does not fold the new one.
        assert_eq!(folded(&[FIRST, THIRD], "A x A y", "A x A y A z"), [FIRST]);
    }

    #[test]
    fn swapped_twins_keep_their_state() {
        assert_eq!(folded(&[FIRST], "A x A y", "A y A x"), [SECOND]);
        assert_eq!(folded(&[SECOND], "A x A y", "A y A x"), [FIRST]);
    }

    #[test]
    fn a_deleted_first_twin_leaves_the_other_as_it_was() {
        assert_eq!(folded(&[SECOND], "A x A y", "A y"), [FIRST]);
        assert!(folded(&[FIRST], "A x A y", "A y").is_empty());
    }

    #[test]
    fn changed_scenes_leave_the_section_folded() {
        // Typed below, a scene added, removed, renamed.
        assert_eq!(folded(&[SECOND], "A x A y", "A x q A y"), [SECOND]);
        assert_eq!(folded(&[SECOND], "A x A y", "A x A y q"), [SECOND]);
        assert_eq!(folded(&[SECOND], "A x A y q", "A x A q"), [SECOND]);
        assert_eq!(folded(&[SECOND], "A x A y", "A x A q"), [SECOND]);
        assert_eq!(folded(&[SECOND], "A x A y", "A x A"), [SECOND]);
    }

    /// Nothing tells them apart: the order counts.
    #[test]
    fn empty_or_like_filled_twins_go_by_order() {
        assert_eq!(folded(&[SECOND], "A A", "A A A"), [SECOND]);
        assert_eq!(folded(&[FIRST], "A x A x", "A x A x A x"), [FIRST]);
        assert_eq!(folded(&[SECOND], "A x A x", "A x"), Vec::<String>::new());
    }

    #[test]
    fn a_title_of_its_own_stays_as_it_was() {
        assert_eq!(folded(&[FIRST], "A x", "w A q"), [FIRST]);
        // Renamed it is open, renamed back folded, with or without scenes.
        assert!(folded(&[FIRST], "A x", "B x").is_empty());
        assert_eq!(through(&[FIRST], &["A x", "B x", "A x"]), [FIRST]);
        assert_eq!(through(&[FIRST], &["A", "B", "A"]), [FIRST]);
        assert_eq!(folded(&[], "A x A y", "A y A x"), Vec::<String>::new());
    }

    /// While a heading is typed in front of a folded one, its title is hidden.
    #[test]
    fn a_section_keeps_its_state_while_its_title_is_hidden() {
        assert_eq!(through(&[FIRST], &["A x", "B x", "A A x"]), [SECOND]);
        assert_eq!(
            through(&[FIRST], &["A x A y", "B x A y", "A A x A y"]),
            [SECOND]
        );
    }

    /// A heading splits its twin: the part that keeps the first scene is the section.
    #[test]
    fn a_split_section_stays_at_its_start() {
        assert_eq!(folded(&[FIRST], "A x y z", "A x A y z"), [FIRST]);
        assert_eq!(folded(&[FIRST], "A x A y z", "A x y z"), [FIRST]);
        let renamed = ["A x y z", "A x A y z", "A x B y z"];
        assert_eq!(through(&[FIRST], &renamed), [FIRST]);
    }

    /// Scenes still under another title do not bring a section back.
    #[test]
    fn a_renamed_section_takes_its_scenes() {
        let states = ["A x y", "B x y", "B x y A", "B x y A x"];
        assert!(through(&[FIRST], &states).is_empty());
        // One like heading elsewhere does not hold it back, nor does a section inside it.
        assert_eq!(through(&[FIRST], &["A x q", "B w", "B x A x q"]), [FIRST]);
        assert_eq!(through(&[FIRST], &["A C x", "B C x", "A C x"]), [FIRST]);
    }

    /// The register's ids tell twins with the same headings apart.
    #[test]
    fn scene_ids_count_before_headings() {
        let entries = book("A x A x");
        let ids = |ids: [&str; 2]| -> HashMap<usize, String> {
            let scenes = entries.iter().filter(|e| e.scene.is_some());
            scenes.map(|e| e.line).zip(ids.map(String::from)).collect()
        };
        let mut memory = FoldMemory::default();
        let keys = HashSet::from([FIRST.to_string()]);
        let keys = refold(&keys, &mut memory, &entries, &ids(["1", "2"]));

        assert_eq!(
            refold(&keys, &mut memory, &entries, &ids(["2", "1"])),
            HashSet::from([SECOND.to_string()])
        );
    }
}
