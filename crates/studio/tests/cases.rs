//! Headless checks for selection and dispatch.
use verity_studio::{ObjectAction, ObjectKind, Selection, Target, single, toggle};
#[test]
fn selection_distinguishes_frames_from_objects() {
    let frame = Target::Frame("a".into());
    let art = Target::Object("a".into());
    let mut ids = Selection::from([frame.clone(), frame.clone()]);
    assert_eq!(single(&ids), Some(&frame));
    toggle(&mut ids, Some(&art));
    assert_eq!(single(&ids), None);
    toggle(&mut ids, Some(&frame));
    toggle(&mut ids, None);
    assert_eq!(single(&ids), Some(&art));
    toggle(&mut ids, Some(&art));
    assert!(ids.is_empty());
}

#[test]
fn offered_actions_match_dispatch_for_each_kind() {
    use ObjectAction::{EditInsert, Fill, Remove, Replace, ToggleFit};
    use ObjectKind::{Insert, Picture, Shape};
    for (kind, linked, expected) in [
        (Shape, false, vec![Replace, Fill, Remove]),
        (Shape, true, vec![Fill]),
        (Picture, false, vec![Replace, ToggleFit, Remove]),
        (Picture, true, vec![Replace, ToggleFit]),
        (Insert, false, vec![EditInsert, Remove]),
        (Insert, true, vec![EditInsert]),
    ] {
        assert_eq!(kind.actions(linked).collect::<Vec<_>>(), expected);
        for action in ObjectAction::ALL {
            assert_eq!(
                kind.check(linked, action).is_ok(),
                expected.contains(&action)
            );
        }
    }
}

#[test]
fn field_limits_count_characters_after_cleaning() {
    assert_eq!(verity_studio::field_text("  Côte\t🌊\nline ", 6), "Côte 🌊");
    assert_eq!(verity_studio::field_text("  \r\n ", 15), "");
}
