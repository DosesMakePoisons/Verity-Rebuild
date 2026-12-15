# Document foundation fault planting

All 78 deliberate behavioral faults triggered their named assertions. All 254 controls passed before planting and after restoration. These included 88 fresh-process Record prototype opens. The planter restored each changed file before the next substitution.

| Rule | Planted behavior | Catching case |
| --- | --- | --- |
| Decisions 1/2, Idn 1/2 | Change the reserved base-style identity. | `allocation::idn1_raw_domain_and_whole_reservation` |
| Idn 1/8 | Reserve one identity for a two-row import. | `allocation::idn1_import_needs_two_ids_even_when_one_remains` |
| Idn 3/6, Gen 11, R3 | Rewind the spent ceiling when restoring an older identity. | `allocation::gen11_historical_ids_can_straddle_the_saved_ceiling` |
| Decision 8, Str 1/2, D1 | Protect the empty starting docket even when another peer exists. | `ordering::str2_str7_peer_order_survives_starting_docket_deletion_and_reopen` |
| Idn 4, Str 3/7, Gen 8/10 | Put a moved page back at its old list position. | `ordering::str2_str7_peer_order_survives_starting_docket_deletion_and_reopen` |
| Gen 9, Idn 7 | Choose the first target error before comparing its refusal precedence. | `formats::gen9_missing_page_outranks_wrong_kind_across_a_selection` |
| Decision 38, Gen 4 | Drop the copied definition from the variation's read dependencies. | `formats::decision9a_cross_docket_variation_undo_and_redo` |
| Fig 1, Gen 3 | Accept distinct asset identities with one fingerprint. | `replay::brk1_and_fig1_reopen_reports_every_distinct_fingerprint_pair` |
| Decisions 38/39, Gen 1/5, R9 | Remove a stale row whose identity fits but whose saved list differs. | `replay::gen5_each_bad_second_write_discards_an_earlier_creation` |
| Gen 5, R3 | Apply inverse writes in forward order. | `replay::gen5_all_four_shapes_in_both_directions` |
| Gen 6/12, E1 | Save rows in descending identity order. | `ordering::str1_creation_saves_every_given_value` |
| Gen 13 | Rebuild every unaffected row for one edit. | `ordering::gen13_retained_versions_share_unaffected_rows` |
| Brk 3, decision 39 | Reverse each wrong-kind pair regardless of its identities. | `replay::decision39_reports_all_final_relationships_in_brief_order` |
| Fmt 1/2, Str 1 | Accept zero type size in the required base formats. | `input_limits::style_format_ranges_apply_independently` |
| Obj 6/12 | Accept a docket name or asset label ending in a Unicode space. | `input_limits::unicode_names_and_optional_asset_labels` |
| Gen 2, Idn 7 | Allow an empty selection to hide a missing or wrong-kind format. | `allocation::idn7_named_targets_checked_before_empty_selection` |
| Decision 9a, D5 | Drop the shared format link for one page in the second docket. | `formats::decision9a_cross_docket_variation_undo_and_redo` |
| Fmt 2, Str 1 | Replace the author's base style name with a fixed name. | `ordering::str1_creation_saves_every_given_value` |
| D12, Str 1 | Discard the supplied project author on creation. | `ordering::str1_creation_saves_every_given_value` |
| Decision 9a, Idn 4 | Reuse the working identity when creating a variation. | `formats::decision9a_cross_docket_variation_undo_and_redo` |
| Ruling 1, Brk 1 | Compare docket names using just the first row at each identity. | `validation::ruling1_every_duplicate_row_participates_in_name_pairs_and_own_fact_checks` |
| Ruling 1, Brk 3 | Use the first target row to decide whether a link points to the wrong kind. | `validation::ruling1_mixed_link_target_omits_wrong_kind_but_keeps_its_duplicate_finding` |
| Ruling 1, Brk 4/5 | Treat possible membership in an alternative holder as definite. | `validation::ruling1_possible_holder_suppresses_unowned_and_uncertain_double_membership` |
| Ruling 1, Brk 11 | Report the wrong broken-state name for a non-base style without a basis. | `validation::ruling1_nonbase_style_without_basis_is_a_named_broken_state` |
| Ruling 2, Brk 1 | Expose an incorrect part on a final-state finding. | `replay::ruling5_fingerprint_collision_is_a_broken_result_and_earlier_mismatch_fails_first` |
| Ruling 2, Gen 5 | Attribute a failed remove to the project instead of the row being removed. | `replay::ruling2_first_failure_in_each_direction_discards_fitting_prefix_and_ceiling` |
| Ruling 4, Gen 9 | Name the last nonmember instead of the lowest nonmember in the selection. | `formats::ruling4_vary_reports_lowest_mismatch_for_detached_and_other_working_pages` |
| Ruling 4, Gen 2 | Skip width validation for an empty selection on a valid working format. | `formats::ruling4_empty_vary_checks_working_and_width_without_reserving_identity` |
| Ruling 4, Idn 1 | Reserve a new identity even when varying an empty selection. | `formats::ruling4_empty_vary_checks_working_and_width_without_reserving_identity` |
| Ruling 4, Gen 9 | Check membership ahead of supplied width on a nonempty selection. | `formats::ruling4_vary_missing_before_wrong_kind_before_capacity_before_width_before_membership` |
| Ruling 3, Gen 13 | Rebuild the complete existing page order when changing a docket's own facts. | `retained::gen13_rename_retains_shared_page_order_and_unchanged_row_addresses` |
| Ruling 3, Gen 13 | Materialize the entire page order after an insertion, retaining the unchanged row addresses. | `retained::gen13_insert_retains_untouched_page_order_and_unchanged_row_addresses` |
| Ruling 3, Gen 13 | Materialize the entire surviving order at the removal half of a move. | `retained::gen13_move_retains_untouched_page_order_and_unchanged_row_addresses` |
| Ruling 5, Gen 5 | Refuse a fitting own write when it changes the asset fingerprint. | `replay::ruling5_fitting_fingerprint_update_and_remove_recreate_are_document_local` |
| Ruling 5, Gen 5 | Ignore an asset's saved fingerprint when fitting its removal. | `replay::ruling5_fingerprint_collision_is_a_broken_result_and_earlier_mismatch_fails_first` |
| Ruling 7, Gen 8 | Name the moved item instead of the owner of the destination list. | `orders::ruling7_places_name_destination_owner_and_use_post_removal_bounds` |
| Ruling 8, Str 1 | Overwrite the title as a side effect of editing the author. | `project::ruling8_project_changes_write_only_the_selected_fact_and_reverse_exactly` |
| Ruling 8, Gen 5 | Preserve the current project own value during backwards replay of a project edit. | `project::ruling8_project_changes_write_only_the_selected_fact_and_reverse_exactly` |
| Ruling 8, Str 1 | Reject a valid language at exactly 35 characters. | `project::ruling8_plain_text_and_language_observe_scalar_limits_at_creation_and_edit` |
| Per-kind names | Omit style names from duplicate-name comparison while retaining docket findings. | `open_cases::every_pair_of_occurrences_contributes_even_at_a_shared_identity` |
| Per-kind names | Combine style and docket name groups so equal names on different kinds conflict. | `open_cases::exact_name_equality_is_scoped_to_the_kind` |
| Occurrence pairs | Discard repeat occurrences at the same style identity before forming duplicate-name tuples. | `open_cases::every_pair_of_occurrences_contributes_even_at_a_shared_identity` |
| Stored length | Classify a scalar-count violation as a forbidden name instead of out of range. | `open_cases::stored_name_lengths_count_scalars_and_preserve_independent_faults` |
| Independent findings | Return after the length violation and omit an independently forbidden character. | `open_cases::stored_name_lengths_count_scalars_and_preserve_independent_faults` |
| Unicode length | Measure the 200-scalar boundary in UTF-8 bytes. | `open_cases::stored_name_lengths_count_scalars_and_preserve_independent_faults` |
| Unsupported typed orders | Accept a nonempty typed page order at final replay. | `publication_cases::each_unsupported_order_is_a_final_state_error_in_either_direction` |
| Unsupported typed orders | Treat entries in a style order as page links and ownership edges. | `open_cases::unsupported_orders_cannot_supply_links_or_claim_an_orphan_page` |
| Independent findings | Skip independent original, working and page target checks on rows with a malformed order. | `open_cases::each_unsupported_order_preserves_its_independent_own_field_findings` |
| Made vacancy | Refuse making any identity occupied at the start of the group even after its fitting removal. | `replay_cases::vacancy_and_removed_rows_are_measured_at_each_write` |
| Made vacancy | Allow Made to overwrite an occupied identity when its earlier row has identical values. | `replay_cases::vacancy_and_removed_rows_are_measured_at_each_write` |
| Working original | Refuse a raw change to a working format’s original, including changes restored inside the group. | `binding_cases::working_association_can_change_repeatedly_within_one_group` |
| Working original | Enforce imported working history in Document at the group boundary and reject a valid detached final row. | `binding_cases::working_reference_can_detach_at_the_boundary_and_restore_in_another_group` |
| Kind 6 binding | Permit an Own write to rebind a read-only original’s asset under its existing identity. | `binding_cases::original_asset_rebinding_refuses_even_if_a_later_write_would_restore_it` |
| Kind 6 binding | Look up a removed original by asset identity when checking recreation of its reference. | `binding_cases::removing_and_remaking_an_original_preserves_its_binding_even_across_other_writes` |
| Kind 6 binding | Forget a removed original’s binding when an intervening, unrelated row is removed. | `binding_cases::removing_and_remaking_an_original_preserves_its_binding_even_across_other_writes` |
| Kind 6 visibility | Refuse a fitting visibility change to an original with its asset binding preserved. | `binding_cases::same_asset_original_recreation_can_change_only_its_visibility` |
| TRIAL-WORKING-ORIGINAL | Publish a detached verified working format by dropping all previously recorded associations. | `permanent-loss` |
| TRIAL-WORKING-ORIGINAL | Reject intermediate detachment before later writes in the same group restore the original. | `restore-in-same-group` |
| TRIAL-WORKING-ORIGINAL | Treat a live link to a different original as preserving the verified association. | `different-valid-original` |
| TRIAL-WORKING-ORIGINAL | Enforce only the first verified working identity when a document has several imports. | `other-working-loses-original` |
| TRIAL-WORKING-ORIGINAL | Require a working format born without an import to have an original. | `independent-first-checkpoint` |
| TRIAL-WORKING-ORIGINAL | Publish the candidate counter when a completed group fails its history check. | `atomic-loss-after-checkpoint` |
| TRIAL-WORKING-ORIGINAL | Allow a later group to repair the earlier unpublishable revision. | `restore-in-later-group` |
| TRIAL-WORKING-ORIGINAL | Discard remembered working bindings at a verified Redo boundary. | `loss-after-redo` |
| Entry 0 and independent findings | Allow every project row to supply both possible and definite docket membership. | `nonzero_project_supplies_neither_possible_nor_definite_memberships` |
| Entry 0 and independent findings | Let a nonzero project row mask an orphan by adding only possible membership. | `mixed_and_uniformly_wrong_duplicate_targets_on_a_stray_project_are_distinguished` |
| Entry 0 and independent findings | Skip real missing and wrong-kind link findings on a nonzero project row. | `nonzero_project_still_reports_all_certain_links_and_own_facts` |
| Entry 0 and independent findings | Suppress genuine own-field findings on an out-of-place project row. | `misplaced_project_still_checks_missing_and_wrong_kind_links_and_own_fields` |
| F1 stored-value finding | Misclassify the LimitPassed value cause when opening stored rows. | `stored_values_project_all_five_causes_through_open_and_replay` |
| F1 stored-value finding | Misclassify the CharacterNotAllowed value cause when opening stored rows. | `stored_values_project_all_five_causes_through_open_and_replay` |
| F1 stored-value finding | Misclassify the NameNotAllowed value cause when opening stored rows. | `stored_values_project_all_five_causes_through_open_and_replay` |
| F1 stored-value finding | Misclassify the SizeNotPositive value cause when opening stored rows. | `stored_values_project_all_five_causes_through_open_and_replay` |
| F1 stored-value finding | Misclassify the FormatOutOfRange value cause when opening stored rows. | `stored_values_project_all_five_causes_through_open_and_replay` |
| F1 author refusal | Return an incorrect LimitPassed command refusal or payload. | `author_refusals_project_all_five_causes_with_identity_or_named_limit` |
| F1 author refusal | Return an incorrect CharacterNotAllowed command refusal or payload. | `author_refusals_project_all_five_causes_with_identity_or_named_limit` |
| F1 author refusal | Return an incorrect NameNotAllowed command refusal or payload. | `author_refusals_project_all_five_causes_with_identity_or_named_limit` |
| F1 author refusal | Return an incorrect SizeNotPositive command refusal or payload. | `author_refusals_project_all_five_causes_with_identity_or_named_limit` |
| F1 author refusal | Return an incorrect FormatOutOfRange command refusal or payload. | `author_refusals_project_all_five_causes_with_identity_or_named_limit` |

