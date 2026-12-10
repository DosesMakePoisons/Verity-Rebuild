# Lesson card door 3: trial runs and grouped edits

Date: 2026-12-05

Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. Committed content only,
read with `git show HEAD:` and `git grep HEAD`. No build, test or python was run.

## What I read

- Older system, `pubapp-doc`: `src/command/service.rs` (`preflight`, `dry_run`, `judge_group`,
  `candidate`, `preview`, `dry_run_diff`, `prepare_asset_edit`, `commit_asset_edit`,
  `all_or_nothing`, `begin_transaction`, `end_transaction`, `PreparedAssetEdit`),
  `src/command/outcome.rs` (`DryRun`, `DryRunDiff`, `TransactionError`), `src/command/errors.rs`
  (the stale-revision words), `src/template/apply.rs` (`apply_design_and_geometry`,
  `apply_as_one_undo_item`, `AtomicSubject`), `src/history.rs` (`begin`, `end`, `record`,
  `truncate`, the budgets), `src/ids.rs` (how a transaction id is written),
  `src/persistence/mod.rs` (`begin_transaction`, `end_transaction`,
  `begin_yielding_transaction`, `yield_gesture`, the rescue restore's scratch copy, the record
  ceiling), `src/persistence/asset_doors.rs` (the asset-edit door),
  `src/apparatus/trial_settle.rs`, `src/apparatus/notes.rs` and `generated_list.rs` (their
  transactions).
- Older system, tests: `pubapp-doc/tests/model.rs` (the dry-run tests and their corpus),
  `pubapp-doc/tests/closure.rs` (the HOLES list, `both_previews_report_the_restore_doors_refusal`),
  test names in `tests/history.rs`, `tests/persistence.rs`, `tests/template.rs`,
  `tests/apparatus.rs`; `pubapp-harness/src/tests.rs`
  (`the_apply_preview_answers_what_the_apply_does_and_writes_nothing`,
  `an_import_read_holds_no_app_lock_and_refuses_a_changed_target`), test names in
  `pubapp-harness/src/tests/gestures.rs`; test names in `pubapp-harness/web/harness.test.mjs`.
- Older system, `pubapp-harness`: `src/http/routing.rs` (the route table and `route_class`),
  `src/gesture_routes.rs` (`p6_shape_geometry_preview_reply`, the rollover, the layer strength
  change, `settle_typing_burst`), `src/routes/templates.rs` (`template_apply_preview_reply`),
  `src/routes/assets.rs` (`ImportTarget`, `import_commit_refusal`, the IDML, DOCX and PDF
  imports, `append_import_flow`), `src/routes/scan.rs` (propose and accept),
  `src/routes/merge.rs` (module doc, the binding report), `src/app.rs`
  (`seed_fixture_figures`), `src/reply.rs` (`design_reply`).
- Older system, browser window `pubapp-harness/web`: `projection.js` (`runP6`, `runP6Steps`),
  `chrome.js` (delete, group, ungroup, align, distribute, the Booleans), `panels/properties.js`
  (style redefine, copy furniture, duplicate page, `guardedP6`, `previewedShapeGeometry`,
  `batchGuardedP6`, the variant geometry and trim), `panels/shapes-rail.js` (the overprint
  toggle, the parked-question strip), `panels/library.js` (`previewApply`,
  `applyTemplateToVariant`, the library import loop), `workspaces/design.js` (Shift+D
  duplicate, thread start, frame draw, the multi-move); all `await api.` sites listed by grep.
- `pubapp-import/src/idml.rs` (`plan`), `idml/apply.rs` (`apply_plan` doc), `ocr.rs` (names).
- Newer engine: `verity-engine/src/action.rs` (`apply`), `project.rs`, `chains.rs`
  (`ids_can_be_made`, the store doc), `ids.rs` (`can_make_next`); `verity-journal/src/journal.rs`
  (`take`, `move_history`); `verity-layout/src/preview.rs` (names only);
  `verity-shell/src/native/new_engine.rs` (`TypingBatch`, `apply_typing`, `edit_picture`, and
  the tests `typing_uses_the_accepted_caret_in_order_and_places_once`,
  `typing_refuses_wrong_bases_and_no_ops_keep_the_same_showing`), `native/pictures.rs`
  (`compare_crop`, the Source arm of `prepare`).
