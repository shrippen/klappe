//! A device for the tests of joining (LF-05): its stored sheets of one project, its id and its
//! clock.
//! `edit` does what the session does: read the project as one, change a copy, write the
//! change back to the stored entries.

use super::replicas::WALL;
use super::*;

pub(super) struct Dev {
    pub(super) sheets: Vec<Sheet>,
    device: DeviceId,
}

impl Dev {
    pub(super) fn new(device: u32, sheets: Vec<Sheet>) -> Self {
        Self {
            sheets,
            device: DeviceId::new(device),
        }
    }

    pub(super) fn fork(&self, device: u32) -> Self {
        Self::new(device, self.sheets.clone())
    }

    pub(super) fn now(&self, secs: i64) -> Now {
        let high = self
            .sheets
            .iter()
            .map(Sheet::high)
            .max()
            .unwrap_or(Mark::ZERO);
        let wall = WALL + secs;
        let offset = jiff::tz::Offset::from_seconds(3600).unwrap();
        let stamp = Stamp::new(jiff::Timestamp::from_second(wall).unwrap(), offset);

        Now {
            stamp,
            mark: Mark::after(high, wall, self.device),
        }
    }

    /// The project as the app shows it.
    pub(super) fn flat(&self) -> Sheet {
        read_as_one(&self.sheets).unwrap()
    }

    /// The stored entry, not read as one.
    pub(super) fn stored(&self, sheet: Uuid) -> &Sheet {
        self.sheets.iter().find(|s| s.id == sheet).unwrap()
    }

    pub(super) fn edit<T>(&mut self, secs: i64, change: impl FnOnce(&mut Sheet, Now) -> T) -> T {
        let now = self.now(secs);
        let before = self.flat();
        let mut after = before.clone();
        let out = change(&mut after, now);
        write_back(&mut self.sheets, &before, &after);

        out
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

    pub(super) fn day(&mut self, secs: i64, name: &str) -> Uuid {
        self.edit(secs, |s, now| s.add_day(name, now).unwrap().id())
    }

    pub(super) fn take(&mut self, secs: i64, day: Uuid, slate: Slate) -> Uuid {
        self.edit(secs, |s, now| s.add_take(day, slate, now).unwrap())
    }

    pub(super) fn join_days(&mut self, secs: i64, a: Uuid, b: Uuid) {
        self.edit(secs, |s, now| s.join_days(a, b, now).unwrap());
    }

    /// The join of two devices' lists, checked to be the same in both orders.
    pub(super) fn merged(&self, other: &Dev, device: u32) -> Dev {
        let ab = merge_sheets(&self.sheets, &other.sheets);
        let ba = merge_sheets(&other.sheets, &self.sheets);
        assert_eq!(ab, ba, "merge_sheets is not commutative");

        Dev::new(device, ab)
    }

    pub(super) fn text(&self, take: Uuid, field: &str) -> Option<String> {
        match self.flat().take(take).unwrap().values.get(&id(field)) {
            Some(Value::Text(t)) => Some(t.clone()),
            _ => None,
        }
    }
}

/// A new sheet on the device, made `secs` into the scenario.
pub(super) fn sheet(dev: &mut Dev, secs: i64) -> Uuid {
    let sheet = Sheet::new(dev.now(secs));
    let id = sheet.id;
    dev.sheets.push(sheet);

    id
}

/// A user field with its export key, made on the project as the app shows it.
pub(super) fn keyed(dev: &mut Dev, secs: i64, level: Level, kind: Kind, key: &str) -> FieldId {
    let field = dev.edit(secs, |s, now| s.add_field(level, key, kind, now).unwrap());
    let edit = FieldEdit {
        export_key: Some(key.to_string()),
        ..FieldEdit::default()
    };
    dev.edit(secs + 1, |s, now| {
        s.edit_field(&field, edit, now).unwrap();
    });

    field
}
