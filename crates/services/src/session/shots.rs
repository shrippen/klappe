use std::path::{Path, PathBuf};

use klappe_model::{AxisPair, Camera, FloorPlan, Movement, Shot};
use klappe_stellprobe::{
    axis_jumps, movement_in, ordered_shots, rig_in, seen_at_start, setup_choices, setup_target,
    shot_lens, AxisJump, ShotOrder,
};

use super::export::VIEW_WIDTH_PX;
use super::{Layer, Lock, Session};
use crate::edit::{self, ShotEdit, ShotField};
use crate::error::ServiceError;
use crate::field::Field;
use crate::shot_edit;
use crate::vfx;
use crate::views::{SetupOption, ShotFigure, ShotRow, FALLBACK_ASPECT};

/// The file name of a shot's still starts with this, then the shot's id.
const STILL_PREFIX: &str = "standbild-";
const AGAINST_SEPARATOR: &str = ", ";

/// The numbers of the shots `jump` is against, as "12.1, 12.2".
fn against_numbers(plan: &FloorPlan, jump: &AxisJump) -> String {
    let numbers: Vec<&str> = jump
        .against
        .iter()
        .filter_map(|id| plan.shots.iter().find(|s| s.id == *id))
        .map(|s| s.number.as_str())
        .collect();

    numbers.join(AGAINST_SEPARATOR)
}

impl Session {
    pub fn selected_shot(&self) -> Option<&str> {
        self.selected_shot.as_deref()
    }

    /// Selects a shot and moves the playhead to its start (LH-73).
    pub fn select_shot(&mut self, id: &str) -> Result<(), ServiceError> {
        let shot = self
            .plan()
            .and_then(|p| p.shots.iter().find(|s| s.id == id))
            .ok_or_else(|| ServiceError::NoShot(id.to_owned()))?;

        self.time_s = shot.from_s;
        self.selected_shot = Some(id.to_owned());
        Ok(())
    }

    /// The shot list of the current plan, in cut order.
    pub fn shots(&self) -> Vec<ShotRow> {
        self.shots_in(ShotOrder::Cut)
    }

    /// The shot list of the current plan in `order`; `setup` counts the same in both.
    pub fn shots_in(&self, order: ShotOrder) -> Vec<ShotRow> {
        let Some(plan) = self.plan() else {
            return Vec::new();
        };
        let jumps = axis_jumps(plan);
        let known: Vec<String> = vfx::points(&self.project)
            .into_iter()
            .map(|p| p.id)
            .collect();

        ordered_shots(plan, order)
            .into_iter()
            .map(|(setup, shot)| {
                let camera = plan.camera(&shot.camera);
                let jump = jumps.iter().find(|j| j.shot == shot.id);
                let lens = camera.map(|c| shot_lens(c, shot));
                // What the list lacks has no effect (FORMAT.md).
                let needs: Vec<String> = shot
                    .vfx
                    .needs
                    .iter()
                    .filter(|n| known.contains(n))
                    .cloned()
                    .collect();
                ShotRow {
                    id: shot.id.clone(),
                    number: shot.number.clone(),
                    is_version: !shot_edit::is_base(plan, shot),
                    camera: shot.camera.clone(),
                    camera_color: plan
                        .camera_color(&shot.camera)
                        .map(|c| c.name().to_owned())
                        .unwrap_or_default(),
                    short_name: shot.short_name.clone(),
                    image: shot.image.clone().unwrap_or_default(),
                    camera_label: camera.map(|c| c.label.clone()).unwrap_or_default(),
                    aspect: camera.map_or(FALLBACK_ASPECT, |c| c.aspect),
                    follows: camera.and_then(|c| c.follows.clone()).unwrap_or_default(),
                    size: shot.size.name().to_owned(),
                    angle: shot.angle.name().to_owned(),
                    movement: shot.movement.name().to_owned(),
                    movement_hint: movement_hint(camera, shot),
                    lens_mm: lens.map_or(shot.lens_mm.unwrap_or(0.0), |l| {
                        l.span_mm().map_or(l.from_mm, |(min_mm, _)| min_mm)
                    }),
                    lens_to_mm: lens.and_then(|l| l.span_mm()).map(|(_, max_mm)| max_mm),
                    lens_from_marks: lens.is_some_and(|l| l.from_marks),
                    own_lens_mm: shot.lens_mm,
                    from_s: shot.from_s,
                    to_s: shot.to_s,
                    description: shot.description.clone(),
                    props: shot.props.clone(),
                    gear: shot.gear.clone(),
                    crew: shot.crew.clone(),
                    note: shot.note.clone(),
                    vfx_effect: shot.vfx.effect.clone(),
                    vfx_needs: needs.clone(),
                    vfx_done: shot
                        .vfx
                        .done
                        .iter()
                        .filter(|d| needs.contains(d))
                        .cloned()
                        .collect(),
                    axis_jump: jump.is_some(),
                    axis_against: jump.map(|j| against_numbers(plan, j)).unwrap_or_default(),
                    rig: camera
                        .and_then(|c| rig_in(c, shot))
                        .map(|r| r.name().to_owned())
                        .unwrap_or_default(),
                    figures: camera.map_or_else(Vec::new, |c| self.figures_seen(plan, c, shot)),
                    setup,
                    setup_of: shot.setup_of.clone().unwrap_or_default(),
                    setup_lost: shot.setup_of.is_some() && setup_target(plan, shot).is_none(),
                }
            })
            .collect()
    }