- Ledger: `PUBAPP_OPEN_FINDINGS.md` rows P8-58, P8-243, P8-244, P8-576, P8-589, P8-590, P8-593,
  P8-595, P8-596, P8-669, P8-721; `docs/audit/exception_register.csv` rows EX-23 and EX-51; the
  saved sweep output.
- Earlier cards: F (L41), H (L51, L52), J (L58), K (L59, L60), M (L69), N (bursts).

This card holds no old code.

Sources legend: [code] read from source at HEAD; [test] read from a test's body or name at
HEAD; [note] read from a source comment, a ledger row, the exception register or an earlier
card. Ledger status is given "as the sweep reports it": a row listed in the sweep output is open;
a row not listed sits in the ledger's Closed section (section 5), as its own text says.

Old words used below, each once with its meaning:

- "dry run" (older system): the command service's answer to "what would applying this command
  do", given without doing it. "dry run diff": the same plus which parts of the document would
  change.
- "candidate" (older system): a scratch copy of the command service (a cloned document and id
  maker) on which a command is really applied so its result can be judged, then thrown away.
- "prologue" (older system): the read-only first checks that apply and the dry run share
  (`preflight`): revision, the command's own rules, the no-op question.
- "restore door" (older system): the reader that opens a saved document; after every applied
  command the result is also handed to it, and a state it refuses is refused.
- "transaction" (older system): a numbered group of commands that becomes one undo item
  (card M). "yielding transaction": the typing burst's transaction, closed by the first write any
  other door makes that the document accepts.
- "withdrawal" (older system): reversing what a refused group had already committed, written
  under the group's own transaction, not as a person's undo.
- "lane entry" (browser window): one queued unit of work in the window's single write queue.
  "step": one request inside a lane entry.

## L93. Could a caller ask what a change would do without making it?

### Older system: yes, for any one command, and in several special places

The general trial [code: `service.rs`]:

- `CommandService::dry_run` takes a revision the caller names and one command, and answers
  for that one command. How it is done, steps in order:
  1. Run the prologue: the revision check, the command's own checks, the rules for new
     authoring, and the no-op question. This is the same function the real apply calls.
  2. If the prologue refuses, that refusal is the answer; no copy is made.
  3. If the command would change nothing, "accepted, no-op" is the answer; no copy is made.
  4. Otherwise build a candidate and really apply the command to it through the same apply
     path, restore-door judgement and journal encoder included. A refusal there replaces the
     prologue's acceptance. The candidate is then dropped.
- So it is done on a copy where the command would change something, and by shared checking
  code otherwise. It is never done by doing and then undoing on the live document.
- `CommandService::dry_run_diff` uses the same candidate and adds a comparison of the two
  states [code].
- Both are reads: the service is borrowed without change rights [code].

Special trials and previews [code unless marked]:

- Group trial: `judge_group` (private to the crate) applies every member of a group in order on
  ONE candidate, so each meets the state its predecessors leave; the first refusal is the
  answer. Its one caller is the group door `apply_as_one_undo_item` (L95).
- Picture edit (asset edit stack, with optional rebind of figures): `prepare_asset_edit` builds
  the whole change on a candidate and records the basis it was made on; `commit_asset_edit`
  then checks that basis and makes the candidate's document the live one. Prepared and
  committed inside one call of the asset-edit door (`asset_doors.rs`).
- Generated lists: `projected_rows` (rows without writing) and `trial_settle` (the whole
  bounded settle on a throwaway copy). Card K, L60, names both and their tests. Neither has a
  caller outside tests [code: grep of every `pubapp-*` source].
- Linked-data refresh: `plan_refresh`, separate code that proposes per-field outcomes; not wired
  to the document (card K, L60 item 6).
- Data merge: the binding report, separate code that reads placeholders against the dataset
  (card K, L60 item 5). The merge run itself really applies each row and then walks it back
  through undo; it is a production run, not a trial (card K).
- Scan (OCR): `POST /api/p6/scan/propose` recognises a page and answers what a person would be
  asked to accept, writing nothing; `scan/accept` applies what the person sends back. Separate
  code; nothing links the two (no proposal id) [code: `scan.rs` module and function docs].
