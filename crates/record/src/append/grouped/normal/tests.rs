//! Independent list-splice oracle and cancellation controls.
//! Used by: grouped normal form tests.
use super::Step;

fn push(kept: &mut Vec<Step>, write: Write) {
    super::push(kept, Step::capture(write, &mut None));
}
use verity_document::{Identity, Own, ProjectFacts, Write};

fn list(at: usize, old: &[Identity], new: &[Identity]) -> Write {
    Write::List {
        id: Identity::PROJECT,
        list: 1,
        place: at,
        earlier: old.to_vec(),
        new: new.to_vec(),
    }
}

fn run(input: &[Identity], writes: &[Write], back: bool) -> Result<Vec<Identity>, String> {
    let mut result = input.to_vec();
    for w in writes {
        let Write::List {
            place,
            earlier,
            new,
            ..
        } = w
        else {
            return Err("expected list".into());
        };
        let (before, after) = if back { (new, earlier) } else { (earlier, new) };
        let end = place.saturating_add(before.len());
        assert_eq!(result.get(*place..end), Some(before.as_slice()));
        result.splice(*place..end, after.iter().copied());
    }
    Ok(result)
}

fn options(input: &[Identity], fresh: &[Identity]) -> Result<Vec<Write>, String> {
    let mut writes = Vec::new();
    for at in 0..=input.len() {
        let suffix = input.get(at..).ok_or("start")?;
        for n in 0..=suffix.len() {
            let old = suffix.get(..n).ok_or("end")?;
            writes.extend(
                (0..=fresh.len())
                    .filter_map(|k| fresh.get(..k))
                    .map(|new| list(at, old, new)),
            );
        }
    }
    Ok(writes)
}

#[test]
fn every_pair_of_small_splices_agrees_in_both_directions() -> Result<(), String> {
    let ids = (3..14).filter_map(Identity::new).collect::<Vec<_>>();
    let (initial, rest) = ids.split_at_checked(5).ok_or("initial")?;
    let (left, right) = rest.split_at_checked(3).ok_or("sides")?;
    for first in options(initial, left)? {
        let mid = run(initial, std::slice::from_ref(&first), false)?;
        for second in options(&mid, right)? {
            let expected = run(&mid, std::slice::from_ref(&second), false)?;
            let mut kept = Vec::new();
            push(&mut kept, first.clone());
            push(&mut kept, second);
            let mut kept = kept.into_iter().map(Step::expand).collect::<Vec<_>>();
            assert_eq!(run(initial, &kept, false)?, expected);
            kept.reverse();
            assert_eq!(run(&expected, &kept, true)?, initial);
        }
    }
    Ok(())
}

#[test]
fn bridge_retries_the_previous_run_and_respects_separate_lists() {
    let x = Identity::PROJECT;
    let a = Identity::STARTING_DOCKET;
    let b = Identity::BASE_STYLE;
    let mut kept = Vec::new();
    push(&mut kept, list(0, &[], &[a]));
    push(&mut kept, list(2, &[], &[b]));
    assert_eq!(kept.len(), 2);
    push(&mut kept, list(1, &[x], &[]));
    assert_eq!(kept, [Step::Other(Box::new(list(0, &[x], &[a, b])))]);
    push(&mut kept, list(0, &[a, b], &[x]));
    assert!(kept.is_empty());
    let mut other = list(1, &[], &[b]);
    if let Write::List { list, .. } = &mut other {
        *list = 2;
    }
    push(&mut kept, list(0, &[], &[a]));
    push(&mut kept, other);
    assert_eq!(kept.len(), 2);
}

#[test]
fn own_replacements_keep_the_outer_values_or_cancel() {
    let value = |title: &str| {
        Own::Project(ProjectFacts {
            title: title.into(),
            author: "A".into(),
            language: "en".into(),
        })
    };
    let own = |a, b| Write::Own {
        id: Identity::PROJECT,
        earlier: value(a),
        new: value(b),
    };
    let mut kept = Vec::new();
    push(&mut kept, own("A", "B"));
    push(&mut kept, own("B", "C"));
    assert_eq!(kept, [Step::capture(own("A", "C"), &mut None)]);
    push(&mut kept, own("C", "A"));
    assert!(kept.is_empty());
}

#[test]
fn project_edits_share_text_until_its_value_changes() {
    let fields = |lang: &str| ProjectFacts {
        title: "Menu".repeat(500),
        author: "A".into(),
        language: lang.into(),
    };
    let first = super::share(None, fields("en"));
    let next = super::share(Some(&first), fields("fr"));
    let [title, author, language] = first;
    let [new_title, new_author, new_language] = next;
    assert!(std::rc::Rc::ptr_eq(&title, &new_title));
    assert!(std::rc::Rc::ptr_eq(&author, &new_author));
    assert_ne!(language, new_language);
}
