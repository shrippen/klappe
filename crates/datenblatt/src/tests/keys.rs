//! Export keys of two fields that clash, per file (LF-61, 6.1, 6.2).

use std::collections::BTreeSet;

use super::replicas::*;
use super::*;

/// A user field of the take level with its key set, made on `rep`.
pub(super) fn keyed(rep: &mut Rep, secs: i64, label: &str, key: &str) -> FieldId {
    keyed_at(rep, secs, Level::Take, label, key)
}

pub(super) fn keyed_at(rep: &mut Rep, secs: i64, level: Level, label: &str, key: &str) -> FieldId {
    let field = rep.edit(secs, |s, now| {
        s.add_field(level, label, Kind::Text, now).unwrap()
    });
    let edit = FieldEdit {
        export_key: Some(key.to_string()),
        ..FieldEdit::default()
    };
    rep.field_edit(secs + 1, &field, edit);

    field
}

#[test]
fn both_devices_add_a_field_notiz_the_later_one_counts_as_off_on_both() {
    let (a0, _, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    let first = keyed(&mut a, 30, "Notiz", "notiz");
    let second = keyed(&mut b, 40, "Anmerkung", "notiz");
    b.put(50, EntityKind::Take, take, &second.0, json!("bleibt"));
    let ab = join(&a.sheet, &b.sheet);

    assert_eq!(
        ab.template.effective_off(),
        BTreeSet::from([second.clone()])
    );
    // Not shown, not exported, not a gap; the value stays.
    let shown: Vec<_> = ab
        .template
        .visible(Level::Take, &Values::new())
        .iter()
        .map(|f| f.id.clone())
        .collect();
    assert!(shown.contains(&first) && !shown.contains(&second));
    let yaml = take_yaml(&ab, take).unwrap();
    assert_eq!(yaml.matches("notiz:").count(), 1);
    assert_eq!(
        ab.take(take).unwrap().values.get(&second),
        Some(&Value::Text("bleibt".to_string()))
    );
    // The field itself is stored as it was: off is derived.
    assert!(ab.template.field(&second).unwrap().enabled);

    // A new key brings it back, and the first one stays.
    let mut merged = Rep::new(2, ab);
    let edit = FieldEdit {
        export_key: Some("anmerkung".to_string()),
        ..FieldEdit::default()
    };
    merged.field_edit(60, &second, edit);
    assert!(merged.sheet.template.effective_off().is_empty());
    assert_eq!(
        take_yaml(&merged.sheet, take)
            .unwrap()
            .matches("anmerkung:")
            .count(),
        1
    );
}

#[test]
fn a_clashing_field_is_no_gap_and_a_key_edit_into_a_clash_is_still_refused() {
    let (a0, _, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    keyed(&mut a, 30, "Notiz", "notiz");
    let second = keyed(&mut b, 40, "Anmerkung", "notiz");
    let required = FieldEdit {
        required: Some(true),
        ..FieldEdit::default()
    };
    b.field_edit(50, &second, required);
    let mut merged = Rep::new(1, join(&a.sheet, &b.sheet));

    let gaps = merged.sheet.gaps(Target::Take(take)).unwrap();
    assert!(gaps.iter().all(|g| g.field.as_ref() != Some(&second)));
    // Any other edit of the field in the clash works; a key that clashes with another does not.
    let label = FieldEdit {
        label: Some("Anm.".to_string()),
        ..FieldEdit::default()
    };
    merged.field_edit(60, &second, label);
    let clash = FieldEdit {
        export_key: Some("hero.iso".to_string()),
        ..FieldEdit::default()
    };
    let now = merged.now(70);
    assert!(matches!(
        merged.sheet.edit_field(&second, clash, now),
        Err(VfxError::BadKey(_))
    ));
}

/// The fields `second` clashes with after `first` was made on one device and `second` on
/// another: the ones that count as off.
fn clash(first: (Level, &str), second: (Level, &str)) -> usize {
    let (a0, _, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    keyed_at(&mut a, 30, first.0, "Eins", first.1);
    keyed_at(&mut b, 40, second.0, "Zwei", second.1);

    join(&a.sheet, &b.sheet).template.effective_off().len()
}

#[test]
fn keys_clash_per_file_take_and_new_setup_share_one_splat_and_day_have_their_own() {
    let (take, setup) = (Level::Take, Level::NewSetup);
    let (splat, day) = (Level::Splat, Level::Day);

    // take.yaml: a take field and a new-setup field.
    assert_eq!(clash((take, "notiz"), (setup, "notiz")), 1);
    // The same key in another file is no clash.
    assert_eq!(clash((take, "notiz"), (splat, "notiz")), 0);
    assert_eq!(clash((take, "notiz"), (day, "notiz")), 0);
    assert_eq!(clash((splat, "notiz"), (day, "notiz")), 0);
    assert_eq!(clash((splat, "notiz"), (splat, "notiz")), 1);
    assert_eq!(clash((day, "notiz"), (day, "notiz")), 1);
}

/// A local edit of a new field's key into `key` is refused (a clash with a fixed key or a
/// standard field).
fn refuses(level: Level, key: &str) -> bool {
    let (mut a, _, _) = base();
    let field = a.edit(30, |s, now| {
        s.add_field(level, "Neu", Kind::Text, now).unwrap()
    });
    let edit = FieldEdit {
        export_key: Some(key.to_string()),
        ..FieldEdit::default()
    };
    let now = a.now(40);

    matches!(
        a.sheet.edit_field(&field, edit, now),
        Err(VfxError::BadKey(_))
    )
}

#[test]
fn keys_clash_with_the_fixed_keys_of_their_file_only() {
    // `splat` and `raum` are fixed in splat.yaml, `klappe` and `hero.datei` in take.yaml,
    // `drehtag` in drehtag.yaml; a key of another file's list is free.
    assert!(refuses(Level::Splat, "splat"));
    assert!(refuses(Level::Splat, "raum"));
    assert!(!refuses(Level::Take, "splat"));
    assert!(!refuses(Level::Take, "raum"));
    assert!(refuses(Level::Take, "klappe.neu"));
    assert!(refuses(Level::NewSetup, "hero.datei"));
    assert!(refuses(Level::Day, "drehtag"));
    assert!(!refuses(Level::Day, "klappe"));
    assert!(!refuses(Level::Splat, "klappe"));
}

#[test]
fn keys_clash_as_expanded_paths_a_path_inside_another_does_but_a_longer_name_does_not() {
    let take = Level::Take;

    // Two new fields from two devices.
    assert_eq!(clash((take, "notiz"), (take, "notiz.text")), 1);
    assert_eq!(clash((take, "notiz.text"), (take, "notiz")), 1);
    assert_eq!(clash((take, "mein.iso"), (take, "mein.iso_max")), 0);
    assert_eq!(clash((take, "notiz"), (take, "notizen")), 0);
    // Against the standard fields: `hero.iso` is the ISO; `hero.iso_max` is another path. The
    // lens field `objektiv` writes `objektiv.name`, ...; `objektiv.blende` beside it is free.
    assert!(refuses(take, "hero.iso"));
    assert!(refuses(take, "hero"));
    assert!(!refuses(take, "hero.iso_max"));
    assert!(!refuses(take, "objektiv.blende_max"));
    assert!(refuses(take, "objektiv.name.zusatz"));
    assert!(refuses(take, "objektiv"));
}

#[test]
fn a_deleted_field_does_not_block_its_key_and_a_restore_into_a_clash_counts_as_off() {
    let (mut a, _, take) = base();
    let old = keyed(&mut a, 30, "Farbe", "farbe");
    a.edit(40, |s, now| s.remove_field(&old, now).unwrap());

    // The key is free again.
    let new = keyed(&mut a, 50, "Farbton", "farbe");
    assert!(a.sheet.template.effective_off().is_empty());

    // Restored later: it clashes like any two fields; the later made counts as off.
    let now = a.now(60);
    undelete_field(&mut a.sheet, &old, now);
    assert_eq!(
        a.sheet.template.effective_off(),
        BTreeSet::from([new.clone()])
    );
    let yaml = take_yaml(&a.sheet, take).unwrap();
    assert_eq!(yaml.matches("farbe:").count(), 1);
}