- Rescue restore: the rescue file's records are first replayed whole on a candidate and the
  reached state hash compared with the one the file records, before the live document is
  touched [code: `persistence/mod.rs`; P8-669 named in the comment, closed].
- Imports (IDML, PDF, DOCX): the file is read into a plan before anything is applied, but the
  plan is not offered alone; plan and apply happen in one request [code: `assets.rs`]. Not a
  caller's trial.

Ways a caller reached the trial from the browser window [code: `routing.rs`]:

- 2 preview routes: `POST /api/p6/template/apply/preview` (applying a design) and
  `POST /api/p6/shape/geometry/preview` (moving or resizing one shape). Both call
  `dry_run_diff`. Both are classed as reads.
- The window asks the template preview when a design is chosen (`previewApply`, not awaited,
  never blocking the button) and asks the shape preview before committing a one-shape move or
  resize (`previewedShapeGeometry`) [code: `library.js`, `properties.js`].
- The multi-shape move does NOT preview per member; a code comment says so on purpose
  [code: `design.js`]. No preview was found for any other request kind (searched the route
  table for every path with preview, plan, dry, trial, report or check).

Tests proving trial and real change agree [test]:

- `pubapp-doc/tests/model.rs`, `a_dry_run_answers_exactly_what_the_apply_then_does`: 5 commands
  (an ordinary accept, an accepted no-op, refused by a domain rule, refused for naming nothing,
  refused for hosting a frame), each dry-run then applied against the same revision; compares
  accepted or refused, the refusal's own variant, no-op, what it retires and which stories
  recompose.
- Same file: `a_dry_run_changes_nothing_at_all` (state hash, revision and undo depth unmoved,
  over 2 passes), `a_dry_run_tells_an_accepted_no_op_from_a_change_and_from_a_refusal`,
  `a_dry_run_refuses_a_stale_revision_the_way_the_apply_would`,
  `a_dry_run_diff_predicts_the_parts_the_apply_then_moves`,
  `a_dry_run_diff_takes_no_candidate_for_a_refusal_or_a_no_op`,
  `a_dry_run_names_the_constraints_an_edit_would_break`.
- `pubapp-doc/tests/closure.rs`, `both_previews_report_the_restore_doors_refusal`: 7 built
  holes, each previewed by both previews as the restore door's refusal, then applied and
  refused with the same refusal.
- `pubapp-harness/src/tests.rs`, `the_apply_preview_answers_what_the_apply_does_and_writes_nothing`:
  the template preview and the template apply give the same status and words for a missing
  design, the same acceptance for a real one, and "no-op" on a second apply.
- `pubapp-harness/src/tests/gestures.rs`, `a_boolean_consuming_an_absent_shape_moves_no_revision`
  and `a_strength_change_refused_at_its_second_member_moves_no_revision` hold the group trial.
- `pubapp-doc/src/command/service.rs`, test module `prepared_asset_edit_tests`, holds the
  prepared asset edit (names under L94).

Faults that made trial and real change differ:

- P8-576 (SHOULD FIX; not in the sweep, Closed 2026-10-03 at `0349681` per its row): the dry run
  answered from the prologue only, and the dry run diff, when its candidate was refused,
  returned the prologue's acceptance; so all 7 holes were previewed as accepted and then refused
  by the apply, and both window previews would have offered a confirmation the confirm refuses
  [note]. Caught by `both_previews_report_the_restore_doors_refusal` [note + test].
- P8-589 (SHOULD FIX; not in the sweep, Closed 2026-10-03 at `97e8d37` per its row): before the
  group trial, a group refused at a later member committed, journaled and rolled back its
  earlier members, so a refused Boolean moved the revision by 4 and grew the journal, and a
  refused strength change moved it by 2 [note]. Held by the two `gestures.rs` tests above [note].
- Gaps the code states, with no ledger row found:
  - The dry run is the command service's verdict, not the saving layer's: refusals the saving
    layer makes before the service (asset registration, composition support) are not previewed,
    and the disk is never judged [code: `dry_run` doc].
  - The template preview judges only the design command. The follower commands (page and frame
    geometry) are listed by kind only, "without claiming the follower would be accepted"; the
    real apply judges design and followers together as one group [code: `templates.rs`].
  - Several commands previewed one at a time are each judged against the present state, not
    the state the previous one would leave; the doc calls the second answer approximate
    [code: `dry_run` doc].
  - A candidate mints ids, but they are not the ids the real apply will mint, and the dry run
    reports none [code].

