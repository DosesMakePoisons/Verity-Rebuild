# Repair 12 · Shared page preparation

[Tracker](../plans/REPAIR_TRACKER.md) · [Shared contract](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md) · [Page commands](../plans/REPAIR_1_PAGE_COMMANDS.md) · [Technical inserts](../plans/REPAIR_2_TECHNICAL_INSERTS.md)

Adding a blank page gives you a body frame and a folio. A three-part table on that page needs two more pages. The two are now built together in a private copy of the native page state. If the last editor or snapshot fails, neither page has entered the issue. The table can be tried again without losing the earlier paragraph or the prior Redo.

## Responsibility

- [Page preparation](../../desktop/src/book/pages/preparation.rs) owns the private native revision, new page drafts, observations, editors and initial snapshots. Each extra page follows the preceding one in the same Docket and inherits its size and working format through [native growth](../../desktop/src/book/native/ownership.rs). Blank and Duplicate use one page. A table prepares only the shortfall and collects the native growth records in order. The completed batch transfers its pages, links, observations, stories, editors and preview slots together.
- [Page commands](../../desktop/src/book/pages.rs) still own the target guard, manual sequence, publication, history and visit. Manual growth is still looked up after publication. [The insert trial](../../desktop/src/book/insert/trial.rs) keeps its original rollback copies, insertion position, sequence, order rebuild, pictures, publication, grouping and selection. The second table page can follow an uncommitted predecessor. Preparation uses one native clone for the batch. The previous implementation cloned native state once per new page.
- This is the behaviour-preserving extraction in 12. It does not finish manual page acceptance, pagination, the full insert transaction, changes to automatic sibling placement or the broader target and resize cases. Keep the final recheck from 11 when a separate installation point exists.

## Tests and baseline

All 831 inputs matched [11](REPAIR_11_PAGE_TARGETS.md) before edits. The [four tests](../../desktop/src/book/regression/page_baseline/acceptance/trial/preparation.rs) use the real Add and table callers with test-only interruptions. On the earlier implementation, 80 focused tests passed. The one new failure observed nine live pages at the start of the second extra page on an eight-page issue. The extracted version still had eight. The same 81 tests then passed. The 25 recorded preparation traces agree apart from the intended intermediate page count.

- Add stops before native growth, immediately after allocation, before the second editor, before its snapshot and after preparation. A new request builds each editor and snapshot once. The legacy eight-page controls include Undo, Redo, saving and reopening with an initially absent sequence.
- An 85-row table stops at the same five points on its second extra page, then separately after the table sequence write and order rebuild. The failure checks compare native state including the counter and archive, both dirty flags, saved and observed pages, serialized history and links, editor bindings and drafts, focus, order, selection, asset state and unchanged file bytes. Each retry checks one grouped step. The existing counter-limit case exercises a real allocation refusal.
- The successful table controls start on the sequence sheet, a page with a selected photograph and a newly added blank. They check the three part locations, native, manual and display order, Docket, format, body and folio bindings, snapshots, grouped Undo, restored selection and matching identities on Redo. Existing tests cover save and reopen. The tests use scripted interruptions and programmatic commands. They do not exhaust the insert dialog, frameless cover or resize variants.

## Remaining manual Add failure

Two **R1.07** interruptions after preparation still leave an extra page in memory without an artwork Undo step. On an eight-page issue after typing on slot 2, a stop immediately after writing the manual sequence leaves nine native and manual pages but eight displayed. A stop immediately after rebuilding order leaves nine in all three. Both retain the typed paragraph, dirty flags and original file. Neither is safe to treat as a completed Add. These are injected errors at points where the normal code does not pause.

I ran the same probe separately on disposable copies of the 11 and 12 archives. The observations matched. This is an existing limitation beyond the builder. Carry both into 13 and 14 and check the eventual installation boundary from 11. See `probe.rs`, `overlay.py`, `original-probe.diff`, `candidate-probe.diff` and `comparison.log`. The paired comparison checks equivalence only. The ordinary suite does not count those two interruptions as successful rollback cases.

## Evidence

The local folder is `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-12`. See `before.log`, `tests-first.zip`, `tests-first.log`, `after.log` and `commands.txt`. The tests-first archive contains the unchanged tests and test-only observation points on the old code. The first compile needed a qualified Capture type. One attempted launch had no command set and ran no tests. The complete release comparison followed.

The five changed source and test paths include two new files. The 833 inputs in `final.zip` and `manifest.txt` have modified-input SHA-256 `4680060d1aa532b331a9c185aa05786fa8546cda4d46d0a5751d061823ca9cf5` over `48e8271`. See `final.diff` against 11.

The general release suite passed 622 cases with no failures. All five excluded cases passed separately. All 623 earlier names were retained. The overlapping selections passed 351 release tests with journal faults enabled, 267 development tests and 23 standalone checks. Both strict Clippy runs, changed-file formatting, source maps and the shipping build passed. Windows denied finalizing some incremental caches. Builds completed. The shipping executable and matching symbols passed the selected test-marker checks. The disposable probe strings were absent from both normal test executables and the shipping executable. See `verified-final.log` and `checksums12.txt`.

## Independent review

Claude approved this extraction and its preparation and rollback evidence with no blockers. See `review12-request.txt` and `review12.json`. Claude inspected the diff, live implementation, test evidence and selected logs. Claude did not rerun commands, verify the hash or certify the supplementary checks. I verified the final archive, changed paths, traces, test inventories and build outputs separately.

Only the second editor and snapshot were interrupted. Duplicate shares the builder and has existing success and replay coverage. An interruption with copied links and variable story counts still needs its own test in 17. Building and staging remain in one call. A later failure in the manual command can still leave the page attached as described above. Approval is limited to 12. The full R1 and R2 cases and release qualification remain open.
