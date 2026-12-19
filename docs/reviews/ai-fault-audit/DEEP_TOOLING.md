# DEEP_TOOLING: Stage 2 deep system and correctness audit, crates/cli and xtask

## Run record

| Item | Value |
|---|---|
| Stage | 2, deep system and correctness audit (B7 to B12, C13 to C16) |
| Slice | `crates/cli/src`, `xtask/src`, root `Cargo.toml`, `crates/cli/Cargo.toml`, `xtask/Cargo.toml` |
| Model requested by the lead | opus |
| Effort requested | high |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in this worker's system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number. |

## Files inspected

**Read in full (every file in the slice list):**
- `Cargo.toml`
- `crates/cli/Cargo.toml`
- `crates/cli/src/lib.rs`
- `crates/cli/src/main.rs`
- `crates/cli/src/output.rs`
- `xtask/Cargo.toml`
- `xtask/src/budget.rs`
- `xtask/src/error.rs`
- `xtask/src/exemptions.rs`
- `xtask/src/faults.rs`
- `xtask/src/gate.rs`
- `xtask/src/hook.rs`
- `xtask/src/hygiene.rs`
- `xtask/src/lib.rs`
- `xtask/src/main.rs`
- `xtask/src/manifest.rs`
- `xtask/src/maps.rs`
- `xtask/src/parts.rs`
- `xtask/src/proofs.rs`
- `xtask/src/report.rs`
- `xtask/src/steps.rs`
- `xtask/src/walk.rs`

**Read in part:** none of the slice files.

**Assigned but not read:** none.

**Other files opened for reference:**
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE2_DEEP.md`, `/tmp/audit_work/slices/DEEP_TOOLING.txt` (in full)
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` lines 26-100 (sections 2 and 4)
- `docs/BUILD_GUIDE.md` lines 196-216 (section 3), 746-888 (sections 19 to 22); heading list via grep
- `docs/AGENT_ROSTER.md` lines 13-37 (section 2) and 125-145 (section 7)
- `docs/CODE_STANDARD.md` lines 35-70 (section 2) and 89-192 (sections 4 to 9)
- `maps/ARCHITECTURE.md` (in full); `maps/FILES.md` (searched with grep/awk for `desktop` and line counts over 400 only)
- `desktop/Cargo.toml` (in full); `desktop/.gitignore` (in full); `desktop/` listing only
- `crates/door/src/lib.rs` lines 120-199 (`Capture::open`, `revision`); `crates/door/src/discovery.rs` lines 55-74 (grep); `crates/door/src/query.rs` lines 52-67 (grep, `Facts`)
- `crates/cli/tests/cases.rs` (in full, to see which exit-code cases are covered)
- `xtask/tests/cases/gate_cases.rs` lines 330-395; `xtask/tests/cases/faults_cases.rs` lines 165-194 and 255-301; grep over `xtask/tests/cases/*.rs` for `package =`, `workspace.dependencies`, `branch -f`, `gh pr`, `gate.lock`, `run_gate`, `merge-base`
- `wc -l` on `crates/document/src/story.rs`, `crates/record/src/append.rs`, `crates/record/src/publication_session.rs`, `crates/text-seam/src/cursor.rs`, `desktop/src/bar.rs`

Not opened: `docs/reviews/ai-fault-audit/PLAN.md` and any other report in the reports folder (the brief asks for blind work); `desktop/Recheck.ps1`.

## Findings

### B7 Pass-through layer soup

**None found.** `xtask/src/report.rs` `say`/`warn` only forward to `println!`/`eprintln!`, but they own a real boundary (the one place the printing lints are allowed, code standard section 2). `gate::check_tree` is `load` plus `static_failures` and is the tested entry point. Files inspected: all slice files.

### B8 Shadow state instead of derived state

