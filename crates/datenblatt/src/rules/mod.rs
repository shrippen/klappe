//! The rules: carrying values over, completeness, warnings and the edits.

mod dates;
mod focus;
mod gaps;
mod media;
mod next;
mod records;
mod template_edit;
mod trash;
mod values;
mod warn;

pub use dates::default_date;
pub use gaps::{Gap, GapKind, Open, Target};
pub use media::GoneMedia;
pub use records::{EntityKind, FilterEdit, LensEdit, SplatEdit};
pub use template_edit::{FieldEdit, Step};
pub use trash::{TrashEntry, TrashKind, TrashName};
pub use warn::LightWarning;
