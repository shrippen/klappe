//! Reading the files of `unterwegs/vfx/`: every device's file, joined into the one data sheet
//! the Klappe project has.

use jiff::tz::Offset;
use jiff::Timestamp;
use klappe_datenblatt::{
    join_projects, merge_projects, read_as_one, read_device, DeviceId, Mark, Now, Reg, Sheet,
    Stamp, VfxError,
};
use uuid::Uuid;

use super::problem::SetProblem;
use super::{SetData, MODULE};
use crate::error::ServiceError;

/// The files of the folder, each read or why not.
pub(super) struct Loaded {
    files: Vec<(String, Result<Vec<Sheet>, SetProblem>)>,
}

impl SetData {
    pub(super) fn load(&self) -> Result<Loaded, ServiceError> {
        let files = klappe_store::read_device_files(&self.dir, MODULE)?
            .into_iter()
            .map(|(device, bytes)| {
                let read = parse(&device, &bytes);

                (device, read)
            })
            .collect();

        Ok(Loaded { files })
    }
}

impl Loaded {
    /// The sheets of every file that could be read, joined by id. Does not depend on the
    /// order of the files.
    pub(super) fn merged(&self) -> Vec<Sheet> {
        self.files
            .iter()
            .filter_map(|(_, read)| read.as_ref().ok())
            .fold(Vec::new(), |all, sheets| merge_projects(&all, sheets))
    }

    /// What `device`'s own file holds; its problem if it cannot be read (it is then not
    /// written, as that would destroy it). No file is no sheets.
    pub(super) fn own(&self, device: &str) -> Result<Vec<Sheet>, SetProblem> {
        match self.files.iter().find(|(d, _)| d == device) {
            Some((_, read)) => read.clone(),
            None => Ok(Vec::new()),
        }
    }

    /// The files that could not be read.
    pub(super) fn faults(&self) -> Vec<SetProblem> {
        self.files
            .iter()
            .filter_map(|(_, read)| read.as_ref().err().cloned())
            .collect()
    }
}

fn parse(device: &str, bytes: &[u8]) -> Result<Vec<Sheet>, SetProblem> {
    let unreadable = |message: String| SetProblem::Unreadable {
        device: device.to_string(),
        message,
    };
    let text = std::str::from_utf8(bytes).map_err(|e| unreadable(e.to_string()))?;

    read_device(text).map_err(|e| match e {
        VfxError::SchemaTooNew { found, max } => SetProblem::Newer {
            device: device.to_string(),
            found,
            max,
        },
        VfxError::Conflict { line } => SetProblem::Conflict {
            device: device.to_string(),
            line,
        },
        other => unreadable(other.to_string()),
    })
}

/// A moment older than every edit, for joins and a sheet only shown, never written.
pub(super) fn zero_now() -> Now {
    Now {
        stamp: Stamp::new(Timestamp::UNIX_EPOCH, Offset::UTC),
        mark: Mark::ZERO,
    }
}

/// The sheets as one Klappe project has them: the project is the folder, so all of them are
/// one data sheet, whatever their name, id or `belongs`. Each younger sheet is joined into
/// the oldest, and a sheet's own deletion counts for nothing: its days and takes show unless
/// they are deleted themselves. Only a copy: what is stored keeps its edges and marks.
pub(super) fn unify(stored: &[Sheet]) -> Vec<Sheet> {
    let mut copy = stored.to_vec();
    for sheet in &mut copy {
        sheet.deleted = Reg::zero(None);
    }

    let Some(root) = copy.iter().min_by_key(|s| (s.born, s.id)).map(|s| s.id) else {
        return copy;
    };
    let others: Vec<Uuid> = copy.iter().map(|s| s.id).filter(|id| *id != root).collect();
    for id in others {
        // Only a pair that is one already refuses, and then there is nothing to join.
        let _ = join_projects(&mut copy, root, id, zero_now());
    }

    copy
}

/// The data sheet of the Klappe project; `None` while no file holds one.
pub(super) fn one(stored: &[Sheet]) -> Option<Sheet> {
    read_as_one(&unify(stored)).into_iter().next()
}

/// The device id as a mark carries it.
pub(super) fn device_of(text: &str) -> Result<DeviceId, SetProblem> {
    text.parse()
        .map_err(|_| SetProblem::BadDevice(text.to_string()))
}
