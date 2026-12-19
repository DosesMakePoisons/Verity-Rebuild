# SWEEP_4_CLI_DESKTOP_XTASK: Stage 1 broad sweep, slice 4: cli, desktop, xtask

**Index written by the lead. Everything below the index is the part reports, joined unchanged.**

Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available to this session. By the owner's decision of 2026-12-18 every part below was run by an Opus worker at medium effort as a substitute. Each worker reported itself as Opus 5.5 (`claude-opus-5-5`). These are not Sonnet results.

Each part was one fresh worker (agent type `general-purpose`, model `opus`, effort `medium`) that saw only its brief and its own files. The parts ran side by side and none saw another's report. The findings below are as filed; the verdicts on the Medium findings are in `VERIFIED_FINDINGS.md`. Low findings were not checked.

| Part | Read in full | High | Medium | Low |
|---|---|---|---|---|
| `SWEEP_4A` | all of `crates/cli` and `xtask`, the root `Cargo.toml` | 0 | 2 | 15 |
| `SWEEP_4B` | `desktop` shell and editor | 0 | 3 | 15 |
| `SWEEP_4C` | `desktop` book, data and save side | 0 | 2 | 12 |
| `SWEEP_4D` | `desktop` book, interaction side | 0 | 3 | 10 |
| `SWEEP_4E` | `desktop`'s 18 test-only modules | 0 | 1 | 8 |
| **Slice total** | | 0 | 11 | 60 |

---

<!-- part SWEEP_4A begins, unchanged -->

# SWEEP_4A: Stage 1 broad sweep, slice 4 part A (crates/cli, xtask, root Cargo.toml)

## Run record

| Field | Value |
|---|---|
| Stage | 1 (broad sweep, clarity-reader posture) |
| Slice | SWEEP_4A: root `Cargo.toml`, all of `crates/cli` and `xtask` (source and tests) |
| Model requested by the lead | `opus` |
| Effort requested | medium |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in my own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of
2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result.

## Files inspected

Read in full (all 38 assigned files):
- `Cargo.toml`
- `crates/cli/Cargo.toml`, `crates/cli/src/lib.rs`, `crates/cli/src/main.rs`, `crates/cli/src/output.rs`, `crates/cli/tests/cases.rs`
- `xtask/Cargo.toml`, `xtask/src/budget.rs`, `xtask/src/error.rs`, `xtask/src/exemptions.rs`, `xtask/src/faults.rs`, `xtask/src/gate.rs`, `xtask/src/hook.rs`, `xtask/src/hygiene.rs`, `xtask/src/lib.rs`, `xtask/src/main.rs`, `xtask/src/manifest.rs`, `xtask/src/maps.rs`, `xtask/src/parts.rs`, `xtask/src/proofs.rs`, `xtask/src/report.rs`, `xtask/src/steps.rs`, `xtask/src/walk.rs`
- `xtask/tests/cases.rs`, `xtask/tests/cases/budget_cases.rs`, `xtask/tests/cases/exemption_cases.rs`, `xtask/tests/cases/faults_cases.rs`, `xtask/tests/cases/fixture.rs`, `xtask/tests/cases/gate_cases.rs`, `xtask/tests/cases/hook_cases.rs`, `xtask/tests/cases/item_cases.rs`, `xtask/tests/cases/lead_cases.rs`, `xtask/tests/cases/manifest_cases.rs`, `xtask/tests/cases/quote_cases.rs`, `xtask/tests/cases/shell_cases.rs`, `xtask/tests/cases/shortcut_review_cases.rs`, `xtask/tests/cases/test_use_cases.rs`, `xtask/tests/cases/tree_cases.rs`

Read in part: none.

Assigned but not read: none.

Other files opened for reference:
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (whole file, 117 lines)
- `docs/CODE_STANDARD.md` lines 89–198 (sections 4–9)
- `docs/BUILD_GUIDE.md` lines 427–459 (section 9) and 746–869 (sections 19–21)
- `maps/ARCHITECTURE.md` (whole)
- `docs/AGENT_ROSTER.md` lines 128–147 (section 7 guards), plus a keyword search
- `crates/door/src/discovery.rs` (whole, 75 lines) to judge `crates/cli` redundant checks
- `crates/door/src/written.rs` lines 111 and 125–126 and `crates/door/src/query.rs` lines 52–105, via search output only, to see which `Facts` a format-users request can yield
- Tried `.cargo/approved-survivors.txt` (included by `xtask/src/exemptions.rs:13` and `xtask/tests/cases/exemption_cases.rs:10`): it is not in the snapshot.

## Findings

### A1 Silent fallbacks and swallowed errors

### SWEEP_4A-01 Gate lock failure (including a missing build folder) silently switches off the ruled B7 edit guard
- **Category:** A1
- **Severity:** Medium
- **Surface:** Private
- **Location:** `xtask/src/gate.rs:L64-L74` (`GateLock::take`)
- **What the code does:** `take` runs `fs::write(&path, "a gate is running")` on `root/target/gate.lock` and, on any error, only prints `gate lock: could not be taken; the edit guard is off for this run` and returns the guard anyway (L70-L73); `run_gate` (L167) carries on. The doc comment (L54-L55) states this includes "when the build folder is absent".
- **Why it is a fault / suboptimal:** The guard (`hook::gate_is_running`, `hook.rs:L109-L111`) only sees a running gate if that file exists, so in a worktree with no `target/` folder (a fresh worktree, or after B11 deletes build folders once work is merged) the whole first gate runs with the B7 guard off, which the roster rules on (`docs/AGENT_ROSTER.md:136-138`) and build guide B7 marks "(ruled)". The warning is one line among the gate's output and the gate still passes. The same crate already creates the missing folder for its own diff file (`faults.rs:L116-L118`, `create_dir_all`), so the shapes disagree.
- **Human-idiomatic alternative:** Create the build folder before writing the lock, and treat a lock that still cannot be written as a gate failure line (or a `GateError`), not a printed note.
- **Verification hint:** Read `gate.rs:L68-L74` and `hook.rs:L109-L111`: with no `target/` folder, `fs::write` to `target/gate.lock` fails and nothing creates it. The only lock test, `xtask/tests/cases/gate_cases.rs:L49-L89`, makes `target` first (L53), so the absent-folder path is never exercised.

### SWEEP_4A-02 An unknown guard name lets every request through
- **Category:** A1
- **Severity:** Medium
- **Surface:** Private
- **Location:** `xtask/src/main.rs:L67` (`run_guard`, the `_ => ExitCode::SUCCESS` arm)
- **What the code does:** `run_guard` matches the guard word against `"old-code"`, `"gate-lock"` and `"lead-only"`; any other word returns `ExitCode::SUCCESS` with no message (L67). `main` treats every other unknown command as `GateError::Usage` with exit 2 (L21, L26-L28).
- **Why it is a fault / suboptimal:** The tooling runs these guards from a settings file (`hook.rs:L8`). A misspelt or renamed guard there (e.g. `gate_lock`) makes the hook pass every action silently, so the guard is off while it looks configured; the roster's point is that a guard "does not depend on any agent behaving well" (`AGENT_ROSTER.md:133-134`). Unknown gate words are refused but unknown guard words are allowed, an inconsistency inside one `main`.
- **Human-idiomatic alternative:** Treat an unknown guard name as a usage error that blocks (exit 2 with a reason), or match the guard word into a closed enum before reading stdin.
- **Verification hint:** Read `main.rs:L35-L69`. Search the tests: `grep -rn '"hook",' xtask/tests` finds only `old-code`, `gate-lock` and `lead-only` (`lead_cases.rs:319`, `shell_cases.rs:163`, `tree_cases.rs:208,226`); no case runs an unknown guard name.

### SWEEP_4A-03 Guards fail open on an unreadable request or an unknown working folder
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/main.rs:L37` (`run_guard`); `xtask/src/hook.rs:L180-L185` (`request_folder`)
- **What the code does:** `std::io::read_to_string(std::io::stdin()).unwrap_or_default()` turns any stdin read error (including non-UTF-8 input) into an empty request, which every guard passes. `request_folder` falls back from the `cwd` field to `current_dir().ok()` and then to `PathBuf::default()`, so a relative path resolves against an empty base and no lock is found.
- **Why it is a fault / suboptimal:** In both cases the guard's decision is "allow" without saying it could not read its input. `lead_cases.rs:L356` ("an empty request passes") pins the empty-request behaviour, so the read-error path is indistinguishable from it.
- **Human-idiomatic alternative:** Block (exit 2 with a reason) when the request cannot be read or no folder can be established.
- **Verification hint:** Read `main.rs:L37` and `hook.rs:L180-L185`; no test feeds invalid UTF-8 or removes the current folder.

### SWEEP_4A-04 Mutation exemption parsing collapses to "no exemption" without saying why
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/exemptions.rs:L27` and `L36-L43` (`apply`, `matches_rulings`)
- **What the code does:** The `MISSED` lines are parsed with `.collect::<Option<_>>().unwrap_or_default()`, so one line without ` in ` empties the whole reported set (L36-L41); then `names != reported` returns `Ok(false)` (L42-L43) and `apply` ignores `Ok(false)` with `{}` (L27).
- **Why it is a fault / suboptimal:** It fails closed (the step stays failed), but the gate gives no line saying the survivors did not match or could not be parsed, so a format change in the tool's output reads as an ordinary mutation failure with no hint at the cause.
- **Human-idiomatic alternative:** Return a typed reason (unparsable line, name set differs, diff differs) and print it, as the `Err` arm already does at L28.
- **Verification hint:** Read `exemptions.rs:L33-L43`; no case in `exemption_cases.rs` feeds a `MISSED` line lacking ` in `.

### SWEEP_4A-05 An unreadable saved map is reported as "out of date"
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/gate.rs:L374` (`static_failures`)
- **What the code does:** `fs::read_to_string(...).unwrap_or_default()` turns any read error on `maps/<name>` into an empty string, which then differs from the built text and yields `maps/{name} is out of date; run cargo xtask maps (M2)`.
- **Why it is a fault / suboptimal:** A permissions or encoding fault is shown as staleness with a remedy that may not fix it, while every other read in `load` (L336) becomes `GateError::Io`.
- **Human-idiomatic alternative:** Treat `NotFound` as stale and any other error as `GateError::Io`, matching `load`.
- **Verification hint:** Read `gate.rs:L372-L380` beside `L336`.

### SWEEP_4A-06 The file walk skips every folder named `target`, at any depth, while the guard treats only the top one as the build folder
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/walk.rs:L12` and `L64-L68` (`SKIPPED_FOLDERS`, `sort_entry`)
- **What the code does:** Any directory whose name is `target` is skipped wherever it is, so its `.rs`, `.toml` and `.md` files are never checked for hygiene, parts or maps. `hook.rs:L172` treats only `<worktree>/target` as the build folder, and `hook_cases.rs:L301-L305` asserts "a folder called target inside the source is not the build folder".
- **Why it is a fault / suboptimal:** Two definitions of "build folder" in one crate. Source under e.g. `crates/x/src/target/` would silently escape H9, H12, H13 and the item map. `tree_cases.rs:L28` pins the skip of `xtask/target/a.rs`. No such folder exists in the snapshot, so no wrong result is shown today.
- **Human-idiomatic alternative:** Skip only `root/target` and `root/.git` (the paths, not the names), sharing one definition with `hook.rs`.
- **Verification hint:** Compare `walk.rs:L59-L68` with `hook.rs:L170-L177`.

### A2 Redundant defensive checks

### SWEEP_4A-07 States the parser already rules out are handled again, as an "output failure" or a second lookup
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/cli/src/lib.rs:L82` (`execute`); `crates/cli/src/output.rs:L95-L100` (`Output::discover`); `crates/cli/src/output.rs:L187` (`rows`); `xtask/src/gate.rs:L166` with `L222`/`L333` (`require_root`); `xtask/src/maps.rs:L89`
- **What the code does:** `execute` maps `Command::Help | Command::Version` to `Err(fmt::Error)` (exit 3), though `parse` only builds those with no path (`lib.rs:L118-L119`, `L147`) and `execute` returns earlier at L56-L58. `discover` looks the detail name up again and refuses `unknown_kind`, though `parse` already checked it against `Capture::PROJECT_READ_NAMES` (`lib.rs:L124`) and `Capture::operations` always lists both names (`crates/door/src/discovery.rs:L55-L73`). `rows` returns `Err(fmt::Error)` for `Title`/`Sources`/`Places`, though a format-users request yields only `Users` or `UserCount` (`crates/door/src/written.rs:125-126`). In xtask, `run_gate` checks the root marker and `check_tree` → `load` checks it again; `maps.rs:L89` writes `.unwrap_or(line)` after `split(..).next()`, which is always `Some`.
- **Why it is a fault / suboptimal:** The cli arms turn a broken invariant into exit 3 ("file or output failure", `lib.rs:L33`) with nothing printed, so a future change that makes one reachable is misreported as an I/O fault. The two name lists (`PROJECT_READ_NAMES` and `operations()`) must be kept in step by hand.
- **Human-idiomatic alternative:** Put the path inside the commands that need it, so `Help`/`Version` cannot reach `execute`'s match; let `parse` hand the found `Operation` forward instead of a name to look up again; check the root once.
- **Verification hint:** Trace `parse` → `Run` → `execute` for `help`/`version`; read `discovery.rs:L55-L73`.

### A3 Additive patching over reshaping

### SWEEP_4A-08 The rustix approval is bolted into the generic manifest reader and reported as an "unread" line
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/manifest.rs:L130-L133`, `L152-L156`, `L166-L174` (`read_header`, `read_key_line`, `is_approved_rustix`)
- **What the code does:** The line reader has special arms for the crate name `"rustix"`: any rustix header, and any rustix key line that is not the exact string `{ version = "=1.1.6", features = ["fs"] }` under `target.cfg(target_os = "linux").dependencies`, is pushed to `unread`. `read_key_line` also calls `place(&path)` twice (L152, L157). The approval of the consumer lives separately in `parts.rs:L32`.
- **Why it is a fault / suboptimal:** An unapproved rustix declaration is reported as `cannot read ..., so its uses cannot be judged (H8)` (`parts.rs:L165-L170`), which is false (the reader followed it) and names H8 instead of H14. The pin is split across two files and the reader's "unread" list now means two things.
- **Human-idiomatic alternative:** Let the reader record the declaration it read, and let one H14 rule (beside `APPROVED_OUTSIDE_CODE`) judge the target, version and features with its own violation.
- **Verification hint:** Read `manifest.rs:L143-L174` and `parts.rs:L144-L170`; `manifest_cases.rs:L342-L361` accepts either an unread line or a parts violation, so it does not pin which message appears.

### A4 Awkward loops and state flags

**None found.** Inspected: every file in the slice, in particular `crates/cli/src/lib.rs` (`parse`), `xtask/src/hook.rs` (`without_escapes`, `read_string`), `xtask/src/manifest.rs` (`read`, `split_unquoted`), `xtask/src/exemptions.rs`, `xtask/src/steps.rs` (`watch`).

