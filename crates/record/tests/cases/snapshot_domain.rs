//! Form-one snapshot domains and contextual validity, through fresh read-only opens.
use super::{ATLAS, Folder, field, part, project, write_atlas};
use crate::cases::table::Table;
use FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use std::{fs, path::Path};
use verity_record::{FieldValue, Report, document_fields, fingerprint, open_file};

struct Fixture {
    counter: i64,
    reason: i64,
    actor: i64,
    kind: i64,
    name: String,
}
fn normal(number: i64) -> Fixture {
    Fixture {
        counter: 2,
        reason: if number == 2 { 1 } else { 2 },
        actor: 1,
        kind: 1,
        name: "Ada".into(),
    }
}
fn file(number: i64, facts: &Fixture, rows: &[FieldValue]) -> Vec<u8> {
    let (prefix, previous, maker, time) = if number == 2 {
        (&ATLAS[..379], &ATLAS[347..379], 1, Whole(1_796_904_000))
    } else {
        (ATLAS, &ATLAS[1305..], 0, Nothing)
    };
    let roll = List(vec![Group(vec![
        Whole(facts.actor),
        Whole(facts.kind),
        Text(facts.name.clone()),
    ])]);
    let content = Group(vec![
        Whole(facts.reason),
        roll,
        Whole(facts.counter),
        List(rows.to_vec()),
    ]);
    let body = field(&Group(vec![
        Whole(1),
        Bytes(project().into()),
        Whole(number),
        Bytes(previous.into()),
        Whole(2),
        Whole(maker),
        time,
        List(vec![]),
        List(vec![]),
        content,
    ]));
    [prefix, &part(2, &body, fingerprint(&body))].concat()
}
fn atlas_rows(path: &Path) -> Vec<FieldValue> {
    write_atlas(path);
    document_fields(&open_file(path).expect("Atlas").document).rows
}
fn report(path: &Path, bytes: &[u8]) -> Report {
    fs::write(path, bytes).expect("test snapshot");
    let result = match open_file(path) {
        Ok(view) => view.report,
        Err(failure) => {
            assert_eq!(failure.refusal.name, "no_snapshot_readable");
            *failure.report.expect("candidate report")
        }
    };
    assert_eq!(fs::read(path).expect("unchanged"), bytes);
    result
}
fn check_physical_stop(number: i64, facts: &Fixture, rows: &[FieldValue], path: &Path) {
    let bytes = file(number, facts, rows);
    let result = report(path, &bytes);
    let (offset, last, state) = if number == 2 {
        (379, 1, None)
    } else {
        (1337, 2, Some(2))
    };
    assert_eq!(
        result
            .last_joined
            .expect("last physically valid record")
            .number,
        last
    );
    assert_eq!(result.state_at.map(|h| h.number), state);
    assert_eq!(result.verified_end, offset);
    let [f] = result.findings.as_slice() else {
        unreachable!("one unsound run")
    };
    assert_eq!(
        (f.refusal.name, f.offset, f.byte_count),
        (
            "unsound_run",
            offset,
            result.captured_len.saturating_sub(offset)
        )
    );
}
#[test] // Sea 9, Opn 7
fn reason_actor_kind_and_name_domains_precede_snapshot_use() -> Result<(), String> {
    let mut table = Table::default();
    let folder = Folder::new("snapshot-domain");
    let path = folder.path();
    let rows = atlas_rows(&path);
    assert_eq!(file(2, &normal(2), &rows), ATLAS);
    for n in [2, 3] {
        let invalid = [
            Fixture {
                reason: 3,
                ..normal(n)
            },
            Fixture {
                reason: 99,
                ..normal(n)
            },
            Fixture {
                actor: -1,
                ..normal(n)
            },
            Fixture {
                actor: 9_007_199_254_740_992,
                ..normal(n)
            },
            Fixture {
                kind: 0,
                ..normal(n)
            },
            Fixture {
                kind: 7,
                ..normal(n)
            },
            Fixture {
                name: "Ada\u{2028}B".into(),
                ..normal(n)
            },
            Fixture {
                name: "Ada\u{00a0}".into(),
                ..normal(n)
            },
            Fixture {
                name: "Å".repeat(201),
                ..normal(n)
            },
        ];
        table.numbered(&format!("record {n}, invalid field"), invalid, |facts| {
            check_physical_stop(n, &facts, &rows, &path);
        });
    }
    table.finish()
}
#[test] // Opn 7
fn legal_wire_values_reach_contextual_checks() -> Result<(), String> {
    let mut table = Table::default();
    let folder = Folder::new("snapshot-context");
    let path = folder.path();
    let rows = atlas_rows(&path);
    table.numbered(
        "context",
        [
            Fixture {
                actor: 0,
                ..normal(2)
            },
            Fixture {
                reason: 2,
                ..normal(2)
            },
            Fixture {
                reason: 4,
                ..normal(2)
            },
        ],
        |facts| {
            let result = report(&path, &file(2, &facts, &rows));
            assert_eq!(result.last_joined.expect("joined").number, 2);
            assert!(result.state_at.is_none());
            assert_eq!(
                result.findings.first().expect("candidate").refusal.name,
                "snapshot_unreadable"
            );
        },
    );
    table.each(
        [1, 2, 4, 5],
        |reason| format!("snapshot reason {reason}"),
        |reason| {
            let facts = Fixture {
                counter: 2,
                reason,
                kind: 6,
                actor: 9_007_199_254_740_991,
                name: "Å".repeat(200),
            };
            let result = report(&path, &file(3, &facts, &rows));
            assert_eq!(result.last_joined.expect("joined").number, 3);
            assert_eq!(result.verified_end, result.captured_len);
            assert_eq!(result.state_at.expect("Atlas").number, 2);
            // Ruling 6: check admission after the physical join.
            assert_eq!(
                result
                    .findings
                    .iter()
                    .map(|f| f.refusal.name)
                    .collect::<Vec<_>>(),
                if matches!(reason, 2 | 4) {
                    vec![]
                } else {
                    vec!["not_by_the_rules"]
                }
            );
        },
    );
    table.finish()
}