### DEEP_TOOLING-01 A step's `passed` flag shadows its `exit_code` and is overwritten in two other modules
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/steps.rs:L17-L29` (`StepResult`), set at `xtask/src/steps.rs:L53`; overwritten at `xtask/src/exemptions.rs:L25` (`apply`) and `xtask/src/proofs.rs:L104-L107` (`Proof::require_result`)
- **What the code does:** `StepResult` holds both `passed: bool` and `exit_code: Option<i32>`; `run` sets `passed: exit_code == Some(0)`. `exemptions::apply` then sets `step.passed = true` while `exit_code` stays `Some(2)`, and `require_result` sets `passed = false` while `exit_code` may be `Some(0)`.
- **Why it is a fault / suboptimal:** The gate reads `passed` (`gate::step_failures`, `gate.rs:L230-L236`) and the exemption code reads `exit_code`; the two fields mean different things after the overrides and nothing records why they disagree. A later reader that trusts `exit_code` (for example a summary that counts "exit 0" steps) would report an exempted mutation run as failed, or a proof with no matching test as passed.
- **Human-idiomatic alternative:** One outcome enum on the step (for example passed, failed with code, not started with cause, passed by exemption, failed because no proof ran), with the native exit code kept only as evidence.
- **Verification hint:** Read `exemptions.rs:L20-L26`: after `apply` on an exempted run, `step.exit_code == Some(2)` and `step.passed == true`; read `proofs.rs:L97-L108`: a cargo run that exits 0 with no `long_proof_` line leaves `exit_code == Some(0)` and `passed == false`.

### DEEP_TOOLING-02 The command-line tool decides `--lines` twice, from two different scans
- **Category:** B8
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/cli/src/lib.rs:L41` (`run`) and `crates/cli/src/lib.rs:L94-L104` (`parse`)
- **What the code does:** `run` sets the output mode with `arguments.iter().any(|arg| arg == "--lines")` over every argument, including the command-name position; `parse` keeps its own `lines` flag, set only for a `--lines` in the tail, and rejects a second one.
- **Why it is a fault / suboptimal:** Two sources of truth for one option. They agree on every successful parse, but on a rejected command they can differ (for example `verity --lines`: `run` chooses line output, `parse` sees `--lines` as the command name), so the diagnostic's stream depends on the raw scan rather than on what was parsed. A later option that changes how `--lines` is recognised has to be changed in both places.
- **Human-idiomatic alternative:** Have `parse` return the output mode with the error as well as with the run, so one scan decides it.
- **Verification hint:** Walk `run(["--lines"])`: `lib.rs:L41` gives `lines = true`; `parse` reaches `lib.rs:L143` (`unknown_command`), and `output.rs:L55-L56` writes the fixed lines to stdout.

### B9 Boolean soup instead of state machines or enums

**None found.** `Level` (`xtask/src/gate.rs:L22-L29`) and `Command` (`crates/cli/src/lib.rs:L17-L23`) are enums; the CLI's `lines` and `count` booleans are independent and every combination is valid. Files inspected: all slice files.

### B10 Inverted hourglass splitting

**None found.** Files inspected: all slice files. `gate::run_gate` mixes I/O and verdicts but reads in order at about 40 lines; helpers in `manifest.rs` (`split_unquoted`, `key_path`, `one_key`) are each used more than once.

### B11 Suboptimal primitives and hot-path waste

**None found.** The hand-rolled TOML reader (`xtask/src/manifest.rs`) and JSON field reader (`xtask/src/hook.rs:L240-L283`) are required by the parts table: `xtask` may use nothing (`xtask/src/parts.rs:L98-L101`) and outside code needs a ruling (H14), so "use a structured parser" is not available without a ruling. The correctness gap this causes is filed under C15 (DEEP_TOOLING-05). Linear lookups (`Reading::note_use`, `manifest.rs:L177-L185`; `LEFTOVERS` per line, `hygiene.rs:L87-L97`) run over lists of a few dozen entries. Files inspected: all slice files.

### B12 Boundary re-conversion and ambiguous returns

