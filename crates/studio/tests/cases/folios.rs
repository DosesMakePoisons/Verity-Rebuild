//! C5 acceptance across the six dockets and both authoring routes.
use std::collections::BTreeSet;
use verity_document::fixtures::{book, done, fixture, length, page, start};
use verity_document::{
    Change, Contraction, Direction, DocketFacts, DocketPagination, Document, Facing, Identity,
    NumberStyle, Numbering, Opening, Outcome, Overflow, Own, PageFormat, Refusal, Visibility,
    Write,
};
use verity_studio::code::{format_docket, plan_docket_edit};
use verity_studio::pages::{Row, dockets::DocketEdit, rows};
use verity_studio::pagination::{Side, output_plan};

type Test<T = ()> = Result<T, String>;
const FRONT: Identity = Identity::STARTING_DOCKET;
const DEFAULTS: DocketPagination = DocketPagination::legacy(Facing::Single, 1);

fn plan(doc: &Document) -> Test<Vec<Side>> {
    output_plan(doc, DEFAULTS).map_err(|e| format!("{e:?}"))
}

fn policy(doc: &Document, id: Identity) -> Test<DocketPagination> {
    let Some(Own::Docket(f)) = doc.row(id).map(|row| &row.own) else {
        return Err("missing docket".into());
    };
    Ok(f.pagination)
}

fn publication(right: bool) -> Test<Document> {
    let mut doc = book()?;
    let ids = doc.dockets().collect::<Vec<_>>();
    for (i, id) in ids.into_iter().enumerate() {
        let mut p = policy(&doc, id)?;
        if i == 0 {
            p.folio_visibility = Visibility::Hide;
        } else if right {
            p.opening_page = Opening::Right;
        } else {
            continue;
        }
        if i > 1 {
            p.numbering = Numbering::Continue;
        }
        doc = done(&doc, Change::SetPagination(id, p))?.0;
    }
    Ok(doc)
}

#[test]
fn parity_is_counted_once_on_screen_and_in_output() -> Test {
    let baseline = publication(false)?;
    let sides = plan(&baseline)?;
    assert_eq!(sides.len(), 30);
    assert!(
        sides
            .iter()
            .filter(|s| s.visible)
            .map(|s| s.folio)
            .eq(1..=28)
    );
    let doc = publication(true)?;
    let before = doc.snapshot();
    let part1 = doc.dockets().nth(1).ok_or("part I")?;
    let part2 = doc.dockets().nth(2).ok_or("part II")?;
    let output = plan(&doc)?;
    assert_eq!(output.len(), 31);
    assert!(output.iter().filter_map(|s| s.page).eq(doc.pages()));
    let blank = output.get(5).ok_or("blank")?;
    assert_eq!(
        (blank.page, blank.right, blank.visible, blank.folio),
        (None, false, false, 4)
    );
    let opener = output.get(6).ok_or("opener")?;
    assert_eq!(
        (opener.docket, opener.right, opener.folio),
        (part2, true, 5)
    );
    assert_eq!(output.last().map(|s| s.folio), Some(29));
    let visible = rows(&doc, &BTreeSet::from([part1])).map_err(Refusal::sentence)?;
    let first = visible
        .iter()
        .find_map(|row| match row {
            Row::Spread { docket, first, .. } if *docket == part2 => Some(first),
            Row::Header { .. } | Row::Spread { .. } => None,
        })
        .ok_or("part II row")?;
    assert_eq!(
        (Some(first.id), first.folio, first.visible),
        (opener.page, 5, true)
    );
    assert_eq!(doc.snapshot(), before);
    let reopened = Document::open(before).map_err(|e| format!("{e:?}"))?;
    assert_eq!(plan(&reopened)?, output);
    let grown = done(&doc, Change::AddPage(part1, 3, page()?))?.0;
    let replaced = plan(&grown)?;
    assert_eq!(replaced.len(), 31);
    assert!(replaced.iter().all(|s| s.page.is_some()));
    assert_eq!(replaced.get(6..), output.get(6..));
    Ok(())
}

