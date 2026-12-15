//! What a "new" with a name comes to (LF-04).

use uuid::Uuid;

/// A new entry, or the one that already has the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Added {
    New(Uuid),
    Existing(Uuid),
}

impl Added {
    pub fn id(self) -> Uuid {
        match self {
            Added::New(id) | Added::Existing(id) => id,
        }
    }

    pub fn is_new(self) -> bool {
        matches!(self, Added::New(_))
    }
}
