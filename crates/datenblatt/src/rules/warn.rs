//! The warnings of a take or splat: the light warning of LF-32 and the doubled slate of
//! LF-16. Never block; the page shows the text for the key.

use klappe_unterwegs::Stamp;
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Settings, Sheet};
use crate::rules::{GapKind, Target};

const SECS_PER_HOUR: f64 = 3600.0;

/// Why the last splat may not match the take's light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightWarning {
    /// Splat and take are further apart than `Settings::scan_gap_h`.
    GapTooLarge,
    /// One is inside the daylight window, the other is not.
    DayNightChange,
}

impl LightWarning {
    pub const ALL: [LightWarning; 2] = [LightWarning::GapTooLarge, LightWarning::DayNightChange];

    pub fn key(&self) -> &'static str {
        match self {
            LightWarning::GapTooLarge => "vfx.warn.light_gap",
            LightWarning::DayNightChange => "vfx.warn.light_day_night",
        }
    }
}

impl Settings {
    /// Warnings for a splat at `splat` and a take at `take`; the local time of each
    /// stamp's own offset decides day or night.
    pub fn light(&self, splat: &Stamp, take: &Stamp) -> Vec<LightWarning> {
        let mut out = Vec::new();
        let gap_secs = take.secs_since(splat).abs() as f64;
        if gap_secs > self.scan_gap_h * SECS_PER_HOUR {
            out.push(LightWarning::GapTooLarge);
        }
        if self.is_day(splat) != self.is_day(take) {
            out.push(LightWarning::DayNightChange);
        }

        out
    }

    /// Inside `[day_start, day_end)`; a window that ends before it starts wraps midnight.
    fn is_day(&self, at: &Stamp) -> bool {
        let t = at.local().time();
        if self.day_start <= self.day_end {
            return t >= self.day_start && t < self.day_end;
        }

        t >= self.day_start || t < self.day_end
    }
}

impl Sheet {
    /// Warnings for a take against the last splat of its day that has a time at or before
    /// the take's; none without one.
    pub fn light_warnings(&self, take_id: Uuid) -> Result<Vec<LightWarning>, VfxError> {
        let take = self.take(take_id)?;
        let last = self
            .splats_of(take.day_id)
            .filter_map(|s| s.time.v)
            .filter(|t| *t <= take.time.v)
            .max();

        Ok(last.map_or_else(Vec::new, |at| self.settings.v.light(&at, &take.time.v)))
    }

    /// The keys of a take's or splat's warnings: the light warnings, then the doubled slate
    /// (a gap too, LF-50). A day has none.
    pub fn warnings(&self, target: Target) -> Result<Vec<&'static str>, VfxError> {
        let mut out: Vec<&'static str> = match target {
            Target::Take(id) => self.light_warnings(id)?.iter().map(|w| w.key()).collect(),
            Target::Splat(_) | Target::Day(_) => Vec::new(),
        };
        let gaps = self.gaps(target)?;
        if gaps.iter().any(|g| g.kind == GapKind::DuplicateSlate) {
            out.push(GapKind::DUPLICATE_SLATE);
        }

        Ok(out)
    }
}
