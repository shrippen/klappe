//! Which part of the screenplay a PDF prints (K-12): the whole book, scenes or pages by their
//! printed numbers, or the sides of a character. The numbers are the book's own, never counted
//! anew.
//!
//! ```text
//! "12, 14, 20-23"  ─► items ─► each found among the book's numbers ─► places in the book
//! ```

use std::collections::BTreeSet;

use klappe_script::same_number;

use crate::error::ServiceError;

/// What a screenplay PDF holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrintPart {
    Book,
    /// The scenes a list names, as `12, 14, 20-23`.
    Scenes(String),
    /// The pages a list names, as `3-7, 9, 12A`.
    Pages(String),
    /// The sides of the character (DB-62).
    Sides(String),
}

/// The dashes that join a range; the report writes the long one.
const DASHES: [char; 2] = ['-', '–'];

/// The places `number` has, ascending: a book may give a scene number twice.
fn places(labels: &[String], number: &str) -> Vec<usize> {
    let same = |(_, label): &(usize, &String)| same_number(label, number);

    labels
        .iter()
        .enumerate()
        .filter(same)
        .map(|(at, _)| at)
        .collect()
}

/// The two sides of every dash in `item`: `1-A-3` is `1` and `A-3`, then `1-A` and `3`.
fn splits(item: &str) -> impl Iterator<Item = (&str, &str)> {
    item.match_indices(DASHES)
        .map(|(at, dash)| (item[..at].trim(), item[at + dash.len()..].trim()))
}

/// The places `item` names. A number of the book may hold a dash itself, so the book decides:
/// the item as a number first, then the dash between two numbers.
fn places_of(item: &str, labels: &[String]) -> Result<Vec<usize>, ServiceError> {
    let all = places(labels, item);
    if !all.is_empty() {
        return Ok(all);
    }

    // From the first of the one number to the last of the other.
    let span = splits(item).find_map(|(from, to)| {
        let first = *places(labels, from).first()?;
        let last = *places(labels, to).last()?;

        Some((first, last))
    });
    match span {
        Some((first, last)) if first <= last => Ok((first..=last).collect()),
        Some(_) => Err(ServiceError::BadPick(item.to_owned())),
        None => Err(why_not(item, labels)),
    }
}

/// Why `item` names nothing: it is no number or range, or the book lacks the number.
fn why_not(item: &str, labels: &[String]) -> ServiceError {
    let is_number =
        |text: &str| !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '.');
    let ends = match item.split_once(DASHES) {
        Some((from, to)) => vec![from.trim(), to.trim()],
        None => vec![item],
    };
    if !ends.iter().all(|end| is_number(end)) {
        return ServiceError::BadPick(item.to_owned());
    }

    let unknown = ends.iter().find(|end| places(labels, end).is_empty());
    ServiceError::UnknownPick(unknown.unwrap_or(&item).to_string())
}

/// The places in `labels` (the numbers in book order) that `list` names, ascending; the items
/// are comma separated, blanks around them do not matter.
pub(crate) fn select(list: &str, labels: &[String]) -> Result<BTreeSet<usize>, ServiceError> {
    let mut places = BTreeSet::new();

    for item in list.split(',') {
        places.extend(places_of(item.trim(), labels)?);
    }

    Ok(places)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(list: &str, book: &[String]) -> Result<Vec<usize>, String> {
        select(list, book)
            .map(|places| places.into_iter().collect())
            .map_err(|e| e.to_string())
    }

    fn labels(numbers: &[&str]) -> Vec<String> {
        numbers.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn numbers_and_ranges_are_read() {
        let book = labels(&["1", "2", "3", "3A", "4", "5"]);

        assert_eq!(pick("2", &book), Ok(vec![1]));
        assert_eq!(pick(" 1 ,  4-5 ", &book), Ok(vec![0, 4, 5]));
        assert_eq!(pick("3–4", &book), Ok(vec![2, 3, 4]));
        assert_eq!(pick("3a", &book), Ok(vec![3]));
        assert_eq!(pick("5, 1, 5", &book), Ok(vec![0, 5]));
    }

    #[test]
    fn a_range_follows_the_book_not_the_value() {
        let book = labels(&["1", "2", "2A", "3"]);

        assert_eq!(pick("2-3", &book), Ok(vec![1, 2, 3]));
    }

    #[test]
    fn what_is_no_list_is_refused() {
        let book = labels(&["1", "2", "3"]);
        let bad = |item: &str| Err(format!("not a number or range: {item}"));

        assert_eq!(pick("3-1", &book), bad("3-1"));
        assert_eq!(pick("", &book), bad(""));
        assert_eq!(pick("  ", &book), bad(""));
        assert_eq!(pick("1,,2", &book), bad(""));
        assert_eq!(pick("1 2", &book), bad("1 2"));
        assert_eq!(pick("x?", &book), bad("x?"));
        assert_eq!(pick("1-", &book), bad("1-"));
        assert_eq!(pick("1-2-3", &book), bad("1-2-3"));
    }

    /// Fountain allows points and dashes in a scene number (`#110.A#`, `#1-A#`).
    #[test]
    fn a_number_with_a_point_or_a_dash_is_found() {
        let book = labels(&["1", "1-A", "110.A", "111"]);

        assert_eq!(pick("110.A", &book), Ok(vec![2]));
        assert_eq!(pick("1-A", &book), Ok(vec![1]));
        assert_eq!(pick("1-A-110.A", &book), Ok(vec![1, 2]));
        assert_eq!(pick("1-111", &book), Ok(vec![0, 1, 2, 3]));
    }

    /// A book may give a number twice; leaving one scene out without a word would be worse than
    /// a page too many.
    #[test]
    fn a_number_given_twice_is_all_its_places() {
        let book = labels(&["1", "2", "3", "2", "4"]);

        assert_eq!(pick("2", &book), Ok(vec![1, 3]));
        assert_eq!(pick("1-2", &book), Ok(vec![0, 1, 2, 3]));
        assert_eq!(pick("2-4", &book), Ok(vec![1, 2, 3, 4]));
    }

    #[test]
    fn an_unknown_number_is_named() {
        let book = labels(&["1", "2", "3"]);

        assert_eq!(pick("1, 9", &book), Err("no such number: 9".to_owned()));
        assert_eq!(pick("2-7", &book), Err("no such number: 7".to_owned()));
    }
}
