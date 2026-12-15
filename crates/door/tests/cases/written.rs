//! Canonical requests and parity with native reads.
//! Used by: the public Door cases.

use super::{Check, fixture, id, open};
use verity_door::{DocketGrant, FormatUsers, Question, ReadError, Replay, Scope};

#[test]
fn one_spelling_round_trips_exact_identities() -> Check {
    for scope in [Scope::Project, Scope::Docket(id(9)?)] {
        for formats in [vec![], vec![id(0)?, id(9_007_199_254_740_991)?, id(0)?]] {
            let request = FormatUsers { scope, formats };
            let text = request.to_string();
            assert_eq!(FormatUsers::parse(&text), Ok(request));
        }
    }
    for text in [
        "read-format-users scope=project formats=[]",
        "read-format-users scope=9 formats=[23 8 23]",
        "read-format-users scope=0 formats=[0 9007199254740991]",
    ] {
        let request = FormatUsers::parse(text).map_err(|e| format!("{e:?}"))?;
        assert_eq!(request.to_string(), text);
    }
    Ok(())
}

#[test]
fn syntax_is_rejected_before_dispatch() {
    for (fields, name, word) in [
        ("scope=9", "field_missing", "formats"),
        ("formats=[] scope=9", "field_out_of_order", "formats"),
        ("scope=9 scope=1", "field_twice", "scope"),
        ("scope=9 formats=[] formats=[]", "field_twice", "formats"),
        ("scope=9 formats=[] scope=1", "field_twice", "scope"),
        ("scope=9 formats=[] page=2", "unknown_field", "page"),
        ("page=2 formats=[]", "unknown_field", "page"),
        ("scope=0 formats", "value_not_read", "formats"),
        ("scope=09 other=[]", "value_not_read", "scope"),
        ("scope=+9 formats=[]", "value_not_read", "scope"),
        ("scope=9 formats=[8] ", "value_not_read", "formats"),
    ] {
        let text = format!("read-format-users {fields}");
        let result = FormatUsers::parse(&text);
        assert_eq!(result.map_err(|e| (e.name, e.word)), Err((name, word)));
    }
    for list in [
        "",
        "8",
        "[8",
        "[8]]",
        "[8,9]",
        "[08]",
        "[+8]",
        "[-0]",
        "[ 8]",
        "[8  9]",
        "[8 ]",
        "[8\n9]",
        "[9007199254740992]",
        "[18446744073709551616]",
    ] {
        let text = format!("read-format-users scope=project formats={list}");
        assert_eq!(
            FormatUsers::parse(&text).map_err(|e| e.name),
            Err("value_not_read")
        );
    }
    for text in [
        "",
        "read-thing thing=8",
        "read-format",
        " read-format-users",
    ] {
        assert_eq!(
            FormatUsers::parse(text).map_err(|e| e.name),
            Err("unknown_kind")
        );
    }
    for text in [
        "read-format-users  scope=9 formats=[]",
        "read-format-users scope=9  formats=[]",
        "read-format-users scope=9 formats=[]\r\n",
    ] {
        assert!(FormatUsers::parse(text).is_err());
    }
}

#[test]
fn written_and_native_calls_share_facts_revision_and_refusals() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let current = capture.with_page_links();
    let (_, stale) = open(&fixture("applied"))?;
    let formats = [id(23)?, id(8)?, id(23)?];
    let native = current
        .ask(base, Replay::Complete, Question::FormatUsers(&formats))
        .map_err(|e| format!("{e:?}"))?;
    let written = FormatUsers::parse("read-format-users scope=project formats=[23 8 23]")
        .map_err(|e| format!("{e:?}"))?;
    let answer = written
        .in_project(&current, base, Replay::Complete)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(answer.facts(), native.facts());
    assert_eq!(answer.capture().revision(), Some(base));
    assert_eq!(answer.question(), native.question());
    assert_eq!(
        written.in_project(&current, stale, Replay::Complete).err(),
        Some(ReadError::DifferentRevision)
    );
    for subject in [4, 90] {
        let request = format!("read-format-users scope=project formats=[{subject}]");
        let query = FormatUsers::parse(&request).map_err(|e| format!("{e:?}"))?;
        let direct = current
            .ask(
                base,
                Replay::Complete,
                Question::FormatUsers(&[id(subject)?]),
            )
            .err();
        let error = query
            .in_project(&current, base, Replay::Complete)
            .err()
            .ok_or("expected refusal")?;
        assert_eq!(error.part(), "document");
        assert_eq!(Some(error), direct);
    }
    Ok(())
}

#[test]
fn parsing_a_scope_cannot_grant_it() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let docket = id(9)?;
    let grant = DocketGrant {
        docket,
        formats: &[id(8)?],
    };
    let view = capture
        .docket_view(base, Replay::Complete, grant)
        .map_err(|e| format!("{e:?}"))?;
    let local = FormatUsers::parse("read-format-users scope=9 formats=[8 8]")
        .map_err(|e| format!("{e:?}"))?;
    let result = local.in_docket(&view).map_err(|e| format!("{e:?}"))?;
    assert_eq!(result.complete_in(), Scope::Docket(docket));
    assert_eq!(result.users(), &[(id(18)?, id(8)?)]);
    assert_eq!(result.subjects(), &[id(8)?, id(8)?]);
    assert_eq!(
        local.in_project(&capture, base, Replay::Complete).err(),
        Some(ReadError::OutsideGrant)
    );
    for fields in [
        "scope=project formats=[]",
        "scope=1 formats=[]",
        "scope=9 formats=[8 23]",
        "scope=9 formats=[8 90]",
    ] {
        let text = format!("read-format-users {fields}");
        let query = FormatUsers::parse(&text).map_err(|e| format!("{e:?}"))?;
        assert_eq!(query.in_docket(&view).err(), Some(ReadError::OutsideGrant));
    }
    Ok(())
}
