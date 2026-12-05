//! Display-list roles mapped to Kante palette roles (planung/KONZEPT.md, section 4).
//! Translucent areas use opacity, not extra colours.

use klappe_model::{Dash as DrawDash, FigureColor};
use klappe_stellprobe::{look, scene_look, Area, Hue, Role, SceneRole};

use crate::canvas::{Dash, Fill, Stroke};
use crate::error::ExportError;
use crate::palette::{Palette, Rgb};

const OUTLINE_PT: f64 = 0.75;
const PATH_PT: f64 = 1.25;
const AXIS_PT: f64 = 1.5;
const MARK_PT: f64 = 1.25;
const DRAWING_PT: f64 = 1.5;
/// Frustum and beam: the outline carries the shape, the tint only hints.
const AREA_OPACITY: f64 = 0.15;
const MARK_OPACITY: f64 = 0.3;
const DRAWING_OPACITY: f64 = 0.25;
/// A tinted body of a view is this share of its colour over the paper.
const SCENE_TINT: f64 = 0.2;

pub(crate) struct RoleStyle {
    pub class: String,
    pub fill: Option<Fill>,
    pub stroke: Option<Stroke>,
}

/// The class of a role that carries a figure colour: its name and the colour.
fn coloured_class(role: Role) -> Option<(&'static str, FigureColor)> {
    match role {
        Role::Drawing { color, .. } => Some(("drawing", color)),
        Role::ArrowHead(c) => Some(("arrow-head", c)),
        Role::FigurePath(c) => Some(("figure-path", c)),
        Role::Mark(c, _) => Some(("mark", c)),
        Role::Figure(c) => Some(("figure", c)),
        Role::Camera(Some(c)) => Some(("camera", c)),
        Role::Background
        | Role::Picture
        | Role::FigureHandle(_)
        | Role::CameraHandle
        | Role::Handle
        | Role::GazeLine
        | Role::Wall
        | Role::Door
        | Role::Window
        | Role::Object
        | Role::Camera(None)
        | Role::Frustum
        | Role::CameraPath { .. }
        | Role::Light
        | Role::LightBeam
        | Role::SunPatch
        | Role::SunRay
        | Role::North
        | Role::Note
        | Role::Axis
        | Role::Sketch
        | Role::Height { .. }
        | Role::WallLength { .. }
        | Role::ShotTag
        | Role::VfxTag
        | Role::CameraMark { .. }
        | Role::GroupDot => None,
    }
}

/// The class of a role without a figure colour; `None` for the coloured ones.
fn plain_class(role: Role) -> Option<&'static str> {
    match role {
        Role::Background => Some("background"),
        Role::FigureHandle(_) | Role::CameraHandle | Role::Handle | Role::GazeLine => {
            Some("handle")
        }
        Role::Wall => Some("wall"),
        Role::Door => Some("door"),
        Role::Window => Some("window"),
        Role::Object => Some("object"),
        Role::Camera(None) => Some("camera"),
        Role::Frustum => Some("frustum"),
        Role::CameraPath { .. } => Some("camera-path"),
        Role::Light => Some("light"),
        Role::LightBeam => Some("beam"),
        Role::Note => Some("note"),
        Role::Axis => Some("axis"),
        Role::GroupDot => Some("group-dot"),
        Role::Picture
        | Role::Sketch
        | Role::SunPatch
        | Role::SunRay
        | Role::North
        | Role::Height { .. }
        | Role::WallLength { .. }
        | Role::ShotTag
        | Role::VfxTag
        | Role::CameraMark { .. }
        | Role::Drawing { .. }
        | Role::ArrowHead(_)
        | Role::FigurePath(_)
        | Role::Mark(..)
        | Role::Figure(_)
        | Role::Camera(Some(_)) => None,
    }
}

fn class_of(role: Role) -> String {
    if let Some((name, c)) = coloured_class(role) {
        return format!("{name} {}", c.name());
    }
    if role == Role::Picture {
        return "picture".into();
    }
    if role == Role::Sketch {
        return "sketch".into();
    }
    if let Some(name) = daylight_class(role) {
        return name.into();
    }

    plain_class(role).unwrap_or_default().into()
}

