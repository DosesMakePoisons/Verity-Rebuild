//! Exact spacing on a Document fixture adapted from the public page cases.
//! Used by: text seam tests.
use verity_document::{
    Alignment, BaseStyle, DocketFacts, Document, Facing, Formats, Identity, ProjectFacts,
    ProjectStart, Slant,
    story::{Draft, Edit, Overrides},
};
use verity_text_seam::{Band, Direction, Error, Length, Question};
type Check = Result<(), String>;
fn ok<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}
fn length(value: i64) -> Result<Length, String> {
    Length::new(value).map_err(|error| format!("{error:?}"))
}

fn fixture() -> Result<ProjectStart, String> {
    Ok(ProjectStart {
        project: ProjectFacts {
            title: "Rig notes".into(),
            author: "Ada".into(),
            language: "en".into(),
        },
        docket: DocketFacts {
            name: "Main".into(),
            pagination: verity_document::DocketPagination::legacy(Facing::Single, 1),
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
                start_indent: length(12)?,
                end_indent: length(6)?,
                first_indent: length(-7)?,
                space_before: length(3)?,
                space_after: length(4)?,
                hyphenation: true,
            },
        },
    })
}

#[test]
fn logical_start_mirrors_hanging_and_continuation_lines() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "alpha"))?;
    let q = ok(Question::new(&d, 0))?;
    assert_eq!(q.paragraph().text(), "alpha");
    assert_eq!(q.formats().leading, length(609_600)?);
    assert_eq!(
        Question::new(&d, 1).err(),
        Some(verity_document::story::Error::MissingParagraph)
    );
    let w = length(100)?;
    for (dir, n, l, r) in [
        (Direction::LeftToRight, 0, 5, 94),
        (Direction::RightToLeft, 0, 6, 95),
        (Direction::RightToLeft, 1, 6, 88),
        (Direction::LeftToRight, 2, 12, 94),
    ] {
        assert_eq!(
            ok(q.band(w, dir, n))?,
            Band {
                left: length(l)?,
                right: length(r)?
            }
        );
    }
    for width in [-1, 0] {
        assert_eq!(
            q.band(length(width)?, Direction::LeftToRight, 0),
            Err(Error::InvalidWidth)
        );
    }
    for width in [10, 11] {
        assert_eq!(
            q.band(length(width)?, Direction::LeftToRight, 0),
            Err(Error::NoRoom)
        );
    }
    assert!(q.band(length(12)?, Direction::LeftToRight, 0).is_ok());
    for (first, err) in [
        (-13, Error::Outside),
        (
            9_007_199_254_740_991,
            Error::Arithmetic(verity_numbers::refusal::Refusal::LengthRange),
        ),
    ] {
        let edit = Edit::Format(Overrides {
            first: Some(length(first)?),
            ..Overrides::default()
        });
        let changed = ok(d.edit(q.paragraph(), edit))?;
        let q2 = ok(Question::new(&changed, 0))?;
        assert_eq!(q2.band(w, Direction::RightToLeft, 0), Err(err));
        assert!(q2.band(w, Direction::RightToLeft, 1).is_ok());
    }
    Ok(())
}

use verity_text_seam::{Boundary, Gap, Ink, Line, Spacing, SpacingError, spacing};
#[test]
fn suppression_preserves_both_authored_values_and_avoids_unused_overflow() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "ab"))?;
    let q = ok(Question::new(&d, 0))?;
    let pair = ok(d.edit(q.paragraph(), Edit::Split(1)))?;
    for (mode, value) in [
        (Boundary::Within, 7),
        (Boundary::Natural, 0),
        (Boundary::KeepBefore, 3),
    ] {
        assert_eq!(
            ok(spacing(&pair, 1, mode))?,
            Spacing {
                after: Some(length(4)?),
                before: length(3)?,
                applied: length(value)?
            }
        );
    }
    assert_eq!(ok(spacing(&pair, 0, Boundary::Within))?.after, None);
    assert_eq!(
        ok(spacing(&pair, 0, Boundary::Within))?.applied,
        Length::ZERO
    );
    assert_eq!(
        ok(spacing(&pair, 0, Boundary::KeepBefore))?.applied,
        length(3)?
    );
    assert_eq!(
        spacing(&pair, 2, Boundary::Natural),
        Err(SpacingError::Source(
            verity_document::story::Error::MissingParagraph
        ))
    );
    let large = length(9_007_199_254_740_991)?;
    let p = ok(Question::new(&pair, 0))?;
    let wide = ok(pair.edit(
        p.paragraph(),
        Edit::Format(Overrides {
            after: Some(large),
            ..Overrides::default()
        }),
    ))?;
    assert!(matches!(
        spacing(&wide, 1, Boundary::Within),
        Err(SpacingError::Sum(_))
    ));
    assert_eq!(ok(spacing(&wide, 1, Boundary::Natural))?.after, Some(large));
    Ok(())
}
#[test]
fn clearance_is_signed_optional_and_local_to_each_frame() -> Check {
    let ink = |a, b| ok(Ink::new(length(a)?, length(b)?));
    let a = Line {
        frame: 1,
        baseline: length(10)?,
        ink: Some(ink(5, 16)?),
    };
    let b = Line {
        baseline: length(20)?,
        ink: Some(ink(14, 22)?),
        ..a
    };
    assert_eq!(
        ok(a.gap(b))?,
        Gap {
            advance: length(10)?,
            clearance: Some(length(-2)?)
        }
    );
    assert_eq!(
        ok(a.gap(Line {
            ink: Some(ink(18, 18)?),
            ..b
        }))?
        .clearance,
        Some(length(2)?)
    );
    assert_eq!(ok(a.gap(Line { ink: None, ..b }))?.clearance, None);
    assert_eq!(ok(Line { ink: None, ..a }.gap(b))?.clearance, None);
    assert_eq!(Ink::new(length(2)?, length(1)?), Err(Error::InvertedInk));
    assert_eq!(b.gap(a), Err(Error::Order));
    assert_eq!(a.gap(a), Err(Error::Order));
    assert_eq!(a.gap(Line { frame: 2, ..b }), Err(Error::DifferentFrames));
    let max = length(9_007_199_254_740_991)?;
    assert!(matches!(
        Line {
            baseline: max.negate(),
            ..a
        }
        .gap(b),
        Err(Error::Arithmetic(_))
    ));
    assert!(matches!(
        Line {
            ink: Some(ok(Ink::new(max.negate(), max.negate()))?),
            ..a
        }
        .gap(b),
        Err(Error::Arithmetic(_))
    ));
    Ok(())
}

