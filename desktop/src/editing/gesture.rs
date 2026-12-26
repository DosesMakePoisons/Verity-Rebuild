//! A text retry must never settle a second edit.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Settlement {
    #[default]
    Free,
    ConfirmSeparately,
    CancelFirst,
}

pub(crate) fn settlement(preview: bool, linked_resize: bool) -> Settlement {
    if linked_resize {
        Settlement::CancelFirst
    } else if preview {
        Settlement::ConfirmSeparately
    } else {
        Settlement::Free
    }
}

#[test]
fn linked_resize_owns_a_private_continuation_plan() {
    assert!(settlement(false, false) == Settlement::Free);
    assert!(settlement(true, false) == Settlement::ConfirmSeparately);
    assert!(settlement(true, true) == Settlement::CancelFirst);
}
