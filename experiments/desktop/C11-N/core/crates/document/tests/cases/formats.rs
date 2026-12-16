//! Document 9a format sharing, exclusion, Undo and original retention.

use super::pages::{docket, done, id, length, page, start};
use verity_document::{
    Broken, Change, Direction, Document, Identity, Outcome, Own, PageFormat, Refusal, ReplayError,
    Row, Write,
};

pub(super) fn border(value: i64) -> Result<PageFormat, String> {
    Ok(PageFormat {
        border_width: length(value)?,
    })
}

pub(super) fn imported() -> Result<Document, String> {
    let (mut document, _) = done(&start()?, Change::AddDocket(docket("Notes"), 1))?;
    for (owner, place) in [(1, 0), (1, 1), (3, 0), (3, 1)] {
        document = done(&document, Change::AddPage(id(owner)?, place, page()?))?.0;
    }
    document = done(&document, Change::AddAsset([77; 32], "Master sheet".into()))?.0;
    document = done(&document, Change::ImportFormat(id(8)?, border(2)?))?.0;
    Ok(done(
        &document,
        Change::LinkFormat(document.pages().collect(), Some(id(10)?)),
    )?
    .0)
}

fn widths(document: &Document) -> Result<Vec<i64>, String> {
    document
        .pages()
        .map(|page_facts| {
            document
                .page_definition(page_facts)
                .map_err(|error| format!("{error:?}"))?
                .map(|definition| definition.border_width.count())
                .ok_or_else(|| "unlinked page".to_owned())
        })
        .collect()
}

fn variation(document: &Document) -> Result<(Document, Vec<Write>), String> {
    let outcome = document
        .apply(Change::VaryFormat(
            id(10)?,
            vec![id(7)?, id(4)?, id(7)?],
            border(6)?,
        ))
        .map_err(|error| format!("{error:?}"))?;
    let Outcome::Done(varied, writes, reads) = outcome else {
        return Err("missing variation".into());
    };
    assert_eq!(reads, [id(10)?]);
    Ok((varied, writes))
}

#[test]
fn shared_edit_changes_one_working_definition_across_two_dockets() -> Result<(), String> {
    let before = imported()?;
    assert_eq!(
        before.dockets().map(Identity::value).collect::<Vec<_>>(),
        [1, 3]
    );
    assert_eq!(widths(&before)?, [2, 2, 2, 2]);
    let (after, writes) = done(&before, Change::SetFormat(id(10)?, border(3)?))?;
    assert!(
        matches!(writes.as_slice(), [Write::Own { id:target, earlier:Own::Format{..}, new:Own::Format{..} }] if *target == id(10)?)
    );
    assert_eq!(widths(&after)?, [3, 3, 3, 3]);
    assert_eq!(after.replay(&writes, Direction::Backward), Ok(before));
    Ok(())
}

#[test]
fn selected_variation_keeps_the_excluded_pages_and_undo_restores_links() -> Result<(), String> {
    let (shared, _) = done(&imported()?, Change::SetFormat(id(10)?, border(3)?))?;
    let (shared, _) = done(&shared, Change::HideOriginal(id(9)?, true))?;
    let (varied, writes) = variation(&shared)?;
    assert!(
        matches!(writes.as_slice(), [Write::Own { id:first, .. }, Write::Own { id:second, .. }, Write::Made(row)] if *first == id(4)? && *second == id(7)? && row.id == id(11)?)
    );
    assert_eq!(widths(&varied)?, [6, 3, 3, 6]);
    assert_eq!(
        varied.row(id(11)?).map(|row| &row.own),
        Some(&Own::Format {
            original: Some(id(9)?),
            definition: border(6)?
        })
    );
    let later = done(&varied, Change::SetFormat(id(10)?, border(5)?))?.0;
    assert_eq!(widths(&later)?, [6, 5, 5, 6]);
    let reopened = Document::open(varied.snapshot()).map_err(|finding| format!("{finding:?}"))?;
    let undone = reopened
        .replay(&writes, Direction::Backward)
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(undone.snapshot().rows, shared.snapshot().rows);
    assert_eq!(undone.snapshot().counter, 11);
    assert_eq!(widths(&undone)?, [3, 3, 3, 3]);
    assert_eq!(undone.replay(&writes, Direction::Forward), Ok(varied));
    Ok(())
}

