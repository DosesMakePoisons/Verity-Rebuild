//! Shared construction of the six-docket test publication.
use super::{
    Alignment, BaseStyle, Change, DocketFacts, Document, Facing, Formats, Identity, Outcome,
    PageSize, ProjectFacts, ProjectStart, Slant, Write,
};
use verity_numbers::length::Length;

/// Docket name, page count and stored first number.
pub const SECTIONS: [(&str, usize, u32); 6] = [
    ("Front matter", 2, 1),
    ("Normal Math", 3, 1),
    ("Intended Math", 6, 4),
    ("Failure Math", 8, 10),
    ("Fix Math", 6, 18),
    ("Back matter", 5, 24),
];
/// Build a test length.
///
/// # Errors
/// Returns a diagnostic if construction fails.
pub fn length(value: i64) -> Result<Length, String> {
    Length::new(value).map_err(|error| format!("{error:?}"))
}

/// Base project and text style.
///
/// # Errors
/// Returns a diagnostic if construction fails.
pub fn fixture() -> Result<ProjectStart, String> {
    Ok(ProjectStart {
        project: ProjectFacts {
            title: "Rig notes".into(),
            author: "Ada".into(),
            language: "en".into(),
        },
        docket: DocketFacts {
            name: "Main".into(),
            pagination: crate::DocketPagination::legacy(Facing::Single, 1),
        },
        style: BaseStyle {
            name: "Base".into(),
            formats: Formats {
                family: "Text Serif".into(),
                size: length(508_000)?,
                weight: 400,
                slant: Slant::Upright,
                language: "en".into(),
                alignment: Alignment::Start,
                leading: length(609_600)?,
                start_indent: length(0)?,
                end_indent: length(0)?,
                first_indent: length(-7)?,
                space_before: length(3)?,
                space_after: length(4)?,
                hyphenation: true,
            },
        },
    })
}

/// Apply a fixture edit with no external reads.
///
/// # Errors
/// Returns a diagnostic if construction fails.
pub fn done(document: &Document, change: Change) -> Result<(Document, Vec<Write>), String> {
    match document
        .apply(change)
        .map_err(|error| format!("{error:?}"))?
    {
        Outcome::Done(next, writes, reads) if reads.is_empty() => Ok((next, writes)),
        outcome @ (Outcome::NothingToDo | Outcome::Done(..)) => Err(format!(
            "expected successful edit with no dependencies: {outcome:?}"
        )),
    }
}

/// Start an empty test publication.
///
/// # Errors
/// Returns a diagnostic if construction fails.
pub fn start() -> Result<Document, String> {
    Document::new(fixture()?).map_err(|error| format!("{error:?}"))
}

/// Standard fixture page dimensions.
///
/// # Errors
/// Returns a diagnostic if construction fails.
pub fn page() -> Result<PageSize, String> {
    Ok(PageSize {
        width: length(30_240_000)?,
        height: length(42_768_000)?,
    })
}

/// Build the 30-page publication in author order.
///
/// # Errors
/// Returns a diagnostic if construction fails.
pub fn book() -> Result<Document, String> {
    let mut book = done(
        &start()?,
        Change::RenameDocket(Identity::STARTING_DOCKET, "Front matter".into()),
    )?
    .0;
    for (index, (name, count, first_number)) in SECTIONS.into_iter().enumerate() {
        if index != 0 {
            let facts = DocketFacts {
                name: name.into(),
                pagination: crate::DocketPagination::legacy(Facing::FirstRight, first_number),
            };
            book = done(&book, Change::AddDocket(facts, index))?.0;
        }
        let owner = book.dockets().nth(index).ok_or("missing docket")?;
        for at in 0..count {
            book = done(&book, Change::AddPage(owner, at, page()?))?.0;
        }
    }
    Ok(book)
}

/// Add a story with one frame per supplied host, including repeated pages.
///
/// # Errors
/// Returns a diagnostic for invalid identities, placements or overlapping rows.
pub fn with_story(doc: &Document, first: u64, hosts: &[Identity]) -> Result<Document, String> {
    use super::publication::{Frame, Paragraph, Story};
    use super::{Direction, Own, Row};
    let id = |n| Identity::new(n).ok_or("fixture identity");
    let make = |id, own| {
        Write::Made(Row {
            id,
            own,
            order: vec![],
        })
    };
    let paragraph = id(first.saturating_add(1))?;
    let mut frames = Vec::new();
    let mut writes = Vec::new();
    for (n, &page) in (first.saturating_add(2)..).zip(hosts) {
        let frame = id(n)?;
        frames.push(frame);
        writes.push(make(
            frame,
            Own::Frame(Frame {
                key: format!("Frame {n}"),
                page,
                rect: [0, 0, 32, 40],
                anchor: None,
            }),
        ));
    }
    let story = Own::Story(Story {
        key: format!("Story {first}"),
        paragraphs: vec![paragraph],
        frames,
    });
    let para = Own::Paragraph(Paragraph {
        text: String::new(),
        rules: super::story::ParagraphRules::default(),
        style: [0; 9],
        heights: vec![],
        advances: vec![],
        formats: vec![],
        provenance: vec![],
    });
    writes.push(make(id(first)?, story));
    writes.push(make(paragraph, para));
    doc.replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))
}
