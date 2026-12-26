# 23 · One issue through page, table and resize recovery

## What the publisher sees

A correction creates a continuation. Add puts a blank before that continuation. A three-page table goes on the blank. After a failed visit, the visit button takes the editor to the existing blank. When the table's last page cannot be prepared, the editor retains the submitted cells. Retrying produces one table. Cancelling a later resize restores the story and leaves both artwork actions available.

Undo removes the table, then the blank. The correction and its continuation remain. Redo the blank, save, reopen and cancel another resize. The table can still be redone. Even a refusal to save the redone table leaves the change available. After releasing the file lock, retry and reopen restore all three parts once. The appendix photograph and story survive.

## Scope and starting point

This verifies [the joint contract](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md#joint-acceptance-tests) and [the saving cases](../plans/REPAIR_4_SAVING_AND_RECOVERY.md) on one local Windows revision. It adds two regression tests. All six paths are under `desktop/src/book/regression`. No shipping or format change. No redesign of Book, Magazine, file identity, history or page ownership.

The sibling evidence folder is `repair-23`. Before editing, `before.log` verified all 893 approved 26 inputs and the previous binaries. `archive.log` compares the relevant paths with the original 800-file archive. The first three attempts calibrated the fixture. The appendix owns slots 5–7. The photograph already contributes one artwork edit. Leaving the linked story for a single-frame blank removes its active linked selection. The test requires this removal and compares the remaining projected parts. See `initial.log`, `appendix.log`, `history.log` and `focus.log`. These were test assumptions. No product code was changed to pass them.

## What was exercised

The [joint workflow](../../desktop/src/book/regression/page_baseline/acceptance/trial/preparation/workflow.rs) starts the control and the interruption run from byte copies of one saved issue. Each run creates its own identities. Both check the same expected orders and stack depths. The final test compares all six page renders and the appendix bytes directly between the two runs. Within each run the accepted table supplies the reference identities, bytes and histories. [Recovery](../../desktop/src/book/regression/page_baseline/acceptance/trial/preparation/workflow/recovery.rs) compares restored selections, binding, history parts, native document, pages, orders and assets. [Proof comparisons](../../desktop/src/book/regression/page_baseline/acceptance/trial/preparation/workflow/proofs.rs) compare the pixels on all three table pages at 100% and 200% before cancellation and after replay, Save and reopening.

| Case | Same-build observations |
|---|---|
| S.01 | Editing the linked story creates slot 8. The new blank is 9. The table occupies 9, 10 and 11 before 8 in native, manual and reading order. Two Select Undos leave the previous photograph edit, text and linked continuation. Redo restores the three artwork entries. |
| S.02 | Interrupt the second added page while creating its folio editor. Apply returns the submitted cells and reason, Cancel leaves the exact trial checkpoint intact, and a new Apply succeeds once. The earlier [installation checks](REPAIR_19_INSERT_INSTALLATION.md) also run with and without this interruption alone. |
| S.03 | A linked frame previews a third host. Fail adoption during Cancel. Save, Open, Add, Insert, Undo and navigation refuse, Close stays open and the primary bytes remain unchanged. The editor remains in cancellation recovery. Close offers Retry Cancel and Return to the original frame. Retry restores the selection and accepted publication. The separate `resize22_joint_table` verifies immediate Select Undo. [22 recovery](REPAIR_22_RECOVERY.md) covers F7 and competing versions. |
| S.04 | The [contents variant](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/combined.rs) uses the same seed recipe, adds 36 headings and opens independent copies of that saved edition. With the same forced failure to stabilise, Add keeps both automatic sheets and the warning. A failed then retried resize cancellation retains the warning. Table Apply refuses and retains the model. After successful repagination the real table reopens in order 8, 10, 11, 9. All [18 placement cases](REPAIR_26_TABLE_PLACEMENT.md) run again. |
| S.05 | Save and reopen, Undo both, Redo the blank, save while the table is undone and reopen. Cancel a resize and Redo. An exclusive lock on a second handle prevents checking the original. Both dirty flags, both history directions, accepted parts and file bytes survive. Unlock and save successfully. The [separate journal cases](REPAIR_20_INSERT_REPLAY.md) compare against an uninterrupted append. |
| S.06 | Stop the accepted Add before its visit, retry via the visible button action, and verify active page and frame bindings. The old Undo Add offer is present while the visit is pending. Retrying the visit retires it. A captured stale action does nothing. The offer remains absent after failed and successful Apply. Withhold a table image during drawing. Restore it, redraw and compare the checkpoint with one composition. The separate `table20_refresh_after_apply` covers the workspace paint route. |

The page command owns its acceptance and later visit. Insert owns the model and grouped artwork including growth. The editor owns private resize geometry. Book still supplies the live slots, editors, page order, Docket and artwork projections. Magazine still supplies the publication parts and journal. The independent Book and Magazine programme remains queued.

## File checks and restrictions

The [08 common checks](REPAIR_08_COMMON_SAVE.md) were repeated separately. The same checks cover template and legacy installation, Close and Open refusals, append, backup and writer interruptions, protection of new names and recovery. Desktop and Record test names were compared to the original 08 selections. R4.07 repeats 14 logged journal interruptions for Add plus two blocked backup name cases, with and without a failed visit. R4.08 covers 28 interruptions after Apply, Undo, Redo and a change to Redo with the same visible pages. R4.09 covers 21 resize journal interruptions plus the pending, stale and recovery cases.

The desktop tests use scripted dialog responses, real temporary files and controlled failures. The two new runs compare matching outcomes within each publication. They do not assert byte equality across independently generated IDs. UI appearance, manual folder selection, shutdown, power loss and untested volumes remain outside this check. The earlier [copy confirmation warning](REPAIR_07_COPY_CONFIRMATION.md), [revision and replay questions](REPAIR_24_REVISION_AND_REPLAY.md) and [Windows writer limits](REPAIR_25_WINDOWS_WRITERS.md) remain open. Live antivirus timing is unverified. Delayed results and deliberate replacement remain outside the current desktop policy. No Alpha or platform sign-off follows from this review.


## Review follow-up

Claude found no blocker on the first input set in `review23.json`. The first verified packet is in `first`. The [visit handler](../../desktop/src/book/pages/follow_up.rs) clears the missed visit after a successful retry. The review suggested looking for the special Undo after retry. A positive check belongs before retry. The test now checks both stages, the parked linked caret and the captured stale action. The [editor](../../desktop/src/editor/resize/cancel.rs) owns pending cancellation, so the test checks that state directly and checks the two Close choices.

`corrections.diff` also adds direct control comparisons, image and metadata equality, the selected artwork immediately after Redo, the intermediate reopened history depths and the precise pre-write refusal. These are additional tests only. The separate workspace display test and interruption matrices remain necessary.

## Final verification

Base `48e827182e92e74628a7e1024b5d2003d90b4eee` with the previously approved local changes. The 897-file source archive includes the two changed module declarations and four new test files. Modified-input SHA-256 `d9a0e2dbec35deee67441ff4402663edfe8ca81ecaa56aac381b99e9e94354a2`. Diff SHA-256 `175258f38c821e6ee10db90950fca6dcf9625a6b4168f416ab68b42007d8709a`.

| Run | Result |
|---|---|
| Development and release with journal tests | 534 and 597 passed respectively. |
| General release | 846 passed. Five additional tests passed separately without the other suites. |
| Standalone editing | 23 passed. |
| Common file checks | 149 desktop and 259 journal-enabled Record checks passed. The ordinary release run also passed 114 Door and 259 Record checks. Counts overlap. |
| Quality | Both desktop and both Record strict lint runs, touched formatting, source maps, default feature tree and shipping build passed. Windows reported development cache notices. Four earlier formatting differences remain outside the change. |

The [G4 comparison](../plans/REPAIR_1A_A03_A04_TESTS.md) uses test names. It includes the 134 focused, 85 default, 13 standalone, 482 earlier release passes, four formerly failing stale-page checks and five separate cases. All 849 tests from slice 26 remain. The common selections retain all 127 earlier desktop and 259 Record cases. `interruptions.txt` collects the 63 journal outcomes. The two additional blocked-name cases are checked separately in `replay16_backup_name_blocked`.

The shipping executable matches 26 byte for byte at SHA-256 `8924f347f6375401dcc629a0e1857b732af4e8c8c2f659180afdb571902d9bb7`. The verifier checks binary and symbol identity and excludes regression and disposable probes from shipping. From the main tree run `python -B ../verity-rebuild-worktrees/repair-23/verify-final.py`. See `verified.log` and `summary.log`.

## Approval

Claude independently approved marking 23 Done as verification only in `recheck23.json` on the final inputs. Claude read the diff and evidence. Local checks computed the hashes, repeated the tests and verified the shipping application.

The appendix comparison that matters is the end of each run against its own start. Both copies start with the same bytes. The joint test takes Retry Cancel. It verifies the other choice is offered. Its operation relies on the separate resize tests. The additional draw check compares the checkpoint. The existing workspace test supplies the evidence for the editor's own refresh. `proofs.log` is the two-test development run. The wider runs and their final capture checks are listed in `summary.log`.
