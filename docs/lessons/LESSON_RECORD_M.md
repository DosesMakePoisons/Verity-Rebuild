# Lesson card M: undo, redo and grouped edits

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design
Commit: a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9 (main; read with git show / git grep at HEAD)

What I read:
- verity-journal/src/history.rs, lib.rs, journal.rs (take, move_history, replay_history),
  replay.rs (history records); verity-journal/tests/history.rs
- verity-package/src/lib.rs (undo floor in the manifest); verity-witness/src/lib.rs (header)
- verity-shell/src/native/new_engine.rs (TypingBatch, apply_typing, history floor, tests),
  verity-shell/src/native/model.rs (queued typing and Undo ordering)
- pubapp-doc/src/history.rs (stacks, coalescing, budgets, truncate, Recording),
  pubapp-doc/src/command/service.rs (undo, redo, all_or_nothing, attach_repair),
  pubapp-doc/src/command/outcome.rs (UndoError and its words, TransactionError),
  pubapp-doc/src/persistence/mod.rs (undo, redo, withdraw, discard_redo),
  pubapp-doc/src/command/inverse_tests.rs (header)
- pubapp-doc/tests/history.rs, splice.rs, sections.rs, identities.rs, pins.rs (named tests)
- pubapp-harness/src/routes/save.rs (undo and redo routes)
- PUBAPP_OPEN_FINDINGS.md (sections 2 Open and 5 Closed), PUBAPP_LEDGERS.md (DC-187)
- Earlier cards: LESSON_DOCUMENT_F.md, LESSON_DOCUMENT_I.md, LESSON_DOCUMENT_K.md

This card holds no old code.

Sources legend: [code] read from source at HEAD; [test] read from a test's body or name at
HEAD; [note] read from a ledger row, document or source comment that states it.

Crate purposes, one line each (old meanings; the new guide's "package" is another thing):
- verity-journal: the newer engine's sealed, chained record of every accepted edit and every
  Undo or Redo move, and the owner of the project those records build [code].
- verity-witness: redundant, non-authoritative second copies of the journal kept per page and
  per object, for checking and for breaking pages out of a large project [note].
- verity-package: the newer engine's single-file save: a manifest (page order, journal part
  index, undo floor) plus the sealed edit records grouped by docket and page [note].

Old words used below, each once with its meaning:
- "undo item" (older system): one entry on the undo stack; may hold several commands.
- "entry" (older system): one accepted command with its recorded inverse.
- "inverse" (older system): a command, built when the forward command was applied, that
  reverses it. "Inverse-only edits": reversal commands that exist only as inverses, are
  private to pubapp-doc and cannot be issued from outside [note, DC-187].
- "transaction" (older system): a numbered group of commands that becomes one undo item.
- "coalescing" (older system): merging a new command into the previous entry.
- "active edits" (newer engine): the journal records of edits currently in force.
- "history move" (newer engine): a sealed Undo or Redo record.
- "floor" / "undo floor" (newer engine): the record number below which Undo may not go.

## L68: how an undo was carried out, and what survived it

Newer engine (verity-journal):
- Undo adds a new record. An Undo or Redo is appended to the journal as a sealed history
  record naming the edit number it moves; nothing is removed [code: journal.rs
  move_history; lib.rs header]. Its kind numbers are 0x8000_0001 for Undo and
  0x8000_0002 for Redo [code: record.rs; seal_form.rs header].
- The project is not reversed in place: it is rebuilt from an empty project by replaying the
  active edits, with one fewer edit for Undo or one more for Redo [code: history.rs rebuild].
- Two in-memory lists drive it: the active edit numbers, and the undone edit numbers nearest
  to redo last [code: History in history.rs].
- A new edit clears the undone list, so redo is lost [code: took_edit]. The ids the abandoned
  branch allocated stay spent: replay reserves them [code: rebuild; test:
  verity-journal/tests/history.rs
  new_edits_invalidate_redo_but_keep_ids_allocated_on_the_abandoned_branch].
