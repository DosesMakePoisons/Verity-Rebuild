//! Foundation author edits and reversible publication through the public Document interface.
//!
//! Used by: the Document builder cases.

use super::pages::{docket, done, id, length, page, start};
use verity_document::{
    Broken, Change, Direction, Document, Finding, Identity, Outcome, Own, PageFormat, Refusal,
    ReplayError, Row, Write,
};

#[test]
fn project_changes_preserve_the_other_facts_and_every_spent_identity() -> Result<(), String> {
    let initial = start()?;
    let (spent, made) = done(&initial, Change::AddAsset([0; 32], "Held".into()))?;
    let old = spent
        .replay(&made, Direction::Backward)
        .map_err(|error| format!("{error:?}"))?;
    let entry = old.row(Identity::PROJECT).ok_or("project")?;
    let Own::Project(facts) = &entry.own else {
        return Err("project facts".into());
    };
    let text = "New\tfirst\nline";
    let mut title = facts.clone();
    title.title = text.into();
    let mut author = facts.clone();
    author.author = text.into();
    let mut language = facts.clone();
    language.language = "zh-Hant".into();
    for (edit, expected) in [
        (Change::SetTitle(text.into()), title),
        (Change::SetAuthor(text.into()), author),
        (Change::SetLanguage("zh-Hant".into()), language),
    ] {
        let (changed, writes) = done(&old, edit.clone())?;
        assert_eq!(
            writes,
            [Write::Own {
                id: entry.id,
                earlier: entry.own.clone(),
                new: Own::Project(expected)
            }]
        );
        assert_eq!(changed.snapshot().counter, 3);
        assert_eq!(changed.apply(edit), Ok(Outcome::NothingToDo));
        assert_eq!(
            changed.replay(&writes, Direction::Backward),
            Ok(old.clone())
        );
        assert_eq!(old.replay(&writes, Direction::Forward), Ok(changed));
    }
    for set in [Change::SetTitle, Change::SetAuthor] {
        assert!(old.apply(set("界".repeat(4000))).is_ok());
        assert_eq!(
            old.apply(set(format!("\0{}", "界".repeat(4000)))),
            Err(Refusal::LimitPassed("plain_text"))
        );
        assert_eq!(
            old.apply(set("\0".into())),
            Err(Refusal::CharacterNotAllowed(Some(entry.id)))
        );
    }
    assert_eq!(
        old.apply(Change::SetLanguage("bad tag".into())),
        Err(Refusal::FormatOutOfRange(Some(entry.id)))
    );
    Ok(())
}

#[test]
fn nonempty_variation_checks_capacity_then_width_then_lowest_mismatching_page() -> Result<(), String>
{
    let format = PageFormat {
        border_width: length(2)?,
    };
    let bad = PageFormat {
        border_width: length(-1)?,
    };
    let (document, _) = done(&start()?, Change::MakeFormat(format))?;
    let (document, _) = done(&document, Change::AddPage(id(1)?, 0, page()?))?;
    let (document, _) = done(&document, Change::AddPage(id(1)?, 1, page()?))?;
    let selection = vec![id(5)?, id(4)?, id(5)?];
    let working = id(3)?;
    let vary = |pages, definition| Change::VaryFormat(working, pages, definition);
    assert_eq!(
        document.apply(vary(selection.clone(), format)),
        Err(Refusal::FormatNotUsed(id(4)?))
    );
    assert_eq!(
        document.apply(vary(selection.clone(), bad)),
        Err(Refusal::FormatOutOfRange(None))
    );
    let mut saved = document.snapshot();
    saved.counter = super::LAST;
    let full = Document::open(saved).map_err(|error| format!("{error:?}"))?;
    assert_eq!(
        full.apply(vary(selection, bad)),
        Err(Refusal::IdentitiesUsedUp)
    );
    assert_eq!(
        full.apply(vary(vec![id(0)?], bad)),
        Err(Refusal::WrongKind(id(0)?))
    );
    assert_eq!(
        full.apply(vary(vec![id(44)?], bad)),
        Err(Refusal::NoSuchThing(id(44)?))
    );
    assert_eq!(
        full.apply(vary(vec![], bad)),
        Err(Refusal::FormatOutOfRange(None))
    );
    assert_eq!(full.apply(vary(vec![], format)), Ok(Outcome::NothingToDo));
    assert_eq!(
        full.apply(Change::VaryFormat(id(1)?, vec![], bad)),
        Err(Refusal::WrongKind(id(1)?))
    );
    Ok(())
}

