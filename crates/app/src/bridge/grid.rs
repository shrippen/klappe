//! The snapping switch and the grid of the plan.

use super::q;
use super::qobject;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::{Grid, Snapping};

impl qobject::Controller {
    pub(super) fn set_snapping(mut self: Pin<&mut Self>, on: bool) {
        let snapping = if on { Snapping::On } else { Snapping::Off };
        if let Some(s) = self.as_mut().session() {
            s.set_snapping(snapping);
        }
        self.set_snapping_on(on);
    }

    pub(super) fn set_grid(mut self: Pin<&mut Self>, name: &QString) {
        let Some(grid) = Grid::from_name(&name.to_string()) else {
            return;
        };
        if let Some(s) = self.as_mut().session() {
            s.set_grid(grid);
        }
        self.set_grid_name(q(grid.name()));
    }
}
