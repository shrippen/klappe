//! The playback as an MP4 through ffmpeg (LH-84).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use std::ops::ControlFlow;

use klappe_services::{
    video_frame_count, Fade, Language, Layer, ServiceError, Session, VideoJob, VideoOptions,
    VideoRange, VideoSize,
};

/// Few frames: the drawing is slow in a debug build.
const TEST_FPS: u32 = 1;

/// The whole plan at `TEST_FPS`, in Full HD.
fn slow() -> VideoOptions {
    VideoOptions {
        fps: TEST_FPS,
        ..VideoOptions::default()
    }
}

fn open(name: &str) -> (Session, PathBuf) {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example, &dir);
    (Session::open(&dir).unwrap(), dir)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        std::fs::copy(entry.path(), target).unwrap();
    }
}

fn installed(program: &str) -> bool {
    Command::new(program)
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The frames of the first video stream, counted by ffprobe; it is H.264 in Full HD.
fn frames_in(video: &Path) -> usize {
    frames_sized(video, (1920, 1080))
}

/// The frames of the first video stream, counted by ffprobe; it is H.264 of `size` pixels.
fn frames_sized(video: &Path, size: (u32, u32)) -> usize {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-count_frames", "-select_streams", "v:0"])
        .args([
            "-show_entries",
            "stream=nb_read_frames,width,height,pix_fmt,codec_name",
        ])
        .args(["-of", "default=noprint_wrappers=1"])
        .arg(video)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();

    assert!(text.contains("codec_name=h264"), "{text}");
    assert!(
        text.contains(&format!("width={}\n", size.0))
            && text.contains(&format!("height={}\n", size.1)),
        "{text}"
    );
    assert!(text.contains("pix_fmt=yuv420p"), "{text}");

    text.lines()
        .find_map(|l| l.strip_prefix("nb_read_frames="))
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn the_playback_becomes_an_mp4_with_a_frame_per_tick() {
    if !installed("ffmpeg") || !installed("ffprobe") {
        eprintln!("skipped: ffmpeg or ffprobe is not installed");
        return;
    }
    let (mut s, dir) = open("video");
    let out = dir.join("plan.mp4");
    s.set_time(1.5);

    let mut seen = Vec::new();
    let job = s
        .video_job("ffmpeg", &Language::English.print_texts(), &slow())
        .unwrap();
    let count = job.frame_count();
    job.run(&out, &mut |done, total| {
        seen.push((done, total));
        ControlFlow::Continue(())
    })
    .unwrap();

    assert_eq!(count, video_frame_count(s.duration_s(), TEST_FPS));
    assert_eq!(seen.last(), Some(&(count, count)));
    assert_eq!(frames_in(&out), count);
    assert_eq!(s.time_s(), 1.5, "the playhead stays");
    assert!(!out.with_extension("mp4.part").exists());
}

#[test]
fn without_ffmpeg_nothing_is_written() {
    let (s, dir) = open("video-missing");
    let out = dir.join("plan.mp4");

    let result = s.video_job(
        "klappe-no-such-ffmpeg",
        &Language::English.print_texts(),
        &VideoOptions::default(),
    );

    assert!(matches!(
        result,
        Err(ServiceError::Export(
            klappe_export::ExportError::NoVideoProgram(_)
        ))
    ));
    assert!(!out.exists());
    let text = klappe_services::error_text(Language::German, &result.unwrap_err());
    assert!(text.contains("ffmpeg"), "{text}");
}

/// The job holds the project, not a picture per frame: a frame is drawn when it is asked for,
/// and the same as the plan at that time would be.
#[test]
fn a_frame_is_drawn_when_asked() {
    if !installed("ffmpeg") {
        eprintln!("skipped: ffmpeg is not installed (no job without it)");
        return;
    }
    let (mut s, _) = open("video-lazy");
    let texts = Language::English.print_texts();
    let mut job = s.video_job("ffmpeg", &texts, &slow()).unwrap();

    let frame = job.frame(2).unwrap();

    s.set_time(2.0 / f64::from(TEST_FPS));
    let list = s.display_list();
    let setup = klappe_services::PaperSetup::default();
    let mut page = klappe_export::Page::new(setup.size, setup.orientation, s.plan_title(), texts);
    page.fade = s.item_fades(&list);
    let expected = klappe_export::frame(&list, &page, klappe_services::Theme::Light).unwrap();
    assert_eq!(frame, expected);
}

/// The plan as the video draws it at `i / TEST_FPS` s.
fn plan_frame(s: &mut Session, i: usize) -> klappe_export::Frame {
    plan_frame_at(s, i as f64 / f64::from(TEST_FPS))
}

/// What the window hides or fades, the video hides or fades: the job takes the view settings
/// of the session at the time it is made.
#[test]
fn a_frame_follows_hidden_and_faded_layers() {
    if !installed("ffmpeg") {
        eprintln!("skipped: ffmpeg is not installed (no job without it)");
        return;
    }
    let (mut s, _) = open("video-view");
    let texts = Language::English.print_texts();
    let plain = plan_frame(&mut s, 1);

    s.set_layer(Layer::Figures, klappe_services::Visibility::Hidden);
    s.set_fade(Layer::Set, Fade::Faint);
    let track = s.plan().unwrap().cameras[0].id.clone();
    s.set_track(&track, klappe_services::Visibility::Hidden);
    let mut job = s.video_job("ffmpeg", &texts, &slow()).unwrap();

    let frame = job.frame(1).unwrap();

    assert_ne!(frame, plain, "the settings change the picture");
    assert_eq!(frame, plan_frame(&mut s, 1));
}

/// A job goes to a thread of its own.
#[test]
fn a_job_can_move_to_a_thread() {
    fn send<T: Send>() {}

    send::<VideoJob>();
}

/// Closing the window stops the video: no video and no part file stay.
#[test]
fn a_stopped_video_leaves_nothing() {
    if !installed("ffmpeg") {
        eprintln!("skipped: ffmpeg is not installed");
        return;
    }
    let (s, dir) = open("video-stop");
    let out = dir.join("plan.mp4");
    let job = s
        .video_job("ffmpeg", &Language::English.print_texts(), &slow())
        .unwrap();

    let result = job.run(&out, &mut |done, _| {
        if done == 2 {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    });

    assert!(matches!(result, Err(ServiceError::Cancelled)));
    assert!(!out.exists());
    assert!(!out.with_extension("mp4.part").exists());
}

/// A name that starts with `-` or holds `:` is a file, not an option or a protocol.
#[test]
fn an_odd_file_name_is_a_file() {
    if !installed("ffmpeg") {
        eprintln!("skipped: ffmpeg is not installed");
        return;
    }
    let (s, _) = open("video-name");
    let out = Path::new("-odd:name.mp4");
    let job = s
        .video_job("ffmpeg", &Language::English.print_texts(), &slow())
        .unwrap();

    let result = job.run(out, &mut |_, _| ControlFlow::Continue(()));

    let written = out.exists();
    let _ = std::fs::remove_file(out);
    result.unwrap();
    assert!(written);
}

/// A shot as range: the video starts at the shot's first time and ends at its last.
#[test]
fn a_shot_gives_the_stretch_it_covers() {
    if !installed("ffmpeg") {
        eprintln!("skipped: ffmpeg is not installed (no job without it)");
        return;
    }
    let (mut s, _) = open("video-shot");
    let shot = s.plan().unwrap().shots[2].clone();
    let options = VideoOptions {
        range: VideoRange::Shot(shot.id.clone()),
        ..slow()
    };
    let mut job = s
        .video_job("ffmpeg", &Language::English.print_texts(), &options)
        .unwrap();

    let first = job.frame(0).unwrap();

    let length_s = shot.to_s - shot.from_s;
    assert_eq!(job.frame_count(), video_frame_count(length_s, TEST_FPS));
    assert_eq!(first, plan_frame_at(&mut s, shot.from_s));
}

/// The plan as the video draws it at `t_s`.
fn plan_frame_at(s: &mut Session, t_s: f64) -> klappe_export::Frame {
    s.set_time(t_s);
    let list = s.display_list();
    let setup = klappe_services::PaperSetup::default();
    let texts = Language::English.print_texts();
    let mut page = klappe_export::Page::new(setup.size, setup.orientation, s.plan_title(), texts);
    page.fade = s.item_fades(&list);

    klappe_export::frame(&list, &page, klappe_services::Theme::Light).unwrap()
}

/// From–to, frame rate and size as chosen: the file has them.
#[test]
fn a_span_is_written_at_the_chosen_rate_and_size() {
    if !installed("ffmpeg") || !installed("ffprobe") {
        eprintln!("skipped: ffmpeg or ffprobe is not installed");
        return;
    }
    let (s, dir) = open("video-span");
    let out = dir.join("span.mp4");
    let options = VideoOptions {
        fps: 2,
        size: VideoSize::Hd,
        range: VideoRange::Span {
            from_s: 1.0,
            to_s: 3.0,
        },
    };

    let job = s
        .video_job("ffmpeg", &Language::English.print_texts(), &options)
        .unwrap();
    job.run(&out, &mut |_, _| ControlFlow::Continue(()))
        .unwrap();

    assert_eq!(frames_sized(&out, (1280, 720)), 5, "1, 1.5, 2, 2.5 and 3 s");
}

/// A stretch is kept within the plan; one that is empty there, or a shot that is not on the
/// plan, has no video.
#[test]
fn an_empty_stretch_or_an_unknown_shot_has_no_video() {
    if !installed("ffmpeg") {
        eprintln!("skipped: ffmpeg is not installed (no job without it)");
        return;
    }
    let (s, _) = open("video-empty");
    let texts = Language::English.print_texts();
    let job = |range| {
        let options = VideoOptions { range, ..slow() };
        s.video_job("ffmpeg", &texts, &options)
    };
    let span = |from_s, to_s| VideoRange::Span { from_s, to_s };
    let end_s = s.duration_s();

    let beyond = job(span(end_s - 1.0, end_s + 100.0)).unwrap();
    assert_eq!(beyond.frame_count(), video_frame_count(1.0, TEST_FPS));
    for empty in [
        span(3.0, 3.0),
        span(4.0, 2.0),
        span(end_s + 1.0, end_s + 2.0),
        span(f64::NAN, 2.0),
    ] {
        let result = job(empty.clone());
        assert!(
            matches!(result, Err(ServiceError::EmptyRange)),
            "{empty:?}: {result:?}"
        );
    }
    let unknown = job(VideoRange::Shot("no-such-shot".to_owned()));
    assert!(matches!(unknown, Err(ServiceError::NoShot(id)) if id == "no-such-shot"));
}
