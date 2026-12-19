//! Docket source acceptance on the six-part publication and exact grid limits.
#[path = "code/physical.rs"]
mod physical;
#[path = "code/picture_trial.rs"]
mod picture_trial;
use super::story;
use std::collections::BTreeSet;
use verity_document::fixtures::{book, done, length, start};
use verity_document::{
    Change, Direction, Document, Identity, Outcome, PageFormat, PageSize, Write,
};
use verity_studio::code::{
    Diagnostic, format_docket, plan_docket_edit, plan_with_verified_empty_pages,
};

type Test<T = ()> = Result<T, String>;
const FRONT: Identity = Identity::STARTING_DOCKET;
fn explain(error: Diagnostic) -> String {
    error.reason
}
fn id(n: u64) -> Test<Identity> {
    Identity::new(n).ok_or_else(|| "test ID".into())
}

fn protected(doc: &Document, page: Identity) -> Test<Document> {
    story::with_story(doc, 101, &[page])
}

fn fixture() -> Test<(Document, Identity, Identity)> {
    let mut doc = book()?;
    let mut make = |n| -> Test<Identity> {
        let (next, writes) = done(
            &doc,
            Change::MakeFormat(PageFormat {
                border_width: length(n)?,
            }),
        )?;
        doc = next;
        let [Write::Made(row)] = writes.as_slice() else {
            return Err("missing format".into());
        };
        Ok(row.id)
    };
    let a = make(2)?;
    let b = make(3)?;
    let cover = doc.pages().next().ok_or("cover")?;
    let linked = done(&doc, Change::LinkFormat(vec![cover], Some(a)))?.0;
    Ok((protected(&linked, cover)?, a, b))
}

fn unchanged(doc: &Document, docket: Identity, text: &str) -> Test {
    let plan = plan_docket_edit(doc, docket, text).map_err(explain)?;
    assert!(plan.changes().is_empty());
    assert_eq!(plan.checked_outcome(doc), Ok(Outcome::NothingToDo));
    Ok(())
}

#[test]
fn six_dockets_and_escaped_names_round_trip() -> Test {
    let (doc, _, _) = fixture()?;
    let doc = done(
        &doc,
        Change::RenameDocket(
            FRONT,
            "RÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â©sumÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â© \"A\" \\ #p3".into(),
        ),
    )?
    .0;
    let before = doc.snapshot();
    assert_eq!(doc.dockets().count(), 6);
    assert_eq!(doc.pages().count(), 30);
    for docket in doc.dockets() {
        let text = format_docket(&doc, docket)?;
        unchanged(&doc, docket, &text)?;
        unchanged(&doc, docket, &text.replace('\n', "\r\n\t"))?;
    }
    let text = format_docket(&doc, FRONT)?;
    assert!(text.contains("RÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â©sumÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â© \\\"A\\\" \\\\ #p3"));
    assert!(text.contains(&format!("#p{}", doc.pages().next().ok_or("page")?.value())));
    let metric = text
        .replace("595.275591pt", "210mm")
        .replace("841.889764pt", "297mm");
    assert!(metric.contains("210mm x 297mm"));
    unchanged(&doc, FRONT, &metric)?;
    assert_eq!(doc.snapshot(), before);
    Ok(())
}

#[test]
fn single_step_limit_legacy_counts_and_inches() -> Test {
    let mut doc = start()?;
    for (i, (w, h)) in [(1, 9_007_199_254_740_991), (640, 840), (3_657_600, 50_800)]
        .into_iter()
        .enumerate()
    {
        let size = PageSize {
            width: length(w)?,
            height: length(h)?,
        };
        doc = done(&doc, Change::AddPage(FRONT, i, size))?.0;
    }
    let text = format_docket(&doc, FRONT)?;
    assert!(text.contains("0.00002pt x "));
    assert!(text.contains("0.012598pt x 0.016535pt"));
    assert!(text.contains("72pt x 1pt"));
    unchanged(&doc, FRONT, &text.replace("72pt", "1.000 in"))?;
    unchanged(&doc, FRONT, &text.replace("72pt", "25.4mm"))
}

