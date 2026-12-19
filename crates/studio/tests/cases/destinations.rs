//! C9a keeps the target, page, physical position and printed label distinct.
use super::story;
use verity_document::fixtures::{done, page, start};
use verity_document::{
    Change, Direction, DocketFacts, DocketPagination, Document, Facing, Identity, NumberStyle,
    Numbering, Opening, Visibility,
};
use verity_studio::pagination::{
    Destinations, Error, Layout, Limits, Pass, Reading, Reference, Session, confirm_destinations,
    confirm_sequence, protection::Target,
};

type Test<T = ()> = Result<T, String>;
const FRONT: Identity = Identity::STARTING_DOCKET;
const POLICY: DocketPagination = DocketPagination::legacy(Facing::Single, 1);
const LIMITS: Limits = Limits {
    passes: 6,
    pages: 1,
};
const EXPLAIN: fn(Error) -> String = |e| e.message(|_| None);

fn id(n: u64) -> Test<Identity> {
    Identity::new(n).ok_or_else(|| "Missing identity".into())
}

// Identical heading text and repeated Roman folios either side of a blank.
fn issue() -> Test<Document> {
    let policy = DocketPagination {
        opening_page: Opening::Right,
        number_style: NumberStyle::LowerRoman,
        numbering: Numbering::Restart,
        ..POLICY
    };
    let front = DocketPagination {
        folio_visibility: Visibility::Hide,
        ..policy
    };
    let body = DocketFacts {
        name: "Body".into(),
        pagination: policy,
    };
    let doc = done(&start()?, Change::SetPagination(FRONT, front))?.0;
    let doc = done(&doc, Change::AddDocket(body, 1))?.0;
    let second = doc.dockets().nth(1).ok_or("Missing docket")?;
    let doc = done(&doc, Change::AddPage(FRONT, 0, page()?))?.0;
    let doc = done(&doc, Change::AddPage(second, 0, page()?))?.0;
    let hosts: Vec<_> = doc.pages().collect();
    let doc = story::with_story(&doc, 101, &hosts)?;
    let mut doc = story::with_story(&doc, 201, hosts.get(..1).ok_or("Missing front")?)?;
    for p in [102, 202] {
        doc = done(
            &doc,
            Change::SetParagraph(id(p)?, Box::new(story::paragraph())),
        )?
        .0;
    }
    Ok(doc)
}

fn layout(at: u64) -> Test<Layout> {
    let mut result = Layout::default();
    let places = &mut result.placements;
    for (owner, frame) in [(101, 103), (201, 203)] {
        places
            .content(Target::Story(id(owner)?), id(owner)?, id(frame)?)
            .map_err(EXPLAIN)?;
    }
    places
        .content(Target::Paragraph(id(102)?), id(101)?, id(at)?)
        .map_err(EXPLAIN)?;
    places
        .content(Target::Paragraph(id(202)?), id(201)?, id(203)?)
        .map_err(EXPLAIN)?;
    Ok(result)
}

fn blanks(sides: &[verity_studio::pagination::Side]) -> Vec<Identity> {
    sides
        .iter()
        .filter(|s| s.page.is_none())
        .map(|s| s.docket)
        .collect()
}

fn project(doc: &Document, layout: &Layout) -> Result<Destinations, Error> {
    confirm_destinations(doc, doc, (2, POLICY), |_, sides| {
        let mut result = layout.clone();
        result.blanks = blanks(sides);
        Ok((result, false))
    })
    .map(|(_, table)| table)
}

#[test]
fn a_legacy_sequence_uses_only_visible_pages_in_the_supplied_order() -> Test {
    let doc = issue()?;
    let mut pages: Vec<_> = doc.pages().collect();
    pages.reverse();
    let first = *pages.first().ok_or("First")?;
    let second = *pages.last().ok_or("Last")?;
    let read = |pages: &[Identity]| {
        confirm_sequence(&doc, Reading::Magazine(pages), 2, |_| {
            Ok((Layout::default(), false))
        })
    };
    let table = read(&pages).map_err(EXPLAIN)?;
    assert_eq!(table.side_count(), 2);
    for (page, label, right) in [(first, "1", true), (second, "2", false)] {
        let side = table.resolve(&Target::Page(page)).map_err(EXPLAIN)?.side;
        assert_eq!(side.label, label);
        assert_eq!(side.right, right);
        assert!(side.visible);
    }
    let single = read(&[first]).map_err(EXPLAIN)?;
    assert_eq!(single.side_count(), 1);
    assert!(single.resolve(&Target::Page(second)).is_err());
    assert_eq!(read(&[first, first]), Err(Error::InvalidPlacement(first)));
    assert!(read(&[FRONT]).is_err());
    assert_eq!(
        project(&doc, &layout(104)?).map_err(EXPLAIN)?.side_count(),
        3
    );
    let numbered = |pages: &[Identity]| {
        confirm_sequence(&doc, Reading::Dockets(pages, POLICY), 2, |sides| {
            Ok((
                Layout {
                    blanks: blanks(sides),
                    ..Layout::default()
                },
                false,
            ))
        })
    };
    assert!(numbered(&pages).is_err());
    assert!(numbered(&[first, first]).is_err());
    let body = numbered(&[first]).map_err(EXPLAIN)?;
    let destination = body.resolve(&Target::Page(first)).map_err(EXPLAIN)?;
    assert_eq!(body.side_count(), 1);
    assert_eq!(destination.side.label, "i");
    assert!(destination.side.right);
    assert!(destination.side.visible);
    Ok(())
}