#[test]
fn destinations_name_the_owner_and_allow_first_and_last_places() -> Result<(), String> {
    let project = Identity::PROJECT;
    let main = Identity::STARTING_DOCKET;
    let (document, _) = done(&start()?, Change::AddDocket(docket("Ends"), 0))?;
    let (document, _) = done(&document, Change::AddPage(main, 0, page()?))?;
    let (document, _) = done(&document, Change::AddPage(main, 1, page()?))?;
    for (edit, owner) in [
        (Change::AddDocket(docket("Other"), 3), project),
        (Change::MoveDocket(main, 2), project),
        (Change::AddPage(main, 3, page()?), main),
        (Change::MovePage(id(4)?, 2), main),
    ] {
        assert_eq!(document.apply(edit), Err(Refusal::PlaceOutOfRange(owner)));
    }
    let (moved, _) = done(&document, Change::MovePage(id(4)?, 1))?;
    assert_eq!(moved.pages().collect::<Vec<_>>(), [id(5)?, id(4)?]);
    assert_eq!(done(&moved, Change::MovePage(id(4)?, 0))?.0, document);
    let (moved, _) = done(&document, Change::MoveDocket(main, 0))?;
    assert_eq!(done(&moved, Change::MoveDocket(main, 1))?.0, document);
    Ok(())
}

#[test]
fn named_mismatches_report_the_first_write_in_each_direction() -> Result<(), String> {
    let document = start()?;
    let before = document.snapshot();
    let row = document.row(id(1)?).ok_or("docket")?.to_row();
    let absent = Row {
        id: id(16)?,
        ..row.clone()
    };
    let changed = Own::Docket(docket("New docket"));
    let wrong = Write::Own {
        id: row.id,
        earlier: changed.clone(),
        new: changed,
    };
    let wrong_list = Write::List {
        id: id(0)?,
        list: 1,
        place: usize::MAX,
        earlier: vec![],
        new: vec![],
    };
    for (write, direction, target) in [
        (Write::Made(row.clone()), Direction::Forward, row.id),
        (Write::Removed(row.clone()), Direction::Backward, row.id),
        (
            Write::Removed(absent.clone()),
            Direction::Forward,
            absent.id,
        ),
        (Write::Made(absent.clone()), Direction::Backward, absent.id),
        (wrong.clone(), Direction::Forward, row.id),
        (wrong, Direction::Backward, row.id),
        (wrong_list.clone(), Direction::Forward, id(0)?),
        (wrong_list, Direction::Backward, id(0)?),
    ] {
        let other = Write::List {
            id: id(2)?,
            list: 3,
            place: 0,
            earlier: vec![],
            new: vec![],
        };
        let prefix = Row {
            id: id(22)?,
            ..row.clone()
        };
        let group = match direction {
            Direction::Forward => vec![Write::Made(prefix), write, other],
            Direction::Backward => vec![other, write, Write::Removed(prefix)],
        };
        assert_eq!(
            document.replay(&group, direction),
            Err(ReplayError::Refused(Refusal::DoesNotFit(target)))
        );
        assert_eq!(document.snapshot(), before);
        assert_eq!(Refusal::DoesNotFit(target).thing(), Some(target));
    }
    Ok(())
}

#[test]
fn fingerprint_replacement_is_checked_for_final_collisions() -> Result<(), String> {
    let (document, _) = done(&start()?, Change::AddAsset([1; 32], "One".into()))?;
    let (document, _) = done(&document, Change::AddAsset([2; 32], "Two".into()))?;
    let source = document.row(id(3)?).ok_or("first asset")?;
    let collision = Write::Own {
        id: source.id,
        earlier: source.own.clone(),
        new: Own::Asset {
            fingerprint: [2; 32],
            label: "One".into(),
        },
    };
    assert_eq!(
        document.replay(&[collision], Direction::Forward),
        Err(ReplayError::Broken(vec![Finding {
            part: "document",
            kind: Broken::BytesAlreadyHeld,
            things: vec![id(3)?, id(4)?]
        }]))
    );
    Ok(())
}
