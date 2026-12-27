//! Count the passes that settle makes. Growth keeps one ninth sheet, and a
//! refusal keeps every sheet it found.
use super::*;

const UNSETTLED: &str = "Contents page numbers did not stabilize. Resize the contents frame.";
const ZERO: &str = "A contents entry cannot fit on a blank page. Shorten its heading.";

struct Shape {
    pages: Vec<Page>,
    order: Vec<usize>,
    stories: Vec<u8>,
    editors: Vec<bool>,
    observed: Vec<Page>,
    previews: usize,
    live: native::Live,
    inputs: Option<overflow::Inputs>,
}
impl Shape {
    fn read(b: &Book) -> R<Self> {
        Ok(Self {
            pages: b.work.doc.pages.clone(),
            order: b.work.paging.order.clone(),
            stories: ok(serde_json::to_vec(&b.work.doc.stories))?,
            editors: b.editors.iter().map(Option::is_some).collect(),
            observed: b.work.art.observed.clone(),
            previews: b.viewing.previews.borrow().len(),
            live: b.work.live.clone(),
            inputs: b.work.paging.inputs.clone(),
        })
    }
    // The cached inputs are compared apart, because a refusal may renew them.
    fn same(&self, b: &Book) -> R<()> {
        assert!(self.pages == b.work.doc.pages && self.observed == b.work.art.observed);
        assert_eq!(self.order, b.work.paging.order);
        assert!(self.stories == ok(serde_json::to_vec(&b.work.doc.stories))?);
        assert!(
            b.editors
                .iter()
                .map(Option::is_some)
                .eq(self.editors.iter().copied())
        );
        assert_eq!(self.previews, b.viewing.previews.borrow().len());
        assert!(self.live == b.work.live);
        Ok(())
    }
}

fn turns<T>(run: impl FnOnce() -> T) -> (T, usize) {
    TURNS.set(0);
    let result = run();
    (result, TURNS.get())
}

// Make story 10 a contents frame directly, as a command would have left it.
fn lead(b: &mut Book) -> String {
    let t = &b.work.doc.stories[10];
    let (page, id) = (t.frames[0].page, t.id.clone());
    b.work.doc.pages[page]
        .fields
        .insert(id.clone(), fields::Role::Contents(3));
    id
}

// No start is called, so the script stays on index 0 for every pass.
fn exhausted(b: &mut Book) {
    let (((), s), n) = turns(|| play([Exhaust; 3], || b.repaginate()));
    assert!(s.hit && s.pass == 0);
    assert_eq!(n, 4);
}

#[test]
fn cl16_growth_appends_a_ninth_sheet_after_its_lead() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let (old, stories) = (b.work.paging.order.clone(), b.work.doc.stories.len());
    assert_eq!((b.work.doc.pages.len(), old.len()), (8, 8));
    let source = lead(b);
    let ((), n) = turns(|| b.paginate());
    assert_eq!(n, 2);
    b.work.check_overflow()?;
    let parent = b.work.doc.stories[10].frames[0].page;
    let mut want = old;
    let at = want
        .iter()
        .position(|&p| p == parent)
        .ok_or("lead hidden")?;
    want.insert(at + 1, 8);
    assert_eq!(b.work.paging.order, want);
    assert_eq!(
        (
            b.work.doc.pages.len(),
            b.work.total(),
            b.work.doc.stories.len()
        ),
        (9, 9, stories + 3)
    );
    let sheet = &b.work.doc.pages[8];
    assert_eq!(sheet.name, "Contents continued");
    assert!(sheet.auto.as_ref().is_some_and(|x| x.source == source));
    assert!(matches!(
        sheet.fields.get(&b.work.doc.stories[stories + 1].id),
        Some(fields::Role::Continue(s)) if s == &source
    ));
    assert!(
        b.work.doc.stories[stories..]
            .iter()
            .all(|t| t.frames[0].page == 8)
    );
    assert_eq!(b.editors.len(), stories + 3);
    assert!(b.editors[stories..].iter().all(Option::is_some));
    assert_eq!(b.work.art.observed.len(), 9);
    assert!(b.work.art.observed[8].id == sheet.id);
    assert_eq!(b.viewing.previews.borrow().len(), 9);
    assert_eq!(b.work.live.slots.len(), 9);
    assert!(b.work.live.assigned_to(8, &source));
    assert!(b.work.paging.inputs.is_some());
    Ok(())
}

#[test]
fn cl16_unchanged_inputs_skip_and_a_forced_pass_adds_nothing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let autos = b.work.doc.pages.iter().filter(|p| p.auto.is_some()).count();
    lead(b);
    b.paginate();
    let was = Shape::read(b)?;
    for (forced, want) in [(false, 0), (true, 1), (false, 0), (true, 1)] {
        let ((), n) = turns(|| if forced { b.repaginate() } else { b.paginate() });
        assert_eq!(n, want, "forced {forced}");
        was.same(b)?;
        assert!(b.work.paging.inputs == was.inputs);
        b.work.check_overflow()?;
    }
    let now = b.work.doc.pages.iter().filter(|p| p.auto.is_some()).count();
    assert_eq!((now, b.work.total()), (autos + 1, 9));
    Ok(())
}