### DEEP_TOOLING-03 Exit code 3 means four different things, and states the parser rules out are turned into "output failure"
- **Category:** B12
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/cli/src/lib.rs:L47-L50` (`run`), `crates/cli/src/lib.rs:L82` (`execute`), `crates/cli/src/output.rs:L63-L78` (`Output::open_failure`), `crates/cli/src/output.rs:L187` (`rows`)
- **What the code does:** `run` returns 3 for any `Err(fmt::Error)` and for a failed flush. `execute` maps `Command::Help | Command::Version` (only reachable with a path, which `parse` never produces) to `Err(fmt::Error)`; `rows` maps `Facts::Title | Sources | Places` to `Err(fmt::Error)`; `open_failure` returns 3 and, in `--lines` mode, prints `outcome: refused`.
- **Why it is a fault / suboptimal:** An outside program driving the tool (BUILD_GUIDE X13) cannot tell a refused file, a broken output pipe, and an internal impossible state apart by exit code; the last two also print nothing to stderr, and in human mode some answer lines may already have been written to stdout before the `Err`. In lines mode an open refusal says `outcome: refused` but exits 3 while every other refusal exits 1 (`output.rs:L159`). The current split is pinned by tests (`crates/cli/tests/cases.rs:L204-L205`, `L226-L234`), so any change is a compatibility decision.
- **Human-idiomatic alternative:** Keep `fmt::Error` for sink failure only; make the impossible states unrepresentable (put the path inside the `Command` variants that need one, and have the CLI request a fact type that can only be users or a count), and document per code which outcomes map to 3.
- **Verification hint:** Read `lib.rs:L56-L58` with `parse` `L117-L148`: `Help`/`Version` always come with `path == None`, so `L82` is unreachable; any future path through it exits 3 with empty stderr. Compare `output.rs:L72` (`outcome: refused`, returns 3) with `output.rs:L144-L159` (refusal, returns 1).

### DEEP_TOOLING-04 `run_gate(root)` honours `root` for files but not for the commands it runs
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/steps.rs:L38` (`run`), `xtask/src/faults.rs:L115` and `L161` (`write_change_diff`, `plant_faults`), `xtask/src/gate.rs:L164-L186` (`run_gate`)
- **What the code does:** `run_gate` reads the tree, budget and lock under `root`, and `write_change_diff` writes `root.join("target/gate-diff.txt")`, but `steps::run` starts every command with no `current_dir`, so `cargo`, `typos` and `cargo-mutants` run in the process's own folder and `cargo-mutants` reads `target/gate-diff.txt` relative to that folder.
- **Why it is a fault / suboptimal:** The signature promises a gate over `root`; with any root other than the process folder, the static checks judge one tree and the commands judge another, and fault planting reads a diff file that was written elsewhere. `main.rs:L13` always passes `"."`, so it is latent today; the comment at `faults.rs:L136-L137` records the assumption instead of enforcing it.
- **Human-idiomatic alternative:** Pass `root` into `steps::run` and set it as the child's working folder, or drop the parameter and use the process folder everywhere.
- **Verification hint:** Read `steps.rs:L38`: `Command::new(program).args(args).output()` with no `.current_dir(...)`; compare with `faults.rs:L97` (`git` is given `.current_dir(root)`) and `faults.rs:L161` (`cargo mutants` is not).

### C13 Atomicity, durability and partial failure

### DEEP_TOOLING-05 A gate that is ended early leaves `target/gate.lock` behind, and the guard then blocks every shell command in that worktree, including the gate itself
- **Category:** C13
- **Severity:** Medium
- **Surface:** Private
- **Location:** `xtask/src/gate.rs:L60-L83` (`GateLock::take`, `Drop for GateLock`); consumer `xtask/src/main.rs:L73-L87` (`gate_lock_reason`) and `xtask/src/hook.rs:L109-L111`, `L158-L160` (`gate_is_running`, `locked_for_shell`)
- **What the code does:** `take` writes the fixed text `a gate is running` to `target/gate.lock` with `fs::write`; only `Drop` removes it. The guard treats the bare existence of that file at or above a shell command's working folder as "a gate is running" and blocks the command (exit 2).
- **Why it is a fault / suboptimal:** State on disk after an interruption: when the gate process is ended without unwinding (the owner or supervisor ends a hung gate as BUILD_GUIDE B7 allows, Ctrl-C, a crash of the host), `Drop` never runs and the lock stays. From then on every shell command whose folder is in that worktree is blocked with "a gate is running", including `cargo xtask gate ...` itself and any `rm` of the lock; the edit guard lets a write inside `target/` through but a write cannot delete the file. The file carries no process id or start time, so neither the guard nor a person can tell a stale lock from a live one. Recovery needs a person outside the guarded tooling. Separately, `fs::write` overwrites an existing lock, so two gates in one worktree (one started outside the guarded tooling) share one file and the first to finish removes the other's lock.
- **Human-idiomatic alternative:** Create the lock with create-new semantics and record the owning process id and start time in it; have the guard treat a lock whose process is gone as stale (and say so in its message), or have `take` replace a stale lock with a warning.
- **Verification hint:** Scenario: start `cargo xtask gate full` in a worktree, end the process during the `tests` step (no unwinding). `target/gate.lock` remains (only `gate.rs:L77-L82` removes it). Then feed the `gate-lock` guard a Bash request with `cwd` set to that worktree and command `cargo xtask gate quick`: `hook::shell_folder` returns the folder (`hook.rs:L134-L143`), `locked_for_shell` finds the lock (`hook.rs:L159`), and `run_guard` returns exit 2 (`main.rs:L48-L54`). No test in `xtask/tests/cases/` covers a lock left by an ended gate (grep for `gate.lock`/`stale` found only map staleness and `gate_cases.rs:L50-L61`).

