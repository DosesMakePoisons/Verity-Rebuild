# Slice 18 · Preparing a technical insert

[Tracker](../plans/REPAIR_TRACKER.md) · [Insert cases](../plans/REPAIR_2_TECHNICAL_INSERTS.md) · [Original comparisons](REPAIR_09_10_BASELINES.md) · [Page preparation](REPAIR_12_PAGE_PREPARATION.md) · [Pagination](REPAIR_13_PAGINATION.md) · [Page commands](REPAIR_17_PAGE_COMMANDS.md)

A press estimate has a division by zero in D2. Apply returns the estimate with the formula and the other cells intact. Correcting just D2 installs it once. Cancelling leaves the publication alone. Opening the second part of an intact table and applying the same values preserves a pending Redo. If the page moved while earlier typing was accepted, the editor shows the submitted values and disables Apply. Cancel and choose the page again.

## Boundaries

- [The target](../../desktop/src/book/insert/target.rs) uses the existing page identity, physical slot, rank, manual position, native placement and Docket. It checks the visible page has a story frame. A browsed page needs a successful activation. A frameless cover cannot redirect an insert to the editor behind it. An active gesture or unfinished recovery blocks the request.
- New requires an unused group. Edit captures the selected object and original group. Both inspect the physical pages, including pages absent from reading order. Edit compares members by part index, including each object, model, asset reference, placement, angle and page. A hidden part, missing start, repeated page, gap, duplicate index or conflicting model refuses before the unchanged shortcut. No saved data changes to repair an old group. There is no saved total part count. A trailing part already absent from all physical pages before opening cannot be inferred from an otherwise consecutive group without composing.
- [The session](../../desktop/src/book/insert/session.rs) keeps that request through corrections. Composition and every decode precede insert publication. A zero-part result refuses. The [existing renderer](../../desktop/src/book/insert/typeset.rs) enforces the 24-page limit. The settled target and selection are checked at the last boundary before the [existing reversible trial](../../desktop/src/book/insert/trial.rs). An exclusive borrow covers both. The two test interruptions share this boundary. The trial, earlier typing, manual page commands, pagination, history representation and file format are unchanged.
- On the already active page, opening the editor leaves typing pending. Moving from a browsed page can settle earlier input as part of activation. Cancel retains a successful activation. An interruption during publication leaves the text with its own recovery route. A recoverable trial failure permits correction and another Apply. Once blocked, a stale session ignores even a forced Apply. The [Windows editor](../../desktop/src/book/insert/editor.ps1) uses the existing hint to disable the button. The session enforces the block independently.
- An initial launch or read error ends the command with the error. After a submission, the adapter gets one retry using the last received values and an explanation. A second consecutive failure returns an error. No fallback model is installed. Unreceived keystrokes and drafts after the dialog session ends are outside this guarantee.

## Tests first

All 852 inputs matched the approved 17 archive and its modified-input digest before editing. Local evidence is in `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-18`. See `before.log`, `immediate-before.log` and `commands.txt`.

The original 800 inputs from `repair-01-09-10/before.zip` passed 15 existing controls. The new test overlay ran there before the working tree changed. See `original.zip`, `original.diff` and `original-red.log`. The original used its own text retry entry. The first fixture attempts had unused helpers and a name collision. A preliminary run covered 21 cases. The expanded run covered 30. The same cases on 17 used its current recovery entry. See `tests-first.zip`, `tests-first.diff` and `before-fix.log`. Both runs passed 14 and failed 16. The failures differed. The older code opened the editor during a resize. The newer code settled typing before a current-page invalid Apply. Both let unchanged Apply through on broken groups. With inconsistent models, direct Apply actually changed the pages.

| Case | Exercise and comparison |
|---|---|
| R2.01 | [Six desktop commands](../../desktop/src/book/regression/page_baseline/acceptance/trial/requests.rs) on Added blanks run the Windows controls and serialization with modal OK automated. Plot uses Graph. Check a single editable object, selected picture, one artwork step, unchanged orders and full page values on Undo and Redo. |
| R2.03 | [Part 1](../../desktop/src/book/regression/page_baseline/acceptance/trial/requests/membership.rs) through Edit and direct submission with and without Redo. Compare the prior checkpoint, both history directions, selection and flags. Count zero compositions and zero publication steps. Also test a reordered table with a moved and rotated part. |
| R2.07 | Formula, uneven row, real compiler error, injected zero parts, 25 pages and corrupt final PNG. [Controlled output](../../desktop/src/book/insert/controls.rs) uses the real renderer with short page-break fixtures for 24 and 25. The 24-page control adds 23 pages in one step and checks live replay. The table used for normal three-part cases has 85 rows. |
| R2.08 | Cancel before and after an error, correct one cell, simulate launch failure, return malformed output from PowerShell, resubmit after an interrupted trial. Compare received models and installation counts. |
| R2.09 | A linked paragraph adds slot 8. A table on slot 1 adds 9 and 10 ahead of 8. Undo keeps slot 8 and the paragraph. Interrupt final text sync, recover separately and retry. Replace or reorder the requested page after settlement. Repeated Apply stays blocked. |
| R2.10 | Added blank, frameless browse, missing destination editor, successful activation followed by Cancel, [frame resize and held preview](../../desktop/src/book/regression/page_baseline/pending/controls.rs). |
| R2.11 | Both routes reject broken groups. New refuses a colliding key. Missing Edit cannot become New. Change a continuation, its asset, rotation or placement, remove it or clear selection just before installation. Preserve the new basis. |

