//! What the window keeps per machine (F3): targets, template, project. No secrets.
//!
//! `<config>/klappe/abzug-fenster.yaml`, the config folder as in the CLI's device id.

use crate::error::FensterError;
use klappe_abzug::DEFAULT_TEMPLATE;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const APP_DIR: &str = "klappe";
const FILE_NAME: &str = "abzug-fenster.yaml";
const PART_SUFFIX: &str = ".teil";
const BROKEN_SUFFIX: &str = ".kaputt";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Settings {
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default = "default_template")]
    pub template: String,
    #[serde(default)]
    pub project: Option<String>,
}

fn default_template() -> String {
    DEFAULT_TEMPLATE.to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            targets: Vec::new(),
            template: default_template(),
            project: None,
        }
    }
}

/// The config folder: `$XDG_CONFIG_HOME`, else the system's (`%APPDATA%` on Windows,
/// `~/Library/Application Support` on macOS, `~/.config` elsewhere).
pub(crate) fn config_dir() -> Result<PathBuf, FensterError> {
    let var = |name: &str| env::var_os(name).filter(|v| !v.is_empty());
    if let Some(dir) = var("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(dir));
    }
    if cfg!(windows) {
        return var("APPDATA")
            .map(PathBuf::from)
            .ok_or(FensterError::NoConfigDir);
    }
    let home = PathBuf::from(var("HOME").ok_or(FensterError::NoConfigDir)?);
    if cfg!(target_os = "macos") {
        return Ok(home.join("Library/Application Support"));
    }
    Ok(home.join(".config"))
}

/// Where the settings file lies in `config`.
pub(crate) fn file_in(config: &Path) -> PathBuf {
    config.join(APP_DIR).join(FILE_NAME)
}

impl Settings {
    /// The settings in `config`; the defaults when there is no file yet.
    pub(crate) fn load(config: &Path) -> Result<Self, FensterError> {
        let path = file_in(config);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => return Err(FensterError::Io { path, source }),
        };

        serde_norway::from_str(&text).map_err(|e| FensterError::Yaml {
            path,
            reason: e.to_string(),
        })
    }

    pub(crate) fn save(&self, config: &Path) -> Result<(), FensterError> {
        let path = file_in(config);
        let text = serde_norway::to_string(self).map_err(|e| FensterError::Yaml {
            path: path.clone(),
            reason: e.to_string(),
        })?;
        let io = |source| FensterError::Io {
            path: path.clone(),
            source,
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(io)?;
        }

        // Written beside, then renamed: a crash leaves the old file whole.
        let part = suffixed(&path, PART_SUFFIX);
        fs::write(&part, text).map_err(io)?;

        fs::rename(&part, &path).map_err(io)
    }

    /// Moves a file that cannot be read to `<name>.kaputt`, so a new one can be written
    /// without losing what the user had.
    pub(crate) fn set_aside(config: &Path) -> Result<(), FensterError> {
        let path = file_in(config);

        fs::rename(&path, suffixed(&path, BROKEN_SUFFIX))
            .map_err(|source| FensterError::Io { path, source })
    }
}

fn suffixed(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);

    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::scratch;

    #[test]
    fn no_file_gives_the_defaults() {
        let config = scratch("settings-none");

        let settings = Settings::load(&config).unwrap();

        assert_eq!(settings, Settings::default());
        assert_eq!(settings.template, DEFAULT_TEMPLATE);
    }

    #[test]
    fn saved_settings_come_back() {
        let config = scratch("settings-roundtrip");
        let settings = Settings {
            targets: vec!["/ssd/a".into(), "/ssd/b".into()],
            template: "{datum}/{karte}/{pfad}".into(),
            project: Some("/film/projekt".into()),
        };

        settings.save(&config).unwrap();

        assert!(config.join("klappe/abzug-fenster.yaml").is_file());
        assert_eq!(Settings::load(&config).unwrap(), settings);
    }

    #[test]
    fn a_missing_key_takes_its_default() {
        let config = scratch("settings-partial");
        fs::create_dir_all(config.join("klappe")).unwrap();
        fs::write(config.join("klappe/abzug-fenster.yaml"), "targets: [/x]\n").unwrap();

        let settings = Settings::load(&config).unwrap();

        assert_eq!(settings.targets, vec!["/x".to_string()]);
        assert_eq!(settings.template, DEFAULT_TEMPLATE);
        assert_eq!(settings.project, None);
    }

    #[test]
    fn a_broken_file_is_an_error() {
        let config = scratch("settings-broken");
        fs::create_dir_all(config.join("klappe")).unwrap();
        fs::write(config.join("klappe/abzug-fenster.yaml"), "targets: {\n").unwrap();

        assert!(matches!(
            Settings::load(&config),
            Err(FensterError::Yaml { .. })
        ));
    }
}
