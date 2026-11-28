//! D-48: the working mode decides how the window draws the plan; exports draw all of it.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{Language, Lengths, PaperSetup, PlanMode, Role, Session, Shape};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/beispiel.klappe"
);

fn example() -> Session {
    Session::open(Path::new(EXAMPLE)).unwrap()
}

/// Whether every cone of `role` on the window's plan is filled (a polygon).
fn filled(s: &Session, role: Role) -> Vec<bool> {
    s.display_list()
        .items
        .iter()
        .filter(|i| i.role == role)
        .map(|i| matches!(i.shape, Shape::Polygon { .. }))
        .collect()
}

#[test]
fn only_resolving_fills_the_cones() {
    let mut s = example();

    for (mode, full) in [
        (PlanMode::Resolve, true),
        (PlanMode::Build, false),
        (PlanMode::Stage, false),
        (PlanMode::Draw, false),
    ] {
        s.set_mode(mode);

        for role in [Role::Frustum, Role::LightBeam] {
            let cones = filled(&s, role);

            assert!(!cones.is_empty(), "{mode:?} has no {role:?}");
            assert!(cones.iter().all(|c| *c == full), "{mode:?} {role:?}");
        }
    }
}

/// The wall lengths are for building the room: the other modes show none.
#[test]
fn only_building_shows_the_wall_lengths() {
    let mut s = example();
    let shown = |s: &Session| {
        s.display_list()
            .items
            .iter()
            .filter(|i| matches!(i.role, Role::WallLength { .. }))
            .count()
    };

    s.set_mode(PlanMode::Build);
    let walls = shown(&s);
    assert!(walls > 0);

    for mode in [PlanMode::Stage, PlanMode::Resolve, PlanMode::Draw] {
        s.set_mode(mode);
        assert_eq!(shown(&s), 0, "{mode:?}");
    }
}

/// D-48: outside the build mode the lengths can be switched on; building always shows them.
#[test]
fn the_wall_lengths_can_be_asked_for_outside_building() {
    let mut s = example();
    let shown = |s: &Session| {
        s.display_list()
            .items
            .iter()
            .filter(|i| matches!(i.role, Role::WallLength { .. }))
            .count()
    };

    s.set_mode(PlanMode::Stage);
    s.set_lengths(Lengths::Shown);
    let asked = shown(&s);
    assert!(asked > 0);

    for mode in [PlanMode::Resolve, PlanMode::Draw] {
        s.set_mode(mode);
        assert_eq!(shown(&s), asked, "{mode:?}");
    }

    s.set_lengths(Lengths::Hidden);
    assert_eq!(shown(&s), 0);

    // Building shows them whatever was asked.
    s.set_mode(PlanMode::Build);
    assert_eq!(shown(&s), asked);
    s.set_lengths(Lengths::Shown);
    assert_eq!(shown(&s), asked);
}

#[test]
fn a_mode_is_known_by_its_name() {
    assert_eq!(PlanMode::from_name("build"), Some(PlanMode::Build));
    assert_eq!(PlanMode::from_name("stage"), Some(PlanMode::Stage));
    assert_eq!(PlanMode::from_name("resolve"), Some(PlanMode::Resolve));
    assert_eq!(PlanMode::from_name("draw"), Some(PlanMode::Draw));
    assert_eq!(PlanMode::from_name("play"), None);
}

#[test]
fn the_exports_draw_the_same_in_every_mode() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("mode-exports");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let texts = Language::English.print_texts();
    let mut s = example();
    let mut write = |mode: PlanMode, lengths: Lengths, name: &str| {
        s.set_mode(mode);
        s.set_lengths(lengths);
        let path = dir.join(format!("{name}.svg"));
        s.export_svg(&path, PaperSetup::default(), texts.clone())
            .unwrap();

        std::fs::read(path).unwrap()
    };

    let resolving = write(PlanMode::Resolve, Lengths::Hidden, "resolve");
    let building = write(PlanMode::Build, Lengths::Hidden, "build");
    // Asking for the lengths changes the window, not the printout.
    let asked = write(PlanMode::Stage, Lengths::Shown, "stage-lengths");

    assert_eq!(resolving, building);
    assert_eq!(resolving, asked);
}
