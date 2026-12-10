//! The date a time input starts with, and the offset it is read in. A time is always
//! entered with its date; this is the date the page offers first.

use jiff::civil::Date;
use jiff::tz::Offset;
use klappe_unterwegs::Stamp;
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::Sheet;
use crate::rules::EntityKind;

/// The date to offer for a time of an entity: the date of its own time if it has one; else
/// today if the shooting day is today or yesterday (the night after a shooting day belongs to
/// it); else the shooting day's own date.
pub fn default_date(own: Option<&Stamp>, day: Date, now: &Stamp) -> Date {
    if let Some(own) = own {
        return own.local().date();
    }

    let today = now.local().date();
    let recent = day == today || today.yesterday().is_ok_and(|yesterday| yesterday == day);
    if recent {
        return today;
    }

    day
}

impl Sheet {
    /// The offset a time typed for this entity is read in: that of its shooting day. A lens or
    /// filter has no day and takes `now`'s.
    pub fn offset_of(&self, kind: EntityKind, id: Uuid, now: Stamp) -> Result<Offset, VfxError> {
        let day = match kind {
            EntityKind::Take => self.take(id)?.day_id,
            EntityKind::Splat => self.splat(id)?.day_id,
            EntityKind::Setup => self.setup(id)?.day_id,
            EntityKind::Day => id,
            EntityKind::Lens | EntityKind::Filter => return Ok(now.offset()),
        };

        Ok(self.day_offset(day, now))
    }

    /// The offset the times of a day are read in: the one its first take was made in (the
    /// clock may read another one by now), else the offset of `now`.
    fn day_offset(&self, day: Uuid, now: Stamp) -> Offset {
        self.takes_of(day).next().map_or(now, |t| t.time.v).offset()
    }
}
