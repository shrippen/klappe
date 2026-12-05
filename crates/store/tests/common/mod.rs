//! Gazes of the example project, written out for the tests that build it in code.

use klappe_model::{Gaze, GazeTarget, Point};

/// Gazes at points (time, x, y), turns, and `Way` gazes at the times `ways`.
fn looks(points: &[(f64, f64, f64)], ways: &[f64]) -> Vec<Gaze> {
    #[rustfmt::skip]
    let point = |(at_s, x, y): &(f64, f64, f64)| Gaze { turned: true, at_s: *at_s,
        target: GazeTarget::Point { at: Point::new(*x, *y) } };

    #[rustfmt::skip]
    let way = |at_s: &f64| Gaze { turned: false, at_s: *at_s, target: GazeTarget::Way };
    let mut gaze: Vec<Gaze> = points
        .iter()
        .map(point)
        .chain(ways.iter().map(way))
        .collect();
    gaze.sort_by(|a, b| a.at_s.total_cmp(&b.at_s));

    gaze
}

/// Elisabeth's gazes in the example: a turn at each mark, the `Way` between them.
pub fn elisabeth_gaze() -> Vec<Gaze> {
    looks(
        &[(0.0, 5.0, 6.5), (6.0, 12.0, 6.5), (14.0, 16.0, 1.0)],
        &[2.0, 10.0],
    )
}

/// Burgvogt's gazes in the example.
pub fn burgvogt_gaze() -> Vec<Gaze> {
    looks(&[(0.0, 15.0, 9.5), (9.0, 10.0, 6.5)], &[5.0])
}
