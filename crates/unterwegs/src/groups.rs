//! Groups of joined entries (LF-05): entries connected by `belongs` are one, rooted at the
//! oldest. A union-find, so there is no cycle to fear, whatever two devices join.

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::entity::Entity;
use crate::mark::Mark;

/// An entry that can belong to others of its kind.
pub trait Part: Entity {
    fn links(&self) -> Vec<Uuid>;
}

/// How old an entry is: the order of joining and of the group's root.
pub fn age<T: Entity>(entry: &T) -> (Mark, Uuid) {
    (entry.born(), entry.id())
}

/// The oldest entry of each one's group: entries linked by `belongs`, in either direction,
/// are one group. An edge to an entry that is not there is ignored.
pub fn roots<T: Part>(items: &[T]) -> BTreeMap<Uuid, Uuid> {
    let ages: BTreeMap<Uuid, (Mark, Uuid)> = items.iter().map(|e| (e.id(), age(e))).collect();
    let mut near: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
    for item in items {
        for to in item.links().into_iter().filter(|t| ages.contains_key(t)) {
            near.entry(item.id()).or_default().push(to);
            near.entry(to).or_default().push(item.id());
        }
    }

    let mut roots = BTreeMap::new();
    for start in ages.keys() {
        if roots.contains_key(start) {
            continue;
        }
        let mut group = vec![*start];
        let mut at = 0;
        while at < group.len() {
            for next in near.get(&group[at]).into_iter().flatten() {
                if !group.contains(next) {
                    group.push(*next);
                }
            }
            at += 1;
        }

        let oldest = group
            .iter()
            .min_by_key(|id| ages[id])
            .copied()
            .unwrap_or(*start);
        roots.extend(group.into_iter().map(|id| (id, oldest)));
    }

    roots
}
