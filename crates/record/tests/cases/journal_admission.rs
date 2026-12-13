//! Public replay and append decisions for authenticated records with one altered field.
use super::{ATLAS, Folder, checked, expected, field, part, project};
use crate::cases::table::Table;
use std::{fs, path::Path};
use verity_record::FieldValue::{self, Bytes, Group, List, Nothing, Text, Whole};
use verity_record::{
    AppendOutcome, NotYetBuilt, TitleEdit, append_title, document_fields, fingerprint,
};

struct Record {
    kind: i64,
    maker: i64,
    time: FieldValue,
    given: Vec<FieldValue>,
    worked: Vec<FieldValue>,
    content: Vec<FieldValue>,
}

fn name(id: i64, list: FieldValue) -> FieldValue {
    Group(vec![Whole(id), list])
}

fn title(author: &str, language: &str) -> Record {
    let own = |title: &str, writer: &str, lang: &str| {
        Group(vec![
            Text(title.into()),
            Text(writer.into()),
            Text(lang.into()),
            List(vec![]),
        ])
    };
    let write = Group(vec![
        Whole(3),
        Whole(0),
        own("Atlas", "Ada", "en"),
        own("New", author, language),
    ]);
    Record {
        kind: 3,
        maker: 1,
        time: Nothing,
        given: vec![],
        worked: vec![name(0, Nothing)],
        content: vec![List(vec![write])],
    }
}

fn framed(record: Record, number: i64, previous: &[u8]) -> Vec<u8> {
    let body = field(&Group(vec![
        Whole(1),
        Bytes(project().into()),
        Whole(number),
        Bytes(previous.into()),
        Whole(record.kind),
        Whole(record.maker),
        record.time,
        List(record.given),
        List(record.worked),
        Group(record.content),
    ]));
    part(2, &body, fingerprint(&body))
}

#[derive(PartialEq)]
enum Disposition {
    Replayed(&'static str, &'static str),
    Outside,
    Rejected,
}
use Disposition::{Outside, Rejected, Replayed};

fn check(path: &Path, base: &[u8], record: Record, outcome: &Disposition) {
    let kind = u8::try_from(record.kind).expect("known kind");
    let opaque = framed(record, 3, base.last_chunk::<32>().expect("snapshot seal"));
    let data = [base, &opaque].concat();
    fs::write(path, &data).expect("write closed input");
    let view = checked(path);
    let report = &view.report;
    let head = report.last_joined.expect("physically joined record");
    assert_eq!(head.number, 3);
    assert_eq!(report.verified_end, report.captured_len);
    let offset = u64::try_from(base.len()).expect("small base");
    // Ruling 6: replay the complete project write.
    if let Replayed(author, language) = *outcome {
        assert!(report.findings.is_empty() && view.unsupported.is_none());
        let mut values = super::start();
        values.project.title = "New".into();
        values.project.author = author.into();
        values.project.language = language.into();
        assert_eq!(
            view.document,
            verity_document::Document::new(values).expect("expected")
        );
        assert_eq!(
            view.last_change.is_some(),
            author == "Ada" && language == "en"
        );
        assert_eq!(report.state_at, Some(head));
        return;
    }
    assert_eq!(report.state_at, Some(view.starting_snapshot));
    assert_eq!(view.document, expected("Atlas"));
    super::stopped(report, offset, Some(3));
    if *outcome == Outside {
        assert!(report.findings.is_empty());
        let boundary = view.unsupported.expect("record outside pilot");
        assert_eq!(
            (boundary.head, boundary.kind, boundary.offset),
            (head, kind, offset)
        );
    } else {
        assert!(view.unsupported.is_none());
        let [finding] = report.findings.as_slice() else {
            unreachable!("one rule finding")
        };
        assert_eq!(
            (finding.refusal.name, finding.offset, finding.after),
            // Ruling 6: no successor at EOF.
            ("not_by_the_rules", offset, None)
        );
    }
}

#[test] // Add 4, Opn 11
fn journal_metadata_limits_distinguish_invalid_records_from_intact_metadata() -> Result<(), String>
{
    let mut table = Table::default();
    let dir = Folder::new("journal-metadata");
    let verify = |record, want| check(&dir.path(), ATLAS, record, &want);
    let item = |index: usize| Group(vec![Text(index.to_string()), Bytes(vec![])]);
    table.numbered(
        "given items",
        [
            ((0..64).map(item).collect(), Outside),
            ((0..65).map(item).collect(), Rejected),
            (vec![item(0), item(0)], Rejected),
        ],
        |(given, want)| {
            verify(
                Record {
                    given,
                    ..title("Ada", "en")
                },
                want,
            );
        },
    );
    table.numbered(
        "worked from",
        [
            (vec![name(0, Nothing)], Replayed("Ada", "en")),
            (vec![name(0, Whole(0))], Replayed("Ada", "en")),
            (vec![name(1, Nothing), name(0, Nothing)], Rejected),
            (vec![name(0, Nothing), name(0, Whole(1))], Rejected),
            (vec![name(0, Whole(0)), name(1, Nothing)], Rejected),
        ],
        |(worked, want)| {
            verify(
                Record {
                    worked,
                    ..title("Ada", "en")
                },
                want,
            );
        },
    );
    table.numbered(
        "title fields",
        [
            (title("Another", "en"), Replayed("Another", "en")),
            (title("Ada", "fr"), Replayed("Ada", "fr")),
            (
                Record {
                    content: vec![List(vec![])],
                    ..title("Ada", "en")
                },
                Rejected,
            ),
        ],
        |(record, want)| verify(record, want),
    );
    table.finish()
}

