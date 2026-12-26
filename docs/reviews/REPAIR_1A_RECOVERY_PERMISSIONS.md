# Repair 1A · Shared recovery and permission boundary

**A03 and A04 remain disconnected from live edit recording.** This step changes how Verity protects work it knows has stopped. It cannot yet detect the false Saved case from the [baseline](REPAIR_1A_A03_A04_BASELINE.md) when the original code leaves no record at all.

A publisher types on page 4, a continuation appears and another story fails to update. As soon as Verity knows part of the edit has been accepted, Add must stop. Neither keyboard input, a visit, another Add nor an ordinary Retry may start the paragraph again. The only permitted next editing operation would be to check where to resume. That operation stays unavailable until there is a verified record of the completed work.

## The decision

| What is known | Fresh page command | Explicit Retry |
|---|---|---|
| No interruption | Keep existing page checks and accept any ordinary draft first | No recovery action |
| Wholly unaccepted | May check the original refusal and bindings after normal eligibility checks | May check the same evidence. Missing evidence stops both routes. |
| Partly accepted | Stop before changing the page | Require a separate check of the last completed operation. The current desktop refuses to restart. |
| Uncertain | Stop | Stop, preserve the work and allow text retrieval |

All three stopped states block incidental publication, competing edits and file actions. Existing private controls retain precedence. Cancelling a private proposal leaves the earlier edit protected. An active recovery block can exist without a Retry button. Only the existing first-refusal route can retry a real draft today.

## Ownership

- [Pending state](../../desktop/src/editing/pending.rs) carries the scope and owns uninserted input and text retrieval. [Permission](../../desktop/src/editing/permission.rs) makes the shared decisions. The test model no longer has a separate permission algorithm.
- [Desktop access](../../desktop/src/book/pending/access.rs) reads the open publication and private controls. Keyboard, pointer, Docket, transform, ordinary publication and command dispatch check whether recovery is active. Checking this on an input event does not scan parked editors. [Acceptance](../../desktop/src/book/acceptance.rs) requires a verified refusal before ordinary retry. No branch restarts partial work.
- [Flow preparation](../../desktop/src/book/native/gestures.rs) checks before discarding a proposed continuation. [Focus](../../desktop/src/book/interaction.rs) checks before exchanging editors. **These two direct guards also apply to an existing live refusal.** A regression test exercises a real native row refusal, preserves the draft, retries and verifies both operations become available again.
- The test fixture belongs to one open publication. It creates no receipt. The synthetic interruption, its sample text and the three proposed messages are excluded from the release build. The existing storage rules, file format, history and pagination are unchanged.

## Evidence and limits

Five new checks failed on the original test projection. Ordinary publication and Add ran, preparation was allowed, typing could continue, and the thread-wide test setup also marked an unrelated publication pending. The last finding was a fixture defect. The [new boundary checks](../../desktop/src/book/regression/page_baseline/pending/recovery/boundary.rs) verify publication isolation, staged growth, direct editor exchange, ordinary and direct trial insertion, Add, keyboard Retry, history, composition and copying. A separate failing copy test exposed the active-only fixture. The revised test forces a stop after real linked growth and provides the active story plus a changed parked story to the synthetic record. Both are retrievable after a failed copy. Automatic discovery of every affected story remains open.

[File checks](../../desktop/src/book/regression/page_baseline/pending/recovery.rs) repeat the calibrated refusal routes for all three scopes. They check the pending warning alongside Retry, Inspect, Incomplete and Frozen storage attempts. [Six editing controls](../../desktop/src/book/regression/page_baseline/pending/controls.rs) and [Docket cancellation](../../desktop/src/book/regression/page_baseline/pending/docket.rs) exercise private precedence and cancellation. The test setup explicitly holds the preview. It does not prove every live interruption will capture it in time.

**Open work.** Build A04 completion and A03 adoption under isolated tests. The live adapter still needs verified post-step evidence and explicit resume. A05b must prove fresh layout retry and exact withdrawal of an unaccepted edit, preserving earlier Redo, before any new live pre-adoption block. Keep TD69, complete G1–G4, history and navigation ownership, permanent failure, emergency Close and output gates open. No delivery approval.

## Independent review

Claude approved the implementation on the first pass. Approval of the evidence was withheld pending the release repeat and shipping checks. After reviewing the additional logs Claude explicitly approved the evidence and affirmed implementation approval for this boundary only. The responses are in `review.json` and `recheck.json`. Claude read the delta, selected sources, caller searches and test results. Claude did not run tests or independently verify the checkout. Codex separately checked the source against the archived inputs and delta. Builds used the main checkout.

**History follow-up for G2.** [Desktop Undo](../../desktop/src/book/interaction.rs#L233) checks permission before calling [story history](../../desktop/src/book/native/reflow_history.rs#L5). Internally the latter can install rows and change history before calling focus. [Combined replay](../../desktop/src/book/native/combined/replay.rs#L259) also calls it on a separate draft. Before extending the live route, prove every caller checks before mutation or guard that entry directly. A late refusal at focus alone cannot roll back earlier effects.

## Verification

Started from the reviewed 798 inputs at base `48e827182e92e74628a7e1024b5d2003d90b4eee` plus prior work. Verified 800 inputs against the archived starting point plus this 25-path change. The modified-input list SHA-256 is `c0d5b41716cf9159fb82dd851aea6d646791e2145ff9e7929b42b388a201ac33`. The adjacent worktrees folder `repair-1a-recovery-permissions` contains the archives, permission changes, command record, review and logs. The file and item maps were regenerated.

| Run | Result | Evidence |
|---|---|---|
| Journal-enabled focused | 166 passed including all 157 prior names and nine additions | final-focused.log |
| Default selection | 116 passed | final-default.log |
| Standalone editing | 23 passed | final-standalone.log |
| Release, first run | 512 passed, five failed, five run separately | final-release.log |
| Release, repeat | 513 passed, four known failures, five run separately | release-repeat.log |
| Separate release tests | Five passed | final-extra.log |
| Strict lint, development and release builds, formatting | Passed | final-lint.log, final-release-lint.log, final-build.log, shipping.log |
| Release isolation | No journal test feature. Test interruption, model, simulated record and message symbols absent from the executable and matching symbols, present in the test build. | feature-tree.log, isolation.log, symbols.log |

Counts overlap. Both release runs still fail [the four R1.04 cases](REPAIR_1_BASELINE.md) for delete eligibility, a new library source, a changed Add focus and a replaced Move endpoint.

**Unresolved file observation.** The first release run also failed `package_return_x14_native_copy_and_upgrade`. The receiving process reported that the copy at `in2.v11` could not be confirmed because the temporary name might remain. The [installation check](../../desktop/src/book/recovery.rs#L127) refused success. The test passed five times independently (`x14-1.log` through `x14-5.log`) and in the full repeat with unchanged source. The cause and frequency are unknown. Retain the failure for the file investigation. No file check was relaxed.
