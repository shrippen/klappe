//! One offload run for the window: `klappe_abzug::run` with the plan, its steps and its end
//! as plain data the bridge hands to QML. The only place that calls `abzug`.

use crate::plan::Plan;
use klappe_abzug::{run, Config, FileState, Progress, SingleTarget, Summary, Template};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Phase {
    Copy,
    Verify,
}

/// A step of the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Update {
    pub phase: Phase,
    /// 1-based number of the file in progress.
    pub file: usize,
    pub files: usize,
    pub name: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub bytes_per_s: u64,
    /// Seconds to go at the current speed; `None` while there is no speed yet.
    pub left_s: Option<u64>,
}

/// The end of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Outcome {
    pub state: FileState,
    /// Why the run did not start or stop; `abzug`'s own words.
    pub error: Option<String>,
    pub files: usize,
    pub bytes: u64,
    pub copied: usize,
    pub skipped: usize,
    pub conflicts: usize,
    pub failures: usize,
    /// One line per conflict or failure.
    pub problems: Vec<String>,
    /// The name of the copy of an unusable device id that was replaced.
    pub replaced_device: Option<String>,
}

fn update_of(progress: &Progress) -> Update {
    match progress {
        Progress::Copy {
            file,
            files,
            name,
            bytes_done,
            bytes_total,
            bytes_per_s,
        } => Update {
            phase: Phase::Copy,
            file: *file,
            files: *files,
            name: name.clone(),
            bytes_done: *bytes_done,
            bytes_total: *bytes_total,
            bytes_per_s: *bytes_per_s,
            left_s: bytes_total
                .checked_sub(*bytes_done)
                .and_then(|left| left.checked_div(*bytes_per_s)),
        },
        Progress::Verify { file, files, name } => Update {
            phase: Phase::Verify,
            file: *file,
            files: *files,
            name: name.clone(),
            bytes_done: 0,
            bytes_total: 0,
            bytes_per_s: 0,
            left_s: None,
        },
    }
}

fn outcome_of(sum: Summary) -> Outcome {
    // The name only, its folder is long.
    let replaced_device = sum
        .replaced_device
        .as_deref()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned());

    Outcome {
        state: sum.state,
        error: None,
        files: sum.files,
        bytes: sum.bytes,
        copied: sum.copied,
        skipped: sum.skipped,
        conflicts: sum.conflicts,
        failures: sum.failures,
        problems: sum.problems,
        replaced_device,
    }
}

fn refused(error: String) -> Outcome {
    Outcome {
        state: FileState::Failed,
        error: Some(error),
        files: 0,
        bytes: 0,
        copied: 0,
        skipped: 0,
        conflicts: 0,
        failures: 0,
        problems: Vec::new(),
        replaced_device: None,
    }
}

