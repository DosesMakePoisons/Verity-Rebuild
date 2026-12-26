# Repair 04 · Protect the paragraph before changing editors

[Tracker](../plans/REPAIR_TRACKER.md) · [A05](../plans/REPAIR_1A_PENDING_INPUT.md) · [G2](../plans/REPAIR_1A_A03_A04_TESTS.md) · [Earlier isolated withdrawal](REPAIR_03_A05B_WITHDRAWAL.md)

A publisher types into a linked story and clicks another page. The story can now grow onto its continuation before the other page opens. If acceptance fails, the original editor stays active. When Add succeeds but the new page cannot be shown, the message says the page was added. F5 cannot repeat the addition.

**Release blocker for 05 · persistent linked rejection.** Do not ship 04 on its own. With a stale linked plan, the original story and its proposed page survive. The publisher can still be unable to continue. Until the cause is removed, event preparation can refuse keyboard input including Ctrl+C, IME and mouse presses. Close and Undo also refuse. The label is Edit pending but no recovery receipt exists. The test restores the original mapping explicitly to prove the story can then enter the publication once. This does not establish a user recovery path. Before delivery, 05 must provide verified recovery or safe withdrawal, deliberate access to all draft words and safe Close while preserving other work. Recheck the persistent case in 06.

## Before the repair

The starting point matched all 814 source and build inputs in the approved 03 archive over `48e8271`. No disposable baseline probes were imported. The first five tests failed on that implementation. Visit moved from editor 26 on page index 2 to editor 6 on index 1 before the original paragraph was accepted. Direct Undo changed the story or its page archive before a refusal. A completed linked story also failed the isolated check on return.

The expanded tests-first run had 14 failures. Three were missing test interruption points, not observed product defects. A cancelled or corrupt Open preserved the original session. Successful Open used the first page. A second failing run caught Ctrl+Z clearing the browsed page and F5 reaching the ordinary keyboard sync when there was no typing retry. Follow-up tests reproduced a misplaced artwork view, an inaccurate Assets error and an invitation to repeat Add. The tests call the desktop handlers, with the platform key facts supplied directly.

## What the checks cover

| Publishing action | Check and result |
|---|---|
| Undo and Redo | [Direct history](../../desktop/src/book/regression/page_baseline/pending/recovery/callers.rs) compares the draft, publication and both directions. Linked growth also compares page order and native state. [Earlier observations](../../desktop/src/book/regression/growth/release/withdrawal/original.rs) now check rejection and both stacks before recording the old raw editor result. |
| Change page or story | [Navigation](../../desktop/src/book/regression/page_baseline/pending/recovery/callers/navigation.rs) covers Page Up and Down, Assets, Outline, the story panel, a browsed page, toolbar and shortcut history, Docket width, missing frames, disappearing contents and hidden-parent return. The eleven routes use a forced stop after flow on ordinary text. The separate linked test swaps the slot mapping and gets a real refusal. It checks status, a mouse press, the unavailable recovery-copy route, Close and a successful visit after restoring the mapping. |
| Follow-up checks | [Pointer, search and artwork](../../desktop/src/book/regression/page_baseline/pending/recovery/callers/review.rs) exercise the command palette, thumbnail release, another sheet, text click and Edit text. Artwork Undo and Redo keep the browsed view on refusal and reveal the working sheet on success. An Assets jump to a page without a text frame refuses explicitly. Such a page only supports browsing and would otherwise select a picture on the previous page. |
| Return to a completed story | The isolated adapter checks the completion evidence against the installed story and editor. Two more passes leave the same text, pages, native state and history. This remains test-only. |
| Add a page | [Two separate interruptions](../../desktop/src/book/regression/page_baseline/pending/recovery/callers/manual.rs) stop before publishing the manual change and before showing a completed Add. Both leave one additional page. Only the latter claims completion and has the grouped history step. The incomplete manual story still shows Edit pending. Neither case has a typing receipt or offers typing recovery. |
| Private work | [Rehearsal](../../desktop/src/book/regression/growth/release.rs) checks a valid proposal, then refuses the interrupted publication. [Private replay](../../desktop/src/book/native/combined/replay.rs) checks before history. [Trial and ordinary insert](../../desktop/src/book/regression/page_baseline/pending/recovery/boundary.rs) refuse all three simulated states with no receipt. [Trial rollback](../../desktop/src/book/regression/page_baseline/acceptance/trial.rs) and [receipt ownership](../../desktop/src/editing/ownership.rs) retain earlier typing and protect a later identical refusal. |
| Other entry points | [Dispatch](../../desktop/src/book/regression/page_baseline/pending/decisions.rs), [Docket](../../desktop/src/book/regression/page_baseline/pending/docket.rs) and [private controls](../../desktop/src/book/regression/page_baseline/pending/controls.rs) keep existing pointer, search, cancellation, clipboard and IME checks. |

## Caller inventory

The archive contains a line index in `callers.txt` and a shorter index in `routes.txt`. They include declarations, test helpers and similarly named methods. The groups below describe ownership. Paths start at `desktop/src/book/` unless indicated.

