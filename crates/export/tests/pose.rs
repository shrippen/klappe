//! A sitting or lying figure's mark says its pose on the printout (LH-22).
#![allow(clippy::unwrap_used)]

mod common;

use common::{german, page, plan, project, set, TITLE};
use klappe_export::{svg, Orientation, Page, Paper, Theme};
use klappe_model::Pose;
use klappe_stellprobe::{render, PoseWords};

fn printed(pose: Pose, page: &Page) -> String {
    let mut p = plan();
    p.figures[0].marks[1].pose = pose;
    let list = render(&project(), &set(), &p, 0.0, &|_| None);

    svg(&list, page, Theme::Light).unwrap()
}

fn with_words() -> Page {
    let mut texts = german();
    texts.poses = PoseWords {
        sitting: "sitzt".into(),
        lying: "liegt".into(),
    };

    Page::new(Paper::A4, Orientation::Landscape, TITLE, texts)
}

#[test]
fn a_mark_prints_its_pose_after_the_number() {
    assert!(printed(Pose::Sitting, &with_words()).contains(">2 · sitzt<"));
    assert!(printed(Pose::Lying, &with_words()).contains(">2 · liegt<"));

    let mut english = with_words();
    english.texts.poses.sitting = "sits".into();
    assert!(printed(Pose::Sitting, &english).contains(">2 · sits<"));
}

/// Standing is the usual pose: the number stays alone.
#[test]
fn a_standing_mark_prints_only_its_number() {
    let out = printed(Pose::Standing, &with_words());

    assert!(out.contains(">2<"), "{out}");
    assert!(!out.contains(" · sitzt") && !out.contains(" · liegt"));
}

/// Empty words leave the pose out.
#[test]
fn no_words_print_no_pose() {
    let out = printed(Pose::Sitting, &page());

    assert!(out.contains(">2<"), "{out}");
}
