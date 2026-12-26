//! Compare sparse stored overrides with the corresponding story edits.
//! Used by the Document cases.

use super::pages::start;
use verity_document::Identity;
use verity_document::publication::{ColorSpec, FormatSpan, ProvenanceSpan, RgbSpace};
use verity_document::story::{Action, Draft, Overrides, Position, Session, StoredError};
use verity_numbers::length::Length;

fn sample() -> Paragraph {
    Paragraph {
        text: "éx".into(),
        rules: verity_document::story::ParagraphRules::default(),
        style: [0, -1, 14, 18, 0, 0, 0, 0, 0],
        advances: vec![],
        heights: vec![],
        formats: vec![FormatSpan {
            end: 3,
            face: [0; 3],
            tracking: 0,
            color: ColorSpec::Rgb(RgbSpace::Srgb, [0; 3]),
        }],
        provenance: vec![ProvenanceSpan {
            origin: 1,
            end: 3,
            offset: 0,
        }],
    }
}

#[test]
fn publication_overrides_match_edits_except_resets() -> Result<(), String> {
    let doc = start()?;
    let mut p = sample();
    let draft =
        Draft::new(&doc, Identity::STARTING_DOCKET, &p.text).map_err(|e| format!("{e:?}"))?;
    let session = Session::new(draft);
    for at in [0, 1, 2, 3, 4] {
        for n in [0, 7, 8, 24, 25, 96, 97, 100, 250, 251, 255] {
            let pos = Position(0, at);
            p.advances = vec![(at, n)];
            let ok = session.preview([Action::LineAdvance(pos, n)]).is_ok();
            assert_eq!(ok, matches!(at, 0 | 2) && (n == 0 || (8..=96).contains(&n)));
            assert_eq!(p.valid(), ok && n != 0, "advance {at} {n}");
            p.advances.clear();
            p.heights = vec![(at, n)];
            let ok = session.preview([Action::LineHeight(pos, n)]).is_ok();
            assert_eq!(ok, matches!(at, 0 | 2) && (25..=250).contains(&n));
            assert_eq!(p.valid(), ok && n != 100, "height {at} {n}");
            p.heights.clear();
        }
    }
    Ok(())
}

#[test]
fn publication_checks_composer_and_alignment() {
    let mut p = sample();
    for m in -1..=3 {
        for a in -2..=4 {
            p.style[0] = m;
            p.style[1] = a;
            assert_eq!(p.valid(), (0..=2).contains(&m) && (-1..=3).contains(&a));
        }
    }
}

use super::pages::{done, id, page};
pub(super) use verity_document::publication::{Frame, Paragraph, Story};
use verity_document::{Change, Direction, Document, Own, Refusal, Row, Write};

fn frame() -> Result<Frame, String> {
    Ok(Frame {
        key: "First".into(),
        page: id(3)?,
        rect: [0, 0, 32, 40],
        anchor: None,
    })
}

fn linked() -> Result<Document, String> {
    let add = |at| Ok::<_, String>(Change::AddPage(Identity::STARTING_DOCKET, at, page()?));
    let doc = done(&start()?, add(0)?)?.0;
    let doc = done(&doc, add(1)?)?.0;
    let story = Story {
        key: "Feature".into(),
        paragraphs: vec![id(102)?],
        frames: vec![id(103)?],
    };
    let rows = [
        (id(101)?, Own::Story(story)),
        (id(102)?, Own::Paragraph(sample())),
        (id(103)?, Own::Frame(frame()?)),
    ];
    let writes = rows.map(|(id, own)| {
        Write::Made(Row {
            id,
            own,
            order: vec![],
        })
    });
    doc.replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))
}

#[test]
fn paragraph_replacement_checks_kind_and_byte_evidence() -> Result<(), String> {
    let doc = linked()?;
    let para = id(102)?;
    let mut p = sample();
    p.provenance.first_mut().ok_or("missing origin")?.origin = 0;
    assert_eq!(
        doc.apply(Change::SetParagraph(para, Box::new(p.clone()))),
        Err(Refusal::FormatOutOfRange(Some(para)))
    );
    p.provenance.first_mut().ok_or("missing origin")?.origin = u64::MAX;
    assert_eq!(
        doc.apply(Change::SetParagraph(id(101)?, Box::new(p.clone()))),
        Err(Refusal::WrongKind(id(101)?))
    );
    #[cfg(target_pointer_width = "64")]
    {
        p.provenance.first_mut().ok_or("missing origin")?.offset = 1_usize << 63;
        assert!(!p.valid());
        p.provenance.first_mut().ok_or("missing origin")?.offset = (1_usize << 63) - 1;
    }
    let (next, writes) = done(&doc, Change::SetParagraph(para, Box::new(p.clone())))?;
    assert_eq!(next.row(para).map(|r| &r.own), Some(&Own::Paragraph(p)));
    assert_eq!(next.replay(&writes, Direction::Backward), Ok(doc));
    Ok(())
}

