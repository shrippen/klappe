//! The templates: the project's own in `vorlagen.toml` and the built-in ones (LH-07).

use std::path::Path;
use std::sync::OnceLock;

use klappe_model::{
    camera_mark_fault, figure_mark_fault, gaze_fault, is_aspect, is_camera_lens_mm,
    is_sensor_width_mm, object_mark_fault, Template,
};
use serde::{Deserialize, Serialize};

use crate::files;
use crate::StoreError;

const BUILTIN: &str = include_str!("../template/standard.toml");

/// A template file: one `[[vorlage]]` per template. Other keys or no `vorlage` at all mean the
/// file is no template file.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemplateFile {
    vorlage: Vec<Template>,
}

/// The templates that ship with Klappe. Embedded and tested to parse; an unreadable file would
/// only leave the list empty.
pub fn builtin_templates() -> &'static [Template] {
    static ITEMS: OnceLock<Vec<Template>> = OnceLock::new();

    ITEMS.get_or_init(|| {
        toml::from_str::<TemplateFile>(BUILTIN)
            .map(|file| file.vorlage)
            .unwrap_or_default()
    })
}

/// Reads the project's `vorlagen.toml`; no file means no own templates. A file with a
/// template that cannot be used is refused as a whole.
pub(crate) fn load_templates(path: &Path) -> Result<Vec<Template>, StoreError> {
    if !files::exists(path)? {
        return Ok(Vec::new());
    }

    load_template_file(path)
}

/// Reads a template file: the project's `vorlagen.toml` or one passed on, which has the same
/// format. A missing file is an error.
pub fn load_template_file(path: &Path) -> Result<Vec<Template>, StoreError> {
    let file: TemplateFile = files::read_toml(path)?;
    check_own(&file.vorlage).map_err(|message| StoreError::Parse {
        path: path.to_path_buf(),
        message,
    })?;

    Ok(file.vorlage)
}

/// Writes `templates` as a template file, replacing the file atomically.
pub fn save_template_file(path: &Path, templates: &[Template]) -> Result<(), StoreError> {
    let bytes = encode(path, templates)?;

    files::write_atomic(path, &bytes)
}

/// The file content of `templates`; refuses templates that could not be read back.
pub(crate) fn encode(path: &Path, templates: &[Template]) -> Result<Vec<u8>, StoreError> {
    check_own(templates).map_err(|message| StoreError::Encode {
        path: path.to_path_buf(),
        message,
    })?;
    let file = TemplateFile {
        vorlage: templates.to_vec(),
    };

    files::encode_toml(path, &file)
}

/// The project's own templates: usable ones, each with a name to list it by.
fn check_own(templates: &[Template]) -> Result<(), String> {
    check_templates(templates)?;

    match templates.iter().find(|t| t.label.trim().is_empty()) {
        Some(template) => Err(format!("template {:?}: label is empty", template.id)),
        None => Ok(()),
    }
}

/// Whether `template` could be kept as an own one: what the project file takes.
pub fn check_template(template: &Template) -> Result<(), String> {
    check_own(std::slice::from_ref(template))
}

/// Every template has an id of its own and something to place; figures and cameras are usable.
fn check_templates(templates: &[Template]) -> Result<(), String> {
    for (index, template) in templates.iter().enumerate() {
        let id = &template.id;
        if id.trim().is_empty() {
            return Err(format!("template {}: id is empty", index + 1));
        }
        if templates[..index].iter().any(|other| other.id == *id) {
            return Err(format!("template {id:?} is there twice"));
        }
        if template.figures.is_empty() && template.cameras.is_empty() {
            return Err(format!("template {id:?} holds nothing"));
        }

        check_parts(template).map_err(|part| format!("template {id:?}: {part}"))?;
    }

    Ok(())
}

/// Figures have a slot of their own and marks, all with finite numbers; cameras have marks, a lens and a frame, and
/// follow a slot of the template; ways of objects as `check_ways`.
fn check_parts(template: &Template) -> Result<(), String> {
    for (at, figure) in template.figures.iter().enumerate() {
        let twice = template.figures[..at].iter().any(|f| f.slot == figure.slot);
        if figure.slot.trim().is_empty()
            || twice
            || figure.marks.is_empty()
            || !figure.marks.iter().all(|m| figure_mark_fault(m).is_none())
            || !figure.gaze.iter().all(|g| gaze_fault(g).is_none())
        {
            return Err(format!("figure {} is not usable", at + 1));
        }
    }

    for camera in &template.cameras {
        let slot_known = |slot: &String| template.figures.iter().any(|f| f.slot == *slot);
        let usable = !camera.marks.is_empty()
            && (0..camera.marks.len()).all(|i| camera_mark_fault(&camera.marks, i).is_none())
            && is_camera_lens_mm(camera.lens_mm)
            && is_aspect(camera.aspect)
            && is_sensor_width_mm(camera.sensor.width_mm())
            && camera.follows.as_ref().is_none_or(slot_known);
        if !usable {
            return Err(format!("camera {:?} is not usable", camera.label));
        }
    }

    check_ways(template)
}

