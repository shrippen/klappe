//! The filter list and the filter field (LF-48): the list, what it refuses, the value, carrying
//! over, what counts as changed, deleting, the exports and the merge.

use super::replicas::*;
use super::*;

/// The id of the live filter of this name.
pub(super) fn filter_id(sheet: &Sheet, name: &str) -> Uuid {
    sheet
        .live_filters()
        .into_iter()
        .find(|f| f.spec.v.name == name)
        .unwrap()
        .id
}

/// One entry of a filter value as a page sends it.
pub(super) fn entry(sheet: &Sheet, name: &str, strength: Option<&str>) -> Json {
    json!({"filter": filter_id(sheet, name).to_string(), "strength": strength})
}

fn put_filters(sheet: &mut Sheet, take: Uuid, entries: Vec<Json>) {
    set(
        sheet,
        EntityKind::Take,
        take,
        "filter",
        Json::Array(entries),
    );
}

fn try_filters(sheet: &mut Sheet, take: Uuid, value: Json) -> Result<(), VfxError> {
    sheet.set_value(EntityKind::Take, take, &id("filter"), &value, at(STAMP_A))
}

fn strengths(sheet: &Sheet, name: &str) -> Vec<String> {
    sheet
        .filter(filter_id(sheet, name))
        .unwrap()
        .spec
        .v
        .strengths
        .clone()
}

/// A day with one take and the standard filter list.
fn one_take() -> (Fx, Uuid) {
    let mut fx = fixture();
    let take = fx
        .sheet
        .add_take(fx.day, slate("12", "4", 1), at(STAMP_A))
        .unwrap();

    (fx, take)
}

#[test]
fn a_new_project_has_the_standard_filters_in_order() {
    let sheet = new_sheet("Mythos");

    let list: Vec<(String, Vec<String>)> = sheet
        .live_filters()
        .into_iter()
        .map(|f| (f.spec.v.name.clone(), f.spec.v.strengths.clone()))
        .collect();

    let texts = |s: &[&str]| s.iter().map(|t| t.to_string()).collect::<Vec<_>>();
    assert_eq!(
        list,
        vec![
            (
                "ND".to_string(),
                texts(&["0.3", "0.6", "0.9", "1.2", "1.5", "1.8"])
            ),
            (
                "Black Pro-Mist".to_string(),
                texts(&["1/8", "1/4", "1/2", "1"])
            ),
            ("Pol".to_string(), vec![]),
        ]
    );
}

#[test]
fn the_standard_template_has_a_filter_field_on_take_level() {
    let sheet = new_sheet("Mythos");

    let field = sheet.template.field(&id("filter")).unwrap();

    assert_eq!(field.kind, Kind::Filter);
    assert_eq!(field.level, Level::Take);
    assert_eq!(field.export_key, "filter");
    assert!(field.carry && field.enabled && !field.required);
}

#[test]
fn a_filter_is_added_and_its_strengths_set() {
    let mut sheet = new_sheet("Mythos");

    let new = sheet.add_filter("  Streak ", at(STAMP_A)).unwrap();
    let edit = FilterEdit {
        strengths: Some(vec![" 1 ".to_string(), "2".to_string()]),
        ..FilterEdit::default()
    };
    sheet.edit_filter(new, edit, at(STAMP_A)).unwrap();

    let filter = sheet.filter(new).unwrap();
    assert_eq!(filter.spec.v.name, "Streak");
    assert_eq!(filter.spec.v.strengths, vec!["1", "2"]);
}

