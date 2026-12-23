//! What a report table is sorted by: a key for each cell, which a surface compares as plain
//! text, so the rule (`12A` after `2`, `1:35` after `0:45`, `1 3/8` after `7/8`) is not written
//! twice.
//!
//! ```text
//! cell      key
//! "2"       "0000000000000002"
//! "12A"     "0000000000000012a"
//! "1:35"    "0000000000000001:0000000000000035"
//! "7/8"     "0000000000000007"     (a column of lengths: eighths of a page)
//! "1 3/8"   "0000000000000011"
//! ```

/// Digits a number is padded to; a longer run keeps its length.
const NUMBER_WIDTH: usize = 16;
/// A page has eight eighths (`1 3/8`).
const EIGHTHS: u64 = 8;
const FRACTION_MARK: char = '/';

/// The sort key of each cell of a column. A column that holds lengths in pages and eighths
/// is sorted by their value; any other by its text with the numbers in it as numbers, upper
/// and lower case alike.
pub(super) fn column_keys(cells: &[&str]) -> Vec<String> {
    let lengths: Option<Vec<Option<u64>>> = cells.iter().map(|c| length_of(c)).collect();
    let has_fraction = cells.iter().any(|c| c.contains(FRACTION_MARK));
    if let (Some(lengths), true) = (lengths, has_fraction) {
        return lengths
            .into_iter()
            .map(|eighths| eighths.map_or_else(String::new, number_key))
            .collect();
    }

    cells.iter().map(|c| text_key(c)).collect()
}

/// `eighths` of a length written `3`, `2/8` or `3 2/8` (pages and eighths); `Some(None)` for an
/// empty cell, `None` for any other text.
fn length_of(cell: &str) -> Option<Option<u64>> {
    let cell = cell.trim();
    if cell.is_empty() {
        return Some(None);
    }

    let (pages, rest) = match cell.split_once(' ') {
        Some((pages, rest)) => (pages.parse::<u64>().ok()?, Some(rest)),
        None if cell.contains(FRACTION_MARK) => (0, Some(cell)),
        None => (cell.parse::<u64>().ok()?, None),
    };
    let eighths = match rest {
        Some(rest) => {
            let (top, bottom) = rest.split_once(FRACTION_MARK)?;

            match bottom.parse::<u64>().ok()? {
                EIGHTHS => top.parse::<u64>().ok()?,
                _ => return None,
            }
        }
        None => 0,
    };

    Some(Some(pages * EIGHTHS + eighths))
}

fn number_key(number: u64) -> String {
    format!("{number:0NUMBER_WIDTH$}")
}

/// The text in lower case, every run of digits padded to a fixed width.
pub(crate) fn text_key(cell: &str) -> String {
    let mut key = String::new();
    let mut digits = String::new();

    for c in cell.trim().chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }

        push_digits(&mut key, &mut digits);
        for lower in c.to_lowercase() {
            match fold(lower) {
                Some(folded) => key.push_str(folded),
                None => key.push(lower),
            }
        }
    }
    push_digits(&mut key, &mut digits);

    key
}

/// Letters that sort as another: the letters of the first, then what they sort as. Umlauts and
/// ß as in DIN 5007 variant 1 (ä is a, ß is ss), the common Latin accents as their base letter.
const FOLDS: [(&str, &str); 18] = [
    ("äàáâãåāăą", "a"),
    ("çćč", "c"),
    ("ďđ", "d"),
    ("èéêëēęě", "e"),
    ("ìíîïīı", "i"),
    ("ł", "l"),
    ("ğ", "g"),
    ("ñńň", "n"),
    ("öòóôõøōő", "o"),
    ("ř", "r"),
    ("šśşș", "s"),
    ("ťţț", "t"),
    ("üùúûūůű", "u"),
    ("ýÿ", "y"),
    ("žźż", "z"),
    ("ß", "ss"),
    ("æ", "ae"),
    ("œ", "oe"),
];

fn fold(c: char) -> Option<&'static str> {
    FOLDS
        .iter()
        .find(|(letters, _)| letters.contains(c))
        .map(|(_, folded)| *folded)
}

fn push_digits(key: &mut String, digits: &mut String) {
    if digits.is_empty() {
        return;
    }

    let pad = NUMBER_WIDTH.saturating_sub(digits.len());
    key.extend(std::iter::repeat_n('0', pad));
    key.push_str(digits);
    digits.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cells in the order their keys sort.
    fn sorted<'a>(cells: &[&'a str]) -> Vec<&'a str> {
        let keys = column_keys(cells);
        let mut order: Vec<usize> = (0..cells.len()).collect();
        order.sort_by(|a, b| keys[*a].cmp(&keys[*b]));

        order.into_iter().map(|i| cells[i]).collect()
    }

    #[test]
    fn scene_numbers_sort_by_value_then_letter() {
        assert_eq!(
            sorted(&["12A", "2", "12", "100", "1", "12B", "9"]),
            ["1", "2", "9", "12", "12A", "12B", "100"]
        );
    }

    #[test]
    fn times_sort_by_minutes_and_seconds() {
        assert_eq!(
            sorted(&["1:35", "10:05", "0:45", "1:05"]),
            ["0:45", "1:05", "1:35", "10:05"]
        );
    }

    #[test]
    fn text_sorts_without_regard_to_case() {
        assert_eq!(
            sorted(&["bob", "ANNA", "Cleo", "anna 2"]),
            ["ANNA", "anna 2", "bob", "Cleo"]
        );
    }

    #[test]
    fn lengths_sort_by_their_eighths() {
        assert_eq!(
            sorted(&["2", "7/8", "1 3/8", "2/8", "10 1/8", "1"]),
            ["2/8", "7/8", "1", "1 3/8", "2", "10 1/8"]
        );
    }

    #[test]
    fn a_column_of_counts_is_no_length() {
        assert_eq!(sorted(&["10", "9", "2"]), ["2", "9", "10"]);
    }

    #[test]
    fn umlauts_and_accents_sort_as_their_letter() {
        assert_eq!(sorted(&["Zeuge", "Ärztin"]), ["Ärztin", "Zeuge"]);
        assert_eq!(sorted(&["ZOE", "ÖZLEM"]), ["ÖZLEM", "ZOE"]);
        assert_eq!(
            sorted(&["Strauss", "Straße", "Straub"]),
            ["Straße", "Straub", "Strauss"]
        );
        assert_eq!(sorted(&["Zoé", "Zoa", "Zob"]), ["Zoa", "Zob", "Zoé"]);
        assert_eq!(sorted(&["Ober", "Öl", "Oz"]), ["Ober", "Öl", "Oz"]);
    }

    #[test]
    fn letters_of_other_alphabets_sort_as_their_base() {
        assert_eq!(sorted(&["Dorn", "Doğan"]), ["Doğan", "Dorn"]);
        assert_eq!(sorted(&["Zoe", "Şahin"]), ["Şahin", "Zoe"]);
        assert_eq!(
            sorted(&["Zoe", "Ţibor", "Șerban"]),
            ["Șerban", "Ţibor", "Zoe"]
        );
        assert_eq!(
            sorted(&["Pál", "Őri", "Üveg", "Űr"]),
            ["Őri", "Pál", "Űr", "Üveg"]
        );
        assert_eq!(sorted(&["Dz", "Đorđe", "Da"]), ["Da", "Đorđe", "Dz"]);
    }

    #[test]
    fn an_empty_cell_comes_first() {
        assert_eq!(sorted(&["2/8", "", "1"]), ["", "2/8", "1"]);
    }
}
