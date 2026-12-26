# Slice 22 · Accepting a resize and saving the issue

**Original review before John authorised recovery.** See [the follow-up](REPAIR_22_RECOVERY.md) for the F7 workspace. This is development evidence for [R3.11–17](../plans/REPAIR_3_RESIZE_CANCELLATION.md), [R4.09](../plans/REPAIR_4_SAVING_AND_RECOVERY.md) and [S.03–04](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md).

## A publishing example

The editor adds a word to a two-frame article, then shortens the first frame. A third frame appears on a continuation page. If synchronisation stops after release, the **Retry Sync** button or **F5** continues the one recorded resize. When retry succeeds the editor can save, reopen and press Undo. The continuation disappears and the earlier word remains. Another Undo removes the word.

Escape and F6 belong to a different point in the workflow. They can restore a private preview [before the resize is recorded](REPAIR_21_RESIZE_CANCELLATION.md). They cannot discard a recorded resize. If the original story or page mapping has changed, neither recovery key can put back the old frame over the newer work.

## Evidence before changes

The sibling directory `verity-rebuild-worktrees/repair-22` contains the comparisons and command logs. The initial check in `before.log` matched all 875 inputs approved for 21 on `48e8271`. Its modified-input SHA-256 was `6d7507c0b32703897031d64ef6311dcb89de0ba6b124c098ae128ad53fe05805`.

- `original.diff` and `original-red.log` compare six cases on the 800-input archive for 10. Five passed. The changed-frame case accepted a stale resize. The final fixture permits detached page data while undone, which ordinary Redo needs. The after-growth interruption is at first synchronisation so the retry can reach it again.
- `tests-first.diff` and `tests-first.log` compare 11 cases with 21 before product changes. Five failed. Before growth the retry missed its stage. The stale frame was accepted. Two cases lacked resize-specific recovery guidance. A display error after completion requested exit.
- `stale-red.log` shows cancellation accepting a changed Docket. It also shows an incorrect test expectation about a photograph. The photograph keeps the sheet. Rotation protects the frame itself. The corrected case includes both. See `additional.log`.
- `pre-guard-last-checked-suite.log` exposed a regression in an untouched drag with earlier unpublished typing. Only a drag which displaced hosts needs to verify them on return. The earlier typing retains its original recovery route. See `guard.log`.

## What the checks establish

| Area | Evidence |
| --- | --- |
| Deliberate release | [Ordinary history](../../desktop/src/book/regression/growth/release/cancel/events/accept/replay.rs) crosses mouse release, the Enter handler and modal press with growth, a changed rectangle on the same pages and permitted frame removal. It checks selection and binding, live Undo and Redo, a new .v11 copy and repeated same-file saves and fresh loads including while undone. The Enter case invokes the desktop finish handler directly. A release recommendation alone removes no sheet. |
| Interruption | [The recorded proposal](../../desktop/src/book/native/gestures/resize.rs) carries the editor stamp, revision and original slot. [The existing recovery cursor](../../desktop/src/book/acceptance/resume.rs) checks the publication, history and editor before resuming. A failed sync retains the same proposal and one geometry entry. Before growth it must pass the full release checks. After growth it resumes at first sync. Withdrawal and fresh text measurement are unavailable. [The interruption cases](../../desktop/src/book/regression/growth/release/cancel/events/accept.rs) check repeat failure, painting, blocked commands, Open and repeated Close without prompts, disk bytes, successful retry and the next two Undo operations. |
| Stale or permanent failure | [Conflict checks](../../desktop/src/book/regression/growth/release/cancel/events/accept/other.rs) change the story, Docket or slot order. A changed pending revision also prevents retry. Tests labelled BLOCKED verify containment only. They establish no way to reconcile two competing edits. No forced reload, automatic save, disk rescue or second geometry record is attempted. |
| Other frame work | Three composition modes compare cancellation and a second deliberate resize with a fresh control. Tests include earlier input failing before a drag, a title proxy, a rotated frame, artwork on a continuation and redraw after cancelling on a page just added by typing. The release suite retains ordinary overlap and movement, keyboard translation and gap cancellation. [Paint handling](../../desktop/src/input/frame/sync.rs) retries the display after acceptance or restoration without replaying the edit. |
| Save | [Writer checks](../../desktop/src/book/regression/growth/release/cancel/events/accept/writing.rs) cover seven interruptions each after recovery before growth, after growth and after F6. They compare a control append, backup, saved parts, reopened frame mapping and next Undo. They exercise the existing journal writer, including deferred checks and a new copy after an ambiguous write. The [original cancellation case](../../desktop/src/book/regression/growth/release/cancel/events/recovery.rs) also checks Open refusal and the first Undo after reopening. |
| Joint cases | The table survives a failed linked Cancel. After recovery Select and artwork Undo remove only the table. [Standing contents warning](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/warnings.rs) now covers an interrupted cancellation with visible automatic siblings. The independent Add and insert decisions remain covered. The table and contents placement decision in 26 stays held. |

