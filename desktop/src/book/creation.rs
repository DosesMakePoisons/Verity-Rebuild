//! Create a new, empty publication. It is never Tideline and never has a path.
use super::*;
use crate::publication_format::PublicationFormat;

impl<'a> Book<'a> {
    pub(crate) fn fresh(cap: &'a Capture) -> R<(Self, Editor<'a>)> {
        // Same decoding and validation as a file, applied to neutral bytes.
        Self::open_body(cap, &fresh_body(&PublicationFormat::BUILT_IN)?, None, false)
    }
}

fn fresh_body(format: &PublicationFormat) -> R<Vec<u8>> {
    let mut issue = Issue {
        version: crate::paper::VERSION,
        pages: vec![],
        stories: vec![],
        assets: BTreeMap::new(),
    };
    for n in page_order::Sequence::default().pages {
        let (mut page, body) = page_draft::empty_page(n, format.fresh_paper, &format.body);
        page.name = format!("Page {}", n + 1);
        issue.pages.push(page);
        issue.stories.push(body);
    }
    ok(serde_json::to_vec(&issue))
}
