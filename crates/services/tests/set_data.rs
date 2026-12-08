//! The data from the set (E-19 to E-23): reading the device files of `unterwegs/vfx/`,
//! Klappe's own file, the views and the suggestion for the checklist.
#![allow(clippy::unwrap_used)]

mod session_common;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};

use klappe_datenblatt::{
    device_yaml, read_device, DeviceId, EntityKind, FieldId, Mark, Now, Sheet, ShotRef, Slate,
    Stamp,
};
use klappe_services::{
    FieldKind, FieldLevel, Language, ServiceError, Session, SetData, SetEdit, SetProblem, Ticked,
};
use serde_json::json;
use session_common::copy;

const FOLDER: &str = "unterwegs/vfx";
const NOON: &str = "2026-12-03T12:00:00+01:00";
const EVENING: &str = "2026-12-03T21:30:00+01:00";
const LATER: &str = "2026-12-04T09:15:00+01:00";

static CLOCK: AtomicI64 = AtomicI64::new(1_000);

/// The moment of an edit by `device` at `stamp`; every call is later than the one before.
fn at(device: u32, stamp: &str) -> Now {
    let secs = CLOCK.fetch_add(1, Ordering::Relaxed);

    Now {
        stamp: stamp.parse::<Stamp>().unwrap(),
        mark: Mark::new(secs, 0, DeviceId::new(device)),
    }
}

struct Fix {
    dir: PathBuf,
    config: PathBuf,
    session: Session,
}

/// A copy of the example project and an empty config folder of its own.
fn fix(name: &str) -> Fix {
    let dir = copy(&format!("set-{name}"));
    let config = dir.with_file_name(format!("set-{name}-config"));
    let _ = fs::remove_dir_all(&config);
    fs::create_dir_all(&config).unwrap();
    let session = Session::open(&dir).unwrap();

    Fix {
        dir,
        config,
        session,
    }
}

impl Fix {
    fn data(&self) -> SetData {
        SetData::new(&self.dir, &self.config, self.session.project())
    }

    fn shot(&self) -> String {
        self.session.shots()[0].id.clone()
    }

    fn put(&self, device: &str, sheets: &[Sheet]) {
        let folder = self.dir.join(FOLDER);
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join(format!("{device}.yaml")),
            device_yaml(sheets).unwrap(),
        )
        .unwrap();
    }

    fn file(&self, device: &str) -> Vec<u8> {
        fs::read(self.dir.join(FOLDER).join(format!("{device}.yaml"))).unwrap()
    }

    fn own_device(&self) -> String {
        klappe_store::this_device(&self.config).unwrap()
    }
}

fn link(shot: &str) -> Option<ShotRef> {
    Some(ShotRef {
        id: Some(shot.to_string()),
        number: "5.1".to_string(),
    })
}

/// A phone's sheet of its own name and id with one day and `takes` takes of slate 5/1 in the
/// shot, the first at `stamp`.
fn phone(device: u32, name: &str, shot: &str, takes: u32, stamp: &str) -> Sheet {
    let mut sheet = Sheet::new(name, at(device, NOON));
    let day = sheet.add_day("DT01", at(device, NOON)).unwrap().id();
    let slate = Slate::from_input("5", "1", 1).unwrap();
    sheet
        .set_shot(day, &slate, link(shot), at(device, NOON))
        .unwrap();
    for n in 1..=takes {
        let slate = Slate::from_input("5", "1", n).unwrap();
        sheet.add_take(day, slate, at(device, stamp)).unwrap();
    }

    sheet
}

#[test]
fn two_files_without_a_join_are_one_data_sheet() {
    let f = fix("one");
    let shot = f.shot();
    let (a, b) = (
        phone(10, "Film A", &shot, 2, EVENING),
        phone(11, "Film B", &shot, 1, LATER),
    );
    let oldest = a.id;
    f.put("0000000a", &[a]);
    f.put("0000000b", &[b]);

    let view = f.data().view(Language::German);

    assert!(view.present);
    assert!(view.faults.is_empty());
    assert_eq!(view.shots.len(), 1);
    assert_eq!(view.shots[0].takes, 3);
    // Both sheets name their day DT01: two days of one data sheet, read as one by name.
    assert_eq!(view.days.iter().map(|d| d.takes).sum::<usize>(), 3);
    assert_eq!(view.days.len(), 2);

    // Klappe's own edit joins the oldest sheet, so the phones see the same one.
    f.data()
        .edit(SetEdit::AddLens("35 mm".to_string()))
        .unwrap();
    let own = f.own_device();
    let written = read_device(&String::from_utf8(f.file(&own)).unwrap()).unwrap();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].id, oldest);
}

