//! Cold flow refusals are atomic even after a continuation was staged.
use super::*;
use verity_document::{
    publication::{ColorSpec, FormatSpan, Paragraph, ProvenanceSpan},
    story::Position,
};
use verity_studio::pagination::{Fit, LinkedRun, linked_flow};

fn paragraph() -> Paragraph {
    Paragraph {
        text: "a\u{e9}b".into(),
        rules: verity_document::story::ParagraphRules::default(),
        style: [0; 9],
        heights: vec![],
        advances: vec![],
        formats: vec![FormatSpan {
            end: 4,
            face: [0; 3],
            tracking: 0,
            color: ColorSpec::DeviceCmyk([0; 4]),
        }],
        provenance: vec![ProvenanceSpan {
            origin: 1,
            end: 4,
            offset: 0,
        }],
    }
}

#[test]
fn checked_source_replacement() -> Test {
    let doc = setup()?;
    let key = id(102)?;
    let mut bad = paragraph();
    bad.formats.first_mut().ok_or("format")?.end = 2;
    assert_eq!(
        doc.apply(Change::SetParagraph(key, Box::new(bad))),
        Err(Refusal::FormatOutOfRange(Some(key)))
    );
    assert_eq!(
        doc.apply(Change::SetParagraph(FRONT, Box::new(paragraph()))),
        Err(Refusal::WrongKind(FRONT))
    );
    let change = Change::SetParagraph(key, Box::new(paragraph()));
    let (after, writes) = done(&doc, change.clone())?;
    assert_eq!(after.apply(change), Ok(Outcome::NothingToDo));
    assert_eq!(after.replay(&writes, Direction::Backward), Ok(doc));
    Ok(())
}

#[test]
fn stalled_and_invalid_breaks_spend_nothing() -> Test {
    let doc = setup()?;
    let owner = id(101)?;
    let focus = doc.pages().next().ok_or("first")?;
    let session = Session::new(doc.clone(), Some(focus)).map_err(|e| format!("{e:?}"))?;
    let run = LinkedRun {
        owner,
        docket: FRONT,
        defaults: DEFAULTS,
    };
    let edits = [Change::SetParagraph(id(102)?, Box::new(paragraph()))];
    let measure_once = |_: &Document| {
        Ok(Fit {
            pages: vec![focus],
            ends: vec![1],
            remainder: Some(Position(0, 1)),
        })
    };
    let mut count = 0usize;
    let mut measure = |doc: &Document| {
        count = count.saturating_add(1);
        measure_once(doc)
    };
    let frame = |_: &Document, page| {
        Ok(make(&Fragment {
            owner,
            page,
            end: 0,
        }))
    };
    let blocked = session.prepare(&edits, LIMITS, |input| {
        linked_flow(&input, run, &mut measure, frame)
    });
    assert!(matches!(blocked.err(), Some(Error::Measurement(_))));
    assert_eq!(count, 2);
    let limit = session.prepare(&edits, Limits { pages: 0, ..LIMITS }, |input| {
        linked_flow(&input, run, measure_once, frame)
    });
    assert_eq!(limit.err(), Some(Error::PageLimit));
    for (end, remainder) in [
        (2, Some(Position(0, 2))),
        (3, None),
        (1, Some(Position(1, 0))),
    ] {
        let invalid = |_: &Document| {
            Ok(Fit {
                pages: vec![focus],
                ends: vec![end],
                remainder,
            })
        };
        let bad = session.prepare(&edits, LIMITS, |input| {
            linked_flow(&input, run, invalid, frame)
        });
        assert!(bad.is_err());
    }
    assert_eq!(session.document(), &doc);
    assert_eq!(session.history_depth(), (0, 0));
    assert!(!session.dirty());
    Ok(())
}

#[test]
fn sparse_fit_grows_after_the_chain_with_inherited_format() -> Test {
    use verity_document::{PageFormat, fixtures::length};
    let doc = setup()?;
    let first = doc.pages().next().ok_or("first")?;
    let second = doc.pages().nth(1).ok_or("second")?;
    let doc = story::with_story(&doc, 301, &[first, second])?;
    let doc = done(
        &doc,
        Change::MakeFormat(PageFormat {
            border_width: length(3)?,
        }),
    )?
    .0;
    let format = id(doc.snapshot().counter)?;
    let owner = id(301)?;
    let defaults = DocketPagination {
        continuation_format: Some(format),
        ..DEFAULTS
    };
    let run = LinkedRun {
        owner,
        docket: FRONT,
        defaults,
    };
    let session = Session::new(doc.clone(), Some(first)).map_err(|e| format!("{e:?}"))?;
    let edits = [Change::SetParagraph(id(302)?, Box::new(paragraph()))];
    let measure = |draft: &Document| sparse(draft, owner);
    let frame = |doc: &Document, page| {
        assert_eq!(doc.page_format(page)?, Some(format));
        Ok(make(&Fragment {
            owner,
            page,
            end: 5,
        }))
    };
    let review = session
        .prepare(&edits, LIMITS, |input| {
            linked_flow(&input, run, measure, frame)
        })
        .map_err(|e| format!("{e:?}"))?;
    let Outcome::Done(after, ..) = review.outcome() else {
        return Err("growth".into());
    };
    let last = after.pages().nth(2).ok_or("last")?;
    assert_eq!(chain(after, owner)?, [first, second, last]);
    assert!(
        review
            .layout()
            .fragments
            .iter()
            .map(|f| f.page)
            .eq([second, last])
    );
    assert_eq!(session.document(), &doc);
    Ok(())
}

