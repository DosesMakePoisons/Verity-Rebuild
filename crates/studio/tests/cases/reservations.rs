//! Reservation controls on captured Pages rows.
use super::story;
use PageEdit::{Assign, Keep, Release, Reserve, Unassign};
use verity_document::fixtures::{book, done};
use verity_document::{Change, Document, Identity, PageRole};
use verity_document::{Direction, Outcome, Refusal};
use verity_studio::pages::{Row, dockets::EditError, roles::PageEdit, rows};
use verity_studio::pagination::{Demand, Limits, allocate};
use verity_studio::pagination::{Pass, Session};
type Test<T = ()> = Result<T, String>;
const FRONT: Identity = Identity::STARTING_DOCKET;
const LIMITS: Limits = Limits {
    pages: 2,
    passes: 3,
};
fn id(n: u64) -> Test<Identity> {
    Identity::new(n).ok_or_else(|| "id".into())
}
fn setup() -> Test<(Document, Identity, Identity)> {
    let doc = book()?;
    let first = doc.pages().next().ok_or("page")?;
    let next = doc.pages().nth(1).ok_or("next")?;
    let doc = story::with_story(&doc, 101, &[first])?;
    let doc = story::with_story(&doc, 201, &[next])?;
    let doc = done(
        &doc,
        Change::SetPageRole(first, PageRole::Continuation { owner: id(101)? }),
    )?
    .0;
    Ok((doc, first, next))
}
#[test]
fn reserved_host_keeps_flow() -> Test {
    let (doc, page, _) = setup()?;
    let after = run(&doc, page, Reserve(Some("Contents".into())))?;
    assert_eq!(
        after.page_facts(page).map_err(Refusal::sentence)?.role,
        PageRole::Reserved {
            purpose: Some("Contents".into()),
            allowed_owner: Some(id(101)?)
        }
    );
    let view = visible(&after)?;
    let row = select(&view, page)?;
    for edit in [Unassign, Assign(id(201)?)] {
        assert_eq!(
            edit.apply(row, page, &after),
            Err(EditError::Refused(Refusal::PageOccupied(page)))
        );
    }
    assert!(Keep.apply(row, page, &after).is_err());
    let released = run(&after, page, Release)?;
    assert_eq!(
        released.page_facts(page).map_err(Refusal::sentence)?.role,
        PageRole::Authored
    );
    assert_eq!(
        released.check_page_deletion(page),
        Err(Refusal::PageOccupied(page))
    );
    let demand = Demand {
        owner: id(101)?,
        docket: FRONT,
        start: None,
        ends: &[1],
    };
    allocate(
        &after,
        demand,
        verity_document::DocketPagination::legacy(verity_document::Facing::Single, 1),
        LIMITS,
    )
    .map_err(|e| format!("{e:?}"))?;
    Ok(())
}

