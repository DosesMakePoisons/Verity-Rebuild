# Repair 03 · Withdrawing a rejected paragraph

[Tracker](../plans/REPAIR_TRACKER.md) · [A05b](../plans/REPAIR_1A_PENDING_INPUT.md#recovery-while-settlement-has-failed) · [A03.5](../plans/REPAIR_1A_A03_A04_TESTS.md) · [Earlier handoff](REPAIR_02_A03_HANDOFF.md)

**Isolated desktop tests only.** A publisher replaces a story spanning three frames with a shorter paragraph. The last frame is still needed. The publisher can inspect both versions, cancel the request to withdraw, then withdraw just that replacement. The original selection and both history branches return. The picture moved earlier stays where it was placed. A corrected paragraph survives Save and a new load of the file.

## What happened before the change

The [original routes](../../desktop/src/book/regression/growth/release/withdrawal/original.rs) still run in these tests. After growth, shortening the story leaves the editor viewing the old continuation. We observed each case with a stale allocation, swapped slots and a new rotation on the frame that would be released.

| Attempt | Observation |
|---|---|
| Publish twice and write directly | Each refuses the same proposal. The editor stamp and file bytes survive. |
| Ordinary story Undo and publish | The earlier three-frame text returns. Ordinary Undo leaves the replacement on Redo. The previous Redo choice was already lost when the replacement was typed. |
| Prepare and type from the now empty frame | Typing fails. Preparation drops the proposal. A following publish accepts the shorter text with two frames in all three cases, even with the conflicting binding or rotation. |
| Prepare and type from the visible first frame | New typing measures again for the stale allocation and for the protected frame. The latter keeps all three frames. The changed binding refuses the keystroke. A following publish still accepts the shorter text without that keystroke. |

These are observations of unguarded calls. They do not establish safe recovery or describe every live command. A persistent refusal on a stable basis required a test control. It raises the protected frame count at the actual release check twice. Changing a real rotation is a different test and must block both recovery choices.

## How the isolated path works

- The [editor boundary](../../desktop/src/editor/boundary.rs) keeps the accepted editor itself, including its plan, selection, pending ink, stamp, native history, cached history cursors and earlier Redo. It checks a private editor against the current binding and both exported branches before the replacement. Only the private editor receives the paste. Three interruptions inside that command leave the original editor available.
- The [draft record](../../desktop/src/book/acceptance/isolated/withdrawal.rs) uses the existing handoff. It compares the session, original native rows, host and story identities, frame uses, history, stamp, selection, storage evidence and parked editors. Full text before and after the edit remains accessible even if the target changes. A deliberate retry can measure the preserved formatted draft once with zero text actions. The cases allow an advance of the allocation counter with identical rows and a picture move without changing other object properties. Other changes are handled conservatively.
- The [tests](../../desktop/src/book/regression/growth/release/withdrawal.rs) verify both a clean file and earlier unsaved changes. They compare the projected file parts and native state, use earlier Redo and Undo, then correct the text, save and reopen in the same process. A separate parked draft remains pending. A journal fault leaves the incomplete backup, warning and primary file intact.
- [Conflict tests](../../desktop/src/book/regression/growth/release/withdrawal/conflicts.rs) change the story, owner, frame, protected use, slot, page, editor, session, selection, pending ink and history. Withdrawing a draft never calls ordinary Undo. Once the proposal has entered the publication, that option closes. A confirmed installation can resume at first sync. An uncertain batch cannot be resubmitted.

## Evidence and scope

The evidence folder is `verity-rebuild-worktrees/repair-03`, alongside the working tree. All 808 inputs matched the approved 02 archive on `48e8271` before edits. The first two failures in `red.log` compare ordinary Undo with exact restoration and the old handoff with a stale measurement. See `red-tests.zip` and the additional cases in `tests-first.zip`. The test in `additional.log` exposed an obsolete measurement after a successful rebuild followed by another refusal. Withdrawal now prepares a current host in that case too.

The adapter makes expensive private copies for a single linked replacement. Only test builds include this route. No keyboard or mouse binding, clipboard transfer, automatic retry, live guard, file format change or release approval. The stale allocation and interruptions use controlled fixtures. The parked and active editors are compared in memory. Independent history, editor exchange, pending IME strings, field and preview interaction, blocked commands, file actions and fresh-process checks still need their respective live gates. The original false Saved and preparation defects remain visible.

## Independent review

Claude approved the isolated implementation and the observed evidence in `review.json`. It read the source, the full initial delta and the selected logs, including 146 default passes and 211 focused passes. It did not execute the tests or verify the full suite. The initial logs are in `initial/`. Two recommendations led to two failing checks in `review-red.log` before the follow-up changes in `followup.diff`.

1. A clean issue could still say Saved after the allocation counter advanced, retry measured successfully and the frame was refused again. The earlier fixture had already set the dirty flag. The new test leaves it clear. The draft now keeps the original counter through remeasurement. Withdrawal marks that surviving change unsaved, even after a quiet publish. Save and reload preserve the new counter.
2. The private editor inherited publication mode from its constructor. It now copies the original setting and includes it in the verified context. A synthetic change to the other setting demonstrates both checks. Ordinary publication editors start in publication mode.

The [follow-up tests](../../desktop/src/book/regression/growth/release/withdrawal/review.rs) also cover a decreasing counter, a resized or added object, a frame used by artwork history with its rotation cleared, changed artwork history and later typing in another story. Each conflict preserves the rejected paragraph. The remeasurement now reserves the new proposal before replacing hosts, then refreshes the same handoff without another fallible command.

**Limits carried forward.** The successful private editor has a fresh story identity, newly loaded fonts and reconstructed history steps. The accepted editor must fit its frames to be copied. These tests prove withdrawal by retaining that editor. They do not establish an efficient in-place reversal, overset or Unicode retrieval, or recovery after a conflicting independent edit. The session and proposal markers exist only in tests. Test 04 must check preparation and history before mutation, including a return to an already finished linked story. Live use still depends on the later guards.

**Final review.** Claude approved the revised isolated implementation and the evidence in the two logs it read, `review-red.log` and `checked-selection.log`. It confirmed all three code fixes. The full follow-up verdict in `recheck.json` excludes the extended reruns. The reviewer did not run tests. I checked the [snapshot definition](../../crates/document/src/model.rs) for the counter comparison. It contains rows and the counter only. [Door](../../crates/door/src/story/linked.rs) checks all refusal conditions before changing hosts.

The reviewer noted that the consecutive artwork controls did not verify each intervening restoration. A separate disposable run added those checks and tried Retry with the changed mode. It passed all four tests in `controls-checked.log` after supplying the missing shared fixture. See `controls.diff` outside the checkout. Artwork history itself also blocks withdrawal, so the frame-use example does not isolate which check blocked it. These extra observations are separate from Claude's approval.

## Final checks

All 814 source and build inputs matched `final.zip`. The modified-input list SHA-256 is `37f0b7237310966644436de073bfadba8fcc77114158af494baf5099f18a13a3`. The delta against 02 contains 18 Rust paths, including six new files. Two implement the test adapter and four hold cases. No application interface or dependency change.

| Check | Result |
|---|---|
| Default and standalone | 150 and 23 passed. All prior named checks retained. |
| Focused release with journal faults | 215 passed, including 19 new A05b tests. |
| Full release | 560 passed, four known R1.04 failures. All five separately run checks passed. Delete eligibility, a new library source, changed Add focus and a replaced Move endpoint remain in 11. |
| Isolation | Application build and both strict Clippy runs passed. `verified-final.log` compares the executables and matching symbols. Recovery markers appear only in tests. Journal faults stay out of the default dependency tree. |
| Formatting | All 18 changed paths passed. The four earlier unrelated formatting differences remain outside the delta. Windows reported unavailable incremental caches during some builds. |

The runs overlap. The full suite remains red. No live or release approval.