Restoration matched all 24 candidate files and 87 compilation-support files.

## Duplicate groups and replay cost, 2026-12-15

| Rule | Planted fault | Test that caught it |
|---|---|---|
| Brk 7, 4.13 | Reverse the two-holder threshold in `duplicate_group`. | `replay_groups_all_holders_in_both_directions_and_keeps_the_input` |
| 39(d), P5 | Turn off local checks for docket list writes. | `replaying_one_page_edit_stays_cheap_as_the_docket_grows` |
| 39(d), P5 | Turn off local checks for made pages. | `replaying_one_page_edit_stays_cheap_as_the_docket_grows` |
| 39(d), P5 | Turn off local checks for removed pages. | `replaying_one_page_edit_stays_cheap_as_the_docket_grows` |
| 39(d), P5 | Invert the page link condition in `is_removable_page`. | `replaying_one_page_edit_stays_cheap_as_the_docket_grows` |

## Optional page lookups, 2026-12-15

| Rule | Planted fault | Test that caught it |
|---|---|---|
| Selected location | Accept a different page at the supplied position. | `selected_places_never_change_the_command` |
| Membership | Ignore list writes when refreshing dockets. | `membership_moves_between_dockets_and_size_only_edits_keep_the_right_lists` |
| Working links | Ignore a removed and remade page at the same place. | `a_replaced_page_can_change_its_link_without_changing_its_position` |
| Import history | Drop a hidden original or reverse paths within a docket. | `equal_variations_separate_live_users_from_import_history` |
| Structural sharing | Refresh every docket on a relink. | `equal_variations_separate_live_users_from_import_history` |
| Revision binding | Return the prior view after replay. | `imported_source_is_resolved_on_the_current_revision` |
