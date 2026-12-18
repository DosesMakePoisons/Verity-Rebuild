//! Headless controls through the real entry point and the in-memory output boundary.
//! Used by: cargo test for the command-line tool.

use std::{ffi::OsString, io, process::Command};
use verity_out_cli::run;

const BOOK: &str = "../door/tests/fixtures/shared.bin";
const PREFIX: &str = "../door/tests/fixtures/after-edit.bin";
const READ: &str = "read-format-users scope=project formats=[8 8]";
const OTHER: &str = "read-format-users scope=project formats=[23]";
const EMPTY: &str = "read-format-users scope=project formats=[24]";

fn call(args: &[&str], expected: u8) -> String {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let actual = run(args.iter().map(OsString::from), &mut out, &mut err);
    assert_eq!(actual, expected, "{args:?} {out:?} {err:?}");
    let result = if expected == 0 || args.contains(&"--lines") {
        assert!(err.is_empty());
        out
    } else {
        assert!(out.is_empty());
        err
    };
    String::from_utf8_lossy(&result).into_owned()
}

#[test]
fn discover_then_read_in_a_real_process() -> Result<(), Box<dyn std::error::Error>> {
    let original = std::fs::read(BOOK)?;
    let program = env!("CARGO_BIN_EXE_verity");
    let list = Command::new(program)
        .args(["discover", BOOK, "--lines"])
        .output()?;
    assert!(list.status.success());
    let listing = String::from_utf8(list.stdout)?;
    assert!(listing.starts_with(
        "discovery: 1\noperation: inspect available=yes\noperation: read-format-users available=yes\nword-owed: no\n"
    ));
    assert_eq!(listing.matches("operation: ").count(), 2);
    let name = listing
        .lines()
        .find(|line| line.starts_with("operation: read-"))
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or("missing name")?;
    let detail = call(&["discover", BOOK, name, "--lines"], 0);
    assert!(detail.contains("supported: yes\npermitted: yes\navailable: yes\nscope: project\n"));
    assert!(detail.contains(
        "request: read-format-users scope=project formats=[ID ...]\nprojections: rows count\n"
    ));
    let request = format!("{name} scope=project formats=[8]");
    let got = Command::new(program)
        .args(["read", BOOK, &request, "--lines", "--count"])
        .output()?;
    assert!(got.status.success());
    assert!(got.stderr.is_empty());
    assert!(
        String::from_utf8(got.stdout)?
            .contains("complete-in: project\nreplay: complete\ncount: 3\nword-owed: no\n")
    );
    assert_eq!(std::fs::read(BOOK)?, original);
    Ok(())
}

#[test]
fn batch_uses_one_state_and_preserves_order_and_empty_answers() {
    let out = call(
        &[
            "batch", BOOK, READ, EMPTY, OTHER, READ, "--count", "--lines",
        ],
        0,
    );
    let states: Vec<_> = out.lines().filter(|s| s.starts_with("state:")).collect();
    assert_eq!(states.len(), 4);
    assert!(states.iter().all(|state| Some(state) == states.first()));
    let counts: Vec<_> = out.lines().filter(|s| s.starts_with("count:")).collect();
    assert_eq!(counts, ["count: 3", "count: 0", "count: 2", "count: 3"]);
    assert!(!out.contains("user: "));
    let rows = call(&["read", BOOK, READ, "--lines"], 0);
    assert_eq!(out.matches("word-owed: no").count(), 1);
    assert_eq!(out.matches("finding: asset_bytes_missing ").count(), 2);
    assert!(rows.contains("user: 18 8\nuser: 12 8\nuser: 4 8\n"));
    assert!(call(&["read", BOOK, READ], 0).contains("Page 18 uses format 8"));
    assert_eq!(
        call(&["read", BOOK, READ, "--count"], 0),
        "Matching pages: 3\n"
    );
    assert_eq!(call(&["read", BOOK, EMPTY], 0), "Matching pages: 0\n");
}

