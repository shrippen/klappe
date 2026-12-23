//! The screenplay in the window: its text for the editor, and the import.

use super::units::{chars_at, units_at};
use super::{q, qobject};
use crate::fileurl;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{
    can_suggest, cue_above, enter_step, error_text, line_slot, move_entry, outline, outline_info,
    parse_located, refold, sections_around, set_title_fields, suggest, tab_step, text_kinds,
    title_fields, typed_caps, visible_entries, Align, Context, EnterStep, FoldMemory, FormatCheck,
    FormatCheckRow, Gap, ImportReport, Laid, Language, LineSlack, MoveWay, OutlineEntry,
    OutlineKind, PlacedBox, PrintUnderline, RevisionStrip, Revisions, SceneContinued,
    SceneNumbering, SceneNumbers, ScriptLanguage, ScriptPages, ScriptPaper, ScriptPrint,
    ScriptSetup, ScriptWords, SheetPage, Slot, Switch, TextKind, Vocabulary, SCRIPT_ASCENT_PT,
    SCRIPT_FONT_PT, TEXT_COLUMNS,
};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

mod shown;

/// The letter of each line kind for `scriptKinds`; `scriptLooks` names it by `TextKind::name`.
const KINDS: [(TextKind, char); 14] = [
    (TextKind::Blank, ' '),
    (TextKind::Title, 't'),
    (TextKind::Heading, 'h'),
    (TextKind::Action, 'a'),
    (TextKind::Character, 'c'),
    (TextKind::Parenthetical, 'p'),
    (TextKind::Dialogue, 'd'),
    (TextKind::Transition, 'r'),
    (TextKind::Centered, 'm'),
    (TextKind::Lyrics, 'l'),
    (TextKind::Section, 's'),
    (TextKind::Synopsis, 'y'),
    (TextKind::Note, 'n'),
    (TextKind::PageBreak, 'b'),
];

/// The most choices the list under the line shows.
const MAX_SUGGESTIONS: usize = 8;
/// `sel` of suggestions of which none is marked.
const NONE_MARKED: i64 = -1;

fn letter(kind: TextKind) -> char {
    KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or(' ', |(_, letter)| *letter)
}

fn kind_of(letter: &str) -> Option<TextKind> {
    let first = letter.chars().next()?;

    Some(KINDS.iter().find(|(_, l)| *l == first)?.0)
}

fn slot_of(letter: &str) -> Option<Slot> {
    let first = letter.chars().next()?;

    KINDS.iter().find(|(_, l)| *l == first)?.0.slot()
}

fn slot_letter(slot: Slot) -> String {
    letter(TextKind::of_slot(slot)).to_string()
}

/// What Enter does, as `enterStep` describes it; `col` counts UTF-16 units, as `col` of a
/// split does.
pub(super) fn enter_json(
    line: &str,
    col: usize,
    kind: &str,
    below: Option<&str>,
    above: (&str, &str),
) -> String {
    let below_blank = below.is_none_or(|b| b.trim().is_empty());
    let (text, kinds) = above;
    let lines: Vec<_> = text.split('\n').zip(kinds.chars()).collect();
    let cue = cue_above(
        lines
            .into_iter()
            .rev()
            .map(|(l, k)| (slot_of(&k.to_string()), l)),
    );

    match enter_step(line, chars_at(line, col), slot_of(kind), below_blank, cue) {
        EnterStep::Break => json!({ "step": "break" }),
        EnterStep::Retag => json!({ "step": "retag" }),
        EnterStep::GoBelow => json!({ "step": "below" }),
        EnterStep::Split { text, col } => {
            json!({ "step": "split", "col": units_at(&text, col), "text": text })
        }
        EnterStep::Next(slot, gap) => json!({
            "step": "next",
            "kind": slot_letter(slot),
            "gap": match gap { Gap::Blank => "blank", Gap::None => "none" },
        }),
    }
    .to_string()
}

/// What Tab does, as `tabStep` describes it; empty for nothing.
pub(super) fn tab_json(line: &str, kind: &str) -> String {
    let Some(step) = tab_step(line, slot_of(kind)) else {
        return String::new();
    };

    json!({ "kind": slot_letter(step.slot), "text": step.text, "col": step.col }).to_string()
}

