# Shared functions and boundaries for Repairs 1–3

**Planning draft 3 · Desktop source `48e8271` · No implementation**

A blank page, a long table and a shrinking text frame can each add pages.
The action that needs the pages decides whether to keep them. The display
can show work in progress without putting that work in the saved publication.

Read with [Repair 1, approved draft 4](REPAIR_1_PAGE_COMMANDS.md),
[Repair 2](REPAIR_2_TECHNICAL_INSERTS.md) and [Repair 3](REPAIR_3_RESIZE_CANCELLATION.md).
This agreement leaves Repair 1 and its 26 cases unchanged. C06 and C10 are
the next proposed scopes. The [group map](REPAIR_GROUPS.md) includes wider
work. None of these plans approves a ruling or changes a file format.

## Who may finish an action?

| Publisher action | Owner and point of acceptance | What can be retried |
|---|---|---|
| Add after typing | Page command accepts one checked manual action after earlier input settles. Its history includes its own growth. | Before acceptance retry from a fresh target. Afterwards retry only the failed visit or save. |
| Apply a table spanning three sheets | Insert command accepts the complete model, pictures, parts, two new pages when starting on one existing page, and one artwork entry. | Correct the submitted model or retry the whole failed installation. Never apply an accepted table again to repair its display. |
| Cancel a drag that needed another page | Editor finishes cancellation only when the original frame hosts, slots, plan and selection work together again. Nothing from the preview enters either history. | Retry restoration with the same original state. A late mouse release cannot accept the drag. |
| Release a changed frame deliberately | Editor records geometry with its own linked growth. Book synchronises that edit. Preserve the current two stages and distinguish a pending accepted editor edit from a cancelled trial. | After recording, retry only outstanding synchronisation or display. Never record geometry twice. |

The future one-journal policy keeps contextual Ctrl+Z and a separate project Undo.
These repairs exercise the current artwork and editor histories. No journal
migration, new persisted command identifiers, general selective Undo, extension
API, new layout policy or unloading of editors is required.

## Function contracts to design together

These are responsibilities, not required signatures. Paths refer to the inspected
revision. Keep the smallest operation with the same inputs and failure guarantee.

