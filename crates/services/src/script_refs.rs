//! Where the screenplay text names a scene or a character, and what a rename changes there
//! (D-08): scene heading lines (`INT. SÄNGERSAAL – TAG #12#`) and the cues of dialogue
//! (`ELISABETH`). Action and dialogue text is not searched: a name in a sentence may be
//! meant differently.

use klappe_model::{same_character_name, Character, Place, Project};
use klappe_script::{
    heading_place, is_omitted, number_token, parse, parse_located, same_number, scene_spans, Bare,
    Element, Located, SceneSpan, FORCE_CHARACTER,
};
use serde::Serialize;

const FORCE_HEADING: char = '.';

/// What a change replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeKind {
    /// The text of a scene heading.
    Heading,
    /// The `#12#` of a scene heading.
    Number,
    /// The name above a dialogue.
    Cue,
    /// A cue that names no character any more (DB-50): the text stays, the book asks for it
    /// again. `to` is empty.
    Unknown,
}

/// A change of the text, grouped for the warning: `count` places go from `from` to `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScriptChange {
    pub kind: ChangeKind,
    pub from: String,
    pub to: String,
    pub count: usize,
}

/// One line of the text that becomes another.
struct LineChange {
    line: usize,
    kind: ChangeKind,
    from: String,
    to: String,
    new_line: String,
}

/// The changes the new `number` and `heading` of the scene `id` make to the text. `line` is
/// the text line of the scene's heading; `None` (no heading known) changes nothing.
pub(crate) fn scene_changes(
    project: &Project,
    text: &str,
    line: Option<usize>,
    id: &str,
    number: &str,
    heading: &str,
) -> Vec<ScriptChange> {
    group(&scene_lines(project, text, line, id, number, heading))
}

/// The changes the new `name` of the character `id` makes to the text.
pub(crate) fn character_changes(
    project: &Project,
    text: &str,
    id: &str,
    name: &str,
) -> Vec<ScriptChange> {
    group(&cue_lines(project, text, id, name))
}

/// The cues of `text` that `before` knows and `after` does not (DB-50), by name as first
/// written, in book order. A cue of the name `renamed` is left out: the rename carries it.
pub(crate) fn lost_cues(
    before: &Project,
    after: &Project,
    text: &str,
    renamed: Option<&str>,
) -> Vec<ScriptChange> {
    let mut out: Vec<ScriptChange> = Vec::new();

    for cue in cue_names(&parse(text)) {
        let carried = renamed.is_some_and(|r| same_character_name(r, &cue));
        if carried || !before.knows_cue(&cue) || after.knows_cue(&cue) {
            continue;
        }
        match out.iter_mut().find(|c| same_character_name(&c.from, &cue)) {
            Some(found) => found.count += 1,
            None => out.push(ScriptChange {
                kind: ChangeKind::Unknown,
                from: cue,
                to: String::new(),
                count: 1,
            }),
        }
    }

    out
}

/// The text with the new `number` and `heading` of the scene `id`; `None` when nothing changes.
pub(crate) fn scene_text(
    project: &Project,
    text: &str,
    line: Option<usize>,
    id: &str,
    number: &str,
    heading: &str,
) -> Option<String> {
    rewrite(text, &scene_lines(project, text, line, id, number, heading))
}

/// The text with the new `name` of the character `id`; `None` when nothing changes.
pub(crate) fn character_text(
    project: &Project,
    text: &str,
    id: &str,
    name: &str,
) -> Option<String> {
    rewrite(text, &cue_lines(project, text, id, name))
}

/// The text with the place named `name` in every heading `place` is called by (K-30). Only the
/// place changes: prefix (`INT.`), time of day, number and notes stay. `None` when no heading
/// changes.
pub(crate) fn place_text(text: &str, place: &Place, name: &str) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut changes = Vec::new();

    for head in parse_located(text) {
        let Element::SceneHeading { text: old, .. } = &head.element else {
            continue;
        };
        let called = heading_place(old);
        if is_omitted(old) || called.is_empty() || !place.is_called(&called) || called == name {
            continue;
        }

        let line = head.lines.first().copied()?;
        let Some(new_line) = lines
            .get(line)
            .and_then(|raw| replace_place(raw, old, &called, name))
        else {
            continue;
        };

        changes.push(LineChange {
            line,
            kind: ChangeKind::Heading,
            from: called.into_owned(),
            to: name.to_owned(),
            new_line,
        });
    }

    rewrite(text, &changes)
}

