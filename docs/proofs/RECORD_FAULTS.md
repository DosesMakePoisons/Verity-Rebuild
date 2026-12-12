# Record alpha fault planting

All 26 deliberate faults failed at least one named check in a disposable copy. Restoring each
change made its checks pass again. The cases cover the native first file, the first title append
and read-only replay of ordinary Changes. The independent clients ran outside this workspace.
The Record tests in the workspace include the resulting regression cases.

## Review status on December 12, 2026

The combined candidate passed 285 workspace tests. Independent clients passed 33 title reads,
445 append cases and 62 follow-up checks. Two frozen cases retain different interpretations.

- The first-file suite scored 64/65. The reader verified record 3 through byte 1,694 but kept
  the Document at 2. It stopped applying edits at byte 1,337.
- The Change suite scored 250/251. A duplicate worked-from name fails Sea 5 field 9 and Fil 4.
  The reader retained record 2 and reported 400 unsound bytes. The frozen case expected a
  physical join followed by a semantic rejection.

Deep failed its 180-second budget at 663 seconds. Tests caught 438 mutations, the compiler
rejected 338 and none timed out. The budget and exclusions remain in force. Supplemental
Codex reviews led to repairs. A blinded Claude review of this build remains outstanding.

## Directed checks

Rule names refer to the [Record brief](../briefs/RECORD_BRIEF.md). R5 identifies the bounded
Change reader. Its admission checks cover physical spelling, metadata, identity freshness,
forward replay, preserved bindings and atomic publication, in that order.

| Rule | Fault | Catching case |
| --- | --- | --- |
| Opn 4 | Report a newer form as a layout error | `form-after-replay-stop` |
| Opn 4 layout | Report a newer layout as a form error | `layout-seven` |
| Ast 2 | Return a corrupt asset when the payload is nonempty | `asset-all-corrupt` |
| Snp 3 | Drop a valid positive snapshot time | `create-atlas` |
| Opn 5 | Ignore a wrong predecessor after record 2 | `wrong-predecessor` |
| Cop 2 | Reject the retained snapshot in a clean copy | `copy-retained` |
| Opn 4 | Forget version before project identification | `late_project_uses_earliest_matching_authenticated_version` |
| Opn 2 | Forget following record after a non-record | `non_records_end_ranges_but_allow_later_record_neighbors` |
| Snp 3 | Hide independent broken document facts | `native_counter_must_fit_the_file_before_document_validation` |
| Ast 2 | Accept changed payload bytes | `verified_asset_stream_detects_changes_after_lookup` |
| Ast 2 | Treat a short read as a complete asset block | `verified_asset_stream_detects_changes_after_lookup` |
| Add 2 | Check actor before the no-op | `noop-precedence` |
| Rec 8 | Reserve only 16 bytes | `timed-reserve-over` |
| Rec 8 | Omit the reachable undo snapshot | `undo-state-over` |
| Wri 7 | Compare to already changed length | `changed-size` |
| Wri 6 | Acknowledge before file finish | `rollback-finish-original` |
| Opn 1 | Allow a second writer to acquire the claim | `lock-before-noop` |
| R5 §1, §2 | Drop a known Page type when nonempty given metadata stops replay | `given-page`, `given-wrong-kind` |
| R5 report order, Ast 2 | Append a lazy asset finding after damage at a later byte | `corrupt-misfit` |
| R5 §4 | Reverse the saved writes | `made-list-own`, `made-own-new-row` |
| R5 §6 | Publish the fitting prefix of a failed group | `atomic-misfit`, `fresh-asset-rollback` |
| R5 §3 | Allow an identity equal to the spent ceiling | `spent-id-after-delete` |
| R5 §3 | Lower the ceiling on removal | `list-removed`, `retired-asset` |
| R5 §5 | Allow another fingerprint under an existing asset identity | `asset-rebound` |
| R5 §5 | Allow a working definition to lose or change its imported original | `original-detached`, `working-original-changed`, `split-rebinding` |
| R5 §5 | Allow a reference to change its imported asset | `original-rebound` |
