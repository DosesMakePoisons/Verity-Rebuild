# Lesson card: door card 6, tests and faults (L104, L105)

Date: 2026-12-05

Repository: C:\Users\John\Desktop\Projects\verity-design, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9.

## What I read

- Binding rules (SEER_RULES.md) and DOOR_LOOKBACKS.md (the three named sections).
- Earlier card LESSON_RECORD_M.md (L70, L71: the round-trip roster, P8-180, P8-583).
- Older system, tests: pubapp-doc/tests/history.rs (the roster, the debt list, the capture
  tests), pubapp-doc/src/persistence/tests.rs (the journal wire round trip),
  pubapp-doc/tests/saved_bytes.rs (header and the command-kind tests), pubapp-doc/tests/pins.rs
  (the command count test), pubapp-doc/tests/closure.rs (header and the hole list),
  pubapp-doc/tests/persistence.rs (the two-doors register test and its comment),
  pubapp-harness/src/tests.rs (named tests only), tools/browser_behaviour.mjs (header and
  test names), tools/archived_door_tests.txt (header and line count).
- Older system, code and notes: pubapp-harness/src/http/routing.rs (the refusal seam,
  arm_refusal), VERIFY.bat (the archived-steps notices), docs/PUBAPP_TWO_DOORS_INVENTORY.md
  (sections 1 and 2).
- Newer engine: verity-engine/tests/actions.rs (header, case lists, the direct-call tests),
  verity-journal/tests/journal.rs (the every-kind test), verity-journal/tests/seal_form.rs
  (the kind tests), verity-journal/tests/held_project.rs (header and names),
  verity-shell/src/native/new_engine.rs (one named test), commit messages fe283eb72,
  86b979a1a, 4390125f8.
- Ledger: PUBAPP_OPEN_FINDINGS.md rows named below; the saved ledger sweep output for status.

This card holds no old code.

Sources: [code] read from source; [test] read from a test; [note] read from a comment,
document, commit message or ledger row. Ledger status is given "as the sweep reports it": a
row listed by the sweep is open; a row not listed sits in the ledger's closed section.

Old words used once here:
- "door": the old notes' word for a way in. The "command door" is the checking a
  CommandService does before it carries out a command; the "restore door" is the reader that
  rebuilds a document from a saved checkpoint or journal.
- "route": one HTTP path the older system's server (pubapp-harness) answered.
- "wire": the written JSON form of a request or a record.
- "roster": the list of rows in history.rs, one per command (or per branch of one).
- "census": a test that counts a whole population and fails when a member is missing.
- "seam": a hook for tests only. "burst": an open typing group not yet written to disk.
- "currency": whether a request named the document state (revision) it was made against.

## L104: tests that ran one change two ways, and tests that walked every kind

### Older system (pubapp-*)

Two ways in, compared:
- HTTP route against a direct CommandService call, compared by result: not found. Looked at
  every test in pubapp-harness/src/tests.rs, src/tests/ and tests/ that builds its own
  CommandService (five places) and at the harness tests that read the state hash; none
  applies the same change by both paths and compares them [test].
- Preview against apply, over the wire: the_apply_preview_answers_what_the_apply_does_and_
  writes_nothing (pubapp-harness/src/tests.rs) sends one body to the template preview route
  and to the apply route; the measure is the state hash (the preview must leave it unmoved)
  and the preview's answer against what the apply did [test].
- Both previews against the apply, inside the core: both_previews_report_the_restore_doors_
  refusal (pubapp-doc/tests/closure.rs) [test; note: P8-576].
- Command door against restore door, by result: closure.rs says a command the command door
  accepts, on a document the restore door accepts, must give a document the restore door
  accepts. every_closure_hole_is_refused_at_the_command_door walks 7 named holes; each must
  be refused, with the state hash, the revision and the minted ids unmoved, and the package
  must still reopen after retention to the same state hash [test]. the_every_kind_corpus_is_
  closed runs the whole every-kind command list through the same gate [test].
- Command door against restore door, by register: a_refusal_added_to_one_door_is_registered_
  against_the_other (pubapp-doc/tests/persistence.rs) lists every restore-door refusal and the
  command refusal a person named as its counterpart. It checks by machine that the list
  matches source, that each named counterpart still exists, and that every command refusal is
  some entry's counterpart or is declared command-only. Its comment says nothing checks that
  the two mean the same rule [test; note]. The inventory counts 292 restore-door refusal sites
  in 30 modules [note: docs/PUBAPP_TWO_DOORS_INVENTORY.md section 2].
- Live document against reopened document: many pubapp-doc tests replay a journal or read a
  checkpoint and compare the state hash, e.g. a_list_naming_a_deleted_block_reaches_the_same_
  state_and_report_by_every_path (pubapp-doc/tests/persistence.rs) [test].
