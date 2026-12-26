# CL08 · Visits and missed destinations

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL08 only. Separate Claude Fable sessions wrote the tests and implementation. Codex verified both. This cleanup preserves the current command rules, history, messages, file format and project defaults. The separate Book and Magazine programme remains paused.

## A page was added but the view did not move

The designer clicks Add Page. Verity accepts the new page and records one Undo entry. The destination fails to open. The designer then moves that same page, which creates a second entry, and again the page cannot be shown. The two requests name the same page. The old Retry and Undo must still be refused. Only the current offer can act. Retrying it should show the moved page, leave two history entries and leave the saved issue untouched.

## What moved and what stayed

| Owner | Responsibility |
|---|---|
| New [destination.rs](../../desktop/src/book/destination.rs) | Move Stop, Destination and eight Book methods out of [interaction.rs](../../desktop/src/book/interaction.rs). The first group computes a plan with shared access only. The second installs it through mutable access. The direct focus and linked caret routes share their private helpers. The type has no public fields. |
| [interaction.rs](../../desktop/src/book/interaction.rs) | Keep go, text insertion, hit testing, artwork gestures, the linked_inline query and history dispatch. Direct go still chooses a story for focus or browses without a frame. The file went from 405 to 277 physical lines. |
| [scroll/visit.rs](../../desktop/src/book/scroll/visit.rs) | Keep eligibility, ordinary input settlement, asset and number checks, viewport alignment, thumbnail reveal and refresh with navigation. Import the actual types used. A caller showing an accepted result can bypass fresh settlement through show_visit. |
| [pages/follow_up.rs](../../desktop/src/book/pages/follow_up.rs) | Keep the numbered missed visit, choice, request capture and resolution beside finish_page and follow_up. This owner knows which page command succeeded and whether to offer Undo. Both first display and Retry ask navigation to show a page. Explicit imports replace the wildcard. |
| [Page trial](../../desktop/src/book/pages/trial.rs), [page replay](../../desktop/src/book/art/replay.rs) and [insert replay](../../desktop/src/book/art/insert_replay.rs) | Import Destination directly. These operations can plan a view while rollback is possible and return it for display after success. The page trial's surviving_view signature fits on one line with the shorter type name. No change to the command or replay logic. |

[Book](../../desktop/src/book.rs) declares the new module. Its existing missed_visit slot remains the sole owner of the pending offer. No forwarding layer, new field, extra copy or wider access. The [new regression file](../../desktop/src/book/regression/page_baseline/visits/cl08.rs) uses fixtures in the [existing visit tests](../../desktop/src/book/regression/page_baseline/visits.rs).

## Contracts and the first useful observation

- **PUB-09 · C3 C4.** plan_visit takes shared references. After the publication guard it checks membership and the native slot, then stops computes a caret destination for every participating story. Each planned host must match the chosen page. The first missing editor or invalid host refuses the plan before any editor exchange. [Editor::plan_slot](../../desktop/src/editor/publication.rs) supplies the individual positions. Alongside ordinary navigation, the surviving page trial, two replay paths, [technical insert](../../desktop/src/book/insert/session.rs) and [missed Add Undo](../../desktop/src/book/art/undo_add.rs) all call this guard. Some callers need only proof that a plan can be made.
- **PUB-116 · C3 C4.** display_visit consumes the plan. With no text stops it sets browse and leaves the editing sheet alone. Otherwise apply_stops places the carets and updates the editing page. exchange installs the first editor and preserves the tool mode. The direct focus and follow routes reuse show_page and the same stop calculation. They retain their own guards and selection semantics. Only the destination module can inspect the plan fields.
- **PUB-10 and PUB-117 · C1 C3 C4 C7.** prepare_visit checks editing permission, preview state and page membership. It saves the page ID and slot, settles input when required, then checks both identities and membership again. A later refusal leaves accepted typing intact. visit_asset also checks the object and a usable text frame. activate_number retains its existing go route. show_visit asks for the plan, stages centring locally, displays the result, aligns facing pages, updates the viewport and reveals the thumbnail. It never calls publish. Both a fresh visit and a retry use this display step.
- **PUB-23 and PUB-118 · C1 C4 C7.** [page_action](../../desktop/src/book/pages.rs) calls finish_page after the trial succeeds. A fresh Add clears the previous offer. A required fallback is displayed first. If the requested visit then fails, Missed::capture assigns a fresh number and retains the target, display order, stored sequence, native order, slots and page keys. Only an eligible Add can supply an Undo proof. The offer remains in the open publication. A failed visit alone never reverses an accepted command.
- **PUB-24 and PUB-119 · C1 C4 C7.** The [toolbar](../../desktop/src/book/workspace/menus.rs) binds the choice to its request number. [Dispatch](../../desktop/src/book/workspace/actions.rs) sends both to follow_up. No outstanding offer means no action. A mismatched number fails before any choice. The edit guard checks unfinished and private work. Stay dismisses without resolving the page. Retry and Undo require Missed::resolve to match all saved evidence and the [edit target](../../desktop/src/book/pages/target.rs). Retry only shows the destination. Undo asks the existing history owner to verify eligibility. A failed choice leaves the current offer available. Success clears it and updates selection and feedback.

