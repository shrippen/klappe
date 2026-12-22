//! What every entry of the data from set has: an id, the mark of its birth, whether it is
//! deleted, and which entries it was joined into.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::mark::{Mark, Reg};

/// What a sheet holds by id: used by lookups and the merge.
pub trait Entity {
    fn id(&self) -> Uuid;

    /// The mark of the entity's creation.
    fn born(&self) -> Mark;

    /// The mark of the deletion, `None` for an entry that is not deleted. A deleted entry is
    /// hidden, not removed (LF-63).
    fn deleted(&self) -> Option<Mark>;

    fn is_deleted(&self) -> bool {
        self.deleted().is_some()
    }
}

/// Whether an entry is deleted: the mark of the deletion, or `None`. Deleting and restoring
/// are changes with a mark like any other, the later wins.
pub type Deleted = Reg<Option<Mark>>;

impl Deleted {
    /// Deleted by the edit of `at`.
    pub fn deleted_at(at: Mark) -> Self {
        Self::new(Some(at), at)
    }

    /// Restored by the edit of `at`.
    pub fn restored_at(at: Mark) -> Self {
        Self::new(None, at)
    }
}

/// The entries this one was joined into (LF-05): a set of edges, each with the mark of the
/// join. It only grows, never shrinks: joining cannot be undone, and two devices that joined
/// different entries both count (union on merge, so the join is commutative, idempotent and
/// associative). Entries linked by edges, in either direction, are one; see `groups.rs`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Belongs(BTreeMap<Uuid, Mark>);

impl Belongs {
    /// Adds the edge to `to`; an edge that is there keeps its earlier mark.
    pub fn add(&mut self, to: Uuid, at: Mark) {
        let mark = self.0.get(&to).map_or(at, |old| (*old).min(at));
        self.0.insert(to, mark);
    }

    /// The entries this one is joined into.
    pub fn links(&self) -> Vec<Uuid> {
        self.0.keys().copied().collect()
    }

    /// The union of the edges.
    pub fn join(&self, other: &Self) -> Self {
        let mut out = self.clone();
        for (to, at) in &other.0 {
            out.add(*to, *at);
        }

        out
    }

    pub fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        self.0.values().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mark::DeviceId;

    #[test]
    fn edges_are_united_and_keep_their_earlier_mark() {
        let at = |secs| Mark::new(secs, 0, DeviceId::new(1));
        let [p, q] = [1, 2].map(Uuid::from_u128);
        let (mut a, mut b) = (Belongs::default(), Belongs::default());
        a.add(p, at(5));
        b.add(p, at(3));
        b.add(q, at(4));

        let joined = a.join(&b);

        assert_eq!(joined, b.join(&a));
        assert_eq!(joined.links(), vec![p, q]);
        assert_eq!(joined.marks().collect::<Vec<_>>(), vec![at(3), at(4)]);
    }
}
