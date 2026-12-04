//! Named cases for how the manifest reader treats quotes and comments (build guide H8): a `#`
//! or `=` inside a quoted key, value or platform is part of the string, a `"` string may hold
//! an escaped quote, and a `#` outside quotes ends the line. A line read wrongly here would
//! hide a use or report a line that was followed.

use xtask::manifest::{read_manifest, unread_lines};

use super::{expect, finish};

/// A path for the manifest under test; only the unread-line reports carry it.
const MANIFEST: &str = "crates/numbers/Cargo.toml";

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn quoted_text_cases() {
    let cases: Vec<(&str, &str, Vec<&str>)> = vec![
        (
            "H8 a hash inside a double-quoted key is not a comment",
            "[dependencies]\n\"we#ird\" = \"1\"\n",
            vec!["we#ird"],
        ),
        (
            "H8 a hash inside a single-quoted key is not a comment",
            "[dependencies]\n'we#ird' = '1'\n",
            vec!["we#ird"],
        ),
        (
            "H8 a hash inside a single-quoted value is not a comment",
            "[dependencies]\nexample = 'x#y'\n",
            vec!["example"],
        ),
        (
            "H8 a comment after a dependency leaves it read",
            "[dependencies]\nverity-door = \"1\" # note\n",
            vec!["verity-door"],
        ),
        (
            "H8 a crate named only in a comment is not a use",
            "[dependencies]\nexample = \"1\" # verity-door = \"2\"\n",
            vec!["example"],
        ),
        (
            "H8 a key and value in a comment on a running-on line are not read",
            "[dependencies.verity-numbers]\nfeatures = [\n    \"a\", # verity-door = \"1\"\n]\n",
            vec!["verity-numbers"],
        ),
        (
            "H8 an equals sign between escaped quotes on a running-on line is inside the string",
            "[dependencies.verity-numbers]\nfeatures = [\n    \"say \\\"a = b\\\"\",\n]\n",
            vec!["verity-numbers"],
        ),
        (
            "H8 a dot between escaped quotes in a quoted platform is inside the string",
            "[target.\"cfg(target_os = \\\"x.y\\\")\".dependencies]\nverity-door = \"1\"\n",
            vec!["verity-door"],
        ),
        (
            "H8 a dotted key through a platform with escaped quotes is read",
            "target.\"cfg(target_os = \\\"x.y\\\")\".dependencies.verity-door = \"1\"\n",
            vec!["verity-door"],
        ),
        (
            "H8 a single-quoted platform with nested brackets is one key",
            "[target.'cfg(any(unix, windows))'.dependencies]\nverity-door = \"1\"\n",
            vec!["verity-door"],
        ),
        (
            "H8 a single-quoted platform holding = # and double quotes is one key",
            "[target.'cfg(all(unix, target_os = \"a#b\"))'.dependencies]\nverity-door = \"1\"\n",
            vec!["verity-door"],
        ),
        (
            "H8 a dotted key through a single-quoted platform holding = is read",
            "target.'cfg(target_os = \"x\")'.dependencies.verity-door = \"1\"\n",
            vec!["verity-door"],
        ),
    ];
    let mut failures = Vec::new();
    for (case, text, want) in &cases {
        let want: Vec<String> = want.iter().map(|name| (*name).to_owned()).collect();
        expect(&mut failures, case, &read_manifest(text).uses, &want);
        expect(
            &mut failures,
            &format!("{case}, and every line is followed"),
            &unread_lines(MANIFEST, text),
            &Vec::new(),
        );
    }
    finish(&failures);
}

#[test]
fn escaped_key_cases() {
    let text = "[dependencies]\n\"we\\\"ird\" = \"1\"\n";
    let mut failures = Vec::new();
    expect(
        &mut failures,
        "H8 a double-quoted key holding an escaped quote is one use",
        &read_manifest(text).uses.len(),
        &1,
    );
    expect(
        &mut failures,
        "H8 a double-quoted key holding an escaped quote is followed",
        &unread_lines(MANIFEST, text),
        &Vec::new(),
    );
    finish(&failures);
}

#[test]
fn comment_line_cases() {
    let cases = [
        (
            "H8 a comment line holding triple double quotes holds no string",
            "# a note on \"\"\" strings\n[dependencies]\nverity-door = \"1\"\n",
        ),
        (
            "H8 an indented comment line holding triple single quotes holds no string",
            "[dependencies]\n    # a note on ''' strings\nverity-door = \"1\"\n",
        ),
        (
            "H8 a comment line that looks like an unread header is only a comment",
            "# [workspace.dependencies]\n[dependencies]\nverity-door = \"1\"\n",
        ),
        (
            "H8 a line of spaces is followed",
            "[dependencies]\n   \nverity-door = \"1\"\n",
        ),
    ];
    let mut failures = Vec::new();
    for (case, text) in &cases {
        expect(
            &mut failures,
            case,
            &unread_lines(MANIFEST, text),
            &Vec::new(),
        );
        expect(
            &mut failures,
            &format!("{case}, and the dependency after it is read"),
            &read_manifest(text).uses,
            &vec!["verity-door".to_owned()],
        );
    }
    finish(&failures);
}
