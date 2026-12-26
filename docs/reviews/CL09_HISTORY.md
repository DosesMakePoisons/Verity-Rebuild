# CL09 · Choosing and protecting Undo

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL09 only. Separate Claude Fable sessions wrote the cases and the implementation. Codex verified both. The Book and Magazine programme remains paused.

## A story runs onto another page

A designer extends a linked story, then changes the paper colour on a different sheet. Undo in text mode should remove the extra words and their continuation while keeping the colour. After Save and reopen, Redo should restore the same continuation. Undo in selection mode should then remove only the colour. The two histories must remain usable independently.

## What moved and what stayed

| Owner | Responsibility and first check when something goes wrong |
|---|---|
| New [history_command.rs](../../desktop/src/book/history_command.rs) · PUB-32, 105 | [Book](../../desktop/src/book.rs) declares the module. App::history moved here from [interaction.rs](../../desktop/src/book/interaction.rs). Inspect the caller, editing boundary, transform mode and single selection first. Without a publication the editor handles history directly. A successful replay that changes the editing or browsing page keeps the new destination. |
| [art/linked.rs](../../desktop/src/book/art/linked.rs) · PUB-121, 122, 93 | validate_stack and validate_target moved from [art.rs](../../desktop/src/book/art.rs) beside their private caller History::check and the cover projection. The parent no longer imports Insertions. check_peers stays shared with ordinary artwork replay. Compare the first divergent saved and projected step on the affected side of history. |
| [native/reflow_history.rs](../../desktop/src/book/native/reflow_history.rs) · PUB-31 | Keep editor replay, continuation ownership checks and compensation beside native state. Inspect the recorded editor page step and the identities of frames on the proposed removals. |
| [art.rs](../../desktop/src/book/art.rs) · PUB-120 | Keep artwork stacks, steps, movement checks and ordinary replay together. Trace the original entry separately from the projected copy. [Page replay](../../desktop/src/book/art/replay.rs) and [insert replay](../../desktop/src/book/art/insert_replay.rs) retain their own checkpoints. |
| [art/undo_add.rs](../../desktop/src/book/art/undo_add.rs) · PUB-33, 123 | Keep proof capture and verification with the special reversal. [Follow-up](../../desktop/src/book/pages/follow_up.rs) owns the outstanding request and lookup of the accepted page. Compare its request number and order first, then the exact history entry and dependencies. |

The implementation makes dependencies explicit in the three history modules and the new command file. All three relocated functions retain their signatures, visibility and bodies. The two validators now have a narrower module boundary. The command still borrows App and the replay methods still borrow Book. Moving the command improves discovery without reducing its write access.

## Which rules protect the work

- **C1, C2, C7 · Command routing.** Ordinary Undo and Redo check the pending edit boundary before choosing an artwork or story step. The [inspector](../../desktop/src/book/studio.rs), [docket](../../desktop/src/book/transform/docket/input.rs) and [workspace artwork action](../../desktop/src/book/workspace/actions.rs) request artwork directly. [Verification](../../desktop/src/book/verification.rs) exercises that operation too. [Combined replay](../../desktop/src/book/native/combined/replay.rs) chooses a recorded operation independently of current tool mode.
- **C1, C2, C7 · Story rollback.** Settle input first. A step without growth checks its frame and uses editor history. Before undoing growth, validate both artwork stacks with the current order and again with the shorter order. Check that continuation pages belong to this story and contain no objects, fields or other stories. Prepare native changes on a copy. If preparation after the editor step fails, attempt the inverse editor step before returning. After installation, refreshing positions, resetting order and focusing can still fail. This is a limited compensation path.
- **C1, C7, C8 · Artwork replay.** The shared stack checks work on cloned pages. History::start also checks both stacks before recording observed pages. The shorter-order check runs during combined capture and release as well. Ordinary artwork replay refuses an active gesture, publishes, projects the selected entry, applies the edit, transfers the original and publishes again. Its final publication occurs after transfer. Page and insert replay have different recovery boundaries.
- **C1, C7 · Stale Add.** A visible Undo offer uses an epoch hint. The actual guard rechecks the top entry, epoch, serialized bytes, document, editor revisions, dependencies, observed pages and destination. The surviving visit must still plan successfully and native detach must succeed on a copy before the entry can move. These runtime checks preserve the prior paragraph and artwork histories on a stale request. The shortcut routes remain separate.

## Following a change through Save

- [Opening](../../desktop/src/book/opening.rs) initializes the saved page copy and clean history. Recording an artwork step pushes it onto Undo, clears Redo and advances the epoch. [Page entry capture](../../desktop/src/book/art/add.rs) temporarily sets aside both stacks before accepting the checked addition.
- Ordinary artwork transfer increments the epoch and sets history_dirty. Story growth replay sets history_dirty when it installs the staged story and order. Page and insert replay also set dirty. The special missed Add sets both flags itself. The [page checkpoint](../../desktop/src/book/pages/trial.rs) and [insert trial](../../desktop/src/book/insert/trial.rs) restore artwork and prior flags on their rollback paths.
- [Acceptance](../../desktop/src/book/acceptance.rs) records changes and compares history_dirty and the saved pages to derive dirty. Interrupted input, withdrawal, linked handoff, thread and transform operations also mark changes. [Journal reconciliation](../../desktop/src/book/journal.rs) and [combined replay](../../desktop/src/book/native/combined/journal.rs) carry the disk baseline separately. [mark_saved](../../desktop/src/book/saving.rs) clears both flags and replaces saved_pages. None of the history routes inspected here acknowledges a disk write.

