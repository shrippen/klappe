use crate::geometry::Point;
use serde::{Deserialize, Serialize};

/// A lamp (LH-50, LH-51).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Light {
    pub id: String,
    pub label: String,
    pub kind: LightKind,
    pub at: Point,
    pub facing_deg: f64,
    pub beam_deg: f64,
    pub color_temp_k: f64,
    pub power_w: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LightKind {
    Fresnel,
    LedPanel,
    Tube,
    Balloon,
    Reflector,
    Flag,
}

impl LightKind {
    /// Every lamp kind, in the order the tool bar offers.
    pub const ALL: [LightKind; 6] = [
        LightKind::Fresnel,
        LightKind::LedPanel,
        LightKind::Tube,
        LightKind::Balloon,
        LightKind::Reflector,
        LightKind::Flag,
    ];

    /// The name the file format uses, e.g. `led-panel`; also the end of the text key.
    pub fn name(self) -> &'static str {
        match self {
            LightKind::Fresnel => "fresnel",
            LightKind::LedPanel => "led-panel",
            LightKind::Tube => "tube",
            LightKind::Balloon => "balloon",
            LightKind::Reflector => "reflector",
            LightKind::Flag => "flag",
        }
    }

    /// Whether the colour temperature can be set: LEDs yes, a tungsten lamp is what it is,
    /// bounce and flag make no light of their own.
    pub fn tunable_color(self) -> bool {
        matches!(self, LightKind::LedPanel | LightKind::Tube)
    }

    /// Whether the lamp makes light of its own: bounce and flag only shape it.
    pub fn gives_light(self) -> bool {
        !matches!(self, LightKind::Reflector | LightKind::Flag)
    }

    /// The lamp kind `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }
}
