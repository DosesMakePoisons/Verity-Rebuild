//! Exercise the contraction advice on the final draft without spending identities.
use super::*;
use verity_studio::pagination::{
    LinkedRun,
    contraction::{Decision, Evidence, HostUse, Keep, Unknown},
};

fn run(doc: &Document) -> Test<LinkedRun> {
    Ok(LinkedRun {
        owner: owner()?,
        docket: demand(doc, &[])?.docket,
        defaults: DEFAULTS,
    })
}
fn continuation(doc: &Document, n: usize) -> Test<Document> {
    role(doc, n, PageRole::Continuation { owner: owner()? })
}

#[test]
fn inspect_only_the_final_frame_free_candidates() -> Test {
    let doc = continuation(&setup(&[12, 13])?, 13)?;
    let doc = continuation(&doc, 14)?;
    let small = plan(&doc, &[1])?;
    let occupied = at(&doc, 13)?;
    let empty = at(&doc, 14)?;
    let before = doc.snapshot();
    let mut checked = vec![];
    let result = small.review_surplus(&doc, run(&doc)?, |current, page| {
        assert!(std::ptr::eq(current, &raw const doc));
        checked.push(page);
        Evidence::Clear
    });
    assert_eq!(
        result,
        [
            (occupied, Decision::Retain(Keep::Frame)),
            (empty, Decision::Eligible)
        ]
    );
    assert_eq!(checked, [empty]);
    assert_eq!(before, doc.snapshot());
    Ok(())
}

#[test]
fn artwork_targets_dependencies_and_unknowns_prevent_removal() -> Test {
    let doc = continuation(&setup(&[12])?, 13)?;
    let page = at(&doc, 13)?;
    let small = plan(&doc, &[1])?;
    for why in [HostUse::Artwork, HostUse::PageTarget, HostUse::Dependency] {
        assert_eq!(
            small.review_surplus(&doc, run(&doc)?, |_, _| Evidence::Blocked(why)),
            [(page, Decision::Retain(Keep::Host(why)))]
        );
    }
    assert_eq!(
        small.review_surplus(&doc, run(&doc)?, |_, _| Evidence::Incomplete),
        [(page, Decision::Unresolved(Unknown::Host))]
    );
    // A reference to surviving story content is not a direct page target.
    let target = verity_studio::pagination::protection::Target::Story(owner()?);
    let effect = verity_studio::pagination::protection::Intent::Reference(target);
    assert!(matches!(effect.protection(&doc), Ok(None)));
    assert_eq!(
        small.review_surplus(&doc, run(&doc)?, |_, _| Evidence::Clear),
        [(page, Decision::Eligible)]
    );
    Ok(())
}

#[test]
fn review_rechecks_role_and_policy_after_allocation() -> Test {
    let doc = continuation(&setup(&[12])?, 13)?;
    let page = at(&doc, 13)?;
    let small = plan(&doc, &[1])?;
    let mut run = run(&doc)?;
    let other = story::with_story(&doc, 201, &[at(&doc, 18)?])?;
    let other_id = Identity::new(201).ok_or("story")?;
    let mut inherited = DEFAULTS;
    inherited.contraction = Contraction::Inherit;
    let policy = done(&doc, Change::SetPagination(run.docket, inherited))?.0;
    let reserved = PageRole::Reserved {
        purpose: None,
        allowed_owner: Some(run.owner),
    };
    for (draft, why) in [
        (role(&doc, 13, PageRole::Authored)?, Keep::Authored),
        (role(&doc, 13, reserved)?, Keep::Reserved),
        (
            role(&other, 13, PageRole::Continuation { owner: other_id })?,
            Keep::OtherOwner,
        ),
        (policy.clone(), Keep::Policy),
    ] {
        assert_eq!(
            small.review_surplus(&draft, run, |_, _| Evidence::Incomplete),
            [(page, Decision::Retain(why))]
        );
    }
    run.defaults.contraction = Contraction::Remove;
    assert_eq!(
        small.review_surplus(&policy, run, |_, _| Evidence::Clear),
        [(page, Decision::Eligible)]
    );
    Ok(())
}

