//! The status line: mode badge, file name, scene, notice.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::{App, Focus, Mode, Notice};
use crate::theme;
use crate::ui::GAP;

/// What the status line's mode badge says.
fn mode_label(app: &App) -> &str {
    match (app.mode, app.focus) {
        (Mode::Help, _) => &app.texts.mode_help,
        (Mode::Goto, _) => &app.texts.mode_goto,
        (Mode::Find, _) => &app.texts.mode_find,
        (Mode::Title, _) => &app.texts.mode_title,
        (Mode::Numbers, _) => &app.texts.mode_numbers,
        (Mode::Book, _) => &app.texts.mode_book,
        (Mode::Backup, _) => &app.texts.mode_backup,
        (Mode::Outside, _) => &app.texts.mode_outside,
        (Mode::Pdf, _) => &app.texts.mode_pdf,
        (_, Focus::List) => &app.texts.mode_list,
        (_, Focus::Editor) => &app.texts.mode_text,
    }
}

pub(crate) fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let bar = Style::new().fg(theme::SOFT).bg(theme::SURFACE);
    if app.mode == Mode::ConfirmQuit {
        let ask = Paragraph::new(app.texts.confirm_quit.as_str()).style(
            Style::new()
                .fg(theme::GROUND)
                .bg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        );
        frame.render_widget(ask, area);
        return;
    }
    frame.render_widget(Block::new().style(bar), area);

    let mode = mode_label(app);
    let mode_style = Style::new()
        .fg(theme::GROUND)
        .bg(theme::ACCENT)
        .add_modifier(Modifier::BOLD);
    let chip = Span::styled(format!(" {mode} "), mode_style);

    let message = match &app.notice {
        Some(Notice::Saved) => app.texts.saved.clone(),
        Some(Notice::SaveFailed(why)) => format!("{}: {why}", app.texts.save_failed),
        Some(Notice::Replaced(count)) => app.texts.replaced(*count),
        Some(Notice::Loaded(text)) => text.clone(),
        Some(Notice::SaveFirst) => app.texts.book_save_first.clone(),
        Some(Notice::Pdf(text) | Notice::Outside(text)) => text.clone(),
        None => app.texts.hints.clone(),
    };
    let message = Span::styled(message, Style::new().fg(theme::MUTED));

    // Without a notice the hints simply follow, cut at the end of the line.
    if app.notice.is_none() {
        let mut line = status_left(app, chip, StatusNote::Show, app.file_name());
        line.push_span(message);
        frame.render_widget(Paragraph::new(line).style(bar), area);
        return;
    }

    // The mode word and the notice stay. The book note gives way first, then the file name,
    // then the rest of the left part. At least one space separates the two parts.
    let width = usize::from(area.width);
    let notice_width = message.width().min(width.saturating_sub(chip.width() + 1));
    let room = width.saturating_sub(notice_width + 1);
    let mut left = status_left(app, chip.clone(), StatusNote::Show, app.file_name());
    if left.width() > room {
        left = status_left(app, chip.clone(), StatusNote::Hide, app.file_name());
    }
    let excess = left.width().saturating_sub(room);
    if excess > 0 {
        let name = shorten(app.file_name(), excess);
        left = status_left(app, chip, StatusNote::Hide, &name);
    }
    let notice_at = left.width().min(room + 1);
    let [left_area, _] = Layout::horizontal([
        Constraint::Length(notice_at.min(room) as u16),
        Constraint::Min(0),
    ])
    .areas(area);
    let [_, notice_area] =
        Layout::horizontal([Constraint::Length(notice_at as u16), Constraint::Min(0)]).areas(area);
    frame.render_widget(Paragraph::new(left).style(bar), left_area);
    frame.render_widget(Paragraph::new(message).style(bar), notice_area);
}

#[derive(Clone, Copy, PartialEq)]
enum StatusNote {
    Show,
    Hide,
}

/// The left part of the status line: mode word, file name, scene, book note, cursor.
fn status_left<'a>(app: &App, chip: Span<'a>, note: StatusNote, name: &str) -> Line<'a> {
    let cursor = app.cursor();
    let mut spans = vec![chip, Span::raw(format!(" {name}"))];
    if app.is_modified() {
        spans.push(Span::styled(
            format!("{GAP}{}", app.texts.modified),
            Style::new().fg(theme::ACCENT),
        ));
    }
    if let Some(i) = app.analysis.scene_at(cursor.line) {
        let total = app.analysis.scenes.len();
        spans.push(Span::raw(format!("{GAP}{}", scene_place(app, i, total))));
    }
    if note == StatusNote::Show && !app.book_note.is_empty() {
        spans.push(Span::styled(
            format!("{GAP}{}", app.book_note),
            Style::new().fg(theme::ACCENT),
        ));
    }
    spans.push(Span::raw(format!(
        "{GAP}{}:{}{GAP}",
        cursor.line + 1,
        cursor.col + 1
    )));

    Line::from(spans)
}

/// "Scene 2/5"; where the printed number is another, it is named too: "Scene 9A · 2/5".
fn scene_place(app: &App, scene: usize, total: usize) -> String {
    let position = scene + 1;
    let number = app.scene_number(scene);
    if number == position.to_string() {
        return app.texts.scene_of(position, total);
    }

    app.texts.scene_numbered(number, position, total)
}

/// `text` without its last `cut` columns (at least one character stays), closed by an ellipsis.
fn shorten(text: &str, cut: usize) -> String {
    let keep = text.width().saturating_sub(cut + 1);
    let mut head = String::new();
    let mut used = 0;
    for ch in text.chars() {
        let next = used + ch.width().unwrap_or(0);
        if next > keep && !head.is_empty() {
            break;
        }
        head.push(ch);
        used = next;
    }

    format!("{head}…")
}
