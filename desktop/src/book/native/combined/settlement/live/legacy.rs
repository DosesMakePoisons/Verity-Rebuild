//! Bundled numbering inference for the legacy magazine.
//! Compares the live dockets with the capture's publication base and
//! answers yes or no. It reads both documents and writes nothing.
//! Used by the parent `live` for the visible table and by settlement for
//! every candidate, so both read one numbering policy.
use crate::book::Book;
use verity_document::{DocketPagination, Document, Facing, Identity, Own};
use verity_studio::pagination::Reading;

impl Book<'_> {
    // The bundled magazine borrowed its storage dockets from the capture.
    // Their sample start numbers were never printed on the magazine. Match
    // the original policies by identity, leaving explicit numbering intact.
    // Any revision can be tested, such as a settlement proposal.
    pub(in super::super) fn reading_policy<'p>(
        &self,
        doc: &Document,
        pages: &'p [Identity],
    ) -> Reading<'p> {
        let base = self.cap.publication_base();
        let legacy = doc.dockets().eq(base.dockets())
            && doc.dockets().all(|id| same_numbering(doc, &base, id));
        if legacy {
            Reading::Magazine(pages)
        } else {
            Reading::Dockets(pages, DocketPagination::legacy(Facing::Single, 1))
        }
    }
}

fn same_numbering(a: &Document, b: &Document, id: Identity) -> bool {
    let policy = |d: &Document| {
        let Own::Docket(facts) = &d.row(id)?.own else {
            return None;
        };
        let p = facts.pagination;
        Some((
            p.numbering,
            p.number_style,
            p.folio_visibility,
            p.opening_page,
        ))
    };
    policy(a) == policy(b)
}