fn visible(doc: &Document) -> Test<Vec<Row<'_>>> {
    Ok(rows(doc, &std::collections::BTreeSet::new()).map_err(Refusal::sentence)?)
}
fn select<'a>(view: &'a [Row<'a>], page: Identity) -> Test<&'a Row<'a>> {
    view.iter().find(|row|matches!(row,Row::Spread{first,second,..} if first.id==page || second.is_some_and(|p|p.id==page))).ok_or_else(||"selection".into())
}
fn run(doc: &Document, page: Identity, edit: PageEdit) -> Test<Document> {
    let view = visible(doc)?;
    let row = select(&view, page)?;
    let Outcome::Done(after, writes, reads) =
        edit.apply(row, page, doc).map_err(|e| format!("{e:?}"))?
    else {
        return Err("missing change".into());
    };
    assert!(reads.is_empty());
    assert_eq!(writes.len(), 1);
    assert_eq!(Document::open(after.snapshot()), Ok(after.clone()));
    assert_eq!(after.replay(&writes, Direction::Backward), Ok(doc.clone()));
    assert_eq!(doc.replay(&writes, Direction::Forward), Ok(after.clone()));
    Ok(after)
}
#[test]
fn assignment_and_purpose_are_independent() -> Test {
    let (doc, _, _) = setup()?;
    let page = doc.pages().nth(2).ok_or("empty")?;
    let base = run(&doc, page, Reserve(None))?;
    let assigned = run(&base, page, Assign(id(101)?))?;
    let named = run(&assigned, page, Reserve(Some("Figures".into())))?;
    let other = run(&named, page, Assign(id(201)?))?;
    let view = visible(&other)?;
    let Row::Spread { first, .. } = select(&view, page)? else {
        return Err("spread".into());
    };
    assert_eq!(
        first.protection(),
        "Reserved page. Figures. Assigned to story #s201."
    );
    assert_eq!(
        other.check_page_deletion(page),
        Err(Refusal::PageProtected(page))
    );
    let free = run(&other, page, Unassign)?;
    assert_eq!(
        free.page_facts(page).map_err(Refusal::sentence)?.role,
        PageRole::Reserved {
            purpose: Some("Figures".into()),
            allowed_owner: None
        }
    );
    let released = run(&free, page, Release)?;
    assert_eq!(released, doc);
    Ok(())
}
#[test]
fn invalid_and_stale_choices_preserve_the_document() -> Test {
    let (doc, first, next) = setup()?;
    let page = doc.pages().nth(2).ok_or("empty")?;
    let before = visible(&doc)?;
    let old = select(&before, page)?;
    assert!(Assign(id(101)?).apply(old, page, &doc).is_err());
    assert_eq!(
        Reserve(None).apply(select(&before, next)?, next, &doc),
        Err(EditError::Refused(Refusal::PageOccupied(next)))
    );
    let base = run(&doc, page, Reserve(None))?;
    assert!(matches!(
        Release.apply(old, page, &base),
        Err(EditError::Unavailable(_))
    ));
    let view = visible(&base)?;
    let row = select(&view, page)?;
    let saved = base.snapshot();
    for refusal in [Refusal::WrongKind(first), Refusal::NoSuchThing(id(999)?)] {
        assert_eq!(
            Assign(refusal.thing().ok_or("id")?).apply(row, page, &base),
            Err(EditError::Refused(refusal))
        );
    }
    assert!(matches!(
        Reserve(Some(String::new())).apply(row, page, &base),
        Err(EditError::Refused(Refusal::LimitPassed("purpose")))
    ));
    assert_eq!(Unassign.apply(row, page, &base), Ok(Outcome::NothingToDo));
    assert!(Release.apply(row, first, &base).is_err());
    let moved = done(&base, Change::MovePage(page, 1))?.0;
    assert!(Release.apply(row, page, &moved).is_err());
    assert_eq!(saved, base.snapshot());
    Ok(())
}
#[test]
fn keep_and_no_op_preserve_focus_and_redo() -> Test {
    let (doc, page, _) = setup()?;
    let view = visible(&doc)?;
    let row = select(&view, page)?;
    let Row::Spread { first, .. } = row else {
        return Err("spread".into());
    };
    assert!(first.protection().contains("#s101"));
    let mut session = Session::new(doc.clone(), Some(page)).map_err(|e| format!("{e:?}"))?;
    let change = Keep
        .change(row, page, &doc)
        .map_err(|e| format!("{e:?}"))?
        .ok_or("keep")?;
    let review = session
        .prepare(&[change], LIMITS, |_| Ok(Pass::default()))
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(session.apply(review, Some(page)), Ok(true));
    let kept = session.document().clone();
    assert_eq!(
        kept.page_facts(page).map_err(Refusal::sentence)?.role,
        PageRole::Authored
    );
    let fresh = visible(&kept)?;
    assert_eq!(
        Keep.apply(select(&fresh, page)?, page, &kept),
        Ok(Outcome::NothingToDo)
    );
    assert_eq!(session.replay(Direction::Backward), Ok(true));
    assert_eq!(session.document(), &doc);
    assert!(Release.apply(row, page, session.document()).is_err());
    assert_eq!(session.history_depth(), (0, 1));
    assert_eq!(session.replay(Direction::Forward), Ok(true));
    assert_eq!(session.focus(), Some(page));
    assert_eq!(session.document(), &kept);
    Ok(())
}

#[test]
fn another_story_on_the_same_host_prevents_exclusive_reservation() -> Test {
    let (doc, page, _) = setup()?;
    let shared = story::with_story(&doc, 301, &[page])?;
    let view = visible(&shared)?;
    let row = select(&view, page)?;
    assert_eq!(
        Reserve(None).apply(row, page, &shared),
        Err(EditError::Refused(Refusal::PageOccupied(page)))
    );
    let kept = run(&shared, page, Keep)?;
    assert_eq!(
        kept.page_facts(page).map_err(Refusal::sentence)?.role,
        PageRole::Authored
    );
    for n in [101, 301] {
        let demand = Demand {
            owner: id(n)?,
            docket: FRONT,
            start: None,
            ends: &[1],
        };
        let result = allocate(
            &kept,
            demand,
            verity_document::DocketPagination::legacy(verity_document::Facing::Single, 1),
            LIMITS,
        )
        .map_err(|e| format!("{e:?}"))?;
        assert!(result.changes.is_empty());
    }
    Ok(())
}

#[test]
fn commands_and_reference_kinds_are_distinct() -> Test {
    use verity_studio::pagination::protection::{Intent, Target};
    let (doc, page, _) = setup()?;
    let owner = id(101)?;
    for (command, label) in [
        (Keep, "Keep page"),
        (Reserve(None), "Reserve page"),
        (Assign(owner), "Assign story"),
        (Unassign, "Clear assignment"),
        (Release, "Release reservation"),
    ] {
        assert_eq!(command.label(), label);
    }
    assert_eq!(
        Intent::Reference(Target::Story(page)).protection(&doc),
        Err(Refusal::WrongKind(page))
    );
    assert_eq!(
        Intent::Reference(Target::Story(owner)).protection(&doc),
        Ok(None)
    );
    Ok(())
}
