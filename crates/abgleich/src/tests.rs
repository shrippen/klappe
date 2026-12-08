use super::*;

const MODIFIED: &str = "Sat, 06 Dec 2026 10:00:00 GMT";
const ZIEL: &str = "https://cloud/dav/film";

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
        modified: MODIFIED.into(),
    }
}

fn seen(hash: &str, etag: &str) -> Seen {
    Seen {
        hash: hash.into(),
        etag: etag.into(),
        size: 1,
        modified: MODIFIED.into(),
    }
}

/// State with `a` recorded as hash `h1`, ETag `e1`.
fn base() -> State {
    next_state(
        &State::new(ZIEL),
        ZIEL,
        &[("a".into(), Outcome::Synced(seen("h1", "e1")))],
    )
}

fn one(local: &[Local], remote: &[Remote], state: &State) -> Action {
    let steps = plan(local, remote, state, ZIEL).steps;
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
    // "b" stays on both sides, so this is no lost folder.
    let p = full(
        &[l("a", "h1"), l("b", "h1")],
        &[r("b", "e1")],
        &state_of(&["a", "b"]),
    );

    assert_eq!(actions(&p), [Action::DeleteLocal, Action::Same]);
}

#[test]
fn deleted_here_unchanged_there_deletes_there() {
    let p = full(
        &[l("b", "h1")],
        &[r("a", "e1"), r("b", "e1")],
        &state_of(&["a", "b"]),
    );

    assert_eq!(actions(&p), [Action::DeleteRemote, Action::Same]);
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
    let none = State::new(ZIEL);

    assert_eq!(one(&[l("a", "h1")], &[], &none), Action::Upload);
    assert_eq!(one(&[], &[r("a", "e1")], &none), Action::Download);
}

#[test]
fn added_on_both_sides_conflicts() {
    assert_eq!(
        one(&[l("a", "h1")], &[r("a", "e1")], &State::new(ZIEL)),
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
        &State::new(ZIEL),
        ZIEL,
    )
    .steps;
    let paths: Vec<_> = steps.iter().map(|s| s.path.as_str()).collect();

    assert_eq!(paths, ["a", "b", "c"]);
}

#[test]
fn dot_names_and_conflict_copies_are_left_out() {
    let local = [
        l(".git/HEAD", "x"),
        l("sub/.git/config", "x"),
        l("a.konflikt-2026-12-06-143005.yaml", "x"),
        l("d/a.konflikt-2026-12-06-143005", "x"),
        l(".sicherung/old.yaml", "x"),
        l(".sicherung", "x"),
        l(".gitignore", "x"),
        l(".x/deep/y", "x"),
        l("keep.yaml", "x"),
    ];
    let remote = [r(".git/HEAD", "x"), r(".sicherung/new.yaml", "x")];
    let steps = plan(&local, &remote, &State::new(ZIEL), ZIEL).steps;
    let paths: Vec<_> = steps.iter().map(|s| s.path.as_str()).collect();

    assert_eq!(paths, ["keep.yaml"]);
}

#[test]
fn excluded_state_entries_are_left_out() {
    let state = next_state(
        &State::new(ZIEL),
        ZIEL,
        &[(".git/HEAD".into(), Outcome::Synced(seen("h", "e")))],
    );

    assert!(plan(&[], &[], &state, ZIEL).steps.is_empty());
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
    let text = State::new(ZIEL).write().unwrap();

    assert_eq!(State::parse(&text).unwrap(), State::new(ZIEL));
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
        &State::new(ZIEL),
        ZIEL,
        &[
            ("a".into(), Outcome::Synced(seen("h1", "e1"))),
            ("b".into(), Outcome::Synced(seen("h1", "e1"))),
            ("c".into(), Outcome::Synced(seen("h1", "e1"))),
        ],
    );
    let new = next_state(
        &old,
        ZIEL,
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

    assert!(plan(&[l(&name, "x")], &[], &State::new(ZIEL), ZIEL)
        .steps
        .is_empty());
}

