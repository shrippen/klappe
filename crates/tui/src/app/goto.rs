//! The search box for a scene (`Ctrl+P`).

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{App, Flow, Mode};

impl App {
    pub(super) fn open_goto(&mut self) -> Flow {
        self.mode = Mode::Goto;
        self.goto_query.clear();
        self.goto_sel = 0;

        Flow::Continue
    }

    /// Indices of the scenes whose number or heading contain the query, any case.
    pub(crate) fn goto_matches(&self) -> Vec<usize> {
        let query = self.goto_query.to_lowercase();

        self.analysis
            .scenes
            .iter()
            .enumerate()
            .filter(|(i, scene)| {
                let label = format!("{} {}", scene.display_number(*i), scene.heading);
                label.to_lowercase().contains(&query)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub(super) fn goto_key(&mut self, key: KeyEvent) -> Flow {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let matches = self.goto_matches();
        let last = matches.len().saturating_sub(1);

        match key.code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Char('p') if ctrl => self.mode = Mode::Normal,
            KeyCode::Up => self.goto_sel = self.goto_sel.saturating_sub(1),
            KeyCode::Down => self.goto_sel = (self.goto_sel + 1).min(last),
            KeyCode::Enter => {
                let Some(&scene) = matches.get(self.goto_sel) else {
                    return Flow::Continue;
                };
                self.mode = Mode::Normal;
                self.jump_to(scene);
            }
            KeyCode::Backspace => {
                self.goto_query.pop();
                self.goto_sel = 0;
            }
            KeyCode::Char(c) if !ctrl => {
                self.goto_query.push(c);
                self.goto_sel = 0;
            }
            _ => {}
        }

        Flow::Continue
    }
}
