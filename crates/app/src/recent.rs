//! The recently opened projects: the stored list and the rows of the start page. A row is
//! the project's card, which the session makes (`pending_card`, `project_card`).

use std::path::Path;

use klappe_services::{pending_card, CardState, ProjectCard};
use serde_json::{json, Value};

use crate::fileurl;

const HOME_SHORT: &str = "~";

/// Projects the start page remembers.
pub const RECENT_MAX: usize = 8;

/// The stored list (a JSON array of folders); anything else reads as empty.
pub fn parse_recent(stored: &str) -> Vec<String> {
    serde_json::from_str(stored).unwrap_or_default()
}

/// `path` first, once, and no more than `RECENT_MAX` in all.
pub fn push_recent(list: &[String], path: &str) -> Vec<String> {
    let mut out = vec![path.to_owned()];
    out.extend(list.iter().filter(|p| p.as_str() != path).cloned());
    out.truncate(RECENT_MAX);
    out
}

/// `list` with `new` where `old` stood (a project that moved); once, if `new` was listed.
pub fn replace_recent(list: &[String], old: &str, new: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for path in list {
        let path = if path == old { new } else { path };
        if !out.iter().any(|p| p == path) {
            out.push(path.to_owned());
        }
    }

    out
}

/// The list as it is stored.
pub fn recent_store(list: &[String]) -> String {
    serde_json::to_string(list).unwrap_or_default()
}

/// `[{ path, shortPath, name, state }]` for the start page before the cards are read, see
/// `pending_card`. `shortPath` is the path with the home folder as `~` (the tile's tooltip).
pub fn recent_view(list: &[String]) -> String {
    cards_view(list, &[])
}

/// `[{ path, shortPath, name, state, scenes, modifiedS, preview }]`, `state` being `loading`,
/// `ready`, `missing`, `unconverted` or `unreadable`, `preview` a `file://` URL or empty. `cards` are the
/// first of `list` that are read; the others are `pending_card`s.
pub fn cards_view(list: &[String], cards: &[ProjectCard]) -> String {
    let rows: Vec<_> = list
        .iter()
        .enumerate()
        .map(|(n, path)| match cards.get(n) {
            Some(card) => row(card),
            None => row(&pending_card(Path::new(path))),
        })
        .collect();

    Value::Array(rows).to_string()
}

fn row(card: &ProjectCard) -> Value {
    let path = card.path.to_string_lossy();

    json!({
        "path": path,
        "shortPath": short_path(&path),
        "name": card.name,
        "state": card_state(card.state),
        "scenes": card.scenes,
        "modifiedS": card.modified_s,
        "preview": card.preview.as_deref().map(fileurl::from_path).unwrap_or_default(),
    })
}

/// `list` without `path`.
pub fn forget_recent(list: &[String], path: &str) -> Vec<String> {
    list.iter()
        .filter(|p| p.as_str() != path)
        .cloned()
        .collect()
}

/// `path` with `home` at its start as `~`; unchanged elsewhere.
fn tilde(path: &str, home: &Path) -> String {
    match Path::new(path).strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => HOME_SHORT.to_owned(),
        Ok(rest) => format!("{HOME_SHORT}/{}", rest.to_string_lossy()),
        Err(_) => path.to_owned(),
    }
}

pub(crate) fn short_path(path: &str) -> String {
    match std::env::var_os(crate::folders::HOME_VAR) {
        Some(home) if !home.is_empty() => tilde(path, Path::new(&home)),
        _ => path.to_owned(),
    }
}