## Tests and debugging evidence

The [two new cases](../../desktop/src/book/regression/page_baseline/visits/cl09.rs) share the [visit fixtures](../../desktop/src/book/regression/page_baseline/visits.rs). Separate Claude Fable sessions supplied the tests and implementation. Codex tightened the expected wording from the observed baseline and shortened the module comments. Nineteen original controls and both new cases passed before the move and after it with the same final assertions.

| Case | What the check proves |
|---|---|
| cl09_growth_undo_and_redo_keep_unrelated_artwork | Compare exact text, frame slots, native, manual and displayed order, artwork page and both stack counts. Save and reopen the shortened story. Restore the same continuation identity by Redo. Undo just the colour through selection mode. In a disposable copy, sending a growth step to artwork left three words instead of two at line 41. |
| cl09_stale_add_undo_spends_neither_stack | Capture the offered action, undo Add normally, then redo it. Try the old action after each step. Compare parts, document, orders and stacks before and after each refusal, then undo the accepted paragraph and both artwork entries. Bypassing the epoch check let the stale action succeed at line 92. |
| Existing checks | combined_preserves_cover_history_when_undo_reaches_growth and combined_rejects_an_unexplained_order_without_consuming_artwork_history cover a conflicting cover order. visit15_undo_refuses_changed_entry_and_dependencies checks a changed receipt. cl07_replay_restores_the_unsaved_checkpoint_both_ways exercises page replay in each direction. |

Each altered build passed the other new test. Importing validate_stack from the parent module failed with Rust E0603. This enforces the smaller scope. The order of checks and writes still depends on the calling code. The private proof and cloned pages preserve existing checks without adding a general transaction.

## Verification and limits

The 573 development, 636 journal-enabled release and 23 standalone cases passed. Release passed 885 cases and all five timing checks passed separately. All 888 previous test names remain. Selections overlap. Both strict lint configurations, formatting, maps, inventory, searchable viewer, tracker checks, shipping and binary provenance passed. Initial lint flagged missing backticks in comments. A rebuild while the test program was still running hit a Windows file lock. After it exited the rebuild and all 21 focused cases passed. The earlier development selection and disposable checks differ from final source only in documentation formatting. Windows reported incremental cache notes. See steps.txt for retries.

The shipping build reopened all eight edited page images exactly, also matching CL08. The backup and three typography previews matched expectations. Ten compatibility checks passed. The 18 publishing fixtures produced 13 successes including twins and five expected refusals. These are recorded fixtures. The searchable inventory covers 411 paths and 114 decisions. Its lexical traces still require inspection of actual callers.

Evidence is in the sibling folder `verity-rebuild-worktrees/cl-09`. All 1,650 CL08 review inputs matched. The starting manifest of 1,376 files has SHA-256 `d716e5f6c3da9719ec526a441083e03b7a57171b123f4850f30a95cb09e553d0`. See start.txt, before.zip, archive.log, historical.diff, cases.json, tests-first.zip, build09.json, steps.txt, commands.txt, structural.log, challenge.log, privacy.log, binaries.log, pixels.log, publish-reconcile.log and verify.log. The review uses focused.diff, actual.diff and final.txt with core archive final.zip. The closed tree includes the dated review in closed.txt and closed.zip.

Shipping SHA-256 `c8d0636f6ed479c151178e1575e32ed91797b0b31153cb4b3eb833b3fab31475`.

## Independent review

A fresh Claude Fable session reviewed CL09. The request and complete reply are in review09-request.txt and review09.json. Codex recomputed all 1,675 inputs and compared the source archive before recording the verdict. See verified-approval.log, verified-close.log and closing.log for the checks before and after this record, its file map entry and the status change.

> **APPROVE marking CL09 Done on this exact SHA-256 `fb66e9d0b52f49db893353fd245a9b686dbbe1401f3d8fd7e6b3e7203e0df887` (final.txt), compared with closed CL08 tree `d716e5f6c3da9719ec526a441083e03b7a57171b123f4850f30a95cb09e553d0`.**

Claude identified no blockers. The review recorded these limits.

- The new growth test takes the successful general Undo route. The conflicting order tests enter through combined capture and release. The general shortcut refusal for that conflict was not independently triggered.
- The inspector, docket and direct artwork action rely on the artwork gesture check and publication. They bypass the general editing boundary as before. App and Book write access remains unchanged. Only the two private validators have a narrower scope.
- The development selection preceded the documentation fix. The final focused debug and release checks followed it.
- Claude reviewed the focused diff, actual methods and selected logs. Codex handled the complete source archive, input hashes, status and file map comparison, remaining checks and Save flag trace. Claude did not independently repeat that work. The frozen status and map copies cover the two documents allowed to change at closure.

~~~text
Slice: CL09
Final inputs SHA-256: fb66e9d0b52f49db893353fd245a9b686dbbe1401f3d8fd7e6b3e7203e0df887
Claude decision: Approved
~~~