#[test]
fn empty_dockets_skip_openings_and_fixed_restarts_ignore_physical_side() -> Test {
    let mut doc = start()?;
    let empty = DocketFacts {
        name: "Empty".into(),
        pagination: DocketPagination {
            opening_page: Opening::Left,
            ..DEFAULTS
        },
    };
    doc = done(&doc, Change::AddDocket(empty, 0))?.0;
    assert!(plan(&doc)?.is_empty());
    let p = DocketPagination {
        opening_page: Opening::Left,
        numbering: Numbering::Restart,
        number_style: NumberStyle::LowerRoman,
        folio_visibility: Visibility::SuppressOpening,
        ..DEFAULTS
    };
    doc = done(&doc, Change::SetPagination(FRONT, p))?.0;
    for i in 0..2 {
        doc = done(&doc, Change::AddPage(FRONT, i, page()?))?.0;
    }
    let out = plan(&doc)?;
    let [blank, first, second] = out.as_slice() else {
        return Err("unexpected parity".into());
    };
    assert_eq!((blank.docket, blank.page, blank.right), (FRONT, None, true));
    assert_eq!(
        (first.label.as_str(), first.right, first.visible),
        ("i", false, false)
    );
    assert_eq!(
        (second.label.as_str(), second.right, second.visible),
        ("ii", true, true)
    );
    Ok(())
}

#[test]
fn styles_inherit_without_changing_explicit_legacy_starts() -> Test {
    let doc = done(&start()?, Change::AddPage(FRONT, 0, page()?))?.0;
    let p = DocketPagination {
        numbering: Numbering::Start(27),
        number_style: NumberStyle::Inherit,
        opening_page: Opening::Inherit,
        folio_visibility: Visibility::Inherit,
        overflow: Overflow::Inherit,
        contraction: Contraction::Inherit,
        ..DEFAULTS
    };
    let inherited = done(&doc, Change::SetPagination(FRONT, p))?.0;
    for (style, text) in [
        (NumberStyle::Decimal, "27"),
        (NumberStyle::UpperRoman, "XXVII"),
        (NumberStyle::LowerRoman, "xxvii"),
        (NumberStyle::UpperAlpha, "AA"),
        (NumberStyle::LowerAlpha, "aa"),
    ] {
        let defaults = DocketPagination {
            number_style: style,
            opening_page: Opening::Left,
            folio_visibility: Visibility::Hide,
            overflow: Overflow::Automatic,
            contraction: Contraction::Remove,
            ..DEFAULTS
        };
        let out = output_plan(&inherited, defaults).map_err(Refusal::sentence)?;
        let side = out.last().ok_or("page")?;
        assert_eq!(
            (side.label.as_str(), side.visible, side.right),
            (text, false, false)
        );
        assert_eq!(p.resolved(defaults).overflow, Overflow::Automatic);
        assert_eq!(p.resolved(defaults).contraction, Contraction::Remove);
        assert_eq!(
            output_plan(&doc, defaults).map_err(Refusal::sentence)?,
            plan(&doc)?
        );
    }
    Ok(())
}

fn formats() -> Test<(Document, Identity, Identity)> {
    let doc = done(
        &book()?,
        Change::MakeFormat(PageFormat {
            border_width: length(1)?,
        }),
    )?
    .0;
    let first = Identity::new(doc.snapshot().counter).ok_or("first")?;
    let doc = done(
        &doc,
        Change::MakeFormat(PageFormat {
            border_width: length(2)?,
        }),
    )?
    .0;
    let second = Identity::new(doc.snapshot().counter).ok_or("second")?;
    Ok((doc, first, second))
}

