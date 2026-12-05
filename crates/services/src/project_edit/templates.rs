//! Placing a template on the plan, filing a plan as a template, and making the character a
//! placeholder stands for (LH-07).

use klappe_model::{
    camera_mark_fault, figure_mark_fault, gaze_fault, object_mark_fault, Camera, FigureColor,
    FigureTrack, FloorPlan, Gaze, GazeTarget, ObjectMark, ObjectTrack, Point, Project, SetPlan,
    Template, TemplateFigure,
};
use klappe_stellprobe::gaze_target_at;
use klappe_store::{builtin_templates, check_template};

use super::{add_character, free_character_name, name_of, slug, unique_id, Numbered};
use crate::error::ServiceError;
use crate::field::Field;
use crate::plan_edit::{free_letter, refused};
use crate::templates;

const TEMPLATE_ID_FALLBACK: &str = "vorlage";

/// Places are filed to the centimetre; more would only make the file noisy.
const FILED_STEP_M: f64 = 0.01;

/// Adds a character named `name`, in a colour no character has yet if there is one; returns
/// its id.
fn new_character(project: &mut Project, name: &str) -> Result<String, ServiceError> {
    let initial: String = name
        .trim()
        .chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .collect();
    let color = FigureColor::ALL
        .into_iter()
        .find(|c| !project.characters.iter().any(|o| o.color == *c))
        .unwrap_or(FigureColor::ALL[0]);

    add_character(project, name, &initial, color, (None, None))?;

    project
        .characters
        .last()
        .map(|c| c.id.clone())
        .ok_or(ServiceError::Gone)
}

/// Puts the figures and cameras of the template `id` on the plan `plan` of the scene `scene`,
/// `at` being the template's insertion point. A placeholder takes the first character the
/// plan has no figure of yet; when none is left, a character of the placeholder's name is
/// made (`A`, or `A 2` when a character has that name). Cameras get free letters and follow
/// the figure of their placeholder. A way of an object comes along as `ways_taken` says, carried by the figure of its
/// placeholder (owner, 03.12.2026).
pub(crate) fn place(
    project: &mut Project,
    (scene, plan): (&str, &str),
    id: &str,
    at: Point,
) -> Result<(), ServiceError> {
    if !at.x_m.is_finite() || !at.y_m.is_finite() {
        return Err(ServiceError::BadValue {
            field: Field::Point,
            value: format!("{} {}", at.x_m, at.y_m),
        });
    }

    let template = templates::find(&project.templates, id)
        .cloned()
        .ok_or_else(|| ServiceError::BadValue {
            field: Field::Kind,
            value: id.to_owned(),
        })?;
    check_inserted(&template, at)?;
    let by_m = (at.x_m, at.y_m);

    let (scene, plan) = indices(project, scene, plan)?;
    let bound = bind(project, (scene, plan), &template)?;
    let ways = placed_ways(
        project,
        on_plan(project, scene, plan)?,
        &template,
        &bound,
        at,
    );

    let target = project
        .scenes
        .get_mut(scene)
        .and_then(|s| s.plans.get_mut(plan))
        .ok_or(ServiceError::Gone)?;

    // Cameras first: a gaze at one needs the id it got on this plan.
    let mut cameras: Vec<(&str, String)> = Vec::new();
    for camera in &template.cameras {
        let letter = free_letter(&target.cameras)?;
        let follows = camera
            .follows
            .as_ref()
            .and_then(|slot| bound_to(&bound, slot));
        let id = letter.to_ascii_lowercase().to_string();

        cameras.push((camera.id.as_str(), id.clone()));
        target.cameras.push(Camera {
            id,
            label: letter.to_string(),
            marks: camera.marks.iter().map(|m| m.shifted(by_m)).collect(),
            follows,
            ..camera.clone()
        });
    }

    let placed = |t: &GazeTarget| placed_target(t, by_m, &bound, &cameras);
    let figures: Vec<_> = template
        .figures
        .iter()
        .zip(&bound)
        .map(|(figure, (_, character))| FigureTrack {
            character: character.clone(),
            gaze: retarget(&figure.gaze, &placed),
            marks: figure.marks.iter().map(|m| m.shifted(by_m)).collect(),
        })
        .collect();
    target.figures.extend(figures);
    target.object_tracks.extend(ways);

    Ok(())
}

