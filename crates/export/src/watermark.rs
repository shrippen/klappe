//! The recipient's name across a page (K-16), in light grey under the text. A PDF writer
//! places it with `across` and draws it with `ops` first on each page.
//!
//! ```text
//! ┌──────────┐
//! │        d │   rising along the diagonal, centred; as large as fits
//! │     ar   │   between the margins, at most `MAX_SIZE_PT`
//! │  Edg     │
//! └──────────┘
//! ```

use std::fmt::Write;

use crate::canvas::num;
use crate::palette::{palette, Theme};
use crate::pdf::pdf_string;
use crate::winansi::printed;

/// Free room to every edge.
const MARGIN_PT: f64 = 36.0;
/// A short name does not fill the page.
const MAX_SIZE_PT: f64 = 96.0;
/// Width of a Courier character in em.
const CHAR_EM: f64 = 0.6;
/// What stands above (capitals with accents) and below the baseline, in em.
const ASCENT_EM: f64 = 0.8;
const DESCENT_EM: f64 = 0.2;
/// Courier-Bold in the resources of the PDF's text pages.
const FONT: &str = "F2";

/// The name as it stands on a page: its baseline starts `x_pt` from the left edge and
/// `baseline_pt` below the top, and rises by `angle_deg`.
#[derive(Debug, Clone, PartialEq)]
pub struct Watermark {
    pub text: String,
    pub size_pt: f64,
    pub angle_deg: f64,
    pub x_pt: f64,
    pub baseline_pt: f64,
}

/// `text` with its words one space apart.
fn one_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Watermark {
    /// `name` across a page of this size; none for a blank name.
    pub(crate) fn across(name: &str, width_pt: f64, height_pt: f64) -> Option<Watermark> {
        // What is printed, so a surface shows the same; a line break or tab would print as `?`.
        let text = one_spaced(&printed(&one_spaced(name)));
        if text.is_empty() {
            return None;
        }

        // The turned box of the name fits between the margins, across and down.
        let angle = height_pt.atan2(width_pt);
        let (sin, cos) = angle.sin_cos();
        let long_em = text.chars().count() as f64 * CHAR_EM;
        let high_em = ASCENT_EM + DESCENT_EM;
        let across = (width_pt - 2.0 * MARGIN_PT) / (long_em * cos + high_em * sin);
        let down = (height_pt - 2.0 * MARGIN_PT) / (long_em * sin + high_em * cos);
        // Whole points where possible: the window's print view has no others.
        let fits = across.min(down).min(MAX_SIZE_PT);
        let size_pt = if fits >= 1.0 { fits.floor() } else { fits };

        // From the middle of the page back half the name, and down to its baseline.
        let back = long_em * size_pt / 2.0;
        let drop = (ASCENT_EM - DESCENT_EM) * size_pt / 2.0;
        let x_pt = width_pt / 2.0 - back * cos + drop * sin;
        let up_pt = height_pt / 2.0 - back * sin - drop * cos;

        Some(Watermark {
            text,
            size_pt,
            angle_deg: angle.to_degrees(),
            x_pt,
            baseline_pt: height_pt - up_pt,
        })
    }

    /// `q r g b rg BT /F2 size Tf a b c d x y Tm (name) Tj ET Q`; the colour ends with `Q`.
    pub(crate) fn ops(&self, height_pt: f64) -> String {
        // The palette is compiled in and parsed by every test of the export.
        let grey = palette(Theme::Light).map(|p| p.surface).unwrap_or_default();
        let [r, g, b] = grey.unit();
        let (sin, cos) = self.angle_deg.to_radians().sin_cos();
        let mut out = String::new();
        let _ = writeln!(
            out,
            "q {r:.3} {g:.3} {b:.3} rg BT /{FONT} {} Tf {cos:.4} {sin:.4} {:.4} {cos:.4} {} {} Tm ({}) Tj ET Q",
            num(self.size_pt),
            -sin,
            num(self.x_pt),
            num(height_pt - self.baseline_pt),
            pdf_string(&self.text)
        );

        out
    }
}
