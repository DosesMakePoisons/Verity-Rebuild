//! Two independent spellings of one seven-kind Document with a spent ceiling of 22.
use FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use verity_document::{
    Alignment, BaseStyle, DocketFacts, Facing, Formats, Identity, Own, PageFacts, PageFormat,
    PageSize, ProjectFacts, Row, Slant, Snapshot,
};
use verity_numbers::length::Length;
use verity_record::{DocumentFields, FieldValue};

pub(super) const TOP: u64 = (1_u64 << 53) - 1;
pub(super) const PRINT: [u8; 32] = [
    2, 67, 199, 141, 255, 0, 36, 7, 88, 188, 33, 132, 70, 109, 202, 28, 19, 8, 64, 71, 58, 0, 90,
    177, 251, 88, 25, 16, 13, 32, 34, 68,
];

fn ident(number: u64) -> Identity {
    Identity::new(number).expect("representable fixture value")
}

fn units(value: i64) -> Length {
    Length::new(value).expect("representable fixture value")
}

fn typed_row(number: u64, own: Own, order: &[u64]) -> Row {
    Row {
        id: ident(number),
        own,
        order: order.iter().map(|n| ident(*n)).collect(),
    }
}

fn typed_page(id: u64, width: i64, height: i64, working: u64) -> Row {
    typed_row(
        id,
        Own::Page(PageFacts {
            role: verity_document::PageRole::Authored,
            size: PageSize {
                width: units(width),
                height: units(height),
            },
            working: Some(ident(working)),
        }),
        &[],
    )
}
fn typed_docket(id: u64, name: &str, page_setup: (Facing, u32), pages: &[u64]) -> Row {
    let (facing, first_number) = page_setup;
    typed_row(
        id,
        Own::Docket(DocketFacts {
            name: name.into(),
            pagination: verity_document::DocketPagination::legacy(facing, first_number),
        }),
        pages,
    )
}
fn typed_format(id: u64, original: Option<Identity>, width: i64) -> Row {
    typed_row(
        id,
        Own::Format {
            original,
            definition: PageFormat {
                border_width: units(width),
            },
        },
        &[],
    )
}

fn base_style() -> BaseStyle {
    BaseStyle {
        name: "Básico".into(),
        formats: Formats {
            family: "Marée".into(),
            size: units(340_001),
            weight: 409,
            slant: Slant::Slanted,
            language: "fr-CA".into(),
            alignment: Alignment::End,
            leading: units(710_002),
            start_indent: units(15),
            end_indent: units(27),
            first_indent: units(-39),
            space_before: units(53),
            space_after: units(81),
            hyphenation: true,
        },
    }
}

pub(super) fn typed() -> Snapshot {
    Snapshot {
        counter: 22,
        rows: vec![
            typed_row(
                0,
                Own::Project(ProjectFacts {
                    title: "Le quai".into(),
                    author: "Ame\u{301}lie".into(),
                    language: "fr".into(),
                }),
                &[9, 1],
            ),
            typed_docket(1, "Notes", (Facing::FirstRight, 35), &[8, 4]),
            typed_row(2, Own::Style(base_style()), &[]),
            typed_page(4, 103, 211, 7),
            typed_row(
                5,
                Own::Asset {
                    fingerprint: PRINT,
                    label: "Original".into(),
                },
                &[],
            ),
            typed_row(
                6,
                Own::Original {
                    asset: ident(5),
                    hidden: true,
                },
                &[],
            ),
            typed_format(7, Some(ident(6)), 903),
            typed_page(8, 222, 111, 10),
            typed_docket(9, "Amont", (Facing::FirstLeft, 71), &[]),
            typed_format(10, None, 23),
        ],
    }
}

pub(super) fn text(value: &str) -> FieldValue {
    Text(value.to_string())
}

pub(super) fn list() -> FieldValue {
    List(Vec::new())
}

fn numbers(values: &[i64]) -> FieldValue {
    List(values.iter().copied().map(Whole).collect())
}

pub(super) fn row(id: i64, kind: i64, own: Vec<FieldValue>, orders: Vec<FieldValue>) -> FieldValue {
    Group(vec![Whole(id), Whole(kind), Group(own), List(orders)])
}

fn page_fields(id: i64, width: i64, height: i64, working: i64) -> FieldValue {
    row(
        id,
        4,
        vec![
            Whole(width),
            Whole(height),
            Nothing,
            Whole(working),
            list(),
            Nothing,
            text(""),
            list(),
        ],
        vec![list()],
    )
}
fn docket_fields(id: i64, name: &str, page_setup: (i64, i64), pages: FieldValue) -> FieldValue {
    let (facing, first) = page_setup;
    row(
        id,
        2,
        vec![
            text(name),
            Whole(facing),
            Whole(first),
            Nothing,
            text(""),
            list(),
        ],
        vec![pages, list()],
    )
}

fn format_fields() -> FieldValue {
    let formats = vec![
        (1, text("Marée")),
        (2, Whole(340_001)),
        (3, Whole(409)),
        (4, Whole(2)),
        (5, text("fr-CA")),
        (6, Whole(2)),
        (7, Whole(710_002)),
        (8, Whole(15)),
        (9, Whole(27)),
        (10, Whole(-39)),
        (11, Whole(53)),
        (12, Whole(81)),
        (13, Whole(1)),
    ];
    List(
        formats
            .into_iter()
            .map(|(n, v)| Group(vec![Whole(n), v]))
            .collect(),
    )
}

pub(super) fn fields() -> DocumentFields {
    DocumentFields {
        counter: 22,
        rows: vec![
            row(
                0,
                1,
                vec![text("Le quai"), text("Ame\u{301}lie"), text("fr"), list()],
                vec![numbers(&[9, 1])],
            ),
            docket_fields(1, "Notes", (2, 35), numbers(&[8, 4])),
            row(
                2,
                3,
                vec![
                    text("Básico"),
                    Nothing,
                    format_fields(),
                    Nothing,
                    text(""),
                    list(),
                ],
                vec![],
            ),
            page_fields(4, 103, 211, 7),
            row(
                5,
                5,
                vec![
                    Bytes(PRINT.to_vec()),
                    text("Original"),
                    Nothing,
                    text(""),
                    list(),
                ],
                vec![],
            ),
            row(
                6,
                6,
                vec![Whole(5), Whole(1), Nothing, text(""), list()],
                vec![],
            ),
            row(
                7,
                7,
                vec![Whole(6), Whole(903), Nothing, text(""), list()],
                vec![],
            ),
            page_fields(8, 222, 111, 10),
            docket_fields(9, "Amont", (3, 71), list()),
            row(
                10,
                7,
                vec![Nothing, Whole(23), Nothing, text(""), list()],
                vec![],
            ),
        ],
    }
}

pub(super) fn minimal() -> DocumentFields {
    let mut f = fields();
    f.rows.truncate(3);
    replace(&mut f.rows[0], true, 1, numbers(&[1]));
    replace(&mut f.rows[1], true, 1, list());
    f.counter = 2;
    f
}

pub(super) fn replace(row: &mut FieldValue, lists: bool, slot: usize, replacement: FieldValue) {
    let Group(fields) = row else {
        panic!("bad test row")
    };
    let slots = if lists {
        let List(slots) = &mut fields[3] else {
            panic!("bad test list")
        };
        slots
    } else {
        let Group(slots) = &mut fields[2] else {
            panic!("bad test own group")
        };
        slots
    };
    slots[slot.checked_sub(1).expect("one-based slot")] = replacement;
}