#[test]
fn moved_heading_waits_for_confirmation_even_when_both_labels_are_i() -> Test {
    let doc = issue()?;
    let original = doc.snapshot();
    let mut passes = [layout(103)?, layout(104)?, layout(104)?].into_iter();
    let (_, table) = confirm_destinations(&doc, &doc, (3, POLICY), |_, sides| {
        assert_eq!(sides.len(), 3);
        assert_eq!(sides.get(1).and_then(|s| s.page), None);
        let mut pass = passes.next().ok_or(Error::PassLimit)?;
        pass.blanks = blanks(sides);
        Ok((pass, false))
    })
    .map_err(EXPLAIN)?;
    assert!(passes.next().is_none());
    let key = Target::Paragraph(id(102)?);
    let heading = table.resolve(&key).map_err(EXPLAIN)?;
    let other = table
        .resolve(&Target::Paragraph(id(202)?))
        .map_err(EXPLAIN)?;
    assert_eq!(heading.target, &key);
    assert_eq!((heading.physical, other.physical), (3, 1));
    assert_ne!(heading.page, other.page);
    assert_eq!(heading.side.label, "i");
    assert_eq!(other.side.label, heading.side.label);
    assert!(heading.side.visible && !other.side.visible);
    assert!(heading.side.right && other.side.right);
    assert_eq!(
        table
            .resolve(&Target::Story(id(101)?))
            .map_err(EXPLAIN)?
            .page,
        other.page
    );
    assert_eq!(
        table
            .resolve(&Target::Page(heading.page))
            .map_err(EXPLAIN)?
            .side,
        heading.side
    );
    assert_eq!(doc.snapshot(), original);
    Ok(())
}

#[test]
fn missing_wrong_kind_and_unplaced_targets_cannot_bind_by_label() -> Test {
    let doc = issue()?;
    let table = project(&doc, &Layout::default()).map_err(EXPLAIN)?;
    for key in [
        Target::Page(FRONT),
        Target::Paragraph(id(102)?),
        Target::Paragraph(id(101)?),
        Target::Story(id(999)?),
        Target::Object("unknown".into()),
    ] {
        let Err(error) = table.resolve(&key) else {
            return Err("Unexpected destination".into());
        };
        assert!(
            error
                .message(|_| Some("Heading".into()))
                .contains("destination")
        );
        assert_eq!(error, Error::MissingDestination(key));
    }
    Ok(())
}

#[test]
fn a_foreign_frame_or_a_conflicting_reference_stops_the_table() -> Test {
    let doc = issue()?;
    assert_eq!(
        project(&doc, &layout(203)?),
        Err(Error::InvalidPlacement(id(203)?))
    );
    let mut foreign = Layout::default();
    let key = Target::Paragraph(id(202)?);
    foreign
        .placements
        .content(key.clone(), id(101)?, id(103)?)
        .map_err(EXPLAIN)?;
    assert_eq!(project(&doc, &foreign), Err(Error::MissingDestination(key)));
    let mut stale = layout(104)?;
    let first = doc.pages().next().ok_or("Missing page")?;
    stale.references.insert(
        id(102)?,
        Reference {
            page: first,
            folio: 1,
            label: "i".into(),
        },
    );
    assert_eq!(
        project(&doc, &stale),
        Err(Error::InvalidPlacement(id(102)?))
    );
    Ok(())
}

