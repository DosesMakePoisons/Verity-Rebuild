# Slice 20 · Table replay, reopening and interrupted Save

A price table spans three pages. The publisher corrects a price on a continuation, saves, reopens and uses Undo. Even if the pages look just as they did at the last save, Redo must remember the correction. The complete reading edition must contain the table once.

This review covers [R2.17–18](../plans/REPAIR_2_TECHNICAL_INSERTS.md), [R4.08](../plans/REPAIR_4_SAVING_AND_RECOVERY.md) and [S.05–06](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md). Table placement relative to automatic contents remains held in 26. The resize test uses the existing cancellation route. Recovery from a failed resize cancellation belongs to 21–22.

## What failed first

Evidence lives in the sibling directory `verity-rebuild-worktrees/repair-20`. Before editing the live routes, `before.log` verified all 863 inputs from 19. The comparison in `original.diff` applied test instrumentation to the 800-input archive used for 09. Three of eight cases passed. Four final-sync cases and the display failure case failed there. The old build also wrote `archived.v11` for a later compatibility check.

On the approved 19 inputs, `tests-first.diff` and `tests-first.log` record eight passes and six failures. A stopped final sync could leave history advanced. A display failure after Apply requested exit. In the additional saved-looking case, navigating to the table during Redo lost Select, so the following Undo missed the artwork history. The second growth step and mismatched peer checks already passed.

## What changed

- [Insert replay](../../desktop/src/book/art/insert_replay.rs) uses the page replay checkpoint. It checks the source page and peers, prepares changes to native pages and artwork, verifies pagination and order, prepares any visit and synchronises before advancing the cursor. Only then does it display the destination. Select survives the visit. Existing single-part, same-size and shrinking edits use the model change in ordinary artwork history. Page commands keep their earlier route.
- [Display retry](../../desktop/src/pointer.rs) belongs to the open book. A successful insert requests a display. If drawing fails, Verity keeps the issue open, reports the interruption and requests one redraw. Further failures wait for ordinary redraw events. A successful draw ends the retry. There is no second Apply.
- No change to the publication format, storage protocol, typing handoff or placement rules.

## Checks on the repaired code

| Check | Evidence |
| --- | --- |
| Undo and Redo | [Replay cases](../../desktop/src/book/regression/page_baseline/acceptance/trial/tables.rs) stop at the second native growth step, change a peer or stop immediately before the last sync. The sync cases cover growth, a same-part-count edit and shrinkage. Compare both stacks, publication, selection and disk, then retry, save, reopen and reverse. The sync injection tests the call boundary. |
| Reopen and read | The disposable test in `proof.diff` opens the archived file without changing its bytes. It edits an 85-row table from the second part, saves and reopens it with 86 rows. After reopen and after Redo, all three models, PNGs, decoded pixels and metadata match a fresh composition. Each part renders at 60% and 140%. The full reading range gives one table. The first part alone, continuations alone and a range missing the last part all retain the whole-table warning. |
| Add and resize | [Joint cases](../../desktop/src/book/regression/page_baseline/acceptance/trial/tables/joint.rs) save a separate blank and an insert, reopen, undo the insert, save and reopen again. Cancelling a frame resize leaves the table on Redo. Redo restores the group once with the same native IDs, links, assets and history across Dockets. A failed Add visit can be retried without adding history. Applying the table then retires the earlier Undo Add offer. |
| Display | Remove a required image for two workspace draws, restore it and compare the recovered pixels with another draw. The insert composes once. A later unrelated failure follows the original exit policy. This exercises offscreen workspace drawing and the window error decision. It does not simulate a Windows compositor outage. |
| Save | [Storage cases](../../desktop/src/book/regression/page_baseline/acceptance/trial/tables/storage.rs) cover Apply, Undo, Redo after cancellation and unchanged pages with changed Redo. Seven runs each cover interrupted backup, failure before append, failed readback, partial append, uncertain sync and two deferred inspections. Compare primary and backup bytes with a clean append, check write counts, recover or rescue under a new name, reopen and exercise both shortcuts. |

## Verification

`final.diff` compares 13 paths with 19, including four new files. `final.zip` contains 867 inputs over `48e827182e92e74628a7e1024b5d2003d90b4eee`. Modified-input SHA-256 is `ece4f425ffbcb589dfb4c51d6782f5a953597c09986c6812de6a0645f480b69d`. The commands and outcomes are in `commands.txt`. Windows reported incremental cache notices during development builds.

The full release run passed 789 tests. Five further checks passed separately with a single test thread. All 784 earlier cases remain. The overlapping development and journal-enabled release selections passed 441 and 537 tests respectively, including four storage cases in the latter. The standalone editing suite passed 23. Both strict lint runs, formatting of the touched Rust files, source maps and the shipping build passed. `verified-complete.log` checks the source archive and both diffs, matches executable and symbol identities and checks expected markers in shipping and test builds. These checks do not establish a reproducible build.

## Independent review and follow-up

Claude approved marking only 20 Done with no blockers. See `review20-request.txt` and `review20.json`. Both strict lint runs passed again with all 867 source hashes checked before and after each run in `approved-lint.log`. The following extra checks used disposable copies of that archive and did not change the reviewed inputs.

- **Contents warning.** Under 19 an insert could be undone or redone while a warning persisted. I kept the stricter Repair 2 check for replay. If contents page numbers still fail to settle, correct the contents problem and retry the same Undo or Redo. This differs from the manual page rule for an identical warning. In `follow.diff` and `follow.log` a standing warning with visible contents siblings stopped both directions for a single part and a growing table. The issue, selection, warning and both history stacks survived. Both directions worked when pagination succeeded. This leaves the placement choice in 26 open.
- **Cross-references.** [Page order invalidation](../../desktop/src/book/docks/sheets.rs) clears destinations and every page preview. The second check in `follow.log` inserted an earlier equation, then undid and redid it. The dependent thumbnail on another page matched the expected numbering and a fresh render each time.
- **Saved examples.** `rounds.diff` and `rounds.log` cover seven examples including two parts growing to four in either display order, shrinkage and single-part edits. Each checks live Undo and Redo and repeats through saving and reopening on both sides of the change. The first disposable attempt used the test helper directly, bypassing the dialog's switch to Select. The final run uses the editor's Edit command for changes and checks the cursor moves once.
- **Limits.** The archived file and extra comparisons remain outside the shipping tree. The zoom checks exercise successful drawing. Pixel equality was checked on the underlying part images. The display retry covers the redraw after a dialog Apply. Undo and Redo retain the ordinary window error policy. A skipped draw reported as successful for a zero-height or oversized view can end the retry.
