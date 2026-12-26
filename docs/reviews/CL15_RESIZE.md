# CL15 · Resizing a text frame and recovering conflicting layouts

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL15 only. Separate Claude Fable sessions wrote the tests and implementation. Codex traced the callers, added a missing import for the page identity, checked the changes and ran the comparisons. The [cancellation](REPAIR_21_RESIZE_CANCELLATION.md) and [recovery](REPAIR_22_RECOVERY.md) decisions still apply. Composition stays queued for CL16. Book and Magazine remain paused.

## D · A publisher chooses Before and the last name is taken

The publisher corrects a paragraph, makes its first frame smaller and another edit moves the same frame. Releasing the grip detects a conflict. F7 offers Before, Resized and Current. The publisher wants Before. A file named Current.v11 already occupies the destination.

The first point of failure is the last destination check. Before and Resized can already be complete and readable. The occupied file, original issue, selected frame, draft, pending recovery and current file association must survive. Choosing Before cannot authorise an early switch. Retry in an empty folder, reopen each copy independently and check the correction in all three. Before retains the two original frames, Resized has three, and Current keeps the competing movement.

Trace cl15_rescue_occupied_last_copy_adopts_nothing_until_retry and cl15_rescue_cancelled_folder_and_unknown_choice_keep_recovery in the [recovery controls](../../desktop/src/book/regression/growth/release/cancel/events/accept/rescue/cl15.rs). The latter also checks cancellation of the folder chooser and rejection of a name outside the comparison. See PUB-29 and PUB-149–151.

## How to trace a drag

[Resize](../../desktop/src/editor/resize.rs) used to mix starting a gesture, calculating the rectangle, previewing it and recording a change. It retains the original gesture, grip and cursor functions, committed snapshot and prepared rectangle operations. It went from 443 lines to 272. [Recovery](../../desktop/src/book/resize_recovery.rs) went from 107 lines to 65. It retains the F7 response and the change of session. The five new production files have distinct jobs.

| Responsibility | Enforcing code and allowed effects | What to check first |
|---|---|---|
| PUB-145 · Drag geometry | [geometry.rs](../../desktop/src/editor/resize/geometry.rs) reads the original gesture and uses mutable tools for snapping. It returns proposed frames and a change flag. | Compare the starting grip with the scaled delta, clamps and same-page overlap. Two movements to a position must match a single direct movement. |
| PUB-146 · Preview | [preview.rs](../../desktop/src/editor/resize/preview.rs) places the title, linked story or ordinary story. Only successful placement sets the change flag. | [Pointer preview](../../desktop/src/input.rs) captures the checkpoint. [Translate](../../desktop/src/editor/publication.rs) temporarily bypasses snapping. A refused overlap must leave the last valid preview usable. |
| PUB-28, PUB-147, PUB-148 · Completion | [finish.rs](../../desktop/src/editor/resize/finish.rs) delegates Cancel and unchanged releases to the existing [restoration](../../desktop/src/editor/resize/cancel.rs). A changed commit records geometry or title scaling. | [finish_layout](../../desktop/src/pointer.rs) checks the basis before finishing, then publishes an accepted frame and follows the selection. Also trace [window cancellation](../../desktop/src/input/frame.rs) and [retry](../../desktop/src/book/settlement.rs). A failed restoration must retain the gesture. |
| PUB-149, PUB-151, PUB-38, PUB-130 · Choice | [choice.rs](../../desktop/src/book/resize_recovery/choice.rs) reopens the [candidates](../../desktop/src/book/native/gestures/rescue.rs) in memory, requests a comparison, validates the name and asks for a folder. | The existing proof renderer and dialogs stay separate. Both cancelled choices return without asking storage to install anything. |
| PUB-29, PUB-150, PUB-05, PUB-35 · Copies | [copies.rs](../../desktop/src/book/resize_recovery/copies.rs) installs and reopens each file, compares the content fingerprint and file identity, and returns the selection and all file protections together. | Recovery holds those protections until the view, Book and editor are replaced. Inspect every candidate, even after the chosen file reopens. |