- Browser window against server: tools/browser_behaviour.mjs drives a real Chrome against a
  running server and reads the server's document to check what the window did. It holds 85
  cases. Cases that use the refusal seam (an HTTP path, /api/test/refuse-next, live only when
  the PUBAPP_REFUSAL_SEAM setting is on, that makes the server refuse the next request as a
  conflict) check that a refused edit leaves the document value and the revision unmoved and
  that the window shows the reason; the seam is posted 3 times in the file [test; code:
  routing.rs arm_refusal]. Other named cases: "undo through the toolbar moves the document
  back", "redo restores exactly the state undo removed", "a refused undo is announced and
  recovered, and the document does not move", "a reply older than the mirror cannot make the
  next command stale" [test].
- Status of these: the browser steps were archived by the owner on 2026-11-15 and VERIFY.bat
  prints them as not exercised; 76 web-door Rust tests are listed in
  tools/archived_door_tests.txt and carry an ignore reason, e.g. every_edit_refusal_names_
  its_own_cause [note: VERIFY.bat; code]. the_apply_preview_answers_what_the_apply_does_and_
  writes_nothing is not on that list [code].

Every kind of request, walked:
- Command count: 125 command kinds. every_claim_about_the_command_count_agrees_with_the_enum
  (pubapp-doc/tests/pins.rs) counts the enum from source and holds the count at 125 [test].
- Undo and redo, roster: every_command_variant_answers_to_the_roster_or_the_debt_list
  (pubapp-doc/tests/history.rs) fails unless every command is on exactly one of two lists:
  the round-trip rows (round_trip_rows) or the debt list UNROSTERED. Card M (L71) counted 133
  rows covering 80 commands and 45 owed; 80 and 45 make the 125 above [test; card M L71].
  undo_restores_the_state_hash_for_every_command and redo_reapplies_every_command run one
  apply and one undo, then one redo, per row; the measure is the state hash [test].
- Answers and refusals, roster: every_rostered_command_answers_as_captured writes, per row,
  the command's declared traits, its dry run, what apply, undo and redo report, and its dry
  run after redo, and compares with a stored copy. every_rostered_command_refuses_as_captured
  writes, per row, the dry run and apply against a fresh empty document and the apply again
  after the command was applied, with the refusal text and whether the state hash moved. Its
  comment says the 45 owed commands, the inverses, a locked layer, a stale revision and a
  limit are not covered [test; note].
- Written form, journal: every_command_variant_round_trips_through_the_journal_wire
  (pubapp-doc/src/persistence/tests.rs) holds one value of every command and every inverse,
  writes each through the real journal writer and reads it back through the real reader. It
  checks: the corpus covers as many kinds as the reader's list of known kinds (KNOWN), each
  written kind name is derived from its own variant name, no two kinds share a name, each
  reads back equal, and the kinds written are exactly the kinds read. Exactly one command may
  be refused by the writer, under the code persistence-v1-figure-needs-replace [test]. The
  wire list holds 131 kind names (125 commands and 6 inverses); the test's comment still says
  37 and 38 [code: command_wire.rs, counted at HEAD; note].
- Written form, saved bytes: pubapp-doc/tests/saved_bytes.rs writes packages through the
  durable door. every_command_kind_writes_its_stored_record compares each kind's first journal
  record with a stored copy (a kind the door refuses to journal is stored as its refusal code
  and sentence); every_command_kind_the_journal_accepts_has_a_stored_record fails by name for
  a kind in the reader's list that no step writes; every_command_wire_field_appears_in_a_
  stored_record checks the fields [test].
- No-op: every_declared_no_op_leaves_the_state_hash_unchanged (history.rs) checks 20 declared
  no-op cases; its comment says the count is a literal and does not force a row for a new
  command [test; note].

### Newer engine (verity-*)

Two ways in, compared:
- apply against a direct call: verity-engine/tests/actions.rs compares every taken action with
  the same change made by calling the project's own function directly, through a match the
  test writes apart from the engine's. The measure is the report (written by hand), the
  project's public readers, and then a new docket, page and frame asked of each, so a hidden
  count that differs shows as a different id [test; note: file header]. 21 taken cases and 8
  taken-after-setup cases do this [test].
- Refusals by both paths: 21 refused cases, covering 21 of the 27 kinds, require the same
  refusal from apply and from the direct call, and a project equal to an untouched one [test].
  Not covered by that table: EditPicture, EditSwatch, EditPrint, EditTable, EditShape,
  ChooseTextPlacement [test, counted].
- Generated inputs: apply_makes_the_change_a_direct_call_makes_for_generated_inputs runs 60
  rounds; each round takes every kind once plus 5 growing kinds, compares result or refusal
  and the shown project after each step, and fails if any kind was never taken [test].
- Journal against original: every_kind_of_action_is_journaled_as_reported_and_replays_to_an_
  equal_project (verity-journal/tests/journal.rs) takes a list holding every kind, checks
  each record holds what the engine reported, and replays to an equal project [test].