/// The suggestions for the end of line `line` of `text`, a line of kind `kind`, as `scriptSuggest`
/// describes them; empty for none. `pending` is the letter of the slot Enter or Tab made the line,
/// or empty: such a line is that element, a heading only while it still looks like one.
pub(super) fn suggest_json(text: &str, line: usize, kind: &str, pending: &str) -> String {
    let Some(row) = text.split('\n').nth(line) else {
        return String::new();
    };
    let slot = kind_of(kind).and_then(|k| line_slot(k, slot_of(pending), row));
    let context = Context::of_slot(slot);
    // Plain text gets none: no need to read the whole book for it.
    if !can_suggest(row, context) {
        return String::new();
    }
    let vocab = Vocabulary::from_located(&parse_located(text));
    let Some(found) = suggest(&vocab, row, line, context) else {
        return String::new();
    };

    let (next, gap) = found.stage.next_element();
    let head_utf16 = units_at(row, found.from);
    let options: Vec<_> = found.options.iter().take(MAX_SUGGESTIONS).collect();
    let marked = found
        .preselected(row)
        .map_or(NONE_MARKED, |at| i64::try_from(at).unwrap_or(NONE_MARKED));

    json!({
        "from": head_utf16,
        "options": options,
        "sel": marked,
        "finishes": found.stage.finishes(),
        "kind": slot_letter(next),
        "gap": match gap { Gap::Blank => "blank", Gap::None => "none" },
    })
    .to_string()
}

/// One letter per line of `text`, as `scriptLooks` names them.
pub(super) fn kinds_text(text: &str) -> String {
    text_kinds(text).into_iter().map(letter).collect()
}

/// Every letter of `kinds_text` with its kind and the columns the page sets it in, and the
/// letter of each kind by its name (`letters`).
pub(super) fn looks_json() -> String {
    let looks: Map<String, Value> = KINDS
        .iter()
        .map(|(kind, letter)| {
            let mut look = json!({ "kind": kind.name() });
            if let Some(margin) = kind.page_kind().map(|k| k.margin()) {
                look["x"] = json!(margin.x);
                look["width"] = json!(margin.width);
                look["align"] = json!(match margin.align {
                    Align::Left => "left",
                    Align::Right => "right",
                    Align::Center => "center",
                });
            }
            (letter.to_string(), look)
        })
        .collect();

    let letters: Map<String, Value> = KINDS
        .iter()
        .map(|(kind, letter)| (kind.name().to_string(), json!(letter.to_string())))
        .collect();

    json!({ "columns": TEXT_COLUMNS, "looks": looks, "letters": letters }).to_string()
}

/// The pages of the print view, as `scriptPrintJson` describes them.
pub(super) fn print_json(pages: &[SheetPage]) -> String {
    let pages: Vec<_> = pages
        .iter()
        .map(|page| {
            let texts: Vec<_> = page
                .texts
                .iter()
                .map(|t| {
                    json!({
                        "x": t.x_pt,
                        "y": t.baseline_pt,
                        "bold": t.face.is_bold(),
                        "italic": t.face.is_italic(),
                        "underline": t.underline == PrintUnderline::Yes,
                        "text": t.text,
                        "shaded": page.boxes.iter().any(|b| b.holds(t.x_pt, t.baseline_pt)),
                    })
                })
                .collect();
            let watermark = page.watermark.as_ref().map(|w| {
                json!({
                    "x": w.x_pt,
                    "y": w.baseline_pt,
                    "size": w.size_pt,
                    "angle": w.angle_deg,
                    "text": w.text,
                })
            });
            let boxes: Vec<_> = page.boxes.iter().map(box_json).collect();

            json!({
                "width": page.width_pt,
                "height": page.height_pt,
                "watermark": watermark,
                "boxes": boxes,
                "texts": texts,
            })
        })
        .collect();

    json!({ "fontPt": SCRIPT_FONT_PT, "ascentPt": SCRIPT_ASCENT_PT, "pages": pages }).to_string()
}

/// A field under the text, its colour as `#rrggbb`.
fn box_json(field: &PlacedBox) -> Value {
    let [r, g, b] = field.color;

    json!({
        "x": field.x_pt,
        "y": field.y_pt,
        "width": field.width_pt,
        "height": field.height_pt,
        "color": format!("#{r:02x}{g:02x}{b:02x}"),
    })
}

