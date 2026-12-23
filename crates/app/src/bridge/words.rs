//! The project's own words (K-24), from the project dialog.

use super::qobject;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::{Daylight, WordList};

/// The combo box's value for a time of day that counts as night.
const NIGHT: &str = "night";

impl qobject::Controller {
    pub(super) fn add_word(
        mut self: Pin<&mut Self>,
        list: &QString,
        word: &QString,
        light: &QString,
    ) -> bool {
        let Some(list) = WordList::from_name(&list.to_string()) else {
            return false;
        };
        let light = match light.to_string() == NIGHT {
            true => Daylight::Night,
            false => Daylight::Day,
        };
        let result = self
            .as_mut()
            .session()
            .map(|s| s.add_word(list, &word.to_string(), light));

        self.report(result)
    }

    pub(super) fn remove_word(mut self: Pin<&mut Self>, list: &QString, word: &QString) -> bool {
        let Some(list) = WordList::from_name(&list.to_string()) else {
            return false;
        };
        let result = self.as_mut().session().map(|s| {
            s.remove_word(list, &word.to_string());
            Ok(())
        });

        self.report(result)
    }
}
