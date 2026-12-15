//! Canonical requests and parity with native reads.
//! Used by: the public Door cases.

use super::{Check, fixture, id, open};
use verity_door::{DocketGrant, FormatUsers, Question, ReadError, Replay, Scope};

#[test]
fn one_spelling_round_trips_exact_identities() -> Check {
    for scope in [Scope::Project, Scope::Docket(id(9)?)] {
        for formats in [vec![], vec![id(0)?, id(9_007_199_254_740_991)?, id(0)?]] {
            let request = FormatUsers::new(scope, formats.clone()).map_err(|e| format!("{e:?}"))?;
            assert_eq!(request.scope(), scope);
            assert_eq!(request.formats(), formats);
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

#[test]
fn fixed_lines_distinguish_state_syntax_and_domain_errors() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let (_, stale) = open(&fixture("applied"))?;
    let seal = "cf2e955f8b8785caa258dedb972bfbe9acaff5de606782cbbcb127eefc3560e3";
    let question = "read-format-users scope=project formats=[8 8]";
    let mut out = String::new();
    capture
        .write_read(base, question, &mut out)
        .map_err(|e| e.to_string())?;
    assert_eq!(
        out,
        format!(
            "answer: 1\noutcome: done\ntrial: no\nstate: {}:{seal}\ncomplete-in: project\nreplay: complete\nuser: 18 8\nuser: 12 8\nuser: 4 8\n",
            base.applied.number
        )
    );
    for (expected, text, diagnostic) in [
        (
            base,
            "read-format-users scope=project formats=[90]",
            "part: document\nname: no_such_thing\nin-the-way: thing 90\n",
        ),
        (
            base,
            "read-format-users scope=project formats=[4]",
            "part: document\nname: wrong_kind\nin-the-way: thing 4\n",
        ),
        (stale, question, "part: door\nname: out_of_date\n"),
    ] {
        out.clear();
        capture
            .write_read(expected, text, &mut out)
            .map_err(|e| e.to_string())?;
        assert!(out.starts_with("answer: 1\noutcome: refused\ntrial: no\n"));
        assert!(out.contains(diagnostic));
        assert!(!out.contains("user:"));
    }
    out.clear();
    capture
        .write_read(stale, "x\n\"\\\u{7f}\u{2028}\u{2029}Z", &mut out)
        .map_err(|e| e.to_string())?;
    assert!(out.contains("outcome: not-asked\n"));
    assert!(
        out.ends_with("name: unknown_kind\nword: \"x\\u{A}\\\"\\\\\\u{7F}\\u{2028}\\u{2029}Z\"\n")
    );
    Ok(())
}

#[test]
fn restricted_lines_only_name_the_granted_scope() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let grant = DocketGrant {
        docket: id(9)?,
        formats: &[id(8)?, id(24)?],
    };
    let view = capture
        .docket_view(base, Replay::Complete, grant)
        .map_err(|e| format!("{e:?}"))?;
    let mut out = String::new();
    for (text, rows) in [
        ("read-format-users scope=9 formats=[8]", "user: 18 8\n"),
        ("read-format-users scope=9 formats=[24]", ""),
    ] {
        out.clear();
        view.write_read(text, &mut out).map_err(|e| e.to_string())?;
        assert_eq!(
            out,
            format!(
                "answer: 1\noutcome: done\ntrial: no\ncomplete-in: 9\nreplay: complete\n{rows}"
            )
        );
    }
    for text in [
        "read-format-users scope=1 formats=[8]",
        "read-format-users scope=9 formats=[90]",
        "read-format-users scope=9 formats=[23]",
    ] {
        out.clear();
        view.write_read(text, &mut out).map_err(|e| e.to_string())?;
        assert_eq!(
            out,
            "answer: 1\noutcome: refused\ntrial: no\npart: door\nname: outside_grant\nsentence: \"The request is outside the granted scope.\"\n"
        );
    }
    out.clear();
    view.write_read("bad", &mut out)
        .map_err(|e| e.to_string())?;
    assert_eq!(
        out,
        "answer: 1\noutcome: not-asked\ntrial: no\nname: unknown_kind\nword: \"bad\"\n"
    );
    Ok(())
}

#[test]
fn written_reads_keep_replay_separate_from_local_completeness() -> Check {
    let (capture, base) = open(&fixture("damaged"))?;
    let grant = DocketGrant {
        docket: id(1)?,
        formats: &[],
    };
    let view = capture
        .docket_view(base, Replay::AllowPrefix, grant)
        .map_err(|e| format!("{e:?}"))?;
    let mut out = String::new();
    view.write_read("read-format-users scope=1 formats=[]", &mut out)
        .map_err(|e| e.to_string())?;
    assert!(out.ends_with("complete-in: 1\nreplay: prefix\n"));
    out.clear();
    capture
        .write_read(base, "read-format-users scope=project formats=[]", &mut out)
        .map_err(|e| e.to_string())?;
    assert!(out.contains("part: door\nname: incomplete_replay\n"));
    Ok(())
}

#[test]
fn a_missing_equals_sign_never_borrows_one_from_a_later_field() {
    for (fields, name, word) in [
        ("scope=9 bogus formats=[]", "unknown_field", "bogus"),
        ("scope=9 formats formats=[]", "value_not_read", "formats"),
        ("scope=9 formats=[] bogus page=1", "unknown_field", "bogus"),
        ("scope=9 formats=[] scope page=1", "field_twice", "scope"),
        ("scope=made:1:2 formats=[]", "made_not_earlier", "made:1:2"),
        (
            "scope=9 formats=[8 made:1:1]",
            "made_not_earlier",
            "made:1:1",
        ),
        ("scope=9 formats=[made:0:1]", "value_not_read", "formats"),
        ("scope=9 formats=[made:1:]", "value_not_read", "formats"),
        ("scope=9 formats=[made:a:1]", "value_not_read", "formats"),
        ("scope=9 formats=[made:1:01]", "value_not_read", "formats"),
    ] {
        let text = format!("read-format-users {fields}");
        assert_eq!(
            FormatUsers::parse(&text).map_err(|e| (e.name, e.word)),
            Err((name, word))
        );
    }
}

#[test]
fn the_writer_rejects_one_byte_over_the_reader_limit() -> Check {
    // 42 fixed bytes, 17 for each repeated maximum with separator, then 14 digits.
    let mut formats = vec![id(9_007_199_254_740_991)?; 3_947_577];
    formats.push(id(10_000_000_000_000)?);
    assert_eq!(
        FormatUsers::new(Scope::Project, formats)
            .err()
            .map(|e| e.name),
        Some("request_too_long")
    );
    Ok(())
}
