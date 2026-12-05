//! The box and the lasso: what a drag on empty ground shows and takes.

use super::q;
use super::qobject;
use super::view::plan_json;
use crate::plan::Sweep;
use crate::selection::{Pick, Reach};
use crate::tools::DragPhase;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use klappe_services::{Point, Session, Source};

/// What a box or lasso takes: when the element `handled` shows grips on points (a bend, a
/// point of a drawing) and the sweep takes any of them, those grips; else the elements.
/// Grips of another element are never taken, and a sweep that adds takes elements only.
fn swept(s: &Session, sweep: &Sweep, handled: Option<&Source>, how: Pick) -> Vec<Source> {
    let grips = handled
        .filter(|_| how == Pick::Replace)
        .map(|h| match sweep {
            Sweep::Box(a, b) => s.pick_grips_in(h, *a, *b),
            Sweep::Lasso(path) => s.pick_grips_lasso(h, path),
        });
    if let Some(grips) = grips.filter(|g| !g.is_empty()) {
        return grips;
    }

    match sweep {
        Sweep::Box(a, b) => s.pick_in(*a, *b),
        Sweep::Lasso(path) => s.pick_lasso(path),
    }
}

impl qobject::Controller {
    /// A drag on empty ground: the box or the lasso line on screen while the button is down,
    /// the elements it takes selected on release.
    pub(super) fn drag_box(
        mut self: Pin<&mut Self>,
        (from, to): (Point, Point),
        phase: DragPhase,
        how: Pick,
    ) -> bool {
        let reach = self.rust().reach();
        let sweep = match (reach, self.rust().tools.marquee.clone()) {
            (Reach::Box, _) => Sweep::Box(from, to),
            (Reach::Lasso, Some(Sweep::Lasso(mut path))) => {
                path.push(to);
                Sweep::Lasso(path)
            }
            (Reach::Lasso, _) => Sweep::Lasso(vec![from, to]),
        };

        if phase == DragPhase::Moving {
            self.show_sweep(&sweep);
            return false;
        }

        let found = {
            let this = self.as_ref();
            let handled = this.rust().selected.handled();

            this.rust()
                .session
                .as_ref()
                .map(|s| swept(s, &sweep, handled, how))
                .unwrap_or_default()
        };
        let any = !found.is_empty();
        let selected = self.rust().selected.clone().boxed(found, how);
        self.as_mut().rust_mut().get_mut().tools.marquee = None;
        self.as_mut().rust_mut().get_mut().selected = selected;
        self.refresh();
        any
    }

    /// Shows `sweep` over the plan while the drag goes on, without the work of a refresh.
    pub(super) fn show_sweep(mut self: Pin<&mut Self>, sweep: &Sweep) {
        self.as_mut().rust_mut().get_mut().tools.marquee = Some(sweep.clone());
        let json = {
            let this = self.as_ref();
            this.rust().session.as_ref().map(|s| {
                let selected = &this.rust().selected;
                let list = s.display_list_for(selected.handled());

                plan_json(
                    s,
                    &list,
                    selected,
                    this.rust().language,
                    (&this.rust().picked(), Some(sweep), None),
                )
            })
        };
        if let Some(json) = json {
            self.set_plan_json(q(&json));
        }
    }
}