## First independent review and corrections

Claude's read-only review in `review22.json` conditionally approved recording the bounded changes as Held and withheld Done. The first packet in `first-review` includes the later completed timing and binary checks for those inputs. The evidence verifier compares the three moved replay tests by function name and skips decoding unchanged binary files.

Five of eight focused cases failed before the corrections in `corrections.diff`. See `review-red.log` and `review-green.log`. All eight then passed.

- Clicks now reach the Retry Sync button, including a second attempt after failure. The trailing release cannot start a new edit.
- Validation of the story, Docket and slot mapping happens before the desktop records a changed frame. A known conflict stays private with unchanged history. Publication still checks the recorded proposal. A separate test changes a recorded editor revision while sync is pending.
- A failed page follow after acceptance or retry says that the resize was applied. The next redraw retries only the view. A failure injected at first-sync confirmation keeps the window open and reports that the resize cannot be verified. It has no safe exit yet.

## Initial review before the recovery decision

Consider a later review of a separate recovery workspace. It would retain the accepted issue and the exact pending resize independently, with earlier unsaved text and both histories. The publisher could compare the original and proposed frames, page order and affected artwork. Any newer work would need its own verified current editor. A recorded resize could only be resumed against a matching issue or reconciled explicitly. Saving would require a complete, independently checked publication. No copy or file format for an unresolved stage is authorised here.

That proposal needs a separate decision and tests for permanent failure on both sides of growth, competing versions, interrupted recovery, reopening, and the next Undo in each surviving version. Repeated F5 attempts and keeping the window open do not establish that guarantee.


## Second review and pointer check

The recheck in `recheck22.json` approved holding the slice and withheld Done. The reviewer raised a possible missed click after F5. The test in `pointer-red.log` reproduced it. After moving the pointer over the frame while recovery was pending, the first press still went to the toolbar. [Pending input](../../desktop/src/input/frame/sync.rs) now distinguishes the canvas from the toolbar while keeping the actual pointer position. The first press on the resized handle starts a new private drag. The changes from the second review are in `pointer.diff`.

All four focused cases passed in `pointer-green.log`. They include repeated display failure, an unverifiable result with an unchanged file and disabled retry control, and publishing earlier typing before a moved drag. A second display failure stops automatic attempts and advises checking the displayed page. The earlier evidence is in `second-review`.

## Final verification

`final.diff` compares 31 Rust paths with 21. Seven files are new. `verified-complete.log` matched all 882 inputs and the modified-input SHA-256 `75213946a263c4f096449d1a55fdb555e75966f6bc6294c2de63209cf882ad3a`. The release suite passed 819 tests and all five isolated tests passed. Development passed 471, journal-enabled release passed 570 and standalone checks passed 23. All 806 earlier release cases are accounted for.

Both strict lint runs, changed-file formatting, source maps, shipping build, feature tree, symbol and executable checks passed. Four existing formatting differences remain outside the changes. Windows reported incremental cache notices during development builds. The verified shipping executable SHA-256 was `f9e33c460afb3afe017d7f3fce194f319a7c321a51ad14b2754747536a7a28cf`. See `commands.txt` for the final runs after `pointer-red`. These checks cover desktop test dispatch and controlled failures. They do not qualify a Windows release.


## Initial decision on the bounded changes

Claude approved keeping the bounded changes and recording **22 Held** in `final22.json`. Approval to mark 22 Done was withheld. Permanent failure, unverifiable installation and competing versions still need a recovery decision and a demonstrated safe exit. Slice 23 stays Waiting. The separate placement decision in 26 remains Held.


## Authorised recovery extension

John subsequently approved the comparison workspace and independent recovery copies for the blocked cases. The original verdict above describes the earlier inputs. The new path writes only complete publications under new names and verifies all versions before switching editors. [The recovery review](REPAIR_22_RECOVERY.md) covers the additional tests.
