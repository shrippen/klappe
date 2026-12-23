//! The head or foot of a screenplay page (K-38): a left, a centred and a right text in one row
//! over the columns of the text. What does not fit is cut with `…`, the middle first.
//!
//! ```text
//! left ..........  centre  .......... right
//! ```

use crate::winansi::printed;

/// Columns kept free between two fields.
const GAP: usize = 2;
const ELLIPSIS: char = '…';

/// The three texts of a head or foot, already filled in; empty ones print nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PageLine {
    pub left: String,
    pub center: String,
    pub right: String,
}

/// A field as it prints: its column from the left edge of the text, and what fits of it.
pub(crate) type Fitted = (usize, String);

impl PageLine {
    /// Left, centre and right of a line `columns` wide.
    pub(crate) fn fitted(&self, columns: usize) -> [Fitted; 3] {
        // As printed: `u` and `¨` typed apart are one letter.
        let [left, center, right] = [&self.left, &self.center, &self.right]
            .map(|t| printed(t.trim()).trim_end().to_owned());
        let (left, center, right) = (left.as_str(), center.as_str(), right.as_str());
        let (left_width, right_width) = side_widths(length(left), length(right), columns);
        let left = cut(left, left_width);
        let right = cut(right, right_width);

        // The middle stays in the middle, so the wider side sets the room on both.
        let side = length(&left).max(length(&right));
        let room = match side {
            0 => columns,
            _ => columns.saturating_sub(2 * (side + GAP)),
        };
        let center = match length(center) <= room || room > 1 {
            true => cut(center, room),
            false => String::new(),
        };

        let center_col = columns.saturating_sub(length(&center)) / 2;
        let right_col = columns.saturating_sub(length(&right));

        [(0, left), (center_col, center), (right_col, right)]
    }
}

/// How wide left and right may be: as asked where both fit, else the shorter one keeps its
/// width up to half of the line and the other takes the rest.
fn side_widths(left: usize, right: usize, columns: usize) -> (usize, usize) {
    if left == 0 || right == 0 || left + GAP + right <= columns {
        return (left.min(columns), right.min(columns));
    }

    let shared = columns.saturating_sub(GAP);
    let half = shared / 2;
    if left <= half {
        return (left, shared - left);
    }
    if right <= half {
        return (shared - right, right);
    }

    (half, shared - half)
}

fn length(text: &str) -> usize {
    text.chars().count()
}

/// `text` in at most `width` characters, the last one `…` where something is left off.
fn cut(text: &str, width: usize) -> String {
    if length(text) <= width {
        return text.to_owned();
    }
    if width == 0 {
        return String::new();
    }

    let mut kept: String = text.chars().take(width - 1).collect();
    kept.push(ELLIPSIS);

    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fitted(left: &str, center: &str, right: &str) -> [Fitted; 3] {
        let line = PageLine {
            left: left.into(),
            center: center.into(),
            right: right.into(),
        };

        line.fitted(20)
    }

    fn at(col: usize, text: &str) -> Fitted {
        (col, text.to_owned())
    }

    /// `u` and `¨` print as one letter, so the right field still ends at the edge.
    #[test]
    fn a_field_is_as_wide_as_what_is_printed() {
        let [_, _, right] = fitted("", "", "Mu\u{308}ller");

        assert_eq!(right, at(14, "Müller"));
    }

    #[test]
    fn what_fits_stands_left_centred_and_right() {
        let want = [at(0, "ab"), at(8, "cdef"), at(17, "ghi")];

        assert_eq!(fitted("ab", "cdef", "ghi"), want);
    }

    #[test]
    fn the_middle_gives_way_first() {
        // 5 wide on the left: 20 - 2 * (5 + 2) = 6 columns for the middle.
        let [left, center, right] = fitted("abcde", "Nachtwache", "x");

        assert_eq!((left, right), (at(0, "abcde"), at(19, "x")));
        assert_eq!(center, at(7, "Nacht…"));
    }

    #[test]
    fn a_middle_without_room_is_left_out() {
        let [_, center, _] = fitted("abcdefgh", "Mitte", "");

        assert_eq!(center.1, "");
    }

    #[test]
    fn long_sides_are_cut_and_keep_a_gap() {
        let [left, center, right] = fitted("abcdefghijklmnop", "m", "rstuvwxyzabcdef");

        assert_eq!(left, at(0, "abcdefgh…"));
        assert_eq!(right, at(11, "rstuvwxy…"));
        assert_eq!(center.1, "");
    }

    #[test]
    fn a_short_side_stays_whole() {
        let [left, _, right] = fitted("abcdefghijklmnopqrstu", "", "12.");

        assert_eq!(left, at(0, "abcdefghijklmn…"));
        assert_eq!(right, at(17, "12."));
    }

    #[test]
    fn one_field_alone_takes_the_whole_line() {
        let [_, center, _] = fitted("", "abcdefghijklmnopqrstuvwxyz", "");

        assert_eq!(center, at(0, "abcdefghijklmnopqrs…"));
    }
}
