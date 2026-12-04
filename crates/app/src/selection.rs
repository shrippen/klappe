//! What the select tool has picked and what the keys and a group drag do to it. Like the
//! tools (`tools.rs`), no geometry here.

use klappe_services::{Bend, PlanEdit, Point, Source};

mod copies;
mod grips;

pub use copies::copied;

/// What the keys do to the selection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    Remove,
    /// Takes the bend out of the selected way (LH-21).
    Straighten,
    /// Clockwise for a positive angle.
    Turn {
        by_deg: f64,
    },
    /// Sets a copy of the selection apart from it (LH-08).
    Duplicate,
}

/// How far a copy sits from what it copies, in metres, to both sides: two grid cells, so it
/// is seen and still on the grid.
const COPY_OFFSET_M: f64 = 0.5;

/// What the select tool has picked, in the order it was picked: the canvas frames each.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Selection(Vec<Source>);

/// What a pick does to the selection: replaces it, or (Shift held) adds to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Replace,
    Extend,
}

/// What a drag on empty ground pulls up: a box, or (Ctrl held) a freehand lasso (LH-08).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Box,
    Lasso,
}

/// The camera `selected` is, as a whole: not one of its way's grips; `None` for any other
/// element.
pub fn camera_of(selected: Option<&Source>) -> Option<&str> {
    match selected? {
        Source::Camera(id) => Some(id),
        _ => None,
    }
}

/// What a pick selects: a grip on a drawing's point or edge stands for the drawing, which
/// keeps its grips, its card and its keys; the width grip of a note or of an opening stands
/// for the note or opening, a grip on a lamp's beam for the lamp; a grip on a way is selected
/// itself (it is the bend to straighten). A click on a point is the exception, see `click`.
/// A free form's point stands for the form.
fn whole(source: Source) -> Source {
    source.owner().unwrap_or(source)
}

impl Selection {
    pub fn of(source: Option<Source>) -> Selection {
        Selection(source.map(whole).into_iter().collect())
    }

    pub fn contains(&self, source: &Source) -> bool {
        self.0.contains(source)
    }

    pub fn sources(&self) -> &[Source] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The camera picked, when it is the one element; `None` for anything else.
    pub fn camera(&self) -> Option<&str> {
        camera_of(self.only())
    }

    /// The one element picked; `None` for none or for several.
    pub fn only(&self) -> Option<&Source> {
        match self.0.as_slice() {
            [source] => Some(source),
            _ => None,
        }
    }

    /// A click on `picked` (`None`: empty ground). A plain click takes just that, a click on a
    /// drawing's point or a free form's point that point, so Delete takes it out; with `Extend` it takes the element
    /// in, or out when it is in already, and a click on empty ground changes nothing.
    pub fn click(mut self, picked: Option<Source>, how: Pick) -> Selection {
        match (how, picked) {
            (Pick::Replace, Some(point)) if point.selected_itself() => Selection(vec![point]),
            (Pick::Replace, picked) => Selection::of(picked),
            (Pick::Extend, None) => self,
            (Pick::Extend, Some(source)) => {
                let source = whole(source);
                match self.0.iter().position(|s| *s == source) {
                    Some(index) => {
                        self.0.remove(index);
                    }
                    None => self.0.push(source),
                }

                self.no_grips()
            }
        }
    }

    /// A right click on `picked` (`None`: empty ground): a member keeps the selection, else
    /// the pick is made as a click makes it; empty ground clears it.
    pub fn context(self, picked: Option<Source>) -> Selection {
        match picked {
            Some(source) if self.contains(&source) => self,
            picked => self.click(picked, Pick::Replace),
        }
    }

    /// A box that took `found`: replaces the selection, or with `Extend` adds to it.
    pub fn boxed(mut self, found: Vec<Source>, how: Pick) -> Selection {
        if how == Pick::Replace {
            return Selection(found);
        }

        for source in found {
            if !self.contains(&source) {
                self.0.push(source);
            }
        }

        self.no_grips()
    }

    /// A grip shows only while its way alone is selected, so several hold none: it would be
    /// picked unseen and bend or straighten its way with the rest. Grips of one way, picked
    /// together by a box, are the exception: they are what shows.
    fn no_grips(mut self) -> Selection {
        if self.0.len() > 1 && self.handled().is_none() {
            self.0.retain(|s| !s.selected_itself());
        }

        self
    }

    /// After a drag that grabbed `grabbed`: a member drags the whole selection along, else
    /// the grabbed element is all that is selected.
    pub fn grab(self, grabbed: Option<Source>) -> Selection {
        match grabbed {
            Some(source) if self.contains(&source) => self,
            grabbed => Selection::of(grabbed),
        }
    }