use verity_text_seam::{BreakError, Breaks, Reach, Retarget};
#[test]
fn soft_breaks_are_interior_ordered_and_can_disappear() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, "a\u{e9}bcdef"))?;
    let q = ok(Question::new(&d, 0))?;
    for bad in [&[0][..], &[2], &[8], &[9], &[1, 1], &[3, 1]] {
        assert_eq!(q.breaks(bad).err(), Some(BreakError::Boundary));
    }
    let old: Breaks<'_> = ok(q.breaks(&[1, 3, 5, 7]))?;
    assert_eq!(old.affected(1, Reach::One), Ok(1..2));
    assert_eq!(old.affected(1, Reach::Following), Ok(1..4));
    assert_eq!(old.affected(1, Reach::Paragraph), Ok(0..4));
    assert_eq!(old.affected(4, Reach::Paragraph), Err(BreakError::Missing));
    let new = ok(q.breaks(&[3, 6]))?;
    assert_eq!(old.compare(1, &new), Ok(Retarget::Exact(0)));
    assert_eq!(old.compare(4, &new), Err(BreakError::Missing));
    for (i, preceding, following) in [
        (0, Some(0), None),
        (2, Some(1), Some(0)),
        (3, None, Some(1)),
    ] {
        assert_eq!(
            old.compare(i, &new),
            Ok(Retarget::Merged {
                preceding,
                following
            })
        );
    }
    let one = ok(q.breaks(&[]))?;
    assert_eq!(
        old.compare(1, &one),
        Ok(Retarget::Merged {
            preceding: None,
            following: None
        })
    );
    let empty = ok(Draft::new(&doc, Identity::STARTING_DOCKET, ""))?;
    let blank = ok(Question::new(&empty, 0))?;
    assert_eq!(
        ok(blank.breaks(&[]))?.affected(0, Reach::One),
        Err(BreakError::Missing)
    );
    assert_eq!(blank.breaks(&[0]).err(), Some(BreakError::Boundary));
    Ok(())
}

#[test]
fn source_identity_words_and_references_each_matter() -> Check {
    use verity_document::story::{Action, Position, Session};
    let doc = ok(Document::new(fixture()?))?;
    let session = Session::new(ok(Draft::new(&doc, Identity::STARTING_DOCKET, "abcd"))?);
    let q = ok(Question::new(session.current(), 0))?;
    let old = ok(q.breaks(&[1]))?;
    for action in [
        Action::Copy(0, 0),
        Action::Replace(Position(0, 1), Position(0, 2), "z"),
        Action::Note(Position(0, 1), "note"),
    ] {
        let change = ok(session.preview([action]))?;
        let q2 = ok(Question::new(change.proposed(), 0))?;
        assert_eq!(
            old.compare(0, &ok(q2.breaks(&[1]))?),
            Err(BreakError::SourceChanged)
        );
    }
    Ok(())
}

#[test]
fn first_line_can_start_exactly_at_the_edge_or_be_indented_more() -> Check {
    let doc = ok(Document::new(fixture()?))?;
    let d = ok(Draft::new(&doc, Identity::STARTING_DOCKET, ""))?;
    let q = ok(Question::new(&d, 0))?;
    for (first, left) in [(-12, 0), (8, 20)] {
        let changed = ok(d.edit(
            q.paragraph(),
            Edit::Format(Overrides {
                first: Some(length(first)?),
                ..Overrides::default()
            }),
        ))?;
        let v = ok(Question::new(&changed, 0))?;
        assert_eq!(
            ok(v.band(length(100)?, Direction::LeftToRight, 0))?.left,
            length(left)?
        );
    }
    Ok(())
}
#[path = "flow/check.rs"]
mod flow;
