//! A minimal PDF 1.4 writer: vector paths and Helvetica text, and pages of Courier text.
//!
//! ```text
//! 1 Catalog → 2 Pages → pages, each a Page object and its content stream (last)
//!                         3 Helvetica, 4 Helvetica-Bold, 5… ExtGState (fill opacity),
//!                         then one image object per picture of the plan
//! ```

use std::fmt::Write;
use std::sync::Arc;

use crate::canvas::{dash_array, num, Anchor, Doc, Fill, Geom, Prim, Rect, Sheet, Stroke, Weight};
use crate::error::ExportError;
use crate::image::Picture;
use crate::palette::Rgb;

const HEADER: &[u8] = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n";
const OBJ_CATALOG: usize = 1;
const OBJ_PAGES: usize = 2;
const OBJ_FONT_REGULAR: usize = 3;
const OBJ_FONT_BOLD: usize = 4;
const OBJ_FIRST_STATE: usize = 5;
// The pages of text have two more fonts in place of the states.
const OBJ_FONT_ITALIC: usize = OBJ_FONT_BOLD + 1;
const OBJ_FONT_BOLD_ITALIC: usize = OBJ_FONT_ITALIC + 1;
/// The pages of text have four fonts, so their pages start after them.
const OBJ_FIRST_TEXT_PAGE: usize = OBJ_FONT_BOLD_ITALIC + 1;
/// Circle quarter as a cubic Bézier: 4/3 * (sqrt 2 - 1).
const BEZIER_KAPPA: f64 = 0.552_284_749_8;
/// Mean advance of Helvetica text in em; PDF has no layout, so centring estimates the width
/// instead of carrying a metrics table (a few points off on a one-word label).
const AVG_CHAR_EM: f64 = 0.5;
/// Opacity is keyed in thousandths so equal values share one state.
const OPACITY_STEPS: f64 = 1000.0;

pub(crate) fn write(doc: &Doc) -> Result<Vec<u8>, ExportError> {
    let plans: Vec<&Doc> = std::iter::once(doc).chain(&doc.pages).collect();
    let (states, pictures) = (
        opacities(&plans, &doc.sheets),
        pictures(&plans, &doc.sheets),
    );

    // Page 1 is the plan, then the further plan pages and the sheets; each page is two
    // objects, page and content.
    let mut pages: Vec<(f64, f64, Vec<u8>)> = plans
        .iter()
        .map(|d| (d.width_pt, d.height_pt, content(d, &states, &pictures)))
        .collect();
    for sheet in &doc.sheets {
        pages.push((
            sheet.width_pt,
            sheet.height_pt,
            sheet_content(doc, sheet, &states, &pictures),
        ));
    }
    let first_image = OBJ_FIRST_STATE + states.len();
    let first_page = first_image + pictures.len();
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", first_page + 2 * i))
        .collect();

    let mut resources =
        format!("<< /Font << /F1 {OBJ_FONT_REGULAR} 0 R /F2 {OBJ_FONT_BOLD} 0 R >> /ExtGState <<");
    for i in 0..states.len() {
        let _ = write!(resources, " /G{i} {} 0 R", OBJ_FIRST_STATE + i);
    }
    resources.push_str(" >>");
    if !pictures.is_empty() {
        resources.push_str(" /XObject <<");
        for i in 0..pictures.len() {
            let _ = write!(resources, " /Im{i} {} 0 R", first_image + i);
        }
        resources.push_str(" >>");
    }
    resources.push_str(" >>");

    let mut objects: Vec<Vec<u8>> = vec![
        format!("<< /Type /Catalog /Pages {OBJ_PAGES} 0 R >>").into_bytes(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        )
        .into_bytes(),
        font("Helvetica").into_bytes(),
        font("Helvetica-Bold").into_bytes(),
    ];
    for key in &states {
        let ca = f64::from(*key) / OPACITY_STEPS;
        objects.push(format!("<< /Type /ExtGState /ca {} >>", num3(ca)).into_bytes());
    }
    for picture in &pictures {
        objects.push(picture.pdf_object(doc.paper)?);
    }
    for (i, (width_pt, height_pt, content)) in pages.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent {OBJ_PAGES} 0 R /MediaBox [0 0 {} {}] /Resources {resources} /Contents {} 0 R >>",
                num(*width_pt),
                num(*height_pt),
                first_page + 2 * i + 1
            )
            .into_bytes(),
        );
        objects.push(stream(content));
    }
    debug_assert_eq!(objects.len(), first_page - 1 + 2 * pages.len());

    Ok(assemble(&objects, None))
}

