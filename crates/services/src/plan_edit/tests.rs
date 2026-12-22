use super::*;
use klappe_model::{Location, Point};

/// One scene with an empty plan and no cameras, on an empty set.
pub(super) fn empty() -> Project {
    let mut project = Project::new("Test");
    project.locations = vec![Location {
        id: "l".into(),
        name: "L".into(),
        profile: Default::default(),
        photos: Vec::new(),
        blocked: Vec::new(),
        set: SetPlan::default(),
        site: None,
    }];
    project.scenes = vec![Scene {
        id: "s".into(),
        number: "1".into(),
        heading: String::new(),
        location: Some("l".into()),
        plans: vec![FloorPlan {
            location: "l".into(),
            ..FloorPlan::new("p", "Plan A")
        }],
        ..Default::default()
    }];
    project
}

#[test]
fn a_missing_location_refuses_set_edits() {
    let mut project = empty();
    project.locations.clear();
    let edit = PlanEdit::AddWall {
        from: Point::new(0.0, 0.0),
        to: Point::new(1.0, 0.0),
    };

    assert!(matches!(
        apply(Path::new("."), &mut project, 0, 0, 0.0, (Snapping::On, Grid::default()), &edit),
        Err(ServiceError::NoLocation(ref id)) if id == "l"
    ));
}

/// The area a variant is routed to applies it: the edit takes effect, it is not dropped.
#[test]
fn each_area_applies_its_edits() {
    let mut project = empty();
    let run = |project: &mut Project, edit: &PlanEdit| {
        apply(
            Path::new("."),
            project,
            0,
            0,
            0.0,
            (Snapping::On, Grid::default()),
            edit,
        )
    };
    let add = PlanEdit::AddNote {
        at: Point::new(0.0, 0.0),
        text: "a".into(),
    };
    let edit = PlanEdit::EditNote {
        id: "n1".into(),
        text: "b".into(),
    };
    let remove = PlanEdit::Remove {
        source: Source::Note("n1".into()),
    };

    assert_eq!(add.area(), Area::Create);
    run(&mut project, &add).unwrap();
    assert_eq!(project.locations[0].set.notes.len(), 1);

    assert_eq!(edit.area(), Area::Change);
    run(&mut project, &edit).unwrap();
    assert_eq!(project.locations[0].set.notes[0].text, "b");

    assert_eq!(remove.area(), Area::Arrange);
    run(&mut project, &remove).unwrap();
    assert!(project.locations[0].set.notes.is_empty());
}
