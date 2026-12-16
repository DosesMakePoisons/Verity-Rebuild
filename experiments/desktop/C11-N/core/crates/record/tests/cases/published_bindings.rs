//! Asset labels and bindings on published revisions.
//! Used by the Record change replay tests.
use super::{
    ATLAS, Group, Identity, Nothing, Table, Whole, asset, change, fingerprint, labelled, own,
    padded, part, read, row,
};
use verity_document::Own;

fn check_asset_updates(base: &[u8], data: &[u8], payload: &[u8]) {
    let renamed = change(
        data,
        4,
        vec![own(3, asset(payload), labelled(payload, "Renamed"))],
        vec![],
    );
    assert_eq!(
        read(&renamed, (4, 4, 5), None)
            .document
            .row(Identity::new(3).expect("asset id"))
            .expect("live asset")
            .own,
        Own::Asset {
            fingerprint: fingerprint(payload),
            label: "Renamed".into()
        }
    );
    let fresh_rebind = change(
        base,
        3,
        vec![
            Group(vec![Whole(1), row(3, 5, asset(payload))]),
            own(3, asset(payload), asset(b"other")),
        ],
        vec![],
    );
    read(&fresh_rebind, (2, 3, 2), Some("not_by_the_rules"));
}

#[test] // Opn 11
fn binding_changes_are_checked_on_the_published_revision() -> Result<(), String> {
    let mut table = Table::default();
    let original = |hidden| padded(Whole(3), Whole(hidden));
    let format = |reference| padded(reference, Whole(2));
    let attach = |n, k, data| Group(vec![Whole(1), row(n, k, data)]);
    let payload = b"origin";
    let base = [
        &ATLAS[..132],
        &part(3, payload, fingerprint(payload)),
        &ATLAS[132..],
    ]
    .concat();
    let data = change(
        &base,
        3,
        vec![
            attach(3, 5, asset(payload)),
            attach(4, 6, original(0)),
            attach(5, 7, format(Whole(4))),
        ],
        vec![],
    );
    let imported = read(&data, (3, 3, 5), None);
    table.check("asset updates", || {
        check_asset_updates(&base, &data, payload);
    });
    let detach = own(5, format(Whole(4)), format(Nothing));
    let show = own(4, original(0), original(1));
    table.numbered(
        "binding change",
        [
            vec![detach.clone()],
            vec![own(3, asset(payload), asset(b"other"))],
            vec![
                attach(6, 6, original(0)),
                own(5, format(Whole(4)), format(Whole(6))),
            ],
        ],
        |writes| {
            let invalid = change(&data, 4, writes, vec![]);
            let view = read(&invalid, (3, 4, 5), Some("not_by_the_rules"));
            assert_eq!(view.document, imported.document);
        },
    );
    check_precedence(&mut table, &data, &detach, &imported.document);
    table.check("restored binding", || {
        let restored = change(
            &data,
            4,
            vec![detach, show, own(5, format(Nothing), format(Whole(4)))],
            vec![],
        );
        let view = read(&restored, (4, 4, 5), None);
        let reference = view
            .document
            .row(Identity::new(4).expect("original"))
            .expect("retained");
        assert!(matches!(reference.own, Own::Original { .. }));
        assert_ne!(view.document, imported.document);
    });
    table.finish()
}

fn check_precedence(
    table: &mut Table,
    data: &[u8],
    detach: &crate::FieldValue,
    expected: &verity_document::Document,
) {
    // Ruling 4. Owner kind, earlier value and unknown identity, in both orders.
    for (cause, misfit) in [
        ("wrong kind", own(0, super::page(8), super::page(9))),
        (
            "wrong earlier value",
            own(0, super::title("Wrong"), super::title("New")),
        ),
        ("unknown owner", own(99, super::page(8), super::page(9))),
    ] {
        table.check(format!("{cause} alone"), || {
            read(
                &change(data, 4, vec![misfit.clone()], vec![]),
                (3, 4, 5),
                Some("does_not_fit"),
            );
        });
        table.numbered(
            cause,
            [
                vec![detach.clone(), misfit.clone()],
                vec![misfit, detach.clone()],
            ],
            |writes| {
                let invalid = change(data, 4, writes, vec![]);
                let view = read(&invalid, (3, 4, 5), Some("not_by_the_rules"));
                assert_eq!(view.document, *expected);
            },
        );
    }
}