- One way in, held by scan: every_public_changing_function_has_an_action (actions.rs) fails if
  a public function changes a project and has no action; the_journal_offers_its_project_only_
  to_be_read (verity-journal/tests/held_project.rs) fails if the journal lends its project to
  be changed; the_project_is_changed_only_in_apply_action (verity-shell new_engine.rs) fails
  unless the native window's one call to the journal's take sits in apply_action [test].

Every kind, walked: 27 kinds.
- reports_every_change: one case per kind, 27, checks the report against the project's
  readers both ways [test].
- Numbers and words: every_kind_has_its_number_and_word_pinned_by_hand and the tests beside it
  [test].
- Written form: 27 cases in verity-journal/tests/seal_form.rs, one per kind, each requiring
  that kind's sealed record to differ from every other kind's; the_kinds_above_are_every_kind
  holds the list at 27 [test].
- Undo per kind: not found. Looked in verity-journal/tests/history.rs (two tests) and
  actions.rs. Undo replays the remaining edits rather than running per-kind undo code [card M,
  L71].

## L105: faults in the ways in, in requests and in refusals

Severity is the row's own label. "Found by" is how the row says the fault surfaced. A test
named is the one the row or the code gives; where none caught it, it says so.

Scope: the ledger holds 237 rows (excluding P8-767, P8-596, P8-589, P8-595, P8-199) whose
titles hold one of the search words (wire, route, refus, door, applied, 409, revision,
transaction, idempot, request, seam, stale, conflict, command). All 237 were read:
- 51 rows in the first five groups below.
- 44 rows already named in another card and not repeated here: P8-180, P8-274, P8-583
  (card M) and P8-143, P8-153, P8-190, P8-195, P8-197, P8-241, P8-248, P8-310, P8-316,
  P8-357, P8-36, P8-41, P8-437, P8-438, P8-474, P8-477, P8-488, P8-559, P8-561, P8-562,
  P8-568, P8-572, P8-573, P8-584, P8-613, P8-641, P8-647, P8-653, P8-660, P8-700, P8-710,
  P8-721, P8-730, P8-747, P8-753, P8-754, P8-763, P8-764, P8-765, P8-766, P8-771.
- 80 rows in the group "the remaining rows" below, each read through its title, opening
  paragraph, how it was found and the tests it names. That group also holds 3 rows met on
  the way whose titles lack the search words: P8-161, P8-242, P8-322.
- 62 rows set aside as about something else (the last line of that group).

### Older system: one change, two ways in disagreeing

- P8-416 (MUST FIX, closed): newline normalising lived in one HTTP route, not in command
  acceptance, so equal text could check, hash and replay differently by way in [note]. Tests:
  command_acceptance_canonicalizes_text_offsets_history_and_hash (pubapp-doc/tests/splice.rs),
  the_text_route_reaches_command_acceptance_newline_normalization (pubapp-harness) [note; test].
- P8-435 (MUST FIX, closed): the durable layer copied a text command before acceptance
  normalised its newlines, so CRLF and LF input gave one document but different journal bytes
  [note]. Test: durable_command_acceptance_records_canonical_newline_spelling [test].
- P8-415 (MUST FIX, closed): formatting a text range dropped apparatus marks, because the route
  rebuilt the whole block with an empty mark list [note]. Test: a_range_can_be_given_a_face_
  and_carved_back (pubapp-harness) [test].
- P8-227 (SHOULD FIX, closed): the command door had dropped the frame-overlap refusal but the
  restore door kept it, so an authored state could not be reopened at its next checkpoint;
  the reader's words were "[InvalidValue] frame frame-0002 bounds overlap frame frame-0001"
  [note]. Found while building collision queries; tests include an_overlapping_frame_stack_
  survives_the_checkpoint_and_the_reopen [note; test].
- P8-323 (SHOULD FIX, closed): a checkpoint could put a locator column on a non-table block,
  which no command could; found while building the two-doors register [note]. Test:
  a_checkpoint_pinning_a_locator_column_on_a_paragraph_opens_with_the_pin_cleared [test].
- P8-354 (SHOULD FIX, closed): the restore door admitted a generated-list specification whose
  sources and destination need not exist, and hashed the dangling ids; found by adversarial
  audit [note]. Tests include a_list_naming_a_deleted_block_reaches_the_same_state_and_report_
  by_every_path [note].
- P8-432 (row says closed; open per the sweep, with a closure signal in its text): the
  command door could delete a note-body story a marker still cited, giving a checkpoint the
  restore door refused [note]. Found by hand while scoping; test a_note_body_story_cannot_be_
  deleted_beneath_its_marker [note; test].
- P8-319 (SHOULD FIX, closed): clearing one frame's bounds in an all-bounded thread made the
  mix every other door refused; one accepted command made the next checkpoint the last [note].
  Found by a side-check; closed by one gate under every command; held by every_closure_hole_
  is_refused_at_the_command_door [note; test].
- P8-576 (SHOULD FIX, closed): both previews accepted a command the apply then refused at the
  restore door; the preview with a copy returned the plain acceptance when its copy was
  refused [note]. Found by reading; test both_previews_report_the_restore_doors_refusal [test].
