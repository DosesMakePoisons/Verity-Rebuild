//! Page protection across Document commands, Code and grouped history.
use super::story;
use verity_document::fixtures::{book, done, length};
use verity_document::{
    Change, Direction, Document, Identity, Outcome, Own, PageFormat, PageRole, Refusal, Write,
};
use verity_studio::code::{format_docket, plan_docket_edit};
use verity_studio::pagination::{Error, Limits, Pass, Session};

type Test<T = ()> = Result<T, String>;
const FRONT: Identity = Identity::STARTING_DOCKET;
const LIMITS: Limits = Limits {
    passes: 3,
    pages: 0,
};
fn id(n: u64) -> Test<Identity> {
    Identity::new(n).ok_or_else(|| "id".into())
}
fn setup() -> Test<(Document, Identity, Identity)> {
    let doc = book()?;
    let p = doc.pages().nth(1).ok_or("page")?;
    let doc = story::with_story(&doc, 101, &[p])?;
    let (doc, writes) = done(
        &doc,
        Change::MakeFormat(PageFormat {
            border_width: length(8)?,
        }),
    )?;
    let [Write::Made(format)] = writes.as_slice() else {
        return Err("format".into());
    };
    let doc = done(
        &doc,
        Change::SetPageRole(p, PageRole::Continuation { owner: id(101)? }),
    )?
    .0;
    Ok((doc, p, format.id))
}
fn role(doc: &Document, p: Identity) -> Test<PageRole> {
    let Some(Own::Page(page)) = doc.row(p).map(|r| &r.own) else {
        return Err("page".into());
    };
    Ok(page.role.clone())
}
fn check(doc: &Document, p: Identity, edit: Change) -> Test<Document> {
    let mut session = Session::new(doc.clone(), Some(p)).map_err(|e| format!("{e:?}"))?;
    let review = session
        .prepare(&[edit], LIMITS, |_| Ok(Pass::default()))
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(session.apply(review, Some(p)), Ok(true));
    let next = session.document().clone();
    assert_eq!(role(&next, p)?, PageRole::Authored);
    assert_eq!(session.history_depth(), (1, 0));
    assert_eq!(session.replay(Direction::Backward), Ok(true));
    assert_eq!(session.document(), doc);
    assert_eq!(session.focus(), Some(p));
    assert_eq!(session.replay(Direction::Forward), Ok(true));
    assert_eq!(session.document(), &next);
    Ok(next)
}
#[test]
fn manual_move_promotes_only_the_moved_page() -> Test {
    let (doc, p, _) = setup()?;
    check(&doc, p, Change::MovePage(p, 0))?;
    Ok(())
}
#[test]
fn override_promotes_and_detach_stays_authored() -> Test {
    let (doc, p, f) = setup()?;
    let next = check(&doc, p, Change::LinkFormat(vec![p], Some(f)))?;
    let detached = done(&next, Change::LinkFormat(vec![p], None))?.0;
    assert_eq!(role(&detached, p)?, PageRole::Authored);
    Ok(())
}

#[test]
fn code_and_commands_agree_on_success_no_op_and_refusal() -> Test {
    let (doc, p, f) = setup()?;
    let source = format_docket(&doc, FRONT)?;
    let plan = |text: &str| plan_docket_edit(&doc, FRONT, text).map_err(|e| e.reason);
    assert_eq!(
        plan(&source)?.checked_outcome(&doc),
        Ok(Outcome::NothingToDo)
    );
    assert_eq!(
        doc.apply(Change::LinkFormat(vec![p], None)),
        Ok(Outcome::NothingToDo)
    );
    assert_eq!(doc.apply(Change::MovePage(p, 1)), Ok(Outcome::NothingToDo));
    let line = source
        .lines()
        .find(|l| l.contains(&format!("#p{} ", p.value())))
        .ok_or("line")?;
    let with_format =
        |f: Identity| source.replace(line, &line.replace("none", &format!("#fmt{}", f.value())));
    let mut lines = source.lines().collect::<Vec<_>>();
    lines.swap(10, 11);
    for (draft, edit) in [
        (with_format(f), Change::LinkFormat(vec![p], Some(f))),
        (lines.join("\n"), Change::MovePage(p, 0)),
    ] {
        assert_eq!(
            plan(&draft)?.checked_outcome(&doc)?,
            doc.apply(edit).map_err(|e| format!("{e:?}"))?
        );
    }
    assert!(plan(&with_format(p)).is_err());
    assert_eq!(
        doc.apply(Change::LinkFormat(vec![p], Some(p))),
        Err(Refusal::WrongKind(p))
    );
    let session = Session::new(doc.clone(), Some(p)).map_err(|e| format!("{e:?}"))?;
    let fail = session.prepare(
        &[Change::MovePage(p, 0), Change::DeletePage(p)],
        LIMITS,
        |_| Ok(Pass::default()),
    );
    assert_eq!(fail.err(), Some(Error::Refused(Refusal::PageOccupied(p))));
    assert_eq!(session.document(), &doc);
    assert_eq!(session.history_depth(), (0, 0));
    assert_eq!(session.focus(), Some(p));
    Ok(())
}

use verity_studio::pagination::protection::{Intent, Target};

