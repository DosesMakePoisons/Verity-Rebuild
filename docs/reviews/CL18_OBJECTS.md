# CL18 · Object selection and linked artwork

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decisions](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL18 only. Claude Fable wrote the initial cases and a separate session wrote the implementation. Codex checked the action policy, tightened the tests before freezing them, applied the templates, clarified module comments and verified the results. Book and Magazine remain paused. CL19 retains importing, decoding, caption exchange and package processing.

## D · A shared caption replaces a different photograph

A publisher gives two photographs on separate pages the same library style. Changing fit and caption on the source should update both frames. The second frame must retain its own image, identity, position, size and angle. Save, reopen and undo the caption once. Both frames should return to their previous captions with the fit change intact. Redo should restore the saved pages.

Compare the asset key at [binding](../../desktop/src/book/library.rs) and after [the shared edit](../../desktop/src/book/library/artwork.rs). If the picture changes, inspect the style flag in apply. If the picture stays local but a caption fails to update, compare the active page's previous and current links, then the receiving page's matching entries. If the changes appear but Undo misses a frame, inspect [the peer pages saved by history](../../desktop/src/book/art.rs).

## Decisions and permitted effects

| Decision | Before and after | Responsibility |
|---|---|---|
| PUB-41, PUB-164–165 · Move | From [object.rs](../../desktop/src/book/object.rs) to [eligibility.rs](../../desktop/src/book/object/eligibility.rs). Object::kind and picture classify the object. object_info supplies kind and link state. check_object, object_actions and object_target use those facts. | Read the current page and selection. The [Studio rule](../../crates/studio/src/lib.rs) still owns allowed actions. The rule sees kind, linked state and action. Search, menus and context choices use the action list. Dispatch, insert commands, image replacement and the swatch path still recheck eligibility. |
| PUB-55, PUB-57, PUB-166 · Move | From [library.rs](../../desktop/src/book/library.rs) to [definitions.rs](../../desktop/src/book/library/definitions.rs). defines and art_by_id locate page facts. kind and validate check the whole issue. definitions, definition_ids and definition support menus, search, binding, placement and navigation. | Read only. Collect self-linked sources first, then check complete link equality and matching kind for every entry. Validation reads all pages. Lookup uses the displayed order. Opening, native replay and page copy use the same validator. Page deletion checks defines. |
| PUB-56, PUB-168 · Move | From library.rs to [artwork.rs](../../desktop/src/book/library/artwork.rs). apply sets the shared attributes. propagate finds edits to unchanged links on the active page. sync_page applies them to matching entries. | Work only on the supplied objects and pages. Fit, colour and caption are common. A full link also transfers artwork kind, photo and asset. Neither mode changes ID or geometry. An edit on a linked copy can also drive an update. History owns recording and replay. |
| PUB-167, PUB-169 · Stay | bind_shared and place_shared remain with local changes in library.rs. [Library commands](../../desktop/src/book/library/commands.rs) still handle presentation, routing and navigation. | Binding requires a compatible selection and applies the same artwork rule. A failed text projection removes the tentative link. Placement creates an ID, handles the existing rotation and conditional offset, then selects the copy. |

The two object commands stay together. object_action guards drag state before finding the target and opening any dialog. remove_object checks eligibility and the expected ID again before publishing, removing, clearing the angle and selection, detaching and publishing. Selection identity still comes from [single_art](../../desktop/src/book/transform.rs). The library's Image, Shape and Text compatibility check remains distinct from the editor's Insert, Picture and Shape actions.

The other library functions stay beside their existing workflows. chosen, title, create_shared, detach_shared and rename_shared handle local choices, names and links. styled, shared_link, styled_instance, styled_live, projection and invalidate_shared_text own the existing text projection and preview path. content_copy, check_local_text and inspect_copy keep editing restrictions and navigation. Link serialization and Action variants stay in place. PUB-58 still reaches the rename form. The PUB-99 duplicate and detach control gained only a sibling module registration.

All 34 signatures and bodies matched after accounting for visibility and location. Sixteen functions moved. None split or retired. Three private children use explicit imports. The existing library::validate and library::propagate names are restricted imports for their current callers. There are no forwarding functions. object_info and sync_page are private to their new modules. The compiler refused direct access to sync_page from the parent. Methods taking a shared Book still have broad read access. Local library commands still hold mutable Book access.

## Controls and limits

[Six cases](../../desktop/src/book/regression/components/cl18.rs) use shared helpers for selection, the five studio actions, snapshots, Undo, finding a different picture and damaging a private page set. Codex used direct action equality and added the exact target index and linked permission list before the first run. The first strict lint check required an explicit unit pattern in the index check. Only that pattern changed before rerunning and freezing the tests.

| Test | Observation |
|---|---|
| cl18_mixed_selection_refuses_without_history_or_effect | Select All refuses every object action with “Select one object”. Pages remain equal. One Undo still removes the previous definition. |
| cl18_linked_eligibility_agrees_across_real_callers | Compare listing, direct check, target and refused dispatch. A linked picture retains fit and replacement but loses removal. Detaching restores the local action list. |
| cl18_linked_style_edit_keeps_local_pictures_through_undo_and_reopen | Compare source and local caption and fit, local identity, asset, rectangle, angle and unlinked objects. Reopen, undo the caption on both pages and redo. |
| cl18_full_link_shares_content_but_not_identity_or_geometry | A full link copies the picture and caption. After detaching, another source edit leaves the copy alone. |
| cl18_validate_refuses_duplicate_and_incompatible_definitions | The validator rejects duplicate sources, absent objects, incompatible kinds and orphan links. The intact set passes again. |
| cl18_incompatible_bind_is_refused_without_history_or_effect | Binding a shape to a picture or requesting an absent definition leaves pages and the preceding Undo intact. |

All five deliberate faults were detected in a disposable copy. Ignoring the link offered Remove for a linked source. Copying content for a style replaced local asset 2 with asset 0. Skipping the full copy left asset 2 where 0 was required. Omitting kind comparison admitted a shape under an image definition. Updating only the active page left the second picture with the wrong fit or caption. Each fault also passed an unaffected neighbour. The main sources matched the restored copy.

The damaged copies call validate directly. They do not claim to exercise a malformed file through every loader. The mixed selection and failed binding cases check page equality and the next Undo. The style test uses an existing picture and the application's caption command. It does not exercise a new decoder or a companion caption tool.

## Results

All 33 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 625 development checks, 688 journal-enabled release checks, 937 ordinary release checks and five separately run timing checks. All 936 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map stayed unchanged.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL17, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-18 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build18.json, baseline1.log, moved.log, structural.log, challenge.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL17 predecessor matched all 1,934 approved inputs. The 1,418-file starting tree had SHA-256 cdee416b0d3d7c23b26405990bf6989b4f13a0174b81af8c8480ad00613663aa. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 e6e5fbf645177a08280c7120f67cfb077caf0f4be0d41f365f60b455d2fc160e.

## Independent review

On 23 December 2026 a fresh read-only Claude Fable session approved closure subject to matching both digests. See review18-request.txt and review18.json. Claude inspected the focused diff, live source and evidence. Codex ran the checks, verified the original 33-test run in baseline1.log and recomputed the digests. See verified-before.log, verified-approval.log, verified-close.log and closing.log.

For the CL23 audit, review the restricted imports of validate and propagate in library.rs. They preserve existing names without adding logic or writes. Opening, replay and the page-copy check need validation only. Artwork capture needs propagation only. Remove the imports once all callers, including tests, can import directly from the defining modules without expanding access to private helpers. Confirm by searching for the old paths, checking the caller register, compiling all targets and repeating the privacy and compatibility checks. Keep the two meanings of kind distinct when tracing callers.

The six new cases concentrate on pictures. They do not independently check colour propagation, linked text or shape edits, an edit driven by a copy, skipping a changed link, or propagation with a known nonzero angle. Earlier text and detach controls remain. The move improves readability and restricts two helpers. It leaves the broad Book receiver in place.

> **Verdict: APPROVE marking CL18 Done** on final inputs SHA-256 `5828992de39ef8e3fa35ff2ab6c3d19cbce76f6d01c1b779895ebc49e23bbf3a` (final.txt, 1,946 entries), compared against the CL17 closed tree SHA-256 `cdee416b0d3d7c23b26405990bf6989b4f13a0174b81af8c8480ad00613663aa`.

~~~text
Slice: CL18
Final inputs SHA-256: 5828992de39ef8e3fa35ff2ab6c3d19cbce76f6d01c1b779895ebc49e23bbf3a
Claude decision: Approved
~~~
