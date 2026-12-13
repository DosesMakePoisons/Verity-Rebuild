//! Independent byte counts, seals and title replay expectations.
//! Used by the Record journal read tests.
use super::{Coverage, Identity, Table, checked, expected, fixtures, open_file, own, project};
use crate::cases::hex;
use verity_document::Write;

type TitleCase = (&'static str, &'static str, Option<i64>, u64, &'static str);
const TITLE_CASES: [TitleCase; 3] = [
    (
        "complete-append.verity",
        "Atlas revised",
        Some(1_796_904_003),
        1726,
        "b4eff11aa65d58ee1e821dd6ee4fa85f421be04c28ea0032a75af90a3d44a939",
    ),
    (
        "unicode-title.bin",
        "Cafe\u{301} · 東京 🧭",
        Some(1_796_904_003),
        1734,
        "456ba346156a2842a91efbc14d2f7eb3535870d527fcee50c0f7df2be3b8a5fc",
    ),
    (
        "writer-absent-time.verity",
        "Tide\tA\u{30a} 🧭",
        None,
        1718,
        "89c7a1d77f0b3cf836a6005b54c8226b535007d6cfb3838c3f67ceba47738450",
    ),
];
#[test] // Opn 6, Rec 4
fn complete_titles_replay_exact_bytes_and_preserve_the_complete_document() -> Result<(), String> {
    let mut table = Table::default();
    for (name, title, time, end, seal) in TITLE_CASES {
        table.check(name, || {
            let path = fixtures().join(name);
            let view = checked(&path);
            let first = open_file(&path).expect("repeat open");
            let report = &view.report;
            assert_eq!(report.captured_len, end);
            assert_eq!(report.verified_end, end);
            assert_eq!(view.document, expected(title));
            assert_eq!(view.snapshot_time, Some(1_796_904_000));
            assert_eq!(view.roll, first.roll);
            assert_eq!(view.project, project());
            // Ruling 6: every opening applies the same title.
            assert_eq!(first.document, expected(title));
            assert_eq!(first.report, *report);
            assert_eq!(view.starting_snapshot.number, 2);
            assert_eq!(view.coverage, Coverage::Current);
            assert!(
                report.first_unapplied.is_none()
                    && report.findings.is_empty()
                    && report.warning.is_none()
            );
            assert!(view.unsupported.is_none());
            let change = view.last_change.expect("applied change");
            assert_eq!(change.head.number, 3);
            assert_eq!(hex(&change.head.seal), seal);
            assert_eq!(report.state_at, Some(change.head));
            assert_eq!(report.last_joined, Some(change.head));
            assert_eq!(first.report.last_joined, Some(change.head));
            assert_eq!(
                (change.offset, change.byte_count),
                (1337, end.saturating_sub(1337))
            );
            assert_eq!((change.actor, change.time), (1, time));
            assert_eq!(
                change.write,
                Write::Own {
                    id: Identity::PROJECT,
                    earlier: own("Atlas"),
                    new: own(title)
                }
            );
        });
    }
    table.finish()
}