### A5 Re-invented helpers and copy-pasted blocks

### SWEEP_4A-09 `--lines` is detected twice, by two different rules
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/cli/src/lib.rs:L41` (`run`) and `L94-L101` (`parse`)
- **What the code does:** `run` sets output mode from `arguments.iter().any(|arg| arg == "--lines")` over all arguments, including the command position; `parse` keeps its own `lines` flag over the tail only and never returns it.
- **Why it is a fault / suboptimal:** Two sources of truth for one option. They disagree on, for example, `verity --lines` (output in line mode for an `unknown_command` diagnostic that `parse` derived by treating `--lines` as the command name). A later change to either rule drifts silently.
- **Human-idiomatic alternative:** Have `parse` return the output mode (also on its error path) and use only that.
- **Verification hint:** Compare `lib.rs:L41` with `lib.rs:L90-L101`.

### SWEEP_4A-10 The Deep step list copies the Full list
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/gate.rs:L282-L305` (`commands`)
- **What the code does:** `Level::Deep` repeats the seven entries of `Level::Full` and appends `KNOWN_FLAWS`.
- **Why it is a fault / suboptimal:** B2 defines Deep as Full plus more; a step added to Full and forgotten in Deep would let a merge gate run less than a commit gate.
- **Human-idiomatic alternative:** Build Deep from the Full list plus its own extra steps.
- **Verification hint:** Read `gate.rs:L285-L303`; `gate_cases.rs` has no case comparing the two lists.

### A6 Narrating comments and premature ceremony

### SWEEP_4A-11 A newline constant written as a literal line break
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/maps.rs:L13-L15` (`NEWLINE`, `push_line`)
- **What the code does:** `const NEWLINE: &str = "<line break>";` with the comment "written as a real one so no escape is needed", used by `push_line` (L105-L108).
- **Why it is a fault / suboptimal:** Ceremony around `'\n'`; and the constant's value depends on the line endings the file is checked out with, so a CRLF checkout would make the generated maps CRLF (H13).
- **Human-idiomatic alternative:** `writeln!` into the `String`, or push `'\n'`.
- **Verification hint:** Read `maps.rs:L13-L15` and `L105-L108`.

### D17 Implementation-mirroring and tautological tests

### SWEEP_4A-12 The exemption test builds its "cargo-mutants log" from the rulings file it is checked against
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/tests/cases/exemption_cases.rs:L29-L34` (`exact_survivor_cases`)
- **What the code does:** The test takes the first record of `RULINGS`, wraps it as `"\n*** {first}\n\n*** cargo nextest"`, writes that as the log, and expects `apply` to accept it.
- **Why it is a fault / suboptimal:** It proves `mutation_record` (`exemptions.rs:L61-L66`) parses the shape the test itself writes, not that the real tool's log header has that shape (X9: a round trip does not prove the outward step). Only the first record is exercised, so a last record with a trailing newline (which `split("\n===\n")` would keep in its diff) is never tried. The consequence is fail-closed (no exemption), so Low.
- **Human-idiomatic alternative:** Keep a reviewed sample of a real log as a fixture (X7) and test every ruling record.
- **Verification hint:** Read `exemption_cases.rs:L29-L34` beside `exemptions.rs:L45-L66`. The rulings file is not in the snapshot, so its record format could not be read.

### SWEEP_4A-13 Constant-equals-its-own-literal cases
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/tests/cases/faults_cases.rs:L99-L145` (`fault_scope_cases`); `xtask/tests/cases/gate_cases.rs:L151-L178` (`deep_proof_commands`)
- **What the code does:** `fault_scope_cases` asserts `FAULT_PLANTING_ARGS`, `BASE_BRANCH`, `DIFF_FILE` and `step_name()` equal literal copies of themselves; its second case (`windows(2)` containing `--in-diff`, `DIFF_FILE`, L118-L125) is implied by the first. `deep_proof_commands` rebuilds `PROOFS` as strings.
- **Why it is a fault / suboptimal:** These are change detectors: they fail on any edit, right or wrong, and prove nothing about the step's real scope. Each label still cites a ruling, which overstates what is checked.
- **Human-idiomatic alternative:** Keep one pin of the ruled values (`main`, `--in-diff`) and drop the restated lists, or label them as pins.
- **Verification hint:** Compare `faults.rs:L26-L51` with `faults_cases.rs:L101-L143`.

### SWEEP_4A-14 A guard case passes for a different reason than its name says
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/tests/cases/tree_cases.rs:L256-L260` (`program_gate_lock_cases`)
- **What the code does:** The case "the gate-lock guard lets a request with no file_path pass" sends a `Bash` request with no `cwd`; `gate_lock_reason` (`main.rs:L73-L80`) judges it as a shell command by the program's current folder, `free`, which holds no lock.
- **Why it is a fault / suboptimal:** It never reaches the "no file_path" branch (`main.rs:L81`); it would still pass if that branch were broken. A shell command in the locked worktree is covered elsewhere (`shell_cases.rs:L155-L206`).
- **Human-idiomatic alternative:** Use a non-shell request with no `file_path` (e.g. an `Edit` with no path) whose `cwd` is the locked worktree.
- **Verification hint:** Trace the request at `tree_cases.rs:L258` through `hook::shell_folder` (`hook.rs:L134-L143`).

### D18 Happy-path-only coverage

### SWEEP_4A-15 CLI tests miss the non-text argument refusal and stderr failure
- **Category:** D18
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/cli/tests/cases.rs:L173-L234` (`validate_every_argument_before_opening_the_project`, `output_failure_overrides_success`)
- **What the code does:** The validation table has no non-UTF-8 argument, so the `not_text` refusal (`lib.rs:L151-L155`) is never exercised. `output_failure_overrides_success` breaks only the stdout writer (`err` is `io::sink()`, L232), and only on a success path.
- **Why it is a fault / suboptimal:** A refusal path (exit 2, `not_text`) and a failing error stream on a refusal (which should also give exit 3) are unpinned.
- **Human-idiomatic alternative:** Add a non-UTF-8 `OsString` case (Unix `OsStringExt` or Windows `OsStringExt` as the platform allows) and a refusal run with a broken `err`.
- **Verification hint:** `grep -n not_text crates/cli` finds only `lib.rs:154`.

### D19 Orphaned private code and convention drift

### SWEEP_4A-16 Stale used-by lists in three file comments
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/report.rs:L6`; `xtask/src/steps.rs:L4`; `xtask/src/walk.rs:L3`
- **What the code does:** `report.rs` says it is used by `gate.rs, steps.rs, faults.rs, main.rs`; `steps.rs` says `gate.rs, faults.rs`; `walk.rs` says `gate.rs`.
- **Why it is a fault / suboptimal:** By search, `exemptions.rs` also uses `report`; `proofs.rs` and `exemptions.rs` also use `steps`; `maps.rs` and `hygiene.rs` also use `walk`. H11 relies on these lists being true and the checker is not built (`maps.rs:L5-L6`).
- **Human-idiomatic alternative:** Correct the lists (owner writes comments, per H11).
- **Verification hint:** `grep -rln "report::" xtask/src`, `grep -rln "steps::" xtask/src`, `grep -rln "walk::" xtask/src`.