#[test]
fn names_and_strengths_refuse_equals_bar_dash_and_empty() {
    let mut sheet = new_sheet("Mythos");
    let before = sheet.filters.len();

    for name in ["A=B", "A|B", "-", "", "   "] {
        assert!(sheet.add_filter(name, at(STAMP_A)).is_err(), "{name:?}");
    }
    assert_eq!(sheet.filters.len(), before);

    let nd = filter_id(&sheet, "ND");
    for bad in ["1=2", "1|2", "", "  "] {
        let edit = FilterEdit {
            strengths: Some(vec!["0.3".to_string(), bad.to_string()]),
            ..FilterEdit::default()
        };
        assert!(sheet.edit_filter(nd, edit, at(STAMP_A)).is_err(), "{bad:?}");
    }
    for bad in ["N=D", "N|D", "-", ""] {
        let edit = FilterEdit {
            name: Some(bad.to_string()),
            ..FilterEdit::default()
        };
        assert!(sheet.edit_filter(nd, edit, at(STAMP_A)).is_err(), "{bad:?}");
    }
    assert_eq!(strengths(&sheet, "ND").len(), 6);
    assert!(sheet.filter(nd).unwrap().spec.v.name == "ND");
}

#[test]
fn a_dash_inside_a_name_is_fine() {
    let mut sheet = new_sheet("Mythos");

    assert!(sheet.add_filter("Pro-Mist", at(STAMP_A)).is_ok());
}

#[test]
fn a_take_takes_no_one_or_several_filters_and_the_same_one_twice() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;

    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "Pol", None)],
    );
    let both = s.take(take).unwrap().values.get(&id("filter")).cloned();
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "ND", Some("0.3"))],
    );
    let stacked = s.take(take).unwrap().values.get(&id("filter")).cloned();

    let nd = filter_id(s, "ND");
    let pol = filter_id(s, "Pol");
    let use_of = |filter, strength: Option<&str>| FilterUse {
        filter,
        strength: strength.map(str::to_string),
    };
    assert_eq!(
        both,
        Some(Value::Filters(vec![
            use_of(nd, Some("0.6")),
            use_of(pol, None)
        ]))
    );
    assert_eq!(
        stacked,
        Some(Value::Filters(vec![
            use_of(nd, Some("0.6")),
            use_of(nd, Some("0.3"))
        ]))
    );
}

#[test]
fn no_filters_is_a_value_and_differs_from_not_recorded() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    let field = s.template.field(&id("filter")).unwrap().clone();

    put_filters(s, take, vec![]);
    let none = s.read(&field, &s.take(take).unwrap().values).cloned();
    set(s, EntityKind::Take, take, "filter", Json::Null);
    let unknown = s.read(&field, &s.take(take).unwrap().values).cloned();

    assert_eq!(none, Some(Value::Filters(vec![])));
    assert_eq!(unknown, None);
}

#[test]
fn a_filter_value_must_fit_the_list() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    let nd = filter_id(s, "ND").to_string();
    let pol = filter_id(s, "Pol").to_string();
    let gone = Uuid::new_v4().to_string();

    let bad = [
        json!("ND"),
        json!([{"filter": nd, "strength": "0.7"}]),
        json!([{"filter": nd, "strength": null}]),
        json!([{"filter": pol, "strength": "1"}]),
        json!([{"filter": gone, "strength": null}]),
        json!([{"filter": "x", "strength": null}]),
        json!([{"strength": "0.3"}]),
        json!([{"filter": nd, "strength": 0.3}]),
        json!([5]),
    ];
    for value in bad {
        assert!(try_filters(s, take, value.clone()).is_err(), "{value}");
    }

    assert!(s.take(take).unwrap().values.get(&id("filter")).is_none());
    // A page may send the name along; it is not read.
    let named = json!([{"filter": nd, "strength": "0.3", "name": "ND"}]);
    assert!(try_filters(s, take, named).is_ok());
}

#[test]
fn next_take_carries_the_filters() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "Pol", None)],
    );

    let next = s.next_take(take, at(STAMP_A)).unwrap();

    assert_eq!(
        s.take(next).unwrap().values.get(&id("filter")),
        s.take(take).unwrap().values.get(&id("filter"))
    );
    assert!(s.take(next).unwrap().values.get(&id("filter")).is_some());
}

#[test]
fn no_filters_is_carried_too() {
    let (mut fx, take) = one_take();
    put_filters(&mut fx.sheet, take, vec![]);

    let next = fx.sheet.next_take(take, at(STAMP_A)).unwrap();

    assert_eq!(
        fx.sheet.take(next).unwrap().values.get(&id("filter")),
        Some(&Value::Filters(vec![]))
    );
}

