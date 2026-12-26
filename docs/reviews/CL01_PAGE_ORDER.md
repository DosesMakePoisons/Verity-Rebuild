# CL01 · Saved page order

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Search the decisions](../plans/book-magazine/index.html#BM13)

John authorised CL01 only. The stored order now lives in [page_order.rs](../../desktop/src/book/page_order.rs). This is a placement and readability change. The eight-slot legacy default, project creation, page geometry, display, editing, storage and the separate [history sequence](../../desktop/src/book/native/combined/sequence.rs) keep their previous behaviour.

## Who enforces what

| Rule | Enforcing function and permitted writes | Evidence |
|---|---|---|
| PUB-93 · C1 C7 C8 | validate checks one supplied sheet. A present sequence belongs to the first physical page by ID. Its manual list must be nonempty. Both lists share a range and uniqueness check. It reads only. | cl01_invalid_cover_sequences_share_one_exact_error and cl01_wrong_sheet_is_refused_beside_a_valid_first_page. Removing the removed-list check in an isolated copy caused the first case to fail while a valid control passed. |
| PUB-94 · C1 C4 C8 | initial validates the first sheet and returns its manual slots or the existing default when absent. It cannot detect a second sheet carrying a sequence. [Replay validation](../../desktop/src/book/native/evidence.rs) checks each sheet. | cl01_initial_absent_uses_default_and_present_uses_saved_pages, cl01_serialized_fields_are_pages_and_removed_on_the_cover and cl01_delete_and_move_survive_save_and_reopen. |
| PUB-95 · C1 C7 | move_manual changes a working sequence. A missing target can leave that candidate without its source. [Move preparation](../../desktop/src/book/pages/trial/command.rs) and [history verification](../../desktop/src/book/art/movement.rs) operate on local values. A failed candidate must be discarded. | cl01_manual_movement_keeps_removed_and_names_missing_ends and manual17_native_and_sequence_moves. The command's existing automatic-slot route stays separate. |
| PUB-91 · C1 C4 C7 | [Placement::checked_sequence](../../desktop/src/book/pages/target.rs) checks native, displayed and manual orders after typing. Both identity checks around capture remain in [page_action](../../desktop/src/book/pages.rs). | r1_04_late_manual_change_must_not_overwrite_the_new_sequence, r1_04_native_reorder_with_unchanged_display and r1_04_late_add_focus_change. The focus case alone cannot establish all comparisons. |

Previously the stored type and rules sat beside desktop page commands. The new file names only the issue, page, result type, serialization traits and an ordered set. Sibling callers now name page_order directly. Page submodules still receive Sequence from their parent. No forwarding API was added. The command module keeps the Book-dependent enabled query and private remove method. Keeping this second implementation block avoids widening deletion rights. Rust still permits Book code to write the fields. The move does not establish an exclusive writer for every page change.

See the [tests](../../desktop/src/book/regression/cl01.rs) and the register for callers. In the evidence folder, ownership.log and steps.txt distinguish order reads from writes by the page trial, reflow, inserts, artwork history, resize rescue and encoded replay. order-uses.txt includes lexical matches and tests. Structural comparisons cover visibility, fields, moved bodies, unchanged page submodules and the two live guards. Search cannot establish runtime authority on its own.

## Diagnosing a wrong first page

Delete slots 3 and 1, then move slot 5 before slot 0. Save and reopen. The first displayed page is now slot 5. Inspect the sequence on physical sheet 0. Expect manual slots 5, 0, 2, 4, 6, 7 and removed slots 3, 1. If those are right, compare initial with the order after reflow. If the order changed during an edit, inspect PUB-91 before accepting the request. The before and after test files had identical bytes. Independent decoding confirmed the lists and all eight physical sheets.

## Evidence and limits

The predecessor was the verified cleanup plan on top of BM03. All 1,354 starting paths, including uncommitted files, were archived under input digest `45059091b7704e559941136d4e07844e4e0353b36092d14879e19e9728de1c4f`. The historical comparison preceded edits. The initial isolated test writer could not read without a built guard. After building it, a fresh Claude wrote the six tests. Codex installed them, captured the passing baseline and ran verification. Claude Fable supplied the implementation in its own copy and as complete source and exact substitutions when its editor paused. Codex applied those substitutions and compared the result with the archived bodies.

The evidence folder is `../verity-rebuild-worktrees/cl-01/` from the project root. See steps.txt, commands.txt, before.zip, tests-first.zip, actual.diff, focused.diff, final.zip, final.txt, verify.log, binaries.log and pixels.log. The file map adds the implementation and test. The architecture and public item maps are unchanged. The existing searchable register now covers 397 paths, 86 decisions and 217 caller entries.

The first development selection passed 549 of 550. The new Save and reopen case stopped at the existing temporary-name confirmation guard. The copy later had a single link and matched both passing files byte for byte. The cause at confirmation time is unknown. This remains an observed storage risk. The guard and assertions are unchanged. All five direct repeats and the complete unchanged selection passed. See last-checked-selection.log, confirmation.log, observe.log, confirm-0 through confirm-4 and selection-repeat.log. Windows also reported incremental cache finalisation notes. Both strict lint runs completed without warnings.

The 13 focused cases passed before and after. The journal-enabled selection passed 613, ordinary release passed 862 and the independent editing tests passed 23. All 861 prior ordinary release test names remain, including five that passed separately. Ten compatibility probes passed against private copies. Browser and EPUB comparisons covered 13 successful publications and five expected refusals. Eight reopened page images and three earlier preview variants matched. Existing [compatibility limits](BM02_COMPATIBILITY.md) remain. Shipping SHA-256 was `208979edf5d017ae4b538f915eb6291ffb59686debe16f6dfd8ff8d77a2476a5` for the separately built and exercised binary. The installed application was untouched.

## Independent review

The fresh read-only Claude Fable reviewer inspected the focused diff, live code and selected logs. The complete request and reply are review01-request.txt and review01.json. The reviewer used the verification summary for suite totals and did not run commands or inspect the archives. Codex checked the archives and test identities and confirmed the artwork caller in validate_stack. The verdict begins as follows.

> **Verdict: APPROVE marking CL01 Done on final inputs SHA-256 `2acbd086271f9444547894f598690daba2a1419cda82bc48f1c6b86a573c0bae`, with one condition: I could not recompute that digest myself.**

Before marking Done, Codex independently hashed final.txt and recomputed all 1,635 reviewed entries with capture.py --verify. Both matched the approved digest. See verified-approval.log. The reviewed manifest includes the pre-close status and file map separately. The dated verdict and status bookkeeping are outside the product inputs. Retain the unexplained save refusal as a possible recurrence under load. No retries were added to the code.

~~~text
Slice: CL01
Final inputs SHA-256: 2acbd086271f9444547894f598690daba2a1419cda82bc48f1c6b86a573c0bae
Claude decision: Approved
~~~