#[test]
fn one_trial_renames_moves_inserts_links_and_removes() -> Test {
    let (doc, a, b) = fixture()?;
    let docket = doc.dockets().nth(1).ok_or("second docket")?;
    let original = doc.row(docket).ok_or("owner")?.order().collect::<Vec<_>>();
    let [first, remove, last] = original.as_slice() else {
        return Err("three pages".into());
    };
    let before = doc.snapshot();
    let draft = format!(
        "docket #d{} \"New title\" {{
 facing: first-right first_number: 1
 page #p{} {{ size: 210mm x 297mm, format: #fmt{} }}
 page {{ size: 1in x 2in, format: #fmt{} }}
 page #p{} {{ size: 210mm x 297mm, format: none }}
 page {{ size: 640pt x 840pt, format: #fmt{} }}
}}",
        docket.value(),
        last.value(),
        a.value(),
        a.value(),
        first.value(),
        b.value()
    );
    let empty = BTreeSet::from([*remove]);
    let plan = plan_with_verified_empty_pages(&doc, docket, &draft, &empty).map_err(explain)?;
    assert!(plan.changes().contains(&Change::DeletePage(*remove)));
    assert!(plan.changes().contains(&Change::MovePage(*last, 0)));
    assert!(
        plan.changes()
            .contains(&Change::RenameDocket(docket, "New title".into()))
    );
    let controls = by_controls(&doc, plan.changes())?;
    let Outcome::Done(trial, writes, reads) = plan.checked_outcome(&doc)? else {
        return Err("no changes".into());
    };
    assert_eq!(trial.snapshot(), controls.snapshot());
    assert!(reads.is_empty());
    assert_eq!(doc.snapshot(), before);
    assert_eq!(trial.pages().count(), 31);
    assert!(trial.row(*remove).is_none());
    let pages = trial
        .row(docket)
        .ok_or("docket")?
        .order()
        .collect::<Vec<_>>();
    let [left, new_a, right, new_b] = pages.as_slice() else {
        return Err("four pages".into());
    };
    assert_eq!((left, right), (last, first));
    assert_ne!(new_a, new_b);
    assert!(doc.row(*new_a).is_none() && doc.row(*new_b).is_none());
    assert_eq!(trial.page_format(*new_a), Ok(Some(a)));
    assert_eq!(trial.page_format(*new_b), Ok(Some(b)));
    assert_eq!(trial.page_format(*left), Ok(Some(a)));
    for other in doc.dockets().filter(|&d| d != docket) {
        assert_eq!(format_docket(&trial, other)?, format_docket(&doc, other)?);
    }
    assert_eq!(trial.row(id(103)?), doc.row(id(103)?));
    replay(&trial, docket, &writes, &doc)
}

fn replay(trial: &Document, docket: Identity, writes: &[Write], original: &Document) -> Test {
    let reopened = Document::open(trial.snapshot()).map_err(|e| format!("{e:?}"))?;
    unchanged(&reopened, docket, &format_docket(trial, docket)?)?;
    let undone = reopened
        .replay(writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(undone.snapshot().rows, original.snapshot().rows);
    let redone = undone
        .replay(writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(trial.snapshot(), redone.snapshot());
    Ok(())
}

#[test]
fn detach_preserves_the_frame_and_stale_plan_cannot_run() -> Test {
    let (doc, a, _) = fixture()?;
    let text = format_docket(&doc, FRONT)?.replace(&format!("#fmt{}", a.value()), "none");
    let plan = plan_docket_edit(&doc, FRONT, &text).map_err(explain)?;
    let page = doc.pages().next().ok_or("page")?;
    assert_eq!(plan.changes(), [Change::LinkFormat(vec![page], None)]);
    let other = done(&doc, Change::SetTitle("Other".into()))?.0;
    assert_eq!(other.snapshot().counter, doc.snapshot().counter);
    assert!(plan.checked_outcome(&other).is_err());
    let result = plan_docket_edit(&doc, FRONT, &text)
        .map_err(explain)?
        .checked_outcome(&doc)?;
    let Outcome::Done(trial, _, _) = result else {
        return Err("missing detach".into());
    };
    assert_eq!(trial.row(id(103)?), doc.row(id(103)?));
    assert_eq!(trial.page_format(page), Ok(None));
    Ok(())
}

fn failure(doc: &Document, text: &str) -> Test<Diagnostic> {
    plan_docket_edit(doc, FRONT, text)
        .err()
        .ok_or_else(|| "Expected refusal".into())
}

#[test]
fn deletion_requires_external_verification_and_no_document_frame() -> Test {
    let (doc, _, _) = fixture()?;
    let before = doc.snapshot();
    let source = format_docket(&doc, FRONT)?;
    let omit = |line| {
        source
            .lines()
            .enumerate()
            .filter_map(|(i, s)| (i != line).then_some(s))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let missing = omit(11);
    let err = failure(&doc, &missing)?;
    assert!(err.reason.contains("incoming references"));
    assert_eq!((err.line, err.column), (12, 1));
    assert_eq!(missing.get(err.span), Some("}"));
    let cover = doc.pages().next().ok_or("cover")?;
    let draft = omit(10);
    let err = plan_with_verified_empty_pages(&doc, FRONT, &draft, &BTreeSet::from([cover]))
        .err()
        .ok_or("deleted frame")?;
    assert!(err.reason.contains("text frame"));
    assert_eq!((err.line, err.column), (12, 1));
    assert_eq!(doc.snapshot(), before);
    Ok(())
}

#[test]
fn exhausted_identity_on_last_insert_discards_rename_and_first_insert() -> Test {
    let mut saved = start()?.snapshot();
    saved.counter = 9_007_199_254_740_990;
    let doc = Document::open(saved.clone()).map_err(|e| format!("{e:?}"))?;
    let draft = "docket #d1 \"Renamed\" {\n facing: single\n first_number: 1\n page { size: 2in x 3in, format: none }\n page { size: 4in x 5in, format: none }\n}";
    let err = failure(&doc, draft)?;
    assert_eq!((err.line, err.column), (5, 2));
    assert_eq!(draft.get(err.span), Some("page"));
    assert!(err.reason.contains("identities"));
    assert_eq!(doc.snapshot(), saved);
    Ok(())
}

#[test]
fn exact_spans_for_invalid_references_fields_and_units() -> Test {
    let (doc, _, _) = fixture()?;
    let text = format_docket(&doc, FRONT)?;
    let first = doc.pages().next().ok_or("cover")?.value();
    let second = doc.pages().nth(1).ok_or("second")?.value();
    let other = doc.pages().nth(2).ok_or("third")?.value();
    for (from, to, bad, line, column) in [
        ("#d1", "#d2", "#d2", 1, 8),
        ("#d1", "#p1", "#p1", 1, 8),
        ("single", "invalid", "invalid", 2, 11),
        ("numbering: 1", "numbering: 0", "0", 3, 14),
        ("numbering: 1", "numbering: 1000000", "1000000", 3, 14),
        ("595.275591pt", "641pt", "641pt", 11, 20),
        ("595.275591pt", "210px", "210px", 11, 20),
        ("595.275591pt", "1..2mm", "1..2mm", 11, 20),
        ("595.275591pt", "0pt", "0pt", 11, 20),
    ] {
        let draft = text.replacen(from, to, 1);
        let error = failure(&doc, &draft)?;
        assert_eq!((error.line, error.column), (line, column), "{draft}");
        assert_eq!(draft.get(error.span), Some(bad));
    }
    for bad in [
        format!("#p{first}"),
        format!("#p{other}"),
        "#p1".into(),
        "#d1".into(),
        "#p99999".into(),
    ] {
        let draft = text.replace(&format!("#p{second}"), &bad);
        let error = failure(&doc, &draft)?;
        assert_eq!((error.line, error.column), (12, 8));
        assert_eq!(draft.get(error.span), Some(bad.as_str()));
    }
    for bad in ["#fmt1", "#fmt9999", "#p1"] {
        let draft = text.replace("none", bad);
        let error = failure(&doc, &draft)?;
        assert_eq!(draft.get(error.span), Some(bad));
    }
    Ok(())
}

#[test]
fn no_prefix_parsing_and_unicode_columns() -> Test {
    let doc = start()?;
    let before = doc.snapshot();
    let text = "docket #d1 \"ÃƒÆ’Ã‚Â©ÃƒÂ°Ã…Â¸Ã‚Â§Ã¢â€šÂ¬\" { facing: single first_number: 1 }";
    unchanged(&doc, FRONT, &format_docket(&doc, FRONT)?)?;
    let draft = format!("{text} trailing");
    let error = failure(&doc, &draft)?;
    assert_eq!(
        (error.line, error.column),
        (1, text.chars().count().saturating_add(2))
    );
    assert_eq!(draft.get(error.span), Some("trailing"));
    for bad in [
        "",
        "page",
        "docket \"missing\"",
        "docket #d1 \"open",
        "docket #d1 \"bad\\q\"",
        text.trim_end_matches('}'),
    ] {
        assert!(plan_docket_edit(&doc, FRONT, bad).is_err());
    }
    assert_eq!(before, doc.snapshot());
    Ok(())
}

fn by_controls(doc: &Document, changes: &[Change]) -> Test<Document> {
    let mut current = doc.clone();
    for change in changes {
        current = done(&current, change.clone())?.0;
    }
    Ok(current)
}

#[test]
fn deletion_protection() -> Test {
    use verity_document::{PageRole, Refusal};
    let (doc, _, _) = fixture()?;
    let cover = doc.pages().next().ok_or("cover")?;
    let occupied = Refusal::PageOccupied(cover);
    assert_eq!(doc.apply(Change::DeletePage(cover)), Err(occupied));
    assert_eq!(occupied.name(), "page_occupied");
    assert_eq!(occupied.thing(), Some(cover));
    let docket = doc.dockets().nth(1).ok_or("docket")?;
    let pages = doc.row(docket).ok_or("row")?.order().collect::<Vec<_>>();
    let last = *pages.last().ok_or("last")?;
    let draft = format!(
        "docket #d{} \"New\" {{ facing: first-right first_number: 1 }}",
        docket.value()
    );
    let empty = BTreeSet::from_iter(pages);
    for role in [
        PageRole::Reserved {
            purpose: None,
            allowed_owner: None,
        },
        PageRole::Reserved {
            purpose: None,
            allowed_owner: Some(id(101)?),
        },
        PageRole::Continuation { owner: id(101)? },
    ] {
        let busy = done(&doc, Change::SetPageRole(cover, role.clone()))?.0;
        assert_eq!(busy.apply(Change::DeletePage(cover)), Err(occupied));
        let base = done(&doc, Change::SetPageRole(last, role))?.0;
        let session = verity_studio::pagination::Session::new(base.clone(), Some(last))
            .map_err(|e| format!("{e:?}"))?;
        let refusal = Refusal::PageProtected(last);
        assert_eq!(base.apply(Change::DeletePage(last)), Err(refusal));
        let err = plan_with_verified_empty_pages(session.document(), docket, &draft, &empty)
            .err()
            .ok_or("deleted protected page")?;
        assert_eq!(draft.get(err.span), Some("}"));
        assert_eq!(
            err.reason,
            format!("Page #p{}. {}", last.value(), refusal.sentence())
        );
        assert_eq!(session.document(), &base);
        assert_eq!(session.focus(), Some(last));
        assert_eq!(session.history_depth(), (0, 0));
    }
    Ok(())
}
