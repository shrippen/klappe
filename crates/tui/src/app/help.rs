//! The help box (`F1`).

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{App, Flow, Mode, LIST_PAGE};

impl App {
    pub(super) fn open_help(&mut self) -> Flow {
        self.mode = Mode::Help;
        self.help_scroll = 0;
        Flow::Continue
    }

    /// Keeps the help's scroll within what a screen of `rows` rows can show.
    pub(crate) fn clamp_help(&mut self, rows: usize) {
        let lines = self.texts.help.len();
        let room = crate::ui_popup::help_height(lines, rows).saturating_sub(2);

        self.help_scroll = self.help_scroll.min(lines.saturating_sub(room));
    }

    /// Up, Down and the page keys scroll the help; any other key closes it.
    pub(super) fn help_key(&mut self, key: KeyEvent) -> Flow {
        match key.code {
            KeyCode::Up => self.help_scroll = self.help_scroll.saturating_sub(1),
            KeyCode::Down => self.help_scroll += 1,
            KeyCode::PageUp => self.help_scroll = self.help_scroll.saturating_sub(LIST_PAGE),
            KeyCode::PageDown => self.help_scroll += LIST_PAGE,
            _ => self.mode = Mode::Normal,
        }

        Flow::Continue
    }
}
