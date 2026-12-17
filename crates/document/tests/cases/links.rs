//! Compare derived answers with the authoritative orders and links through retained revisions.
//! Used by: the Document cases.

use super::formats::{border, imported};
use super::pages::{docket, id, length, page};
use verity_document::{
    Change, Direction, Identity, Outcome, Own, PageLinks, PagePlace, PageSource, Refusal, Write,
};

fn check(view: &PageLinks) -> Result<(), String> {
    let document = view.document();
    let rows = document.snapshot().rows;
    for docket in document.dockets() {
        let owner = document.row(docket).ok_or("missing docket")?;
        for (position, page) in owner.order().enumerate() {
            let place = PagePlace { docket, position };
            assert_eq!(document.page_place(page), Ok(place));
            assert_eq!(view.page_place(page), Ok(place));
        }
    }
    for row in rows {
        match row.own {
            Own::Format { .. } => check_format(view, row.id)?,
            Own::Asset { .. } => {
                let expected = document
                    .pages()
                    .filter_map(|page| document.page_source(page).transpose())
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|error| format!("{error:?}"))?;
                let paths = expected
                    .into_iter()
                    .filter(|path| path.asset == row.id)
                    .collect();
                assert_eq!(view.asset_sources(row.id), Ok(paths));
            }
            Own::Docket(_)
            | Own::Project(_)
            | Own::Page(_)
            | Own::Original { .. }
            | Own::Story(_)
            | Own::Paragraph(_)
            | Own::Frame(_)
            | Own::Style(_) => {}
        }
    }
    Ok(())
}

fn check_format(view: &PageLinks, format: Identity) -> Result<(), String> {
    let document = view.document();
    let mut expected = Vec::new();
    for owner in document.dockets() {
        let users: Vec<_> = document
            .row(owner)
            .ok_or("missing owner")?
            .order()
            .filter(|&page| document.page_format(page) == Ok(Some(format)))
            .collect();
        assert_eq!(view.format_users_in(owner, format), Ok(users.as_slice()));
        expected.extend(users);
    }
    assert_eq!(view.format_users(format), Ok(expected));
    Ok(())
}

fn transition(before: &PageLinks, change: Change) -> Result<PageLinks, String> {
    let Outcome::Done(document, writes, reads) = before
        .document()
        .apply(change.clone())
        .map_err(|e| format!("{e:?}"))?
    else {
        return Err("expected change".into());
    };
    let Outcome::Done(next, actual, actual_reads) =
        before.apply(change).map_err(|e| format!("{e:?}"))?
    else {
        return Err("missing edit".into());
    };
    assert_eq!(actual, writes);
    assert_eq!(actual_reads, reads);
    assert_eq!(next.document(), &document);
    let undo = next
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    let redo = undo
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        undo.document().snapshot().rows,
        before.document().snapshot().rows
    );
    assert_eq!(redo.document(), &document);
    for view in [before, &next, &undo, &redo] {
        check(view)?;
    }
    Ok(next)
}

#[test]
fn selected_places_never_change_the_command() -> Result<(), String> {
    let document = imported()?;
    let mut hints = vec![None];
    for owner in [0, 1, 3, 4, 100] {
        for position in [0, 1, 2, usize::MAX] {
            hints.push(Some(PagePlace {
                docket: id(owner)?,
                position,
            }));
        }
    }
    for value in [1, 4, 5, 6, 7, 100] {
        let target = id(value)?;
        for command in [
            Change::DeletePage(target),
            Change::MovePage(target, 0),
            Change::MovePage(target, 1),
            Change::MovePage(target, 2),
            Change::MovePage(target, usize::MAX),
        ] {
            let expected = document.apply(command.clone());
            assert!(
                hints
                    .iter()
                    .all(|&hint| document.apply_at(command.clone(), hint) == expected)
            );
        }
    }
    Ok(())
}

#[test]
fn inverse_lists_track_author_order_membership_and_replay() -> Result<(), String> {
    let mut view = PageLinks::new(imported()?);
    for change in [
        Change::MoveDocket(id(3)?, 0),
        Change::MovePage(id(6)?, 1),
        Change::DeletePage(id(4)?),
        Change::AddPage(id(3)?, 1, page()?),
        Change::AddDocket(docket("Extra"), 1),
        Change::DeleteDocket(id(12)?),
        Change::MakeFormat(border(6)?),
        Change::LinkFormat(vec![id(11)?], Some(id(13)?)),
        Change::LinkFormat(vec![id(5)?, id(6)?, id(7)?], None),
    ] {
        view = transition(&view, change)?;
    }
    assert_eq!(view.document().page_source(id(11)?), Ok(None));
    assert_eq!(view.document().page_source(id(7)?), Ok(None));
    assert_eq!(view.format_users(id(10)?), Ok(vec![]));
    assert_eq!(view.asset_sources(id(8)?), Ok(vec![]));
    assert_eq!(
        view.format_users_in(id(12)?, id(10)?),
        Err(Refusal::NoSuchThing(id(12)?))
    );
    assert_eq!(view.page_place(id(4)?), Err(Refusal::NoSuchThing(id(4)?)));
    let rebuilt = PageLinks::new(view.into_document());
    check(&rebuilt)
}

fn kept_users(before: &PageLinks, after: &PageLinks, owner: u64) -> Result<bool, String> {
    let pages = |view: &PageLinks| {
        view.format_users_in(id(owner)?, id(10)?)
            .map(<[Identity]>::as_ptr)
            .map_err(|error| format!("{error:?}"))
    };
    Ok(pages(before)? == pages(after)?)
}

