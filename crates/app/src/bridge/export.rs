//! Exports of the plan: PDF, PNG, SVG, the shot list (CSV, ODS, XLSX) and the frames; the
//! reports of DB-61.

use super::{q, qobject};
use crate::fileurl;
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_services::Language;
use klappe_services::{
    error_text, treatment_missing_text, CourseOrder, ReportRow, ScriptFormat, ScriptFormatRow,
};
use klappe_services::{
    ExportFormat, ExportOptions, Laid, PaperSetup, PrintPart, Report, ReportFormat, Revisions,
    SceneNumbers, ScriptPaper, ScriptPrint, ServiceError, Session, ShotOrder, Texts, VideoOptions,
    VideoRange, VideoSize, FFMPEG,
};
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// A video is being written: one at a time, the next export has to wait for it.
static VIDEO_RUNNING: AtomicBool = AtomicBool::new(false);
/// Set when the window closes: the video stops and its part file goes.
static VIDEO_STOP: AtomicBool = AtomicBool::new(false);
const PERCENT: usize = 100;
const SCRIPT_EXTENSION: &str = "pdf";
/// Between the saved message and what the file lacks on the status line.
const STATUS_SEPARATOR: &str = " · ";
/// How long closing the window waits for ffmpeg to be stopped and its file removed.
const STOP_WAIT: std::time::Duration = std::time::Duration::from_secs(5);
const STOP_POLL: std::time::Duration = std::time::Duration::from_millis(20);

/// The window closes while a video is written: stops it and waits until its part file is gone,
/// else ffmpeg would see the end of its input and leave a playable, cut-off `.mp4.part`.
pub(super) struct VideoStop;

impl Drop for VideoStop {
    fn drop(&mut self) {
        VIDEO_STOP.store(true, Ordering::SeqCst);
        let waited_from = std::time::Instant::now();
        while VIDEO_RUNNING.load(Ordering::SeqCst) && waited_from.elapsed() < STOP_WAIT {
            std::thread::sleep(STOP_POLL);
        }
    }
}

impl qobject::Controller {
    /// Writes the plan to `path` (a `file://` URL or a path) as `format` says; says where it
    /// went or what failed. A file name without the format's extension gets it; a folder has
    /// none.
    fn export_plan(
        mut self: Pin<&mut Self>,
        path: &QString,
        format: ExportFormat,
        options: &ExportOptions,
    ) -> bool {
        let language = self.rust().language;
        let mut path = fileurl::to_path(&path.to_string());
        if let Some(extension) = format.extension() {
            let Some(named) = self.as_mut().named_file(path, extension) else {
                return false;
            };
            path = named;
        }
        if format == ExportFormat::Video {
            return self.write_video(path, &options.texts, &VideoOptions::default());
        }
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        let result = s.export(format, &path, options);

        // The catalogue key of the message is `menu.<format>Saved`.
        self.say_export(&path, result, |()| {
            saved_text(language, &format!("menu.{}Saved", format.name()), &path)
        })
    }

    pub(super) fn export_video(
        mut self: Pin<&mut Self>,
        fps: i32,
        size: &QString,
        range: &QString,
        shot: &QString,
        from_s: f64,
        to_s: f64,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let (size, range) = (size.to_string(), range.to_string());
        let (Some(size_chosen), Some(range_chosen)) = (
            VideoSize::from_name(&size),
            VideoRange::from_name(&range, &shot.to_string(), from_s, to_s),
        ) else {
            let message = language
                .text("error.export")
                .replace("{detail}", &format!("{size} {range}"));
            self.as_mut().say(message);
            return false;
        };
        let options = VideoOptions {
            // A negative rate is no rate; 0 counts as 1.
            fps: u32::try_from(fps).unwrap_or(0),
            size: size_chosen,
            range: range_chosen,
        };

        let path = fileurl::to_path(&path.to_string());
        let extension = ExportFormat::Video.extension().unwrap_or_default();
        let Some(path) = self.as_mut().named_file(path, extension) else {
            return false;
        };

        self.write_video(path, &language.print_texts(), &options)
    }