/// The last layout for the editor: where the pages start and on which page each scene begins.
/// Lines count from 0, pages from 1.
pub(super) fn breaks_json(pages: Option<&ScriptPages>) -> String {
    let Some(pages) = pages else {
        return json!({ "pages": 0, "breaks": [], "scenes": [] }).to_string();
    };
    let breaks: Vec<_> = pages
        .breaks
        .iter()
        .map(|b| json!({ "page": b.page, "label": b.label, "line": b.line }))
        .collect();
    let scenes: Vec<_> = pages
        .scenes
        .iter()
        .map(|s| json!({ "line": s.line, "page": s.page }))
        .collect();

    json!({ "pages": pages.pages, "breaks": breaks, "scenes": scenes }).to_string()
}

/// The title page fields of `text` as one JSON object by key.
pub(super) fn title_json(text: &str) -> String {
    let fields: Map<String, Value> = title_fields(text)
        .into_iter()
        .map(|(key, value)| (key, json!(value)))
        .collect();

    Value::Object(fields).to_string()
}

/// `text` with the fields of the JSON object `fields` set; text unchanged for JSON that
/// is no object.
pub(super) fn title_set(text: &str, fields: &str) -> String {
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(fields) else {
        return text.to_owned();
    };
    let pairs: Vec<(String, String)> = map
        .into_iter()
        .filter_map(|(key, value)| Some((key, value.as_str()?.to_owned())))
        .collect();

    set_title_fields(text, &pairs)
}

/// The entries of the scene list: `[{ kind: section | scene | synopsis, level (sections: 1 for
/// `#`), depth, line, end, text, number, length, key, folded }]` in text order, without what a
/// folded section holds (`folded`: the `key`s of the folded sections). A section's `length` is
/// the total of its scenes, a scene's its own, both from the last layout.
pub(super) fn outline_json(text: &str, pages: Option<&ScriptPages>, folded: &[String]) -> String {
    let entries = outline(text);
    let info = outline_info(&entries, pages);

    // The headings of the folded sections, as the walk over the entries knows them.
    let folded_lines: HashSet<usize> = entries
        .iter()
        .zip(&info)
        .filter(|(_, i)| folded.contains(&i.key))
        .map(|(e, _)| e.line)
        .collect();
    let is_folded = |e: &OutlineEntry| folded_lines.contains(&e.line);

    let rows: Vec<_> = visible_entries(&entries, &is_folded, "")
        .into_iter()
        .map(|i| {
            let e = &entries[i];
            let (kind, level) = match e.kind {
                OutlineKind::Section(level) => ("section", level),
                OutlineKind::Scene => ("scene", 0),
                OutlineKind::Synopsis => ("synopsis", 0),
            };
            json!({
                "kind": kind,
                "level": level,
                "depth": e.depth,
                "line": e.line,
                "end": e.end,
                "text": e.text,
                "number": info[i].number,
                "length": info[i].length,
                "key": info[i].key,
                "folded": is_folded(e),
            })
        })
        .collect();

    Value::Array(rows).to_string()
}

/// Moving the scene or section at text line `line` one place (`up` or `down`), as `moveOutline`
/// describes it: `{ from, to, lines, line }`, the text lines `from..to` replaced by `lines`,
/// the block at `line` now, `unfold` the `key`s of the sections around it there; empty where it
/// cannot move.
pub(super) fn move_json(text: &str, line: usize, way: &str) -> String {
    let way = match way {
        "up" => MoveWay::Up,
        "down" => MoveWay::Down,
        _ => return String::new(),
    };
    let entries = outline(text);
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let Some(index) = entries
        .iter()
        .position(|e| e.line == line && e.kind != OutlineKind::Synopsis)
    else {
        return String::new();
    };
    let Some(moved) = move_entry(&lines, &entries, index, way) else {
        return String::new();
    };

    // The sections around the block after the move: it may have stepped into a folded one.
    let mut moved_lines = lines;
    moved_lines.splice(moved.from..moved.to, moved.lines.clone());
    let after = outline(&moved_lines.join("\n"));
    let after_info = outline_info(&after, None);
    let unfold: Vec<String> = after
        .iter()
        .position(|e| e.line == moved.line)
        .map(|i| sections_around(&after, i))
        .unwrap_or_default()
        .into_iter()
        .map(|i| after_info[i].key.clone())
        .collect();

    json!({
        "from": moved.from,
        "to": moved.to,
        "lines": moved.lines,
        "line": moved.line,
        "unfold": unfold,
    })
    .to_string()
}

/// The counts of an import for the report dialog.
fn report_json(report: &ImportReport, language: Language) -> String {
    json!({
        "scenes": report.scenes,
        "created": report.created,
        "pending": report.pending,
        "notInBook": report.not_in_book,
        "stylesLost": report.styles_lost,
        "lostText": report.lost_text(language),
    })
    .to_string()
}