#[test]
fn attachment_checks_geometry_and_host_order() -> Result<(), String> {
    let doc = linked()?;
    let owner = id(101)?;
    let docket = Identity::STARTING_DOCKET;
    let mut f = frame()?;
    assert_eq!(
        doc.apply(Change::AttachFrame(owner, 1, f.clone())),
        Err(Refusal::NameTaken(id(103)?))
    );
    f.key = "Next".into();
    for (rect, why) in [
        ([0, 0, 0, 1], Refusal::SizeNotPositive(None)),
        ([0, 0, 1, 0], Refusal::SizeNotPositive(None)),
        ([i64::MAX, 0, 1, 1], Refusal::FormatOutOfRange(None)),
    ] {
        assert_eq!(
            doc.apply(Change::AttachFrame(owner, 1, Frame { rect, ..f.clone() })),
            Err(why)
        );
    }
    assert_eq!(
        doc.apply(Change::AttachFrame(owner, 2, f.clone())),
        Err(Refusal::PlaceOutOfRange(owner))
    );
    let (same, writes) = done(&doc, Change::AttachFrame(owner, 1, f.clone()))?;
    assert_eq!(
        same.story_hosts(owner, docket),
        Ok(vec![(id(103)?, id(3)?), (id(104)?, id(3)?)])
    );
    let undone = same
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    let mut expected = doc.snapshot();
    expected.counter = 104;
    assert_eq!(undone.snapshot(), expected);
    assert_eq!(undone.replay(&writes, Direction::Forward), Ok(same));
    f.page = id(4)?;
    let (next, _) = done(&doc, Change::AttachFrame(owner, 1, f.clone()))?;
    assert_eq!(
        next.story_hosts(owner, docket),
        Ok(vec![(id(103)?, id(3)?), (id(104)?, id(4)?)])
    );
    let (reverse, _) = done(&doc, Change::AttachFrame(owner, 0, f))?;
    assert_eq!(
        reverse.story_hosts(owner, docket),
        Err(Refusal::PlaceOutOfRange(id(3)?))
    );
    Ok(())
}

#[test]
fn stored_paragraph_rules_are_canonical() {
    let flags = (0..=3).flat_map(|a| (0..=2).flat_map(move |b| (0..=2).map(move |c| (a, b, c))));
    for (before, keep, together) in flags {
        let counts = [0, 1, 2, 255]
            .into_iter()
            .flat_map(|n| [0, 1, 3, 255].map(|m| (n, m)));
        for (n, m) in counts {
            check_rules([before, keep, together, n, m]);
        }
    }
}
#[test] // Saved files depend on every code, on the order and on the inherited marks.
fn stored_paragraph_numbers_keep_their_codes_order_and_inherited_marks() -> Result<(), StoredError>
{
    use verity_document::{Alignment, story::Composition};
    let compositions = [
        (0, Composition::Greedy),
        (1, Composition::Balanced),
        (2, Composition::KnuthPlass),
    ];
    let alignments = [
        (-1, None),
        (0, Some(Alignment::Start)),
        (1, Some(Alignment::Centre)),
        (2, Some(Alignment::End)),
        (3, Some(Alignment::Justified)),
    ];
    for (composition, line_breaking) in compositions {
        for (alignment, edge) in alignments {
            let stored = [composition, alignment, 14, 18, 1, 2, -3, 4, 5];
            let read = Overrides::read(stored)?;
            assert_eq!((read.composition, read.alignment), (line_breaking, edge));
            assert_eq!(read.stored(), stored);
        }
    }
    let read = Overrides::read([0, 0, 14, 18, 1, 2, -3, 4, 5])?;
    let lengths = [
        read.size,
        read.leading,
        read.start,
        read.end,
        read.first,
        read.before,
        read.after,
    ];
    assert_eq!(
        lengths.map(|length| length.map(Length::count)),
        [14, 18, 1, 2, -3, 4, 5].map(Some)
    );
    assert_eq!(read.stored()[Overrides::STORED_FIRST], -3);
    assert_eq!(read.stored()[Overrides::STORED_BEFORE], 4);

    let mut inherited = [i64::MIN; 9];
    inherited[0] = 0;
    inherited[1] = -1;
    assert_eq!(Overrides::read(inherited)?, Overrides::default());
    assert_eq!(Overrides::default().stored(), inherited);
    Ok(())
}

#[test]
fn stored_paragraph_numbers_report_the_first_without_a_meaning() {
    assert_eq!(
        Overrides::read([3, 4, i64::MAX, 0, 0, 0, 0, 0, 0]),
        Err(StoredError::Composition)
    );
    assert_eq!(
        Overrides::read([0, -2, i64::MAX, 0, 0, 0, 0, 0, 0]),
        Err(StoredError::Alignment)
    );
    assert!(matches!(
        Overrides::read([0, 0, 0, 0, 0, 0, 0, 0, i64::MAX]),
        Err(StoredError::Length(_))
    ));
}

