//! What the data from set has in common, whatever the module (`unterwegs/<module>/` in
//! FORMAT.md, E-19): marks and registers that make two devices' data joinable, entries with
//! an id, a birth and a deletion, groups of joined entries, names, and points in time.
//! No window, files, clock or system; knows no module.

mod entity;
mod error;
mod groups;
mod mark;
mod names;
mod stamp;

pub use entity::{Belongs, Deleted, Entity};
pub use error::SetError;
pub use groups::{age, roots, Part};
pub use mark::{DeviceId, Mark, Now, Reg};
pub use names::{clean_name, same_name};
pub use stamp::Stamp;