| Existing functions | What crosses the boundary | What the receiver must guarantee |
|---|---|---|
| [capture_edit and resolve_page](../../desktop/src/book/pages.rs#L77), [visible_page](../../desktop/src/book/scroll.rs#L35), [insert_parts](../../desktop/src/book/insert.rs#L183) | Visible page identity, physical slot, displayed rank, Docket and relation. Insert additionally carries group, selected object and ordered membership. Resize carries story, frame and original binding identities. | The caller rechecks its own target after earlier edits and before acceptance. No index alone authorises a change. No edit is redirected to the active editor behind a browsed page. |
| [publish_reviewed](../../desktop/src/book/saving.rs#L10), [sync](../../desktop/src/book/native.rs#L203) | Which input was applied, its accepted basis, history and unsaved effects, affected identities and diagnostics. | Finish earlier work once on its original objects. Report incomplete input for recovery. A later failure cannot erase it. An unchanged picture does not prove history is unchanged. Repeated publication calls must be harmless on an already applied revision. |
| [create_page and insertion](../../desktop/src/book/pages.rs#L165), [grow_parts](../../desktop/src/book/insert/trial.rs#L88) | Checked predecessor, insertion position, Docket and page recipe in a private or reversible candidate. Return page and slot identities, native growth evidence, stories, editors, initial snapshots, mappings, links, observations and preview slots. | R1 and R2 can share page preparation. Each later page may follow a page prepared earlier in that attempt. No helper accepts the edit, clears Redo, selects an object or writes a file. R3 uses its own linked layout and host adoption. |
| [reset_order](../../desktop/src/book/pages.rs#L159), [repaginate](../../desktop/src/book/overflow.rs#L86), [publish_flow](../../desktop/src/book/native/gestures.rs#L220) | Manual sequence, displayed order, native membership, counted growth, contents effects and diagnostic for each pass. | Check even an apparently successful reset. Manual pages, automatic contents siblings and linked story continuations have distinct rules. R1 applies C5 of its specification. R2 retains the stricter final overflow check and refuses any failed candidate pass. R3 cancellation restores the earlier state without paginating the trial into the publication. |
| [capture](../../desktop/src/book/art.rs#L77), [group_insert](../../desktop/src/book/art/growth.rs#L81), [record](../../desktop/src/editor/history.rs#L46) | Exact before and after changes for this attempt and evidence for reversing them. Include every additional changed page, called a peer in the code. | Share comparison and fresh-entry checks for R1 and R2. Each command decides the permissible differences. R3 geometry belongs to editor history. Neither cancellation nor a no-op may clear Redo. |
| [focus and go](../../desktop/src/book/interaction.rs#L5), [visit](../../desktop/src/book/scroll.rs#L333), [sync_page](../../desktop/src/input.rs#L82) | Accepted result, stable destination, appropriate mode and verified selection, or a recoverable pending stage. | Check editor and view before exchange. Navigation can currently apply input. Test the [open debt](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits). A failed display never reissues an accepted command. |
| [write](../../desktop/src/book/saving.rs#L63), [object_history](../../desktop/src/book/art.rs#L165) and [editor history](../../desktop/src/editor/history.rs#L52) | Only accepted, synchronised work may be reported saved. Replay starts from a checked history entry. | Storage retry cannot rerun an edit. Failed replay must preserve both history directions and the publication. Keep archived resources needed for Redo. |

## Why a new blank page can take the table

The [blank page recipe](../../desktop/src/book/pages.rs#L215) creates a body
story and a folio. In S.01, S.02, S.05 and S.06 use this ordinary Add and
verify the visible page is the active, frame-backed page before Apply.
For S.06 finish the successful visit retry first. A cover with no frames
can be browsed while the editor still belongs to another page. Refuse that
target in R2 until object placement there has its own safe route.

## State comparison used by every case

Record the initial view and pending input, the last accepted basis for the
specific operation, the first result, each failure, the retry and the state
after reopening where applicable. Compare the full [Repair 1 checkpoint](REPAIR_1_PAGE_COMMANDS.md#what-to-compare-at-the-checkpoint)
plus the operation-specific data below. In particular check both directions of
both histories, editor revisions, saved baseline and both dirty flags. Allow only
the specified change, any separately verified earlier or later work and the
reported diagnostic. No rollback may overwrite a newer accepted edit.

- For inserts compare exact part membership, models, object IDs, placement,
  links, angles, asset bytes, image and metadata maps and selection. Rebuild
  cleared previews and compare against clean renders at normal and enlarged scale.
- For resize compare story text and runs, bindings, frame and page identities,
  plan, slot order, selection endpoints and direction, caret, viewed page,
  growth and release evidence, gesture state and usable input. A new internal
  host stamp may invalidate a cache. Compare behaviour with a freshly restored
  editor, never require old stamps to become valid.
- Failure before installing a candidate spends no committed identity. Successful
  Undo may retain spent numbers and legitimate archives. Confirm live ownership
  separately. Check stale requests against the new accepted basis.

## Joint acceptance tests

Use the same saved issue for independent runs and a second Docket containing an
untouched story and photograph. Capture a control run without each fault. Verify
through the normal command route as well as the owning functions. All cases are
planned, with the assertions above in addition to the results here.

| ID | Publisher sequence | Required evidence |
|---|---|---|
| S.01 | Type until a continuation is created. With the original page still selected, Add a blank page before the continuation. Put a three-part table on the blank. | In one Docket without contents siblings, H, blank, part 2, part 3, continuation. Story still flows from H to its continuation. Two Select Undos remove the table with its two pages, then the blank. Text and its continuation survive. Redo both in order. |
| S.02 | Repeat S.01 and fail the second extra page of the table. Retry once. | After failure only the table attempt is absent. The blank still has its own Undo. Retry matches the control with one table group. |
| S.03 | Start with the table, activate a linked text frame, preview growth and fail Cancel. Try Add, Apply, Save, navigation, Undo and Close before retrying Cancel. | Each refuses or stays blocked without replacing recovery data. Close leaves the window open with both recovery choices. After recovery the table and prior histories are intact. In Select the next artwork Undo removes only the table. |
| S.04 | Force an identical standing contents warning with visible automatic siblings. Independently try R1's verified Add, a changed insert whose warning persists and cancelling a linked drag. | R1.08 keeps all expected pages. R2 refuses and retains its model. R3 restores the earlier state and warning. No common helper suppresses the warning. |
| S.05 | Add then insert, save, reopen, undo the insert, save while undone and reopen. Cancel a resize before redoing the insert in Select. | Cancellation preserves artwork Redo. Redo restores the same table, native pages, links and assets once. Fail saving after Redo separately and verify storage retry does not replay it. |
| S.06 | Start with a successful Add whose visit failed. Retry the visit, then insert. Separately apply an insert and fail its subsequent display refresh. | Visit retry creates no history. The later insert invalidates the special Undo Add offer. Retrying refresh creates no second insert or page. |

## Order of work and evidence

1. Establish baseline results for all three repairs, including existing regressions,
   before moving functions. Record unsupported fixtures and suspected failures
   separately. Preserve the exact approved R1 specification.
2. Trace each caller and isolate value comparisons, target resolution and preparation
   without changing behaviour. Prove equivalence separately from behavioural fixes.
   Retain R2's current copying until smaller staging proves equivalent. Avoid any
   new requirement to load cold pages or copy the whole publication per drag.
3. Prove R1 Add through failed visits and replay. Exercise R2 as a second caller
   before settling shared page preparation. Finish R1's other commands and the R2
   installation cases as separate changes. R3's cancellation fix can proceed
   independently once its input and synchronisation boundaries are agreed.
4. Run all joint cases and relevant desktop, persistence and UI checks on the same
   revision. Record fixture, route, injected failure, actual comparisons and gaps for
   every variant. Stop at an incompatible saved representation, an unverified
   ownership change or an unsafe replay. Require a separate design decision there.
   Obtain independent implementation review before declaring repairs complete.
