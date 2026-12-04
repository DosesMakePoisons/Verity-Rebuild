//! Named cases for the guard that blocks a commit not made by the lead (agent roster,
//! section 7, and the roster's rule A7: no agent commits, merges or pushes; the lead does, on
//! the owner's word): which requests come from a subagent, which shell commands would make a
//! commit or move a branch, and what the `hook lead-only` command does with a request. The
//! cases cite "roster A7", since the build guide has a rule A7 of its own.

use xtask::hook;

use super::fixture::{Fixture, edit_request};
use super::tree_cases::run_program;
use super::{expect, finish};

/// The two fields the tooling gives a subagent's request, as a real request carries them.
const SUBAGENT_FIELDS: &str =
    "\"agent_id\":\"a6401b683cce00b01\",\"agent_type\":\"general-purpose\",";

/// A request as the tooling hands it over, for the tool `tool` running `command`, which is
/// already written as the inside of a JSON string. `fields` is placed among the top-level
/// fields and ends with a comma, or is empty.
fn request_with(fields: &str, tool: &str, command: &str) -> String {
    format!(
        "{{\"session_id\":\"s\",\"cwd\":\"C:\\\\x\",\"permission_mode\":\"auto\",{fields}\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"{tool}\",\"tool_input\":{{\"command\":\"{command}\",\"description\":\"d\"}},\"tool_use_id\":\"t\"}}"
    )
}

/// The lead's shell request running `command`.
fn lead(command: &str) -> String {
    request_with("", "Bash", command)
}

/// A subagent's shell request running `command`.
fn subagent(command: &str) -> String {
    request_with(SUBAGENT_FIELDS, "Bash", command)
}

#[test]
fn subagent_field_cases() {
    let cases: [(&str, &str, bool); 9] = [
        (
            "roster A7 a real subagent request is a subagent's",
            SUBAGENT_FIELDS,
            true,
        ),
        (
            "roster A7 the lead's request is not a subagent's",
            "",
            false,
        ),
        (
            "roster A7 agent_id alone marks a subagent",
            "\"agent_id\":\"a1\",",
            true,
        ),
        (
            "roster A7 agent_type alone marks a subagent",
            "\"agent_type\":\"general-purpose\",",
            true,
        ),
        (
            "roster A7 an empty agent_id still marks a subagent",
            "\"agent_id\":\"\",",
            true,
        ),
        (
            "roster A7 spaces around the colon still give a text field",
            "\"agent_id\" : \"a1\",",
            true,
        ),
        (
            "roster A7 agent_identity is not agent_id",
            "\"agent_identity\":\"a1\",",
            false,
        ),
        (
            "roster A7 an agent_id that is a number is not a text field",
            "\"agent_id\":3,",
            false,
        ),
        (
            "roster A7 an agent_type that is null is not a text field",
            "\"agent_type\":null,",
            false,
        ),
    ];
    let mut failures = Vec::new();
    for (case, fields, want) in &cases {
        let request = request_with(fields, "Bash", "echo hi");
        expect(&mut failures, case, &hook::is_subagent(&request), want);
    }
    finish(&failures);
}

#[test]
fn subagent_command_cases() {
    let cases = [
        (
            "roster A7 the words only inside the lead's command do not mark a subagent",
            lead("echo agent_id agent_type"),
        ),
        (
            "roster A7 a quoted field only inside the lead's command does not mark a subagent",
            lead("echo \\\"agent_id\\\":\\\"x\\\""),
        ),
    ];
    let mut failures = Vec::new();
    for (case, request) in &cases {
        expect(&mut failures, case, &hook::is_subagent(request), &false);
    }
    finish(&failures);
}

#[test]
fn history_word_cases() {
    let words = [
        "commit",
        "commit-tree",
        "merge",
        "pull",
        "push",
        "rebase",
        "cherry-pick",
        "revert",
        "am",
        "reset",
        "update-ref",
    ];
    let mut failures = Vec::new();
    for word in words {
        let case = format!("roster A7 git {word} is found as {word}");
        let got = hook::history_change(&subagent(&format!("git {word} x")));
        expect(&mut failures, &case, &got, &Some(word));
    }
    let powershell = request_with(SUBAGENT_FIELDS, "PowerShell", "git push origin main");
    expect(
        &mut failures,
        "roster A7 a PowerShell command is read the same way",
        &hook::history_change(&powershell),
        &Some("push"),
    );
    finish(&failures);
}

/// Checks each `(case, command, want)` row against the lead's shell request running
/// `command`.
fn check_commands(rows: &[(&str, &str, Option<&str>)]) {
    let mut failures = Vec::new();
    for (case, command, want) in rows {
        let got = hook::history_change(&lead(command));
        expect(&mut failures, case, &got, want);
    }
    finish(&failures);
}

