//! A note in a scene heading names no place and no time of day.
#![allow(clippy::unwrap_used)]

use klappe_script::{heading_place, heading_time, with_heading_place};

#[test]
fn the_place_is_read_without_notes() {
    let cases = [
        ("INT. SÄNGERSAAL – [[TAG oder NACHT?]]", "SÄNGERSAAL"),
        ("INT. SAAL - [[x]]", "SAAL"),
        ("INT. SAAL [[GEHEIM]] NORD - TAG", "SAAL NORD"),
        ("INT. *SAAL [[GEHEIM]]* - TAG", "SAAL"),
        ("INT. SAAL [[a - b]] - TAG", "SAAL"),
        ("INT. SAAL [[x]]", "SAAL"),
    ];

    for (heading, place) in cases {
        assert_eq!(heading_place(heading), place, "{heading}");
    }
}

#[test]
fn the_time_is_read_without_notes() {
    let time = heading_time("INT. SAAL - TAG [[x]]");

    assert_eq!(time.as_deref(), Some("TAG"));
}

#[test]
fn a_renamed_place_keeps_its_notes() {
    for (heading, renamed) in [
        ("INT. SAAL [[x]] - TAG", "INT. HALLE [[x]] - TAG"),
        ("INT. SAAL [[x]] NORD - TAG", "INT. HALLE [[x]] - TAG"),
        ("INT. *SAAL [[x]]* - TAG", "INT. *HALLE [[x]]* - TAG"),
    ] {
        let got = with_heading_place(heading, "HALLE");

        assert_eq!(got.as_deref(), Some(renamed), "{heading}");
    }
}