    /// The figures `camera` has in its frame at the start of `shot`, by name and colour.
    fn figures_seen(&self, plan: &FloorPlan, camera: &Camera, shot: &Shot) -> Vec<ShotFigure> {
        seen_at_start(camera, shot, &plan.figures)
            .into_iter()
            .filter_map(|id| self.project.character(id))
            .map(|c| ShotFigure {
                name: c.title(),
                color: c.color.name().to_owned(),
            })
            .collect()
    }

    /// The setups shot `id` can be assigned to (LH-77), counted without that shot.
    pub fn setup_options(&self, id: &str) -> Vec<SetupOption> {
        let Some(plan) = self.plan() else {
            return Vec::new();
        };

        setup_choices(plan, id)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Changes one field of a shot; undoable (LH-06). Refused while the camera layer is
    /// locked, for the fields the plan draws (`ShotField::edit_kind`).
    pub fn edit_shot(
        &mut self,
        id: &str,
        field: ShotField,
        value: &str,
    ) -> Result<(), ServiceError> {
        self.shot_step(field.edit_kind(), "EditShot", |plan| {
            if field == ShotField::Setup {
                shot_edit::check_setup(plan, id, value)?;
            }
            if field == ShotField::Camera {
                shot_edit::check_camera(plan, id)?;
            }
            let shot = shot_edit::shot_mut(&mut plan.shots, id)?;

            edit::apply(shot, &plan.cameras, field, value)?;
            shot_edit::follow_camera(plan, id);
            Ok(())
        })
    }

    /// Gives shot `id` the storyboard picture `file` (PNG or JPEG), copied into the project's
    /// `bilder/`, or takes it away with `None`; undoable (LH-74). The copy stays in `bilder/`,
    /// it is the user's file. Shot-list data, so free while the camera layer is locked.
    pub fn set_shot_image(&mut self, id: &str, file: Option<&Path>) -> Result<(), ServiceError> {
        let image = match file {
            Some(file) => Some(klappe_store::add_image(&self.dir, file)?),
            None => None,
        };

        self.assign_image(id, image, "ShotImage")
    }

    /// Makes what the camera of shot `id` sees a still in `bilder/` (`standbild-<id>.png`, as
    /// wide as the camera view's PNG) and its storyboard picture; one undo step (LH-75). The
    /// time is the playhead if it lies within the shot, else the shot's start. Undo takes the
    /// reference away; the file stays, like a replaced picture of `set_shot_image`. Refused
    /// for a camera that sees nothing; free while the camera layer is locked, like the picture.
    pub fn shot_still(&mut self, id: &str) -> Result<(), ServiceError> {
        let shot = self
            .plan()
            .and_then(|p| p.shots.iter().find(|s| s.id == id))
            .ok_or_else(|| ServiceError::NoShot(id.to_owned()))?;
        let within = (shot.from_s..=shot.to_s).contains(&self.time_s);
        let t_s = if within { self.time_s } else { shot.from_s };
        let picture = self
            .picture_through(shot.camera.clone(), t_s, VIEW_WIDTH_PX as usize)
            .ok_or(ServiceError::NoPicture)?;

        let bytes = self.picture_bytes(&picture)?;
        let name = format!("{STILL_PREFIX}{id}.png");
        let image = klappe_store::add_image_bytes(&self.dir, &name, &bytes)?;

        self.assign_image(id, Some(image), "ShotStill")
    }

    /// Sets (or clears) the storyboard picture of shot `id` as one undo step named `step`.
    fn assign_image(
        &mut self,
        id: &str,
        image: Option<String>,
        step: &'static str,
    ) -> Result<(), ServiceError> {
        self.shot_step(ShotEdit::List, step, |plan| {
            shot_edit::shot_mut(&mut plan.shots, id)?.image = image;
            Ok(())
        })
    }

    /// The path of a picture file of the project (`bilder/…`, as `ShotRow::image`); `None` for
    /// a name that is not one, so nothing outside the project is shown.
    pub fn image_file(&self, file: &str) -> Option<PathBuf> {
        klappe_store::is_image_path(file).then(|| self.dir.join(file))
    }

    /// Whether `add_shot_named(camera, ..)` would be refused, so the dialog that asks for the
    /// names can say so before it opens.
    pub fn can_add_shot(&self, camera: Option<&str>) -> Result<(), ServiceError> {
        self.check_shot_lock(ShotEdit::Plan)?;
        self.camera_for_shot(camera).map(drop)
    }

    /// Adds a shot at the playhead and selects it; undoable. Its camera is `camera`, else the
    /// selected shot's, else the first (LH-70). Refused while the camera layer is locked: a
    /// shot belongs to its camera. The shot has the short name and description given, all in
    /// one undo step.
    pub fn add_shot_named(
        &mut self,
        camera: Option<&str>,
        short_name: &str,
        description: &str,
    ) -> Result<String, ServiceError> {
        // Asked inside the step, so a locked layer is reported first.
        let camera = self.camera_for_shot(camera);
        let scene = self.scene_number();
        let numbering = self.project.numbering;
        let at_s = self.time_s;
        let mut id = String::new();

        self.shot_step(ShotEdit::Plan, "AddShot", |plan| {
            id = shot_edit::add(plan, numbering, &scene, &camera?, at_s);
            let shot = shot_edit::shot_mut(&mut plan.shots, &id)?;
            shot.short_name = short_name.to_owned();
            shot.description = description.to_owned();
            Ok(())
        })?;
        self.selected_shot = Some(id.clone());
        Ok(id)
    }

    /// Copies a shot with a new number and selects the copy; undoable. A copy is how one
    /// setup yields several shots (LH-70).
    pub fn copy_shot(&mut self, id: &str) -> Result<String, ServiceError> {
        let scene = self.scene_number();
        let numbering = self.project.numbering;
        let mut copy = String::new();

        self.shot_step(ShotEdit::Plan, "CopyShot", |plan| {
            copy = shot_edit::copy(plan, numbering, &scene, id)?;
            Ok(())
        })?;
        self.selected_shot = Some(copy.clone());
        Ok(copy)
    }

    /// Copies a shot as the next version of its number (12.3 to 12.3A) and selects the copy;
    /// undoable (LH-76).
    pub fn version_shot(&mut self, id: &str) -> Result<String, ServiceError> {
        let scene = self.scene_number();
        let numbering = self.project.numbering;
        let mut copy = String::new();

        self.shot_step(ShotEdit::Plan, "VersionShot", |plan| {
            copy = shot_edit::version(plan, numbering, &scene, id)?;
            Ok(())
        })?;
        self.selected_shot = Some(copy.clone());
        Ok(copy)
    }

    /// Numbers the shots of the plan one after the other in cut order, versions keeping their
    /// letters; one undo step (LH-76).
    pub fn renumber_shots(&mut self) -> Result<(), ServiceError> {
        let scene = self.scene_number();
        let numbering = self.project.numbering;

        self.shot_step(ShotEdit::Plan, "RenumberShots", |plan| {
            shot_edit::renumber(plan, numbering, &scene);
            Ok(())
        })
    }

    /// Deletes a shot and the script links to it; undoable. If it was selected, the next
    /// shot in the list is, else the previous.
    pub fn delete_shot(&mut self, id: &str) -> Result<(), ServiceError> {
        let numbering = self.project.numbering;
        let mut neighbour = None;

        self.shot_step(ShotEdit::Plan, "DeleteShot", |plan| {
            neighbour = shot_edit::remove(plan, numbering, id)?;
            Ok(())
        })?;
        if self.selected_shot.as_deref() == Some(id) {
            self.selected_shot = neighbour;
        }
        Ok(())
    }

    /// Sets the characters the 180° axis of the plan runs between (LH-40), or takes the
    /// choice away with `None`; undoable. Both need a track in the plan, and they differ.
    /// Refused while the figure layer is locked, which holds the axis.
    pub fn set_axis(&mut self, pair: Option<(&str, &str)>) -> Result<(), ServiceError> {
        if self.lock(Layer::Figures) == Lock::Locked {
            return Err(ServiceError::Locked(Layer::Figures));
        }

        let mut next = self.project.clone();
        let plan = self.plan_in(&mut next)?;
        plan.axis = match pair {
            None => None,
            Some((a, b)) => {
                let known = |id: &str| plan.figure(id).is_some();
                if a == b || !known(a) || !known(b) {
                    return Err(ServiceError::BadValue {
                        field: Field::Character,
                        value: format!("{a}, {b}"),
                    });
                }

                Some(AxisPair {
                    a: a.to_owned(),
                    b: b.to_owned(),
                })
            }
        };
        if next == self.project {
            return Ok(());
        }

        self.commit_step(next, "SetAxis");
        Ok(())
    }

    /// The one place that decides whether the locked camera layer refuses a shot edit
    /// (D-66): what belongs to the plan is refused, shot-list data is free.
    fn check_shot_lock(&self, edit: ShotEdit) -> Result<(), ServiceError> {
        let locked = self.lock(Layer::Cameras) == Lock::Locked;
        if edit == ShotEdit::Plan && locked {
            return Err(ServiceError::Locked(Layer::Cameras));
        }

        Ok(())
    }

    /// Runs `change` on the current plan as one undo step named `step`, after the lock check
    /// for `edit`; nothing happens when it changes nothing. Every edit of a shot's data goes
    /// through here; dragging a shot's start or end in the timeline checks the same lock in
    /// `retime.rs`.
    pub(super) fn shot_step(
        &mut self,
        edit: ShotEdit,
        step: &'static str,
        change: impl FnOnce(&mut FloorPlan) -> Result<(), ServiceError>,
    ) -> Result<(), ServiceError> {
        self.check_shot_lock(edit)?;

        let mut next = self.project.clone();
        change(self.plan_in(&mut next)?)?;
        if next == self.project {
            return Ok(());
        }

        self.commit_step(next, step);
        Ok(())
    }

    /// The camera id a new shot gets: `camera` if asked for, else the selected shot's, else
    /// the first of the plan.
    fn camera_for_shot(&self, camera: Option<&str>) -> Result<String, ServiceError> {
        let plan = self.plan().ok_or(ServiceError::NoCamera)?;
        let wanted = camera.map(str::to_owned).or_else(|| {
            let id = self.selected_shot.as_deref()?;
            plan.shots
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.camera.clone())
        });
        let Some(wanted) = wanted else {
            return plan
                .cameras
                .first()
                .map(|c| c.id.clone())
                .ok_or(ServiceError::NoCamera);
        };

        match plan.camera(&wanted) {
            Some(c) => Ok(c.id.clone()),
            None => Err(ServiceError::BadValue {
                field: Field::Camera,
                value: wanted,
            }),
        }
    }
}

/// The movement the camera's marks suggest for a shot that sets none; empty when there is
/// nothing to suggest.
fn movement_hint(camera: Option<&Camera>, shot: &Shot) -> String {
    let Some(camera) = camera.filter(|_| shot.movement == Movement::Static) else {
        return String::new();
    };

    match movement_in(camera, shot) {
        Movement::Static => String::new(),
        movement => movement.name().to_owned(),
    }
}
