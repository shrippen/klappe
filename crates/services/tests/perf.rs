//! NF-05: a large plan (50 figures, 10 cameras, 300 set objects) stays fluid. Timings are
//! only meaningful in a release build: `make perf` runs these ignored tests with
//! `--release`, prints the numbers and fails above four times the budget.
#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::time::{Duration, Instant};

use klappe_model::{
    Arrival, Camera, CameraMark, Character, Dash, Departure, Drawing, DrawingShape, FigureColor,
    FigureTrack, Fill, FloorPlan, Light, LightKind, Location, Mark, Place, Pose, Project, Rig,
    Scene, Sensor, SetObject, SetPlan, Shot, ShotSize, Wall,
};
use klappe_services::{Angle, Looping, Movement, PlanEdit, PlanMode, Point, Session, Source};

const FIGURES: usize = 50;
const MARKS_PER_FIGURE: usize = 4;
const CAMERAS: usize = 10;
const OBJECTS: usize = 300;
const WALLS: usize = 12;
const DRAWINGS: usize = 8;
const LIGHTS: usize = 6;
const SHOTS: usize = 10;
const SET_M: f64 = 40.0;
const MARK_GAP_S: f64 = 5.0;

/// Frame time of a playback tick (25 fps).
const TICK_S: f64 = 0.04;
/// One tick and one edit together (NF-05).
const BUDGET: Duration = Duration::from_millis(16);
/// CI machines vary; only a real regression crosses this.
const LIMIT_FACTOR: u32 = 4;
/// The camera picture in the shot card: about 0.2 million pixels.
const SHOT_PICTURE_PX: usize = 600;
const SHOT_PICTURE_BUDGET: Duration = Duration::from_millis(5);
const FULL_HD_PX: usize = 1920;
/// A small camera picture in the plan, in pixels.
const THUMB_PX: usize = 96;
const RUNS: usize = 200;
/// Scenes of the screenplay beside the large plan: a feature film's worth.
const BOOK_SCENES: usize = 150;
/// An edit of the plan does not touch the register: it must not pay for aligning it with
/// the book (over 1 ms for `BOOK_SCENES`, against 0.05 ms for the edit itself).
const BOOK_EDIT_BUDGET: Duration = Duration::from_micros(100);
/// Scripted locations of that screenplay, three scenes each (DB-51).
const BOOK_PLACES: usize = 50;
/// The project lists are built on every playback tick (`projectJson`): a small part of it.
const OVERVIEW_BUDGET: Duration = Duration::from_millis(1);

/// A point on a fixed pseudo-random walk over the set, so runs repeat.
fn spot(n: usize) -> Point {
    let x = (n * 37 % 997) as f64 / 997.0 * (SET_M - 2.0) + 1.0;
    let y = (n * 91 % 991) as f64 / 991.0 * (SET_M - 2.0) + 1.0;
    Point::new(x, y)
}

fn mark(n: usize, at_s: f64, via: Option<Point>) -> Mark {
    Mark {
        at_s,
        at: spot(n),
        facing_deg: (n * 17 % 360) as f64,
        pose: Pose::Standing,
        hold_s: 1.0,
        via: via.into_iter().collect(),
        curve: Default::default(),
        arrival: Arrival::Walk,
        departure: Departure::Stay,
    }
}

fn character(i: usize) -> Character {
    Character {
        id: format!("c{i}"),
        name: format!("Figur {i}"),
        short: format!("F{i}"),
        color: FigureColor::ALL[i % FigureColor::ALL.len()],
        group: None,
        size_m: None,
        aliases: Vec::new(),
    }
}

fn figure(i: usize) -> FigureTrack {
    let marks = (0..MARKS_PER_FIGURE)
        .map(|k| {
            let via = (k % 2 == 1).then(|| spot(i * 31 + k + 500));
            mark(i * 7 + k, k as f64 * MARK_GAP_S, via)
        })
        .collect();

    FigureTrack {
        character: format!("c{i}"),
        marks,
    }
}

