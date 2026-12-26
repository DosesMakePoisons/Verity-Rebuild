# CL23 · Three debugging routes on one build

Paths start at desktop/src/book unless specified. The [state table](state.tsv) describes lifetimes. The [assembly audit](assembly.md) records the legacy dependencies. Test names identify the checks to reproduce each symptom.

## 1 · Add fails after typing

**Downward.** The dock in `docks/sheets.rs` and search in `workspace/search/catalog.rs#resolve` both reach `workspace/actions.rs#execute`, which calls `pages.rs#page_action` (PUB-19). The order is fixed. `Request::capture` and `check` run first. `Book::retry_input` follows at line 32 (PUB-20). `Request::verify` runs at lines 36 and 40 (PUB-90). Then come `Placement::capture`, `checked_sequence` (PUB-91), `pages/trial.rs#try_page` (PUB-21), `pages/follow_up.rs#finish_page` (PUB-23) and `report_page` (PUB-102).

| Symptom | First divergence | Owner | Correct retry |
|---|---|---|---|
| Add refused and the words are kept | `retry_input` returns Err and `pending.rs#refuse_page_input` adds the Add note through `resume` or `failed_input` | `refusal.rs#check_retry` (PUB-16) | A fresh Add with the same pending work reaches `Decision::CheckRetry`, which retries only the earlier edit |
| Add refused after the focus moved | The second `verify` at line 40 | `pages/target.rs#verify` | Choose the target again |
| "No page change was made" | `Checkpoint::refuse` calls `restore` at `pages/trial.rs:67–81` | Checkpoint (PUB-113, 114) | Fresh Add. The typing stays accepted |
| "The page was added, but…" | `show_visit` fails and `Missed::capture` runs at `follow_up.rs:88` | `follow_up` (PUB-24, 118, 119) | Again, using the same request number. A fresh Add clears the offer at line 70 and adds another page |

**Upward.** `retry_input`, `try_page` and `finish_page` have one caller each, which is `page_action`. `Checkpoint` is also used by `try_replay`, whose callers are `art/replay.rs` and `art/insert_replay.rs` (PUB-115). `follow_up` is reached only from `execute`, after a follow-up choice.

**Authority.** `restore` is a writer of the `dirty`/`history_dirty` pair. It puts back the values it captured, so a refused Add cannot clear unsaved state.

**Observable checks**
- `cl03_add_after_typing_reports_update_by_dock_and_search`
- `e04_add_explanation_belongs_to_the_current_failure`
- `cl03_stale_search_add_keeps_typing_and_claims_nothing`
- `verify06_before_adoption_then_changed_focus_keeps_only_typing`
- `r1_04_late_add_focus_change`
- `cl07_add_faults_share_one_typing_checkpoint`
- `cl08_replaced_offer_refuses_the_old_number`
- `visit15_retry`
- `visit15_no_publication_on_follow_up`

## 2 · Save is partial

**Downward.** Save goes from `saving.rs#save` (line 54) through `write` and `write_mode` to `saving/store.rs#store` (PUB-34). For the same path with a journal, `store` calls `journal.rs#append_journal`. That function runs `confirm_previous`, then `claim_writer`, then Record `replace_checked` (PUB-69). On failure it runs `reconciliation.rs#failed` and then `after_refusal`. Close reaches `save` through `close` and `save_before_close`.

Record calls back into the desktop. The `Pins::check` closure is passed to `check_claim`, `replace_checked` and `Attempt::inspect`. Pinned identity and link count are decided only in `journal.rs#Pins::check`.

First distinguish a partial edit from an incomplete write. An approved outside length change preserves unrelated parts (PUB-68). A desktop Save supplies the complete inventory and can remove omitted parts (PUB-69). Compare cl12_outside_length_appends_its_own_parts_and_spares_every_other with cl12_desktop_save_replaces_the_exact_inventory_and_an_omitted_part_is_gone.