/// A gaze target of a template put on a plan: a point shifted by `by_m`, a figure or a camera of
/// the template at the one made for it (`bound`, `cameras`: old id and new id); `None` for one
/// that has none and for an object.
fn placed_target(
    target: &GazeTarget,
    by_m: (f64, f64),
    bound: &[(&str, String)],
    cameras: &[(&str, String)],
) -> Option<GazeTarget> {
    match target {
        GazeTarget::Point { at } => Some(GazeTarget::Point {
            at: at.shifted(by_m),
        }),
        GazeTarget::Figure { id } => bound_to(bound, id).map(|id| GazeTarget::Figure { id }),
        GazeTarget::Camera { id } => cameras
            .iter()
            .find(|(old, _)| old == id)
            .map(|(_, id)| GazeTarget::Camera { id: id.clone() }),
        GazeTarget::Way => Some(GazeTarget::Way),
        // An object id of another set means nothing here; templates file them as points.
        GazeTarget::Object { .. } => None,
    }
}

/// A gaze target of a plan filed in a template: a point relative to `back`, a figure as its
/// placeholder (`slots`: character and slot), a camera as it is when the plan has it; `None`
/// for one the template cannot hold (an object: `file_gaze` makes it a point first).
fn filed_target(
    target: &GazeTarget,
    back: Point,
    slots: &[(String, String)],
    plan: &FloorPlan,
) -> Option<GazeTarget> {
    match target {
        GazeTarget::Point { at } => Some(GazeTarget::Point {
            at: filed(*at, back),
        }),
        GazeTarget::Figure { id } => {
            let found = slots.iter().find(|(character, _)| character == id);
            found.map(|(_, slot)| GazeTarget::Figure { id: slot.clone() })
        }
        GazeTarget::Camera { id } => plan.camera(id).map(|_| target.clone()),
        GazeTarget::Way => Some(target.clone()),
        // `file_gaze` made it a point before.
        GazeTarget::Object { .. } => None,
    }
}

/// Gives each of `figures` the gaze of the figure of `plan` it was made from, filed as
/// `filed_target` says; a gaze whose target the template cannot hold is dropped. A gaze at an
/// object of the plan's set is filed as a free point where the object is at the gaze's time (an id
/// means nothing in another set); with no such place it is dropped.
fn file_gaze(
    figures: &mut [TemplateFigure],
    (project, plan): (&Project, &FloorPlan),
    back: Point,
    slots: &[(String, String)],
) {
    let none = SetPlan::default();
    let set = project
        .locations
        .iter()
        .find(|l| l.id == plan.location)
        .map_or(&none, |l| &l.set);
    let filed_gaze = |t: &GazeTarget| filed_target(t, back, slots, plan);
    let at_place = |g: &Gaze| match g.target {
        GazeTarget::Object { .. } => gaze_target_at(set, plan, &g.target, g.at_s).map(|at| Gaze {
            turned: false,
            at_s: g.at_s,
            target: GazeTarget::Point { at },
        }),
        _ => Some(g.clone()),
    };

    for (figure, track) in figures.iter_mut().zip(&plan.figures) {
        let gaze: Vec<Gaze> = track.gaze.iter().filter_map(at_place).collect();

        figure.gaze = retarget(&gaze, &filed_gaze);
    }
}

/// `gaze` with each target put through `f`; a gaze whose target `f` has no answer for is dropped.
fn retarget(gaze: &[Gaze], f: &dyn Fn(&GazeTarget) -> Option<GazeTarget>) -> Vec<Gaze> {
    gaze.iter()
        .filter_map(|g| {
            Some(Gaze {
                turned: g.turned,
                at_s: g.at_s,
                target: f(&g.target)?,
            })
        })
        .collect()
}