#[test]
fn only_the_imported_references_asset_is_fixed_during_document_replay() -> Result<(), String> {
    let document = imported()?;
    let (document, _) = done(&document, Change::AddAsset([55; 32], String::new()))?;
    for (target, new) in [
        (
            9,
            Own::Original {
                asset: id(11)?,
                hidden: true,
            },
        ),
        (
            10,
            Own::Format {
                original: None,
                definition: border(4)?,
            },
        ),
        (
            8,
            Own::Asset {
                fingerprint: [3; 32],
                label: String::new(),
            },
        ),
    ] {
        let row = document
            .row(id(target)?)
            .ok_or("expected original or asset")?;
        let mut rebound = row.to_row();
        rebound.own = new.clone();
        for writes in [
            vec![Write::Own {
                id: row.id,
                earlier: row.own.clone(),
                new,
            }],
            vec![Write::Removed(row.to_row()), Write::Made(rebound.clone())],
        ] {
            check_binding(&document, &writes, &rebound)?;
        }
    }
    assert_eq!(
        document.apply(Change::AddAsset([77; 32], "New name".into())),
        Err(Refusal::BytesAlreadyHeld(id(8)?))
    );
    Ok(())
}

fn check_binding(document: &Document, writes: &[Write], rebound: &Row) -> Result<(), String> {
    let mut saved = document.snapshot();
    let target = saved
        .rows
        .iter_mut()
        .find(|row| row.id == rebound.id)
        .ok_or("target")?;
    target.clone_from(rebound);
    let changed = Document::open(saved).map_err(|error| format!("{error:?}"))?;
    let forward = document.replay(writes, Direction::Forward);
    let backward = changed.replay(writes, Direction::Backward);
    if matches!(rebound.own, Own::Original { .. }) {
        let refusal = Err(ReplayError::Refused(Refusal::DoesNotFit(rebound.id)));
        assert_eq!(forward, refusal);
        assert_eq!(backward, refusal);
        let missing = Row {
            id: id(92)?,
            ..rebound.clone()
        };
        let earlier_mismatch = Err(ReplayError::Refused(Refusal::DoesNotFit(missing.id)));
        let mut forward_group = vec![Write::Removed(missing.clone())];
        forward_group.extend_from_slice(writes);
        let mut backward_group = writes.to_vec();
        backward_group.push(Write::Made(missing));
        assert_eq!(
            document.replay(&forward_group, Direction::Forward),
            earlier_mismatch
        );
        assert_eq!(
            changed.replay(&backward_group, Direction::Backward),
            earlier_mismatch
        );
    } else {
        assert_eq!(forward, Ok(changed));
        assert_eq!(backward, Ok(document.clone()));
    }
    Ok(())
}

#[test]
fn relinking_checks_the_whole_selection_and_supports_native_formats() -> Result<(), String> {
    let (document, _) = done(&imported()?, Change::MakeFormat(border(9)?))?;
    let (document, _) = done(&document, Change::LinkFormat(vec![id(7)?], Some(id(11)?)))?;
    let prior = document.snapshot();
    assert_eq!(
        document.apply(Change::VaryFormat(
            id(10)?,
            vec![id(4)?, id(7)?],
            border(6)?
        )),
        Err(Refusal::FormatNotUsed(id(7)?))
    );
    assert_eq!(
        document.apply(Change::LinkFormat(vec![id(4)?], Some(id(9)?))),
        Err(Refusal::WrongKind(id(9)?))
    );
    assert_eq!(
        document.apply(Change::SetFormat(id(10)?, border(-1)?)),
        Err(Refusal::FormatOutOfRange(Some(id(10)?)))
    );
    assert_eq!(
        document.apply(Change::VaryFormat(id(10)?, vec![], border(6)?)),
        Ok(Outcome::NothingToDo)
    );
    assert_eq!(document.snapshot(), prior);
    let (detached, writes) = done(&document, Change::LinkFormat(vec![id(7)?], None))?;
    assert_eq!(detached.page_definition(id(7)?), Ok(None));
    assert_eq!(detached.replay(&writes, Direction::Backward), Ok(document));
    Ok(())
}

#[test]
fn reopen_reports_a_missing_original_and_a_wrong_working_link() -> Result<(), String> {
    let mut saved = imported()?.snapshot();
    saved.rows.retain(|row| row.id.value() != 9);
    let page = saved
        .rows
        .iter_mut()
        .find(|row| row.id.value() == 4)
        .ok_or("page")?;
    let Own::Page(page_facts) = &mut page.own else {
        return Err("not a page".into());
    };
    page_facts.working = Some(id(8)?);
    let findings = Document::open(saved).err().ok_or("accepted broken links")?;
    assert_eq!(
        findings
            .iter()
            .map(|finding| (finding.kind, finding.things.clone()))
            .collect::<Vec<_>>(),
        [
            (Broken::PointsToNothing, vec![id(10)?]),
            (Broken::PointsToWrongKind, vec![id(4)?, id(8)?])
        ]
    );
    Ok(())
}