/// The file: header, the objects in order (object `n` is `objects[n - 1]`), the table of
/// their offsets and the trailer naming the catalog (object 1) and, if any, the info
/// dictionary (object `info`).
fn assemble(objects: &[Vec<u8>], info: Option<usize>) -> Vec<u8> {
    let mut out = HEADER.to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }

    let xref_at = out.len();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for offset in &offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let info = info.map_or(String::new(), |n| format!(" /Info {n} 0 R"));
    let _ = write!(
        table,
        "trailer\n<< /Size {} /Root {OBJ_CATALOG} 0 R{info} >>\nstartxref\n{xref_at}\n%%EOF\n",
        objects.len() + 1
    );
    out.extend_from_slice(table.as_bytes());

    out
}

/// A page of fixed text: its size in points and its content stream.
pub(crate) struct TextPage {
    pub width_pt: f64,
    pub height_pt: f64,
    pub content: Vec<u8>,
}

/// A bookmark: where it jumps to, `y_pt` up from the foot of page `page` (from 0). `depth` is
/// its level in the outline, 0 at the top; it is a child of the nearest one above it with a
/// smaller depth.
pub(crate) struct Bookmark {
    pub title: String,
    pub depth: usize,
    pub page: usize,
    pub y_pt: f64,
}

/// The document information; a field left out has no entry.
#[derive(Default)]
pub(crate) struct DocInfo {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
}

/// Pages of Courier text (`/F1` regular, `/F2` bold, `/F3` oblique, `/F4` bold oblique;
/// standard fonts, nothing embedded): the same objects as `write`, without a plan. The
/// bookmarks are an outline of their depths; `info` goes in the information dictionary.
///
/// ```text
/// …, pages, outline root, one item per bookmark, info
/// ```
pub(crate) fn write_text(pages: &[TextPage], marks: &[Bookmark], info: &DocInfo) -> Vec<u8> {
    // No transparency states and no pictures: the pages follow the fonts.
    let first_page = OBJ_FIRST_TEXT_PAGE;
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", first_page + 2 * i))
        .collect();
    let resources = format!(
        "<< /Font << /F1 {OBJ_FONT_REGULAR} 0 R /F2 {OBJ_FONT_BOLD} 0 R /F3 {OBJ_FONT_ITALIC} 0 R /F4 {OBJ_FONT_BOLD_ITALIC} 0 R >> >>"
    );

    let root = first_page + 2 * pages.len();
    let catalog = match marks.is_empty() {
        true => format!("<< /Type /Catalog /Pages {OBJ_PAGES} 0 R >>"),
        false => format!(
            "<< /Type /Catalog /Pages {OBJ_PAGES} 0 R /Outlines {root} 0 R /PageMode /UseOutlines >>"
        ),
    };

    let mut objects: Vec<Vec<u8>> = vec![
        catalog.into_bytes(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        )
        .into_bytes(),
        font("Courier").into_bytes(),
        font("Courier-Bold").into_bytes(),
        font("Courier-Oblique").into_bytes(),
        font("Courier-BoldOblique").into_bytes(),
    ];
    for (i, page) in pages.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent {OBJ_PAGES} 0 R /MediaBox [0 0 {} {}] /Resources {resources} /Contents {} 0 R >>",
                num(page.width_pt),
                num(page.height_pt),
                first_page + 2 * i + 1
            )
            .into_bytes(),
        );
        objects.push(stream(&page.content));
    }

    if !marks.is_empty() {
        objects.extend(outline(marks, root, first_page));
    }
    let info_at = info_dict(info).map(|dict| {
        objects.push(dict.into_bytes());
        objects.len()
    });

    assemble(&objects, info_at)
}

