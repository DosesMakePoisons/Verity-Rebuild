# E03b · Can the publisher recover both edits?

**Historical diagnosis.** The [TD73 repair and exit tests](REPAIR_1A_TD73_EXIT.md) supersede the stop recommendation and patch instructions below for the repaired tree. Use the archived pre-repair inputs to reproduce this investigation.

**Hold Repair 1A.2.** The [E03b stop condition](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#acceptance-tests-first) applies. The [Docket panel correction](REPAIR_1A_TD72_EXIT.md) stands. [TD73](../TECH_DEBT.md#unfinished-edits-during-text-recovery) tracks separate problems in the other controls. This investigation changes tests and documentation only.

## What the publisher would see

Imagine typing a paragraph, then moving the photograph that illustrates it. If Verity cannot accept the paragraph yet, it should keep the text, the proposed move and the original photograph available. In the menu test, Verity refused confirmation and discarded the move. The paragraph could still be retried. The ordinary control moved the same photograph successfully.

| Control | Observed when text was waiting | What needs to pass |
|---|---|---|
| Transform move | The [drag handler](../../desktop/src/book/transform/ui/events.rs#L65) removes the proposal before it knows whether the commit succeeded. Confirming a move from the right-click menu also dropped it. | Retain the proposal until success or explicit cancellation. Check both pointer and key confirmation. |
| Inspector width | With 510 in the field and an original width of 552, the Add press lost 510 during the forced failure. Retrying the paragraph left 552 and no field. [The field is taken before application](../../desktop/src/book/transform/ui/events.rs#L89). | Keep 552 until the publisher confirms the recovered 510. Retry of the paragraph alone must never replay Add. |
| Frame resize | [Release](../../desktop/src/pointer.rs#L287) advanced the editor revision from 0 to 1. F5 then refused the paragraph. | Keep the resize available without revising the editor until the earlier work can settle. |
| Line spacing | Release also advanced the editor revision from 0 to 1 and blocked Retry. Separately, choosing Line gap and height after refusal moved the caret from offset 7 to 11 before rejecting the command. | Check eligibility before [moving the caret](../../desktop/src/book/transform/context.rs#L340). Preserve the original selection and draft on refusal. |
| Artwork move | The [working photograph](../../desktop/src/book/interaction.rs#L142) finished at (88, 207) instead of (44, 231) in the pointer trial. The accepted document still matched the original. F5 refused. | Keep the placement and linked-caption changes together. Test cancellation and completion with the paragraph still recoverable. |
| Rotation | Apply failed and the dialog stayed open. Retry was blocked by the [private-input check](../../desktop/src/book/saving.rs#L116). Cancel allowed recovery but lost the proposed 15 degrees. | Explicit cancellation already permits recovery. Keeping the angle through Retry is a proposed stronger option for the publisher. |

A follow-up check of [editor history](../../desktop/src/editor/history.rs#L91) found one Undo step and no Redo steps after both the frame and spacing releases. For the frame, working geometry changed and paragraph data stayed the same. For spacing, paragraph data changed and geometry stayed the same. The exported Undo snapshot matched the serialized pre-gesture story in each case. This establishes a local history change despite the error. It does not prove that the publisher can run Undo through the blocked interface.

The three failed retries reported a changed target. The tests compared the accepted document before Retry and found it unchanged. They did not isolate every individual comparison within [check_retry](../../desktop/src/book/pending.rs#L225). Keep that identity check intact. The pending paragraph was retrievable as plain text in those trials. Copying cannot recover a complete editing session.

## How to read the evidence

- [Private control first](../../desktop/src/book/regression/page_baseline/pending/controls.rs). Each control had a successful ordinary Apply case. Releasing a captured drag over Add did not issue Add. A click outside the rotation dialog cancelled it. A normal click with the Inspector width active applied 510 and added one page. Releasing a drag over the button and clicking the button are different actions.
- [Earlier work still waiting](../../desktop/src/book/regression/page_baseline/pending/controls.rs#L92). The fixture staged text in a parked editor. Direct Add rejected frame, artwork and transform drags before publication. Those three direct probes then invoked publication separately. In another set a real pointer movement triggered the trailing publication in App input. A temporary missing page mapping forced the first refusal. These are direct-rule tests with staged work, including where the event handler itself is real. The separate width trial staged active text and withheld its last mapping only for the Add press. The width was lost during that press.
- [Refusal first](../../desktop/src/book/regression/page_baseline/pending/refusal_first.rs). An input-method commit received a forced first-sync error. All page mappings were restored before the next menu action. Rotate, Edit dimensions and Move horizontally opened. Line gap and height was refused. The same story stayed active and still accepted text, but the caret moved. These menu routes needed no manually staged parked text.
- [Explicit exits](../../desktop/src/book/regression/page_baseline/pending/controls.rs#L185). Pointer Cancel for rotation and right-button cancellation for the drags allowed recovery. For the number field F5 could accept the paragraph first, after which Escape cancelled the field. Cancel on resize and spacing ended the gesture even when the handler returned the pending warning. A logical key call is distinct from a physical key event captured by a modal dialog.

These are controlled failure tests. They establish consequences once the failure occurs. They do not estimate the frequency of the original failure, exercise hardware or prove every combination of simultaneous private states.

## Independent review

Claude Opus 5.5 reviewed the source and evidence read-only. Codex ran the tests. Claude approved the TD72 correction for development and approved the broader diagnostic evidence. The main review withheld permission to start 1A.2. A supplemental review approved the menu evidence and suggested proceeding conditionally with the failing checks retained. Claude's final ruling resolved that difference. **Diagnosis approved with corrections. Starting 1A.2 withheld.** The specific stop condition takes precedence over the general instruction to preserve reproductions.

Claude read the exact strict sources and log from the seven-failure run. The follow-up below is Codex verification of the requested corrections. Claude has not reviewed a production fix for TD73.

The final checks distinguish the optional rotation behaviour from the required exits, record the working editor and Undo history, verify text focus via `accepts_text` before checking the caret, and identify staged inputs explicitly. The earlier TD72 review also flagged overlapping menus, preedit and scroll routes as unproven. No release approval is implied.

## Recommended repair order

1. Retain the transform proposal and Inspector value through a refused commit. Check the right-click command route before it moves the caret or opens a competing edit.
2. Stop a release from advancing working revisions or relocating linked content during refusal. Keep an explicit cancellation path. Check before and after changes in the editor, working artwork, accepted document, history and disk.
3. Decide whether to add a way to keep an angle during Retry. The current explicit Cancel route is sufficient for the basic exit check. Verify the ordinary Apply and Cancel paths either way.
4. Compare ordinary and failed attempts for every control, including deferred confirmation, cancellation, Undo, Redo, Save and reopen. Repeat E03, E03b and independent implementation review before 1A.2. The broader E09 comparison still belongs to the extraction.

## Test record

The focused run passed 81 checks. The default-feature run passed 34 with overlap. Strict Clippy and formatting passed. These include diagnostic checks for preservation of the earlier story. The [separate acceptance patch](REPAIR_1A_E03B_EXIT.patch) asks whether the other work also survives. **Seven of nine checks failed** in that run, including five failed control exits, one caret change and the optional rotation proposal. The first six are repair findings. The rotation result alone does not block extraction. The two passing menu checks cover ordinary movement and text preservation. The patch was reversed after the run. No prior test was removed, disabled or marked as passing by changing a failure into a success.

Run the normal checks from the repository root.

~~~powershell
$env:CARGO_INCREMENTAL=0
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- editing::docket page_baseline::pending r1_02 journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal --nocapture
cargo test --locked --offline --manifest-path desktop/Cargo.toml -- editing::docket e03b_ book::regression::docket:: --nocapture --test-threads=1
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --all-targets --features journal-tests -- -D warnings
~~~

For the strict checks, use a copy containing the untracked test files as well as the rest of this working tree. The patch adds six tests and strengthens the menu assertion. Keep its nonzero result visible.

~~~powershell
git apply --check docs/reviews/REPAIR_1A_E03B_EXIT.patch
git apply docs/reviews/REPAIR_1A_E03B_EXIT.patch
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- page_baseline::pending::controls::exit_ pending::refusal_first --nocapture --test-threads=1
~~~

Local evidence is in the adjacent worktrees folder under `repair-1a-e03b-controls/`. It includes the verified source archive, before and after manifests, the exact `exit-final-*.rs` inputs, `exit-final.log`, the follow-up `history-*.rs` inputs, `history.log`, the three `history-*.log` verification runs and Claude's review records. The changed-input list over `48e8271` went from 67 to 69 paths. Its SHA-256 is `42acf48d4b742b4dd8d8b919911fcd5ba6cb03d7cb0a095cbc35b991ce737614`. Only the test module list and its two new test files changed under desktop and crates.
