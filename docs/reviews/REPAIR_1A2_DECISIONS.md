# Repair 1A.2 · Pending edits and permission to proceed

[Plan and acceptance checks](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md) · [Planning review](REPAIR_1A_IMMEDIATE_EXTRACTIONS_REVIEW.md) · [Starting point for overlapping edits](REPAIR_1A_TD73_EXIT.md)

When a paragraph fails to enter the publication, the editor keeps the author's text. Changing the warning, translating it or failing to draw it cannot allow another edit or a file operation. F5 checks the original target and retries the paragraph. It never repeats Add or marks the file saved. A fresh Add must still qualify for its own page change.

## Who decides

| Responsibility | Owner | What crosses the boundary |
|---|---|---|
| Keep a refused edit | [Pending input](../../desktop/src/editing/pending.rs) | Accepted basis, original draft evidence and words, cause, uninserted text and feedback for this refusal. Copy clears uninserted text only after delivery succeeds. |
| Read the live editors | [Book adapter](../../desktop/src/book/pending.rs) | Compare active and parked editors, revisions, draft stamps, frames and original hosts. Supply current private controls and document identity. No second history. |
| Decide what can proceed | [Permission](../../desktop/src/editing/permission.rs) | Dispatch, publication, file, page and retry checks. A decision applies at this call only. Page, Retry edit, Open, Save and Save As may reach their own checks during refusal. [Every command has an explicit classification](../../desktop/src/book/workspace/actions.rs). |
| Report save evidence | [Journal](../../desktop/src/book/journal.rs) | The current attempt may need retry, inspection or backup completion, or the original file may be blocked. The writer and verified baseline are unchanged. |
| Explain the result | [Workspace](../../desktop/src/book/workspace/edit_status.rs) | Labels, attention colour, banner, retry control and compatibility messages. Old notice prefixes affect rendering only. The storage warning leads if both kinds of work are pending. |

## Evidence

The baseline had 97 focused passes. Six new comparisons passed before extraction. They covered an ordinary visit, direct Export, private file routes, two refusal and retry cases and composition retrieval. The decision tests initially failed to compile without the new rule modules. Further comparisons exercise the extracted code. Existing assertions remain in place.

- **E01 and E01b** — [Route tests](../../desktop/src/book/regression/page_baseline/pending/decisions.rs) render suppressed, translated and stale success text and exercise publication, navigation, insertion, pointer, workspace and Save checks. The direct Export test rejects before any chooser. Clean Export writes the expected page count. An ordinary pending edit can reach and cancel the chooser without settling. An already open Output row and command search result reach the chooser on clean controls. During refusal the general pointer guard can stop the panel click earlier. Calling the row handler directly and selecting the search result also fail.
- **E02 and E08** — [Status comparisons](../../desktop/src/book/workspace/edit_status.rs) and real interrupted saves cover all four file states with active, parked and refused input. Stale reports do not replace the warning. The [existing consent test](../../desktop/src/book/regression/page_baseline/pending/routes.rs) covers declined and accepted completion. Reopening after completion sees the older text. Reopening after a separate Save sees the new paragraph.
- **E03 and E03b** — [Private controls](../../desktop/src/book/regression/page_baseline/pending/controls.rs) retain their reason before file prompts and writes. The existing Docket and held preview exit tests remain in force. A width field alone keeps its existing behaviour. A held or refused edit changes its guard.
- **E04 and E05** — Retry rejects changed basis, story, frame, page, binding, revision, stamp or changed editor set. A refused Add keeps its explanation on another blocked Save. A second actual synchronisation refusal replaces the record. A fresh failed Save has no Add claim. Failed copying leaves composition available. Successful copying retrieves the committed text and current preedit once, then the story on a separate request.
- **E09** — Six standalone tests run from a tiny Rust harness containing only `mod editing;` beside a copy of [editing.rs](../../desktop/src/editing.rs) and its sibling directory. No desktop, storage, clipboard or window library is linked. The default feature tree excludes `journal-tests`. The release executable lacks the injected journal error and test display markers.

## Independent review and results

