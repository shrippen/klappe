//! A character's sides (DB-62): the text of the scenes they speak in, whole, to be laid out
//! as a screenplay of its own.
//!
//! ```text
//! book ─► scenes with a cue of the figure ─► text (headings numbered as in the book)
//!      ─► lay_out ─► PDF headed with the figure's name
//! ```

use klappe_model::{same_character_name, Project};
use klappe_script::{
    numbered_head, parse_located, scene_spans, strip_notes, unify_newlines, Element, Located,
};

use crate::error::ServiceError;
use crate::scene_number::printed_numbers;
use crate::script_refs::names;

/// The sides of one figure.
pub(crate) struct Sides {
    /// The name the pages are headed with: the character's, else the cue as the book has it.
    pub(crate) name: String,
    pub(crate) text: String,
}

/// The sides of `figure`, a character's name or alias, else a cue of the book that no
/// character answers to.
pub(crate) fn sides(text: &str, project: &Project, figure: &str) -> Result<Sides, ServiceError> {
    let text = unify_newlines(text);
    let located = parse_located(&text);
    let (name, cues) = figure_cues(&located, project, figure)
        .ok_or_else(|| ServiceError::NoCharacter(figure.to_owned()))?;

    let lines: Vec<&str> = text.split('\n').collect();
    let chunks = scene_chunks(&located, lines.len());
    let mut out = Vec::new();
    for chunk in &chunks {
        let spoken = located[chunk.elements.clone()]
            .iter()
            .any(|l| cues.iter().any(|cue| names(&l.element, cue)));
        if !spoken {
            continue;
        }

        out.extend(chunk_lines(&lines, chunk));
    }

    if out.is_empty() {
        return Err(ServiceError::NoDialogue(name));
    }

    Ok(Sides {
        name,
        text: out.join("\n"),
    })
}

/// Every figure with sides and its number of cues, most first, then by name: read from the
/// text, so a speaker typed but not saved is one too.
pub(crate) fn speakers(text: &str, project: &Project) -> Vec<(String, usize)> {
    let mut speakers: Vec<(String, usize)> = Vec::new();

    for located in parse_located(&unify_newlines(text)) {
        let Element::Character { name: typed, .. } = &located.element else {
            continue;
        };
        let cue = &strip_notes(typed);
        let name = project
            .characters
            .iter()
            .find(|c| c.is_called(cue))
            .map_or(cue, |c| &c.name);

        match speakers
            .iter_mut()
            .find(|(n, _)| same_character_name(n, name))
        {
            Some((_, cues)) => *cues += 1,
            None => speakers.push((name.clone(), 1)),
        }
    }
    speakers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    speakers
}

/// The name to show and the cue names the figure answers to; `None` if the project has no
/// such character and the book no such cue.
fn figure_cues(
    located: &[Located],
    project: &Project,
    figure: &str,
) -> Option<(String, Vec<String>)> {
    if let Some(character) = project.characters.iter().find(|c| c.is_called(figure)) {
        let mut cues = vec![character.name.clone()];
        cues.extend(character.aliases.iter().cloned());

        return Some((character.name.clone(), cues));
    }

    located.iter().find_map(|l| match &l.element {
        Element::Character { name, .. } if same_character_name(&strip_notes(name), figure) => {
            let name = strip_notes(name);
            Some((name.clone(), vec![name]))
        }
        _ => None,
    })
}

/// A scene of the book: its elements and the text lines it takes. What stands before the
/// first heading is a unit of its own, or the whole book if it has no heading.
struct Chunk {
    elements: std::ops::Range<usize>,
    lines: std::ops::Range<usize>,
    /// The printed number of a heading that has none in the text.
    unnumbered: Option<String>,
}

/// The units in book order.
fn scene_chunks(located: &[Located], line_count: usize) -> Vec<Chunk> {
    let spans = scene_spans(located);
    let printed = printed_numbers(located);
    let mut chunks = Vec::new();

    for (i, span) in spans.iter().enumerate() {
        let start = first_line(&located[span.head.unwrap_or_default()]);
        let end = spans
            .get(i + 1)
            .and_then(|next| next.head)
            .map_or(line_count, |h| first_line(&located[h]));
        let mut unnumbered = None;

        let head = span
            .head
            .and_then(|head| printed.iter().find(|p| p.element == head));
        if let Some(head) = head {
            unnumbered = (!head.written).then(|| head.number.clone());
        }

        chunks.push(Chunk {
            elements: span.body.clone(),
            lines: start..end,
            unnumbered,
        });
    }

    chunks
}

fn first_line(located: &Located) -> usize {
    located.lines.first().copied().unwrap_or_default()
}

/// The lines of a unit; a heading without a number gets its place in the book, as the full
/// PDF prints it, so the sides say which scene is meant.
fn chunk_lines(lines: &[&str], chunk: &Chunk) -> Vec<String> {
    let mut out: Vec<String> = lines[chunk.lines.clone()]
        .iter()
        .map(|l| (*l).to_owned())
        .collect();
    if let (Some(number), Some(head)) = (&chunk.unnumbered, out.first_mut()) {
        *head = numbered_head(head, number);
    }

    out
}