    pub(super) fn cancel_video(self: Pin<&mut Self>) {
        if VIDEO_RUNNING.load(Ordering::SeqCst) {
            VIDEO_STOP.store(true, Ordering::SeqCst);
        }
    }

    /// Writes the playback as MP4 (LH-84) as `options` say, on a thread of its own, so the
    /// window stays alive while ffmpeg works: here the job copies the project, there each
    /// frame is drawn when it is written and encoded. The status line shows the progress and,
    /// last, where the video went or what failed. `true` if it started.
    fn write_video(
        mut self: Pin<&mut Self>,
        path: std::path::PathBuf,
        texts: &Texts,
        options: &VideoOptions,
    ) -> bool {
        let language = self.rust().language;
        if VIDEO_RUNNING.swap(true, Ordering::SeqCst) {
            let message = language.text("menu.mp4Started");
            self.as_mut().say(message);
            return false;
        }

        let job = match self.as_mut().session() {
            Some(s) => s.video_job(FFMPEG, texts, options),
            None => Err(klappe_services::ServiceError::Gone),
        };
        let job = match job {
            Ok(job) => job,
            Err(e) => {
                VIDEO_RUNNING.store(false, Ordering::SeqCst);
                self.as_mut().say(error_text(language, &e));
                return false;
            }
        };

        VIDEO_STOP.store(false, Ordering::SeqCst);
        let started = language.text("menu.mp4Started");
        self.as_mut().say(started);
        self.as_mut().set_video_running(true);
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let mut shown = 0;
            let result = job.run(&path, &mut |done, total| {
                if VIDEO_STOP.load(Ordering::SeqCst) {
                    return ControlFlow::Break(());
                }
                let percent = done * PERCENT / total;
                if percent == shown {
                    return ControlFlow::Continue(());
                }
                shown = percent;
                let message = language
                    .text("menu.mp4Progress")
                    .replace("{percent}", &percent.to_string());
                // Fails only when the window is gone; then nobody reads the progress.
                let _ = qt.queue(move |this| this.say(message));

                ControlFlow::Continue(())
            });
            let saved = result.is_ok().then(|| path.clone());
            let message = match result {
                Ok(()) => saved_text(language, "menu.mp4Saved", &path),
                Err(e) => error_text(language, &e),
            };

            VIDEO_RUNNING.store(false, Ordering::SeqCst);
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_video_running(false);
                this.say_saved(message, saved.as_deref());
            });
        });

        true
    }

    /// `path` with `extension` added. The dialog asked about the name as typed; where the
    /// added extension lands on a file that exists, nothing is replaced unasked: says so and
    /// returns `None`.
    pub(super) fn named_file(
        mut self: Pin<&mut Self>,
        path: std::path::PathBuf,
        extension: &str,
    ) -> Option<std::path::PathBuf> {
        let named = fileurl::with_extension(path.clone(), extension);
        if named == path || !named.exists() {
            return Some(named);
        }

        let language = self.rust().language;
        let message = language
            .text("error.nameTaken")
            .replace("{path}", &named.to_string_lossy());
        self.as_mut().say(message);

        None
    }

    pub(super) fn export_to(
        mut self: Pin<&mut Self>,
        kind: &QString,
        order: &QString,
        paper: &QString,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let kind = kind.to_string();
        let Some(format) = ExportFormat::from_name(&kind) else {
            let message = language.text("error.export").replace("{detail}", &kind);
            self.as_mut().say(message);
            return false;
        };

        let camera = self.rust().selected.camera().map(str::to_owned);
        let options = ExportOptions {
            paper: PaperSetup::from_name(&paper.to_string()),
            order: shot_order(&order.to_string()),
            texts: language.print_texts(),
            shown: self.rust().free_shown(),
            camera,
        };

        let ok = self.as_mut().export_plan(path, format, &options);

        // The session took the sheet over; the project view shows it.
        if ok && format.needs_paper() {
            self.as_mut().refresh();
        }

        ok
    }

    pub(super) fn export_report(
        self: Pin<&mut Self>,
        report: &QString,
        format: &QString,
        path: &QString,
    ) -> bool {
        self.write_report(report, "", format, path)
    }

    /// The dialogue report (DB-52) of the character `figure`, as `export_report`.
    pub(super) fn export_dialogue(
        self: Pin<&mut Self>,
        figure: &QString,
        format: &QString,
        path: &QString,
    ) -> bool {
        let report = QString::from(Report::Dialogue.name());

        self.write_report(&report, &figure.to_string(), format, path)
    }

    /// The characters with a reply in the book, most replies first, as
    /// `[{ id, name, replies }]`; the choice before the dialogue report. A book without one
    /// says so on the status line.
    pub(super) fn dialogue_figures(mut self: Pin<&mut Self>) -> QString {
        let figures = self
            .rust()
            .session
            .as_ref()
            .map(Session::dialogue_figures)
            .unwrap_or_default();
        if figures.is_empty() {
            let message = self.rust().language.text("error.noReplies");
            self.as_mut().say(message);
        }

        QString::from(serde_json::json!(figures).to_string())
    }

    /// The characters that have sides (K-12), most replies first, as `[{ name, replies }]`;
    /// also those typed but not saved.
    pub(super) fn sides_figures(mut self: Pin<&mut Self>) -> QString {
        let figures = self
            .as_mut()
            .session()
            .map(|s| s.sides_figures())
            .unwrap_or_default();
        let rows: Vec<_> = figures
            .into_iter()
            .map(|(name, replies)| serde_json::json!({ "name": name, "replies": replies }))
            .collect();

        QString::from(serde_json::json!(rows).to_string())
    }

    /// The tables of the report as `{ tables: [{ title, head, rows }] }`, the cells the file
    /// holds; or `{ error }` with the session's text (a book without scenes) when there is
    /// none to show.
    pub(super) fn report_tables(
        mut self: Pin<&mut Self>,
        report: &QString,
        figure: &QString,
    ) -> QString {
        let language = self.rust().language;
        let name = report.to_string();
        let Some(kind) = Report::from_name(&name) else {
            let error = language.text("error.export").replace("{detail}", &name);

            return QString::from(serde_json::json!({ "error": error }).to_string());
        };
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };

        let laid = s.paginate_if_changed(language);
        let result = s.report_tables(kind, &figure.to_string(), language);
        if laid == Laid::Anew {
            self.as_mut().refresh();
        }
        let json = match result {
            Ok(tables) => serde_json::json!({ "tables": tables }),
            Err(e) => serde_json::json!({ "error": error_text(language, &e) }),
        };

        QString::from(json.to_string())
    }

    fn write_report(
        mut self: Pin<&mut Self>,
        report: &QString,
        figure: &str,
        format: &QString,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let report = report.to_string();
        let Some(kind) = Report::from_name(&report) else {
            let message = language
                .text("error.export")
                .replace("{detail}", &format!("{report} {format}"));
            self.as_mut().say(message);
            return false;
        };

        self.write_table(&report, format, path, |s, format, path| match kind {
            Report::Dialogue => s.export_dialogue(figure, format, path, language),
            _ => s.export_report(kind, format, path, language),
        })
    }

    /// The figures over the running time (K-76) as `{ course: { scenes, rows } }`, the rows in
    /// the order `order` (`auftritt` or `szenen`); or `{ error }` as `report_tables` has it.
    pub(super) fn figure_course(mut self: Pin<&mut Self>, order: &QString) -> QString {
        let language = self.rust().language;
        let order = CourseOrder::from_name(&order.to_string()).unwrap_or_default();
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };

        let laid = s.paginate_if_changed(language);
        let result = s.figure_course(order, language);
        if laid == Laid::Anew {
            self.as_mut().refresh();
        }
        let json = match result {
            Ok(course) => serde_json::json!({ "course": course }),
            Err(e) => serde_json::json!({ "error": error_text(language, &e) }),
        };

        QString::from(json.to_string())
    }

    /// Writes the figures over the running time to `path` as `format`, in the order `order`.
    pub(super) fn export_course(
        self: Pin<&mut Self>,
        order: &QString,
        format: &QString,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let order = CourseOrder::from_name(&order.to_string()).unwrap_or_default();

        self.write_table(Report::Course.name(), format, path, |s, format, path| {
            s.export_course(order, format, path, language)
        })
    }

    /// The hits of a search (K-81) as a report: `find` as `findInScript` takes it, `kind` a
    /// `name` of `searchKindList` (empty for every kind), written as `format` to `path`.
    pub(super) fn export_hits(
        self: Pin<&mut Self>,
        find: &QString,
        matching: &QString,
        speaker: &QString,
        kind: &QString,
        format: &QString,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let (find, speaker) = (find.to_string(), speaker.to_string());
        let query =
            super::search::query_of(&find, &matching.to_string(), &speaker, &kind.to_string());

        self.write_table("hits", format, path, |s, format, path| {
            s.export_hits(&query, format, path, language)
        })
    }

    /// Asks `write` to write a report to `path` (a `file://` URL) as `format`; `what` names
    /// the report when the format is none. The text is laid out first if need be; the scene
    /// list then shows its lengths.
    fn write_table(
        mut self: Pin<&mut Self>,
        what: &str,
        format: &QString,
        path: &QString,
        write: impl FnOnce(&mut Session, ReportFormat, &Path) -> Result<(), ServiceError>,
    ) -> bool {
        let language = self.rust().language;
        let format = format.to_string();
        let Some(format) = ReportFormat::from_extension(&format) else {
            let message = language
                .text("error.export")
                .replace("{detail}", &format!("{what} {format}"));
            self.as_mut().say(message);
            return false;
        };

        let path = fileurl::to_path(&path.to_string());
        let Some(path) = self.as_mut().named_file(path, format.name()) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        let laid = s.paginate_if_changed(language);
        let result = write(s, format, &path);
        if laid == Laid::Anew {
            self.as_mut().refresh();
        }

        self.say_export(&path, result, |()| {
            saved_text(language, "menu.reportSaved", &path)
        })
    }

    /// The file the export dialog offers for a report: next to the project folder, named by
    /// the report.
    pub(super) fn report_file(mut self: Pin<&mut Self>, report: &QString) -> QString {
        let language = self.rust().language;
        let folder = self.rust().output_folder.clone();
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };

        let title = language.text(&format!("report.{report}"));
        let path = s.offered_file(&title, ReportFormat::Pdf.name());

        offered_url(&path, folder.as_deref())
    }

    pub(super) fn export_script(
        mut self: Pin<&mut Self>,
        paper: &QString,
        numbers: &QString,
        revisions: &QString,
        scope: &QString,
        selection: &QString,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let path = fileurl::to_path(&path.to_string());
        let Some(path) = self.as_mut().named_file(path, SCRIPT_EXTENSION) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        // An unknown paper is the project's.
        let paper = ScriptPaper::from_name(&paper.to_string()).unwrap_or(s.project().script.paper);
        let print = ScriptPrint {
            scene_numbers: match numbers.to_string().as_str() {
                "shown" => SceneNumbers::Shown,
                _ => SceneNumbers::Hidden,
            },
            language,
            revisions: match (scope.to_string().as_str(), revisions.to_string().as_str()) {
                ("changed", _) => Revisions::ChangedPages,
                (_, "on") => Revisions::On,
                _ => Revisions::Off,
            },
            watermark: None,
            highlight: Vec::new(),
        };
        let part = print_part(&scope.to_string(), &selection.to_string());
        let result = s.export_script_on(&path, &print, &part, paper);

        // The sheet was set and the screenplay laid out again; the project view shows both.
        self.as_mut().refresh();
        self.say_export(&path, result, |()| {
            saved_text(language, "script.pdfSaved", &path)
        })
    }

    /// The words for what is wrong with `selection` as the `scope` of a PDF, empty if nothing.
    pub(super) fn print_part_error(
        mut self: Pin<&mut Self>,
        scope: &QString,
        selection: &QString,
        paper: &QString,
    ) -> QString {
        let language = self.rust().language;
        let part = print_part(&scope.to_string(), &selection.to_string());
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };

        // An unknown paper is the project's.
        let paper = ScriptPaper::from_name(&paper.to_string()).unwrap_or(s.project().script.paper);
        // The changed pages are no `PrintPart`: the export asks for them as a revision.
        let checked = match scope.to_string().as_str() {
            "changed" => s.check_changed_pages(paper, language),
            _ => s.check_part(&part, paper, language),
        };
        match checked {
            Ok(()) => QString::default(),
            Err(e) => QString::from(error_text(language, &e)),
        }
    }

    pub(super) fn export_treatment(
        mut self: Pin<&mut Self>,
        paper: &QString,
        path: &QString,
    ) -> bool {
        let language = self.rust().language;
        let path = fileurl::to_path(&path.to_string());
        let Some(path) = self.as_mut().named_file(path, SCRIPT_EXTENSION) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        // An unknown paper is the project's.
        let paper = ScriptPaper::from_name(&paper.to_string()).unwrap_or(s.project().script.paper);
        let result = s.export_treatment_pdf(&path, paper);

        self.say_export(&path, result, |missing| {
            with_lost(
                saved_text(language, "script.treatmentSaved", &path),
                treatment_missing_text(language, &missing),
            )
        })
    }

    pub(super) fn script_formats(&self) -> QString {
        q(&serde_json::to_string(&ScriptFormatRow::all()).unwrap_or_default())
    }

    pub(super) fn report_list(&self) -> QString {
        q(&serde_json::to_string(&ReportRow::all()).unwrap_or_default())
    }

    /// Writes the screenplay to `path` as the file `format` names (named with its extension);
    /// the status line says it with the catalogue text of the format and what the file lacks,
    /// the error is worded from the catalogue.
    pub(super) fn export_script_file(
        mut self: Pin<&mut Self>,
        format: &QString,
        path: &QString,
    ) -> bool {
        let Some(format) = ScriptFormat::from_name(&format.to_string()) else {
            return false;
        };
        let language = self.rust().language;
        let path = fileurl::to_path(&path.to_string());
        let Some(path) = self.as_mut().named_file(path, format.extension()) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        let result = s.write_script(format, &path);

        self.say_export(&path, result, |loss| {
            script_saved_text(language, &path, format.saved_key(), loss.text(language))
        })
    }

    /// The file the screenplay is offered under as `extension` says (`pdf`, `fdx`, `fadein`): next to
    /// the project folder, named by the project's title.
    pub(super) fn script_file(mut self: Pin<&mut Self>, extension: &QString) -> QString {
        let folder = self.rust().output_folder.clone();
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };

        let path = s.offered_file(&s.project().title, &extension.to_string());

        offered_url(&path, folder.as_deref())
    }

    /// The file the export dialog offers: next to the project folder, named by the plan.
    pub(super) fn export_file(mut self: Pin<&mut Self>, kind: &QString) -> QString {
        let folder = self.rust().output_folder.clone();
        let Some(format) = ExportFormat::from_name(&kind.to_string()) else {
            return QString::default();
        };
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };

        offered_url(&s.plan_file(format), folder.as_deref())
    }
}