#[test]
fn a_deleted_sheet_still_shows_its_takes() {
    let f = fix("deleted");
    let shot = f.shot();
    let mut sheet = phone(10, "Film", &shot, 2, EVENING);
    // The phone deleted the project before these days came: the sheet is deleted, they are not.
    let gone = at(10, LATER).mark;
    sheet.deleted = klappe_datenblatt::Reg::new(Some(gone), gone);
    f.put("0000000a", &[sheet]);

    let view = f.data().view(Language::German);

    assert_eq!(view.shots[0].takes, 2);
    assert_eq!(view.days.len(), 1);
}

#[test]
fn the_shot_view_counts_takes_days_and_the_newest_take() {
    let f = fix("count");
    let shot = f.shot();
    let mut sheet = phone(10, "Film", &shot, 2, EVENING);
    let day = sheet.add_day("DT02", at(10, NOON)).unwrap().id();
    let slate = Slate::from_input("5", "1", 3).unwrap();
    sheet
        .set_shot(day, &slate, link(&shot), at(10, NOON))
        .unwrap();
    sheet.add_take(day, slate, at(10, LATER)).unwrap();
    f.put("0000000a", &[sheet]);

    let view = f.data().view(Language::German);
    let row = &view.shots[0];

    assert_eq!(row.shot_id, shot);
    assert_eq!(row.takes, 3);
    assert_eq!(row.days, 2);
    assert_eq!(row.last_slate, "5/1 T3");
    assert_eq!(row.last_time, "2026-12-04 09:15");
    assert!(!row.hdri);
    assert_eq!(view.days.len(), 2);
    assert_eq!(view.days[0].name, "DT01");
    assert_eq!(view.days[0].takes, 2);
    assert_eq!(view.days[1].takes, 1);
}

#[test]
fn the_result_does_not_depend_on_the_order_of_the_files() {
    let shot = fix("order-a").shot();
    let a = phone(10, "Film A", &shot, 2, EVENING);
    let b = phone(11, "Film B", &shot, 1, LATER);
    let edit = SetEdit::AddLens("35 mm".to_string());

    let first = fix("order-a");
    first.put("0000000a", std::slice::from_ref(&a));
    first.put("0000000b", std::slice::from_ref(&b));
    first.data().edit(edit.clone()).unwrap();

    let second = fix("order-b");
    second.put("0000000b", std::slice::from_ref(&a));
    second.put("0000000a", std::slice::from_ref(&b));
    second.data().edit(edit).unwrap();

    let names = |f: &Fix| {
        let view = f.data().view(Language::German);
        let config = f.data().config(Language::German);

        (
            view.shots,
            view.days.len(),
            config.fields.len(),
            config.lenses.len(),
        )
    };
    assert_eq!(names(&first), names(&second));
    assert_eq!(names(&first).3, 1);
}

#[test]
fn a_newer_file_is_reported_and_never_overwritten() {
    let f = fix("newer");
    let shot = f.shot();
    f.put("0000000a", &[phone(10, "Film", &shot, 1, EVENING)]);
    let newer = "schema: 99\nprojects: []\n";
    fs::write(f.dir.join(FOLDER).join("0000000c.yaml"), newer).unwrap();

    let view = f.data().view(Language::German);
    assert_eq!(view.faults.len(), 1);
    assert_eq!(view.faults[0].device, "0000000c");
    assert!(
        view.faults[0].text.contains("neueres Format"),
        "{:?}",
        view.faults
    );
    assert_eq!(view.shots[0].takes, 1);

    // Another device's newer file is skipped, an edit still goes to Klappe's own file.
    f.data()
        .edit(SetEdit::AddLens("50 mm".to_string()))
        .unwrap();
    assert_eq!(f.file("0000000c"), newer.as_bytes());

    // Klappe's own file with a newer schema is not written at all.
    let own = f.own_device();
    fs::write(f.dir.join(FOLDER).join(format!("{own}.yaml")), newer).unwrap();
    let err = f
        .data()
        .edit(SetEdit::AddLens("85 mm".to_string()))
        .unwrap_err();

    assert!(
        matches!(err, ServiceError::SetData(SetProblem::Newer { .. })),
        "{err:?}"
    );
    assert_eq!(f.file(&own), newer.as_bytes());
}

