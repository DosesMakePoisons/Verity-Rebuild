# Repair 4B.2a · Save with unfinished input

**Claude Fable 5.2 approved the implementation, the acceptance evidence for this repair and the start of Repair 1.** No blocker remains before baseline tests. Claude withheld full 4B.2 acceptance, Repair 1 acceptance and release.

Codex ran the tests and verified the hashes on Windows. Claude independently reviewed supplied code, test cases, logs and excerpts in two read-only passes. Claude did not execute the tests or recompute the hashes. The final review closed B1, B2, U2 and U3, including the first pass conditions on the evidence (C1) and two more editor states (C2). C3 applies as each new pending page action is introduced.

## What changed

A valid number can still be a draft. Typing 510 as a new width and pressing Ctrl+S now leaves the existing width of 552 in place and the draft editable. Apply or Enter accepts it. Escape discards it. The [Docket guide](../plans/D11_NATIVE_DOCKET_2026-12-18.md#L27) and [desktop instructions](../../desktop/README.md#L27) reflect the change from the older shortcut convention.

* [B1 and U2](REPAIR_4B_2_IMPLEMENTATION_REVIEW.md) share [one check](../../desktop/src/book/saving.rs#L84) for Docket drafts, object drags, artwork gestures and active frame resizes. The [keyboard dispatch](../../desktop/src/book/workspace/search.rs#L171) checks before finishing fields. Save, Save As, direct file writes, Close and Open check before their prompts or publication steps. [Finish backup](../../desktop/src/book/journal.rs#L318) also checks the editor and uses only the current association.
* U3 now explains that the backup is still incomplete after declining. The issue remains open, including when the request came through Close. Save offers completion again. Save As offers a new copy. A completed backup contains the previous generation. Saving the current edits still requires a separate Save.
* B2 is covered by the [corrected source manifest](REPAIR_4B_2A_SOURCE_MANIFEST.txt). The earlier [41-file baseline](REPAIR_4B_2_SOURCE_MANIFEST.txt) matched before changes. The new list covers 46 changed or untracked inputs under desktop, crates and the root Cargo files over main `48e827182e92e74628a7e1024b5d2003d90b4eee`. The hashes use the same conventions as the earlier review. No Record code or file format changed in 4B.2a.

The five additions to the earlier list are all under `desktop/src/book/`. Four entered the list in the first pass, `regression/docket.rs`, `regression/docket/save_guard.rs`, `transform/docket/input.rs` and `workspace/search.rs`. The follow-up added `transform/rotate.rs`. Files already on the list were hashed again.

## Acceptance evidence

Added [seven cases](../../desktop/src/book/regression/docket/save_guard.rs) and updated the [separate-process Docket case](../../desktop/src/book/regression/docket.rs#L224) before changing application behaviour. The first resize fixture counted the toolbar offset twice. With the pointer corrected, all eight failed on the old application. The chooser or completion prompt appeared too early, direct completion proceeded, the shortcut accepted a valid entry and the decline message was missing.

All eight passed after the change. The direct completion test now passes the editor to the revised API. The refusal checks also verify the accepted document, pages, dirty flags, file association, original and sibling bytes and absence of a new file. Scripted dialog checks fail on an unexpected prompt. Tests exercise both Apply and Escape, fresh consent, a separate changed Save and a subsequent zero-byte Save.

Claude flagged two further cases in the first review. With the first eight cases passing, [two new tests](../../desktop/src/book/regression/docket/save_guard.rs#L85) failed on a line spacing drag and an unfinished rotation. The shared check now also covers these states. Releasing the spacing handle allows a changed Save. Cancelling rotation through loss of focus preserves the original angle and allows Save. All results below refer to the revised source.

| Windows check | Result |
|---|---|
| Focused recovery and installation | 44 passed, including the previous 34, eight initial cases and two additional guard cases |
| Record | 259 passed |
| Desktop release | 388 passed. Five normally ignored checks were run separately |
| Additional release checks | All five passed, including full-resolution export, artwork save latency, repeated frame release and two long-story trials |
| Build checks | Strict Clippy passed on the default release and the desktop test build with interruption controls enabled. Formatting passed on all 11 Rust files touched by this repair. The Git diff check passed |
| Separate release processes | The edited issue reopened with identical images for all eight pages. Continuing the edit changed the issue and preserved the exact previous issue in the backup. Test markers were absent from the release executable |

The suites overlap. The five additional checks ran serially. The dialog responses were scripted. Interactive Windows timing and the full recovery matrix remain separate.

The desktop-wide formatting check still reports pre-existing differences in four unchanged files under `desktop/src/` — `book/fields/display.rs`, `book/regression/one_row.rs`, `editor/formatting.rs` and `editor/indent_bounds_tests.rs`. They were left untouched.

### Reproduction

From the main repository root, run the following in PowerShell.

~~~powershell
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal --nocapture
cargo test --locked --offline -p verity-record
cargo clippy --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests --all-targets -- -D warnings
cargo clippy --locked --offline --manifest-path desktop/Cargo.toml --release --all-targets -- -D warnings
cargo test --locked --offline --manifest-path desktop/Cargo.toml --release
cargo test --locked --offline --manifest-path desktop/Cargo.toml --release -- --ignored --test-threads=1 --nocapture
cargo build --locked --offline --manifest-path desktop/Cargo.toml --release
~~~

## Evidence for this build

The final log files, two earlier failure logs and separate-process output were retained locally in `desktop/target/proof/861c2eebf66d4692b851fa39316b3854`. Build cleanup may remove this directory. Recheck the manifest and repeat the affected runs if the inputs change.

~~~text
Source list SHA-256 535a5055f7573786e4a0ec2f9ca7b3108da1c5ee80658ac98418e78652f29db8
368c0c8c9c246f488104c30657e1b60d15068de2ff87f16da3ed2cf94fc3a038  verity4b2-guardfinalrecovery.log
68f8d86b726a63671b93f0065a9ccc5b1fd45a0dce2b2f3f1c1c6c16152e607e  verity4b2-guardfinalrelease.log
a344944a8af32f2048261796cf1fab67ad907059a55a08d24fa968659d8ea51d  verity4b2-guardfinalrecord.log
f873db7f86abb6ed85f0898f1b34efcf6baa25398c76b72af72cab327ce9093a  verity4b2-guardfinalextra.log
e91a4bafa6849bdcf46d56f1620b16c4be3f81fe40eef706283f6cc4e7fe0baa  verity4b2-guardfinallint.log
56e69b23484dd9c5acdd97aaad91e380e81b8a34c9d14f342d390e39d576e1e1  desktop/target/release/verity-c11.exe
2ac22dc1a5a7b63bd8486811770084e2c6f6037350355aa356d8ed65f07d4748  docs/plans/D11_NATIVE_DOCKET_2026-12-18.md
~~~

Earlier failures have separate SHA-256 values. They predate the corresponding fixes.

~~~text
afbfe43aec41d587d4e96f55c7f0ba6f88bc70b5c795ff38633a17784fcf162f  verity4b2-guardred2.log
ce7941519096b41ab2b3ab711290ac091faae5e9dcc2cb06a3a836ca40af5b1b  verity4b2-guardbusyred.log
~~~

## Repair 1 and remaining checks

1. Capture [R1.01–04](../plans/REPAIR_1_PAGE_COMMANDS.md#L245) before changing page behaviour. C3 requires each new pending state to be covered by the shared check and a [refusal test](../../desktop/src/book/regression/docket/save_guard.rs#L13) before connecting it to Save, Close or Open.
2. Include page thumbnail drags in R4.02. Source inspection after review showed that [panel dragging](../../desktop/src/book/docks.rs#L193) includes sheet drags. [Dropping the sheet](../../desktop/src/book/docks/sheets.rs#L146) can move a page. Until release, only the drag target is being chosen. Test closing during the drag and confirm no unintended visit or move. Check text selection drags and workspace tab drags separately.
3. Under J11, record actual write counts of zero for the primary and backup on refusal. Unchanged bytes alone cannot prove these counts. Exercise physical toolbar clicks, feedback, Ctrl+S and window Close with rotation open. [The test shortcut](../../desktop/src/book/regression.rs#L47) enters at key dispatch. [Window events](../../desktop/src/input.rs#L189) reach the rotation dialog first. Other ribbon and toolbar fields retain their existing shortcut behaviour pending a separate decision.
4. Before accepting Repair 1, record applicable [R4.01–06 and R4.10–12](../plans/REPAIR_4_SAVING_AND_RECOVERY.md#L24) outcomes and run [R1.18](../plans/REPAIR_1_PAGE_COMMANDS.md#L262) with [R4.07](../plans/REPAIR_4_SAVING_AND_RECOVERY.md#L176). Verify one Add, the earlier typing, the linked continuation, Undo and Redo, and fresh reopen even if the visit fails.
5. Keep the broader J01–13 matrix and [remaining release checks](REPAIR_4B_2_IMPLEMENTATION_REVIEW.md#remaining-evidence) open, including U1 Windows junction compatibility. The extra release tests listed above have now run. The release decision still requires the outstanding platform and recovery evidence.