### Newer engine: one preview only, for a picture's new source file

- The engine (`verity-engine`) and the journal (`verity-journal`) offer no way to ask what an
  action would do without taking it: `apply` and `Journal::take` change the project or refuse
  [code]. Searched both crates for dry, trial, preview, candidate, would, propose, simulate,
  prepare and check-only functions; found none offered to a caller.
- Inside the engine, changing functions check every rule before changing anything, and a change
  needing ids of several kinds asks the id maker about each kind first (`ids_can_be_made`,
  `IdMaker::can_make_next`), so a refused change uses no id. This is not offered as a trial
  [code: `chains.rs`, `ids.rs`].
- The window's one trial: updating a picture to a source file whose saved crop does not fit the
  new image. `compare_crop` reads the new file and answers the saved crop and the proposed crop
  as numbers and as two small images, without changing anything; the Update then has to name
  the new file's digest. Separate code that foretells; not a copy of the project. Card J, L58,
  gives the full behaviour [code: `pictures.rs`].
- Test: `native_pictures_keep_their_storage_choices_geometry_and_witness_across_save_as`, in
  module `verity_shell::native::new_engine::tests` [test]. No fault making this preview and the
  Update differ was found (searched the ledger for picture preview rows).
- `verity-layout/src/preview.rs` holds a provisional layout of one region, made to be shown before
  the settled one. It previews drawing, not a change to the project, and is outside this card. At
  this commit no route of the program reaches it: every session the program opens has a Typst
  composer, and the one path that asks for a preview is taken only without one. Its tests still run
  (corrected 2026-12-10 by cross-check) [code: `place_by_route`; text card 5, L145].

## L94. What a trial answered, and what bound it to the state it was made on

### Older system

What the dry run answered [code: `outcome.rs`]:

- Either "refused", carrying the very refusal the apply would give (its variant, not a
  sentence), or "accepted" with: whether it is a no-op; what it would retire (layout, geometry,
  presentation); which stories would need composing again; and which layer, if any, protects
  the thing touched (the document would still apply it).
- It mints nothing and predicts no id [code doc].
- The dry run diff adds: which parts of the document would change (absent, not empty, when no
  candidate was built), the declared constraints the change would newly break (with the
  sentences the report would carry), and those it would clear. A constraint broken before and
  after is in neither list [code].
- The template preview reply also gives counts per kind of thing: added, removed, changed,
  reordered, moved, resized, other; the follower kinds; and the trim check [code].
- Losses: no dry run answers a loss. The importers report losses only after applying (as named
  losses in the reply). The scan proposal answers its losses with the proposal, before
  acceptance [code: `scan.rs`].

What bound a trial to the state it was made on [code]:

- `dry_run` takes the revision the caller names. A stale revision is refused exactly as the
  apply would refuse it, in the words "the command expected revision" then the named number,
  "and the publication is at" then the current one.
- The 2 HTTP preview routes pass the service's OWN current revision, not one from the caller,
  and are classed as reads that need no revision. Nothing is reserved and no lock is kept after
  the reply. A later commit is a separate request carrying its own expected revision; if the
  document moved, the ordinary revision gate refuses it. The shape preview's parked question,
  once confirmed, sends the commit as a new lane entry [code: `shapes-rail.js`].
- The prepared asset edit records and re-checks, before publishing: the document's id, its
  revision, its state hash, the id counters, the save policy, whether it is journaled, the
  selection and the composition-input revisions. Any change gives the refusal named
  "prepared asset edit basis" with the words "the document, identities, policy or session basis
  changed after preparation", and nothing changes. An open transaction is refused first. Tests
  in `service.rs`, module `prepared_asset_edit_tests`:
  `preparing_an_asset_action_preserves_ids_redo_selection_and_locality_then_publishes_once`,
  `a_moved_prepared_asset_basis_preserves_the_complete_live_service_and_ids`,
  `an_open_or_exhausted_asset_group_refuses_before_consuming_live_identities`,
  `asset_group_journal_framing_is_judged_before_any_live_publication` [test names].
