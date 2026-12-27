//! R2.16. Actual contents pages, artwork and one reversible growth action.
use super::*;
mod cl20;
mod follow;
mod variants;
use crate::book::insert::controls::{self, Output, Reply};
fn choice(value: &str) -> R<insert::Model> {
    let mut json = ok(serde_json::to_value(table()))?;
    json["placement"] = value.into();
    ok(serde_json::from_value(json))
}
fn apply(a: &mut App, m: insert::Model, group: &str) -> R<()> {
    controls::interrupt(Output::Pages(3));
    a.book
        .as_mut()
        .unwrap()
        .install(&a.editor, m, group.to_owned())
}
fn check(b: &Book, group: &str, start: usize, together: bool) {
    let o = orders(b);
    if start == 9 {
        assert!(b.selected_id().is_none());
    }
    assert_eq!(o.manual, [0, 1, 10, 11, 2, 3, 4, 5, 6, 7]);
    assert!(o.native.windows(3).any(|w| w == [start, 10, 11]));
    assert_eq!(
        o.display,
        if together {
            [0, 1, 8, 10, 11, 9, 2, 3, 4, 5, 6, 7]
        } else {
            [0, 1, 8, 9, 10, 11, 2, 3, 4, 5, 6, 7]
        }
    );
    assert_eq!(b.work.insert_parts(group), [(0, start), (1, 10), (2, 11)]);
}
fn roundtrip(policy: &str, start: usize, together: bool) -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let file = Trial::new()?;
    let path = file.path();
    let group = uid();
    let b = a.book.as_ref().unwrap();
    let original = orders(b);
    let pages = b.work.doc.pages.clone();
    let depth = history(b)?[0];
    let m = if policy.is_empty() {
        table()
    } else {
        choice(policy)?
    };
    apply(&mut a, m, &group)?;
    let b = a.book.as_mut().unwrap();
    println!("Policy {policy:?} {:?}", orders(b));
    check(b, &group, start, together);
    assert_eq!(history(b)?, [depth + 1, 0]);
    b.repaginate();
    check(b, &group, start, together);
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    check(b, &group, start, together);
    b.object_history(&mut a.editor, false)?;
    assert_eq!(orders(b), original);
    assert!(b.work.doc.pages.starts_with(&pages));
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(orders(b), original);
    b.object_history(&mut a.editor, true)?;
    check(b, &group, start, together);
    Ok(())
}
#[test]
fn table26_default() -> R<()> {
    roundtrip("", 8, true)
}
#[test]
fn table26_start() -> R<()> {
    roundtrip("FixedStart", 8, true)
}
#[test]
fn table26_alternate() -> R<()> {
    roundtrip("AfterContents", 9, false)
}
#[test]
fn table26_explicit() -> R<()> {
    roundtrip("AllowGap", 8, false)
}
#[test]
fn table26_refuse() -> R<()> {
    let cap = capture()?;
    for policy in ["FixedContents", "BothFixed"] {
        let mut a = warnings::siblings(&cap)?;
        let b = a.book.as_ref().unwrap();
        let original = orders(b);
        let pages = b.work.doc.pages.clone();
        let live = b.work.live.clone();
        let depth = history(b)?;
        let m = choice(policy)?;
        controls::script([Reply::Apply(m.clone()), Reply::Cancel]);
        controls::interrupt(Output::Pages(3));
        a.technical(Some(insert::Kind::Table))?;
        let asked = controls::seen();
        assert!(asked[1].0 == m);
        assert!(asked[1].1.contains(if policy == "FixedContents" {
            "Start after contents"
        } else {
            "Both positions"
        }));
        let b = a.book.as_ref().unwrap();
        assert!(b.work.doc.pages == pages && b.work.live == live);
        assert_eq!(orders(b), original);
        assert_eq!(history(b)?, depth);
    }
    Ok(())
}