/// How often the character's cue stands in the scene whose heading is on text line `line`.
pub(crate) fn cue_count(text: &str, line: Option<usize>, character: &Character) -> usize {
    let located = parse_located(text);
    let Some(range) = scene_range(&located, line) else {
        return 0;
    };

    located[range]
        .iter()
        .filter(|l| calls(&l.element, character))
        .count()
}

/// The ids of the project's characters whose cue stands in the scene whose heading is on text
/// line `line`, in the order of their first cue. A cue that no character of the project has
/// (by name) is left out.
pub(crate) fn speakers(text: &str, line: Option<usize>, project: &Project) -> Vec<String> {
    let located = parse_located(text);
    let Some(range) = scene_range(&located, line) else {
        return Vec::new();
    };

    let mut ids: Vec<String> = Vec::new();
    for located in &located[range] {
        let named = project
            .characters
            .iter()
            .find(|c| calls(&located.element, c));
        if let Some(character) = named.filter(|c| !ids.contains(&c.id)) {
            ids.push(character.id.clone());
        }
    }

    ids
}

/// Whether a scene heading of the script carries `number` (the case of a number is style).
pub(crate) fn has_number(text: &str, number: &str) -> bool {
    let number = number.trim();

    parse_located(text).iter().any(|l| {
        let Element::SceneHeading { number: n, .. } = &l.element else {
            return false;
        };

        n.as_deref().is_some_and(|n| same_number(n, number))
    })
}

/// Whether the element is a cue the character answers to: its name or an alias (DB-50).
pub(crate) fn calls(element: &Element, character: &Character) -> bool {
    match element {
        Element::Character { name, .. } => character.is_called(name),
        _ => false,
    }
}

/// The name of every cue of the book, one per cue, in book order. The extension (`V.O.`,
/// `CONT'D`) and the dual mark are no part of the name: the parser has split them off.
pub(crate) fn cue_names(script: &klappe_script::Script) -> Vec<String> {
    script
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Character { name, .. } => Some(name.to_string()),
            _ => None,
        })
        .collect()
}

/// Whether the element is a cue of `name` (the case of a cue is style).
pub(crate) fn names(element: &Element, name: &str) -> bool {
    let Element::Character { name: cue, .. } = element else {
        return false;
    };

    same_character_name(cue, name)
}

/// The elements after the heading on text line `line`, up to the next heading.
fn scene_range(located: &[Located], line: Option<usize>) -> Option<std::ops::Range<usize>> {
    scene_span(located, line?).map(|span| span.body)
}

/// The scene whose heading starts on text line `line`.
fn scene_span(located: &[Located], line: usize) -> Option<SceneSpan> {
    scene_spans(located)
        .into_iter()
        .find(|span| span.head.and_then(|h| located[h].lines.first()) == Some(&line))
}

fn scene_lines(
    project: &Project,
    text: &str,
    line: Option<usize>,
    id: &str,
    number: &str,
    heading: &str,
) -> Vec<LineChange> {
    let Some(scene) = project.scene(id) else {
        return Vec::new();
    };
    let (number, heading) = (number.trim(), heading.trim());
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let located = parse_located(text);
    let head = line
        .and_then(|line| scene_span(&located, line))
        .and_then(|span| located.get(span.head?));
    let Some((
        Element::SceneHeading {
            text: old,
            number: carried,
        },
        line,
    )) = head.and_then(|h| Some((&h.element, *h.lines.first()?)))
    else {
        return Vec::new();
    };
    let Some(raw) = lines.get(line) else {
        return Vec::new();
    };

    let mut new_line = raw.to_string();
    let mut changes = Vec::new();
    // A heading the user wrote on their own is left alone.
    if heading != scene.heading && old.trim() == scene.heading {
        if let Some(next) = replace_heading(&new_line, old, heading) {
            new_line = next;
            changes.push((ChangeKind::Heading, old.to_string(), heading.to_owned()));
        }
    }
    if number != scene.number {
        // The number as the heading carries it: `12A` of the register may be `#12a#`.
        let carried = carried.as_deref().unwrap_or(&scene.number);
        let (from, to) = (number_token(carried), number_token(number));
        let replaced = Bare::heading(&new_line)
            .replace(&from, &to)
            .filter(|_| from != to);
        if let Some(next) = replaced {
            new_line = next;
            changes.push((ChangeKind::Number, from, to));
        }
    }

    // A heading that no longer reads as one is forced with a dot.
    if !changes.is_empty() && !reads_as_heading(&new_line) {
        new_line.insert(0, FORCE_HEADING);
    }

    changes
        .into_iter()
        .map(|(kind, from, to)| LineChange {
            line,
            kind,
            from,
            to,
            new_line: new_line.clone(),
        })
        .collect()
}