#[test]
fn persistent_page_edits_promote_but_visits_and_content_do_not() -> Test {
    let (doc, p, _) = setup()?;
    let captured = verity_studio::pages::commands::Target {
        id: "host".to_owned(),
        position: 1,
    };
    let target = Target::page(&doc, &captured, |i| (i == 1).then(|| ("host".into(), p)))?;
    assert!(Target::page(&doc, &captured, |_| Some(("other".into(), p))).is_err());
    let owner = id(101)?;
    let paragraph = id(102)?;
    let story = Target::content(&doc, ("Story 101", None), owner, |_| None)?;
    let para = Target::content(&doc, ("Story 101", Some(7)), owner, |n| {
        (n == 7).then_some(paragraph)
    })?;
    assert_eq!(para, Target::Paragraph(paragraph));
    assert!(Target::content(&doc, ("Story 101", Some(7)), owner, |_| Some(p)).is_err());
    assert!(Target::content(&doc, ("old", None), owner, |_| None).is_err());
    assert_eq!(role(&doc, p)?, PageRole::Continuation { owner });
    for edit in [
        Intent::Reference(story),
        Intent::Reference(para),
        Intent::Reference(Target::Object("photo".into())),
        Intent::Reflow { page: p, owner },
    ] {
        assert_eq!(edit.protection(&doc), Ok(None));
    }
    for edit in [
        Intent::PlaceObject(p),
        Intent::Keep(p),
        Intent::OverrideFolio(p),
        Intent::Reference(target),
    ] {
        let change = edit
            .protection(&doc)
            .map_err(|e| format!("{e:?}"))?
            .ok_or("promotion")?;
        let after = check(&doc, p, change)?;
        assert_eq!(edit.protection(&after), Ok(None));
    }
    assert_eq!(
        Intent::Reference(Target::Page(owner)).protection(&doc),
        Err(Refusal::WrongKind(owner))
    );
    assert_eq!(
        Intent::Reference(Target::Paragraph(id(999)?)).protection(&doc),
        Err(Refusal::NoSuchThing(id(999)?))
    );
    Ok(())
}

#[test]
fn variations_promote_only_selected_continuations() -> Test {
    let (doc, p, f) = setup()?;
    let first = doc.pages().next().ok_or("first")?;
    let reserved = PageRole::Reserved {
        purpose: None,
        allowed_owner: None,
    };
    let doc = done(&doc, Change::SetPageRole(first, reserved.clone()))?.0;
    let doc = done(&doc, Change::LinkFormat(vec![first, p], Some(f)))?.0;
    assert_eq!(role(&doc, first)?, reserved);
    let owner = id(101)?;
    let generated = PageRole::Continuation { owner };
    let doc = done(&doc, Change::SetPageRole(p, generated.clone()))?.0;
    assert_eq!(
        Intent::Reflow { page: first, owner }.protection(&doc),
        Err(Refusal::PageProtected(first))
    );
    let def = PageFormat {
        border_width: length(10)?,
    };
    let shared = done(&doc, Change::SetFormat(f, def))?.0;
    assert_eq!(role(&shared, p)?, generated);
    let Outcome::Done(varied, writes, reads) = shared
        .apply(Change::VaryFormat(f, vec![p], def))
        .map_err(|e| format!("{e:?}"))?
    else {
        return Err("variation".into());
    };
    assert_eq!(reads, [f]);
    let undo = varied
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(undo.snapshot().rows, shared.snapshot().rows);
    assert_eq!(undo.replay(&writes, Direction::Forward), Ok(varied.clone()));
    assert_eq!(role(&varied, p)?, PageRole::Authored);
    assert_eq!(role(&varied, first)?, reserved);
    Ok(())
}

#[test]
fn verified_empty_promoted_page_can_be_deleted_and_restored() -> Test {
    use std::collections::BTreeSet;
    use verity_studio::code::plan_with_verified_empty_pages;
    let (doc, focus, _) = setup()?;
    let page = doc.pages().next().ok_or("first")?;
    let base = done(
        &doc,
        Change::SetPageRole(page, PageRole::Continuation { owner: id(101)? }),
    )?
    .0;
    let mut session = Session::new(base.clone(), Some(page)).map_err(|e| format!("{e:?}"))?;
    let keep = Intent::Keep(page)
        .protection(&base)
        .map_err(|e| format!("{e:?}"))?
        .ok_or("keep")?;
    let review = session
        .prepare(&[keep], LIMITS, |_| Ok(Pass::default()))
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(session.apply(review, Some(page)), Ok(true));
    let promoted = session.document().clone();
    let draft = format_docket(&promoted, FRONT)?
        .lines()
        .filter(|l| !l.contains(&format!("#p{} ", page.value())))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(plan_docket_edit(&promoted, FRONT, &draft).is_err());
    let empty = BTreeSet::from([page]);
    let plan =
        plan_with_verified_empty_pages(&promoted, FRONT, &draft, &empty).map_err(|e| e.reason)?;
    let review = session
        .prepare(plan.changes(), LIMITS, |_| Ok(Pass::default()))
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(review.outcome(), &plan.checked_outcome(&promoted)?);
    assert_eq!(session.apply(review, Some(focus)), Ok(true));
    let deleted = session.document().clone();
    assert!(deleted.row(page).is_none());
    assert_eq!(session.replay(Direction::Backward), Ok(true));
    assert_eq!(session.document(), &promoted);
    assert_eq!(session.focus(), Some(page));
    assert_eq!(session.replay(Direction::Backward), Ok(true));
    assert_eq!(session.document(), &base);
    assert!(plan_with_verified_empty_pages(session.document(), FRONT, &draft, &empty).is_err());
    assert_eq!(session.history_depth(), (0, 2));
    assert_eq!(session.replay(Direction::Forward), Ok(true));
    assert_eq!(session.document(), &promoted);
    assert_eq!(session.replay(Direction::Forward), Ok(true));
    assert_eq!(session.document(), &deleted);
    assert_eq!(session.focus(), Some(focus));
    Ok(())
}