#[test]
fn changed_is_a_different_collection_of_filter_and_strength() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "Pol", None)],
    );
    let next = s.next_take(take, at(STAMP_A)).unwrap();
    let changed = |s: &Sheet| s.changed_fields(next).unwrap().contains(&id("filter"));
    assert!(!changed(s), "carried over is not changed");

    // The order does not count.
    put_filters(
        s,
        next,
        vec![entry(s, "Pol", None), entry(s, "ND", Some("0.6"))],
    );
    assert!(!changed(s));

    // A strength does.
    put_filters(
        s,
        next,
        vec![entry(s, "ND", Some("0.9")), entry(s, "Pol", None)],
    );
    assert!(changed(s));

    // A filter named twice counts twice.
    put_filters(
        s,
        next,
        vec![
            entry(s, "ND", Some("0.6")),
            entry(s, "Pol", None),
            entry(s, "Pol", None),
        ],
    );
    assert!(changed(s));
    put_filters(s, next, vec![entry(s, "ND", Some("0.6"))]);
    assert!(changed(s));

    // None at all differs from not recorded.
    put_filters(s, next, vec![]);
    assert!(changed(s));
    set(s, EntityKind::Take, take, "filter", Json::Null);
    assert!(changed(s));
    set(s, EntityKind::Take, next, "filter", Json::Null);
    assert!(!changed(s));
}

#[test]
fn the_same_stack_in_another_order_is_not_changed() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "ND", Some("0.3"))],
    );
    let next = s.next_take(take, at(STAMP_A)).unwrap();

    put_filters(
        s,
        next,
        vec![entry(s, "ND", Some("0.3")), entry(s, "ND", Some("0.6"))],
    );

    assert!(s.changed_fields(next).unwrap().is_empty());
}

#[test]
fn deleting_a_filter_touches_no_value() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "Pol", None)],
    );
    let before = s.take(take).unwrap().values.clone();
    let nd = filter_id(s, "ND");

    s.remove(EntityKind::Filter, nd, at(STAMP_A)).unwrap();

    assert_eq!(s.take(take).unwrap().values, before);
    assert!(s.filter(nd).is_err());
    assert!(s.live_filters().iter().all(|f| f.id != nd));
    let field = s.template.field(&id("filter")).unwrap();
    assert!(s.read(field, &s.take(take).unwrap().values).is_some());
    // It still reads with its name in the exports.
    let yaml = take_yaml(s, take).unwrap();
    assert!(
        yaml.contains("- {name: \"ND\", staerke: \"0.6\"}\n"),
        "{yaml}"
    );
}

#[test]
fn take_yaml_lists_the_filters_as_in_6_1() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![
            entry(s, "ND", Some("0.6")),
            entry(s, "Pol", None),
            entry(s, "ND", Some("0.3")),
        ],
    );

    let text = take_yaml(s, take).unwrap();

    let want = "filter:\n  - {name: \"ND\", staerke: \"0.6\"}\n  - {name: \"Pol\", staerke: null}\n  - {name: \"ND\", staerke: \"0.3\"}\n";
    assert!(text.contains(want), "{text}");
    let v: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();
    assert_eq!(v["filter"][0]["name"], serde_yaml_ng::Value::from("ND"));
    assert_eq!(v["filter"][0]["staerke"], serde_yaml_ng::Value::from("0.6"));
    assert!(v["filter"][1]["staerke"].is_null());
}

#[test]
fn take_yaml_no_filters_is_an_empty_list_and_not_recorded_is_null() {
    let (mut fx, take) = one_take();
    put_filters(&mut fx.sheet, take, vec![]);
    let none = take_yaml(&fx.sheet, take).unwrap();
    set(&mut fx.sheet, EntityKind::Take, take, "filter", Json::Null);
    let unknown = take_yaml(&fx.sheet, take).unwrap();

    assert!(none.contains("\nfilter: []\n"), "{none}");
    assert!(unknown.contains("\nfilter: null\n"), "{unknown}");
}

