//! The help box and the search box for a scene.

use ratatui::layout::{Constraint, Layout, Position};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::App;
use crate::layout::cols;
use crate::theme;
use crate::ui::{centered, CURRENT_MARK};

/// Width of the search box and the matches it shows at most.
const GOTO_WIDTH: usize = 60;
const GOTO_ROWS: usize = 10;
/// Prompt of the search box.
const GOTO_PROMPT: &str = "› ";

/// Rows of the help box: every line, or as many as the screen has.
pub(crate) fn help_height(lines: usize, rows: usize) -> usize {
    (lines + 2).min(rows)
}

pub(crate) fn draw_help(frame: &mut Frame, app: &App) {
    let lines = &app.texts.help;
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) + 4;
    let height = help_height(lines.len(), usize::from(frame.area().height));
    let area = centered(frame.area(), width, height);

    // A screen too low for every line scrolls.
    let room = height.saturating_sub(2);
    let first = app.help_scroll.min(lines.len().saturating_sub(room));
    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(theme::ACCENT))
        .title(app.texts.help_title.as_str())
        .style(Style::new().fg(theme::TEXT).bg(theme::SURFACE));
    let body = Paragraph::new(
        lines
            .iter()
            .skip(first)
            .take(room)
            .map(|l| Line::from(l.as_str()))
            .collect::<Vec<_>>(),
    )
    .block(block);
    frame.render_widget(Clear, area);
    frame.render_widget(body, area);
}

/// The search box of `Ctrl+P`: the query and the scenes that match it.
pub(crate) fn draw_goto(frame: &mut Frame, app: &App) {
    let matches = app.goto_matches();
    let shown = matches.len().clamp(1, GOTO_ROWS);
    let area = centered(frame.area(), GOTO_WIDTH, shown + 3);

    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(theme::ACCENT))
        .title(app.texts.goto_title.as_str())
        .style(Style::new().fg(theme::TEXT).bg(theme::SURFACE));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);

    let [prompt, rows] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
    let typed = format!("{GOTO_PROMPT}{}", app.goto_query);
    frame.render_widget(
        Paragraph::new(typed.as_str()).style(Style::new().fg(theme::STRONG)),
        prompt,
    );
    let typed_cols = u16::try_from(cols(typed.chars())).unwrap_or(u16::MAX);
    let at_x = prompt
        .x
        .saturating_add(typed_cols)
        .min(prompt.right().saturating_sub(1));
    frame.set_cursor_position(Position::new(at_x, prompt.y));

    if matches.is_empty() {
        let none =
            Paragraph::new(app.texts.goto_none.as_str()).style(Style::new().fg(theme::MUTED));
        frame.render_widget(none, rows);
        return;
    }

    let items: Vec<ListItem> = matches
        .iter()
        .map(|&i| {
            let scene = &app.analysis.scenes[i];
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{}  ", scene.display_number(i)),
                    Style::new().fg(theme::MUTED),
                ),
                Span::styled(scene.heading.as_str(), Style::new().fg(theme::TEXT)),
            ]))
        })
        .collect();
    let widget = List::new(items)
        .highlight_symbol(CURRENT_MARK)
        .highlight_style(Style::new().fg(theme::ACCENT).bg(theme::RAISED));
    let mut state = ListState::default().with_selected(Some(app.goto_sel));
    frame.render_stateful_widget(widget, rows, &mut state);
}
