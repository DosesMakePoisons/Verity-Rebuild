//! Conversion of checked Document rows into native field slots.
//! Used by: native creation and the field transport API.
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::{DocumentFields, FieldValue};
use verity_document::{Alignment, Document, Facing, Formats, Identity, Own, Row, Slant};

fn identity(id: Identity) -> FieldValue {
    // Document bounds all public identities to 53 bits.
    Whole(i64::from_be_bytes(id.value().to_be_bytes()))
}
fn formats(value: Formats) -> FieldValue {
    let slant = match value.slant {
        Slant::Upright => 1,
        Slant::Slanted => 2,
    };
    let alignment = match value.alignment {
        Alignment::Start => 1,
        Alignment::End => 2,
        Alignment::Centre => 3,
        Alignment::Justified => 4,
    };
    let items = [
        Text(value.family),
        Whole(value.size.count()),
        Whole(i64::from(value.weight)),
        Whole(slant),
        Text(value.language),
        Whole(alignment),
        Whole(value.leading.count()),
        Whole(value.start_indent.count()),
        Whole(value.end_indent.count()),
        Whole(value.first_indent.count()),
        Whole(value.space_before.count()),
        Whole(value.space_after.count()),
        Whole(i64::from(value.hyphenation)),
    ];
    List(
        (1..)
            .zip(items)
            .map(|(number, item)| Group(vec![Whole(number), item]))
            .collect(),
    )
}
#[allow(
    clippy::too_many_lines,
    reason = "The seven flat arms mirror the allocated Document table."
)]
fn row_fields(row: Row) -> FieldValue {
    let empty = || List(Vec::new());
    let members = || List(row.order.into_iter().map(identity).collect());
    let (kind, mut own, lists) = match row.own {
        Own::Project(value) => (
            1,
            vec![
                Text(value.title),
                Text(value.author),
                Text(value.language),
                empty(),
            ],
            vec![members()],
        ),
        Own::Docket(value) => {
            let facing = match value.facing {
                Facing::Single => 1,
                Facing::FirstRight => 2,
                Facing::FirstLeft => 3,
            };
            (
                2,
                vec![
                    Text(value.name),
                    Whole(facing),
                    Whole(i64::from(value.first_number)),
                ],
                vec![members(), empty()],
            )
        }
        Own::Style(value) => (
            3,
            vec![Text(value.name), Nothing, formats(value.formats)],
            vec![],
        ),
        Own::Page(value) => (
            4,
            vec![
                Whole(value.size.width.count()),
                Whole(value.size.height.count()),
                Nothing,
                value.working.map_or(Nothing, identity),
                empty(),
            ],
            vec![empty()],
        ),
        Own::Asset { fingerprint, label } => {
            (5, vec![Bytes(fingerprint.to_vec()), Text(label)], vec![])
        }
        Own::Original { asset, hidden } => {
            (6, vec![identity(asset), Whole(i64::from(hidden))], vec![])
        }
        Own::Format {
            original,
            definition,
        } => (
            7,
            vec![
                original.map_or(Nothing, identity),
                Whole(definition.border_width.count()),
            ],
            vec![],
        ),
    };
    if kind != 1 {
        own.extend([Nothing, Text(String::new()), empty()]);
    }
    Group(vec![identity(row.id), Whole(kind), Group(own), List(lists)])
}
/// Exports every checked row and its ordered members without reassigning identities.
/// Used by: `FirstRecords::file`, `tests/foundation/mod.rs`.
pub fn document_fields(document: &Document) -> DocumentFields {
    let snapshot = document.snapshot();
    DocumentFields {
        counter: snapshot.counter,
        rows: snapshot.rows.into_iter().map(row_fields).collect(),
    }
}
