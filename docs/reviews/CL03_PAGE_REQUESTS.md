# CL03 · Page requests and feedback

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Enforcement guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL03 only. Claude wrote the cases and production patch in separate sessions. Codex corrected the test setup on the unchanged application, applied the production patch verbatim and verified the results. No change to startup, file formats, permission rules, saved order, page drafts, history, messages or retry policy. CL04 and the paused Book and Magazine programme remain separate.

## Where to look

Before this move, [pages.rs](../../desktop/src/book/pages.rs) coordinated the command, resolved navigation targets, gathered permission facts and wrote the success report. Now the coordinator reads from request to receipt. For a wrong page, start at [target.rs](../../desktop/src/book/pages/target.rs). For wrong wording, start at [page_feedback.rs](../../desktop/src/book/page_feedback.rs).

| Decision | Call path, enforcement and failure |
|---|---|
| PUB-19 · C1 C4 C7 | The [dock](../../desktop/src/book/docks/sheets.rs) and [search](../../desktop/src/book/workspace/search/catalog.rs) reach [execute](../../desktop/src/book/workspace/actions.rs) and then page_action. Keep capture, check, retry_input, verify, capture placement, verify, checked_sequence, try_page and finish_page together. A refused first sync retains the draft. An unchanged move returns before reporting. A failed visit stays with [follow_up](../../desktop/src/book/pages/follow_up.rs), which can offer another visit without repeating Add. |
| PUB-90 · C1 C4 C7 | Keep Request::verify at both boundaries. It checks the visible edit target, both move endpoints when present and current eligibility. The first check accounts for typing and reflow. The second rejects a change just before mutation. Placement compares three orders separately. Refusal preserves accepted text and any continuation, the existing history and on-disk bytes. Choose the target again before issuing a fresh command. |
| PUB-100 · C1 C4 | Move page_target and resolve_page together. Search lookup and combined-view restoration capture a key and displayed position. Resolution checks both before returning the slot. The edit_target caller adds native placement facts. A stale search must reopen. The lightweight navigation check alone cannot authorise mutation. |
| PUB-101 · C1 C4 C7 | Move check_page beside Request. Dock paint reads a hint. Request::check supplies active editor, drag and tool state and checks the preview hold. Book contributes current gestures, library definitions and remaining sequence entries to [Studio Edit::check](../../crates/studio/src/pages/commands.rs). These methods use shared borrows and retain their book visibility. |
| PUB-102 · C1 C7 | Split the final report block into App::report_page. Keep page_feedback private beside it. Read the original slot after finish_page succeeds. Prefer the automatic-page warning to the linked-page message, otherwise use the ordinary deletion wording. Append the standing overflow warning. Only bar.report is written here. The new module imports App, Book and Action. It makes no decision about whether to run a command. |

The direction of dependencies remains desktop to existing Studio rules and document facts. No new crate, re-export or wrapper. Book still holds the live state, and the status presenter still assumes the publication is open after a successful visit. Its book-level visibility permits sibling use. The sole current caller and its ordering are checked by source review and regression tests. A type does not enforce that ordering. The existing wildcard import in target.rs and the separate missed-visit path remain. Comparing all editing guards belongs to CL04.

## Reproduce and diagnose

[Three new cases](../../desktop/src/book/regression/cl03.rs) stay with the desktop regression tests. The helpers type into a real story, drive search, check silence and inspect deletion. The contents setup supplies a real automatic page. Only the test module declaration changes in the parent test file.