#[test]
fn code_and_controls_share_all_nine_fields_and_history() -> Test {
    let (doc, a, b) = formats()?;
    let p = DocketPagination {
        facing: Facing::FirstLeft,
        numbering: Numbering::Continue,
        number_style: NumberStyle::UpperAlpha,
        opening_page: Opening::Right,
        folio_visibility: Visibility::SuppressOpening,
        overflow: Overflow::Automatic,
        contraction: Contraction::Remove,
        opening_format: Some(a),
        continuation_format: Some(b),
    };
    let view = rows(&doc, &BTreeSet::new()).map_err(Refusal::sentence)?;
    let control = DocketEdit::Pagination(p)
        .apply(view.first().ok_or("header")?, &doc)
        .map_err(|e| format!("{e:?}"))?;
    let Outcome::Done(expected, writes, _) = &control else {
        return Err("missing change".into());
    };
    let text = format_docket(expected, FRONT)?;
    let code = plan_docket_edit(&doc, FRONT, &text).map_err(|e| e.reason)?;
    assert_eq!(code.changes(), [Change::SetPagination(FRONT, p)]);
    assert_eq!(code.checked_outcome(&doc)?, control);
    assert_eq!(
        expected.replay(writes, Direction::Backward),
        Ok(doc.clone())
    );
    assert_eq!(doc.replay(writes, Direction::Forward), Ok(expected.clone()));
    assert_eq!(
        plan_docket_edit(expected, FRONT, &text)
            .map_err(|e| e.reason)?
            .checked_outcome(expected)?,
        Outcome::NothingToDo
    );
    let previous = format_docket(&doc, FRONT)?;
    for (from, to, bad) in [
        ("opening_format: inherit", "opening_format: #fmt1", "#fmt1"),
        (
            "continuation_format: inherit",
            "continuation_format: #fmt99999",
            "#fmt99999",
        ),
        ("number_style: decimal", "number_style: invalid", "invalid"),
    ] {
        let draft = previous.replace(from, to);
        let error = plan_docket_edit(&doc, FRONT, &draft)
            .err()
            .ok_or("invalid edit accepted")?;
        assert_eq!(draft.get(error.span), Some(bad));
    }
    Ok(())
}

#[test]
fn both_format_edges_survive_local_replay_and_full_validation() -> Test {
    let (doc, a, b) = formats()?;
    let p = DocketPagination {
        opening_format: Some(a),
        continuation_format: Some(b),
        ..DEFAULTS
    };
    let linked = done(&doc, Change::SetPagination(FRONT, p))?.0;
    assert_eq!(Document::open(linked.snapshot()), Ok(linked.clone()));
    for id in [a, b] {
        let removed = Write::Removed(linked.row(id).ok_or("format")?.to_row());
        assert!(linked.replay(&[removed], Direction::Forward).is_err());
        let mut broken = linked.snapshot();
        broken.rows.retain(|r| r.id != id);
        assert!(Document::open(broken).is_err());
    }
    let duplicate = done(
        &linked,
        Change::SetPagination(
            FRONT,
            DocketPagination {
                continuation_format: Some(a),
                ..p
            },
        ),
    )?
    .0;
    let partial = done(
        &duplicate,
        Change::SetPagination(
            FRONT,
            DocketPagination {
                opening_format: None,
                continuation_format: Some(a),
                ..p
            },
        ),
    )?
    .0;
    let remove = Write::Removed(partial.row(a).ok_or("format")?.to_row());
    assert!(
        partial
            .replay(std::slice::from_ref(&remove), Direction::Forward)
            .is_err()
    );
    let clear = done(&partial, Change::SetPagination(FRONT, DEFAULTS))?.0;
    assert!(clear.replay(&[remove], Direction::Forward).is_ok());
    let mut inputs = fixture()?;
    inputs.docket.pagination = p;
    assert!(Document::new(inputs).is_err());
    assert_eq!(
        doc.apply(Change::SetPagination(
            FRONT,
            DocketPagination {
                continuation_format: Some(FRONT),
                ..p
            }
        )),
        Err(Refusal::WrongKind(FRONT))
    );
    Ok(())
}