- A refused move leaves the project and the log alone [note: lib.rs header].
- Past a save and a reopen: yes. The package stores every record, history records included,
  and the undo floor [code: verity-package lib.rs]. Reopening replays each history record
  again, checking that it names the edit the history expects [code: replay_history]. Undo
  after reopen is exercised by verity-shell native test
  native_swatch_paint_survives_reopen_and_undo_without_changing_text_positions [test].
- Floor: the opening fixture's actions sit below the floor and are not undoable; the floor is
  written to the manifest, and a floor above the record count is refused as a manifest
  error [code: verity-package lib.rs; new_engine.rs history_floor].
- Snapshots: no whole-state snapshot was found in verity-journal; undo always replays from
  the first record. (Looked in verity-journal/src; card N owns snapshots.)

Older system (pubapp-doc):
- Undo pops the top undo item, applies its recorded inverses through the ordinary command
  path, and pushes what that produced onto the redo stack; redo is the same routine the
  other way [note: history.rs module header; code: service.rs undo_as, redo_as].
- No snapshot of the document is stored for undo [note: history.rs header].
- The revision number advances on undo (undo from N gives N+1); it is never put back
  [note: history.rs header; test: pubapp-doc/tests/history.rs
  undo_restores_the_state_hash_for_every_command checks the revision rose].
- Undo is journalled: its records go to disk like any command's [code: persistence/mod.rs
  undo and reverse_newest]. pubapp-harness passed its undo and redo routes straight to the
  durable document's undo and redo [code: pubapp-harness/src/routes/save.rs; note: P8-58
  names the redo route /api/p6/redo].
- A new state-changing command clears the redo stack; an accepted no-op does not [code:
  history.rs record]. The program may also discard the newest redo item on its own, for a
  reversal no person asked for [code: discard_redo; ledger P8-58, closed; test:
  pubapp-doc/tests/history.rs discard_redo_drops_the_newest_entry_and_only_it].
- The redo stack is in-memory only [note: persistence/mod.rs, discard_redo comment]. No
  path found that restores redo after reopen (looked in persistence/mod.rs, history.rs).
- Past a reopen: undo items are rebuilt by replaying the journal from the checkpoint the
  open began from, so undo reaches back to that checkpoint and not before it [note: service.rs
  attach_repair comment; ledger P8-768 mechanism].
- Retention: at most 500 undo items and 768 KiB of retained bytes; past either, the oldest
  items are dropped (stopped, not an error), but never the last single item [code:
  DEFAULT_HISTORY_ITEMS, DEFAULT_HISTORY_BYTES, truncate]. The byte figure is called measured
  in its comment [note; test: pubapp-doc/tests/history.rs
  the_byte_budget_is_the_measured_worst_ordinary_case].

## L69: how much one undo took back, and how grouping was kept

Newer engine:
- One undo takes back one edit record [code: history.rs target and moved].
- Typing: the window sends a batch of typing intents; the session applies each intent as its
  own action and its own journal record [code: new_engine.rs TypingBatch take]. No grouping,
  coalescing or burst rule was found in verity-journal/src or new_engine.rs (searched for
  group, coalesce, burst). So one Undo takes back one record, which for typing is one intent.
- Grouping of several changes as one step: not found in the newer engine.
- The window keeps queued keys from crossing an Undo: queued typing is never offered across
  a click, undo or save [code: model.rs offer_following; test: model.rs
  following_keys_stay_queued_until_taken_and_never_cross_undo].

Older system:
- One press reverses one undo item, whatever it holds: a keystroke, a coalesced burst, or a
  transaction of many commands [note: service.rs undo doc comment].
- Transactions: begin and end around a gesture make one undo item (ruling DC-43) [note:
  outcome.rs]. Transactions do not nest; a nested open is refused [code: TransactionError].
  Each journal record carries its transaction id, and replay groups by it, so the grouping
  is saved in the journal [code: Recording::Replayed in history.rs].
