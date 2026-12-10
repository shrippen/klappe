//! Photos and voice notes of takes and splats: adding, deleting, restoring, listing.
//!
//! ```text
//! add_media     take or splat (living) -> photo; take (living) -> voice note
//! remove_media  deleted = Some(mark)       hidden, the file stays where it is
//! restore_media deleted = None, new mark   an edit like any other, the later wins
//! media_of      the living media of a living owner, in birth order
//! gone_media    the rest: deleted media and the media of a deleted owner, with the deletion mark
//! ```
//! The media of a deleted take or splat read as gone, like a deleted splat reads as none;
//! they are not deleted themselves, so they are back with the owner.

use std::collections::HashMap;

use klappe_unterwegs::{Entity, Mark, Now, Reg};
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Media, MediaKind, Sheet};

/// A medium that reads as gone, and the mark that hides it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoneMedia {
    pub id: Uuid,
    pub kind: MediaKind,
    /// The later of the medium's own deletion mark and its owner's: the medium is back when
    /// either side is restored, which changes the mark or clears it.
    pub mark: Mark,
}

fn gone(id: Uuid) -> VfxError {
    VfxError::NotFound { kind: "media", id }
}

impl Sheet {
    /// A new medium of the take or splat `owner`, which must exist and not be deleted. A
    /// voice note belongs to a take only.
    pub fn add_media(&mut self, owner: Uuid, kind: MediaKind, now: Now) -> Result<Uuid, VfxError> {
        let is_take = self.take(owner).is_ok();
        if !is_take && kind == MediaKind::Voice && self.splat(owner).is_ok() {
            return Err(VfxError::VoiceOnSplat);
        }
        // Neither a living take nor a living splat: name the owner, not one of the two kinds.
        if !is_take && self.splat(owner).is_err() {
            return Err(VfxError::NotFound {
                kind: "owner",
                id: owner,
            });
        }

        let media = Media {
            id: Uuid::new_v4(),
            born: now.mark,
            owner,
            kind,
            deleted: Reg::zero(None),
        };
        let id = media.id;
        self.media.push(media);

        Ok(id)
    }

    /// Deletes a medium: it is marked deleted, nothing is removed, and its file stays.
    pub fn remove_media(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let found = self
            .media
            .iter_mut()
            .find(|m| m.id == id && !m.is_deleted());
        let media = found.ok_or(gone(id))?;
        media.deleted = Reg::new(Some(now.mark), now.mark);

        Ok(())
    }

    /// Takes a deleted medium back: an edit with the mark of `now`.
    pub fn restore_media(&mut self, id: Uuid, now: Now) -> Result<(), VfxError> {
        let found = self.media.iter_mut().find(|m| m.id == id && m.is_deleted());
        let media = found.ok_or(gone(id))?;
        media.deleted = Reg::new(None, now.mark);

        Ok(())
    }

    /// The media of a take or splat that are not deleted, in the order they were made (by
    /// `born`, then id). None when the owner is deleted or unknown.
    pub fn media_of(&self, owner: Uuid) -> impl Iterator<Item = &Media> {
        let owned = self.take(owner).is_ok() || self.splat(owner).is_ok();
        let mut media: Vec<&Media> = self
            .media
            .iter()
            .filter(|m| owned && m.owner == owner && !m.is_deleted())
            .collect();
        media.sort_by_key(|m| (m.born, m.id));

        media.into_iter()
    }

    /// The media `media_of` leaves out: deleted ones, and those of a deleted take or splat
    /// (a deleted day or project marks its takes and splats, so they are covered). Only
    /// their files may be removed; the entries stay. A medium of an owner this sheet does not
    /// know is not gone: nothing says it was deleted.
    pub fn gone_media(&self) -> Vec<GoneMedia> {
        // Looked up by id once: this runs on every save.
        let owners: HashMap<Uuid, Option<Mark>> = self
            .takes
            .iter()
            .map(|t| (t.id, t.deleted()))
            .chain(self.splats.iter().map(|s| (s.id, s.deleted())))
            .collect();

        self.media
            .iter()
            .filter_map(|m| {
                // `None`: unknown owner. `Some(None)`: the owner lives.
                let owner = *owners.get(&m.owner)?;
                let mark = m.deleted.v.max(owner)?;

                Some(GoneMedia {
                    id: m.id,
                    kind: m.kind,
                    mark,
                })
            })
            .collect()
    }
}