- P8-355 (SHOULD FIX, open per the sweep, with code and commit signals): locking a layer could
  make the locked-and-protected overlap that protecting refuses; the rule was written in 4
  places and enforced in 1 [note]. Found by adversarial audit; none caught it by test before.
- P8-356 (SHOULD FIX, open per the sweep): clearing a shape's path under a contour wrap made the
  state a named refusal exists to stop; the order of two commands decided legality [note].
  Found by adversarial audit; none caught it.
- P8-324 (SHOULD FIX, closed): two commands refused a blank container or variant name under the
  swatch refusal's name; found while pairing the register [note]. Test: a_blank_container_or_
  variant_name_is_refused_as_its_own_kind [test].

### Older system: requests and the state they were made against

- P8-179 (SHOULD FIX, closed): a reply merged only templates, so the window kept the revision
  from before the write (server r290, window r289) and every later edit was refused as stale
  [note]. Caught by the browser case "an edit made straight after a durable write is accepted,
  not refused as stale" [test, archived step].
- P8-243 (MUST FIX, closed): a library import merged each mint without its revision, so every
  entry after the first was refused [note]. Found by reading; no catching test named in the
  row (it names every_durable_write_through_records_its_undo_growth) [note].
- P8-244 (MUST FIX, closed): two window sites sent consecutive edits holding the revision from
  before the first, so the second was refused and the document was half changed; found by
  reading all 36 sites that called the server [note]. Test: a_lane_entry_that_posts_twice_
  carries_the_revision_between_the_posts (pubapp-harness) [test].
- P8-593 (SHOULD FIX, closed): a queued gesture was stamped with the revision a refusal's
  recovery had read, so it applied over another writer's change its author never saw; found by
  audit [note]. Tests: every_mutation_door_is_handed_its_body_without_the_field,
  every_shell_post_carries_expected_exactly_when_its_route_needs_it (both archived) [code].
- P8-586 (MUST FIX, closed): the text route ignored any revision sent, so after an undo the
  next splice landed mid-word; found by audit [note]. Test: a_splice_against_text_another_
  door_changed_is_refused_and_lands_nowhere [test].
- P8-588 (SHOULD FIX, closed): whether a request had to name its revision was decided by its
  path: 29 named paths and 2 prefixes were exempt, and 12 POST routes, among them package
  open and create, were free of the check by where they were spelled; found by audit [note].
  Test: a_mutation_that_names_no_revision_is_refused_and_changes_nothing (archived) [code].
- P8-650 (SHOULD FIX, closed): the server still read a retired revision header beside the new
  field; found by a stale-document sweep [note]. Test: a_mutation_naming_its_revision_only_
  in_the_retired_header_is_refused_as_naming_none [note].
- P8-587 (SHOULD FIX, closed): a request then refused (400, 409, 405) still journaled the open
  typing burst and cut its undo item; found by audit [note]. Test: a_refused_request_settles_
  no_typing_burst [test].
- P8-352 (SHOULD FIX; row says closed with P8-351; open per the sweep, with text and code
  signals): the merge route ran above the lock and never closed an open burst, so its edits
  joined the burst's undo item; found by adversarial audit [note]. Test:
  a_merge_settles_the_typing_burst_it_finds_open_and_leaves_the_typing_alone [test].
- P8-353 (ACCEPTABLE DEBT, open per the sweep): the docx and pdf import routes ran above the
  lock, so a valid file was refused while a burst was open, as HTTP 400 with "check the fields
  named above and send the request again", naming no field; not reproduced at its last check
  and no test drives it [note].
- P8-756 (SCOPING, open per the sweep): the restore route closes an open typing burst before
  the restore is judged, so a refused restore has still written the person's typing; found by
  a blinded review, read not run; none caught it [note].
- P8-644 (SHOULD FIX, open per the sweep): an empty JSON body with a current revision is a
  valid destructive request (clears theme, brand and profile; a valid page add, chain add,
  undo and redo), and two content routes take JSON as content; found by audit [note]. No test
  named in the row.

### Older system: refusals, their words and what they left

- P8-265 (SHOULD FIX, closed): one route turned 13 named refusals into one 400 answer, so 7
  of its 10 actions said "unknown or malformed P6 edit" for every cause; this hid the dead
  picker of P8-106 [note]. Test: every_edit_refusal_names_its_own_cause (archived) [code].
- P8-134 (SHOULD FIX, closed): undo and redo answered every failure as 409, so an undo that did
  commit was reported as changing nothing [note]. Test: the_undo_route_carries_dc_44s_statuses_
  including_the_two_a_broken_disk_makes [note].
- P8-224 and P8-225 (SHOULD FIX, closed): a lost request, a refused one and an accepted no-op
  looked the same in the window and the browser suite; an accepted no-op was shown as
  "Applied. Revision 314." [note]. Tests for P8-225: an_accepted_no_op_says_so_on_the_wire,
  appending_a_frame_twice_is_answered_as_a_no_op_rather_than_applied [note].