- Imports: the file is read without the document lock; before applying, the door checks that
  the package folder, the document's id, its revision and its state hash are those captured at
  the start. If not, it refuses as a conflict: "the document changed while the IDML file was
  read; nothing was imported; retry against the current document" (DOCX and PDF name their
  format in the same place). Test: `an_import_read_holds_no_app_lock_and_refuses_a_changed_target`
  in `pubapp-harness/src/tests.rs` [code + test].
- The rescue restore binds its scratch replay to the state hash the file records; a mismatch is
  refused (`RescueDoesNotReproduce`) [code].
- The scan accept is bound to nothing: it applies whatever body comes back [code doc].
- A file changing between trial and real change: only the import and rescue bindings above
  touch files; for the asset edit, the bytes are staged into a copy of the registry during the
  trial [code: `asset_doors.rs`]. No other file binding was found.

### Newer engine

- The picture preview answers the saved crop, the proposed crop, both small images and the new
  file's digest [code: `CropComparison`].
- Bound to the file: the Update names the previewed digest. If the file's bytes changed after
  the preview, the Update is refused: "The replacement changed after preview. Review its crop
  again." If the saved crop does not fit and no preview was accepted: "The saved crop exceeds
  this image. Preview the update to review and accept the new crop." [code: `pictures.rs`;
  test named in L93].
- Bound to the document's state: not found. Of the window's picture works, only Rotate carries
  the showing's stamp and is refused when it is out of date; the Source (Update) work carries
  none [code: `edit_picture` in `new_engine.rs`].

## L95. Several requests asked for as one step

### Older system: the server's transaction

From the caller's side there were three ways [code]:

1. A server door that groups by itself. `apply_as_one_undo_item` is called at 6 sites: applying
   a design (3 sites, through `apply_design_and_geometry`: template apply, template mint and
   apply, page resize with reformat), the term rollover, the Boolean outline that consumes its
   second shape, and the layer strength change.
2. A door that opens a transaction around its own work: the imports (IDML, DOCX, PDF), the
   scan accept, the import flow's extra pages, each data-merge row, the note door, the
   generated-list settle, the seeding of fixture figures.
3. The typing burst: a yielding transaction held open across many text requests; it settles
   itself after 24 accepted splices or after an idle pause (card N).

No route let the browser window open or close a transaction itself (searched the route table
and `engine.js` for begin, end and transaction) [code].

The group door `apply_as_one_undo_item`, steps in order [code: `template/apply.rs`]:

1. Judge the whole group on one candidate (`judge_group`). A refusal is returned as "unchanged":
   no revision, no journal record, and an open typing burst is not closed.
2. Open the transaction (this first closes a typing burst that is open). If another transaction
   is open it is refused: "txn-" plus the four-digit number, then "is already open;
   transactions do not nest".