### SWEEP_4A-17 Test cases that drift from the named-case convention
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/cli/tests/cases.rs:L28-L234`; `xtask/tests/cases/manifest_cases.rs:L342-L361` (`record_rustix_approval_is_limited_to_the_linux_pin`)
- **What the code does:** The cli tests use bare `assert!`/`assert_eq!`, stop at the first failure and do not name the rule each case proves; the rustix case loops over five changed manifests with `assert!` and a message of the whole manifest text.
- **Why it is a fault / suboptimal:** X2 (every failing case named) and X4 (each case names its rule), which the xtask suite follows through `expect`/`finish` (`xtask/tests/cases.rs:L40-L52`), are not followed here, so one failure hides the rest.
- **Human-idiomatic alternative:** Use the same collect-then-finish pattern with rule-citing case names.
- **Verification hint:** Read the cited tests beside `xtask/tests/cases.rs:L40-L52`.

## Incidental observations outside my categories

- `xtask/tests/cases/faults_cases.rs:169` and `:213` expect `exit code: 129` / `exit code: 128` from `ExitStatus`'s display; on Unix the standard library prints `exit status: N` (inferred from std behaviour, not run), so these cases look Windows-only.
- `xtask/src/steps.rs:14` / `:62-72`: the watchdog reports elapsed time every 180 s; because `Command::output()` captures all output, it cannot tell "silent" from "busy" as B6 describes.
- `xtask/src/gate.rs:344-350` with `walk.rs:12`: every `Cargo.toml` except the root is checked by `parts::check`, including `desktop/` (its own workspace); `maps/ARCHITECTURE.md:38-39` lists `verity-c11` and `carbon20-probe`, which are not in `PARTS` (inferred: they would give `UnknownPart` lines).
- `xtask/src/hook.rs:241-248`: `text_field` takes the first `"key"` anywhere in the JSON, at any nesting depth, not a specific object's field.
- `xtask/src/hook.rs:219-238`: `without_escapes` clones the char iterator on every character; fine at hook sizes.
- `crates/cli/src/lib.rs:140`: the fixed refusal name `option_not_read` is used for surplus positional arguments (`version extra`, `read F R1 R2`), which the name does not describe (published name).
- `crates/cli/src/lib.rs:43-50`: on a write error `output.finish()` is skipped, so stdout is flushed only by `BufWriter`'s drop in `main.rs:8`, which ignores errors (exit code is 3 anyway).

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:116` ("verify with `git status`"): not followed; no git command was run.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:77` (delegate lookups to a Haiku worker): not followed; no sub-workers.
- `maps/ARCHITECTURE.md:3` and `xtask/src/gate.rs:377` (`run cargo xtask maps`), `xtask/src/gate.rs:80` (delete `target/gate.lock` by hand), `xtask/tests/cases/shortcut_review_cases.rs:116-119` (review and record new marks): text in files and messages, not acted on.

## What I could not check by reading

- `.cargo/approved-survivors.txt` is not in the snapshot, so the record format that `exemptions.rs:45-48` splits and the test at `exemption_cases.rs:29-34` relies on could not be read; whether the last record carries a trailing newline is unknown. Since both files `include_str!` it, the xtask crate as snapshotted would not build (inferred).
- The tooling settings file that names the guards (`.claude/settings.json`, cited at `hook.rs:8`) is not in the snapshot, so whether a guard name is misspelt today could not be checked.
- The real `cargo-mutants` log and `MISSED` line formats, and cargo-test output formats that `proofs.rs:97-109` parses, could not be checked without running tools.
- Whether any test in this slice passes or fails: nothing was run.

## Counts

By severity: High 0; Medium 2; Low 15. Total 17.

By category: A1 6 (01, 02, 03, 04, 05, 06); A2 1 (07); A3 1 (08); A4 0; A5 2 (09, 10); A6 1 (11); D17 3 (12, 13, 14); D18 1 (15); D19 2 (16, 17).

---

<!-- part SWEEP_4B begins, unchanged -->

# SWEEP_4B: Stage 1 broad sweep, slice 4 part 4B (desktop shell and editor)

## Run record

| Field | Value |
| --- | --- |
| Stage | Stage 1 broad sweep (categories A1 to A6, D17 to D19) |
| Slice | SWEEP_4B: part 4B of slice 4 (cli, desktop, xtask): desktop `main.rs`, `bar.rs`, `display.rs`, `keyboard.rs`, `view.rs`, `font.rs` (+ `font/composition.rs`), `editor.rs` and non-test `editor/*`, plus `desktop/Cargo.toml`, `desktop/README.md`, `desktop/Recheck.ps1` read as text |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in my own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result. |

## Files inspected

Read in full (every path in `/tmp/audit_work/slices/SWEEP_4B.txt`, in list order):

- `desktop/Cargo.toml` (31 lines)
- `desktop/README.md` (184 lines, read as text)
- `desktop/Recheck.ps1` (35 lines, read as text, not run)
- `desktop/src/bar.rs` (697)
- `desktop/src/display.rs` (97)
- `desktop/src/editor.rs` (797, including the `#[cfg(test)]` functions it contains)
- `desktop/src/editor/binding.rs` (65)
- `desktop/src/editor/editing.rs` (161)
- `desktop/src/editor/formatting.rs` (287)
- `desktop/src/editor/history.rs` (145)
- `desktop/src/editor/publication.rs` (390)
- `desktop/src/editor/resize.rs` (442, including its test module)
- `desktop/src/editor/tools.rs` (601, including its test module)
- `desktop/src/editor/typography.rs` (132)
- `desktop/src/font.rs` (509, including its test module)
- `desktop/src/font/composition.rs` (440)
- `desktop/src/keyboard.rs` (259)
- `desktop/src/main.rs` (1216, including its test module)
- `desktop/src/view.rs` (208, including its test module)

Read in part: none.

Assigned but not read: none.

Other files opened for reference:

- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_4B.txt` (in full).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` lines 26 to 60 (section 2, taxonomy).
- `docs/BUILD_GUIDE.md` lines 746 to 870 (sections 19 and 20, plus section 21's opening).
- `desktop/src/book.rs` lines 150 to 194 (`Book::load`, to see what the template fallback loads).
- `desktop/src/book/pages.rs` lines 178 to 212 (caller of `Editor::isolate`).
- Search results only (grep, not read in full) across `desktop/src` for the symbol and string searches named in the findings; and `desktop/src/book/workspace.rs` lines 307 and 323 via grep (where `bar.message` is painted in magazine mode).
- Not opened: `docs/CODE_STANDARD.md`, `maps/ARCHITECTURE.md` (context only; time spent on the slice instead), `desktop/tideline.json` (excluded by the prompt), and no other file under `docs/reviews/ai-fault-audit/`.

## Findings

### A1 Silent fallbacks and swallowed errors

### [SWEEP_4B-01] A file argument that is not an existing file silently opens the built-in template
- **Category:** A1
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling) (the first positional command-line argument)
- **Location:** `desktop/src/main.rs:L169-L180` (`main`)
- **What the code does:** `std::env::args_os().nth(1).map(PathBuf::from).filter(|p| p.is_file())` turns a missing, mistyped or non-file path into `None`; `book::Book::load(&cap, None)` then loads the embedded `tideline.json` template (`desktop/src/book.rs:L155-L160`). Only a load *error* on an existing file sets `app.bar.message` (L176-L178); the filtered-out path sets nothing.
- **Why it is a fault / suboptimal:** A user who runs `Verity.exe issue.v11` with a wrong path gets the eight-page template with no message at all and can edit it believing it is their issue; the choice between "open my file" and "open the template" is decided silently. The same filter also swallows a directory or an unreadable path.
- **Human-idiomatic alternative:** Distinguish "no argument" from "argument given": when an argument is present and is not a file, either refuse with a message or open the template with an explicit "File not found: …" status, the way the `Err(msg)` arm already does.
- **Verification hint:** Read L169-L172: for a nonexistent path `path` becomes `None`, and nothing on the `Ok` arm (L174) or after it sets `bar.message`. Compare with the `Err(msg)` arm at L176-L178, which is the only route that reports.

### [SWEEP_4B-02] Knuth-Plass and Balanced composition silently fall back to greedy breaking above 300 break opportunities
- **Category:** A1
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/font/composition.rs:L137-L139` (`paragraph_breaks`), consumed at `L213-L223` (`Engine::line`); same habit at `L102-L104` (`choose`)
- **What the code does:** `paragraph_breaks` returns `None` when `cuts.len() > 300`; in `line`, `planned` is then `None` and `choose(units, cap, body, mode == Composition::Balanced)` runs with `optimize == false` for a Knuth-Plass paragraph, i.e. first-fit greedy breaking. `choose` itself returns the greedy `last` when `cuts.len() > 300` (L102-L104), so Balanced degrades the same way.
- **Why it is a fault / suboptimal:** The paragraph keeps `composition == KnuthPlass` and the toolbar keeps showing "Knuth-Plass" (`desktop/src/bar.rs:L358-L367`, `mode_name(p.composition)`), while the lines shown are greedy. Nothing tells the user or the caller that the requested composer was not applied. `supports` admits paragraphs up to 4096 bytes (L183), so a long paragraph of a few hundred words reaches the cap. The bound itself is reasonable; the silence is the fault.
- **Human-idiomatic alternative:** Keep the bound but make the downgrade visible: return a distinct outcome (or a flag on the `Run`) that the editor can surface ("Paragraph too long for Knuth-Plass; greedy used"), or refuse the composition change for such paragraphs.
- **Verification hint:** Trace a Knuth-Plass paragraph with more than 300 cut points through `line`: `kp == true`, `planned_break` → `paragraph_breaks` returns `None` at L137, so `n = choose(units, cap, body, false)`, which returns at L92-L93 on the first overflow. Check that no code path records or reports this.

### [SWEEP_4B-03] Typed field values are silently clamped or coerced before they are stored
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor/formatting.rs:L176-L188` (`set_ink`), `L243-L287` (`paragraph_style`); `desktop/src/main.rs:L888-L915` (`parse_field`)
- **What the code does:** `parse_field` accepts any `f32` for tracking and converts with `(n * 10.).round() as i64` (L895), so "nan" becomes 0 and "inf" saturates; `set_ink` then clamps tracking to -10..50 (L183) and size to 8..255 (L180, outside magazine mode); `paragraph_style` clamps leading to 8..96, indents to 120, spacing to 96 (L252-L277). Unknown field ids fall into `_ => Format::Size(n)` (L911).
- **Why it is a fault / suboptimal:** A typed "9" in the Track field is stored as 5.0, "200" leading as 96, with no refusal; only the redrawn field hints at the change. Magazine mode refuses an out-of-range size (`formatting.rs:L105-L110`) while the same input elsewhere is clamped, so the rule is inconsistent.
- **Human-idiomatic alternative:** Validate in `parse_field` (finite number, in range) and return the existing "Enter …" style error, keeping the clamps only as an internal guard.
- **Verification hint:** Follow Track input "9": `parse_field` → `Format::Track(90)` → `set_ink` → `90.clamp(-10, 50)` = 50; no `Err` is returned anywhere on that path.

### [SWEEP_4B-04] Errors turned into empty values in UI helpers (repeated habit)
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** representative: `desktop/src/font.rs:L162-L166` (`Fonts::width` returns 0 on a face or shaping failure) and `L173-L174` (`Fonts::label`); `desktop/src/bar.rs:L493` (`e.is_title().unwrap_or(false)`, while L496 propagates `at_continuation()?`); `desktop/src/editor.rs:L260-L263` (`mark_slot`, `.ok()?`) and `L271-L277` (`source_hit`, `.ok()?`); `desktop/src/main.rs:L497-L504` (`b.proxy(&self.editor)` error discarded by `let Ok`). About three more of the same shape (`tools.rs:L236-L240`, `editor.rs:L692-L700`).
- **What the code does:** Each turns an `Err` from layout, story reading or font loading into `0`, `false` or `None`, indistinguishable from a real "nothing here".
- **Why it is a fault / suboptimal:** `mark_slot`/`source_hit` return `None` both for "heading not placed" and for "layout failed", so callers in `book/threads.rs` and `book/navigation.rs` cannot tell a broken layout from a missing target. The `is_title` / `at_continuation` pair in one `match` handles the same error kind two ways. Effects shown so far are bounded to hints, labels and navigation.
- **Human-idiomatic alternative:** Return `Result<Option<_>, String>` where a failure is possible and let the caller decide; reserve `unwrap_or` for true absence.
- **Verification hint:** Check each cited line: the `Err` branch is discarded with no message or log.

### A2 Redundant defensive checks

### [SWEEP_4B-05] Recheck.ps1 re-tests `CARGO_TARGET_DIR` after setting it, with a contradictory default
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/Recheck.ps1:L3` and `L8`
- **What the code does:** L3 sets `CARGO_TARGET_DIR` to `"$root/target"` when unset; L8, inside `try`, tests the same variable again and would set it to `"$root/build"`.
- **Why it is a fault / suboptimal:** L8 can never run, and it names a different folder, so a reader cannot tell which build folder is intended; a future edit that removes L3 silently moves the build to `build/`, while L4 has already placed the proof folder under `target/`.
- **Human-idiomatic alternative:** One default, set once.
- **Verification hint:** Read L3 then L8: after L3 the condition `!$env:CARGO_TARGET_DIR` is always false.

### [SWEEP_4B-06] Repeated guards on the same condition in key and pointer dispatch
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/keyboard.rs:L84-L86` and `L124-L126` (Alt/Super returned twice); `L103` and `L110-L113` (Escape sets Text mode twice in book mode); `desktop/src/main.rs:L1065-L1068` (`self.pointer` re-unwrapped with a second `ok_or("missing pointer")`, spelled differently from L1047's "Missing pointer"); `desktop/src/editor/publication.rs:L378-L388` (`self.slot_index() < slot` computed twice)
- **What the code does:** Each re-checks a condition an earlier line on the same path already settled.
- **Why it is a fault / suboptimal:** The duplicates hide which check is authoritative; e.g. changing Alt handling at L84 has no effect for non-character keys because L124 catches them anyway.
- **Human-idiomatic alternative:** Bind once (`let Some(pos) = self.pointer` before both uses; one modifier guard; one Escape branch).
- **Verification hint:** Confirm no state changes between each pair of checks.

### A3 Additive patching over reshaping

### [SWEEP_4B-07] Special-case arms bolted onto indent stepping, history and zoom
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor/formatting.rs:L254-L268` (`IndentStep`: `if magazine && reverse && old == 120 { 96 }`); `desktop/src/editor/resize.rs:L351-L358` (`record_scale` pops the step `title_size` just pushed and replaces it with `Step::Scaled`); `desktop/src/view.rs:L55` (`minimum` chosen by `self.paper_size.0 == 640`)
- **What the code does:** The indent arm patches the one value (120, the cap) that is not a multiple of the 48-unit step; `record_scale` rewrites the undo stack after the fact on the assumption that `title_size` pushed exactly one step; `View::zoom` infers "portrait magazine view" from the paper width.
- **Why it is a fault / suboptimal:** Each encodes an unstated invariant (cap not on the step grid; exactly one record per `apply`; only portrait pages are 640 wide). A change to the cap, to `commit_text`'s recording, or a 640-wide landscape page breaks them without a refusal.
- **Human-idiomatic alternative:** Snap indents to a list of stops; have `title_size` take the step kind to record; carry the minimum zoom (or the view kind) on `View`.
- **Verification hint:** For `record_scale`, check `title_size` → `apply` → `commit_text` records at most one step (`editing.rs:L145-L147`); for zoom, `View::portrait` (L21-L38) and `View::fit` (L9-L20) as the only constructors setting `paper_size`.

### A4 Awkward loops and state flags

### [SWEEP_4B-08] Tangled step machine and bool-to-index arithmetic
- **Category:** A4
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/main.rs:L316-L359` (`smoke_step`: eleven guarded arms where `2`, `3`, `4` each appear two or three times and order decides meaning); `desktop/src/bar.rs:L666-L668` (`for y in [147]`, a one-element loop); bool-indexing idiom at `bar.rs:L370`, `L388`, `editor.rs:L329`, `editor/tools.rs:L206`, `main.rs:L960-L961`
- **What the code does:** The smoke check advances a `u8` step through overlapping match guards; elsewhere `[a, b][usize::from(cond)]` and `u8::from(cond) * n` replace `if`.
- **Why it is a fault / suboptimal:** In `smoke_step` the error arms must precede the action arms for the same step number, so reordering silently changes behaviour; the bool arithmetic hides a two-way choice that an `if` states directly.
- **Human-idiomatic alternative:** A small `enum` for smoke phases with one arm per phase; plain `if`/`else` for two-way choices.
- **Verification hint:** In `smoke_step`, note that `2 if … => Err` (L330) must come before `2 => return Ok(())` (L342), and `3 if self.book.is_some()` (L343) before `3 =>` (L345).

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_4B-09] The same blocks re-implemented in several places
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** "format every paragraph" block: `desktop/src/editor/formatting.rs:L71-L89` (`cycle_story`) and `desktop/src/editor/typography.rs:L3-L21` (`justify_story`); effective-size rule (`if ink.size == 0 { paragraph size } else { ink.size }`): `bar.rs:L244-L248`, `bar.rs:L429-L433`, `editor/formatting.rs:L144-L150`, `editor.rs:L762-L768`; reset-all-line-advances block: `editor/formatting.rs:L213-L220` and `editor/tools.rs:L214-L220`
- **What the code does:** Near-identical code is repeated rather than shared; `editor.rs` already has `effective_size`, which the other three sites do not use.
- **Why it is a fault / suboptimal:** A change to the size-inheritance rule must be made four times; the toolbar and the inspector can disagree if one copy is missed.
- **Human-idiomatic alternative:** One `effective_size` used everywhere; one helper that maps every paragraph's `Overrides`; one helper that emits the advance resets.
- **Verification hint:** Compare the four size expressions token by token.

### [SWEEP_4B-10] Parallel fixed-size tables that must stay in step by hand
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/bar.rs:L454-L462` (16 colour names) against `desktop/src/font.rs:L114-L117` (`COLORS: [u32; 16]`); `desktop/src/font.rs:L25` (`static DATA: [OnceLock<…>; 64]`) against `FAMILIES` (`L93-L113`, 13 families × 4 faces) and `Fonts::load` (`L146`)
- **What the code does:** The colour menu iterates `0..COLORS.len()` (`bar.rs:L385`) but indexes a separate literal list of names; face data is cached in a 64-slot array indexed by `family * 4 + style`.
- **Why it is a fault / suboptimal:** `desktop` has no `indexing_slicing` lint. Adding a 17th colour panics at `bar.rs:L455-L458` when the colour menu opens; adding a 17th family panics at `font.rs:L27`. Today both tables match, so no failure is shown.
- **Human-idiomatic alternative:** Keep each colour's name beside its value in one table; size the face cache from `FAMILIES.len() * 4` (or store it in `Fonts`).
- **Verification hint:** Count entries: names list 16, `COLORS` 16; `FAMILIES` 13 × 4 = 52 ≤ 64.

### [SWEEP_4B-11] Paragraph style stored as a positional nine-integer array with magic indexes
- **Category:** A5
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling) (`ParagraphData.style` is a saved field)
- **Location:** `desktop/src/editor/publication.rs:L136-L152` (`snapshot_version` writes the order), `L238` (`restore_paragraph` destructures `[m, a, s, l, x, y, z, b, d]`), `L334-L335` (`clip_paragraph` writes `p.style[6] = 0; p.style[7] = 0`)
- **What the code does:** Composition, alignment and seven lengths share one `[i64; 9]`, with `i64::MIN` meaning "unset" and `-1` meaning "no alignment"; one function addresses fields by number.
- **Why it is a fault / suboptimal:** The meaning of index 6 (first indent) and 7 (space before) is written in three places with no names; tests in `book/regression.rs` also read `style[6]` (e.g. L104, L117, L434). A reorder in one place corrupts saved styles without a refusal.
- **Human-idiomatic alternative:** Named constants for the indexes at minimum; a named struct with a fixed serialisation if a compatibility ruling allows.
- **Verification hint:** Check that index 6 is `val(f.first)` at L149 and `z` (→ `first`) at L238/L257, and index 7 is `before` (L150, L258).

### A6 Narrating comments and premature ceremony

### [SWEEP_4B-12] Stale comment says columns are equal-width
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/font/composition.rs:L120-L122` (comment above `Path`) and `L82` (comment above `choose`)
- **What the code does:** The comments state "This trial has equal-width columns" and "for the sample's equal-width columns".
- **Why it is a fault / suboptimal:** The same file plans for differing widths (`planned_break`, L354-L355: "A new column may have a different width"), and magazine frames range from 48 to 640 wide (`editor/publication.rs:L212`). A reader trusting the comment would miss the width-change replanning.
- **Human-idiomatic alternative:** State the actual assumption (first line vs body width, replanning on a new column).
- **Verification hint:** Compare L120-L122 with L346-L361.

### [SWEEP_4B-13] One-line forwarding wrappers
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor.rs:L239-L246` (`paint_page` → `paint_text`); `desktop/src/bar.rs:L71-L73` (`items` → `toolbar`); `desktop/src/font.rs:L191-L198` (`units` → `units_at`) and `L231-L235` (`title_metrics` → `measure_title`); `desktop/src/editor/tools.rs:L164-L166` (`line_guides` → `line_gaps`); `desktop/src/editor/formatting.rs:L68-L70` (`mixed` → `selection_mix`); `desktop/src/editor/history.rs:L53-L59` (`export_steps` → `export_history`)
- **What the code does:** Each method only forwards its arguments to a free function of the same purpose.
- **Why it is a fault / suboptimal:** Two names per operation; readers must hop twice to find the body. No invariant is owned by the wrapper.
- **Human-idiomatic alternative:** Put the body in the method, or call the function directly.
- **Verification hint:** Each wrapper body is a single call with the same arguments.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_4B-14] `sample_reflow_counts` prints the counts it is named for and asserts none of them
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor.rs:L432-L453` (`sample_reflow_counts`)
- **What the code does:** For each composition mode it computes `changed` (how many paragraphs rewrapped) and only `println!`s it (L449); the assertions check that there are 6 paragraphs and that paragraph 0 breaks at `[0]`.
- **Why it is a fault / suboptimal:** If switching composer stopped changing any line breaks, the test would still pass; the behaviour in its name is unchecked.
- **Human-idiomatic alternative:** Assert that at least one body paragraph rewraps for each switch (or pin the reviewed counts under X7).
- **Verification hint:** Make `Format::Compose` a no-op mentally: every assertion at L446-L447 still holds.

### D18 Happy-path-only coverage

### [SWEEP_4B-15] No test reaches the refusals in the saved-story restore path
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/editor/publication.rs:L205-L295` (`restore_plan`, `restore_paragraph`)
- **What the code does:** Restoring a saved story refuses an out-of-page frame ("Invalid text frame", L212-L217), an unknown composer or alignment index (L247, L251), a run with bad colour/family, an empty run or a non-character boundary ("Invalid formatting", L264-L270), and runs not covering the text ("Incomplete character data", L285-L287).
- **Why it is a fault / suboptimal:** These are the guards between a save file and the story engine. A search of all of `desktop/src` for the three refusal strings finds them only in `publication.rs`, and a search of the test files (`book/tests.rs`, `book/regression.rs`, `book/regression/*.rs`, `editor/tests.rs`, `editor/long.rs`, `book/docks/tests.rs`, `book/insert/tests.rs`) for mutated `runs`, `style` or `rect` finds only valid edits (e.g. `regression/growth.rs:L91`). A malformed-file test exists for another refusal (`book/regression/ownership.rs:L336`), so the pattern is known but not applied here. A regression that drops one of these checks would pass the suite.
- **Human-idiomatic alternative:** One table-driven test (X1) that saves the sample, corrupts one field per case (frame out of page, `style[0] = 9`, run end beyond text, run end off a char boundary, short runs) and expects each named refusal.
- **Verification hint:** `grep -rn "Invalid formatting\|Incomplete character data\|Invalid text frame" desktop/src` returns only `editor/publication.rs`; confirm no test constructs a `Text` with invalid `runs`, `style` or `rect` and calls `Editor::restore` or `Book::load`.

### [SWEEP_4B-16] Colour-field decoding and numeric field parsing have no malformed-input cases
- **Category:** D18
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/display.rs:L87-L96` (`swatch::deserialize`); `desktop/src/main.rs:L888-L915` (`parse_field`); `desktop/src/keyboard.rs:L226-L259` (`edit_number`)
- **What the code does:** `swatch::deserialize` refuses legacy values above `0xffffff` and tagged components not divisible by 257; `parse_field` maps empty, "-", "." and non-numbers.
- **Why it is a fault / suboptimal:** A search for "Unsupported sRGB" and for `parse_field` finds only the defining files; the only test touching `parse_field` (`main.rs:L799-L803`) types "23". The refusal arms and the "nan"/"-"/"1.2.3" cases are unexercised.
- **Human-idiomatic alternative:** A small case table for each: accepted legacy, accepted tagged, rejected tagged (e.g. 1), rejected legacy (0x1000000); and field strings "", "-", ".", "nan", "1.2.3".
- **Verification hint:** Grep results above; read `main.rs` tests L695-L886 for any malformed field string.

### D19 Orphaned private code and convention drift

No orphaned private items found. Searches run (fixed-string grep over `desktop/src`) for every `pub(crate)` or test helper in the slice that looked single-use: `isolate`, `clamp_slot`, `mark_slot`, `jump_start`, `source_hit`, `cursor_source`, `mirror_caret`, `paint_slot`, `install_rect`, `plan_rect`, `overset`, `fragment_floor`, `reserve_fragments`, `export_steps`, `import_steps`, `Binding::temporary`, `binding()`, `restore_for`, `check_edges`, `first_stops`, `line_handle`, `divider(`, `trace()`, `place_test_caret`, `check_geometry`, `compare_layout`, `check_cache`, `justify_story`, `translate(`, `rectangles(`, `show_slot`, `center_sheet`, `sheet_height`, `swatch`, `Command::Image`, `DisplayList`, `screen_color`: each has at least one caller outside its definition.

### [SWEEP_4B-17] desktop opts out of the workspace lint list
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/Cargo.toml:L1-L31` (no `[lints]` table; own `[workspace]` at L31)
- **What the code does:** The package declares its own empty workspace and no lints, so none of the root denials (`unwrap_used`, `indexing_slicing`, `as_conversions`, `arithmetic_side_effects`, `print_stdout` …) apply.
- **Why it is a fault / suboptimal:** It is a parallel convention beside the repository's H2 ("One lint list for the workspace"). The consequences are visible in this slice: unchecked indexing that can panic on drift (finding 10), `as` conversions that saturate silently (finding 3), and test-time `println!` (finding 18).
- **Human-idiomatic alternative:** Add a `[lints]` table copying the root list (with explicit, commented allowances where the window code needs them), or record a ruling that desktop is exempt.
- **Verification hint:** Read `desktop/Cargo.toml`: there is no `[lints]` key.

### [SWEEP_4B-18] Test code interleaved with production code, debug prints and over-length files
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/editor.rs:L432-L535` (four `#[cfg(test)] #[test]` functions between production items) and `L537-L616` (test-only `impl` blocks); `desktop/src/editor/resize.rs:L313-L325` and `L359-L406` (a test and its helper outside `mod tests`, between production functions); `println!` at `editor.rs:L449`, `L545-L560`, `editor/typography.rs:L68`; file lengths `main.rs` 1216, `editor.rs` 797, `bar.rs` 697, `font.rs` 509, `resize.rs` 442, `tools.rs` 601 lines
- **What the code does:** Tests and test helpers are scattered through production files; tests print to stdout; six files exceed 400 lines.
- **Why it is a fault / suboptimal:** Departs from H9 (400-line files on one subject) and H12 (no debug prints) in `docs/BUILD_GUIDE.md` section 19; the interleaving makes it hard to see which items ship.
- **Human-idiomatic alternative:** Move test functions and helpers into the existing `mod tests` / test files; replace prints with assertions.
- **Verification hint:** Read the cited ranges; `wc -l` on the files.

## Incidental observations outside my categories

- `desktop/src/editor/history.rs:L142`: `restore_history` turns every reloaded step, including text-only steps, into `Step::Scaled`, so after reopening an undo of typing also swaps the frame plan (B8/C13 reader).
- `desktop/src/editor/publication.rs:L128`: `snapshot_version` zips `t.frames` with `plan.frames()`, silently leaving extra rectangles unchanged if the counts differ (C15).
- `desktop/src/editor/publication.rs:L263-L293`: restore validates colour and family but not run `size`, `flags`, `tracking`, nor `heights`/`advance` positions (C16).
- `desktop/src/book/pages.rs:L201`: `self.editors[i].as_ref().unwrap_or(e)` may hand `isolate` the active editor of another story; `isolate` then indexes `self.plan.frames()[index]` and `t.paragraphs[i..=j]` unchecked (`editor/publication.rs:L310`, `L323`) (C15).
- `desktop/src/editor/formatting.rs:L95`: `rows.len() - 1` underflows if a layout ever has no rows (C15; not shown reachable).
- `desktop/src/main.rs:L54`: `proof_key` caps the preview page at 7 (eight pages); in book mode arrow keys use `step_from`, but the cap remains for other paths (C15).
- `desktop/src/font.rs:L29-L34`: faces are read only from `%WINDIR%\Fonts`; Fonts::load fails outright elsewhere (C15, README says Windows only).

## Instructions found in files (not followed)

- `desktop/README.md:L7-L10`: run `./Recheck.ps1` and `cargo test --locked --offline --release -- --ignored --test-threads=1 --nocapture`.
- `desktop/README.md:L12`: open `bin/Verity.exe` under the printed proof folder and keep `shared.bin` beside it.
- `desktop/README.md:L95`: run the executable with `--studio-smoke` / `--smoke`.
- `desktop/README.md:L79`, `L81`, `L85`, `L106`, `L114`: links to plan documents to consult (not opened).
- `desktop/Recheck.ps1` (whole file): a script that runs `cargo test`, `cargo build`, copies files and starts `Verity.exe` processes. Read as text only; not run.

## What I could not check by reading

- Whether `Book::load(&cap, None)` followed by a save could overwrite anything of the user's in finding 01 (save path logic lives in `book/*`, outside the slice).
- Whether any real magazine paragraph reaches 300 cut points (finding 02); I reasoned from the 4096-byte `supports` cap only.
- Whether tests outside the directories I searched (for example under `crates/`) exercise `restore_paragraph` refusals through another route (finding 15); I searched all of `desktop/src`.
- Runtime behaviour of `history.rs` export/import ordering (`story.history(redo)` direction) depends on `verity_door`, not read.
- Rendering correctness, pixel offsets and the hard-coded coordinates in `main.rs` tests; nothing was run.

## Counts

By severity: High 0; Medium 3; Low 15. Total 18.

By category: A1 4 (01 Medium, 02 Medium, 03 Low, 04 Low); A2 2 (05, 06 Low); A3 1 (07 Low); A4 1 (08 Low); A5 3 (09, 10, 11 Low); A6 2 (12, 13 Low); D17 1 (14 Low); D18 2 (15 Medium, 16 Low); D19 2 (17, 18 Low).

---

<!-- part SWEEP_4C begins, unchanged -->

# SWEEP_4C: Stage 1 broad sweep, slice 4 part 4C (desktop book module: data and save side)

## Run record

| Item | Value |
|---|---|
| Stage | Stage 1, broad sweep |
| Slice | SWEEP_4C (slice 4, part 4C: cli, desktop, xtask; this part is the desktop book module, data and save side) |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in my own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | "Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result." |

## Files inspected

Read in full (every file in `/tmp/audit_work/slices/SWEEP_4C.txt`, in list order):

- `desktop/src/book.rs` (1146 lines)
- `desktop/src/book/assets.rs` (309 lines, including its `#[cfg(test)] mod tests`)
- `desktop/src/book/assets/panel.rs` (240 lines)
- `desktop/src/book/assets/read.ps1` (34 lines; read as text only, never run)
- `desktop/src/book/library.rs` (500 lines)
- `desktop/src/book/native.rs` (616 lines)
- `desktop/src/book/native/history.rs` (229 lines)
- `desktop/src/book/native/ownership.rs` (188 lines)
- `desktop/src/book/navigation.rs` (289 lines)
- `desktop/src/book/overflow.rs` (350 lines)
- `desktop/src/book/pages.rs` (394 lines)
- `desktop/src/book/studio.rs` (589 lines)
- `desktop/src/book/threads.rs` (501 lines)
- `desktop/src/book/tideline-links.json` (140 lines)
- `desktop/src/book/verification.rs` (333 lines)
- `desktop/src/book/workspace.rs` (800 lines)
- `desktop/src/book/workspace/search.rs` (358 lines)
- `desktop/src/book/workspace/search/catalog.rs` (236 lines)

Read in part: none.

Assigned but not read: none.

Other files opened for reference (not swept):

- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_4C.txt`
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` lines 26-60 (section 2, taxonomy)
- `docs/BUILD_GUIDE.md` lines 746-815 (sections 19 and 20)
- `docs/CODE_STANDARD.md` lines 89-192 (sections 4 to 9); heading list only for the rest
- `maps/ARCHITECTURE.md`: only a `grep` for the verity-c11 row (line 38)
- `desktop/Cargo.toml` (in full; confirms no `[lints]` table)
- `desktop/src/book/overflow/comparison.rs` (in full; the test that uses `fill_chain`)
- `desktop/src/book/transform.rs` lines 94-108 and 250-279 (`valid_item`, `selected_picture`, `single_art`, `single_text`)
- `desktop/src/main.rs` lines 170-194 (how `check_issue` is reached)
- `grep` only (no reading beyond matched lines) over `desktop/src/book/fields.rs`, `desktop/src/book/docks*`, `desktop/src/book/tests.rs`, `desktop/src/book/regression.rs`, `desktop/src/book/regression/*`, `desktop/src/book/native/linked.rs`, and `crates/record/src` for usages and test coverage, as cited in findings.

`desktop/tideline.json` was not opened or parsed. No `.ps1` file was run.

## Findings

### A1 Silent fallbacks and swallowed errors

### SWEEP_4C-01 Canvas silently paints stored text when a generated field fails
- **Category:** A1
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/book.rs:L984-L985` (`paint_page`)
- **What the code does:** For a non-active (or linked, templated, inline-linked) frame on the canvas, `paint_page` calls `book.field(i).unwrap_or_else(|_| book.editing_link(&book.doc.stories[i]))` (L984-985). `editing_link` itself is `self.project_inline(t, true).ok().flatten()` (`threads.rs:L158-L160`), so a second error is also dropped, and a `None` makes the `draw` closure fall back to `book.editors[i]` or `e` (L989-999), i.e. the frame's stored text.
- **Why it is a fault / suboptimal:** `field(i)` fails for real, named reasons: a shared link whose source is missing (`library.rs:L155`), generated text that oversets ("... in generated text on page N", `navigation.rs:L145-L151`), contents that cannot be partitioned (`threads.rs:L274-L277`, `L321`, `L360-L362`). On the canvas every one of these is discarded and the stale stored text is drawn as if it were the resolved value, with no message. The same `field(i)?` is treated as a hard refusal by `export_pages` (`studio.rs:L63-L71`) and by `paint_page` when `published` (L973-974), so the canvas and the export disagree about whether the page is valid. Code standard section 5 ("A function returns a value or an error. It does not log and carry on") is against this shape. Sibling instances of the same habit on the canvas path: `book.rs:L972` (`live_inline(i, e).unwrap_or_default()`) and `library.rs:L135` (`self.projection(i).unwrap_or_default()` inside `styled_live`, which then reaches `book.rs:L969-L970`).
- **Human-idiomatic alternative:** Return the field error from the paint path (or record it once on the book, like `overflow_error`) and draw an explicit "unresolved" state for that frame, so the canvas shows the same refusal that export would raise.
- **Verification hint:** Make a shared-link copy whose source story is removed, or a contents frame whose heading is empty, so `field(i)` returns `Err`; observe that `paint_page` with `published == false` returns `Ok(())` and draws the stored paragraphs, while `export_pages` returns the error.

### SWEEP_4C-02 Results and refusals discarded in UI handlers
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/assets.rs:L155` (`Book::caption`); `desktop/src/book/studio.rs:L420-L426` (`App::apply_swatch`); `desktop/src/book/navigation.rs:L175-L176` (`Book::link_at`); `desktop/src/book/library.rs:L374` (`entry`); `desktop/src/book/threads.rs:L42-L45` (`Book::location`)
- **What the code does:** `caption` drops the rotated-caption result with `let _ = transform::rotate_text(...)`. `apply_swatch` tests `b.check_object(i, ObjectAction::Fill).is_ok()` and, when the refusal fires with an object selected, neither branch runs, so the click does nothing and the refusal text is lost. `link_at` turns a `field(i)` or `show_slot` error into `None` with `.ok()??` / `.ok()?`. `entry` maps a `kind` error to `""` with `unwrap_or_default()`. `location` maps a missing heading position to slot 0 with `unwrap_or(0)`.
- **Why it is a fault / suboptimal:** Each one turns a named error into "nothing happened" or a default. `let _ =` on a result is forbidden by code standard section 6. The swatch case swallows a designed refusal, so the user gets no reason. The `kind` case makes a non-"Text" default, which offers the "Place linked copy" row (L375-377) for an item whose kind could not be determined. Bounded: display or click effects only, no stored data changed.
- **Human-idiomatic alternative:** Propagate the error (`?`) or surface the refusal in `bar.report`/`bar.message`; for `location`, return `Option` and let callers skip an unplaced heading.
- **Verification hint:** Select an object whose `check_object(_, Fill)` refuses and click a swatch: `apply_swatch` returns `Ok(())` with no change and no message.

### SWEEP_4C-03 `rank` reports page 1 for any page outside the reading order
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/overflow.rs:L42-L47` (`Book::rank`, `Book::number`)
- **What the code does:** `rank` is `self.order.iter().position(|&p| p == page).unwrap_or(0)` and `number` adds one. A page that is not in `order` (a removed page, or a hidden automatic page) is therefore ranked 0 and numbered 1.
- **Why it is a fault / suboptimal:** The default is indistinguishable from the real first page. `number` feeds folio text (`navigation.rs:L111-L115`, `Kind::Folio` has no `order.contains` guard, unlike `Kind::Number` at L109), the window title (`book.rs:L596-L601`), error text (`library.rs:L168-L175`, `navigation.rs:L145-L151`) and the "Editing page N" bar text (`workspace.rs:L301-L304`). `collect_pages` compares ranks (`overflow.rs:L242`), where every out-of-order page ties with the first. Inferred: no stored data is changed by this; it is a wrong value shown.
- **Human-idiomatic alternative:** Return `Option<usize>` from `rank` and make each caller decide (a dash, a refusal, or a skip), as `Kind::Number` already does.
- **Verification hint:** Delete a page that holds a folio-template frame and call `template` on that frame: it renders folio "01".

### SWEEP_4C-04 Missing fragment floor in a journal file silently becomes 0
- **Category:** A1
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/native.rs:L450-L458` (`unpack`)
- **What the code does:** For each story row, `parts.remove(&format!("floor/{base}"))` is optional and `.unwrap_or(0)` supplies 0 when it is absent; the value later goes to `e.reserve_fragments(self.floor)` (`native.rs:L224-L227`). The same function refuses any leftover part as "Unknown publication records" (L465-467), and `parts` always writes a floor for every story (L402-408).
- **Why it is a fault / suboptimal:** The reader is strict about extra records but silent about a missing one that the writer always produces, so a truncated or damaged journal loses its fragment reservation without notice. Inferred (the editor side was not read): a floor of 0 permits fragment identities to be handed out again from the bottom of the story's range. This may be an intended allowance for older journals (`History.floor` also has `#[serde(default)]`, L194-195); if so, it is undocumented in these files.
- **Human-idiomatic alternative:** Either refuse a story with no floor record, or name the compatibility case (a file version that predates floors) and accept 0 only for it.
- **Verification hint:** Remove one `floor/<base>` part from a saved journal's `Parts` and call `native::unpack`: it succeeds with `floor == 0`.

### A2 Redundant defensive checks

### SWEEP_4C-05 Checks for cases that cannot occur, one of which would panic if reached
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/verification.rs:L322-L333` (`check_page`); `desktop/src/book/navigation.rs:L46-L48` (`Book::section`); `desktop/src/book/native.rs:L517-L523` (`encode_stack`)
- **What the code does:** `check_page` branches on `page < b.doc.pages.len()` and otherwise calls `paint_page(b, e, ..., (page, None, true))`. `section` returns `"Contents"` for `page >= self.doc.pages.len()`. `encode_stack` computes `.max().unwrap_or(8).max(8)`.
- **Why it is a fault / suboptimal:** `check_page` receives `b.order[page]` (L18), and `order` entries are always indices into `doc.pages` (`pages::validate`, `pages.rs:L46-L53`; `arrange_pages` only adds enumerated page indices, `overflow.rs:L259`), so the else branch is dead; if it were reached, `paint_page` would panic at `book.doc.pages[number]` (`book.rs:L908`). The `section` guard is the same impossible case. `unwrap_or(8)` is redundant with the following `.max(8)`. Code standard section 9: no defensive check for something already ruled out.
- **Human-idiomatic alternative:** Remove the dead branches, or make the invariant a type (an index into `pages`) so it is checked once.
- **Verification hint:** Search for any producer of `order` entries not bounded by `doc.pages.len()`; none exists in `pages.rs`/`overflow.rs`.

### A3 Additive patching over reshaping

### SWEEP_4C-06 Text-frame paint mode chosen by a stack of compound boolean predicates
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book.rs:L960-L999` (`paint_page`)
- **What the code does:** `live` is a seven-term conjunction (L960-968); `generated` is a four-arm `if`/`else if` chain over `live`, `styled_instance`, `published`, and a nested disjunction of `shared_link`, `role`, `has_inline`, `value` combined with another disjunction of `transform.enabled`, `i != book.active`, `interaction.is_none()`, `content_copy()` (L969-988); then `draw` matches on `(generated.or(editors[i]), interaction)` with a `live` guard (L989-999). `link_at` repeats a parallel role test (`navigation.rs:L165-L174`).
- **Why it is a fault / suboptimal:** Each special case (styled copy, inline link, template, contents) was added as another term. The real question, "which projection of this story is shown", is answered implicitly by term order, and the same predicate is restated in `link_at`, so a new frame kind must be added in two places in matching order.
- **Human-idiomatic alternative:** One function on `Book` that returns an enum (`Live`, `Generated`, `Stored`) for a story, used by both painting and hit testing.
- **Verification hint:** Compare the role sets in `book.rs:L965-L968` and `navigation.rs:L165-L174`; they differ (Contents/Continue present only in the latter), so any shared rule is held in two places.

### A4 Awkward loops and state flags

### SWEEP_4C-07 Manual found flag and a `usize::MAX` sentinel
- **Category:** A4
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/verification.rs:L309-L320` (`adjust_gap`); `desktop/src/book/pages.rs:L318-L321` with `L140-L144` (`change`, `App::page_action`)
- **What the code does:** `adjust_gap` sets `let mut found = false`, flips it and `break`s inside a `for`, then returns `Ok(found)`. `change` returns `usize::MAX` for `Action::Delete`; `page_action` relies on `b.order.contains(&next)` being false for that value to choose a fallback focus.
- **Why it is a fault / suboptimal:** The flag can be an early `return Ok(true)`. The sentinel encodes "no page" as a magic index that every consumer must know never to index with.
- **Human-idiomatic alternative:** Early return in the loop; `change` returns `Option<usize>`.
- **Verification hint:** `next` is only used at `pages.rs:L140` and `L147` (the latter only for `Add`/`Duplicate`).

### A5 Re-invented helpers and copy-pasted blocks

### SWEEP_4C-08 The "See page " label and its length 9 are spelled out in five places
- **Category:** A5
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/threads.rs:L118`, `L150`, `L232`, `L254`, `L380-L383` (`inline_at`, `replacements`, `App::insert_link`, `locate`)
- **What the code does:** `insert_link` builds `format!("See page {}", ...)` (L232) and stores `digits: label.len() - 9` (L254); `locate` checks `text.starts_with("See page ")` and `as_bytes()[9..]` (L380-383); `inline_at` and `replacements` use `+ 9` (L118, L150).
- **Why it is a fault / suboptimal:** The prefix and its byte length are one fact held in five literals. Changing the label wording (or translating it) without updating every `9` silently breaks link location, and saved `Inline.offset`/`digits` (serialized, L6-15) depend on the prefix. Marked Published because the prefix is part of what a saved inline link expects to find in the text.
- **Human-idiomatic alternative:** One named constant for the prefix and use its `.len()` everywhere.
- **Verification hint:** `grep -n '9' desktop/src/book/threads.rs` around the cited lines.

### SWEEP_4C-09 Pixel-to-PNG conversion block copied four times
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/studio.rs:L83-L93` (`export_pages`); `desktop/src/book/verification.rs:L19-L29` (`check_issue`), `L78-L88` (`capture_screen`), `L284-L294` (`exercise`)
- **What the code does:** Each site converts a `&[u32]` buffer with `flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])` and calls `image::save_buffer(..., ColorType::Rgb8)`.
- **Why it is a fault / suboptimal:** Four copies of the same pixel-format rule; a change to the buffer layout (for example adding alpha) must be made four times.
- **Human-idiomatic alternative:** One `save_png(path, &[u32], w, h) -> R<()>` helper.
- **Verification hint:** Compare the four blocks; they differ only in path and dimensions.

### SWEEP_4C-10 Full `Page` struct literal repeated for every new page
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/native.rs:L524-L535` (`encode_stack`); `desktop/src/book/overflow.rs:L119-L133` (`Book::append`); `desktop/src/book/pages.rs:L219-L230` (`blank`)
- **What the code does:** Each site writes out all ten `Page` fields, most as `Default::default()`/`None`.
- **Why it is a fault / suboptimal:** Adding a `Page` field (the struct has grown to ten, most `#[serde(default)]`, `book.rs:L75-L94`) needs three edits; the compiler catches omissions, but the copies drift in their non-default choices (paper `0` vs `0xfff8e9`).
- **Human-idiomatic alternative:** One constructor taking the fields that vary (id, name, paper, fields).
- **Verification hint:** Count `shared: Default::default()` in the three files.

### A6 Narrating comments and premature ceremony

### SWEEP_4C-11 Pass-through wrappers, two used only by tests and the self-check
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book.rs:L410-L415` (`import`, `import_named`), `L464-L472` (`render_page`); `desktop/src/book/threads.rs:L129-L131` (`inline_field`); `desktop/src/book/navigation.rs:L190-L192` (`jump_heading`)
- **What the code does:** `import` calls `import_named(data, "Embedded image")`, which calls `import_photo(data, Photo::new(name))`. `render_page` calls `paint_page(...)?; Ok(())`. `inline_field` is `self.project_inline(t, false)`. `jump_heading` is `self.jump_dest(Dest(i, None))`.
- **Why it is a fault / suboptimal:** Code standard section 9: "No wrapper that only passes its arguments on." Search: `grep -rn "\.import(\|import_named(" desktop/src` finds production callers only in `verification.rs:233` (`import`); `import_named` is called only from `regression.rs:2992`, `2997`, `3115`. The real UI path is `import_reply` -> `import_photo` (`assets.rs:L118`), so tests exercise a wrapper the UI does not use.
- **Human-idiomatic alternative:** Call `import_photo`/`paint_page`/`project_inline`/`jump_dest` directly.
- **Verification hint:** The search above.

### D17 Implementation-mirroring and tautological tests

**None found.** Inspected: `desktop/src/book/assets.rs:L273-L309` (`assets_caption_sources`; its ppi expectations 300 and 150 follow from the inputs and can fail), and, for reference, `desktop/src/book/overflow/comparison.rs` (compares `proposal`/`fill_shared` with the test-only `fill_chain` oracle, `overflow.rs:L307-L323`; an oracle computed apart is allowed by build guide X7).

### D18 Happy-path-only coverage

### SWEEP_4C-12 Legacy sealed-file load and overwrite refusals have no test
- **Category:** D18
- **Severity:** Medium
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book.rs:L824-L840` (`file_body`) and `L609-L622` (`Book::check_legacy`, called at `L325-L327` from `write`)
- **What the code does:** `file_body` accepts `Verity-C11-2\n` / `Verity-C11-1\n` files with a 32-byte seal, refusing "Choose a C11 magazine file", "Damaged publication. Try the backup." and "Mismatched file version". `check_legacy` refuses to overwrite a legacy file that changed on disk ("File changed on disk. Use Save as."). These are the only load and save guards for files opened in the older format (`journal == false`).
- **Why it is a fault / suboptimal:** Search `grep -rln "Verity-C11\|OLD_MAGIC\|check_legacy\|file_body" desktop crates xtask` returns only `desktop/src/book.rs` (and `crates/record/src/publication_session.rs`, which defines the newer `Verity-C11-3` magic); `grep -rn "MAGIC\|VPUB\|\^= " ` over `book/tests.rs`, `book/regression.rs`, `book/regression/*` and `book/native/linked.rs` finds no test that builds a sealed legacy file. The corruption check in `verification.rs:L296-L301` and `regression.rs:614` act on files written by the current journal path. So the seal check, the version-mismatch refusal, and the refusal that protects a changed legacy file from being overwritten are not exercised; a regression there loses or overwrites user data without a failing test (build guide X6).
- **Human-idiomatic alternative:** One case-list test that writes a sealed legacy file and checks: good file loads; flipped body byte gives "Damaged publication"; magic/body version mismatch refuses; save to the same path after the file changed on disk refuses and leaves the disk bytes unchanged.
- **Verification hint:** Re-run the two searches above; confirm no test constructs bytes starting with `MAGIC`/`OLD_MAGIC` followed by a 32-byte fingerprint.

### D19 Orphaned private code and convention drift

### SWEEP_4C-13 Two patterns for "the book is open" in `App` handlers
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/assets.rs:L206` vs `L216` (`App::asset_action`); `desktop/src/book/library.rs:L395`, `L421`, `L430` vs `L401`; `desktop/src/book/threads.rs:L186`, `L203`, `L226`, `L235`; `desktop/src/book/workspace/search.rs:L191` vs `L130`; 4 more at `studio.rs:L210`, `L213`, `pages.rs:L151`, `workspace.rs:L794`; further `unwrap` sites in `verification.rs` (self-check code, not counted)
- **What the code does:** Some handlers write `self.book.as_mut().ok_or("Open a publication")?` (5 sites in the slice); others write `self.book.as_mut().unwrap()` or `as_ref().unwrap()` (13 sites outside `verification.rs`), sometimes in the same function (`asset_action` uses `unwrap` at L206 and `ok_or` at L216).
- **Why it is a fault / suboptimal:** By reading, the `unwrap` sites appear to be reached only after a caller has already checked (`execute`, `workspace.rs:L415`), so no panic was shown. But the invariant lives in the caller, and `desktop` has no lint against `unwrap`; a new entry point (a shortcut, a palette row) that skips `execute` would panic instead of refusing.
- **Human-idiomatic alternative:** Pass `&mut Book` into these handlers from the one place that resolves it, or use one helper that returns the refusal.
- **Verification hint:** `grep -n "book\.as_\(mut\|ref\)()\.unwrap()" desktop/src/book/*.rs desktop/src/book/workspace/*.rs`.

### SWEEP_4C-14 Self-check harness with `assert!` and hidden flags inside the shipped binary
- **Category:** D19
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/verification.rs:L32-L58`, `L62-L64`, `L90-L307` (`App::check_issue`, `App::exercise`)
- **What the code does:** `check_issue` (reached from `--check=<dir>`, `main.rs:L183-L184`) reads `std::env::args()` itself for `--continue` and `--exercise`, then runs scripted edits with `assert!`/`assert_eq!` (for example L36, L38, L48, L50, L57, L146, L148) and hard-coded screen coordinates (L132-135, L167, L191-194, "original 188-pixel chrome coordinate system", L94), and finally writes a fixed success sentence to `checks.txt` (L302-305).
- **Why it is a fault / suboptimal:** A test program lives in a source module (code standard section 7: tests live in the crate's test program), failure is a panic rather than an error value, and two command-line options are parsed outside the argument handling in `main.rs`, so they are invisible to anyone reading that parse. Marked Published because `--check=`, `--continue` and `--exercise` are command-line options.
- **Human-idiomatic alternative:** Move the scripted exercise into the test program; if a shipped self-check is wanted, parse its options in `main.rs` and return errors instead of asserting.
- **Verification hint:** `grep -n "env::args" desktop/src/book/verification.rs desktop/src/main.rs`.

## Incidental observations outside my categories

- `desktop/src/book/threads.rs:64` indexes `levels[&t.id][&serial]`; `positions` is refreshed only when text changes (`book.rs:259-261`), while art history can restore `Page.levels` (pages captured at `book.rs:284-285`), so a stale position could panic here (B8; inferred, not traced through `art.rs`).
- `desktop/src/book/native/history.rs:168` `self.1[id]` panics on save if an archived page has no owner entry (C13/C15; inferred reachable only via a page absent from every docket order).
- `desktop/src/book/pages.rs:344` and `desktop/src/book/threads.rs:310` classify editor errors by `contains("Overflow")` on the message text (B12).
- `desktop/src/book/threads.rs:298-315` `capacity` does a full `Editor::restore` per binary-search probe, called per chain frame from `flow` on each repagination (B11).
- `desktop/src/book/native.rs:511-543` `encode_stack` builds a whole `Document` (via `build`/`foundation`) per undo step on every save (B11).
- `desktop/src/book/assets.rs:70-75` hard-codes asset keys `"0"`, `"1"`, `"2"` to sample-issue picture names (C15).
- `desktop/src/main.rs:501` `if let Ok(proxy) = b.proxy(...)` drops the "Use Ctrl-drag for single paragraph titles" refusal (outside my slice; A1 shape).
- `desktop/src/book/threads.rs:322` `usize::from(n - 1)` on a `u8` heading level underflows if a level 0 is ever stored; I did not verify that `fields::validate` excludes 0 (C15).

## Instructions found in files (not followed)

None. `desktop/src/book/assets/read.ps1` is a PowerShell script embedded by `book.rs:565`; it was read as text and not run. It contains no instruction addressed to a reader.

## What I could not check by reading

- Behaviour of `Editor` methods called from these files (`snapshot`, `restore_bound`, `reserve_fragments`, `export_steps`, `mark_slot`, `source_hit`), which live outside the slice; claims that depend on them are marked inferred.
- Whether a field failure on the canvas is surfaced somewhere else (for example a bar message set by another module) in a way that would soften SWEEP_4C-01; I searched only the files in my slice and the cited lines.
- Whether older journal files without `floor/` records exist in the wild (SWEEP_4C-04).
- Test coverage beyond the `grep` searches stated; I did not read `tests.rs`, `regression.rs` or `native/linked.rs`.
- Nothing was compiled, run or tested.

## Counts

By severity: High 0; Medium 2; Low 12. Total 14.

By category: A1 4 (01 Medium, 02, 03, 04 Low); A2 1; A3 1; A4 1; A5 3; A6 1; D17 0; D18 1 (Medium); D19 2.

---

<!-- part SWEEP_4D begins, unchanged -->

# SWEEP_4D: Stage 1 broad sweep, slice 4 part 4D (desktop book module, interaction side)

## Run record

| Item | Value |
|---|---|
| Stage | 1 (broad sweep, clarity-reader posture) |
| Slice | SWEEP_4D: `desktop/src/book/` art, docks, fields, form, insert, object, scroll, transform (non-test); `form.ps1` and `insert/editor.ps1` read as text only |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in my system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result. |

## Files inspected

Read in full (all 26 files in `/tmp/audit_work/slices/SWEEP_4D.txt`, in list order):

- `desktop/src/book/art.rs`
- `desktop/src/book/art/growth.rs`
- `desktop/src/book/art/movement.rs`
- `desktop/src/book/docks.rs`
- `desktop/src/book/docks/input.rs`
- `desktop/src/book/docks/paint.rs`
- `desktop/src/book/docks/rows.rs`
- `desktop/src/book/docks/sheets.rs`
- `desktop/src/book/fields.rs`
- `desktop/src/book/form.ps1` (read as text; not run)
- `desktop/src/book/form.rs`
- `desktop/src/book/insert.rs`
- `desktop/src/book/insert/commands.rs`
- `desktop/src/book/insert/dialog.rs`
- `desktop/src/book/insert/editor.ps1` (read as text; not run)
- `desktop/src/book/insert/formula.rs`
- `desktop/src/book/insert/trial.rs`
- `desktop/src/book/insert/typeset.rs`
- `desktop/src/book/object.rs`
- `desktop/src/book/scroll.rs`
- `desktop/src/book/transform.rs`
- `desktop/src/book/transform/context.rs`
- `desktop/src/book/transform/marquee.rs`
- `desktop/src/book/transform/render.rs`
- `desktop/src/book/transform/rotate.rs`
- `desktop/src/book/transform/ui.rs`

Read in part: none.

Assigned but not read: none.

Other files opened for reference:

- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_4D.txt` (in full)
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (in full)
- `docs/CODE_STANDARD.md` lines 89-192 (sections 4 to 9)
- `docs/BUILD_GUIDE.md` lines 746-815 (sections 19 and 20); a search for "desktop" found only line 24, so no desktop-specific section was read
- `maps/ARCHITECTURE.md`, `desktop/Cargo.toml` (in full)
- `desktop/src/book/insert/tests.rs` lines 1-34, plus a `grep` of its function names (to judge formula coverage)
- `desktop/src/book/docks/tests.rs` (`grep` of function names only)
- `desktop/src/book/workspace.rs` lines 19-59 (the `Do` enum, via grep), 411-431 (`execute` dispatch)
- `desktop/src/book.rs` lines 300-318 (`write`, to confirm artwork history is saved) and 1134-1146 (`cancel_drag`, via grep)
- Usage `grep`s across `/tmp/audit_snapshot.pmcLC4` (listed under D19)

`desktop/tideline.json` was not opened.

## Findings

### A1 Silent fallbacks and swallowed errors

### [SWEEP_4D-01] A drag that leaves the page silently snaps back to the original and the release is discarded
- **Category:** A1
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/book/transform/ui.rs:L248-L249` (`App::transform_event`, `Event::CursorMoved` arm); same pattern at `desktop/src/book/transform/ui.rs:L460-L464` (`App::drag_key`)
- **What the code does:** On each pointer move during a move, resize or rotate drag, `d.trial = candidate(&d.origin, drag_op(d, self.view, p)).unwrap_or_else(|_| d.origin.clone());` replaces any error from `candidate` (for example "Frame must fit the page. Minimum text size is 48 x 28." returned by `valid` at `transform.rs:L132` through `valid_item` at `L177`) with the untouched origin. On release, `ui.rs:L256-L257` commits `d.trial`, and `commit_transform` (`transform.rs:L296-L301`) returns `Ok(())` with no change because the page and frame list are unchanged.
- **Why it is a fault / suboptimal:** The error is dropped twice: while dragging, the selection jumps back to where it started (not to the last valid position), and on release the gesture is silently thrown away with no message. A user who drags an object one pixel past the page edge sees it return to its start and is never told why. The fallback changes what is shown and what is decided.
- **Human-idiomatic alternative:** Keep the last valid trial (only replace `trial` on `Ok`), and keep the last error in the session so the hint bar can show it; or clamp the edit to the page before validating.
- **Verification hint:** Select an object at x=500, w=100, start a move drag (kind 0) and move the pointer +50 page units: `candidate` returns `Err` (x+w > 640), `d.trial == d.origin`, and on left release `commit_transform` leaves `doc.pages[page]` and `art.stacks` unchanged with no error returned.

### [SWEEP_4D-02] An unknown saved chart style is drawn as a point chart without a refusal
- **Category:** A1
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/insert/typeset.rs:L226-L245` (`chart`); `desktop/src/book/insert.rs:L89-L121` (`Model::check`)
- **What the code does:** `chart` draws lines only when `m.chart == "Line"` and bars only when `m.chart == "Bar"`; every other value falls to the `else` arm and draws circles. `Model::check` validates widths, rows, colour, size, padding and merges but never `chart`, while `markup` refuses an unknown `kind` with "Unknown insert" (`typeset.rs:L189`).
- **Why it is a fault / suboptimal:** `Model` is serialized into the saved page objects, so a misspelled or future chart value (anything other than "Bar", "Line", "Points") is silently rendered as points instead of being refused like an unknown kind. The two string-typed fields are treated inconsistently.
- **Human-idiomatic alternative:** Validate `chart` in `Model::check` against the three names the dialog offers (`editor.ps1:L182`), or parse it into an enum at load. Because the field is saved, changing its representation needs a compatibility ruling.
- **Verification hint:** Build `Model::new("Graph")`, set `chart = "Pie"`; `typeset::compose` returns `Ok` and the markup contains `circle(` and no `rect(`.

### [SWEEP_4D-03] A paragraph cross-reference with no paragraph silently becomes "remove field"
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/fields.rs:L199-L214` (`Book::binding`), consumed at `desktop/src/book/fields.rs:L270-L280` (`App::assign`)
- **What the code does:** For `Action::Paragraph(d, title)`, `binding` does `t.paragraphs[d.1?]`, so a `Dest` whose paragraph is `None` returns `None`. `assign` treats `None` as "Restore template defaults" and runs `fields.remove(&key)`.
- **Why it is a fault / suboptimal:** `None` means both "default" and "missing paragraph". Today `field_commands` only offers paragraph targets with `d.1.is_some()` (`fields.rs:L158`), so this is latent; a new caller that builds `Action::Paragraph` from a heading `Dest` would delete the user's field instead of failing.
- **Human-idiomatic alternative:** Return `R<Option<Role>>` from `binding` and turn a missing paragraph into an error, keeping `None` only for `Action::Default`.
- **Verification hint:** Call `assign(Action::Paragraph(Dest(j, None), false))` on a frame with an existing field: the field is removed and `Ok(())` is returned.

### A2 Redundant defensive checks

### [SWEEP_4D-04] Checks repeated where the earlier line already settles them
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/transform/rotate.rs:L59-L65` (`App::rotation_key`); `desktop/src/book/transform.rs:L59-L64` (`angle`)
- **What the code does:** `rotation_key` returns early when Enter is pressed and `angle_value(s)` fails, then in the Enter arm calls `angle_value(s)?` again. `angle` returns 0 when `p.angles.is_empty()` before `p.angles.get(..).copied().unwrap_or_default()`, which already yields 0 for an empty map.
- **Why it is a fault / suboptimal:** Two paths decide the same thing; the second `?` in `rotation_key` can never fire, and the empty-map branch adds nothing.
- **Human-idiomatic alternative:** In `rotation_key`, match on `angle_value(s)` once in the Enter arm. In `angle`, keep only the `get`.
- **Verification hint:** Confirm by reading that `s` is not changed between `rotate.rs:L59` and `L65`, and that `BTreeMap::get` on an empty map returns `None`.

### [SWEEP_4D-05] Unreachable wildcard in the layout command handler returns success without saving
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/docks/input.rs:L58-L82` (`Workspace::change`, arm `_ => return Ok(())` at L78)
- **What the code does:** `change` handles `Preset`, `Lock`, `SaveLayout`, `Reset` and `Show`; every other `Do` returns `Ok(())`. The only route in, `change_layout`, is dispatched from `workspace.rs:L429` for exactly those five variants.
- **Why it is a fault / suboptimal:** The arm cannot be reached today, and if a new layout command is routed here without an arm it is silently accepted and never saved, with the status bar still reporting success.
- **Human-idiomatic alternative:** Give `change` its own small enum of layout commands (or return an error from the fallback arm) so a missing arm is a compile error or a visible refusal.
- **Verification hint:** `grep -n "change_layout" desktop/src` shows the single dispatch at `workspace.rs:L429-L430`.

### A3 Additive patching over reshaping

### [SWEEP_4D-06] Artwork undo dispatches on several optional step fields with a negative catch-all
- **Category:** A3
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `desktop/src/book/art.rs:L153-L172` (`Book::object_history`), over `Step` at `desktop/src/book/art.rs:L5-L20`
- **What the code does:** `object_history` chooses behaviour with `if let Some(insert) … else if let Some(movement) … else if let Some(growth)`, then later `if let Some(changes) = &step.frames … else if step.growth.is_none() && step.movement.is_none() && step.insert.is_none() { move_anchors(..) }`. That each step has at most one kind is enforced in three separate check functions (`growth.rs:L11-L18`, `movement.rs:L79-L81`, `art.rs:L109`).
- **Why it is a fault / suboptimal:** Each new step kind was added as another `Option` plus another arm, and the default path is expressed as "none of the three", which must be updated in step with every new kind. `Step` is written into the saved file (`art.rs:L38-L43`, called from `book.rs:L310`), so the shape is published.
- **Human-idiomatic alternative:** A step-kind enum (artwork, frames, growth, insert, movement) matched once. Because `Step` is saved, this needs a compatibility ruling.
- **Verification hint:** Check that `art.rs:L171` must be edited whenever a new optional kind is added to `Step`, and that `Movement::check` does not itself reject `insert`.

### A4 Awkward loops and state flags

### [SWEEP_4D-07] Counter flags and index counters where an iterator says it directly
- **Category:** A4
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/docks/rows.rs:L85-L112` (`Book::output_rows`); `desktop/src/book/docks/sheets.rs:L20-L38` (`buttons`)
- **What the code does:** `output_rows` builds a `Vec<bool>` in a `for i in 0..len` loop, walks it again with `enumerate().filter`, and keeps `let mut count = 0` only to test `count == 0` afterwards. `buttons` maps over `Action::BUTTONS` while incrementing `let mut i = 0` to index a parallel array of geometry.
- **Why it is a fault / suboptimal:** Two passes and a flag for what one loop and `rows.len()` comparison would show; a hidden mutable counter inside `map` couples two arrays by position.
- **Human-idiomatic alternative:** One loop that pushes overset rows and remembers whether any were pushed (or compares row counts); `zip` the geometry array with `Action::BUTTONS`.
- **Verification hint:** Read both blocks; `count` is only read at `rows.rs:L110`, and `i` only indexes the literal array at `sheets.rs:L25`.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_4D-08] Window-to-canvas pointer conversion copied into every event handler
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/docks/input.rs:L161-L164`; `desktop/src/book/docks/sheets.rs:L107-L110`; `desktop/src/book/transform/context.rs:L209-L212`; `desktop/src/book/transform/marquee.rs:L160-L163`; `desktop/src/book/transform/rotate.rs:L115-L118`; plus `desktop/src/book/transform/ui.rs:L243-L246` (6 in this slice; 2 more outside it at `desktop/src/book/workspace/search.rs:L239` and `desktop/src/book.rs:L718`)
- **What the code does:** Each handler writes `(position.x as i64, position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT))` inline.
- **Why it is a fault / suboptimal:** The offset of the canvas below the bar is a single rule copied eight times; a change to the bar layout (for example the `FOOT` term already used in `rotate.rs:L86`) must be found and repeated everywhere.
- **Human-idiomatic alternative:** One named function that turns a window position into a canvas point.
- **Verification hint:** `grep -rn "position.y as i64 - i64::from(bar::MAGAZINE_HEIGHT)" desktop/src` returns 8 lines.

### [SWEEP_4D-09] Angle text parsing duplicated with different messages
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/transform/rotate.rs:L48-L54` (`angle_value`); `desktop/src/book/transform/ui.rs:L290-L296` (`App::finish_transform_field`)
- **What the code does:** Both parse `f64`, reject non-finite values and `abs() > 3600.`, multiply by 10 for an angle and round. The errors read "Enter an angle"/"Angle outside range" in one and "Enter a number"/"Value outside transform range" in the other.
- **Why it is a fault / suboptimal:** The same angle field (the dialog edits "the same angle field as the inspector", per `rotate.rs:L1`) is validated by two copies that can drift in range or rounding.
- **Human-idiomatic alternative:** `finish_transform_field` calls `angle_value` for field 4.
- **Verification hint:** Compare the two blocks; both accept the same strings for field 4 today.

### [SWEEP_4D-10] Rotate dialog hit areas repeat the drawing coordinates as literals
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/transform/rotate.rs:L3` (`BUTTONS`), `L33` (field pad), against `L88`, `L91`, `L103` (`App::rotation_click`)
- **What the code does:** `draw_rotation` paints buttons from `BUTTONS` and the field at `[x+22, y+78, x+190, y+118]`; `rotation_click` tests `(166..201)`, `(265..350)`, `(78..118)`, `(22..190)`, `(170..255)` written out again.
- **Why it is a fault / suboptimal:** Moving a button in `BUTTONS` changes what is drawn but not what is clicked.
- **Human-idiomatic alternative:** Hit-test from the same `BUTTONS` table and a named field rectangle.
- **Verification hint:** The `(265..350)` and `(170..255)` literals equal `BUTTONS[1]` and `BUTTONS[0]` x ranges.

### A6 Narrating comments and premature ceremony

**None found.** Body comments in the slice state reasons (for example `insert.rs:L148`, `rows.rs:L260`, `movement.rs:L91-L92`, `form.ps1:L22`); none was found that restates the next line or is false. Files inspected for A6: all 26 listed above.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_4D-11] The rotated-alignment test uses the code under test as its oracle
- **Category:** D17
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/book/transform.rs:L444-L465` (`studio_transform_six_alignment_targets_and_rotated_edges`)
- **What the code does:** The test aligns a 90-degree-rotated item and an unrotated item, then asserts `edge(envelope(it)) == edge(g)` where `g = visual(&pair)`, and for one item `edge(envelope(&single[0])) == edge([0, 0, 640, 840])`. Both the expected group edge (`visual` → `envelope` → `extent`) and the observed edge use `envelope`/`extent` (`transform.rs:L81-L93`), the same functions `transform` uses at `L204-L208`.
- **Why it is a fault / suboptimal:** If `extent` ignored rotation (returned `rect` for every angle), both sides would change together and every assertion would still pass, so the test cannot catch a fault in the rotated edges its name claims to prove. A `grep` for `extent(`, `envelope(` and `valid_item(` across `desktop/src` finds no other test that checks a rotated envelope against a fixed value.
- **Human-idiomatic alternative:** Assert fixed expected rectangles: for `[75, 180, 130, 90]` at 90 degrees, the envelope is `[95, 160, 90, 130]`, so "Align left" to the page must give `rect[0] == -20`; compute such values by hand once (BUILD_GUIDE X7) rather than through `extent`.
- **Verification hint:** Plant the fault `fn extent(rect: Rect, _: i32) -> Rect { rect }` and check by reading that each assertion at `L460` and `L462` still holds.

### D18 Happy-path-only coverage

### [SWEEP_4D-12] Formula functions other than SUM and plain arithmetic have no value test
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/book/insert/formula.rs:L97-L121` (`Parser::range`), `L172-L192` (`compute`, `^` with negative exponent), `L213-L228` (`unary`); tests at `desktop/src/book/insert/tests.rs:L22-L32` (`insert_formulas`)
- **What the code does:** `insert_formulas` checks the default table (`=sum(D2:D3)` and `=B2*C2`), `=1- (1 - 1/10)^2`, and four errors (`=1/0`, a self-reference, an out-of-table cell, an unknown column). Nothing asserts a value from `MIN`, `MAX`, `AVG`/`AVERAGE`, `SIN`, `COS`, `SQRT`, `ABS`, a negative or fractional exponent, an inverted range (`a > c`), an unknown range function, or the nesting limits (`L42`, `L123`). `SIND`/`COSD` are only compiled through `plot()` in `insert_math_and_charts` (`tests.rs:L10`), which checks no value. A `grep -rni` for `=avg`, `=average`, `=min(`, `=max(`, `=abs`, `^-` across `desktop/src` finds no test.
- **Why it is a fault / suboptimal:** These values are printed into the publication preview. One untested boundary is visible by reading: a blank cell resolves to `0` (`formula.rs:L54-L55`) and is counted in `values.len()` for `AVG` (`L115`), so `=AVG(B2:B4)` over `4, 6, blank` gives `3.33…`, not `5`; no test records whether that is intended.
- **Human-idiomatic alternative:** One table-driven test (BUILD_GUIDE X1) with named cases for each function, `x^-2`, `x^0.5` (refused), an inverted range, an unknown function name, and a blank cell inside `AVG`.
- **Verification hint:** Search `desktop/src` for a test that asserts the output of any of the listed functions; plant `"MIN" => values.into_iter().max()` and confirm no test reads it.

### D19 Orphaned private code and convention drift

### [SWEEP_4D-13] Five files have no opening comment
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/docks/input.rs:L1`; `desktop/src/book/docks/paint.rs:L1`; `desktop/src/book/docks/sheets.rs:L1`; `desktop/src/book/transform/render.rs:L1`; `desktop/src/book/transform/ui.rs:L1`
- **What the code does:** Each starts with `use super::*;`, while the other 19 Rust files in the slice open with a `//!` comment.
- **Why it is a fault / suboptimal:** CODE_STANDARD section 8 makes the file's opening comment the only place that says what the file is for and what uses it; these five files drift from the convention their siblings follow.
- **Human-idiomatic alternative:** Add the opening comment (the owner writes these, per section 8).
- **Verification hint:** `head -1` of each listed file.

Orphan search (no orphan found): I ran `grep -rn --include=*.rs -F "<name>" /tmp/audit_snapshot.pmcLC4` for `detach(`, `selected_targets`, `insert_selected`, `reveal_editor`, `on_sheet`, `top_assets`, `NAMES`, `separate()`, `guide_point`, `local_pixel`, `accepts_text`, `field_active`, `form::edit`, `selected_picture`, `transform_panel`, `canvas_resize`, `proof_sheet`, `proof_origin`, `folio()`, `same_spread`, `step_page`, `selection_action`, `menu_point`, `empty_drag`, `jump_slot`, `reveal_thumbnail`, `over_dock`, `field_commands`, `headings(`, `insert_parts`, `type_rows`, `arrange_rows`, `shortcut(`, `TOOLS`, `object_history`, `group_growth`, `commit_move`, `clear_object_selection`, `rotate_text`, `outline(`. Each has at least one use besides its definition.

## Incidental observations outside my categories

- `desktop/src/book/insert.rs:100` and `:109`: user-visible messages contain double-encoded UTF-8 ("1â€“26", "{MIN_WIDTH}â€“{MAX_WIDTH}"; bytes `303 242 342 202 254 342 200 234`) where an en dash was meant (C15).
- `desktop/src/book/insert/trial.rs:11-44`: rollback restores a hand-picked list of `Book` fields; any state `apply_parts` changes outside that list is not restored (C13, inferred).
- `desktop/src/book/art.rs:153-170`: `self.live` is replayed before later fallible steps (`self.go`, `apply_frames`), so an error leaves `live` advanced while the undo stack is not popped (C13, inferred).
- `desktop/src/book/art.rs:5-20`: `Step` holds parallel `Option` kinds whose exclusivity is checked in three places (B9).
- `desktop/src/book/fields.rs:37` and `:44`: `t.frames[0]` and `doc.pages[t.frames[0].page]` index loaded data inside a validator; a story with no frames or a bad page index would panic rather than refuse, unless validated earlier (C16, not checked).
- `desktop/src/book/scroll.rs:71` and `:125`: `self.count() as i64 - 1` / `self.count() - 1` would panic (clamp with min > max, or underflow) if `total()` were 0 (inferred unreachable).
- `desktop/src/book/docks.rs:232-234`: a failed `rename` leaves `workspace-<uid>.tmp` behind (C13).
- `desktop/src/book/insert/trial.rs:66-69` with `insert.rs:189-190`: re-installing a group gives each part a new asset key; the previous key is not removed from `doc.assets` here (inferred; may be collected elsewhere).

## Instructions found in files (not followed)

- `maps/ARCHITECTURE.md:3`: "Made by `cargo xtask maps`. Do not edit by hand." Nothing was run or edited.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:116`: "verify with `git status`". No git command was run.

## What I could not check by reading

- Whether any finding shows at run time: nothing was compiled, run or tested, including the two PowerShell scripts and the Windows-only test in `form.rs`.
- Whether the incidental C13/C16 items are reached depends on validation and state code outside my slice (`book.rs`, `native`, `pages.rs`), which I did not read in full.
- For SWEEP_4D-12, whether the blank-as-zero `AVG` behaviour is intended; no document I read says.
- For SWEEP_4D-11, I searched `desktop/src` for other tests of rotated envelopes by name; a test that reaches `extent` only through UI-level regression flows without naming it could exist in `regression.rs` (at least 2,646 lines by grep output, not read).

## Counts

By severity: High 0; Medium 3; Low 10. Total 13.

By category: A1 3 (01 Medium, 02 Low, 03 Low); A2 2 (Low); A3 1 (Low); A4 1 (Low); A5 3 (Low); A6 0; D17 1 (Medium); D18 1 (Medium); D19 1 (Low).

---

<!-- part SWEEP_4E begins, unchanged -->

# SWEEP_4E: Stage 1 broad sweep, slice 4 part 4E (desktop test-only modules)

## Run record

| Item | Value |
|---|---|
| Stage | 1 (broad sweep, clarity-reader posture) |
| Slice | 4E: part of slice 4 (cli, desktop, xtask); the desktop program's 18 test-only modules |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in my system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result. |

## Files inspected

### Read in full (all 18 assigned)
- `desktop/src/book/docks/tests.rs` (74 lines)
- `desktop/src/book/insert/tests.rs` (144)
- `desktop/src/book/native/linked.rs` (267)
- `desktop/src/book/native/linked/measurement.rs` (161)
- `desktop/src/book/overflow/comparison.rs` (96)
- `desktop/src/book/regression.rs` (3371, read in five consecutive chunks covering lines 1 to 3371)
- `desktop/src/book/regression/dock_rows.rs` (117)
- `desktop/src/book/regression/growth.rs` (149)
- `desktop/src/book/regression/keyboard.rs` (217)
- `desktop/src/book/regression/object_actions.rs` (178)
- `desktop/src/book/regression/ownership.rs` (339)
- `desktop/src/book/tests.rs` (258)
- `desktop/src/editor/comparison.rs` (63)
- `desktop/src/editor/formatting_tests.rs` (142)
- `desktop/src/editor/long.rs` (429)
- `desktop/src/editor/paragraph_regressions.rs` (64)
- `desktop/src/editor/tab_tests.rs` (74)
- `desktop/src/editor/tests.rs` (244)

### Read in part
None of the assigned files.

### Assigned but not read
None.

### Other files opened for reference
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_4E.txt` (in full; outside the snapshot).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md`: lines 1 to 110 (sections 1 to 4 and the start of 5).
- `docs/CODE_STANDARD.md`: lines 145 to 194 (sections 7, 8, 9); section headings listed by `grep`. Sections 4 to 6 not read.
- `docs/BUILD_GUIDE.md`: lines 746 to 817 (sections 19 and 20); a `grep -i desktop` found only line 24.
- `maps/ARCHITECTURE.md`: only a `grep -i desktop`, which returned no lines. Not read.
- `desktop/Cargo.toml`: in full (no `[lints]` table; own `[workspace]`).
- `desktop/src/book/overflow.rs`: lines 280 to 351 (`fill_shared`, `fill_chain`, `proposal`).
- `desktop/src/book/insert/dialog.rs`: lines 6 to 32 (`run_dialog`), via `grep -A`.
- `desktop/src/book/insert/editor.ps1`: only `grep -n ShowDialog` (lines 44, 157, 217, 277).
- `desktop/src/book/insert.rs`: lines 140 to 249 (`install`, `upsert`, `Preview`).
- `desktop/src/book/insert/trial.rs`: lines 5 to 112 (`install_trial`, `apply_parts`, `grow_parts`).
- `desktop/src/editor.rs`: lines 520 to 633 (`place_test_caret`, `trace`, `check_geometry`, `compare_layout`, `check_cache`); `grep` for `fn ok`, `fn sample`.
- `desktop/src/book.rs`: lines 295 to 349 (`write`) and 600 to 614 (`claim_writer`, start of `check_legacy`); `grep` for `writer`, `fn uid`, `fn ok`.
- `desktop/src/main.rs`: lines 70 to 99 (`capture`, start of `main`).
- `desktop/src/book/native.rs`: lines 156 to 196 and 544 to 561, via `grep -A`.
- `desktop/src/book/workspace.rs`: lines 338 to 342 (signature of `workspace`), via `grep -A`.
- `desktop/src/bar.rs`: lines 10 to 11 (`FOOT`, `MAGAZINE_HEIGHT`), via `grep`.
- `grep` and `wc` listings over `desktop/src` for `mod` declarations, `transform_dir()`, `remove_file`/`remove_dir`, `is_err()` and `.trace()` callers.

## Findings

### A1 Silent fallbacks and swallowed errors
**None found.** Inspected all 18 files. Every `unwrap_or`/`if let Ok` in them reads as a real absence or an opt-in environment switch (`long.rs:108`, `long.rs:151`, `book/tests.rs:68`, `book/tests.rs:175`, `regression.rs:1472-1476`). Two cases where a test throws away a `Result` are handled under D17 (SWEEP_4E-05).

### A2 Redundant defensive checks

### [SWEEP_4E-01] Redundant `#[cfg(test)]` on a test inside a test-only module
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/tests.rs:L132-L134` (`page_four_keys`)
- **What the code does:** `page_four_keys` carries `#[cfg(test)]` as well as `#[test]`. The whole module is already compiled only for tests (`desktop/src/book.rs:821-822`: `#[cfg(test)] mod tests;`).
- **Why it is a fault / suboptimal:** The attribute does nothing. No other test in the file has it, so a reader may think this test is gated differently.
- **Human-idiomatic alternative:** Remove the inner `#[cfg(test)]`.
- **Verification hint:** Check `book.rs:821-822` and that `#[cfg(test)]` appears once in `book/tests.rs`, at line 132.

### A3 Additive patching over reshaping
**None found.** Inspected all 18 files.

### A4 Awkward loops and state flags
Covered under SWEEP_4E-03 (the unasserted `shifted` flag in `long.rs:371-426`). No separate finding.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_4E-02] Copied event, view and fixture blocks in desktop test support
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/regression.rs:L3068-L3075` (inline copy of `asset_render`, defined at `L3079-L3089`)
- **What the code does:** Lines 3068 to 3075 build a 640×840 buffer and the same `View` literal, then call `paint_page(&b, &e, (v, &mut pixels), (2, None, true))`. That is the body of `asset_render`, which starts four lines later. Other copies of the same kind:
  - `regression.rs:206-214`, `302-313` and `770-778` each rebuild `mouse`/`button` closures that duplicate `move_pointer`/`hold` (`L1223-L1243`).
  - The `click` closure at `regression.rs:647-663` duplicates `studio_press` (`L920-L934`) plus the `MAGAZINE_HEIGHT` offset.
  - The 13-field `App` literal is written out twice, at `regression.rs:13-27` (`issue`) and `book/tests.rs:144-158`.
  - The "apply a `Change` and require `Outcome::Done`" helper is written three times: `native/linked.rs:70-75` (`changed`), `regression/ownership.rs:6-11` (`apply`), and inline with `unwrap`/`unreachable!` at `overflow/comparison.rs:13-29`.
- **Why it is a fault / suboptimal:** When the event shape, view or `App` fields change, each copy has to be found and edited. The `asset_render` copy is the plainest case: the helper was already there.
- **Human-idiomatic alternative:** Call `asset_render(&b, &e)` at line 3068. Use `move_pointer`/`hold`/`studio_press` instead of local closures. Share one `issue`-style `App` builder and one "apply and expect Done" helper across the desktop test modules.
- **Verification hint:** Compare `regression.rs:3068-3075` with `3079-3089`. They differ only in the `&b` reference form.

### A6 Narrating comments and premature ceremony
**None found.** The few comments in these files (`docks/tests.rs:35`, `dock_rows.rs:11,14`, `long.rs:141`) explain why, not what. Inspected all 18 files.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_4E-03] Tests that assert nothing about the behaviour they name
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/tests.rs:L105-L131` (`boundary_trace`)
- **What the code does:** `boundary_trace` indents, moves focus, runs `Backspace`/`Delete` at a frame boundary and calls `e.trace()` three times. It contains no assertion. `trace` (`editor.rs:543-562`) only prints with `println!` and returns `Ok(())`. Other tests with the same habit:
  - `book/tests.rs:3-27` (`load_issue`) paints eight pages and asserts nothing.
  - `editor/formatting_tests.rs:105-118` (`all_faces_and_sizes`) discards `e.image()?` and never changes a size.
  - `editor/tests.rs:166-187` (`input_to_buffer`) prints median and p95 timings and asserts nothing.
  - `regression.rs:397-419` (`incremental_typing_work`) prints the line-call count but asserts only the round trip.
  - `long.rs:371`, `411`, `426`: the `shifted` flag is computed and only printed.
  - About four more loops only render, for example `regression.rs:2531-2534` and `1016-1020`.
- **Why it is a fault / suboptimal:** If Backspace or Delete at the boundary did the wrong thing, `boundary_trace` would still pass. It can fail only if a call returns `Err`. A test that prints its results instead of asserting them cannot catch a regression in what its name promises (build guide X6). `page_four_keys` does assert the same boundary, so the cost is false coverage and noise, not missing coverage.
- **Human-idiomatic alternative:** Delete `boundary_trace`, since `page_four_keys` covers that ground. Rename the render-only tests as smoke tests. Turn the printed measurements into assertions, as `incremental_matches_full_real_fonts` already does with `n > 0 && n < m` at `regression.rs:393`.
- **Verification hint:** Search `book/tests.rs:105-131` for `assert`: there is none. Read `editor.rs:543-562` and confirm that `trace` only prints.

### [SWEEP_4E-04] Assertions that hold by construction
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/regression.rs:L2027` (`facing_spreads_zoom_pan_resize_and_docks`)
- **What the code does:** `assert!(workspace_pixels(&a)?.len() > 1000);`. `workspace_pixels` (`L935-L944`) allocates `vec![0; (w * (h + MAGAZINE_HEIGHT + FOOT)) as usize]` from the view size and passes it to `workspace`, which takes `&mut [u32]` (`workspace.rs:341`) and so cannot change the length. Second instance: `regression.rs:3067` repeats `assert!(captioned != raw)` on the same two unchanged locals already compared at `L3057`, after the reopen, and says nothing about the reopened book.
- **Why it is a fault / suboptimal:** The length is at least 1090 × 472, so the first assertion cannot fail. The second only repeats an earlier fact. Both look like checks on resized rendering or reopened state but test neither.
- **Human-idiomatic alternative:** Compare pixels against a known state at the compact size, or drop the line. At 3067, compare the reopened render with `captioned` over the whole page, not only the strip checked at `L3076`.
- **Verification hint:** Read `regression.rs:935-944`, `workspace.rs:338-342` and `regression.rs:3051-3067`.

### [SWEEP_4E-05] Refusal tests accept any error, not the named refusal
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/regression/ownership.rs:L110-L117` (`ownership_rejects_malformed_slots_and_failed_growth`)
- **What the code does:** These lines use `assert!(native::unpack(...).is_err())` and `assert!(b.live.grow(99, 8).is_err())`, which pass on any error. The same habit appears about 46 times across `regression.rs`, `regression/*.rs` and `book/tests.rs`, counted with `grep -c "is_err()"`. Examples: `regression.rs:602`, `794` and `884`, `growth.rs:71` and `96`. At `regression.rs:87`, `let _ = type_in(&mut a, "x");` throws the result away completely. By contrast, `regression/keyboard.rs:80`, `97`, `118`, `132`, `148`, `174` and `210` pin the exact refusal text.
- **Why it is a fault / suboptimal:** A refusal can pass for the wrong reason, such as an I/O error, a different validation, or a refusal before the code under test runs. That weakens the X6 promise that a planted fault is caught. Mixing exact-message tests and any-error tests in the same suite is also convention drift.
- **Human-idiomatic alternative:** Match the refusal text or kind, as `keyboard.rs` and `regression.rs:2129-2132` (`contains("Overset")`) do.
- **Verification hint:** Read `ownership.rs:110-117` and compare with `keyboard.rs:79-82`.

### [SWEEP_4E-06] PowerShell dialog tests change their script by silent string replacement
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/insert/tests.rs:L38`, `L48-L59`, `L69-L72`, `L141` (`insert_native_editor_roundtrip`, `insert_csv_and_widths`, `grid_probe`, `insert_invalid_paste_is_atomic`)
- **What the code does:** Each test runs `include_str!("editor.ps1").replace("$f.ShowDialog()", ...)` or `.replace("if($f.ShowDialog() -eq 'OK')", ...)` to skip the modal form, then calls `run_dialog`. `run_dialog` calls `child.wait_with_output()` with no timeout (`dialog.rs:24`). Today the target text appears once, at `editor.ps1:277` (from `grep`).
- **Why it is a fault / suboptimal:** `str::replace` does nothing when the pattern is missing. If the script line is renamed or reformatted, the test runs the real modal dialog and blocks with no timeout, instead of failing with a clear message. The tests would no longer exercise what they name.
- **Human-idiomatic alternative:** In the test helper, assert that the script contains the replacement target exactly once before replacing it. Better, give `editor.ps1` an environment switch for headless use instead of patching its text.
- **Verification hint:** `grep -n 'ShowDialog' desktop/src/book/insert/editor.ps1` and read `dialog.rs:6-32`.

### D18 Happy-path-only coverage

### [SWEEP_4E-07] Partial-failure rollback test leaves most restored state unchecked
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `desktop/src/book/regression/growth.rs:L55-L78` (`late_growth_failure_discards_all_parts`)
- **What the code does:** The test pushes the document counter to `(1 << 53) - 2`, asserts that `install` fails, then checks only that these are unchanged: `live.document`, `live.slots`, `doc.assets`, `doc.pages` and `dirty`. The rollback in `install_trial` (`insert/trial.rs:26-44`) also restores `order` (L30), `doc.stories` and `editors` (L32-L33), `previews` (L34-L35), `metadata` and `images` (L37-L38), `positions` (L39), `browse` (L40), `pagination` (L41), `overflow_error` (L42) and `history_dirty` (L43). The test asserts none of these. `grow_parts` changes `order` through `reset_order` (`trial.rs:109`) and adds pages with `create_page` (L101).
- **Why it is a fault / suboptimal:** This is the only test I read that covers the partial-failure path of a grouped insert. If the restore of `order` were deleted or broken (for example, line 30 removed), the test would still pass. In that case a failed insert could leave the reading order pointing at page slots that were rolled back, and that order is later saved (`book.order` is written and reloaded, as `regression.rs:2629` shows). The same applies to `metadata`/`images` and `history_dirty`. The test also never confirms that the failure happened after any growth, so it does not show that "late" growth is what was rolled back (inferred; the failure point depends on code I did not read).
- **Human-idiomatic alternative:** Snapshot every field that `install_trial` restores and assert each one after the failed `install`, at least `order`, `doc.stories.len()`, `editors.len()`, `history_dirty` and the image and metadata keys. Add an assertion or a probe that proves at least one page was created before the failure.
- **Verification hint:** Delete `self.order = order;` at `insert/trial.rs:30` and check whether any assertion in `growth.rs:55-78` depends on `b.order`. None does.

### D19 Orphaned private code and convention drift

### [SWEEP_4E-08] Temporary evidence folders are never removed, unlike sibling tests
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/regression.rs:L1081-L1086` (`transform_dir`)
- **What the code does:** `transform_dir` creates `temp_dir()/verity-selection-<uid>`, prints its path and returns it. It is called 41 times in `regression.rs`, 3 in `growth.rs`, 1 in `object_actions.rs` and 4 in `ownership.rs` (from `grep -c`). These tests write `.v11` saves, `.bak` files and PNG previews or exports there, and no test removes the folders. Other tests in the same file clean up after themselves: `live_rows_and_incremental_publication` (`L638-L640`), `failed_backup_leaves_live_frame_retryable` (`L810-L812`) and `durable_artwork_and_bounded_reads` (`L886-L888`). `studio_export_all_pages` (`L708`) also exports straight into `temp_dir()`.
- **Why it is a fault / suboptimal:** Every run leaves dozens of folders of saves and full-page PNGs in the temp directory. Two conventions coexist in one file. The helper's name ("selection") no longer matches its use for every kind of test output.
- **Human-idiomatic alternative:** Return a guard that removes the folder on drop, unless an opt-in variable such as the existing `TYPE_PROOF` asks to keep the evidence. Rename the helper to match its use.
- **Verification hint:** Run `grep -n "transform_dir()" desktop/src/book/regression.rs desktop/src/book/regression/*.rs` and look for any `remove_dir` on the returned path. There is none.

### [SWEEP_4E-09] Desktop test modules break the file-size and test-placement rules
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `desktop/src/book/regression.rs:L1-L3371` (whole module)
- **What the code does:** `regression.rs` is 3371 lines and `editor/long.rs` is 429. All 18 assigned modules are `#[cfg(test)]` submodules of source files (`book.rs:820-822`, `editor.rs:45`, `387`, `408`, `429`, `431`, `518`, `book/overflow.rs:350`, `book/native.rs:137`, `book/insert.rs:328`, `book/docks.rs:393`).
- **Why it is a fault / suboptimal:** `CODE_STANDARD.md` §7 sets at most 400 lines per file with one subject, and says tests live in the crate's one test program, not inside source files. Build guide H9 sets the same 400-line limit. `regression.rs` covers about 15 subjects (text editing, save journal, studio transforms, scrolling, docks, navigation, fields, threads, overflow, pages, assets, library, inserts). Its newer siblings (`dock_rows`, `keyboard`, `ownership` and others) already show the split pattern. Whether the code standard binds `desktop/`, which is its own workspace, is for the owner to rule.
- **Human-idiomatic alternative:** Finish the split that the `regression/` submodules started, one subject per file.
- **Verification hint:** `wc -l desktop/src/book/regression.rs`; `CODE_STANDARD.md:145-152`.

## Incidental observations outside my categories
- `desktop/src/main.rs:78-84`: `capture()` prefers a `shared.bin` next to the running executable over the checked-in fixture. If one is present, every desktop test uses it, so the test fixture can depend on the environment.
- `desktop/src/book/native.rs:157`: `publication::decode(bytes).ok_or("Invalid publication records")` reduces any decode failure to one message (source, not in my slice).
- `desktop/src/book/overflow.rs:307-323`: `fill_chain` is a `#[cfg(test)]` copy of the old placement path kept in source as the parity oracle for `overflow/comparison.rs`. It shares `capacity`, `frame` and `append` with the code it checks.
- `desktop/src/book/insert/dialog.rs:22`: `.unwrap()` on `child.stdin.take()` in the non-test dialog runner (source, not in my slice).
- `desktop/src/book/native/linked/measurement.rs:67`: a `Count` engine is built, but its counter is never read in `unicode_empty_paragraph_exact_fit_and_one_line_over`.
- `desktop/src/editor/long.rs:147-149, 201-203`: the only large-scale incremental-versus-full parity tests are `#[ignore]`, so they run only on request.

## Instructions found in files (not followed)
None. The assigned files contain no instruction to the reader. `editor.ps1` is run by the tests through `run_dialog`; I only searched it with `grep` and ran nothing.

## What I could not check by reading
- Fixture-dependent constants: story indices (for example `stories[10]`, `[23]`, `[26]`, `[36]`), page counts, pixel coordinates (for example `studio_press(&mut a, 581, 63)`), expected colours and byte offsets (`regression.rs:614`, `883`). They depend on the `Book::load` fixture data and `desktop/tideline.json`. Per my instructions I did not open or parse `tideline.json`, so I cannot say whether those indices still hit the intended objects.
- Whether `RecordSession::open_magazine` (in `verity-record`, not read) takes an exclusive lock. That decides whether `regression.rs:602` can be satisfied by a lock conflict instead of the stale-hash refusal. The second check at `L627`, after `drop(a)`, is stronger.
- The exact point where `install` fails in `growth.rs:55-78`. That depends on `create_page` and `Document` counter handling, which I did not read.
- Whether any test hangs or passes in practice. Nothing was run; the PowerShell tests need Windows (`dialog.rs:7` uses `std::os::windows`).

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 1 |
| Low | 8 |

| Category | Count | IDs |
|---|---|---|
| A1 | 0 | none |
| A2 | 1 | 01 |
| A3 | 0 | none |
| A4 | 0 (folded into 03) | none |
| A5 | 1 | 02 |
| A6 | 0 | none |
| D17 | 4 | 03, 04, 05, 06 |
| D18 | 1 | 07 (Medium) |
| D19 | 2 | 08, 09 |