#[test]
fn stale_or_contradictory_candidates_never_get_clearance() -> Test {
    let doc = continuation(&setup(&[12])?, 13)?;
    let mut small = plan(&doc, &[1])?;
    let page = at(&doc, 13)?;
    let used = at(&doc, 12)?;
    let missing = Identity::new(80_000).ok_or("id")?;
    let foreign = at(&doc, 1)?;
    let mut run = run(&doc)?;
    run.owner = missing;
    assert_eq!(
        small.review_surplus(&doc, run, |_, _| Evidence::Incomplete),
        [(page, Decision::Unresolved(Unknown::Run))]
    );
    run.owner = owner()?;
    small.unplaced = 1;
    assert_eq!(
        small.review_surplus(&doc, run, |_, _| Evidence::Clear),
        [(page, Decision::Unresolved(Unknown::Allocation))]
    );
    small.unplaced = 0;
    let mut stale_plan = plan(&doc, &[1])?;
    stale_plan.fragments.first_mut().ok_or("first page")?.owner = missing;
    assert_eq!(
        stale_plan.review_surplus(&doc, run, |_, _| Evidence::Clear),
        [(page, Decision::Unresolved(Unknown::Allocation))]
    );
    stale_plan.fragments.first_mut().ok_or("first page")?.owner = run.owner;
    stale_plan.fragments.first_mut().ok_or("first page")?.page = foreign;
    assert_eq!(
        stale_plan.review_surplus(&doc, run, |_, _| Evidence::Clear),
        [(page, Decision::Unresolved(Unknown::Allocation))]
    );
    small.surplus.extend([used, page, missing, foreign]);
    let bad = Decision::Unresolved(Unknown::Allocation);
    let stale = Decision::Unresolved(Unknown::Page);
    assert_eq!(
        small.review_surplus(&doc, run, |_, _| Evidence::Clear),
        [
            (page, bad),
            (used, bad),
            (page, bad),
            (missing, stale),
            (foreign, stale)
        ]
    );
    Ok(())
}

#[test]
fn review_requires_complete_current_text_on_valid_byte_boundaries() -> Test {
    let doc = continuation(&setup(&[12, 13, 14])?, 14)?;
    let page = at(&doc, 14)?;
    let run = run(&doc)?;
    let initial = plan(&doc, &[1])?;
    let key = Identity::new(102).ok_or("paragraph")?;
    let change = Change::SetParagraph(key, Box::new(story::paragraph()));
    let edited = done(&doc, change)?.0;
    let (draft, _) = release_after(&edited, 2)?;
    let invalid = Decision::Unresolved(Unknown::Allocation);
    // The new text is "aéb" plus the paragraph boundary. Byte two splits é.
    for allocation in [initial, plan(&edited, &[10_000])?, plan(&edited, &[2, 5])?] {
        let mut checked = vec![];
        let decisions = allocation.review_surplus(&draft, run, |_, id| {
            checked.push(id);
            Evidence::Clear
        });
        assert_eq!(decisions, [(page, invalid)]);
        assert!(checked.is_empty());
    }
    let current = plan(&edited, &[3, 5])?;
    assert_eq!(
        current.review_surplus(&draft, run, |_, _| Evidence::Clear),
        [(page, Decision::Eligible)]
    );
    Ok(())
}

#[test]
fn three_hosts_rechecked_after_release_keep_the_middle_photo() -> Test {
    let doc = continuation(&setup(&[12, 13, 14])?, 13)?;
    let doc = continuation(&doc, 14)?;
    let small = plan(&doc, &[1])?;
    let photo = at(&doc, 13)?;
    let tail = at(&doc, 14)?;
    assert_eq!(small.surplus, [photo, tail]);
    let run = run(&doc)?;
    let snapshots = doc.snapshot();
    let (after, _) = release_after(&doc, 1)?;
    let inspect = |_: &Document, page| {
        if page == photo {
            Evidence::Blocked(HostUse::Artwork)
        } else {
            Evidence::Clear
        }
    };
    let occupied = Decision::Retain(Keep::Frame);
    assert_eq!(
        small.review_surplus(&doc, run, inspect),
        [(photo, occupied), (tail, occupied)]
    );
    assert_eq!(
        small.review_surplus(&after, run, inspect),
        [
            (photo, Decision::Retain(Keep::Host(HostUse::Artwork))),
            (tail, Decision::Eligible)
        ]
    );
    assert_eq!(snapshots, doc.snapshot());
    assert_eq!(after.pages().count(), doc.pages().count());
    assert_eq!(after.snapshot().counter, snapshots.counter);
    Ok(())
}

// Arrange a post-release fixture without adding a production detachment path.
pub(super) fn release_after(doc: &Document, retained: usize) -> Test<(Document, Identity)> {
    let mut draft = doc.snapshot();
    let story_id = owner()?;
    let row = draft
        .rows
        .iter_mut()
        .find(|r| r.id == story_id)
        .ok_or("story")?;
    let Own::Story(story) = &mut row.own else {
        return Err("owner".into());
    };
    assert!(retained < story.frames.len());
    let detached = story.frames.split_off(retained);
    draft.rows.retain(|r| !detached.contains(&r.id));
    let last = *detached.last().ok_or("no release")?;
    let after = Document::open(draft).map_err(|e| format!("{e:?}"))?;
    Ok((after, last))
}