fn camera(i: usize) -> Camera {
    let marks = (0..3)
        .map(|k| CameraMark {
            at_s: k as f64 * MARK_GAP_S * 2.0,
            at: spot(i * 13 + k + 1000),
            facing_deg: (i * 36 + k * 20) as f64,
            height_m: 1.6,
            tilt_deg: 0.0,
            hold_s: 0.0,
            via: Vec::new(),
            curve: Default::default(),
            rig: Rig::default(),
            lens_mm: None,
        })
        .collect();

    Camera {
        id: format!("cam{i}"),
        label: format!("{}", (b'A' + i as u8) as char),
        sensor: Sensor::Super35,
        lens_mm: 35.0,
        aspect: 2.39,
        marks,
        follows: None,
        color: None,
    }
}

fn object(i: usize) -> SetObject {
    SetObject {
        id: format!("o{i}"),
        kind: "table".into(),
        label: String::new(),
        at: spot(i + 2000),
        width_m: 1.2,
        depth_m: 0.8,
        rotation_deg: (i * 11 % 360) as f64,
        shape: Default::default(),
        height_m: None,
        base_m: None,
        mirrored: false,
        element: None,
    }
}

fn wall(i: usize) -> Wall {
    Wall::new(spot(i + 3000), spot(i + 3100), 0.2)
}

fn drawing(i: usize) -> Drawing {
    Drawing {
        id: format!("d{i}"),
        shape: DrawingShape::Arrow {
            from: spot(i + 4000),
            to: spot(i + 4100),
        },
        color: FigureColor::Red,
        dash: Dash::Dashed,
        fill: Fill::Outline,
        rotation_deg: 0.0,
    }
}

fn light(i: usize) -> Light {
    Light {
        id: format!("l{i}"),
        label: format!("L{i}"),
        kind: LightKind::Fresnel,
        at: spot(i + 5000),
        facing_deg: 45.0,
        beam_deg: 30.0,
        color_temp_k: 5600.0,
        power_w: 650.0,
    }
}

fn shot(i: usize) -> Shot {
    Shot {
        id: format!("s{i}"),
        number: format!("1.{i}"),
        camera: format!("cam{i}"),
        size: ShotSize::Medium,
        angle: Angle::EyeLevel,
        movement: Movement::Static,
        lens_mm: None,
        from_s: 0.0,
        to_s: MARK_GAP_S * MARKS_PER_FIGURE as f64,
        description: String::new(),
        props: String::new(),
        gear: String::new(),
        crew: String::new(),
        note: String::new(),
        setup_of: None,
        short_name: String::new(),
        image: None,
        version_of: None,
        vfx: Default::default(),
    }
}

/// The NF-05 plan as a session on disk (`name` names the folder under the target's tmp).
fn big_session(name: &str) -> Session {
    open(name, big_project(), None)
}

/// The large plan in a project whose register holds `BOOK_SCENES` scenes of a screenplay.
fn big_session_with_book(name: &str) -> Session {
    let mut project = big_project();
    let mut book = String::new();

    for n in 1..=BOOK_SCENES {
        let heading = format!("INT. RAUM {n}");
        book += &format!(
            "{heading} #{n}#\n\nAnna geht durch Raum {n}.\n\nANNA\nHier ist Raum {n}.\n\n"
        );
        if n == 1 {
            project.scenes[0].heading = heading;
            continue;
        }
        project.scenes.push(Scene {
            id: format!("s{n}"),
            number: n.to_string(),
            heading,
            location: Some("l1".into()),
            ..Default::default()
        });
    }

    open(name, project, Some(&book))
}

/// A screenplay of `BOOK_SCENES` scenes at `BOOK_PLACES` scripted locations, each shot at the
/// hall, with `orte.toml`.
fn session_with_places(name: &str) -> Session {
    let mut project = big_project();
    let mut book = String::new();
    let mut places = Vec::new();

    for n in 1..=BOOK_SCENES {
        let place = format!("ORT {}", n % BOOK_PLACES);
        let heading = format!("INT. {place} – TAG");
        book += &format!("{heading} #{n}#\n\nAnna wartet.\n\n");
        if n <= BOOK_PLACES {
            places.push(Place {
                id: format!("o{n}"),
                name: place,
                variants: vec![format!("RAUM {n}")],
                location: Some("l1".into()),
            });
        }
        if n == 1 {
            project.scenes[0].heading = heading;
            project.scenes[0].location = None;
            continue;
        }
        project.scenes.push(Scene {
            id: format!("s{n}"),
            number: n.to_string(),
            heading,
            ..Default::default()
        });
    }

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    klappe_store::save(&dir, &project, Some(&book)).unwrap();
    klappe_store::save_places(&dir, &places).unwrap();

    Session::open(&dir).unwrap()
}

