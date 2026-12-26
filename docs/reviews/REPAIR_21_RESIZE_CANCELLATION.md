# Slice 21 · Cancelling a text-frame resize

A publisher types a paragraph and then drags a text frame smaller. A continuation appears in the preview. Escape should remove only the trial layout. The paragraph, the previous Undo and any available Redo still belong to the issue.

This review covers [R3.01–10 and the cancellation side of R3.17](../plans/REPAIR_3_RESIZE_CANCELLATION.md). See the [original observations](REPAIR_09_10_BASELINES.md) and [shared comparisons](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md).

## How to return to the original frame

If restoration fails, the preview stays open. Escape or F5 retries Cancel. F6 returns directly to the original frame with unsaved edits. Close keeps the issue open and shows both choices. Once the frame is restored, normal Save and Close work again. Releasing the mouse after a failed cancellation cannot make that preview permanent.

## What failed first

Evidence is in the sibling directory `verity-rebuild-worktrees/repair-21`. Before changes, `before.log` matched all 867 inputs approved for 20. The starting modified-input SHA-256 was `ece4f425ffbcb589dfb4c51d6782f5a953597c09986c6812de6a0645f480b69d`.

- `original.diff` and `original-red.log` exercise the 800-input archive used for 10. Two cases passed and seven failed. After earlier typing, two cancellations hit the restoration stop only once. The gesture was already gone. Losing the preferred horizontal position also reproduced, as did replacing a valid measurement when the next preview failed at adoption.
- `tests-first.diff` and `tests-first.log` exercise 20 with full editor history comparisons and the persistent failure case. Two passed and seven failed. These are controlled interruptions at specific operations. No spontaneous host failure was observed.
- The initial test expected a photograph to preserve an empty text frame. The separate archived run in `protected.diff` and `protected.log` established that it protects the sheet. A rotated frame itself stays in the preview. The corrected test covers both and a plain tail.
- Subsequent comparisons caught a direct navigation bypass and a drawing error on a temporarily shortened story. See `additional.log` and `navigation-red.log`. The original build also reported “Missing page slot” when drawing the shortened chain in `draw.diff` and `draw-red.log`.

## Changes and checks

| Area | Behaviour and evidence |
| --- | --- |
| Original frame | [The story session](../../crates/door/src/story/host_trial.rs) retains the first displaced page binding and checks the exact draft before each exchange. [The editor](../../desktop/src/editor/resize/cancel.rs) keeps the original plan, slot mapping, selection, preferred position and viewed page. The normal restoration can fail twice without discarding the trial. F6 uses the retained pages directly. It never reopens the file or rebuilds a copy of the publication. |
| Preview | [The linked layout](../../desktop/src/book/native/gestures.rs) prepares a measurement and projection before switching hosts. [Failure cases](../../desktop/src/book/regression/growth/release/cancel.rs) check measurement, projection and adoption with and without an earlier good preview. Cancel and deliberate release use the last complete state. A shortened preview draws no text for its missing tail slot. The accepted sheet remains. |
| Exits | [Desktop tests](../../desktop/src/book/regression/growth/release/cancel/events.rs) exercise Escape, right button, focus loss, pointer exit, window size changes and returning to the original bounds with ordinary release, Enter or modal press. Each runs normally and with two consecutive failures at either reconstruction or adoption. The tests use desktop pointer and window events. For keyboard tests they call the shared finish and key handlers without synthesising Windows key events. |
| Recovery | [The permanent failure test](../../desktop/src/book/regression/growth/release/cancel/events/recovery.rs) starts from a real save, grows an unsaved paragraph onto a third frame and then previews a contraction. While Cancel is pending, the workspace draws. Pointer, keyboard, IME, direct edits, navigation, Add, Apply, publication, Save, export and Close cannot replace the draft or write the preview. F6 bypasses both faults. The ordinary unsaved prompt returns and the next save reopens with the text and native pages intact. |
| Selection and history | [Restored editor checks](../../desktop/src/book/regression/growth/release/cancel/restored.rs) compare both directions of a cross-page selection against a fresh copy after vertical movement and the next text edit. Other checks compare both history branches, exercise immediate Undo or Redo, and finish an untouched drag with the rebuild stop still armed. |

## Separate comparisons

`proof.diff` and `proof.log` use a disposable copy of the final archive. A clean saved issue with Redo available went through eight exits, each without interruption and with two stops at either host operation followed by F6. All 24 cases matched the original file bytes, editor state, history and publication. Each matched an untouched reopened control again after typing “Price ”. The second test refused a foreign story handle and a stamp displaced by a later edit. These are session checks. They leave the wider replacement cases in R3.13 for 22.

## Scope

No change to the saved format, page dimensions, contraction policy or artwork transformations. Deliberately accepted geometry, interrupted synchronisation after recording, stale or independently replaced publication hosts, wider tool checks, display recovery and the Save matrix remain for 22. The combined run is 23. The table placement decision remains held in 26.

## Verification

`final.diff` covers 25 source paths including eight new files. `final.zip` contains 875 source inputs over `48e827182e92e74628a7e1024b5d2003d90b4eee`. The modified-input SHA-256 is `6d7507c0b32703897031d64ef6311dcb89de0ba6b124c098ae128ad53fe05805`.

All 794 previous desktop cases remain. The release suite passed 801 tests with five more passed in isolation. The overlapping development and journal-enabled release selections passed 453 and 549 respectively. The standalone editing suite passed 23. Door passed 114 library tests in each profile. Both desktop lint runs, Door lint, touched formatting, source maps and the shipping build passed. Development builds reported Windows incremental cache notices. See `commands.txt` and `verified-complete.log` for the archive and diff comparisons, executable and symbol identities, and checks that test markers stay out of the shipping build. They do not prove a reproducible build.

## Independent review

Claude withheld the first approval because editing the command guard had changed the middle dot in the Justified story status. The cancellation checks themselves passed review. The first packet is in `first-review`. The exact wording check failed on that input. The correction restores the approved UTF-8 label. See `review21.json`, `wording-red.log`, `wording.diff`, `wording-fixed.log` and `corrected.log`. A comparison of all 875 inputs found only that one-character correction. All non-ASCII lines in the affected paths now match the archive from 20 byte for byte.

Claude approved marking only 21 Done with no blockers after reviewing the correction and the refreshed results. See `recheck21-request.txt` and `recheck21.json`. Both desktop lint runs passed again with all 875 source hashes checked before and after each run. See `approved-lint.log`.

Recovery uses the keyboard only. While Cancel is pending, the editor ignores new text, including committed input from an input method. It also keeps the window open on a paint failure without a separate paint error message. F6 needs the retained flow host and matching draft. No ordinary route in the review displaced them during a drag. Check independent host replacement, unlinked and proxy cancellation without page synchronisation, and display recovery in 22. This approval covers cancellation only.
