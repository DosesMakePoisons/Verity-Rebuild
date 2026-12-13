//! Rec 8 at the production record limit, through the public title command on Atlas.
use super::{ATLAS, AppendOutcome, Folder, NotYetBuilt, PRESENT, append_title, edit};
use crate::cases::table::Table;
use std::fs;
use verity_record::InTheWay;

#[test] // Rec 8
fn rec_8_admits_the_last_byte_and_refuses_one_more() -> Result<(), String> {
    let mut rows = Table::default();
    // The frozen edit uses 336 bytes. Each of 64 one-byte labels costs 28 bytes
    // with its group and byte count. Undo reserves 17, leaving 1,073,739,679.
    for (last, fits) in [(16_775_071, true), (16_775_072, false)] {
        rows.check(format!("{last} bytes in last item"), || {
            check_size(last, fits);
        });
    }
    rows.finish()
}

fn check_size(last: usize, fits: bool) {
    let dir = Folder::new("record-limit");
    let path = dir.path();
    fs::write(&path, ATLAS).expect("Atlas");
    let mut request = edit(PRESENT.0, PRESENT.1);
    request.given = ('!'..='_')
        .map(|label| (label.to_string(), vec![0; 16_777_216]))
        .collect();
    request.given.push(("a".into(), vec![0; last]));
    let result = append_title(&path, request);
    if fits {
        assert!(
            matches!(
                result,
                Ok(AppendOutcome::InspectionOnly {
                    reason: NotYetBuilt::CheckpointOutsidePilot,
                    ..
                })
            ),
            "at the limit: {result:?}"
        );
    } else {
        let error = result.expect_err("one byte past the limit");
        assert_eq!(error.refusal.name, "record_too_large");
        assert_eq!(error.refusal.cause, InTheWay::Limit("record_bytes"));
    }
    assert_eq!(fs::read(&path).expect("unchanged file"), ATLAS);
}
