//! Draft acceptance through public Document operations.
//! Used by: the Document cases.

use super::pages::{done, fixture, id, length, start};
use std::sync::Arc;
use verity_document::story::{Attachment, Draft, Edit, Error, Overrides, Paragraph};
use verity_document::{Change, Identity, Refusal};
const OWNER: Identity = Identity::STARTING_DOCKET;

fn at<'a>(s: &'a Draft<'_>, i: usize) -> Result<&'a Paragraph, String> {
    s.paragraphs()
        .get(i)
        .map(Arc::as_ref)
        .ok_or_else(|| format!("missing paragraph {i}"))
}
fn apply<'a>(s: &Draft<'a>, i: usize, e: Edit<'_>) -> Result<Draft<'a>, String> {
    s.edit(at(s, i)?, e).map_err(|err| format!("{err:?}"))
}
fn story<'a>(d: &'a verity_document::Document, t: &str) -> Result<Draft<'a>, String> {
    Draft::new(d, OWNER, t).map_err(|err| format!("{err:?}"))
}
#[test]
fn split_join_retains_order_and_rejects_stale_versions() -> Result<(), String> {
    let document = start()?;
    let draft = story(&document, "aébc")?;
    assert_eq!(draft.owner(), OWNER);
    let first = at(&draft, 0)?;
    for i in [2, 6, usize::MAX] {
        assert_eq!(
            draft.edit(first, Edit::Split(i)).err(),
            Some(Error::Boundary)
        );
    }
    let a = apply(&draft, 0, Edit::Split(4))?;
    let b = apply(&a, 0, Edit::Split(1))?;
    assert_eq!(
        b.paragraphs().iter().map(|v| v.text()).collect::<Vec<_>>(),
        ["a", "éb", "c"]
    );
    let left = at(&b, 0)?;
    let middle = at(&b, 1)?;
    let last = at(&b, 2)?;
    assert!(left.same_paragraph(first));
    assert!(!middle.same_paragraph(first));
    assert!(!middle.same_paragraph(last));
    assert!(std::ptr::eq(last, at(&a, 1)?));
    assert_eq!(b.edit(first, Edit::Split(0)).err(), Some(Error::Stale));
    assert_eq!(
        b.edit(left, Edit::Join(last)).err(),
        Some(Error::NotAdjacent)
    );
    assert_eq!(
        b.edit(last, Edit::Join(middle)).err(),
        Some(Error::NotAdjacent)
    );
    assert_eq!(b.edit(left, Edit::Join(first)).err(), Some(Error::Stale));
    let c = apply(&b, 1, Edit::Join(last))?;
    let restored = apply(&c, 0, Edit::Join(at(&c, 1)?))?;
    assert_eq!(at(&restored, 0)?.text(), first.text());
    assert_eq!(restored.paragraphs().len(), 1);
    assert!(first.same_paragraph(at(&restored, 0)?));
    assert_eq!(
        restored.edit(middle, Edit::Split(0)).err(),
        Some(Error::Stale)
    );
    assert_eq!(at(&b, 1)?.text(), "éb");
    let branch = apply(&draft, 0, Edit::Split(4))?;
    assert!(!at(&branch, 1)?.same_paragraph(last));
    Ok(())
}

#[test]
fn paragraph_inputs_and_empty_edges() -> Result<(), String> {
    let document = start()?;
    let missing = id(55)?;
    assert_eq!(
        Draft::new(&document, missing, "").err(),
        Some(Error::Document(Refusal::NoSuchThing(missing)))
    );
    assert_eq!(
        Draft::new(&document, Identity::PROJECT, "").err(),
        Some(Error::Document(Refusal::WrongKind(Identity::PROJECT)))
    );
    for t in ["\n", "x\r", "\u{fffc}", "\u{2028}", "\u{2029}", "\0"] {
        assert_eq!(
            Draft::new(&document, OWNER, t).err(),
            Some(Error::Document(Refusal::CharacterNotAllowed(None)))
        );
    }
    for t in ["", "\t", "é", "e\u{301}", "שלום"] {
        for i in [0, t.len()] {
            let draft = story(&document, t)?;
            let pair = apply(&draft, 0, Edit::Split(i))?;
            assert_eq!(pair.paragraphs().len(), 2);
            let joined = apply(&pair, 0, Edit::Join(at(&pair, 1)?))?;
            assert_eq!(at(&joined, 0)?.text(), t);
        }
    }
    Ok(())
}

#[test]
fn sparse_formats_follow_the_base_until_explicitly_overridden() -> Result<(), String> {
    let document = start()?;
    let draft = story(&document, "ab")?;
    let mut base = fixture()?.style;
    let local = Overrides {
        composition: verity_document::story::Composition::default(),
        alignment: None,
        size: Some(base.formats.size),
        first: Some(length(-21)?),
        start: Some(length(11)?),
        end: Some(length(12)?),
        leading: Some(length(130)?),
        before: Some(length(0)?),
        after: Some(length(31)?),
    };
    let styled = apply(&draft, 0, Edit::Format(local))?;
    let same = apply(&styled, 0, Edit::Format(local))?;
    assert!(std::ptr::eq(at(&styled, 0)?, at(&same, 0)?));
    base.formats.size = length(201)?;
    base.formats.weight = 700;
    let got = local.resolve(&base).map_err(|e| format!("{e:?}"))?.formats;
    assert_eq!(got.size, fixture()?.style.formats.size);
    assert_eq!(got.weight, 700);
    assert_eq!(
        [
            got.first_indent,
            got.start_indent,
            got.end_indent,
            got.leading,
            got.space_before,
            got.space_after
        ]
        .map(verity_numbers::length::Length::count),
        [-21, 11, 12, 130, 0, 31]
    );
    assert_eq!(Overrides::default().resolve(&base), Ok(base));
    let pair = apply(&styled, 0, Edit::Split(1))?;
    assert_eq!(at(&pair, 0)?.local(), local);
    assert_eq!(at(&pair, 1)?.local(), local);
    let changed = apply(&pair, 1, Edit::Format(Overrides::default()))?;
    assert_eq!(
        changed
            .edit(at(&changed, 0)?, Edit::Join(at(&changed, 1)?))
            .err(),
        Some(Error::DifferentFormats)
    );
    let invalid = Overrides {
        composition: verity_document::story::Composition::default(),
        leading: Some(length(0)?),
        ..local
    };
    assert_eq!(
        draft.edit(at(&draft, 0)?, Edit::Format(invalid)).err(),
        Some(Error::Document(Refusal::FormatOutOfRange(None)))
    );
    Ok(())
}