#[test]
fn two_imports_can_share_one_asset_but_duplicate_asset_rows_are_reported() -> Result<(), String> {
    let original = imported()?;
    let (again, _) = done(&original, Change::ImportFormat(id(8)?, border(0)?))?;
    assert_eq!(
        again.row(id(11)?).map(|row| &row.own),
        Some(&Own::Original {
            asset: id(8)?,
            hidden: false
        })
    );
    assert_eq!(
        again.row(id(12)?).map(|row| &row.own),
        Some(&Own::Format {
            original: Some(id(11)?),
            definition: border(0)?
        })
    );
    let mut saved = again.snapshot();
    let mut duplicate = again.row(id(8)?).ok_or("missing asset")?.to_row();
    duplicate.id = id(13)?;
    saved.counter = 13;
    saved.rows.push(duplicate);
    let faults = Document::open(saved)
        .err()
        .ok_or("accepted two asset identities for one fingerprint")?;
    assert_eq!(faults.len(), 1);
    let finding = faults.first().ok_or("missing diagnostic")?;
    assert_eq!(
        (finding.kind, &finding.things),
        (Broken::BytesAlreadyHeld, &vec![id(8)?, id(13)?])
    );
    assert_eq!(widths(&again)?, [2, 2, 2, 2]);
    Ok(())
}

#[test]
fn same_asset_row_is_not_two_asset_identities() -> Result<(), String> {
    let document = imported()?;
    let mut saved = document.snapshot();
    let asset = document.row(id(8)?).ok_or("missing asset")?;
    saved.rows.push(asset.to_row());
    let mut duplicate = asset.to_row();
    duplicate.id = id(11)?;
    saved.counter = 11;
    saved.rows.push(duplicate);
    saved.rows.sort_by_key(|row| row.id);
    let findings = Document::open(saved)
        .err()
        .ok_or("accepted duplicate assets")?;
    let actual: Vec<_> = findings
        .into_iter()
        .map(|finding| (finding.kind.name(), finding.things))
        .collect();
    assert_eq!(
        actual,
        [
            ("identity_twice", vec![id(8)?]),
            ("bytes_already_held", vec![id(8)?, id(11)?])
        ]
    );
    Ok(())
}

#[test]
fn format_targets_follow_refusal_order() -> Result<(), String> {
    let document = imported()?;
    for (working, pages, expected) in [
        (9, vec![id(4)?, id(45)?], Refusal::NoSuchThing(id(45)?)),
        (10, vec![id(45)?, id(2)?], Refusal::NoSuchThing(id(45)?)),
        (55, vec![id(45)?], Refusal::NoSuchThing(id(45)?)),
        (9, vec![id(2)?], Refusal::WrongKind(id(2)?)),
        (10, vec![id(4)?, id(2)?], Refusal::WrongKind(id(2)?)),
    ] {
        let target = id(working)?;
        assert_eq!(
            document.apply(Change::LinkFormat(pages.clone(), Some(target))),
            Err(expected)
        );
        assert_eq!(
            document.apply(Change::VaryFormat(target, pages, border(-1)?)),
            Err(expected)
        );
    }
    Ok(())
}

#[test]
fn reciprocal_wrong_kind_links_report_one_ordered_pair() -> Result<(), String> {
    let document = imported()?;
    let mut saved = document.snapshot();
    for row in &mut saved.rows {
        if row.id == id(3)? {
            row.order.push(id(1)?);
        }
        if row.id == id(1)? {
            row.order.push(id(3)?);
        }
        if let Own::Page(page_facts) = &mut row.own {
            page_facts.working = Some(id(2)?);
        }
    }
    let found = Document::open(saved)
        .err()
        .ok_or("accepted incompatible links")?;
    let mut expected = vec![vec![id(1)?, id(3)?]];
    for page in document.pages() {
        expected.push(vec![id(2)?, page]);
    }
    assert!(
        found
            .iter()
            .all(|finding| finding.kind == Broken::PointsToWrongKind)
    );
    assert_eq!(
        found
            .into_iter()
            .map(|finding| finding.things)
            .collect::<Vec<_>>(),
        expected
    );
    Ok(())
}
