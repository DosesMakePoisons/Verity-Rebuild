# Repair 08 · Shared save checks before 05

[Tracker](../plans/REPAIR_TRACKER.md) · [Shared checks](../plans/REPAIR_4_SAVING_AND_RECOVERY.md) · [4B.2a](REPAIR_4B_2A_IMPLEMENTATION_REVIEW.md) · [J11](../plans/REPAIR_4B_2_JOURNAL_RETRY.md)

This is the common desktop check for 05 on the local Windows checkout. It does not certify all of Repair 4, real operating system prompts, power failure, storage hardware or an untested filesystem. Keep the two earlier unconfirmed copies for 07.

## Observations

- [Eight new checks](../../desktop/src/book/regression/page_baseline/pending/controls/storage.rs) exercise the same synchronous Close decision and feedback as the registered window handler. The tests do not destroy a window. They drive the visible toolbar at its computed coordinates with cursor and mouse events. Ctrl+S enters the key handler. A rotation control takes the key first through the rotation handler. Dialog choices are scripted. No physical keyboard or desktop automation is claimed.
- Every protected refusal under `without_storage` also compares per-thread counters at the [primary and backup write sites](../../crates/record/src/publication_session/transfer.rs) and the [new-file write site](../../desktop/src/book/recovery.rs) with journal tests enabled. No write call reached these sites. The counters count attempts to call `write_all`, not OS flushes or individual disk sectors. A successful new file and Save on an edited issue exercised all three counters. The tests also check storage entry and dialog guards. The initial test setup nested prompt guards and removed a first host too early. The corrected fixture withholds the last host during first sync.
- First refusals covered Save, Save as, Open, Ctrl+S and window Close. The failed edit stayed available and F5 did not save. All three simulated interruption scopes refused before writing. Six private control families and Docket input have continuing coverage. Closing a clean publication during text selection, a thumbnail press or a workspace tab drag did not dispatch the drop or change the page. A drag of actual artwork, a frame, spacing or a transform, and an active rotation, refused Close. A pending Docket width stayed private. A click outside the rotation dialog can cancel the preview without saving. Cancel and cancelled replacement preserved prior typing. Save on Close was verified by reopening.
- Saving is synchronous. No delayed result can arrive through this desktop API. A new installation, including Save As, conversion and rescue, requires a free name without an existing backup sibling. Existing journals use the separate append path. A backup opening cannot use its original as a recovery destination.

## Coverage and exclusions

| Cases | Evidence on the desktop paths | Keep open |
|---|---|---|
| R4.01–02, J01, J11, F01 and F08 | Template installation, legacy conversion, append, pending and private input, Cancel, Close, Open, replacement and history are exercised by the new checks and the existing installation, journal, pending, Docket and persisted history suites. | Repeat refusals and consent against the real new records in 05. No OS shutdown simulation. Export is a separate command, blocked on known refusal in the dispatch tests. |
| R4.03–06, J02–10 and J13 | [Journal faults](../../desktop/src/book/regression/journal_retry/faults.rs) cover interrupted seed and extension, flush, readback, name, first byte, partial primary and length. Locked append, a second writer, changed length, foreign backup, later edits, optional state and recovery checks run alongside the Record suite. Earlier evidence remains in the [implementation review](REPAIR_4B_2_IMPLEMENTATION_REVIEW.md). | No new claim for every permission or replay failure, Windows alias, junction, unavailable utility or equal-length substitution. Retain the larger release matrix and the existing warning about unsupported volumes. |
| R4.10–12, J12, F02–07 and F13–14 | Existing fresh-name races, occupied targets, sibling arrival, legacy changes, redirected names, failed adoption and copy checks are rerun. See [4B.1 evidence](REPAIR_4B_1_ALPHA_IMPLEMENTATION.md). | Full platform matrix and the two unconfirmed copies remain open. No conditional replacement or delayed result path was enabled. |

The evidence directory is `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-05`. `tests-first.log` records three deliberately failing 05 tests against 04, excluded from the 08 selection. `more-red.log` expands this to six, including one with journal tests. `gate08.diff` includes those tests, counters and Close extraction. `common08.log` has 127 passes including all eight new cases. `record08.log` has 259 passes. The strict lints and default shipping build passed. The default release suite had 580 passes, four known R1.04 failures, five deliberate 05 failures and five ignored checks. `commands08.txt`, `verified08.log`, `gate08-manifest.txt` and `checksums08.txt` identify the runs, source and shipping exclusion checks. The green 08 selection cannot approve live acceptance.

## Individual outcomes

“Observed pass” refers to the named local checks. A gap leaves the listed extension unproved even where a narrower check passed. Short test names are searchable in `common08.log`, `record08.log` and `g08-checked-suite.log`. No claim is made about writes to unrelated workspace settings.