fn card_state(state: CardState) -> &'static str {
    match state {
        CardState::Loading => "loading",
        CardState::Ready => "ready",
        CardState::Missing => "missing",
        CardState::Unconverted => "unconverted",
        CardState::Unreadable => "unreadable",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn list(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|p| (*p).to_owned()).collect()
    }

    #[test]
    fn the_newest_project_comes_first_once() {
        let recent = push_recent(&list(&["/a", "/b", "/c"]), "/b");

        assert_eq!(recent, list(&["/b", "/a", "/c"]));
    }

    #[test]
    fn a_moved_project_keeps_its_place() {
        let recent = replace_recent(&list(&["/a", "/b", "/c"]), "/b", "/n");

        assert_eq!(recent, list(&["/a", "/n", "/c"]));
        assert_eq!(
            replace_recent(&list(&["/a", "/n", "/b"]), "/b", "/n"),
            list(&["/a", "/n"])
        );
        assert_eq!(replace_recent(&list(&["/a"]), "/x", "/n"), list(&["/a"]));
    }

    #[test]
    fn only_eight_are_kept() {
        let mut recent = Vec::new();
        for n in 0..RECENT_MAX + 3 {
            recent = push_recent(&recent, &format!("/p{n}"));
        }

        assert_eq!(recent.len(), RECENT_MAX);
        assert_eq!(recent[0], format!("/p{}", RECENT_MAX + 2));
        assert!(!recent.contains(&"/p0".to_owned()));
    }

    #[test]
    fn the_store_round_trips_and_bad_text_is_empty() {
        let recent = list(&["/a", "/b c"]);

        assert_eq!(parse_recent(&recent_store(&recent)), recent);
        assert!(parse_recent("").is_empty());
        assert!(parse_recent("{\"a\":1}").is_empty());
    }

    #[test]
    fn the_view_keeps_folders_that_are_gone_as_missing() {
        let here = env!("CARGO_MANIFEST_DIR");
        let view: Value = serde_json::from_str(&recent_view(&list(&[here, "/gibt/es/nicht"])))
            .unwrap_or_default();

        assert_eq!(view.as_array().map(Vec::len), Some(2));
        assert_eq!(view[0]["name"], "app");
        assert_eq!(view[0]["path"], here);
        assert_eq!(view[0]["state"], "loading");
        assert_eq!(view[1]["name"], "nicht");
        assert_eq!(view[1]["state"], "missing");
    }

    #[test]
    fn the_cards_replace_the_rows_they_cover() {
        let here = env!("CARGO_MANIFEST_DIR");
        let card = ProjectCard {
            path: PathBuf::from(here),
            name: "Film".into(),
            scenes: 3,
            modified_s: 7,
            preview: Some(PathBuf::from("/cache/a.png")),
            state: CardState::Ready,
        };
        let view: Value =
            serde_json::from_str(&cards_view(&list(&[here, "/gibt/es/nicht"]), &[card]))
                .unwrap_or_default();

        assert_eq!(view[0]["name"], "Film");
        assert_eq!(view[0]["state"], "ready");
        assert_eq!(view[0]["scenes"], 3);
        assert_eq!(view[0]["modifiedS"], 7);
        assert_eq!(view[0]["preview"], "file:///cache/a.png");
        assert_eq!(view[1]["state"], "missing");
    }

    #[test]
    fn the_home_folder_is_a_tilde() {
        let home = Path::new("/home/anna");

        assert_eq!(tilde("/home/anna/film/a.klappe", home), "~/film/a.klappe");
        assert_eq!(tilde("/home/anna", home), "~");
        assert_eq!(tilde("/home/annabel/a", home), "/home/annabel/a");
        assert_eq!(tilde("/srv/film", home), "/srv/film");
    }

    #[test]
    fn the_rows_carry_the_short_path() {
        let view: Value =
            serde_json::from_str(&recent_view(&list(&["/gibt/es/nicht"]))).unwrap_or_default();

        assert_eq!(view[0]["shortPath"], "/gibt/es/nicht");
    }

    #[test]
    fn a_forgotten_project_leaves_the_list() {
        let rest = forget_recent(&list(&["/a", "/b", "/c"]), "/b");

        assert_eq!(rest, list(&["/a", "/c"]));
    }
}
