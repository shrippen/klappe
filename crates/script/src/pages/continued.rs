//! A scene that runs over a page break (K-40):
//!
//! ```text
//! page n            …text of the scene
//!
//!                                             (CONTINUED)
//! page n+1   12     CONTINUED:                            12
//!
//!                   …text goes on
//! ```
//!
//! The flow keeps `ROWS` rows free for each mark; the marks are not text of the scene.

use klappe_model::SceneContinued;

use super::block::Block;
use super::shown::plain;
use super::{Line, PageKind, PageOptions, TEXT_COLUMNS};

/// A mark and the blank row between it and the text.
pub(super) const ROWS: usize = 2;

/// Per block: the rows a page must keep free below it if it ends right after it. None where
/// the scene ends with the block; `ROWS` where it goes on, less if all that follows of the
/// scene is shorter (then it fits below anyway).
pub(super) fn tails(blocks: &[Block], o: &PageOptions) -> Vec<usize> {
    if o.scene_continued == SceneContinued::Off {
        return vec![0; blocks.len()];
    }

    let mut open = false;

    blocks
        .iter()
        .enumerate()
        .map(|(i, block)| {
            open |= block.heading;
            match open {
                true => tail(&blocks[i + 1..]),
                false => 0,
            }
        })
        .collect()
}

/// The `tails` value of the block before `rest`.
fn tail(rest: &[Block]) -> usize {
    let mut rows = 0;

    for (i, block) in rest.iter().enumerate() {
        // A forced break ends the page here: the whole mark if the scene goes on after it.
        if block.page_break {
            let next = rest[i..].iter().find(|b| !b.page_break);

            return match next.is_some_and(|b| !b.heading) {
                true => ROWS,
                // The scene ends here; what is counted of it still has to fit.
                false => rows,
            };
        }
        if block.heading {
            break;
        }

        // A block with space above it takes `ROWS` for sure: no need to wrap it.
        rows += match block.before {
            0 => block.rows().len(),
            _ => ROWS,
        };
        if rows >= ROWS {
            return ROWS;
        }
    }

    rows
}

/// `CONTINUED:` at the top of a page, or `(CONTINUED)` at its foot in row `row`; `heading`
/// is the element of the scene's heading.
pub(super) fn mark(kind: PageKind, row: usize, heading: usize, o: &PageOptions) -> Line {
    let text = match kind {
        PageKind::ContinuedFoot => format!("({})", o.words.goes_on),
        _ => format!("{}:", o.words.continued),
    };
    let x = match kind {
        PageKind::ContinuedFoot => TEXT_COLUMNS.saturating_sub(text.chars().count()),
        _ => 0,
    };

    Line {
        row,
        x,
        kind,
        runs: plain(&text),
        text,
        element: heading,
        offset: 0,
        number: None,
        added: true,
    }
}
