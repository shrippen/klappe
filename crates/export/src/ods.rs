//! The shot list (and lamp list) as OpenDocument spreadsheet: a ZIP of `mimetype`, a manifest and `content.xml`.

use crate::sheet::{escape, grid, Cell, Sheet};
use crate::ExportError;
use klappe_zip::Zip;

const MIMETYPE: &str = "application/vnd.oasis.opendocument.spreadsheet";
const MANIFEST: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8"?>"#,
    r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">"#,
    r#"<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/>"#,
    r#"<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>"#,
    r#"</manifest:manifest>"#,
);
const CONTENT_HEAD: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8"?>"#,
    r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" "#,
    r#"xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" "#,
    r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.2">"#,
    r#"<office:body><office:spreadsheet>"#,
);
const CONTENT_TAIL: &str = "</office:spreadsheet></office:body></office:document-content>";

pub(crate) fn write(sheets: &[Sheet]) -> Result<Vec<u8>, ExportError> {
    let mut zip = Zip::default();

    // The mimetype comes first and stays uncompressed: that is how readers tell the format.
    zip.add("mimetype", MIMETYPE.as_bytes())?;
    zip.add("META-INF/manifest.xml", MANIFEST.as_bytes())?;
    zip.add("content.xml", content(sheets).as_bytes())?;

    Ok(zip.finish()?)
}

fn content(sheets: &[Sheet]) -> String {
    let mut out = String::from(CONTENT_HEAD);

    for sheet in sheets {
        out.push_str(&format!(
            r#"<table:table table:name="{}">"#,
            escape(sheet.name)
        ));

        for row in grid(&sheet.table) {
            out.push_str("<table:table-row>");
            for cell in row {
                out.push_str(&cell_xml(cell));
            }
            out.push_str("</table:table-row>");
        }

        out.push_str("</table:table>");
    }

    out.push_str(CONTENT_TAIL);

    out
}

fn cell_xml(cell: Option<Cell>) -> String {
    match cell {
        None => "<table:table-cell/>".to_owned(),
        Some(Cell::Number(n)) => {
            format!(
                r#"<table:table-cell office:value-type="float" office:value="{n}"><text:p>{n}</text:p></table:table-cell>"#
            )
        }
        Some(Cell::Text(t)) => {
            // One paragraph per line.
            let paragraphs: String = t
                .lines()
                .map(|line| format!("<text:p>{}</text:p>", spaced(line)))
                .collect();

            format!(
                r#"<table:table-cell office:value-type="string">{paragraphs}</table:table-cell>"#
            )
        }
    }
}

/// A line as paragraph content: ODF collapses runs of spaces and drops leading ones, so each
/// one past the first of a run, and each leading one, is a `<text:s/>` (`  A` keeps its indent).
fn spaced(line: &str) -> String {
    let mut out = String::new();
    let mut run = 0;
    let mut rest = line;
    while !rest.is_empty() {
        let plain = rest.trim_start_matches(' ');
        run += rest.len() - plain.len();
        let word_end = plain.find(' ').unwrap_or(plain.len());
        let (word, after) = plain.split_at(word_end);
        if run > 0 {
            // The first space of a run between words is a plain one.
            let kept = usize::from(!out.is_empty());
            out.push_str(&" ".repeat(kept));
            let extra = run - kept;
            if extra > 0 {
                out.push_str(&format!(r#"<text:s text:c="{extra}"/>"#));
            }
            run = 0;
        }
        out.push_str(&escape(word));
        rest = after;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leading_and_repeated_spaces_are_kept() {
        assert_eq!(spaced("A B"), "A B");
        assert_eq!(spaced("  A"), r#"<text:s text:c="2"/>A"#);
        assert_eq!(spaced("A  B"), r#"A <text:s text:c="1"/>B"#);
        assert_eq!(spaced("A &  B"), r#"A &amp; <text:s text:c="1"/>B"#);
    }

    #[test]
    fn an_indented_cell_keeps_its_indent() {
        let xml = cell_xml(Some(Cell::Text("  HAUS – KÜCHE")));

        assert!(
            xml.contains(r#"<text:p><text:s text:c="2"/>HAUS – KÜCHE</text:p>"#),
            "{xml}"
        );
    }
}
