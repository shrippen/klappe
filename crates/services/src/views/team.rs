//! The rows of the cast and the team (Besetzung/Team).

use klappe_model::{Agency, Blocked, PersonDetails};
use serde::Serialize;

/// A person with their contact.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PersonRow {
    pub id: String,
    pub name: String,
    /// The department's name, as `lighting`; `None` for none.
    pub department: Option<&'static str>,
    pub function: String,
    /// The agency's name, empty for none.
    pub agency: String,
    pub phone: String,
    pub mail: String,
    pub address: String,
    /// Confidential: sizes, diet, allergies, emergency contact (N-52).
    #[serde(flatten)]
    pub details: PersonDetails,
    /// When they cannot be had (N-51), by first day.
    pub blocked: Vec<Blocked>,
}

/// A distribution list with the addresses it reaches.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListRow {
    pub id: String,
    pub name: String,
    /// The ids of the persons and agencies on it.
    pub persons: Vec<String>,
    pub agencies: Vec<String>,
    /// The mail addresses of the members, comma separated, each once (N-54).
    pub addresses: String,
}

/// The agencies and lists of the project.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AgencyRows {
    /// By name.
    pub agencies: Vec<Agency>,
    /// In the order they were made.
    pub lists: Vec<ListRow>,
}

/// Who plays a character and under which number.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CastingRow {
    pub character: String,
    /// The id of the person who plays it.
    pub fixed: Option<String>,
    /// The ids of the persons proposed, the fixed one among them.
    pub proposed: Vec<String>,
    /// The cast number; `None` for a group of extras.
    pub number: Option<u32>,
    /// The number is stored (set by hand or locked), not worked out from the book.
    pub stored: bool,
    /// In how many scenes of the book the character is.
    pub scenes: usize,
}
