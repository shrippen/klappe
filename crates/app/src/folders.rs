//! The folders in the user's home: the cache for previews, the data folder for the example
//! copies and new projects.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use klappe_services::{Language, ServiceError, Session};

const CACHE_VAR: &str = "XDG_CACHE_HOME";
pub(crate) const HOME_VAR: &str = "HOME";
const CACHE_FALLBACK: &str = ".cache";
const DATA_FALLBACK: &str = ".local/share";
const CACHE_APP_DIR: &str = "klappe";
const DATA_VAR: &str = "XDG_DATA_HOME";
const DATA_APP_DIR: &str = "klappe";
const EXAMPLES_DIR: &str = "beispiel";
const BLANK_DIR: &str = "entwuerfe";

/// `xdg` as the base if absolute, else `home` joined with `fallback` if absolute; `None` if
/// neither is. Empty and relative values count as unset, or the path would depend on the
/// working directory.
fn base_dir(xdg: Option<OsString>, home: Option<OsString>, fallback: &str) -> Option<PathBuf> {
    let absolute = |v: OsString| Some(PathBuf::from(v)).filter(|p| p.is_absolute());

    xdg.and_then(absolute)
        .or_else(|| home.and_then(absolute).map(|h| h.join(fallback)))
}

/// Where the app keeps what it can make again (previews): `$XDG_CACHE_HOME/klappe`, else
/// `~/.cache/klappe`.
pub fn cache_dir() -> Option<PathBuf> {
    let base = base_dir(
        std::env::var_os(CACHE_VAR),
        std::env::var_os(HOME_VAR),
        CACHE_FALLBACK,
    )?;

    Some(base.join(CACHE_APP_DIR))
}

/// Where the app keeps what the user may change (the example copies): `$XDG_DATA_HOME/klappe`,
/// else `~/.local/share/klappe`.
pub fn data_dir() -> Option<PathBuf> {
    let base = base_dir(
        std::env::var_os(DATA_VAR),
        std::env::var_os(HOME_VAR),
        DATA_FALLBACK,
    )?;

    Some(base.join(DATA_APP_DIR))
}

/// The user's copy of the example in `language`, below `data`: `beispiel/beispiel-de.klappe`.
pub fn example_dir(language: Language, data: &Path) -> PathBuf {
    let name = match language {
        Language::German => "beispiel-de.klappe",
        Language::English => "beispiel-en.klappe",
    };

    data.join(EXAMPLES_DIR).join(name)
}

/// Whether `dir` lies in the drafts folder below `data`, the program's own: nobody backs it up.
pub fn is_draft(dir: &Path, data: &Path) -> bool {
    dir.starts_with(data.join(BLANK_DIR))
}

/// A new project in `data/entwuerfe`, see `Session::create_blank`.
pub fn blank_project(language: Language, data: &Path) -> Result<Session, ServiceError> {
    Session::create_blank(&data.join(BLANK_DIR), language)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(s: &str) -> Option<OsString> {
        Some(OsString::from(s))
    }

    #[test]
    fn an_empty_or_relative_home_is_no_base() {
        assert_eq!(base_dir(None, os(""), DATA_FALLBACK), None);
        assert_eq!(base_dir(None, os("home"), DATA_FALLBACK), None);
        assert_eq!(base_dir(None, None, DATA_FALLBACK), None);
    }

    #[test]
    fn an_empty_or_relative_xdg_falls_back_to_home() {
        let want = Some(PathBuf::from("/h/.cache"));

        assert_eq!(base_dir(os(""), os("/h"), CACHE_FALLBACK), want);
        assert_eq!(base_dir(os("rel"), os("/h"), CACHE_FALLBACK), want);
        assert_eq!(
            base_dir(os("/x"), os("/h"), CACHE_FALLBACK),
            Some(PathBuf::from("/x"))
        );
    }

    #[test]
    fn a_blank_project_has_one_scene_with_its_plan_and_is_saved() {
        let data = std::env::current_exe()
            .map(|e| e.with_file_name("folders-blank"))
            .unwrap_or_default();
        let _ = std::fs::remove_dir_all(&data);

        let first = blank_project(Language::German, &data).unwrap();
        let second = blank_project(Language::English, &data).unwrap();

        assert!(first.dir().ends_with("entwuerfe/unbenannt-1.klappe"));
        assert!(second.dir().ends_with("entwuerfe/untitled-1.klappe"));
        assert_eq!(first.project().title, "Unbenannt");
        assert_eq!(first.project().scenes.len(), 1);
        assert!(first.plan().is_some());
        assert!(!first.is_dirty());
        assert!(
            !first.can_undo(),
            "the blank plan must not undo into an empty project"
        );

        let third = blank_project(Language::German, &data).unwrap();
        assert!(third.dir().ends_with("unbenannt-2.klappe"));
        assert_eq!(third.project().title, "Unbenannt 2");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn a_draft_is_a_project_below_the_drafts_folder() {
        let data = Path::new("/data/klappe");

        assert!(is_draft(&data.join("entwuerfe/unbenannt-1.klappe"), data));
        assert!(!is_draft(&data.join("beispiel/beispiel-de.klappe"), data));
        assert!(!is_draft(Path::new("/home/a/entwuerfe/x.klappe"), data));
    }

    #[test]
    fn the_example_copy_lives_in_the_data_folder_by_language() {
        let data = Path::new("/data/klappe");

        assert_eq!(
            example_dir(Language::German, data),
            Path::new("/data/klappe/beispiel/beispiel-de.klappe")
        );
        assert_eq!(
            example_dir(Language::English, data),
            Path::new("/data/klappe/beispiel/beispiel-en.klappe")
        );
    }
}
