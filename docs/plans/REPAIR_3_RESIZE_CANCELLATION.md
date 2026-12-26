# Repair 3 — Make cancelling a text-frame resize reliable

**Planning draft 3 · Desktop source `48e8271` · C10 with narrow C09 and C17**

A publisher drags a frame smaller and sees text flow onto an extra page.
Escape should put the text, selection and pages back as they were. If the
original layout cannot yet be restored, the publisher must still be able
to cancel. A subsequent mouse release must never make that preview permanent.

Apply the [shared contract](REPAIRS_1_TO_3_SHARED_CONTRACT.md). The change covers
editor frame gestures and their linked-flow cancellation, including return to
the starting size. Keep successful geometry behaviour, proxy title scaling,
gap adjustment, object transforms, automatic page release policy, existing
format dimensions and file representation separate. Exercise shared callers
for regressions. This does not change which page size a new continuation uses.

## What the current code does

- [begin_transform and preview_resize](../../desktop/src/editor/resize.rs#L117)
  keep the original plan and selection. Each preview derives geometry from
  the original. For linked text, [FlowHost::preview](../../desktop/src/book/native/gestures.rs#L167)
  stages a proposed document and bindings before the editor adopts its hosts.
  The editor then applies slots, plan, selection and the changed flag.
- [finish_resize](../../desktop/src/editor/resize.rs#L221) clears tool state
  and takes the gesture before fallible restoration. [cancel_resize](../../desktop/src/book/native/gestures.rs#L282)
  takes the staged state before reconstructing and adopting original hosts.
  A failure here risks losing the means to try again. [adopt_hosts](../../crates/door/src/story/linked.rs#L84)
  checks identity before changing the binding and renews the stamp on success.
- [gesture_event](../../desktop/src/pointer.rs#L240) routes keyboard, pointer
  and window events. Some finishes call [sync_page](../../desktop/src/input.rs#L82).
  [input](../../desktop/src/input.rs#L170) can prepare a new flow before routing
  and publish afterwards. [publish_flow](../../desktop/src/book/native/gestures.rs#L220)
  already checks for an active frame. That check alone cannot protect a gesture
  after its saved state has been taken. Check the full input loop and the
  separate [window close route](../../desktop/src/main.rs#L251).

## Ownership and outcomes

The existing cancellation events, unchanged-finish route and changed geometry
record remain. Retaining an independent way back, blocking conflicting inputs
while recovery is pending and reporting the particular outstanding stage are
proposed safeguards.

1. **Start from a known basis.** Settle earlier input on its original targets
   before taking a resize snapshot. If this cannot be done, keep that input
   recoverable and do not start a new gesture. Confirm the story, Docket,
   selection, frame and viewed page still match. The editor owns the original
   plan, slots as used by the editor, selection in either direction and caret
   behaviour. Retain the original preferred horizontal position for vertical
   movement, even when different from the caret's current x. The flow host
   owns the source document, host identity, original slot mapping and the
   proposed growth or release. Keep the accepted view distinct from the
   selection endpoint. Keep unrelated editor state and histories intact.
   Before showing a linked trial, retain a usable accepted editor with its
   original bindings or an equally safe way to restore them without a second
   reconstruction or adoption. If this cannot be guaranteed, refuse to start.
   Limit this protection to the active session, without copying the issue.
2. **Preview.** Only the editor's trial may vary. Prepare and adopt one
   coherent result before exposing it. Failed measurement, projection or
   adoption leaves the last complete preview, including its staged growth,
   changed flag and selection. With no prior success retain the original.
   Never pair one plan with another proposal's pages. Keep reporting an invalid
   pointer position. Preserve release of the last valid preview under the
   current gesture rules. No trial page, change of revision, history entry,
   release decision, dirty transition or save may leak from preview.
3. **Choose the exit.** Escape, right button, focus loss, window resize and
   pointer leaving the window cancel. Enter or the appropriate left button
   event requests acceptance. Ordinary drag finishes on release and modal
   drag on press. If the last valid bounds equal the original, take the same
   restoration path as Cancel even after earlier growth. A repeated finish
   after completion has no publication effect. Keep proxy scaling on its own
   path and never apply it on Cancel.
4. **Restore as a unit.** Retain both sides until the original hosts, slots,
   plan, selection, preferred position and usable view agree. Prepare all
   fallible operations first or retain enough state for a safe retry. Preserve
   the existing editing session and history. If no linked proposal was staged,
   skip host reconstruction. A staged proposal with no new page can still have
   changed bindings. Discard temporary growth and release evidence only when
   restoration succeeds. Clear gesture, proxy, guides, lock and modal capture
   on completion. Return ordinary input to its previous mode. Preserve the
   original viewed page and selection even if the latter spans pages. Respect
   legitimate window dimensions, focus and pointer changes.
5. **If restoration fails, keep cancellation pending.** Report “The original
   frame could not be restored. Retry Cancel.” Keep a coherent visible preview
   or the restored original, identified as awaiting recovery. Retain the same
   gesture and original host evidence. Suppress further preview and acceptance.
   Escape or an explicit Retry Cancel attempts only restoration, including
   after focus returns. Consume trailing releases, Enter, movement and modifier
   updates without applying or rebuilding the trial. Repeated failure remains
   retryable. Allow repaint, focus handling and window sizing. Block editing,
   Undo, new gestures, navigation, Add, Apply, save, export and replacement or
   closure of the open publication while unsafe. Guard direct commands as well
   as input dispatch, including before flow replacement and any publication
   callback. Intercept [Close](../../desktop/src/book/saving.rs#L160) before it
   publishes. Keep the window open, with Retry Cancel and **Return to the
   original frame** explained as restoring the in-memory state including unsaved
   edits. Do not prompt to save or discard the preview. Returning must
   work even if reconstruction and adoption keep failing. Discard only the
   trial and resume the retained accepted editor without either failed call.
   Normal Save and Close then work, including the unsaved work prompt.
   Never reload the on-disk file as a substitute.

   If a newer accepted basis exists, never install a stale snapshot over it.
   Discard the private trial and resume the independently verified current
   editor with its newer work. If no such binding can be guaranteed, preserve
   all evidence, report the conflict and block closure of Repair 3 pending a
   separate reconciliation decision. Do not ship a state that traps unsaved work.
6. **Distinguish a completed restoration.** Once the original editor and hosts
   are usable, an independent redraw failure is a display retry. Do not resurrect
   a cancelled gesture. Do not report Cancelled until restoration is complete.
   A successful Cancel or unchanged finish spends no committed identity and
   changes neither history. The next Undo targets the prior real edit.
7. **Protect the changed release path.** On deliberate changed release use the
   [existing geometry record](../../desktop/src/editor/history.rs#L46) with
   the exact accepted plan change and linked growth. One editor step owns the
   resize. The book must apply it once with existing [release checks](../../desktop/src/book/native/gestures/measured.rs#L105).
   A recorded step whose publication fails is pending synchronisation. Keep
   it and its matching stage recoverable, mark unsaved work, prevent replacement
   by a fresh flow or unsafe save and retry only unfinished work. While pending,
   allow repaint, focus and window handling and an explicit Retry Sync. Refuse
   Undo, Redo, typing, IME, navigation, commands, Cancel, save, export and
   ordinary close before any state change. Keep the window open and show the
   outstanding resize and retry action. Preserve the recorded work across a
   second failure. A stale basis blocks automatic retry. A later view failure leaves a synchronised resize
   accepted. Never route either failure through Cancel or a second geometry
   record. These are integration checks on C17. If a wider recovery mechanism
   is required, report a blocking dependency separately before claiming closure.
   In particular a persistently failing recorded edit must not trap the user.
   If safe completion cannot be guaranteed within C17, a separate recovery
   decision preserving both the recorded edit and previous work blocks release.
   Never discard the recorded resize via the cancellation fallback.

## Acceptance cases

Start with a saved issue containing an automatically flowing linked story.
Use narrow and roomy versions that respectively add a third frame or make a
tail eligible for release. Include a protected tail. Make a prior text edit
and a separate available Redo. Repeat with clean and unsaved starting states,
forward and reversed selections and a caret. Use real pointer and keyboard
dispatch alongside direct editor tests. Record the [shared comparisons](REPAIRS_1_TO_3_SHARED_CONTRACT.md#state-comparison-used-by-every-case)
immediately before starting, during the last valid preview, at every failure
and after retry. For every restored case compare layout and frame mapping
against a fresh control with the same input, type the same next line in both
and compare again. In separate copies verify immediate Undo and preserved
Redo. Save and reopen after recovery and confirm no trial is present.

| ID | Arrange and exercise | Required result |
|---|---|---|
| R3.01 | Shrink to require a third frame. Cancel with Escape and separately with the right button. | Observable preview growth only. Restore the two original frames, bindings, slots, selection and page. Later mouse release does nothing. |
| R3.02 | Repeat with focus loss, window resize and pointer leaving the window separately. Return focus. | Restore once on each route. Window and focus state reflect the event. No stale capture or unexpected acceptance on return. |
| R3.03 | Grow a temporary page, drag back to original bounds and release. Repeat with Enter and modal press. Also finish without moving. | All take the cancellation result. No geometry entry, dirty change, provisional growth or loss of Redo. |
| R3.04 | Fail original host reconstruction on Cancel. Repeat with original host adoption failure. Fail twice then retry with Escape. | Preserve the two recovery records and a coherent view after each failure. Report pending cancellation. Third attempt restores the original exactly once. |
| R3.05 | Repeat R3.04 for unchanged finish, focus loss, cursor exit and window resize. Exercise both failure points independently. | No false completion. Process window changes safely. Explicit Retry Cancel after focus returns restores the original. Duplicate Retry after success is harmless. |
| R3.06 | During failed cancellation try trailing release, Enter, modal press, pointer motion, modifiers, IME, typing, new drag, Undo, Redo, page change, Add, Apply, save, export and ordinary close separately. | None replaces the trial, publishes it, changes history or writes the preview. Close keeps the window open with both recovery choices and no save prompt. View can repaint. Recovery remains available. Run through input and direct routes where applicable. |
| R3.07 | No staged proposal, then separately a successful linked preview with changed slots or bindings but zero page growth. | First path skips reconstruction even with its failure hook armed. Second restores the original bindings and handles an injected adoption failure as R3.04. |
| R3.08 | Fail measurement, projection and preview adoption separately after one valid growing preview and again before any valid preview. | Retain the last complete result or original respectively. Cancel restores both. In separate runs release commits only the last valid changed preview, otherwise no edit. |
| R3.09 | Preview a shorter chain with eligible release and separately with a protected frame or photograph on the trailing page. Cancel each. | No accepted release, detached frame, lost artwork or change in page relationships. Preserve the existing protection decision. |
| R3.10 | Use selection endpoints on different pages, a viewed page distinct from the active endpoint and a preferred horizontal position different from the caret x. | Both selection directions and page are restored. The next vertical move matches the control, including after retry. |
| R3.11 | Release a changed valid preview by mouse, Enter and modal press separately. Include no growth, linked growth and permitted contraction. | One geometry step with exactly the accepted effects. Undo and Redo restore the corresponding bindings, text and selection live and after ordinary .v11 Save As, same-file journal save and Book::load, including a save while undone. Verify ordinary replay separately from the [combined rehearsal](../../desktop/src/book/regression/growth/release/interleaved.rs#L49). A release recommendation alone never deletes a page. |
| R3.12 | Fail publication after the geometry record, once before growth and once after growth has reached the book. Before retry, try Undo, Redo, typing, IME, navigation, Cancel, Add, Apply, save, export and close. Fail Retry Sync once. In a separate run make every sync attempt fail before growth and repeat after growth. Try Close and restart recovery in the open session. Separately fail follow-up display after synchronisation. | Block ordinary actions. John authorised explicit comparison and recovery alongside Retry Sync. Check both layouts and competing work independently before switching to a recovered copy. Window stays open. Keep one recoverable stage and one pending unsaved edit until synchronised. Repeated retry never duplicates growth or history. After synchronisation retry only display. Immediate Undo after recovery reverses just that resize. For permanent failure preserve prior work, the recorded step and matching stage. Close stays open. Record a blocked result and require a separate recovery decision if no verified way out preserves both edits. Never count indefinite retry as a pass. |
| R3.13 | Inject a changed story, Docket or slot mapping before adoption. Repeat with a stale pending editor commit. | Refuse stale restoration or replay. Preserve the newer publication, the unresolved input and recovery evidence. No automatic write, forced reload or success report. For cancellation resume a verified newer editor without the trial. A conflicting recorded edit remains pending for resolution and blocks completion if no safe path exists. Record any inability to resume safely as blocked, never as a pass. |
| R3.14 | Exercise ordinary unlinked frames, failed overlap, proxy title scaling, keyboard frame translation and gap-tool cancellation separately. | Preserve existing successful results and refusal rules. No linked host recovery on unrelated routes. Cancelled frame and proxy trials leave original content and history. |
| R3.15 | Fail prior input publication before starting. Separately start after an accepted paragraph has just grown a page. Cancel and retry redraw after an injected display failure. | First route keeps pending input and starts no gesture. Second keeps the paragraph and its page, clears the completed gesture once and adds no history on redraw. |
| R3.16 | Repeat growth and cancellation in Greedy, Balanced and Knuth–Plass composition modes, then begin another independent resize. | No leaking growth, release decision or stale host. Hot and fresh layouts agree. Only the deliberately accepted second gesture enters history. |
| R3.17 | Keep reconstruction or adoption failing permanently after earlier unsaved typing. Try Cancel twice and Close, then choose Return to the original frame. Separately fail preparation of that fallback before the drag. | Close leaves both recovery choices visible. Return bypasses both failures and restores the pre-drag editor, selection, unsaved text and histories. No new page. Verify the ordinary close prompt, Save and reopen with the text intact. If fallback preparation failed, no gesture began. |

## Exit evidence

Extend [direct resize cases](../../desktop/src/editor/resize/tests.rs),
[linked input](../../desktop/src/book/regression/linked_editing.rs#L57),
[incremental layout](../../desktop/src/book/regression/growth/incremental.rs#L91)
and [durable selections](../../desktop/src/book/regression/growth/release/durable.rs#L280).
Prove ordinary and failed cancellation first. Run changed-release comparisons and
the joint cases on the same desktop revision. Record any pre-existing failure
separately. A failure that loses work, permits a cancelled preview to escape or
prevents recovery blocks completion. A change to page dimensions, release policy
or history representation requires its own design review.