| Case | First divergence | Disk evidence | State and retry |
|---|---|---|---|
| Outside edit before Save | `claim_writer` at `journal.rs:193`. `open_magazine(path, disk_hash)` refuses the stale hash and `failed` freezes the attempt | Primary equals the outside revision and nothing is appended. The backup holds the earlier bytes | `Frozen`. Two Saves refused. Save As through the rescue prompt |
| Interrupted append or mirror | `replace_checked` at `journal.rs:219`. `failed` freezes it for the `Sync` and `MirrorSync` phases or for `InvalidData` | A partial primary can be shorter than the proposed generation. Sync failures do not establish which bytes landed | Inspect the attempt and both names. A frozen association requires rescue to another name |
| Earlier revision landed | `confirm_previous` at line 136 gets `Resolution::Saved`, but `matches_magazine` fails | Disk holds the older generation | `dirty` and `history_dirty` set true at lines 147–148. The same Save then appends the newer work |
| Fresh copy unadopted | `recovery/installation.rs#install` or `confirm` fails before `Storage::installed` | Another editor's file, or a copy of ours without confirmation | The old association is kept. Save to a free name (PUB-35, 136) |

**A copy exists but the old name is still in the title.** Trace `install` → `confirm` → `released` (PUB-35 and PUB-136). The linked copy has a witness handle. Windows can still report a temporary name even with one link. Confirm requires an actual missing name. It checks immediately, then at most six more times if the entry looks pending. It requests 63 ms of sleep in total at most. No write, link or installation is repeated. The destination must still have the staged identity, exactly one link and the same verified journal bytes. Folder and backup checks still precede adoption.

Trace a failed Save As back from the original association through `Storage::installed` to the refusal. A later disappearance does not adopt a previously refused copy. The five `cl23s_` tests in recovery/failures/delayed.rs use an extra reader for the real delay. They also check persistent delay, a reused name, a changed destination and an interrupted inspection. This does not establish what held the two original names open.

**Dirty against disk.** `dirty` describes the editor's work. `disk_hash` and `storage.length` describe the verified file. The verified-revision operation is `mark_saved` (PUB-37). Its five compiled callers are store, append_journal, after_refusal, confirm_previous and open_body. Checkpoints can also restore earlier flags. A flag value by itself cannot certify a disk revision.

A Rescue never reaches `check_original` (PUB-65), because `store.rs:22` passes `None`. This is a legacy exception. Keep it as it is.

**Upward**
- `store` is called by `write_mode` and `save`.
- `reconcile_save` is reached only from `finish_backup`, `after_refusal` and `confirm_previous`. CL13 recorded E0624 when another module called it.
- `install` is also called from `resize_recovery/copies.rs#install_set` for a recovery set. The test-only journal call does not add a third compiled application caller.

**Observable checks**
- `retry_to_a_new_file_with_a_partial_append` and the journal fault checks in the journal-enabled build
- `earlier_save_is_checked_before_saving_newer_work`
- `cl12_consent_binds_one_file_and_revision_and_a_stale_book_leaves_the_bytes`, which asserts `State::Frozen` and an unchanged primary
- `cl13_name_taken_at_install_keeps_the_association_until_a_fresh_retry`
- `cl13_interruption_after_link_leaves_the_copy_unadopted_until_a_fresh_retry`
- `cl13_changed_source_fingerprint_refuses_save_as_before_any_destination`

**Unverified**
- CL12 notes that no test breaks the stale-claim digest check on its own. The outside-edit row rests on its assertions alone.
- The `saved_pages` question from CL13 has no reproducer. `failed` keeps pages only in `Phase::Read`.

## 3 · Wrong folio

**Downward.** Field text comes from `fields.rs#standard_fields` and `resolve`, and the page routes are in `routes.rs`. Both read `native/combined/settlement/live.rs#live_table` (PUB-39). That function caches `reading_table` in the `destinations` `OnceCell`. `reading_table` asks `live/legacy.rs#reading_policy` (PUB-40) for `Reading::Magazine` or `Reading::Dockets` for `confirm_sequence`.

`reading_policy` compares the docket sequence and four pagination policy fields, read in `same_numbering`, against `cap.publication_base()`. This is the registered legacy inference. Keep it at that owner.