/// Whether the line, with a dialogue under it, reads as a cue of `name`, not as a heading or
/// a cue of another name (`Anna (jung)` is `Anna` with an extension).
fn reads_as_cue(line: &str, name: &str) -> bool {
    let probe = format!("{}\nx\n", line.trim_end());

    matches!(
        parse(&probe).elements.first(),
        Some(Element::Character { name: n, .. }) if same_character_name(n, name)
    )
}

/// Whether `name` can be a cue at all, forced with `@` if need be: `Anna (jung)` cannot, it
/// reads as `Anna` with the extension `jung` in any spelling.
pub(crate) fn can_be_cue(name: &str) -> bool {
    reads_as_cue(&format!("{FORCE_CHARACTER}{name}"), name)
}

fn reads_as_heading(line: &str) -> bool {
    let probe = format!("{}\n\n", line.trim_end());

    matches!(
        parse(&probe).elements.first(),
        Some(Element::SceneHeading { .. })
    )
}

fn cue_lines(project: &Project, text: &str, id: &str, name: &str) -> Vec<LineChange> {
    let Some(character) = project.character(id) else {
        return Vec::new();
    };
    let name = name.trim();
    if name == character.name || name.is_empty() {
        return Vec::new();
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut changes = Vec::new();

    for located in parse_located(text) {
        let Element::Character { name: cue, .. } = &located.element else {
            continue;
        };
        let Some(line) = located.lines.first().copied() else {
            continue;
        };
        if !names(&located.element, &character.name) {
            continue;
        }

        // A cue in capitals stays in capitals.
        let to = match **cue == cue.to_uppercase() {
            true => name.to_uppercase(),
            false => name.to_owned(),
        };
        // Only the case of the name changed: the cue stays.
        if *cue == to {
            continue;
        }
        let replaced = lines
            .get(line)
            .and_then(|raw| Bare::of(raw).replace(cue, &to));
        let Some(mut new_line) = replaced else {
            continue;
        };
        // `Ext. Agentin` would read as a heading: forced with `@`, as a heading with `.`.
        if !reads_as_cue(&new_line, &to) {
            let indent = new_line.len() - new_line.trim_start().len();
            new_line.insert(indent, FORCE_CHARACTER);
        }
        changes.push(LineChange {
            line,
            kind: ChangeKind::Cue,
            from: cue.to_string(),
            to,
            new_line,
        });
    }

    changes
}

/// `raw` with the heading `old` replaced. An empty one (`.#12#`) has no text to replace: the
/// new heading goes in front of the number, and the dot that forced the empty heading goes.
fn replace_heading(raw: &str, old: &str, heading: &str) -> Option<String> {
    if !old.trim().is_empty() {
        return Bare::heading(raw).replace(old, heading);
    }

    Some(format!(
        "{heading} {}",
        raw.trim_start_matches(FORCE_HEADING)
    ))
}

/// The heading line `raw`, which reads as `old`, with `name` in place of its location
/// `place`; `None` if it is not there (a boneyard may hide it). Notes stay.
fn replace_place(raw: &str, old: &str, place: &str, name: &str) -> Option<String> {
    let bare = Bare::heading(raw);
    let at = bare.text().find(old)? + old.find(place)?;

    Some(bare.splice(at..at + place.len(), name))
}

/// Counts equal changes once: `3 × ANNA → ANNE`.
fn group(changes: &[LineChange]) -> Vec<ScriptChange> {
    let mut out: Vec<ScriptChange> = Vec::new();

    for change in changes {
        let same = |c: &&mut ScriptChange| {
            c.kind == change.kind && c.from == change.from && c.to == change.to
        };
        match out.iter_mut().find(same) {
            Some(found) => found.count += 1,
            None => out.push(ScriptChange {
                kind: change.kind,
                from: change.from.clone(),
                to: change.to.clone(),
                count: 1,
            }),
        }
    }

    out
}

/// The text with the lines replaced; the last change of a line wins (both of a heading's
/// changes carry the line as it ends up).
fn rewrite(text: &str, changes: &[LineChange]) -> Option<String> {
    if changes.is_empty() {
        return None;
    }
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();

    for change in changes {
        lines[change.line] = change.new_line.clone();
    }

    Some(lines.concat())
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_model::{FigureColor, Location, Scene};

    /// The heading line of the first scene.
    const HALL: Option<usize> = Some(0);

    const SCRIPT: &str = "INT. SAAL – TAG #12#\n\nElisabeth tritt ein.\n\nELISABETH\nGuten Tag.\n\nBURGVOGT\nHerrin.\n\nELISABETH (V.O.)\nWeiter.\n\nINT. HOF – NACHT #13#\n\nELISABETH\nHier.\n";

    fn project() -> Project {
        let mut p = Project::new("Film");
        p.locations.push(Location {
            id: "saal".into(),
            name: "Saal".into(),
            ..Default::default()
        });
        for (id, name) in [("elisabeth", "Elisabeth"), ("burgvogt", "Burgvogt")] {
            p.characters.push(Character {
                id: id.into(),
                name: name.into(),
                short: "X".into(),
                color: FigureColor::Red,
                ..Default::default()
            });
        }
        for (id, number, heading) in [
            ("m4djbtj6", "12", "INT. SAAL – TAG"),
            ("szene-013", "13", "INT. HOF – NACHT"),
        ] {
            p.scenes.push(Scene {
                id: id.into(),
                number: number.into(),
                heading: heading.into(),
                location: Some("saal".into()),
                plans: Vec::new(),
                ..Default::default()
            });
        }
        p
    }

    /// DB-50: a cue with an alias of the character is one of its speakers and cues.
    #[test]
    fn an_alias_cue_counts_for_the_character() {
        let mut p = project();
        let text = "INT. SAAL – TAG #12#\n\nLIESL (V.O.)\nHallo.\n\n";
        assert!(speakers(text, Some(0), &p).is_empty());

        p.characters[0].aliases.push("liesl".into());

        assert_eq!(speakers(text, Some(0), &p), ["elisabeth"]);
        assert_eq!(cue_count(text, Some(0), &p.characters[0]), 1);
    }

    /// Every cue of the character changes, in all scenes, in its own case.
    #[test]
    fn a_rename_changes_every_cue() {
        let p = project();

        let changes = character_changes(&p, SCRIPT, "elisabeth", "Elise");
        assert_eq!(
            changes,
            vec![ScriptChange {
                kind: ChangeKind::Cue,
                from: "ELISABETH".into(),
                to: "ELISE".into(),
                count: 3,
            },]
        );

        let text = character_text(&p, SCRIPT, "elisabeth", "Elise").unwrap();
        assert_eq!(text.matches("ELISE\n").count(), 2);
        assert!(text.contains("ELISE (V.O.)\n"));
        assert!(text.contains("Elisabeth tritt ein."));
        assert!(text.contains("BURGVOGT\n"));
    }

    /// Only the case of the name differs: the cues stay as they are.
    #[test]
    fn a_name_in_another_case_changes_nothing() {
        let p = project();

        assert!(character_changes(&p, SCRIPT, "elisabeth", "ELISABETH").is_empty());
        assert_eq!(character_text(&p, SCRIPT, "elisabeth", "ELISABETH"), None);
    }

    /// An empty heading (`.#12#`) is replaced as a whole.
    #[test]
    fn an_empty_old_heading_is_replaced() {
        let mut p = project();
        p.scenes[0].heading = String::new();
        let script = ".#12#\n\nA.\n";

        let text = scene_text(&p, script, HALL, "m4djbtj6", "12", "INT. NEU").unwrap();
        assert!(text.starts_with("INT. NEU #12#\n"), "{text:?}");
    }

    #[test]
    fn the_same_name_changes_nothing() {
        let p = project();

        assert!(character_changes(&p, SCRIPT, "elisabeth", " Elisabeth ").is_empty());
        assert_eq!(character_text(&p, SCRIPT, "elisabeth", "Elisabeth"), None);
        assert_eq!(character_text(&p, SCRIPT, "nobody", "X"), None);
    }

    #[test]
    fn a_new_heading_and_number_change_one_line() {
        let p = project();

        let changes = scene_changes(&p, SCRIPT, HALL, "m4djbtj6", "12A", "INT. SAAL – NACHT");
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].kind, ChangeKind::Heading);
        assert_eq!(changes[0].to, "INT. SAAL – NACHT");
        assert_eq!(changes[1].kind, ChangeKind::Number);
        assert_eq!(
            (changes[1].from.as_str(), changes[1].to.as_str()),
            ("#12#", "#12A#")
        );

        let text = scene_text(&p, SCRIPT, HALL, "m4djbtj6", "12A", "INT. SAAL – NACHT").unwrap();
        assert!(text.starts_with("INT. SAAL – NACHT #12A#\n"));
        assert!(text.contains("INT. HOF – NACHT #13#\n"));
    }

    /// The location alone, or the same heading, leaves the text as it is.
    #[test]
    fn an_unchanged_heading_changes_nothing() {
        let p = project();

        assert_eq!(
            scene_text(&p, SCRIPT, HALL, "m4djbtj6", "12", "INT. SAAL – TAG"),
            None
        );
    }

    /// A heading the user wrote differently in the script keeps its text; the number follows.
    #[test]
    fn an_own_script_heading_keeps_its_text() {
        let p = project();
        let script = SCRIPT.replace("INT. SAAL – TAG", "INT. GROSSER SAAL – TAG");

        let text = scene_text(&p, &script, HALL, "m4djbtj6", "14", "INT. SAAL – NACHT").unwrap();
        assert!(text.starts_with("INT. GROSSER SAAL – TAG #14#\n"));
    }

    /// A heading that would read as action gets the dot that forces it.
    #[test]
    fn a_heading_without_a_prefix_is_forced() {
        let p = project();

        let text = scene_text(&p, SCRIPT, HALL, "m4djbtj6", "12", "Der Saal").unwrap();
        assert!(text.starts_with(".Der Saal #12#\n"));
        assert!(matches!(
            parse(&text).elements.first(),
            Some(Element::SceneHeading { .. })
        ));
    }

    #[test]
    fn cues_are_counted_per_scene() {
        let p = project();
        let elisabeth = p.character("elisabeth").unwrap();

        assert_eq!(cue_count(SCRIPT, HALL, elisabeth), 2);
        let yard = SCRIPT.lines().position(|l| l.ends_with("#13#"));
        assert_eq!(cue_count(SCRIPT, yard, elisabeth), 1);
        assert_eq!(cue_count("", yard, elisabeth), 0);
        assert_eq!(cue_count(SCRIPT, None, elisabeth), 0);
    }

    /// The case of a scene number is style: every lookup by number treats "12a" as "12A".
    #[test]
    fn a_scene_number_is_matched_regardless_of_case() {
        let mut p = project();
        let text = "INT. SAAL – TAG #12a#\n\nELISABETH\nGuten Tag.\n";
        let elisabeth = p.character("elisabeth").unwrap().clone();
        p.scenes[0].number = "12A".into();

        assert!(has_number(text, "12A"));
        assert_eq!(cue_count(text, HALL, &elisabeth), 1);
        assert_eq!(speakers(text, HALL, &p), ["elisabeth"]);
        assert_eq!(
            scene_changes(&p, text, HALL, "m4djbtj6", "12A", "INT. SAAL – NACHT").len(),
            1
        );
    }

    /// The renumbering replaces the number the heading carries: `12A` of the register is
    /// `#12a#` in the book.
    #[test]
    fn a_renumber_replaces_the_number_in_its_case() {
        let mut p = project();
        let text = "INT. SAAL – TAG #12a#\n\nELISABETH\nGuten Tag.\n";
        p.scenes[0].number = "12A".into();

        let changes = scene_changes(&p, text, HALL, "m4djbtj6", "13", "INT. SAAL – NACHT");

        let kinds: Vec<ChangeKind> = changes.iter().map(|c| c.kind).collect();
        assert_eq!(kinds, [ChangeKind::Heading, ChangeKind::Number]);
        assert_eq!(changes[1].from, "#12a#");
    }

    /// The book already carries the new spelling: nothing to change.
    #[test]
    fn a_renumber_to_the_spelling_the_book_has_changes_nothing() {
        let mut p = project();
        let text = "INT. SAAL – TAG #12a#\n\nELISABETH\nGuten Tag.\n";
        p.scenes[0].number = "12A".into();

        let changes = scene_changes(&p, text, HALL, "m4djbtj6", "12a", "INT. SAAL – TAG");

        assert!(changes.is_empty(), "{changes:?}");
    }
}

