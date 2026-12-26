# Slice 17 · Duplicate, Move, Delete and the page command review

When the contents take three pages, copying the middle page produces a separate, editable snapshot after the last continuation. Moving the middle page can make its position explicit. Deleting it may require a replacement. Each deliberate action must own one Undo entry, even when two pages look alike or the displayed order differs from the order in the Docket.

## Tests first

The [new controls](../../desktop/src/book/regression/page_baseline/acceptance/trial/manual.rs), [history interruptions](../../desktop/src/book/regression/page_baseline/acceptance/trial/manual/admission.rs), [surviving views](../../desktop/src/book/regression/page_baseline/acceptance/trial/manual/survivors.rs) and [contents cases](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/manual.rs) use the desktop command and history paths. The approved 16 archive matched all 847 live source inputs before the work began.

- The first fixtures assumed the first three pages shared a Docket. The native case now uses slots 2 through 4. The cross-Docket case uses 2 and 6. The browse fixture now redirects unavailable frames away from the next destination. The legacy test uses the original eight-page body. An incorrect relative fixture path failed compilation once.
- Before changing production code, the 35 tests in `red.zip` ran with 16 passes and 19 failures. Three artwork faults could fire during initial publication. The first fix run exposed this ambiguity. A distinct probe now injects those extra peers immediately before final admission. The corrected tests ran again on the archived 16 sources with test hooks only. See `before-fix.zip`, `tests-first.diff` and `before-fix.log`.
- The corrected baseline also passed 16 and failed 19. Twelve corruptions were accepted. Six unchanged standing warnings blocked otherwise valid commands. One combined replay test stopped at the first missed interruption because the old route bypassed that checkpoint. It does not establish eight separate failures. Fault injection demonstrates failure boundaries, not their frequency in use.

## Command ownership

The [page trial](../../desktop/src/book/pages/trial.rs) keeps earlier input separate. The [command](../../desktop/src/book/pages/trial/command.rs) retains the intended cover and prepared copy. The [history check](../../desktop/src/book/art/add.rs) isolates the previous stacks and requires a single new entry carrying the current in-memory token. It checks the complete cover transition and the exact growth or movement. It permits only a prepared copy's own transition from no shared references to the expected references. A failed check restores the checkpoint, including Redo. The token is never saved.

- Duplicate compares the installed page, stories, mapped editor hosts and inline links to the [prepared snapshots](../../desktop/src/book/pages/preparation.rs). The source and earlier sheets remain intact. Native placement, working format and Docket follow the source. Existing linked-frame fitting and contents snapshot rules remain in force.
- Move uses the [existing interval and identity checks](../../desktop/src/book/art/movement.rs). Automatic endpoints, cross-Docket moves and unchanged native positions change only the reading sequence. An unchanged manual list returns before starting history. It keeps the view, mode, saved status and Redo.
- Delete retains earlier content. [Contents verification](../../desktop/src/book/overflow/outcome.rs) checks new automatic pages separately for use, native assignment and unchanged generated content. A needed replacement has its own identity. A protected library definition, last manual page or missing surviving editor refuses the operation.
- [Replay](../../desktop/src/book/art/replay.rs) keeps changes reversible through layout and frame preparation. It checks the whole visible order, verifies unchanged contents inputs against the previous insertion order for growth, and moves the original history entry after final sync. Frame and sync interruptions now bracket actual destination preparation. A failed follow-up visit still offers only navigation retry for these three commands.

## Repair 1 case review

| Specification | Evidence and limits |
|---|---|
| R1.01–03, R1.19 | [Add and linked typing](../../desktop/src/book/regression/page_baseline.rs) exercise implicit order, Text and Select, two automatic siblings, pending input and both sources after growth. [Add admission](REPAIR_14_ADD_HISTORY.md) checks native, manual and displayed positions. |
| R1.04–05 | [Target checks](REPAIR_11_PAGE_TARGETS.md) retain the displayed target, both Move endpoints, deletion guards and gesture boundaries. The new controls also refuse a protected source and the last manual page with an automatic sibling still visible. |
| R1.06–09 | [Private preparation](REPAIR_12_PAGE_PREPARATION.md) and [pagination](REPAIR_13_PAGINATION.md) cover editor, snapshot, allocation, rebuild, append and final synchronization interruptions. The new cases exercise all four commands under zero fit and exhausted settling. They reject a missing first or second sibling and an unauthorized reorder, then retry with the original warning and replay both ways. |
| R1.10–13 | [Add tests](../../desktop/src/book/regression/page_baseline/acceptance/trial/addition.rs) retain prior pictures and shared changes. New tests reject a missing or old step, extra peers, changed copy ID, missing shared references, wrong movement direction, exchanged slots, changed cover order and unclassified replacement. |
| R1.14–15, R1.23–24, R1.26 | [Visit tests](REPAIR_15_VISIT.md) cover prior edits, toolbar choices, interrupted display, stale requests and independent navigation comparisons. Retrying Delete's visit twice leaves one deletion. Wider navigation debt TD69 remains open. |
| R1.16–18, R1.25, R4.07 | [Replay and Save](REPAIR_16_ADD_REPLAY.md) cover text-first Undo, later independent growth, conflicting order, both saved states and interrupted storage after typing on page four. The journal-enabled run repeats those cases. No writer or file-format change. |
| R1.20 | Linked text and artwork with and without sharing, inline links, the first automatic sibling, remapping, extra peer, lost reference and failed copy. Check manual insertion before the next manual page, native insertion after the source and display after both siblings. |
| R1.21 | Both native directions, cross-Docket reading order, automatic source and target, manual-only movement despite matching native positions, first and last deletion, needed continuation replacement and failed visit. The original legacy body is preserved. Each operation has a saved Undo and Redo round trip. |
| R1.22 | Unchanged Move with and without a pending Redo, including a manual page moved before an automatic sibling when the manual list already matches. |

