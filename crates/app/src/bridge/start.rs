//! The controller's start: open the project named on the command line, set every property empty.

use cxx_qt_lib::QString;
use klappe_services::{Lengths, PlanMode, Session};

use super::{q, ControllerRust};
use crate::args::AppArgs;
use crate::arm::Armed;
use crate::catalog::Language;
use crate::notice::Status;
use crate::selection::Selection;
use klappe_services::{error_text, load_notes_text};

/// Seconds between two backups of unsaved changes while a project is open.
const AUTOSAVE_S: i32 = 30;
const MS_PER_S: i32 = 1000;

/// The project named on the command line, at its shot and time; a failure goes to `notice`.
fn open_at_start(args: &AppArgs, language: Language, notice: &mut Status) -> Option<Session> {
    let dir = args.open.as_ref()?;
    match Session::open(dir) {
        Ok(mut s) => {
            if let Some(shot) = &args.shot {
                let _ = s.select_shot(shot);
            }
            s.set_time(args.time_s.max(s.time_s()));
            s.set_mode(PlanMode::default());
            notice.say(load_notes_text(language, s.load_notes()));
            Some(s)
        }
        Err(e) => {
            notice.say(error_text(language, &e));
            None
        }
    }
}

/// The screenshot file the start asked for, as the property holds it; empty for none.
fn screenshot_url(path: Option<std::path::PathBuf>) -> QString {
    path.map(|p| q(&p.to_string_lossy())).unwrap_or_default()
}

impl Default for ControllerRust {
    fn default() -> Self {
        let args = AppArgs::from_env();
        let language = Language::pick(args.language.as_deref());
        let mut notice = Status::default();
        let session = open_at_start(&args, language, &mut notice);

        let mut this = Self::fresh(session, language, notice, args);
        this.fill();
        this
    }
}

impl ControllerRust {
    /// The controller before its first `fill`: `session` as opened at start, nothing chosen.
    fn fresh(session: Option<Session>, language: Language, notice: Status, args: AppArgs) -> Self {
        Self {
            session,
            language,
            status: q(notice.text()),
            status_path: QString::default(),
            output_folder: None,
            video_running: false,
            material_json: QString::default(),
            material_busy: QString::default(),
            material_notice: QString::default(),
            material_copying: QString::default(),
            copy_cancel: Default::default(),
            offload_waiting: QString::default(),
            material_source: String::new(),
            offload: Default::default(),
            example_aside: QString::default(),
            device_notice: QString::default(),
            import_report: QString::default(),
            notice,
            texts: q(language.json()),
            loaded: false,
            title: QString::default(),
            plan_json: QString::default(),
            session_revision: 0,
            edit_revision: 0,
            camera_frame: String::new(),
            free_revision: 0,
            view_free: false,
            free_frame: String::new(),
            free: Default::default(),
            tools: Default::default(),
            tracks_json: QString::default(),
            shots_json: QString::default(),
            shots_shooting_json: QString::default(),
            script_json: QString::default(),
            script_text: QString::default(),
            layers_json: QString::default(),
            locks_json: QString::default(),
            fades_json: QString::default(),
            time: 0.0,
            duration: 0.0,
            selected_shot: QString::default(),
            can_undo: false,
            can_redo: false,
            undo_step: QString::default(),
            redo_step: QString::default(),
            dirty: false,
            selected_key: QString::default(),
            selected_count: 0,
            extend_selection: false,
            lasso_selection: false,
            free_aim: false,
            snapping_on: true,
            plan_mode: PlanMode::default(),
            lengths: Lengths::Hidden,
            grid_name: QString::default(),
            choices_json: QString::default(),
            selected: Selection::default(),
            measuring: false,
            shown: String::new(),
            area_points: 0,
            has_background: false,
            missing_heights: 0,
            scale_points: 0,
            asks_note: false,
            note_text: QString::default(),
            arm: Armed::Idle,
            armed: QString::default(),
            backup_state: QString::default(),
            backup_message: QString::default(),
            outside_files: QString::default(),
            from_set_json: QString::default(),
            from_set_config_json: QString::default(),
            set_read: Default::default(),
            sync_state: QString::default(),
            sync_account: QString::default(),
            sync_folder: QString::default(),
            sync_last: 0.0,
            sync_conflicts: QString::default(),
            sync_held: QString::default(),
            sync_folders: QString::default(),
            sync_login: QString::default(),
            sync_message: QString::default(),
            sync: Default::default(),
            autosave_ms: AUTOSAVE_S * MS_PER_S,
            project_json: QString::default(),
            scene_id: QString::default(),
            recent_json: q("[]"),
            recent_store: q("[]"),
            screenshot_path: screenshot_url(args.screenshot),
            screenshot_after: args.screenshot_after_ms,
            _video_stop: super::export::VideoStop,
        }
    }
}
