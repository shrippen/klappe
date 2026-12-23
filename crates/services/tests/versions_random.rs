//! Random steps of two sessions on one folder: locking, deleting, typing, saving, checking,
//! undo. No locked version gets lost, and a session that saved and checked equals a fresh one.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use klappe_services::{Language, OnOutside, Saved, ServiceError, Session};

const RUNS: u64 = 10;
const STEPS: usize = 60;
const BOOK: &str = "INT. SAAL – TAG\n\nAlpha geht.\n\nINT. HOF – TAG\n\nBeta geht.\n";

/// A small generator (xorshift): the runs are the same every time.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;

        (self.0 % n as u64) as usize
    }
}

fn listed(s: &Session) -> BTreeSet<String> {
    s.versions().iter().map(|v| v.name.clone()).collect()
}

fn fresh(dir: &Path) -> Session {
    Session::open(dir).unwrap()
}

/// One step of session `s`; `locked` follows what the list must hold.
fn step(s: &mut Session, dice: &mut Dice, at: usize, locked: &mut BTreeSet<String>) -> String {
    match dice.below(8) {
        0 => {
            let name = format!("F{at}");
            if s.lock_version(&name, Language::English, OnOutside::Ask)
                .unwrap()
                == Saved::Done
            {
                locked.insert(name.clone());
            }
            format!("lock {name}")
        }
        1 => {
            if s.versions().is_empty() {
                return "nothing to delete".into();
            }
            let version = &s.versions()[dice.below(s.versions().len())];
            let (id, name) = (version.id.clone(), version.name.clone());
            // One already deleted by the other session is gone from the list too.
            let removed = s.remove_version(&id);
            let gone = matches!(removed, Err(ServiceError::NoVersion(_)));
            assert!(removed.is_ok() || gone, "{removed:?}");
            assert_eq!(locked.remove(&name), !gone, "{name}");
            format!("delete {name}")
        }
        2 => {
            let text = format!("{}\nINT. ORT{at} – TAG\n\nText {at}.\n", s.script_text());
            s.set_script_text(&text);
            "type".into()
        }
        3 => {
            s.rename_project(&format!("Titel {at}")).unwrap();
            "rename".into()
        }
        4 => format!("save {:?}", s.save(OnOutside::Ask).unwrap()),
        5 => format!("overwrite {:?}", s.save(OnOutside::Overwrite).unwrap()),
        6 => {
            s.check().unwrap();
            assert_eq!(listed(s), *locked, "after a check");
            "check".into()
        }
        _ => {
            s.undo();
            "undo".into()
        }
    }
}

fn run(seed: u64) {
    let dir: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("random-{seed}"));
    let _ = std::fs::remove_dir_all(&dir);
    let mut first = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    first.set_script_text(BOOK);
    first.save(OnOutside::Ask).unwrap();

    let mut both = [first, fresh(&dir)];
    let mut locked = BTreeSet::new();
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut log = Vec::new();
    for at in 0..STEPS {
        let who = dice.below(2);
        let done = step(&mut both[who], &mut dice, at, &mut locked);
        log.push(format!("{who}: {done}"));

        assert_eq!(listed(&fresh(&dir)), locked, "seed {seed}: {log:#?}");
    }

    // Both save what they hold, then look: each is what a new session reads.
    for s in &mut both {
        s.save(OnOutside::Overwrite).unwrap();
    }
    for (who, s) in both.iter_mut().enumerate() {
        s.check().unwrap();
        let new = fresh(&dir);
        assert!(s.outside().is_empty(), "seed {seed} {who}: {log:#?}");
        assert_eq!(s.versions(), new.versions(), "seed {seed} {who}: {log:#?}");
        assert_eq!(
            s.revision_color(),
            new.revision_color(),
            "seed {seed} {who}"
        );
        assert_eq!(
            s.script_text(),
            new.script_text(),
            "seed {seed} {who}: {log:#?}"
        );
        assert_eq!(s.project(), new.project(), "seed {seed} {who}: {log:#?}");
    }
}

#[test]
fn random_steps_of_two_sessions_lose_no_version() {
    for seed in 1..=RUNS {
        run(seed);
    }
}
