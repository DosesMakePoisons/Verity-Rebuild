//! One source edit, measured through Door and settled in a single Studio group.
use super::super::project_story;
use super::super::{STRIDE, local, story_rows};
use super::*;
use crate::book::{ParagraphData, Room, Text};
use crate::editor::{Editor, restore_paragraph};
use verity_document::Direction as Replay;
use verity_document::{Overflow, Own, PageFormat, PageRole, publication::ProvenanceSpan};
use verity_door::story::placement::Caret;
use verity_record::publication;
use verity_studio::pagination::{Error as FlowError, Fit, LinkedRun, Review, Session, linked_flow};
const TEXT: &str = "Hello Hello";
const WORD: &str = " Hello";

fn fixture(cap: &Capture, overflow: Overflow) -> Test<(Document, Identity, Identity)> {
    let doc = cap.publication_base();
    let mut snapshot = doc.snapshot();
    let pages = doc.pages().collect::<Vec<_>>();
    let source = Text {
        id: "linked".into(),
        frames: (0..2)
            .map(|page| Room {
                id: format!("body-{page}"),
                page,
                rect: [40, 60, 48, 28],
                anchor: None,
            })
            .collect(),
        paragraphs: vec![ParagraphData {
            rules: None,
            serial: 1,
            text: TEXT.into(),
            style: [0, 0, 14, 20, 0, 0, 0, 0, 0],
            origins: vec![ProvenanceSpan {
                end: TEXT.len(),
                origin: 1,
                offset: 0,
            }],
            runs: vec![(TEXT.len(), 0, 0, 0, 10, 0)],
            heights: vec![],
            advance: vec![],
        }],
    };
    snapshot.rows.extend(story_rows(&source, STRIDE, &pages)?);
    snapshot.counter = STRIDE * 2 - 1;
    let doc = ok(Document::open(snapshot))?;
    let docket = ok(doc.page_place(pages[0]))?.docket;
    let doc = changed(
        &doc,
        Change::MakeFormat(PageFormat {
            border_width: ok(Length::new(3))?,
        }),
    )?;
    let format = Identity::new(doc.snapshot().counter).ok_or("format")?;
    let policy = DocketPagination {
        overflow,
        continuation_format: Some(format),
        ..DEFAULTS
    };
    Ok((
        changed(&doc, Change::SetPagination(docket, policy))?,
        local(STRIDE, 0)?,
        docket,
    ))
}

struct Host<'a> {
    cap: &'a Capture,
    run: LinkedRun,
    fonts: Fonts,
}

impl<'a> Host<'a> {
    fn new(cap: &'a Capture, overflow: Overflow) -> Test<(Self, Session)> {
        let (doc, owner, docket) = fixture(cap, overflow)?;
        let focus = doc.pages().nth(1);
        let run = LinkedRun {
            owner,
            docket,
            defaults: DEFAULTS,
        };
        Ok((
            Self {
                cap,
                run,
                fonts: Fonts::load()?,
            },
            ok(Session::new(doc, focus))?,
        ))
    }

    fn text(&self, doc: &Document) -> Test<Text> {
        let Some(Own::Story(s)) = doc.row(self.run.owner).map(|r| &r.own) else {
            return Err("story".into());
        };
        project_story(doc, s.clone(), &doc.pages().collect::<Vec<_>>())
    }

    fn trial(&self, doc: &Document, extra: &str) -> Test<(Fit, Option<Caret>, Text)> {
        let mut text = self.text(doc)?;
        let p = &text.paragraphs[0];
        let story = ok(self
            .cap
            .linked_story(Arc::new(doc.clone()), self.run.owner, &p.text))?;
        let stamp = story.stamp();
        let hosts = ok(story.hosts(&stamp))?;
        let mut frames = vec![];
        for (&(id, page), room) in hosts.frames.iter().zip(&text.frames) {
            let [x, y, w, h] = room.rect;
            frames.push(Frame {
                key: NonZeroU64::new(id.value()).ok_or("frame")?,
                page,
                origin: Point::new(ok(Length::new(x))?, ok(Length::new(y))?),
                size: ok(Size::new(ok(Length::new(w))?, ok(Length::new(h))?))?,
                obstacles: &[],
            });
        }
        let plan = ok(Plan::new(frames, Direction::LeftToRight))?;
        let mut actions = vec![];
        restore_paragraph(0, p, &mut actions)?;
        let end = Position(0, p.text.len());
        actions.push(Action::Replace(end, end, extra));
        let edit = ok(story.preview(&stamp, actions))?;
        let trial = ok(story.measure_linked(&edit, &plan, &self.fonts))?;
        let remainder = trial.placed.remainder();
        let caret = if remainder.is_none() {
            ok(trial.placed.carets(Position(0, end.1 + extra.len())))?
                .last()
                .copied()
        } else {
            None
        };
        Editor::snapshot_version(&plan, edit.proposed(), &mut text);
        Ok((
            Fit {
                pages: trial.pages,
                ends: trial.ends,
                remainder,
            },
            caret,
            text,
        ))
    }

