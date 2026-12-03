//! What the playback as video is made with (LH-84): its frame rate, its size and the stretch of
//! the plan it shows. The surfaces offer the lists here, so they stand once.

use crate::views::{VideoChoices, VideoSizeRow};

/// The frame rates offered, in frames per second: the common ones of film and TV.
pub const VIDEO_RATES: [u32; 5] = [24, 25, 30, 50, 60];
/// The frame rate when nothing else is chosen: the European TV norm.
pub const VIDEO_RATE_DEFAULT: u32 = 25;

/// How large the video is; the plan sheet is scaled to fit and centred on the paper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VideoSize {
    /// 1280 × 720.
    Hd,
    /// 1920 × 1080.
    #[default]
    FullHd,
    /// 3840 × 2160.
    Uhd,
}

impl VideoSize {
    /// Every size, smallest first, in the order a surface offers them.
    pub const ALL: [VideoSize; 3] = [VideoSize::Hd, VideoSize::FullHd, VideoSize::Uhd];

    /// How surfaces call the size: `1080p`.
    pub fn name(self) -> &'static str {
        match self {
            VideoSize::Hd => "720p",
            VideoSize::FullHd => "1080p",
            VideoSize::Uhd => "2160p",
        }
    }

    /// The size `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }

    /// Width and height in pixels; both even, as the video's colour format needs.
    pub fn pixels(self) -> (u32, u32) {
        match self {
            VideoSize::Hd => (1280, 720),
            VideoSize::FullHd => (1920, 1080),
            VideoSize::Uhd => (3840, 2160),
        }
    }

    /// What a surface shows for the size, the same in every language: `1920 × 1080`.
    pub fn label(self) -> String {
        let (width, height) = self.pixels();

        format!("{width} × {height}")
    }
}

/// The lists and the start of the video dialog, as the project view hands them on.
pub(crate) fn video_choices() -> VideoChoices {
    let start = VideoOptions::default();

    VideoChoices {
        rates: VIDEO_RATES.into(),
        sizes: VideoSize::ALL.map(VideoSizeRow::from).into(),
        ranges: VideoRange::NAMES.into(),
        fps: start.fps,
        size: start.size.name(),
        range: start.range.name(),
    }
}

impl From<VideoSize> for VideoSizeRow {
    fn from(size: VideoSize) -> Self {
        Self {
            id: size.name(),
            label: size.label(),
        }
    }
}

/// Which stretch of the plan the video shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum VideoRange {
    /// From 0 s to the end of the plan.
    #[default]
    Whole,
    /// The stretch the shot with this id covers.
    Shot(String),
    /// From `from_s` to `to_s`, kept within the plan.
    Span { from_s: f64, to_s: f64 },
}

impl VideoRange {
    /// How surfaces call the kind of range: `whole`, `shot` or `span`.
    pub const NAMES: [&'static str; 3] = ["whole", "shot", "span"];

    /// How surfaces call this kind of range, one of `NAMES`.
    pub fn name(&self) -> &'static str {
        match self {
            VideoRange::Whole => "whole",
            VideoRange::Shot(_) => "shot",
            VideoRange::Span { .. } => "span",
        }
    }

    /// The range of the kind `name` (one of `NAMES`): `shot` takes the shot's id, `span` the
    /// two times; `None` for any other name.
    pub fn from_name(name: &str, shot: &str, from_s: f64, to_s: f64) -> Option<Self> {
        match name {
            "whole" => Some(VideoRange::Whole),
            "shot" => Some(VideoRange::Shot(shot.to_owned())),
            "span" => Some(VideoRange::Span { from_s, to_s }),
            _ => None,
        }
    }
}

/// How the video is made. The default is what the video was before it could be chosen: 25
/// frames per second, 1920 × 1080, the whole plan.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoOptions {
    /// Frames per second; 0 counts as 1.
    pub fps: u32,
    pub size: VideoSize,
    pub range: VideoRange,
}

impl Default for VideoOptions {
    fn default() -> Self {
        Self {
            fps: VIDEO_RATE_DEFAULT,
            size: VideoSize::default(),
            range: VideoRange::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_round_trip_and_are_even() {
        for size in VideoSize::ALL {
            assert_eq!(VideoSize::from_name(size.name()), Some(size));
            let (width, height) = size.pixels();
            assert_eq!((width % 2, height % 2), (0, 0), "{size:?}");
        }
        assert_eq!(VideoSize::from_name("4k"), None);
        assert_eq!(VideoSize::FullHd.label(), "1920 × 1080");
    }

    #[test]
    fn the_default_is_the_video_as_it_was() {
        let options = VideoOptions::default();

        assert_eq!(options.fps, 25);
        assert_eq!(options.size.pixels(), (1920, 1080));
        assert_eq!(options.range, VideoRange::Whole);
        assert!(VIDEO_RATES.contains(&VIDEO_RATE_DEFAULT));
    }

    /// The dialog starts from what it offers.
    #[test]
    fn the_choices_offer_their_start() {
        let choices = video_choices();

        assert!(choices.rates.contains(&choices.fps));
        assert!(choices.sizes.iter().any(|s| s.id == choices.size));
        assert!(choices.ranges.contains(&choices.range));
    }

    #[test]
    fn every_range_name_is_read() {
        for name in VideoRange::NAMES {
            let range = VideoRange::from_name(name, "s1", 1.0, 2.0);
            assert_eq!(range.map(|r| r.name()), Some(name));
        }
        assert_eq!(
            VideoRange::from_name("shot", "s1", 0.0, 0.0),
            Some(VideoRange::Shot("s1".to_owned()))
        );
        assert_eq!(VideoRange::from_name("all", "", 0.0, 0.0), None);
    }
}