| Owner | Entry and effect |
|---|---|
| Live editor | `../input.rs` handles ordinary and held events, trailing publication, page sync and automatic return. `../keyboard.rs` handles shortcuts and F5. `native/gestures.rs` protects a staged edit before rebuilding the flow host. `settlement.rs` checks older input before release. |
| Editor exchange | `interaction.rs` owns the editor swap. `../editor/publication.rs` computes all page stops before changing any editor. `scroll/visit.rs` validates the page key and native slot across acceptance. Callers include `scroll.rs`, `docks/sheets.rs`, `workspace/actions.rs`, `assets.rs`, `pages.rs`, `../pointer.rs`, `insert.rs` and `library/commands.rs`. Frame, heading, link and context jumps also pass through `docks/input.rs`, `navigation.rs`, `threads.rs` and `transform/context.rs`. |
| History | `interaction.rs`, `native/reflow_history.rs` and `art.rs` own live replay. Toolbar, search, shortcuts and transform controls dispatch into those paths. Combined replay checks before restoring focus or moving history. Its editor-only branch constructs a separate editor. The standalone window smoke test has no publication. |
| Publication | `acceptance.rs` is the live entry to `editing/acceptance.rs`. Ordinary publication, checked insert publication, page preflight and explicit retry retain distinct entry checks. `pages.rs` owns manual work after preflight. `insert/trial.rs` owns rollback and the exact refusal receipt. |
| Other live publication calls | Assets, detail, fields, library commands, objects, package duotone, reading, paragraph marks, transform and Docket changes, artwork and workspace actions use ordinary publication. Saving, journal and Close share the edit decision. A guard against a known interruption does not make every command atomic. |
| Private and replacement | `opening.rs` builds a separate book before `dialogs.rs` replaces the pair. Package install, combined journal, rehearsal and replay work on local state. `verification.rs` runs the issue exercise. The isolated handoff, measurement and withdrawal use test-only editors and state. |

## Evidence and limits

The evidence folder is `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-04`. It contains `baseline.log`, `red.log`, `tests-first.zip`, `tests-first.log`, `keys-red.log`, the commands and logs, `final.zip`, `final.diff`, `verified-final.log` and the read-only Claude reviews. The final modified-input list SHA-256 is `c5d4842e1a37ce773ffa92670b8744e64f1b9fb9c032fc5365faafd8ee58432f`. All 819 inputs matched the archive. The delta against 03 includes 30 Rust paths in total, five of them new.

| Check | Result |
|---|---|
| Selected desktop, standalone rules and focused release with journal faults | 176, 23 and 235 passed respectively. The sets overlap. All earlier test names identified in the selection logs were retained. The full suite and focused run gained 20 new tests. The desktop selection also picked up six earlier tests through wider filters. |
| Full release | 580 passed, four failed, five run separately and passed. The four R1.04 failures match 03 by name. Delete eligibility, a new library source, changed Add focus and a replaced Move endpoint remain in 11. |
| Build | Both strict Clippy runs and the release build passed. Default features excluded journal faults. The shipping executable and matching symbols excluded the inspected test markers. The comparison used the journal-enabled test build. |
| Local checks | Changed paths passed rustfmt. Four older formatting differences outside this change remain. Windows reported unavailable incremental cache directories on some builds. |

**Limits.** G2 is partially covered. The checks exercise the 04 callers. They do not inject every replacement of a page, frame, asset or heading between checks. Complete the remaining cases against the live record in 05 and 06. A live guard can refuse a known interruption. It cannot yet record every partial edit. The simulated states, completed-proposal verification and withdrawal remain isolated. Navigation can still apply earlier work. [TD69](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits) remains open. Manual page construction and rollback, later incidental publication and navigation retry require separate work. The two earlier unconfirmed copies remain for 07. Live recovery and the false Saved case remain open for 05 and 06, subject to 08. The release suite is still red.

### Review follow-up

Claude reviewed the initial implementation and evidence independently in `review.json` and `evidence.json`. The two follow-up runs in `review-red.log` and `review-controls.log` used the first reviewed implementation with progressively stronger tests before the fixes. Claude approved the revised implementation and guard tests in `recheck.json`. Claude approved the final scoped evidence and closure of 04 in `final-evidence.json`. The earlier evidence is retained under `initial/`. The exact revisions are in `followup.diff`.

- The pointer and search assertions prove refusal on the routed event. They do not show successful navigation for every click or a separate failing-first reproduction for every guard. The persistent rejection case checks the recovery-copy function directly. Blocking of Ctrl+C itself follows from event preparation and was not exercised on the OS clipboard.
- Claude identified a possible view change when artwork history belongs to a frame-less page already being browsed. A successful keyboard replay may return to the editing sheet. This was a code observation. The test covers artwork on the working page while browsing elsewhere. Keep the frame-less case and the direct Artwork command, which calls object history without the shortcut reveal, in [TD69](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits).
- Duplicate still gets the general unfinished-command warning. Repeating it may create another page. The two interruption cases here cover Add only. Keep the full manual variants with 12–17.