fn full(local: &[Local], remote: &[Remote], state: &State) -> Plan {
    plan(local, remote, state, ZIEL)
}

fn state_of(paths: &[&str]) -> State {
    let applied: Vec<_> = paths
        .iter()
        .map(|p| (p.to_string(), Outcome::Synced(seen("h1", "e1"))))
        .collect();

    next_state(&State::new(ZIEL), ZIEL, &applied)
}

fn actions(p: &Plan) -> Vec<Action> {
    p.steps.iter().map(|s| s.action).collect()
}

// Mass delete guard.

#[test]
fn state_of_another_folder_counts_as_none() {
    let old = state_of(&["a"]);
    let p = plan(&[l("a", "h1")], &[r("a", "e1")], &old, "https://other");

    assert_eq!(actions(&p), [Action::Conflict(ConflictKind::BothAdded)]);
}

#[test]
fn state_of_another_folder_deletes_nothing() {
    let old = state_of(&["a"]);
    let p = plan(&[l("a", "h1")], &[], &old, "https://other");

    assert_eq!(actions(&p), [Action::Upload]);
    assert_eq!(p.refused, None);
}

#[test]
fn next_state_forgets_a_state_of_another_folder() {
    let old = state_of(&["a"]);
    let new = next_state(&old, "https://other", &[]);

    assert_eq!(new.get("a"), None);
    assert_eq!(new.ziel(), "https://other");
}

#[test]
fn empty_server_does_not_delete_everything_here() {
    let old = state_of(&["a", "b"]);
    let p = full(&[l("a", "h1"), l("b", "h1")], &[], &old);

    assert!(p.steps.is_empty());
    assert_eq!(p.held.len(), 2);
    assert_eq!(p.refused, Some(Refusal::SideEmpty(Side::Remote)));
}

#[test]
fn empty_folder_does_not_delete_everything_there() {
    let old = state_of(&["a", "b"]);
    let p = full(&[], &[r("a", "e1"), r("b", "e1")], &old);

    assert!(p.steps.is_empty());
    assert_eq!(p.held.len(), 2);
    assert_eq!(p.refused, Some(Refusal::SideEmpty(Side::Local)));
}

#[test]
fn server_missing_all_remembered_files_is_refused_too() {
    let old = state_of(&["a", "b"]);
    let p = full(&[l("a", "h1"), l("b", "h1")], &[r("new", "e9")], &old);

    assert!(p.steps.is_empty());
    assert_eq!(
        p.held.iter().map(|s| s.action).collect::<Vec<_>>(),
        [Action::DeleteLocal, Action::DeleteLocal, Action::Download]
    );
    assert_eq!(p.refused, Some(Refusal::SideEmpty(Side::Remote)));
}

#[test]
fn one_delete_among_others_is_not_refused() {
    let old = state_of(&["a", "b"]);
    let p = full(&[l("a", "h1"), l("b", "h1")], &[r("a", "e1")], &old);

    assert_eq!(actions(&p), [Action::Same, Action::DeleteLocal]);
    assert_eq!(p.refused, None);
}

// Unicode.

const NFC: &str = "sz\u{e4}ne.yaml";
const NFD: &str = "sza\u{308}ne.yaml";

#[test]
fn nfd_here_and_nfc_there_are_the_same_file() {
    let state = state_of(&[NFC]);
    let p = full(&[l(NFD, "h1")], &[r(NFC, "e1")], &state);

    assert_eq!(actions(&p), [Action::Same]);
    assert_eq!(p.steps[0].path, NFC);
    assert_eq!(p.steps[0].here.as_deref(), Some(NFD));
    assert_eq!(p.steps[0].there.as_deref(), Some(NFC));
    assert_eq!(p.steps[0].local_path(), NFD);
    assert_eq!(p.steps[0].remote_path(), NFC);
}

