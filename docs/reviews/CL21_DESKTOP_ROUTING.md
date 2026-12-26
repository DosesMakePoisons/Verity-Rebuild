# CL21 · Desktop command routing and consent

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL21 only. Separate Claude Opus sessions wrote the tests and proposed the Rust changes. Codex checked the cases, flattened the route loops for strict lint, added a live document check and applied the edits with the archived function bodies. Codex ran the checks and the disposable tests independently. CL22 remains queued. The Book and Magazine programme stays paused.

## D · The wrong picture changed after a search

A publisher searches for Toggle fit. The visible page is replaced, but the picture at the same position still offers the command. Pressing Enter or clicking the result must refuse that search. Opening it again should let the publisher change the picture.

1. Follow the input into [palette_key or palette_event](../../desktop/src/book/workspace/search.rs). Both take the palette and check [Focus](../../desktop/src/book/workspace/search/focus.rs). Compare the original page identity, visible page target, active story, selection mode and selected targets. The screen position alone cannot establish identity.
2. Check the [result row](../../desktop/src/book/workspace/search/catalog.rs) separately. A destination may refer to a page, a story and paragraph, a library definition or the current context. An unchanged focus cannot make an obsolete destination valid.
3. For a fresh result follow [execute](../../desktop/src/book/workspace/actions.rs) into [object_action](../../desktop/src/book/object.rs) and the [picture command](../../desktop/src/book/assets.rs). The click route uses run_found. Enter calls execute directly. Compare the fit flag before and after. A failed focus check dismisses the palette and leaves both the saved page model in memory and the live document intact.

## Responsibility and dependency decisions

| Decision | Location | Reason and limits |
|---|---|---|
| PUB-181 | [workspace/chrome.rs](../../desktop/src/book/workspace/chrome.rs) | over_visit_control and chrome_click moved from actions.rs. They interpret toolbar positions, route local tool input and pass command hits to execute. [Workspace](../../desktop/src/book/workspace.rs) adds only the module declaration. Drawing, shared hit geometry and menu rows stay with the existing owners. |
| PUB-49, 187 | [workspace/actions.rs](../../desktop/src/book/workspace/actions.rs) | class, execute and toggle_spreads stay together. Pending resize comes first, followed by the cancel guard and dispatch permission. The command class is distinct from the [editing permission](../../desktop/src/editing/permission.rs). A permitted dispatch may still fail in the requested operation. |
| PUB-50, 182 | [workspace/search/focus.rs](../../desktop/src/book/workspace/search/focus.rs) | Focus, capture and check moved from catalog.rs. The search parent owns the one unchanged refusal string shared by focus and row checks. Only the search subtree can use Focus. Its fields stay private. The dialog command path has no role in deciding whether a captured row is current. |
| PUB-38, 183–186 | [dialogs/commands.rs](../../desktop/src/book/dialogs/commands.rs) | open_dialog, save_dialog, export_dialog, import_dialog and choose_color moved from dialogs.rs. They interpret the reply and coordinate the existing operations. Open transfers workspace preferences only after the chosen issue loads. Save reports the actual outcome. Export requires a folder. Import restores the old transform on failure. Empty colour replies leave the target alone and parsing occurs before assignment. |
| PUB-58 | [form.rs](../../desktop/src/book/form.rs) | The field adapter already checks reply count and cleans values before comparing. Cancel and unchanged replies return no edit. Metadata, Duotone and shared naming commands remain responsible for applying values. |
| PUB-61, 188 | [dialogs.rs](../../desktop/src/book/dialogs.rs), [ordinary close](../../desktop/src/book/saving.rs) and [pending close](../../desktop/src/book/acceptance/choices.rs) | choice returns text. It cannot allow a close. Ordinary close checks file access and settles typing before asking about dirty work. A later close with stopped work checks its basis and requires a separate confirmation to leave. Retry keeps the window open. Undo pending has its own withdrawal decision. |

[Search](../../desktop/src/book/workspace/search.rs) keeps palette input, drawing, filtering, file expansion, shortcuts, slash entry, field rows and result dispatch. Catalog keeps row binding and resolution, destination lookup and command lists. The shortcut for Open checks file access before finishing fields. Search and direct dispatch can enter execute without this shortcut step. All reach open_dialog and the file checks in close. The keyboard also has navigation outside execute.

