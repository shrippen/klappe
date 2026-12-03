//! The playback as an MP4 (LH-84): the plan every 1/fps s over the chosen stretch (the whole
//! plan, a shot or from–to), drawn like the PNG on a landscape A4 and handed to `ffmpeg` at the
//! chosen size (`VideoOptions`). The job copies what a frame
//! needs from the session, so a surface can run it on a thread of its own.
//!
//! ```text
//! Session ─► video_job ─► VideoJob { project, PlanView }
//!                              (thread) run: frame i ─► display list ─► pixels ─► ffmpeg ─► .mp4
//! ```
//!
//! A frame is made when it is written, one at a time: what the job holds does not grow with
//! the length of the plan.

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use klappe_export::{
    video_program_found, Frame, Page, Texts, Theme, VideoSpec, VideoWriter, FFMPEG,
};
use klappe_model::{PaperSetup, Project};
use klappe_stellprobe::Detail;

use super::export::read_images;
use super::plan_view::PlanView;
use super::Session;
use crate::error::ServiceError;
use crate::video_options::{VideoOptions, VideoRange, VideoSize};

/// The plan as the session shows it, copied: its project and view settings, and the sheet. A
/// frame is drawn from it on demand.
#[derive(Debug)]
pub struct VideoJob {
    program: String,
    fps: u32,
    size: VideoSize,
    /// The time of the first frame.
    from_s: f64,
    count: usize,
    project: Project,
    scene: usize,
    plan: usize,
    dir: PathBuf,
    view: PlanView,
    page: Page,
}

impl VideoJob {
    /// How many frames the video has.
    pub fn frame_count(&self) -> usize {
        self.count
    }

    /// Frame `i` (0-based), drawn as the PNG of the plan at `from + i / fps` s.
    pub fn frame(&mut self, i: usize) -> Result<Frame, ServiceError> {
        let t_s = self.from_s + i as f64 / f64::from(self.fps);
        let at = (self.scene, self.plan);
        let list = self
            .view
            .list(&self.dir, &self.project, at, t_s, None, Detail::PRINT);

        // The images of the list are read once; a later frame may name another.
        read_images(&self.dir, &list, &mut self.page.images)?;
        self.page.fade = self.view.fades(&list);

        Ok(klappe_export::frame(&list, &self.page, Theme::Light)?)
    }

    /// Draws every frame and writes the video to `path`; `progress` gets the number of
    /// frames done and the total after each, and stops the video by returning `Break`
    /// (`Cancelled`). A failure or a stop leaves no file.
    pub fn run(
        mut self,
        path: &Path,
        progress: &mut dyn FnMut(usize, usize) -> ControlFlow<()>,
    ) -> Result<(), ServiceError> {
        let mut writer: Option<VideoWriter> = None;

        for i in 0..self.count {
            let frame = self.frame(i)?;
            let video = match writer.as_mut() {
                Some(video) => video,
                None => writer.insert(self.start(path, &frame)?),
            };

            video.push(&frame.pixels)?;
            if progress(i + 1, self.count).is_break() {
                // The writer is dropped: ffmpeg stops and the part file goes.
                return Err(ServiceError::Cancelled);
            }
        }

        match writer {
            Some(video) => Ok(video.finish()?),
            None => Err(ServiceError::NoDuration),
        }
    }

    /// Starts the encoder for frames of the size of `first`; the colour of its first pixel is
    /// the paper, which fills what the scaling leaves around the sheet.
    fn start(&self, path: &Path, first: &Frame) -> Result<VideoWriter, ServiceError> {
        let (width, height) = self.size.pixels();
        let spec = VideoSpec {
            width,
            height,
            fps: self.fps,
        };
        let paper = [first.pixels[0], first.pixels[1], first.pixels[2]];

        Ok(VideoWriter::start(
            &self.program,
            path,
            spec,
            (first.width, first.height),
            paper,
        )?)
    }
}

impl Session {
    /// The job for the plan on view as `options` say, written by `program` (`FFMPEG` in use).
    /// A plan without duration has none (`NoDuration`), nor has an empty stretch
    /// (`EmptyRange`) or a shot not on the plan (`NoShot`); a missing program is
    /// `Export(NoVideoProgram)`. Cheap: no frame is drawn yet.
    pub fn video_job(
        &self,
        program: &str,
        texts: &Texts,
        options: &VideoOptions,
    ) -> Result<VideoJob, ServiceError> {
        if !video_program_found(program) {
            return Err(klappe_export::ExportError::NoVideoProgram(program.to_owned()).into());
        }

        let (from_s, to_s) = self.video_span(&options.range)?;
        let fps = options.fps.max(1);
        let setup = PaperSetup::default();

        Ok(VideoJob {
            program: program.to_owned(),
            fps,
            size: options.size,
            from_s,
            count: frame_count(to_s - from_s, fps),
            project: self.project.clone(),
            scene: self.scene,
            plan: self.plan,
            dir: self.dir.clone(),
            view: self.plan_view.frozen(),
            page: Page::new(
                setup.size,
                setup.orientation,
                self.plan_title(),
                texts.clone(),
            ),
        })
    }

    /// The first and last time of `range`, kept within the plan.
    fn video_span(&self, range: &VideoRange) -> Result<(f64, f64), ServiceError> {
        let duration_s = self.duration_s();
        if duration_s <= 0.0 {
            return Err(ServiceError::NoDuration);
        }

        let (from_s, to_s) = match range {
            VideoRange::Whole => (0.0, duration_s),
            VideoRange::Shot(id) => self
                .plan()
                .and_then(|p| p.shots.iter().find(|s| s.id == *id))
                .map(|s| (s.from_s, s.to_s))
                .ok_or_else(|| ServiceError::NoShot(id.clone()))?,
            VideoRange::Span { from_s, to_s } => (*from_s, *to_s),
        };
        if !(from_s.is_finite() && to_s.is_finite()) {
            return Err(ServiceError::EmptyRange);
        }

        let (from_s, to_s) = (from_s.clamp(0.0, duration_s), to_s.clamp(0.0, duration_s));
        if to_s <= from_s {
            return Err(ServiceError::EmptyRange);
        }

        Ok((from_s, to_s))
    }

    /// Writes the playback as MP4 with the installed `ffmpeg` as `options` say, without
    /// progress and in the caller's thread.
    pub fn export_video(
        &self,
        path: &Path,
        texts: &Texts,
        options: &VideoOptions,
    ) -> Result<(), ServiceError> {
        let mut go_on = |_, _| ControlFlow::Continue(());

        self.video_job(FFMPEG, texts, options)?
            .run(path, &mut go_on)
    }
}

/// The frames of `duration_s` at `fps`: one every 1/`fps` s, the first at 0 and the last at the end.
pub fn frame_count(duration_s: f64, fps: u32) -> usize {
    (duration_s * f64::from(fps)).floor() as usize + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_per_tick_with_the_end_included() {
        assert_eq!(frame_count(20.0, 25), 501);
        assert_eq!(frame_count(0.5, 25), 13);
    }
}