/// Runs `plan` and blocks until it ends; `on_update` sees every step. A run `abzug` refuses
/// ends as a failed outcome with the reason.
pub(crate) fn offload(plan: &Plan, on_update: &mut dyn FnMut(Update)) -> Outcome {
    let Some(source) = plan.card.clone() else {
        return refused("no card".to_string());
    };
    let template = match Template::parse(&plan.template) {
        Ok(template) => template,
        Err(e) => return refused(e.to_string()),
    };
    let card = (!plan.card_name.trim().is_empty()).then(|| plan.card_name.trim().to_string());
    let cfg = Config {
        source,
        targets: plan.targets.clone(),
        template,
        proxies: plan.proxies,
        card,
        project: plan.project.clone(),
        single_target: SingleTarget::Refuse,
    };

    match run(&cfg, &mut |p| on_update(update_of(p))) {
        Ok(sum) => outcome_of(sum),
        Err(e) => refused(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::scratch;
    use klappe_abzug::ProxyPlace;
    use std::fs;

    fn write(path: &Path, bytes: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn plan_in(root: &Path) -> Plan {
        // Invented files, a clip and its index, on a card of two folders.
        let card = root.join("A001");
        write(&card.join("DCIM/100/C0001.MP4"), &[7u8; 5000]);
        write(&card.join("DCIM/C0002.MP4"), &[9u8; 300]);
        write(&card.join("INDEX.BIN"), b"idx");
        let targets = vec![root.join("ssd1"), root.join("ssd2")];
        for target in &targets {
            fs::create_dir_all(target).unwrap();
        }

        Plan {
            card: Some(card),
            card_name: "A001".into(),
            targets,
            template: "{karte}/{pfad}".into(),
            proxies: ProxyPlace::Beside,
            project: None,
        }
    }

    #[test]
    fn an_offload_copies_the_card_to_every_target() {
        let root = scratch("offload-ok");
        let plan = plan_in(&root);
        let mut steps = Vec::new();

        let outcome = offload(&plan, &mut |u| steps.push(u));

        assert_eq!(outcome.state, FileState::Ok, "{:?}", outcome.error);
        assert_eq!((outcome.files, outcome.bytes), (3, 5303));
        assert_eq!(outcome.copied, 6);
        for target in &plan.targets {
            let copy = fs::read(target.join("A001/DCIM/100/C0001.MP4")).unwrap();
            assert_eq!(copy, vec![7u8; 5000]);
            assert!(target.join("A001/INDEX.BIN").is_file());
            assert!(target.join("ascmhl").is_dir());
        }
        assert!(steps.iter().any(|u| u.phase == Phase::Copy));
        assert!(steps.iter().any(|u| u.phase == Phase::Verify));
        let last_copy = steps.iter().rfind(|u| u.phase == Phase::Copy).unwrap();
        assert_eq!(last_copy.files, 3);
    }

    #[test]
    fn proxies_go_to_their_folder_when_chosen() {
        let root = scratch("offload-proxies");
        let mut plan = plan_in(&root);
        write(&root.join("A001/DCIM/C0002.NEV"), &[1u8; 900]);
        plan.proxies = ProxyPlace::Subfolder;

        let outcome = offload(&plan, &mut |_| {});

        assert_eq!(outcome.state, FileState::Ok, "{:?}", outcome.error);
        for target in &plan.targets {
            let clips = target.join("A001/DCIM");
            assert!(clips.join("Proxy/C0002.MP4").is_file());
            assert!(!clips.join("C0002.MP4").exists());
            assert!(clips.join("100/C0001.MP4").is_file());
        }
    }

    #[test]
    fn a_second_run_skips_what_is_there() {
        let root = scratch("offload-twice");
        let plan = plan_in(&root);
        offload(&plan, &mut |_| {});

        let again = offload(&plan, &mut |_| {});

        assert_eq!(again.state, FileState::Ok);
        assert_eq!((again.copied, again.skipped), (0, 6));
    }

    #[test]
    fn a_changed_copy_is_a_conflict() {
        let root = scratch("offload-conflict");
        let plan = plan_in(&root);
        offload(&plan, &mut |_| {});
        fs::write(plan.targets[0].join("A001/INDEX.BIN"), b"other").unwrap();

        let again = offload(&plan, &mut |_| {});

        assert_eq!(again.state, FileState::Conflict);
        assert_eq!(again.conflicts, 1);
        assert_eq!(again.problems.len(), 1);
    }

    #[test]
    fn a_replaced_device_id_is_named_and_is_no_problem() {
        let sum = Summary {
            files: 1,
            bytes: 2,
            copied: 2,
            skipped: 0,
            conflicts: 0,
            failures: 0,
            state: FileState::Ok,
            problems: Vec::new(),
            manifests: Vec::new(),
            project_report: None,
            replaced_device: Some("/c/klappe/geraet.unbrauchbar".into()),
        };

        let outcome = outcome_of(sum);

        assert_eq!(
            outcome.replaced_device.as_deref(),
            Some("geraet.unbrauchbar")
        );
        assert_eq!(outcome.state, FileState::Ok);
        assert!(outcome.problems.is_empty());
    }

    #[test]
    fn a_refused_run_says_why() {
        let root = scratch("offload-refused");
        let mut plan = plan_in(&root);
        plan.targets.truncate(1);

        let outcome = offload(&plan, &mut |_| {});

        assert_eq!(outcome.state, FileState::Failed);
        assert!(outcome.error.is_some_and(|e| e.contains("two targets")));
    }

    #[test]
    fn the_time_left_follows_the_speed() {
        let step = update_of(&Progress::Copy {
            file: 1,
            files: 2,
            name: "a".into(),
            bytes_done: 100,
            bytes_total: 1100,
            bytes_per_s: 50,
        });
        let idle = update_of(&Progress::Copy {
            file: 1,
            files: 2,
            name: "a".into(),
            bytes_done: 0,
            bytes_total: 1100,
            bytes_per_s: 0,
        });

        assert_eq!(step.left_s, Some(20));
        assert_eq!(idle.left_s, None);
    }
}
