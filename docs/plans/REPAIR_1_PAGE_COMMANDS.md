# Repair 1 — Finish a page command exactly once

**Planning specification · Draft 4 · Source `48e827182e92e74628a7e1024b5d2003d90b4eee`**

John requested this specification and Claude's review before implementation. All cases
below are proposed acceptance checks. No production changes, passing tests, migration
or implementation authority are implied. C14 leads, with the necessary parts of C15,
C13, C17 and C08. The technical debt on [visiting a page](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits)
stays open until the relevant routes are exercised.

## Publisher's promise

You finish a paragraph, then ask for a blank page. Your typing may already have created
a continuation. Verity keeps the typing and its consequences. It checks that the page
you picked is still the one in the expected position. If it can honour the request,
it adds exactly one requested page with one reversible page action. If showing that
page fails, Verity tells you it exists and offers to visit it again. A second deliberate
Add is a fresh request.

This covers manual **Add, Duplicate, Move and Delete** in the existing desktop publication.
Prove Add first. All four must satisfy the common guarantees before closing C14.
Automatic contents pages may change the total by more than one. Count the manual
action separately from any generated pages. The distinction matters for Undo.

## A. Limits and decisions

- The publisher chose one chronological journal, contextual Ctrl+Z by default and a
  separate project-wide Undo. This repair uses the current page/artwork history and
  leaves keyboard dispatch unchanged. It proves ownership of a page action within that
  mechanism. Shared history, selective reversal, alternative branches and new storage
  belong to later designs. This repair does not amend the Record rules.
- Preserve all supported save representations, identity rules, current magazine defaults,
  page geometry, copying and fitting policy, and existing automatic-page protections.
  Preserve the distinction between a legacy reading-order move and a true ownership
  transfer. Do not introduce cross-Docket story linking here.
- Leave the meaning of empty editor slots, general view model, residency and caching
  policy alone. Do not redesign resize, technical insertion, export or continuous saving.
  If correctness requires a new history representation, altered file format or a new
  meaning for an empty slot, stop at that boundary and report the failing case.
- No new document-wide copying requirement. Private preparation or reversible staging
  is acceptable if no reader can observe partial work and failure restores the state
  below. Keep the proof of correctness independent of the chosen implementation.

## B. Who decides what

Paths below refer to the source revision above. The boundaries are proposed.