#[test]
fn object_occurrences_are_unique_and_archived_hosts_are_unavailable() -> Test {
    let doc = issue()?;
    let mut measures = layout(104)?;
    let first = doc.pages().next().ok_or("Missing page")?;
    let key = Target::Object("cover".into());
    measures
        .placements
        .object("cover".into(), first)
        .map_err(EXPLAIN)?;
    assert!(
        measures
            .placements
            .object("cover".into(), id(999)?)
            .is_err()
    );
    let table = project(&doc, &measures).map_err(EXPLAIN)?;
    assert_eq!(table.resolve(&key).map_err(EXPLAIN)?.page, first);
    measures
        .placements
        .object("lost".into(), id(999)?)
        .map_err(EXPLAIN)?;
    assert_eq!(
        project(&doc, &measures),
        Err(Error::InvalidPlacement(id(999)?))
    );
    Ok(())
}

#[test]
fn the_table_uses_the_settled_proposal_and_rejects_an_expired_review() -> Test {
    let doc = issue()?;
    let first = doc.pages().next().ok_or("Missing first page")?;
    let mut live = Session::new(doc, Some(first)).map_err(EXPLAIN)?;
    let measured = layout(103)?;
    let changes = [Change::AddPage(FRONT, 0, page()?)];
    let prepare = |edits: &[Change]| {
        live.prepare(edits, LIMITS, |input| {
            let mut layout = measured.clone();
            layout.blanks = blanks(&verity_studio::pagination::output_plan(
                input.candidate,
                POLICY,
            )?);
            Ok(Pass {
                layout,
                ..Pass::default()
            })
        })
        .map_err(EXPLAIN)
    };
    let baseline = prepare(&[])?;
    let proposed = prepare(&changes)?;
    let key = Target::Paragraph(id(102)?);
    let before = live.destinations(&baseline, POLICY).map_err(EXPLAIN)?;
    let after = live.destinations(&proposed, POLICY).map_err(EXPLAIN)?;
    assert_eq!(before.resolve(&key).map_err(EXPLAIN)?.physical, 1);
    let moved = after.resolve(&key).map_err(EXPLAIN)?;
    assert_eq!((moved.page, moved.physical), (first, 2));
    assert!(!moved.side.right);
    assert_eq!(moved.side.label, "ii");
    assert_eq!(live.history_depth(), (0, 0));
    assert!(!live.dirty());
    assert!(live.apply(proposed, Some(first)).map_err(EXPLAIN)?);
    assert!(live.replay(Direction::Backward).map_err(EXPLAIN)?);
    assert_eq!(live.destinations(&baseline, POLICY), Err(Error::Stale));
    assert_eq!(live.history_depth(), (0, 1));
    Ok(())
}

#[test]
fn pending_or_alternating_hosts_do_not_publish_partial_results() -> Test {
    let doc = issue()?;
    let before = doc.snapshot();
    let mut changes = [layout(103)?, layout(104)?, layout(103)?].into_iter();
    let cycle = confirm_destinations(&doc, &doc, (3, POLICY), |_, _| {
        Ok((changes.next().ok_or(Error::PassLimit)?, false))
    });
    assert_eq!(
        cycle,
        Err(Error::Cycle {
            target: Some(id(102)?),
            folios: vec![]
        })
    );
    let pending = confirm_destinations(&doc, &doc, (3, POLICY), |_, _| {
        Ok((Layout::default(), true))
    });
    assert_eq!(pending, Err(Error::PassLimit));
    assert_eq!(doc.snapshot(), before);
    Ok(())
}

#[test]
fn every_reference_agrees_with_the_resolved_side_even_when_hidden() -> Test {
    let doc = issue()?;
    let first = doc.pages().next().ok_or("Missing page")?;
    let mut measure = layout(103)?;
    let reference = Reference {
        page: first,
        folio: 1,
        label: "i".into(),
    };
    for target in [first, id(101)?, id(102)?] {
        measure.references.insert(target, reference.clone());
    }
    let table = project(&doc, &measure).map_err(EXPLAIN)?;
    assert!(
        !table
            .resolve(&Target::Page(first))
            .map_err(EXPLAIN)?
            .side
            .visible
    );
    for wrong in [
        Reference {
            folio: 2,
            ..reference.clone()
        },
        Reference {
            label: "1".into(),
            ..reference.clone()
        },
    ] {
        measure.references.insert(first, wrong);
        assert_eq!(project(&doc, &measure), Err(Error::InvalidPlacement(first)));
    }
    Ok(())
}

#[test]
fn a_stale_blank_list_cannot_produce_a_table() -> Test {
    let doc = issue()?;
    let missing = confirm_destinations(&doc, &doc, (2, POLICY), |_, _| {
        Ok((Layout::default(), false))
    });
    assert!(matches!(missing, Err(Error::Measurement(_))));
    Ok(())
}
