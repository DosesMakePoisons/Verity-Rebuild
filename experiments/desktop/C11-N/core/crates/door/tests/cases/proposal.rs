//! Menu recognition stands in for a host offering groups of document commands.
//! Used by: proposal selection tests, with no OCR or publication.
use super::{
    Check, DraftError, Edit, Facts, Identity, Question, ReadError, Refusal, docket, fixture,
    format, id, ok, open, page, project,
};
use verity_document::Change;
use verity_door::{Choice, Group, Input, Proposal, Replay, ReviewError as Error};

fn choice(label: &str, through: usize, requires: &[usize]) -> Choice {
    Choice {
        label: label.into(),
        through,
        requires: requires.to_vec(),
    }
}

fn menu() -> Result<Proposal, String> {
    let mut group = ok(Group::new(project()?))?;
    group.use_outside(b"photo");
    group.use_outside(b"regions");
    menu_on(group)
}

pub(super) fn menu_on(group: Group) -> Result<Proposal, String> {
    let group = ok(group.apply(Edit::MakeFormat(format()?)))?;
    let group = ok(group.apply(Edit::AddDocket(docket("Soups"), 1)))?;
    let soups = ok(group.draft().made(2, 1))?;
    let group = ok(group.apply(Edit::AddPage(&soups, 0, page()?)))?;
    let group = ok(group.apply(Edit::MakeFormat(format()?)))?;
    let pages = [ok(group.draft().made(3, 1))?];
    let style = ok(group.draft().made(4, 1))?;
    let group = ok(group.apply(Edit::LinkFormat(&pages, Some(&style))))?;
    let group = ok(group.apply(Edit::SetTitle("Soup menu".into())))?;
    ok(group.finish().propose(vec![
        choice("Unused border", 1, &[]),
        choice("Soups section and page", 3, &[]),
        choice("Shared border", 4, &[]),
        choice("Apply border", 5, &[]),
        choice("Name for soups", 6, &[2]),
    ]))
}

const PHOTO: &[&[u8]] = &[b"photo", b"regions"];

#[test]
fn skipping_an_earlier_creation_rebinds_both_sides_of_the_link() -> Check {
    let offer = menu()?;
    assert_eq!(offer.choices().len(), 5);
    assert_eq!(
        offer.choices().first(),
        Some(&choice("Unused border", 1, &[]))
    );
    let picked = ok(offer.select(None, PHOTO, &[false, true, true, true, false]))?;
    let draft = picked.draft();
    let now = draft.state();
    assert_eq!(now.done(), 4);
    assert_eq!(draft.ask(&now, Question::Title), Ok(Facts::Title("Menu")));
    assert_eq!(
        draft.ask(&now, Question::FormatUsers(&[id(5)?])),
        Ok(Facts::Users(vec![(id(4)?, id(5)?)]))
    );
    let full = ok(offer.select(None, PHOTO, &[true; 5]))?;
    assert_eq!(full.members(), offer.preview().members());
    assert_ne!(full.draft().state(), *offer.preview().state());
    assert_eq!(
        full.draft().ask(&now, Question::Title),
        Err(DraftError::DifferentState)
    );
    assert_eq!(full.finish().inputs(), offer.preview().inputs());
    let none = ok(offer.select(None, PHOTO, &[false; 5]))?;
    assert!(none.members().is_empty());
    assert_eq!(none.draft().state().done(), 0);
    Ok(())
}

#[test]
fn missing_numeric_and_semantic_dependencies_refuse_independently() -> Check {
    let offer = menu()?;
    assert_eq!(
        offer
            .select(None, PHOTO, &[true, false, true, true, false])
            .err(),
        Some(Error::MissingCreator {
            member: 5,
            item: id(5)?
        })
    );
    assert_eq!(
        offer
            .select(None, PHOTO, &[true, true, false, true, false])
            .err(),
        Some(Error::MissingCreator {
            member: 5,
            item: id(6)?
        })
    );
    assert_eq!(
        offer
            .select(None, PHOTO, &[false, false, false, false, true])
            .err(),
        Some(Error::MissingChoice {
            choice: 5,
            required: 2
        })
    );
    assert_eq!(
        offer.select(None, PHOTO, &[true; 4]).err(),
        Some(Error::SelectionLength)
    );
    assert_eq!(
        offer.select(None, PHOTO, &[true; 6]).err(),
        Some(Error::SelectionLength)
    );
    for other in [
        &[b"regions".as_slice(), b"photo"][..],
        &[b"photo"],
        &[b"photo", b"other"],
        &[b"photo", b"regions", b"more"],
    ] {
        assert_eq!(
            offer.select(None, other, &[false; 5]).err(),
            Some(Error::ChangedOutside)
        );
    }
    let (book, _) = open(&fixture("shared"))?;
    assert_eq!(
        offer.select(Some(&book), PHOTO, &[true; 5]).err(),
        Some(Error::WrongOpening)
    );
    Ok(())
}

