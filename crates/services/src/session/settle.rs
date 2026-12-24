//! What a change means for one file of the project folder, decided from its bytes alone
//! (`None`: the file is not there). `outside.rs` reads the files and acts on the verdict.

/// The four states of one file.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sides<'a> {
    /// In the folder, as the session last saw it.
    pub(super) seen: Option<&'a [u8]>,
    /// In the folder now.
    pub(super) outside: Option<&'a [u8]>,
    /// The session's encoding at the moment of `seen`.
    pub(super) base: Option<&'a [u8]>,
    /// The session's encoding now.
    pub(super) own: Option<&'a [u8]>,
}

/// Who changed a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    Unchanged,
    /// The session alone: a save writes it.
    Mine,
    /// Outside alone: the session takes it over.
    Outside,
    /// Both, to the same bytes: nothing to ask.
    Agreed,
    /// Both, differently: the user decides.
    Both,
    /// Deleted outside, the session still has it: never taken over, the user decides.
    Gone,
}

pub(super) fn decide(file: Sides) -> Verdict {
    let outside = file.outside != file.seen;
    // Against `base`, not `seen`: a file the program writes differently than it found it
    // (hand formatting) is no change of the session's.
    let mine = file.own != file.base;

    match (outside, mine) {
        (false, false) => Verdict::Unchanged,
        (false, true) => Verdict::Mine,
        // A file the session does not encode has nothing to write back.
        (true, _) if file.outside.is_none() && file.own.is_some() => Verdict::Gone,
        (true, false) => Verdict::Outside,
        (true, true) if file.outside == file.own => Verdict::Agreed,
        (true, true) => Verdict::Both,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::{Agreed, Both, Gone, Mine, Outside, Unchanged};

    /// The session's side of a file.
    #[derive(Debug, Clone, Copy)]
    enum Own {
        Same,
        Changed,
        /// Changed to just the bytes last seen.
        Reverted,
        /// Not there at `base`, there now.
        New,
        /// There at `base`, not there now.
        Deleted,
        /// Not there at either moment.
        Never,
    }

    /// The folder now, against what was last seen.
    #[derive(Debug, Clone, Copy)]
    enum Now {
        AsSeen,
        AsOwn,
        Other,
        Gone,
    }

    const NOW: [Now; 4] = [Now::AsSeen, Now::AsOwn, Now::Other, Now::Gone];

    /// Seen and base differ: a hand formatted file is encoded another way than it is written.
    const SEEN: &[u8] = b"seen";
    const BASE: &[u8] = b"base";

    type Row = (Option<&'static [u8]>, Own, [Verdict; 4]);

    #[rustfmt::skip]
    const TABLE: [Row; 11] = [
        //                             outside, in the order of `NOW`:
        // seen     own                as seen    as own     other    gone
        (Some(SEEN), Own::Same,       [Unchanged, Outside,   Outside, Gone]),
        (Some(SEEN), Own::Changed,    [Mine,      Agreed,    Both,    Gone]),
        (Some(SEEN), Own::Reverted,   [Mine,      Mine,      Both,    Gone]),
        (Some(SEEN), Own::New,        [Mine,      Agreed,    Both,    Gone]),
        (Some(SEEN), Own::Deleted,    [Mine,      Agreed,    Both,    Agreed]),
        (Some(SEEN), Own::Never,      [Unchanged, Outside,   Outside, Outside]),
        // Not seen: "as seen" and "gone" are both no file.
        (None,       Own::Same,       [Unchanged, Outside,   Outside, Unchanged]),
        (None,       Own::Changed,    [Mine,      Agreed,    Both,    Mine]),
        (None,       Own::New,        [Mine,      Agreed,    Both,    Mine]),
        (None,       Own::Deleted,    [Mine,      Mine,      Both,    Mine]),
        (None,       Own::Never,      [Unchanged, Unchanged, Outside, Unchanged]),
    ];

    #[test]
    fn every_case_has_its_verdict() {
        for (seen, own_case, expected) in TABLE {
            let (base, own): (Option<&[u8]>, Option<&[u8]>) = match own_case {
                Own::Same => (Some(BASE), Some(BASE)),
                Own::Changed => (Some(BASE), Some(b"changed")),
                Own::Reverted => (Some(BASE), Some(SEEN)),
                Own::New => (None, Some(b"new")),
                Own::Deleted => (Some(BASE), None),
                Own::Never => (None, None),
            };

            for (now, verdict) in NOW.into_iter().zip(expected) {
                let outside = match now {
                    Now::AsSeen => seen,
                    Now::AsOwn => own,
                    Now::Other => Some(b"other".as_slice()),
                    Now::Gone => None,
                };
                let file = Sides {
                    seen,
                    outside,
                    base,
                    own,
                };
                assert_eq!(decide(file), verdict, "{seen:?} {own_case:?} {now:?}");
            }
        }
    }
}