#[test]
fn a_file_with_git_conflict_marks_is_reported_and_kept() {
    let f = fix("conflict");
    let own = f.own_device();
    let text = "<<<<<<< HEAD\nschema: 8\n=======\nschema: 8\n>>>>>>> x\n";
    fs::create_dir_all(f.dir.join(FOLDER)).unwrap();
    fs::write(f.dir.join(FOLDER).join(format!("{own}.yaml")), text).unwrap();

    let view = f.data().view(Language::English);
    assert!(
        view.faults[0].text.contains("Git conflict"),
        "{:?}",
        view.faults
    );

    let err = f
        .data()
        .edit(SetEdit::AddFilter("ND".to_string()))
        .unwrap_err();
    assert!(matches!(
        err,
        ServiceError::SetData(SetProblem::Conflict { .. })
    ));
    assert_eq!(f.file(&own), text.as_bytes());
}

#[test]
fn an_edit_of_the_template_lands_only_in_klappes_file() {
    let f = fix("template");
    let shot = f.shot();
    let sheet = phone(10, "Film", &shot, 1, EVENING);
    let id = sheet.id;
    f.put("0000000a", &[sheet]);
    let before = f.file("0000000a");

    f.data()
        .edit(SetEdit::AddField {
            level: FieldLevel::Take,
            label: "Notiz Set".to_string(),
            kind: FieldKind::Text,
        })
        .unwrap();
    f.data()
        .edit(SetEdit::AddFilter("ND 0.9".to_string()))
        .unwrap();

    assert_eq!(f.file("0000000a"), before);
    let own = f.own_device();
    let written = read_device(&String::from_utf8(f.file(&own)).unwrap()).unwrap();
    assert_eq!(written.len(), 1);
    // It joins the phone's sheet, so the phones see the same one, and holds no take.
    assert_eq!(written[0].id, id);
    assert!(written[0].takes.is_empty() && written[0].days.is_empty());
    assert_eq!(written[0].template.fields.len(), 1);
    assert_eq!(written[0].filters.len(), 1);

    // Reopened (a new reader), the edit is there beside what the phone recorded.
    let config = f.data().config(Language::German);
    assert!(config
        .fields
        .iter()
        .any(|x| x.label == "Notiz Set" && x.own));
    assert!(config.filters.iter().any(|x| x.name == "ND 0.9"));
    assert_eq!(f.data().view(Language::German).shots[0].takes, 1);
}

#[test]
fn without_any_sheet_an_edit_makes_one_named_after_the_project() {
    let f = fix("fresh");
    let title = f.session.project().title.clone();

    let shown = f.data().config(Language::German);
    assert!(!shown.present);
    assert!(!shown.fields.is_empty());
    assert!(!f.dir.join(FOLDER).exists());

    f.data()
        .edit(SetEdit::AddLens("24 mm".to_string()))
        .unwrap();

    let own = f.own_device();
    let written = read_device(&String::from_utf8(f.file(&own)).unwrap()).unwrap();
    assert_eq!(written[0].project.v, title);
    assert!(!written[0].template.fields.is_empty());
    let config = f.data().config(Language::German);
    assert!(config.present);
    assert_eq!(config.lenses[0].name, "24 mm");
}

/// A phone names its film before its first sync; Klappe made the sheet meanwhile. The phone's
/// name must win when the phone joins both, so Klappe's name carries the lowest mark.
#[test]
fn the_name_of_a_sheet_klappe_makes_never_wins_over_a_phones() {
    let f = fix("name");

    f.data()
        .edit(SetEdit::AddLens("24 mm".to_string()))
        .unwrap();

    let own = f.own_device();
    let written = read_device(&String::from_utf8(f.file(&own)).unwrap()).unwrap();
    assert_eq!(written[0].project.at, Mark::ZERO);
}