#[test]
fn an_omitted_page_cannot_acquire_a_later_pages_numeric_identity() -> Check {
    let group = ok(Group::new(project()?))?;
    let first = ok(group.draft().original(Identity::STARTING_DOCKET))?;
    let group = ok(group.apply(Edit::AddPage(&first, 0, page()?)))?;
    let omitted = ok(group.draft().made(1, 1))?;
    let group = ok(group.apply(Edit::AddPage(&first, 0, page()?)))?;
    let group = ok(group.apply(Edit::DeletePage(&omitted)))?;
    let offer = ok(group.finish().propose(vec![
        choice("A", 1, &[]),
        choice("B", 2, &[]),
        choice("Delete A", 3, &[]),
    ]))?;
    assert_eq!(
        offer.select(None, &[], &[false, true, true]).err(),
        Some(Error::MissingCreator {
            member: 3,
            item: id(3)?
        })
    );
    let only_b = ok(offer.select(None, &[], &[false, true, false]))?;
    assert_eq!(
        only_b.draft().resolve(&ok(only_b.draft().made(1, 1))?),
        Ok(id(3)?)
    );
    Ok(())
}

#[test]
fn late_failure_reports_the_offered_position_and_allows_an_independent_retry() -> Check {
    let group = ok(Group::new(project()?))?;
    let first = ok(group.draft().original(Identity::STARTING_DOCKET))?;
    let group = ok(group.apply(Edit::AddPage(&first, 0, page()?)))?;
    let group = ok(group.apply(Edit::SetAuthor("Anne".into())))?;
    let group = ok(group.apply(Edit::AddPage(&first, 1, page()?)))?;
    let offer = ok(group
        .finish()
        .propose(vec![choice("First", 1, &[]), choice("Rest", 3, &[])]))?;
    assert_eq!(
        offer.select(None, &[], &[false, true]).err(),
        Some(Error::Member {
            number: 3,
            offered_item: Some(Identity::STARTING_DOCKET),
            cause: DraftError::Document(Refusal::PlaceOutOfRange(Identity::STARTING_DOCKET))
        })
    );
    let full = ok(offer.select(None, &[], &[true, true]))?;
    assert_eq!(full.members(), offer.preview().members());
    Ok(())
}

#[test]
fn choices_partition_all_members_and_can_require_only_earlier_choices() -> Check {
    let preview = || {
        let group = ok(Group::new(project()?))?;
        let group = ok(group.apply(Edit::SetTitle("Menu".into())))?;
        Ok::<_, String>(ok(group.apply(Edit::SetAuthor("Ada".into())))?.finish())
    };
    for bad in [
        vec![],
        vec![choice("Empty", 0, &[]), choice("Rest", 2, &[])],
        vec![choice("Short", 1, &[])],
        vec![choice("Long", 3, &[])],
        vec![choice("A", 2, &[]), choice("B", 2, &[])],
        vec![
            choice("A", 2, &[]),
            choice("B", 1, &[]),
            choice("C", 2, &[]),
        ],
        vec![choice("A", 1, &[]), choice("B", 2, &[0])],
        vec![choice("A", 1, &[]), choice("B", 2, &[2])],
        vec![choice("A", 1, &[2]), choice("B", 2, &[])],
    ] {
        assert_eq!(preview()?.propose(bad).err(), Some(Error::InvalidChoices));
    }
    let offer = ok(preview()?.propose(vec![choice("A", 1, &[]), choice("B", 2, &[1])]))?;
    assert_eq!(
        offer.select(None, &[], &[false, true]).err(),
        Some(Error::MissingChoice {
            choice: 2,
            required: 1
        })
    );
    assert_eq!(
        ok(offer.select(None, &[], &[true, true]))?.members().len(),
        2
    );
    Ok(())
}

#[test]
fn saved_import_rebinds_each_result_and_checks_the_decision_and_current_report() -> Check {
    let path = fixture("shared");
    let (book, base) = open(&path)?;
    let mut decision = ok(book.decision(base))?;
    ok(decision.use_answer(&ok(book.ask(base, Replay::Complete, Question::Title))?))?;
    let mut group = ok(book.group(decision))?;
    group.use_outside(b"photo");
    let asset = ok(group.draft().original(id(6)?))?;
    let pages = [ok(group.draft().original(id(4)?))?];
    let group = ok(group.apply(Edit::MakeFormat(format()?)))?;
    let group = ok(group.apply(Edit::ImportFormat(&asset, format()?)))?;
    let original = ok(group.draft().made(2, 1))?;
    let working = ok(group.draft().made(2, 2))?;
    let group = ok(group.apply(Edit::HideOriginal(&original, true)))?;
    let group = ok(group.apply(Edit::LinkFormat(&pages, Some(&working))))?;
    let offer = ok(group
        .finish()
        .propose(vec![choice("Optional", 1, &[]), choice("Import", 4, &[])]))?;
    let review = |capture| offer.select(capture, &[b"photo"], &[false, true]);
    assert_eq!(review(None).err(), Some(Error::WrongOpening));
    let (stale, _) = open(&fixture("reordered"))?;
    assert_eq!(
        review(Some(&stale)).err(),
        Some(Error::Base(ReadError::DifferentRevision))
    );
    let (other, _) = open(&path)?;
    let indexed = other.with_page_links();
    let selected = ok(review(Some(&indexed)))?.finish();
    assert_eq!(
        selected.inputs(),
        &[
            Input::Title,
            Input::Outside(verity_record::fingerprint(b"photo"))
        ]
    );
    let [_, hide, link] = selected.members() else {
        return Err("selection".into());
    };
    assert_eq!(hide.command(), &Change::HideOriginal(id(25)?, true));
    assert_eq!(
        link.command(),
        &Change::LinkFormat(vec![id(4)?], Some(id(26)?))
    );
    let mut bytes = ok(std::fs::read(&path))?;
    *bytes.first_mut().ok_or("header")? = 0;
    let tmp = std::env::temp_dir().join(format!("door-review-{}.bin", std::process::id()));
    let mut file = ok(std::fs::File::create_new(&tmp))?;
    ok(std::io::Write::write_all(&mut file, &bytes))?;
    drop(file);
    let result = open(&tmp);
    ok(std::fs::remove_file(tmp))?;
    let (recovered, same) = result?;
    assert_eq!(same, base);
    assert_eq!(review(Some(&recovered)).err(), Some(Error::ChangedReport));
    let earlier = ok(book.decision(base))?;
    let fresh = ok(recovered.group(earlier))?.finish();
    assert_ne!(book.report(), recovered.report());
    assert_eq!(fresh.report(), Some(recovered.report()));
    Ok(())
}

