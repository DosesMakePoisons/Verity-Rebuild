//! Conversion of checked Document rows into native field slots.
//! Used by: native creation and the field transport API.
use crate::FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use crate::project::ThingKind;
use crate::{DocumentFields, FieldValue};
use verity_document::{
    Alignment, Document, Facing, Formats, Identity, Own, ProjectFacts, Row, Slant,
};

/// Save the existing Document number so links and ordered members still refer to the same row.
/// Used by: `row_fields`.
fn identity(id: Identity) -> FieldValue {
    crate::wire::whole(id.value())
}
/// Write the thirteen numbered style values in the order the reader checks. Lengths retain
/// their exact counts.
/// Used by: `row_fields`.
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
/// Snapshots and title changes save the same four project fields in Sea 3 order.
/// Used by: `row_fields`, `append_wire::change`.
pub(crate) fn project_values(project: ProjectFacts) -> Vec<FieldValue> {
    vec![
        Text(project.title),
        Text(project.author),
        Text(project.language),
        List(Vec::new()),
    ]
}

/// Emit the kind's full saved shape, including empty reserved slots. Preserve the identity and
/// member order from Document.
/// Used by: `row_fields` and grouped change encoding.
#[allow(
    clippy::too_many_lines,
    reason = "The seven flat arms mirror the allocated Document table."
)]
pub(crate) fn row_values(value: Own, order: Vec<Identity>) -> (FieldValue, FieldValue) {
    let empty = || List(Vec::new());
    let members = || List(order.into_iter().map(identity).collect());
    let kind = ThingKind::of(&value);
    let (mut own, lists) = match value {
        Own::Story(v) => (vec![crate::publication::story(v)], vec![]),
        Own::Paragraph(v) => (vec![crate::publication::paragraph(v)], vec![]),
        Own::Frame(v) => (vec![crate::publication::frame(v)], vec![]),
        Own::Project(value) => (project_values(value), vec![members()]),
        Own::Docket(value) => {
            let facing = match value.pagination.facing {
                Facing::Single => 1,
                Facing::FirstRight => 2,
                Facing::FirstLeft => 3,
            };
            (
                vec![
                    Text(value.name),
                    Whole(facing),
                    pagination(value.pagination),
                ],
                vec![members(), empty()],
            )
        }
        Own::Style(value) => (
            vec![Text(value.name), Nothing, formats(value.formats)],
            vec![],
        ),
        Own::Page(value) => (
            vec![
                Whole(value.size.width.count()),
                Whole(value.size.height.count()),
                Nothing,
                page_links(value.working, value.role),
                empty(),
            ],
            vec![empty()],
        ),
        Own::Asset { fingerprint, label } => {
            (vec![Bytes(fingerprint.to_vec()), Text(label)], vec![])
        }
        Own::Original { asset, hidden } => {
            (vec![identity(asset), Whole(i64::from(hidden))], vec![])
        }
        Own::Format {
            original,
            definition,
        } => (
            vec![
                original.map_or(Nothing, identity),
                Whole(definition.border_width.count()),
            ],
            vec![],
        ),
    };
    if kind != ThingKind::Project {
        own.extend([Nothing, Text(String::new()), empty()]);
    }
    (Group(own), List(lists))
}

/// Keep snapshot and change row representations identical.
/// Used by: `document_fields` and grouped change encoding.
pub(crate) fn row_fields(row: Row) -> FieldValue {
    let kind = ThingKind::of(&row.own);
    let (own, lists) = row_values(row.own, row.order);
    Group(vec![
        identity(row.id),
        Whole(i64::from(kind.saved_number())),
        own,
        lists,
    ])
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

// Preserve the original scalar for legacy facts. A tagged group in the same
// slot makes unsupported extended rows fail closed on earlier readers.
fn pagination(p: verity_document::DocketPagination) -> FieldValue {
    if let verity_document::Numbering::Start(n) = p.numbering
        && p == verity_document::DocketPagination::legacy(p.facing, n)
    {
        return Whole(i64::from(n));
    }
    Group(vec![
        Whole(1),
        Text(p.numbering.keyword()),
        Text(p.number_style.keyword().into()),
        Text(p.opening_page.keyword().into()),
        Text(p.folio_visibility.keyword().into()),
        Text(p.overflow.keyword().into()),
        Text(p.contraction.keyword().into()),
        p.opening_format.map_or(Nothing, identity),
        p.continuation_format.map_or(Nothing, identity),
    ])
}

// Keep the legacy format link scalar on authored pages.
fn page_links(format: Option<Identity>, role: verity_document::PageRole) -> FieldValue {
    use verity_document::PageRole;
    let link = format.map_or(Nothing, identity);
    match role {
        PageRole::Authored => link,
        PageRole::Continuation { owner } => Group(vec![Whole(1), link, Whole(1), identity(owner)]),
        PageRole::Reserved {
            purpose,
            allowed_owner,
        } => Group(vec![
            Whole(1),
            link,
            Whole(2),
            purpose.map_or(Nothing, Text),
            allowed_owner.map_or(Nothing, identity),
        ]),
    }
}