Claude reviewed the 23-file change against the TD73 checkpoint, the plan and its earlier review. Claude approved the implementation and tests for development with no blockers, subject to the default rerun, separate release cases and strict release lint matching. All three conditions passed. This is a development checkpoint only.

| Check | Result | Local log |
|---|---|---|
| Editing rules in isolation | 6 passed | `pure2.log` |
| Focused editing, journal and recovery | 113 passed, all 97 baseline cases plus 16 additions | `verified-focused.log` |
| Default features, controls and Docket | 64 passed | `verified-default.log` |
| Full desktop release | 464 passed, four known failures, five run separately | `final-release.log` |
| Five separate cases | 5 passed | `final-extra.log` |
| Strict Clippy in both configurations | Passed | `verified-lint.log`, `final-release-lint.log` |
| Development and release builds | Passed | `final-build.log`, `shipping.log` |
| Default features and release marker checks | Passed | `feature-tree.log`, `isolation.log` |

Formatting passed for all 23 touched Rust files. The tested source list SHA-256 is `5086196fa117874011b72b0b216f529bf6c98577d9c803827a4d51002cc396e9`. The before archive plus tested changes reproduced all 786 current source and build inputs byte for byte. These are local recovery copies on the same disk.

### Review limits and temporary adapters

- The display override substitutes only the banner. The status label still reflects real input and storage evidence. Retire the old `save_notice` prefix checks once a typed notice can reproduce the same banner priority, including stale reports during interrupted saves.
- [Visit](../../desktop/src/book/scroll.rs) still supplies its own preview explanation. Move it with navigation feedback when tests show that the page, focus and preview remain unchanged on rejection. Retain Book's error strings until all callers use typed results and the same recovery guidance passes the existing diagnostic checks.
- The combined fault tests stop after successful text retry with the storage problem still visible. The [journal tests](../../desktop/src/book/regression/journal_retry/faults.rs) exercise later retry, inspection and rescue separately. The [existing Redo test](../../desktop/src/book/regression/page_baseline/pending.rs) verifies an actual Undo back to the saved text, unsaved history, Save, reopen and Redo. These checks do not cross every storage state with every history state. E03 tests direct writes through the shared guard without repeating every private control on a publication opened for rescue.

## What remains

[Saving](../../desktop/src/book/saving.rs) still clears a refusal at first acceptance. [Trial rollback](../../desktop/src/book/insert/trial.rs) still clears the record on rollback. **1A.3** must establish acceptance order and prove trial ownership before changing those writes. E06 and E07 are outstanding. This step makes no new guarantee for errors after the first synchronisation, history grouping or the saved file format.

Visiting a page can still publish ordinary typing. Calling proof or output helpers directly does not acquire the workspace Export check. Keep those paths in the A09 audit. An ordinary input-method preview already on the bar can consume physical keys until cleared. The test uses focus loss to clear that preview, then checks that the held text is still retrievable and F5 works. Native keyboard translation and clipboard delivery still need a Windows trial.

## Repeating the checks

Use [the checkpoint commands](REPAIR_1A_FIRST_SYNC.md#repeat-from-the-main-repository) with the additional filters below. Counts overlap. The release suite retains the original four R1.04 failures in [the baseline](REPAIR_1_BASELINE.md), covering delete eligibility, a new library source, a late focus change and a replaced move endpoint.

~~~powershell
$env:CARGO_INCREMENTAL=0
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- editing:: edit_status:: pending::decisions page_baseline::pending r1_02 journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal --nocapture
cargo test --locked --offline --manifest-path desktop/Cargo.toml -- editing:: edit_status:: pending::decisions page_baseline::pending::controls e03b_ book::regression::docket:: --nocapture --test-threads=1
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml
cargo tree --locked --offline --manifest-path desktop/Cargo.toml -e features
~~~

The adjacent local folder `verity-rebuild-worktrees/repair-1a2-decisions` holds the before archive, comparison stages, tested changes, exact diff and command logs. The base is `48e827182e92e74628a7e1024b5d2003d90b4eee` plus the earlier repairs. The starting source list SHA-256 was `9dcd38ec75f9cdc234bf6a1201aa01255499e686be688d539f0728482d194275`.
