//! Exercise the acceptance rule without any desktop or document types.
use super::acceptance::{Pass, Session, accept};
use super::pending::{Receipt, Refusal};

#[derive(Default)]
struct Probe {
    flow: bool,
    fail: Option<Pass>,
    slot: Option<Refusal<(), ()>>,
    steps: Vec<&'static str>,
}
impl Session for Probe {
    type Review = bool;
    fn flow(&mut self) -> Result<bool, String> {
        Ok(self.flow)
    }
    fn sync(&mut self, pass: Pass) -> Result<bool, String> {
        self.steps.push(if pass == Pass::First {
            "first"
        } else {
            "final"
        });
        if self.fail == Some(pass) {
            return Err("refused".into());
        }
        Ok(true)
    }
    fn remember(&mut self, cause: &str) -> Option<Receipt> {
        self.steps.push("record");
        let failure = Refusal::new((), vec![], cause);
        Some(failure.install(&mut self.slot))
    }
    fn clear(&mut self) {
        self.steps.push("clear");
        self.slot = None;
    }
    fn text_history(&mut self, _changed: bool) {
        self.steps.push("history");
    }
    fn refresh_positions(&mut self) -> Result<(), String> {
        self.steps.push("positions");
        Ok(())
    }
    fn invalidate_shared_text(&mut self) {
        self.steps.push("shared");
    }
    fn drain_previews(&mut self) {
        self.steps.push("previews");
    }
    fn gesture_active(&self) -> bool {
        false
    }
    fn capture_artwork(&mut self) -> bool {
        self.steps.push("capture");
        false
    }
    fn discard_destinations(&mut self) {
        self.steps.push("destinations");
    }
    fn paginate(&mut self) {
        self.steps.push("paginate");
    }
    fn invalidate_fields(&mut self) {
        self.steps.push("fields");
    }
    fn reconcile_dirty(&mut self) {
        self.steps.push("dirty");
    }
    fn review(&self) -> bool {
        true
    }
}

#[test]
fn e06_first_refusal_alone_returns_authority_to_withdraw() {
    let mut p = Probe {
        fail: Some(Pass::First),
        ..Probe::default()
    };
    let err = accept(&mut p).unwrap_err();
    assert_eq!(p.steps, ["first", "record"]);
    assert!(p.slot.is_some());
    assert_eq!(err.withdraw(&mut p.slot), "refused");
    assert!(p.slot.is_none());
    let mut p = Probe {
        flow: true,
        fail: Some(Pass::First),
        ..Probe::default()
    };
    let err = accept(&mut p).unwrap_err();
    assert_eq!(p.steps, ["first"]);
    assert!(p.slot.is_none());
    p.remember("other");
    err.withdraw(&mut p.slot);
    assert!(p.slot.is_some());
}
#[test]
fn e07_a_replacement_is_never_withdrawn_by_an_older_error() {
    let mut p = Probe {
        fail: Some(Pass::First),
        ..Probe::default()
    };
    let err = accept(&mut p).unwrap_err();
    p.remember("refused");
    err.withdraw(&mut p.slot);
    assert!(p.slot.is_some());
}
#[test]
fn e06_late_error_has_no_receipt_or_final_reconciliation() {
    let mut p = Probe {
        fail: Some(Pass::Final),
        ..Probe::default()
    };
    p.remember("earlier");
    let err = accept(&mut p).unwrap_err();
    assert_eq!(
        p.steps,
        [
            "record",
            "first",
            "clear",
            "history",
            "positions",
            "shared",
            "previews",
            "capture",
            "destinations",
            "paginate",
            "final"
        ]
    );
    assert!(p.slot.is_none());
    p.remember("other");
    err.withdraw(&mut p.slot);
    assert!(p.slot.is_some());
}
