//! Material management core (D-68). Pure: no file access, clock, processes or randomness.
//!
//! ```text
//! scan (FileInfo) -> group -> Recording -> Catalog <- refresh
//!                                             |
//!              arrange -> what moves where |
//!                         suggest -> Suggestion -> accept / reject
//! ```

mod arrange;
mod catalog;
mod error;
mod file;
mod group;
mod recording;
mod refresh;
mod roles;
mod suggest;
mod template;
mod yaml;

pub use arrange::{arrange, ArrangeRules, Arrangement, PathChange, ProxyPlace, Stay};
pub use catalog::{Catalog, Source, SCHEMA};
pub use error::MaterialError;
pub use file::{Camera, FileInfo, MediaKind, Meta};
pub use group::{group, Group, GroupRules, DEFAULT_SERIES_GAP_S};
pub use recording::{Assignment, Part, Recording, Version};
pub use refresh::refresh;
pub use roles::{Role, RoleList, Task};
pub use suggest::{accept, reject, suggest, ClockOffsets, Proposal, Reason, Suggestion};
pub use template::{FolderTemplate, Placeholder, TemplateError};
