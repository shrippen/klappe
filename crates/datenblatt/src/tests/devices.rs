//! A device for the tests of joining (LF-05): its stored projects, its id and its clock.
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
    pub(super) fn flat(&self, project: Uuid) -> Sheet {
        read_as_one(&self.sheets)
            .into_iter()
            .find(|s| s.id == project)
            .unwrap()
    }

    /// The stored entry, not read as one.
    pub(super) fn stored(&self, project: Uuid) -> &Sheet {
        self.sheets.iter().find(|s| s.id == project).unwrap()
    }

    pub(super) fn edit<T>(
        &mut self,
        secs: i64,
        project: Uuid,
        change: impl FnOnce(&mut Sheet, Now) -> T,
    ) -> T {
        let now = self.now(secs);
        let before = self.flat(project);
        let mut after = before.clone();
        let out = change(&mut after, now);
        write_back(&mut self.sheets, &before, &after);

        out
    }

    pub(super) fn put(
        &mut self,
        secs: i64,
        project: Uuid,
        kind: EntityKind,
        entity: Uuid,
        field: &str,
        value: Json,
    ) {
        self.edit(secs, project, |s, now| {
            s.set_value(kind, entity, &id(field), &value, now).unwrap();
        });
    }

    pub(super) fn day(&mut self, secs: i64, project: Uuid, name: &str) -> Uuid {
        self.edit(secs, project, |s, now| s.add_day(name, now).unwrap().id())
    }

    pub(super) fn take(&mut self, secs: i64, project: Uuid, day: Uuid, slate: Slate) -> Uuid {
        self.edit(secs, project, |s, now| s.add_take(day, slate, now).unwrap())
    }

    pub(super) fn join_days(&mut self, secs: i64, project: Uuid, a: Uuid, b: Uuid) {
        self.edit(secs, project, |s, now| s.join_days(a, b, now).unwrap());
    }

    pub(super) fn join_projects(&mut self, secs: i64, a: Uuid, b: Uuid) {
        let now = self.now(secs);
        join_projects(&mut self.sheets, a, b, now).unwrap();
    }

    /// The join of two devices' lists, checked to be the same in both orders.
    pub(super) fn merged(&self, other: &Dev, device: u32) -> Dev {
        let ab = merge_projects(&self.sheets, &other.sheets);
        let ba = merge_projects(&other.sheets, &self.sheets);
        assert_eq!(ab, ba, "merge_projects is not commutative");

        Dev::new(device, ab)
    }

    pub(super) fn text(&self, project: Uuid, take: Uuid, field: &str) -> Option<String> {
        match self
            .flat(project)
            .take(take)
            .unwrap()
            .values
            .get(&id(field))
        {
            Some(Value::Text(t)) => Some(t.clone()),
            _ => None,
        }
    }
}

/// A new project on the device, made `secs` into the scenario.
pub(super) fn project(dev: &mut Dev, secs: i64, name: &str) -> Uuid {
    let sheet = Sheet::new(name, dev.now(secs));
    let id = sheet.id;
    dev.sheets.push(sheet);

    id
}

/// A user field with its export key, made on the project as the app shows it.
pub(super) fn keyed(
    dev: &mut Dev,
    secs: i64,
    project: Uuid,
    level: Level,
    kind: Kind,
    key: &str,
) -> FieldId {
    let field = dev.edit(secs, project, |s, now| {
        s.add_field(level, key, kind, now).unwrap()
    });
    let edit = FieldEdit {
        export_key: Some(key.to_string()),
        ..FieldEdit::default()
    };
    dev.edit(secs + 1, project, |s, now| {
        s.edit_field(&field, edit, now).unwrap();
    });

    field
}