#[test]
fn takes_csv_has_name_equals_strength_joined_by_bars() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.9")), entry(s, "Pol", None)],
    );
    let second = s.next_take(take, at(STAMP_A)).unwrap();
    put_filters(s, second, vec![]);
    let third = s.next_take(second, at(STAMP_A)).unwrap();
    set(s, EntityKind::Take, third, "filter", Json::Null);

    let csv = takes_csv(s, fx.day).unwrap();

    let lines: Vec<&str> = csv.lines().collect();
    let column = lines[0].split(',').position(|h| h == "filter").unwrap();
    let cells: Vec<&str> = lines[1..]
        .iter()
        .map(|l| l.split(',').nth(column).unwrap())
        .collect();
    assert_eq!(cells, vec!["ND=0.9|Pol", "-", ""]);
}

#[test]
fn json_holds_the_filters_the_day_uses_with_their_strengths() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "Pol", None)],
    );
    let nd = filter_id(s, "ND");

    let back: Json = serde_json::from_str(&day_json(s, fx.day).unwrap()).unwrap();

    let names: Vec<&str> = back["filters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["ND", "Pol"]);
    assert_eq!(back["filters"][0]["id"], json!(nd.to_string()));
    assert_eq!(back["filters"][0]["strengths"].as_array().unwrap().len(), 6);
    assert_eq!(
        back["takes"][0]["values"]["filter"],
        json!({"type": "filters", "value": [
            {"filter": nd.to_string(), "strength": "0.6"},
            {"filter": filter_id(s, "Pol").to_string(), "strength": null},
        ]})
    );
}

#[test]
fn a_backup_keeps_the_list_and_the_values() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(s, take, vec![entry(s, "ND", Some("0.6"))]);

    let back = restore(&backup_json(std::slice::from_ref(s)).unwrap()).unwrap();

    assert_eq!(back[0], *s);
}

#[test]
fn the_filter_list_joins_per_filter_by_the_later_edit() {
    let (a0, _, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    let nd = filter_id(&a.sheet, "ND");

    let add = |s: &mut Sheet, now| s.add_filter("Streak", now).unwrap();
    let streak = a.edit(30, add);
    let edit = |strengths: &[&str]| FilterEdit {
        strengths: Some(strengths.iter().map(|s| s.to_string()).collect()),
        ..FilterEdit::default()
    };
    a.edit(40, |s, now| s.edit_filter(nd, edit(&["0.3"]), now).unwrap());
    b.edit(50, |s, now| {
        s.edit_filter(nd, edit(&["0.3", "2.1"]), now).unwrap()
    });
    b.edit(60, |s, now| {
        s.remove(EntityKind::Filter, filter_id(&a0.sheet, "Pol"), now)
            .unwrap()
    });
    let merged = join(&a.sheet, &b.sheet);

    assert_eq!(strengths(&merged, "ND"), vec!["0.3", "2.1"]);
    assert!(merged.filter(streak).is_ok());
    assert!(merged.live_filters().iter().all(|f| f.spec.v.name != "Pol"));
}

#[test]
fn a_filter_value_joins_as_one_register() {
    let (mut a, _, take) = base();
    let nd = filter_id(&a.sheet, "ND");
    let value = |strength: &str| json!([{"filter": nd.to_string(), "strength": strength}]);
    a.put(30, EntityKind::Take, take, "filter", value("0.3"));
    let mut b = a.fork(2);

    a.put(100, EntityKind::Take, take, "filter", value("0.6"));
    b.put(50, EntityKind::Take, take, "filter", json!([]));
    let merged = Rep::new(1, join(&a.sheet, &b.sheet));

    assert_eq!(
        merged.take_value(take, "filter"),
        Some(Value::Filters(vec![FilterUse {
            filter: nd,
            strength: Some("0.6".to_string())
        }]))
    );
}

#[test]
fn a_deleted_filter_comes_back_from_the_trash_with_its_values() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(s, take, vec![entry(s, "ND", Some("0.6"))]);
    let nd = filter_id(s, "ND");
    s.remove(EntityKind::Filter, nd, at(STAMP_A)).unwrap();

    undelete(s, EntityKind::Filter, nd, at(STAMP_A));

    assert!(s.filter(nd).is_ok());
    assert!(s.live_filters().iter().any(|f| f.id == nd));
}

