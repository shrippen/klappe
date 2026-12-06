use super::*;

fn l(path: &str, hash: &str) -> Local {
    Local {
        path: path.into(),
        size: 1,
        hash: hash.into(),
    }
}

fn r(path: &str, etag: &str) -> Remote {
    Remote {
        path: path.into(),
        size: 1,
        etag: etag.into(),
        modified: "Sat, 06 Dec 2026 10:00:00 GMT".into(),
    }
}

fn seen(hash: &str, etag: &str) -> Seen {
    Seen {
        hash: hash.into(),
        etag: etag.into(),
    }
}

/// State with `a` recorded as hash `h1`, ETag `e1`.
fn base() -> State {
    next_state(
        &State::default(),
        &[("a".into(), Outcome::Synced(seen("h1", "e1")))],
    )
}

fn one(local: &[Local], remote: &[Remote], state: &State) -> Action {
    let steps = plan(local, remote, state, &[]);
    assert_eq!(steps.len(), 1);
    steps[0].action
}

#[test]
fn unchanged_is_same() {
    assert_eq!(one(&[l("a", "h1")], &[r("a", "e1")], &base()), Action::Same);
}

#[test]
fn changed_here_uploads() {
    assert_eq!(
        one(&[l("a", "h2")], &[r("a", "e1")], &base()),
        Action::Upload
    );
}

#[test]
fn changed_there_downloads() {
    assert_eq!(
        one(&[l("a", "h1")], &[r("a", "e2")], &base()),
        Action::Download
    );
}

#[test]
fn changed_on_both_sides_conflicts() {
    assert_eq!(
        one(&[l("a", "h2")], &[r("a", "e2")], &base()),
        Action::Conflict(ConflictKind::BothChanged)
    );
}

#[test]
fn deleted_there_unchanged_here_deletes_here() {
    assert_eq!(one(&[l("a", "h1")], &[], &base()), Action::DeleteLocal);
}

#[test]
fn deleted_here_unchanged_there_deletes_there() {
    assert_eq!(one(&[], &[r("a", "e1")], &base()), Action::DeleteRemote);
}

#[test]
fn changed_here_deleted_there_conflicts() {
    assert_eq!(
        one(&[l("a", "h2")], &[], &base()),
        Action::Conflict(ConflictKind::ChangedHereDeletedThere)
    );
}

#[test]
fn deleted_here_changed_there_conflicts() {
    assert_eq!(
        one(&[], &[r("a", "e2")], &base()),
        Action::Conflict(ConflictKind::DeletedHereChangedThere)
    );
}

#[test]
fn new_here_uploads_new_there_downloads() {
    let none = State::default();

    assert_eq!(one(&[l("a", "h1")], &[], &none), Action::Upload);
    assert_eq!(one(&[], &[r("a", "e1")], &none), Action::Download);
}

#[test]
fn added_on_both_sides_conflicts() {
    assert_eq!(
        one(&[l("a", "h1")], &[r("a", "e1")], &State::default()),
        Action::Conflict(ConflictKind::BothAdded)
    );
}

#[test]
fn gone_on_both_sides_forgets() {
    assert_eq!(one(&[], &[], &base()), Action::Forget);
}

#[test]
fn plan_is_sorted_by_path() {
    let steps = plan(
        &[l("b", "x"), l("a", "x")],
        &[r("c", "x")],
        &State::default(),
        &[],
    );
    let paths: Vec<_> = steps.iter().map(|s| s.path.as_str()).collect();

    assert_eq!(paths, ["a", "b", "c"]);
}

#[test]
fn git_conflict_copies_and_skipped_are_left_out() {
    let local = [
        l(".git/HEAD", "x"),
        l("sub/.git/config", "x"),
        l("a.konflikt-2026-12-06-143005.yaml", "x"),
        l("d/a.konflikt-2026-12-06-143005", "x"),
        l(".sicherung/old.yaml", "x"),
        l(".sicherung", "x"),
        l(".gitignore", "x"),
        l(".sicherung2/x", "x"),
        l("keep.yaml", "x"),
    ];
    let remote = [r(".git/HEAD", "x"), r(".sicherung/new.yaml", "x")];
    let steps = plan(&local, &remote, &State::default(), &[".sicherung/"]);
    let paths: Vec<_> = steps.iter().map(|s| s.path.as_str()).collect();

    assert_eq!(paths, [".gitignore", ".sicherung2/x", "keep.yaml"]);
}

#[test]
fn excluded_state_entries_are_left_out() {
    let state = next_state(
        &State::default(),
        &[(".git/HEAD".into(), Outcome::Synced(seen("h", "e")))],
    );

    assert!(plan(&[], &[], &state, &[]).is_empty());
}

#[test]
fn state_round_trips() {
    let state = base();
    let text = state.write().unwrap();

    assert!(text.starts_with("schema: 1\n"));
    assert_eq!(State::parse(&text).unwrap(), state);
}

#[test]
fn empty_state_round_trips() {
    let text = State::default().write().unwrap();

    assert_eq!(State::parse(&text).unwrap(), State::default());
}

#[test]
fn newer_schema_is_refused() {
    let err = State::parse("schema: 2\nfiles:\n  a: {shape: new}\n").unwrap_err();

    assert!(matches!(err, AbgleichError::Newer { found: 2 }));
}

#[test]
fn broken_yaml_is_an_error() {
    assert!(matches!(
        State::parse("files: [").unwrap_err(),
        AbgleichError::Yaml(_)
    ));
}

#[test]
fn next_state_replaces_drops_and_keeps() {
    let old = next_state(
        &State::default(),
        &[
            ("a".into(), Outcome::Synced(seen("h1", "e1"))),
            ("b".into(), Outcome::Synced(seen("h1", "e1"))),
            ("c".into(), Outcome::Synced(seen("h1", "e1"))),
        ],
    );
    let new = next_state(
        &old,
        &[
            ("a".into(), Outcome::Synced(seen("h2", "e2"))),
            ("b".into(), Outcome::Gone),
            ("d".into(), Outcome::Synced(seen("h3", "e3"))),
        ],
    );

    assert_eq!(new.get("a"), Some(&seen("h2", "e2")));
    assert_eq!(new.get("b"), None);
    assert_eq!(new.get("c"), Some(&seen("h1", "e1")));
    assert_eq!(new.get("d"), Some(&seen("h3", "e3")));
}

fn at() -> Stamp {
    Stamp {
        year: 2026,
        month: 12,
        day: 6,
        hour: 14,
        minute: 3,
        second: 5,
    }
}

#[test]
fn conflict_name_keeps_folder_and_extension() {
    assert_eq!(
        conflict_name("szenen/a.yaml", at()),
        "szenen/a.konflikt-2026-12-06-140305.yaml"
    );
    assert_eq!(
        conflict_name("a.tar.gz", at()),
        "a.tar.konflikt-2026-12-06-140305.gz"
    );
}

#[test]
fn conflict_name_without_extension() {
    assert_eq!(
        conflict_name("LIESMICH", at()),
        "LIESMICH.konflikt-2026-12-06-140305"
    );
    assert_eq!(
        conflict_name("d/.env", at()),
        "d/.env.konflikt-2026-12-06-140305"
    );
}

#[test]
fn conflict_name_is_excluded_from_sync() {
    let name = conflict_name("a.yaml", at());

    assert!(plan(&[l(&name, "x")], &[], &State::default(), &[]).is_empty());
}