#[test]
fn a_field_can_be_removed_and_restored() {
    let f = fix("restore");
    f.data()
        .edit(SetEdit::AddField {
            level: FieldLevel::Day,
            label: "Wetter".to_string(),
            kind: FieldKind::Text,
        })
        .unwrap();
    let id = f
        .data()
        .config(Language::German)
        .fields
        .iter()
        .find(|x| x.own)
        .unwrap()
        .id
        .clone();

    f.data()
        .edit(SetEdit::RemoveField(FieldId::new(&id)))
        .unwrap();
    let config = f.data().config(Language::German);
    assert!(config.fields.iter().all(|x| x.id != id));
    assert_eq!(config.gone.len(), 1);

    let key = config.gone[0].key.clone();
    f.data()
        .edit(SetEdit::Restore {
            kind: klappe_services::GoneKind::Field,
            key,
        })
        .unwrap();
    assert!(f
        .data()
        .config(Language::German)
        .fields
        .iter()
        .any(|x| x.id == id));
}

#[test]
fn hdri_yes_suggests_the_checklist_point_and_taking_it_is_one_undoable_edit() {
    let f = fix("done");
    let mut f = f;
    let shot = f.shot();
    f.session.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();

    let mut sheet = phone(10, "Film", &shot, 1, EVENING);
    let day = sheet.days[0].id;
    let setup = klappe_datenblatt::SetupAnswers::make_id(day, "5", "1");
    sheet
        .set_value(
            EntityKind::Setup,
            setup,
            &FieldId::new("hdri"),
            &json!(true),
            at(10, NOON),
        )
        .unwrap();
    f.put("0000000a", &[sheet]);
    std::env::set_var("XDG_CONFIG_HOME", f.config.parent().unwrap());
    let data = f.data();

    let view = data.view(Language::German);
    assert!(view.shots[0].hdri);
    assert_eq!(view.suggestions.len(), 1);
    assert_eq!(view.suggestions[0].point, "hdri");
    assert_eq!(view.suggestions[0].shot_id, shot);

    // A point the shot does not need is no suggestion and cannot be taken.
    let err = f.session.take_set_done(&shot, "balls");
    assert!(matches!(
        err,
        Err(ServiceError::SetData(SetProblem::NotDone(_)))
    ));

    f.session.take_set_done(&shot, "hdri").unwrap();
    let done = |s: &Session| {
        s.shots()
            .into_iter()
            .find(|r| r.id == shot)
            .unwrap()
            .vfx_done
    };
    assert_eq!(done(&f.session), ["hdri"]);
    assert!(f.data().view(Language::German).suggestions.is_empty());

    f.session.undo();
    assert!(done(&f.session).is_empty());
    assert_eq!(f.data().view(Language::German).suggestions.len(), 1);
}

#[test]
fn a_plan_edit_shows_from_the_kept_read_without_reading_the_files() {
    let mut f = fix("kept");
    let shot = f.shot();
    f.session.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    let mut sheet = phone(10, "Film", &shot, 1, EVENING);
    let day = sheet.days[0].id;
    let setup = klappe_datenblatt::SetupAnswers::make_id(day, "5", "1");
    sheet
        .set_value(
            EntityKind::Setup,
            setup,
            &FieldId::new("hdri"),
            &json!(true),
            at(10, NOON),
        )
        .unwrap();
    f.put("0000000a", &[sheet]);
    std::env::set_var("XDG_CONFIG_HOME", f.config.parent().unwrap());
    let kept = f.data().read();
    fs::remove_file(f.dir.join(FOLDER).join("0000000a.yaml")).unwrap();

    f.session.set_vfx_done(&shot, "hdri", Ticked::On).unwrap();
    let view = f.data().view_of(&kept, Language::German);

    assert_eq!(view.shots[0].takes, 1);
    assert!(view.suggestions.is_empty());
    assert!(f.data().view(Language::German).shots.is_empty());
}

#[test]
fn every_text_the_data_sheet_names_is_in_the_catalogue() {
    for language in [Language::German, Language::English] {
        for key in klappe_datenblatt::all_keys() {
            assert_ne!(language.text(&key), key, "{key}");
        }
    }
}