3. Apply each member in order, each against the current revision.
4. If a member is refused (by what the candidate does not judge: the saving layer's own checks):
   close the transaction; if any member had committed, withdraw it under the same transaction
   and drop the redo entry the withdrawal made; return "unchanged". If the withdrawal itself is
   refused, return "stranded" with the words: the subject's name, "could not be applied (", the
   refusal, "), and the part of it that had already been applied could not be reversed (", the
   undo's refusal, "); ", and the subject's inconsistency sentence.
5. If a member's disk write fails: close the transaction and do NOT reverse; later members do
   not run. The doc names this "partly applied and not durable", one undo item.
6. Close the transaction. A disk failure here is "not durable"; any other failure is
   "stranded": the subject's pair name, "were both applied but could not be closed into one
   undo item (", the refusal, "); undo will not restore both together".

If one in the middle was refused:

- Group door: all undone; since the group trial, nothing at all is written [code; note P8-589].
- The doors in way 2 do NOT reverse. A refused import command becomes a named loss and the
  import goes on; the accepted part stands as one undo item [code: `apply_plan` doc]. The scan
  accept keeps the refused prefix applied, as one undo item [code comment]. The note door, the
  settle and the import flow close the transaction and return the refusal with the earlier
  commands standing [code: `notes.rs`, `generated_list.rs`, `assets.rs`]. A crate-private
  `all_or_nothing` puts everything back, used for the rescue restore only [code].
- Faults: P8-57 and P8-58 (not in the sweep, Closed per their rows): the refusal path once
  reported a half-applied design, and its reversal was left on the redo stack [note]. P8-721
  (not in the sweep, Closed per its row): an undo after reopening joined the step it undid
  [note; the withdrawal comment in `apply.rs`]. EX-23 (register): the asset-edit and Fountain
  import doors were not atomic; the asset-edit door is now prepared on a candidate [note + code].
  Fountain import: not read for this card.

Could a reader see the half-done state?

- Within one server request, no: every routed door runs holding one document lock
  [code: `routing.rs` comment].
- A typing burst: yes; every splice is applied and readable at once; the transaction only groups
  undo (card N).
- Several requests from the window (L96): yes; each is its own request and its own state.

Could a group hold a group? No. Transactions do not nest; a second open is refused (words
above) [code: `TransactionError`]. A replayed record joins the transaction its record names;
replay opens none [code: `history.rs`]. (Shape groups inside shape groups are another matter:
card H, L51.)

Limit on a group's size:

- Number of members: no limit found (searched `begin_transaction`, `History::record`,
  `apply_as_one_undo_item`) [code].
- Each member's journal record is held to a per-record ceiling, by default 8 MiB; over it is an
  error (the journal encoder's refusal), judged inside the candidate [code].
- The undo budget (500 undo items, 768 KiB) counts undo items, not members, and never removes
  the newest item even when one item alone is over the byte budget [code: `truncate`].
- Number of groups: the transaction counter is 32 bits. Opening a transaction
  (`CommandService::begin_transaction`) adds one with a plain add and no check, so at the
  largest value it would **panic** in a debug build and **wrap** in a release build (no
  overflow-check setting in any `Cargo.toml`, card F, L41); no test reaches it (not found:
  searched `pubapp-doc` tests and the service's test modules) [code: `service.rs`, `ids.rs`].
  The checks that refuse at the largest value (an error, "the transaction identity space is
  exhausted" or an undo refusal) sit only on undo and redo, the rescue's new groups and the
  prepared asset edit [code; test `p8_767_exhausted_reversals_preserve_the_minter_and_service_state`
  in module `transaction_exhaustion_tests`]. P8-767, open per the sweep.
- Tests [test]: `pubapp-doc/tests/history.rs` `a_transaction_of_many_commands_is_one_undo_item`;
  `pubapp-doc/tests/persistence.rs` `a_replayed_transaction_stays_one_undo_item`,
  `a_withdrawn_step_and_its_withdrawal_reopen_as_one_item_that_changes_nothing`;
  `pubapp-doc/tests/template.rs` `a_legal_apply_and_resize_commit_as_one_undo_item`,
  `a_disk_failure_after_a_committed_member_is_not_a_refusal`; the `gestures.rs` tests in L93.

### Newer engine: no grouping

- Grouping of several changes as one undo step: not found (card M, L69). Each action is its own
  journal record and its own undo step [code: `Journal::take`].
- The window's typing request carries several typing intents in one request
  (`TypingBatch`). Steps in order [code: `apply_typing`]:
  1. Refuse the whole request if the showing it was made against is out of date (`Stale`), the
     text is missing, or the place is past the end.
  2. Take each intent in order as its own action and record.
  3. At the first refused intent, stop; the intents before it stand and are published.
  4. Answer with the accepted reports and the refusal side by side, and one new showing.
  The test `typing_uses_the_accepted_caret_in_order_and_places_once` sends 6 intents, of which
  the 5th is refused: 4 are kept, the 6th is never taken, and the showing's stamp moves by 1
  [test]. Undo then takes back one intent at a time (card M, L69).
- A group inside a group: not applicable. Size limit on a batch: not found (searched
  `new_engine.rs` for a limit on intents); a full journal refuses with an error
  (`JournalFull`) [code].

## L96. Acts the window made as several separate requests

### Older system, the browser window

How such an act runs [code: `projection.js`, `runP6Steps`; note: P8-589]: every listed act
except 3 (numbers 15 to 17 below) is ONE lane entry; its steps run in order; each step's
request names the revision carried from this tab's own earlier steps; at the first refusal no
later step is sent, the window re-reads the document once and says the refusal once. The steps
before the refusal stay applied, each its own undo item, so one undo takes back only the last
step. The P8-589 row calls this residue open in register row EX-51: "they stop, but are not
atomic".

The acts, 17 in all [code]:

1. Delete of a multi-selection: one delete per shape. Left: the shapes before the refused one
   are deleted.
2. Group (toolbar): mint a container, then adopt each member. Fails at its first request, so
   nothing is made: the mint lacks fields its door requires. P8-595, open per the sweep [note].
3. Ungroup (toolbar): release each child, then delete the container. Fails at its first release
   (a place of minus 1 is sent). P8-595, open per the sweep [note].
4. Align (6 edge buttons): one geometry request per moved shape. Left: earlier shapes moved.
5. Distribute (2 directions): as align.
6. Moving a multi-selection by dragging: one geometry request per member; no per-member
   preview. Left: earlier members moved.
7. Shift+D duplicate: add the shape, then apply its style, then its picture. Left: a copy
   without its style or picture.
8. Starting a thread from an unchained frame: make a chain, then set its frames. Left: an
   empty chain.
9. Drawing a text frame: add a frame, then set its bounds. Left: an unbounded new frame.
10. Drawing a frame and linking it into a thread: as 9, then set the thread's frames. Left: a
    drawn frame outside the thread.
11. Redefining a style from a block: set the style's type, then clear the block's override.
    Left: the style changed and the block still overriding.
12. Copy furniture to another page: for each item an add, then its style and picture; for each
    group, adds, a container, then the adoptions. P8-596, open per the sweep: the adoptions
    after the first are posted in a loop inside ONE step, so from the third member on they name
    an out-of-date revision and are refused, leaving a partial group [note].
13. Duplicate page: add the page, then all of 12. Left: the page and whatever furniture landed.
14. Overprint toggle on a multi-selection: one request per shape. Left: earlier shapes toggled.
15. A design applied to a new variant: the variant is created in its own lane entry, then
    geometry, posture and trim are set by 3 requests in a second entry, stopping at the first
    refusal (`applyTemplateToVariant`). Left: a variant with part of the design.
16. Variant geometry then trim (`properties.js`): 2 requests in one entry. Left: the geometry
    without the trim. P8-244 (not in the sweep, Closed per its row) was this pair refused for an
    out-of-date revision [note].
17. Library import of several designs: one lane entry per design; a refused one is counted and
    the loop goes on. Left: every design but the refused ones, each its own undo item. P8-243
    (not in the sweep, Closed per its row) was every entry after the first being refused [note].

Acts that WERE several requests and are now one [note + code]:

- The Boolean (outline, then delete the second shape): P8-589, Closed 2026-10-03 per its row. A
  refused outline had still deleted the second shape. Now one request, one group.
- The layer strength change (protect, then lock): P8-590, Closed 2026-10-03 per its row. Locked
  to protected ended open. Now one request, one group.

Tests [test names in `pubapp-harness/web/harness.test.mjs`]:

- Stopping at the first refusal is caught by: "gestures: a multi-step gesture stops at its
  first refusal" (the shipped Ungroup), "gestures: runP6Steps resolves false at the first
  refusal and asks no later step", "gestures: a template applied to a variant stops at its
  first refused variant/set", "gestures: a refused Boolean outline consumes nothing",
  "gestures: a refused strength change sends nothing after the refusal".
- Revision carrying between steps: "stamping: a gesture's revision moves only with this tab's
  own acknowledged writes" (P8-593, not in the sweep, Closed per its row) [note].
- That the earlier steps stand and need one undo each: none caught it; named only in the
  P8-589 row and register row EX-51 [note].
- P8-596: none caught it; found by review (card H, L52) [note]. P8-595: none caught it; the node
  case passes over it with an invented field [note].

### Newer engine

- Acts made as several separate requests: not found. The window's changes go one action per
  request, except typing, which is one request holding several intents (L95). Searched
  `new_engine.rs` and `model.rs` for batches; the one batch is `TypingBatch`.
- What a refusal leaves for typing: the accepted intents before it, each its own undo step;
  caught by `typing_uses_the_accepted_caret_in_order_and_places_once` [test].