### C14 Unbounded work and missing limits

### DEEP_TOOLING-06 The repository walk follows symbolic links to folders with no record of folders already visited
- **Category:** C14
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/walk.rs:L22-L31` (`text_files`), `xtask/src/walk.rs:L59-L69` (`sort_entry`)
- **What the code does:** `sort_entry` pushes any path for which `path.is_dir()` is true onto the work list, unless its name is `target` or `.git`. `Path::is_dir` follows symbolic links, and no set of visited folders is kept.
- **Why it is a fault / suboptimal:** A link to a folder outside the repository makes the gate read, check and map every `.rs`, `.toml` and `.md` file there (and write them into `maps/FILES.md`); a link that points back up the tree makes the walk repeat the same folders under ever longer paths until the system refuses the path, at which point the gate stops with `GateError::Io` rather than an answer. There is no limit on depth or file count.
- **Human-idiomatic alternative:** Use `entry.file_type()` (which does not follow links) and either skip links or report them as a gate failure; or keep a set of canonical folders already visited.
- **Verification hint:** Read `walk.rs:L64`: `path.is_dir()` on a link to `..` returns true and the link is pushed; the next `list` call reads the parent again. No test case creates a link (grep of `xtask/tests` for `symlink` found none; not run).

### C15 Semantic and edge-case drift

### DEEP_TOOLING-07 The parts check judges a dependency by its key, so a dependency renamed with `package =` passes under a permitted name
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `xtask/src/manifest.rs:L143-L162` (`read_key_line`) and `L130-L135` (`read_header`), judged at `xtask/src/parts.rs:L223-L238` (`judge`)
- **What the code does:** `read_key_line` takes the crate name from the key path (`Place::Dependency(scope, Some(krate))` at `L157-L158`) and never reads the value's `package` field; `judge` then treats any name starting with `verity` as one of ours and checks only that the key is in the allowed list (`parts.rs:L226-L237`). The module comment (`manifest.rs:L3-L5`) notes that a renamed dependency is listed under its key.
- **Why it is a fault / suboptimal:** H8 says the test "fails on any use the table in section 9 does not allow", and H14 says outside code needs a ruling. With a rename, the gate passes both: in `crates/shapes/Cargo.toml`, `verity-numbers = { package = "verity-placement", path = "../placement" }` records a use of `verity-numbers` (allowed for Shapes) while the crate actually links Placement (forbidden); `verity-document = { package = "serde", version = "1" }` in any crate allowed Document records no outside code at all. The same holds for `name.workspace = true` when the root `[workspace.dependencies]` entry carries the rename, and that root table is never read (DEEP_TOOLING-08). The reader also records no `path` or registry, so a registry crate whose name equals a part's name is judged as the part.
- **Human-idiomatic alternative:** Read the `package` value (inline table, dotted key `name.package`, or `[dependencies.name]` table) and judge that name; report any dependency whose package cannot be determined (including `workspace = true` entries until the root table is read) as an unread line, as the reader already does for other forms it cannot follow.
- **Verification hint:** Walk `read("[package]\nname = \"verity-shapes\"\n[lints]\nworkspace = true\n[dependencies]\nverity-numbers = { package = \"verity-placement\", path = \"../placement\" }\n")`: `read_key_line` gets key path `["dependencies","verity-numbers"]`, `place` returns `Dependency(Build, Some("verity-numbers"))`, `note_use` records `verity-numbers`, `unread` stays empty; `parts::check` finds `verity-numbers` in Shapes' list and returns no violation. A grep of `xtask/tests/cases/*.rs` for `package =` found no such case.

### DEEP_TOOLING-08 The root manifest is never passed to the manifest reader, so its dependency tables are never judged or reported
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/gate.rs:L342-L350` (`load`), with `xtask/src/walk.rs:L34-L38` (`shown`)
- **What the code does:** `load` reads manifests only from files whose shown path `ends_with("/Cargo.toml")`. `shown` strips the root prefix, so the root manifest's shown path is `Cargo.toml`, with no slash, and it is skipped by both `read_manifest` and `unread_lines`.
- **Why it is a fault / suboptimal:** Skipping it avoids judging a virtual manifest as a nameless crate, but it also means the one manifest where `[workspace.dependencies]` and `[patch]` are legal is never read: the doc of `unread_lines` (`manifest.rs:L68-L74`) promises that a `[workspace.dependencies]` header is reported, and that promise holds only in member manifests (where Cargo would not honour it anyway). The exclusion rests on a string spelling, not on a stated rule.
- **Human-idiomatic alternative:** Treat the root manifest explicitly: read its `[workspace.dependencies]` and `[patch]` tables (and report what cannot be followed), and skip only the parts-table judgement of its missing `[package]`.
- **Verification hint:** With root `"."`, `walk::shown(".", "./Cargo.toml")` returns `"Cargo.toml"`; `"Cargo.toml".ends_with("/Cargo.toml")` is false, so `gate.rs:L346` filters it out. Test `gate_cases.rs:L343-L395` puts `[workspace.dependencies]` in a member manifest, not the root.

### DEEP_TOOLING-09 Fault planting compares the working tree with the tip of `main`, not with where the change left `main`
- **Category:** C15
- **Severity:** Medium
- **Surface:** Private
- **Location:** `xtask/src/faults.rs:L87-L98` (`write_change_diff`)
- **What the code does:** It runs `git diff --no-color --no-ext-diff --default-prefix main --` in `root` and gives the output to `cargo mutants --in-diff` (`FAULT_PLANTING_ARGS`, `L40-L51`). Its comment (`L65-L68`) says this is "what is committed on the branch, and staged and unstaged edits".
- **Why it is a fault / suboptimal:** `git diff main` compares `main`'s current tree with the working tree. Once `main` has moved on since the branch was made (the lead merging other worktrees, roster A7), the diff also holds `main`'s newer edits in reverse: a line `main` changed from `a` to `b` appears as `-b +a`, so `cargo-mutants` plants faults in line `a`, which this change never touched, and code `main` deleted appears as added. That contradicts the 2026-12-04 ruling quoted at `L4-L9` and BUILD_GUIDE B3 ("only in the code a change touches"): the Deep gate tests more code than the change, which can push it over its 180 s budget or fail it on survivors in other people's code, and the failure is reported as this change's.
- **Human-idiomatic alternative:** Diff the working tree against the merge base of `HEAD` and `main` (find the merge base first, then diff that commit against the working tree), so only the change's own lines are in scope.
- **Verification hint:** Scenario: branch `work` from `main`; commit on `main` a change of one line in `crates/numbers/src/lib.rs` from `a` to `b`; on `work` change a different file. `write_change_diff` on `work` produces a hunk for `crates/numbers/src/lib.rs` with `+a`. The only repository case (`faults_cases.rs:L262-L301`) never advances `main` after branching.

### DEEP_TOOLING-10 The gate judges every `Cargo.toml` on disk, not the workspace's members, so the separate `desktop` workspace fails the parts and lint checks
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/gate.rs:L332-L356` (`load`), `xtask/src/walk.rs:L22-L31` (`text_files`), judged by `xtask/src/parts.rs:L190-L203` (`check`)
- **What the code does:** `load` takes every walked file named `Cargo.toml` below the top folder as a crate to judge. The root `members` list (`Cargo.toml:L3`) is never read.
- **Why it is a fault / suboptimal:** CODE_STANDARD section 2 says "Every crate in the workspace takes the shared list ... A crate that leaves this out fails the gate." `desktop/Cargo.toml` declares its own `[workspace]` (`L31`) and is not a member, yet the gate judges it: it has no `[lints]` table, so `check` reports `verity-c11: does not take the shared lint list` and `verity-c11: not in the parts table (H8)` on every run while `desktop/` is present. The saved map shows the same scope (`maps/ARCHITECTURE.md:L38-L39` lists `verity-c11` and `carbon20-probe`, neither a member). Any scratch or vendored crate left in the folder is judged the same way, and the gate gives no way to tell "not ours to judge" from "breaks the rule".
- **Human-idiomatic alternative:** Read the root `members` list (or `cargo metadata`, if a ruling allows running it) and judge those manifests; report any other `Cargo.toml` found as a separate, named finding so its status is decided once.
- **Verification hint:** Read `desktop/Cargo.toml` (no `[lints]`, `name = "verity-c11"`); walk `gate.rs:L344-L349`: its shown path `desktop/Cargo.toml` ends with `/Cargo.toml`, so it is read; `parts::check` pushes `LintsNotInherited` (`parts.rs:L193-L197`) and `UnknownPart` (`L198-L202`). Inferred: the Quick gate cannot pass on this snapshot while `desktop/` is present.

### DEEP_TOOLING-11 The time budget is compared in whole seconds rounded down, so a gate up to just under one second over budget passes
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/gate.rs:L187` and `L242-L244` (`run_gate`, `is_over_budget`)
- **What the code does:** `let seconds = started.elapsed().as_secs();` truncates, and `is_over_budget` returns `seconds > limit`.
- **Why it is a fault / suboptimal:** BUILD_GUIDE B3 (ruled) says "Going over it fails". A Quick gate that takes 30.9 s against a 30 s budget gives `seconds == 30`, `30 > 30` is false, and the gate passes. The edge is small, but the budgets are small too (30 s, 60 s), so the allowance is up to about 3 % of the Quick budget and is not stated anywhere.
- **Human-idiomatic alternative:** Compare the `Duration` with the limit as a `Duration` (or round up), and keep whole seconds only for the printed line.
- **Verification hint:** `Duration::from_millis(30_900).as_secs() == 30`; `is_over_budget(30, 30) == false` (`gate.rs:L243`).

### DEEP_TOOLING-12 Files are skipped silently by folder name at any depth and by a case-sensitive extension list that disagrees with `is_rust_source`
- **Category:** C15
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/walk.rs:L12`, `L15`, `L59-L77` (`SKIPPED_FOLDERS`, `TEXT_KINDS`, `sort_entry`) and `L41-L45` (`is_rust_source`)
- **What the code does:** `sort_entry` skips any folder named `target` or `.git` wherever it is, and keeps a file only if its extension is exactly `rs`, `toml` or `md`. `is_rust_source`, used by hygiene and the item map, compares the extension ignoring case.
- **Why it is a fault / suboptimal:** A source folder named `target` (for example a module `src/target/`) is left out of hygiene, the parts reader and the maps with no line in the output; BUILD_GUIDE B5 means only each worktree's top-level build folder needs skipping. The case-insensitive test in `is_rust_source` suggests `.RS` files were meant to be checked, but the walk never returns them, so the two rules have already drifted.
- **Human-idiomatic alternative:** Skip only `<root>/target` and `<root>/.git` by path, and use one extension rule (shared with `is_rust_source`) in the walk.
- **Verification hint:** Read `walk.rs:L65` (`SKIPPED_FOLDERS.contains(&name)` on the bare file name, at any depth) and `walk.rs:L74` (`TEXT_KINDS.contains(&kind)`, exact match) against `walk.rs:L44` (`eq_ignore_ascii_case("rs")`).

### C16 Boundary and trust checks

### DEEP_TOOLING-13 The lead-only guard's list of history-changing git words misses commands that move a branch
- **Category:** C16
- **Severity:** Medium
- **Surface:** Private
- **Location:** `xtask/src/hook.rs:L32-L46` (`HISTORY_WORDS`) and `L95-L104` (`history_change`)
- **What the code does:** `history_change` returns a word only when the command contains `git` and one of `commit`, `commit-tree`, `merge`, `pull`, `push`, `rebase`, `cherry-pick`, `revert`, `am`, `reset`, `update-ref` as whole words. The list's own comment (`L32-L33`) says these are "The git commands that make a commit or move a branch."
- **Why it is a fault / suboptimal:** Several ordinary git commands move a branch without any of those words: `git branch -f main <commit>`, `git checkout -B main <commit>`, `git switch -C main <commit>`, `git fetch origin main:main`, and `git stash` (which writes commits to `refs/stash`). For a subagent's request each of these reaches `main.rs:L56-L58`, gets `None`, and is allowed. `update-ref` is in the list, so moving a ref was meant to be caught; `git branch -f` does the same thing. The documented known limits (`L89-L92`) name only commands assembled at run time and scripts. Roster A7 (ruled) is "No agent commits, merges or pushes", and roster section 7 says a commit not made by the lead is blocked. A non-git command that merges (`gh pr merge`) is also not caught because `git` is required as a whole word (`L97`).
- **Human-idiomatic alternative:** Recognise the git subcommand (the first word after `git` and its global options) and block by subcommand plus the flags that move refs (`branch -f/-D/-M`, `checkout -B`, `switch -C`, `fetch` with a `:` refspec, `stash`, `tag`, `notes`, `replace`, `filter-branch`), and add the other front ends the agents can reach; or invert the rule and allow only a short list of read-only subcommands for subagents.
- **Verification hint:** Feed `history_change` the request `{"tool_name":"Bash","tool_input":{"command":"git branch -f main HEAD~3"},"agent_id":"a1"}`: `text_field` returns the command, `is_whole_word(.., "git")` is true, no word of `HISTORY_WORDS` is a whole word in it, so the function returns `None` and `run_guard` exits 0 (`main.rs:L56-L58`). A grep of `xtask/tests/cases/*.rs` for `branch -f`, `checkout -B`, `switch -C`, `stash` and `gh pr` found no case.

### DEEP_TOOLING-14 Every guard path other than an explicit block lets the action through, including an unknown guard name, an unreadable request and a failed write
- **Category:** C16
- **Severity:** Low
- **Surface:** Private
- **Location:** `xtask/src/main.rs:L35-L69` (`run_guard`), especially `L37` and `L67`; `xtask/src/report.rs:L23-L25` (`warn`)
- **What the code does:** `run_guard` reads stdin with `read_to_string(...).unwrap_or_default()`, so a read error (including input that is not UTF-8) becomes an empty request that matches nothing; an unrecognised guard name falls to `_ => ExitCode::SUCCESS` with no message; `warn` uses `eprintln!`, which panics if the error stream cannot be written, ending the process with Rust's panic code instead of 2.
- **Why it is a fault / suboptimal:** `run_guard`'s own comment (`L33-L34`) says the tooling treats only exit code 2 as "block". So a mistyped or renamed guard in the hook settings (not in the snapshot), an unreadable request, or a panic while writing the reason all let the action pass with no trace. Roster section 7 requires a guard to be tried before it is called enforced, which may catch a mistyped name once, but nothing catches a guard renamed later on one side only.
- **Human-idiomatic alternative:** Treat an unknown guard name and an unreadable request as a block with a reason (exit 2), and write the reason with a fallible write whose failure still exits 2.
- **Verification hint:** Run-free walk: `["hook", "gate_lock"]` (underscore) reaches `main.rs:L67` and returns `ExitCode::SUCCESS` whatever stdin holds; stdin with an invalid UTF-8 byte makes `L37` yield `""`, and every guard's matcher returns `None` on `""`.

## Incidental observations outside my categories

- `crates/document/src/story.rs` has 467 lines, `crates/text-seam/src/cursor.rs` 601, `crates/record/src/publication_session.rs` 446, `crates/record/src/append.rs` 418 (counted with `wc -l`); `xtask/src/hygiene.rs:L74` would report each against H9, so the gate is not green on this snapshot.
- `xtask/src/gate.rs:L307-L312` checks `maps/ITEMS.md`, which is not in the snapshot; `maps/ARCHITECTURE.md:L39` lists `carbon20-probe`, whose manifest is not in the snapshot (saved maps do not match this tree).
- `xtask/src/error.rs:L31` usage text omits the `hook` command that `xtask/src/main.rs:L20` accepts.
- `xtask/src/hygiene.rs:L14-L19` leftover words are case-sensitive and spacing-sensitive (`Todo`, `todo! (` are not found).
- `xtask/src/proofs.rs:L68` passes `--locked`; the other cargo steps in `xtask/src/gate.rs:L92-L141` do not.
- `xtask/src/hook.rs:L23-L30`: the first match wins, so a request naming the `-design-app` old folder is reported as the `-design` folder.
- `xtask/src/gate.rs:L282-L284` Quick runs `clippy --workspace` over every crate, while BUILD_GUIDE B2 (proposed) says Quick checks the changed crate and its users.
- `crates/cli/src/output.rs:L95-L99` re-checks the operation name that `crates/cli/src/lib.rs:L124` already checked against `Capture::PROJECT_READ_NAMES`, a second list in Door (`crates/door/src/discovery.rs:L55`, `L60-L73`).

## Instructions found in files (not followed)

- `maps/ARCHITECTURE.md:L3` "Do not edit by hand." (not edited; nothing in the snapshot was edited except this report).
- `xtask/src/gate.rs:L80` message "delete target/gate.lock by hand" and `xtask/src/gate.rs:L377` message "run `cargo xtask maps`": program output text, not acted on.
- `xtask/src/faults.rs:L68-L69` and BUILD_GUIDE B8: new files are added to git before the gate; not acted on (no git in this audit).
- `desktop/Recheck.ps1` exists; not opened and not run.

## What I could not check by reading

- Files not in the snapshot: `clippy.toml`, `deny.toml`, `rust-toolchain.toml`, `rustfmt.toml`, the `typos` configuration, `gate-budget.txt`, `.cargo/` (including `.cargo/approved-survivors.txt`, which `xtask/src/exemptions.rs:L13` includes at build time), and `.claude/settings.json` (which guard names the hooks call and with which tool matchers). Whether `cargo deny check bans sources` would catch the rename in DEEP_TOOLING-07 depends on `deny.toml`, which I could not read.
- `cargo-mutants` behaviour: which exit code it gives when missed mutants and timeouts occur together (`exemptions.rs:L15-L20` assumes 2 means "only missed"), whether every log file starts with `"\n*** "` (`exemptions.rs:L62`), and that an empty `--in-diff` file passes (`faults.rs:L133-L134`). `cargo-machete`'s exit code when it finds unused dependencies.
- The JSON the hook tooling actually sends (field names `cwd`, `tool_name`, `agent_id`, `agent_type`, `file_path`); I took them from the comments in `hook.rs`.
- Where agent worktrees live. If they are nested inside the main checkout, the walk (`walk.rs`) would judge them and the nearest-lock search (`hook.rs:L158-L160`) would block them from a gate in the outer checkout; I found no statement of their location.
- Windows path handling in the hook (drive-relative paths, `/c/...` spellings) was reasoned about only, not tried.
- Whether `Capture::open` errors other than a missing file reach `open_failure` (I read only `door/src/lib.rs:L144-L158`).

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 4 |
| Low | 10 |

| Category | Findings |
|---|---|
| B7 | 0 |
| B8 | 2 (DEEP_TOOLING-01, -02; Low) |
| B9 | 0 |
| B10 | 0 |
| B11 | 0 |
| B12 | 2 (DEEP_TOOLING-03 Low, Published; -04 Low) |
| C13 | 1 (DEEP_TOOLING-05 Medium) |
| C14 | 1 (DEEP_TOOLING-06 Low) |
| C15 | 6 (DEEP_TOOLING-07 Medium, -09 Medium; -08, -10, -11, -12 Low) |
| C16 | 2 (DEEP_TOOLING-13 Medium; -14 Low) |
