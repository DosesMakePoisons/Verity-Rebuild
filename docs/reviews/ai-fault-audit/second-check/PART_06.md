# PART_06: second check of SWEEP_4A-01..17 and DEEP_TOOLING-01..14

**Who asked and why (roster A9):** the owner asked on 2026-12-18 to make sure every criticism in the AI-written
fault audit is sound, and to recommend how to fix each sound one, without changing the code.

**Model:** Opus 5.5 (`claude-opus-5-5`), as my system prompt names it. Static reading only: nothing built, run or
tested; git used read-only (status, diff, ls-files, remote, worktree list).

**Files read (live tree):** `docs/CODE_STANDARD.md` (whole); `docs/BUILD_GUIDE.md` sections 9, 19, 20, 21, 22;
`docs/AGENT_ROSTER.md` sections 2 and 7; `.claude/settings.json`; `.codex/hooks.json`, `.codex/run-guard.cmd`,
`.codex/guard.py` (by search); `.cargo/config.toml`, `.cargo/mutants.toml`, `.cargo/approved-survivors.txt` (head
and tail); root `Cargo.toml`, `deny.toml`, `.gitattributes`, `desktop/Cargo.toml`,
`experiments/c11-incremental/negative/check/Cargo.toml`, `crates/record/Cargo.toml` (search); every file of
`xtask/src`; `crates/cli/src/{lib,main,output}.rs`; `crates/cli/tests/cases.rs`; the parts of
`xtask/tests/cases/{gate,tree,hook,exemption,faults,manifest,lead}_cases.rs` the findings cite;
`crates/door/src/discovery.rs:50-75` and `Facts` producers by search; `target/mutants.out/log/xtask__src__budget.rs_line_34_col_5.log`
and `missed.txt` (a real cargo-mutants log, 2026-12-04); `docs/plans/STUDIO_SHARED_TOOLS_2026-12-17.md` (search);
the owner's memory notes on rulings and worktree guards.