#[test]
fn equal_variations_separate_live_users_from_import_history() -> Result<(), String> {
    let base = PageLinks::new(imported()?);
    let varied = transition(&base, Change::VaryFormat(id(10)?, vec![id(4)?], border(2)?))?;
    assert!(kept_users(&base, &varied, 3)?);
    assert!(!kept_users(&base, &varied, 1)?);
    assert_eq!(
        varied.document().page_definition(id(4)?),
        base.document().page_definition(id(4)?)
    );
    let hidden = transition(&varied, Change::HideOriginal(id(9)?, true))?;
    let final_view = transition(&hidden, Change::SetFormat(id(10)?, border(7)?))?;
    for owner in [1, 3] {
        assert!(kept_users(&varied, &final_view, owner)?);
    }
    assert_eq!(
        final_view.document().page_definition(id(4)?),
        Ok(Some(border(2)?))
    );
    assert_eq!(
        final_view.document().page_definition(id(5)?),
        Ok(Some(border(7)?))
    );
    let path = PageSource {
        page: id(4)?,
        format: id(11)?,
        original: id(9)?,
        asset: id(8)?,
    };
    assert_eq!(final_view.document().page_source(id(4)?), Ok(Some(path)));
    let paths = final_view
        .asset_sources(id(8)?)
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(paths.first(), Some(&path));
    assert_eq!(paths.len(), 4);
    assert_eq!(
        base.format_users(id(10)?),
        Ok(vec![id(4)?, id(5)?, id(6)?, id(7)?])
    );
    Ok(())
}

#[test]
fn a_replaced_page_can_change_its_link_without_changing_its_position() -> Result<(), String> {
    let view = PageLinks::new(imported()?);
    let row = view.document().row(id(5)?).ok_or("page missing")?.to_row();
    let mut replacement = row.clone();
    let Own::Page(facts) = &mut replacement.own else {
        return Err("wrong kind".into());
    };
    facts.working = None;
    let writes = [Write::Removed(row), Write::Made(replacement)];
    let next = view
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(next.format_users(id(10)?), Ok(vec![id(4)?, id(6)?, id(7)?]));
    check(&next)?;
    let back = next
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    check(&back)?;
    assert_eq!(back.document(), view.document());
    Ok(())
}

#[test]
fn membership_moves_between_dockets_and_size_only_edits_keep_the_right_lists() -> Result<(), String>
{
    let view = PageLinks::new(imported()?);
    let writes = [
        Write::List {
            id: id(1)?,
            list: 1,
            place: 0,
            earlier: vec![id(4)?],
            new: vec![],
        },
        Write::List {
            id: id(3)?,
            list: 1,
            place: 1,
            earlier: vec![],
            new: vec![id(4)?],
        },
    ];
    let moved = view
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        moved.page_place(id(4)?),
        Ok(PagePlace {
            docket: id(3)?,
            position: 1
        })
    );
    check(&moved)?;
    let old = moved.document().row(id(4)?).ok_or("page")?.own.clone();
    let mut new = old.clone();
    let Own::Page(facts) = &mut new else {
        return Err("page kind".into());
    };
    facts.size.width = length(7000)?;
    let resized = moved
        .replay(
            &[Write::Own {
                id: id(4)?,
                earlier: old,
                new,
            }],
            Direction::Forward,
        )
        .map_err(|e| format!("{e:?}"))?;
    assert!(kept_users(&moved, &resized, 3)?);
    check(&resized)?;
    let back = resized
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    check(&back)?;
    assert!(view.replay(&[], Direction::Forward).is_ok());
    Ok(())
}

#[test]
fn refusals_and_no_ops_preserve_the_paired_revision() -> Result<(), String> {
    let view = PageLinks::new(imported()?);
    for (target, error) in [
        (id(99)?, Refusal::NoSuchThing(id(99)?)),
        (id(1)?, Refusal::WrongKind(id(1)?)),
    ] {
        assert_eq!(view.page_place(target), Err(error));
        assert_eq!(view.format_users(target), Err(error));
        assert_eq!(view.asset_sources(target), Err(error));
        assert_eq!(view.document().page_source(target), Err(error));
        assert_eq!(view.apply(Change::DeletePage(target)).err(), Some(error));
    }
    assert_eq!(
        view.format_users_in(id(4)?, id(10)?),
        Err(Refusal::WrongKind(id(4)?))
    );
    assert!(matches!(
        view.apply(Change::MovePage(id(4)?, 0)),
        Ok(Outcome::NothingToDo)
    ));
    assert_eq!(
        view.apply(Change::MovePage(id(4)?, 2)).err(),
        Some(Refusal::PlaceOutOfRange(id(1)?))
    );
    let bad = [Write::List {
        id: id(3)?,
        list: 1,
        place: 0,
        earlier: vec![id(4)?],
        new: vec![],
    }];
    assert!(view.replay(&bad, Direction::Forward).is_err());
    check(&view)
}

#[test]
fn imported_source_is_resolved_on_the_current_revision() -> Result<(), String> {
    // Document may see an intermediate group state. Record checks the final import binding.
    let view = PageLinks::new(imported()?);
    let format = id(10)?;
    let earlier = view
        .document()
        .row(format)
        .ok_or("working format")?
        .own
        .clone();
    let mut new = earlier.clone();
    let Own::Format { original, .. } = &mut new else {
        return Err("working format".into());
    };
    *original = None;
    let writes = [Write::Own {
        id: format,
        earlier,
        new,
    }];
    let local = view
        .replay(&writes, Direction::Forward)
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(local.asset_sources(id(8)?), Ok(vec![]));
    assert_eq!(local.document().page_source(id(4)?), Ok(None));
    assert!(kept_users(&view, &local, 1)?);
    let back = local
        .replay(&writes, Direction::Backward)
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(back.asset_sources(id(8)?), view.asset_sources(id(8)?));
    assert_eq!(back.document(), view.document());
    Ok(())
}