/// The class of what the sun and the compass draw (LH-52).
fn daylight_class(role: Role) -> Option<&'static str> {
    match role {
        Role::SunPatch => Some("sun-patch"),
        Role::SunRay => Some("sun-ray"),
        Role::North => Some("north"),
        _ => None,
    }
}

/// `None` for what the export does not stroke.
fn width_pt(role: Role) -> Option<f64> {
    match role {
        Role::Background
        | Role::Height { .. }
        | Role::WallLength { .. }
        | Role::ShotTag
        | Role::VfxTag
        | Role::CameraMark { .. }
        | Role::FigureHandle(_)
        | Role::CameraHandle
        | Role::Handle
        | Role::GazeLine => None,
        Role::CameraPath { .. } | Role::FigurePath(_) => Some(PATH_PT),
        Role::Axis => Some(AXIS_PT),
        Role::Mark(..) => Some(MARK_PT),
        Role::Drawing { .. } | Role::ArrowHead(_) | Role::Sketch => Some(DRAWING_PT),
        Role::Wall
        | Role::Door
        | Role::Window
        | Role::Object
        | Role::LightBeam
        | Role::Light
        | Role::SunPatch
        | Role::SunRay
        | Role::North
        | Role::Note
        | Role::Picture
        | Role::Frustum
        | Role::Camera(_)
        | Role::Figure(_)
        | Role::GroupDot => Some(OUTLINE_PT),
    }
}

fn tint_opacity(role: Role) -> f64 {
    match role {
        Role::Mark(..) | Role::SunPatch => MARK_OPACITY,
        Role::Drawing { .. } => DRAWING_OPACITY,
        Role::Background
        | Role::Picture
        | Role::Wall
        | Role::Door
        | Role::Window
        | Role::Object
        | Role::LightBeam
        | Role::Light
        | Role::SunRay
        | Role::North
        | Role::Note
        | Role::Axis
        | Role::Sketch
        | Role::CameraPath { .. }
        | Role::Frustum
        | Role::Camera(_)
        | Role::CameraHandle
        | Role::Handle
        | Role::GazeLine
        | Role::ArrowHead(_)
        | Role::FigurePath(_)
        | Role::FigureHandle(_)
        | Role::Figure(_)
        | Role::Height { .. }
        | Role::WallLength { .. }
        | Role::ShotTag
        | Role::VfxTag
        | Role::CameraMark { .. }
        | Role::GroupDot => AREA_OPACITY,
    }
}

fn hue_rgb(hue: Hue, pal: &Palette) -> Result<Rgb, ExportError> {
    match hue {
        Hue::Ground => Ok(pal.paper),
        Hue::Text => Ok(pal.foreground),
        Hue::Muted => Ok(pal.muted),
        // Paper has no accent colour.
        Hue::Accent | Hue::Surface => Ok(pal.surface),
        Hue::Color(c) => pal.semantic(c.name()),
    }
}

fn dash_of(dash: DrawDash) -> Dash {
    match dash {
        DrawDash::Solid => Dash::Solid,
        DrawDash::Dashed => Dash::Dashed,
        DrawDash::Dotted => Dash::Dotted,
    }
}

/// What stellprobe's look becomes on paper; the look says the colour, line and fill, this
/// adds widths, opacities and the outline of a solid shape.
pub(crate) fn role_style(role: Role, pal: &Palette) -> Result<RoleStyle, ExportError> {
    let class = class_of(role);

    // Grips only show on screen; a list for export has none, and one that had draws nothing.
    // The image is drawn by its own code.
    let Some(width_pt) = width_pt(role) else {
        return Ok(RoleStyle {
            class,
            fill: None,
            stroke: None,
        });
    };

    let look = look(role);
    let colour = hue_rgb(look.hue, pal)?;

    let fill_rgb = hue_rgb(look.paper_fill, pal)?;
    let fill = match look.on_paper {
        Area::None => None,
        Area::Tint => Some(Fill {
            rgb: fill_rgb,
            opacity: tint_opacity(role),
        }),
        Area::Solid => Some(Fill {
            rgb: fill_rgb,
            opacity: 1.0,
        }),
    };
    // A solid shape (not an arrow head) gets a text-coloured outline.
    let outlined = look.area == Area::Solid && !matches!(role, Role::ArrowHead(_));
    let outline = if outlined { pal.foreground } else { colour };

    Ok(RoleStyle {
        class,
        fill,
        stroke: Some(Stroke {
            rgb: outline,
            width_pt,
            dash: dash_of(look.line),
        }),
    })
}