fn sparse(draft: &Document, owner: Identity) -> Result<Fit, Error> {
    let pages = draft
        .story_hosts(owner, FRONT)?
        .into_iter()
        .skip(1)
        .map(|(_, p)| p)
        .collect::<Vec<_>>();
    let more = pages.len() == 1;
    let ends = if more { vec![1] } else { vec![1, 5] };
    Ok(Fit {
        pages,
        ends,
        remainder: more.then_some(Position(0, 1)),
    })
}

#[test]
fn manual_remainders_require_a_count_owner_and_boundary() -> Test {
    use verity_studio::pagination::Pass;
    let owner = id(101)?;
    let session = Session::new(setup()?, None).map_err(|e| format!("{e:?}"))?;
    let edits = [Change::SetParagraph(id(102)?, Box::new(paragraph()))];
    let check = |story, count: Option<usize>, byte| {
        session.prepare(&edits, LIMITS, |_| {
            let mut pass = Pass::default();
            pass.layout
                .unplaced
                .extend(count.map(|n| ((story, FRONT), n)));
            pass.layout
                .remainders
                .insert((story, FRONT), Position(0, byte));
            Ok(pass)
        })
    };
    for (story, n, byte) in [
        (owner, None, 1),
        (owner, Some(0), 1),
        (FRONT, Some(1), 0),
        (owner, Some(1), 2),
    ] {
        assert_eq!(
            check(story, n, byte).err(),
            Some(Error::InvalidPlacement(story))
        );
    }
    check(owner, Some(1), 3).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

#[test]
fn internal_page_breaks_must_leave_a_scalar_or_consume_the_separator() -> Test {
    let doc = setup()?;
    let first = doc.pages().next().ok_or("first")?;
    let second = doc.pages().nth(1).ok_or("next")?;
    let doc = story::with_story(&doc, 301, &[first, second])?;
    let owner = id(301)?;
    let run = LinkedRun {
        owner,
        docket: FRONT,
        defaults: DEFAULTS,
    };
    let session = Session::new(doc, None).map_err(|e| format!("{e:?}"))?;
    let edits = [Change::SetParagraph(id(302)?, Box::new(paragraph()))];
    let fit = |end| {
        Ok(Fit {
            pages: vec![first, second],
            ends: vec![end, 5],
            remainder: None,
        })
    };
    let check = |end| {
        session.prepare(&edits, LIMITS, |input| {
            linked_flow(&input, run, |_| fit(end), |_, _| Err(Error::PassLimit))
        })
    };
    for bad in [2, 4] {
        assert_eq!(check(bad).err(), Some(Error::InvalidPlacement(id(302)?)));
    }
    check(3).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

#[test]
fn using_an_existing_continuation_spends_no_new_page_budget() -> Test {
    let source = book()?;
    let first = source.pages().next().ok_or("first")?;
    let second = source.pages().nth(1).ok_or("second")?;
    let owner = id(101)?;
    let source = story::with_story(&source, 101, &[first])?;
    let source = done(
        &source,
        Change::SetPageRole(second, PageRole::Continuation { owner }),
    )?
    .0;
    let defaults = DocketPagination {
        overflow: Overflow::Automatic,
        ..DEFAULTS
    };
    let source = done(&source, Change::SetPagination(FRONT, defaults))?.0;
    let run = LinkedRun {
        owner,
        docket: FRONT,
        defaults,
    };
    let session = Session::new(source, Some(first)).map_err(|e| format!("{e:?}"))?;
    let edits = [Change::SetParagraph(id(102)?, Box::new(paragraph()))];
    let measure = |doc: &Document| {
        let more = doc.story_hosts(owner, FRONT)?.len() == 1;
        Ok(Fit {
            pages: if more {
                vec![first]
            } else {
                vec![first, second]
            },
            ends: if more { vec![1] } else { vec![1, 5] },
            remainder: more.then_some(Position(0, 1)),
        })
    };
    let frame = |_: &Document, page| {
        Ok(make(&Fragment {
            owner,
            page,
            end: 5,
        }))
    };
    let review = session
        .prepare(&edits, Limits { pages: 0, ..LIMITS }, |input| {
            linked_flow(&input, run, measure, frame)
        })
        .map_err(|e| format!("{e:?}"))?;
    let Outcome::Done(after, ..) = review.outcome() else {
        return Err("missing frame".into());
    };
    assert_eq!(chain(after, owner)?, [first, second]);
    Ok(())
}
