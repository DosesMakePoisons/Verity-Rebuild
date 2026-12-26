use super::pending::{Draft, Refusal};
type Record = Refusal<(), ()>;

fn new_record() -> Record {
    Record::new(
        (),
        vec![Draft::new((), Ok("author paragraph".into()))],
        "Page",
    )
}
#[test]
fn e07_own_record_can_be_withdrawn() {
    let mut slot = Some(new_record());
    let receipt = slot.as_ref().unwrap().receipt();
    Record::withdraw(&mut slot, Some(&receipt));
    assert!(slot.is_none());
}
#[test]
fn e07_no_receipt_preserves_a_refusal() {
    let mut slot = Some(new_record());
    Record::withdraw(&mut slot, None);
    assert!(slot.is_some());
}
#[test]
fn e07_replaced_record_with_identical_evidence_survives() {
    let receipt = new_record().receipt();
    let mut slot = Some(new_record());
    slot.as_mut().unwrap().note_add();
    Record::withdraw(&mut slot, Some(&receipt));
    let f = slot.as_mut().expect("a different refusal was lost");
    assert!(f.feedback().add_refused);
    f.retrieve(|words| {
        assert_eq!(words, "author paragraph");
        Ok(())
    })
    .unwrap();
}
#[test]
fn e07_empty_slot_stays_empty() {
    let mut slot = None;
    let receipt = new_record().receipt();
    Record::withdraw(&mut slot, Some(&receipt));
    assert!(slot.is_none());
}