- Coalescing: a command merges into the previous entry when both have the same key (same
  kind on the same target: a block's whole text, a frame's bounds, a shape's geometry), no
  transaction boundary or break intervened, and the gap is under 700 monotonic milliseconds
  [code: CoalesceKey, coalesce, COALESCING_WINDOW_MS]. The merged entry keeps the first
  inverse and takes the newest forward [code].
- Coalescing is not saved: the entry time is not journalled, and replay never merges, so a
  reopened document undoes in finer steps than the live session did [note: Recording].
- The splice edit (one keystroke inserted at an offset) is not coalesced: 20 keystrokes
  gave 20 undo items [test: pubapp-doc/tests/splice.rs
  a_splice_burst_undoes_and_redoes_each_keystroke].
- Faults:
  - P8-136 (MUST FIX, closed): an undo inside an open transaction wrote the journal out of
    order and the package never opened again while save state read Clean [note]. Now refused.
    Tests: pubapp-doc/tests/pins.rs
    a_gesture_interrupted_by_an_undo_leaves_a_package_that_still_opens and
    a_redo_inside_an_open_transaction_is_refused [test].
  - P8-197 (MUST FIX, closed): each coalesced command orphaned one payload, charged to the
    byte budget [note]. Test: pubapp-doc/tests/history.rs
    a_coalesced_burst_retains_one_payload_per_entry [test].
  - P8-771 (SHOULD FIX, open): a rescue restore could join saved work through a reused
    transaction number or by coalescing with saved live typing, so Undo removed saved work
    [note]. Repair tests named in the row, e.g.
    rescued_typing_never_coalesces_with_saved_live_typing; row open pending closure.
  - P8-768 (SHOULD FIX, open): a program withdrawal after a checkpoint, undone after reopen,
    shows the withdrawn intermediate state [note]. Ignored regression test:
    pubapp-doc/tests/persistence.rs
    p8_768_withdrawal_after_an_automatic_checkpoint_does_not_expose_the_withdrawn_step.
  - P8-753 (SCOPING, open): a restore of several undo items whose write the disk refuses is
    refused on discard in words that are not true of it [note]. None caught it by test.

## L70: only the latest, and what happened on conflict

Newer engine:
- Only the latest active edit can be undone; there is no path to undo an earlier one while
  later ones stand [code: target takes the last active number].
- verity-witness's header says per-object journals are meant to make per-object undo work
  cleaner [note]; no per-object undo was found in its source.
- If a rebuilt edit no longer reproduces what its record says (ids made, things acted on,
  page, docket), the move is refused and nothing changes [code: rebuild]. Words: "Edit N
  could not be reproduced." Other refusals: "There is nothing to undo.", "There is nothing
  to redo.", "The journal can hold no more records.", and on replay "The history move names
  edit N instead of edit M." [code: HistoryRefused Display].

Older system:
- Only the top item is undone [code: pop_undo]. A refused inverse puts the document back
  where the undo began and the item back on its stack, whole [note: outcome.rs Refused].
- Refusal words: "nothing to undo", "nothing to redo", "ID is still open; finish it before
  undoing", "the payload ID captured is gone", "the inverse of ID was refused: REASON"
  [code: UndoError Display]. The harness also refused a stale revision, e.g. "the request
  expected revision r291 and the publication is at r292" [note: P8-180].
- Faults:
  - P8-180 (SHOULD FIX, closed): undo and redo skipped the refusal path, so a refused step
    threw into the browser console with no message [note]. Closed 2026-08-15 by the browser
    case "a refused undo is announced and recovered, and the document does not move" in
    tools/browser_behaviour.mjs, which uses the DC-69 seam to make the server refuse one live
    request [note; test: present at HEAD in tools/browser_behaviour.mjs].
  - P8-351 (SHOULD FIX, open): the merge route counted undo items, then walked back that
    many later, so a concurrent edit was undone with it: a wrong result [note]. None caught
    it by test.
  - P8-58 (SHOULD FIX, closed): a program undo left the half-applied gesture redoable [note].

## L71: stored earlier values or worked backwards, and round trips that drifted

Newer engine:
- Neither: undo replays the remaining active edits from an empty project; no earlier values
  are stored for undo [code: rebuild].
- Ids: never reused; ids made on an undone branch stay reserved [test, named under L68].
  verity-journal/tests/history.rs
  undo_a_page_deletion_restores_linked_frames_and_marked_text_under_the_same_ids [test].
- Repeat counts: the two journal history tests each run one undo-redo cycle per edit;
  verity-shell new_engine.rs tests do one undo and one redo (table edge, swatch paint)
  [test]. No repeated-cycle drift test was found.
- Drift faults: none found in the ledger for the newer engine's undo.

Older system:
- Undo applies an inverse built at apply time from the earlier values it captured, e.g.
  the whole prior block text and run list [note: card I; code: reversal.rs comments].
- Allocation identity is never rewound by undo; redo reuses the ids the forward minted
  [note: DC-187; code: inverse_ids]. Test: pubapp-doc/tests/identities.rs
  undo_restores_content_identity_and_never_rewinds_allocation_identity (6 edits undone).
- Roster: pubapp-doc/tests/history.rs keeps round-trip rows (function round_trip_rows) and a
  list, UNROSTERED, of command names owed a row [test]. Counted at HEAD: 133 rows covering
  80 distinct commands (several commands have more than one row, e.g. "DeleteFrame
  (mid-stack)"), and 45 commands owed a row [test]. Test
  every_command_variant_answers_to_the_roster_or_the_debt_list, in the same file, fails
  unless every command is on exactly one of the two lists, and the two lists together are
  the whole command set [test].
- Tests and repeats:
  - undo_restores_the_state_hash_for_every_command: 1 apply and 1 undo per row (133 rows).
  - redo_reapplies_every_command: 1 cycle per row (133 rows).
  - apply_then_inverse_restores_the_state_hash_for_every_command: named in the ledger as the
    census for inverses [note]; not found in pubapp-doc at HEAD (git grep); the current
    test says it keeps "the original's" messages [note: history.rs comment].
  - pubapp-doc/tests/splice.rs a_splice_burst_undoes_and_redoes_each_keystroke: 20 undos
    then 20 redos.
  - pubapp-doc/tests/sections.rs every_section_edit_undoes_to_the_hash_it_started_from:
    one cycle per edit, then 5 further undos.
  - pubapp-doc/src/command/inverse_tests.rs: round trips of the inverse-only edits.
- Kinds that did not return exactly:
  - P8-269 (MUST FIX, closed): undoing a block delete dropped its formatting runs and type
    override [note]. Caught by undo_restores_the_state_hash_for_every_command [note, card I].
  - P8-277 (SHOULD FIX, closed): an undone frame delete came back on top of its page's stack,
    not at its place: order within a list [note]. Found by a P8-274 census row [note].
  - P8-625 (SHOULD FIX, open): undo of a variant promotion on a chain of unlike pages gives
    every page the first page's size and margins [note]. Found by the audit's K6 sweep
    probe, not a test: none caught it.
  - P8-583 (SHOULD FIX, closed): the audit re-applied records with fresh ids, so after a
    redo of a minting command it named the entity anew and reported Disagrees, or panicked
    after an undone section or variant edit [note]. Tests named in the row include
    pubapp-doc/tests/identities.rs a_record_that_does_not_reproduce_its_minted_ids_disagrees.
  - P8-767 (SHOULD FIX, open): undo with a journal transaction id at the 32-bit maximum
    panicked on overflow (panic) [note].
  - EX-146: content returns after undo but allocation does not, documented not repaired
    [note: identities.rs comment].
