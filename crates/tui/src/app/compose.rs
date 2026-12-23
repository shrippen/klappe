//! Enter and Tab change the element of a line; suggestions complete what is typed.
//!
//! A line that has been turned into an element by Enter or Tab, and has no text yet that
//! tells what it is, is `pending`: it shows as that element (indent, colour) until the
//! cursor leaves it.

use klappe_services::{
    cue_above, enter_step, force_line, line_slot, suggest, tab_step, Context, EnterStep, Gap, Slot,
    Suggestions,
};

use super::{App, Mode};
use crate::buffer::Pos;
use klappe_services::TextKind;

/// The suggestions open at the cursor and the one chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Suggest {
    pub items: Suggestions,
    /// `None`: nothing marked, Enter breaks the line.
    pub sel: Option<usize>,
}

impl App {
    /// The element a line is: what the reader says, or the slot it was turned into.
    fn slot_of(&self, line: usize) -> Option<Slot> {
        self.analysis.kind(line).slot()
    }

    pub(super) fn is_parenthetical(&self, line: usize) -> bool {
        self.slot_of(line) == Some(Slot::Parenthetical)
    }

    /// The kind of the pending line, if `line` is it and still looks like its slot.
    pub(super) fn pending_kind(&self, line: usize) -> Option<TextKind> {
        let (at, slot) = self.pending?;
        if at != line {
            return None;
        }

        // A blank line is plain text to the reader: only the pending slot is left.
        let row = self.editor.lines().get(line).map_or("", String::as_str);
        line_slot(TextKind::Blank, Some(slot), row).map(TextKind::of_slot)
    }

    fn set_pending(&mut self, line: usize, slot: Slot) {
        self.pending = Some((line, slot));
        self.built_for = None;
    }

    /// Lets go of the pending line once the cursor has left it.
    pub(super) fn leave_pending(&mut self) {
        let Some((line, _)) = self.pending else {
            return;
        };
        if line != self.editor.cursor().line {
            self.pending = None;
            self.built_for = None;
        }
    }

    /// A pending line with no recognised element shows as its slot.
    pub(super) fn apply_pending(&mut self) {
        let Some((line, slot)) = self.pending else {
            return;
        };
        let Some(kind) = self.analysis.kinds.get_mut(line) else {
            return;
        };
        let row = self.editor.lines().get(line).map_or("", String::as_str);
        if let Some(slot) = line_slot(*kind, Some(slot), row) {
            *kind = TextKind::of_slot(slot);
        }
    }

    fn next_is_blank(&self, line: usize) -> bool {
        self.editor
            .lines()
            .get(line + 1)
            .is_none_or(|l| l.trim().is_empty())
    }

    /// Replaces the cursor line by `lines` (the first is its text) and starts a pending line
    /// after them.
    fn open_line(&mut self, line: usize, text: String, next: Slot, gap: Gap) {
        let mut lines = vec![text];
        if gap == Gap::Blank {
            lines.push(String::new());
        }
        lines.push(String::new());
        let at = Pos {
            line: line + lines.len() - 1,
            col: 0,
        };

        self.editor.set_lines(line, line + 1, lines, at);
        self.set_pending(at.line, next);
    }

    /// Enter: at the end of an element, the next element (Anhang A of the Lastenheft); with a
    /// suggestion open, takes it; elsewhere a plain line break.
    pub(super) fn enter(&mut self) {
        if self.suggest.as_ref().is_some_and(|s| s.sel.is_some()) {
            self.accept();
            return;
        }
        self.suggest = None;

        let Pos { line, col } = self.editor.cursor();
        let text = self.editor.lines()[line].clone();
        let step = enter_step(
            &text,
            col,
            self.slot_of(line),
            self.next_is_blank(line),
            self.cue_above(line).as_deref(),
        );

        match step {
            EnterStep::Split { text, .. } => self.split_speech(line, text),
            EnterStep::Break => self.editor.newline(),
            EnterStep::Retag => self.tab(),
            EnterStep::GoBelow => self.go_below(line),
            EnterStep::Next(next, gap) => self.open_line(line, text, next, gap),
        }
    }

    /// The cue line of the speech `line` belongs to.
    fn cue_above(&self, line: usize) -> Option<String> {
        let lines = self.editor.lines();
        let above = (0..line)
            .rev()
            .map(|at| (self.slot_of(at), lines[at].as_str()));

        cue_above(above).map(str::to_owned)
    }

    /// Enter inside a speech: the line becomes `text`, with the cursor at the start of its
    /// last line, the second speech.
    fn split_speech(&mut self, line: usize, text: String) {
        let lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
        let at = Pos {
            line: line + lines.len() - 1,
            col: 0,
        };

        self.editor.set_lines(line, line + 1, lines, at);
    }

