//! Boundary values for Obj 6, Obj 12, Fmt 1 and the reported cause under Gen 9.

use super::finding;
use super::pages::{done, fixture, id, length, start};
use verity_document::{
    Broken, Change, Direction, Document, Finding, Own, Refusal, ReplayError, Write,
};

#[test]
fn unicode_names_and_optional_asset_labels() -> Result<(), String> {
    let document = start()?;
    for label in [" Name", "End\u{3000}", "In\u{2028}side", "Tab\tname"] {
        assert_eq!(
            document.apply(Change::AddAsset([11; 32], label.into())),
            Err(Refusal::NameNotAllowed(None))
        );
        assert_eq!(
            document.apply(Change::RenameDocket(id(1)?, label.into())),
            Err(Refusal::NameNotAllowed(Some(id(1)?)))
        );
    }
    for count in [199, 200, 201, 202] {
        let outcome = document.apply(Change::AddAsset([29; 32], "界".repeat(count)));
        if count <= 200 {
            assert!(outcome.is_ok());
        } else {
            assert_eq!(outcome, Err(Refusal::LimitPassed("label")));
        }
    }
    assert!(
        document
            .apply(Change::AddAsset([0; 32], String::new()))
            .is_ok()
    );
    Ok(())
}

#[test]
fn stored_scalar_length_and_forbidden_characters_give_independent_findings() -> Result<(), String> {
    let (document, _) = done(&start()?, Change::AddAsset([7; 32], String::new()))?;
    for (value, problems) in [
        ("界".repeat(201), vec![Broken::OutOfRange]),
        (
            format!("{}\u{2029}x", "界".repeat(199)),
            vec![Broken::NameNotAllowed, Broken::OutOfRange],
        ),
        ("trailing ".into(), vec![Broken::NameNotAllowed]),
    ] {
        for number in 1..=3 {
            let mut saved = document.snapshot();
            let row = saved
                .rows
                .iter_mut()
                .find(|row| row.id.value() == number)
                .ok_or("row")?;
            let earlier = row.own.clone();
            stored_name_or_label(&mut row.own)?.clone_from(&value);
            let write = Write::Own {
                id: row.id,
                earlier,
                new: row.own.clone(),
            };
            let expected: Vec<_> = problems
                .iter()
                .map(|kind| Finding {
                    part: "document",
                    kind: *kind,
                    things: vec![row.id],
                })
                .collect();
            assert_eq!(Document::open(saved), Err(expected.clone()));
            assert_eq!(
                document.replay(&[write], Direction::Forward),
                Err(ReplayError::Broken(expected))
            );
        }
    }
    Ok(())
}

fn stored_name_or_label(own: &mut Own) -> Result<&mut String, String> {
    match own {
        Own::Style(style) => Ok(&mut style.name),
        Own::Docket(docket) => Ok(&mut docket.name),
        Own::Asset { label, .. } => Ok(label),
        Own::Story(_)
        | Own::Paragraph(_)
        | Own::Frame(_)
        | Own::Project(_)
        | Own::Page(_)
        | Own::Format { .. }
        | Own::Original { .. } => Err("expected a named row or an asset".into()),
    }
}

#[test]
fn plain_text_and_language_tag_boundaries() -> Result<(), String> {
    let mut input = fixture()?;
    input.project.author = "Tab\tline\nend\u{2028}".into();
    input.project.language = "aB-8".into();
    for count in [3999, 4000, 4001, 4002] {
        input.project.title = "界".repeat(count);
        let result = Document::new(input.clone());
        if count <= 4000 {
            assert!(result.is_ok());
        } else {
            assert_eq!(result, Err(Refusal::LimitPassed("plain_text")));
        }
    }
    input.project.title = "bad\u{85}control".into();
    assert_eq!(
        Document::new(input.clone()),
        Err(Refusal::CharacterNotAllowed(None))
    );
    input.project.title.clear();
    for valid in [String::new(), "a".repeat(35)] {
        input.project.language = valid;
        assert!(Document::new(input.clone()).is_ok());
    }
    for invalid in ["a".repeat(36), "en_US".into(), "français".into()] {
        input.project.language = invalid;
        assert_eq!(
            Document::new(input.clone()),
            Err(Refusal::FormatOutOfRange(None))
        );
    }
    Ok(())
}

#[test]
fn style_format_ranges_apply_independently() -> Result<(), String> {
    let input = fixture()?;
    for weight in [0, 1, 1000, 1001] {
        let mut trial = input.clone();
        trial.style.formats.weight = weight;
        assert_eq!(Document::new(trial).is_ok(), (1..=1000).contains(&weight));
    }
    for field in 0..7 {
        let mut trial = input.clone();
        let formats = &mut trial.style.formats;
        match field {
            0 => formats.size = length(0)?,
            1 => formats.leading = length(0)?,
            2 => formats.language = "bad_tag".into(),
            3 => formats.start_indent = length(-1)?,
            4 => formats.end_indent = length(-1)?,
            5 => formats.space_before = length(-1)?,
            _ => formats.space_after = length(-1)?,
        }
        assert_eq!(Document::new(trial), Err(Refusal::FormatOutOfRange(None)));
    }
    Ok(())
}

#[test]
fn stored_project_values_report_all_causes_and_creation_reports_the_first() -> Result<(), String> {
    let document = start()?;
    let input = fixture()?;
    for (author, language, refusal, broken) in [
        (
            "bad\0text",
            "en",
            Refusal::CharacterNotAllowed(None),
            vec![Broken::CharacterNotAllowed],
        ),
        (
            "Ada",
            "bad tag",
            Refusal::FormatOutOfRange(None),
            vec![Broken::OutOfRange],
        ),
        (
            "bad\0text",
            "bad tag",
            Refusal::CharacterNotAllowed(None),
            vec![Broken::CharacterNotAllowed, Broken::OutOfRange],
        ),
    ] {
        let mut trial = input.clone();
        trial.project.author = author.into();
        trial.project.language = language.into();
        assert_eq!(Document::new(trial.clone()), Err(refusal));
        let mut saved = document.snapshot();
        let row = saved.rows.first_mut().ok_or("project")?;
        let earlier = row.own.clone();
        row.own = Own::Project(trial.project);
        let write = Write::Own {
            id: row.id,
            earlier,
            new: row.own.clone(),
        };
        let expected: Vec<_> = broken
            .into_iter()
            .map(|kind| finding(kind, &[row.id]))
            .collect();
        assert_eq!(Document::open(saved), Err(expected.clone()));
        assert_eq!(
            document.replay(&[write], Direction::Forward),
            Err(ReplayError::Broken(expected))
        );
    }
    Ok(())
}
