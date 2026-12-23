//! The strands as the surfaces show them (K-43).

use serde::Serialize;

/// A strand on a scene: what a row draws and names.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StrandMark {
    pub id: String,
    pub name: String,
    /// The colour's name, as `purple`.
    pub color: &'static str,
}

/// A strand of the project's list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StrandRow {
    pub id: String,
    pub name: String,
    pub color: &'static str,
    /// How many scenes carry it.
    pub scenes: usize,
}