/// A note anywhere in a cue or heading: renaming gives, without the notes, what it gives
/// without them, and every note stays in its order.
#[cfg(test)]
mod note_tests {
    use super::*;
    use klappe_model::{FigureColor, Scene};
    use klappe_script::{inline_notes, plain_text};

    const NOTES: [&str; 4] = ["[[x]]", "[[ANNA?]]", "[[SAAL (a) #1#]]", "[[a]] [[b]]"];
    const CUES: [&str; 4] = ["ANNA", "ANNA (V.O.)", "@Anna (OFF) ^", "ANNA (ANNA)"];
    const HEADINGS: [&str; 4] = [
        "INT. SAAL - TAG",
        "INT. *SAAL* - TAG #12#",
        ".SAAL - TAG",
        "INNEN SAAL – NACHT #12#",
    ];
    const HALL: Option<usize> = Some(0);

    fn project() -> Project {
        let mut p = Project::new("Film");
        p.characters.push(Character {
            id: "anna".into(),
            name: "Anna".into(),
            short: "A".into(),
            color: FigureColor::Red,
            ..Default::default()
        });
        p.scenes.push(Scene {
            id: "s".into(),
            number: "12".into(),
            heading: "INT. SAAL - TAG".into(),
            ..Default::default()
        });
        p
    }

