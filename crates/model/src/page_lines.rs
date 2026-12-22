//! The running head and foot of the screenplay PDF (K-38): `[page_lines]` in `projekt.toml`.
//! The texts hold placeholders in the file's own words (`{page}`); `services/` words them for a
//! surface and fills them in per page.
//!
//! ```text
//! top_left      top_center      top_right
//!                  page
//! bottom_left   bottom_center   bottom_right
//! ```

use serde::{Deserialize, Serialize};

/// The top right of a project that never chose: the page number as printed without this.
const DEFAULT_TOP_RIGHT: &str = "{page}.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageLines {
    pub top_left: String,
    pub top_center: String,
    pub top_right: String,
    pub bottom_left: String,
    pub bottom_center: String,
    pub bottom_right: String,
    /// The first page carries the lines too.
    pub first_page: bool,
}

impl Default for PageLines {
    fn default() -> Self {
        Self {
            top_left: String::new(),
            top_center: String::new(),
            top_right: DEFAULT_TOP_RIGHT.to_owned(),
            bottom_left: String::new(),
            bottom_center: String::new(),
            bottom_right: String::new(),
            first_page: false,
        }
    }
}

impl PageLines {
    /// The six texts, top before bottom, left to right.
    pub fn fields_mut(&mut self) -> [&mut String; 6] {
        [
            &mut self.top_left,
            &mut self.top_center,
            &mut self.top_right,
            &mut self.bottom_left,
            &mut self.bottom_center,
            &mut self.bottom_right,
        ]
    }
}
