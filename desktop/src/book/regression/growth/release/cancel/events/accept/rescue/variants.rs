//! Compare every recovered record with an uninterrupted resize on the same issue.
use super::*;

fn variant(dy: i64) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    if dy == 60 {
        let (mut b, e) = grown(&cap)?;
        update_policy(&mut b, |p| {
            p.contraction = verity_document::Contraction::Remove
        })?;
        a.book = Some(b);
        a.editor = e;
    } else {
        prior(&mut a)?;
    }
    let files = Trial::new()?;
    let path = files.path();
    let b = a.book.as_mut().unwrap();
    let e = &mut a.editor;
    e.range21(dy != 2)?;
    let before = e.binding();
    let original = e.locations();
    let initial = saved(b, e, &path)?;
    let (mut control, mut ed) = Book::load(&cap, Some(path.clone()))?;
    control.prepare_flow(&mut ed)?;
    ed.drag21()?;
    ed.move21(dy)?;
    ed.finish_resize(true)?;
    control.publish(&ed)?;
    let expected = saved(&mut control, &ed, &path.with_file_name("control.v11"))?;
    b.prepare_flow(e)?;
    e.drag21()?;
    b.keep_layout(e)?;
    e.move21(dy)?;
    let after = e.binding();
    let proposed = e.locations();
    arm(Some(AfterGrowth));
    assert!(a.finish_layout(true).is_err());
    rescue(&mut a, &path, "Resized")?;
    arm(None);
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.live.document, control.work.live.document);
    assert_eq!(a.editor.locations(), proposed);
    let actual = b.magazine_parts(&a.editor)?;
    let changes: Vec<_> = expected
        .keys()
        .chain(actual.keys())
        .filter(|k| expected.get(*k) != actual.get(*k))
        .collect();
    assert!(changes.is_empty(), "{changes:?}");
    b.story_history(&mut a.editor, false)?;
    b.publish(&a.editor)?;
    assert_eq!(a.editor.locations(), original);
    assert_eq!(a.editor.binding(), before);
    b.story_history(&mut a.editor, true)?;
    b.publish(&a.editor)?;
    assert_eq!(a.editor.locations(), proposed);
    assert_eq!(a.editor.binding(), after);
    let (mut original_book, mut cold) = Book::load(&cap, Some(path.with_file_name("Before.v11")))?;
    assert_eq!(cold.locations(), original);
    assert!(original_book.magazine_parts(&cold)? == initial);
    if dy == 2 {
        assert_eq!(cold.state21().3, [0, 1]);
        original_book.story_history(&mut cold, true)?;
        assert_eq!(cold.draft_words()?, "aHello Hello Hello");
    }
    Ok(())
}
#[test]
fn resize22_rescue_steady() -> R<()> {
    variant(2)
}
#[test]
fn resize22_rescue_contraction() -> R<()> {
    variant(60)
}

#[test]
fn resize22_rescue_matching_competitor() -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    edit_first(&mut a)?;
    begin(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let t = &mut b.work.doc.stories[b.active];
    t.frames[0].rect[0] += 1;
    let mut snapshot = b.work.live.document.snapshot();
    for row in &mut snapshot.rows {
        if let Own::Frame(f) = &mut row.own
            && f.key == t.frames[0].id
        {
            f.rect = t.frames[0].rect;
        }
    }
    let doc = verity_document::Document::open(snapshot).map_err(|e| format!("{e:?}"))?;
    b.work.live.document = doc.clone();
    assert!(exit(&mut a, Escape).is_err());
    let dir = Trial::new()?;
    rescue(&mut a, &dir.path(), "Current")?;
    assert_eq!(a.book.as_ref().unwrap().work.live.document, doc);
    assert!(a.bar.message.contains("Current.v11"));
    Ok(())
}