/// Binds each placeholder of `template` to a character for the plan at `scene`, `plan`, in
/// the order of the template, as `place` says; makes the characters that are missing.
fn bind<'t>(
    project: &mut Project,
    (scene, plan): (usize, usize),
    template: &'t Template,
) -> Result<Vec<(&'t str, String)>, ServiceError> {
    let mut taken = on_plan(project, scene, plan)?
        .figures
        .iter()
        .map(|f| f.character.clone())
        .collect::<Vec<_>>();
    let mut bound: Vec<(&str, String)> = Vec::new();

    for figure in &template.figures {
        let free = project.characters.iter().find(|c| !taken.contains(&c.id));
        let character = match free {
            Some(character) => character.id.clone(),
            None => {
                let name = free_character_name(
                    &project.characters,
                    &project.not_figures,
                    &figure.slot,
                    Numbered::WhenTaken,
                );
                new_character(project, &name)?
            }
        };

        taken.push(character.clone());
        bound.push((figure.slot.as_str(), character));
    }

    Ok(bound)
}

/// The ways of `template` the plan `target` takes (`ways_taken`), moved to `at` and carried
/// by the characters their placeholders are `bound` to.
fn placed_ways(
    project: &Project,
    target: &FloorPlan,
    template: &Template,
    bound: &[(&str, String)],
    at: Point,
) -> Vec<ObjectTrack> {
    let by_m = (at.x_m, at.y_m);

    ways_taken(project, target, template)
        .map(|way| ObjectTrack {
            object: way.object.clone(),
            marks: way
                .marks
                .iter()
                .map(|m| ObjectMark {
                    carried_by: m.carried_by.as_ref().and_then(|slot| bound_to(bound, slot)),
                    ..m.shifted(by_m)
                })
                .collect(),
        })
        .collect()
}

/// The character the placeholder `slot` was bound to.
fn bound_to(bound: &[(&str, String)], slot: &str) -> Option<String> {
    let found = bound.iter().find(|(name, _)| *name == slot);
    found.map(|(_, character)| character.clone())
}

/// The ways of `template` the plan `target` takes: those of an object its set has and it has
/// no way of yet. A template holds no objects, and placing never changes a way that is there.
fn ways_taken<'a>(
    project: &Project,
    target: &FloorPlan,
    template: &'a Template,
) -> impl Iterator<Item = &'a ObjectTrack> {
    let objects: Vec<String> = project
        .location(&target.location)
        .map(|location| location.set.objects.iter().map(|o| o.id.clone()).collect())
        .unwrap_or_default();
    let tracked: Vec<String> = target
        .object_tracks
        .iter()
        .map(|t| t.object.clone())
        .collect();

    template
        .object_tracks
        .iter()
        .filter(move |way| objects.contains(&way.object) && !tracked.contains(&way.object))
}

/// Whether placing the template `id` on the plan `plan` of the scene `scene` would give an
/// object of the set a way: the set layer's lock refuses it then (D-66). False for what the
/// edit refuses anyway (an unknown template, scene or plan).
pub(crate) fn moves_objects(project: &Project, (scene, plan): (&str, &str), id: &str) -> bool {
    let Some(template) = templates::find(&project.templates, id) else {
        return false;
    };
    let Ok((scene, plan)) = indices(project, scene, plan) else {
        return false;
    };

    on_plan(project, scene, plan)
        .is_ok_and(|target| ways_taken(project, target, template).next().is_some())
}

/// Refuses a template that moved to `at` would hold a mark outside the bounds a template file
/// keeps: what the plan holds can be filed again.
fn check_inserted(template: &Template, at: Point) -> Result<(), ServiceError> {
    let by_m = (at.x_m, at.y_m);

    for figure in &template.figures {
        let marks: Vec<_> = figure.marks.iter().map(|m| m.shifted(by_m)).collect();

        if let Some(fault) = marks.iter().find_map(figure_mark_fault) {
            return Err(refused(fault));
        }

        let gaze = figure.gaze.iter().map(|g| g.shifted(by_m));
        if let Some(fault) = gaze.filter_map(|g| gaze_fault(&g)).next() {
            return Err(refused(fault));
        }
    }

    for camera in &template.cameras {
        let marks: Vec<_> = camera.marks.iter().map(|m| m.shifted(by_m)).collect();

        if let Some(fault) = (0..marks.len()).find_map(|i| camera_mark_fault(&marks, i)) {
            return Err(refused(fault));
        }
    }

    let ways = template.object_tracks.iter().flat_map(|t| &t.marks);
    if let Some(fault) = ways
        .map(|m| m.shifted(by_m))
        .find_map(|m| object_mark_fault(&m))
    {
        return Err(refused(fault));
    }

    Ok(())
}