## Follow-ups from 16

The tests compare the full native document after saved round trips, including shared copies. They check browse-only destinations, a real missing Redo frame, a missing surviving editor, a later continuation inserted directly between the source and the blank, and interrupted replay under a standing warning. A changed native predecessor still refuses page Undo until the interfering text growth is undone. This preserves the existing policy. The view follows the old displayed position, clamped at the end. A change to the number of contents pages during replay gets a specific refusal. Shared preview invalidation uses the complete page-order invalidation. The tests compare page data and field displays, without a pixel-by-pixel comparison of all views.

## Local evidence

`C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-17` contains the commands and logs. `final.diff` compares 18 paths with slice 16. `final.zip` contains 852 source inputs over `48e8271`, with modified-input SHA-256 `93d217d8a1752232552f8edb510f8351d9629f18b5f6520f4a4e2517d9aa7340`.

Four additional isolated probes in `extra17.rs` were run against the archived baseline and revised code. The snapshots use the same test hooks as `before-fix.zip` on 16 and the exact final source on 17. The linked-copy editor, snapshot and ready interruptions with prior typing, earlier typing through Move and Delete, and literal contents text comparison passed on both. Move Undo into an unavailable frame returned an error but changed the native document on 16. It refused without changes on 17. See `extra-baseline.log` and `extra-checked.log`. These four checks were added after the initial fix and remain outside the working tree.

The general release suite in `last-checked-suite.log` passed 735 cases with five separate checks excluded. Both strict lint runs and formatting of the changed files passed. Earlier lint runs flagged nesting and test expressions. Windows reported access denied when finalizing some incremental caches. Builds completed.

The five excluded checks passed in isolation. Warm artwork Save took 69.398 ms at the 95th percentile. The overlapping selections passed 387 development, 479 journal-enabled release and 23 standalone editing checks. All 705 previous general test names remain. The release build and source maps completed. The local verifier matched the archive, exact diff and three executable symbol files and checked for selected test markers in the shipping build. The isolated-source comparison verified each input, allowing only the listed test appendix. See `commands.txt`, `17-list.log`, `isolated-proof.log`, `verified-complete.log`, `manifest.txt` and `checksums17.txt`.

## Independent review and limits

Claude reviewed the 18 paths and the combined page-command evidence in `review17.json`. Claude found no code blocker and requested confirmation of the shipping build and local verifier on the exact reviewed inputs. The relevant files are `final-shipping.log`, `verified-complete.log` and `commands.txt`. The first review read the command log while runs were still finishing.

- The new checks compare the prepared copy with the installed copy. They do not independently regenerate every source-to-copy mapping. Duplicate checks the complete native placement before publication and checks the copy position and slot prefix afterward. With new automatic pages, the checks validate their source, use and signature in place of comparing the entire native document. The count relies on the existing three stories per generated page. Existing story equality is covered by tests.
- Replay with changed contents inputs checks the calculated order. There is no separate test of a wrong replay order with changed inputs and unchanged page count. The legacy comparison protects the source file by saving elsewhere. The replacement checks use the removed list, order, contents entries and new slot. A distinct ID alone would be insufficient.
- The real missing-frame Move case and the other three isolated comparisons remain external. Retain them for the next review of movement and copy preparation. The broader joint workflow, independent navigation debt and platform writer checks remain open. This evidence concerns the bounded desktop page commands.

### Earlier saved steps

For the compatibility question from review, the archived 16 build wrote four magazines with a shared Duplicate, a native Move, a cross-Docket sequence-only Move and a Delete. The 17 build opened each, undid the command, saved under a separate name, reopened and redid it. It compared the three orders, complete native document, slots, pages, stories, library links and history counts. The four original files remained byte-identical. See `compat17.rs`, `compat-baseline.log`, `compat-checked.log`, `compat-proof.log` and the eight files in `compatibility`. These are isolated test builds with the comparison code appended. The reviewed working source is unchanged.

The 16 writer used the 16 archive with the `before-fix.zip` test hooks and the two appended comparison probes. Undo therefore exercised a step written by 16. Redo exercised the entry re-saved by 17. A pending Redo written directly by 16 remains untested.

### Final approval

Claude confirmed the original shipping and verification condition was met and explicitly approved marking 17 Done with no blockers in `recheck17.json`. Claude read the code and logs across both reviews. Verification and compilation ran locally. See `verified-confirmation.log` after the compatibility checks and `after-review.log` after review. Approval is limited to slice 17.
