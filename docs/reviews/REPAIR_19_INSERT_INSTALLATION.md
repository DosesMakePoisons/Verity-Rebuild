# Slice 19 · Installing a technical insert

[Tracker](../plans/REPAIR_TRACKER.md) · [Insert cases](../plans/REPAIR_2_TECHNICAL_INSERTS.md) · [Joint cases](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md) · [Preparation](REPAIR_18_INSERT_PREPARATION.md)

Type until the story continues onto another page. Add a blank between the headline page and its continuation, then place an 85-row table on the blank. The table runs to three parts. One Select Undo removes the whole table and the two pages it created. The next removes the blank. The story still flows onto the same continuation. Redo twice restores the same order. An interrupted second extra page leaves the blank and typing intact for a retry.

## Installation boundary

- [The trial](../../desktop/src/book/insert/trial.rs) starts after the earlier input and request checks in 18. An exclusive book borrow keeps the candidate private. Page observations must already match the publication. Failure restores the settled pages, native revision, stories, links, both stacks, order, view, editor count, flags and pagination diagnostic. Selection changes only after verification. A shortened table leaves surplus pages in place and reports when the selected part was removed. A dependent frame or link blocks that removal.
- [Placement](../../desktop/src/book/insert/trial/placement.rs) keeps part indices independent of reading order. Only the shortfall uses [shared blank preparation](REPAIR_12_PAGE_PREPARATION.md). The native chain must follow the last retained part in its Docket, with the original format, bound editors and folios. The manual sequence and [derived contents order](REPAIR_13_PAGINATION.md) must agree with the candidate. Both pagination passes remain strict. No new contents placement rule was chosen.
- [Pictures](../../desktop/src/book/insert/trial/pictures.rs) reserve each fresh key across all three stores before the first write. Rollback removes only those keys and clears thumbnails and scaled previews. Stored pixels, dimensions, metadata and encoded pictures are checked against the submission. Prior pictures remain available to Undo.
- [History](../../desktop/src/book/art/install.rs) checks a fresh capture token, one push, primary page and every peer by value against the planned pages. The first physical sheet can carry both the sequence and a table part. Growth requires the ordered page records, focus and both selection IDs. A single part, equal-count edit or shrink uses ordinary artwork history. The temporary token is cleared before acceptance and never serialized. No new saved fields.

## Comparisons

Evidence lives in the sibling `verity-rebuild-worktrees/repair-19` directory. The starting check in `before.log` matched all 857 approved inputs from 18 over `48e8271`. `original.zip` and `original.diff` contain the test overlay on the 800 archived inputs from 09. `tests-first.zip` and `tests-first.diff` record the tests on 18 before implementation.

| Cases | Result |
|---|---|
| R2.02, .12 and .14 | The retained 12 and 13 checks exercise the sequence sheet, selected photograph and Added blank, separate native, editor, snapshot and order stops, and strict reset and final pagination including repeated and resolved warnings. |
| R2.04–06 | A moved part keeps its position and measured height rule. A rotated part keeps its rectangle. A two-part table grows to four in either displayed order. Shrinking three parts to one retains the photograph and pages. Regrowth puts fresh slots 10 and 11 ahead of retained slots 8 and 9. Undo restores the short version. |
| R2.13 and .15 | Stops after each picture write, placement, removal, push and grouping restore the checkpoint. Collisions in each store, a changed raster, an unrelated page or story, a missing or substituted capture, wrong peer sets, mixed payloads, slot loss and altered growth records all refuse. Ordinary and growing retries create one entry and preserve earlier work. |
| S.01–02 | The combined typing and blank example above passed on 18 and the final build. The separate archived comparison in `joint-original.diff` and `joint-original.log` interrupts the old allocator after the second extra page. The current test interrupts its folio editor in the private batch. |

The archived run in `original-red.log` passed four controls and failed four groups. `tests-first.log` passed four and failed five on 18, adding the missing page-retained message. These are grouped cases with individual faults logged. All nine now pass. A separate disposable check in `proof.diff` and `proof.log` rendered a page, its zoom view and navigator during a late trial, interrupted grouping, checked the submitted model and reason, cancelled and compared pixels with the original. A second run resubmitted successfully with one step.

## Build and scope

`final.diff` compares the 14 affected files against the approved archive from 18, including six new files. `final.zip` covers 863 inputs. The modified-input SHA-256 is `823478f9e2d0f6b6ee265157b8524d2a2abcf261fad701d0227e02c41359fb87`. The release suite passed 779 cases and all five separate checks passed in isolation. The source comparison and binary checks in verified-complete.log matched the archive, confirmed the shipping and test symbols, and found the new test markers only in test builds. The overlapping development selection passed 431 and the journal-enabled release selection passed 523. The standalone editing checks passed 23. Both strict lint runs, formatting for touched Rust files, source maps and the shipping build passed. Windows reported incremental cache finalization notices on development builds. The checks completed.

Slice 20 retains interrupted replay, reopening, Save and reading-range checks. The table and automatic contents placement decision stays held in 26. No changes to typing, page commands, replay, file grammar, rendering settings or the asset lifetime policy.

## Independent review

Claude approved marking only 19 Done with no blockers after inspecting the complete diff, live files and test evidence. The request and verdict are in `review19-request.txt` and `review19.json`. Both strict lint checks ran again with the 863 input hashes checked before and after each run in `approved-lint.log`. Binary checks pair executables with their symbols and check expected markers. They do not prove a reproducible build.

The retained dependency test covers a frame anchor. Equation references and shared links have guards but no separate injected fixtures. The full pixel comparison remains in the disposable proof. Recheck automatic contents siblings when deciding 26. The final joint test uses an equivalent conditional shortcut call to satisfy the nesting limit.
