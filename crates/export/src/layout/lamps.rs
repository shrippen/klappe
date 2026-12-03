//! The lamp list under the legend (LH-51): one line per lamp, in columns as wide as the longest.

use super::{plain_number, BASELINE_SHIFT, LEGEND_PT, LEGEND_ROW_PT};
use crate::canvas::{Anchor, Prim, Weight};
use crate::metrics::text_width_pt;
use crate::page::Texts;
use crate::palette::Palette;
use klappe_stellprobe::{DisplayList, Lamp};

/// Space between the longest lamp line and the next column, more than a space.
const LAMP_GAP_PT: f64 = 12.0;
/// The lamp list is at most this many rows high; more lamps are counted, not listed.
const MAX_LAMP_ROWS: usize = 6;

/// One lamp's line: what it is, with power, colour, beam and direction.
fn lamp_line(lamp: &Lamp, texts: &Texts) -> String {
    let words = &texts.lamps;
    let kind = words.kind_name(lamp.kind);
    // Bounce and flag give no light of their own: power and colour would say nothing.
    let template = match lamp.kind.gives_light() {
        true => &words.line,
        false => &words.passive,
    };

    template
        .replace("{label}", &lamp.label)
        .replace("{kind}", kind)
        .replace("{power}", &plain_number(lamp.power_w, texts))
        .replace("{temp}", &plain_number(lamp.color_temp_k, texts))
        .replace("{beam}", &plain_number(lamp.beam_deg, texts))
        .replace("{facing}", &plain_number(lamp.facing_deg, texts))
}

/// One line per lamp of the plan: what it is, with power, colour, beam and direction (LH-51).
/// Empty without words for it. The lines run in as many columns as fit `width_pt`, which come
/// first; a column is as wide as the longest line and `LAMP_GAP_PT`, so no line runs into the
/// next. Lamps beyond `MAX_LAMP_ROWS` rows are not listed; the last line counts them.
/// Returns the number of columns, the width of one, and the lines.
pub(super) fn lines(list: &DisplayList, texts: &Texts, width_pt: f64) -> (usize, f64, Vec<String>) {
    let words = &texts.lamps;
    if words.line.is_empty() {
        return (1, LAMP_GAP_PT, Vec::new());
    }

    let mut lines: Vec<String> = list.lamps.iter().map(|l| lamp_line(l, texts)).collect();
    let widest = lines
        .iter()
        .map(|l| text_width_pt(l, LEGEND_PT, Weight::Regular))
        .fold(0.0, f64::max);
    let entry_pt = widest + LAMP_GAP_PT;
    let columns = ((width_pt / entry_pt) as usize).max(1);

    let capacity = MAX_LAMP_ROWS * columns;
    let cut = lines.len() > capacity && !words.more.is_empty();
    let shown = if cut { capacity - 1 } else { capacity };
    let hidden = lines.len().saturating_sub(shown);

    lines.truncate(shown);
    if cut {
        lines.push(words.more.replace("{n}", &hidden.to_string()));
    }

    (columns, entry_pt, lines)
}

/// The lamp lines in `columns` columns, filled row by row.
pub(super) fn list(
    lines: Vec<String>,
    (x, y): (f64, f64),
    (columns, entry_pt): (usize, f64),
    pal: &Palette,
    out: &mut Vec<Prim>,
) {
    for (i, text) in lines.into_iter().enumerate() {
        let left = x + (i % columns) as f64 * entry_pt;
        let mid = y + (i / columns) as f64 * LEGEND_ROW_PT + LEGEND_ROW_PT / 2.0;

        out.push(Prim::Text {
            rotation_deg: 0.0,
            class: "lamp-label".into(),
            anchor: Anchor::Start,
            at: (left, mid + LEGEND_PT * BASELINE_SHIFT),
            size_pt: LEGEND_PT,
            weight: Weight::Regular,
            rgb: pal.foreground,
            text,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::LampTexts;
    use klappe_model::LightKind;

    /// A long case: the longest line the words make, on a page that has room for columns.
    #[test]
    fn every_line_fits_its_column_with_a_gap() {
        let lamp = |n: usize| Lamp {
            id: format!("l{n}"),
            label: format!("L{n}"),
            kind: LightKind::Fresnel,
            power_w: 18000.0,
            color_temp_k: 5600.0,
            beam_deg: 22.5,
            facing_deg: 247.5,
        };
        let texts = Texts {
            figure: String::new(),
            camera: String::new(),
            light: String::new(),
            axis: String::new(),
            path: String::new(),
            mark: String::new(),
            arrival: String::new(),
            departure: String::new(),
            unit: "m".into(),
            decimal_separator: ',',
            poses: Default::default(),
            shots: Default::default(),
            drawing: Default::default(),
            lamps: LampTexts {
                line: "{label}: {kind}, {power} W, {temp} K, Winkel {beam}°, Richtung {facing}°"
                    .into(),
                kinds: vec![(LightKind::Fresnel, "Stufenlinse".into())],
                ..LampTexts::default()
            },
        };
        let list = DisplayList {
            items: Vec::new(),
            lamps: (1..=12).map(lamp).collect(),
            width_m: 10.0,
            depth_m: 10.0,
        };
        let (columns, entry_pt, lines) = lines(&list, &texts, 780.0);
        let space = text_width_pt(" ", LEGEND_PT, Weight::Regular);

        assert!(columns >= 1 && lines.len() == 12);
        for line in &lines {
            let width = text_width_pt(line, LEGEND_PT, Weight::Regular);

            assert!(entry_pt - width >= space, "{line}: {width} of {entry_pt}");
        }
        assert!(lines[9]
            .starts_with("L10: Stufenlinse, 18000 W, 5600 K, Winkel 22,5°, Richtung 247,5°"));
    }
}
