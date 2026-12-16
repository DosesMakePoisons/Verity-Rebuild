//! Discovery and the boundary between written and native queries.
//! Used by: integration cases exercising both kinds of handle.

use super::{Check, fixture, id, open};
use std::fmt;
use verity_door::{
    DISCOVERY_VERSION, DocketGrant, Facts, FormatUsers, Projection, ReadError, Replay, Scope,
};

#[test]
fn discovery_follows_the_handle_and_the_replay_state() -> Check {
    assert_eq!(DISCOVERY_VERSION, 1);
    let (capture, base) = open(&fixture("shared"))?;
    assert_eq!(
        capture.operations().map(|op| op.name),
        verity_door::Capture::PROJECT_READ_NAMES
    );
    let [inspect, users] = capture.operations();
    assert_eq!(inspect.name, "inspect");
    assert_eq!(users.name, "read-format-users");
    assert!(users.available && inspect.available);
    assert_eq!(users.scope, Scope::Project);
    let docket = id(9)?;
    let grant = DocketGrant {
        docket,
        formats: &[id(8)?],
    };
    let view = capture
        .docket_view(base, Replay::Complete, grant)
        .map_err(|e| format!("{e:?}"))?;
    let [local] = view.operations();
    assert_eq!(local.name, users.name);
    assert_eq!(local.scope, Scope::Docket(docket));
    assert_eq!(local.syntax, "scope=DOCKET formats=[ID ...]");
    assert!(local.available);
    let mut out = String::new();
    view.write_read("inspect", &mut out)
        .map_err(|e| e.to_string())?;
    assert!(out.contains("name: unknown_kind\n"));
    assert!(!out.contains("state:"));
    let (prefix, applied) = open(&fixture("after-edit"))?;
    let [inspect, users] = prefix.operations();
    assert!(inspect.available);
    assert!(!users.available);
    assert_eq!(
        prefix.written_batch(applied, &[], Projection::Count).err(),
        Some(ReadError::IncompleteReplay)
    );
    Ok(())
}

#[test]
fn native_discovery_to_batch_uses_borrowed_questions() -> Check {
    use verity_door::Question;
    let (capture, base) = open(&fixture("shared"))?;
    assert!(
        capture
            .operations()
            .iter()
            .any(|op| op.name == "read-format-users" && op.available)
    );
    let ids = [id(8)?, id(8)?];
    let questions = [
        Question::FormatUsers(&ids),
        Question::CountFormatUsers(&ids),
    ];
    let answers = capture
        .ask_batch(base, Replay::Complete, &questions)
        .map_err(|e| format!("{e:?}"))?;
    let [rows, count] = answers.as_slice() else {
        return Err("expected both answers".into());
    };
    assert_eq!(
        rows.facts(),
        &Facts::Users(vec![(id(18)?, id(8)?), (id(12)?, id(8)?), (id(4)?, id(8)?)])
    );
    assert_eq!(count.facts(), &Facts::UserCount(3));
    Ok(())
}

#[test]
fn both_projections_check_the_whole_batch_before_returning_anything() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let (_, stale) = open(&fixture("applied"))?;
    let project =
        FormatUsers::new(Scope::Project, vec![id(8)?, id(8)?]).map_err(|e| format!("{e:?}"))?;
    let requests = [
        project,
        FormatUsers::new(Scope::Docket(id(9)?), vec![]).map_err(|e| format!("{e:?}"))?,
    ];
    for projection in [Projection::Rows, Projection::Count] {
        assert_eq!(
            capture.written_batch(stale, &[], projection).err(),
            Some(ReadError::DifferentRevision)
        );
        assert_eq!(
            capture.written_batch(base, &requests, projection).err(),
            Some(ReadError::OutsideGrant)
        );
        let batch = capture
            .written_batch(base, &requests[..1], projection)
            .map_err(|e| format!("{e:?}"))?;
        let [answer] = batch.answers() else {
            return Err("expected one answer".into());
        };
        assert_eq!(answer.capture().revision(), Some(base));
        match projection {
            Projection::Rows => assert_eq!(
                answer.facts(),
                &Facts::Users(vec![(id(18)?, id(8)?), (id(12)?, id(8)?), (id(4)?, id(8)?)])
            ),
            Projection::Count => assert_eq!(answer.facts(), &Facts::UserCount(3)),
        }
        assert!(batch.write_lines(&mut Stop(12)).is_err());
    }
    Ok(())
}

/// A byte limit models a sink that stops after a partial response.
struct Stop(usize);
impl fmt::Write for Stop {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 = self.0.checked_sub(s.len()).ok_or(fmt::Error)?;
        Ok(())
    }
}

#[test]
fn sink_failures_are_not_successes() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let view = capture
        .docket_view(
            base,
            Replay::Complete,
            DocketGrant {
                docket: id(9)?,
                formats: &[id(8)?],
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    for text in [
        "bad",
        "read-format-users scope=project formats=[8]",
        "read-format-users scope=9 formats=[8]",
    ] {
        let mut out = String::new();
        capture
            .write_read(base, text, &mut out)
            .map_err(|e| e.to_string())?;
        for limit in 0..out.len() {
            assert!(capture.write_read(base, text, &mut Stop(limit)).is_err());
        }
        out.clear();
        view.write_read(text, &mut out).map_err(|e| e.to_string())?;
        for limit in 0..out.len() {
            assert!(view.write_read(text, &mut Stop(limit)).is_err());
        }
    }
    assert!(capture.write_inspection(&mut Stop(8)).is_err());
    assert!(
        ReadError::OutsideGrant
            .write_lines(Some(base), &mut Stop(2))
            .is_err()
    );
    Ok(())
}

#[test]
fn diagnostics_limit_the_echo_before_quoting() -> Check {
    for (word, omitted) in [
        ("\u{1f}".repeat(1024), false),
        ("x".repeat(1025), true),
        ("\u{e9}".repeat(513), true),
    ] {
        let problem = FormatUsers::parse(&word)
            .err()
            .ok_or("expected syntax failure")?;
        assert_eq!(problem.word, word);
        let mut out = String::new();
        problem.write_lines(&mut out).map_err(|e| e.to_string())?;
        assert_eq!(out.contains("word-omitted: yes\n"), omitted);
        assert_eq!(out.contains("word: "), !omitted);
        assert!(out.len() <= 6400);
        if !omitted {
            assert_eq!(out.matches("\\u{1F}").count(), 1024);
        }
        assert!(problem.write_lines(&mut Stop(1)).is_err());
    }
    Ok(())
}

#[test]
fn exact_maximum_request_round_trips_and_one_extra_byte_is_refused() -> Check {
    let mut formats = vec![id(9_007_199_254_740_991)?; 3_947_577];
    formats.push(id(1_000_000_000_000)?);
    let exact = FormatUsers::new(Scope::Project, formats).map_err(|e| format!("{e:?}"))?;
    let mut text = exact.to_string();
    assert_eq!(text.len(), 67_108_864);
    let parsed = FormatUsers::parse(&text).map_err(|e| format!("{e:?}"))?;
    assert_eq!(parsed.formats().len(), exact.formats().len());
    assert_eq!(parsed, exact);
    drop(parsed);
    drop(exact);
    assert_eq!(text.pop(), Some(']'));
    text.push_str("0]");
    assert_eq!(text.len(), 67_108_865);
    assert_eq!(
        FormatUsers::parse(&text).err().map(|e| e.name),
        Some("request_too_long")
    );
    Ok(())
}