#[test] // Sea 9
fn native_counter_must_fit_the_file_before_document_validation() -> Result<(), String> {
    let mut table = Table::default();
    let folder = Folder::new("native-counter");
    let path = folder.path();
    let rows = atlas_rows(&path);
    let maximum = (1_i64 << 53) - 1;
    for number in [2, 3] {
        table.each(
            [-1, maximum + 1],
            |outside| format!("record {number}, counter {outside}"),
            |outside| {
                let facts = Fixture {
                    counter: outside,
                    ..normal(number)
                };
                check_physical_stop(number, &facts, &rows, &path);
            },
        );
        table.check(format!("record {number}, maximum counter"), || {
            let within = Fixture {
                counter: maximum,
                ..normal(number)
            };
            let measured = report(&path, &file(number, &within, &rows));
            assert_eq!(measured.verified_end, measured.captured_len);
            assert_eq!(
                measured.last_joined.expect("joined record").number,
                number.unsigned_abs()
            );
        });
    }
    table.check("counter below greatest identity", || {
        let too_low = Fixture {
            counter: 1,
            ..normal(2)
        };
        let checked = report(&path, &file(2, &too_low, &rows));
        assert_eq!(checked.last_joined.expect("joined candidate").number, 2);
        assert_eq!(
            checked
                .findings
                .first()
                .expect("candidate finding")
                .refusal
                .name,
            "snapshot_unreadable"
        );
        let invalid_roll = Fixture {
            actor: 2,
            ..too_low
        };
        let mixed = report(&path, &file(2, &invalid_roll, &rows));
        assert_eq!(
            mixed.findings, checked.findings,
            "Opn 7 preserves every Document finding"
        );
        assert!(
            matches!(&mixed.findings[0].refusal.cause, verity_record::InTheWay::Findings(findings) if findings.len() == 2)
        );
    });
    table.finish()
}