The dialog parent keeps exchange, choice, dialog, prompt, launch_error, save_name and the test answer queue. Its imports no longer include Book or App. The PowerShell files remain in their original locations. The private commands module exposes its five functions to book through the existing dialog names. This import path serves workspace actions, picture and object commands and direct regression tests. It executes no logic. Revisit it at CL23 only if every caller including the qualified test calls moves. The parent no longer contains any second implementation of these commands.

The single routing change covers 326 Rust lines added or removed in production and 80 in the test and registration. Nine functions moved. All 63 functions across the five original and three new modules matched after normalising only the wrapping and trailing comma in open_dialog's argument list. The comparison left bodies unchanged. The keyboard test parent gained a module declaration. No existing tests, field rules, permission rules or consent decisions changed.

## Evidence and limits

- [Two route comparisons](../../desktop/src/book/regression/keyboard/cl21.rs) exercise Toggle fit on a replaced and current page through Enter and click. They also exercise Ctrl+O, search and direct Open with unsaved text. Each route first cancels close, then declines saving and cancels the file chooser. The live document, text, dirty state, file identity and on-disk bytes must survive. The scripted answer sequence checks which prompts were used.
- The original test draft exceeded the nesting limit. Codex paired routes with their two conditions in one loop per test and compared the live document on stale search. Strict lint and both tests passed on unchanged product code before freezing. See initial-cl21.rs, initial-baseline-lint.log and tests-first.zip.
- A separate disposable check tried empty, malformed and valid colour replies and cancelled Export, Place Image and Save As. The same probe passed before and after. The field test uses a PowerShell script with a simulated response. These checks do not assess interactive Windows dialogs, every keyboard layout or every toolbar size.

## Deliberate failures

Each faulty test build passed an unaffected case and failed the intended case. The copies were restored after testing.

| Fault | Detection |
|---|---|
| Always accept the captured search focus | Enter accepted the stale result where the test required a refusal. |
| Treat an empty Open path as a request to load a file | The cancelled chooser caused a path error. |
| Reverse the second confirmation for leaving stopped work | Window close returned true after Cancel. |
| Return unchanged form values as edits | The test received the original name instead of no edit. |
| Consume toolbar clicks without dispatch | The snap setting stayed unchanged after the click. |
| Skip focus validation only on a mouse press | The Enter cases passed first, then the stale click succeeded unexpectedly. |

The compiler also rejected a direct read of the captured story from the parent search module. See challenge.log, click.log and privacy-build.log.

## Results

All 30 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 635 development checks, 698 journal-enabled release checks, 947 ordinary release checks and five separately run timing checks. All 950 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map stayed unchanged.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL20, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-21 contains steps.txt, commands.txt, archive.log, cases21.json, tests-first.zip, build21.json, baseline1.log, moved.log, structural.log, challenge.log, replies-before.log, replies-after.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL20 predecessor matched all 1,968 approved inputs. The 1,436-file starting tree had SHA-256 66f9d0dfdc7349701bfdc413175e12962c2c63099862daec52880913b84b9214. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 05a62be466dc57b0b655f99a11c7c8821b34e8c52269dfe5112b5528cae3cf01.

## Independent review

On 23 December 2026 a fresh read-only Claude Opus session approved CL21 as one desktop routing change. The reviewer checked focused.diff, the current source, caller paths, test failures and evidence. Codex independently verified the 1,984 inputs and source archive. See review21-request.txt, review21.json, verified-before.log, verified-approval.log, verified-close.log and closing.log.

The reviewer noted the existing Ctrl+O precheck, the dialog import path to revisit at CL23, the fixed click coordinates and the scripted dialog limits. The successful fit case verifies the chosen picture's fit flag. It does not compare the whole page on success. The stale case compares all pages and the live document. One detail in the review summary needs clarification. Focus moved to focus.rs while the shared CHANGED text lives in the parent search.rs, used by both focus and catalog. There are no blockers.

> **APPROVE: CL21 can be marked Done** on final inputs SHA-256 `3044180a61f49e819c8dc2db5d861f0b3903b4d892048747b68e917b27fdb324` (final.txt, 1,984 entries). The predecessor is the CL20 closed tree, SHA-256 `66f9d0dfdc7349701bfdc413175e12962c2c63099862daec52880913b84b9214`.

~~~text
Slice: CL21
Final inputs SHA-256: 3044180a61f49e819c8dc2db5d861f0b3903b4d892048747b68e917b27fdb324
Claude decision: Approved
~~~
