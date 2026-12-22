//! The ASC MHL history (v2.0) of a folder: which files it holds, with their checksums, and
//! what became of them.
//! Spec: <https://github.com/ascmitc/mhl-specification>, schema and reference tool:
//! <https://github.com/ascmitc/mhl>.
//!
//! ```text
//! <folder>/ascmhl/0001_<folder name>_<YYYY-MM-DD>_<HHMMSS>Z.mhl   one generation per run
//! <folder>/ascmhl/ascmhl_chain.xml                                 the generations, in order
//!
//! write_generation   files copied here (klappe-abzug)
//! follow_renames     files renamed here (Klappe, sorting into folders)
//! ```
//!
//! A generation lists the files a run left right, with their XXH3-128 (`xxh128`, 32 hex
//! digits). Each hash is `original` when no earlier generation knew the file, `verified` when
//! one did with the same hash, `failed` when with another; a renamed file names its
//! `previousPath`. The chain holds each generation's C4 id, the only hash the reference tool
//! writes there.
//!
//! Depends on nothing in the workspace and knows no project.

mod c4;
mod checksum;
mod error;
mod files;
mod history;
mod host;
mod moved;
mod xml;

pub use checksum::{hash_on_disk, hex, new_hasher, CHUNK};
pub use error::MhlError;
pub use files::{create_fresh, write_atomic, PART_SUFFIX};
pub use history::{history_dir, write_generation, Author, Entry, Process, Written};
pub use moved::{follow_renames, has_history, listed_hashes, Renamed};