    fn prepare(&self, session: &Session, extra: &str, widths: &[i64]) -> Test<Review> {
        let doc = session.document();
        let (_, _, text) = self.trial(doc, extra)?;
        let rows = story_rows(
            &text,
            self.run.owner.value(),
            &doc.pages().collect::<Vec<_>>(),
        )?;
        let row = rows.into_iter().next().ok_or("paragraph")?;
        let Own::Paragraph(p) = row.own else {
            return Err("paragraph".into());
        };
        let change = Change::SetParagraph(row.id, Box::new(p));
        let measure = |draft: &Document| {
            self.trial(draft, "")
                .map(|v| v.0)
                .map_err(FlowError::Measurement)
        };
        ok(session.prepare(&[change], LIMITS, |input| {
            linked_flow(&input, self.run, measure, continuations(widths))
        }))
    }
}

fn continuations(
    widths: &[i64],
) -> impl FnMut(&Document, Identity) -> Result<model::Frame, FlowError> + '_ {
    let mut sizes = widths.iter();
    move |draft, page| {
        let width = *sizes.next().ok_or(FlowError::PageLimit)?;
        let border = draft
            .page_format(page)?
            .and_then(|id| draft.row(id))
            .and_then(|r| match &r.own {
                Own::Format { definition, .. } => Some(definition.border_width.count()),
                _ => None,
            })
            .unwrap_or(0);
        Ok(model::Frame {
            page,
            key: format!("linked-{}", page.value()),
            rect: [40 + border, 60, width, 28],
            anchor: None,
        })
    }
}

fn preview(review: &Review) -> Test<&Document> {
    let Outcome::Done(after, ..) = review.outcome() else {
        return Err("growth".into());
    };
    Ok(after)
}

#[test]
fn one_word_needs_a_new_host() -> Test {
    let cap = capture()?;
    let (host, mut session) = Host::new(&cap, Overflow::Automatic)?;
    let original = session.document().clone();
    let before = host.trial(&original, "")?.1.ok_or("initial caret")?;
    let review = host.prepare(&session, WORD, &[48])?;
    let after = preview(&review)?.clone();
    assert_eq!(review.layout().fragments.len(), 3);
    assert_eq!(session.document(), &original);
    let (fit, caret, text) = host.trial(&after, "")?;
    assert_eq!(text.paragraphs[0].text, "Hello Hello Hello");
    assert_eq!(fit.ends, [6, 12, 18]);
    let caret = caret.ok_or("preview caret")?;
    assert_eq!(caret.source, Position(0, 17));
    assert_eq!(caret.page, fit.pages[2]);
    assert_eq!(
        ok(after.page_facts(caret.page))?.role,
        PageRole::Continuation {
            owner: host.run.owner
        }
    );
    assert_eq!(text.frames[2].rect, [43, 60, 48, 28]);
    assert_eq!(text.frames[0].rect, [40, 60, 48, 28]);
    assert_eq!(text.frames[1].rect, [40, 60, 48, 28]);
    assert!(ok(session.apply(review, Some(caret.page)))?);
    assert_eq!(session.document(), &after);
    assert_eq!(session.history_depth(), (1, 0));
    assert!(ok(session.replay(Replay::Backward))?);
    assert_eq!(session.document().snapshot().rows, original.snapshot().rows);
    assert_eq!(host.trial(session.document(), "")?.1, Some(before));
    assert_eq!(session.focus(), Some(before.page));
    assert!(ok(session.replay(Replay::Forward))?);
    assert_eq!(session.document(), &after);
    assert_eq!(session.focus(), Some(caret.page));
    let bytes = publication::encode(session.document(), &[]);
    let (reopened, _) = publication::decode(&bytes).ok_or("reopen")?;
    assert_eq!(reopened, after);
    assert_eq!(host.trial(&reopened, "")?.1, Some(caret));
    Ok(())
}

#[test]
fn manual_remainder_survives_replay_and_reopen() -> Test {
    let cap = capture()?;
    let (host, mut session) = Host::new(&cap, Overflow::Manual)?;
    let original = session.document().clone();
    let focus = session.focus();
    let review = host.prepare(&session, WORD, &[])?;
    let key = (host.run.owner, host.run.docket);
    assert_eq!(review.layout().remainders.get(&key), Some(&Position(0, 12)));
    let after = preview(&review)?.clone();
    assert_eq!(original.snapshot().counter, after.snapshot().counter);
    assert!(original.pages().eq(after.pages()));
    assert!(ok(session.apply(review, focus))?);
    assert!(ok(session.replay(Replay::Backward))?);
    assert_eq!(session.document(), &original);
    assert!(ok(session.replay(Replay::Forward))?);
    assert_eq!(session.document(), &after);
    let bytes = publication::encode(session.document(), &[]);
    let (doc, _) = publication::decode(&bytes).ok_or("reopen")?;
    let (fit, caret, text) = host.trial(&doc, "")?;
    assert_eq!(fit.remainder, Some(Position(0, 12)));
    assert_eq!(&text.paragraphs[0].text[12..], "Hello");
    assert!(caret.is_none());
    assert_eq!(session.focus(), focus);
    Ok(())
}