**D exercise.** If a page appears twice after Retry, first compare native identities, displayed order and history. More than one new page entry points back toward the command. If the entries agree, compare the request number and target evidence before inspecting the caret plan, browsing state and viewport. An old button can name the correct page yet refer to a replaced action. If editing the page moves the wrong caret, inspect the editor slot and planned host before changing the view. This exercise covers one open publication. It does not establish independent multi-window loading or rendering.

## Evidence and limits

The 37 earlier controls passed. The same 39 checks including the two new cases passed on both sides of the move. The tests use real page commands, captured toolbar actions and existing interruption points. The planning case calls the two Book methods directly to inspect the moment between them.

| Test | Proof and deliberate challenge |
|---|---|
| cl08_replaced_offer_refuses_the_old_number | Fail the view after Add and after Move on the same page. Save, then try both old actions and interrupt the new Retry after frame checks. Verify the fresh offer still works, accepted orders, page identities, history, parts and disk remain stable and used actions do nothing. No acceptance steps ran on the successful retry. Disabling the request comparison let an old action succeed at line 59. |
| cl08_planning_shows_nothing_until_display | Compare every editor slot, active selection, draft stamp, viewport and history for an ordinary sheet and a frameless one. Fail planning late and plan successfully before display. Disabling the browse assignment left the old page visible at line 107. |
| Existing cases | visit15_retry, visit15_saved_retry_is_view_only and visit15_no_publication_on_follow_up cover a direct Add retry. visit15_stale_order_and_identity and visit15_missing_secondary_editor exercise invalid destinations. g2_missing_target_frame_leaves_the_original_view and e01_visit_still_publishes_an_ordinary_paragraph distinguish failure to plan from successful input settlement. |

Each deliberately broken build passed the other new case. In a third copy the compiler rejected a read of Destination.page from scroll/visit.rs with E0616. This proves privacy. The order of planning and applying the result still relies on the callers. No new freshness check was added between those operations.

The 571 development, 634 journal-enabled release and 23 standalone cases passed. The release suite passed 883 checks and all five isolated checks passed separately, retaining all 886 earlier test names. These selections overlap. Both strict lint configurations, touched formatting, source maps, inventory, viewer script, tracker checks, shipping build and binary checks passed. Windows reported incremental cache notes. There were no new lint exceptions.

All ten compatibility checks passed. The shipping build reopened the edited publication with eight identical page images and the expected backup. Three preview variants matched CL07. Publishing accounted for 13 successes including twins and five expected refusals. This compares recorded fixtures. The searchable inventory contains 409 paths and the register covers 110 decisions. It supplies leads that still require tracing the actual methods.

Evidence is in the sibling folder `verity-rebuild-worktrees/cl-08`. The 1,651 CL07 review inputs matched. The starting manifest of 1,373 files has SHA-256 `691051400d0b5b8606674493be907dc74a16da2c9b52b1a0ab6beb17da222685`. See start.txt, before.zip, archive.log, historical.diff, cases.json, tests-first.zip, build08.json, steps.txt, commands.txt, structural.log, challenge.log, privacy.log, binaries.log, pixels.log, publish-reconcile.log and verify.log. The review uses focused.diff, actual.diff and final.txt with the core archive final.zip. The closed tree including this record goes in closed.txt and closed.zip.

Shipping SHA-256 `69e6821ac384375611b72eba035ccc14b5776926c8cebbd533cbbca9307f83d4`.

## Independent review

A fresh Claude Fable session reviewed CL08. The request and complete reply are in review08-request.txt and review08.json. Codex recomputed all 1,650 inputs and compared the source archive before recording the verdict. See verified-approval.log, verified-close.log and closing.log for the checks before and after this record, its file map entry and the status change.

> **Verdict: APPROVE marking CL08 Done on final inputs SHA-256 `d02ad6c415237f3e4dcecb65fe9cf428fbd8481184ee4e0d4370be826dddd683`, compared with closed CL07 tree `691051400d0b5b8606674493be907dc74a16da2c9b52b1a0ab6beb17da222685`.**

The required digest match passed. The review summary counted one extra evidence entry. The actual manifest contains 1,373 project entries and 277 evidence entries, totalling 1,650. The quoted digest matches that exact manifest. The reviewer sampled logs and relied on Codex for the full archive, generated output and suite comparison. The dependency cache notices in moved.log reference the earlier desktop/target directory. The application builds and tests used the separate CL08 target. The reviewer accepted keeping the one-use choices beside the page result and noted that the callers still own the timing between planning and display. No blocker was raised. Only this record, its file map entry and status changed after approval.

~~~text
Slice: CL08
Final inputs SHA-256: d02ad6c415237f3e4dcecb65fe9cf428fbd8481184ee4e0d4370be826dddd683
Claude decision: Approved
~~~
