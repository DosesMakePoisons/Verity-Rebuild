# Repair 11 · Keep the chosen page

[Tracker](../plans/REPAIR_TRACKER.md) · [Page commands](../plans/REPAIR_1_PAGE_COMMANDS.md) · [Linked typing](../plans/REPAIR_1A_A03_A04_TESTS.md)

If a paragraph spills onto a continuation while you choose Add, the paragraph and its continuation stay together. When the page you picked has moved or focus has switched, Verity asks you to choose again. The declined command creates no blank page and adds no page Undo step. A fresh Add can go after the original page or after the continuation.

## What changed

- [The request](../../desktop/src/book/pages/target.rs) records the visible page and both Move endpoints. It checks the slot, page ID, displayed and manual positions, automatic source, native identity, Docket and position in that Docket. [Page commands](../../desktop/src/book/pages.rs) check for a gesture, preview or forbidden deletion before finishing earlier input. They recheck the request after reflow and immediately before the first page change. Delete stops if its page has become a library source or the last manual page.
- The second check compares the native page order, manual sequence including removals and displayed order captured after accepted input. This allows legitimate growth from the paragraph. A missing native binding cannot authorize a page change. The existing first-sync failure still goes through text recovery.
- [Thumbnail dragging](../../desktop/src/book/docks/sheets.rs) remembers focus and source at press and the destination at the last hit. [Search](../../desktop/src/book/workspace/search/catalog.rs) checks the visible page when dispatching a saved result. The checks cover search focus and thumbnail clicks too.

## Tests first

All 828 starting inputs matched [07](REPAIR_07_COPY_CONFIRMATION.md). The original focused run reproduced exactly four failures in R1.04. Delete could empty the manual list or remove a newly protected library source. Add could follow a late change of focus and Move could accept a replacement endpoint.

The expanded run on the old code reproduced nine more failures after correcting two page positions in the fixtures. The first fix exposed an incorrect test comparison with the state before a simulated change of native binding. Moving the comparison to the state immediately after the swap verified that the change itself survived. Two further tests first showed that the move still succeeded after a focus switch during a thumbnail drag or a late reorder between its endpoints. Both now refuse the move. The final selection includes search dispatch and all 28 combinations of four commands with seven gesture or pointer states. Each checks refusal with a pending paragraph, then a fresh request after release or cancellation.

See [target regressions](../../desktop/src/book/regression/page_baseline/stale/guard.rs), [gesture checks](../../desktop/src/book/regression/page_baseline/pending/controls/page_commands.rs) and [the earlier linked story checks](../../desktop/src/book/regression/page_baseline/pending/end_to_end.rs). Real reflow exercises the change in displayed order. Test-only interruptions simulate other changes after typing and just before live mutation. The late check uses today's first live change. Carry it forward to the actual installation boundary when private preparation and installation exist. This review covers the guard in R1.01–05 and the target checks in A03.6. Private page preparation, rollback, later command failures, full Repair 1 and release qualification remain open.

## Evidence

Local folder `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-11`. See `before.log`, `original.log`, `tests-first.zip`, `tests-first.log`, `calibrated.log`, `first-fix.log`, `expanded.log`, `expanded-fix.log` and `commands.txt`. Strict lint initially flagged nested test helpers and explicit panics. The fixtures now use smaller helpers and report setup failures as errors.

The source submitted for review is in `final.zip`. Compare `final.diff` against 07. Eight paths changed, including three new files, for 831 inputs. Modified-input SHA-256 `e7ac27c434e8e7b58eadc44cce49913eb9932af1ef88cc74c8983e3a25cda395` over `48e8271`.

The full release run passed 618 cases with zero failures. The five excluded tests passed separately. All 610 names from 07 remain and 13 were added. Overlapping selections passed 333 tests with journal faults enabled, 262 development tests and 23 standalone rules. Both strict Clippy runs, formatting of the eight changed files, source maps and the shipping build passed. Windows reported access denied while finalizing some incremental caches. The builds completed. The shipping executable and matching symbols passed the selected checks for test-only markers. See `verified-final.log`, `manifest.txt` and `checksums11.txt`.

## Independent review

Claude approved slice 11 with no blockers. See `review11-request.txt` and `review11.json`. Claude checked the four live production files against the diff, read the test changes and inspected selected output. Claude relied on the supplied suite results and did not independently run the tests or verify the archive. The supplementary checks finished after review.

Claude noted that only a test hook currently separates the two checks after typing. The new search regression uses Enter. The click route shares the check and has earlier coverage. If a native page binding is missing, thumbnail navigation or search can also refuse with a generic changed-target message. This state was simulated for recovery. A rewrite of an automatic page's source would require a fresh command. No such unexpected refusal was observed in these tests.
