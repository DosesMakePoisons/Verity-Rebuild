# Repair 14 · One Undo entry for Add

[Tracker](../plans/REPAIR_TRACKER.md) · [Page commands](../plans/REPAIR_1_PAGE_COMMANDS.md) · [Pagination and rollback](REPAIR_13_PAGINATION.md)

A publisher replaces a shared picture on one page, checks its copy on another, then adds a blank later in the issue. Undo removes the blank. The picture stays updated in both places. A second artwork Undo reverses the picture change. The tests repeat this after saving and reopening, including saving with the blank undone.

## What changed

- [The page trial](../../desktop/src/book/pages/trial.rs) takes the existing checkpoint after earlier typing and any linked continuation have settled. For Add, [artwork history](../../desktop/src/book/art/add.rs) holds the previous stacks aside. Only the new capture receives the attempt's temporary identity. It is cleared before acceptance and skipped by serialization. No new file field or saved ID is required. A missing entry, an equally shaped older one, multiple entries, artwork peers, mixed changes or pre-existing growth all refuse the Add.
- [The page check](../../desktop/src/book/pages/trial/add.rs) compares the prepared blank, both stories and their frame hosts, numbering, editor bindings, observed artwork, slot mapping, size, working format and Docket. It checks the native predecessor, manual sequence including removed pages and complete display order independently. For example, adding from the first of two automatic contents pages puts the new page after that source in native order and after both siblings on screen.
- The captured step must match the original and final sequence sheet exactly and carry the prepared growth. Only then does it join the previous Undo entries and clear Redo. Earlier input and both history directions survive refusal. The existing checkpoint restores state and invalidates derived previews and destinations. Previously saved entries keep their existing replay rules.

## Tests first

[Tests](../../desktop/src/book/regression/page_baseline/acceptance/trial/addition.rs) run the real page action with [test-only interruptions](../../desktop/src/book/art/add_probes.rs). The [existing Add checks](../../desktop/src/book/regression/page_baseline.rs) compare the three orders, page identities, stories, artwork and history across shortcuts, save and reopen.

| Case | Evidence |
|---|---|
| R1.10 | Suppress capture, remove the slot before growth lookup after the push, or interrupt after attachment. Compare two Undo and two Redo entries in order, accepted typing, native state, editor drafts and unchanged file bytes. Retry once. Also interrupt after genuine linked continuation growth. |
| R1.11 | Replace an independent photo and separately a shared source. Check the earlier edit and its own Undo and Redo after undoing Add. |
| R1.12 | Reject an extra photo adjustment at capture, changed paper on the sequence sheet, duplicate peers, or a late unrelated change even when the observed copy agrees. |
| R1.13 | Exercise empty and unrelated history, substitute a serialized copy without the fresh identity, duplicate the step, mix in frame changes, inject or lose growth, change the slot, page, owner, predecessor, placement, starting sequence, display, mapping, paper or folio. |
| R1.19 | Exercise the implicit eight-page sequence on a saved issue and retain the original legacy file tests in Text and Select. Undo restores the absent sequence. |

## Limits

This approval covers admission of a single manual blank. A separate contents change that cannot be proved as part of that blank causes refusal. The command checks the earlier settled state and the prepared additions under an exclusive borrow. It relies on the existing append-only story and link path. It does not revalidate every historical row or clone the whole issue. Failed visits remain in 15, replay conflicts and interrupted saving in 16, other page commands in 17, and table acceptance in 19.

## Evidence

Local folder `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-14`. The 837 inputs from [13](REPAIR_13_PAGINATION.md) matched before editing. See `before.log`. The first run exposed 15 failures in 24 cases. Two further tests covered mixed frame changes and pre-attached growth. The resulting tests-first run had 16 failures and 10 passes. See `tests-first.zip`, `tests-first.log`, `calibrated.zip`, `calibrated.log` and `tests-first.diff`. After correcting a compiler error in the native error conversion, all 50 focused tests passed. The final version also addresses nesting and argument counts flagged by Clippy.

The seven-file source delta is in `final.diff`. The 841 inputs in `final.zip` have modified-input SHA-256 `ea2206a102ea365570bf59f11917a5d52c75989bdaa68994838b6fd8248d4931` over `48e8271`. All 643 existing tests remain. The release suite passed 664 with zero failures and the other five passed separately. Overlapping runs passed 316 development tests, 400 journal-enabled release tests and 23 standalone editing tests. Both strict Clippy runs, formatting of the changed files, source maps and the shipping build passed. Windows reported access denied finalizing some incremental caches. The builds completed.

See `commands.txt`, `14-list.log`, `manifest.txt`, `verified-final.log` and `checksums14.txt`. The verification compares the current files to the archive, checks the test inventory and the exact delta, matches executables to their symbols and checks for test-only markers in the shipping build.

## Independent review

Claude approved R1.10–13 and R1.19 only, with no blocking findings. See `review14-request.txt` and `review14.json`. Claude read the source, tests-first and final diffs, failure and focused results, full release log and lint evidence. Claude did not rerun commands, recompute the digest or inspect the later supplemental runs and shipping verification. Those checks were completed locally.

The refusal message for extra generated contents is general. No natural document was shown to require a new contents continuation during Add. Keep a specific explanation and an additional history interruption with contents siblings for follow-up. The existing sibling success cases and the separate pagination rollback cases passed. Preserve the rule that no operation needing earlier history can run while the two stacks are held aside. Recheck that assumption if the publication path changes. Claude also suggested checking for stray detached anchors and independently confirming working-format inheritance. These were nonblocking observations.
