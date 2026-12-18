//! Private drafts, creation references and independent saved-state reads.
//! Used by: Door construction checks.

#[path = "builder.rs"]
mod builder;
#[path = "group.rs"]
mod group;
#[path = "proposal.rs"]
mod proposal;
#[path = "selected.rs"]
mod selected;

use super::{Check, fixture, id, open};
use verity_document::{
    Alignment, BaseStyle, DocketFacts, Facing, Formats, Identity, PageFormat, PagePlace, PageSize,
    ProjectFacts, ProjectStart, Refusal, Slant,
};
use verity_door::{
    Draft, DraftChange as Edit, DraftError, Facts, FailedMember, Question, ReadError, Replay,
};
use verity_numbers::length::Length;

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> Result<T, String> {
    result.map_err(|error| format!("{error:?}"))
}

fn length(n: i64) -> Result<Length, String> {
    ok(Length::new(n))
}

fn docket(name: &str) -> DocketFacts {
    DocketFacts {
        name: name.into(),
        pagination: verity_document::DocketPagination::legacy(Facing::Single, 1),
    }
}

fn project() -> Result<ProjectStart, String> {
    Ok(ProjectStart {
        project: ProjectFacts {
            title: "Menu".into(),
            author: "Ada".into(),
            language: "en".into(),
        },
        docket: docket("Food"),
        style: BaseStyle {
            name: "Base".into(),
            formats: Formats {
                family: "Text Serif".into(),
                size: length(508_000)?,
                weight: 400,
                slant: Slant::Upright,
                language: "en".into(),
                alignment: Alignment::Start,
                leading: length(609_600)?,
                start_indent: length(0)?,
                end_indent: length(0)?,
                first_indent: length(-7)?,
                space_before: length(3)?,
                space_after: length(4)?,
                hyphenation: true,
            },
        },
    })
}

fn page() -> Result<PageSize, String> {
    Ok(PageSize {
        width: length(30_240_000)?,
        height: length(42_768_000)?,
    })
}

fn format() -> Result<PageFormat, String> {
    Ok(PageFormat {
        border_width: length(7)?,
    })
}

#[test]
fn two_dockets_four_pages_and_a_shared_format_before_any_save() -> Check {
    let draft = ok(Draft::new(project()?))?;
    let empty = draft.state();
    assert_eq!(empty.base(), None);
    assert_eq!(empty.done(), 0);
    assert_eq!(draft.ask(&empty, Question::Title), Ok(Facts::Title("Menu")));
    let food = ok(draft.original(Identity::STARTING_DOCKET))?;
    let draft = ok(draft.apply(Edit::AddDocket(docket("Drinks"), 1)))?;
    let drinks = ok(draft.made(1, 1))?;
    let draft = ok(draft.apply(Edit::AddPage(&food, 0, page()?)))?;
    let draft = ok(draft.apply(Edit::AddPage(&food, 1, page()?)))?;
    let draft = ok(draft.apply(Edit::AddPage(&drinks, 0, page()?)))?;
    let draft = ok(draft.apply(Edit::AddPage(&drinks, 1, page()?)))?;
    let draft = ok(draft.apply(Edit::MakeFormat(format()?)))?;
    let style = ok(draft.made(6, 1))?;
    let linked = [
        ok(draft.made(2, 1))?,
        ok(draft.made(3, 1))?,
        ok(draft.made(5, 1))?,
    ];
    let subjects = [ok(draft.resolve(&style))?];
    let users = Question::FormatUsers(&subjects);
    assert_eq!(draft.ask(&draft.state(), users), Ok(Facts::Users(vec![])));
    let draft = ok(draft.apply(Edit::LinkFormat(&linked, Some(&style))))?;
    let previous = draft.state();
    let second = ok(draft.made(3, 1))?;
    let draft = ok(draft.apply(Edit::MovePage(&second, 0)))?;
    let now = draft.state();
    assert_ne!(now, previous);
    assert_eq!(now.done(), 8);
    assert_eq!(draft.ask(&previous, users), Err(DraftError::DifferentState));
    check_book(&draft)
}

fn check_book(draft: &Draft) -> Check {
    let now = draft.state();
    let subjects = [ok(draft.resolve(&ok(draft.made(6, 1))?))?];
    let users = Question::FormatUsers(&subjects);
    assert_eq!(now.done(), 8);
    assert_eq!(
        draft.ask(&now, users),
        Ok(Facts::Users(vec![
            (id(5)?, id(8)?),
            (id(4)?, id(8)?),
            (id(7)?, id(8)?),
        ]))
    );
    assert_eq!(
        draft.ask(&now, Question::CountFormatUsers(&subjects)),
        Ok(Facts::UserCount(3))
    );
    let places = [(5, 1, 0), (4, 1, 1), (6, 3, 0), (7, 3, 1)]
        .into_iter()
        .map(|(p, d, position)| {
            Ok((
                id(p)?,
                PagePlace {
                    docket: id(d)?,
                    position,
                },
            ))
        })
        .collect::<Result<_, String>>()?;
    assert_eq!(
        draft.ask(&now, Question::Locate(&[id(4)?, id(5)?, id(6)?, id(7)?])),
        Ok(Facts::Places(places))
    );
    Ok(())
}