- P8-245 (MUST FIX, closed): a refused variant-create still applied the template to whichever
  variant was active [note]. Test: a_refused_variant_create_does_not_apply_the_template [note].
- P8-201 (MUST FIX, closed): a refused template apply left its preview layer on screen for good
  [note]. Test: every_template_apply_refusal_discards_its_overlay_and_repaints [note].
- P8-640 (SHOULD FIX, closed): of 490 restore refusals in an audit sweep, 172 named neither the
  field nor the thing refused [note]. Tests include a_journal_command_of_the_wrong_shape_names_
  its_kind [note].
- P8-108 (SHOULD FIX, closed): every witness picture post was refused on content type before
  routing, and the refusal was thrown away [note]. No test named in the row.
- P8-594 (SHOULD FIX, open per the sweep): a route that rolls back a refusal by undo still moves
  the revision and journal and leaves a redo. Measured: revision r211 to r215, journal 1059 to
  2197 bytes, with 409 words "the request expected revision r211 and the publication is at
  r215" for the next queued gesture; at one asset route still, revision 209 to 211, journal
  585 to 1027 bytes, commit files 2 to 4, redo depth 1 [note]. Group refusals are held by
  a_boolean_consuming_an_absent_shape_moves_no_revision; the asset route is caught by none
  [note; test].

### Older system: half-made changes and the journal refusing what the service took

- P8-57 (SHOULD FIX, closed): a two-command template apply committed the first and reported
  a refusal; found while scoping a review, not by a gate [note]. Tests include a_refused_
  resize_leaves_the_document_as_it_was [note].
- P8-577 (MUST FIX, closed): perform panicked part-way through writing a command, so the live
  document parted from its package; found by audit [note]. Test: apply_template_whose_figure_
  no_longer_fits_is_refused_and_writes_nothing (pubapp-doc/tests/atomicity.rs) [test].