/// Where the plan `plan` of the scene `scene` is in the project.
fn indices(project: &Project, scene: &str, plan: &str) -> Result<(usize, usize), ServiceError> {
    let at = project
        .scenes
        .iter()
        .position(|s| s.id == scene)
        .ok_or_else(|| ServiceError::NoScene(scene.to_owned()))?;
    let found = project.scenes[at].plans.iter().position(|p| p.id == plan);

    Ok((
        at,
        found.ok_or_else(|| ServiceError::NoPlan(plan.to_owned()))?,
    ))
}

fn on_plan(project: &Project, scene: usize, plan: usize) -> Result<&FloorPlan, ServiceError> {
    project
        .scenes
        .get(scene)
        .and_then(|s| s.plans.get(plan))
        .ok_or(ServiceError::Gone)
}

/// Files the figures and cameras of the plan `plan` of the scene `scene` under `name` in the
/// project's templates. The insertion point is the middle of the box that holds all their
/// marks. A camera that followed a figure of the plan follows its placeholder. The ways of the
/// set's objects come along, relative to the same point; a carrier that is a figure of the
/// plan becomes its placeholder, any other is dropped, as a camera following no figure of the
/// plan follows none.
fn save(project: &mut Project, scene: &str, plan: &str, name: &str) -> Result<(), ServiceError> {
    let name = name_of(name)?;
    let source = project
        .scene(scene)
        .ok_or_else(|| ServiceError::NoScene(scene.to_owned()))?
        .plans
        .iter()
        .find(|p| p.id == plan)
        .ok_or_else(|| ServiceError::NoPlan(plan.to_owned()))?;

    let Some(origin) = Point::box_middle(&plan_points(source)) else {
        return Err(ServiceError::EmptyTemplate);
    };
    let back = Point::new(-origin.x_m, -origin.y_m);

    let mut slots: Vec<(String, String)> = Vec::new();
    let mut figures: Vec<TemplateFigure> = Vec::new();
    for track in &source.figures {
        let base = project
            .character(&track.character)
            .map_or(track.character.as_str(), |c| c.name.as_str());
        let slot = free_slot(base, slots.iter().map(|(_, s)| s.as_str()));

        slots.push((track.character.clone(), slot.clone()));
        figures.push(TemplateFigure {
            slot,
            marks: track
                .marks
                .iter()
                .map(|m| m.map_points(|p| filed(p, back)))
                .collect(),
            gaze: Vec::new(),
        });
    }

    file_gaze(&mut figures, (project, source), back, &slots);

    let cameras = source
        .cameras
        .iter()
        .map(|camera| Camera {
            marks: camera
                .marks
                .iter()
                .map(|m| m.map_points(|p| filed(p, back)))
                .collect(),
            follows: camera.follows.as_ref().and_then(|character| {
                let found = slots.iter().find(|(id, _)| id == character);
                found.map(|(_, slot)| slot.clone())
            }),
            ..camera.clone()
        })
        .collect();
    let object_tracks = filed_ways(project, source, back, &slots);

    let taken = project
        .templates
        .iter()
        .chain(builtin_templates())
        .map(|t| t.id.as_str());
    let id = unique_id(&slug(&name, TEMPLATE_ID_FALLBACK), taken);

    let template = Template {
        id,
        label: name,
        figures,
        cameras,
        object_tracks,
    };

    // The project file would refuse it: far places, a rounding that overflows.
    check_template(&template).map_err(|value| ServiceError::BadValue {
        field: Field::Point,
        value,
    })?;
    project.templates.push(template);

    Ok(())
}

/// The ways of the objects of `plan`'s set, moved by `back` as `filed`; `slots` pairs each
/// character of the plan with its placeholder. A way without marks, or of an object the set
/// no longer has, is left out: it does nothing on the plan either.
fn filed_ways(
    project: &Project,
    plan: &FloorPlan,
    back: Point,
    slots: &[(String, String)],
) -> Vec<ObjectTrack> {
    let set = project.location(&plan.location).map(|l| &l.set);
    let in_set = |object: &str| set.is_some_and(|set| set.objects.iter().any(|o| o.id == object));
    let slot_of = |character: &String| {
        let found = slots.iter().find(|(id, _)| id == character);
        found.map(|(_, slot)| slot.clone())
    };

    plan.object_tracks
        .iter()
        .filter(|track| !track.marks.is_empty() && in_set(&track.object))
        .map(|track| ObjectTrack {
            object: track.object.clone(),
            marks: track
                .marks
                .iter()
                .map(|m| ObjectMark {
                    at: filed(m.at, back),
                    carried_by: m.carried_by.as_ref().and_then(slot_of),
                    ..m.clone()
                })
                .collect(),
        })
        .collect()
}

