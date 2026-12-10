Not fully answered: L88 (newer engine: no test found that sends every kind through the saved
bytes and the decoder; older system: no single count of hand-written window bodies).

# Lesson card door 1: the ways in

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design, main line,
commit a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9

What I read:
- pubapp-doc/src/command/service.rs (apply, apply_for_persistence, apply_inner, preflight,
  perform_candidate, judge_candidate, replay, repair_stray_pins, all_or_nothing,
  prepare_asset_edit, commit_asset_edit, judge_group; module and method docs)
- pubapp-doc/src/model/publication_write.rs (head and visibility of every writer)
- pubapp-doc/src/persistence/mod.rs (DurableDocument's public doors: apply, apply_joining,
  apply_retaining, restore_retained, restore_rescue), persistence/asset_doors.rs (head),
  persistence/journal.rs (replay_record), persistence/layout.rs (the audit's replay),
  persistence/command_wire.rs (head, the kinds macro, command_from_value),
  persistence/tests.rs (doc of the every-variant round-trip test); kinds/pages.rs (head)
- pubapp-doc/src/template/apply.rs (apply_as_one_undo_item), pubapp-doc/src/bin/state_hash.rs
- pubapp-harness/src/http/routing.rs (route classes, the currency rule and its gate),
  routes/edit.rs (part), gesture_routes.rs (one handler, the text lane's field list),
  app.rs (fixture build), core/edit.rs (head), control_auth.rs (head); every call of the
  document's apply, undo and redo in pubapp-harness/src (grep)
- pubapp-import/src/idml.rs (head), idml/apply.rs (apply_plan head); grep of docx.rs, pdf.rs,
  ocr.rs for their apply calls
- pubapp-worker/src/lib.rs (head)
- verity-engine/src/action.rs (head, kinds list, Applied, Refused, apply), project.rs
  (ProjectReplay, the list of public changing functions); verity-engine/tests/actions.rs (test
  names only)
- verity-journal/src/lib.rs (doc), journal.rs (Journal doc, take, ChainFault words), replay.rs
  (doc, replay), seal_form.rs (spec head, function list), seal_form/decode.rs (head,
  decode_record); verity-journal/tests/seal_form.rs and tests/journal.rs (test names, one test
  head)
- verity-shell/src/native/new_engine.rs (AuthoredProject, built, act, edit_picture, the typing
  take loop, stale checks), native/worker.rs (job list), native/edit.rs (head),
  native/tide_register.rs (head), pdf_import.rs (take sites), idml_recovery.rs (head)
- verity-corpus/src/runner.rs (doc, Ran, the step loop)
- verity-package/src/lib.rs (grep: decode and replay sites); verity-package/src/tests.rs (grep)
- PUBAPP_OPEN_FINDINGS.md rows P8-1, P8-365, P8-377, P8-394, P8-464, P8-469, P8-578, P8-582,
  P8-589, P8-592, P8-593, P8-594, P8-595, P8-596, P8-641, P8-650; the ledger sweep output
- git log of verity-journal's seal form files; commit 4390125f8 message
- seer-cards: DOOR_LOOKBACKS.md, LESSON_RECORD_L.md

This card holds no old code.

Sources legend: [code] read in source (including a doc comment that states what the code does);
[test] read in a test or its name; [note] read in the ledger, a commit message, or a doc comment
that reports history rather than describing the code beside it.

Old words used below, once each:
- "Command": the older system's request, a typed value (enum Command in pubapp-doc) [code].
- "Inverse": a crate-private undo-only request the older system makes for itself [code].
- "Operation": either a Command or an Inverse; what the older funnel takes [code].
- "revision": the older system's whole-document count of accepted changes [code].
- "durable document" (DurableDocument): the older document held with its package on disk [code].
- "route": one HTTP address the older browser window posts to [code].
- "Action": the newer engine's request, a typed value (enum Action in verity-engine) [code].
- "take" (Journal::take): the newer engine's door that applies an action and seals a record
  [code].
- "showing": the newer window's value of what it shows, with a stamp [code].

## L86. Every way a document was changed

### Older system

The shared way in [code: service.rs]:
- Every writer of the publication's state is crate-private to pubapp-doc (publication_write.rs
  marks every one crate-only), so no other crate can change a document except through
  pubapp-doc's public functions [code].
- Inside pubapp-doc one function, CommandService::apply_inner, is the "candidate boundary" that
  live apply, replay, undo and redo share. It runs a read-only prologue (revision check, the
  per-command checks, the no-op test), then builds the change in place, judges the result, and
  puts back a snapshot on refusal [code].
- It judges under one of three modes [code]:
  - at the door (a caller's new request): every check, including two authoring-only rules, and
    after the change the restore door's reader and, for a durable document, the journal's
    encoder;
  - reversal (undo, redo, withdraw): skips the two authoring-only rules;
  - replayed (opening, the audit, a rescue's restore): skips the two authoring-only rules, does
    not ask the restore door or the encoder about the result, and takes no snapshot.

Public entries that reach the shared way in [code]:
- CommandService::apply on a bare service (no package): at the door, but without the durable
  document's own checks. Used by the state-hash program, the harness's fixture builder before
  the fixture is made durable, and tests [code: bin/state_hash.rs, app.rs].
- DurableDocument::apply and apply_joining: first refuse a read-only document, a command naming
  an asset the registry does not hold, and a command whose composition is not supported, then
  the shared way in, then the journal [code].
- DurableDocument::apply_retaining and restore_retained: the same, for the one kind of request
  that keeps the value it displaces [code].
- apply_as_one_undo_item (the group door): judges the whole group on a copy, then applies each
  member through DurableDocument::apply inside one transaction; called directly at 4 places
  (apply_design_and_geometry in template/apply.rs, and the term rollover, shape outline and
  layer strength routes in gesture_routes.rs), so 6 caller sites counting
  apply_design_and_geometry's 3 callers, as door card 3 counts (corrected 2026-12-05 by
  cross-check) [code; grep].
- The asset-edit door (DurableDocument::apply_asset_edits): judges up to 2 commands on a copy,
  then installs the copy's state if nothing moved meanwhile [code: prepare_asset_edit,
  commit_asset_edit].
- Undo, redo, withdraw, rescue restore and open, as below [code].

Callers, each passing through the entries above [code unless marked]:
- The browser window (pubapp-harness/web JS) posts to routes. Every POST route is declared in
  one class table: 107 routes are "mutation", 1 is the text lane, 7 are "session" (open,
  create, the save recovery doors), 8 plus 2 path families are "sidecar" (approvals,
  deliveries, jobs, the asset registry and the like), 8 are "machine", 17 are "read"; a POST in
  no class is refused before any handler runs [code: routing.rs route_class]. Route handlers
  call DurableDocument::apply, the group door, the asset-edit door, undo or redo [grep].
- The native window's old-engine session calls the harness's text-lane functions in the same
  process, building the same JSON body the browser posts [code: core/edit.rs].
- Importers: IDML, docx, PDF and the scan accept read into a plan, then apply each command
  through DurableDocument::apply inside a transaction they open themselves (docx and PDF open
  a second one for the overflow pages, append_import_flow); the merge run opens one per row
  from its route; the plain-text screenplay (Fountain) import applies each command alone with
  no transaction (corrected 2026-12-05 by cross-check, against door card 5) [code:
  idml/apply.rs apply_plan, docx.rs, pdf.rs, ocr.rs, routes/assets.rs p6_import_fountain_reply
  and append_import_flow, routes/merge.rs]. The IDML module doc
  says an importer reaching past the command set "would be a second author of truth" [code].
- Tools and scripts (tools/*.mjs, tools/acceptance/run.py, bench scripts) post over HTTP to the
  same routes [note: P8-650].
- The unattended-job worker (pubapp-worker) runs outside the document process and "writes only
  below the manifest's durable artifact root" [code: lib.rs doc]; no document change by it was
  found.
- Test helpers build documents through CommandService::apply or DurableDocument::apply [code:
  bin/state_hash.rs, app.rs, coordinator.rs tests]. Tests also open hand-made package files,
  which enter by the opening paths below [note: P8-582's tests].

Paths of their own (not the at-the-door judge, or outside the funnel): 5 [code].
1. Replay on opening, in the audit and in a rescue's restore: applies each recorded request
   through the funnel under the replayed mode. It can admit a state the authoring-only rules
   would now refuse (the doc's reason: a rule added later must not refuse a journal an earlier
   build wrote, P8-355) and is not judged by the restore door or encoder after the change
   [code: preflight, perform_candidate]. It must reproduce the recorded revision and minted ids
   or the open is refused [code: replay_record].
2. The stray-pin repair on opening: writes one request per stray pin, in no transaction, under
   the replayed mode, and attaches each to the undo item that made the pin stray rather than
   making an undo step of its own [code: repair_stray_pins, attach_repair; owner ruling cited
   in the doc]. A request in that shape with no transaction is never one a person sends [code].
3. Undo, redo and withdraw: apply Inverses or earlier values under the reversal mode, skipping
   the authoring-only rules [code]. The 6 Inverse kinds cannot be sent by any public caller
   [note: P8-582, CLOSED 2026-10-03 at ec5b614 per its row; not listed by the sweep]. Before
   that repair a library caller or a crafted journal record could send one and reach an
   unreachable arm (a panic) [note: P8-582].
4. The checkpoint reader: builds the publication directly from a checkpoint and installs its
   revision, judged by the restore door's own checks rather than by any command [code:
   kinds/*.rs, set_restored_revision doc]. Whether a checkpoint is trusted input is P8-337
   (listed by the sweep, with a code signal and one commit naming it).
5. The asset registry doors (import from a path, import bytes, import derived bytes, relink,
   declare a placeholder, store a witness): change the package's manifest with no revision, no
   journal record and no undo step; the relink doc calls this deliberately not a publication
   fact [code: asset_doors.rs].
- What the bare service can do that the durable door refuses: accept a command naming an
  unregistered asset or an unsupported composition [code: DurableDocument::apply].

### Newer engine

The shared way in [code]:
- action::apply calls the single public changing function of Project that an action stands
  for, and reports what it did. In a live build the native session owns its project only as a
  Journal, which lends the project out only for reading; so every change goes through
  Journal::take (which calls action::apply and seals a record) or Journal::move_history (undo
  and redo, which rebuild the project by replaying active edits through action::apply) [code:
  new_engine.rs AuthoredProject, journal.rs doc].
- Commit 4390125f8 made the journal own its project; its message says a test was removed
  because "that way in is gone" [note].
- Tests hold that apply calls only Project's public functions, that every public changing
  function has an action, that no public function but apply takes a project to change it, and
  that Project has no public field [test: verity-engine/tests/actions.rs
  apply_calls_only_public_functions_of_the_project,
  every_public_changing_function_has_an_action,
  no_public_function_but_apply_takes_a_project_to_change_it, project_has_no_public_field].

Callers, each through take or move_history [code]:
- The native window: plain actions, typing requests (turned into one action per intent), a
  frame drawn on the canvas, picture work (a plain picture action sent directly is refused; the
  picture controls prepare the data first), history moves, and opening a package [code:
  worker.rs job list, new_engine.rs act, edit_picture].
- The PDF importer: starts a new journal and takes ordinary actions, then takes frame moves to
  baselines [code: pdf_import.rs, new_engine.rs].
- IDML: no import into the newer engine found; verity-shell's IDML module is "read-only
  geometry diagnostics" [code: idml_recovery.rs].
- Opening a saved package: decodes each record and replays it through take; replay stops at the
  first record refused now, or making other ids or acting on other things than recorded [code:
  replay.rs]. A repair on opening: not found (looked in verity-package lib.rs and replay.rs).
  The owner's ruling at reopen is itself an action and is taken [code: action.rs].
- The opening document built from the corpus script, and a test fixture converted from an IDML
  register, are built by taking actions into a journal [code: new_engine.rs built,
  tide_register.rs].

Paths of their own: 3 [code].
1. Project's public changing functions called directly on a bare Project: the corpus runner
   builds its project this way and keeps a list of the equivalent actions, which the window
   then takes again into a fresh journal [code: runner.rs, new_engine.rs built]; many shell
   tests do the same [grep]. Same rules as the shared way (apply calls the same functions); no
   record.
2. Test builds only: the session's authored project may be a fixture project changed by
   action::apply with no journal and no record [code: AuthoredProject, test-only].
3. ProjectReplay::reserve, during a history rebuild: marks an id as issued without any action
   [code: project.rs].
- What any of these could do that take would refuse: nothing found beyond leaving no record.
  2 public changing functions cannot refuse at all (they return no result) [code: project.rs].

## L87. What a request was

### Older system

Kinds and count:
- A request to the document is a Command: 125 kinds, plus 6 crate-private Inverse kinds made
  only by undo [card L, L61; code]. A journal record holds an Operation, either one [code].
- Over HTTP the smallest request is a route call: 107 mutation routes plus the text lane, plus
  undo and redo among them [code: routing.rs]. A route builds one or several Commands.
- The text lane carries a session id and a sequence number beside its edit, and its splice is
  turned into commands [code: gesture_routes.rs field list].

What each carried [code]:
- Target identity: the ids of the things named (per-kind 32-bit counters, card F L41); a
  creating command's new ids come from the counter during the change and are returned [code:
  apply_inner].
- New values: absolute values only, no relative moves; a generic field setter is excluded
  [card L, L61].
- Who asked: not found in a Command or its record (looked in Command, CommittedCommand, the
  record wire). The text lane names a claimed session; the job routes carry tokens, and they
  change no publication [code: control_auth.rs, routing.rs].
- The state it was made against: a 64-bit revision passed beside the command, not inside it
  (CommandService::apply takes the expected revision and the command) [code]. Over HTTP every
  mutation route must carry the revision in a body field (or a query parameter for a file
  body); absent, the request is refused as malformed (400); different, as a conflict (409); the
  gate then removes the field before the handler reads the body [code: currency,
  currency_gate]. Handlers then apply against the revision they read under the same lock
  [code]. Importers and the group door read the current revision before each member [code].

Records per request [code unless marked]:
- An accepted command that changes something makes exactly one record; an accepted no-op makes
  none; a refused command makes none.
- One request can make several: the group door, one per member in one transaction; the
  asset-edit door, up to 2; an import, one per command in its transaction or transactions
  (none for Fountain; corrected 2026-12-05 by cross-check); an undo of an item,
  one per entry it reverses; the open's repair, one per stray pin.
- Refused yet recorded: a door that commits members and then withdraws on a later refusal
  leaves the revision and the journal moved and a redo behind; the row names the asset-edit
  route as still doing so over HTTP [note: P8-594, open per the sweep].
- One act of the window as several route calls, each its own request and undo item: a copy of
  a 3-member group stopped at its third request, refused as out of date, leaving a part-made
  group [note: P8-596, open per the sweep; no test caught it]; a refused outline still deleted
  the second shape [note: P8-589, CLOSED 2026-10-03 at 97e8d37 per its row; not listed by the
  sweep]. See card G and H (L42, L47, L52).

### Newer engine

Kinds and count:
- An Action: 27 kinds; plus Undo and Redo as history moves that are recorded but are not
  actions [card L, L61; code: action.rs].
- The window's job list holds other requests that become actions: a typing request, a frame
  drawn, picture work, a history move [code: worker.rs].

What each carried [code]:
- Target identity: typed ids of dockets, pages, frames, chains, texts and the rest; the ids it
  makes come from the project's counter in order, so an action carries nothing for replay.
- New values: exact values only (ids, lengths, places, words, marks, names); never a decimal
  [code: action.rs doc].
- Who asked: not found (no field in Action or the record; card L, L62).
- The state it was made against: not in the Action. Some window requests carry the showing they
  were made against and are refused when it moved: typing, a history move, a rotation, an
  inspector read [code: new_engine.rs]. A plain action sent from the window carries none [code:
  act].

Records per request [code]:
- A taken action makes exactly one sealed record; a refused one makes none and moves no id
  count [code: Journal::take, action.rs doc].
- A typing request of several intents takes one action per intent, so one request can make
  several records [code: the typing take loop].
- Whether an action that changes nothing makes a record: not answered here (card door 2, L92).

## L88. How many forms one request had

### Older system

Forms of one request [code unless marked]:
1. The typed Command (or Inverse) in the program.
2. The journal form: a second enum (CommandWire) with 131 kinds, i.e. 125 plus 6 [code: count of
   the kinds list]. The kind names and the reader's accept-list come from one macro list; the
   field lists inside it are typed by hand, and the two conversions to and from the typed form
   are hand-written exhaustive matches. The file's doc calls it "the sixth exhaustive statement
   of the command set" [code: command_wire.rs]. Texts of text-carrying commands are written out
   of line into the payload store [code: test doc].
3. Older journal schemas: schemas before 64 wrote lengths as points; they are translated on
   reading [card L, L63]. Reading also rewrites recorded locator separators [code:
   command_from_value].
4. The route body: each route reads its own JSON body by hand against its own field allowlist
   and builds a Command [code: routes/edit.rs, gesture_routes.rs]. 107 mutation routes plus the
   text lane [code].
5. The window's body: built by hand in the JS for each gesture [note: P8-595, P8-592, P8-469].
- Count of exhaustive restatements of the command set: twelve exhaustive matches plus three
  rosters and three pins, as measured in 2026-08 [note: P8-365, CLOSED 2026-09-18 per its row].
- Tests across forms: every_command_variant_round_trips_through_the_journal_wire
  (pubapp-doc/src/persistence/tests.rs) checks completeness, distinct tags, the inverse by value
  and the one unwritable kind; its doc says the corpus of values is hand-written and still
  speaks of 37 and 38 kinds where the list now holds 131 [code, test doc]. The route class
  table is held to the dispatch by every_dispatched_route_declares_its_currency_class
  (pubapp-harness/src/tests/currency.rs) [test]. A census holding window bodies to the route
  field lists: not found; P8-595 proposes one [note].

Faults from forms disagreeing:
- Journal accept-list omitted one kind, so the journal refused on replay a record its own build
  wrote: P8-1 (closed section of the ledger, "Fixed in the 2026-08-02 working tree"); caught
  after the fact by pubapp-doc/tests/p6.rs::a_journalled_dominance_command_replays_rather_than_
  being_refused (name split over two lines). Earlier tests checkpointed before reopening, so the
  journal was never replayed [note].
- Typed command accepted, journal form refused after the commit (an old figure the encoder
  cannot spell; a record over the 8,388,608-byte ceiling): the session latched not writable
  and reopen lost the edit. P8-578, CLOSED 2026-10-03 at c31596a per its row; held by
  pubapp-doc/tests/atomicity.rs::a_legacy_figure_the_journal_cannot_spell_is_refused_before_it_
  commits and ::a_record_past_the_journal_ceiling_is_refused_before_it_commits (names split)
  [note]. Part of the same repair: the record judged differed from the record written by 1 to 6
  bytes past a 4-digit transaction id (card L, L63) [note].
- A journal slot naming two tags was read as the first, the other dropped: P8-641, CLOSED
  2026-11-12 per its row; held by pubapp-doc/tests/persistence.rs::a_page_item_slot_stating_
  a_field_its_arm_lacks_is_refused_by_its_path (name split) [note].
- Window body against route form: the toolbar's group and ungroup omit required fields and read
  a key the state form does not publish, so each fails at its first request; the node case
  passed on a fixture with an invented key. P8-595, open per the sweep; none caught it [note].
- Window number form: a mistyped number became null, which routes read as clearing the field.
  P8-592, CLOSED 2026-10-03 at 3eba979 per its row; held by
  pubapp-harness/web/harness.test.mjs "wire: a mistyped number is refused before it is sent,
  never sent as null" [note].
- Window sent only the edited axes to a route that replaces the whole value: P8-469, CLOSED
  2026-09-17 per its row; held by pubapp-harness/web/harness.test.mjs "styles: a one-axis
  gesture carries every other axis the style states" [note].
- A library entry form lacked fields the state form had, so a published style lost them and
  still read current: P8-464, CLOSED 2026-09-16 per its row; held by
  pubapp-harness/src/tests.rs::a_styles_kind_language_and_face_cross_the_library_and_the_
  verdict_sees_them (name split) [note].
- A value word spelled again in the window JS with no refusal on read: P8-377, CLOSED
  2026-09-18 per its row; pinned by
  pubapp-harness/src/tests.rs::no_browser_source_hardcodes_the_wrap_mode_wire_word [note].
- Two spellings of one change word: P8-394, ACCEPTABLE DEBT, listed by the sweep; no test named
  [note].
- Two forms of the expected revision (a header and a body field): P8-650, CLOSED 2026-10-05 per
  its row; held by pubapp-harness/src/tests/currency.rs::a_mutation_naming_its_revision_only_
  in_the_retired_header_is_refused_as_naming_none (name split) [note].

### Newer engine

Forms of one request [code]:
1. The typed Action in the program.
2. The sealed journal form (seal form 2), the same bytes the package saves and reads back
   [code: verity-package lib.rs uses record_bytes and decode_record].
- No written form from a window: the native window hands the worker typed Action values (or
  typing, frame and picture requests that become actions) in the same process [code:
  worker.rs].
- One description: the kind's number and word come from one macro list [code: action.rs]. The
  journal's writer of inputs is a hand-written exhaustive match over the actions; its reader
  is a separate hand-written decoder [code: seal_form.rs inputs, decode.rs]. The decoder
  re-writes every record it reads and refuses one whose bytes differ, so only one spelling is
  accepted [code: decode_record].
- Tests: the kind list has 27 entries; every input of every kind changes the bytes when it
  alone changes; no pair of kinds spells alike; some records pinned byte for byte [test:
  verity-journal/tests/seal_form.rs, the_kinds_above_are_every_kind and its neighbours];
  every kind is journaled as reported and replays to an equal project, in memory [test:
  verity-journal/tests/journal.rs::every_kind_of_action_is_journaled_as_reported_and_replays_to_
  an_equal_project (name split)]. A test that sends every kind through saved bytes and the
  decoder: not found (looked in verity-journal/tests, verity-package/src/tests.rs: several
  kinds are not named there).
- Faults from forms disagreeing: none found (looked in the ledger for rows naming
  verity-journal, the seal form or decode_record, and in the git log of the seal form files).
