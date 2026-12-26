# Slice 16 · Undo and Redo after Add, and interrupted Save

The publisher types on page four and creates a continuation. Add places a blank between the two pages. If Save stops, the publisher should be able to recover the typing and exactly one blank. Undo removes only that blank. A failed Undo leaves it in place.

## What failed before the change

The [replay cases](../../desktop/src/book/regression/page_baseline/acceptance/trial/replay.rs) ran against slice 15 with test stops. Six forced stops exposed a changed native publication on refusal. A seventh case made the surviving page request a frame its editor did not have. Ordinary frame preparation refused after the publication had changed. These are controlled reproductions.

The first run also counted legitimate disk inspection as a write. The corrected [storage checks](../../desktop/src/book/regression/page_baseline/acceptance/trial/replay/storage.rs) compare actual journal write counts and bytes, allowing verification reads. The corrected baseline passed 12 and failed seven. See `first.log`, `calibrated.zip`, `calibrated.log` and `tests-first.diff`. The extra blocked-name case was added after the replay fix to distinguish a refusal to create the backup from an interruption just after its creation. No saving code changed.

## What changed

The [history dispatcher](../../desktop/src/book/art.rs) settles earlier input and projects verified later story growth onto a temporary copy of the recorded sequence. [Page replay](../../desktop/src/book/art/replay.rs) uses the [page checkpoint](../../desktop/src/book/pages/trial.rs) to protect the native publication, archive, observed sheets, history, order, warnings and dirty flags. It checks the expected visible order, including automatic siblings, and uses the [existing warning comparison](../../desktop/src/book/overflow/outcome.rs). It prepares the destination and any surviving editor before exchanging editors. Final synchronization precedes moving the original entry between stacks. A refusal restores the checkpoint. Previews can be rebuilt.

The same path handles a Duplicate recorded as a single sequence change with page growth. The format has no separate command tag for those entries. This is not qualification of Duplicate, Move, Delete, peer changes or grouped inserts. Those remain separate. The file format, linked growth projection, special Undo and journal writer are unchanged.

## Case evidence

| Case | What the tests check |
|---|---|
| R1.16 | Undo from the blank follows its displayed position and clamps at the end. Text Undo removes a short word first. Select Undo and Redo remove and restore the same page. |
| R1.17 | Save and reopen with Add, undo, save and reopen while undone, then redo. The existing R1.01 legacy and contents cases check identity, Docket, links, assets and order. A missing survivor frame refuses without moving either stack and retry succeeds after repair. |
| R1.25 | After Add behind Q, typing after P creates L. Undo typing first or leave L in place. Both variants exercise Select Undo, save while undone, reopen and Redo. Native, manual and visible orders agree. An unexplained swap refuses. Test both directions after rebuilding the order and just before final sync. The frame and sync stops were distinct before the fix. In the corrected code both run after planning the destination and before sync, with no mutation between them. The missing-frame case independently exercises a real preparation failure on Undo. Compare both histories, drafts, saved pages, active view, live state and disk, then retry. |
| Follow-up from [15](REPAIR_15_VISIT.md) | Compare the special Undo after an interrupted visit with Ctrl+Z after reopening the same accepted issue at the original page. The projected parts, native document, three orders, field displays and diagnostic match in this fixture. It has no standing warning. |
| R1.18 and R4.07 | Repeat each storage case with a successful visit and an interrupted visit. Compare the saved document and parts, including history, to the accepted state. Reopen and exercise both directions. Verify that the continuation and story survive. |

An occupied backup path refuses before writing. An interruption just after creation leaves an empty backup that requires explicit completion. A verified old revision permits a storage retry. A verified finished revision requires no second append. Both old and finished results also run with delayed inspection. A torn tail or an unconfirmed finish blocks repeated writes. Recovery to a new name preserves both original files. The tests use real temporary files and injected journal interruptions. They do not simulate a power loss or qualify all Windows writers.

## Evidence and review

Local evidence is in `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-16`. The modified-input SHA-256 over `48e8271` is `95d87de2f45a6a3f1b41ef92ae275fab3ee30b7b83f88f167ff6efe6baa4b9de`. The archive contains 847 source inputs. The nine paths in `final.diff` are relative to the approved 15 archive. The earlier working changes are included in `final.zip`.

The full release rerun on the final files in `last-checked-suite.log` passed 700 tests and the five excluded checks passed in `isolated-extra.log`. The original concurrent supplemental run in `final-extra.log` missed the warm artwork Save timing threshold of 250 ms at the 95th percentile. The concurrent measurement was 375.823 ms and the isolated measurement was 61.663 ms. Neither the threshold nor the writer changed.

All 693 prior general test names remain. The overlapping selections passed 352 development, 444 journal-enabled release and 23 standalone editing checks. The 20 new cases include 12 general tests and eight journal-only tests, each of the latter run with and without a failed visit. Formatting of the changed files, strict lint in both profiles, source maps and the shipping build passed. The first lint runs flagged a nested block and argument count. An overlapping debug build hit a locked executable. The revised code passed both lint runs and the debug rerun completed after the other executable exited. Windows denied access when finalizing some incremental caches. Builds completed.

See `commands.txt`, `16-list.log`, `verified-complete.log` and `manifest.txt`. The verifier uses the last successful logs named above and the `last-checked-*` selections. It compared the exact diff and archive, verified the test names and checked the shipping binary for test markers.

## Independent review

Claude reviewed the nine changed files and evidence in `review16.json`. Claude found no code or acceptance blockers and required final evidence before changing the tracker. The completed command log includes the concurrent timing failure and the passing isolated rerun. Local verification compared the archive, source and binaries. Claude read the supplied logs without executing the tests.

The [existing R1.01 helper](../../desktop/src/book/regression/page_baseline.rs) runs the entire save, reopen, Undo, save, reopen and Redo chain in one test for each starting mode and fixture. See the second half of `add`. It checks page and slot identity, Docket placement on addition, order, links, stories, assets and stack counts. It does not assert equality of the whole native document across that round trip.

Carry these cases into the broader page review in 17.

- Replay under a standing layout warning and refusal with automatic contents siblings. The existing warning tests cover Add. Sibling replay passes on the success path. The checkpoint assumes existing stories remain unchanged during pagination.
- A later continuation that changes the blank's native predecessor currently blocks replay. The specified independent growth case keeps that predecessor intact. Review the intended result for typing again at the original insertion point.
- Check view movement in browse mode and when looking beyond the undone page, including a frame-less destination. Check whether the generic artwork history message sufficiently explains a change caused by pagination.
- Compare the full native document on round trip, allowing documented archive and identity retention. Include shared text previews and a real unavailable Redo destination. The two late injected stops alone cannot distinguish those cases.

### Final approval

Claude explicitly approved marking 16 Done with no blockers in `recheck16.json` after inspecting the completed logs, timing results and R1.17 helper. Approval is scoped to 16. The empty failure list in `verified-complete.log` means no failures. The post-review verifier prints this explicitly in `after-review.log`. The timing results support running the separate checks in isolation. They do not establish performance under load.
