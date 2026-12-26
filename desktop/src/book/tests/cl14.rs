//! CL14 controls for the legacy page counts and the frame edge rule, written before any move.
//! Covers the real `paper::text_frame` and `transform::valid_item` at angle zero.
use super::*;

const FIT: &str = "Frame must fit the page. Minimum text size is 48 x 28.";
const TEXT: &str = "Invalid text frame";

fn page() -> R<verity_document::Identity> {
    Ok(verity_document::Identity::new(4).ok_or("page")?)
}
// The refusal text of each route, or None when the rectangle is accepted.
fn item(rect: [i64; 4], text: bool) -> Option<String> {
    transform::valid_item(rect, text, 0).err()
}
fn frame(key: u64, rect: [i64; 4]) -> R<Option<String>> {
    Ok(paper::text_frame(key, page()?, rect).err())
}

#[test]
fn cl14_legacy_counts_and_page_size_stay_640_by_840() -> R<()> {
    assert_eq!(paper::VERSION, 1);
    assert_eq!(paper::SIZE, (640, 840));
    assert_eq!(paper::counts(), (640, 840));
    let size = paper::page_size()?;
    assert_eq!((size.width.count(), size.height.count()), (640, 840));
    Ok(())
}

#[test]
fn cl14_text_frames_on_the_exact_edge_are_accepted_by_both_routes() -> R<()> {
    let exact = [
        [0, 0, 640, 840],
        [0, 0, 48, 28],
        [592, 812, 48, 28],
        [592, 0, 48, 840],
        [0, 812, 640, 28],
    ];
    for (n, rect) in exact.into_iter().enumerate() {
        let made = paper::text_frame(n as u64 + 1, page()?, rect)?;
        assert_eq!(made.key.get(), n as u64 + 1);
        assert_eq!(
            [
                made.origin.x.count(),
                made.origin.y.count(),
                made.size.width().count(),
                made.size.height().count()
            ],
            rect
        );
        assert!(made.obstacles.is_empty());
        assert_eq!(item(rect, true), None, "{rect:?}");
    }
    Ok(())
}

#[test]
fn cl14_text_frames_one_over_an_edge_or_under_a_minimum_are_refused() -> R<()> {
    let over = [
        [593, 812, 48, 28],
        [592, 813, 48, 28],
        [1, 0, 640, 840],
        [0, 1, 640, 840],
        [0, 0, 641, 840],
        [0, 0, 640, 841],
        [-1, 0, 48, 28],
        [0, -1, 48, 28],
        [0, 0, 47, 28],
        [0, 0, 48, 27],
    ];
    for rect in over {
        assert_eq!(frame(1, rect)?.as_deref(), Some(TEXT), "{rect:?}");
        assert_eq!(item(rect, true).as_deref(), Some(FIT), "{rect:?}");
    }
    Ok(())
}

#[test]
fn cl14_nontext_items_keep_the_one_by_one_minimum_and_the_same_edges() {
    let exact = [
        [0, 0, 1, 1],
        [639, 839, 1, 1],
        [0, 0, 640, 840],
        [0, 0, 47, 27],
        [593, 813, 47, 27],
    ];
    for rect in exact {
        assert_eq!(item(rect, false), None, "{rect:?}");
        assert!(paper::fits(rect, (1, 1)), "{rect:?}");
    }
    let over = [
        [640, 839, 1, 1],
        [639, 840, 1, 1],
        [-1, 0, 1, 1],
        [0, -1, 1, 1],
        [0, 0, 0, 1],
        [0, 0, 1, 0],
        [0, 0, 641, 1],
        [0, 0, 1, 841],
        [594, 813, 47, 27],
    ];
    for rect in over {
        assert_eq!(item(rect, false).as_deref(), Some(FIT), "{rect:?}");
        assert!(!paper::fits(rect, (1, 1)), "{rect:?}");
    }
}

#[test]
fn cl14_text_minimum_separates_text_from_nontext_on_the_same_rectangle() -> R<()> {
    for rect in [[0, 0, 47, 28], [0, 0, 48, 27], [10, 10, 1, 1]] {
        assert_eq!(item(rect, false), None, "{rect:?}");
        assert_eq!(item(rect, true).as_deref(), Some(FIT), "{rect:?}");
        assert_eq!(frame(1, rect)?.as_deref(), Some(TEXT), "{rect:?}");
        assert!(paper::fits(rect, (1, 1)) && !paper::fits(rect, (48, 28)));
    }
    Ok(())
}

#[test]
fn cl14_zero_key_is_refused_after_the_rectangle_check() -> R<()> {
    assert_eq!(frame(0, [0, 0, 48, 28])?.as_deref(), Some("Invalid frame"));
    assert_eq!(
        frame(0, [592, 812, 48, 28])?.as_deref(),
        Some("Invalid frame")
    );
    // A bad rectangle is reported first, whatever the key.
    assert_eq!(frame(0, [593, 812, 48, 28])?.as_deref(), Some(TEXT));
    assert_eq!(frame(u64::MAX, [0, 0, 640, 840])?, None);
    Ok(())
}

#[test]
fn cl14_extreme_counts_are_refused_without_overflow() -> R<()> {
    let extreme = [
        [i64::MIN, 0, 48, 28],
        [i64::MAX, 0, 48, 28],
        [0, i64::MIN, 48, 28],
        [0, i64::MAX, 48, 28],
        [0, 0, i64::MAX, 28],
        [0, 0, i64::MIN, 28],
        [0, 0, 48, i64::MAX],
        [0, 0, 48, i64::MIN],
        [i64::MAX, i64::MAX, i64::MAX, i64::MAX],
        [i64::MIN, i64::MIN, i64::MIN, i64::MIN],
    ];
    for rect in extreme {
        assert_eq!(frame(1, rect)?.as_deref(), Some(TEXT), "{rect:?}");
        assert_eq!(item(rect, true).as_deref(), Some(FIT), "{rect:?}");
        assert_eq!(item(rect, false).as_deref(), Some(FIT), "{rect:?}");
    }
    Ok(())
}