#[test] // Opn 11
fn journal_roll_and_snapshot_actor_rules_precede_the_replay_boundary() -> Result<(), String> {
    let mut table = Table::default();
    let dir = Folder::new("journal-actors");
    let rename = Text("Previous".into());
    table.numbered(
        "roll entry",
        [
            (1, 2, Nothing, Outside),
            (2, 2, Nothing, Outside),
            (2, 2, rename.clone(), Rejected),
            (2, 3, Nothing, Rejected),
            (1, 2, rename, Outside),
        ],
        |(maker, id, earlier, want)| {
            let content = vec![Whole(id), Whole(1), earlier, Text("Next".into())];
            let roll = Record {
                kind: 1,
                maker,
                time: Nothing,
                given: vec![],
                worked: vec![],
                content,
            };
            check(&dir.path(), ATLAS, roll, &want);
        },
    );
    table.numbered(
        "snapshot",
        [
            (0, Nothing, 2, Outside),
            (0, Nothing, 4, Outside),
            (1, Nothing, 2, Rejected),
            (0, Whole(1), 2, Rejected),
            (0, Nothing, 1, Rejected),
        ],
        |(maker, time, reason, want)| {
            let content = vec![Whole(reason), List(vec![]), Whole(0), List(vec![])];
            let snapshot = Record {
                kind: 2,
                maker,
                time,
                given: vec![],
                worked: vec![],
                content,
            };
            check(&dir.path(), ATLAS, snapshot, &want);
        },
    );
    table.finish()
}

fn atlas_copy() -> Vec<u8> {
    let doc = document_fields(&expected("Atlas"));
    let roll = List(vec![Group(vec![Whole(1), Whole(1), Text("Ada".into())])]);
    let content = vec![Whole(5), roll, Whole(2), List(doc.rows)];
    let copy = Record {
        kind: 2,
        maker: 1,
        time: Whole(1_796_904_000),
        given: vec![],
        worked: vec![],
        content,
    };
    let snapshot = framed(copy, 2, &ATLAS[347..379]);
    [&ATLAS[..379], &snapshot].concat()
}

#[test] // Snp 3, Wri 7
fn ordinary_append_requires_the_original_snapshot_seal_and_exact_file_extent() -> Result<(), String>
{
    let mut table = Table::default();
    let dir = Folder::new("ordinary-evidence");
    let path = dir.path();
    let copy = atlas_copy();
    assert_eq!(copy.len(), ATLAS.len());
    check(&path, &copy, title("Ada", "en"), &Outside);
    let extra = [ATLAS, &part(47, b"", fingerprint(b""))].concat();
    table.numbered("starting file", [copy, extra], |data| {
        fs::write(&path, &data).expect("write checked non-ordinary starting file");
        let before = checked(&path);
        assert_eq!(before.document, expected("Atlas"));
        assert!(before.report.findings.is_empty());
        let edit = TitleEdit {
            expected: crate::open_file(&path)
                .expect("author revision")
                .report
                .state_at
                .expect("applied"),
            title: "New".into(),
            time: None,
            actor: 1,
            worked_from: vec![],
            given: vec![],
        };
        let AppendOutcome::InspectionOnly { reason, .. } =
            append_title(&path, edit).expect("inspectable input")
        else {
            unreachable!("ordinary source required")
        };
        assert_eq!(reason, NotYetBuilt::StartingFileRequired);
        assert_eq!(fs::read(&path).expect("closed input"), data);
    });
    table.finish()
}

#[test] // Add 4
fn append_diagnostics_preserve_the_requested_actor_and_damage_priority() -> Result<(), String> {
    let mut table = Table::default();
    let dir = Folder::new("diagnostic-priority");
    let interrupted = [ATLAS, &[0x89]].concat();
    for (base, actor, time, tag, words, cause) in [
        (
            &interrupted[..],
            0,
            Some(-1),
            "word_needed",
            "This file is damaged, and your word is needed to go on.",
            verity_record::InTheWay::None,
        ),
        (
            ATLAS,
            0,
            Some(-1),
            "unknown_actor",
            "Nobody of that number is on this project's roll.",
            verity_record::InTheWay::Actor(0),
        ),
        (
            ATLAS,
            1,
            Some(-1),
            "time_not_allowed",
            "A record cannot hold that time.",
            verity_record::InTheWay::Limit("time"),
        ),
    ] {
        table.check(tag, || {
            let path = dir.path();
            fs::write(&path, base).expect("write closed input");
            let edit = TitleEdit {
                expected: crate::open_file(&path)
                    .expect("author revision")
                    .report
                    .state_at
                    .expect("applied"),
                title: "New".into(),
                time,
                actor,
                worked_from: vec![],
                given: vec![],
            };
            let error = append_title(&path, edit).expect_err("admission refusal");
            assert_eq!(
                (
                    error.refusal.name,
                    error.refusal.sentence,
                    error.refusal.cause
                ),
                (tag, words, cause)
            );
            assert_eq!(fs::read(&path).expect("refusal preserves input"), base);
        });
    }
    table.finish()
}