| ID | Result | Test and scope |
|---|---|---|
| R4.01 | Observed pass | `a_legacy_file_converts_only_under_a_new_name` and `gate08_toolbar_and_window_refuse_without_writes` cover first file, conversion and subsequent Save. |
| R4.02 | Observed pass | `gate08_first_refusal_on_each_file_route`, `gate08_active_controls_wait_for_release`, `gate08_close_and_open_wait_for_private_docket` and the two Close drag checks cover refusal, no writes and no accidental drop. |
| R4.03 | Gap | `empty`, `seed` and `finish_refuses_a_changed_prefix_or_a_failed_flush` passed. Denied creation across the full permissions matrix is unverified. |
| R4.04 | Gap | `locked_append_can_retry_once`, `name`, `first` and `partial` passed. The unavailable Windows link utility remains open. |
| R4.05 | Gap | `read`, `length` and `sync` distinguish completed, uncertain and blocked results. No independent coverage of every substitution. |
| R4.06 | Inapplicable for delayed delivery | Synchronous results. `earlier_save_is_checked_before_saving_newer_work` passed on the immediate path. |
| R4.10 | Observed pass | `recovery_keeps_good_backup_and_torn_primary` covers recovery copy protection locally. The Unix alias check did not run on Windows. |
| R4.11 | Observed pass | `changed_legacy_source_refuses_conversion` and `save_as_never_appends_even_if_the_chooser_returns_the_current_path`. Only fresh targets supported. |
| R4.12 | Gap | `refusal_keeps_the_original_until_every_step_is_verified` passed. Both earlier unconfirmed copies still need investigation under 07. |
| J01 | Observed pass | `locked_append_can_retry_once`, `unlocked_reader` and `conversion_requires_a_free_name_and_preserves_the_original` cover local saves and the unchanged path. |
| J02 | Observed pass | `locked_append_can_retry_once` uses a second process and verifies the predecessor and retry. |
| J03 | Gap | `foreign_backup_and_hard_links_cannot_redirect_an_edit` passed. Not every denied access or locked sibling was exercised. |
| J04 | Observed pass | `empty`, `seed`, `mirror_sync`, `mirror_read` and `no_completion_without_creation_evidence_in_this_opening` cover consent and mirror faults. |
| J05 | Gap | `name` and `foreign_backup_and_hard_links_cannot_redirect_an_edit` passed. Missing utility, U1 and platform aliases remain open. |
| J06 | Observed pass | `before`, `first`, `partial` and `sync` distinguish unchanged from partial or unfinished writes. |
| J07 | Gap | `read` and `length` verify complete bytes and visible feedback. No claim for every wrong-history and missing-part substitution. |
| J08 | Gap | `a_detected_length_change_stays_blocked_even_after_restoration` and `journal_name_is_protected_from_open_until_release` passed. Equal-length substitutions and all identity swaps remain unverified. |
| J09 | Gap | `earlier_save_is_checked_before_saving_newer_work` includes an inspection fault. Independent replay denial and caption fault combinations remain open. |
| J10 | Gap | `optional_only_failure_survives_publish_and_close` and `cancellation_and_failed_open_keep_the_live_redo` passed. Deliberate part removal is unverified. Delayed delivery does not apply. |
| J11 | Observed pass | `gate08_toolbar_and_window_refuse_without_writes`, `gate08_rotation_owns_mouse_and_key_before_file_dispatch`, `gate08_close_cancel_save_and_open_do_not_lose_earlier_work`, `gate08_dirty_thumbnail_close_saves_without_drop` and `e01b_open_output_and_search_cannot_bypass_dispatch`. Scope is the desktop handler, not OS shutdown. |
| J12 | Gap | `a_failed_copy_cannot_close_or_switch_the_issue` and `a_locked_temporary_name_cannot_report_a_finished_recovery` passed. Not all rescue and fault permutations were run. |
| J13 | Observed pass | Record tests, `persisted_desktop_history`, `native_reading` and `package_return_x14_native_copy_and_upgrade` passed on this run. Shipping isolation checked separately. Earlier unconfirmed copies remain in 07. |
| F01 | Observed pass | `conversion_requires_a_free_name_and_preserves_the_original` and `recovery_keeps_good_backup_and_torn_primary` verify fresh copies and later editing. |
| F02 | Observed pass | `a_file_arriving_at_the_link_is_kept_and_the_save_refused` and `one_session_wins_a_new_name_and_the_loser_retries_elsewhere` protect occupied names including identical bytes. |
| F03 | Observed pass | `two_editors` exercises competing processes. |
| F04 | Gap | `reserved_and_ambiguous_names_never_become_the_publication` passed. Unix alias coverage was unavailable. Full platform aliases remain open. |
| F05 | Observed pass | `changed_legacy_source_refuses_conversion`, `pinned_ancestor_cannot_be_moved_during_install` and `late_backup_blocks_adoption_and_keeps_the_original_pair` cover local races. |
| F06 | Gap | `refusal_keeps_the_original_until_every_step_is_verified` passed. External scanner and temporary-name reuse races remain unverified. |
| F07 | Observed pass | `process_exit_at_install` and `refusal_keeps_the_original_until_every_step_is_verified` cover process interruption and forced failure on this volume. |
| F08 | Observed pass | `a_failed_copy_cannot_close_or_switch_the_issue` and `gate08_close_cancel_save_and_open_do_not_lose_earlier_work` use scripted dialog choices. |
| F13 | Observed pass | `a_forced_fresh_save_never_lands_on_the_current_journal` confirms refusal under the fresh-name policy. Replacement unsupported. |
| F14 | Gap | `one_session_wins_a_new_name_and_the_loser_retries_elsewhere` and `an_occupied_name_refuses_and_keeps_the_dirty_issue_with_redo` passed. No asynchronous late confirmation exists. The full combined loser sequence remains open. |

## Independent review

Claude withheld on the first review. The recheck approved the bounded common checks subject to rerunning the feature lint before implementation. Both desktop and Record passed with the pinned 821 inputs, checked before and after. See `review08.json`, `recheck08.json`, `pinned08.log`, `pinnedrecord08.log` and `pinned.log`. The modified input hash was `e33fb9c9601c1574cbe30f9b6afc3e278488fa68ff7d53e0b1d8d7c80993ee9f` over 48e8271. The 14 gaps stay open. The dirty drag case checks for an active drag, without a positive drop control. 05 must repeat the refusal checks with actual records and the shared keyboard route.