// Every pick mask has an expected result independent of the replay implementation.
#[test]
fn every_menu_selection_preserves_the_expected_subjects() -> Check {
    let offer = menu()?;
    let mut accepted = 0_usize;
    for mask in 0_u8..32 {
        let picks = [1, 2, 4, 8, 16].map(|bit| mask & bit != 0);
        let [border, soups, shared, link, name] = picks;
        let result = offer.select(None, PHOTO, &picks);
        let item = if soups { id(6)? } else { id(5)? };
        if link && (!soups || !shared) {
            assert_eq!(
                result.err(),
                Some(Error::MissingCreator { member: 5, item })
            );
            continue;
        }
        if name && !soups {
            assert_eq!(
                result.err(),
                Some(Error::MissingChoice {
                    choice: 5,
                    required: 2
                })
            );
            continue;
        }
        let group = ok(result)?;
        accepted = accepted.saturating_add(1);
        let draft = group.draft();
        let now = draft.state();
        let title = if name { "Soup menu" } else { "Menu" };
        assert_eq!(draft.ask(&now, Question::Title), Ok(Facts::Title(title)));
        assert_eq!(
            now.done(),
            [border, soups, soups, shared, link, name]
                .into_iter()
                .filter(|yes| *yes)
                .count()
        );
        check_menu_links(draft, picks)?;
    }
    assert_eq!(accepted, 16);
    Ok(())
}

fn check_menu_links(draft: &super::Draft, picks: [bool; 5]) -> Check {
    let [border, soups, shared, link, _] = picks;
    let now = draft.state();
    let first = if border { 4_u64 } else { 3 };
    if border {
        assert_eq!(
            draft.ask(&now, Question::CountFormatUsers(&[id(3)?])),
            Ok(Facts::UserCount(0))
        );
    }
    if soups {
        let p = id(first.saturating_add(1))?;
        let place = verity_document::PagePlace {
            docket: id(first)?,
            position: 0,
        };
        assert_eq!(
            draft.ask(&now, Question::Locate(&[p])),
            Ok(Facts::Places(vec![(p, place)]))
        );
    }
    if shared {
        let style = id(if soups {
            first.saturating_add(2)
        } else {
            first
        })?;
        let expected = if link {
            vec![(id(first.saturating_add(1))?, style)]
        } else {
            vec![]
        };
        assert_eq!(
            draft.ask(&now, Question::FormatUsers(&[style])),
            Ok(Facts::Users(expected))
        );
    }
    Ok(())
}

#[test]
fn position_failure_names_the_offered_docket_even_if_an_omitted_format_had_its_new_id() -> Check {
    let group = ok(Group::new(project()?))?;
    let group = ok(group.apply(Edit::MakeFormat(format()?)))?;
    let group = ok(group.apply(Edit::AddDocket(docket("Soups"), 1)))?;
    let soups = ok(group.draft().made(2, 1))?;
    let group = ok(group.apply(Edit::AddPage(&soups, 0, page()?)))?;
    let group = ok(group.apply(Edit::AddPage(&soups, 1, page()?)))?;
    let offer = ok(group.finish().propose(vec![
        choice("Format", 1, &[]),
        choice("Soups", 2, &[]),
        choice("First page", 3, &[]),
        choice("Second page", 4, &[]),
    ]))?;
    for (take_format, actual) in [(false, 3), (true, 4)] {
        assert_eq!(
            offer
                .select(None, &[], &[take_format, true, false, true])
                .err(),
            Some(Error::Member {
                number: 4,
                offered_item: Some(id(4)?),
                cause: DraftError::Document(Refusal::PlaceOutOfRange(id(actual)?))
            })
        );
    }
    Ok(())
}