fn check_rules(bytes: [u8; 5]) {
    use verity_document::story::ParagraphRules;
    let [before, keep, together, n, m] = bytes;
    let valid =
        before < 3 && keep < 2 && together < 2 && n != 0 && m != 0 && bytes != [0, 0, 0, 1, 1];
    let decoded = ParagraphRules::read(bytes);
    assert_eq!(decoded.is_some(), valid, "{bytes:?}");
    if let Some(value) = decoded {
        assert_eq!(value.stored(), Some(bytes));
    }
}

#[test] // R3. Only an actual move promotes a generated page.
fn moving_a_continuation_promotes_it_in_the_same_undo_group() -> Result<(), String> {
    use verity_document::{Outcome, PageRole};
    let host = id(3)?;
    let role = PageRole::Continuation { owner: id(101)? };
    let (doc, _) = done(&linked()?, Change::SetPageRole(host, role))?;
    assert_eq!(
        doc.apply(Change::MovePage(host, 0)),
        Ok(Outcome::NothingToDo)
    );
    assert_eq!(
        doc.promotion(host),
        Ok(Some(Change::SetPageRole(host, PageRole::Authored)))
    );
    let (moved, writes) = done(&doc, Change::MovePage(host, 1))?;
    assert_eq!(
        moved.page_facts(host).map(|page| &page.role),
        Ok(&PageRole::Authored)
    );
    assert_eq!(moved.replay(&writes, Direction::Backward), Ok(doc));
    Ok(())
}

fn two_stories() -> Result<Document, String> {
    let other = Story {
        key: "Sidebar".into(),
        paragraphs: vec![id(105)?],
        frames: vec![id(106)?],
    };
    let second = Frame {
        page: id(4)?,
        ..frame()?
    };
    let writes = [
        (id(104)?, Own::Story(other)),
        (id(105)?, Own::Paragraph(sample())),
        (id(106)?, Own::Frame(second)),
    ]
    .map(|(id, own)| {
        Write::Made(Row {
            id,
            own,
            order: vec![],
        })
    });
    linked()?
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))
}

#[test] // D9. Occupancy is local to the page and assignment is exclusive.
fn only_the_assigned_story_can_use_a_reserved_host() -> Result<(), String> {
    use verity_document::PageRole;
    let doc = two_stories()?;
    let owner = id(101)?;
    let other = id(104)?;
    let host = id(3)?;
    let docket = Identity::STARTING_DOCKET;
    assert_eq!(
        doc.check_page_frames(host, None),
        Err(Refusal::PageOccupied(host))
    );
    assert_eq!(
        doc.check_page_frames(host, Some(other)),
        Err(Refusal::PageOccupied(host))
    );
    assert_eq!(doc.check_page_frames(host, Some(owner)), Ok(()));
    assert_eq!(doc.story_hosts(owner, host), Err(Refusal::WrongKind(host)));
    let extra = Frame {
        key: "Next".into(),
        ..frame()?
    };
    for allowed_owner in [Some(owner), Some(other), None] {
        let role = PageRole::Reserved {
            purpose: None,
            allowed_owner,
        };
        let (reserved, _) = done(&doc, Change::SetPageRole(host, role))?;
        let attach = Change::AttachFrame(owner, 1, extra.clone());
        if allowed_owner == Some(owner) {
            assert_eq!(
                reserved.story_hosts(owner, docket),
                Ok(vec![(id(103)?, host)])
            );
            let (next, _) = done(&reserved, attach)?;
            assert_eq!(next.check_page_frames(host, Some(owner)), Ok(()));
        } else {
            assert_eq!(
                reserved.story_hosts(owner, docket),
                Err(Refusal::PageProtected(host))
            );
            assert_eq!(reserved.apply(attach), Err(Refusal::PageProtected(host)));
        }
    }
    Ok(())
}

#[test] // R3. Flow rules are part of each reversible draft.
fn undo_restores_paragraph_rules() -> Result<(), String> {
    use verity_document::story::ParagraphRules;
    let doc = start()?;
    let draft =
        Draft::new(&doc, Identity::STARTING_DOCKET, "Headline").map_err(|e| format!("{e:?}"))?;
    let mut session = Session::new(draft);
    let rules = ParagraphRules::read([1, 1, 0, 2, 2]).ok_or("rules")?;
    let review = session
        .preview([Action::Rules(0, rules)])
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(session.accept(review), Ok(true));
    let current = |session: &Session<'_>| session.current().paragraphs().first().map(|p| p.rules());
    assert_eq!(current(&session), Some(rules));
    assert!(session.undo());
    assert_eq!(current(&session), Some(ParagraphRules::default()));
    assert!(session.redo());
    assert_eq!(current(&session), Some(rules));
    Ok(())
}