#[test]
fn joined_projects_keep_one_filter_per_name_and_every_other() {
    let mut a = Sheet::new("Mythos", at(STAMP_A));
    let mut b = Sheet::new("Mythos", at(STAMP_A));
    let streak = b.add_filter("Streak", at(STAMP_A)).unwrap();
    let nd_b = filter_id(&b, "ND");
    a.belongs.add(b.id, at(STAMP_A).mark);

    let read = read_as_one(&[a.clone(), b.clone()]);

    assert_eq!(read.len(), 1);
    let ids: Vec<Uuid> = read[0].filters.iter().map(|f| f.id).collect();
    assert!(ids.contains(&streak) && !ids.contains(&nd_b));
    assert_eq!(ids.len(), a.filters.len() + 1);
}

#[test]
fn an_edit_of_a_filter_in_the_joined_view_is_written_back() {
    let mut a = Sheet::new("Mythos", at(STAMP_A));
    let b = Sheet::new("Mythos", at(STAMP_A));
    a.belongs.add(b.id, at(STAMP_A).mark);
    let mut stored = vec![a, b];
    let before = read_as_one(&stored).remove(0);
    let mut after = before.clone();
    let streak = after.add_filter("Streak", at(STAMP_A)).unwrap();
    let pol = filter_id(&after, "Pol");
    after.remove(EntityKind::Filter, pol, at(STAMP_A)).unwrap();

    write_back(&mut stored, &before, &after);

    let again = read_as_one(&stored).remove(0);
    assert!(again.filter(streak).is_ok());
    assert!(again.filter(pol).is_err());
}

#[test]
fn entries_already_stored_stay_valid_when_the_list_changes() {
    let (mut fx, take) = one_take();
    let s = &mut fx.sheet;
    put_filters(
        s,
        take,
        vec![entry(s, "ND", Some("0.6")), entry(s, "Pol", None)],
    );
    let next = s.next_take(take, at(STAMP_A)).unwrap();
    let (nd, pol) = (filter_id(s, "ND"), filter_id(s, "Pol"));
    let edit = |strengths: &[&str]| FilterEdit {
        strengths: Some(strengths.iter().map(|t| t.to_string()).collect()),
        ..FilterEdit::default()
    };
    s.edit_filter(nd, edit(&["0.3", "0.9"]), at(STAMP_A))
        .unwrap();
    s.edit_filter(pol, edit(&["linear"]), at(STAMP_A)).unwrap();

    // Adding and removing a chip sends the whole list, in both takes.
    for t in [take, next] {
        let kept = vec![entry(s, "ND", Some("0.6")), entry(s, "Pol", None)];
        let mut more = kept.clone();
        more.push(entry(s, "ND", Some("0.3")));
        assert!(try_filters(s, t, Json::Array(more)).is_ok());
        assert!(try_filters(s, t, Json::Array(kept[..1].to_vec())).is_ok());
    }
    // A new entry is still checked.
    let bad = json!([entry(s, "ND", Some("0.6")), entry(s, "ND", Some("9"))]);
    assert!(try_filters(s, take, bad).is_err());
    // Pol has strengths now, so Pol without one is new and wrong; in `next` it is stored.
    let bad = json!([entry(s, "ND", Some("0.6")), entry(s, "Pol", None)]);
    assert!(try_filters(s, take, bad).is_err());
}

#[test]
fn a_strength_is_added_once() {
    let mut sheet = new_sheet("Mythos");
    let nd = filter_id(&sheet, "ND");
    let edit = FilterEdit {
        strengths: Some(vec!["0.3".into(), " 0.3".into(), "0.6".into()]),
        ..FilterEdit::default()
    };

    sheet.edit_filter(nd, edit, at(STAMP_A)).unwrap();

    assert_eq!(strengths(&sheet, "ND"), vec!["0.3", "0.6"]);
}
