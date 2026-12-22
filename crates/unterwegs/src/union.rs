//! The union of the lists of several device files: one entry per key.

use std::collections::BTreeMap;

use crate::entity::Entity;

/// Adds `more` to `by_key`; of two with one key, `join(kept, next)` stays.
pub fn union_into<'a, K: Ord, T: Clone + 'a>(
    by_key: &mut BTreeMap<K, T>,
    more: impl IntoIterator<Item = &'a T>,
    key: impl Fn(&T) -> K,
    join: impl Fn(&T, &T) -> T,
) {
    for next in more {
        let at = key(next);
        let joined = match by_key.get(&at) {
            Some(kept) => join(kept, next),
            None => next.clone(),
        };
        by_key.insert(at, joined);
    }
}

/// Two copies of one entry as `(base, other)`, the base being the one its unchangeable parts
/// are taken from: the earlier born, and on a tie (not in valid data) the smaller `text`, so
/// both devices agree.
pub fn base_first<'a, T: Entity>(
    a: &'a T,
    b: &'a T,
    text: impl Fn(&T) -> String,
) -> (&'a T, &'a T) {
    if (a.born(), text(a)) <= (b.born(), text(b)) {
        return (a, b);
    }

    (b, a)
}
