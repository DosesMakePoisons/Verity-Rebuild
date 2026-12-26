//! Docket access while an earlier text edit is waiting for recovery.
//! Normal leaves the ordinary field, gesture and file checks in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Access {
    Normal,
    InspectOnly,
    CancelOnly,
}

impl Access {
    // A separate transform field still belongs to the original asset.
    pub(crate) fn can_browse(self, selection_in_use: bool) -> bool {
        match self {
            Self::Normal => true,
            Self::InspectOnly => !selection_in_use,
            Self::CancelOnly => false,
        }
    }
}

pub(crate) fn access(text_refused: bool, entry_open: bool) -> Access {
    match (text_refused, entry_open) {
        (false, _) => Access::Normal,
        (true, false) => Access::InspectOnly,
        (true, true) => Access::CancelOnly,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspection_never_redirects_another_draft() {
        assert!(access(true, false).can_browse(false));
        assert!(!access(true, false).can_browse(true));
        assert!(!access(true, true).can_browse(false));
    }

    #[test]
    fn cancelling_an_entry_does_not_clear_the_text_refusal() {
        assert_eq!(access(true, true), Access::CancelOnly);
        assert_eq!(access(true, false), Access::InspectOnly);
        assert_eq!(access(false, false), Access::Normal);
        assert_eq!(access(false, true), Access::Normal);
    }
}
