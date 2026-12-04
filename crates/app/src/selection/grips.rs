//! Grips on points picked together: a box over a selected way's or drawing's grips (LH-08).

use klappe_services::{track_of, Source, TrackKind};

use super::Selection;

/// The way, drawing or free form a grip on a point belongs to; `None` for anything else.
/// A bend of a way has no owner in the display, its track is the way's.
fn grip_way(source: &Source) -> Option<Source> {
    if !source.selected_itself() {
        return None;
    }

    source.owner().or_else(|| match track_of(source)? {
        (TrackKind::Figure, id) => Some(Source::Figure(id.to_owned())),
        (TrackKind::Camera, id) => Some(Source::Camera(id.to_owned())),
        (TrackKind::Cut | TrackKind::Object | TrackKind::Light, _) => None,
    })
}

impl Selection {
    /// The source whose grips show: the one element picked, or, for several grips of one way,
    /// drawing or free form picked together (a box over its grips), one of them.
    pub fn handled(&self) -> Option<&Source> {
        match self.0.as_slice() {
            [] => None,
            [only] => Some(only),
            [first, rest @ ..] => {
                let way = grip_way(first)?;

                rest.iter()
                    .all(|s| grip_way(s).as_ref() == Some(&way))
                    .then_some(first)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{group_drag_edit, Pick};
    use super::*;
    use klappe_services::{Bend, ObjectGrip, PlanEdit, Point};

    fn p(x_m: f64, y_m: f64) -> Point {
        Point::new(x_m, y_m)
    }

    fn bend(n: usize) -> Source {
        Source::FigureVia {
            character: "elisabeth".into(),
            index: 1,
            bend: Bend::At(n),
        }
    }

    /// Only the points of a way, a drawing or a free form belong to an element; elements and
    /// the other grips do not.
    #[test]
    fn a_point_belongs_to_its_element() {
        let object_grip = |grip| Source::ObjectGrip {
            object: "o".into(),
            grip,
        };
        let via = Source::CameraVia {
            camera: "a".into(),
            index: 1,
            bend: Bend::At(0),
        };

        assert_eq!(grip_way(&bend(0)), Some(Source::Figure("elisabeth".into())));
        assert_eq!(grip_way(&via), Some(Source::Camera("a".into())));
        assert_eq!(
            grip_way(&Source::DrawingPoint {
                drawing: "d".into(),
                index: 0
            }),
            Some(Source::Drawing("d".into()))
        );
        assert_eq!(
            grip_way(&object_grip(ObjectGrip::Point(1))),
            Some(Source::Object("o".into()))
        );
        assert_eq!(grip_way(&object_grip(ObjectGrip::Width)), None);
        assert_eq!(grip_way(&Source::Object("o".into())), None);
        assert_eq!(grip_way(&Source::Camera("a".into())), None);
        assert_eq!(grip_way(&Source::Wall(0)), None);
    }

    /// A box over the grips of the one way selected takes them together; their grips go on
    /// showing.
    #[test]
    fn grips_of_one_way_are_picked_together() {
        let way = Selection::of(Some(Source::Figure("elisabeth".into())));
        assert_eq!(way.handled(), Some(&Source::Figure("elisabeth".into())));

        let grips = way.boxed(vec![bend(0), bend(1)], Pick::Replace);

        assert_eq!(grips.len(), 2);
        assert_eq!(grips.handled(), Some(&bend(0)));

        // Another way's grip, or an element, makes it a selection of several.
        let other = Source::FigureVia {
            character: "burgvogt".into(),
            index: 1,
            bend: Bend::At(0),
        };
        let mixed = grips.clone().boxed(vec![other], Pick::Extend);
        assert_eq!(mixed.handled(), None);
        assert_eq!(mixed.sources(), []);
        let wall = grips.boxed(vec![Source::Wall(0)], Pick::Extend);
        assert_eq!(wall.sources(), [Source::Wall(0)]);
    }

    #[test]
    fn dragging_one_of_the_grips_moves_all() {
        let grips = Selection::default().boxed(vec![bend(0), bend(1)], Pick::Replace);

        let edit = group_drag_edit(&grips, &bend(1), p(0.0, 0.0), p(1.0, 0.0));

        assert_eq!(
            edit,
            Some(PlanEdit::ShiftGroup {
                sources: vec![bend(1), bend(0)],
                dx_m: 1.0,
                dy_m: 0.0
            })
        );
    }
}
