//! What a camera sees, as a picture (D-65): the PNG the export writes for one camera at one
//! moment (LH-86), in print colours, so the assistant can look at a shot. Like the tools that
//! change the plan it shows the scene and plan first, so the user sees what is looked at.

use klappe_services::Session;
use serde_json::Value;

use crate::edit::{on_view, opt, refused};

const NO_CAMERA: &str = "Name a camera: no shot is chosen in the window, so there is no camera \
    to take. `plan` lists the cameras.";

/// The picture as PNG; the camera is the chosen shot's unless named, the time the playhead's
/// unless given.
pub(crate) fn camera_view(s: &mut Session, args: &Value) -> Result<Vec<u8>, String> {
    on_view(s, args, |s| picture(s, args))
}

fn picture(s: &Session, args: &Value) -> Result<Vec<u8>, String> {
    let id = match opt(args, "camera") {
        Some(id) => id.to_owned(),
        None => chosen_camera(s).ok_or(NO_CAMERA)?,
    };
    let camera = s
        .plan()
        .and_then(|plan| plan.camera(&id))
        .ok_or_else(|| format!("The plan has no camera `{id}`. `plan` lists the cameras."))?;
    if camera.marks.is_empty() {
        return Err(format!(
            "Camera `{id}` has no marks, so it stands nowhere and sees nothing: give it a mark \
             first."
        ));
    }
    let at_s = time(s, &args["at"])?;

    s.camera_png(&id, at_s).map_err(refused)
}

/// The camera of the shot chosen in the window.
fn chosen_camera(s: &Session) -> Option<String> {
    let shot = s.selected_shot()?;
    let plan = s.plan()?;

    plan.shots
        .iter()
        .find(|x| x.id == shot)
        .map(|x| x.camera.clone())
}

/// `at` in seconds, as text or number, within the scene; left out, the playhead.
fn time(s: &Session, at: &Value) -> Result<f64, String> {
    let at_s = match at {
        Value::Null => return Ok(s.time_s()),
        Value::String(text) if text.trim().is_empty() => return Ok(s.time_s()),
        Value::String(text) => text.trim().replace(',', ".").parse().ok(),
        Value::Number(number) => number.as_f64(),
        _ => None,
    };
    let duration_s = s.duration_s();

    match at_s {
        Some(t) if (0.0..=duration_s).contains(&t) => Ok(t),
        _ => Err(format!(
            "`at` is {at}, not a time in the scene: seconds from 0 to {duration_s}."
        )),
    }
}

#[cfg(test)]
mod tests;
