//! Shared story graph for Studio integration tests.
use verity_document::{Document, Identity, Write};

/// Add a story with one frame per supplied host, including repeated pages.
///
/// # Errors
/// Returns a diagnostic for invalid identities, placements or overlapping rows.
pub(crate) fn with_story(
    doc: &Document,
    first: u64,
    hosts: &[Identity],
) -> Result<Document, String> {
    use verity_document::publication::{Frame, Paragraph, Story};
    use verity_document::{Direction, Own, Row};
    let id = |n| Identity::new(n).ok_or("fixture identity");
    let make = |id, own| {
        Write::Made(Row {
            id,
            own,
            order: vec![],
        })
    };
    let paragraph = id(first.saturating_add(1))?;
    let mut frames = Vec::new();
    let mut writes = Vec::new();
    for (n, &page) in (first.saturating_add(2)..).zip(hosts) {
        let frame = id(n)?;
        frames.push(frame);
        writes.push(make(
            frame,
            Own::Frame(Frame {
                key: format!("Frame {n}"),
                page,
                rect: [0, 0, 32, 40],
                anchor: None,
            }),
        ));
    }
    let story = Own::Story(Story {
        key: format!("Story {first}"),
        paragraphs: vec![paragraph],
        frames,
    });
    let para = Own::Paragraph(Paragraph {
        text: String::new(),
        style: [0; 9],
        heights: vec![],
        advances: vec![],
        formats: vec![],
        provenance: vec![],
    });
    writes.push(make(id(first)?, story));
    writes.push(make(paragraph, para));
    doc.replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))
}
