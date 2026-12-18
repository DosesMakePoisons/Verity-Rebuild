//! Docket edits through the same captured headers used by the Pages view.
use DocketEdit::{AddAfter, Delete, MoveTo, Rename};
use std::collections::BTreeSet;
use verity_document::fixtures::{book, done, page, start};
use verity_document::{
    Change, Direction, DocketFacts, Document, Facing, Identity, Outcome, Refusal,
};
use verity_studio::pages::{
    Row,
    dockets::{DocketEdit, EditError},
    rows,
};

fn headers(doc: &Document) -> Result<Vec<Row<'_>>, String> {
    rows(doc, &doc.dockets().collect()).map_err(|e| e.sentence().into())
}

fn header<'a>(view: &'a [Row<'a>], n: usize) -> Result<&'a Row<'a>, String> {
    view.get(n).ok_or_else(|| format!("Missing docket {n}"))
}

fn appendix() -> DocketFacts {
    DocketFacts {
        name: "Notes".into(),
        pagination: verity_document::DocketPagination::legacy(Facing::FirstLeft, 42),
    }
}

fn reopen(doc: &Document) -> Result<Document, String> {
    Document::open(doc.snapshot()).map_err(|e| format!("{e:?}"))
}

// A creation spends its identity permanently, even after Undo.
fn round_trip(
    doc: &Document,
    selected: &Row<'_>,
    edit: DocketEdit<'_>,
) -> Result<Document, String> {
    let before = doc.snapshot();
    let Outcome::Done(next, writes, reads) =
        edit.apply(selected, doc).map_err(|e| format!("{e:?}"))?
    else {
        return Err("Expected a change".into());
    };
    assert!(!writes.is_empty());
    assert!(reads.is_empty());
    assert_eq!(doc.snapshot(), before);
    let saved = reopen(&next)?;
    assert_eq!(saved.snapshot(), next.snapshot());
    let undone = saved
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(undone.snapshot().rows, before.rows);
    assert_eq!(undone.snapshot().counter, next.snapshot().counter);
    let redone = reopen(&undone)?
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(redone.snapshot(), next.snapshot());
    reopen(&redone)
}

#[test]
fn empty_docket_lifecycle_preserves_the_book() -> Result<(), String> {
    let original = book()?;
    let added = round_trip(
        &original,
        header(&headers(&original)?, 0)?,
        AddAfter(appendix()),
    )?;
    let id = added.dockets().nth(1).ok_or("inserted docket")?;
    assert_eq!(added.dockets().count(), 7);
    let view = headers(&added)?;
    assert!(matches!(header(&view,1)?,Row::Header{facts,..} if **facts==appendix()));
    let renamed = round_trip(&added, header(&view, 1)?, Rename("References".into()))?;
    let view = headers(&renamed)?;
    assert!(matches!(header(&view,1)?,Row::Header{facts,..} if facts.name=="References"));
    let moved = round_trip(&renamed, header(&view, 1)?, MoveTo(header(&view, 6)?))?;
    assert_eq!(moved.dockets().last(), Some(id));
    let deleted = round_trip(&moved, header(&headers(&moved)?, 6)?, Delete)?;
    assert!(deleted.row(id).is_none());
    assert_eq!(deleted.snapshot().rows, original.snapshot().rows);
    assert!(deleted.pages().eq(original.pages()));
    Ok(())
}

#[test]
fn moving_a_full_docket_keeps_its_own_pages_and_folios() -> Result<(), String> {
    let doc = book()?;
    let view = headers(&doc)?;
    let moved = round_trip(&doc, header(&view, 5)?, MoveTo(header(&view, 0)?))?;
    assert!(
        moved
            .pages()
            .eq(doc.pages().skip(25).chain(doc.pages().take(25)))
    );
    let expanded = rows(&moved, &BTreeSet::new()).map_err(Refusal::sentence)?;
    assert!(matches!(expanded.get(1),Some(Row::Spread{first,second:None,..}) if first.folio==24));
    assert_eq!(expanded.len(), 26);
    Ok(())
}

