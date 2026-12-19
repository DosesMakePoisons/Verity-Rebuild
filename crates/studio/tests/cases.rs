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

#[test]
fn dock_cells_match_clicks_after_scroll_and_resize() {
    for width in [216, 244, 487, 488, 732] {
        for offset in [0, 1, 10, 29, 30, 33, 34, 83, i64::MAX] {
            check_grid(width, offset);
        }
    }
}

fn check_grid(width: i64, offset: i64) {
    use verity_studio::PanelRows;
    let rows = (0..41)
        .map(|i| (i.to_string(), (i != 0).then_some(i)))
        .collect();
    let grid = PanelRows::new(rows, width, 124, offset);
    for ([l, t, r, b], _, action) in grid.visible() {
        assert!(b > 40);
        assert_eq!(grid.hit((l, t.max(40))), action);
        assert_eq!(grid.hit((r, t)), None);
        assert_eq!(grid.hit((l, b)), None);
        assert_eq!(grid.hit((l, 39)), None);
    }
    if offset == i64::MAX {
        assert!(
            grid.visible()
                .any(|([_, _, _, b], _, a)| a == Some(&40) && b <= 124)
        );
    }
}

#[test]
fn dock_heading_and_partially_clipped_row() {
    let rows = vec![
        ("Title".into(), None),
        ("Run".into(), Some(7)),
        ("End".into(), Some(8)),
    ];
    let grid = verity_studio::PanelRows::new(rows, 216, 90, 30);
    assert_eq!(grid.hit((18, 40)), None);
    assert_eq!(grid.hit((18, 48)), Some(&7));
    assert_eq!(grid.hit((18, 89)), Some(&8));
    assert_eq!(grid.hit((18, 90)), None);
    assert_eq!(grid.visible().count(), 3);
}
#[path = "cases/allocation.rs"]
mod allocation;
#[path = "cases/code.rs"]
mod code;
#[path = "cases/destinations.rs"]
mod destinations;
#[path = "cases/dockets.rs"]
mod dockets;
#[path = "cases/flow.rs"]
mod flow;
#[path = "cases/folios.rs"]
mod folios;
#[path = "cases/pages.rs"]
mod pages;
#[path = "cases/pagination.rs"]
mod pagination;
#[path = "cases/protection.rs"]
mod protection;
#[path = "cases/reservations.rs"]
mod reservations;

#[path = "cases/bindings.rs"]
mod bindings;
#[path = "cases/shared_language.rs"]
mod shared_language;

#[path = "support/story.rs"]
mod story;