**How the guards are wired (settles "fails open"):** `.claude/settings.json` runs
`$CLAUDE_PROJECT_DIR/target/debug/xtask.exe hook old-code|gate-lock|lead-only` on PreToolUse, and maps every exit
code other than 0 and 2 (a missing binary, a panic's 101) to exit 2, i.e. block. `.codex/guard.py` calls the same
three names, always sends `cwd`, and `run-guard.cmd` also turns any other failure into exit 2. So today: a crash
fails closed; only an *unknown name* or an *empty/unreadable request* would fail open, and neither wiring produces
one.

## Summary table

| ID | filed | verdict | my severity | ruling first? |
|---|---|---|---|---|
| SWEEP_4A-01 | Medium | sound | Medium | no |
| SWEEP_4A-02 | Medium | sound (latent) | Low | no |
| SWEEP_4A-03 | Low | sound (latent) | Low | no |
| SWEEP_4A-04 | Low | sound | Low | no |
| SWEEP_4A-05 | Low | sound | Low | no |
| SWEEP_4A-06 | Low | partly sound | Low | no |
| SWEEP_4A-07 | Low | partly sound | Low | yes (rows arm only, if output changes) |
| SWEEP_4A-08 | Low | sound | Low | no |
| SWEEP_4A-09 | Low | sound | Low | yes |
| SWEEP_4A-10 | Low | sound | Low | no |
| SWEEP_4A-11 | Low | partly sound | Low | no |
| SWEEP_4A-12 | Low | partly sound | Low | no |
| SWEEP_4A-13 | Low | partly sound | Low | no |
| SWEEP_4A-14 | Low | sound | Low | no |
| SWEEP_4A-15 | Low | sound | Low | no |
| SWEEP_4A-16 | Low | sound | Low | no |
| SWEEP_4A-17 | Low | sound | Low | yes (X2, X4 proposed) |
| DEEP_TOOLING-01 | Low | sound | Low | no |
| DEEP_TOOLING-02 | Low | sound | Low | yes |
| DEEP_TOOLING-03 | Low | partly sound | Low | yes |
| DEEP_TOOLING-04 | Low | sound (latent) | Low | no |
| DEEP_TOOLING-05 | Medium | sound | Medium | yes |
| DEEP_TOOLING-06 | Low | sound (latent) | Low | no |
| DEEP_TOOLING-07 | Medium | partly sound | Low | no |
| DEEP_TOOLING-08 | Low | sound (latent) | Low | no |
| DEEP_TOOLING-09 | Medium | sound | Medium | no |
| DEEP_TOOLING-10 | Low | sound | Medium | yes |
| DEEP_TOOLING-11 | Low | sound | Low | no |
| DEEP_TOOLING-12 | Low | partly sound | Low | no |
| DEEP_TOOLING-13 | Medium | partly sound | Medium | yes (only for the allow-list form) |
| DEEP_TOOLING-14 | Low | partly sound | Low | no |

Counts: sound 21, partly sound 10, unsound 0, unresolved 0 (one sub-claim of DEEP_TOOLING-13 unresolved, see there).

## Per-finding sections

### SWEEP_4A-01 A lock that cannot be written turns the B7 edit guard off
- **Verdict:** sound.
- **Evidence:** `xtask/src/gate.rs:68-74` (`GateLock::take`) only prints on a failed `fs::write` of `target/gate.lock`; `run_gate` goes on (`gate.rs:167`); the guard sees a gate only by that file (`hook.rs:109-111`). `faults.rs:116-118` does `create_dir_all` for its own file; `take` does not. The only lock case makes `target` first (`gate_cases.rs:52`).
- **Reach:** live but narrow. `cargo xtask gate` normally builds xtask into `<root>/target` first, so the folder exists; it is absent when the gate runs with an external `CARGO_TARGET_DIR` in a fresh tree, which the current plan's isolated snapshots do (`STUDIO_SHARED_TOOLS_2026-12-17.md:589`). Any other write failure (permissions, antivirus) also reaches it.
- **Severity:** Medium (agree).
- **Fix:** in `GateLock::take`, `fs::create_dir_all(root.join("target"))` before the write, and return `Result<Self, GateError>` so `run_gate` stops with `GateError::Io` when the lock still cannot be written (B7 is ruled; failing closed fits it). Test: in `gate_lock_cases`, a second fixture with no `target` folder; expect `gate_is_running == true` after `take`. Fails today, passes after.
- **Duplicate of:** none.

### SWEEP_4A-02 An unknown guard name lets every request through
- **Verdict:** sound as a reading; latent.
- **Evidence:** `xtask/src/main.rs:67` `_ => ExitCode::SUCCESS`, while unknown gate words give `GateError::Usage` (`main.rs:21`). Both wirings (`.claude/settings.json`, `.codex/guard.py:32-38`) pass exactly `old-code`, `gate-lock`, `lead-only`.
- **Reach:** latent: needs a later rename on one side only. The wrappers' "missing or crashed" net does not catch it, because exit 0 is a pass.
- **Severity:** Low (filed Medium): no route today.
- **Fix:** in `run_guard`, replace the wildcard arm with `report::warn("blocked: unknown guard {guard}; check the hook settings")` and return exit 2; better, match the word into a small enum before reading stdin. Test: a `tree_cases` program case `["hook", "gate_lock"]` with an empty request expects exit 2; today it is 0.
- **Duplicate of:** DEEP_TOOLING-14 (that part).

### SWEEP_4A-03 Guards pass on an unreadable request or no working folder
- **Verdict:** sound as a reading; latent.
- **Evidence:** `main.rs:37` `read_to_string(stdin()).unwrap_or_default()`; `hook.rs:180-185` (`request_folder`) falls back to `current_dir()` then `PathBuf::default()`. Claude Code's hook input always carries a top-level `cwd` and is UTF-8 JSON; `guard.py` always adds `cwd`.
- **Reach:** latent: neither wiring sends unreadable input or omits `cwd`.
- **Severity:** Low (agree).
- **Fix:** in `run_guard`, on `Err` from the read, warn "blocked: the request could not be read" and exit 2; in `request_folder`, return `Option<PathBuf>` and have `shell_folder`/`edited_path` callers block on `None` for the gate-lock guard. Keep "an empty request passes" (`lead_cases.rs:356`) only if the owner wants it; an empty request is equally unreal. Test: program case feeding the byte `0xFF` expects exit 2.
- **Duplicate of:** DEEP_TOOLING-14 (that part).

### SWEEP_4A-04 Exemption parsing collapses to "no exemption" silently
- **Verdict:** sound.
- **Evidence:** `xtask/src/exemptions.rs:40-41` `.collect::<Option<_>>().unwrap_or_default()` empties the set if one `MISSED` line lacks ` in `; `exemptions.rs:42` then gives `Ok(false)`, ignored at `exemptions.rs:27`.
- **Reach:** latent (needs a cargo-mutants output change); fails closed, so only diagnosis suffers.
- **Severity:** Low (agree).
- **Fix:** make `matches_rulings` return a small reason enum (`Unparsed(line)`, `NamesDiffer`, `NotRuled(name)`, `Verified`) and print the non-verified reason in `apply` as the `Err` arm already does. Test: an `exemption_cases` case whose output has `MISSED name` with no ` in ` and asserts the step stays failed (already true) and, if the reason is exposed through the step's output, that the output names the unparsed line.
- **Duplicate of:** none.

### SWEEP_4A-05 An unreadable saved map is reported as "out of date"
- **Verdict:** sound.
- **Evidence:** `xtask/src/gate.rs:374` `fs::read_to_string(..).unwrap_or_default()`; every other read in `load` maps to `GateError::Io` (`gate.rs:336`).
- **Reach:** latent (a permissions or encoding fault on `maps/`).
- **Severity:** Low (agree).
- **Fix:** in `static_failures`, match the read: `NotFound` keeps the "out of date" line; any other error pushes `maps/{name} could not be read: {cause} (M2)`. This keeps the function's `Vec<String>` shape. Test: hard to make portably (unreadable file); a case with a map path that is a folder (read fails with a non-NotFound error on both systems) expects the new line.
- **Duplicate of:** none.

### SWEEP_4A-06 The walk skips every folder named `target`, the guard only the top one
- **Verdict:** partly sound. The two rules do differ (`walk.rs:12`, `walk.rs:65` against `hook.rs:172`, pinned by `hook_cases.rs:302`). But the any-depth skip is load-bearing today: `desktop/target` (desktop's own build folder) holds generated `.rs` files, so the proposed "skip only `root/target`" would pull build output into hygiene and the maps. No tracked path contains a `target` folder.
- **Evidence:** `find desktop/target -name '*.rs'` finds files; `git ls-files | grep target` finds none.
- **Reach:** latent (a source module folder named `target`).
- **Severity:** Low (agree).
- **Fix:** keep the walk's purpose ("never read a Cargo build folder") but state it: skip a folder named `target` only when its parent holds a `Cargo.toml` (a build folder beside a manifest). The two definitions answer different questions and need not be shared. Test: `tree_cases` adds `crates/x/src/target/a.rs` (read) beside `crates/x/Cargo.toml` + `crates/x/target/b.rs` (skipped).
- **Duplicate of:** DEEP_TOOLING-12 (folder part).

### SWEEP_4A-07 Impossible states handled again
- **Verdict:** partly sound. Sound: `crates/cli/src/lib.rs:82` (`Help|Version` reach `execute` only with no path, `lib.rs:56-58`, `lib.rs:147`); `output.rs:95-100` re-finds the name `parse` checked (`lib.rs:124`) though the lookup itself is needed to print the operation; `output.rs:187` (mirrors Door's own `lines.rs:141`); `require_root` runs at `gate.rs:166` and again in `load` (`gate.rs:333`). Unsound: `maps.rs:89` `.unwrap_or(line)` is the price of the denied `unwrap_used` lint, not a defensive check.
- **Reach:** comment/shape only; unreachable arms exit 3 with nothing printed if ever reached.
- **Severity:** Low (agree).
- **Fix:** shape `Run` as `enum Run { About { version: bool }, Open { path, command } }` so `execute` has no Help/Version arm (no output change). For `rows`, the owner's 2026-12-10 ruling says an unreachable branch is a `working_fault` refusal: ruling first on whether the CLI may print one (changes published output). Keep both `require_root` calls; the first runs before the lock on purpose.
- **Duplicate of:** DEEP_TOOLING-03 (cli arms).

### SWEEP_4A-08 The rustix approval lives in the manifest reader and reports as "unread"
- **Verdict:** sound.
- **Evidence:** `xtask/src/manifest.rs:131-133` and `152-156` push rustix lines to `unread`; `is_approved_rustix` `manifest.rs:166-174`; `place(&path)` computed twice (`manifest.rs:152`, `157`). The H14 approval of the consumer is `parts.rs:32`. An unapproved rustix line prints "cannot read ..., so its uses cannot be judged (H8)" (`parts.rs:165-170`), though it was read.
- **Reach:** live message only when someone changes the pin; the gate still fails, so no wrong pass.
- **Severity:** Low (agree).
- **Fix:** let the reader record each outside dependency's place and declaration text; move the pin into `parts.rs` as data beside `APPROVED_OUTSIDE_CODE` (consumer, crate, target key, declaration) with its own `Violation::UnapprovedDeclaration` naming H14. Test: tighten `record_rustix_approval_is_limited_to_the_linux_pin` (`manifest_cases.rs:342-361`) to expect that exact violation per changed manifest; today it accepts either message.
- **Duplicate of:** none.

### SWEEP_4A-09 `--lines` detected twice
- **Verdict:** sound.
- **Evidence:** `crates/cli/src/lib.rs:41` scans all arguments; `parse` keeps its own flag over the tail (`lib.rs:94-101`). They differ only when `--lines` is the command word: `verity --lines` answers `unknown_command` in line mode on stdout.
- **Reach:** live edge, harmless today.
- **Severity:** Low (agree).
- **Fix:** have `parse` return the mode with both outcomes, e.g. `struct Parsed { lines: bool, run: Result<Run, NotAsked> }`, and build `Output` from it. Ruling first: whether `verity --lines` with no command should still answer in line mode (a command-line behaviour, published). If yes, `parse` sets `lines` when the command word is `--lines`, and nothing visible changes. Test: a `cli` case `["--lines"]` pinning the chosen stream.
- **Duplicate of:** DEEP_TOOLING-02.

### SWEEP_4A-10 The Deep step list copies Full
- **Verdict:** sound.
- **Evidence:** `xtask/src/gate.rs:285-303`: Deep repeats Full's seven entries and adds `KNOWN_FLAWS`. B2 (proposed) defines Deep as Full plus more.
- **Reach:** shape only; a step added to Full alone would make Deep run less.
- **Severity:** Low (agree).
- **Fix:** `Level::Deep => { let mut list = commands(Level::Full); list.push(KNOWN_FLAWS); list }`. No behaviour changes, so no test fails before; the structural change removes the drift. If a pin is wanted, expose step names through a public `step_names(level)` and add a `gate_cases` case that Deep's list starts with Full's.
- **Duplicate of:** none.

### SWEEP_4A-11 A newline constant written as a literal line break
- **Verdict:** partly sound. The ceremony is real (`xtask/src/maps.rs:13-15`, used at `maps.rs:107`). The CRLF risk is unsound: `.gitattributes` is `* text=auto eol=lf` (`git ls-files --eol` shows `i/lf w/lf` for this file), and the gate's own H13 check fails any `.rs` holding a carriage return (`hygiene.rs:25`).
- **Reach:** comment/clarity only.
- **Severity:** Low (agree).
- **Fix:** in `push_line`, `out.push_str(line); out.push('\n');` and delete `NEWLINE`. (`writeln!` into a `String` returns a `Result` that may not be dropped with `let _ =`, so `push('\n')` is the plainer choice.) The saved maps must come out byte-identical; the existing "maps up to date" gate check proves it.
- **Duplicate of:** none.

### SWEEP_4A-12 The exemption test builds its log from the rulings file
- **Verdict:** partly sound. True that the log is built from `RULINGS` (`exemption_cases.rs:29-32`) and only the first record is tried. But the shape is right: the real log `target/mutants.out/log/xtask__src__budget.rs_line_34_col_5.log` starts `\n*** name\n\n*** mutation diff:\n` and the diff ends `\n` before `\n\n*** `, exactly what the test writes. The trailing-newline worry does not hold today: `.cargo/approved-survivors.txt` ends with one newline, so the last record ends like the others.
- **Reach:** test gap.
- **Severity:** Low (agree).
- **Fix:** in `exact_survivor_cases`, loop over every record of `RULINGS` (each accepted alone), and add one reviewed copy of a real log header as a fixture (X7) checked by `mutation_record`. Fails before only if a record is malformed; it pins all six records.
- **Duplicate of:** none.

### SWEEP_4A-13 Constant-equals-its-literal cases
- **Verdict:** partly sound. In `fault_scope_cases` (`faults_cases.rs:99-145`) the `windows(2)` case is implied by the full-list case, and the `--jobs 6`, `DIFF_FILE` and `step_name` pins are change detectors. But pinning `BASE_BRANCH == "main"` and `--in-diff` pins ruled values (B3, 2026-12-04), and `deep_proof_commands` (`gate_cases.rs:151-178`) catches a proof silently dropped from `PROOFS`, which B2 cares about; those are not tautologies.
- **Reach:** test clarity.
- **Severity:** Low (agree).
- **Fix:** drop the `windows(2)` case; relabel the full-list case as a pin of the step's arguments rather than citing the ruling for `--jobs 6`. Keep `deep_proof_commands`. No failing test involved.
- **Duplicate of:** none.

### SWEEP_4A-14 A guard case passes for another reason than its name
- **Verdict:** sound.
- **Evidence:** `tree_cases.rs:257-258` sends a `Bash` request with no `cwd`; `hook::shell_folder` (`hook.rs:134-143`) treats it as a shell command in the program's folder `free`, so `gate_lock_reason` returns at `main.rs:74-79` and never reaches the no-`file_path` branch (`main.rs:81`).
- **Reach:** test gap.
- **Severity:** Low (agree).
- **Fix:** change the request to a non-shell one with no path and `cwd` in the locked worktree, e.g. `{"cwd":"<locked>","tool_name":"Edit","tool_input":{"old_string":"a"}}`, expecting 0. Planting a fault in `main.rs:81` (`?` replaced by blocking) then fails it.
- **Duplicate of:** none.

### SWEEP_4A-15 CLI tests miss `not_text` and a failing error stream
- **Verdict:** sound.
- **Evidence:** `not_text` appears only at `crates/cli/src/lib.rs:154`; no case passes a non-UTF-8 argument. `output_failure_overrides_success` (`cases.rs:227-234`) breaks only `out`, with `err` as `io::sink()`.
- **Reach:** test gap.
- **Severity:** Low (agree).
- **Fix:** in `crates/cli/tests/cases.rs`, add a `not_text` case built per platform (`std::os::windows::ffi::OsStringExt::from_wide(&[0xD800])`, `std::os::unix::ffi::OsStringExt::from_vec(vec![0xFF])`) expecting exit 2; and a syntax refusal (`["ask"]`, exit 2) run with a `Broken` `err`, expecting 3. (A missing-file refusal already exits 3, so it would not show the override.)
- **Duplicate of:** none.

### SWEEP_4A-16 Stale used-by lists
- **Verdict:** sound.
- **Evidence:** `report.rs:6` omits `exemptions.rs` (uses `report`, `exemptions.rs:9`); `steps.rs:4` omits `proofs.rs` and `exemptions.rs` (`proofs.rs:6`, `exemptions.rs:10`); `walk.rs:3` omits `maps.rs` and `hygiene.rs` (`maps.rs:11`, `hygiene.rs:7`).
- **Reach:** comment only.
- **Severity:** Low (agree).
- **Fix:** owner rewrites (H11). Corrected lists: `report.rs`: `gate.rs`, `steps.rs`, `faults.rs`, `exemptions.rs`, `main.rs`. `steps.rs`: `gate.rs`, `faults.rs`, `proofs.rs`, `exemptions.rs`, and the test cases (`exemption_cases.rs`, `gate_cases.rs`). `walk.rs`: `gate.rs`, `maps.rs`, `hygiene.rs`, and the test cases (`tree_cases.rs`).
- **Duplicate of:** none. See NEW-06-1 and NEW-06-2 for two more.

### SWEEP_4A-17 Test cases drift from the named-case convention
- **Verdict:** sound.
- **Evidence:** `crates/cli/tests/cases.rs` uses bare `assert!` in seven tests and stops at the first failure; the table at `cases.rs:178-200` names no rules. `manifest_cases.rs:342-361` asserts in a loop with the manifest text as message.
- **Reach:** test clarity.
- **Severity:** Low (agree).
- **Fix:** move the cli table to the `expect`/`finish` collect-then-report shape the xtask suite uses (`xtask/tests/cases.rs:40-52`), each case named with its rule; same for the rustix loop. Ruling first: X2 and X4 are proposed, and whether they bind an outside item's tests (`crates/cli`) is unruled; X1 (ruled) is already met by the table.
- **Duplicate of:** none.

### DEEP_TOOLING-01 `passed` shadows `exit_code` and is overwritten elsewhere
- **Verdict:** sound.
- **Evidence:** `xtask/src/steps.rs:18-29` holds both; `steps.rs:53` sets `passed`; `exemptions.rs:25` sets it true while `exit_code` stays `Some(2)`; `proofs.rs:105` sets it false while `exit_code` may be `Some(0)`. `gate::step_failures` reads only `passed` (`gate.rs:230-236`).
- **Reach:** latent (no reader of `exit_code` after an override today).
- **Severity:** Low (agree).
- **Fix:** replace `passed` with a `verdict` enum (`Passed`, `Failed`, `PassedByRuling`, `NoProofRan`) set by `run`, `exemptions::apply` and `require_result`, keeping `exit_code` as evidence; `step_failures` and `say_step` match on it. Behaviour unchanged; the existing exemption and proof cases keep passing and can assert the new verdicts.
- **Duplicate of:** none.

### DEEP_TOOLING-02 `--lines` decided twice
- **Verdict:** sound (same fault and evidence as SWEEP_4A-09).
- **Evidence:** `crates/cli/src/lib.rs:41` against `lib.rs:94-101`.
- **Reach / Severity:** live edge; Low.
- **Fix:** as SWEEP_4A-09.
- **Duplicate of:** SWEEP_4A-09.

### DEEP_TOOLING-03 Exit code 3 covers several outcomes
- **Verdict:** partly sound. "Four things" overstates: two of them (`lib.rs:82`, `output.rs:187`) are unreachable. The other two, open refusal and output failure, share 3 by design (`lib.rs:33` documents "3 for file or output failure"). Real: in `--lines` mode an open refusal prints `outcome: refused` (`output.rs:72`) yet exits 3, while other refusals exit 1 (`output.rs:159`), and tests pin it (`crates/cli/tests/cases.rs:204-205`).
- **Reach:** live (published contract).
- **Severity:** Low (agree).
- **Fix:** ruling first: should a file the door refuses to open exit 1 (a refusal) or stay 3 (a file failure)? If 1, change `open_failure`'s return and the two test lines; if 3, add an `outcome:` value that says "not opened" rather than "refused". Remove the unreachable arms as in SWEEP_4A-07.
- **Duplicate of:** SWEEP_4A-07 (unreachable arms).

### DEEP_TOOLING-04 `run_gate(root)` runs its commands in the process folder
- **Verdict:** sound.
- **Evidence:** `xtask/src/steps.rs:38` sets no `current_dir`; `faults.rs:97` gives git `.current_dir(root)` but `faults.rs:161` runs cargo-mutants with `--in-diff target/gate-diff.txt` relative to the process; `exemptions.rs:21` reads `root/target/mutants.out` while cargo-mutants writes `--output target` relative to the process. `main.rs:13` always passes `"."`; `faults.rs:136-137` states the assumption.
- **Reach:** latent.
- **Severity:** Low (agree).
- **Fix:** add a `root: &Path` parameter to `steps::run` and set `.current_dir(root)`; pass it from `run_gate`, `Proof::run` and `plant_faults`. The `command_status_cases` test runs git in a fixture root to prove it. Delete the assumption sentence at `faults.rs:136-137`.
- **Duplicate of:** none.

### DEEP_TOOLING-05 A gate ended early leaves `gate.lock`, and the guard then blocks everything, the gate included
- **Verdict:** sound.
- **Evidence:** only `Drop` removes the lock (`gate.rs:77-83`); the guard tests bare existence (`hook.rs:109-111`, `158-160`) for every shell command and edit under the worktree, including `cargo xtask gate` and `rm target/gate.lock`; edits inside `target/` pass (`hook.rs:172`) but cannot delete. Ending the process without unwinding skips `Drop`: Ctrl-C on Windows, the owner ending a hung gate (B7 allows it), and a tool timeout (the Bash tool's default is 120 s; Deep was measured at 239-272 s).
- **Reach:** live; recovery needs the owner in a terminal.
- **Severity:** Medium (agree).
- **Fix:** hold the lock as an OS file lock: in `GateLock::take`, open the file and call `std::fs::File::lock()` (stable std since 1.89, no outside code, no `unsafe`), keep the `File` in `GateLock`; the OS releases it when the process dies. In `gate_is_running`, open and `try_lock()`: `WouldBlock` means running; success means a stale file, so say "a stale gate lock was found and ignored". Write the pid and start time into the file for the message. Ruling first: B7 is ruled; may the guard ignore a lock with no live holder, or must a person clear it? Test: a `gate_cases` case writes a plain `target/gate.lock` with no holder and expects `gate_is_running == false`; another holds a locked `File` and expects true.
- **Duplicate of:** none.

### DEEP_TOOLING-06 The walk follows links to folders
- **Verdict:** sound.
- **Evidence:** `xtask/src/walk.rs:64` uses `Path::is_dir`, which follows symbolic links and junctions; no visited set (`walk.rs:22-31`).
- **Reach:** latent: `git ls-files -s` shows no link (mode 120000) and `find -type l` finds none.
- **Severity:** Low (agree).
- **Fix:** in `list`, keep each `DirEntry`'s `file_type()` (does not follow links) and in `sort_entry` push a folder only when `is_dir()` and not `is_symlink()`; report a link as a gate failure line ("a link is not followed (H8)") or skip it silently by ruling. Test: a `tree_cases` case creating a link to `..` (`std::os::unix::fs::symlink`, or `std::os::windows::fs::symlink_dir`, which needs Developer Mode; skip with a named note when creation is refused) expects the walk to finish with the link reported.
- **Duplicate of:** none.

### DEEP_TOOLING-07 A dependency renamed with `package =` is judged by its key
- **Verdict:** partly sound. True for part-to-part renames: `verity-numbers = { package = "verity-placement", path = "../placement" }` in Shapes is recorded as `verity-numbers` (`manifest.rs:157-158`) and passes `judge` (`parts.rs:233`); `cargo-deny` ignores private crates (`deny.toml`: `private = { ignore = true }`). Not true for the outside-code example: `deny.toml` has `licenses.allow = []` with exact-version exceptions, so a renamed `serde` fails the Full gate's licence check. A crates.io crate named like a part also fails that check.
- **Evidence:** above; no member manifest uses `package =` today. The live module comment now states the limit (`manifest.rs:3-5`).
- **Reach:** latent.
- **Severity:** Low (filed Medium): needs a deliberate rename; outside code is still caught at Full.
- **Fix:** in `read_key_line`/`note_fact`, read `package` from an inline table, from `name.package = ".."`, and under `[dependencies.name]`; record the package name for judging. Report `name.workspace = true` as unread until the root table is read (DEEP_TOOLING-08). Test: a `manifest_cases` case with the Shapes rename expecting `ForbiddenUse { uses: "verity-placement" }`; today it gives none.
- **Duplicate of:** none (related to DEEP_TOOLING-08).

### DEEP_TOOLING-08 The root manifest is never read
- **Verdict:** sound.
- **Evidence:** `gate.rs:344-347` keeps files whose shown path `ends_with("/Cargo.toml")`; `walk::shown` (`walk.rs:34-38`) gives the root manifest as `Cargo.toml`. The `unread_lines` doc (`manifest.rs:68-74`) names `[workspace.dependencies]`, which only the root can use.
- **Reach:** latent: the root has no `[workspace.dependencies]` or `[patch]` today.
- **Severity:** Low (agree).
- **Fix:** in `load`, pass the root manifest to a small reader that collects `[workspace.dependencies]` (with `package`) and reports `[patch.*]` and `[replace]` lines as unread; skip only the parts-table judging of a manifest with no `[package]`. Test: a `gate_cases` fixture with `[workspace.dependencies]` in the root expecting an unread line; today none.
- **Duplicate of:** none.

### DEEP_TOOLING-09 Fault planting diffs against the tip of `main`, not the merge base
- **Verdict:** sound.
- **Evidence:** `xtask/src/faults.rs:88-98` runs `git diff ... main --`, which compares `main`'s current tree with the working tree; if `main` moved after the branch was cut, `main`'s newer edits show reversed and cargo-mutants plants faults in lines the change never touched. The ruling (B3, 2026-12-04) is "only in the code a change touches". The repository case (`faults_cases.rs:262-301`) never advances `main`.
- **Reach:** live in worktree work (e.g. `verity-rebuild-worktrees/Integration-A/Carbon21` on its own branch while `main` moves); harmless when gating uncommitted work on `main` itself.
- **Severity:** Medium (agree).
- **Fix:** use `git diff --no-color --no-ext-diff --default-prefix --merge-base main --` (diffs the working tree against the merge base; git here is 2.55, the option exists since 2.30). Update the doc at `faults.rs:65-68`. Test: in `changed_repository_cases`, after branching `work`, commit a change to `main_only.txt` on `main`, return to `work`, and expect the diff not to mention `main_only.txt`. Fails today, passes after.
- **Duplicate of:** none.

### DEEP_TOOLING-10 The gate judges every `Cargo.toml` on disk, not the members
- **Verdict:** sound.
- **Evidence:** `gate.rs:344-350` reads every walked `Cargo.toml`; the root `members` (`Cargo.toml:3`) is never read. `desktop/Cargo.toml` (own `[workspace]`, no `[lints]`, name `verity-c11`) and the tracked `experiments/c11-incremental/negative/check/Cargo.toml` (`carbon20-probe`) give `LintsNotInherited` and `UnknownPart` (`parts.rs:193-202`). The owner's plan records it: "The quick gate still flags ... lint issues for verity-c11 and carbon20-probe" (`STUDIO_SHARED_TOOLS_2026-12-17.md:204`), among 26 standing failures compared by hand.
- **Reach:** live: the Quick and Full gates cannot pass, so the commit gate is replaced by manual failure-list comparison.
- **Severity:** Medium (filed Low): reachable wrong behaviour that hides new failures among standing ones.
- **Fix:** ruling first: CODE_STANDARD section 2 binds "every crate in the workspace", which `desktop/` and `experiments/` are not, and the guide never names `desktop/`; the owner must rule whether they are judged, excluded, or joined (the plan's B11b trial). Then read `members` from the root in `load`, judge those, and report any other manifest once as a named line ("not a workspace member") or skip by ruled list. Hygiene (H9 over desktop files) needs the same scope ruling. Test: a `gate_cases` fixture with a non-member manifest.
- **Duplicate of:** none.

### DEEP_TOOLING-11 The budget is compared in whole seconds, rounded down
- **Verdict:** sound.
- **Evidence:** `gate.rs:187` `elapsed().as_secs()` truncates; `is_over_budget` is `seconds > limit` (`gate.rs:242-244`), so 30.9 s passes a 30 s budget. B3 (ruled): "Going over it fails."
- **Reach:** live, at the edge.
- **Severity:** Low (agree).
- **Fix:** make `is_over_budget(elapsed: Duration, limit: u64) -> bool { elapsed > Duration::from_secs(limit) }`, call it with `started.elapsed()`, and keep whole seconds only for the printed line. Test: in `gate_cases` (`gate_cases.rs:97-109`), add `is_over_budget(Duration::from_millis(30_001), 30) == true`; keep "exactly the budget is within it" as `Duration::from_secs(30)` → false.
- **Duplicate of:** none.

### DEEP_TOOLING-12 Folder skip at any depth; case rules disagree
- **Verdict:** partly sound. The extension drift is real (`walk.rs:74` exact `rs|toml|md` against `walk.rs:44` case-free) but no `.RS` file exists. The folder half is SWEEP_4A-06; its proposed fix (skip only the top `target`) would walk `desktop/target`'s generated `.rs` files.
- **Reach:** latent.
- **Severity:** Low (agree).
- **Fix:** compare extensions in `sort_entry` with `eq_ignore_ascii_case` through one helper shared with `is_rust_source`. Folder rule as SWEEP_4A-06. Test: `tree_cases` file `a.RS` expected in the list.
- **Duplicate of:** SWEEP_4A-06 (folder part).

### DEEP_TOOLING-13 The lead-only guard misses commands that move a branch
- **Verdict:** partly sound. The list (`hook.rs:34-46`) lacks `branch -f`, `checkout -B`, `switch -C`, `fetch a:b`, `tag`, and `git` must be a whole word (`hook.rs:97`), so `gh pr merge` passes. But the audit's `main` examples are refused by git itself while `main` is checked out in the main checkout (`git worktree list`), so they move no branch; other branches (`carbon21/simplification`) are exposed. `git stash` writes a stash commit, not a branch; whether A7 covers it is unclear. Unresolved sub-claim: whether `gh` is installed and signed in for agents here (the remote is GitHub).
- **Reach:** live for non-checked-out branches and `gh pr merge`.
- **Severity:** Medium (agree).
- **Fix:** in `history_change`, find the git subcommand after `git` and its global options and block `branch` with `-f/--force/-D/-M`, `checkout -B`, `switch -C/--force-create`, `fetch` with a `:` refspec, `tag`, `notes`, `replace`, `filter-branch`; block `gh` with `pr merge` and `api`. Ruling first only for the stronger form (allow only read-only git subcommands for subagents), since builders may need `git add` (B8). Test: `lead_cases` cases with `agent_id` for each command, expecting exit 2.
- **Duplicate of:** none.

### DEEP_TOOLING-14 Every path but an explicit block lets the action through
- **Verdict:** partly sound. Unknown name and unreadable request: correct readings, latent (see SWEEP_4A-02/03). The panic claim is unsound: a panic in `eprintln!` (`report.rs:23-25`) exits 101, and both wrappers (`.claude/settings.json`, `.codex/run-guard.cmd`) turn any code other than 0 and 2 into a block.
- **Reach:** latent.
- **Severity:** Low (agree).
- **Fix:** as SWEEP_4A-02 and SWEEP_4A-03. No fix needed for the panic path.
- **Duplicate of:** SWEEP_4A-02, SWEEP_4A-03.

## New faults noticed in passing

### NEW-06-1 `error.rs` claims every file uses it
- **Verdict:** sound. **Evidence:** `xtask/src/error.rs:3` "Used by: every other file in this crate"; `GateError` is used only by `gate.rs`, `walk.rs`, `main.rs`. **Reach:** comment only. **Severity:** Low. **Fix:** owner rewrites to `gate.rs`, `walk.rs`, `main.rs`. **Duplicate of:** none.

### NEW-06-2 `hook.rs` used-by list misses `gate.rs` and the Codex wiring
- **Verdict:** sound. **Evidence:** `xtask/src/hook.rs:8` "Used by: `main.rs`, through `.claude/settings.json`"; `gate.rs:69` uses `hook::GATE_LOCK`, and `.codex/guard.py:9-14` also runs the guards. **Reach:** comment only. **Severity:** Low. **Fix:** owner rewrites to `main.rs` (through `.claude/settings.json` and `.codex/guard.py`), `gate.rs` (for `GATE_LOCK`). **Duplicate of:** none.

### NEW-06-3 The usage line omits `hook`
- **Verdict:** sound (also listed among the audit's incidental notes, not filed). **Evidence:** `xtask/src/error.rs:31` prints `usage: cargo xtask maps | gate quick|full|deep` while `main.rs:20` accepts `hook <guard>`. **Reach:** live message. **Severity:** Low. **Fix:** add `| hook old-code|gate-lock|lead-only` to the `Usage` text. **Duplicate of:** none.
