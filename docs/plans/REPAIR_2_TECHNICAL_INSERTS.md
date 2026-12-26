# Repair 2 — Install a multi-page insert as one edit

**Planning draft 4 · Desktop source `48e8271` · C06 with narrow C05, C07, C13, C15 and C17**

A publisher applies a three-part table. If the last illustration cannot be
prepared or the history entry cannot be completed, the table stays editable
in the dialog and earlier typing survives. On success one Undo removes the
whole insertion, including only the extra pages created for it.

Apply the [shared contract and comparisons](REPAIRS_1_TO_3_SHARED_CONTRACT.md).
This covers new and edited technical inserts, including tables, code, graphs,
callouts and equations. Leave photo import, the two Windows dialog protocols,
Typst settings, formula rules, publication geometry, asset retention policy,
file grammar and general history redesign alone except for the narrow table
editor choice and optional table model field in R2.16. John authorised keeping
tables together by default, respecting locks and permitting a gap only by
explicit choice. These are table-specific placement preferences. General
object locks and future format policy remain separate. The existing JSON
model in each part and its artwork history carries the same placement value.
No new history type. Missing values retain legacy sibling order, including
on unchanged Edit. Earlier builds ignore this field, display siblings first
and can drop the preference when saving. Keep the new edition in this build.

## Current path and risk

