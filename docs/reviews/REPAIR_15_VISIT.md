# Repair 15 · Recovering a visit after Add

[Tracker](../plans/REPAIR_TRACKER.md) · [Page commands](../plans/REPAIR_1_PAGE_COMMANDS.md) · [Add admission](REPAIR_14_ADD_HISTORY.md) · [Navigation debt](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits)

Suppose the last sentence of a feature creates a continuation. You add a blank after the feature opener. Verity accepts the blank but cannot show it. The sentence, continuation and blank are still in the issue. The previous page stays usable in Select.

| Toolbar choice | Result |
|---|---|
| **Visit page again** | Show the same page if its identity and order still match. A second retry without a pending visit does nothing. A deliberate Add is a new request. |
| **Stay here** | Dismiss the visit and keep the current view in Select. With no intervening edit, Ctrl+Z removes just the manual blank. |
| **Undo page addition** | Undo only the verified addition. Refuse if its history or dependencies have changed. Ordinary Redo can restore that page, including after saving while undone and reopening. |

## Boundaries

[The page command](../../desktop/src/book/pages.rs) finishes prior work and the manual change first. [The follow-up](../../desktop/src/book/pages/follow_up.rs) displays that accepted result without publishing again. Only an outstanding visit needs a session record. It keeps the destination and the original order, page keys, native identities and slot mapping. A change to the order or identity requires a new selection. Opening a publication starts without a pending visit.

[View preparation](../../desktop/src/book/interaction.rs) checks the live page, editor slots and frame hosts and computes the caret stops before applying any. [Display](../../desktop/src/book/scroll/visit.rs) starts centering a private viewport before exchanging editors. The late test stops at this boundary. If the command removes the editing page, [the page trial](../../desktop/src/book/pages/trial.rs) prepares a surviving editor while it can still restore the original issue. A later visit failure leaves that fallback usable.

[Guarded Undo](../../desktop/src/book/art/undo_add.rs) compares the complete top entry, history changes, editor revisions, native document and a fingerprint of pages, stories and inline links. It prepares the surviving view and rehearses detachment on a private native copy. Only successful detachment moves the entry to Redo. Capturing this proof adds work on a failed visit. The ordinary successful Add avoids it. No saved format changes.

[The toolbar](../../desktop/src/book/workspace/menus.rs) separates the visit from F5 edit recovery. The [pointer route](../../desktop/src/input.rs) skips ordinary input preparation and trailing publication for these controls, including the matching button release. Pending edits or changed history cannot silently substitute a different Undo.

## Tests first

[The desktop tests](../../desktop/src/book/regression/page_baseline/visits.rs) use controlled interruptions. They demonstrate failure paths without claiming a naturally occurring incident.

| Cases | Evidence |
|---|---|
| R1.14–15 | Text and Select, interrupted lookup, last frame, mapping and viewport preparation, actual toolbar choices, Ctrl+Z and Redo, retry twice, a second failed visit, fresh Add, linked growth, changed order, replaced ID, Move, Delete and prior Undo. A changed step, extra peer, later artwork or text history and a later draft cannot redirect the special Undo. |
| R1.23–24 | An earlier shared picture and paragraph stay on their original targets. Two publication passes remain for earlier work and the page trial. Previously the visit triggered a third pass. Saving before retry stays clean. Repeated visits preserve available Redo. |
| R1.26 | Same story, different editor, browse-only page, missing secondary editor, late display failure, failed special Undo and deleted-source fallback. The mapping interruption tests the view against the synchronised publication. Independent navigation retains the earlier tests of failed input publication. |

The Pages panel, Page Up, Page Down and Assets reached slots 1, 1, 3 and 3 from slot 2 in both runs, with one occurrence of the paragraph and the earlier artwork Redo still available. Assets selected object 0 on slot 3. Hiding automatic contents slot 8 returned to parent slot 1 with just the fields edit recorded. These are bounded comparisons. TD69 remains open for broader independent navigation, reflow and replacement targets. Slice 16 owns replay conflicts and interrupted saving. Slice 17 owns wider Duplicate, Move and Delete admission.