/// Each way of an object names an object no other way of the template names, has marks with
/// finite numbers within the bounds, and is carried only by a slot of the template.
fn check_ways(template: &Template) -> Result<(), String> {
    let slot_known = |slot: &String| template.figures.iter().any(|f| f.slot == *slot);

    for (at, track) in template.object_tracks.iter().enumerate() {
        let twice = template.object_tracks[..at]
            .iter()
            .any(|t| t.object == track.object);
        let marks_usable = track.marks.iter().all(|m| {
            object_mark_fault(m).is_none() && m.carried_by.as_ref().is_none_or(slot_known)
        });
        if track.object.trim().is_empty() || twice || track.marks.is_empty() || !marks_usable {
            return Err(format!("way of object {:?} is not usable", track.object));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped file parses and holds the set-ups LH-07 names.
    #[test]
    fn the_builtin_templates_load() {
        let templates = builtin_templates();
        let ids: Vec<&str> = templates.iter().map(|t| t.id.as_str()).collect();

        assert_eq!(ids, ["shot-reverse", "triangle", "long-take"]);
        assert_eq!(check_templates(templates), Ok(()));

        let counts = |id: &str| {
            let t = templates
                .iter()
                .find(|t| t.id == id)
                .unwrap_or(&templates[0]);
            (t.figures.len(), t.cameras.len())
        };
        assert_eq!(counts("shot-reverse"), (2, 3));
        assert_eq!(counts("triangle"), (2, 3));
        assert_eq!(counts("long-take"), (1, 1));

        let take = &templates[2];
        assert_eq!(take.cameras[0].follows.as_deref(), Some("A"));
        assert!(take.cameras[0].marks.len() > 2);
    }

    #[test]
    fn unusable_templates_are_refused() {
        let mut good = builtin_templates()[0].clone();
        assert_eq!(check_templates(std::slice::from_ref(&good)), Ok(()));

        good.id = " ".into();
        assert!(check_templates(&[good.clone()]).is_err());

        let mut empty = builtin_templates()[0].clone();
        empty.figures.clear();
        empty.cameras.clear();
        assert!(check_templates(&[empty]).is_err());

        let mut twice = builtin_templates()[0].clone();
        twice.figures[1].slot = twice.figures[0].slot.clone();
        assert!(check_templates(&[twice]).is_err());

        let mut lost = builtin_templates()[0].clone();
        lost.cameras[0].follows = Some("Z".into());
        assert!(check_templates(&[lost]).is_err());

        let mut no_marks = builtin_templates()[0].clone();
        no_marks.cameras[0].marks.clear();
        assert!(check_templates(&[no_marks]).is_err());

        let first = builtin_templates()[0].clone();
        assert!(check_templates(&[first.clone(), first]).is_err());
    }

    /// D-60: a mark may be 120 m high on a drone's leg (the first mark with the leg that leaves
    /// it), 50 m on any other.
    #[test]
    fn a_template_camera_flies_as_high_as_its_rig_allows() {
        let mut take = builtin_templates()[2].clone();
        let marks = &mut take.cameras[0].marks;
        marks[0].height_m = 100.0;
        assert!(check_templates(&[take.clone()]).is_err());

        take.cameras[0].marks[1].rig = klappe_model::Rig::Drone;
        assert_eq!(check_templates(&[take.clone()]), Ok(()));

        take.cameras[0].marks[1].height_m = 121.0;
        assert!(check_templates(&[take]).is_err());
    }

    /// A way of a set object in a template (LH-24): it names an object, has usable marks, and
    /// a carrier is a slot of the template.
    #[test]
    fn unusable_ways_of_objects_are_refused() {
        let mark = |carried_by: Option<&str>| klappe_model::ObjectMark {
            at_s: 1.0,
            at: klappe_model::Point::new(1.0, -2.0),
            rotation_deg: 90.0,
            hold_s: 0.0,
            carried_by: carried_by.map(str::to_owned),
        };
        let with = |object: &str, marks: Vec<klappe_model::ObjectMark>| {
            let mut template = builtin_templates()[0].clone();
            template.object_tracks = vec![klappe_model::ObjectTrack {
                object: object.into(),
                marks,
            }];
            template
        };

        assert_eq!(check_templates(&[with("tisch", vec![mark(None)])]), Ok(()));
        assert_eq!(
            check_templates(&[with("tisch", vec![mark(Some("A"))])]),
            Ok(())
        );

        assert!(check_templates(&[with("tisch", vec![mark(Some("Z"))])]).is_err());
        assert!(check_templates(&[with(" ", vec![mark(None)])]).is_err());
        assert!(check_templates(&[with("tisch", Vec::new())]).is_err());

        let mut far = mark(None);
        far.at.x_m = f64::INFINITY;
        assert!(check_templates(&[with("tisch", vec![far])]).is_err());

        let mut twice = with("tisch", vec![mark(None)]);
        twice.object_tracks.push(twice.object_tracks[0].clone());
        assert!(check_templates(&[twice]).is_err());
    }
}