/// `shooting` is the shooting order; anything else is the cut order.
fn shot_order(name: &str) -> ShotOrder {
    match name {
        "shooting" => ShotOrder::Shooting,
        _ => ShotOrder::Cut,
    }
}

/// The file URL of `path`, moved into `folder` (that of the last output) when there is one;
/// the name stays.
fn offered_url(path: &Path, folder: Option<&Path>) -> QString {
    let moved = match (folder, path.file_name()) {
        (Some(folder), Some(name)) => folder.join(name),
        _ => path.to_path_buf(),
    };

    QString::from(fileurl::from_path(&moved))
}

/// The message of the catalogue key `key` for a file written to `path`: file name, then the
/// folder ("szene.pdf in /home/…/plaene"), so the header can elide the folder alone.
pub(super) fn saved_text(language: Language, key: &str, path: &Path) -> String {
    let name = path
        .file_name()
        .map_or_else(|| path.to_string_lossy(), |n| n.to_string_lossy());
    let place = match path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        Some(dir) => language
            .text("menu.savedIn")
            .replace("{name}", &name)
            .replace("{dir}", &dir.to_string_lossy()),
        None => name.into_owned(),
    };

    language.text(key).replace("{path}", &place)
}

/// "Final-Draft-Datei gespeichert: a.fdx · Nicht in der FDX-Datei: Notizen 2"; the saved message
/// alone when the file lacks nothing.
fn script_saved_text(language: Language, path: &Path, saved_key: &str, lost: String) -> String {
    with_lost(saved_text(language, saved_key, path), lost)
}