## Evidence

Local folder `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-15`. All 841 inputs matched [14](REPAIR_14_ADD_HISTORY.md) before editing. The initial 13 tests had 11 failures. The calibrated tests-first run had 16 failures and two passing controls. The shared-image fixture now explicitly selects the source and counts the replacement from before import. The same-story case starts on the destination's first editor. See `before.log`, `tests-first.zip`, `tests-first.log`, `calibrated.zip`, `calibrated.log` and `tests-first.diff`.

The initial implementation passed 13 of 18. Real toolbar clicks still ran the ordinary event loop's publication, including with a later draft. See `first.log` and `pointer-red.log`. A test of an intervening text Undo also needed to finish that ordinary edit before asking for a view-only retry. In `survivor-red.log`, 21 passed and two additional tests showed the need to prepare a fallback before removing the editing page. All 23 passed in `third.log`.

The source archive and initial test evidence were saved before the additional double-click check. The final delta against 14 is `final.diff`. The 844 inputs in `final.zip` have modified-input SHA-256 `aa5be116d4914b704dfef9629ea812b430e33e7224fd91438399a39f9579f792` over `48e8271`.

## Independent review and remaining work

Claude approved the first 19-file change for slice 15 in `review15.json`. Claude inspected the diff and logs without running the commands or independently computing the digest. The supplemental runs and the TD69 record were still outstanding at review time. The initial archive and logs are retained under `initial-review`.

Claude identified a double-click risk in the replacement toolbar. A new test reproduced the second click opening Find. The [input handler](../../desktop/src/input.rs) now consumes a second click at the same location within Verity's 450 ms double-click interval. The test repeats the press on each of the three controls and compares the view, layout, palette and history. See `double-click-red.log` and `recheck.diff`.

- A stale visit can remain visible after a Move or Delete. Retry reports the changed order. Stay here dismisses it. The temporary toolbar replaces the usual command row until the visit is dismissed or completed. A subsequent text edit can leave the special Undo button visible, but choosing it refuses the changed history.
- For 16, compare the full saved parts, orders, diagnostics and field displays of the dedicated Undo and Ctrl+Z directly. Both paths have working tests. Those tests do not establish complete equivalence.
- For 17, cover deletion when no surviving text editor is available. The command currently refuses when no fallback can be prepared. The shared display path also refuses a missing parked editor. If a failed visit was headed to the same page as the fallback, that page can already be visible.
- Some tests fail at the first missing control or missing Select mode on the old code. These failures establish missing behaviour. They do not show that every subsequent assertion failed independently. The late display stops are simulated.

### Final rerun after the toolbar change

All 24 visit tests passed, including the second-click regression. All 669 previous names are retained. The general release suite passed 688 tests with zero failures, and all five excluded checks passed separately. Overlapping selections passed 340 development, 424 journal-enabled release and 23 standalone editing tests. Both strict lint runs, formatting of the 19 changed paths, source maps and the shipping build passed. Windows reported access denied finalizing some incremental caches. Compilation completed.

See `commands.txt`, `15-list.log`, `verified-final.log`, `manifest.txt` and `checksums15.txt`. Verification compares the source and exact diff, checks the test names and executable symbols and confirms the shipping build includes all three visit controls without selected test-only markers. The optimized build stores the last letter of Stay here separately. The verifier checks that form as well.

### Final approval

Claude reviewed the second-click change, live pointer guard, updated TD69 record, review document and completed logs in `recheck15.json`. Claude explicitly approved marking 15 Done with no blockers. This approval covers 15 only. Claude relied on the supplied logs. The local verification compared the source archive again after review.

The original double-click test stopped at Visit page again. Stay here and Undo page addition passed in the corrected run. The [pointer helper](../../desktop/src/book/regression.rs) sends movement, press and release. This test uses the actual 450 ms interval and can fail on a long scheduling pause. The guard uses the pointer's toolbar position. The blank list following “Suite failures” in the verification log indicates zero failures.