/// `base`, or `base 2`, `base 3` … when `taken` has it.
fn free_slot<'a>(base: &str, taken: impl Iterator<Item = &'a str> + Clone) -> String {
    let mut slot = base.to_owned();
    let mut n = 1;

    while taken.clone().any(|t| t == slot) {
        n += 1;
        slot = format!("{base} {n}");
    }

    slot
}

/// Every place a mark or its bend has.
fn plan_points(plan: &FloorPlan) -> Vec<Point> {
    let figures = plan.figures.iter().flat_map(|f| &f.marks);
    let cameras = plan.cameras.iter().flat_map(|c| &c.marks);
    let marks = figures
        .map(|m| (m.at, &m.via))
        .chain(cameras.map(|m| (m.at, &m.via)));

    marks
        .flat_map(|(at, via)| std::iter::once(at).chain(via.iter().copied()))
        .collect()
}

fn filed(point: Point, back: Point) -> Point {
    let step = |v: f64| (v / FILED_STEP_M).round() * FILED_STEP_M;
    Point::new(step(point.x_m + back.x_m), step(point.y_m + back.y_m))
}

fn rename(project: &mut Project, id: &str, name: &str) -> Result<(), ServiceError> {
    let name = name_of(name)?;
    let template = project
        .templates
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or(ServiceError::Gone)?;

    template.label = name;
    Ok(())
}

fn remove(project: &mut Project, id: &str) -> Result<(), ServiceError> {
    let before = project.templates.len();

    project.templates.retain(|t| t.id != id);
    if project.templates.len() == before {
        return Err(ServiceError::Gone);
    }
    Ok(())
}

/// Whether the templates are the same but for their ids.
fn same_content(a: &Template, b: &Template) -> bool {
    a.label == b.label
        && a.figures == b.figures
        && a.cameras == b.cameras
        && a.object_tracks == b.object_tracks
}

/// Takes the templates in; one that is there already is skipped, so a file passed on twice
/// adds nothing. Checked as a whole first: one unusable template changes nothing.
fn import(project: &mut Project, items: &[Template]) -> Result<(), ServiceError> {
    for item in items {
        check_template(item).map_err(|value| ServiceError::BadValue {
            field: Field::Point,
            value,
        })?;
    }

    for item in items {
        if project.templates.iter().any(|t| same_content(t, item)) {
            continue;
        }

        let taken = project
            .templates
            .iter()
            .chain(builtin_templates())
            .map(|t| t.id.as_str());
        let id = unique_id(&slug(&item.id, TEMPLATE_ID_FALLBACK), taken);

        project.templates.push(Template { id, ..item.clone() });
    }
    Ok(())
}

/// Edits of the project's templates (LH-07).
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub enum TemplateEdit {
    /// Puts the template `template` on the plan `plan` of the scene `scene`, its insertion
    /// point at `at` (LH-07).
    PlaceTemplate {
        scene: String,
        plan: String,
        template: String,
        at: Point,
    },
    /// Files the figures and cameras of the plan as a template of the project (LH-07).
    SaveTemplate {
        scene: String,
        plan: String,
        name: String,
    },
    /// Renames the project's own template `id` (LH-07). A built-in template is not the
    /// project's to change.
    EditTemplate { id: String, name: String },
    /// Takes the project's own template `id` away (LH-07).
    RemoveTemplate { id: String },
    /// Takes the templates of a template file over (LH-07). One the project has already (same
    /// name and content) is skipped; one whose id is taken by something else gets an id of its
    /// own.
    ImportTemplates { items: Vec<Template> },
}