#[test]
fn nfd_here_and_nfc_there_without_state_is_one_path() {
    let p = full(&[l(NFD, "h1")], &[r(NFC, "e1")], &State::new(ZIEL));

    assert_eq!(actions(&p), [Action::Conflict(ConflictKind::BothAdded)]);
}

#[test]
fn nfd_spelling_causes_no_deletes() {
    let state = state_of(&[NFC, "b"]);
    let p = full(
        &[l(NFD, "h1"), l("b", "h1")],
        &[r(NFC, "e1"), r("b", "e1")],
        &state,
    );

    assert_eq!(actions(&p), [Action::Same, Action::Same]);
}

#[test]
fn single_sided_file_keeps_its_own_spelling() {
    let p = full(&[l(NFD, "h1")], &[], &State::new(ZIEL));

    assert_eq!(p.steps[0].remote_path(), NFD);
    assert_eq!(p.steps[0].path, NFC);
}

// Case.

#[test]
fn rename_in_case_on_the_server_clashes() {
    let state = state_of(&["a.yaml"]);
    let p = full(&[l("a.yaml", "h1")], &[r("A.yaml", "e1")], &state);

    assert_eq!(
        actions(&p),
        [
            Action::Conflict(ConflictKind::CaseClash),
            Action::Conflict(ConflictKind::CaseClash)
        ]
    );
}

#[test]
fn two_spellings_on_the_server_clash() {
    let p = full(
        &[],
        &[r("a.yaml", "e1"), r("A.yaml", "e2")],
        &State::new(ZIEL),
    );

    assert_eq!(
        actions(&p),
        [
            Action::Conflict(ConflictKind::CaseClash),
            Action::Conflict(ConflictKind::CaseClash)
        ]
    );
}

#[test]
fn two_spellings_here_clash_with_a_remote_one() {
    let p = full(
        &[l("a", "h1"), l("A", "h2")],
        &[r("a", "e1")],
        &State::new(ZIEL),
    );

    assert_eq!(
        actions(&p),
        [
            Action::Conflict(ConflictKind::CaseClash),
            Action::Conflict(ConflictKind::CaseClash)
        ]
    );
}

#[test]
fn same_case_is_no_clash() {
    let p = full(&[l("a", "h1"), l("b", "h1")], &[], &State::new(ZIEL));

    assert_eq!(actions(&p), [Action::Upload, Action::Upload]);
}

// Servers without ETags.

fn plain(etag: &str, size: u64, modified: &str) -> Remote {
    Remote {
        path: "a".into(),
        size,
        etag: etag.into(),
        modified: modified.into(),
    }
}

#[test]
fn without_etags_same_size_and_date_is_unchanged() {
    let state = next_state(
        &State::new(ZIEL),
        ZIEL,
        &[(
            "a".into(),
            Outcome::Synced(Seen {
                etag: String::new(),
                ..seen("h1", "")
            }),
        )],
    );

    assert_eq!(
        one(&[l("a", "h1")], &[plain("", 1, MODIFIED)], &state),
        Action::Same
    );
}

#[test]
fn without_etags_a_new_size_is_a_change() {
    let state = next_state(
        &State::new(ZIEL),
        ZIEL,
        &[(
            "a".into(),
            Outcome::Synced(Seen {
                etag: String::new(),
                ..seen("h1", "")
            }),
        )],
    );

    assert_eq!(
        one(&[l("a", "h1")], &[plain("", 2, MODIFIED)], &state),
        Action::Download
    );
}

#[test]
fn without_etags_a_new_date_is_a_change() {
    let state = next_state(
        &State::new(ZIEL),
        ZIEL,
        &[(
            "a".into(),
            Outcome::Synced(Seen {
                etag: String::new(),
                ..seen("h1", "")
            }),
        )],
    );

    assert_eq!(
        one(&[l("a", "h1")], &[plain("", 1, "later")], &state),
        Action::Download
    );
}