#[test]
fn narrower_continuation_and_late_refusal() -> Test {
    let cap = capture()?;
    let (host, mut session) = Host::new(&cap, Overflow::Automatic)?;
    let wide = host.prepare(&session, " Hello Hello", &[120])?;
    let narrow = host.prepare(&session, " Hello Hello", &[48, 48])?;
    let ends = |r: &Review| {
        r.layout()
            .fragments
            .iter()
            .map(|f| f.end)
            .collect::<Vec<_>>()
    };
    assert_eq!(ends(&wide), [6, 12, 24]);
    assert_eq!(ends(&narrow), [6, 12, 18, 24]);
    let page = wide.layout().fragments.last().ok_or("page")?.page;
    let saved = preview(&wide)?.clone();
    assert!(ok(session.apply(wide, Some(page)))?);
    assert!(ok(session.replay(Replay::Backward))?);
    session.mark_saved();
    let before = session.document().snapshot();
    let focus = session.focus();
    let failure = host
        .prepare(&session, " Hello Hello", &[48, 0])
        .unwrap_err();
    assert!(failure.contains("SizeNotPositive"), "{failure}");
    assert_eq!(session.document().snapshot(), before);
    assert_eq!(session.focus(), focus);
    assert!(!session.dirty());
    assert_eq!(session.history_depth(), (0, 1));
    assert!(ok(session.replay(Replay::Forward))?);
    assert_eq!(session.document(), &saved);
    Ok(())
}

#[test]
fn assignment_reuses_the_existing_page() -> Test {
    let cap = capture()?;
    let (host, initial) = Host::new(&cap, Overflow::Automatic)?;
    let doc = initial.document();
    let size = ok(doc.page_facts(initial.focus().ok_or("focus")?))?.size;
    let doc = changed(doc, Change::AddPage(host.run.docket, 2, size))?;
    let page = doc.pages().nth(2).ok_or("reservation")?;
    let role = PageRole::Reserved {
        purpose: None,
        allowed_owner: Some(host.run.owner),
    };
    let doc = changed(&doc, Change::SetPageRole(page, role.clone()))?;
    let session = ok(Session::new(doc.clone(), None))?;
    let review = host.prepare(&session, WORD, &[48])?;
    let after = preview(&review)?;
    assert!(after.pages().eq(doc.pages()));
    assert_eq!(ok(after.page_facts(page))?.role, role);
    assert_eq!(host.trial(after, "")?.1.ok_or("caret")?.page, page);
    assert_eq!(after.snapshot().counter, doc.snapshot().counter + 1);
    Ok(())
}

#[test]
fn paragraph_rules_survive_native_edit_and_snapshot() -> Test {
    let cap = capture()?;
    let (host, session) = Host::new(&cap, Overflow::Automatic)?;
    let doc = session.document();
    let mut text = host.text(doc)?;
    let fields = [2, 1, 1, 2, 3];
    text.paragraphs[0].rules = Some(fields);
    let rows = story_rows(&text, STRIDE, &doc.pages().collect::<Vec<_>>())?;
    let row = rows.into_iter().next().ok_or("paragraph")?;
    let Own::Paragraph(p) = row.own else {
        return Err("paragraph".into());
    };
    let changed_doc = changed(doc, Change::SetParagraph(row.id, Box::new(p)))?;
    let (_, _, edited) = host.trial(&changed_doc, WORD)?;
    let bytes = ok(serde_json::to_vec(&edited))?;
    let restored: Text = ok(serde_json::from_slice(&bytes))?;
    assert_eq!(restored.paragraphs[0].rules, Some(fields));
    assert_eq!(restored.paragraphs[0].text, format!("{TEXT}{WORD}"));
    Ok(())
}

#[test]
fn editor_word_spills_and_replays() -> Test {
    let cap = capture()?;
    let (host, session) = Host::new(&cap, Overflow::Automatic)?;
    let doc = session.document();
    let mut text = host.text(doc)?;
    let slots: Vec<_> = doc.pages().collect();
    let binding = crate::editor::Binding::new(doc.clone(), slots[..2].to_vec())?;
    let mut e = Editor::restore_bound(
        &cap,
        &text,
        &binding,
        crate::publication_format::PublicationFormat::BUILT_IN.indent,
    )?;
    e.flow = crate::book::FlowHost::new(&cap, (doc.clone(), slots), text.clone(), host.run.owner)?;
    e.show_slot(1)?;
    e.place_test_caret(0, TEXT.len())?;
    e.edit(verity_window::Command::Text(WORD))?;
    e.snapshot(&mut text)?;
    assert_eq!(text.frames.len(), 3);
    assert_eq!(e.slot_index(), 2);
    e.history(false)?;
    e.snapshot(&mut text)?;
    assert_eq!(text.frames.len(), 2);
    assert_eq!(text.paragraphs[0].text, TEXT);
    e.history(true)?;
    e.snapshot(&mut text)?;
    assert_eq!(text.frames.len(), 3);
    assert_eq!(text.paragraphs[0].text, format!("{TEXT}{WORD}"));
    Ok(())
}
