//! Rule failures and owner mismatches after a physical join.
//! Used by the Record post coverage tests.
use super::{
    Bytes, File, Folder, Group, List, Table, Text, Whole, fs, open_file, own, page, page_own,
    splice, whole,
};

/// Rec 4, Opn 11. Rulings 3 and 4. The shape joins before fit, and a broken rule precedes a misfit.
#[test]
fn a_wrong_kind_is_a_joined_misfit_unless_a_rule_already_failed() -> Result<(), String> {
    let mut table = Table::default();
    let folder = Folder::new("wrong-kind");
    let path = folder.path();
    let bad = own(99, page_own(8), page_own(9));
    let rules = "not_by_the_rules";
    let misfit = "does_not_fit";
    let list = splice(99, 1, Whole(1));
    for (row, (writes, given, expected)) in [
        (vec![own(0, page_own(8), page_own(9))], vec![], misfit),
        (vec![bad.clone()], vec![], misfit),
        (vec![own(99, page_own(8), page_own(8))], vec![], rules),
        (vec![bad.clone(), bad.clone()], vec![], rules),
        (vec![list.clone(), list], vec![], rules),
        (vec![bad.clone(), whole(1, page(2))], vec![], rules),
        (
            vec![bad],
            vec![Group(vec![Text("input".into()), Bytes(vec![])]); 2],
            rules,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        table.check(format!("owner kind {row}"), || {
            let mut file = File::atlas();
            file.append(3, given, vec![List(writes)]);
            fs::write(&path, &file.bytes).expect("write wrong owner kind");
            let view = open_file(&path).expect("base revision");
            let report = view.report;
            assert_eq!(report.state_at, Some(view.starting_snapshot));
            assert_eq!(report.last_joined.expect("joined").number, 3);
            assert_eq!(report.verified_end, report.captured_len);
            assert_eq!(report.findings.len(), 1);
            let finding = &report.findings[0];
            assert_eq!(finding.refusal.name, expected, "row {row}");
            assert_eq!(finding.offset, 1337);
            assert_eq!(finding.byte_count, report.captured_len - 1337);
            assert!(view.unsupported.is_none());
        });
    }
    table.finish()
}
