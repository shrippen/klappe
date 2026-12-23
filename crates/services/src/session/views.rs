//! What the session tells the surfaces about the project and the plan on view, ready to show:
//! the project lists, the tooltips and the set of the current scene.

use std::borrow::Cow;

use klappe_model::{
    BookState, CameraPresets, Character, Department, DrawingShape, ElementCategory, ElementStatus,
    FloorPlan, Location, LocationKind, Numbering, Orientation, Paper, Place, Scene, ScriptPaper,
    SetPlan, Version,
};
use klappe_script::{Element, SceneView};
use klappe_stellprobe::{
    aim_at, axis_pair, camera_at, horizontal_fov_deg, object_extent, opening_span, picture, set_at,
    wall_top, Cut, Eye, Picture, Source, CAMERA_REACH_M,
};

use super::{Layer, Session, Visibility};
use crate::library;
use crate::scene_location;
use crate::script_pages::layout_language;
use crate::views::{
    AxisChoice, CameraSpot, CharacterRow, ExportRow, Hint, LocationPlace, LocationRow, Overview,
    PaperRow, PlanRow, SceneRow, ScriptRow, StrandMark, SunTexts, VersionHead, ViewRow,
};
use crate::{ExportFormat, Language, Report, ReportFormat};

/// Tenths of a degree: the angle of view in a tooltip is shown to one decimal.
const FOV_STEPS_PER_DEG: f64 = 10.0;

/// What a group's head count is for a single person.
const NO_GROUP: u32 = 0;

/// One row of the scene list: the scene with its location and the counts of its markers.
fn scene_row(
    s: &Scene,
    (place, location): (Option<&Place>, Option<&Location>),
    line: Option<usize>,
    (number, length, synopsis): (String, String, String),
    strands: Vec<StrandMark>,
) -> SceneRow {
    SceneRow {
        id: s.id.clone(),
        number,
        own_number: s.number.clone(),
        heading: s.heading.clone(),
        in_book: s.state == BookState::InBook,
        plans: s.plans.len(),
        shots: s.plans.iter().map(|p| p.shots.len()).sum(),
        line,
        length,
        location: location.map(|l| l.id.clone()).unwrap_or_default(),
        location_name: location.map(|l| l.name.clone()).unwrap_or_default(),
        own_location: s.location.is_some(),
        place: place.map(|p| p.name.clone()).unwrap_or_default(),
        synopsis,
        strands,
        stamp: s.sheet.stamp.clone(),
        sun: SunTexts::of(s.sun),
    }
}

impl Session {
    /// The axis pair of the plan on view; `None` with fewer than two figures and no choice.
    pub fn axis_choice(&self) -> Option<AxisChoice> {
        let plan = self.plan()?;
        let (a, b) = axis_pair(plan)?;

        Some(AxisChoice {
            a: a.to_owned(),
            b: b.to_owned(),
            own: plan.axis.is_some(),
        })
    }

    /// The location the plan on view is drawn on (DB-51).
    pub(crate) fn plan_location(&self) -> Option<&Location> {
        self.project().location(&self.plan()?.location)
    }

    /// Whether the scene's set has a background image.
    pub fn has_background(&self) -> bool {
        self.plan_location()
            .is_some_and(|l| l.set.background.is_some())
    }

    /// The text of the note `id` on the scene's set.
    pub fn note_text(&self, id: &str) -> Option<String> {
        let set = &self.plan_location()?.set;
        let labels = self.plan().map_or(&[][..], |p| p.labels.as_slice());

        Some(
            set.notes
                .iter()
                .chain(labels)
                .find(|n| n.id == id)?
                .text
                .clone(),
        )
    }

