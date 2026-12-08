//! The data from the set (E-19 to E-23): what Klappe Companion records in `unterwegs/vfx/`,
//! read and shown, and Klappe's own file there with the template, lenses and filters it sets
//! for the phones.
//!
//! ```text
//! unterwegs/vfx/<phone>.yaml ─┐ read_device ┐
//! unterwegs/vfx/<klappe>.yaml ─┘ (datenblatt)├─ merge_projects ─ unify ─▶ one data sheet
//!                                             │                            │ view, config
//! edit: sheet ─ datenblatt edit ─ write_back ─┴─ only what changed ─▶ Klappe's own file
//! ```
//! The project is the Klappe project: all sheets of all files are one data sheet (`unify`).
//! Klappe writes only its own file, at once and outside undo (E-21), after reading it anew
//! and joining the change into it. A file that cannot be read (newer schema, Git conflict
//! marks) is reported and never overwritten; it never stops the project from opening.

mod edit;
mod problem;
mod read;
mod suggest;
mod view;

use std::path::{Path, PathBuf};

use klappe_model::{Project, VfxPoint};

pub use edit::SetEdit;
pub use problem::SetProblem;
pub use view::SetKept;

/// The folder of the module below `unterwegs/`.
const MODULE: &str = "vfx";

/// What the plan says of one shot, to match the set data against.
#[derive(Debug)]
struct PlanShot {
    id: String,
    needs: Vec<String>,
    done: Vec<String>,
}

/// The data from the set of one project folder on this machine.
#[derive(Debug)]
pub struct SetData {
    dir: PathBuf,
    /// This machine's `klappe/` config folder, which holds its device id.
    config: PathBuf,
    /// The name of a data sheet Klappe makes when there is none: the project's.
    title: String,
    points: Vec<VfxPoint>,
    shots: Vec<PlanShot>,
}

impl SetData {
    /// `dir` is the project folder, `config` the machine's config folder for Klappe; the
    /// project gives the shots and the checklist the set data is matched against.
    pub fn new(dir: &Path, config: &Path, project: &Project) -> Self {
        let shots = project
            .scenes
            .iter()
            .flat_map(|scene| &scene.plans)
            .flat_map(|plan| &plan.shots)
            .map(|shot| PlanShot {
                id: shot.id.clone(),
                needs: shot.vfx.needs.clone(),
                done: shot.vfx.done.clone(),
            })
            .collect();

        SetData {
            dir: dir.to_path_buf(),
            config: config.to_path_buf(),
            title: project.title.clone(),
            points: crate::vfx::points(project),
            shots,
        }
    }
}
