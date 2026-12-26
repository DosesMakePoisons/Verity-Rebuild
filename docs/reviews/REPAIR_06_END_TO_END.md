# Repair 06 · Recover the paragraph before adding a blank

[Tracker](../plans/REPAIR_TRACKER.md) · [Acceptance criteria](../plans/REPAIR_1A_PENDING_INPUT.md) · [Linked text and completion](../plans/REPAIR_1A_A03_A04_TESTS.md) · [Live recovery](REPAIR_05_LIVE_RECOVERY.md)

A publisher edits a linked story on page 4. Another story has a correction waiting. When the first story grows and publication stops, the continuation belongs to the typing. No blank has been added. **Retry edit** finishes the text. The next Add is a new choice.

| Where the publisher asks for a blank | Reading order after Add | After page Undo |
|---|---|---|
| Page 4 | Page 4, blank, continuation | Page 4, continuation |
| The continuation | Page 4, continuation, blank | Page 4, continuation |

The text goes straight from page 4 to the continuation in both orders. Redo restores the blank in its chosen place. This verifies the tested part of Repair 1A. The separate late target failures still prevent general approval of page commands.

## What was tested

- **False Saved and R1.02.** A01 controls were rerun. The [original release evidence](REPAIR_1_BASELINE.md) matches the recorded SHA-256 for `r1-release.log`. It shows “Saved” after the first native sync failed. The same missing mapping in the [original regression](../../desktop/src/book/regression/page_baseline.rs) now reports “Edit pending” with both dirty flags still false. The [new live test](../../desktop/src/book/regression/page_baseline/pending/end_to_end.rs) restores the mapping before looking, repeats the failure, then stops F5 after sync. Pending survives. A successful F5 produces “Unsaved changes” without a blank or a write. A separate Save and reload preserve the formatted story. The next unchanged Save appends zero bytes. The original failure was checked against the archived run. The old application was not rebuilt.
- **A03.6, A04 and R1.03.** The page 4 test uses a clean run and forced stops immediately after linked installation or after first sync for each target. Both interrupted paths fail twice at position refresh and again at destinations. The Add and Save commands are refused during recovery. The test compares native, manual and display orders, identities, story frames, confirmed file bytes and the second editor’s text. A second publication is quiet. The shared Add harness checks earlier pages, story bytes, assets, artwork history, Undo and Redo across reloads. [A separate Windows process](../../desktop/src/book/regression/page_baseline/pending/end_to_end/restart.rs) then reads each of the six saved issues and repeats page Undo and Redo in memory. The parent checks for the child’s completion message and unchanged disk bytes. A follow-up run of the same release test binary recorded six distinct child process IDs in `children06.log`.
- **Before adoption and changed targets.** Swapping two host slots simulates a changed binding. Two refused Add requests leave the proposal available. After the original binding returns, F5 finishes the text. The ordinary R1.02 regression uses a fresh Add to retry. This linked scenario did not exercise a fresh Add as the retry itself. A focus switch to the continuation after input and before the target check refuses Add. The next deliberate request succeeds. A switch *after* that check is one of the four outstanding R1.04 failures.
- **Private cancellation after adoption.** The [negative control](../../desktop/src/book/regression/page_baseline/pending/controls/recovery.rs) replaces the identity of an unrelated page (slot 7) before cancelling a private rotation, dimension, frame, artwork, spacing or transform change. Cancellation cannot grant F5 permission on that altered issue. The parked text survives. The unchanged controls in 05 still recover. This simulates an intervening change on disposable state.
- **A06–08 and J11.** With the journal feature, a real writer is interrupted during backup. Two forced stops in publication leave both problems visible. F5 cannot enter storage. Declining consent leaves both files unchanged. Confirming it finishes only the old backup. A separate Save matches a fresh writer’s single append byte for byte. Reopening preserves the document, paragraph and earlier optional data. Another Save appends zero bytes.
- **A09–10 and G1–4.** Reruns include [caller guards](REPAIR_04_CALLERS.md), [common save checks](REPAIR_08_COMMON_SAVE.md), live warnings, consent and rejection, private controls, history and replacement. These use application routes, scripted prompts and injected interruptions. There is no new OS shutdown, clipboard or interactive timing claim. The comparison checks names and outcomes. Existing tests include earlier assertions updated when recovery was connected.

## Evidence

The working tree matched all 825 approved 05 inputs before edits. Only five desktop regression files changed, including two new files. No application logic or persistent format changed. The candidate includes 827 inputs over `48e8271`. Modified input SHA-256 is `61090a8a8944cccbaf5ff2c933193f99141c66e646fc0de4e06468b08fb59f05`.

The evidence directory is `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-06`. The first test build exposed a duplicate `linked_on` helper in the existing `page_baseline.rs` test file. After correcting it, the first cases, journal and restart runs passed. See `first-cases.log`, `journal-first.log`, `restart.log`, `commands.txt`, `final.diff`, `final.zip`, `comparison.log` and `verified-final.log`. The selections overlap.

| Check | Outcome |
|---|---|
| Full release | 598 passed. Four known failures. The five excluded checks passed separately. |
| Release with journal faults | 266 passed, including the prior 134 focused tests and all 44 installation and recovery checks. |
| Default development | 194 passed. The earlier 85-test filter now selects 98, all passing. |
| Standalone | 23 passed, including all 13 earlier cases. |
| Delivery | Both strict desktop Clippy runs, formatting of the five files, release build and source maps passed. The three release executables matched their symbol files. The default shipping executable excludes the tested markers and interruption hooks. Windows reported access denied while finalizing some incremental caches. Compilation and tests completed. |

All 491 names from the 1A.3 release inventory and 603 from 05 remain in the 607-test inventory. Four new cases run by default. The backup case requires `journal-tests`. The full run still exits unsuccessfully on these four [target tests](../../desktop/src/book/regression/page_baseline/stale.rs) assigned to 11.

- `r1_04_delete_eligibility`
- `r1_04_delete_new_library_source`
- `r1_04_late_add_focus_change`
- `r1_04_late_move_endpoint_replaced`

## Independent review

Claude approved bounded 06 with no blocking findings in `review06.json`. Claude read the diff, selected source files and results. I ran the tests and verified the archive and digests. The report distinguishes the linked F5 case from the ordinary Add retry and identifies the simulated states. The follow-up process check and command notes are in `children06.py`, `children06.log`, `restarted06.log` and `command-notes.txt`. No reviewed source changed.

## Limits

The controls exercise two affected stories and deliberate faults. They do not simulate every change to every page, frame or story between commands, and do not prove every system crash or damaged publication is recoverable. Automatic observations, private trial and editor history checks also rely on the earlier isolated cases. Withdrawal remains limited to a verified unaccepted linked edit. The changed identity control proves refusal and preservation only. The test does not attempt to repair that deliberately changed issue.

Keep X14 and native_reading open for 07, the wider Windows writer matrix for 25, TD69 for navigation, forced resize cancellation for 21, and the table placement decision for 26. R1.18 with R4.07 still requires the later interrupted manual-page Save and replay work in 16. No release approval, commit or implementation of a subsequent slice.
