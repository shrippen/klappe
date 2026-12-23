//! The shooting schedule's sums (planung/drehplan/LASTENHEFT.md, DP-04 to DP-06), without files
//! and without a surface.
//!
//! ```text
//! Schedule + register ──► unscheduled   scenes on no day, in register order
//! ShootDay + facts    ──► day_totals    scenes, eighths, pre-stop, planned and free time
//! Schedule            ──► shoot_numbers the number of each shooting day
//! Schedule + facts    ──► dood_of          per character, location or element: SW W H W WF
//!                                         over the days
//! SortFacts + keys    ──► sorted        scene ids by several keys
//! strips + limit      ──► split         strips on days; `relay` does it to a version's days
//! ```
//!
//! `SceneFacts` is what a schedule needs to know of a scene; the services fill it from the
//! book (length, speaking characters) and the scene sheet (pre-stop, planned time, silent
//! characters).

use klappe_model::BookState;

mod date;
mod dood;
mod relay;
mod sort;
mod split;
mod totals;

pub use dood::{dood_of, DayMark, Dood, DoodDay, DoodRow};
pub use relay::{relay, Relaid, Weekends};
pub use sort::{sorted, Light, Side, SortFacts};
pub use split::{fallback, split, Limit, Split};
pub use totals::{day_totals, shoot_numbers, unscheduled, DayTotals};

/// What the schedule needs to know of one scene.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SceneFacts {
    /// The scene's id in the register.
    pub id: String,
    /// A scene struck from the book stays on its strip and takes nothing of a day.
    pub book: BookState,
    /// Its length in eighths of a page; 0 without a book.
    pub eighths: u32,
    pub prestop_s: Option<u32>,
    pub planned_min: Option<u32>,
    /// Character ids: the speaking ones and the silent ones, each once.
    pub characters: Vec<String>,
}