#[test]
fn read_only_discovery_does_not_grant_a_guessed_operation() {
    let damage = call(
        &["inspect", "../door/tests/fixtures/damaged.bin", "--lines"],
        0,
    );
    assert!(damage.contains("word-owed: yes\nrecovery-warning: \""));
    assert!(damage.contains("finding: unsound_run "));
    let info = call(&["inspect", BOOK, "--lines"], 0);
    let missing: Vec<_> = info
        .lines()
        .filter(|line| line.starts_with("finding: asset_bytes_missing "))
        .collect();
    assert_eq!(missing.len(), 2);
    assert_ne!(missing.first(), missing.last());
    for finding in missing {
        assert!(finding.split_once(" fingerprint=").is_some_and(
            |(_, hash)| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
        ));
    }
    assert!(info.contains("replay: complete\ntitle: "));
    assert!(call(&["inspect", PREFIX, "--lines"], 0).contains("replay: prefix\ntitle: \"New\""));
    assert!(call(&["discover", PREFIX, "read-format-users"], 0).contains("available: no"));
    assert!(!call(&["discover", BOOK, "inspect"], 0).contains("projections:"));
    assert!(call(&["read", PREFIX, READ, "--lines"], 1).contains("name: incomplete_replay"));
    assert!(call(&["discover", BOOK, "read-roll", "--lines"], 2).contains("name: unknown_kind"));
    assert!(call(&["read", BOOK, "read-roll"], 2).contains("unknown_kind"));
    assert!(
        call(&["read", BOOK, "read-format-users scope=9 formats=[]"], 1).contains("outside_grant")
    );
    let out = call(
        &[
            "batch",
            BOOK,
            READ,
            "read-format-users scope=project formats=[99]",
            "--lines",
        ],
        1,
    );
    assert_eq!(out.matches("answer: 1").count(), 1);
    assert!(out.contains("part: document\nname: no_such_thing"));
    assert!(!out.contains("user:"));
}

#[test]
fn complete_replay_can_still_require_a_recovery_warning() {
    let file = "../record/tests/fixtures/roll-snapshot-no-header.bin";
    let request = "read-format-users scope=project formats=[]";
    for out in [
        call(&["read", file, request, "--lines", "--count"], 0),
        call(&["batch", file, request, request, "--lines"], 0),
        call(&["read", file, request], 0),
        call(&["batch", file, request, request, "--count"], 0),
    ] {
        assert!(out.contains("replay: complete") || out.contains("Matching pages: 0"));
        assert_eq!(out.matches("word-owed: yes").count(), 1);
        assert_eq!(out.matches("recovery-warning: ").count(), 1);
        assert_eq!(out.matches("finding: header_unsound ").count(), 1);
    }
}

#[test]
fn recovery_evidence_survives_refusals_and_discovery() {
    let file = "../door/tests/fixtures/damaged.bin";
    for out in [
        call(&["read", file, READ, "--lines"], 1),
        call(&["batch", file, READ, OTHER], 1),
        call(&["discover", file, "--lines"], 0),
        call(&["discover", file, "read-format-users"], 0),
    ] {
        assert!(out.contains("word-owed: yes\nrecovery-warning: \""));
        assert!(out.contains("finding: unsound_run 1337 371"));
        assert!(
            out.contains("incomplete_replay")
                || out.contains("available=no")
                || out.contains("available: no")
        );
        assert!(!out.contains("user: "));
    }
}

#[test]
fn validate_every_argument_before_opening_the_project() {
    assert!(call(&["version"], 0).starts_with("verity "));
    assert!(call(&["help"], 0).contains("verity discover"));
    let missing = "no-such-project";
    let cases: &[(&[&str], &str)] = &[
        (&[], "unknown_command"),
        (&["ask", BOOK], "unknown_command"),
        (
            &["discover", missing, "read-roll", "--lines"],
            "unknown_kind",
        ),
        (&["version", "extra"], "option_not_read"),
        (&["batch", BOOK], "no_request"),
        (&["read", BOOK, READ, OTHER], "option_not_read"),
        (&["batch", missing, READ, "bad", "--lines"], "unknown_kind"),
        (&["inspect", missing, "--count"], "option_not_allowed"),
        (&["read", missing, "--lines", READ], "option_not_allowed"),
        (&["read", missing, READ, "--bad"], "unknown_option"),
        (
            &["read", missing, READ, "--count", "--count"],
            "option_twice",
        ),
        (
            &["read", missing, READ, "--lines", "--lines"],
            "option_twice",
        ),
    ];
    for (args, diagnostic) in cases {
        assert!(call(args, 2).contains(diagnostic), "{args:?}");
    }
    assert!(call(&["read", missing, READ, "--lines"], 3).contains("part: record"));
    assert!(call(&["read", missing, READ], 3).contains("Refused:"));
}

struct Broken {
    fail_write: bool,
}

impl io::Write for Broken {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.fail_write {
            Err(io::Error::other("write"))
        } else {
            Ok(buf.len())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("flush"))
    }
}

#[test]
fn output_failure_overrides_success() {
    for fail_write in [true, false] {
        let args = ["read", BOOK, READ, "--lines"]
            .into_iter()
            .map(OsString::from);
        assert_eq!(run(args, &mut Broken { fail_write }, &mut io::sink()), 3);
    }
}

#[path = "cases/exchange.rs"]
mod exchange;
#[path = "cases/outside.rs"]
mod outside;
