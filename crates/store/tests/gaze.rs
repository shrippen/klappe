//! A figure's gaze (D-64) is checked on loading: its times are finite and in order, and its
//! point is within the bounds of the plan. Files are written by hand here.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{Gaze, GazeTarget, Point};
use klappe_store::{load, save};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/beispiel.klappe"
);

fn point(at_s: f64, x_m: f64) -> Gaze {
    Gaze {
        turned: false,
        at_s,
        target: GazeTarget::Point {
            at: Point::new(x_m, 0.0),
        },
    }
}

/// The example saved with the gaze of its first figure replaced by `gaze`.
fn with_gaze(name: &str, gaze: Vec<Gaze>) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = load(Path::new(EXAMPLE)).unwrap().project;
    project.scenes[0].plans[0].figures[0].gaze = gaze;
    save(&dir, &project, None).unwrap();

    dir
}

#[test]
fn gazes_in_order_load() {
    let dir = with_gaze("gaze-ok", vec![point(0.0, 1.0), point(2.0, 3.0)]);

    assert!(load(&dir).is_ok());
}

#[test]
fn gazes_out_of_order_do_not_load() {
    let dir = with_gaze("gaze-order", vec![point(2.0, 1.0), point(0.0, 3.0)]);

    let err = load(&dir).expect_err("refused");

    assert!(err.to_string().contains("gaze"), "{err}");
}

#[test]
fn a_gaze_beyond_the_bounds_does_not_load() {
    let dir = with_gaze("gaze-far", vec![point(0.0, 1e307)]);

    let err = load(&dir).expect_err("refused");

    assert!(err.to_string().contains("gaze"), "{err}");
}