/// The outline root (object `root`) and one item per bookmark after it, in order; page `i` is
/// object `first_page + 2 * i`. Items with children are open and count their descendants.
///
/// ```text
/// depth 0   ─ Akt eins          children: Szene 1, Szene 2   (Count 2)
/// depth 1   │  ─ Szene 1
/// depth 1   │  ─ Szene 2
/// ```
fn outline(marks: &[Bookmark], root: usize, first_page: usize) -> Vec<Vec<u8>> {
    let first = root + 1;
    let parents = parents(marks);
    // Per bookmark its children (index `marks.len()` stands for the root), in order.
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); marks.len() + 1];
    for (i, parent) in parents.iter().enumerate() {
        kids[parent.unwrap_or(marks.len())].push(i);
    }
    let top = &kids[marks.len()];
    let mut objects = vec![format!(
        "<< /Type /Outlines /First {} 0 R /Last {} 0 R /Count {} >>",
        first + top[0],
        first + top[top.len() - 1],
        marks.len()
    )
    .into_bytes()];

    for (i, mark) in marks.iter().enumerate() {
        let siblings = &kids[parents[i].unwrap_or(marks.len())];
        let at = siblings.iter().position(|&s| s == i).unwrap_or_default();
        let parent_obj = parents[i].map_or(root, |p| first + p);
        let mut item = format!(
            "<< /Title {} /Parent {parent_obj} 0 R /Dest [{} 0 R /XYZ 0 {} null]",
            text_string(&mark.title),
            first_page + 2 * mark.page,
            num(mark.y_pt)
        );
        if at > 0 {
            let _ = write!(item, " /Prev {} 0 R", first + siblings[at - 1]);
        }
        if at + 1 < siblings.len() {
            let _ = write!(item, " /Next {} 0 R", first + siblings[at + 1]);
        }

        if let (Some(a), Some(z)) = (kids[i].first(), kids[i].last()) {
            // The bookmarks after `i` that are deeper than it are its descendants.
            let below = marks[i + 1..]
                .iter()
                .take_while(|m| m.depth > mark.depth)
                .count();
            let _ = write!(
                item,
                " /First {} 0 R /Last {} 0 R /Count {below}",
                first + a,
                first + z
            );
        }
        item.push_str(" >>");
        objects.push(item.into_bytes());
    }

    objects
}

/// The parent of each bookmark: the nearest one above it with a smaller depth.
fn parents(marks: &[Bookmark]) -> Vec<Option<usize>> {
    // Indexes of the bookmarks that may still get a child, shallowest first.
    let mut open: Vec<usize> = Vec::new();

    marks
        .iter()
        .enumerate()
        .map(|(i, mark)| {
            while open.last().is_some_and(|&o| marks[o].depth >= mark.depth) {
                open.pop();
            }
            let parent = open.last().copied();
            open.push(i);

            parent
        })
        .collect()
}

/// `<< /Title … >>` of the fields that are set; none if none is.
fn info_dict(info: &DocInfo) -> Option<String> {
    let fields = [
        ("Title", &info.title),
        ("Author", &info.author),
        ("Subject", &info.subject),
        ("Creator", &info.creator),
    ];
    let entries: Vec<String> = fields
        .iter()
        .filter_map(|(key, value)| Some(format!("/{key} {}", text_string(value.as_ref()?))))
        .collect();

    match entries.is_empty() {
        true => None,
        false => Some(format!("<< {} >>", entries.join(" "))),
    }
}