| Responsibility | Owner and source to inspect | Required handoff |
|---|---|---|
| Intent, eligibility, target and placement | [Desktop page commands](../../desktop/src/book/pages.rs#L66) and [Studio checks](../../crates/studio/src/pages/commands.rs#L12) | Capture identity and position, including both Move ends and before/after. Recheck eligibility on the actual basis used. |
| Finish prior edits, report accepted changes | [Book synchronisation](../../desktop/src/book/saving.rs#L10) | Return the accepted basis or a recoverable failure. Account for history even when visible pages match. |
| New page, editors, links and initial snapshots | [Page preparation](../../desktop/src/book/pages.rs#L172) | Give the command a complete candidate. No partial additions to live collections. |
| Resolve contents, order and diagnostics | [Pagination](../../desktop/src/book/overflow.rs#L79) and [order invalidation](../../desktop/src/book/docks/sheets.rs#L166) | Distinguish settled, valid but unresolved, and failed preparation. Report affected pages and invalidate stale destinations. |
| Verify the action and its inverse | [Artwork history](../../desktop/src/book/art.rs#L77), [growth replay](../../desktop/src/book/native/history.rs#L37) and [movement](../../desktop/src/book/art/movement.rs#L155) | Validate the exact new step, its additional page changes, native ownership and order effects. |
| Install the action | [Page dispatcher](../../desktop/src/book/pages.rs#L116) | One decision authorises the complete edit in memory. Report the outcome and stable destination separately. |
| Show the result | [Visit](../../desktop/src/book/scroll.rs#L333) and [focus](../../desktop/src/book/interaction.rs#L5) | Prepare the destination editor, frames and usable view before exchanging them. Navigation may fail independently. |
| Confirm storage | [Existing save path](../../desktop/src/book/saving.rs#L65) | Mark only confirmed work saved. A page action by itself makes no claim about disk. |

## C. Required sequence

1. **Capture.** Identify the command, visible page, original slot, stable page ID,
   Docket and reading position. Capture the Move source and destination separately.
   Reject an unfinished drag or resize, missing target, invalid move or forbidden
   deletion before disturbing pending work. Check all routes, including panel and drag.
2. **Finish earlier work once.** Apply pending input against its original targets,
   including linked artwork and automatic consequences. If this fails, stop. Retain
   accepted work and recoverable pending input, distinguish them for retry and
   never falsely mark the publication clean. No manual page effect is allowed.
3. **Establish the checkpoint.** The reference state for page rollback is now the
   state *after* step 2. Recheck identity, position, visible page, owner, eligibility,
   and the insertion relation. If the request is stale, explain what moved and let
   the publisher choose again. Do not silently substitute a neighbour. A valid
   no-op preserves the checkpoint including Redo. Earlier accepted work can itself
   have affected Redo.
4. **Prepare privately.** Build the complete candidate. Include the initial order
   rebuild, all resulting contents work, editor snapshots, destination and link
   checks, history construction and the last synchronisation. Recheck that the
   checkpoint still applies before installation. Discard a stale candidate without
   undoing later accepted work.
5. **Decide the result.** A successful return from `reset_order` alone is insufficient.
   Current `repaginate` can leave an `overflow_error` after restoring only its own trial.
   Check every pagination pass, including one during final synchronisation. Distinguish
   a structural error from a complete, valid edit with unresolved layout using explicit
   outcomes, never an inference from the wording of an error. Reject structural failures.
   Treat invalid order, broken links, failed flow or capacity checks, failed growth,
   editor creation, snapshot or append, and inconsistent measurement after placement
   as structural or unverified. Refuse them. Only a demonstrated zero fit for a
   particular contents entry on an empty page or exhaustion of the settling passes
   with otherwise valid data can qualify as a standing layout warning. It may persist
   only when a fresh check proves the same non-structural problem, same affected
   identities and no new loss of content or failed checks. Keep it visible, retain
   the block on final proof and allow the otherwise valid page action only if the
   full display order is proved. For an independent Add, require the checkpoint
   display plus the new page at D's insertion point. Every visible automatic page
   must remain in place relative to its siblings and parent. Refuse on loss,
   unexpected reordering or uncertainty. Apply D's exact permitted changes to the
   other actions too. Restoring the bare manual sequence is insufficient. A resolved
   warning clears. A new, changed, unclassified or unverified failure (including a new
   failure to settle) refuses the page action at the checkpoint. Keep the explanation
   and permit deliberate retry. Matching strings alone prove nothing. There is no
   “keep with warning” prompt in this repair. This conservative default for a new
   manual operation preserves earlier author input. The general policy for accepting
   valid unsettled edits remains separate.
6. **Accept once.** Install the validated publication, complete history entry, related
   derived-state invalidations and unsaved status together. A failed attempt before
   this boundary leaves no page effect. A success records which action finished,
   which identities changed and the destination for a later visit. Keep this result
   in the session. Never infer success solely from the page count or current view.
   An accepted manual command ends in Select, including when the visit fails or
   the publisher chooses Stay here. Set or restore Select on the usable view after
   any editor exchange. Preserve valid targets from that view only. Before a
   successful acceptance, a refusal leaves the checkpoint mode alone.
7. **Visit separately.** Check that the destination still exists and prepare all
   required frames before switching editors or views. On failure keep the prior view
   usable. If it was deleted, plan a valid surviving fallback before accepting Delete.
   Never leave the editor pointing into removed content. Visiting the result cannot
   repeat the command or absorb another edit into it. In this repair the mandatory
   change is to the post-command visit. Keep other visit entry points covered by
   regression comparisons. Treat pre-existing defects in those routes as open
   navigation debt unless a shared change introduces a regression.
8. **Save separately.** Preserve the accepted action on storage failure. If the outcome
   on disk is uncertain, use existing verification and recovery before attempting another
   write. Do not repeat a page command, Undo or Redo to retry a save.

### What to compare at the checkpoint

Compare values and identities, not just the picture on screen. Include the Document rows,
Docket ownership, page slots, detached rows, story and frame mappings, order and removed
pages, automatic page roles, inline and shared links, artwork and asset references,
editor contents and slots, active editor, frame plans, caret and selection. Include
both history directions, observed artwork, detached artwork, identity and fragment
floors, current page, browse state, viewport, selection mode, saved pages and both
unsaved flags. No provisional identity may be installed or committed identity reused.

Check pagination inputs and errors, reference destinations, headings, fields, thumbnails
and previews. Restore them or invalidate and rebuild to the same verified answers.
Keep the prior layout diagnostic separate from the new refusal. An old failure must
never suppress a deliberate retry with identical inputs. Missing content is never empty.

## D. What belongs to a page command

The current [capture path](../../desktop/src/book/art.rs#L77) can put changes to
additional pages into the same artwork entry as the page sequence. The code calls
these additional pages *peers*. [Library propagation](../../desktop/src/book/library.rs#L72)
can update them. Checking that they exist at replay is insufficient to prove which
command caused them.

Construct or explicitly identify the entry made for this attempt. Verify the entire
before/after difference against the checkpoint, including every peer and each expected
generated effect. Never attach growth to whichever step happens to be last.
Validate before a live push clears Redo, or restore both stacks completely on failure.
Require a fresh entry for each effective action, including a sequence-only Move or
Delete. No match, an older match, duplicate peer, missing effect, unexpected change
or mixed action type must fail before acceptance. Apply these admission rules to
new commands. Preserve valid legacy history and its existing replay checks.

| Action | Permitted authored effects and exclusions |
|---|---|
| Add | One new manual page at the checked insertion, as defined below, its own frames, stories, numbering and mapping, and the exact sequence change. Zero additional artwork peers. On the existing sequence sheet only its sequence may change. |
| Duplicate | A new independent page and mapped copies of applicable objects, stories, anchors, inline links, fields and shared references. Source unchanged. The only allowed artwork peer is the new page itself when its observed baseline omits shared references. Require exactly the remapped references in that case, otherwise no peer. Verify every difference against the prepared copy. |
| Move | Validate both ends and direction against the applicable order rule below. The manual sequence can gain an existing automatic slot. No new physical page, new native ownership, artwork, technical insert or frame edits belong to Move. |
| Delete | Remove only the authorised target from the manual sequence or record removal of the generated target under existing rules. Preserve restorable content and relationships. No unrelated artwork edit. Verify any replacement continuation separately. |

### Order rules for this repair

- **Add and Duplicate.** Check the new slot, page ID and [native predecessor](../../desktop/src/book/native/ownership.rs#L34)
  (the selected source page in its Docket). Independently check the complete
  before/after manual sequence, including an initially absent legacy sequence.
  [Insertion](../../desktop/src/book/pages.rs#L165) counts manual entries through
  the source in the prior displayed order. [Display order](../../desktop/src/book/overflow.rs#L251)
  then places visible automatic contents siblings after their parent, in slot order.
  Example with unchanged contents: manual [P, Q], display [P, A, B, Q], A and B
  automatic under P. From A, insert N. Native N follows A, manual becomes [P, N, Q],
  display becomes [P, A, B, N, Q]. Undo restores each original order. Use this
  example for both operations. Do not redesign the placement convention here.
- **Move.** If both slots are manual, remove the source and insert it immediately
  before or after the target as requested. Otherwise remove the source from the
  candidate manual list if present and count remaining manual entries in the old
  displayed prefix ending before or through the target. Insert the existing source
  at that index. This can make an automatic page explicit. Rebuild display order
  with the remaining automatic siblings. Verify one native move only for an eligible
  same-Docket, non-automatic pair whose native positions change. For automatic ends,
  different Dockets or an unchanged native position, verify only the sequence change
  and its derived effects. Equal final and initial manual lists mean no page step.
  Check existing [movement validation](../../desktop/src/book/art/movement.rs#L35).
- **Delete.** Use the surviving page at the deleted page's old displayed rank, clamped
  to the new last page, as the normal destination. Check the removed list separately
  from generated replacements. Never treat a replacement as the original target.

Any automatic contents effect must be attributable to
this request, reversible or reproducible under existing replay, and accounted for
separately from artwork peers. Refuse if this cannot be demonstrated. Do not attach a
second page generated by earlier typing to the manual command.

## E. Outcomes visible to the publisher

| Observed state | Suggested message or action | Retry rule |
|---|---|---|
| Previous work still pending | “Your edit needs attention. No page was added.” | Resolve the earlier edit first. |
| Target changed | “The page order changed. Choose the insertion point again.” | Confirm a fresh request. |
| Refused or cancelled before acceptance | Explain the failure and which earlier work remains. | Prepare again from current state. |
| No change | Keep the view and Redo. | No retry needed. |
| Accepted and displayed | Name the action and destination. Enter Select as today. | Another Add is intentional new work. |
| Accepted, visit failed | “Page added. We couldn't display it.” Offer **Visit page again**, **Stay here** and, only when safe below, **Undo page addition**. | Resolve the accepted identity against the current publication. If stale, explain and stop. Never reissue Add. |
| Write failed after acceptance | “Your page is in the open publication. Saving needs attention.” | Check storage, then retry only saving when safe. |

A dedicated **Undo page addition** after failed navigation is safe only while the exact
accepted group remains verifiable and reversible at the top of the relevant history.
Compare the retained session result and the complete entry by value, including peers, identities
and current dependencies. Hide or refuse it otherwise. No silent alternate Undo.
Invalidate the offer on any intervening history change. Retry navigation
requires the same accepted page and live order basis, otherwise ask for a fresh
selection. A retry with no outstanding visit does nothing. Do not add a new
persistent record for retry. After reopening, use ordinary verified
history. Failed or stale Undo/Redo must preserve both directions and the document,
including when a frame cannot be shown during replay.

## F. Acceptance cases

These are specifications for future tests. Use the source revision above as the
baseline. Reproduce each suspected failure before claiming a fix. Where baseline
already passes, retain that protection and verify a deliberately wrong outcome can be
detected in an isolated test. Use deterministic failure injection where needed.
Do not claim that the possible failure occurred in normal use without evidence.

Use a saved legacy magazine with an implicit first sequence and a saved issue with
explicit order, at least two Dockets, a linked story, contents capable of growing,
shared artwork, an independent photograph and an available Redo. Start clean and
repeat relevant cases with pending edits. Use fresh copies. Arrange independent work
before the checkpoint and, separately, inject an unrelated change during staging.

**Common assertions for every case.** Capture the before state, the post-input
checkpoint, result of the first attempt and result after retry. A refusal preserves
the checkpoint and Redo, except for a reported diagnostic or newer independently
accepted work. A successful retry produces exactly the effects of a clean single
attempt. An accepted action changes history once, stays unsaved until confirmed,
and survives save, close and reopen. Exercise Undo and Redo both live and across
reopen, including a save while undone. Compare the state in C, allowing existing
spent identity floors, verified archive retention and derived cache rebuilding.
Do not equate Undo with reusing numbers. A view-only retry creates no history.
Record actual evidence per variant and name any check that could not be run.

| ID | Arrange and exercise | Required result in addition to common assertions |
|---|---|---|
| R1.01 | Add after a normal page starting in Text, then separately in Select. Repeat from A in the automatic sibling example in D. | Both starting modes end in Select. Check all three orders in D. Immediate Ctrl+Z removes that Add only. Redo restores the same identity and positions. |
| R1.02 | Type a paragraph and immediately Add. | Text is accepted first. Undo Add keeps the paragraph. A failed first synchronisation leaves input recoverable and no manual page. |
| R1.03 | Type enough to generate a linked continuation. Exercise both visible sources below. | Attribute the continuation to typing. Only the manual page disappears on page Undo. Keep the story linked and verify both page orders below. |
| R1.04 | Move, replace or hide the captured target during reflow. Separately change deletion eligibility or a Move endpoint after initial checks. | Refuse the stale request, preserve typing, never act on the new occupant. Test changed basis again immediately before installation. |
| R1.05 | Attempt each operation during an artwork gesture, drag or frame resize. | Refuse before settling input or changing the gesture. Finish or cancel, then try the command normally. |
| R1.06 | Fail preparation of the second story editor and separately its initial snapshot. | No new story, editor, frame, link or slot remains. Retry prepares each once. |
| R1.07 | Fail after allocation, sequence write and order rebuild separately. | No orphan row, observation, archive entry, preview or consumed committed ID. |
| R1.08 | Trigger structural failure after an append, after altering an existing candidate page and in the last synchronisation, separately. Also exercise each warning variant below. | Each structural fault restores the checkpoint even if order reset reports success. Retain diagnostics and allow retry with identical inputs. For warnings use the exact verdicts below. |
| R1.09 | Fail the second synchronisation after growth, starting clean and with earlier typing. | No half-applied page or false clean status. Earlier work and its history survive. |
| R1.10 | Fail history creation, growth lookup after a staged push, then final attachment separately. | Both stacks and their order survive, including an available Redo. No accepted action is missing its inverse. |
| R1.11 | On another page adjust a photo, then repeat with a shared picture that updates other pages. Add and undo the Add. | All earlier artwork changes and their own history survive, including after reopening. |
| R1.12 | Inject an extra artwork peer during the same capture as Add. Separately alter art on the sequence sheet and inject a duplicate peer. | Reject the entire proposed Add, even if the resulting page order looks correct. |
| R1.13 | Start with an empty stack or unrelated latest entry. Suppress capture, supply an old matching entry or wrong owner, slot or predecessor. | A real new step succeeds. Each missing, stale or mismatched step refuses without modifying any prior entry. |
| R1.14 | From Text and Select separately, fail Add's visit after acceptance, including after the view starts changing. Choose Stay here. | Report successful Add and failed visit. Previous page remains usable in Select. With no intervening edit, immediate Ctrl+Z removes just that Add. Repeat using the guarded Undo offer. |
| R1.15 | From both modes, fail the visit, then retry twice. Separately move, delete or undo the target before retry, and test an intervening history change. | Successful retry ends in Select at the added page. Second retry does nothing. Immediate Ctrl+Z with no intervening change reverses just Add. Changed order or missing target refuses retry. Intervening history invalidates the special Undo offer. Fresh Add still works. |
| R1.16 | Undo while the added page is visible. Separately switch to Text, change text without page growth, undo it and return to Select. | First case shows the surviving page at the former rank, clamped to the last page. Second case undoes text first, then Select Undo removes just Add. Require exact restoration by Redo. See R1.25 for changed order. |
| R1.17 | Save after Add, reopen, Undo, save while undone, reopen and Redo. Force a replay refusal separately. | Same restored identity, Docket, links, content and order. A refusal moves neither history cursor. |
| R1.18 | Fail backup creation, then separately simulate an uncertain write after acceptance. | Backup failure leaves the old file intact and work unsaved. For uncertain writes test both outcomes. If verification finds the old revision, keep the change unsaved and retry only storage. If it finds the complete intended revision and history, confirm it without rewriting. If still uncertain, keep work unsaved and pause for recovery. Reopen the verified new file with exactly one Add and matching history. |
| R1.19 | First Add with no explicit legacy sequence on the eight original pages (slots 0 through 7). | Start from the supported implicit order. Undo, Redo and reopen preserve the original order semantics. |
| R1.20 | Duplicate linked text and artwork, with and without shared references. Separately duplicate A in D. Inject mismatched remapping, unexpected peer and copy failure. | Independent copy with exactly the authorised shared references. Source unchanged. For A verify native, manual and displayed orders in D. Each injected fault leaves nothing installed. |
| R1.21 | Exercise each native and legacy Move and Delete variant below. | Require exactly the specified sequence, documented ownership effects, reversible group and surviving focus. No unrelated peers. |
| R1.22 | Make a valid Move whose final order already matches. Repeat with Redo pending. | Mode and view remain unchanged. No page history, identity allocation, change to saved status or loss of Redo from the no-op. |
| R1.23 | Exercise the follow-up visit after a manual page action with prior typing and shared artwork. Also record the independent navigation routes below. | Required for Repair 1: prior work applied once to original targets, no extra edit from the follow-up visit. Compare independent routes with baseline. |
| R1.24 | Repeat visits without pending input, including the manual command's visit and its explicit retry. | Moving the view alone adds no publication change, Undo entry, Redo loss or unsaved flag. Apply the independent-route rule below. |
| R1.25 | Run the verified later story growth and the conflicting order variants below. Separately fail order rebuild, frame preparation or final sync during page Undo and Redo. | Check the exact projected order both ways. Each injected failure leaves both stacks and the publication unchanged. |
| R1.26 | Fail target editor lookup, final frame display, and synchronisation associated with a visit separately. Include same-story, different-story and browse-only pages. | No exchanged or duplicated editor on failed preparation. Preserve prior usable focus and selection or the prepared surviving fallback. Retry only the outstanding stage. |

### Required variants and comparisons

- **R1.03.** Use a story on H with no automatic contents siblings. The
  [linked continuation](../../desktop/src/book/native/gestures.rs#L220) L enters
  the manual order, unlike the automatic contents siblings in D. Use the following
  placement rule confirmed by John for this repair. If H is captured and remains visible
  at the same rank when typing settles to [H, L], Add from H gives [H, N, L].
  The blank page N is outside the story. Text flows directly from H to L.
  Separately, after L is published and visible, capture L and Add from L.
  Require [H, L, N]. In each case verify native, manual and displayed orders
  for this single-Docket fixture, unchanged text and frame links, Undo to [H, L]
  and Redo to the specified order. If focus switches from H to L between capture
  and the checkpoint, use R1.04 instead. Never silently move the insertion.
- **R1.08.** First trigger a new failure to settle in the initial rebuild and
  separately during final sync. Refuse both. Start with a verified standing layout
  warning and D's visible [P, A, B, Q] with manual [P, Q]. Add N from A with
  the same proven warning. Require manual [P, N, Q] and display [P, A, B, N, Q].
  Accept once and retain the warning. Compare with a baseline run. Inject loss
  or reordering of A or B despite an identical warning and require refusal with
  [P, A, B, Q] intact. If the prior warning clears, accept and clear it. A changed
  affected target, structural failure or unverified match refuses. The checkpoint
  keeps its own diagnostic and the attempted operation reports its refusal separately.
- **R1.08 with R1.20 and R1.21.** Run the standing-warning checks separately for
  a contents entry with zero fit and for exhausted settling passes. For each
  warning use fresh copies with the same [P, A, B, Q] display and [P, Q] manual
  order. Keep the warning independent of the target and verify its identity.
  Use controlled faults if needed. Include the Add above and these three actions.
  For each, accept once with the same warning and the stated orders. Then inject
  loss of A and separately B, or an unauthorised change of position. Refuse each
  faulty attempt, restoring the checkpoint including [P, A, B, Q], [P, Q], the
  warning and both history directions. Check a clean retry for each action.
  - Duplicate A. Expect manual [P, N, Q] and display [P, A, B, N, Q].
    Use a single-frame continuation body. Verify on the baseline and after repair
    that [copying](../../desktop/src/book/pages.rs#L200) takes a snapshot and
    [copy_role](../../desktop/src/book/navigation.rs#L306) drops the continuation
    role. N is a manual page with independent text. It creates no contents chain.
    Use this fixture in R1.20 without warnings too. Preserve the existing
    [fragment fitting](../../desktop/src/book/pages.rs#L341) policy for linked
    frames. Its internal overflow check cannot classify a pagination outcome in C5.
  - Move A after Q. Expect manual [P, Q, A] and display [P, B, Q, A].
    A's deliberate move is required. Losing either A or B is a failure.
  - Delete Q, an unprotected page with no dependants. Expect manual [P],
    display [P, A, B], only Q removed and focus on B.
- **R1.21 Move.** From native and manual [P, Q, R] move R before P. Expect both
  [R, P, Q]. Undo and repeat in the other direction. Across Dockets require only
  the legacy sequence change. In D's automatic example, move A after Q. Expect
  manual [P, Q, A], display [P, B, Q, A]. Reset, then move Q before A. The manual
  list stays [P, Q], so require a no-op. Also use manual [P, Q, R], display
  [P, A, B, Q, R] and move R after A. Expect manual [P, R, Q], display
  [P, A, B, R, Q]. Keep A and B visible in these fixtures. For native [P, Q, R]
  with manual [P, R, Q] in one Docket, move Q after P. Expect manual [P, Q, R]
  with native order unchanged and one legacy history step. For each changed
  sequence-only route Undo must restore the original manual and displayed orders.
- **R1.21 Delete.** Delete first and last in a multi-page order separately, then a
  still-needed automatic page. Check D's surviving rank, one removal and a distinct
  replacement ID when contents still need that page. Fail the visit after deletion.
  Require a usable surviving view and a retry that never deletes again. Refuse the
  last manual page even with a visible automatic sibling. Also refuse a protected
  library source before any mutation.
- **R1.23–24.** Pages panel visits, Page Up/Down, Assets and automatic return when
  reflow hides the current page need baseline and after comparisons. Confirm the
  same input is applied once, and the intended item remains selected or a stale
  destination is reported. No new regression is allowed. Record pre-existing
  independent failures under the open navigation debt. They remain separate from
  the mandatory post-command visit tests. If correcting [Assets jump](../../desktop/src/book/assets.rs#L214)
  requires replacing its raw page slot and object index with durable identity,
  report that as separate work before widening C08.
- **R1.25.** Add N after Q in [P, Q]. Grow a later linked story after P to insert
  L. Undo that growth in Text to restore [P, Q, N], then Select Undo must give
  [P, Q]. Separately retain verified independent L and undo N from [P, L, Q, N].
  Expect [P, L, Q], then Redo restores [P, L, Q, N]. Use an independent host
  that leaves the native predecessor of N intact. In a separate trial introduce
  an unexplained order change with no eligible projection. Refuse page replay
  with the reason, preserving current state and both stacks.

## G. Order of work and exit evidence

1. Run the baseline cases before modifying behaviour. Extend existing [page exercises](../../desktop/src/book/regression/page_edits.rs),
   [ownership cases](../../desktop/src/book/regression/ownership.rs) and [save and retry cases](../../desktop/src/book/regression/publishing.rs)
   where applicable. Include real UI dispatch as well as isolated failure tests.
2. Prove Add from capture to the post-input checkpoint, private pagination, exact
   history entry and acceptance. Check all C13 and C17 failure paths before reuse.
3. Prove editor preparation and independent navigation retry, then page replay and
   storage retry. Check that other routes still finish pending input.
4. Apply the shared boundary to Duplicate, Move and Delete, with separate rules from D.
   Stop if a route needs a wider redesign. Report that route as incomplete.
5. Preserve old files, compare old and new supported results, run the relevant regression
   suites and project checks, and obtain independent review of the actual implementation.
   Attach per-case results, failures and remaining gaps before claiming completion.
   Planning review alone closes neither the repair nor the navigation debt.
