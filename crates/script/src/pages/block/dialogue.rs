//! A name and what it says as one block, or two side by side (dual dialogue).

use super::{
    with_contd, Block, Body, Cut, Part, Speaker, BLOCK_SPACE, DUAL_CHARACTER_WIDTH,
    DUAL_CHARACTER_X, DUAL_PAREN_WIDTH, DUAL_PAREN_X, DUAL_RIGHT_X, DUAL_WIDTH,
};
use crate::inline::cue_text;
use crate::pages::{ContdAfterAction, PageKind, PageOptions};
use crate::{strip_notes, Element};

/// A name and what it says; a second voice (`^`) joins the block before it.
pub(super) fn dialogue(
    elements: &[Element],
    i: usize,
    options: &PageOptions,
    speaker: &mut Speaker,
    out: &mut Vec<Block>,
) -> usize {
    let Element::Character {
        name,
        extension,
        dual,
    } = &elements[i]
    else {
        return 1;
    };

    let shown = cue_text(name, extension.as_deref());
    // The name in capitals, the extension as typed.
    let named = strip_notes(name).len().min(shown.len());
    let mut cue = format!("{}{}", shown[..named].to_uppercase(), &shown[named..]);
    let again = speaker.name.as_deref() == Some(name.as_str()) && speaker.after_action;
    if again && options.contd_after_action == ContdAfterAction::On && !*dual {
        cue = with_contd(&cue, options.words.contd);
    }
    *speaker = Speaker {
        name: Some(name.clone()),
        after_action: false,
    };

    let side = *dual;
    let cue = Part::new(PageKind::Character, i, cue);
    let mut parts = vec![if side {
        cue.at(DUAL_CHARACTER_X, DUAL_CHARACTER_WIDTH)
    } else {
        cue
    }];
    let mut used = 1;

    while let Some(element) = elements.get(i + used) {
        match element {
            Element::Parenthetical(text) => {
                parts.extend(parenthetical(i + used, text).map(|part| match side {
                    true => part.at(DUAL_PAREN_X, DUAL_PAREN_WIDTH),
                    false => part,
                }));
            }
            Element::Dialogue(text) => {
                let mut part = Part::new(PageKind::Dialogue, i + used, text.clone());
                part.cut = Cut::BetweenSentences;
                if !part.is_notes(text) {
                    parts.push(if side { part.at(0, DUAL_WIDTH) } else { part });
                }
            }
            _ => break,
        }
        used += 1;
    }

    if *dual {
        join_dual(parts, out);
        return used;
    }
    out.push(Block::new(BLOCK_SPACE, parts));

    used
}

/// Puts the second voice beside the dialogue block before it; alone, it stays a block of
/// its own in the left column.
fn join_dual(right: Vec<Part>, out: &mut Vec<Block>) {
    let left = match out.pop() {
        Some(Block {
            body: Body::Single(parts),
            before,
            ..
        }) if parts.first().is_some_and(|p| p.kind == PageKind::Character) => Some((parts, before)),
        Some(other) => {
            out.push(other);
            None
        }
        None => None,
    };
    let Some((left, before)) = left else {
        out.push(Block::new(BLOCK_SPACE, right));
        return;
    };

    // The first voice was set at full width; narrow it to its column.
    let left = left.into_iter().map(narrow).collect();
    let right = right.into_iter().map(|mut p| {
        p.x += DUAL_RIGHT_X;
        p
    });
    let mut block = Block::new(before, Vec::new());
    block.body = Body::Dual(left, right.collect());
    out.push(block);
}

fn narrow(mut part: Part) -> Part {
    let (x, width) = match part.kind {
        PageKind::Character => (DUAL_CHARACTER_X, DUAL_CHARACTER_WIDTH),
        PageKind::Parenthetical => (DUAL_PAREN_X, DUAL_PAREN_WIDTH),
        _ => (0, DUAL_WIDTH),
    };
    part.x = x;
    part.width = width;

    part
}

/// The parenthetical in its brackets. Its notes go first: `(leise [[x]])` prints `(leise)`,
/// `([[x]])` nothing.
fn parenthetical(element: usize, typed: &str) -> Option<Part> {
    let said = strip_notes(typed);
    if said.is_empty() && !typed.is_empty() {
        return None;
    }

    Some(Part::new(
        PageKind::Parenthetical,
        element,
        format!("({said})"),
    ))
}