fn open(name: &str, project: Project, book: Option<&str>) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    klappe_store::save(&dir, &project, book).unwrap();

    Session::open(&dir).unwrap()
}

fn big_project() -> Project {
    let mut plan = FloorPlan::new("p1", "Plan A");
    plan.location = "l1".into();
    plan.figures = (0..FIGURES).map(figure).collect();
    plan.cameras = (0..CAMERAS).map(camera).collect();
    plan.lights = (0..LIGHTS).map(light).collect();
    plan.drawings = (0..DRAWINGS).map(drawing).collect();
    plan.shots = (0..SHOTS).map(shot).collect();

    let set = SetPlan {
        width_m: SET_M,
        depth_m: SET_M,
        walls: (0..WALLS).map(wall).collect(),
        objects: (0..OBJECTS).map(object).collect(),
        background: None,
        notes: Vec::new(),
        ..Default::default()
    };
    let mut project = Project::new("Perf");
    project.characters = (0..FIGURES).map(character).collect();
    project.locations = vec![Location {
        id: "l1".into(),
        name: "Halle".into(),
        set,
        site: None,
    }];
    project.scenes = vec![Scene {
        id: "s1".into(),
        number: "1".into(),
        heading: "INT. HALLE".into(),
        location: Some("l1".into()),
        plans: vec![plan],
        ..Default::default()
    }];

    project
}