- P8-578 (SHOULD FIX, closed): the journal refused a record the service had already committed
  (a figure it could not spell; a record past the journal's byte limit), and the edit was lost
  on reopen; found by audit [note]. Test: a_legacy_figure_the_journal_cannot_spell_is_refused_
  before_it_commits [test].
- P8-291 (SHOULD FIX, closed): a group of commands was made whole by undoing on refusal, and
  the branch where that undo failed had no test [note]. Test: an_undo_that_fails_after_a_
  committed_member_strands_rather_than_reporting_unchanged [test].
- P8-136 (MUST FIX, closed): an undo inside an open group wrote the journal out of order and
  the package never opened again; found by scoping [note]. Test: an_undo_inside_an_open_
  transaction_is_refused (pubapp-doc/tests/pins.rs) [test].
- P8-581 (SHOULD FIX, closed): a refusal or no-op inside an open gesture reported the package
  saved while the edit was only in memory; found by adversarial review [note]. Test:
  a_refused_command_inside_a_gesture_does_not_report_clean [test].

### Older system: lists of kinds that were claimed, not counted

- P8-1 (SHOULD FIX, closed): the reader's list of known kinds missed one, so a record its own
  build wrote was refused on replay. Found by reading the list, not by a test; the feature's
  test checkpointed first, so the journal was never replayed [note]. Test: a_journalled_
  dominance_command_replays_rather_than_being_refused [test].
- P8-18 (SHOULD FIX, closed): the "every command" undo test covered 18 of 36 commands [note].
- P8-276 (SHOULD FIX, closed): that census held a literal 43 rows against itself while the
  command set had grown to 90; 51 had no row. It led to the roster and debt-list test above
  [note; test].
- P8-203 (SHOULD FIX, closed): two files said 81 commands against 83 [note]. Test:
  every_claim_about_the_command_count_agrees_with_the_enum [test].
- P8-238 (MUST FIX, closed): a locked layer did not refuse 3 commands; the lock list was a
  hand-kept match ending in a catch-all, and its census was a 9-entry hand list; 3 more were
  found [note]. Test: a_locked_layer_refuses_every_command_that_changes_a_member [test].
- P8-360 (SHOULD FIX, open per the sweep, with text and code signals): the lock's comment says
  it holds 76 commands and it holds 109 [note].
- P8-52 and P8-240 (SHOULD FIX, closed): unknown or wrong-typed keys in a request body were
  ignored or taken as the default in most routes [note]. Tests: an_unknown_top_level_key_is_
  refused_rather_than_ignored, every_json_body_handler_sweeps_its_keys (archived) [code].
- P8-592 (SHOULD FIX, closed): a mistyped number reached the wire as null, which routes read
  as "clear this field" [note]. No test named in the row.
- P8-49 (SHOULD FIX, closed): a revision gate compared a request with a stamp made from the
  same request, so it could refuse nothing [note]. Test: composed_publication_refuses_a_result_
  from_different_inputs [test].
- P8-230 and P8-500 (closed): commands built with no route to reach them (6 layer commands;
  the apply-profile command, MUST FIX) [note].
- Named elsewhere and not repeated: P8-180, P8-583 and P8-274 (card M, L70 and L71).

### Older system: the remaining rows, grouped by kind

Status: "closed" means not listed by the sweep and standing in the ledger's closed section;
"open" means open per the sweep. All are [note] from the row unless a test is marked [test].

Stale or out-of-date requests and copies:
- P8-231 (ACCEPTABLE DEBT, closed): the shape-order route's one caller built a whole new
  order from a list captured when the panel was drawn, so a stale list could reorder shapes;
  the caller moved to another route and the route stayed. Found while wiring. Test:
  every_p6_route_has_a_caller_or_a_named_reason.
- P8-242 (MUST FIX, closed): opening or creating a package updated the window's model and
  repainted nothing, so every surface showed the previous document. Found by reading. Test:
  a_package_swap_repaints_and_recomposes.
- P8-322 (row says closed; open per the sweep): after an IDML import the canvas painted one
  story (86 spans) and the editor could open only another story's blocks, so the document
  could not be typed into. Found while benchmarking; no test named.
- P8-395 (SHOULD FIX, closed): the section-mint route bound the story the session started on,
  not the one in view. Found by adversarial audit. Test: section_mint_binds_the_story_the_
  session_is_looking_at.
- P8-81 (SHOULD FIX, closed): a library import sent N separate mints, each answered with the
  whole document, with no cancel; a large import pushed the whole undo history out through
  the server's limit of 500 undo items. No test named; none caught it.
- P8-642 and P8-550 (SHOULD FIX, closed): an edit landing during a delivery, and a press
  delivery of a document whose shapes wear a swatch, were refused as a failed determinism
  claim ("... the determinism claim failed and nothing was delivered"), though the state had
  changed or the press plan repainted it. Found by audit and by an acceptance run; no test
  named.

Refusals with wrong or missing words:
- P8-20 (SHOULD FIX, closed): a template refused for an incomplete type setting was reported
  as naming a trim or margin rule the build lacks, because both refusals returned the same
  empty answer. No test named.
- P8-75 (SHOULD FIX, closed): applying a template that does not exist was refused 400 "this
  design names no trim" before the apply could refuse 409 for a missing template. No test
  named.
- P8-182 (SHOULD FIX, closed): two palette commands sent a field the chain route refuses by
  name: 400 "the chain request has no field "slots"". Found by needing one; no test named.
- P8-184 (SHOULD FIX, closed): a threaded story holding a figure was refused by name inside the
  server, and the window only said the layout was stale, for good. Found while building a
  browser case; no test named.
- P8-247 and P8-251 (SHOULD FIX, closed): of 16 refusal handlers in the window, 4 recorded the
  refusal on a surface never painted and 5 template branches said nothing; the theme handler
  skipped the repaint, so the refused palette stayed on offer. Found by reading. Test:
  every_template_apply_refusal_discards_its_overlay_and_repaints.
- P8-267 (SHOULD FIX, closed): a refused picture preview's reason was said to travel in a
  reply header but went only to the server's error log. Test: a_refused_derivative_is_
  disclosed_on_the_response_and_not_only_on_stderr.
- P8-287 (MUST FIX, closed): every durable template apply threw a script error in the window,
  which then told the person the write was refused while the server had accepted it. Found
  while merging code. Tests: every_staged_overlay_carries_the_three_guards,
  the_overlay_protocol_has_one_home.
- P8-346 (row says closed; open per the sweep, with a closure signal in its text): every
  accepted save decision was reported to the person as refused, because the window called a
  name no longer imported. Found by adversarial audit; no test named.
- P8-465 (SHOULD FIX, closed): a library entry this build refuses was adopted as a style with
  no type and no flow, and the route answered success. Found by an owner's audit. Test:
  an_entry_this_build_refuses_is_refused_by_name_and_never_adopted_diminished.
- P8-602 (SHOULD FIX, closed): the DOCX, PDF and OCR imports stopped at the first refused
  command, closed the group, and answered 200 with ok true, saying of the part committed only
  a refused count. Found by audit. Tests: a_partial_import_says_it_is_partial and 3 more.
- P8-208 (SHOULD FIX, closed): a check result called Blocking blocked nothing; the export
  route never asked. Test: the_export_door_refuses_a_blocked_document_and_says_which.
- P8-603 (open): loss sentences are still worded in 3 places outside the one loss writer.
  Found by review.
- P8-651 (ACCEPTABLE DEBT, open): the job and merge routes end their refusal with "nothing was
  delivered", as the delivery route does. Found by a stale-document sweep; none caught it.
- P8-25 (SHOULD FIX, closed): 2 of 7 cascade refusals had no assertion anywhere. Found by
  reading. Test now: each_cascade_refusal_names_its_own_reason [test].
- P8-776 (open): one page whose box is too large refuses the whole PDF import, with "its page
  box is a number too large for Verity to hold". Found from the import branch's own list;
  none caught it.
- P8-752 (SCOPING, open): a rescue file larger than the request size limit downloads and
  cannot be sent back through the restore route, and nothing says so at download. Found by
  reading; none caught it.
- P8-325 and P8-657 (open): the composition refusal path hung under load in the test written
  to prove it cannot, a_composition_refusal_is_a_published_failure_not_a_hang (once in 14
  gates; once with 61 of 62 result lines written). Found by the gate itself.

Half-made changes:
- P8-74 (SHOULD FIX, closed): inside the template-apply group the resize ran before the
  reformat, so a design whose two halves agree was refused against the old format. No test
  named.
- P8-608 (SHOULD FIX, closed): an open that refused had already cut the journal tail it read.
  Found by audit. Test: an_open_refused_after_the_acknowledgement_check_leaves_its_torn_tail.
- P8-266 (row says closed; closed section): a route that panicked kept one of the server's 64
  connection permits for good. Tests: a_panicking_connection_returns_its_worker_permit and 2
  more.
- P8-668 and P8-693 (SHOULD FIX, closed): a rescue replayed a typing edit only into its own
  package (a copy refused it as MissingPayload); after the repair a refused read refused the
  whole rescue. Found by review. Tests: a_rescue_file_restores_typed_text_in_a_copy_taken_
  before_the_failure, a_rescue_is_handed_out_with_its_text_when_the_store_will_not_give_the_
  text_back.

Requests that were wrongly accepted:
- P8-183 (SHOULD FIX, closed): posting a chain's frames as 25, 26, 25 answered 200 and stored
  a frame twice; only a window list filter stopped it. Found by posting at the real HTTP
  boundary; no test named.
- P8-51 (SHOULD FIX, closed): the chain length had no bound on the wire and one slot per page
  was made before any check. Tests: a_zero_slot_chain_is_refused and 3 more.
- P8-524 and P8-530 (MUST FIX, closed): the request reader ignored Transfer-Encoding, let a
  second Content-Length win, and was beaten by a space before a header's colon, so a route ran
  on an empty body. Found by blinded review. Tests: a_body_framed_by_a_transfer_coding_is_
  refused_rather_than_read_as_empty, a_second_content_length_is_refused_rather_than_silently_
  winning, a_header_name_spelled_around_its_colon_or_in_another_case_defeats_no_guard.
- P8-512 (MUST FIX, closed): a spot swatch could take a separation name PDF reserves, and
  every door admitted it. Found by blinded review. Test: a_spot_named_for_a_reserved_
  separation_is_refused_at_the_restore_door.
- P8-239 (SHOULD FIX, closed): the section-envelope route replaced all 6 fields from a request
  that could not say one of them, so that field was reset to its default. Test:
  an_envelope_edit_that_names_no_ending_policy_keeps_the_one_the_section_holds.
- P8-297 (SHOULD FIX, closed): a page index out of range was answered with nothing rather than
  refused. Test: an_out_of_range_page_is_answered_by_absence_rather_than_clamped.
- P8-405 (ACCEPTABLE DEBT, open): a colour route takes more than the 3 numbers from 0 to 255
  its comment states. Found by adversarial audit; none caught it.
- P8-358 (ACCEPTABLE DEBT, open): the package manifest is read whole with no size or entry
  limit, so where other paths refuse, this one aborts on allocation. None caught it.
- P8-216 (SHOULD FIX, closed): 2 hostile-input limits at the IDML import were enforced and
  held by no test; found by mutation. Test: the_zip_ceilings_refuse_what_they_were_written_
  to_refuse.
- P8-349 (open): the window refuses moving an item off any locked layer while the command is
  refused only for a structure lock, so the window blocks what the server allows. Found by
  adversarial audit; none caught it.

Forms that disagreed:
- P8-118 (closed): the state-hash key was spelled once in Rust and once in the browser with
  nothing between. Test: the_browser_reads_the_document_identity_key_the_p6_state_publishes.
- P8-122 (closed): 7 journal tag names were derived once and typed again by hand.
- P8-144 (closed): the save-state words were stated 3 times (server, browser, tests). Test:
  the_save_state_vocabulary_is_one_list_across_the_boundary.
- P8-159 (closed): the trim table (16 rows) lived only in the browser, so the apply route could
  not check the numbers. Test: an_applys_geometry_must_be_the_size_its_named_trim_resolves_to.
- P8-210 and P8-214 (closed): 3 wire mappings were written twice; the command codec was the
  sixth full statement of the command set. Test: every_command_variant_round_trips_through_
  the_journal_wire.
- P8-377 (closed) and P8-394 (ACCEPTABLE DEBT, open): a wire word said to have one spelling had
  two more in the browser with no refusal on reading (P8-377), and another has two (P8-394).
  Test for P8-377: no_browser_source_hardcodes_the_wrap_mode_wire_word.
- P8-47 (closed): the 7-field type setting was 2 hand lists, one per language. Test:
  the_browsers_typography_field_list_is_the_wire_it_reads.
- P8-467 (closed): the wire's style row carried no language though the library entry did.
  Test: every_key_the_wire_row_carries_crosses_the_library_entry_or_is_excused_by_name.
- P8-591 (closed): the window read a margin key the state wire does not publish, so a thread
  bound to the text area got a default margin on every frame. Test: the_bind_thread_rect_
  reads_only_keys_the_state_wire_publishes_on_a_page.
- P8-59 (closed): a window check read an identity key the wire never carried, so it could
  never fire. Test: the_identity_key_the_browser_reads_is_published_by_the_wire.
- P8-250 (closed): the chain route had no point spelling, so the window sent all 6 page sizes
  and the gutter through millimetres and back. Test: a_live_chain_geometry_round_trip_is_a_
  canonical_no_op.
- P8-430 (closed): the job route and the worker each declared the lease limits.
- P8-94 (closed): two journal readers did not skip a duplicated request id that the opener
  skips. No test named.
- P8-193 (closed): the IDML importer refused Registration colour by name while the fidelity
  reader scored it (57 against 59 panels). Test: both_idml_readers_refuse_registration.
- P8-471 (closed): one refusal had no restore-door twin while its caption twin did. Test:
  generating_a_list_into_a_block_of_a_kind_it_gathers_is_refused.

Ways in missing, and counts of ways in claimed rather than counted:
- No route for a command or act: P8-126 (closed; a route with no caller), P8-229 (closed; 2
  model parts with no route), P8-564, P8-565, P8-567, P8-569, P8-571, P8-574 (open; no route
  places a story, sets title and dates, authors a wrap, mints a spot ink, sets one frame's
  columns, merges a data set). P8-385 (open): 4 routes described as unwired that the window
  calls. Test for the closed ones: every_p6_route_has_a_caller_or_a_named_reason.
- Counts claimed: P8-120 (closed; a test covered 23 of 58 commands), P8-343 (closed; one
  classifier ended in a catch-all; test command_invalidation_is_exhaustive_and_carries_no_
  wildcard), P8-365, P8-372 (6 routes said, 7 shipped), P8-373 (8 routes said, all served)
  (closed), P8-374 (row says closed; open per the sweep; a group said to hold 7 commands
  holds 8), P8-375 (row says closed; open per the sweep; 289 fields across 61 said, 301
  across 63), P8-381 (closed; a census of 21 in a comment), P8-400 (open; 4 matches named,
  5 exist).

Tests that could not fail, or were missing:
- P8-98 (closed): the focal-picker route test matched only its own assertion line, so it
  always passed. Found by reading.
- P8-161 (closed): 22 census tests scanned one 7,284-line file and would pass with nothing to
  scan once the file was split.
- P8-40 (closed): 3 journal tests used a version 1 header while the writer wrote version 3, so
  the test that an unknown command is refused ran on the old read path. Test:
  an_unknown_journal_command_is_refused_instead_of_skipped.
- P8-305 (closed): the library publish and adopt routes had no test on either side of the
  wire.
- P8-604 (open): the scan-propose route has no lasting Linux test.
- P8-656 (open): the restore-door scan inside a_refusal_added_to_one_door_is_registered_
  against_the_other reads text by an older rule, so the two halves agree only while no
  refusal sits beside a quoted brace or a raw string. None caught it.

Set aside, 62 rows, about other things: drawing, composing and threading text (P8-185, 192,
444, 446, 448, 453, 485, 486, 617, 643, 649, 666, 696, 740); export and print bytes, plates
and PDF structure (P8-492, 501, 507, 511, 514, 515, 527, 535, 551, 575); import losses and
overprint (P8-536, 537, 538, 570, 598, 599); fonts and pictures (P8-96, 170, 281, 701, 760);
durable files, paths, mirrors and fixtures (P8-125, 135, 137, 620,
691, 62, 86, 43); stale documents, censuses and module size (P8-10, 38, 164, 165, 255, 256,
260, 263, 340, 409, 427, 654); and single other subjects (P8-50, 270 undo, 294, 371, 558,
661, 703).

### Newer engine

- Ledger: no row found. Searched PUBAPP_OPEN_FINDINGS.md for rows citing verity-engine or
  verity-journal paths with words of actions, refusals or the journal; the rows that cite
  verity-shell concern drawing, pages and import, not requests [note].
- A refused change used up ids: actions that make more than one id (adding a text frame,
  splitting a chain, giving text without a home a frame) used up ids when refused; repaired
  by asking first whether every id can be made. The commit says an existing test held the
  fault and was replaced by four [note: fe283eb72]. Test now: a_refused_action_passes_over_
  no_id [test].
- A join did not report the frames that change chain; found by the actions review, not a
  test [note: 86b979a1a]. Held now by every_change_of_join_chains_is_reported [test].
- A way in outside the record: before 4390125f8 the journal did not own its project, so a
  change could be made without a record; found by review. The commit removed the test
  a_project_of_another_id_is_refused_and_left_alone because "that way in is gone"; held now by
  the_journal_offers_its_project_only_to_be_read [note; test].
