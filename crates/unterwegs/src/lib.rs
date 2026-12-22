//! What the data from set has in common, whatever the module (`unterwegs/<module>/` in
//! FORMAT.md, E-19): marks and registers that make two devices' data joinable, entries with
//! an id, a birth and a deletion, groups of joined entries, names, points in time, and what
//! their device files share.
//! No window, files, clock or system; knows no module.

mod device_file;
mod entity;
mod error;
mod groups;
mod mark;
mod names;
mod stamp;
mod union;

pub use device_file::{check_conflicts, check_schema, device_file};
pub use entity::{Belongs, Deleted, Entity};
pub use error::{FileError, SetError};
pub use groups::{age, roots, Part};
pub use mark::{DeviceId, Mark, Now, Reg};
pub use names::{clean_name, same_name};
pub use stamp::Stamp;
pub use union::{base_first, union_into};