/// What the template edits do.
pub(super) fn apply(project: &mut Project, edit: &TemplateEdit) -> Result<(), ServiceError> {
    match edit {
        TemplateEdit::PlaceTemplate {
            scene,
            plan,
            template,
            at,
        } => place(project, (scene, plan), template, *at),
        TemplateEdit::SaveTemplate { scene, plan, name } => save(project, scene, plan, name),
        TemplateEdit::EditTemplate { id, name } => rename(project, id, name),
        TemplateEdit::RemoveTemplate { id } => remove(project, id),
        TemplateEdit::ImportTemplates { items } => import(project, items),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::path::Path;

    use super::*;

    const PILLAR: &str = "saeule-1";

    /// The example project, the pillar on a way of one mark at `at` carried by `carrier`.
    fn example(at: Point, carrier: &str) -> (Project, String, String) {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
        let mut project = klappe_store::load(&dir).unwrap().project;
        let scene = project.scenes[0].id.clone();
        let plan = &mut project.scenes[0].plans[0];
        let id = plan.id.clone();
        plan.object_tracks = vec![ObjectTrack {
            object: PILLAR.into(),
            marks: vec![ObjectMark {
                at_s: 0.0,
                at,
                rotation_deg: 0.0,
                hold_s: 0.0,
                carried_by: Some(carrier.into()),
            }],
        }];

        (project, scene, id)
    }

    /// A carrier that is no figure of the plan (a dangling id, which loads without error) is
    /// dropped when filed, as a camera following such a figure follows none.
    #[test]
    fn a_carrier_off_the_plan_is_dropped() {
        let (mut project, scene, plan) = example(Point::new(6.0, 4.0), "niemand");

        save(&mut project, &scene, &plan, "Ohne Träger").unwrap();

        let way = &project.templates[0].object_tracks[0];
        assert_eq!(way.object, PILLAR);
        assert_eq!(way.marks[0].carried_by, None);
    }

    /// An object id of a template names nothing on the plan it is put on: dropped.
    #[test]
    fn a_gaze_at_an_object_is_not_placed() {
        let object = GazeTarget::Object {
            id: "saeule-1".into(),
        };

        assert_eq!(placed_target(&object, (1.0, 1.0), &[], &[]), None);
        assert_eq!(
            placed_target(&GazeTarget::Way, (1.0, 1.0), &[], &[]),
            Some(GazeTarget::Way)
        );
    }

    /// An object's id means nothing in another set: a gaze at the pillar is filed as the free
    /// point where the pillar stands, like one on that place.
    #[test]
    fn a_gaze_at_an_object_is_filed_as_its_place() {
        let (mut project, scene, plan) = example(Point::new(6.0, 4.0), "burgvogt");
        let pillar = project.locations[0]
            .set
            .objects
            .iter()
            .find(|o| o.id == PILLAR)
            .unwrap()
            .at;
        let track = &mut project.scenes[0].plans[0].figures[0];
        track.gaze = vec![
            Gaze {
                turned: false,
                at_s: 1.0,
                target: GazeTarget::Object { id: PILLAR.into() },
            },
            Gaze {
                turned: false,
                at_s: 2.0,
                target: GazeTarget::Point { at: pillar },
            },
        ];
        project.scenes[0].plans[0].object_tracks.clear();

        save(&mut project, &scene, &plan, "Blick").unwrap();

        let gaze = &project.templates[0].figures[0].gaze;
        assert_eq!(gaze.len(), 2);
        assert_eq!(gaze[0].target, gaze[1].target);
    }

    /// A way that would leave the bounds of a template where it is put down is refused, like
    /// a figure's mark: the pillar 500 m left of the figures, put down 495 m further left.
    #[test]
    fn a_way_beyond_the_bounds_is_refused() {
        let (mut project, scene, plan) = example(Point::new(-500.0, 4.0), "burgvogt");
        save(&mut project, &scene, &plan, "Säule").unwrap();
        let id = project.templates[0].id.clone();
        let far = klappe_model::MAX_SET_M;
        let way = project.templates[0].object_tracks[0].marks[0].at;
        let at = Point::new(-far - way.x_m - 1.0, 0.0);
        project.scenes[0].plans[0].object_tracks.clear();
        let before = project.clone();

        let figures_far = project.templates[0]
            .figures
            .iter()
            .flat_map(|f| &f.marks)
            .any(|m| (m.at.x_m + at.x_m).abs() > far);
        assert!(!figures_far, "only the way may be out of bounds here");
        assert!(place(&mut project, (&scene, &plan), &id, at).is_err());
        assert_eq!(project, before);
    }
}
