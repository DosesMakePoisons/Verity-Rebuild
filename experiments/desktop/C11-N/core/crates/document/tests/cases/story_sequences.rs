//! Combinations of edits checked against plain text and retained revision evidence.
//! Used by: the story batch trials.

use super::{
    Action, Attachment, Change, Error, Pos, Replace, Session, Split, at, commit, done, id, ok,
    start, story, words,
};

#[test]
fn every_scalar_pair_across_blank_unicode_paragraphs() -> Result<(), String> {
    let doc = start()?;
    let mut session = Session::new(story(&doc, "aé🙂z")?);
    commit(
        &mut session,
        [Split(Pos(0, 7)), Split(Pos(0, 3)), Split(Pos(1, 0))],
    )?;
    let lines = ["aé", "", "🙂", "z"];
    let text = lines.join("\n");
    let positions = [
        Pos(0, 0),
        Pos(0, 1),
        Pos(0, 3),
        Pos(1, 0),
        Pos(2, 0),
        Pos(2, 4),
        Pos(3, 0),
        Pos(3, 1),
    ];
    let flat = [0, 1, 3, 4, 5, 9, 10, 11];
    for (start, from) in positions.into_iter().zip(flat) {
        for (end, to) in positions.into_iter().zip(flat) {
            let mut expected = text.clone();
            expected.replace_range(from.min(to)..from.max(to), "ø");
            let review = ok(session.preview([Replace(start, end, "ø")]))?;
            assert_eq!(words(review.proposed()).join("\n"), expected);
        }
    }
    assert_eq!(words(session.current()), lines);
    Ok(())
}

#[test]
fn group_binds_the_note_and_two_placements_to_one_original() -> Result<(), String> {
    let (doc, _) = done(&start()?, Change::AddAsset([3; 32], "one".into()))?;
    let before = doc.snapshot();
    let image = id(3)?;
    let mut session = Session::new(story(&doc, "ab")?);
    let note = Action::Note(Pos(0, 1), "credit");
    let placement = Action::Image(Pos(0, 1), image);
    let refused = session.preview([note, Action::Image(Pos(0, 1), id(9)?)]);
    assert!(matches!(
        refused,
        Err(Error::Document(verity_document::Refusal::NoSuchThing(_)))
    ));
    assert!(at(session.current(), 0)?.attachments().is_empty());
    commit(
        &mut session,
        [placement, note, Split(Pos(0, 1)), Action::Copy(1, 2)],
    )?;
    assert_eq!(
        at(session.current(), 0)?.attachments(),
        &[(1, Attachment::Note("credit".into()))]
    );
    for index in [1, 2] {
        assert_eq!(
            at(session.current(), index)?.attachments(),
            &[(0, Attachment::Image(image))]
        );
    }
    assert!(session.undo());
    assert_eq!(words(session.current()), ["ab"]);
    assert!(at(session.current(), 0)?.attachments().is_empty());
    assert!(session.redo());
    assert_eq!(
        at(session.current(), 2)?.attachments(),
        &[(0, Attachment::Image(image))]
    );
    assert_eq!(doc.snapshot(), before);
    Ok(())
}