/// A PDF text string: a literal in ASCII with `(`, `)` and `\` escaped, else UTF-16BE with
/// a byte order mark as hex (`<FEFF…>`), so umlauts and `ß` read right anywhere. Line breaks
/// become spaces.
fn text_string(text: &str) -> String {
    let text: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if text.is_ascii() {
        let mut out = String::from("(");
        for c in text.chars() {
            if matches!(c, '(' | ')' | '\\') {
                out.push('\\');
            }
            out.push(c);
        }
        out.push(')');

        return out;
    }

    let mut out = String::from("<FEFF");
    for unit in text.encode_utf16() {
        let _ = write!(out, "{unit:04X}");
    }
    out.push('>');

    out
}

fn font(name: &str) -> String {
    format!("<< /Type /Font /Subtype /Type1 /BaseFont /{name} /Encoding /WinAnsiEncoding >>")
}

fn stream(content: &[u8]) -> Vec<u8> {
    let mut out = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    out.extend_from_slice(content);
    out.extend_from_slice(b"\nendstream");

    out
}

fn num3(v: f64) -> String {
    let text = format!("{v:.3}");

    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn key(opacity: f64) -> u32 {
    (opacity.clamp(0.0, 1.0) * OPACITY_STEPS).round() as u32
}

/// The pictures of the plan pages and of the sheets (a shot's storyboard image), in drawing
/// order.
fn pictures(plans: &[&Doc], sheets: &[Sheet]) -> Vec<Arc<Picture>> {
    let mut found: Vec<Arc<Picture>> = Vec::new();
    let on_plans = plans.iter().flat_map(|doc| &doc.plan);
    for prim in on_plans.chain(sheets.iter().flat_map(|s| &s.prims)) {
        // The same file on several pages is one object, whatever Arc each page made.
        if let Prim::Image { picture, .. } = prim {
            if !found.iter().any(|p| **p == **picture) {
                found.push(Arc::clone(picture));
            }
        }
    }

    found
}

/// The distinct translucent fills and pictures of the plan pages and the sheets, in first-use
/// order.
fn opacities(plans: &[&Doc], sheets: &[Sheet]) -> Vec<u32> {
    let mut keys = Vec::new();
    let on_plans = plans.iter().flat_map(|d| d.plan.iter().chain(&d.chrome));
    for prim in on_plans.chain(sheets.iter().flat_map(|s| &s.prims)) {
        let opacity = match prim {
            Prim::Shape {
                fill: Some(Fill { opacity, .. }),
                ..
            }
            | Prim::Image { opacity, .. } => opacity,
            _ => continue,
        };
        let k = key(*opacity);
        if k < OPACITY_STEPS as u32 && !keys.contains(&k) {
            keys.push(k);
        }
    }

    keys
}

/// The sheet's paper colour over the whole page.
fn paper(rgb: Rgb, width_pt: f64, height_pt: f64) -> String {
    let [r, g, b] = rgb.unit();

    format!(
        "{} {} {} rg 0 0 {} {} re f\n",
        num3(r),
        num3(g),
        num3(b),
        num(width_pt),
        num(height_pt)
    )
}

fn sheet_content(doc: &Doc, sheet: &Sheet, states: &[u32], pictures: &[Arc<Picture>]) -> Vec<u8> {
    let mut s = paper(doc.paper, sheet.width_pt, sheet.height_pt);
    for prim in &sheet.prims {
        s.push_str(&operators(prim, sheet.height_pt, states, pictures));
    }

    s.into_bytes()
}

fn content(doc: &Doc, states: &[u32], pictures: &[Arc<Picture>]) -> Vec<u8> {
    let h = doc.height_pt;
    let mut s = paper(doc.paper, doc.width_pt, h);

    // The plan is clipped to its area; the axis and the view cones to the room.
    for (c, prims) in doc.plan_runs() {
        let _ = writeln!(
            s,
            "q {} {} {} {} re W n",
            num(c.x),
            num(h - c.y - c.h),
            num(c.w),
            num(c.h)
        );
        for prim in prims {
            s.push_str(&operators(prim, h, states, pictures));
        }
        s.push_str("Q\n");
    }

    for prim in &doc.chrome {
        s.push_str(&operators(prim, h, states, pictures));
    }

    s.into_bytes()
}

fn text_width(text: &str, size_pt: f64) -> f64 {
    text.chars().count() as f64 * size_pt * AVG_CHAR_EM
}

fn colour(rgb: [f64; 3]) -> String {
    format!("{} {} {}", num3(rgb[0]), num3(rgb[1]), num3(rgb[2]))
}

fn operators(prim: &Prim, h: f64, states: &[u32], pictures: &[Arc<Picture>]) -> String {
    match prim {
        Prim::Image { .. } => image_ops(prim, h, states, pictures),
        Prim::Shape {
            geom, fill, stroke, ..
        } => shape_ops(geom, *fill, *stroke, h, states),
        Prim::Text {
            rotation_deg,
            at,
            anchor,
            size_pt,
            weight,
            rgb,
            text,
            ..
        } => {
            let font = match weight {
                Weight::Regular => "F1",
                Weight::Bold => "F2",
            };
            let x = match anchor {
                Anchor::Start => at.0,
                Anchor::Middle => at.0 - text_width(text, *size_pt) / 2.0,
            };
            // A turned text sets its matrix, as `image_ops` does: clockwise on screen.
            let place = match *rotation_deg == 0.0 {
                true => format!("{} {} Td", num(x), num(h - at.1)),
                false => {
                    let (sin, cos) = rotation_deg.to_radians().sin_cos();
                    format!(
                        "{} {} {} {} {} {} Tm",
                        num(cos),
                        num(-sin),
                        num(sin),
                        num(cos),
                        num(x),
                        num(h - at.1)
                    )
                }
            };
            format!(
                "BT /{font} {} Tf {} rg {place} ({}) Tj ET\n",
                num(*size_pt),
                colour(rgb.unit()),
                pdf_string(text)
            )
        }
    }
}

/// `q [opacity] a b c d e f cm /ImN Do Q`. The image fills the unit square, its top left at
/// (0, 1). The matrix maps that to the page: x runs along the image's width, y up along its
/// height, both turned clockwise on screen by the rotation, about the top left corner.
fn image_ops(prim: &Prim, h: f64, states: &[u32], pictures: &[Arc<Picture>]) -> String {
    let Prim::Image {
        at,
        width_pt,
        height_pt,
        rotation_deg,
        opacity,
        picture,
        ..
    } = prim
    else {
        return String::new();
    };
    let Some(index) = pictures.iter().position(|p| **p == **picture) else {
        return String::new();
    };

    let (sin, cos) = rotation_deg.to_radians().sin_cos();
    let matrix = [
        width_pt * cos,
        -width_pt * sin,
        height_pt * sin,
        height_pt * cos,
        at.0 - height_pt * sin,
        (h - at.1) - height_pt * cos,
    ];
    let numbers: Vec<String> = matrix.iter().map(|v| num(*v)).collect();

    let mut s = String::from("q ");
    let state = states.iter().position(|k| *k == key(*opacity));
    if let (Some(i), true) = (state, *opacity < 1.0) {
        let _ = write!(s, "/G{i} gs ");
    }
    let _ = writeln!(s, "{} cm /Im{index} Do Q", numbers.join(" "));

    s
}

fn shape_ops(
    geom: &Geom,
    fill: Option<Fill>,
    stroke: Option<Stroke>,
    h: f64,
    states: &[u32],
) -> String {
    let mut s = String::from("q ");

    if let Some(f) = fill {
        let _ = write!(s, "{} rg ", colour(f.rgb.unit()));
        let state = states.iter().position(|k| *k == key(f.opacity));
        if let (Some(i), true) = (state, f.opacity < 1.0) {
            let _ = write!(s, "/G{i} gs ");
        }
    }
    if let Some(st) = stroke {
        let _ = write!(s, "{} RG {} w ", colour(st.rgb.unit()), num(st.width_pt));
        let dash = dash_array(st.dash, st.width_pt);
        if !dash.is_empty() {
            let parts: Vec<String> = dash.iter().map(|d| num(*d)).collect();
            let _ = write!(s, "[{}] 0 d ", parts.join(" "));
        }
        s.push_str("1 j ");
    }

    s.push_str(&path(geom, h));
    s.push_str(match (fill.is_some(), stroke.is_some()) {
        (true, true) => " B",
        (true, false) => " f",
        (false, true) => " S",
        (false, false) => " n",
    });
    s.push_str(" Q\n");

    s
}

/// Path construction in PDF space (origin bottom left).
fn path(geom: &Geom, h: f64) -> String {
    let at = |(x, y): (f64, f64)| format!("{} {}", num(x), num(h - y));

    match geom {
        Geom::Open(pts) | Geom::Closed(pts) => {
            let mut s = String::new();
            for (i, p) in pts.iter().enumerate() {
                let op = if i == 0 { "m" } else { "l" };
                let _ = write!(s, "{} {op} ", at(*p));
            }
            if matches!(geom, Geom::Closed(_)) {
                s.push('h');
            }
            s.trim_end().to_string()
        }
        Geom::Circle { center, radius } => circle(*center, *radius, h),
        Geom::Rect(Rect { x, y, w, h: rh }) => {
            format!(
                "{} {} {} {} re",
                num(*x),
                num(h - y - rh),
                num(*w),
                num(*rh)
            )
        }
    }
}

/// Four Bézier quarters.
fn circle(center: (f64, f64), r: f64, h: f64) -> String {
    let (cx, cy) = (center.0, h - center.1);
    let k = r * BEZIER_KAPPA;
    let p = |x: f64, y: f64| format!("{} {}", num(x), num(y));

    format!(
        "{} m {} {} {} c {} {} {} c {} {} {} c {} {} {} c h",
        p(cx + r, cy),
        p(cx + r, cy + k),
        p(cx + k, cy + r),
        p(cx, cy + r),
        p(cx - k, cy + r),
        p(cx - r, cy + k),
        p(cx - r, cy),
        p(cx - r, cy - k),
        p(cx - k, cy - r),
        p(cx, cy - r),
        p(cx + k, cy - r),
        p(cx + r, cy - k),
        p(cx + r, cy),
    )
}

/// WinAnsi (Windows-1252) byte of a char; `?` when it has none.
fn winansi(c: char) -> u8 {
    const FALLBACK: u8 = b'?';
    // The 0x80-0x9F block, where WinAnsi differs from Latin-1.
    const SPECIAL: [(char, u8); 12] = [
        ('€', 0x80),
        ('…', 0x85),
        ('‘', 0x91),
        ('’', 0x92),
        ('“', 0x93),
        ('”', 0x94),
        ('•', 0x95),
        ('–', 0x96),
        ('—', 0x97),
        ('„', 0x84),
        ('‚', 0x82),
        ('™', 0x99),
    ];

    if let Some((_, b)) = SPECIAL.iter().find(|(ch, _)| *ch == c) {
        return *b;
    }

    match u32::from(c) {
        n @ (0x20..=0x7E | 0xA0..=0xFF) => n as u8,
        _ => FALLBACK,
    }
}

/// A literal string: ASCII stays, everything else is an octal escape, so the stream stays text.
pub(crate) fn pdf_string(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let b = winansi(c);
        match b {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(char::from(b));
            }
            0x20..=0x7E => out.push(char::from(b)),
            _ => {
                let _ = write!(out, "\\{b:03o}");
            }
        }
    }

    out
}
