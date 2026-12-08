//! The address of a server folder and the way back.

use super::*;

#[test]
fn state_keeps_special_characters_in_one_form() {
    let state = State::new("https://cloud/dav/%c3%a4 b+c#d%zz");

    assert_eq!(state.ziel(), "https://cloud/dav/%C3%A4%20b%2Bc%23d%25zz");
}

#[test]
fn a_literal_and_an_escaped_character_are_one_address() {
    assert_eq!(
        State::new("https://cloud/dav/ä b").ziel(),
        State::new("https://cloud/dav/%C3%A4%20b").ziel()
    );
}

const ACCOUNT: &str = "https://cloud/dav/files/anna/";

#[test]
fn a_folder_comes_back_from_its_address() {
    for folder in [
        "Film",
        "Mein Film",
        "ä#+b",
        "a%20b",
        "x%2Fy",
        "100%",
        "A/B/C d",
    ] {
        let state = State::new(&address(ACCOUNT, folder));

        assert_eq!(state.folder(ACCOUNT).as_deref(), Some(folder), "{folder}");
    }
}

#[test]
fn the_address_joins_account_and_folder_with_one_slash() {
    assert_eq!(
        address(ACCOUNT, "Film"),
        "https://cloud/dav/files/anna/Film"
    );
    assert_eq!(address("https://cloud/dav", "a/b"), "https://cloud/dav/a/b");
}

#[test]
fn a_state_for_no_folder_or_another_account_has_no_folder() {
    let other = State::new(&address("https://other/dav/", "Film"));

    assert_eq!(State::default().folder(ACCOUNT), None);
    assert_eq!(State::new(ACCOUNT).folder(ACCOUNT), None);
    assert_eq!(other.folder(ACCOUNT), None);
}

#[test]
fn the_account_is_compared_in_its_normal_form() {
    let state = State::new(&address(ACCOUNT, "Film"));

    assert_eq!(
        state.folder("HTTPS://Cloud/dav/files/anna").as_deref(),
        Some("Film")
    );
}
