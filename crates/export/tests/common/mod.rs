//! The fixture the printing tests share: a project, a set, a plan with its display list, the
//! page and texts, and readers of SVG lines.
#![allow(clippy::unwrap_used, dead_code)]

use klappe_export::{LampTexts, Orientation, Page, Paper, ShotTexts, Texts};
use klappe_model::{
    Arrival, Camera, CameraMark, Character, Departure, FigureColor, FigureTrack, FloorPlan, Light,
    LightKind, Mark, ObjectShape, Point, Pose, Project, Sensor, SetObject, SetPlan, Wall,
};
use klappe_stellprobe::{render, DisplayList};

pub const TITLE: &str = "Szene 12 · Sängersaal · Plan A";
pub const FRAME_TOLERANCE: f64 = 0.01;

pub fn project() -> Project {
    let mut p = Project::new("Test");
    p.characters = vec![Character {
        id: "e".into(),
        name: "Elisabeth".into(),
        short: "E".into(),
        color: FigureColor::Purple,
        group: None,
        size_m: None,
        aliases: Vec::new(),
        profile: Default::default(),
    }];
    p
}

pub fn set() -> SetPlan {
    SetPlan {
        width_m: 20.0,
        depth_m: 13.0,
        walls: vec![Wall::new(Point::new(0.0, 0.0), Point::new(20.0, 0.0), 0.2)],
        objects: vec![SetObject {
            id: "t".into(),
            kind: "table".into(),
            label: "Tisch".into(),
            at: Point::new(10.0, 8.0),
            width_m: 2.0,
            depth_m: 1.0,
            rotation_deg: 0.0,
            shape: ObjectShape::Rect,
            height_m: None,
            base_m: None,
            mirrored: false,
            element: None,
        }],
        background: None,
        notes: Vec::new(),
        ..Default::default()
    }
}

pub fn mark(at_s: f64, x: f64, y: f64) -> Mark {
    Mark {
        at_s,
        at: Point::new(x, y),
        pose: Pose::Standing,
        hold_s: 0.0,
        via: Vec::new(),
        curve: Default::default(),
        arrival: Arrival::Walk,
        departure: Departure::Stay,
    }
}

pub fn plan() -> FloorPlan {
    let mut p = FloorPlan::new("a", "Plan A");
    p.figures = vec![
        FigureTrack {
            character: "e".into(),
            gaze: Vec::new(),
            marks: vec![mark(0.0, 2.0, 6.0), mark(8.0, 7.0, 6.0)],
        },
        FigureTrack {
            character: "e".into(),
            gaze: Vec::new(),
            marks: vec![mark(0.0, 12.0, 6.0)],
        },
    ];
    p.cameras = vec![Camera {
        id: "a".into(),
        label: "A".into(),
        sensor: Sensor::Super35,
        lens_mm: 35.0,
        aspect: 2.39,
        marks: vec![CameraMark {
            at_s: 0.0,
            at: Point::new(8.0, 12.0),
            facing_deg: -90.0,
            height_m: 1.6,
            tilt_deg: 0.0,
            hold_s: 0.0,
            via: Vec::new(),
            curve: Default::default(),
            rig: Default::default(),
            lens_mm: None,
        }],
        follows: None,
        color: None,
    }];
    p.lights = vec![Light {
        id: "l1".into(),
        label: "L1".into(),
        kind: LightKind::LedPanel,
        at: Point::new(18.0, 2.0),
        facing_deg: 135.0,
        beam_deg: 60.0,
        color_temp_k: 5600.0,
        power_w: 200.0,
    }];
    p
}

pub fn list() -> DisplayList {
    render(&project(), &set(), &plan(), 0.0, &|_| None)
}

pub fn german() -> Texts {
    Texts {
        figure: "Figur".into(),
        camera: "Kamera".into(),
        light: "Licht".into(),
        axis: "Achse".into(),
        path: "Weg".into(),
        mark: "Mark".into(),
        arrival: "Arrival".into(),
        departure: "Departure".into(),
        drawing: Default::default(),
        unit: "m".into(),
        decimal_separator: ',',
        poses: Default::default(),
        shots: ShotTexts::default(),
        lamps: LampTexts::default(),
    }
}

pub fn page() -> Page {
    Page::new(Paper::A4, Orientation::Landscape, TITLE, german())
}

pub fn lines_with<'a>(svg: &'a str, class: &str) -> Vec<&'a str> {
    let needle = format!("class=\"{class}\"");
    svg.lines().filter(|l| l.contains(&needle)).collect()
}

pub fn attr(line: &str, name: &str) -> f64 {
    let start = line.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
    let rest = &line[start..];

    rest[..rest.find('"').unwrap()].parse().unwrap()
}

/// What a legend symbol looks like apart from colour and place.
pub fn signature(line: &str) -> String {
    let tag = line[1..].split(' ').next().unwrap_or_default();
    let points = line.split(" points=\"").nth(1).map_or(0, |p| {
        p.split('"').next().unwrap_or_default().split(' ').count()
    });
    let has = |name: &str| line.contains(name);

    format!(
        "{tag} r={} points={points} dash=[{}] opacity={} filled={}",
        if has(" r=\"") { attr(line, "r") } else { 0.0 },
        line.split(" stroke-dasharray=\"")
            .nth(1)
            .map_or("solid", |d| d.split('"').next().unwrap_or_default()),
        has("fill-opacity"),
        !has("fill=\"none\""),
    )
}
