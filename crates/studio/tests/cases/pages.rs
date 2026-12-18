//! Pages follows authored order and never owns an editable copy.
use std::collections::BTreeSet;
use verity_document::fixtures::{book, done, length, page, start};
use verity_document::{Change, DocketFacts, Document, Facing, Identity, PageFormat};
use verity_studio::pages::{Page, Row, rows};

fn visible(doc: &Document) -> Result<Vec<Row<'_>>, String> {
    rows(doc, &BTreeSet::new()).map_err(|e| format!("{e:?}"))
}

fn pages<'a>(rows: &'a [Row<'_>]) -> impl Iterator<Item = Page<'a>> + 'a {
    rows.iter()
        .flat_map(|row| match row {
            Row::Spread { first, second, .. } => [Some(*first), *second],
            Row::Header { .. } => [None, None],
        })
        .flatten()
}

#[test]
fn six_dockets_reopen_with_fixed_folios_and_view_only_collapse() -> Result<(), String> {
    let doc = book()?;
    let before = doc.snapshot();
    let all = visible(&doc)?;
    let mut headers = Vec::new();
    let mut widths = Vec::new();
    for row in &all {
        widths.push(width(row).unwrap_or_default());
        match row {
            Row::Header {
                docket,
                facts,
                collapsed,
                ..
            } => {
                assert!(!collapsed);
                headers.push(*docket);
                assert_eq!(
                    doc.row(*docket).map(|r| &r.own),
                    Some(&verity_document::Own::Docket((*facts).clone()))
                );
            }
            Row::Spread { docket, .. } => {
                assert_eq!(headers.last(), Some(docket));
            }
        }
    }
    assert_eq!(
        widths,
        [
            0, 1, 1, 0, 1, 2, 0, 1, 2, 2, 1, 0, 1, 2, 2, 2, 1, 0, 1, 2, 2, 1, 0, 1, 2, 2
        ]
    );
    assert!(headers.iter().copied().eq(doc.dockets()));
    assert!(pages(&all).map(|p| p.id).eq(doc.pages()));
    assert!(
        pages(&all)
            .map(|p| p.folio)
            .eq([1, 2].into_iter().chain(1..=28))
    );
    let hidden = doc.dockets().nth(2).ok_or("missing third docket")?;
    let collapsed = rows(&doc, &BTreeSet::from([hidden])).map_err(|e| format!("{e:?}"))?;
    assert_eq!(collapsed.len(), 22);
    assert!(pages(&collapsed).eq(pages(&all).take(5).chain(pages(&all).skip(11))));
    assert!(
        collapsed
            .iter()
            .any(|r| matches!(r, Row::Header { docket, collapsed: true, .. } if *docket == hidden))
    );
    assert!(
        !collapsed
            .iter()
            .any(|r| matches!(r, Row::Spread { docket, .. } if *docket == hidden))
    );
    assert_eq!(visible(&doc)?, all);
    assert_eq!(before, doc.snapshot());
    let reopened = Document::open(before).map_err(|e| format!("{e:?}"))?;
    assert_eq!(visible(&reopened)?, all);
    Ok(())
}

#[test]
fn empty_dockets_and_odd_and_even_runs() -> Result<(), String> {
    use Facing::{FirstLeft, FirstRight, Single};
    for (facing, expected) in [
        (Single, vec![1, 1, 1, 1]),
        (FirstLeft, vec![2, 2]),
        (FirstRight, vec![1, 2, 1]),
    ] {
        let facts = DocketFacts {
            name: "Test".into(),
            pagination: verity_document::DocketPagination::legacy(facing, 42),
        };
        let mut doc = done(&start()?, Change::AddDocket(facts, 0))?.0;
        let owner = doc.dockets().next().ok_or("missing docket")?;
        assert!(matches!(
            visible(&doc)?.as_slice(),
            [Row::Header { .. }, Row::Header { .. }]
        ));
        for pos in 0..4 {
            doc = done(&doc, Change::AddPage(owner, pos, page()?))?.0;
            let view = visible(&doc)?;
            let widths: Vec<_> = view.iter().filter_map(width).collect();
            assert_eq!(widths.len(), facing.spread_count(pos.saturating_add(1)));
            assert!(pages(&view).map(|p| p.id).eq(doc.pages()));
            assert!(
                pages(&view)
                    .map(|p| p.folio)
                    .eq((42..).take(pos.saturating_add(1)))
            );
        }
        assert!(visible(&doc)?.iter().filter_map(width).eq(expected));
    }
    Ok(())
}

fn width(row: &Row<'_>) -> Option<usize> {
    match row {
        Row::Header { .. } => None,
        Row::Spread { second, .. } => Some(if second.is_some() { 2 } else { 1 }),
    }
}