    /// The first synopsis the book has in the scene that the entry at `entry` is.
    pub(super) fn synopsis_of(&self, scenes: &[SceneView], entry: usize) -> String {
        let Some(scene) = self.book_scene_of(entry).and_then(|n| scenes.get(n)) else {
            return String::new();
        };

        // A section ends the scene's own text: its synopsis is the section's.
        scene
            .elements
            .iter()
            .take_while(|e| !matches!(e, Element::Section { .. }))
            .find_map(|e| match e {
                Element::Synopsis(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The rows of the scene list; `places` and `shot` hold each scene's scripted and
    /// shooting location.
    fn scene_rows(&self, places: &[Option<&Place>], shot: &[Option<&Location>]) -> Vec<SceneRow> {
        let scenes = self.project().scenes.iter().zip(self.heading_lines());
        let book = self.script.scenes();
        let numbers = self.printed_numbers();

        scenes
            .enumerate()
            .map(|(i, (s, line))| {
                let info = (
                    numbers.of(s),
                    self.scene_length(&s.id),
                    self.synopsis_of(&book, i),
                );

                scene_row(
                    s,
                    (places[i], shot[i]),
                    line,
                    info,
                    self.strand_marks(&s.sheet),
                )
            })
            .collect()
    }

    /// The row of location `l`; `shot` holds each scene's shooting location.
    fn location_row(&self, l: &Location, shot: &[Option<&Location>]) -> LocationRow {
        LocationRow {
            id: l.id.clone(),
            name: l.name.clone(),
            venue: l.set.venue,
            width_m: l.set.width_m,
            depth_m: l.set.depth_m,
            wall_height_m: l.set.wall_height_m,
            latitude: l.site.map(|s| s.latitude_deg),
            longitude: l.site.map(|s| s.longitude_deg),
            north: l.site.map_or(0.0, |s| s.north_deg),
            scenes: scene_location::scenes_using(self.project(), shot, &l.id),
            kind: l.profile.kind.map(LocationKind::name),
            address: l.profile.address.clone(),
            description: l.profile.description.clone(),
            contact: l.profile.contact.clone().unwrap_or_default(),
            photos: l.photos.clone(),
            blocked: l.blocked.clone(),
            places: self
                .places
                .iter()
                .filter(|p| p.location.as_deref() == Some(l.id.as_str()))
                .map(|p| LocationPlace {
                    id: p.id.clone(),
                    name: p.name.clone(),
                })
                .collect(),
        }
    }

    /// `overview` with the layout language in effect: the project's, else `language`, the
    /// window's.
    pub fn overview_in(&self, language: Language) -> Overview {
        let mut overview = self.overview();
        overview.script.language = layout_language(&self.project().script, language).name();

        overview
    }

    /// The screenplay's setup as the project form shows it.
    fn script_row(&self) -> ScriptRow {
        ScriptRow {
            locked_pages: self.page_lock_id().is_some(),
            autocorrect: self.project.autocorrect,
            ..ScriptRow::from(&self.project.script)
        }
    }

    /// The lists of the project view.
    pub fn overview(&self) -> Overview {
        let project = self.project();
        let (places, shot) = self.shot_scenes();
        let scenes = self.scene_rows(&places, &shot);
        let locations = project
            .locations
            .iter()
            .map(|l| self.location_row(l, &shot));
        let plans = self
            .scene()
            .map(|s| s.plans.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|p| PlanRow {
                id: p.id.clone(),
                name: p.name.clone(),
                shots: p.shots.len(),
            });

        Overview {
            scenes,
            locations: locations.collect(),
            characters: project.characters.iter().map(character_row).collect(),
            places: self.place_rows(&places),
            elsewhere: self.plan_elsewhere(),
            not_shot: self.not_shot(),
            not_figures: project.not_figures.clone(),
            plans: plans.collect(),
            plan: self.plan().map(|p| p.id.clone()).unwrap_or_default(),
            numbering: project.numbering.name(),
            numberings: Numbering::ALL.map(Numbering::name).into(),
            paper_size: project.paper.size.name(),
            paper_orientation: project.paper.orientation.name(),
            papers: Paper::ALL
                .map(|p| PaperRow {
                    id: p.name(),
                    label: p.label(),
                })
                .into(),
            orientations: Orientation::ALL.map(Orientation::name).into(),
            formats: ExportFormat::ALL
                .map(|f| ExportRow {
                    id: f.name(),
                    paper: f.needs_paper(),
                    video: f.asks_video(),
                    extension: f.extension(),
                })
                .into(),
            video: crate::video_options::video_choices(),
            reports_ready: self.reports_ready(),
            report_formats: ReportFormat::ALL.map(ReportFormat::name).into(),
            views: self
                .saved_views()
                .iter()
                .map(|v| ViewRow {
                    id: v.id.clone(),
                    name: v.name.clone(),
                })
                .collect(),
            elements: self.element_rows(),
            looks: self.look_rows(),
            element_categories: ElementCategory::ALL.map(ElementCategory::name).into(),
            element_statuses: ElementStatus::ALL.map(ElementStatus::name).into(),
            sheet: self.sheet_view(&shot),
            persons: self.listed_person_rows(),
            groups: self.agency_rows(),
            departments: Department::ALL.map(Department::name).into(),
            castings: self.casting_rows(),
            numbers_locked: project.team.numbers_locked,
            script: self.script_row(),
            format_checks: project.format_checks,
            strands: self.strand_rows(),
            words: project.words.clone(),
            script_papers: ScriptPaper::ALL.map(ScriptPaper::name).into(),
            script_versions: self.versions().iter().map(version_head).collect(),
        }
    }

    /// The names of the reports that can be written now.
    fn reports_ready(&self) -> Vec<&'static str> {
        let versions = self.versions().len();
        let days = self.report_days();

        Report::ALL
            .into_iter()
            .filter(|r| r.possible(versions, days))
            .map(Report::name)
            .collect()
    }

    /// What a camera sees at the playhead as pixels, `width_px` wide (LH-36, LH-99): that of
    /// the selected shot, else `fallback` (the camera picked on the plan). Covering is right
    /// per pixel, roles instead of colours. `None` without a camera, or one without marks.
    pub fn camera_picture(&self, fallback: Option<&str>, width_px: usize) -> Option<Picture> {
        let camera = self.shot_camera(fallback)?;

        self.picture_through(camera, self.time_s, width_px)
    }

    /// What camera `id` sees at the playhead, `width_px` wide, for the small picture beside its
    /// body on the plan (LH-113); `None` for a camera without marks or one that is not there.
    pub fn camera_picture_of(&self, id: &str, width_px: usize) -> Option<Picture> {
        self.plan()?.camera(id)?;

        self.picture_through(id.to_owned(), self.time_s, width_px)
    }

    /// What the camera of shot `id` sees when the shot starts, `width_px` wide, for the shot's
    /// tile (LH-36); `None` for an unknown shot, a camera that is gone or one without marks.
    pub fn shot_picture(&self, id: &str, width_px: usize) -> Option<Picture> {
        let shot = self.plan()?.shots.iter().find(|s| s.id == id)?;

        self.picture_through(shot.camera.clone(), shot.from_s, width_px)
    }

    /// The cameras whose body shows on the plan now (layer and track not hidden) and where it
    /// stands at the playhead (LH-113).
    pub fn camera_spots(&self) -> Vec<CameraSpot> {
        let Some(plan) = self.plan() else {
            return Vec::new();
        };
        if self.layer(Layer::Cameras) == Visibility::Hidden {
            return Vec::new();
        }

        plan.cameras
            .iter()
            .filter(|c| !self.plan_view.track_hidden(&c.id))
            .filter_map(|c| {
                let place = camera_at(c, self.time_s)?;

                Some(CameraSpot {
                    id: c.id.clone(),
                    x_m: place.at.x_m,
                    y_m: place.at.y_m,
                    facing_deg: place.facing_deg,
                    aspect: c.aspect,
                    label: c.label.clone(),
                    reach_m: CAMERA_REACH_M,
                    color: plan
                        .camera_color(&c.id)
                        .map(|color| color.name().to_owned())
                        .unwrap_or_default(),
                    shot: self.shot_number_now(plan, &c.id),
                })
            })
            .collect()
    }

    /// The number of camera `id`'s shot at the playhead (the end belongs to the next shot), else
    /// of the selected shot if it is this camera's; empty for none.
    fn shot_number_now(&self, plan: &FloorPlan, id: &str) -> String {
        let of_camera = || plan.shots.iter().filter(|s| s.camera == id);
        let now = of_camera().find(|s| s.from_s <= self.time_s && self.time_s < s.to_s);
        let selected = of_camera().find(|s| Some(s.id.as_str()) == self.selected_shot());

        now.or(selected)
            .map(|s| s.number.clone())
            .unwrap_or_default()
    }

    /// What camera `camera` sees at `t_s`, `width_px` wide.
    pub(super) fn picture_through(
        &self,
        camera: String,
        t_s: f64,
        width_px: usize,
    ) -> Option<Picture> {
        let plan = self.plan()?;
        let location = self.plan_location()?;
        let eye = Eye::Shot {
            camera,
            t_s,
            aspect: None,
        };

        let forms = library::forms_of(&self.project.library, &location.set);

        picture(
            &self.project,
            &location.set,
            plan,
            &forms,
            &eye,
            width_px,
            Cut::Off,
        )
    }

    /// The camera a view through a camera takes: that of the selected shot, else `fallback`.
    pub(super) fn shot_camera(&self, fallback: Option<&str>) -> Option<String> {
        let plan = self.plan()?;
        let of_shot = self
            .selected_shot()
            .and_then(|id| plan.shots.iter().find(|shot| shot.id == id))
            .map(|shot| shot.camera.as_str());

        of_shot.or(fallback).map(str::to_owned)
    }

    /// The tooltip of camera `id`; `None` without such a camera.
    pub fn camera_hint(&self, id: &str) -> Option<Hint> {
        let plan = self.plan()?;
        let c = plan.camera(id)?;
        let shots: Vec<&str> = plan
            .shots
            .iter()
            .filter(|shot| shot.camera == id)
            .map(|shot| shot.number.as_str())
            .collect();
        let follows = c
            .follows
            .as_deref()
            .and_then(|character| self.project().character(character))
            .map(|character| character.title())
            .unwrap_or_default();
        let lens_mm = self.lens_now_mm(id).unwrap_or(c.lens_mm);
        let fov_deg = horizontal_fov_deg(c.sensor, lens_mm);
        // On the way the rig of the mark the camera runs to, else that of the mark it is at.
        let travelling = c
            .marks
            .windows(2)
            .find(|pair| (pair[0].at_s + pair[0].hold_s..pair[1].at_s).contains(&self.time_s))
            .map(|pair| pair[1].rig);
        let rig = travelling
            .or_else(|| {
                self.mark_info(&Source::Camera(id.to_owned()))
                    .filter(|info| info.has_way)
                    .and_then(|info| info.rig)
            })
            .map(|rig| rig.name().to_owned())
            .unwrap_or_default();

        Some(Hint::Camera {
            label: c.label.clone(),
            lens_mm,
            own_lens_mm: c.lens_mm,
            sensor_mm: c.sensor.width_mm(),
            aspect: c.aspect,
            body: body_id(self.camera_presets(), c.sensor.width_mm()).to_owned(),
            fov_deg: (fov_deg * FOV_STEPS_PER_DEG).round() / FOV_STEPS_PER_DEG,
            rig,
            height_m: aim_at(c, self.time_s).map_or(0.0, |(height_m, _)| height_m),
            shots: shots.join(", "),
            follows,
            color: plan
                .camera_color(id)
                .map(|color| color.name().to_owned())
                .unwrap_or_default(),
            own_color: c.color.is_some(),
        })
    }

    /// The tooltip of character `id`'s figure; `index` is the mark, 0-based, if any.
    pub fn figure_hint(&self, id: &str, index: Option<usize>) -> Hint {
        let (name, index, at_s) = self.figure_facts(id, index);

        Hint::Figure { name, index, at_s }
    }

    /// The tooltip of mark `index` (0-based) of character `id`.
    pub fn mark_hint(&self, id: &str, index: Option<usize>) -> Hint {
        let (name, at, at_s) = self.figure_facts(id, index);
        let mark = index.and_then(|i| self.plan()?.figure(id)?.marks.get(i));

        Hint::Mark {
            name,
            index: at,
            at_s,
            arrival: mark.map_or("", |m| m.arrival.name()).to_owned(),
            departure: mark.map_or("", |m| m.departure.name()).to_owned(),
            pose: mark.map_or("", |m| m.pose.name()).to_owned(),
            carrier: String::new(),
        }
    }

    /// The tooltip of mark `index` of the way of set object `id` (LH-24), like a figure's
    /// mark: the object's name, the mark's number and time, and who carries the object from
    /// there; `None` without such a mark.
    pub fn object_mark_hint(&self, id: &str, index: usize) -> Option<Hint> {
        let mark = self.plan()?.object_track(id)?.marks.get(index)?;
        let object = self
            .plan_location()?
            .set
            .objects
            .iter()
            .find(|o| o.id == id)?;
        let carrier = mark
            .carried_by
            .as_deref()
            .and_then(|c| self.project().character(c))
            .map(|c| c.title())
            .unwrap_or_default();

        Some(Hint::Mark {
            name: object.label.clone(),
            index: Some(index + 1),
            at_s: Some(mark.at_s),
            arrival: String::new(),
            departure: String::new(),
            pose: String::new(),
            carrier,
        })
    }

    /// The tooltip of light `id`; `None` without such a light.
    pub fn light_hint(&self, id: &str) -> Option<Hint> {
        let l = self.plan()?.lights.iter().find(|l| l.id == id)?;

        Some(Hint::Light {
            label: l.label.clone(),
            light_kind: l.kind.name().to_owned(),
            facing_deg: l.facing_deg,
            beam_deg: l.beam_deg,
            tunable: l.kind.tunable_color(),
            gives_light: l.kind.gives_light(),
            temp_k: l.color_temp_k,
            power_w: l.power_w,
        })
    }

    /// The scene's set with its moving objects where they stand at the playhead (LH-24).
    pub(super) fn set_now(&self) -> Option<Cow<'_, SetPlan>> {
        Some(set_at(
            &self.plan_location()?.set,
            self.plan()?,
            self.time_s,
        ))
    }

    /// How many objects of the scene's set have no height yet (LH-93).
    pub fn missing_heights(&self) -> usize {
        let Some(location) = self.plan_location() else {
            return 0;
        };

        location
            .set
            .objects
            .iter()
            .filter(|o| o.height_m.is_none())
            .count()
    }

    /// The next object without a height after object `after`, in the set's order and
    /// round again (LH-93); the first one without `after` or when it is gone. `None` when
    /// all have a height. The object `after` itself comes last.
    pub fn next_missing_height(&self, after: Option<&str>) -> Option<String> {
        let objects = &self.plan_location()?.set.objects;
        let count = objects.len();
        let last = after
            .and_then(|id| objects.iter().position(|o| o.id == id))
            .unwrap_or(count.checked_sub(1)?);

        (1..=count)
            .map(|step| &objects[(last + step) % count])
            .find(|o| o.height_m.is_none())
            .map(|o| o.id.clone())
    }

    /// How tall `source` stands now, in metres: an object's extent (what it is shown as without
    /// a height of its own), a wall's top (LH-95). `None` for any other source.
    pub fn height_of(&self, source: &Source) -> Option<f64> {
        let set = &*self.set_now()?;

        match source {
            Source::Object(id) => {
                let index = set.objects.iter().position(|o| o.id == *id)?;
                let (base_m, top_m) = object_extent(set, index);

                Some(top_m - base_m)
            }
            Source::Wall(index) => Some(wall_top(set, set.walls.get(*index)?)),
            _ => None,
        }
    }

    /// The tooltip of object `id` on the scene's set; `None` without such an object.
    pub fn object_hint(&self, id: &str) -> Option<Hint> {
        let set = &*self.set_now()?;
        let index = set.objects.iter().position(|o| o.id == id)?;
        let o = &set.objects[index];

        Some(Hint::Object {
            label: o.label.clone(),
            library: o.kind.clone(),
            width_m: o.width_m,
            depth_m: o.depth_m,
            height_m: o.height_m,
            base_m: object_extent(set, index).0,
            base_default: o.base_m.is_none(),
            mirrored: o.mirrored,
        })
    }

    /// The card of the set's wall `index` (LH-90); `None` without such a wall.
    pub fn wall_hint(&self, index: usize) -> Option<Hint> {
        let set = &self.plan_location()?.set;
        let wall = set.walls.get(index)?;

        Some(Hint::Wall {
            height_m: wall_top(set, wall),
            height_default: wall.height_m.is_none(),
        })
    }

    /// The tooltip and card of opening `index` of the set's wall `wall` (LH-10); `None`
    /// without such an opening.
    pub fn opening_hint(&self, wall: usize, index: usize) -> Option<Hint> {
        let set = &self.plan_location()?.set;
        let o = set.walls.get(wall)?.openings.get(index)?;

        let (sill_m, head_m) = opening_span(o);

        Some(Hint::Opening {
            opening: o.kind,
            width_m: o.width_m,
            sill_m,
            head_m,
            sill_default: o.sill_m.is_none(),
            head_default: o.head_m.is_none(),
            side: o.side,
            hinge: o.hinge,
        })
    }

    /// What the style card of drawing `id` shows; `None` without such a drawing.
    pub fn drawing_hint(&self, id: &str) -> Option<Hint> {
        let d = self.plan()?.drawings.iter().find(|d| d.id == id)?;

        Some(Hint::Drawing {
            color: d.color,
            dash: d.dash,
            fill: d.fill,
            closed: !matches!(
                d.shape,
                DrawingShape::Line { .. } | DrawingShape::Arrow { .. }
            ),
        })
    }

    /// The tooltip of note `id`; empty text for an unknown note.
    pub fn note_hint(&self, id: &str) -> Hint {
        let notes = self.plan_location().map(|l| l.set.notes.as_slice());
        let labels = self.plan().map_or(&[][..], |p| p.labels.as_slice());
        let bound = notes
            .unwrap_or_default()
            .iter()
            .chain(labels)
            .any(|n| n.id == id && n.bound.is_some());

        Hint::Note {
            text: self.note_text(id).unwrap_or_default(),
            bound,
        }
    }

    /// The tooltip of image `id`; `None` for an unknown image.
    pub fn image_hint(&self, id: &str) -> Option<Hint> {
        let set = &self.plan_location()?.set;
        let image = set.images.iter().find(|i| i.id == id)?;

        Some(Hint::Image {
            file: image.file.clone(),
            opacity: image.opacity,
        })
    }

    /// Name, 1-based index and time of a figure's mark.
    fn figure_facts(&self, id: &str, index: Option<usize>) -> (String, Option<usize>, Option<f64>) {
        let name = self
            .project()
            .character(id)
            .map(|c| c.title())
            .unwrap_or_default();
        let at_s = index
            .and_then(|i| self.plan()?.figure(id)?.marks.get(i))
            .map(|m| m.at_s);

        (name, index.map(|i| i + 1), at_s)
    }
}

/// The id of the body whose sensor is `width_mm` wide, else empty: a sensor of another width
/// is a custom one.
fn body_id(presets: &CameraPresets, width_mm: f64) -> &str {
    let body = presets.bodies.iter().find(|b| b.width_mm == width_mm);

    body.map(|b| b.id.as_str()).unwrap_or_default()
}

/// A character as the project view lists it.
fn character_row(c: &Character) -> CharacterRow {
    CharacterRow {
        id: c.id.clone(),
        name: c.name.clone(),
        short: c.short.clone(),
        color: c.color.name(),
        group: c.group.unwrap_or(NO_GROUP),
        size_m: c.size_m,
        aliases: c.aliases.clone(),
        profile: c.profile.clone(),
    }
}

fn version_head(version: &Version) -> VersionHead {
    VersionHead {
        id: version.id.clone(),
        name: version.name.clone(),
        date: version.date.clone(),
        color: version.color,
    }
}