#[test]
fn history_found_cases() {
    check_commands(&[
        (
            "roster A7 the first listed word wins",
            "git push && git commit -m x",
            Some("commit"),
        ),
        (
            "roster A7 merge comes before reset in the list",
            "git reset --hard; git merge x",
            Some("merge"),
        ),
        (
            "roster A7 capitals are lowercased",
            "GIT Commit -m x",
            Some("commit"),
        ),
        (
            "roster A7 an option may stand before the word",
            "git -C somewhere commit",
            Some("commit"),
        ),
        (
            "roster A7 the word may come before git",
            "echo push; git status",
            Some("push"),
        ),
        (
            "roster A7 commit-tree is found as itself",
            "git commit-tree abc",
            Some("commit-tree"),
        ),
        (
            "roster A7 accepted over-block: a read naming commit",
            "git log --grep commit",
            Some("commit"),
        ),
    ]);
}

#[test]
fn history_whole_word_cases() {
    check_commands(&[
        (
            "roster A7 commits is not the whole word commit",
            "git log commits",
            None,
        ),
        (
            "roster A7 recommit is not the whole word commit",
            "git recommit",
            None,
        ),
        (
            "roster A7 a digit after the word joins it",
            "git commit2",
            None,
        ),
        (
            "roster A7 an underscore after the word joins it",
            "git push_all",
            None,
        ),
        (
            "roster A7 a dash before the word joins it",
            "git status --am",
            None,
        ),
        (
            "roster A7 git_commit holds no whole word",
            "echo git_commit",
            None,
        ),
        ("roster A7 gitk is not git", "gitk commit", None),
        ("roster A7 a dash after git joins it", "git-commit", None),
        (
            "roster A7 a word without git is not a history change",
            "echo commit push",
            None,
        ),
        (
            "roster A7 git status is not a history change",
            "git status",
            None,
        ),
        (
            "roster A7 git with no listed word is not a history change",
            "git log --oneline",
            None,
        ),
    ]);
}

#[test]
fn history_escape_cases() {
    check_commands(&[
        (
            "roster A7 a unicode escape in the word is undone",
            "git \\u0063ommit -m x",
            Some("commit"),
        ),
        (
            "roster A7 a unicode escape in git is undone",
            "\\u0067it push",
            Some("push"),
        ),
        (
            "roster A7 an escaped capital is undone and lowercased",
            "git \\u0043OMMIT",
            Some("commit"),
        ),
        (
            "roster A7 an escaped newline separates words",
            "git\\ncommit",
            Some("commit"),
        ),
        (
            "roster A7 an escaped tab separates words",
            "git\\tpush",
            Some("push"),
        ),
        (
            "roster A7 a quoted message is read past",
            "git commit -m \\\"fix it\\\"",
            Some("commit"),
        ),
        (
            "roster A7 a word inside a quoted message counts",
            "git status \\\"push\\\"",
            Some("push"),
        ),
    ]);
}

#[test]
fn history_field_cases() {
    let cases = [
        (
            "roster A7 a request with no command field is not a history change",
            edit_request("C:\\\\x\\\\a.rs"),
        ),
        (
            "roster A7 a command field that is not text is not read",
            "{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":3,\"description\":\"git commit\"}}"
                .to_owned(),
        ),
        (
            "roster A7 words only in the description are not read",
            "{\"tool_name\":\"Bash\",\"tool_input\":{\"description\":\"git commit\",\"command\":\"ls\"}}"
                .to_owned(),
        ),
    ];
    let mut failures = Vec::new();
    for (case, request) in &cases {
        expect(&mut failures, case, &hook::history_change(request), &None);
    }
    finish(&failures);
}

#[test]
fn program_lead_only_cases() {
    let mut failures = Vec::new();
    let folder = Fixture::new(&mut failures, "program-lead-only");
    let guard = |failures: &mut Vec<String>, request: &str| {
        run_program(failures, folder.root(), &["hook", "lead-only"], request)
    };
    let blocked = [
        (
            "roster A7 a subagent's commit is blocked",
            subagent("git commit -m x"),
            "commit",
        ),
        (
            "roster A7 a subagent's PowerShell push is blocked",
            request_with(SUBAGENT_FIELDS, "PowerShell", "git push"),
            "push",
        ),
    ];
    for (case, request, word) in &blocked {
        let ran = guard(&mut failures, request);
        expect(&mut failures, case, &ran.code, &Some(2));
        let message =
            format!("blocked: only the lead runs git {word}, on the owner's word (roster A7)");
        expect(
            &mut failures,
            &format!("{case}, saying why"),
            &ran.said.contains(&message),
            &true,
        );
    }
    let passed = [
        (
            "roster A7 the lead's commit passes",
            lead("git commit -m x"),
        ),
        ("roster A7 a subagent's git log passes", subagent("git log")),
        (
            "roster A7 a subagent's edit passes",
            "{\"agent_id\":\"a1\",\"tool_name\":\"Edit\",\"tool_input\":{\"file_path\":\"a.rs\"}}"
                .to_owned(),
        ),
        ("roster A7 an empty request passes", String::new()),
    ];
    for (case, request) in &passed {
        let got = guard(&mut failures, request).code;
        expect(&mut failures, case, &got, &Some(0));
    }
    folder.remove(&mut failures);
    finish(&failures);
}
