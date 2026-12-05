//! What each role looks like, once: colour, line style and fill. The GUI and the export
//! translate it into their own format (Kante colour names, print colours, dash patterns).

use klappe_model::{Dash, FigureColor, Fill};

use crate::display::Role;
use crate::scene::SceneRole;

/// The colour of a role, as a role of the palette, not a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hue {
    /// Stands out from every figure colour.
    Ground,
    Text,
    Muted,
    Accent,
    /// The ground of a set object on paper.
    Surface,
    /// One of the palette's hues; also the figure colours.
    Color(FigureColor),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    None,
    /// Translucent: what lies below stays readable.
    Tint,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub hue: Hue,
    pub line: Dash,
    /// The fill on screen.
    pub area: Area,
    /// The fill on paper; differs from `area` only where noted in `look`.
    pub on_paper: Area,
    /// The colour of that fill on paper; differs from `hue` only where noted in `look`.
    pub paper_fill: Hue,
}

const ORANGE: Hue = Hue::Color(FigureColor::Orange);
const YELLOW: Hue = Hue::Color(FigureColor::Yellow);

fn plain(hue: Hue, line: Dash, area: Area) -> Look {
    Look {
        hue,
        line,
        area,
        on_paper: area,
        paper_fill: hue,
    }
}

pub fn look(role: Role) -> Look {
    match role {
        Role::Drawing { color, dash, fill } => plain(Hue::Color(color), dash, drawing_area(fill)),
        // Red, as a pen on paper: it stands out from the plan below.
        Role::Sketch => plain(Hue::Color(FigureColor::Red), Dash::Solid, Area::None),
        Role::ArrowHead(c) | Role::FigureHandle(c) | Role::Figure(c) => {
            plain(Hue::Color(c), Dash::Solid, Area::Solid)
        }
        Role::FigurePath(c) => plain(Hue::Color(c), Dash::Dotted, Area::None),
        // The one wanted difference: on screen a tint would hide the ground below the mark,
        // on paper the tint reads better than a bare ring.
        Role::Mark(c, _) => Look {
            on_paper: Area::Tint,
            ..plain(Hue::Color(c), Dash::Solid, Area::None)
        },
        // The image takes no colour; the canvas draws it as it is.
        Role::Background
        | Role::Picture
        | Role::ShotTag
        | Role::VfxTag
        | Role::CameraMark { .. }
        | Role::Height { .. }
        | Role::WallLength { .. } => quiet_look(role),
        Role::Wall | Role::Door | Role::Window | Role::North => {
            plain(Hue::Text, Dash::Solid, Area::None)
        }
        // On screen the tint keeps the plan below readable; on paper a set object is filled
        // with its ground tone.
        Role::Object => Look {
            on_paper: Area::Solid,
            paper_fill: Hue::Surface,
            ..plain(Hue::Muted, Dash::Solid, Area::Tint)
        },
        Role::Light | Role::SunRay => plain(ORANGE, Dash::Solid, Area::Solid),
        // A card: the text colour frames and tints it, on screen and on paper.
        Role::Note => plain(Hue::Text, Dash::Solid, Area::Tint),
        Role::Handle => plain(Hue::Accent, Dash::Solid, Area::Solid),
        Role::Axis | Role::GazeLine => plain(guide_hue(role), Dash::Dashed, Area::None),
        Role::Frustum | Role::LightBeam | Role::SunPatch => {
            plain(beam_hue(role), Dash::Solid, Area::Tint)
        }
        Role::Camera(_) | Role::CameraHandle | Role::CameraPath { .. } => camera_look(role),
        // The ground colour stands out from every figure colour (the text colour did not).
        Role::GroupDot => plain(Hue::Ground, Dash::Solid, Area::Solid),
    }
}

/// What stays in the background: the image and a height caption (the surface turns a missing
/// one into a warning) or a wall's length are muted ink, a camera's shots and marks yellow like
/// its cone, its VFX badge the accent.
fn quiet_look(role: Role) -> Look {
    match role {
        Role::ShotTag | Role::CameraMark { .. } => plain(YELLOW, Dash::Solid, Area::None),
        // The accent picks the badge out from the camera's yellow and its body's colour.
        Role::VfxTag => plain(Hue::Accent, Dash::Solid, Area::None),
        _ => plain(Hue::Muted, Dash::Solid, Area::None),
    }
}