/// Median of `RUNS` runs of `work`.
fn median(mut work: impl FnMut()) -> Duration {
    let mut times: Vec<Duration> = (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .collect();

    times.sort();
    times[RUNS / 2]
}

fn report(what: &str, took: Duration) {
    println!("perf {what}: {:.3} ms", took.as_secs_f64() * 1e3);
}

/// One edit and its undo, on an object in the middle of the plan.
fn edit_and_undo(s: &mut Session) {
    s.edit_plan(PlanEdit::Shift {
        source: Source::Object("o150".into()),
        dx_m: 0.5,
        dy_m: 0.0,
    })
    .unwrap();
    s.undo();
}

#[test]
#[ignore = "timing, run by `make perf` in release"]
fn a_large_plan_stays_fluid() {
    let mut s = big_session("perf-large");
    // The window's drawing: wall lengths, shot tags and camera marks too (D-48).
    s.set_mode(PlanMode::Build);
    s.set_time(7.0);
    let items = s.display_list().items.len();
    println!("perf plan: {items} display items");

    let render = median(|| {
        std::hint::black_box(s.display_list());
    });
    report("display list", render);

    let miss = Point::new(0.01, 0.01);
    let pick = median(|| {
        std::hint::black_box(s.pick(miss));
    });
    report("pick (miss, scans all)", pick);

    let tick = median(|| {
        s.advance(TICK_S, 1.0, Looping::Shot);
        std::hint::black_box(s.display_list());
    });
    report("playback tick + display list", tick);

    let edit = median(|| edit_and_undo(&mut s));
    report("edit + undo", edit);

    let both = median(|| {
        s.advance(TICK_S, 1.0, Looping::Shot);
        std::hint::black_box(s.display_list());
        edit_and_undo(&mut s);
    });
    report("tick + display list + edit + undo", both);

    assert!(
        both < BUDGET * LIMIT_FACTOR,
        "{both:?} over {LIMIT_FACTOR}x the {BUDGET:?} budget"
    );
}

#[test]
#[ignore = "timing, run by `make perf` in release"]
fn an_edit_beside_a_screenplay_stays_fluid() {
    let mut s = big_session_with_book("perf-book");
    assert!(s.pending_scenes().is_empty(), "every entry has its scene");

    let edit = median(|| edit_and_undo(&mut s));
    report("edit + undo beside a screenplay", edit);

    assert!(
        edit < BOOK_EDIT_BUDGET * LIMIT_FACTOR,
        "{edit:?} over {LIMIT_FACTOR}x the {BOOK_EDIT_BUDGET:?} budget"
    );
}

/// The project lists beside a screenplay of `BOOK_SCENES` scenes at `BOOK_PLACES` scripted
/// locations: built on every playback tick, they must not grow with places × scenes.
#[test]
#[ignore = "timing, run by `make perf` in release"]
fn the_project_lists_fit_a_tick_beside_many_places() {
    let s = session_with_places("perf-places");
    assert!(s.pending_places().is_empty(), "every heading has its place");
    assert_eq!(s.overview().scenes[1].location, "l1");

    let lists = median(|| {
        s.overview();
    });
    report("project lists beside scripted locations", lists);

    assert!(
        lists < OVERVIEW_BUDGET * LIMIT_FACTOR,
        "{lists:?} over {LIMIT_FACTOR}x the {OVERVIEW_BUDGET:?} budget"
    );
}

/// The window checks the folder on every activation (`Session::check` reads and encodes the
/// whole project tree): on the large plan and beside a screenplay of `BOOK_SCENES` scenes it
/// stays within one frame.
#[test]
#[ignore = "timing, run by `make perf` in release"]
fn a_check_of_the_folder_fits_a_frame() {
    let mut plan = big_session("perf-check");
    let plan_only = median(|| {
        std::hint::black_box(plan.check().unwrap());
    });
    report("check, large plan", plan_only);

    let mut book = big_session_with_book("perf-check-book");
    let with_book = median(|| {
        std::hint::black_box(book.check().unwrap());
    });
    report("check, large plan + screenplay", with_book);

    for took in [plan_only, with_book] {
        assert!(
            took < BUDGET * LIMIT_FACTOR,
            "{took:?} over {LIMIT_FACTOR}x the {BUDGET:?} budget"
        );
    }
}

/// The camera's picture as pixels (3D-KONZEPT.md, section 5.2): the shot card's size within
/// `SHOT_PICTURE_BUDGET`, a full HD 3D view within the 16 ms of a frame; like the rest of
/// `make perf`, it fails only above four times that.
#[test]
#[ignore = "timing, run by `make perf` in release"]
fn the_camera_picture_stays_fluid() {
    let mut s = big_session("perf-picture");
    s.set_time(7.0);
    let camera = s
        .plan()
        .and_then(|p| p.cameras.first())
        .map(|c| c.id.clone());
    let camera = camera.as_deref();

    for (width_px, budget) in [(SHOT_PICTURE_PX, SHOT_PICTURE_BUDGET), (FULL_HD_PX, BUDGET)] {
        let took = median(|| {
            std::hint::black_box(s.camera_picture(camera, width_px));
        });
        report(&format!("camera picture {width_px} px wide"), took);

        assert!(
            took < budget * LIMIT_FACTOR,
            "{took:?} over {LIMIT_FACTOR}x the {budget:?} budget"
        );
    }
}

/// The small camera pictures beside the bodies (LH-113): the plan makes one per timer tick, so
/// one must fit a frame, at 96 units and at twice that for a high-density screen.
#[test]
#[ignore = "timing, run by `make perf` in release"]
fn a_camera_thumbnail_fits_a_frame() {
    let mut s = big_session("perf-thumb");
    s.set_time(7.0);
    let cameras: Vec<String> = s
        .plan()
        .map(|p| p.cameras.iter().map(|c| c.id.clone()).collect())
        .unwrap_or_default();

    for width_px in [THUMB_PX, THUMB_PX * 2] {
        let took = median(|| {
            for id in &cameras {
                std::hint::black_box(s.camera_picture_of(id, width_px));
            }
        }) / cameras.len().max(1) as u32;
        report(&format!("camera thumbnail {width_px} px wide"), took);

        assert!(
            took < BUDGET * LIMIT_FACTOR,
            "{took:?} over {LIMIT_FACTOR}x the {BUDGET:?} budget"
        );
    }
}
