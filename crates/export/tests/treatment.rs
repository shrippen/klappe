//! The treatment PDF: Courier pages with title, author, headings and wrapped paragraphs.
#![allow(clippy::unwrap_used)]

use klappe_export::{treatment_pdf, ExportError, Paper, Treatment, TreatmentPart};

fn texts(pdf: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(pdf)
        .lines()
        .filter_map(|l| l.strip_suffix(") Tj ET"))
        .filter_map(|l| l.split_once(" Td (").map(|(_, t)| t.to_owned()))
        .collect()
}

fn heading(depth: usize, text: &str) -> TreatmentPart {
    TreatmentPart::Heading {
        depth,
        text: text.into(),
    }
}

fn paragraph(text: &str) -> TreatmentPart {
    TreatmentPart::Paragraph(text.into())
}

#[test]
fn title_author_headings_and_paragraphs_are_in_the_pdf() {
    let treatment = Treatment {
        title: "Nachtwache".into(),
        author: "Anna Weber".into(),
        parts: vec![
            heading(1, "Akt eins"),
            paragraph("Eine Frau sitzt nachts im Wachraum."),
            heading(2, "Zweiter Teil"),
            paragraph("Das Licht erlischt."),
        ],
        watermark: None,
    };

    let pdf = treatment_pdf(&treatment, Paper::A4).unwrap();

    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert_eq!(
        texts(&pdf),
        [
            "NACHTWACHE",
            "Anna Weber",
            "AKT EINS",
            "Eine Frau sitzt nachts im Wachraum.",
            "Zweiter Teil",
            "Das Licht erlischt.",
        ]
    );
    let text = String::from_utf8_lossy(&pdf);
    // Headings are bold.
    assert_eq!(text.matches("/F2 12 Tf").count(), 3);
}

#[test]
fn a_long_paragraph_breaks_into_lines_of_the_columns() {
    let words = "wort ".repeat(60);
    let treatment = Treatment {
        parts: vec![paragraph(words.trim())],
        ..Treatment::default()
    };

    let lines = texts(&treatment_pdf(&treatment, Paper::A4).unwrap());

    assert!(lines.len() >= 5, "{lines:?}");
    assert!(lines.iter().all(|l| l.chars().count() <= 60), "{lines:?}");
    assert_eq!(lines.join(" "), words.trim());
}

#[test]
fn a_long_treatment_runs_on_to_more_pages_with_numbers() {
    let treatment = Treatment {
        parts: (0..80)
            .map(|i| paragraph(&format!("Absatz {i} mit etwas Text, der eine Zeile füllt.")))
            .collect(),
        ..Treatment::default()
    };

    let pdf = treatment_pdf(&treatment, Paper::Letter).unwrap();

    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("/MediaBox [0 0 612 792]"));
    assert!(text.contains("(2.) Tj"), "{text}");
    assert!(text.contains("(3.) Tj"), "{text}");
}

#[test]
fn a_treatment_without_a_paragraph_is_refused() {
    let treatment = Treatment {
        title: "Nachtwache".into(),
        parts: vec![heading(1, "Akt eins")],
        ..Treatment::default()
    };

    let result = treatment_pdf(&treatment, Paper::A4);

    assert!(matches!(result, Err(ExportError::EmptyTreatment)));
}