The first broader run passed 95 tests. Initial lint identified nesting. The revised checks borrow the live objects for comparison and keep one owned snapshot. Two attempted lint launches received no command and ran no checks. The repeated strict commands are recorded separately. The test adapter scripts responses and faults. These are automated desktop exercises, without a manual visual review.

## Scope

This is preparation only. Exact asset writes and removal, group history admission, growth and shrinkage belong to 19. Saved replay, storage interruption and print-range verification belong to 20. The combined workflow remains in 23. The table and automatic contents placement decision R2.16 remains held in 26. No placement decision or broader release approval follows from these checks.

## Review and retest after zoom

Claude withheld approval of the first version in `review18.json`. The first inputs, diff, report and logs are in `round1`. Zooming can leave the active sheet marked as browsed even though the visible page and selection have stayed on that sheet. The initial target check treated this like a different sheet and refused Edit.

I added five checks before changing the implementation. See `zoom-final.diff`, `zoom-final.zip` and `zoom-red.log`. The first version passed 32 and failed three. Zoom then Edit wrongly asked for a text frame. Zoom then Cancel on a new table published typing. Attempting Edit behind a genuinely different page refused with the wrong reason. The rotation and Docket field check and the test with a real outstanding recovery both passed.

The extra tests also ran against the earlier archives. Zoom then Edit succeeded on both, confirming the regression. On 17, Cancel after zoom settled typing and Edit opened behind another page. On the original archive, Cancel changed the browse marker, Edit opened behind another page and the field and recovery checks reached the editor. See `zoom-original.log` and `zoom-tests-first.log`. The original test copy made the existing test helper `draft_width` visible to its sibling module for this run.

The correction compares the visible and active page in the session and in both target checks. A zoom on the same sheet keeps its marker. There is no effective page override. A different visible page still requires activation for New. Edit asks the publisher to return to the selected insert. See `recheck.diff` for the entire change since the first review. The regression test uses the zoom tool followed by the Edit command, applies unchanged values, makes a correction, and undoes it.

## Additional comparisons and build checks

Five supplemental checks in `extra18.rs` and `extra-cancel.rs` ran outside the product after the initial fix. The original archive plus test hooks passed one, the 17 archive plus test hooks passed two, and the 18 archive passed all five. See `extra-original.log`, `extra-tests-first.log`, `extra-final.log` and `extra-proof.log`. An initial assertion needed equality without debug formatting. The disposable builds reused the earlier disposable build cache. The source copies and appendices are in the 18 evidence folder.

- Correcting an invalid edit back to the exact original retained Redo on all three. An actual linked resize with Cancel pending blocked the editor on 17 and 18.
- Change the Docket of slot 6 without moving its display rank. On 18 the old request refuses twice, then a fresh request succeeds. Removing the entire group during settlement also blocks the old request. Both earlier versions returned without showing the expected refusal.
- After receiving an invalid table, two consecutive launch failures on 18 returned an error without any install. The second attempt used the submitted table. Both earlier versions exited on the first failure.

The 13 changed paths against 17 include five new Rust files. `final.zip` contains 857 source and build inputs over `48e8271`. Their modified-input SHA-256 is `728582c4f20af27253e291343e1f138a31d6cc2c39d5a2b676b2f53b1c66f36a`. See `final.diff` and `capture.log`.

The general release run passed 770 cases with five excluded for separate execution. Overlapping selections passed 422 development, 514 journal-enabled release and 23 standalone editing checks. Both strict lint runs, touched Rust formatting, maps and the shipping build passed. Windows reported incremental cache finalization notices. The standalone harness reported unused items. One concurrent command log write during the first round dropped the release lint label. The recorded repeat and both final lint checks completed successfully. See `last-checked-suite.log`, `last-checked-selection.log`, `last-checked-focused.log`, `final-standalone.log`, `last-format.log`, `last-checked-lint.log`, `last-checked-release-lint.log`, `maps.log` and `final-shipping.log`.

All five separate checks passed in isolation. The local verifier compared all 857 files with the archive, the original tests-first and final diffs, the review changes and all 740 prior test names. It matched the three executables with their symbol files, found both new refusal messages in shipping and checked that selected test and disposable markers stayed out. See `isolated-extra.log`, `18-list.log`, `verified-complete.log` and `manifest.txt`.

## Final approval

Claude approved marking slice 18 Done on the corrected inputs with no remaining blockers in `recheck18.json`. The first review covered the full diff. The recheck covered the incremental diff, live session and target, zoom behaviour, the trial and supporting evidence. Claude read the results. Compilation, checksums and verification ran locally. The tracker now names the session, target and editor paths.

The zoom comparison runs Edit with Apply and New with Cancel. It does not separately automate New with Apply after zoom. The Docket field and rotation checks verify refusal and preserved drafts without matching the exact message. The first review files are in `round1`. The later zoom tests and `zoom-red.log` are in the main evidence directory. See `after-review.log` for the post-tracker verification. Approval covers only R2.01, R2.03 and R2.07–11 within slice 18.
