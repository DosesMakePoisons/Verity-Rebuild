//! Opn 5 and 8, ruling 2. A skipped part cannot supply a seal, a number or a state.
use super::{
    ATLAS, Bytes, Folder, Group, List, Nothing, Text, Whole, field, fingerprint, fs, part, project,
    start,
};
use crate::cases::table::Table;
use verity_document::Document;
use verity_record::{Coverage, InTheWay, open_file};

const THIRD: &[u8] = include_bytes!("../fixtures/complete-append.verity");

fn edit(number: i64, prefix: &[u8], before: &str, after: &str) -> Vec<u8> {
    let own = |s: &str| {
        Group(vec![
            Text(s.into()),
            Text("Ada".into()),
            Text("en".into()),
            List(vec![]),
        ])
    };
    let write = Group(vec![Whole(3), Whole(0), own(before), own(after)]);
    let seal = prefix.last_chunk::<32>().expect("complete predecessor");
    let body = field(&Group(vec![
        Whole(1),
        Bytes(project().into()),
        Whole(number),
        Bytes(seal.to_vec()),
        Whole(3),
        Whole(1),
        Nothing,
        List(vec![]),
        List(vec![Group(vec![Whole(0), Nothing])]),
        Group(vec![List(vec![write])]),
    ]));
    part(2, &body, fingerprint(&body))
}

#[test] // Opn 5
fn a_repeated_number_and_a_lower_number_do_not_strand_the_next_edit() -> Result<(), String> {
    let mut table = Table::default();
    let folder = Folder::new("skip-then-edit");
    let path = folder.path();
    let fourth = edit(4, THIRD, "Atlas revised", "Atlas final");
    let other = edit(3, ATLAS, "Atlas", "Discard me");
    let mut expected = start();
    "Atlas final".clone_into(&mut expected.project.title);
    let document = Document::new(expected).expect("final revision");
    table.numbered(
        "skipped part",
        [&THIRD[1337..], &other, &ATLAS[132..379], &ATLAS[379..]],
        |skipped| {
            let bytes = [THIRD, skipped, &fourth].concat();
            fs::write(&path, &bytes).expect("write out-of-turn part");
            {
                let view = open_file(&path).expect("checked file");
                assert_eq!(view.document, document);
                assert_eq!(view.coverage, Coverage::Current);
                let r = view.report;
                assert_eq!(r.verified_end, 1726);
                assert_eq!(r.last_joined, r.state_at);
                let head = r.state_at.expect("fourth");
                assert_eq!(head.number, 4);
                assert_eq!(&head.seal, fourth.last_chunk::<32>().expect("fourth seal"));
                assert!(r.first_unapplied.is_none());
                assert_eq!(r.findings.len(), 1);
                let f = &r.findings[0];
                assert_eq!((f.refusal.name, f.offset), ("record_out_of_turn", 1726));
                assert_eq!(usize::try_from(f.byte_count), Ok(skipped.len()));
                assert_eq!((f.before, f.after), (Some(3), Some(4)));
                assert_eq!(f.refusal.cause, InTheWay::None);
            }
            assert_eq!(fs::read(&path).expect("unchanged"), bytes);
        },
    );
    table.finish()
}

#[test] // Opn 5
fn an_edit_joined_only_to_a_skipped_seal_is_a_break() -> Result<(), String> {
    let mut table = Table::default();
    let folder = Folder::new("wrong-seal-after-skip");
    let path = folder.path();
    let skipped = edit(3, ATLAS, "Atlas", "Wrong history");
    let stop = u64::try_from(THIRD.len() + skipped.len()).expect("small case");
    for (number, reason) in [(4, "does_not_join"), (5, "record_missing")] {
        table.check(format!("record {number}"), || {
            let next = edit(number, &skipped, "Atlas revised", "Invalid");
            let later = edit(number + 1, &next, "Invalid", "Later");
            fs::write(&path, [THIRD, &skipped, &next, &later].concat())
                .expect("write broken history");
            let r = open_file(&path).expect("prefix").report;
            assert_eq!(r.state_at.expect("last applied").number, 3);
            assert_eq!(r.last_joined, r.state_at);
            assert_eq!(r.verified_end, 1726);
            assert_eq!(r.first_unapplied.expect("break").offset, stop);
            let n = u64::try_from(number).expect("number");
            assert_eq!(r.findings.len(), 2);
            let f = &r.findings[1];
            assert_eq!((f.refusal.name, f.byte_count, f.offset), (reason, 0, stop));
            assert_eq!((f.before, f.after), (Some(3), Some(n)));
            assert_eq!(r.findings[0].after, Some(n));
        });
    }
    table.finish()
}

#[test] // Opn 8
fn pending_gaps_and_skipped_records_share_the_next_in_turn_neighbor() -> Result<(), String> {
    let mut table = Table::default();
    let folder = Folder::new("two-skipped");
    let path = folder.path();
    let fourth = edit(4, THIRD, "Atlas revised", "Final");
    let skipped = &ATLAS[132..379];
    let bytes = [THIRD, b"gap", skipped, skipped, &fourth].concat();
    fs::write(&path, bytes).expect("write repeated rolls");
    let r = open_file(&path).expect("final revision").report;
    table.check("finding count and gap", || {
        assert_eq!(r.findings.len(), 3);
        assert_eq!(r.findings[0].refusal.name, "unsound_run");
    });
    table.numbered("finding", r.findings, |f| {
        assert_eq!((f.before, f.after), (Some(3), Some(4)));
    });
    table.check("state at record 4", || {
        assert_eq!(r.state_at.expect("fourth").number, 4);
    });
    table.finish()
}
