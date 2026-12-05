//! What each kind of plan element is, beyond how it looks. One line per role, with no
//! wildcard: a new role does not compile until it is placed here.

use super::Role;

impl Role {
    /// Whether the printout clips the element to the room, not to the whole plan area. Lines
    /// that run on past the set (the axis, the view cone, a beam, the sun) are cut, as are the
    /// background and the grips, so they never widen the sheet.
    pub fn cut_at_room(self) -> bool {
        match self {
            Role::Background
            | Role::Axis
            | Role::Frustum
            | Role::LightBeam
            | Role::SunPatch
            | Role::SunRay
            | Role::North
            | Role::GazeLine
            | Role::Handle => true,
            Role::Picture
            | Role::Wall
            | Role::Door
            | Role::Window
            | Role::Object
            | Role::Light
            | Role::CameraPath { .. }
            | Role::Camera(_)
            | Role::Note
            | Role::Drawing { .. }
            | Role::Sketch
            | Role::ArrowHead(_)
            | Role::FigurePath(_)
            | Role::FigureHandle(_)
            | Role::CameraHandle
            | Role::Mark(..)
            | Role::Figure(_)
            | Role::GroupDot
            | Role::Height { .. }
            | Role::ShotTag
            | Role::VfxTag
            | Role::WallLength { .. }
            | Role::CameraMark { .. } => false,
        }
    }

    /// Whether a click cannot take the element: it only shows (the view cone, the axis, a path).
    pub fn view_only(self) -> bool {
        match self {
            Role::Background
            | Role::Sketch
            | Role::ShotTag
            | Role::VfxTag
            | Role::WallLength { .. }
            | Role::Frustum
            | Role::Axis
            | Role::CameraPath { .. }
            | Role::FigurePath(_)
            | Role::LightBeam
            | Role::SunPatch
            | Role::SunRay
            | Role::GazeLine
            | Role::North => true,
            Role::Picture
            | Role::Wall
            | Role::Door
            | Role::Window
            | Role::Object
            | Role::Light
            | Role::Camera(_)
            | Role::CameraMark { .. }
            | Role::Note
            | Role::Drawing { .. }
            | Role::ArrowHead(_)
            | Role::Handle
            | Role::FigureHandle(_)
            | Role::CameraHandle
            | Role::Mark(..)
            | Role::Figure(_)
            | Role::GroupDot
            | Role::Height { .. } => false,
        }
    }
}
