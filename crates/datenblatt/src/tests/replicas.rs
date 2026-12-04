//! Replicas for the tests of the join: a device with its copy of the sheet, its id and its
//! clock, a base to fork them from, and `join`, which checks both orders agree.

use jiff::tz::Offset;
use jiff::Timestamp;

use super::*;

pub(super) const WALL: i64 = 1_780_000_000;
const OFFSET_SECS: i32 = 3600;

/// A device: its copy of the sheet, its id and its clock.
#[derive(Clone)]
pub(super) struct Rep {
    pub(super) sheet: Sheet,
    device: DeviceId,
}

impl Rep {
    pub(super) fn new(device: u32, sheet: Sheet) -> Self {
        Self {
            sheet,
            device: DeviceId::new(device),
        }
    }

    /// The same data on another device.
    pub(super) fn fork(&self, device: u32) -> Self {
        Self::new(device, self.sheet.clone())
    }

    /// An edit `secs` after the start of the scenario, like `Session::edit` makes it.
    pub(super) fn now(&self, secs: i64) -> Now {
        let wall = WALL + secs;
        let offset = Offset::from_seconds(OFFSET_SECS).unwrap();
        let stamp = Stamp::new(Timestamp::from_second(wall).unwrap(), offset);

        Now {
            stamp,
            mark: Mark::after(self.sheet.high(), wall, self.device),
        }
    }

    pub(super) fn edit<T>(&mut self, secs: i64, change: impl FnOnce(&mut Sheet, Now) -> T) -> T {
        let now = self.now(secs);

        change(&mut self.sheet, now)
    }

    pub(super) fn put(
        &mut self,
        secs: i64,
        kind: EntityKind,
        entity: Uuid,
        field: &str,
        value: Json,
    ) {
        self.edit(secs, |s, now| {
            s.set_value(kind, entity, &id(field), &value, now).unwrap();
        });
    }

    pub(super) fn take(&mut self, secs: i64, day: Uuid, slate: Slate) -> Uuid {
        self.edit(secs, |s, now| s.add_take(day, slate, now).unwrap())
    }

    pub(super) fn field_edit(&mut self, secs: i64, field: &FieldId, edit: FieldEdit) {
        self.edit(secs, |s, now| s.edit_field(field, edit, now).unwrap());
    }

    pub(super) fn take_value(&self, take: Uuid, field: &str) -> Option<Value> {
        self.sheet
            .take(take)
            .unwrap()
            .values
            .get(&id(field))
            .cloned()
    }
}

/// `merge(a, b)`, checked to be the same as `merge(b, a)` in memory and as stored.
pub(super) fn join(a: &Sheet, b: &Sheet) -> Sheet {
    let ab = merge(a, b);
    let ba = merge(b, a);

    assert_eq!(ab, ba, "merge is not commutative");
    assert_eq!(
        backup_json(std::slice::from_ref(&ab)).unwrap(),
        backup_json(std::slice::from_ref(&ba)).unwrap(),
        "merge is not commutative as stored"
    );

    ab
}

/// Device 9's sheet: day DT05 with take 12/4/1, one lens, and the user field "Notiz".
pub(super) fn base() -> (Rep, Uuid, Uuid) {
    let mut rep = Rep::new(9, new_sheet("Mythos"));
    let day = rep.edit(10, |s, now| s.add_day("DT05", now).unwrap().id());
    let take = rep.take(20, day, slate("12", "4", 1));

    (rep, day, take)
}

pub(super) fn names(sheet: &Sheet, day: Uuid) -> Vec<String> {
    let zip = day_zip(sheet, day).unwrap();

    super::export::unzip(&zip)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

/// Takes a deleted entry back through the real API.
pub(super) fn undelete(sheet: &mut Sheet, kind: EntityKind, id: Uuid, now: Now) {
    let kind = match kind {
        EntityKind::Day => TrashKind::Day,
        EntityKind::Take => TrashKind::Take,
        EntityKind::Splat => TrashKind::Splat,
        EntityKind::Lens => TrashKind::Lens,
        EntityKind::Filter => TrashKind::Filter,
        EntityKind::Setup => return,
    };

    sheet.restore(kind, &id.to_string(), now).unwrap();
}

/// The same for a user field.
pub(super) fn undelete_field(sheet: &mut Sheet, id: &FieldId, now: Now) {
    sheet.restore(TrashKind::Field, id.as_str(), now).unwrap();
}
