//! Which part of the screenplay a PDF prints (K-12): the whole book, scenes or pages by their
//! printed numbers, or the sides of a character. The numbers are the book's own, never counted
//! anew.
//!
//! ```text
//! "12, 14, 20-23"  ─► parse ─► [One 12, One 14, Span 20..23] ─► resolve ─► indices in the book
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

/// An item of a list: one number, or all from the first to the second.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pick {
    One(String),
    Span(String, String),
}

/// The dashes that join a range; the report writes the long one.
const DASHES: [char; 2] = ['-', '–'];

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_alphanumeric)
}

fn parse_item(item: &str) -> Result<Pick, ServiceError> {
    let bad = || ServiceError::BadPick(item.to_owned());
    let Some((from, to)) = item.split_once(DASHES) else {
        return is_number(item)
            .then(|| Pick::One(item.to_owned()))
            .ok_or_else(bad);
    };
    let (from, to) = (from.trim(), to.trim());

    match is_number(from) && is_number(to) {
        true => Ok(Pick::Span(from.to_owned(), to.to_owned())),
        false => Err(bad()),
    }
}

/// The items of `list`, comma separated; blanks around them do not matter.
fn parse(list: &str) -> Result<Vec<Pick>, ServiceError> {
    if list.trim().is_empty() {
        return Err(ServiceError::BadPick(String::new()));
    }

    list.split(',')
        .map(|item| parse_item(item.trim()))
        .collect()
}

fn place(labels: &[String], number: &str) -> Result<usize, ServiceError> {
    labels
        .iter()
        .position(|label| same_number(label, number))
        .ok_or_else(|| ServiceError::UnknownPick(number.to_owned()))
}

/// The places in `labels` (the numbers in book order) that `list` names, ascending.
pub(crate) fn select(list: &str, labels: &[String]) -> Result<Vec<usize>, ServiceError> {
    let mut places = BTreeSet::new();

    for pick in parse(list)? {
        match pick {
            Pick::One(number) => {
                places.insert(place(labels, &number)?);
            }
            Pick::Span(from, to) => {
                let (first, last) = (place(labels, &from)?, place(labels, &to)?);
                if first > last {
                    return Err(ServiceError::BadPick(format!("{from}-{to}")));
                }
                places.extend(first..=last);
            }
        }
    }

    Ok(places.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(list: &str, book: &[String]) -> Result<Vec<usize>, String> {
        select(list, book).map_err(|e| e.to_string())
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

    #[test]
    fn an_unknown_number_is_named() {
        let book = labels(&["1", "2", "3"]);

        assert_eq!(pick("1, 9", &book), Err("no such number: 9".to_owned()));
        assert_eq!(pick("2-7", &book), Err("no such number: 7".to_owned()));
    }
}
