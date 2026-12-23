//! The shooting schedule's sums (planung/drehplan/LASTENHEFT.md, DP-04 to DP-06), without files
//! and without a surface.
//!
//! ```text
//! Schedule + register ──► unscheduled   scenes on no day, in register order
//! ShootDay + facts    ──► day_totals    scenes, eighths, pre-stop, planned time
//! Schedule + facts    ──► day_out_of_days  per character: SW W H W WF over the days
//!                         (dood_of: per location or element too)
//! ```
//!
//! `SceneFacts` is what a schedule needs to know of a scene; the services fill it from the
//! book (length, speaking characters) and the scene sheet (pre-stop, planned time, silent
//! characters).

mod dood;
mod totals;

pub use dood::{day_out_of_days, dood_of, DayMark, Dood, DoodDay, DoodRow};
pub use totals::{day_totals, unscheduled, DayTotals};

/// What the schedule needs to know of one scene.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SceneFacts {
    /// The scene's id in the register.
    pub id: String,
    /// Its length in eighths of a page; 0 without a book.
    pub eighths: u32,
    pub prestop_s: Option<u32>,
    pub planned_min: Option<u32>,
    /// Character ids: the speaking ones and the silent ones, each once.
    pub characters: Vec<String>,
}
