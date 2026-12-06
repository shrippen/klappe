//! The project's material on the command line (D-68): the YAML listing of `services/`, as is.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args;
use klappe_services::{error_text, Language};

use crate::open::open_project;
use crate::{language_of, refuse, LanguageArg};

/// The flags of `material`.
#[derive(Debug, Args)]
pub(crate) struct MaterialArgs {
    /// The project folder.
    #[arg(long)]
    project: PathBuf,
    /// Language of an error message; the system's if left out.
    #[arg(long, value_enum)]
    language: Option<LanguageArg>,
}

impl MaterialArgs {
    pub(crate) fn run(self) -> ExitCode {
        match listing(&self.project, language_of(self.language)) {
            Ok(text) => {
                print!("{text}");

                ExitCode::SUCCESS
            }
            Err(message) => refuse(message),
        }
    }
}

fn listing(project: &Path, language: Language) -> Result<String, String> {
    let session = open_project(project, language)?;
    let materials = session.materials().map_err(|e| error_text(language, &e))?;

    materials
        .listing_yaml()
        .map_err(|e| error_text(language, &e))
}