#[test]
fn cl16_exhaust_after_growth_keeps_every_sheet() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    lead(b);
    b.paginate();
    let was = Shape::read(b)?;
    exhausted(b);
    assert_eq!(
        format!("{:?}", b.work.paging.overflow_error),
        "Some(Unsettled)"
    );
    assert_eq!(b.work.check_overflow().unwrap_err(), UNSETTLED);
    assert!(b.standing_sequence().is_some());
    was.same(b)?;
    assert!(b.work.paging.inputs == was.inputs);
    // The cached inputs are unchanged, so the warning stands without a pass.
    let ((), n) = turns(|| b.paginate());
    assert_eq!(n, 0);
    assert_eq!(b.work.check_overflow().unwrap_err(), UNSETTLED);
    was.same(b)?;
    let ((), n) = turns(|| b.repaginate());
    assert_eq!(n, 1);
    b.work.check_overflow()?;
    assert!(b.work.paging.inputs == was.inputs);
    was.same(b)
}

#[test]
fn cl16_exhaust_retry_repeats_the_same_diagnostic() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    // The full checkpoint requires published story identities.
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    let b = a.book.as_mut().unwrap();
    exhausted(b);
    let first = b.work.paging.overflow_error.clone();
    assert!(first.is_some());
    let before = Before::read(b, &a.editor)?;
    let was = Shape::read(b)?;
    exhausted(b);
    assert_eq!(b.work.paging.overflow_error, first);
    assert_eq!(b.work.check_overflow().unwrap_err(), UNSETTLED);
    before.check(b, &a.editor)?;
    was.same(b)?;
    assert!(b.work.paging.inputs == was.inputs);
    assert_eq!((b.work.doc.pages.len(), b.work.total()), (9, 9));
    Ok(())
}

#[test]
fn cl16_zero_capacity_refuses_the_ninth_sheet() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let source = lead(b);
    let was = Shape::read(b)?;
    let (((), s), n) = turns(|| play([Zero(1); 3], || b.paginate()));
    assert!(s.hit);
    assert_eq!(n, 0);
    let seen = format!("{:?}", b.work.paging.overflow_error);
    let want = format!("Some(Zero {{ source: {source:?}, story: ");
    assert!(seen.starts_with(&want), "{seen}");
    assert_eq!(b.work.check_overflow().unwrap_err(), ZERO);
    was.same(b)?;
    // The refusal still caches the new inputs, so paginate does not retry.
    assert!(b.work.paging.inputs != was.inputs);
    let ((), n) = turns(|| b.paginate());
    assert_eq!(n, 0);
    assert_eq!(b.work.check_overflow().unwrap_err(), ZERO);
    was.same(b)?;
    let ((), n) = turns(|| b.repaginate());
    assert_eq!(n, 2);
    b.work.check_overflow()?;
    assert_eq!((b.work.doc.pages.len(), b.work.total()), (9, 9));
    assert!(
        b.work.doc.pages[8]
            .auto
            .as_ref()
            .is_some_and(|x| x.source == source)
    );
    Ok(())
}

#[test]
fn cl16_interrupted_append_leaves_no_orphan_sheet() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let source = lead(b);
    let was = Shape::read(b)?;
    let stories = b.work.doc.stories.len();
    let ((result, s), n) = turns(|| {
        play([None, Append, None], || {
            start(b, &a.editor)?;
            b.repaginate();
            Ok::<(), String>(())
        })
    });
    result?;
    assert!(s.hit && s.pass == 1 && !s.appended);
    assert_eq!(n, 0);
    assert!(SAVED.take().is_some());
    let want = format!("Some(Structural({:?}))", "Pagination stop Append");
    assert_eq!(format!("{:?}", b.work.paging.overflow_error), want);
    assert_eq!(
        b.work.check_overflow().unwrap_err(),
        "Pagination stop Append"
    );
    was.same(b)?;
    assert_eq!((b.work.doc.pages.len(), b.work.live.slots.len()), (8, 8));
    let ((), n) = turns(|| b.repaginate());
    assert_eq!(n, 2);
    b.work.check_overflow()?;
    assert_eq!((b.work.doc.pages.len(), b.work.total()), (9, 9));
    assert_eq!(
        (b.work.doc.stories.len(), b.editors.len()),
        (stories + 3, stories + 3)
    );
    assert!(
        b.work.doc.pages[8]
            .auto
            .as_ref()
            .is_some_and(|x| x.source == source)
    );
    assert!(b.work.live.assigned_to(8, &source));
    Ok(())
}

#[test]
fn cl16_exhaust_during_growth_restores_the_eight_original_sheets() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let source = lead(b);
    let original = Shape::read(b)?;
    exhausted(b);
    assert_eq!(b.work.check_overflow().unwrap_err(), UNSETTLED);
    original.same(b)?;
    assert_eq!(
        (
            b.work.doc.pages.len(),
            b.work.total(),
            b.work.live.slots.len()
        ),
        (8, 8, 8)
    );
    assert!(b.work.paging.inputs != original.inputs);
    let ((), n) = turns(|| b.paginate());
    assert_eq!(n, 0);
    assert_eq!(b.work.check_overflow().unwrap_err(), UNSETTLED);
    original.same(b)?;
    let ((), n) = turns(|| b.repaginate());
    assert_eq!(n, 2);
    b.work.check_overflow()?;
    assert_eq!(
        (
            b.work.doc.pages.len(),
            b.work.total(),
            b.work.live.slots.len()
        ),
        (9, 9, 9)
    );
    assert!(b.work.live.assigned_to(8, &source));
    Ok(())
}
