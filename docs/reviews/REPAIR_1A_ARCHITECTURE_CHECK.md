# Repair 1A · Architecture check before continuing

**Subsequent direction.** The [third provisional decision](../plans/REPAIR_ARCHITECTURE.md#3-retire-book-as-the-general-publication-container) makes Book transitional. Follow the [updated destination map](../plans/BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) for the replacement of the earlier `book/acceptance.rs` suggestion. The original findings and test requirements still apply.

**Recommendation under the [two provisional decisions](../plans/REPAIR_ARCHITECTURE.md).** Make one small change of ownership, in two reviewable steps, before extending recovery. Keep the working protections from Repair 4. This is a source review and proposed order of work. No production change, test result or additional approval is implied.

Checked main at `48e8271` with the local changes recorded in the [first-sync manifest](REPAIR_1A_FIRST_SYNC_SOURCE_MANIFEST.txt). All 62 listed inputs matched. The [checkpoint](REPAIR_1A_FIRST_SYNC.md) describes the behaviour tested so far. The [reviewed Repair 1A plan](../plans/REPAIR_1A_PENDING_INPUT.md) remains the authority for behaviour and test order.

## Before extending recovery

### 1. Give commands facts they can check without a screen

[Publication and Save](../../desktop/src/book/saving.rs#L16), [Visit](../../desktop/src/book/scroll.rs#L333) and [Insert](../../desktop/src/book/insert/trial.rs#L11) use the presence of a [formatted message](../../desktop/src/book/pending.rs#L148) to block work. They do not parse the words, but removing the message would remove that check. The same file handles window input events, labels and a special case for Add. The [footer](../../desktop/src/book/workspace.rs#L165) reconstructs part of the combined warning.

- Keep draft evidence and retry checks in `pending.rs`. Distinguish ordinary unsubmitted typing, which a dependent action can finish, from a known failure, which blocks incidental retries. A changed target or unretrieved composition can still prevent deliberate retry. Keep private drafts and gestures separate.
- Keep ordinary preedit in the desktop bar. During refusal retain incoming uninserted strings only in the pending record, outside the draft. Translate [input method events](../../desktop/src/keyboard.rs#L10) into plain text updates at the desktop edge. Preserve preedit and committed text separately and acknowledge retrieval only after a successful copy. Keep the clipboard, shortcuts and controls in the desktop.
- Have the [page command](../../desktop/src/book/pages.rs#L116) supply whether manual Add started. Only a known refusal before that point supports “No page was added.” Let one presentation function combine that outcome with the edit and storage facts. Keep both warnings when a backup is incomplete.
- Replace message-based checks across all callers, including [workspace dispatch](../../desktop/src/book/workspace/actions.rs#L34). Retain the direct checks underneath the buttons. Preserve every existing route's retry permissions, including a checked fresh page request. A failed attempt never queues a second Add. During a recorded refusal the workspace dispatch check must deny by default. Its only exceptions are Page, Retry edit, Save, Save As and Open, each subject to its own checks. Keep Export blocked before its chooser. The [export dialog](../../desktop/src/book/dialogs.rs#L130) does not guard itself.

### 2. Give earlier edits one place to finish

Move the existing [settlement sequence](../../desktop/src/book/saving.rs#L33) and its ordinary and deliberate entry points together into a dedicated file such as `editing/acceptance.rs`. Book still coordinates accepted work in memory. Pass only the editor and publication facts each rule needs. Use the [complete order](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#sequence-to-preserve-in-1a3), including bookkeeping and comparison with the storage baseline. Preserve the fresh review result for callers that need it.

Let saving request completion and check the result before continuing. Keep storage confirmation separate. A successful retry can leave the publication unsaved. The file chooser and consent prompts can stay in their current desktop code while the underlying eligibility decision becomes callable without either.

Check every place that clears failed input. [Insertion rollback](../../desktop/src/book/insert/trial.rs#L48) clears it directly after restoring a failed trial. Entry already refuses a known failure. That line alone does not demonstrate lost text. Isolate any trial-only state through the owner and test a failure *inside* the trial before extending the record to cover accepted changes. Preserve earlier author work and both history directions. A broader insertion redesign belongs to Repair 2.

## What to retain from earlier repairs

| Work | Retain | Adjustment and timing |
|---|---|---|
| [4A](REPAIR_4A_BASELINE.md) and [Repair 1 baseline](REPAIR_1_BASELINE.md) | Reproduction evidence and named failures. | Keep as historical comparisons. |
| [4B.1](REPAIR_4B_1_ALPHA_IMPLEMENTATION.md) | [Whole-file installation](../../desktop/src/book/recovery.rs#L164), protected destinations and the Alpha free-name rule. | No prerequisite rewrite. Keep Windows file operations separate from choosing a name. Move user instructions out of storage errors when revisiting that path. |
| [4B.2](REPAIR_4B_2_ALPHA_IMPLEMENTATION.md) | [Record evidence](../../crates/record/src/publication_session/evidence.rs#L119), protection from open and [write reconciliation](../../desktop/src/book/journal.rs#L247). | Expose backup state to the presentation function in step 1. Leave the write protocol alone. Separate remaining storage wording and prompts when next touching those routes. |
| [4B.2a](REPAIR_4B_2A_IMPLEMENTATION_REVIEW.md) | [Private input check](../../desktop/src/book/saving.rs#L109) before file decisions and at direct entry, including [backup completion](../../desktop/src/book/journal.rs#L319). | Supply a reason such as unfinished Docket entry or drag to step 1. The desktop explains Apply and Escape. Preserve the guard order, separate consent and refusal before any chooser or write. |

## Tests and stopping point

1. Before moving code, preserve the [existing route checks](../../desktop/src/book/regression/page_baseline/pending/routes.rs) and add missing comparisons for failed insertion rollback and commands with no message displayed. Keep the old and new routes under the same assertions during the move.
2. Test the decision directly with plain facts and no App, window, event, clipboard or dialog. Cover private draft, ordinary typing, first refusal, changed binding, uncollected text, accepted unsaved work and verified clean work. Combine each applicable case with an interrupted backup. Verify that changing the words or shortcut cannot change permission. Separately test that desktop controls and direct calls agree, including zero storage attempts on refusal.
3. Compare against the checkpoint's 64 focused checks and the release suite including its five separately run tests. Compare the four known R1.04 failures by name. Investigate new differences before extending the behaviour.
4. Then continue 1A with the A03 and A04 interruption tests first. Today the first sync can clear the failure record before later steps succeed. Remembering partial acceptance, resuming only unfinished steps, replanning and A05b withdrawal are behaviour changes. Keep them separate from the moves. Preserve the [delivery condition](REPAIR_1A_PENDING_INPUT_REVIEW.md) and independent implementation review.

No new crate, wholesale Book rewrite, file-format change or history migration is needed for these two preparatory steps.
