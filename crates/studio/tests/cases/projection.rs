//! Read-only C4 confirmation of orders supplied by the native archive.
use super::*;
use verity_studio::pagination::{Layout, confirm_projection};

#[test]
fn projected_pages_need_matching_breaks_and_no_pending_work() -> Test {
    let short = book()?;
    let Outcome::Done(full, ..) = short
        .apply(Change::AddPage(FRONT, 2, page()?))
        .map_err(|e| format!("{e:?}"))?
    else {
        return Err("Missing page".into());
    };
    let snapshots = (full.snapshot(), short.snapshot());
    let host = first(&short)?;
    let mut impacts = vec![];
    let mut breaks = [(8, false), (11, false), (11, true), (11, false)].into_iter();
    let layout = confirm_projection(&full, &short, 4, |input| {
        assert_eq!(input.candidate, &short);
        assert_eq!(input.source, &short);
        assert_eq!(input.limits.pages, 0);
        impacts.push(input.page_count_changed.clone());
        let (end, pending) = breaks.next().ok_or(Error::PassLimit)?;
        let mut layout = Layout::default();
        layout.fragments.push(Fragment {
            owner: FRONT,
            page: host,
            end,
        });
        Ok((layout, pending))
    })
    .map_err(EXPLAIN)?;
    assert_eq!(
        impacts,
        [
            BTreeSet::from([FRONT]),
            BTreeSet::new(),
            BTreeSet::new(),
            BTreeSet::new()
        ]
    );
    assert_eq!(layout.fragments.first().map(|f| f.end), Some(11));
    assert_eq!(
        confirm_projection(&full, &short, 1, |_| Ok((Layout::default(), false))),
        Err(Error::PassLimit)
    );
    assert_eq!((full.snapshot(), short.snapshot()), snapshots);
    Ok(())
}

#[test]
fn projected_cycles_and_refused_final_measurements_return_no_layout() -> Test {
    let doc = book()?;
    let target = first(&doc)?;
    let before = doc.snapshot();
    let mut values = [99, 100, 99].into_iter();
    let cycle = confirm_projection(&doc, &doc, 4, |input| {
        assert!(input.page_count_changed.is_empty());
        let folio = values.next().ok_or(Error::PassLimit)?;
        let mut layout = Layout::default();
        layout.references.insert(
            target,
            Reference {
                page: target,
                folio,
                label: folio.to_string(),
            },
        );
        Ok((layout, false))
    });
    assert_eq!(
        cycle,
        Err(Error::Cycle {
            target: Some(target),
            folios: vec![99, 100]
        })
    );

    let mut calls = [
        Ok((Layout::default(), false)),
        Err(Error::Measurement("Overset".into())),
    ]
    .into_iter();
    let refused = confirm_projection(&doc, &doc, 2, |_| calls.next().ok_or(Error::PassLimit)?);
    assert_eq!(refused, Err(Error::Measurement("Overset".into())));
    assert_eq!(doc.snapshot(), before);
    Ok(())
}