    /// After `edit` was applied: a grip for a new bend that was pulled out made the bend, so
    /// the bend is selected, not the grip, which now sits elsewhere (LH-21). `bends` counts the
    /// bends of its way before and after: a pull that snapped back onto the grip made none.
    pub fn pulled(self, edit: &PlanEdit, bends: (usize, usize)) -> Selection {
        let PlanEdit::Shift {
            source, dx_m, dy_m, ..
        } = edit
        else {
            return self;
        };
        let (before, after) = bends;
        if (*dx_m, *dy_m) == (0.0, 0.0)
            || after <= before
            || !self.contains(source)
            || self.len() > 1
        {
            return self;
        }

        match source {
            Source::FigureVia {
                character,
                index,
                bend: Bend::New(n),
            } => Selection::of(Some(Source::FigureVia {
                character: character.clone(),
                index: *index,
                bend: Bend::At(*n),
            })),
            Source::CameraVia {
                camera,
                index,
                bend: Bend::New(n),
            } => Selection::of(Some(Source::CameraVia {
                camera: camera.clone(),
                index: *index,
                bend: Bend::At(*n),
            })),
            _ => self,
        }
    }

    /// After a drag of a grip ended: a point a click took (a free form's, an area's) was taken
    /// to be deleted, not dragged, so the element is selected again and its card shows the
    /// new values. A way's bend stays: it is the bend to straighten.
    pub fn released(self) -> Selection {
        match self.only() {
            Some(point @ (Source::DrawingPoint { .. } | Source::ObjectGrip { .. })) => {
                Selection::of(Some(point.clone()))
            }
            _ => self,
        }
    }

    /// The elements, `first` in front: the one the pointer holds snaps to the grid.
    fn leading(&self, first: &Source) -> Vec<Source> {
        let mut sources = vec![first.clone()];
        sources.extend(self.0.iter().filter(|s| *s != first).cloned());

        sources
    }

    /// Only the elements `shown` approves.
    pub fn keep(mut self, shown: impl Fn(&Source) -> bool) -> Selection {
        self.0.retain(shown);

        self
    }
}

/// What a drag that grabbed `grabbed` does when it holds a member of a selection of several:
/// the whole selection moves by the distance. `None` for a lone element, which `drag_edit`
/// handles, or for an element outside the selection.
pub fn group_drag_edit(
    selection: &Selection,
    grabbed: &Source,
    from: Point,
    to: Point,
) -> Option<PlanEdit> {
    if selection.len() < 2 || !selection.contains(grabbed) {
        return None;
    }

    Some(PlanEdit::ShiftGroup {
        sources: selection.leading(grabbed),
        dx_m: to.x_m - from.x_m,
        dy_m: to.y_m - from.y_m,
    })
}

/// The elements `after` shows that `before` did not: what a copy added. An element drawn from
/// several items (a figure and its facing wedge) counts once.
pub fn added(before: &[Source], after: &[Source]) -> Selection {
    let mut new: Vec<Source> = Vec::new();

    for source in after.iter().filter(|s| !before.contains(s)) {
        if !new.contains(source) {
            new.push(source.clone());
        }
    }

    Selection(new)
}

/// A key on the selection; `None` when nothing is selected. Several elements take one group
/// edit; a way is made straight for one element only.
pub fn key_edit(key: Key, selected: &Selection) -> Option<PlanEdit> {
    let sources = selected.sources().to_vec();
    if key == Key::Duplicate && !selected.is_empty() {
        return Some(PlanEdit::Duplicate {
            sources,
            dx_m: COPY_OFFSET_M,
            dy_m: COPY_OFFSET_M,
        });
    }

    let [source] = sources.as_slice() else {
        return group_key_edit(key, sources);
    };
    let source = source.clone();

    match key {
        Key::Remove => Some(PlanEdit::Remove { source }),
        Key::Straighten => Some(PlanEdit::Straighten { source }),
        Key::Turn { by_deg } => Some(PlanEdit::Spin { source, by_deg }),
        Key::Duplicate => None,
    }
}

/// `key_edit` for no element or several.
fn group_key_edit(key: Key, sources: Vec<Source>) -> Option<PlanEdit> {
    if sources.is_empty() {
        return None;
    }

    match key {
        Key::Remove => Some(PlanEdit::RemoveGroup { sources }),
        Key::Turn { by_deg } => Some(PlanEdit::SpinGroup { sources, by_deg }),
        Key::Straighten | Key::Duplicate => None,
    }
}

#[cfg(test)]
mod tests;