- **Add after typing** · `cl03_add_after_typing_reports_update_by_dock_and_search` checks the accepted story bytes, one new page, focus, dirty flags and success wording by both routes. `e04_add_explanation_belongs_to_the_current_failure` covers first-sync refusal.
- **Stale selection** · `cl03_stale_search_add_keeps_typing_and_claims_nothing` covers unchanged Move, invalid endpoints, changed focus before Enter, unchanged pages and order, retained typing and a fresh Add. `pages_search_refuses_changed_browse_and_reading_order` and `search_refuses_replaced_page_on_click` cover navigation. `pages_last_page_refusal_matches_search_and_dock` and `r1_04_delete_new_library_source` exercise current eligibility.
- **D · Added on the wrong page** · Follow `verify06_before_adoption_then_changed_focus_keeps_only_typing` and `r1_04_late_add_focus_change`. Compare the original visible page with the one selected after typing. In a disposable copy, removing only the late verification from this route let the selection advance from slot 8 to 9 and returned success. The test failed at the stale acceptance assertion. With both checks present the selection stays at 8, with the typed words intact and no manual addition.
- **Deletion report** · `cl03_delete_names_ordinary_linked_and_automatic_pages` checks all three messages and the removed slot. When a contents list still needs space, a different automatic page replaces the removed one. A page count alone misses this. Corrupting the ordinary deletion message in the disposable copy failed the wording assertion. `paginate13_standing_zero_fit` and `paginate13_standing_unsettled` check that Add still shows a standing warning.

## Evidence

Local evidence is under `../verity-rebuild-worktrees/cl-03/` from the project root. CL02's 1,647 inputs verified before edits. Its 1,360-file closed manifest is `start.txt` with SHA-256 `b708aec99704845f8aeded331b8f57fc50eae9403303b27ed978792d7bed8fef`. See `before.zip`, `historical.diff`, `cases.json`, `tests-first.zip`, `build03.json`, `focused.diff`, `actual.diff`, `steps.txt`, `commands.txt`, `challenge.log`, `structural.log` and `verify.log`. The review inputs are in `final.txt` and `final.zip`. The status and map are frozen separately. The dated record, final status and map entry are included in `closed.txt` and `closed.zip` after approval.

The first relink had to wait for a locked test executable. Two fixture assumptions were corrected before moving production code. The first setup lacked the desired automatic page, and the second expected a net page loss even after automatic replacement. Details and earlier logs are retained in the evidence. The final 38 focused checks passed on both sides of the move with identical assertions.

Development passed 556, journal-enabled release 619, ordinary release 868, isolated checks 5 and standalone editing 23. All 870 previous release names remain. Both strict lints, touched formatting, maps, the viewer and inventory passed. Windows reported incremental cache notes. Ten compatibility probes passed. Publishing gave 13 successes and five expected refusals. Eight edited pages matched after reopening and three typography previews matched CL02. The [existing compatibility limits](BM02_COMPATIBILITY.md) remain. The shipping executable matched its symbols and source dependencies and excluded the CL03 test markers. Shipping SHA-256 was `3ebadbeb1eb9e750a6a94aebfcf829b5055fdca2a1e0b06067a021162d9d6d6d`.

## Independent review

A fresh Claude Fable session reviewed the code, consumers, focused diff, cases and selected evidence. See \`review03-request.txt\` and \`review03.json\`. The reviewer sampled the manifest and relied on the verification results for generated output and the wider runs. Codex independently regenerated and matched all 1,630 entries and the archive before recording approval. See \`verified-approval.log\`, \`verified-close.log\` and \`closing.log\`.

> **Verdict: APPROVE marking CL03 Done on this exact SHA-256 `643d2b5210252658d21e24084ba91568562b2a44269f87238d294da200f20907` (final.txt), against closed CL02 baseline `b708aec99704845f8aeded331b8f57fc50eae9403303b27ed978792d7bed8fef`.**

The stale search case stops at search resolution. The separate page cases above exercise the later guards. The replacement-slot comparison works in this fixture because it starts without removed sheets. For a fixture with prior deletions, compare against the original physical slots. Reporting order still depends on its caller. No blockers were raised.

~~~text
Slice: CL03
Final inputs SHA-256: 643d2b5210252658d21e24084ba91568562b2a44269f87238d294da200f20907
Claude decision: Approved
~~~