- [technical](../../desktop/src/book/insert.rs#L323) activates the centre for a
  new insert or takes a selected part for Edit. The dialog loops with the model
  and installation error. [install](../../desktop/src/book/insert.rs#L199)
  checks for unchanged visible members, composes and decodes the pictures,
  publishes earlier edits and starts the trial. A browsed page can differ from
  the [editor page](../../desktop/src/book/interaction.rs#L37).
- [install_trial](../../desktop/src/book/insert/trial.rs#L5) already saves
  substantial state. Truncating editor slots and retaining assets by key assumes
  append-only growth and fresh keys. [apply_parts](../../desktop/src/book/insert/trial.rs#L48)
  reuses pages by part index, grows from the last part, removes surplus parts,
  installs images and metadata, publishes, checks overflow, groups and selects.
- [group_insert](../../desktop/src/book/art/growth.rs#L81) skips empty growth and
  otherwise attaches to the latest artwork step. [Insert::check](../../desktop/src/book/art/growth.rs#L10)
  checks a contiguous block and sequence restoration. Neither condition alone
  proves the exact effect belonged to this attempt. These are risks to test.
  Existing [growth checks](../../desktop/src/book/regression/growth.rs#L10)
  already cover grouped replay and a late allocation failure.

## Required behaviour

Keep the existing unchanged-Apply shortcut, trial protection and overflow
gate. The target and membership rechecks, explicit refusal on unsupported
pages, proof of a fresh history entry and guarantees on late failure below
are proposed hardening. No new retargeting tool is required.

1. **Address the intended page or group.** Capture the requested visible page
   before activation. For Edit capture the selected object, group, original
   model and each member's index, page, object, asset and placement. Refuse
   active gestures and recovery in progress. Verify activation before opening
   the dialog. Require the requested page to
   have a story frame and, after activation, to be both visible and active
   with no browse override. A [new blank](../../desktop/src/book/pages.rs#L215)
   has body and folio frames and qualifies. Refuse a frameless browse-only
   cover with a request to choose a page with a text frame. Never fall back
   to another page.
   Preserve a usable view on failed activation. Successful activation is a
   separate view change. Cancelling the dialog creates no insert.
2. **Validate the request.** Distinguish new from edit throughout retries.
   Require a fresh group key for new work. For edit require one consistent
   model, one start, unique consecutive indices from zero and one member per
   distinct target page. Resolve by index, even if pages were reordered. Compare the live group
   with matching objects across all physical pages in `doc.pages`, including
   slots outside `order`. Do not count historical before/after copies as live.
   If membership is incomplete, ambiguous, hidden or stale, stop without
   regrouping old files. Explain which part needs attention. Suggest restoring
   a removed page or opening an intact copy before editing the group. A missing edit
   target cannot become a new insert. Complete these checks before either
   unchanged-Apply shortcut. On a valid unchanged edit, return without
   rendering, publishing for the insert, allocation, history, selection or dirty
   changes. Check both dialog and direct routes. Normal independent input
   processing can still finish prior edits.
3. **Prepare every picture.** Keep [checked composition](../../desktop/src/book/insert/typeset.rs#L47),
   its existing limits, embedded fonts, ordered PNGs and measured heights.
   Validate the submitted model and decode every result before changing the
   publication. Preserve the existing 24-page ceiling and
   explicitly reject a zero-part result. On failure retain the submitted
   values for correction. A cancelled dialog, failed launch or unreadable
   response never supplies an implicit model. A retry after an adapter failure
   retains the last validly received submission while the session remains open.
4. **Finish earlier work.** Publish once in effect. If this fails, report
   pending work and preserve it for recovery. The insert rollback point is the
   state after successful publication, including any typing, shared artwork,
   linked growth and history. Recheck page identity, rank, Docket, group and
   selection against the request. Recheck before acceptance. On stale targets,
   show the submitted values and reason in the dialog, block Apply on the
   stale target and require cancellation and a fresh selection to start over. A recoverable installation
   failure returns to the dialog with its submitted values and reason.
5. **Prepare the entire change privately.** Use existing slots in part-index
   order. For a new group use the checked page for part zero. Create only the
   shortfall through shared page preparation. The first new page follows the
   last retained part natively in its Docket. The next follows that new page.
   Insert the block at [the manual insertion position](../../desktop/src/book/pages.rs#L165)
   of the last retained page and rebuild the display under the existing contents
   rule. Shrinking removes only the surplus objects and their angle entries.
   Retain surplus pages, other artwork and relationships. Never reclaim pages
   on shrink in this repair. Refuse a removal that would break a relationship.

   Apply the R2.16 exception to the existing contents rule. Only automatic
   siblings between the start and contiguous table continuations may move
   behind them. Never move a manual page to close a gap. A new table may
   explicitly start on the last visible sibling instead. Recheck the chosen
   target before entry. Keep the initiating page for history. On Edit keep
   the original hosts. Changing the preference changes display for the whole
   group. Refuse a request to move an existing start. Keep submitted values
   and let the publisher revise the choice or cancel.
6. **Verify the exact difference.** Reuse surviving object IDs. Preserve
   placement, rotation and other attributes except the [existing height rule](../../desktop/src/book/insert.rs#L246),
   new asset reference, submitted model, kind and index. New objects use today's
   placement. Check group, index, one complete model per part, correct preview
   and fresh asset keys in all three stores. Reject collisions before overwrite.
   Never discard old bytes needed by a reference or history. Only target objects,
   their required angle cleanup, their new assets, new page resources, the
   exact sequence change and verified derived contents effects including the R2.16 sibling deferral are permitted.
   Refuse any unexpected linked change or unrelated peer. Verify every pagination
   pass including growth and final sync. Preserve the current overflow gate.
   Any failed candidate pass or remaining overflow refuses, even a standing
   warning. If a prior warning resolves on every candidate check, accept.
7. **Accept once.** Require a fresh matching artwork entry for every effective
   Apply, including one-part inserts, edits and shrinkage with no growth.
   Validate the primary page and every peer by value against the checkpoint.
   When pages grew require the exact ordered growth records, native owners,
   predecessors, sequence delta, initiating focus and before/after object IDs
   supported by the existing insert record. Exclude other growth, movement,
   frame or detached payloads. With zero growth use ordinary artwork history
   with no insert-growth record. The first physical sheet can contain both
   part zero and the changed sequence. Check both changes. Preserve both
   stacks on any failure, including a staged push that cleared Redo.
8. **Return a result.** Install model, pages, assets, observations, verified
   history, selection and unsaved status together. Keep the initiating page.
   Select its surviving part by ID in Select mode. When the selected part was
   removed, clear the insert selection, allow the existing active-frame fallback
   and report that the page was retained. Never select a replacement object by
   index. On refusal restore the checkpoint, including asset maps, links,
   browse, slots and flags. Prove append-only assumptions or restore prior
   values explicitly. Clear or rebuild affected caches. Keep accepted work on
   later refresh or write failure. Retry only that stage, outside the Apply loop.

## Acceptance cases

Use fresh copies of a saved legacy eight-page issue and an explicitly ordered
issue with a linked story, unrelated photograph, two Dockets and shared art.
Set up a prior Redo separately. Use real rendered models whose part counts
are measured before the trial, plus controlled failures. P and Q are existing
pages in one Docket without automatic contents siblings unless specified.
N and M are new pages. Apply the [common comparisons](REPAIRS_1_TO_3_SHARED_CONTRACT.md#state-comparison-used-by-every-case)
at each boundary. For each refusal fix only the cause and try again. Compare
to a clean single attempt, allowing fresh uncommitted keys. For every effective
edit exercise Undo and Redo live, after reopening and after saving while undone.
Require matching pages, model, membership, assets, previews, order and history.
With growth verify recorded single-object selection on both sides. Without growth
use existing artwork replay selection rules and require a valid selection only.

| ID | Arrange and exercise | Required result |
|---|---|---|
| R2.01 | Apply one-part Equation, Graph, Plot, Callout, Code and Table separately from the UI. | One editable object on P (Plot uses the existing Graph model), no new page, one fresh ordinary artwork step. Select Undo and Redo change only this object. |
| R2.02 | New three-part table on P in [P, Q]. Repeat with P the sequence sheet and with an existing photo selected. | Manual, native and display [P, N, M, Q]. Part indices 0, 1, 2 on P, N, M. One step owns N then M. Undo detaches M then N and restores prior single selection. Redo restores P's part selection and original identities. |
| R2.03 | Apply the unchanged model from part 1 through the dialog and directly, including with Redo pending. Cancel a new dialog separately. | No composition or asset creation for unchanged input. No insert history, Redo loss or dirty change. Cancel leaves only any independent activation or earlier work. |
| R2.04 | Edit part 1, keeping three parts, with one rotated and one moved. | Same group, objects, pages and ordering. All three models and pictures update together. Verify rotation, placement and unrotated height. One ordinary artwork step. |
| R2.05 | Starting with parts on P and Q, grow to four. Repeat after reversing their displayed order before opening Edit. | Parts stay on P and Q by index. Two new pages follow Q. Manual [P, Q, N, M] or [Q, N, M, P] respectively. Verify native successors from Q independently. Undo only the edit. |
| R2.06 | Shrink three parts to one while editing the last, with a rotated surplus part and unrelated photo on that page. | Retain all pages and photo, remove both surplus objects and their angles. Clear removed selection. No growth record. Undo restores both objects and angles. Refuse a variant with a broken dependency. Separately regrow to three from [P, N, M, Q]. Expect [P, X, Y, N, M, Q] with new X and Y. Retained N and M stay intact. Undo regrowth returns to the short version. |
| R2.07 | Invalid formula, malformed grid, compilation failure, empty output, 25 parts and failed final decode separately. Exercise valid 24-part output. | Invalid requests fail before insert publication and keep values. Valid 24 parts on P create exactly 23 pages in one action. |
| R2.08 | Cancel after error, then separately correct a cell and resubmit. Simulate launch failure and malformed response. | Only a deliberate valid Apply installs anything. Correction keeps all other received values. Adapter errors report failure without inventing input. |
| R2.09 | Pending typing creates L after P. Insert three parts on still-selected P. Separately fail earlier publication and replace or move P during settlement. | Success yields [P, N, M, L, Q]. Undo insert retains [P, L, Q] and text. Earlier failure preserves recoverable input. Stale target refuses with no insert. Repeated Apply stays blocked with values visible. Cancel and start a new request on the chosen page. |
| R2.10 | First insert on a freshly Added blank with body and folio frames. Separately try a frameless browse-only cover with editor on Q, failed activation, active resize and pending Cancel. | Blank succeeds on that page. Refuse all four other attempts. Never create a part on Q. No lost editor or consumed recovery state. |
| R2.11 | Remove the edited group, hide a member, duplicate an index, omit index zero, change one member's model, reuse a page or collide with a new group key. Repeat unchanged Apply on malformed groups. | Explain invalid target, no regrouping or apparent success. Recheck a changed member just before install. Preserve any newer independent edit. |
| R2.12 | Fail new editor, snapshot, native registration, second extra page and sequence reset separately. | No retained allocation, growth, changed slot or history. Earlier typing and both flags match the checkpoint. |
| R2.13 | Fail after each asset store, after last placement and after removing surplus objects. Inject key collisions against each store. | Restore every old key and value, references, angles and selection. No trial image in the page, thumbnail or zoom preview. |
| R2.14 | Force a new, unchanged standing or structural pagination failure during reset and separately in final publication. Also clear a prior warning on a fresh successful check. | Refuse all failures, including reset returning success with a stored error. Keep prior diagnostic. Accept the fully resolved case once. |
| R2.15 | Fail capture, staged push, growth lookup and grouping separately. Substitute an older step, wrong predecessor, wrong focus, duplicate or unrelated peer, or a missing changed page. Repeat applicable faults without growth. | Refuse every mismatch. Older steps and both stacks remain identical. New retry forms exactly one valid group or ordinary step. |
| R2.16 | New table on automatic A in [P,A,B,Q], manual [P,Q]. | Parts on A,N,M. Native N follows A then M follows N. Manual [P,N,M,Q]. Display [P,A,N,M,B,Q]. See the variants below. |
| R2.17 | Fail replay on the second page, on a mismatched peer and during final sync in each direction. Fail post-accept refresh and writing separately. | Replay failure changes neither cursor nor publication. Refresh and storage retry preserve the single accepted group. No second Apply. |
| R2.18 | Open a previously saved multi-part table, change it, reopen and read it as a complete group and as a partial range. | One logical source from index zero and correct print continuations. Existing incomplete-range refusal remains. Old files still open without migration. |

## R2.16 variants

| Choice | Required result |
|---|---|
| Default or fixed start | Display [P,A,N,M,B,Q]. Reflow adding sibling C gives [P,A,N,M,B,C,Q]. Hiding B with no C gives [P,A,N,M,Q]. The source and artwork stay on their own sheets. |
| Fixed contents | Refuse a gap or displacement. Offer to start a new table on B. Explicit acceptance places B,N,M in display [P,A,B,N,M,Q] with N following B natively. Stay on initiating A after Apply and Redo, clear selection there and identify the new start in feedback. |
| Both fixed | Refuse with a choice to release a lock or explicitly permit the interruption. No silent fallback. |
| Explicit gap | Parts A,N,M in [P,A,B,N,M,Q]. A legacy table without a preference or a three-part code insert preserves this same order. |
| Edit and shrink | Keep part zero fixed. A changed choice applies to all surviving parts. Refuse an impossible change. Shrink to one restores [P,A,B,N,M,Q] with empty retained pages N and M. |
| Refusal | Keep submitted cells and choice in the editor. Preserve the full post-typing checkpoint including pages, history and selection. Cancel leaves no insert. |
| Reopen and replay | One Undo restores display [P,A,B,Q], manual [P,Q], original native order, identities and artwork of A and B. Redo restores the chosen display and manual [P,N,M,Q]. Save and reopen on each side including while undone. Redo after reopening restores the same parts and order. |

## Exit evidence

Extend [insert exercises](../../desktop/src/book/regression/inserts.rs),
[growth and replay](../../desktop/src/book/regression/growth.rs) and
[reading checks](../../desktop/src/book/reading/tests.rs). Run the joint cases,
verify manual Add independently and compare old files before and after.
Keep current change detection and the existing trial until equivalence is
demonstrated. A need for a new history representation, asset lifetime policy
or membership repair in old files requires a separate decision.