#[test]
fn boundary_note_stays_and_image_follows_without_changing_the_asset() -> Result<(), String> {
    let (document, _) = done(&start()?, Change::AddAsset([42; 32], "photo".into()))?;
    let original = document.snapshot();
    let image = Attachment::Image(id(3)?);
    let note = Attachment::Note("A".into());
    let draft = story(&document, "éab")?;
    let first = at(&draft, 0)?;
    assert_eq!(
        draft.edit(first, Edit::Attach(1, note.clone())).err(),
        Some(Error::Boundary)
    );
    assert_eq!(
        draft
            .edit(first, Edit::Attach(0, Attachment::Image(OWNER)))
            .err(),
        Some(Error::Document(Refusal::WrongKind(OWNER)))
    );
    assert_eq!(
        draft
            .edit(first, Edit::Attach(0, Attachment::Image(id(19)?)))
            .err(),
        Some(Error::Document(Refusal::NoSuchThing(id(19)?)))
    );
    assert_eq!(
        draft
            .edit(first, Edit::Attach(0, Attachment::Note("\n".into())))
            .err(),
        Some(Error::Document(Refusal::CharacterNotAllowed(None)))
    );
    let mut a = draft.clone();
    for (offset, item) in [
        (2, image.clone()),
        (3, note.clone()),
        (2, note.clone()),
        (0, image.clone()),
    ] {
        a = apply(&a, 0, Edit::Attach(offset, item))?;
    }
    let b = apply(&a, 0, Edit::Split(2))?;
    assert_eq!(
        at(&b, 0)?.attachments(),
        &[(0, image.clone()), (2, note.clone())]
    );
    assert_eq!(
        at(&b, 1)?.attachments(),
        &[(0, image.clone()), (1, note.clone())]
    );
    let joined = apply(&b, 0, Edit::Join(at(&b, 1)?))?;
    assert_eq!(at(&joined, 0)?.attachments(), at(&a, 0)?.attachments());
    let c = apply(&b, 0, Edit::Attach(2, image))?;
    let e = apply(&c, 1, Edit::Attach(0, note))?;
    assert_eq!(
        e.edit(at(&e, 0)?, Edit::Join(at(&e, 1)?)).err(),
        Some(Error::ConflictingAttachments)
    );
    assert_eq!(document.snapshot(), original);
    assert!(first.attachments().is_empty());
    Ok(())
}

#[test]
fn a_single_reference_on_either_side_does_not_block_join() -> Result<(), String> {
    let (document, _) = done(&start()?, Change::AddAsset([91; 32], "source".into()))?;
    let draft = story(&document, "aéb")?;
    let image = Attachment::Image(id(3)?);
    let anchored = apply(&draft, 0, Edit::Attach(1, image.clone()))?;
    let pair = apply(&anchored, 0, Edit::Split(3))?;
    assert_eq!(at(&pair, 0)?.attachments(), &[(1, image.clone())]);
    assert!(at(&pair, 1)?.attachments().is_empty());
    let empty = apply(&draft, 0, Edit::Split(1))?;
    let note = Attachment::Note("after".into());
    for (index, offset, item) in [(0, 1, image), (1, 0, note)] {
        let single = apply(&empty, index, Edit::Attach(offset, item.clone()))?;
        let joined = apply(&single, 0, Edit::Join(at(&single, 1)?))?;
        assert_eq!(at(&joined, 0)?.attachments(), &[(1, item)]);
    }
    Ok(())
}

#[test]
fn equal_offsets_preserve_order_within_each_affinity() -> Result<(), String> {
    let (one, _) = done(&start()?, Change::AddAsset([1; 32], "one".into()))?;
    let (document, _) = done(&one, Change::AddAsset([2; 32], "two".into()))?;
    let mut draft = story(&document, "ab")?;
    let first = Attachment::Image(id(3)?);
    let second = Attachment::Image(id(4)?);
    let note = Attachment::Note("one".into());
    let other = Attachment::Note("two".into());
    for item in [note.clone(), first.clone(), other.clone(), second.clone()] {
        draft = apply(&draft, 0, Edit::Attach(1, item))?;
    }
    let pair = apply(&draft, 0, Edit::Split(1))?;
    assert_eq!(at(&pair, 0)?.attachments(), &[(1, note), (1, other)]);
    assert_eq!(at(&pair, 1)?.attachments(), &[(0, first), (0, second)]);
    let joined = apply(&pair, 0, Edit::Join(at(&pair, 1)?))?;
    assert_eq!(at(&joined, 0)?.attachments(), at(&draft, 0)?.attachments());
    Ok(())
}
#[path = "story_batch.rs"]
mod batch;
pub(super) use verity_document::story::ParagraphRules;