#[test]
fn without_etag_and_date_the_server_counts_as_changed() {
    let state = next_state(
        &State::new(ZIEL),
        ZIEL,
        &[(
            "a".into(),
            Outcome::Synced(Seen {
                etag: String::new(),
                modified: String::new(),
                ..seen("h1", "")
            }),
        )],
    );

    assert_eq!(
        one(&[l("a", "h1")], &[plain("", 1, "")], &state),
        Action::Download
    );
    assert_eq!(
        one(&[l("a", "h2")], &[plain("", 1, "")], &state),
        Action::Conflict(ConflictKind::BothChanged)
    );
}

#[test]
fn one_missing_etag_falls_back_to_size_and_date() {
    assert_eq!(
        one(&[l("a", "h1")], &[plain("", 1, MODIFIED)], &base()),
        Action::Same
    );
}

#[test]
fn equal_etags_win_over_a_different_date() {
    assert_eq!(
        one(&[l("a", "h1")], &[plain("e1", 9, "later")], &base()),
        Action::Same
    );
}

#[test]
fn state_round_trips_size_modified_and_ziel() {
    let state = base();
    let back = State::parse(&state.write().unwrap()).unwrap();

    assert_eq!(back.ziel(), ZIEL);
    assert_eq!(back.get("a"), Some(&seen("h1", "e1")));
}

// Skip and conflict copy names.

#[test]
fn only_the_full_copy_pattern_is_excluded() {
    let p = full(
        &[
            l("notizen.konflikt-liste.md", "x"),
            l("n.konflikt-2026-12-06-14030.md", "x"),
        ],
        &[],
        &State::new(ZIEL),
    );

    assert_eq!(p.steps.len(), 2);
}

#[test]
fn copy_pattern_with_dotted_stem_is_excluded() {
    let p = full(
        &[l("a.b.konflikt-2026-12-06-143005.tar.gz", "x")],
        &[],
        &State::new(ZIEL),
    );

    assert!(p.steps.is_empty());
}

#[test]
fn the_abgleich_folder_is_never_synced() {
    let p = full(
        &[l(".abgleich/a.yaml", "x"), l(".abgleich", "x"), l("k", "x")],
        &[r(".abgleich/b.yaml", "x")],
        &State::new(ZIEL),
    );

    assert_eq!(p.steps.len(), 1);
}

// Two runs: the guard trips again when nothing was executed.

#[test]
fn guard_trips_again_on_the_next_run_here_empty() {
    let state = state_of(&["a", "b"]);
    let remote = [r("a", "e1"), r("b", "e1"), r("d", "e9")];
    let first = full(&[], &remote, &state);

    assert!(first.steps.is_empty());
    assert_eq!(first.refused, Some(Refusal::SideEmpty(Side::Local)));
    assert!(first.held.iter().any(|s| s.action == Action::Download));

    // Nothing ran, so the state is the same.
    let second = full(&[], &remote, &state);

    assert_eq!(second, first);
}

#[test]
fn guard_trips_again_on_the_next_run_server_empty() {
    let state = state_of(&["a", "b"]);
    let local = [l("a", "h1"), l("b", "h1"), l("d", "h9")];
    let first = full(&local, &[], &state);

    assert!(first.steps.is_empty());
    assert_eq!(first.refused, Some(Refusal::SideEmpty(Side::Remote)));
    assert_eq!(full(&local, &[], &state), first);
}

#[test]
fn held_is_the_whole_plan() {
    let state = state_of(&["a", "b"]);
    let p = full(&[l("a", "h1"), l("b", "h1"), l("n", "h")], &[], &state);

    assert_eq!(
        p.held.iter().map(|s| s.action).collect::<Vec<_>>(),
        [Action::DeleteLocal, Action::DeleteLocal, Action::Upload]
    );
}

#[test]
fn most_gone_trips_the_guard() {
    let state = state_of(&["a", "b", "c", "d"]);
    let local = [l("a", "h1"), l("b", "h1"), l("c", "h1"), l("d", "h1")];
    let p = full(&local, &[r("d", "e1")], &state);

    assert!(p.steps.is_empty());
    assert_eq!(p.refused, Some(Refusal::MostGone(Side::Remote)));
    assert_eq!(p.held.len(), 4);
}

