//! Compare sparse stored overrides with the corresponding story edits.
//! Used by the Document cases.

use super::pages::start;
use verity_document::Identity;
use verity_document::publication::{ColorSpec, FormatSpan, Paragraph, ProvenanceSpan, RgbSpace};
use verity_document::story::{Action, Draft, Position, Session};

fn sample() -> Paragraph {
    Paragraph {
        text: "éx".into(),
        style: [0, -1, 14, 18, 0, 0, 0, 0, 0],
        advances: vec![],
        heights: vec![],
        formats: vec![FormatSpan {
            end: 3,
            face: [0; 3],
            tracking: 0,
            color: ColorSpec::Rgb(RgbSpace::Srgb, [0; 3]),
        }],
        provenance: vec![ProvenanceSpan {
            origin: 1,
            end: 3,
            offset: 0,
        }],
    }
}

#[test]
fn publication_overrides_match_edits_except_resets() -> Result<(), String> {
    let doc = start()?;
    let mut p = sample();
    let draft =
        Draft::new(&doc, Identity::STARTING_DOCKET, &p.text).map_err(|e| format!("{e:?}"))?;
    let session = Session::new(draft);
    for at in [0, 1, 2, 3, 4] {
        for n in [0, 7, 8, 24, 25, 96, 97, 100, 250, 251, 255] {
            let pos = Position(0, at);
            p.advances = vec![(at, n)];
            let ok = session.preview([Action::LineAdvance(pos, n)]).is_ok();
            assert_eq!(ok, matches!(at, 0 | 2) && (n == 0 || (8..=96).contains(&n)));
            assert_eq!(p.valid(), ok && n != 0, "advance {at} {n}");
            p.advances.clear();
            p.heights = vec![(at, n)];
            let ok = session.preview([Action::LineHeight(pos, n)]).is_ok();
            assert_eq!(ok, matches!(at, 0 | 2) && (25..=250).contains(&n));
            assert_eq!(p.valid(), ok && n != 100, "height {at} {n}");
            p.heights.clear();
        }
    }
    Ok(())
}

#[test]
fn publication_checks_composer_and_alignment() {
    let mut p = sample();
    for m in -1..=3 {
        for a in -2..=4 {
            p.style[0] = m;
            p.style[1] = a;
            assert_eq!(p.valid(), (0..=2).contains(&m) && (-1..=3).contains(&a));
        }
    }
}