    fn variants(line: &str) -> Vec<String> {
        let mut places: Vec<usize> = line.char_indices().map(|(at, _)| at).collect();
        places.push(line.len());
        let mut out = Vec::new();

        for at in places {
            let (head, tail) = line.split_at(at);
            // A blank between two notes is one of the text's, unless beside another.
            let edge = head.is_empty() || head.ends_with(' ');
            let edge = edge || tail.is_empty() || tail.starts_with(' ');
            for note in NOTES.iter().filter(|n| edge || !n.contains("]] [[")) {
                out.push(format!("{head}{note}{tail}"));
                if tail.is_empty() || tail.starts_with(' ') {
                    out.push(format!("{head} {note}{tail}"));
                }
            }
        }

        out
    }

    fn notes(text: &str) -> Vec<String> {
        text.lines().flat_map(inline_notes).collect()
    }

    /// The text `change` makes of `doc` with each variant, without notes, against `doc` of
    /// the bare line.
    fn check(
        lines: &[&str],
        doc: impl Fn(&str) -> String,
        change: impl Fn(&str) -> Option<String>,
    ) {
        let mut failed = Vec::new();

        for line in lines {
            let base = doc(line);
            let wanted = change(&base).unwrap_or(base);
            for variant in variants(line) {
                let text = doc(&variant);
                let got = change(&text).unwrap_or_else(|| text.clone());
                if plain_text(&got) != plain_text(&wanted) || notes(&got) != notes(&text) {
                    failed.push(format!("{variant:?} -> {got:?}"));
                    break;
                }
            }
        }

        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[test]
    fn renaming_a_figure_keeps_every_note() {
        let p = project();

        check(
            &CUES,
            |cue| format!("INT. SAAL - TAG\n\n{cue}\nJa.\n"),
            |text| character_text(&p, text, "anna", "Karl"),
        );
    }

    #[test]
    fn renaming_a_place_keeps_every_note() {
        let place = Place {
            id: "p".into(),
            name: "SAAL".into(),
            variants: vec!["*SAAL*".into()],
            location: None,
            group: None,
        };

        check(
            &HEADINGS,
            |heading| format!("{heading}\n\nAnna.\n"),
            |text| place_text(text, &place, "HALLE"),
        );
    }

    #[test]
    fn editing_number_and_heading_keeps_every_note() {
        let p = project();

        check(
            &["INT. SAAL - TAG #12#", "INT. SAAL - TAG #12# "],
            |heading| format!("{heading}\n\nAnna.\n"),
            |text| scene_text(&p, text, HALL, "s", "13", "INT. HOF - TAG"),
        );
    }
}