#[test]
fn half_gone_does_not_trip() {
    let state = state_of(&["a", "b", "c", "d"]);
    let local = [l("a", "h1"), l("b", "h1"), l("c", "h1"), l("d", "h1")];
    let p = full(&local, &[r("c", "e1"), r("d", "e1")], &state);

    assert_eq!(p.refused, None);
    assert_eq!(p.steps.len(), 4);
}

#[test]
fn one_of_four_gone_deletes_normally() {
    let state = state_of(&["a", "b", "c", "d"]);
    let local = [l("a", "h1"), l("b", "h1"), l("c", "h1"), l("d", "h1")];
    let remote = [r("b", "e1"), r("c", "e1"), r("d", "e1")];
    let p = full(&local, &remote, &state);

    assert_eq!(p.refused, None);
    assert_eq!(p.steps[0].action, Action::DeleteLocal);
}

#[test]
fn most_deleted_here_trips_for_the_server() {
    let state = state_of(&["a", "b", "c", "d"]);
    let remote = [r("a", "e1"), r("b", "e1"), r("c", "e1"), r("d", "e1")];
    let p = full(&[l("d", "h1")], &remote, &state);

    assert_eq!(p.refused, Some(Refusal::MostGone(Side::Local)));
    assert!(p.steps.is_empty());
}

// The folder address.

#[test]
fn ziel_is_compared_in_one_form() {
    let state = state_of(&["a"]);
    let state = next_state(&state, "https://cloud/dav/film", &[]);
    let state = next_state(
        &state,
        "https://cloud/dav/film",
        &[("a".into(), Outcome::Synced(seen("h1", "e1")))],
    );

    for ziel in [
        "https://cloud/dav/film/",
        "HTTPS://Cloud/dav/film",
        "https://cloud/dav/%66ilm",
    ] {
        let p = plan(&[l("a", "h1")], &[r("a", "e1")], &state, ziel);

        assert_eq!(actions(&p), [Action::Same], "{ziel}");
    }
}

#[test]
fn ziel_keeps_what_differs() {
    let state = next_state(
        &State::new("https://cloud/dav/film"),
        "https://cloud/dav/film",
        &[("a".into(), Outcome::Synced(seen("h1", "e1")))],
    );
    let p = plan(
        &[l("a", "h1")],
        &[r("a", "e1")],
        &state,
        "https://cloud/dav/Film",
    );

    assert_eq!(actions(&p), [Action::Conflict(ConflictKind::BothAdded)]);
}

#[test]
fn state_stores_the_normal_form() {
    let state = State::new("HTTPS://Cloud/dav/Film%20x/");

    assert_eq!(state.ziel(), "https://cloud/dav/Film%20x");
    assert_eq!(State::parse(&state.write().unwrap()).unwrap(), state);
}

#[test]
fn encoded_slash_stays_different_from_a_slash() {
    let state = State::new("https://cloud/dav/a%2fb");

    assert_eq!(state.ziel(), "https://cloud/dav/a%2Fb");
    assert_ne!(state.ziel(), State::new("https://cloud/dav/a/b").ziel());
}

#[test]
fn parse_normalises_the_stored_ziel() {
    let state = State::parse("schema: 1\nziel: HTTPS://Cloud/dav/film/\nfiles: {}\n").unwrap();

    assert_eq!(state.ziel(), "https://cloud/dav/film");
}

#[test]
fn state_keeps_special_characters_in_one_form() {
    let state = State::new("https://cloud/dav/%c3%a4 b+c#d%zz");

    assert_eq!(state.ziel(), "https://cloud/dav/%C3%A4%20b%2Bc%23d%25zz");
}

#[test]
fn a_literal_and_an_escaped_character_are_one_address() {
    assert_eq!(
        State::new("https://cloud/dav/ä b").ziel(),
        State::new("https://cloud/dav/%C3%A4%20b").ziel()
    );
}