/// A line or column the window counts, as an index; 0 for a negative one.
fn index(n: i32) -> usize {
    usize::try_from(n).unwrap_or_default()
}

impl qobject::Controller {
    pub(super) fn script_kinds(&self, text: &QString) -> QString {
        q(&kinds_text(&text.to_string()))
    }

    pub(super) fn script_shown_json(&self, source: &QString, view: &QString) -> QString {
        let view = shown::View::named(&view.to_string());

        q(&shown::shown_json(&source.to_string(), view))
    }

    pub(super) fn script_edit_json(
        &self,
        source: &QString,
        change: &QString,
        view: &QString,
    ) -> QString {
        let view = shown::View::named(&view.to_string());

        q(&shown::edit_json(
            &source.to_string(),
            &change.to_string(),
            view,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn script_toggle_json(
        &self,
        source: &QString,
        line: i32,
        from: i32,
        end_line: i32,
        to: i32,
        mark: &QString,
        view: &QString,
    ) -> QString {
        let view = shown::View::named(&view.to_string());

        q(&shown::toggle_json(
            &source.to_string(),
            ((index(line), index(from)), (index(end_line), index(to))),
            &mark.to_string(),
            view,
        ))
    }

    pub(super) fn script_marks_json(&self, emphasis: &QString) -> QString {
        q(&shown::marks_json(&emphasis.to_string()))
    }

    pub(super) fn script_emphasis_json(
        &self,
        source: &QString,
        line: i32,
        from: i32,
        end_line: i32,
        to: i32,
    ) -> QString {
        q(&shown::emphasis_json(
            &source.to_string(),
            ((index(line), index(from)), (index(end_line), index(to))),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn script_replace_json(
        &self,
        source: &QString,
        line: i32,
        from: i32,
        end_line: i32,
        to: i32,
        text: &QString,
        view: &QString,
    ) -> QString {
        let view = shown::View::named(&view.to_string());

        q(&shown::replace_json(
            &source.to_string(),
            (index(line), index(from)),
            (index(end_line), index(to)),
            &text.to_string(),
            view,
        ))
    }

    pub(super) fn script_looks(&self) -> QString {
        q(&looks_json())
    }

    pub(super) fn title_fields(&self, text: &QString) -> QString {
        q(&title_json(&text.to_string()))
    }

    pub(super) fn title_text(&self, text: &QString, fields: &QString) -> QString {
        q(&title_set(&text.to_string(), &fields.to_string()))
    }

    pub(super) fn script_print_json(mut self: Pin<&mut Self>) -> QString {
        let print = ScriptPrint {
            scene_numbers: SceneNumbers::Shown,
            language: self.rust().language,
            revisions: Revisions::Off,
            watermark: None,
            highlight: Vec::new(),
            revision_strip: RevisionStrip::Off,
        };
        let Some(s) = self.as_mut().session() else {
            return q(&print_json(&[]));
        };

        q(&print_json(&s.print_pages(&print)))
    }

    pub(super) fn script_breaks_json(mut self: Pin<&mut Self>) -> QString {
        let Some(s) = self.as_mut().session() else {
            return q(&breaks_json(None));
        };

        q(&breaks_json(s.script_pages()))
    }

    pub(super) fn refold_outline(mut self: Pin<&mut Self>, folded: &QString) -> QString {
        let folded: HashSet<String> = serde_json::from_str(&folded.to_string()).unwrap_or_default();
        let mut memory = std::mem::take(&mut self.as_mut().rust_mut().get_mut().tools.folds);
        // With nothing folded and nothing kept there is nothing to carry over.
        let idle = folded.is_empty() && memory == FoldMemory::default();
        let Some(s) = self.as_mut().session().filter(|_| !idle) else {
            return q("[]");
        };

        let rows = s.overview().scenes.into_iter();
        let ids = rows.filter_map(|r| Some((r.line?, r.id))).collect();
        let folded = refold(&folded, &mut memory, &outline(s.script_text()), &ids);
        self.as_mut().rust_mut().get_mut().tools.folds = memory;

        q(&json!(folded).to_string())
    }

    pub(super) fn script_outline_json(mut self: Pin<&mut Self>, folded: &QString) -> QString {
        let folded: Vec<String> = serde_json::from_str(&folded.to_string()).unwrap_or_default();
        let Some(s) = self.as_mut().session() else {
            return q("[]");
        };

        q(&outline_json(s.script_text(), s.script_pages(), &folded))
    }

    pub(super) fn move_outline(mut self: Pin<&mut Self>, line: i32, way: &QString) -> QString {
        let Some(s) = self.as_mut().session() else {
            return QString::default();
        };
        let line = usize::try_from(line).unwrap_or_default();

        q(&move_json(s.script_text(), line, &way.to_string()))
    }

    pub(super) fn enter_step(
        &self,
        line: &QString,
        col: i32,
        kind: &QString,
        below: &QString,
        above: &QString,
        above_kinds: &QString,
    ) -> QString {
        let below = below.to_string();
        let col = usize::try_from(col).unwrap_or_default();

        q(&enter_json(
            &line.to_string(),
            col,
            &kind.to_string(),
            Some(&below),
            (&above.to_string(), &above_kinds.to_string()),
        ))
    }

    pub(super) fn tab_step(&self, line: &QString, kind: &QString) -> QString {
        q(&tab_json(&line.to_string(), &kind.to_string()))
    }

    pub(super) fn script_suggest(
        &self,
        text: &QString,
        line: i32,
        kind: &QString,
        pending: &QString,
    ) -> QString {
        let line = usize::try_from(line).unwrap_or_default();

        q(&suggest_json(
            &text.to_string(),
            line,
            &kind.to_string(),
            &pending.to_string(),
        ))
    }

    pub(super) fn typed_caps(&self, text: &QString, at: i32, pending: &QString) -> QString {
        let at = usize::try_from(at).unwrap_or_default();
        let caps = typed_caps(&text.to_string(), at, slot_of(&pending.to_string()));

        q(&caps.unwrap_or_default())
    }

    pub(super) fn edit_script(mut self: Pin<&mut Self>, text: &QString) {
        let Some(s) = self.as_mut().session() else {
            return;
        };

        s.set_script_text(&text.to_string());
        self.as_mut().changed();
        self.refresh();
    }

    pub(super) fn paginate_script(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let Some(s) = self.as_mut().session() else {
            return;
        };

        if s.paginate_if_changed(language) == Laid::Kept {
            return;
        }
        self.refresh();
    }

    pub(super) fn set_script_setup(
        mut self: Pin<&mut Self>,
        language: &QString,
        words: &QString,
        paper: &QString,
        contd: &QString,
        slack: &QString,
        numbering: &QString,
        first: i32,
        continued: &QString,
    ) -> bool {
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        // A first number that is no number stays as it was, as in the terminal.
        let current = s.project().script;
        let setup = ScriptSetup {
            language: ScriptLanguage::from_name(&language.to_string()),
            words: ScriptWords::from(words.to_string()),
            paper: ScriptPaper::from(paper.to_string()),
            contd_after_action: contd.to_string() == "on",
            line_slack: LineSlack::from(slack.to_string()),
            scene_numbering: SceneNumbering::from(numbering.to_string()),
            first_scene: u32::try_from(first).unwrap_or(current.first_scene),
            scene_continued: SceneContinued::from(continued.to_string()),
        };
        let result = s.choose_script_setup(setup);

        self.report(Some(result))
    }

    pub(super) fn format_check_list(&self) -> QString {
        q(&serde_json::to_string(&FormatCheckRow::all()).unwrap_or_default())
    }

    pub(super) fn set_format_check(mut self: Pin<&mut Self>, key: &QString, on: bool) -> bool {
        let Some(check) = FormatCheck::from_name(&key.to_string()) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };
        let switch = match on {
            true => Switch::On,
            false => Switch::Off,
        };
        let checks = s.project().format_checks.with(check, switch);
        s.set_format_checks(checks);

        self.report(Some(Ok(())))
    }

    pub(super) fn import_script(mut self: Pin<&mut Self>, path: &QString) -> bool {
        let language = self.rust().language;
        let path = fileurl::to_path(&path.to_string());
        let Some(s) = self.as_mut().session() else {
            return false;
        };

        let result = s.import_script(&path);
        let ok = result.is_ok();
        let message = match result {
            Ok(report) => {
                self.as_mut()
                    .set_import_report(q(&report_json(&report, language)));
                language.text("script.imported")
            }
            Err(e) => error_text(language, &e),
        };
        self.as_mut().changed();
        self.as_mut().refresh();
        self.as_mut().say(message);
        ok
    }
}

#[cfg(test)]
mod tests;