fn with_lost(saved: String, lost: String) -> String {
    if lost.is_empty() {
        return saved;
    }

    format!("{saved}{STATUS_SEPARATOR}{lost}")
}

/// What the dialog's `scope` and `selection` ask for; anything else is the whole book.
fn print_part(scope: &str, selection: &str) -> PrintPart {
    match scope {
        "scenes" => PrintPart::Scenes(selection.to_owned()),
        "pages" => PrintPart::Pages(selection.to_owned()),
        "sides" => PrintPart::Sides(selection.to_owned()),
        _ => PrintPart::Book,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Q3-10: the message names the file and the folder apart; a long folder stays whole in the
    /// text (the header elides it in the middle).
    #[test]
    fn a_saved_message_names_file_and_folder() {
        let path =
            Path::new("/home/arian/Hacking/eigene/klappe/filme/der-lange-name/plaene/szene-12.pdf");

        assert_eq!(
            saved_text(Language::German, "menu.pdfSaved", path),
            "PDF gespeichert: szene-12.pdf in /home/arian/Hacking/eigene/klappe/filme/der-lange-name/plaene"
        );
        assert_eq!(
            saved_text(Language::English, "menu.pdfSaved", path),
            "PDF saved: szene-12.pdf in /home/arian/Hacking/eigene/klappe/filme/der-lange-name/plaene"
        );
    }

    /// A path without a folder (a bare name) is the name alone.
    #[test]
    fn a_bare_name_has_no_folder() {
        assert_eq!(
            saved_text(Language::German, "menu.pdfSaved", Path::new("a.pdf")),
            "PDF gespeichert: a.pdf"
        );
    }

    /// DB-72: the status line names the file and what FDX has no place for.
    #[test]
    fn the_fdx_message_names_what_is_left_out() {
        let path = Path::new("/work/buch.fdx");

        assert_eq!(
            script_saved_text(
                Language::German,
                path,
                "script.fdxSaved",
                "Nicht in der FDX-Datei: Notizen 2".into()
            ),
            "Final-Draft-Datei gespeichert: buch.fdx in /work · Nicht in der FDX-Datei: Notizen 2"
        );
        assert_eq!(
            script_saved_text(Language::English, path, "script.fdxSaved", String::new()),
            "Final Draft file saved: buch.fdx in /work"
        );
    }

    /// K-07: the same for a Fade In file.
    #[test]
    fn the_fade_in_message_names_what_is_left_out() {
        let path = Path::new("/work/buch.fadein");

        assert_eq!(
            script_saved_text(Language::German, path, "script.fadeInSaved", "Nicht in der Fade-In-Datei: Notizen 2".into()),
            "Fade-In-Datei gespeichert: buch.fadein in /work · Nicht in der Fade-In-Datei: Notizen 2"
        );
        assert_eq!(
            script_saved_text(Language::English, path, "script.fadeInSaved", String::new()),
            "Fade In file saved: buch.fadein in /work"
        );
    }

    /// K-09: the same for a plain Open Screenplay file.
    #[test]
    fn the_osf_message_names_what_is_left_out() {
        let path = Path::new("/work/buch.osf");

        assert_eq!(
            script_saved_text(Language::German, path, "script.osfSaved", "Nicht in der OSF-Datei: Notizen 2".into()),
            "Open-Screenplay-Datei gespeichert: buch.osf in /work · Nicht in der OSF-Datei: Notizen 2"
        );
        assert_eq!(
            script_saved_text(Language::English, path, "script.osfSaved", String::new()),
            "Open Screenplay file saved: buch.osf in /work"
        );
    }
}