    /// Enter at the end of a cue or parenthetical with text below: to the end of the next
    /// line.
    fn go_below(&mut self, line: usize) {
        let col = self.editor.lines()[line + 1].chars().count();

        self.editor.go_to(Pos {
            line: line + 1,
            col,
        });
    }

    /// Tab on an empty line changes its element; with a suggestion open it takes it.
    pub(super) fn tab(&mut self) {
        if self.suggest.is_some() {
            self.accept();
            return;
        }

        let Pos { line, .. } = self.editor.cursor();
        let text = self.editor.lines()[line].clone();
        let Some(step) = tab_step(&text, self.slot_of(line)) else {
            return;
        };

        self.editor.set_lines(
            line,
            line + 1,
            vec![step.text.to_owned()],
            Pos {
                line,
                col: step.col,
            },
        );
        self.set_pending(line, step.slot);
    }

    /// `(` at the start of a speech (an empty dialogue line) is Tab's way to the parenthetical;
    /// false for any other line, which takes it as a character.
    pub(super) fn open_paren(&mut self) -> bool {
        let Pos { line, .. } = self.editor.cursor();
        let text = self.editor.lines()[line].clone();
        let opens = tab_step(&text, self.slot_of(line))
            .is_some_and(|step| step.slot == Slot::Parenthetical);
        if self.suggest.is_some() || !opens {
            return false;
        }

        self.tab();
        true
    }

    /// Turns the cursor line into a scene heading or a transition (`Alt+H`, `Alt+T`), as one
    /// undo step; an empty line shows as that element until the cursor leaves it.
    pub(super) fn make_element(&mut self, slot: Slot) {
        let Pos { line, .. } = self.editor.cursor();
        let Some(forced) = force_line(&self.editor.text(), line, slot) else {
            return;
        };

        let col = forced
            .text
            .split('\n')
            .nth(forced.line)
            .map_or(0, |l| l.chars().count());
        let at = Pos {
            line: forced.line,
            col,
        };
        self.editor.set_text_at(&forced.text, at);
        self.set_pending(forced.line, slot);
    }

    /// What the line at the cursor is for completion.
    fn context_at(&self, line: usize) -> Context {
        Context::of_slot(self.analysis.kind(line).slot())
    }

    /// Looks for suggestions at the end of the cursor line; none while one was dismissed for
    /// this text or the cursor is not at the end of the line.
    pub(super) fn update_suggest(&mut self) {
        let found = self.find_suggest();
        let same = self.suggest.as_ref().map(|s| &s.items) == found.as_ref();
        if same {
            return;
        }

        let line = &self.editor.lines()[self.editor.cursor().line];
        self.suggest = found.map(|items| Suggest {
            sel: items.preselected(line),
            items,
        });
    }

    fn find_suggest(&self) -> Option<Suggestions> {
        let shown = self.mode == Mode::Normal && self.focus == super::Focus::Editor;
        let Pos { line, col } = self.editor.cursor();
        let text = self.editor.lines().get(line)?;
        if !shown || self.suggest_off == Some(self.editor.revision()) {
            return None;
        }
        if col != text.chars().count() {
            return None;
        }

        suggest(&self.analysis.vocab, text, line, self.context_at(line))
    }

    pub(super) fn dismiss_suggest(&mut self) {
        if self.suggest.take().is_some() {
            self.suggest_off = Some(self.editor.revision());
        }
    }

    pub(super) fn move_suggest(&mut self, delta: isize) {
        let Some(open) = self.suggest.as_mut() else {
            return;
        };
        let last = open.items.options.len().saturating_sub(1);

        let next = open.sel.map_or(0, |at| at.saturating_add_signed(delta));

        open.sel = Some(next.min(last));
    }

    /// Takes the chosen suggestion; one that ends the element goes on to the next.
    pub(super) fn accept(&mut self) {
        let Some(open) = self.suggest.take() else {
            return;
        };
        let Some(choice) = open.items.options.get(open.sel.unwrap_or(0)) else {
            return;
        };
        let Pos { line, .. } = self.editor.cursor();
        let head: String = self.editor.lines()[line]
            .chars()
            .take(open.items.from)
            .collect();
        let text = format!("{head}{choice}");

        let next = match open.items.stage.finishes() && self.next_is_blank(line) {
            true => Some(open.items.stage.next_element()),
            false => None,
        };
        let Some((slot, gap)) = next else {
            let col = text.chars().count();
            self.editor
                .set_lines(line, line + 1, vec![text], Pos { line, col });
            return;
        };
        self.open_line(line, text, slot, gap);
    }
}
