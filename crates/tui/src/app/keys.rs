//! Keys: the dispatch by mode, the keys of every pane, the quit question and the wheel.

use klappe_services::{Slot, TextKind};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::time::Instant;

use super::{
    App, Flow, Focus, Mode, KEY_HEADING, KEY_TRANSITION, PAREN_CLOSE, PAREN_OPEN, WHEEL_ROWS,
};
use crate::buffer::Pos;
use crate::fountain::typed_caps;

impl App {
    pub fn handle_key(&mut self, key: KeyEvent) -> Flow {
        self.last_key = Some(Instant::now());
        match self.mode {
            Mode::Help => return self.help_key(key),
            Mode::ConfirmQuit => return self.answer_quit(key),
            Mode::Goto => return self.goto_key(key),
            Mode::Find => return self.find_key(key),
            Mode::Title => return self.title_key(key),
            Mode::Numbers => return self.numbers_key(key),
            Mode::Book => return self.book_key(key),
            Mode::Backup => return self.backup_key(key),
            Mode::Pdf => return self.pdf_key(key),
            Mode::Outside => return self.outside_key(key),
            Mode::Normal => {}
        }

        self.notice = None;
        let flow = self.normal_key(key);
        self.leave_pending();
        self.refresh();
        self.update_suggest();
        self.show_cursor_if_editing();

        flow
    }

    /// The keys that work whichever pane has the focus; the rest goes to the pane.
    fn normal_key(&mut self, key: KeyEvent) -> Flow {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);

        match (ctrl, key.code) {
            (true, KeyCode::Char(c)) => self.ctrl_key(c, key),
            (_, KeyCode::F(1)) => self.open_help(),
            (_, KeyCode::F(3)) => self.find_step(shift),
            (_, KeyCode::F(6)) => self.switch_focus(),
            _ => self.pane_key(key),
        }
    }

    fn ctrl_key(&mut self, c: char, key: KeyEvent) -> Flow {
        match c {
            'q' => self.ask_quit(),
            's' => self.save(),
            'z' => self.undo(),
            'y' => self.redo(),
            'g' => {
                self.jump();
                Flow::Continue
            }
            'p' => self.open_goto(),
            'b' => self.toggle_list(),
            'f' => self.open_find(),
            't' => self.open_title(),
            'n' => self.open_numbers(),
            'k' => self.open_book(),
            'e' => self.open_pdf(),
            _ => self.pane_key(key),
        }
    }

    fn show_cursor_if_editing(&mut self) {
        if self.focus == Focus::Editor {
            self.show_cursor();
        }
    }

    fn answer_quit(&mut self, key: KeyEvent) -> Flow {
        self.mode = Mode::Normal;
        match key.code {
            KeyCode::Char('y' | 'Y' | 'j' | 'J') => Flow::Quit,
            _ => Flow::Continue,
        }
    }

    fn ask_quit(&mut self) -> Flow {
        if !self.is_modified() {
            return Flow::Quit;
        }
        self.mode = Mode::ConfirmQuit;

        Flow::Continue
    }

    fn pane_key(&mut self, key: KeyEvent) -> Flow {
        match self.focus {
            Focus::List => self.list_key(key),
            Focus::Editor => self.editor_key(key),
        }
        Flow::Continue
    }

    /// Types the character; scene headings and cues turn to capitals as they go. A `)` typed
    /// before the `)` of a parenthetical steps over it.
    fn type_char(&mut self, c: char) {
        if c == PAREN_OPEN && self.open_paren() {
            return;
        }

        let Pos { line, col } = self.editor.cursor();
        let next = self.editor.lines()[line].chars().nth(col);
        if c == PAREN_CLOSE && next == Some(PAREN_CLOSE) && self.is_parenthetical(line) {
            self.editor.right();
            return;
        }

        self.editor.type_char(c);

        // A pending heading is capitalised once it is one (`INT.`), not while it may be prose.
        let pending = self.pending_kind(line).filter(|k| *k != TextKind::Heading);
        let Some(caps) = typed_caps(self.editor.lines(), line, pending) else {
            return;
        };
        self.editor.replace_line(caps);
    }

    fn editor_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match key.code {
            KeyCode::Char(c) if !ctrl => self.char_key(c, key.modifiers),
            KeyCode::Enter if key.modifiers.contains(KeyModifiers::ALT) => self.editor.newline(),
            KeyCode::Enter => self.enter(),
            KeyCode::Tab => self.tab(),
            KeyCode::Esc => self.dismiss_suggest(),
            KeyCode::Up if self.suggest.is_some() => self.move_suggest(-1),
            KeyCode::Down if self.suggest.is_some() => self.move_suggest(1),
            KeyCode::Backspace => self.editor.backspace(),
            KeyCode::Delete => self.editor.delete(),
            _ => self.move_key(key),
        }
    }

    /// A letter types; with `Alt` it turns the cursor line into a scene heading or a
    /// transition.
    fn char_key(&mut self, c: char, modifiers: KeyModifiers) {
        if !modifiers.contains(KeyModifiers::ALT) {
            self.type_char(c);
            return;
        }

        match c {
            KEY_HEADING => self.make_element(Slot::Heading),
            KEY_TRANSITION => self.make_element(Slot::Transition),
            _ => {}
        }
    }

    /// Keys that move the cursor.
    fn move_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let page = isize::try_from(self.height).unwrap_or(isize::MAX);

        match key.code {
            KeyCode::Left if ctrl => self.editor.word_left(),
            KeyCode::Right if ctrl => self.editor.word_right(),
            KeyCode::Left => self.editor.left(),
            KeyCode::Right => self.editor.right(),
            KeyCode::Up => self.editor.rows(-1, &self.layout),
            KeyCode::Down => self.editor.rows(1, &self.layout),
            KeyCode::PageUp => self.editor.rows(-page, &self.layout),
            KeyCode::PageDown => self.editor.rows(page, &self.layout),
            KeyCode::Home => self.editor.home(&self.layout),
            KeyCode::End => self.editor.end(&self.layout),
            _ => {}
        }
    }

    /// The wheel scrolls the editor without moving the cursor.
    pub fn handle_mouse(&mut self, event: MouseEvent) {
        if self.mode != Mode::Normal {
            return;
        }
        match event.kind {
            MouseEventKind::ScrollUp => self.scroll = self.scroll.saturating_sub(WHEEL_ROWS),
            MouseEventKind::ScrollDown => self.scroll += WHEEL_ROWS,
            MouseEventKind::Down(MouseButton::Left) => {
                return self.click_list(event.column, event.row)
            }
            _ => return,
        }
        self.clamp_scroll();
    }
}