#[test]
fn stale_source_destination_and_recreated_header_cannot_redirect_edits() -> Result<(), String> {
    let doc = book()?;
    let view = headers(&doc)?;
    let first = header(&view, 0)?;
    let last = header(&view, 5)?;
    let moved = MoveTo(header(&view, 4)?)
        .apply(last, &doc)
        .map_err(|e| format!("{e:?}"))?;
    let Outcome::Done(changed, _, _) = moved else {
        return Err("missing move".into());
    };
    let before = changed.snapshot();
    assert!(MoveTo(last).apply(first, &changed).is_err());
    assert!(Rename("Wrong".into()).apply(last, &changed).is_err());
    assert!(AddAfter(appendix()).apply(last, &changed).is_err());
    assert_eq!(changed.snapshot(), before);
    let base = start()?;
    let added = done(&base, Change::AddDocket(appendix(), 1))?.0;
    let old = headers(&added)?;
    let id = added.dockets().nth(1).ok_or("new docket")?;
    let removed = done(&added, Change::DeleteDocket(id))?.0;
    let replaced = done(&removed, Change::AddDocket(appendix(), 1))?.0;
    assert!(Delete.apply(header(&old, 1)?, &replaced).is_err());
    let populated = done(&added, Change::AddPage(id, 0, page()?))?.0;
    assert_eq!(
        Delete.apply(header(&old, 1)?, &populated),
        Err(EditError::Unavailable(
            "Empty the docket before deleting it"
        ))
    );
    Ok(())
}

#[test]
fn no_ops_and_refusals_spend_no_identity() -> Result<(), String> {
    let doc = book()?;
    let before = doc.snapshot();
    let view = headers(&doc)?;
    let first = header(&view, 0)?;
    assert_eq!(
        Rename("Front matter".into()).apply(first, &doc),
        Ok(Outcome::NothingToDo)
    );
    assert_eq!(MoveTo(first).apply(first, &doc), Ok(Outcome::NothingToDo));
    assert!(matches!(
        Rename("Normal Math".into()).apply(first, &doc),
        Err(EditError::Refused(Refusal::NameTaken(_)))
    ));
    assert_eq!(
        Rename(" Invalid".into()).apply(first, &doc),
        Err(EditError::Refused(Refusal::NameNotAllowed(Some(
            Identity::STARTING_DOCKET
        ))))
    );
    let invalid = DocketFacts {
        pagination: verity_document::DocketPagination::legacy(Facing::Single, 0),
        ..appendix()
    };
    assert!(matches!(
        AddAfter(invalid).apply(first, &doc),
        Err(EditError::Refused(_))
    ));
    let expanded = rows(&doc, &BTreeSet::new()).map_err(Refusal::sentence)?;
    assert!(
        Rename("Wrong".into())
            .apply(expanded.get(1).ok_or("spread")?, &doc)
            .is_err()
    );
    let single = start()?;
    assert!(
        Delete
            .apply(header(&headers(&single)?, 0)?, &single)
            .is_err()
    );
    assert_eq!(before, doc.snapshot());
    Ok(())
}

#[test]
fn undo_then_branch_does_not_reuse_a_captured_docket() -> Result<(), String> {
    let doc = start()?;
    let view = headers(&doc)?;
    let first = header(&view, 0)?;
    let Outcome::Done(added, writes, _) = AddAfter(appendix())
        .apply(first, &doc)
        .map_err(|e| format!("{e:?}"))?
    else {
        return Err("missing creation".into());
    };
    let undone = added
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    let branched = round_trip(&reopen(&undone)?, first, AddAfter(appendix()))?;
    assert_ne!(added.dockets().nth(1), branched.dockets().nth(1));
    let previous = headers(&added)?;
    assert!(Delete.apply(header(&previous, 1)?, &branched).is_err());
    Ok(())
}