| Symptom | First divergence | Owner | Correct retry |
|---|---|---|---|
| Shows 1 where 41 is intended, or 41 where 1 is intended | The `reading_policy` result for this revision | `same_numbering` | None. Correct the docket policy |
| Old number after an edit | The `OnceCell` was not cleared | `discard_destinations`, `refresh_positions`, `invalidate_page_order` and the replay, withdrawal and link-insert clears | Find the invalidation that was missed. The cell does no revision comparison |
| Right number, wrong target | `route` or `destination_slot` returns a stored slot when a reading index was wanted, or the other way round | `routes.rs`, `threads/targets.rs#find_dest` (PUB-160–162) | Compare native identity before the label |

**Upward.**
- `page_route` is used by `page_side` and `fields/display.rs#field_target`.
- `destination_slot` is used by `navigation.rs#proof_link` and `threads.rs#jump_dest`.
- The ten compiled callers of `route` (PUB-160) are contents_fields, resolve, latest, field_dest, link_label, destination_slot, template, replacements, insert_link and inline_at. The replacements call is inside a closure.

**Compare the proposed and confirmed readings.** Start at `Version::confirm`. It checks the shortened revision's exact page order by native identity before `settled_output` measures it. The live table reads the manual order through slot identities. Both call `reading_policy` on the revision they measure. Studio's `confirm_sequence` delegates to `confirm_reading` with the live revision on both sides. Settlement passes the previous and proposed revisions separately. Inspect `reading_plan` for the continuous sequence or explicit section plan, then compare line endings. The command checks page breaks and discards the candidate table.

Production reaches this measurement through `Combined::capture`, record verification and replay. The full-document branch of `settled_output` is exercised by tests. The visible table uses `reading_table` directly. The shortened proposal goes through `Version::confirm`. After a within-section move of slot 4 past slot 6 a released continuation shifts the later reference from 8 to 7. Without the move it changes from 6 to 5. See the two `cl23n_` cases in growth/release/settlement.rs. A manual move of slot 5 across sections to the front leaves storage order different, so `gestures/adoption.rs#check_order` refuses growth before confirmation. Swapping proposal entries directly also fails the exact order check.

**Legacy example.** The original comparison measured 31 for the cover that showed 1. After slot 5 moved to the front, the first patch still measured 6 where the visible page showed 1. Reopening preserved the mismatch. The regression places “See page 6” at the end of a line and checks that an explicit 175 needs another line. It also checks the actual layout against the single-digit control.

- `cl23n_candidate_labels_follow_a_move_to_the_front`
- `cl23n_reopened_candidate_labels_follow_the_saved_order`
- `cl23n_inline_reference_at_a_wrap_boundary_measures_the_displayed_folio`

**Observable checks**
- `cl17_legacy_numbers_yield_to_an_explicit_policy_after_refresh` checks 1, then 41, then 1, with settled output at 41.
- `cl17_one_target_keeps_its_page_while_the_printed_number_changes`
- `cl17_identical_titles_keep_their_own_targets_when_pages_reorder`
- `cl17_a_missing_serial_shows_a_placeholder_and_refuses_the_jump`
- `cl17_a_stale_field_names_its_page_and_blocks_settled_output`
- `growth/release/destinations.rs`
- `cl22_png_proof_follows_moved_order_and_live_text_without_selection`

### Reproduce the folio comparison

Use a disposable copy of regression/fields_and_links/cl17.rs. Start from the same issue as cl17_legacy_numbers_yield_to_an_explicit_policy_after_refresh. Before changing the policy, compare by native page identity. Repeat after pages::Action::Move(5, 0, false).

The Rust probe in folio-probe.rs calls settled_output with eight passes. For every slot in order it resolves the candidate side by Target::Page and reads the live side with page_side. It prints the two labels and their visibility. Its passing result means the calls completed. It contains no assertion about agreement.

The separate audit.py check reads folio.log, verifies that each of the 16 step and slot combinations is distinct and checks the two reported numbers in each pair. All 16 pairs originally differed. The follow-up in cl-23-numbering/folio.py requires every pair to agree while preserving the original displayed numbers. The independent line-break check exercises layout. The comparison alone cannot establish an export difference.

## Limits

- This audit does not certify BM retirement or a custom format.
- CL22's exporter rollback is outside these routes.
- `destinations` has no revision comparison, and a missing link destination survives opening until it is used. Both are current behaviour, recorded without change.