#[test]
fn abandoned_or_sibling_items_never_rebind_even_with_the_same_numeric_id() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let make = || ok(ok(capture.draft(base))?.apply(Edit::MakeFormat(format()?)));
    let first = make()?;
    let state = first.state();
    let old = ok(first.made(1, 1))?;
    let raw = ok(first.resolve(&old))?;
    drop(first);
    let second = make()?;
    let replacement = ok(second.made(1, 1))?;
    assert_eq!(second.resolve(&replacement), Ok(raw));
    assert_eq!(
        second.original(raw).err(),
        Some(DraftError::Document(Refusal::NoSuchThing(raw)))
    );
    assert_eq!(second.resolve(&old), Err(DraftError::ForeignItem));
    assert_ne!(second.state(), state);
    assert_eq!(
        second.ask(&state, Question::Title),
        Err(DraftError::DifferentState)
    );
    assert_eq!(
        second.apply(Edit::LinkFormat(&[], Some(&old))).err(),
        Some(FailedMember {
            number: 2,
            cause: DraftError::ForeignItem
        })
    );
    let third = make()?;
    let sibling = make()?;
    let page = ok(sibling.original(id(4)?))?;
    assert_eq!(
        third.apply(Edit::MovePage(&page, 0)).err(),
        Some(FailedMember {
            number: 2,
            cause: DraftError::ForeignItem
        })
    );
    Ok(())
}

#[test]
fn earlier_member_numbers_include_no_ops_and_one_import_has_two_results() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let draft = ok(capture.draft(base))?;
    assert_eq!(draft.state().base(), Some(base));
    for member in [0, 1, usize::MAX] {
        assert_eq!(draft.made(member, 1).err(), Some(DraftError::NotEarlier));
    }
    let asset = ok(draft.original(id(6)?))?;
    let draft = ok(draft.apply(Edit::ImportFormat(&asset, format()?)))?;
    let original = ok(draft.made(1, 1))?;
    let working = ok(draft.made(1, 2))?;
    assert_eq!(draft.resolve(&original), Ok(id(25)?));
    assert_eq!(draft.resolve(&working), Ok(id(26)?));
    for n in [0, 3, usize::MAX] {
        assert_eq!(draft.made(1, n).err(), Some(DraftError::NothingThere));
    }
    let page = ok(draft.original(id(4)?))?;
    let pages = std::slice::from_ref(&page);
    let draft = ok(draft.apply(Edit::LinkFormat(pages, Some(&working))))?;
    let linked = draft.state();
    let draft = ok(draft.apply(Edit::LinkFormat(pages, Some(&working))))?;
    assert_eq!(draft.state(), linked);
    assert_eq!(linked.done(), 2);
    let draft = ok(draft.apply(Edit::MakeFormat(format()?)))?;
    assert_eq!(draft.made(3, 1).err(), Some(DraftError::NothingThere));
    assert_eq!(draft.resolve(&ok(draft.made(4, 1))?), Ok(id(27)?));
    assert_eq!(
        draft.apply(Edit::LinkFormat(pages, Some(&original))).err(),
        Some(FailedMember {
            number: 5,
            cause: DraftError::Document(Refusal::WrongKind(id(25)?))
        })
    );
    Ok(())
}

#[test]
fn saved_readers_never_see_the_private_version() -> Check {
    let path = fixture("shared");
    let before = ok(std::fs::read(&path))?;
    let (capture, base) = open(&path)?;
    let capture = capture.with_page_links();
    let (_, stale) = open(&fixture("applied"))?;
    assert_eq!(
        capture.draft(stale).err(),
        Some(ReadError::DifferentRevision)
    );
    let (prefix, applied) = open(&fixture("after-edit"))?;
    assert_eq!(
        prefix.draft(applied).err(),
        Some(ReadError::IncompleteReplay)
    );
    let draft = ok(capture.draft(base))?;
    let page = ok(draft.original(id(18)?))?;
    let draft = ok(draft.apply(Edit::LinkFormat(std::slice::from_ref(&page), None)))?;
    let formats = [id(8)?];
    let count = Question::CountFormatUsers(&formats);
    assert_eq!(draft.ask(&draft.state(), count), Ok(Facts::UserCount(2)));
    assert_eq!(
        ok(capture.ask(base, Replay::Complete, count))?.facts(),
        &Facts::UserCount(3)
    );
    assert_eq!(
        draft.ask(&draft.state(), Question::Locate(&formats)),
        Err(DraftError::Document(Refusal::WrongKind(id(8)?)))
    );
    assert_eq!(
        draft.apply(Edit::MovePage(&page, 999)).err(),
        Some(FailedMember {
            number: 2,
            cause: DraftError::Document(Refusal::PlaceOutOfRange(id(9)?))
        })
    );
    assert_eq!(ok(std::fs::read(&path))?, before);
    let (reopened, revision) = open(&path)?;
    assert_eq!(revision, base);
    assert_eq!(
        ok(reopened.ask(base, Replay::Complete, count))?.facts(),
        &Facts::UserCount(3)
    );
    Ok(())
}

#[test]
fn new_draft_cannot_try_a_title_against_an_unrelated_saved_project() -> Check {
    let group = ok(verity_door::Group::new(project()?))?;
    let preview = ok(group.apply(Edit::SetTitle("New".into())))?.finish();
    assert!(matches!(
        preview.trial_title(&fixture("shared"), 1, None),
        Err(verity_door::TitleTrialError::Unsaved)
    ));
    Ok(())
}
