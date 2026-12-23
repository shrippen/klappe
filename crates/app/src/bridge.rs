//! The QML-facing controller. Thin: every call goes to `klappe_services::Session`, every result
//! comes back as a property (JSON for lists). Property names are camelCase in QML.
//!
//! cxx-qt generates C++ glue with `unsafe` blocks; the workspace lint is relaxed for this file
//! only (agent.md allows `unsafe` in the cxx-qt bridge).
#![allow(unsafe_code)]
// cxx-qt takes no attributes on an invokable; `editCharacter` passes every field of the
// character form, flat as QML has them.
#![allow(clippy::too_many_arguments)]

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qimage.h");
        type QImage = cxx_qt_lib::QImage;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, texts)]
        #[qproperty(bool, loaded)]
        #[qproperty(QString, title)]
        /// `{ width, depth, shapes }` for KanteShapeCanvas.
        #[qproperty(QString, plan_json, cxx_name = "planJson")]
        /// Counts every refresh from the session (edit, selection, playhead): what is read from the
        /// session, such as the camera's picture, is made again when it changes.
        #[qproperty(i32, session_revision, cxx_name = "sessionRevision")]
        /// Names the state of the project: changes with every edit, undo and redo, not with a
        /// selection or the playhead; what is drawn from the plan is made again when it does.
        #[qproperty(i32, edit_revision, cxx_name = "editRevision")]
        /// Counts what turns, shifts or zooms the 3D view: the 3D picture is made again.
        #[qproperty(i32, free_revision, cxx_name = "freeRevision")]
        /// Whether the plan area shows the free 3D view (J) instead of the plan.
        #[qproperty(bool, view_free, cxx_name = "viewFree")]
        #[qproperty(QString, tracks_json, cxx_name = "tracksJson")]
        #[qproperty(QString, shots_json, cxx_name = "shotsJson")]
        /// The shot list in shooting order: setups grouped (LH-72); `shotsJson` is the cut order.
        #[qproperty(QString, shots_shooting_json, cxx_name = "shotsShootingJson")]
        #[qproperty(QString, script_json, cxx_name = "scriptJson")]
        /// The whole screenplay as Fountain text, for the editor of the screenplay view; change
        /// it with `editScript`.
        #[qproperty(QString, script_text, cxx_name = "scriptText")]
        /// `{ set, figures, cameras, lights, notes, drawings }`: true when shown.
        #[qproperty(QString, layers_json, cxx_name = "layersJson")]
        /// `{ set, figures, cameras, lights, notes, drawings }`: true when locked.
        #[qproperty(QString, locks_json, cxx_name = "locksJson")]
        /// `{ set, figures, … }`: how strongly each layer is drawn, as `choicesJson.fade` names it.
        #[qproperty(QString, fades_json, cxx_name = "fadesJson")]
        #[qproperty(f64, time)]
        #[qproperty(f64, duration)]
        #[qproperty(QString, selected_shot, cxx_name = "selectedShot")]
        #[qproperty(bool, can_undo, cxx_name = "canUndo")]
        #[qproperty(bool, can_redo, cxx_name = "canRedo")]
        /// What undo and redo do, as the name of the step (`AddObject`); empty for none or an
        /// unnamed one.
        #[qproperty(QString, undo_step, cxx_name = "undoStep")]
        #[qproperty(QString, redo_step, cxx_name = "redoStep")]
        #[qproperty(bool, dirty)]
        /// Key of the selected plan element (`camera:a` …), empty for none.
        #[qproperty(QString, selected_key, cxx_name = "selectedKey")]
        /// How many plan elements are selected.
        #[qproperty(i32, selected_count, cxx_name = "selectedCount")]
        /// Shift is held: a click or a box adds to the selection instead of replacing it.
        #[qproperty(bool, extend_selection, cxx_name = "extendSelection")]
        /// Ctrl is held: a drag on empty ground draws a lasso instead of a box.
        #[qproperty(bool, lasso_selection, cxx_name = "lassoSelection")]
        /// Alt is held: a dragged gaze cross stays a free point, also over an element (D-64).
        #[qproperty(bool, free_aim, cxx_name = "freeAim")]
        /// Whether points snap to the grid; change it with `setSnapping`.
        #[qproperty(bool, snapping_on, cxx_name = "snappingOn")]
        /// The grid spacing, a name of `choicesJson.grid`; change it with `setGrid`.
        #[qproperty(QString, grid_name, cxx_name = "gridName")]
        /// `{ figure: [{ id, name }], object: [{ kind, label, width_m, depth_m, shape, custom }],
        /// light: [kind], color: [name], dash: [name], fill: [name], rig: [name], movement: [name],
        /// grid: [{ id, step_m }], template: [{ id, label, figures, cameras, custom }] }`: what the
        /// tool lists offer. Objects and templates: built in first, then the project's own.
        #[qproperty(QString, choices_json, cxx_name = "choicesJson")]
        /// Whether the set has a background image.
        #[qproperty(bool, has_background, cxx_name = "hasBackground")]
        #[qproperty(i32, missing_heights, cxx_name = "missingHeights")]
        /// Points picked so far by the scale tool: 0, 1 or 2 (then the length is asked).
        #[qproperty(i32, scale_points, cxx_name = "scalePoints")]
        /// Whether the measuring tool has a point set (`cancelMeasure` drops it).
        #[qproperty(bool, measuring)]
        /// Points picked so far by the area tool: 0 for none, else the area is open (Enter or a
        /// click on the first point closes it, `cancelArea` drops it).
        #[qproperty(i32, area_points, cxx_name = "areaPoints")]
        /// Whether the text of a note is being asked (`commitNote` or `cancelNote` answers).
        #[qproperty(bool, asks_note, cxx_name = "asksNote")]
        /// What the next click on the plan does for the selection: `nextMark`, `markBefore`,
        /// `axisTo` (`arm`), empty for nothing; `cancelArm` ends it.
        #[qproperty(QString, armed)]
        /// The text the question starts with: the note's own when it is edited.
        #[qproperty(QString, note_text, cxx_name = "noteText")]
        /// Last message for the status line, already translated.
        #[qproperty(QString, status)]
        /// The file the last message says was written, whole (a tooltip for the status line
        /// that elides its folder); empty when the message is about no file.
        #[qproperty(QString, status_path, cxx_name = "statusPath")]
        /// A video is being written (LH-84); `cancelVideo` stops it.
        #[qproperty(bool, video_running, cxx_name = "videoRunning")]
        /// The material window's data (D-68) as JSON, read through `MaterialData.js`; empty
        /// without a project. `materialShow` and every call below that changes a catalogue make
        /// it again.
        #[qproperty(QString, material_json, cxx_name = "materialJson")]
        /// The id of the source being read; empty when none (reading runs on a thread).
        #[qproperty(QString, material_busy, cxx_name = "materialBusy")]
        /// What the last reading could not do for want of a program, or what the last sorting
        /// found wrong with the checksum list, already translated; empty for nothing.
        #[qproperty(QString, material_notice, cxx_name = "materialNotice")]
        /// How far a copy to another folder is, already translated; empty when none runs.
        #[qproperty(QString, material_copying, cxx_name = "materialCopying")]
        /// The card offloads that wait for their target folder (a drive that is out), a line
        /// each, already translated; empty for none. `offloadGiveUp` ends the waiting.
        #[qproperty(QString, offload_waiting, cxx_name = "offloadWaiting")]
        /// What the last `importScript` made of the register, as JSON `{ scenes, created,
        /// pending, notInBook, stylesLost }`; empty before the first import.
        #[qproperty(QString, import_report, cxx_name = "importReport")]
        /// Where the example's old copy went, already translated; empty for none. Kept until
        /// the user closes it or another project opens (`AsideNotice`).
        #[qproperty(QString, example_aside, cxx_name = "exampleAside")]
        /// This machine's device id was unusable and made anew, already translated; empty for
        /// no news. Kept until the user closes it (`DeviceNotice`), beside the status line.
        #[qproperty(QString, device_notice, cxx_name = "deviceNotice")]
        /// Backup found at open: `none`, `found` or `unreadable`; answer with `restoreBackup`
        /// or `discardBackup`.
        #[qproperty(QString, backup_state, cxx_name = "backupState")]
        /// Why an `unreadable` backup cannot be read.
        #[qproperty(QString, backup_message, cxx_name = "backupMessage")]
        /// The files changed outside and in the window, worded; empty for none. Answer with
        /// `reloadProject` or `saveOverwrite`.
        #[qproperty(QString, outside_files, cxx_name = "outsideFiles")]
        /// The data from the set (E-19 to E-23): `{ present, shots, days, suggestions, faults }`,
        /// read from `unterwegs/vfx/`; empty without a project. See `bridge/set_data.rs`.
        #[qproperty(QString, from_set_json, cxx_name = "fromSetJson")]
        /// What Klappe sets for the phones: `{ present, fields, lenses, filters, gone, faults }`.
        #[qproperty(QString, from_set_config_json, cxx_name = "fromSetConfigJson")]
        /// The sync of the project (D-73): empty when it is not linked to a server folder, else
        /// `ok`, `busy`, `conflicts`, `held`, `offline` or `error`.
        #[qproperty(QString, sync_state, cxx_name = "syncState")]
        /// The account as `anna@cloud.example`; empty when none is set up for the project.
        #[qproperty(QString, sync_account, cxx_name = "syncAccount")]
        /// The server folder of the project; empty when none is chosen.
        #[qproperty(QString, sync_folder, cxx_name = "syncFolder")]
        /// When the last run ended without a failure, in milliseconds since 1970; 0 for none.
        #[qproperty(f64, sync_last, cxx_name = "syncLast")]
        /// `[{ path, kind, choose }]`: the files both sides changed, for `syncResolve`.
        #[qproperty(QString, sync_conflicts, cxx_name = "syncConflicts")]
        /// `{ reason, side, steps: [{ path, action }] }`: the plan a run kept back for
        /// `syncConfirm`; empty for none.
        #[qproperty(QString, sync_held, cxx_name = "syncHeld")]
        /// `{ path, folders: [{ name, path }], failed }`: the folders under `path` on the
        /// server, each with its own path, as `syncBrowse` found them; empty before the first.
        #[qproperty(QString, sync_folders, cxx_name = "syncFolders")]
        /// What a login or the check of an account is waiting for: `nextcloud` (the browser),
        /// `server` (the check); empty for nothing.
        #[qproperty(QString, sync_login, cxx_name = "syncLogin")]
        /// Why the last login, check or folder action failed, already translated; empty for
        /// none.
        #[qproperty(QString, sync_message, cxx_name = "syncMessage")]
        /// Milliseconds between two calls of `autosave`.
        #[qproperty(i32, autosave_ms, cxx_name = "autosaveMs")]
        /// `{ scenes, locations, characters }` of the project, for the project view.
        #[qproperty(QString, project_json, cxx_name = "projectJson")]
        /// Id of the scene on view, empty for none.
        #[qproperty(QString, scene_id, cxx_name = "sceneId")]
        /// `[{ path, name, state, scenes, modifiedS, preview }]`: the projects opened last, with
        /// the preview of their first plan as it is made (`state` `loading` until then).
        #[qproperty(QString, recent_json, cxx_name = "recentJson")]
        /// The same list as the app's settings keep it; QML stores it when it changes.
        #[qproperty(QString, recent_store, cxx_name = "recentStore")]
        #[qproperty(QString, screenshot_path, cxx_name = "screenshotPath")]
        #[qproperty(i32, screenshot_after, cxx_name = "screenshotAfter")]
        type Controller = super::ControllerRust;

        /// Another project, scene or plan is shown (chosen, opened, or by undo, redo or removing
        /// the one on view; also a project with the same title and scene id): play stops,
        /// nobody pressed it there.
        #[qsignal]
        fn switched(self: Pin<&mut Self>);

        /// A project is opened or made, also over an open one; not when the open one's folder
        /// is renamed or moved. What shows a project's data lets go of the old one's.
        #[qsignal]
        #[cxx_name = "projectOpened"]
        fn project_opened(self: Pin<&mut Self>);

        /// A shot was picked in the list, the timeline or by a script chip, also one that is
        /// selected already: the shot panel then shows its fields (D-71).
        #[qsignal]
        #[cxx_name = "shotPicked"]
        fn shot_picked(self: Pin<&mut Self>, id: &QString);

        /// A loop in `advance` started over at `to_s` seconds; comes before the move of the
        /// playhead it belongs to, so a reader can tell it from a seek.
        #[qsignal]
        fn looped(self: Pin<&mut Self>, to_s: f64);

        /// What the selected shot's camera sees, `width_px` wide, coloured with `palette_json`
        /// (`{ name: [r, g, b] }`); a null image without a camera or marks.
        #[qinvokable]
        #[cxx_name = "cameraImage"]
        fn camera_image(self: Pin<&mut Self>, width_px: i32, palette_json: &QString) -> QImage;

        /// What camera `id` sees at the playhead, `width_px` wide, for the small picture beside
        /// its body in the plan (LH-113); a null image for a camera without marks.
        #[qinvokable]
        #[cxx_name = "cameraImageOf"]
        fn camera_image_of(
            self: &Self,
            id: &QString,
            width_px: i32,
            palette_json: &QString,
        ) -> QImage;

        /// What the camera of shot `id` sees when the shot starts, `width_px` wide, for the
        /// shot's tile (LH-36); a null image without a camera or marks.
        #[qinvokable]
        #[cxx_name = "shotImage"]
        fn shot_image(self: &Self, id: &QString, width_px: i32, palette_json: &QString) -> QImage;

        /// The cameras whose body shows on the plan and where it stands at the playhead, as a
        /// JSON array of `{id, x_m, y_m}` (LH-113).
        #[qinvokable]
        #[cxx_name = "cameraSpots"]
        fn camera_spots(self: &Self) -> QString;

        /// `{ width, height, labels: [{ text, x, y }] }` of the last image; empty if null.
        #[qinvokable]
        #[cxx_name = "cameraFrame"]
        fn camera_frame(self: &Self) -> QString;

        /// Switches between plan and 3D (key J).
        #[qinvokable]
        #[cxx_name = "toggleView"]
        fn toggle_view(self: Pin<&mut Self>);

        /// The size of the 3D view in device pixels; the calls below take pointers in them.
        #[qinvokable]
        #[cxx_name = "freeSize"]
        fn free_size(self: Pin<&mut Self>, width_px: f64, height_px: f64);

        /// The 3D view at `scale` times its size (less than 1 while a drag runs), coloured as
        /// `cameraImage`; a null image where there is nothing to see.
        #[qinvokable]
        #[cxx_name = "freeImage"]
        fn free_image(self: Pin<&mut Self>, scale: f64, palette_json: &QString) -> QImage;

        /// `{ width, height, labels: [{ text, x, y }] }` of the last 3D image; empty if null.
        #[qinvokable]
        #[cxx_name = "freeFrame"]
        fn free_frame(self: &Self) -> QString;

        /// Runs `"cut"` or `"camera"` in 3D (other words only ask); returns what is on.
        #[qinvokable]
        #[cxx_name = "freeLook"]
        fn free_look(self: Pin<&mut Self>, command: &QString) -> QString;

        /// Turns the 3D view by a drag of `dx`, `dy` pixels.
        #[qinvokable]
        #[cxx_name = "turnView"]
        fn turn_view(self: Pin<&mut Self>, dx: f64, dy: f64);

        /// Shifts the 3D view by a drag of `dx`, `dy` pixels.
        #[qinvokable]
        #[cxx_name = "panView"]
        fn pan_view(self: Pin<&mut Self>, dx: f64, dy: f64);

        /// Wheel `steps` (positive comes closer) towards the floor under the pointer.
        #[qinvokable]
        #[cxx_name = "zoomView"]
        fn zoom_view(self: Pin<&mut Self>, steps: f64, x: f64, y: f64);

        /// A key's step of the 3D view: `turnLeft`, `panUp`, `zoomIn` … (`ViewStep`).
        #[qinvokable]
        #[cxx_name = "stepView"]
        fn step_view(self: Pin<&mut Self>, step: &QString);

        /// A click in 3D: the select tool takes what is seen there, the other tools get the
        /// plan point of the floor there. False where nothing happened.
        #[qinvokable]
        #[cxx_name = "freePlace"]
        fn free_place(self: Pin<&mut Self>, x: f64, y: f64) -> bool;

        /// A drag in 3D from one pointer position to another, as `drag` on the floor points.
        #[qinvokable]
        #[cxx_name = "freeDrag"]
        fn free_drag(
            self: Pin<&mut Self>,
            from_x: f64,
            from_y: f64,
            x: f64,
            y: f64,
            done: bool,
        ) -> bool;

        /// Moves the playhead (seconds).
        #[qinvokable]
        fn seek(self: Pin<&mut Self>, time: f64);

        /// Moves the playhead to the previous (`direction` < 0) or next mark: a mark of a
        /// figure or camera or the edge of a shot.
        #[qinvokable]
        #[cxx_name = "stepMark"]
        fn step_mark(self: Pin<&mut Self>, direction: i32);

        /// Plays `dt` seconds of real time at `speed` from the playhead; `looping` is "shot" to
        /// repeat the selected shot, else "off". False once the end is reached.
        #[qinvokable]
        fn advance(self: Pin<&mut Self>, dt: f64, speed: f64, looping: &QString) -> bool;

        /// The dialogue a voice reads while playing (LH-64), as JSON `{ language, lines: [{
        /// index, at_s, text }] }` in the order of the time; `language` is `de` or `en`.
        #[qinvokable]
        #[cxx_name = "speechJson"]
        fn speech_json(self: &Self) -> QString;

        #[qinvokable]
        #[cxx_name = "selectShot"]
        fn select_shot(self: Pin<&mut Self>, id: &QString);

        /// Shows what a script line's chip is linked to (DB-63): `kind` `mark` selects mark
        /// `index` of the character `target` and goes to its arrival, `shot` selects the shot
        /// `target` and no mark. False for a link the plan on view does not have.
        #[qinvokable]
        #[cxx_name = "showLink"]
        fn show_link(self: Pin<&mut Self>, kind: &QString, target: &QString, index: i32) -> bool;

        /// The line of the scene's script the selected mark (else the selected shot) is linked
        /// to, counted as `scriptJson` lists them; -1 when no line names it (DB-63).
        #[qinvokable]
        #[cxx_name = "scriptLine"]
        fn script_line(self: &Self) -> i32;

        /// Sets one field (`lens`, `size` …) of a shot; false if the value is refused.
        #[qinvokable]
        #[cxx_name = "editShot"]
        fn edit_shot(self: Pin<&mut Self>, id: &QString, field: &QString, value: &QString) -> bool;

        /// Gives shot `id` the storyboard picture `path` (a path or `file://` URL), or takes it
        /// away with an empty path (LH-74); false if refused.
        #[qinvokable]
        #[cxx_name = "setShotImage"]
        fn set_shot_image(self: Pin<&mut Self>, id: &QString, path: &QString) -> bool;

        /// Takes what the camera of shot `id` sees, at the playhead or else the shot's start, as
        /// its storyboard picture (LH-75); false if refused.
        #[qinvokable]
        #[cxx_name = "shotStill"]
        fn shot_still(self: Pin<&mut Self>, id: &QString) -> bool;

        /// The `file://` URL of `file`, a file of the project folder (a shot's picture).
        #[qinvokable]
        #[cxx_name = "projectFileUrl"]
        fn project_file_url(self: &Self, file: &QString) -> QString;

        /// Chooses how the project numbers its shots (LH-76), by the name `Overview` lists.
        #[qinvokable]
        #[cxx_name = "setNumbering"]
        fn set_numbering(self: Pin<&mut Self>, name: &QString) -> bool;

        /// The setups shot `id` can be assigned to without itself (LH-77), as a JSON array of
        /// `{setup, first_id, first_number, camera_label, lens_mm}`.
        #[qinvokable]
        #[cxx_name = "setupChoices"]
        fn setup_choices(self: &Self, id: &QString) -> QString;

        /// Whether a new shot would be made: false, with the reason in the status line, if it
        /// would be refused (locked cameras, no camera); asked before the dialog opens.
        #[qinvokable]
        #[cxx_name = "canAddShot"]
        fn can_add_shot(self: Pin<&mut Self>) -> bool;

        /// Adds a shot at the playhead for the camera selected in the plan, else the selected
        /// shot's or the first one, and selects it; it has the short name and description given,
        /// in one undo step (LH-110). False if refused.
        #[qinvokable]
        #[cxx_name = "addShotNamed"]
        fn add_shot_named(
            self: Pin<&mut Self>,
            short_name: &QString,
            description: &QString,
        ) -> bool;

        /// Copies a shot under a new number and selects the copy; false if refused.
        #[qinvokable]
        #[cxx_name = "copyShot"]
        fn copy_shot(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Copies a shot as its next version (12.3A) and selects it; false if refused.
        #[qinvokable]
        #[cxx_name = "versionShot"]
        fn version_shot(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Renumbers the shots in cut order, keeping version letters; false if refused.
        #[qinvokable]
        #[cxx_name = "renumberShots"]
        fn renumber_shots(self: Pin<&mut Self>) -> bool;

        /// Deletes a shot; false if refused.
        #[qinvokable]
        #[cxx_name = "deleteShot"]
        fn delete_shot(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Couples the camera to a figure (character id), or lets it go with an empty
        /// `figure`; false if refused.
        #[qinvokable]
        #[cxx_name = "setFollow"]
        fn set_follow(self: Pin<&mut Self>, camera: &QString, figure: &QString) -> bool;

        /// Sets the characters (ids) the 180° axis runs between, or lets the plan take the
        /// first two figures with an empty `a`; false if refused.
        #[qinvokable]
        #[cxx_name = "setAxis"]
        fn set_axis(self: Pin<&mut Self>, a: &QString, b: &QString) -> bool;

        #[qinvokable]
        fn undo(self: Pin<&mut Self>);

        #[qinvokable]
        fn redo(self: Pin<&mut Self>);

        /// Saves. False when it did not: an error (status) or a file changed outside and in
        /// the window, which writes nothing and emits `outsideAsked`.
        #[qinvokable]
        fn save(self: Pin<&mut Self>) -> bool;

        /// Saves and writes the window's version of the files changed outside too.
        #[qinvokable]
        #[cxx_name = "saveOverwrite"]
        fn save_overwrite(self: Pin<&mut Self>) -> bool;

        /// Compares the folder with what the window last saw (on activation of the window):
        /// what changed outside only is taken over and told by `outsideTaken`.
        #[qinvokable]
        #[cxx_name = "checkOutside"]
        fn check_outside(self: Pin<&mut Self>);

        /// Drops the window's changes and reads the folder again; `outsideTaken` tells it.
        #[qinvokable]
        #[cxx_name = "reloadProject"]
        fn reload_project(self: Pin<&mut Self>);

        /// A file was taken over from outside (`text`: which, already translated).
        #[qsignal]
        #[cxx_name = "outsideTaken"]
        fn outside_taken(self: Pin<&mut Self>, text: &QString);

        /// A save found a file changed outside and in the window.
        #[qsignal]
        #[cxx_name = "outsideAsked"]
        fn outside_asked(self: Pin<&mut Self>);

        /// Reads the project's sync account and folder and syncs: the window calls it once
        /// at start; opening a project does it itself.
        #[qinvokable]
        #[cxx_name = "syncOpen"]
        fn sync_open(self: Pin<&mut Self>);

        /// Syncs now (a run during a run waits for it and runs once).
        #[qinvokable]
        #[cxx_name = "syncNow"]
        fn sync_now(self: Pin<&mut Self>);

        /// Begins Nextcloud's login at `address` (`cloud.example`): `syncBrowserUrl` hands over
        /// the page to open, then the call waits for the grant (2 s apart, 20 minutes).
        #[qinvokable]
        #[cxx_name = "syncLoginNextcloud"]
        fn sync_login_nextcloud(self: Pin<&mut Self>, address: &QString);

        /// Ends the wait of `syncLoginNextcloud`.
        #[qinvokable]
        #[cxx_name = "syncLoginCancel"]
        fn sync_login_cancel(self: Pin<&mut Self>);

        /// Checks the account of another WebDAV server and keeps it if the server takes it.
        #[qinvokable]
        #[cxx_name = "syncLoginServer"]
        fn sync_login_server(
            self: Pin<&mut Self>,
            address: &QString,
            user: &QString,
            password: &QString,
        );

        /// Lists the folders in server folder `path` (empty: the top) into `syncFolders`.
        #[qinvokable]
        #[cxx_name = "syncBrowse"]
        fn sync_browse(self: Pin<&mut Self>, path: &QString);

        /// The server folder above `path`; empty for the top.
        #[qinvokable]
        #[cxx_name = "syncParent"]
        fn sync_parent(self: &Self, path: &QString) -> QString;

        /// Makes folder `name` in server folder `parent`, lists it into `syncFolders` and
        /// returns its path.
        #[qinvokable]
        #[cxx_name = "syncMakeFolder"]
        fn sync_make_folder(self: Pin<&mut Self>, parent: &QString, name: &QString) -> QString;

        /// Links the project to server folder `path` and syncs.
        #[qinvokable]
        #[cxx_name = "syncChoose"]
        fn sync_choose(self: Pin<&mut Self>, path: &QString);

        /// Settles the conflicts: `choices` is `[{ path, keep }]`, `keep` `mine` or `theirs`.
        /// A run follows.
        #[qinvokable]
        #[cxx_name = "syncResolve"]
        fn sync_resolve(self: Pin<&mut Self>, choices: &QString);

        /// Carries out the plan `syncHeld` shows.
        #[qinvokable]
        #[cxx_name = "syncConfirm"]
        fn sync_confirm(self: Pin<&mut Self>);

        /// Drops the plan `syncHeld` shows; the next run makes it again.
        #[qinvokable]
        #[cxx_name = "syncDiscard"]
        fn sync_discard(self: Pin<&mut Self>);

        /// The project is local again: the account, the state and the password are forgotten.
        #[qinvokable]
        #[cxx_name = "syncLogout"]
        fn sync_logout(self: Pin<&mut Self>);

        /// The page of Nextcloud's login, to open in the browser.
        #[qsignal]
        #[cxx_name = "syncBrowserUrl"]
        fn sync_browser_url(self: Pin<&mut Self>, url: &QString);

        /// Lays the screenplay out again if it changed since the last time (DN-02): the editor
        /// calls this after 5 s without a key; the scene list then shows the new lengths.
        #[qinvokable]
        #[cxx_name = "paginateScript"]
        fn paginate_script(self: Pin<&mut Self>);

        /// Replaces the screenplay with `text` (the editor's typing, debounced); unsaved until
        /// `save`. The scene list and the script panel follow.
        #[qinvokable]
        #[cxx_name = "editScript"]
        fn edit_script(self: Pin<&mut Self>, text: &QString);

        /// Replaces the screenplay with the Fountain file `path` (a path or a `file://` URL);
        /// aligns the register with it at once (one undo step); unsaved until `save`. The result goes
        /// to `status` and `importReport`; false when the file is refused.
        #[qinvokable]
        #[cxx_name = "importScript"]
        fn import_script(self: Pin<&mut Self>, path: &QString) -> bool;

        /// One letter per line of `text` for its kind (D-15); `scriptLooks` says what each letter
        /// is and where the page sets it. Reads only the text it is given, typed or not yet sent.
        #[qinvokable]
        #[cxx_name = "scriptKinds"]
        fn script_kinds(self: &Self, text: &QString) -> QString;

        /// The lines of `source` as the editor shows them (D-36): `[{ text, runs: [{ from, to,
        /// bold, italic, underline }], cols }]`, positions in UTF-16 units of the shown line.
        /// `cols` has per unit of `text` where it stands in the source line, and where the text
        /// ends; null where each unit stands at itself.
        /// `view` is "shown" (the screenplay without the marks of emphasis) or "source" (Fountain
        /// as it stands, nothing hidden): the one the editor shows.
        #[qinvokable]
        #[cxx_name = "scriptShownJson"]
        fn script_shown_json(self: &Self, source: &QString, view: &QString) -> QString;

        /// `source` after a change of the shown text, as `{ source, from, to, shown }`: the old
        /// lines `from..to` are now the lines `shown` (as `scriptShownJson`). `change` is `{ line,
        /// from, to, typed, runs }`, the characters `from..to` of shown line `line` replaced by
        /// `typed`; `endLine` when `to` is in a later line; `runs` the emphasis of `typed`. Only
        /// what is typed is Fountain; the lines before and behind keep their source. Empty for a
        /// change that cannot be read.
        #[qinvokable]
        #[cxx_name = "scriptEditJson"]
        fn script_edit_json(
            self: &Self,
            source: &QString,
            change: &QString,
            view: &QString,
        ) -> QString;

        /// `source` with the text from `from` of source line `line` to `to` of line `endLine`
        /// replaced by `text`, as `scriptEditJson` answers; `text` is Fountain as it stands. The
        /// columns are UTF-16 units of the source lines. For what works on the source: search
        /// and replace, the suggestions, a moved scene, the undo history.
        #[qinvokable]
        #[cxx_name = "scriptReplaceJson"]
        fn script_replace_json(
            self: &Self,
            source: &QString,
            line: i32,
            from: i32,
            end_line: i32,
            to: i32,
            text: &QString,
            view: &QString,
        ) -> QString;

        /// `source` with the emphasis `mark` ("bold", "italic", "underline") toggled over the
        /// source text from `from` of line `line` to `to` of line `endLine` (UTF-16 units of
        /// the source lines), as `scriptReplaceJson` answers: off when all of it has it, else
        /// on for all of it. Nothing changes for a selection without characters, bold on a
        /// heading, or a line that shows its marks. Empty for an unknown mark.
        #[qinvokable]
        #[cxx_name = "scriptToggleJson"]
        fn script_toggle_json(
            self: &Self,
            source: &QString,
            line: i32,
            from: i32,
            end_line: i32,
            to: i32,
            mark: &QString,
            view: &QString,
        ) -> QString;

        /// The emphasis the source text from `from` of line `line` to `to` of line `endLine`
        /// has, `{ bold, italic, underline, heading }`: what all of it has; for `from == to`
        /// that of the character before the cursor. `heading`: bold is the heading's own.
        #[qinvokable]
        #[cxx_name = "scriptEmphasisJson"]
        fn script_emphasis_json(
            self: &Self,
            source: &QString,
            line: i32,
            from: i32,
            end_line: i32,
            to: i32,
        ) -> QString;

        /// The marks that open and close the emphasis `{ bold, italic, underline }`, as `{ open,
        /// close }`: the ones Ctrl+B writes around a selection (`_***` and `***_` for all three,
        /// empty for none). For a copy and for the marks the source view writes in pairs.
        /// Empty for an emphasis that cannot be read.
        #[qinvokable]
        #[cxx_name = "scriptMarksJson"]
        fn script_marks_json(self: &Self, emphasis: &QString) -> QString;

        /// `{ columns, looks: { <letter>: { kind, x, width, align } } }`: the kinds of
        /// `scriptKinds`, with the columns of the page (`x` from the left edge of `columns`);
        /// `x` and `width` are missing for what the page does not print.
        #[qinvokable]
        #[cxx_name = "scriptLooks"]
        fn script_looks(self: &Self) -> QString;

        /// Enter at column `col` of `line`, a line of kind `kind` (a letter of `scriptKinds`, or
        /// of a slot Enter or Tab made it), `below` the line under it, `above` the lines before
        /// it (joined by newlines) and `aboveKinds` their letters: `{ step: "break" | "retag" |
        /// "below" | "next" | "split", kind, gap: "blank" | "none", text, col }`; `kind` and
        /// `gap` only for `next`, the element that follows; `text` and `col` only for `split`,
        /// the text the line becomes and where the cursor goes in it.
        #[qinvokable]
        #[cxx_name = "enterStep"]
        fn enter_step(
            self: &Self,
            line: &QString,
            col: i32,
            kind: &QString,
            below: &QString,
            above: &QString,
            above_kinds: &QString,
        ) -> QString;

        /// Tab on `line` of kind `kind`: `{ kind, text, col }`, the element and text the line
        /// becomes and where the cursor goes; empty when Tab changes nothing.
        #[qinvokable]
        #[cxx_name = "tabStep"]
        fn tab_step(self: &Self, line: &QString, kind: &QString) -> QString;

        /// The choices for the end of line `line` (from 0) of `text`, a line of kind `kind` (a
        /// letter of `scriptKinds`; `pending` the letter of the slot Enter or Tab made the line, or
        /// empty, taken while `kind` is plain): `{ from, options, finishes, kind, gap }`, empty for
        /// none. `from` is where in the line the choice goes (a
        /// position of the text area), `options` at most eight, the most frequent first; `finishes`
        /// says the choice ends the element, `kind` and `gap` (as `enterStep`) what follows it.
        #[qinvokable]
        #[cxx_name = "scriptSuggest"]
        fn script_suggest(
            self: &Self,
            text: &QString,
            line: i32,
            kind: &QString,
            pending: &QString,
        ) -> QString;

        /// Line `at` of `text` in capitals as typed (a heading, a forced or `pending` cue);
        /// empty when nothing changes. `pending` is the letter of the slot Enter or Tab made the
        /// line, or empty.
        #[qinvokable]
        #[cxx_name = "typedCaps"]
        fn typed_caps(self: &Self, text: &QString, at: i32, pending: &QString) -> QString;

        /// The six title page fields of `text` as `{ "Title": …, "Credit": …, "Author": …,
        /// "Source": …, "Draft date": …, "Contact": … }`, `""` for a missing one.
        #[qinvokable]
        #[cxx_name = "titleFields"]
        fn title_fields(self: &Self, text: &QString) -> QString;

        /// `text` with its title page fields set from `fields`, a JSON object as `titleFields`
        /// gives it; an empty field is left out, the rest of the text stays. Changes nothing
        /// in the session: the editor puts the result in place (one undo step of its own).
        #[qinvokable]
        #[cxx_name = "titleText"]
        fn title_text(self: &Self, text: &QString, fields: &QString) -> QString;

        /// The cue names of `text`, most frequent first, as `["ANNA", …]` (the choices of
        /// "only dialogue of" in the search).
        #[qinvokable]
        #[cxx_name = "scriptSpeakers"]
        fn script_speakers(self: &Self, text: &QString) -> QString;

        /// Every hit of `find` in `text` (DB-07) as `[[start, end], …]` in positions of the text
        /// area; `matching` is `"match"` when case counts, else anything; `speaker` limits the
        /// hits to that cue's dialogue, empty for everyone; `kind` (a `name` of
        /// `searchKindList`) to the lines of that kind, empty for every kind.
        #[qinvokable]
        #[cxx_name = "findInScript"]
        fn find_in_script(
            self: &Self,
            text: &QString,
            find: &QString,
            matching: &QString,
            speaker: &QString,
            kind: &QString,
        ) -> QString;

        /// The kinds of line a search can be limited to (K-81) as `[{ name, key }]` in the order
        /// shown; `key` is the catalogue key of the name. It does not depend on a project.
        #[qinvokable]
        #[cxx_name = "searchKindList"]
        fn search_kind_list(self: &Self) -> QString;

        /// `replacement` in place of hit `index` of `find` (all hits for -1) as `{ from, to,
        /// text }`: put `text` in place of `from` to `to`; empty when nothing is found.
        #[qinvokable]
        #[cxx_name = "replaceInScript"]
        fn replace_in_script(
            self: &Self,
            text: &QString,
            find: &QString,
            matching: &QString,
            speaker: &QString,
            kind: &QString,
            replacement: &QString,
            index: i32,
        ) -> QString;

        /// The format problems of `text` (K-23) that the project's checks ask for, as `[{ from,
        /// to, line, kind, message, fixable }]`: `from` to `to` in positions of the text area,
        /// `line` from 1, `message` worded in the window's language.
        #[qinvokable]
        #[cxx_name = "scriptLint"]
        fn script_lint(self: &Self, text: &QString) -> QString;

        /// The fix of problem `index` of `scriptLint` (every one of its kind when `reach` is
        /// `"same"`) as `{ from, to, text }`: put `text` in place of `from` to `to`; empty
        /// when the problem has no fix.
        #[qinvokable]
        #[cxx_name = "fixLint"]
        fn fix_lint(self: &Self, text: &QString, index: i32, reach: &QString) -> QString;

        /// Where "go to" (K-48) puts the cursor for `input` (`12`, `S. 30`, `42 min`), as `{
        /// found, text, line, page }`: `text` is the bar's line (the place or the reason it
        /// has none, empty for nothing typed), `line` from 0, `page` from 1.
        #[qinvokable]
        #[cxx_name = "scriptGoto"]
        fn script_goto(self: Pin<&mut Self>, input: &QString) -> QString;

        /// The format checks, as JSON (`[{ name, key }]`: `name` as in `projekt.toml`, `key` the
        /// catalogue key, `project.check.<key>`) in the order the project dialog offers them; the
        /// same without a project.
        #[qinvokable]
        #[cxx_name = "formatCheckList"]
        fn format_check_list(self: &Self) -> QString;

        /// Switches the format check `key` (a `name` of `formatCheckList`) of the project; false
        /// for an unknown key or without a project.
        #[qinvokable]
        #[cxx_name = "setFormatCheck"]
        fn set_format_check(self: Pin<&mut Self>, key: &QString, on: bool) -> bool;

        /// What `typed`, ending at UTF-16 unit `at` of `text` (the text with it; `"\n"` for
        /// Enter), corrects (K-25): `{ from, put }`, to put from `from` to `at`; empty for
        /// nothing or without a project. From unit `since` on `text` was typed key by key.
        #[qinvokable]
        #[cxx_name = "scriptCorrect"]
        fn script_correct(
            self: &Self,
            text: &QString,
            at: i32,
            typed: &QString,
            since: i32,
        ) -> QString;

        /// Switches the autocorrect rule `rule` (a key of `[autocorrect]`) of the project;
        /// false for an unknown rule or without a project.
        #[qinvokable]
        #[cxx_name = "setAutocorrect"]
        fn set_autocorrect(self: Pin<&mut Self>, rule: &QString, on: bool) -> bool;

        /// The screenplay's pages as they print (D-15), laid out from the session's text now:
        /// `{ fontPt, ascentPt, pages: [{ width, height, texts: [{ x, y, bold, text }] }] }`, in
        /// points from the page's top left, `y` the baseline. Scene numbers shown, the project's head and foot.
        #[qinvokable]
        #[cxx_name = "scriptPrintJson"]
        fn script_print_json(self: Pin<&mut Self>) -> QString;

        /// The last layout (`paginateScript`, `scriptPrintJson`): `{ pages, breaks: [{ page,
        /// line }], scenes: [{ line, page }] }`; a break is above text line `line` (from 0),
        /// `page` counts from 1. Empty before the first layout.
        #[qinvokable]
        #[cxx_name = "scriptBreaksJson"]
        fn script_breaks_json(self: Pin<&mut Self>) -> QString;

        /// The outline of the screenplay for the scene list: `[{ kind, level, depth, line, end,
        /// text, number, length, key, folded }]`, `kind` `section`, `scene` or `synopsis`, `length` from
        /// the last layout (a section's the total of its scenes). `folded` is a JSON array of the
        /// `key`s of the folded sections; what they hold is left out.
        #[qinvokable]
        #[cxx_name = "scriptOutlineJson"]
        fn script_outline_json(self: Pin<&mut Self>, folded: &QString) -> QString;

        /// `folded` (a JSON array of `key`s, set on the outline last seen here) as the outline of
        /// the text now names the same sections (`refold`); call before `scriptOutlineJson`.
        #[qinvokable]
        #[cxx_name = "refoldOutline"]
        fn refold_outline(self: Pin<&mut Self>, folded: &QString) -> QString;

        /// Moves the scene or section at text line `line` one place, `way` `up` or `down`
        /// (DB-21): `{ from, to, lines, line, unfold }`, the text lines `from..to` to be replaced
        /// by `lines`, `line` where the block starts then, `unfold` the `key`s of the folded
        /// sections it steps into (to open); empty where it cannot move. Changes nothing itself:
        /// the editor applies it as one edit.
        #[qinvokable]
        #[cxx_name = "moveOutline"]
        fn move_outline(self: Pin<&mut Self>, line: i32, way: &QString) -> QString;

        /// The locked versions of the screenplay (DB-40) and the colour of the revision since the
        /// last one: `{ versions: [{ id, name, date, color, colorName }], next: { color,
        /// colorName } | null }`; `color` is the file's name of the colour (`blue`), `colorName`
        /// the word in the surface's language.
        #[qinvokable]
        #[cxx_name = "versionsJson"]
        fn versions_json(self: Pin<&mut Self>) -> QString;

        /// Saves the project and locks the book as version `name` (DB-40). Empty when it is
        /// locked, else the reason in words (empty or used name, a file changed outside) for
        /// the dialog to show at its field; no undo step.
        #[qinvokable]
        #[cxx_name = "lockVersion"]
        fn lock_version(self: Pin<&mut Self>, name: &QString) -> QString;

        /// Deletes version `id` with its text (no undo step); false when it is refused.
        #[qinvokable]
        #[cxx_name = "removeVersion"]
        fn remove_version(self: Pin<&mut Self>, id: &QString) -> bool;

        /// The lines (from 0) of the session's text that are new or changed since the last
        /// version (DB-41), `[3, 4, 9]`; empty without a version. The editor sends its typing
        /// first.
        #[qinvokable]
        #[cxx_name = "revisionJson"]
        fn revision_json(self: Pin<&mut Self>) -> QString;

        /// What differs between version `from` and version `to` (empty: the book now), scene by
        /// scene (DB-42, DB-44): `[{ number, heading, status: "new" | "removed" | "changed" |
        /// "same", place: "kept" | "moved", lines: [{ change: "added" | "removed", line, text }]
        /// }]`; empty when a version is unknown.
        #[qinvokable]
        #[cxx_name = "compareJson"]
        fn compare_json(self: Pin<&mut Self>, from: &QString, to: &QString) -> QString;

        /// Writes unsaved changes to the backup; QML calls it on a timer. An error goes to the
        /// status line.
        #[qinvokable]
        fn autosave(self: Pin<&mut Self>);

        /// Answers the open question `kind`/`key` of `projectJson.questions` with the answer at
        /// position `index` of its `answers`. An answer is an undo step; a figure or place
        /// answer also goes to its file at once. False when the answer is refused.
        #[qinvokable]
        #[cxx_name = "answerQuestion"]
        fn answer_question(self: Pin<&mut Self>, kind: &QString, key: &QString, index: i32)
            -> bool;

        /// Takes the project from the backup found at open.
        #[qinvokable]
        #[cxx_name = "restoreBackup"]
        fn restore_backup(self: Pin<&mut Self>);

        /// Removes the backup found at open.
        #[qinvokable]
        #[cxx_name = "discardBackup"]
        fn discard_backup(self: Pin<&mut Self>);

        /// Shows or hides one figure, camera or light (`shown`: "shown" or "hidden").
        #[qinvokable]
        #[cxx_name = "setTrack"]
        fn set_track(self: Pin<&mut Self>, id: &QString, shown: &QString);

        /// `layer`: set, figures, cameras, lights; `shown`: "shown" or "hidden".
        #[qinvokable]
        #[cxx_name = "setLayer"]
        fn set_layer(self: Pin<&mut Self>, layer: &QString, shown: &QString);

        /// `layer` as for `setLayer`; `locked`: "locked" or "unlocked". A locked layer cannot
        /// be picked or changed.
        #[qinvokable]
        #[cxx_name = "setLock"]
        fn set_lock(self: Pin<&mut Self>, layer: &QString, locked: &QString);

        /// `layer` as for `setLayer`: takes it one step paler in the plan and in 3D (LH-15),
        /// after the faintest step back to full; `fadesJson` says where it is.
        #[qinvokable]
        #[cxx_name = "cycleFade"]
        fn cycle_fade(self: Pin<&mut Self>, layer: &QString);

        /// Saves what the plan shows (layers, cameras, figures) as a view called `name`
        /// (LH-119); false when the name is refused.
        #[qinvokable]
        #[cxx_name = "saveView"]
        fn save_view(self: Pin<&mut Self>, name: &QString) -> bool;

        /// Shows what the saved view `id` names.
        #[qinvokable]
        #[cxx_name = "applyView"]
        fn apply_view(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Deletes the saved view `id`.
        #[qinvokable]
        #[cxx_name = "removeView"]
        fn remove_view(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Says that shot `shot` needs the VFX checklist point `point`, or no longer does
        /// (LH-124); a point no longer needed is no longer done. False when refused.
        #[qinvokable]
        #[cxx_name = "setVfxNeed"]
        fn set_vfx_need(self: Pin<&mut Self>, shot: &QString, point: &QString, on: bool) -> bool;

        /// Ticks the point `point` of shot `shot` done, or open again; false for a point the
        /// shot does not need.
        #[qinvokable]
        #[cxx_name = "setVfxDone"]
        fn set_vfx_done(self: Pin<&mut Self>, shot: &QString, point: &QString, on: bool) -> bool;

        /// A new point named `name` on the project's VFX checklist (LH-125); returns its id,
        /// empty when refused.
        #[qinvokable]
        #[cxx_name = "addVfxPoint"]
        fn add_vfx_point(self: Pin<&mut Self>, name: &QString) -> QString;

        /// Names the point `id` `name`; false when refused.
        #[qinvokable]
        #[cxx_name = "renameVfxPoint"]
        fn rename_vfx_point(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool;

        /// Takes the point `id` off the list; false (and a message in `status`) while a shot
        /// needs it.
        #[qinvokable]
        #[cxx_name = "removeVfxPoint"]
        fn remove_vfx_point(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Adds `word` to the project's own list `list` (a key of `[words]`, K-24); `light`
        /// (`day` or `night`) counts for a time of day. False (and a message in `status`)
        /// when refused.
        #[qinvokable]
        #[cxx_name = "addWord"]
        fn add_word(self: Pin<&mut Self>, list: &QString, word: &QString, light: &QString) -> bool;

        /// Takes `word` off the project's own list `list`.
        #[qinvokable]
        #[cxx_name = "removeWord"]
        fn remove_word(self: Pin<&mut Self>, list: &QString, word: &QString) -> bool;

        /// Ticks the checklist point `point` of shot `shot` done because the data from the set
        /// say so (`fromSetJson.suggestions`); one undo step. False when refused.
        #[qinvokable]
        #[cxx_name = "takeSetDone"]
        fn take_set_done(self: Pin<&mut Self>, shot: &QString, point: &QString) -> bool;

        /// Changes what Klappe sets for the phones (the template, lenses, filters), written at
        /// once and outside undo. `json` has an `action` (`add_field`,
        /// `switch_field`, `remove_field`, `add_lens`, `edit_lens`, `remove_lens`,
        /// `add_filter`, `edit_filter`, `remove_filter`, `restore`) and its arguments. False
        /// when refused (the reason is in `status`).
        #[qinvokable]
        #[cxx_name = "editSet"]
        fn edit_set(self: Pin<&mut Self>, json: &QString) -> bool;

        /// A drag with the sketch pen (LH-120), in metres: every call adds the pointer's place
        /// to the stroke, `done` ends it and commits it as one undo step.
        #[qinvokable]
        #[cxx_name = "sketchDrag"]
        fn sketch_drag(
            self: Pin<&mut Self>,
            from_x: f64,
            from_y: f64,
            x: f64,
            y: f64,
            done: bool,
        ) -> bool;

        /// Takes every sketch off the plan (LH-120).
        #[qinvokable]
        #[cxx_name = "clearSketches"]
        fn clear_sketches(self: Pin<&mut Self>) -> bool;

        /// The tool in use: `select`, `wall`, `object` …; `choice` is the value picked in the
        /// tool's list (object kind, character id, lamp kind). False for an unknown tool.
        #[qinvokable]
        #[cxx_name = "setTool"]
        fn set_tool(self: Pin<&mut Self>, tool: &QString, choice: &QString) -> bool;

        /// A left drag with the tool, in metres. While `done` is false the plan shows the
        /// result only; on release it is committed. False when the drag does nothing or the
        /// edit is refused.
        #[qinvokable]
        fn drag(self: Pin<&mut Self>, from_x: f64, from_y: f64, x: f64, y: f64, done: bool)
            -> bool;

        /// A click: selects with the select tool, else sets what the tool stands for.
        #[qinvokable]
        fn place(self: Pin<&mut Self>, x: f64, y: f64) -> bool;

        /// A right click at (`x`, `y`) with any tool: selects what lies there as a click of the
        /// select tool does, but a member of the selection keeps it and empty ground clears it.
        /// False for empty ground.
        #[qinvokable]
        #[cxx_name = "selectAt"]
        fn select_at(self: Pin<&mut Self>, x: f64, y: f64) -> bool;

        /// Takes the image file at `path` (a path or a `file://` URL) as the set's background
        /// and points to the scale tool in the status line.
        #[qinvokable]
        #[cxx_name = "setBackground"]
        fn set_background(self: Pin<&mut Self>, path: &QString) -> bool;

        /// Places the image file at `path` (a path or a `file://` URL), centred at (`x`, `y`),
        /// on the notes layer (LH-18).
        #[qinvokable]
        #[cxx_name = "addImage"]
        fn add_image(self: Pin<&mut Self>, path: &QString, x: f64, y: f64) -> bool;

        /// Places the image files dropped on the plan, a JSON list of paths or `file://` URLs,
        /// in a row from (`x`, `y`) on the notes layer, in one undo step (LH-18); the first
        /// is centred there. `skipped` files of the drop were no images: the status line
        /// says how many.
        #[qinvokable]
        #[cxx_name = "addImages"]
        fn add_images(
            self: Pin<&mut Self>,
            files_json: &QString,
            skipped: i32,
            x: f64,
            y: f64,
        ) -> bool;

        /// Gives the selected image the opacity typed in percent (10 to 100) (LH-18).
        #[qinvokable]
        #[cxx_name = "setImageOpacity"]
        fn set_image_opacity(self: Pin<&mut Self>, percent: &QString) -> bool;

        /// Swaps the file of the selected image for the image file at `path` (a path or a
        /// `file://` URL); place, width, turn and opacity stay (LH-18).
        #[qinvokable]
        #[cxx_name = "replaceImage"]
        fn replace_image(self: Pin<&mut Self>, path: &QString) -> bool;

        /// Takes the background off the set.
        #[qinvokable]
        #[cxx_name = "removeBackground"]
        fn remove_background(self: Pin<&mut Self>) -> bool;

        /// Scales the background so that the two picked points are `distance` metres apart
        /// (comma or point as decimal separator). False for no two points or a bad number.
        #[qinvokable]
        fn calibrate(self: Pin<&mut Self>, distance: &QString) -> bool;

        /// Drops the points picked for a scale.
        #[qinvokable]
        #[cxx_name = "cancelScale"]
        fn cancel_scale(self: Pin<&mut Self>);

        /// The measuring tool: the pointer is at (`x`, `y`) metres; an open measurement follows
        /// it. False when nothing changed.
        #[qinvokable]
        fn hover(self: Pin<&mut Self>, x: f64, y: f64) -> bool;

        /// Drops the measurement.
        #[qinvokable]
        #[cxx_name = "cancelMeasure"]
        fn cancel_measure(self: Pin<&mut Self>);

        /// What the drawing tools draw with: names as `choicesJson` lists them. False for an
        /// unknown name.
        #[qinvokable]
        #[cxx_name = "setDrawStyle"]
        fn set_draw_style(
            self: Pin<&mut Self>,
            color: &QString,
            dash: &QString,
            fill: &QString,
        ) -> bool;

        /// Closes the area being drawn; false below three points.
        #[qinvokable]
        #[cxx_name = "finishArea"]
        fn finish_area(self: Pin<&mut Self>) -> bool;

        /// Drops the area being drawn.
        #[qinvokable]
        #[cxx_name = "cancelArea"]
        fn cancel_area(self: Pin<&mut Self>);

        /// Gives the asked note its text; false for a blank text or no question.
        #[qinvokable]
        #[cxx_name = "commitNote"]
        fn commit_note(self: Pin<&mut Self>, text: &QString) -> bool;

        /// Drops the question for a note's text.
        #[qinvokable]
        #[cxx_name = "cancelNote"]
        fn cancel_note(self: Pin<&mut Self>);

        /// Asks for the text of the selected note; false when no note is selected.
        #[qinvokable]
        #[cxx_name = "editSelectedNote"]
        fn edit_selected_note(self: Pin<&mut Self>) -> bool;

        /// Selects nothing: Escape, a change of mode.
        #[qinvokable]
        #[cxx_name = "clearSelection"]
        fn clear_selection(self: Pin<&mut Self>);

        /// Removes the selected elements.
        #[qinvokable]
        #[cxx_name = "removeSelected"]
        fn remove_selected(self: Pin<&mut Self>) -> bool;

        /// Copies the selected elements, set apart from the originals, and selects the copies.
        #[qinvokable]
        #[cxx_name = "duplicateSelected"]
        fn duplicate_selected(self: Pin<&mut Self>) -> bool;

        /// Arms the next click on the plan (`nextMark`, `markBefore`, `axisTo`) for the selected
        /// figure or camera, the hint line shows what it does; false when `canArm` is not.
        #[qinvokable]
        fn arm(self: Pin<&mut Self>, what: &QString) -> bool;

        /// Whether the selection has what `arm` needs (a figure or camera; the axis a figure).
        #[qinvokable]
        #[cxx_name = "canArm"]
        fn can_arm(self: &Self, what: &QString) -> bool;

        /// Drops what `arm` armed.
        #[qinvokable]
        #[cxx_name = "cancelArm"]
        fn cancel_arm(self: Pin<&mut Self>);

        /// Moves the selected way, when a grip of it is selected, by one grid step to the right
        /// and down (each -1, 0 or 1; LH-107). False for another selection.
        #[qinvokable]
        #[cxx_name = "nudgeWay"]
        fn nudge_way(self: Pin<&mut Self>, right: i32, down: i32) -> bool;

        /// The shape of the selected way, `smooth` or `straight`; empty when the selection has
        /// no way (LH-108).
        #[qinvokable]
        #[cxx_name = "wayCurve"]
        fn way_curve(self: &Self) -> QString;

        /// Makes the selected way `smooth` or `straight` (LH-108); false when it has none.
        #[qinvokable]
        #[cxx_name = "setWayCurve"]
        fn set_way_curve(self: Pin<&mut Self>, name: &QString) -> bool;

        /// Makes the selected way straight again; false when nothing is selected.
        #[qinvokable]
        #[cxx_name = "straightenSelected"]
        fn straighten_selected(self: Pin<&mut Self>) -> bool;

        /// Turns the selected elements by `step_deg`, clockwise when positive; several turn
        /// about the middle of them all.
        #[qinvokable]
        #[cxx_name = "turnSelected"]
        fn turn_selected(self: Pin<&mut Self>, step_deg: f64) -> bool;

        /// Gives the selected object a new width and depth (comma or point as decimal
        /// separator). False when no object is selected or a side is not a length; a refusal
        /// by the session goes to `status`.
        #[qinvokable]
        #[cxx_name = "resizeSelected"]
        fn resize_selected(self: Pin<&mut Self>, width: &QString, depth: &QString) -> bool;

        /// Gives the selected door or window a new width in metres (LH-10). False when none is
        /// selected or the text is no length; a refusal by the session goes to `status`.
        #[qinvokable]
        #[cxx_name = "setOpeningWidth"]
        fn set_opening_width(self: Pin<&mut Self>, width: &QString) -> bool;

        /// Sets `field` of the selection: `wall`, `sill`, `head`, `base`; a door's `side`, `hinge`.
        #[qinvokable]
        #[cxx_name = "setSelectedField"]
        fn set_selected_field(self: Pin<&mut Self>, field: &QString, text: &QString) -> bool;

        /// Sets the height in metres of the selected object (LH-17); an empty text takes it
        /// off. False when no object is selected or the text is no length; a refusal by the
        /// session goes to `status`.
        #[qinvokable]
        #[cxx_name = "setObjectHeight"]
        fn set_object_height(self: Pin<&mut Self>, height: &QString) -> bool;

        /// Changes the selection (LH-114 to LH-116, LH-118): `what` is `kind` (with the library
        /// kind in `arg`), `mirror`, `resetSize` for an object, `unbind` for a bound note.
        /// False when it does not fit the selection; a refusal by the session goes to `status`.
        #[qinvokable]
        #[cxx_name = "changeSelected"]
        fn change_selected(self: Pin<&mut Self>, what: &QString, arg: &QString) -> bool;

        /// Asks for the text of a note bound to the selected object, figure, mark, camera or
        /// lamp (LH-118); `commitNote` sets it. False when the selection cannot be labelled or
        /// the notes layer is locked.
        #[qinvokable]
        #[cxx_name = "labelSelected"]
        fn label_selected(self: Pin<&mut Self>) -> bool;

        /// Asks for the text of a note bound to the mark the selected camera stands at, or is
        /// leaving, at the playhead (LH-118); `commitNote` sets it. False unless a camera with
        /// two marks or more is selected, or while the notes layer is locked.
        #[qinvokable]
        #[cxx_name = "labelSelectedMark"]
        fn label_selected_mark(self: Pin<&mut Self>) -> bool;

        /// A typed measure (LH-95): the length of the wall being dragged, else the selection's height.
        #[qinvokable]
        #[cxx_name = "typeMeasure"]
        fn type_measure(self: Pin<&mut Self>, text: &QString) -> bool;

        /// Selects the next object without a height (LH-93), in 3D the view follows; false if none.
        #[qinvokable]
        #[cxx_name = "nextMissingHeight"]
        fn next_missing_height(self: Pin<&mut Self>) -> bool;

        /// Gives the selected drawing a colour, line and fill (LH-19), named as `choicesJson`
        /// lists them. False when no drawing is selected or a name is unknown.
        #[qinvokable]
        #[cxx_name = "setDrawingStyle"]
        fn set_drawing_style(
            self: Pin<&mut Self>,
            color: &QString,
            dash: &QString,
            fill: &QString,
        ) -> bool;

        /// Sets one field of the selected camera (LH-32): `field` is `body` (a body id of
        /// `choicesJson`), `sensor` (mm), `lens` (mm) or `aspect` (`2,39` or `16:9`). False
        /// when no camera is selected or the value is not usable; a refusal by the session
        /// goes to `status`.
        #[qinvokable]
        #[cxx_name = "setCameraField"]
        fn set_camera_field(self: Pin<&mut Self>, field: &QString, value: &QString) -> bool;
        /// Sets one field of the selected lamp (LH-50, LH-51): `field` is `kind` (a kind's
        /// file name), `preset` (a lamp id of `choicesJson.light`), `facing`, `beam` (degrees),
        /// `power` (W) or `temp` (K). False when no lamp is selected or the value is not
        /// usable; a refusal by the session goes to `status`.
        #[qinvokable]
        #[cxx_name = "setLightField"]
        fn set_light_field(self: Pin<&mut Self>, field: &QString, value: &QString) -> bool;
        /// The fields of the selected mark (a figure's, or a camera's) as JSON: `kind`
        /// (`figure` or `camera`), `pose`, `arrival` (`walk`, `appear`) and `departure` (`stay`,
        /// `leave`), each empty for a camera, `hold` in seconds, `hasWay`,
        /// `pace` in m/s (null without time on the way), `height` in m and `tilt` in degrees
        /// (null for a figure), `rig` (empty for a figure) and `lens` in mm (null for a figure
        /// and a camera mark that states none). `{}` for any other selection.
        #[qinvokable]
        #[cxx_name = "markInfo"]
        fn mark_info(self: &Self) -> QString;

        /// What the context menu offers for the selection, as JSON: `layer` (name, empty for
        /// none or several), and `remove`, `duplicate`, `turn`, `straighten` (the command
        /// would change something), `note` and `shot` (one note or one camera is selected),
        /// `nextMark`, `markBefore` and `axisTo` (what `arm` can arm for the selection) and
        /// `way` (`smooth` or `straight` for a selected way, else empty).
        #[qinvokable]
        #[cxx_name = "menuInfo"]
        fn menu_info(self: &Self) -> QString;

        /// Sets lens height (m) and tilt (degrees, positive looks up) of the selected camera
        /// mark (LH-34), comma or point as decimal separator. False for another selection or
        /// a text that is no number; a refusal by the session (limits) goes to `status`.
        #[qinvokable]
        #[cxx_name = "setCameraAim"]
        fn set_camera_aim(self: Pin<&mut Self>, height: &QString, tilt: &QString) -> bool;

        /// Sets the pose (`standing`, `sitting`, `lying`) of the selected figure mark. False for
        /// another selection or name; a refusal by the session goes to `status`.
        #[qinvokable]
        #[cxx_name = "setMarkPose"]
        fn set_mark_pose(self: Pin<&mut Self>, pose: &QString) -> bool;

        /// Sets the pause in seconds (comma or point as decimal separator, zero or more) at the
        /// selected mark. False for another selection or a text that is no time.
        #[qinvokable]
        #[cxx_name = "setMarkHold"]
        fn set_mark_hold(self: Pin<&mut Self>, seconds: &QString) -> bool;

        /// Sets how the figure comes to the selected mark: `walk` or `appear` (LH-26). False for
        /// another selection or name; a refusal by the session goes to `status`.
        #[qinvokable]
        #[cxx_name = "setMarkArrival"]
        fn set_mark_arrival(self: Pin<&mut Self>, arrival: &QString) -> bool;

        /// Sets what the figure does after the selected mark: `stay` or `leave` (LH-26). False
        /// for another selection or name; a refusal by the session goes to `status`.
        #[qinvokable]
        #[cxx_name = "setMarkDeparture"]
        fn set_mark_departure(self: Pin<&mut Self>, departure: &QString) -> bool;

        /// Sets the rig (`tripod`, `dolly`, `track`, `rickshaw`, `crane`, `handheld`, `gimbal`,
        /// `drone`) of the selected camera mark (LH-33). False for another selection or name; a refusal by the
        /// session (a tripod that would have to move) goes to `status`.
        #[qinvokable]
        #[cxx_name = "setMarkRig"]
        fn set_mark_rig(self: Pin<&mut Self>, rig: &QString) -> bool;

        /// Sets the lens in mm (comma or point as decimal separator) at the selected camera
        /// mark; an empty text states none (LH-33). False for another selection or a text that
        /// is no number; a refusal by the session (limits) goes to `status`.
        #[qinvokable]
        #[cxx_name = "setMarkLens"]
        fn set_mark_lens(self: Pin<&mut Self>, lens: &QString) -> bool;

        /// Lets the figure with id `figure` (empty: none) carry the selected object from its mark
        /// on (LH-24). False for another selection or a figure the plan does not have.
        #[qinvokable]
        #[cxx_name = "setMarkCarrier"]
        fn set_mark_carrier(self: Pin<&mut Self>, figure: &QString) -> bool;

        /// Times the way to the selected figure mark for `walk`, `run` or a typed speed in m/s.
        /// False for another selection or a refused text; the first mark is refused by the session.
        #[qinvokable]
        #[cxx_name = "setMarkPace"]
        fn set_mark_pace(self: Pin<&mut Self>, pace: &QString) -> bool;

        /// Files the selected object, with its size and shape, in the project's library under
        /// `name`. False for no object or a blank name.
        #[qinvokable]
        #[cxx_name = "saveToLibrary"]
        fn save_to_library(self: Pin<&mut Self>, name: &QString) -> bool;

        /// Renames and regroups the project's own library entry `kind`. False for a blank
        /// name or an entry that is not the project's.
        #[qinvokable]
        #[cxx_name = "editLibraryItem"]
        fn edit_library_item(
            self: Pin<&mut Self>,
            kind: &QString,
            name: &QString,
            group: &QString,
        ) -> bool;

        /// Deletes the project's own library entry `kind`; placed objects stay.
        #[qinvokable]
        #[cxx_name = "removeLibraryItem"]
        fn remove_library_item(self: Pin<&mut Self>, kind: &QString) -> bool;

        /// Takes the objects (`kind` "objects") or templates ("templates") of the file `path` (a
        /// path or a `file://` URL) into the project; the result goes to `status`.
        #[qinvokable]
        #[cxx_name = "importLibrary"]
        fn import_library(self: Pin<&mut Self>, path: &QString, kind: &QString) -> bool;

        /// Writes the project's own objects or templates (`kind` as for `importLibrary`) to the
        /// file `path`; the result goes to `status`.
        #[qinvokable]
        #[cxx_name = "exportLibrary"]
        fn export_library(self: Pin<&mut Self>, path: &QString, kind: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "setSnapping"]
        fn set_snapping(self: Pin<&mut Self>, on: bool);

        /// Whether the plan shows the walls' lengths outside the build mode, which always shows
        /// them (D-48). The window keeps it over projects.
        #[qinvokable]
        #[cxx_name = "setLengths"]
        fn set_lengths(self: Pin<&mut Self>, on: bool);

        /// The time a timeline drag of `grab` (`kind:index:id`, see `retime.rs`) ends at, snapped
        /// (`snap`: `tenths` or `free`) and kept between the neighbours.
        #[qinvokable]
        #[cxx_name = "dragTime"]
        fn drag_time(self: &Self, grab: &QString, seconds: f64, snap: &QString) -> f64;

        /// Ends such a drag: moves the mark or shot edge, one undo step; false if refused.
        #[qinvokable]
        #[cxx_name = "dropTime"]
        fn drop_time(self: Pin<&mut Self>, grab: &QString, seconds: f64, snap: &QString) -> bool;

        /// Moves what the selection holds on the timeline by `delta_s` (`what`: `mark` of the
        /// selected figure mark, `shot-from` or `shot-to` of the selected shot, or a mark the
        /// timeline picked as `dragTime` names it, e.g. `camera:1:a`), one undo step; false if
        /// nothing of that kind is selected or the move is refused.
        #[qinvokable]
        #[cxx_name = "nudgeTime"]
        fn nudge_time(self: Pin<&mut Self>, what: &QString, delta_s: f64) -> bool;

        /// The working mode of the window (`build`, `stage`, `resolve`, `draw`, D-01): what the
        /// plan draws depends on it (D-48). An unknown name changes nothing.
        #[qinvokable]
        #[cxx_name = "setMode"]
        fn set_mode(self: Pin<&mut Self>, mode: &QString);

        #[qinvokable]
        #[cxx_name = "setGrid"]
        fn set_grid(self: Pin<&mut Self>, name: &QString);

        /// A drag was aborted: shows the committed plan again.
        #[qinvokable]
        #[cxx_name = "cancelDrag"]
        fn cancel_drag(self: Pin<&mut Self>);

        /// Writes an export to `path` (a `file://` URL); the result goes to `status`. `kind` is
        /// `pdf`, `png`, `svg`, `csv`, `view3d` or `camera` (PNG of that view); `order` orders the
        /// shot list of PDF and CSV; `paper` (`a4-portrait` …) is the sheet of PDF, PNG, SVG, frames.
        #[qinvokable]
        #[cxx_name = "exportTo"]
        fn export_to(
            self: Pin<&mut Self>,
            kind: &QString,
            order: &QString,
            paper: &QString,
            path: &QString,
        ) -> bool;

        /// Writes the playback as MP4 (LH-84) to `path` (a `file://` URL): `fps` frames per
        /// second, `size` one of the project view's `video_sizes` (`1080p`), `range` `whole`,
        /// `shot` (the shot `shot`, an id) or `span` (`from_s` to `to_s`). Runs on a thread of
        /// its own: the progress and the result go to `status`, `videoRunning` is true
        /// meanwhile. `true` if it started.
        #[qinvokable]
        #[cxx_name = "exportVideo"]
        fn export_video(
            self: Pin<&mut Self>,
            fps: i32,
            size: &QString,
            range: &QString,
            shot: &QString,
            from_s: f64,
            to_s: f64,
            path: &QString,
        ) -> bool;

        /// Stops the video being written: no video and no part file stay, `status` says it
        /// was stopped. Nothing without one.
        #[qinvokable]
        #[cxx_name = "cancelVideo"]
        fn cancel_video(self: Pin<&mut Self>);

        /// Makes `materialJson` for the source `source` (D-68); the one in view when empty.
        #[qinvokable]
        #[cxx_name = "materialShow"]
        fn material_show(self: Pin<&mut Self>, source: &QString);

        /// Adds the folder (a path or `file://` URL) as a source named after it and reads it.
        /// Returns its id, empty when refused.
        #[qinvokable]
        #[cxx_name = "materialAdd"]
        fn material_add(self: Pin<&mut Self>, folder: &QString) -> QString;

        /// Reads the source's folder again on a thread of its own: `materialBusy` names the
        /// source until it is done, `materialNotice` a program that is missing. `true` if it
        /// started.
        #[qinvokable]
        #[cxx_name = "materialRescan"]
        fn material_rescan(self: Pin<&mut Self>, source: &QString) -> bool;

        /// Looks for a card offload of this machine that was not read in yet (D-70): its first
        /// target becomes a source, if none has that folder, and is read on a thread of its
        /// own. Cheap when the report did not change; the window calls it every few seconds.
        #[qinvokable]
        #[cxx_name = "checkAbzug"]
        fn check_abzug(self: Pin<&mut Self>);

        /// Stops waiting for the card offloads that wait for their drive: they count as read in,
        /// unread (D-70).
        #[qinvokable]
        #[cxx_name = "offloadGiveUp"]
        fn offload_give_up(self: Pin<&mut Self>);

        /// Takes the suggestion `key` of the recording.
        #[qinvokable]
        #[cxx_name = "materialAccept"]
        fn material_accept(
            self: Pin<&mut Self>,
            source: &QString,
            recording: &QString,
            key: &QString,
        ) -> bool;

        /// Turns the suggestion `key` of the recording down for good.
        #[qinvokable]
        #[cxx_name = "materialReject"]
        fn material_reject(
            self: Pin<&mut Self>,
            source: &QString,
            recording: &QString,
            key: &QString,
        ) -> bool;

        /// The role of the recording, an id of `materialJson.roles`; empty clears it.
        #[qinvokable]
        #[cxx_name = "materialRole"]
        fn material_role(
            self: Pin<&mut Self>,
            source: &QString,
            recording: &QString,
            role: &QString,
        ) -> bool;

        /// Where the recording belongs: scene and shot ids (empty for none), the take as typed.
        #[qinvokable]
        #[cxx_name = "materialAssign"]
        fn material_assign(
            self: Pin<&mut Self>,
            source: &QString,
            recording: &QString,
            scene: &QString,
            shot: &QString,
            take: &QString,
        ) -> bool;

        /// Gives up a file the last reading did not find (path as in `materialJson`).
        #[qinvokable]
        #[cxx_name = "materialForget"]
        fn material_forget(self: Pin<&mut Self>, source: &QString, path: &QString) -> bool;

        /// What sorting the source into folders would do (D-68, M4), as JSON (`SortPreview`);
        /// nothing moves. Empty `folders` (the template) takes the project's own with its choice for the
        /// proxies. Empty when refused, the status line says why.
        #[qinvokable]
        #[cxx_name = "materialSortPreview"]
        fn material_sort_preview(
            self: Pin<&mut Self>,
            source: &QString,
            folders: &QString,
            proxy_folder: bool,
        ) -> QString;

        /// Sorts the source into folders on a thread of its own (`materialBusy`, as for
        /// `materialRescan`). `shown` is `plan` of the preview: when the plan is
        /// another one by now, nothing moves. `true` if it started.
        #[qinvokable]
        #[cxx_name = "materialSort"]
        fn material_sort(
            self: Pin<&mut Self>,
            source: &QString,
            folders: &QString,
            proxy_folder: bool,
            shown: &QString,
        ) -> bool;

        /// Takes the last sorting of the source back, if it is still `shown`
        /// (`materialJson.undo_id`), on a thread of its own. `true` if it started.
        #[qinvokable]
        #[cxx_name = "materialSortUndo"]
        fn material_sort_undo(self: Pin<&mut Self>, source: &QString, shown: &QString) -> bool;

        /// `materialSortPreview` for copying the source into the folder `target` (a file URL):
        /// also size, free room and why the target does not do (D-80).
        #[qinvokable]
        #[cxx_name = "materialCopyPreview"]
        fn material_copy_preview(
            self: Pin<&mut Self>,
            source: &QString,
            folders: &QString,
            proxy_folder: bool,
            target: &QString,
        ) -> QString;

        /// Copies the source into `target` and makes the copy the source, on a thread of its
        /// own (`materialBusy`, `materialCopying`). The end stands in `materialNotice`.
        #[qinvokable]
        #[cxx_name = "materialCopy"]
        fn material_copy(
            self: Pin<&mut Self>,
            source: &QString,
            folders: &QString,
            proxy_folder: bool,
            shown: &QString,
            target: &QString,
        ) -> bool;

        /// Stops the copy that runs; nothing of the source changes.
        #[qinvokable]
        #[cxx_name = "materialCopyCancel"]
        fn material_copy_cancel(self: Pin<&mut Self>);

        /// Gives up the run of Klecks on `device` that keeps recordings from being sorted.
        #[qinvokable]
        #[cxx_name = "materialDropRun"]
        fn material_drop_run(self: Pin<&mut Self>, device: &QString) -> bool;

        /// The file URL an export of `kind` is offered under: next to the project
        /// folder, named by the plan; empty without a project.
        #[qinvokable]
        #[cxx_name = "exportFile"]
        fn export_file(self: Pin<&mut Self>, kind: &QString) -> QString;

        /// Writes the report `report` (`szenen` …) as `format` (`pdf`, `csv`, `ods`, `xlsx`)
        /// to `path` (a `file://` URL); the result goes to `status`.
        #[qinvokable]
        #[cxx_name = "exportReport"]
        fn export_report(
            self: Pin<&mut Self>,
            report: &QString,
            format: &QString,
            path: &QString,
        ) -> bool;

        /// Writes the hits of a search (K-81) as a report with scene, page, kind and line, as
        /// `exportReport` does; `find`, `matching`, `speaker` and `kind` are those of
        /// `findInScript`. The text typed is sent first (`flush`), the hits are the session's.
        #[qinvokable]
        #[cxx_name = "exportHits"]
        fn export_hits(
            self: Pin<&mut Self>,
            find: &QString,
            matching: &QString,
            speaker: &QString,
            kind: &QString,
            format: &QString,
            path: &QString,
        ) -> bool;

        /// Writes the dialogue report (DB-52) of the character `figure` (an id) as `format`
        /// to `path`, as `exportReport`.
        #[qinvokable]
        #[cxx_name = "exportDialogue"]
        fn export_dialogue(
            self: Pin<&mut Self>,
            figure: &QString,
            format: &QString,
            path: &QString,
        ) -> bool;

        /// The characters with a reply in the book, most replies first, as
        /// `[{ id, name, replies }]`; the choice before the dialogue report. A book without a
        /// reply says so on the status line.
        #[qinvokable]
        #[cxx_name = "dialogueFigures"]
        fn dialogue_figures(self: Pin<&mut Self>) -> QString;

        /// The characters `exportScript` can print sides of, `[{ name, replies }]` (K-12).
        #[qinvokable]
        #[cxx_name = "sidesFigures"]
        fn sides_figures(self: Pin<&mut Self>) -> QString;

        /// The tables of the report `report` (`szenen` …) for the window to show, as
        /// `{ tables: [{ title, head, rows }] }`: the cells of the file, from the same code.
        /// `figure` is the character (an id) of the dialogue report, empty for any other. A
        /// report that cannot be made is `{ error }` with the session's text.
        #[qinvokable]
        #[cxx_name = "reportTables"]
        fn report_tables(self: Pin<&mut Self>, report: &QString, figure: &QString) -> QString;

        /// The figures over the running time (K-76) as `{ course: { scenes, rows } }` in the
        /// order `order` (`auftritt` or `szenen`), or `{ error }`.
        #[qinvokable]
        #[cxx_name = "figureCourse"]
        fn figure_course(self: Pin<&mut Self>, order: &QString) -> QString;

        /// Writes them to `path` as `format`, drawn as PDF, else as a table.
        #[qinvokable]
        #[cxx_name = "exportCourse"]
        fn export_course(
            self: Pin<&mut Self>,
            order: &QString,
            format: &QString,
            path: &QString,
        ) -> bool;

        /// The file URL a report is offered under: next to the project folder, named by the
        /// report as a PDF; empty without a project.
        #[qinvokable]
        #[cxx_name = "reportFile"]
        fn report_file(self: Pin<&mut Self>, report: &QString) -> QString;

        /// The print dialog's request (D-81) is one JSON object: `{ paper, numbers, revisions,
        /// scope, selection, highlight: [name], recipients: [name], lines }`. `scope` (K-12)
        /// is `book`, `scenes`, `pages` (`selection` is the list), `sides` (`selection` is the
        /// character) or `changed` (the pages changed since the last locked version); `lines`
        /// is `pageLinesJson`'s object if changed, else null.
        ///
        /// Writes it as PDF to `path` (DB-70), for at most one recipient; the project keeps
        /// paper and lines once the file is written. The result goes to `status`.
        #[qinvokable]
        #[cxx_name = "exportScript"]
        fn export_script(self: Pin<&mut Self>, request: &QString, path: &QString) -> bool;

        /// `exportScript` once per recipient into `folder`: `{ done, exist: [file] }`.
        /// `existing` is `keep` (files in the way are named in `exist`, nothing is written) or
        /// `overwrite`.
        #[qinvokable]
        #[cxx_name = "exportScriptFolder"]
        fn export_script_folder(
            self: Pin<&mut Self>,
            request: &QString,
            folder: &QString,
            existing: &QString,
        ) -> QString;

        /// Lays out the pages of the request for the first recipient, writing nothing:
        /// `{ error, pages, page }`, `page` the one to show after `shown` (-1: none yet). With
        /// an `error` the pages before are kept.
        #[qinvokable]
        #[cxx_name = "previewScript"]
        fn preview_script(self: Pin<&mut Self>, request: &QString, shown: i32) -> QString;

        /// Page `index` (from 0) of the last `previewScript`, as `scriptPrintJson` words it.
        #[qinvokable]
        #[cxx_name = "previewPage"]
        fn preview_page(&self, index: i32) -> QString;

        /// `{ count, url }`: how many files the request makes and the file offered.
        #[qinvokable]
        #[cxx_name = "printTarget"]
        fn print_target(self: Pin<&mut Self>, request: &QString) -> QString;

        /// Who a screenplay can go to (K-16), `[{ name, note }]`.
        #[qinvokable]
        #[cxx_name = "recipientList"]
        fn recipient_list(self: Pin<&mut Self>) -> QString;

        /// The colours of highlighted figures (K-15) in their order, `["#rrggbb"]`.
        #[qinvokable]
        #[cxx_name = "highlightColors"]
        fn highlight_colors(&self) -> QString;

        /// The head and foot of the screenplay PDF (K-38): `{ top_left, top_center, top_right,
        /// bottom_left, bottom_center, bottom_right, first_page, placeholders: [{ name, token }]
        /// }`, the placeholders in the window's words.
        #[qinvokable]
        #[cxx_name = "pageLinesJson"]
        fn page_lines_json(self: Pin<&mut Self>) -> QString;

        /// Writes the treatment (K-18) as PDF to `path` on `paper` (`a4`, `letter`; the project
        /// keeps its own); the status names the scenes left out for want of a synopsis.
        #[qinvokable]
        #[cxx_name = "exportTreatment"]
        fn export_treatment(self: Pin<&mut Self>, paper: &QString, path: &QString) -> bool;

        /// The file URL the screenplay is offered under as `extension` says (`pdf`, `fdx`, `fadein`, `osf`):
        /// next to the project folder, named by the project's title; empty without a project.
        #[qinvokable]
        #[cxx_name = "scriptFile"]
        fn script_file(self: Pin<&mut Self>, extension: &QString) -> QString;

        /// The files the screenplay can be written as, as JSON (`[{ id, extension }]`) in the
        /// order the menu offers them; the same without a project.
        #[qinvokable]
        #[cxx_name = "scriptFormats"]
        fn script_formats(self: &Self) -> QString;

        /// Writes the screenplay as a Word file to `path` (K-13): `numbers` `shown` or `hidden`
        /// (scene numbers at both sides), `notes` `comments` or `left`. A name typed without
        /// `.docx` gets it and never replaces a file. False if refused.
        #[qinvokable]
        #[cxx_name = "exportScriptWord"]
        fn export_script_word(
            self: Pin<&mut Self>,
            numbers: &QString,
            notes: &QString,
            path: &QString,
        ) -> bool;

        /// The reports, as JSON (`[{ id, key }]`: `key` is the catalogue key of the name) in the
        /// order the menu offers them; the same without a project. Which can be written now is
        /// `reports_ready` of the project view.
        #[qinvokable]
        #[cxx_name = "reportList"]
        fn report_list(self: &Self) -> QString;

        /// Writes the screenplay as a file of `format` (an id of `scriptFormats`:
        /// `fdx`, `fadeIn`, `osf`; DB-72, K-07, K-09) to `path`; the status says where it went and
        /// what the format has no place for (notes, sections, …). A name typed without the
        /// extension of the format gets it and never replaces a file. False if refused.
        #[qinvokable]
        #[cxx_name = "exportScriptFile"]
        fn export_script_file(self: Pin<&mut Self>, format: &QString, path: &QString) -> bool;

        /// Sets how the screenplay is paged and numbered (`[script]` of the project; `Overview.script`
        /// shows it): `language` (`de`, `en`, empty for not chosen), `words` (`local`,
        /// `international`), `paper`, `contd` ("(CONT'D) after action"; `on`, `off`), `numbering` (`automatic`,
        /// `locked`), the number of the `first` scene and `continued` (scenes over a page break
        /// are marked; `on`, `off`). The paper and the rest are no undo step.
        /// False if refused.
        #[qinvokable]
        #[cxx_name = "setScriptSetup"]
        fn set_script_setup(
            self: Pin<&mut Self>,
            language: &QString,
            words: &QString,
            paper: &QString,
            contd: &QString,
            slack: &QString,
            numbering: &QString,
            first: i32,
            continued: &QString,
        ) -> bool;

        /// What a tooltip says about a plan element (`camera:a` …), as JSON.
        #[qinvokable]
        fn describe(self: &Self, key: &QString) -> QString;

        /// Serves the assistant's tools (MCP, D-65) on the project shown, from a socket only
        /// this user can open; does nothing while another window serves.
        #[qinvokable]
        #[cxx_name = "serveAssistant"]
        fn serve_assistant(self: Pin<&mut Self>);

        /// An assistant's call comes (D-65): what the editor holds of the screenplay goes to
        /// the session first, so the tools read and change the text as typed.
        #[qsignal]
        #[cxx_name = "assistantCalls"]
        fn assistant_calls(self: Pin<&mut Self>);

        /// An assistant changes the screenplay (D-65): the editor shows it and puts `text` in
        /// place of `from` to `to` (UTF-16 positions of `scriptText`) as one step of its
        /// history, then sends it to the session. The call's answer says whether it did.
        #[qsignal]
        #[cxx_name = "assistantEditsScript"]
        fn assistant_edits_script(self: Pin<&mut Self>, from: i32, to: i32, text: &QString);

        /// Takes the list stored in the settings (`recentStore`) and shows it in `recentJson`.
        #[qinvokable]
        #[cxx_name = "loadRecent"]
        fn load_recent(self: Pin<&mut Self>, stored: &QString);

        /// Takes a project out of the list of recent ones.
        #[qinvokable]
        #[cxx_name = "forgetRecent"]
        fn forget_recent(self: Pin<&mut Self>, path: &QString);

        /// Gives the recent project in `path` a new title and the folder the name
        /// `<title>.klappe` (D-67); the list follows. An error goes to `status`.
        #[qinvokable]
        #[cxx_name = "renameRecent"]
        fn rename_recent(self: Pin<&mut Self>, path: &QString, title: &QString) -> bool;

        /// Gives the open project the title and the folder name `<title>.klappe` (D-67): saves
        /// first, goes on in the renamed folder and puts it in the list of recent projects in
        /// place of the old one. An error goes to `status`; a file changed outside and here
        /// asks the question of `outsideFiles` and gives false.
        #[qinvokable]
        #[cxx_name = "renameFolder"]
        fn rename_folder(self: Pin<&mut Self>, title: &QString) -> bool;

        /// Moves the open project's folder into the folder `parent` (a path or a `file://`
        /// URL; D-67), as `renameFolder` does.
        #[qinvokable]
        #[cxx_name = "moveFolder"]
        fn move_folder(self: Pin<&mut Self>, parent: &QString) -> bool;

        /// Packs the recent project in `path` into a ZIP beside it, trashes the folder and
        /// takes it off the list; an error goes to `status`.
        #[qinvokable]
        #[cxx_name = "archiveRecent"]
        fn archive_recent(self: Pin<&mut Self>, path: &QString) -> bool;

        /// Moves the recent project in `path` to the trash and takes it off the list; an
        /// error goes to `status`.
        #[qinvokable]
        #[cxx_name = "trashRecent"]
        fn trash_recent(self: Pin<&mut Self>, path: &QString) -> bool;

        /// Makes an empty project in the folder `path` (a path or a `file://` URL) and opens
        /// it; an error goes to `status`.
        #[qinvokable]
        #[cxx_name = "createProject"]
        fn create_project(self: Pin<&mut Self>, path: &QString, title: &QString) -> bool;

        /// Opens the project folder `path`; the open one is backed up first.
        #[qinvokable]
        #[cxx_name = "openProject"]
        fn open_project(self: Pin<&mut Self>, path: &QString) -> bool;

        /// Closes the project (unsaved changes go to the backup); false if that fails.
        #[qinvokable]
        #[cxx_name = "closeProject"]
        fn close_project(self: Pin<&mut Self>) -> bool;

        /// Opens the user's copy of the example in the language of the window, made first if it
        /// is not there; an error goes to `status`.
        #[qinvokable]
        #[cxx_name = "openExample"]
        fn open_example(self: Pin<&mut Self>) -> bool;

        /// Opens a new project with one scene and its empty plan, in the data folder; an
        /// error goes to `status`.
        #[qinvokable]
        #[cxx_name = "openBlank"]
        fn open_blank(self: Pin<&mut Self>) -> bool;

        /// Shows the scene `id`.
        #[qinvokable]
        #[cxx_name = "selectScene"]
        fn select_scene(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Empties the status line (a form opens without the last error).
        #[qinvokable]
        #[cxx_name = "clearStatus"]
        fn clear_status(self: Pin<&mut Self>);

        /// Where a scene (`kind` `scene`: time of day, plans, shots, cast) or a character
        /// (`character`: the scenes it plays in) occurs, as JSON (`null` for an unknown scene).
        #[qinvokable]
        #[cxx_name = "usesOf"]
        fn uses_of(self: &Self, kind: &QString, id: &QString) -> QString;

        /// What the new number and heading of scene `id` would change in the script text,
        /// as JSON `[{ kind, from, to, count }]`; empty when the text stays.
        #[qinvokable]
        #[cxx_name = "sceneChanges"]
        fn scene_changes(self: &Self, id: &QString, number: &QString, heading: &QString)
            -> QString;

        /// The same for the new name and other names (a JSON array of strings, DB-50) of
        /// character `id`; a cue no character answers to then has kind `unknown`.
        #[qinvokable]
        #[cxx_name = "characterChanges"]
        fn character_changes(
            self: &Self,
            id: &QString,
            name: &QString,
            aliases: &QString,
        ) -> QString;

        /// The cues that taking the mark "no character" from `name` leaves unknown (DB-50).
        #[qinvokable]
        #[cxx_name = "notFigureChanges"]
        fn not_figure_changes(self: &Self, name: &QString) -> QString;

        /// The project view's changes. False when refused; the reason goes to `status`.
        #[qinvokable]
        #[cxx_name = "addScene"]
        fn add_scene(
            self: Pin<&mut Self>,
            number: &QString,
            heading: &QString,
            location: &QString,
        ) -> bool;

        /// `sun` is a JSON array of the texts date, time and offset from UTC (LH-52).
        #[qinvokable]
        #[cxx_name = "editScene"]
        fn edit_scene(
            self: Pin<&mut Self>,
            id: &QString,
            number: &QString,
            heading: &QString,
            location: &QString,
            sun: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeScene"]
        fn remove_scene(self: Pin<&mut Self>, id: &QString) -> bool;

        /// `venue` is `indoor` or `outdoor` (D-58). Sizes and the room height are text in
        /// metres (`8,5`); `site` is a JSON array of the
        /// texts latitude, longitude and north in degrees, all blank is no place (LH-52). Returns the
        /// new location's id, empty when refused.
        #[qinvokable]
        #[cxx_name = "addLocation"]
        fn add_location(
            self: Pin<&mut Self>,
            name: &QString,
            venue: &QString,
            width: &QString,
            depth: &QString,
            height: &QString,
            site: &QString,
        ) -> QString;

        #[qinvokable]
        #[cxx_name = "editLocation"]
        fn edit_location(
            self: Pin<&mut Self>,
            id: &QString,
            name: &QString,
            venue: &QString,
            width: &QString,
            depth: &QString,
            height: &QString,
            site: &QString,
        ) -> bool;

        /// What a new location made for the scripted location `place` (`""`: for the scene on
        /// view) starts as, `indoor` or `outdoor` (D-58).
        #[qinvokable]
        #[cxx_name = "newVenue"]
        fn new_venue(self: &Self, place: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "removeLocation"]
        fn remove_location(self: Pin<&mut Self>, id: &QString) -> bool;

        /// The question before deleting the location `id`, worded in the surface's language: it
        /// names the scripted locations, scenes and plans the delete changes (D-56). Empty when
        /// there is no such location.
        #[qinvokable]
        #[cxx_name = "removeLocationAsk"]
        fn remove_location_ask(self: &Self, id: &QString) -> QString;

        /// `color` is a role name (`purple`, `blue` …); `group` is the head count of a group
        /// of extras, 0 for a single person; `size` the diameter as typed (LH-25), blank: standard.
        /// Answers with the new character's id, empty when refused.
        #[qinvokable]
        #[cxx_name = "addCharacter"]
        fn add_character(
            self: Pin<&mut Self>,
            name: &QString,
            label: &QString,
            color: &QString,
            group: u32,
            size: &QString,
        ) -> QString;

        #[qinvokable]
        #[cxx_name = "editCharacter"]
        fn edit_character(
            self: Pin<&mut Self>,
            id: &QString,
            name: &QString,
            label: &QString,
            color: &QString,
            group: u32,
            size: &QString,
            aliases: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeCharacter"]
        fn remove_character(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Marks the cue `name` as no character, or takes the mark away (DB-50).
        #[qinvokable]
        #[cxx_name = "addNotFigure"]
        fn add_not_figure(self: Pin<&mut Self>, name: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "removeNotFigure"]
        fn remove_not_figure(self: Pin<&mut Self>, name: &QString) -> bool;

        /// Whether `a` and `b` are the same character name, as the session compares them.
        #[qinvokable]
        #[cxx_name = "sameFigureName"]
        fn same_figure_name(self: &Self, a: &QString, b: &QString) -> bool;

        /// Whether `a` and `b` are the same place name, as the session compares them.
        #[qinvokable]
        #[cxx_name = "samePlaceName"]
        fn same_place_name(self: &Self, a: &QString, b: &QString) -> bool;

        /// The name the session makes of `capitals`: `HAFEN` gives `Hafen`.
        #[qinvokable]
        #[cxx_name = "nameFromCapitals"]
        fn name_from_capitals(self: &Self, capitals: &QString) -> QString;

        /// Changes scripted location `id` (D-21): `variants` is a JSON array of other spellings
        /// in a heading, an empty `location` means no shooting location yet, an empty `group`
        /// the one the name gives.
        #[qinvokable]
        #[cxx_name = "editPlace"]
        fn edit_place(
            self: Pin<&mut Self>,
            id: &QString,
            name: &QString,
            variants: &QString,
            location: &QString,
            group: &QString,
        ) -> bool;

        /// `editPlace` that also names the place anew in every heading of the book that calls
        /// it, and empties the list of other spellings; list and book are one undo step (K-30).
        #[qinvokable]
        #[cxx_name = "editPlaceInBook"]
        fn edit_place_in_book(
            self: Pin<&mut Self>,
            id: &QString,
            name: &QString,
            location: &QString,
            group: &QString,
        ) -> bool;

        /// Whether `editPlace` would take this name and these spellings (a JSON array) for place
        /// `id`: none empty, given twice or another place's.
        #[qinvokable]
        #[cxx_name = "placeEditOk"]
        fn place_edit_ok(self: &Self, id: &QString, name: &QString, variants: &QString) -> bool;

        /// Takes scripted location `id` out of the list; refused while a heading names it.
        #[qinvokable]
        #[cxx_name = "removePlace"]
        fn remove_place(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Shoots the scene on view at `location`; empty: as its scripted location (D-21).
        #[qinvokable]
        #[cxx_name = "shootSceneAt"]
        fn shoot_scene_at(self: Pin<&mut Self>, location: &QString) -> bool;

        /// The shooting schedule (D-79) as JSON: `{ versions: [{ id, name, active }], shown }`,
        /// `shown` the version `id`, else the active one (null without any), its scenes on no
        /// day ordered by the JSON list of sort keys `sort`; `choices` what the dialogs offer.
        /// Empty without a project. Ask again when `sessionRevision` changes. The reports of the
        /// schedule (N-24, N-25) are of the version last asked for by id.
        #[qinvokable]
        #[cxx_name = "scheduleJson"]
        fn schedule_json(self: Pin<&mut Self>, id: &QString, sort: &QString) -> QString;

        /// What a `RoughPlan` or `SplitDays` edit as JSON would give, as `PlanPreview`; empty
        /// when it would be refused.
        #[qinvokable]
        #[cxx_name = "previewSchedule"]
        fn preview_schedule(self: &Self, edit: &QString) -> QString;

        /// Makes one change of the schedule, a `ScheduleEdit` as JSON; one undo step.
        #[qinvokable]
        #[cxx_name = "editSchedule"]
        fn edit_schedule(self: Pin<&mut Self>, edit: &QString) -> bool;

        /// Makes one change of the strands or stamps (K-43), a `StrandEdit` as JSON; one undo
        /// step.
        #[qinvokable]
        #[cxx_name = "editStrand"]
        fn edit_strand(self: Pin<&mut Self>, edit: &QString) -> bool;

        /// Makes one change of the blocked times of a person or location (N-51), a
        /// `BlockedEdit` as JSON; one undo step.
        #[qinvokable]
        #[cxx_name = "editBlocked"]
        fn edit_blocked(self: Pin<&mut Self>, edit: &QString) -> bool;

        /// A new element of the breakdown (D-22); `category` is a name as `prop`. Returns its id,
        /// empty when refused.
        #[qinvokable]
        #[cxx_name = "addElement"]
        fn add_element(self: Pin<&mut Self>, category: &QString, name: &QString) -> QString;

        /// `responsible` is the person who answers for the element; empty for nobody.
        #[qinvokable]
        #[cxx_name = "editElement"]
        fn edit_element(
            self: Pin<&mut Self>,
            id: &QString,
            category: &QString,
            name: &QString,
            description: &QString,
            status: &QString,
            responsible: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeElement"]
        fn remove_element(self: Pin<&mut Self>, id: &QString) -> bool;

        /// A new look of `character` (breakdown); returns its id, empty when refused.
        #[qinvokable]
        #[cxx_name = "addLook"]
        fn add_look(self: Pin<&mut Self>, character: &QString, name: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "editLook"]
        fn edit_look(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "removeLook"]
        fn remove_look(self: Pin<&mut Self>, id: &QString) -> bool;

        /// The element of that name and category, made if there is none, goes into the look.
        #[qinvokable]
        #[cxx_name = "addElementToLook"]
        fn add_element_to_look(
            self: Pin<&mut Self>,
            look: &QString,
            category: &QString,
            name: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeLookElement"]
        fn remove_look_element(self: Pin<&mut Self>, look: &QString, element: &QString) -> bool;

        /// `character` wears `look` in `scene`; empty: no look.
        #[qinvokable]
        #[cxx_name = "setSceneLook"]
        fn set_scene_look(
            self: Pin<&mut Self>,
            scene: &QString,
            character: &QString,
            look: &QString,
        ) -> bool;

        /// What the sheet of scene `scene` says besides its lists. `prestop` is `m:ss` or
        /// seconds and `planned` `h:mm` or minutes, as typed; empty is none. Returns the name of
        /// the field the session refused, empty when it took the sheet.
        #[qinvokable]
        #[cxx_name = "setSheet"]
        fn set_sheet(
            self: Pin<&mut Self>,
            scene: &QString,
            story_day: &QString,
            prestop: &QString,
            planned: &QString,
            continuity: &QString,
            note: &QString,
        ) -> QString;

        /// The element of that name and category, made if there is none, goes into the scene.
        #[qinvokable]
        #[cxx_name = "addElementToScene"]
        fn add_element_to_scene(
            self: Pin<&mut Self>,
            scene: &QString,
            category: &QString,
            name: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeSceneElement"]
        fn remove_scene_element(self: Pin<&mut Self>, scene: &QString, element: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "setElementUse"]
        fn set_element_use(
            self: Pin<&mut Self>,
            scene: &QString,
            element: &QString,
            count: &QString,
            note: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "takeSuggestion"]
        fn take_suggestion(self: Pin<&mut Self>, scene: &QString, element: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "excludeSuggestion"]
        fn exclude_suggestion(self: Pin<&mut Self>, scene: &QString, element: &QString) -> bool;

        /// Turns a suggested silent character down for the scene (K-68).
        #[qinvokable]
        #[cxx_name = "excludeSceneCharacter"]
        fn exclude_scene_character(
            self: Pin<&mut Self>,
            scene: &QString,
            character: &QString,
        ) -> bool;

        /// A character without a line (silent, extra) is in the scene.
        #[qinvokable]
        #[cxx_name = "addSceneCharacter"]
        fn add_scene_character(self: Pin<&mut Self>, scene: &QString, character: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "removeSceneCharacter"]
        fn remove_scene_character(
            self: Pin<&mut Self>,
            scene: &QString,
            character: &QString,
        ) -> bool;

        /// The object of the set at `location` stands for `element`; empty: for none.
        #[qinvokable]
        #[cxx_name = "setObjectElement"]
        fn set_object_element(
            self: Pin<&mut Self>,
            location: &QString,
            object: &QString,
            element: &QString,
        ) -> bool;

        /// Marks the words `text` standing in line `line` of the scene's text right after
        /// `prefix` (D-23) as the element `element`, or, when it is empty, as a new element
        /// of `category` named like the words.
        #[qinvokable]
        #[cxx_name = "markText"]
        fn mark_text(
            self: Pin<&mut Self>,
            scene: &QString,
            line: i32,
            prefix: &QString,
            text: &QString,
            element: &QString,
            category: &QString,
        ) -> bool;

        /// Drops the element's spots in the scene that its text no longer has (D-23).
        #[qinvokable]
        #[cxx_name = "forgetLost"]
        fn forget_lost(self: Pin<&mut Self>, scene: &QString, element: &QString) -> bool;

        /// The location's name and profile (K-61) in one step; `kind` is `studio`, `motive` or
        /// empty, `contact` a person's id or empty.
        #[qinvokable]
        #[cxx_name = "editLocationProfile"]
        fn edit_location_profile(
            self: Pin<&mut Self>,
            id: &QString,
            name: &QString,
            kind: &QString,
            address: &QString,
            description: &QString,
            contact: &QString,
        ) -> bool;

        /// A new location named `name` with the set a new one starts with; returns its id,
        /// empty when refused.
        #[qinvokable]
        #[cxx_name = "addNamedLocation"]
        fn add_named_location(self: Pin<&mut Self>, name: &QString) -> QString;

        /// Adds the images `files` (a JSON array of paths or `file://` URLs) to the location as
        /// small JPEGs without metadata, in one step; the status line names those that are no
        /// readable image.
        #[qinvokable]
        #[cxx_name = "addLocationPhotos"]
        fn add_location_photos(self: Pin<&mut Self>, id: &QString, files: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "moveLocationPhoto"]
        fn move_location_photo(
            self: Pin<&mut Self>,
            id: &QString,
            file: &QString,
            index: u32,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeLocationPhoto"]
        fn remove_location_photo(self: Pin<&mut Self>, id: &QString, file: &QString) -> bool;

        /// A new person (Besetzung/Team); `department` is a name as `cast`, empty for none.
        /// Returns the id, empty when refused.
        #[qinvokable]
        #[cxx_name = "addPerson"]
        fn add_person(self: Pin<&mut Self>, name: &QString, department: &QString) -> QString;

        /// The person's fields and contact in one step; an empty contact removes it.
        #[qinvokable]
        #[cxx_name = "editPerson"]
        fn edit_person(
            self: Pin<&mut Self>,
            id: &QString,
            name: &QString,
            department: &QString,
            function: &QString,
            agency: &QString,
            phone: &QString,
            mail: &QString,
            address: &QString,
            details: &QString,
        ) -> bool;

        /// Takes the person out of every casting and every element's answer too.
        #[qinvokable]
        #[cxx_name = "removePerson"]
        fn remove_person(self: Pin<&mut Self>, id: &QString) -> bool;

        /// The person is a proposal for the character.
        #[qinvokable]
        #[cxx_name = "proposeCast"]
        fn propose_cast(self: Pin<&mut Self>, character: &QString, person: &QString) -> bool;

        /// A new person in the cast department is a proposal for the character, in one step.
        #[qinvokable]
        #[cxx_name = "proposeNew"]
        fn propose_new(self: Pin<&mut Self>, character: &QString, name: &QString) -> bool;

        /// The person plays the character; empty fixes nobody.
        #[qinvokable]
        #[cxx_name = "fixCast"]
        fn fix_cast(self: Pin<&mut Self>, character: &QString, person: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "dropProposal"]
        fn drop_proposal(self: Pin<&mut Self>, character: &QString, person: &QString) -> bool;

        /// The role's profile without the ages (K-60); `role_size` and `gender` are file
        /// names, empty for none.
        #[qinvokable]
        #[cxx_name = "setRoleProfile"]
        fn set_role_profile(
            self: Pin<&mut Self>,
            character: &QString,
            role_size: &QString,
            gender: &QString,
            summary: &QString,
            description: &QString,
        ) -> bool;

        /// Makes the image `file` (a path or `file://` URL) the role's photo (K-60), as a small
        /// JPEG without metadata; the status line names one that is no readable image.
        #[qinvokable]
        #[cxx_name = "setRolePhoto"]
        fn set_role_photo(self: Pin<&mut Self>, character: &QString, file: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "removeRolePhoto"]
        fn remove_role_photo(self: Pin<&mut Self>, character: &QString) -> bool;

        /// The playing ages as typed, empty for none. False when they are no ages or from
        /// is after to.
        #[qinvokable]
        #[cxx_name = "setRoleAges"]
        fn set_role_ages(
            self: Pin<&mut Self>,
            character: &QString,
            from: &QString,
            to: &QString,
        ) -> bool;

        /// The two marks of the role's profile (N-53): only heard, and a child's part.
        #[qinvokable]
        #[cxx_name = "setRoleFlags"]
        fn set_role_flags(
            self: Pin<&mut Self>,
            character: &QString,
            off_only: bool,
            minor: bool,
        ) -> bool;

        /// The new agency's id (N-54); empty when it was refused.
        #[qinvokable]
        #[cxx_name = "addAgency"]
        fn add_agency(self: Pin<&mut Self>, name: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "editAgency"]
        fn edit_agency(
            self: Pin<&mut Self>,
            id: &QString,
            name: &QString,
            contact_person: &QString,
            phone: &QString,
            mail: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeAgency"]
        fn remove_agency(self: Pin<&mut Self>, id: &QString) -> bool;

        /// The new distribution list's id (N-54); empty when it was refused.
        #[qinvokable]
        #[cxx_name = "addList"]
        fn add_list(self: Pin<&mut Self>, name: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "renameList"]
        fn rename_list(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool;

        /// `persons` and `agencies` are JSON arrays of ids.
        #[qinvokable]
        #[cxx_name = "setListMembers"]
        fn set_list_members(
            self: Pin<&mut Self>,
            id: &QString,
            persons: &QString,
            agencies: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "removeList"]
        fn remove_list(self: Pin<&mut Self>, id: &QString) -> bool;

        /// The character's cast number as typed; empty gives it back to the book. False when
        /// it is no number or another character has it.
        #[qinvokable]
        #[cxx_name = "setCastNumber"]
        fn set_cast_number(self: Pin<&mut Self>, character: &QString, number: &QString) -> bool;

        /// The cast numbers stay as they are now, for all characters.
        #[qinvokable]
        #[cxx_name = "lockNumbers"]
        fn lock_numbers(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        #[cxx_name = "unlockNumbers"]
        fn unlock_numbers(self: Pin<&mut Self>) -> bool;

        /// The persons as JSON (`id`, `name`, `department`, …), those of the department that
        /// answers for elements of `category` (a name as `prop`) first.
        #[qinvokable]
        #[cxx_name = "personsFor"]
        fn persons_for(self: Pin<&mut Self>, category: &QString) -> QString;

        /// Variants of the scene's plan (LH-04). Shows the plan `id` of the current scene.
        #[qinvokable]
        #[cxx_name = "selectPlan"]
        fn select_plan(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Adds an empty plan and shows it; an empty `name` is named by the session.
        #[qinvokable]
        #[cxx_name = "addPlan"]
        fn add_plan(self: Pin<&mut Self>, name: &QString) -> bool;

        /// A snapshot: copies the plan on view and shows the copy.
        #[qinvokable]
        #[cxx_name = "copyPlan"]
        fn copy_plan(self: Pin<&mut Self>, name: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "renamePlan"]
        fn rename_plan(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool;

        /// Moves the plan `id` one place; `shift` is "earlier" or "later".
        #[qinvokable]
        #[cxx_name = "movePlan"]
        fn move_plan(self: Pin<&mut Self>, id: &QString, shift: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "removePlan"]
        fn remove_plan(self: Pin<&mut Self>, id: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "removePlanWithShots"]
        fn remove_plan_with_shots(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Puts the template `id` in the middle of the plan on view; false when refused.
        #[qinvokable]
        #[cxx_name = "applyTemplate"]
        fn apply_template(self: Pin<&mut Self>, id: &QString) -> bool;

        /// Files the figures and cameras of the plan on view as the template `name`.
        #[qinvokable]
        #[cxx_name = "saveTemplate"]
        fn save_template(self: Pin<&mut Self>, name: &QString) -> bool;

        /// Renames the project's own template `id`; false for a blank name.
        #[qinvokable]
        #[cxx_name = "renameTemplate"]
        fn rename_template(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool;

        /// Deletes the project's own template `id`.
        #[qinvokable]
        #[cxx_name = "removeTemplate"]
        fn remove_template(self: Pin<&mut Self>, id: &QString) -> bool;
    }

    // The start page's cards are read on a thread of their own and handed back through it.
    impl cxx_qt::Threading for Controller {}
}

use cxx_qt_lib::QString;

pub use state::ControllerRust;

mod abgleich;
mod agencies;
mod arm;
mod assistant;
mod autocorrect;
mod blocked;
mod book;
mod breakdown;
mod draw;
mod drehbuch;
mod export;
mod form;
mod free;
mod grid;
mod hints;
mod history;
mod jump;
mod layers;
mod library;
mod location_profile;
mod marks;
mod material;
mod material_sort;
mod measure;
mod names;
mod notes;
mod offload;
mod outside;
mod page_lines;
mod picture;
mod places;
mod plans;
mod playback;
mod project;
#[cfg(test)]
mod qml_tests;
mod retime;
mod saved;
mod schedule;
mod script;
mod search;
mod selection;
mod set_data;
mod shots;
mod sketch;
mod start;
mod state;
mod sweep;
mod team;
mod templates;
mod units;
mod versions;
mod vfx;
mod view;
mod words;

fn q(s: &str) -> QString {
    QString::from(s)
}

#[cfg(test)]
mod tests;
