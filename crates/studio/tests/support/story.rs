//! Shared story graph for Studio integration tests.
pub(crate) use verity_document::fixtures::with_story;
use verity_document::publication::{ColorSpec, FormatSpan, Paragraph, ProvenanceSpan};

/// Four bytes, three characters and one paragraph boundary in the linked flow.
pub(crate) fn paragraph() -> Paragraph {
    Paragraph {
        text: "a\u{e9}b".into(),
        rules: verity_document::story::ParagraphRules::default(),
        style: [0; 9],
        heights: vec![],
        advances: vec![],
        formats: vec![FormatSpan {
            end: 4,
            face: [0; 3],
            tracking: 0,
            color: ColorSpec::DeviceCmyk([0; 4]),
        }],
        provenance: vec![ProvenanceSpan {
            origin: 1,
            end: 4,
            offset: 0,
        }],
    }
}