The [drag controls](../../desktop/src/editor/resize/tests/cl15.rs) check movement from the original grip, overlap after a valid preview, one-step Undo and Redo, Cancel with outstanding Redo, and release on returning to the origin. The old resize_reflow_cancel_commit_and_undo and resize22_rescue_competitor cases remain. The register links each decision to the named cases.

## Challenges and limits

The disposable checks disable overlap detection, record an unchanged release, accept a cancelled change, stop after saving the chosen layout or alter the unknown-choice diagnostic. Each must break its corresponding control while a neighbouring case passes. The compiler also refuses a direct call from the parent to the private overlap check.

Both recovery versions rejected both simulated mismatches and retained the original association, editor state, active recovery and file contents. All three saved copies reopened independently. The extra recovery probe changes the file identity or fingerprint reported after reopening Current in a disposable build. It tests how the session handles inconsistent evidence. It does not simulate a competing process modifying a live protected file. The recovery tests supply dialog replies and do not inspect the Windows comparison panel visually. Earlier verified copies can remain after a late refusal. The drag clamps, rendering conventions, publication, cancellation and storage protocols were preserved.

The first dependency copy stopped on an existing CL14 cache folder. The first library run had reused that cache. Both library profiles were rerun in the dedicated CL15 cache before the move. The reported comparisons use those fresh runs. The repeat check of all 1,938 approved CL14 entries matched the starting archive and evidence in prior-check.log. See steps.txt, initial-original-debug.log, initial-original-release.log, original-journal.log, moved-journal.log and evidence-probe.log.

## Results

All 59 focused cases and the 40 journal-enabled resize controls passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 607 development checks, 670 journal-enabled release checks, 919 ordinary release checks and five separately run timing checks. All 918 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. Only the source locations of preview_resize and finish_resize changed on the public item map.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL14, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-15 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build15.json, baseline1.log, moved.log, structural.log, challenge.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL14 predecessor matched all 1,938 approved inputs. The 1,400-file starting tree had SHA-256 907c9f7befec2ddc0713633abedc04faf8b9da8741567bbe5fc7ca962439b2a1. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 6a273c365708fb57f83048588fa8136448de18c6df722a37df3dfb2647ce2cf4.

## Independent review

The fresh read-only Claude Fable reviewer inspected the complete focused diff, all eleven Rust files, callers and supporting logs. Codex verified the generated files and the full manifest. The approval requires the same digest before and after closure. See review15-request.txt, review15.json, verified-approval.log and verified-close.log in the sibling evidence folder.

The reviewer noted that the most direct preview check is registered with the completion tests. For **PUB-146 and PUB-147** run [cl15_overlap_refusal_keeps_the_preview_and_commit_is_one_step](../../desktop/src/editor/resize/tests/cl15.rs). The first assertion after refusal checks the previous preview before commit. The release assertions check the single history entry. Codex confirmed in [editor.rs](../../desktop/src/editor.rs) that checks and resize_fault are both test-only modules. This accounts for the extra try_frame_height and move21 callers in the traces. The reviewer read the pending reply file before the CLI finished writing it. The final decision below comes from the completed reply.

Claude's verdict follows verbatim.

> **Verdict: APPROVE marking CL15 Done** on final inputs SHA-256 `3c0ec733300bdcf6eee8c265119a4b7580f8d25f3f7f817a313b6543f1ae0491` (final.txt), against the CL14 closed tree SHA-256 `907c9f7befec2ddc0713633abedc04faf8b9da8741567bbe5fc7ca962439b2a1`.

~~~text
Slice: CL15
Final inputs SHA-256: 3c0ec733300bdcf6eee8c265119a4b7580f8d25f3f7f817a313b6543f1ae0491
Claude decision: Approved
~~~