/// `rgb` lit by `shade` (0 dark to 255 full), as the raster stores a face's light.
pub(crate) fn shaded(rgb: Rgb, shade: u8) -> Rgb {
    let channel = |c: u8| (f64::from(c) * f64::from(shade) / f64::from(u8::MAX)).round() as u8;

    Rgb {
        r: channel(rgb.r),
        g: channel(rgb.g),
        b: channel(rgb.b),
    }
}

/// A scene role on paper: the colour of its faces and of its outline.
pub(crate) struct SceneStyle {
    pub face: Rgb,
    pub line: Rgb,
}

/// What stellprobe's look of a scene role (a pixel or face of a view) becomes in the palette;
/// a tinted body is paler, so what stands before it stays readable.
pub(crate) fn scene_style(role: SceneRole, pal: &Palette) -> Result<SceneStyle, ExportError> {
    let look = scene_look(role);
    let line = hue_rgb(look.hue, pal)?;
    let mix = |from: u8, to: u8| {
        (f64::from(from) + (f64::from(to) - f64::from(from)) * SCENE_TINT).round() as u8
    };
    let face = match look.area {
        Area::Tint => Rgb {
            r: mix(pal.paper.r, line.r),
            g: mix(pal.paper.g, line.g),
            b: mix(pal.paper.b, line.b),
        },
        Area::None | Area::Solid => line,
    };

    Ok(SceneStyle { face, line })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{palette, Theme};
    use klappe_model::{FigureColor, Fill as DrawFill, Pose};

    type Expected = (Option<(Rgb, f64)>, Option<(Rgb, f64, Dash)>);
    type Case = (Role, String, Expected);

    fn line(rgb: Rgb, width: f64, dash: Dash) -> Option<(Rgb, f64, Dash)> {
        Some((rgb, width, dash))
    }

    fn fill(rgb: Rgb, opacity: f64) -> Option<(Rgb, f64)> {
        Some((rgb, opacity))
    }

    /// What is not stroked, and the outlines in the text, muted and path styles.
    fn plain_cases(pal: &Palette) -> Result<Vec<Case>, ExportError> {
        let fg = pal.foreground;
        let yellow = pal.semantic("yellow")?;
        let orange = pal.semantic("orange")?;
        let red = FigureColor::Red;

        Ok(vec![
            (Role::Background, "background".into(), (None, None)),
            (
                Role::Picture,
                "picture".into(),
                (None, line(pal.muted, 0.75, Dash::Solid)),
            ),
            (Role::FigureHandle(red), "handle".into(), (None, None)),
            (Role::CameraHandle, "handle".into(), (None, None)),
            (Role::Handle, "handle".into(), (None, None)),
            (
                Role::Wall,
                "wall".into(),
                (None, line(fg, 0.75, Dash::Solid)),
            ),
            (
                Role::Door,
                "door".into(),
                (None, line(fg, 0.75, Dash::Solid)),
            ),
            (
                Role::Window,
                "window".into(),
                (None, line(fg, 0.75, Dash::Solid)),
            ),
            (
                Role::Object,
                "object".into(),
                (fill(pal.surface, 1.0), line(pal.muted, 0.75, Dash::Solid)),
            ),
            (
                Role::Note,
                "note".into(),
                (fill(fg, 0.15), line(fg, 0.75, Dash::Solid)),
            ),
            (
                Role::Frustum,
                "frustum".into(),
                (fill(yellow, 0.15), line(yellow, 0.75, Dash::Solid)),
            ),
            (
                Role::CameraPath {
                    dash: DrawDash::Solid,
                },
                "camera-path".into(),
                (None, line(yellow, 1.25, Dash::Solid)),
            ),
            (
                Role::CameraPath {
                    dash: DrawDash::Dashed,
                },
                "camera-path".into(),
                (None, line(yellow, 1.25, Dash::Dashed)),
            ),
            (
                Role::CameraPath {
                    dash: DrawDash::Dotted,
                },
                "camera-path".into(),
                (None, line(yellow, 1.25, Dash::Dotted)),
            ),
            (
                Role::LightBeam,
                "beam".into(),
                (fill(orange, 0.15), line(orange, 0.75, Dash::Solid)),
            ),
            (
                Role::Axis,
                "axis".into(),
                (None, line(orange, 1.5, Dash::Dashed)),
            ),
        ])
    }

    /// The solid shapes with a text-coloured outline, and the coloured roles.
    fn solid_cases(pal: &Palette) -> Result<Vec<Case>, ExportError> {
        let fg = pal.foreground;
        let (red, c_red) = (pal.semantic("red")?, FigureColor::Red);
        let yellow = pal.semantic("yellow")?;
        let orange = pal.semantic("orange")?;
        let outline = line(fg, 0.75, Dash::Solid);

        Ok(vec![
            (
                Role::Camera(None),
                "camera".into(),
                (fill(yellow, 1.0), outline),
            ),
            (
                Role::Camera(Some(c_red)),
                "camera red".into(),
                (fill(red, 1.0), outline),
            ),
            (Role::Light, "light".into(), (fill(orange, 1.0), outline)),
            (
                Role::North,
                "north".into(),
                (None, line(fg, 0.75, Dash::Solid)),
            ),
            (Role::SunRay, "sun-ray".into(), (fill(orange, 1.0), outline)),
            (
                Role::SunPatch,
                "sun-patch".into(),
                (fill(orange, 0.3), line(orange, 0.75, Dash::Solid)),
            ),
            (
                Role::GroupDot,
                "group-dot".into(),
                (fill(pal.paper, 1.0), outline),
            ),
            (
                Role::Figure(c_red),
                "figure red".into(),
                (fill(red, 1.0), outline),
            ),
            (
                Role::ArrowHead(c_red),
                "arrow-head red".into(),
                (fill(red, 1.0), line(red, 1.5, Dash::Solid)),
            ),
            (
                Role::FigurePath(c_red),
                "figure-path red".into(),
                (None, line(red, 1.25, Dash::Dotted)),
            ),
            (
                Role::Mark(c_red, Pose::Standing),
                "mark red".into(),
                (fill(red, 0.3), line(red, 1.25, Dash::Solid)),
            ),
        ])
    }

    fn drawing_cases(pal: &Palette) -> Result<Vec<Case>, ExportError> {
        let blue = pal.semantic("blue")?;
        let dashes = [
            (DrawDash::Solid, Dash::Solid),
            (DrawDash::Dashed, Dash::Dashed),
            (DrawDash::Dotted, Dash::Dotted),
        ];
        let fills = [
            (DrawFill::Outline, None),
            (DrawFill::Filled, fill(blue, 0.25)),
        ];
        let mut cases = Vec::new();

        for (draw_dash, dash) in dashes {
            for (draw_fill, tint) in fills {
                let role = Role::Drawing {
                    color: FigureColor::Blue,
                    dash: draw_dash,
                    fill: draw_fill,
                };

                cases.push((role, "drawing blue".into(), (tint, line(blue, 1.5, dash))));
            }
        }

        Ok(cases)
    }

    /// Class, fill (colour, opacity) and stroke (colour, width, dash) of every role, per theme.
    #[test]
    fn every_role_has_its_style() -> Result<(), ExportError> {
        for theme in [Theme::Light, Theme::Dark] {
            let pal = palette(theme)?;
            let mut cases = plain_cases(pal)?;
            cases.extend(solid_cases(pal)?);
            cases.extend(drawing_cases(pal)?);

            for (role, class, (want_fill, want_stroke)) in cases {
                let got = role_style(role, pal)?;

                assert_eq!(got.class, class, "{role:?}");
                assert_eq!(
                    got.fill.map(|f| (f.rgb, f.opacity)),
                    want_fill,
                    "{role:?} fill"
                );
                assert_eq!(
                    got.stroke.map(|s| (s.rgb, s.width_pt, s.dash)),
                    want_stroke,
                    "{role:?} stroke"
                );
            }
        }

        Ok(())
    }
}