#[test]
fn moved_page_keeps_format_and_renamed_docket_keeps_start() -> Result<(), String> {
    let doc = book()?;
    let owner = doc.dockets().last().ok_or("missing last docket")?;
    let id = doc.pages().last().ok_or("missing last page")?;
    let format = PageFormat {
        border_width: length(2)?,
    };
    let doc = done(&doc, Change::MakeFormat(format))?.0;
    let working = Identity::new(doc.snapshot().counter).ok_or("missing format")?;
    let doc = done(&doc, Change::LinkFormat(vec![id], Some(working)))?.0;
    let doc = done(&doc, Change::RenameDocket(owner, "Appendix".into()))?.0;
    let doc = done(&doc, Change::MoveDocket(owner, 0))?.0;
    let doc = done(&doc, Change::MovePage(id, 0))?.0;
    let before = doc.snapshot();
    let view = visible(&doc)?;
    assert!(
        matches!(view.first(),Some(Row::Header{docket,facts,..}) if *docket==owner && facts.name=="Appendix")
    );
    assert_eq!(
        pages(&view).next(),
        Some(Page {
            role: &verity_document::PageRole::Authored,
            id,
            position: 0,
            folio: 24,
            visible: true,
            working: Some(working)
        })
    );
    assert!(pages(&view).skip(1).all(|p| p.working.is_none()));
    assert!(pages(&view).map(|p| p.id).eq(doc.pages()));
    assert_eq!(doc.snapshot(), before);
    let reopened = Document::open(before).map_err(|e| format!("{e:?}"))?;
    assert_eq!(visible(&reopened)?, view);
    Ok(())
}

#[test]
fn page_and_header_commands_reject_stale_positions() -> Result<(), String> {
    use verity_studio::pages::commands::DocketAction::{Delete, Rename, Toggle};
    let doc = book()?;
    let snapshot = doc.snapshot();
    let view = visible(&doc)?;
    let header = view.first().ok_or("front matter")?;
    let spread = view.get(1).ok_or("first spread")?;
    let first = doc.pages().next().ok_or("first page")?;
    let owner = Identity::STARTING_DOCKET;
    assert_eq!(Toggle.check(header, &doc), Ok(owner));
    assert_eq!(
        Rename.check(header, &doc),
        Err("Page growth and Undo cannot yet preserve docket edits")
    );
    assert_eq!(
        spread.resolve_page(first, &doc).ok(),
        doc.page_place(first).ok()
    );
    assert!(Toggle.check(spread, &doc).is_err());
    assert!(header.resolve_page(first, &doc).is_err());
    let folded = rows(&doc, &BTreeSet::from([owner])).map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        Delete.check(folded.first().ok_or("header")?, &doc),
        Err("Empty the docket before deleting it")
    );
    let moved = done(&doc, Change::MoveDocket(owner, 1))?.0;
    assert!(Toggle.check(header, &moved).is_err());
    assert!(spread.resolve_page(first, &moved).is_err());
    let renamed = done(&doc, Change::RenameDocket(owner, "Title".into()))?.0;
    assert!(Rename.check(header, &renamed).is_err());
    let reordered = done(&doc, Change::MovePage(first, 1))?.0;
    assert!(spread.resolve_page(first, &reordered).is_err());
    let deleted = done(&doc, Change::DeletePage(first))?.0;
    let replaced = done(&deleted, Change::AddPage(owner, 0, page()?))?.0;
    assert!(spread.resolve_page(first, &replaced).is_err());
    assert_eq!(doc.snapshot(), snapshot);
    Ok(())
}

#[test]
fn command_reasons_and_navigation_boundaries() -> Result<(), String> {
    use verity_studio::pages::commands::{DocketAction, Edit, Step};
    let doc = start()?;
    let view = visible(&doc)?;
    let header = view.first().ok_or("missing header")?;
    assert_eq!(
        DocketAction::Delete.check(header, &doc),
        Err("Keep at least one docket")
    );
    assert_eq!(DocketAction::Toggle.label(true), "Expand docket");
    let delete: Edit = Edit::Delete;
    assert_eq!(
        delete.check(true, true, false),
        Err("Finish the drag first")
    );
    assert_eq!(
        delete.check(false, true, false),
        Err("Unlink library sources before deleting this page")
    );
    assert_eq!(
        delete.check(false, false, false),
        Err("Keep at least one page")
    );
    assert!(delete.check(false, false, true).is_ok());
    assert_eq!(Step::Next.destination(Facing::Single, 0, 0), None);
    assert_eq!(Step::Previous.destination(Facing::FirstLeft, 1, 3), None);
    assert_eq!(Step::Next.destination(Facing::FirstRight, 2, 4), Some(3));
    assert_eq!(Step::Next.destination(Facing::FirstRight, 3, 4), None);
    assert_eq!(Step::Previous.destination(Facing::FirstRight, 4, 4), None);
    Ok(())
}