/// A camera's body takes the camera's colour, as its shots' numbers do (LH-111, D-59); its grip
/// and its way stay the camera yellow, like its cone and marks.
fn camera_look(role: Role) -> Look {
    match role {
        Role::Camera(Some(c)) => plain(Hue::Color(c), Dash::Solid, Area::Solid),
        Role::CameraPath { dash } => plain(YELLOW, dash, Area::None),
        _ => plain(YELLOW, Dash::Solid, Area::Solid),
    }
}

/// A view cone is the camera yellow, a lamp's beam orange like the lamp.
/// The gaze line takes the grips' colour, the axis orange.
fn guide_hue(role: Role) -> Hue {
    if role == Role::GazeLine {
        return Hue::Accent;
    }

    ORANGE
}

fn beam_hue(role: Role) -> Hue {
    if role == Role::Frustum {
        return YELLOW;
    }

    ORANGE
}

/// What a pixel of the camera's picture looks like (LH-36): the ground and walls are tinted, so
/// what stands before them stays readable; objects and figures are solid; an object without a
/// height is orange (see-through comes from its sparse pixels).
pub fn scene_look(role: SceneRole) -> Look {
    match role {
        SceneRole::Floor => plain(Hue::Muted, Dash::Solid, Area::Tint),
        SceneRole::Wall => plain(Hue::Text, Dash::Solid, Area::Tint),
        SceneRole::Object => plain(Hue::Muted, Dash::Solid, Area::Solid),
        SceneRole::Missing => plain(ORANGE, Dash::Solid, Area::Solid),
        SceneRole::Figure(c) => plain(Hue::Color(c), Dash::Solid, Area::Solid),
        SceneRole::Camera => plain(YELLOW, Dash::Solid, Area::Solid),
    }
}

/// A filled drawing is tinted, like the view cone: the plan below stays readable.
fn drawing_area(fill: Fill) -> Area {
    match fill {
        Fill::Outline => Area::None,
        Fill::Filled => Area::Tint,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_model::Pose;

    #[test]
    fn a_body_without_height_is_orange() {
        assert_eq!(scene_look(SceneRole::Missing).hue, ORANGE);
        assert_eq!(scene_look(SceneRole::Floor).area, Area::Tint);
    }

    #[test]
    fn only_mark_and_object_differ_on_paper() {
        let red = FigureColor::Red;
        let roles = [
            Role::Background,
            Role::Picture,
            Role::Wall,
            Role::Door,
            Role::Window,
            Role::Object,
            Role::LightBeam,
            Role::Light,
            Role::SunPatch,
            Role::SunRay,
            Role::North,
            Role::Note,
            Role::ArrowHead(red),
            Role::Axis,
            Role::CameraPath { dash: Dash::Solid },
            Role::CameraPath { dash: Dash::Dashed },
            Role::CameraPath { dash: Dash::Dotted },
            Role::Frustum,
            Role::Camera(None),
            Role::Camera(Some(red)),
            Role::FigurePath(red),
            Role::FigureHandle(red),
            Role::CameraHandle,
            Role::Handle,
            Role::Figure(red),
            Role::GroupDot,
            Role::ShotTag,
            Role::VfxTag,
            Role::CameraMark { height_m: None },
            Role::WallLength { cm: 661 },
        ];

        for role in roles {
            if role == Role::Object {
                continue;
            }

            assert_eq!(look(role).area, look(role).on_paper, "{role:?}");
            assert_eq!(look(role).hue, look(role).paper_fill, "{role:?}");
        }
        assert_eq!(look(Role::Object).area, Area::Tint);
        assert_eq!(look(Role::Object).on_paper, Area::Solid);
        assert_eq!(look(Role::Object).paper_fill, Hue::Surface);
        assert_eq!(look(Role::Mark(red, Pose::Standing)).area, Area::None);
        assert_eq!(look(Role::Mark(red, Pose::Standing)).on_paper, Area::Tint);
    }
}
