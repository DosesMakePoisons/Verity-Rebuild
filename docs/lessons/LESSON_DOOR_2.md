# Lesson card Door 2: checking and refusing

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design
Commit: a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9 (main; read with git show / git grep at HEAD)

What I read:
- pubapp-doc/src/command/errors.rs (the refusal enum and its sentences), validate.rs, no_op.rs,
  perform.rs, service.rs (apply, apply_for_persistence, preflight, dry_run, judge_group,
  apply_inner, perform_candidate, judge_candidate, all_or_nothing and its test),
  outcome.rs (TransactionError, unperformable_here), commands/mod.rs (the Rules trait)
- pubapp-doc/src/model.rs (OffGrid), pubapp-doc/src/persistence/mod.rs (DurableDocument::apply
  and its siblings), persistence/error.rs (DurableMutationError)
- pubapp-doc/src/template/apply.rs (ApplyRefusal, apply_as_one_undo_item)
- pubapp-vocabulary/src/ids.rs (Revision)
- pubapp-harness/src/reply.rs (Reply, RouteError, status, remedy, parts),
  http/routing.rs (RouteClass, currency, currency_gate), gesture_routes.rs (one route's apply),
  core/edit.rs (the native window's door into the older system), wire.rs (error_json)
- pubapp-harness/web/engine.js (post, wireJson, typedNumber), projection.js (runP6Steps,
  recoverP6Projection), p6.js (p6Change, p6ErrorMessage), and the headers of
  repro_multi_delete_guard_aspect.test.mjs and repro_read_only_state.test.mjs
- verity-engine/src/action.rs (Action kinds, apply, Refused), project.rs (header, ProjectError,
  rename_docket, move_page), chains.rs (ChainError), tables.rs (TableError), ids.rs (IdError)
- verity-journal/src/journal.rs (take, TakeRefused, move_history), history.rs (HistoryRefused)
- verity-shell/src/native/typing.rs (TypeRequest, TypeRefusal), new_engine.rs (apply_typing,
  take, act, edit_picture, move_history, two tests), worker.rs (Job), model.rs (ActRefused, one
  test), edit.rs (header)
- Test names by git grep in pubapp-doc/tests, pubapp-doc/src, pubapp-harness/src, verity-*
- PUBAPP_OPEN_FINDINGS.md rows P8-57, P8-140, P8-180, P8-199, P8-225, P8-238, P8-244, P8-351,
  P8-48, P8-576, P8-577, P8-578, P8-580, P8-581, P8-586, P8-589, P8-594, P8-595, P8-596,
  P8-660, P8-663; the saved ledger sweep output
- Earlier cards: LESSON_DOCUMENT_E (L40), F (L41), H (L49, L52), LESSON_RECORD_M, O, Q

This card holds no old code.

Sources: [code] read from source at HEAD; [test] read from a test's name, body or doc comment;
[note] read from a ledger row or a source comment that states a history or a reason.
Ledger status is given as the sweep reports it: "open per the sweep" means the row is listed in
the sweep's open section; "closed per the ledger" means the sweep does not list it and the row
stands in the ledger's closed section.

Old words used below, once each:
- "command" (older system): the smallest change a caller could ask of a document; 125 kinds
  [note: validate.rs header; card L]. "action" (newer engine): the same, 27 kinds counted in
  the kind list in action.rs [code].
- "revision" (older system): a 64-bit count of the document's state, raised by one on each
  accepted change, shown as "r" and the number [code: pubapp-vocabulary ids.rs].
- "currency" (older system): the rule that a change names the revision it was made against
  (card Q). The request field is called "expected" [code].
- "no-op" (older system): a command that is accepted and changes nothing [code: no_op.rs].
- "candidate boundary" (older system): a snapshot taken before a command is carried out, put
  back if any later judge refuses [code: service.rs apply_inner].
- "restore door" (older system): the reader that opens a saved checkpoint; its judgement is
  asked of each changed state before the change is kept [code].
- "lane" (older system's browser window): the browser's one queue of requests to the server.
- "showing" (newer engine's native window): one exact value of the document the window was
  shown, with a stamp counting the values shown [code: verity-shell].
- "protection" (older system): a softer layer mark than a lock, meant to make the window ask
  before a change [code].

## L89. What was checked before a request was carried out, and in what order

### Older system (pubapp-doc, with pubapp-harness in front)

Order inside the document (CommandService), as the service states it and as the code runs
[code: service.rs apply and preflight; note: their doc comments]:
1. Revision: the expected revision must equal the publication's; else StaleRevision.
2. Domain rules, read-only: first the layer lock, once for every command (LayerIsLocked),
   then the command's own validate rule in its own module under commands/ [code: validate.rs].
   Target existence (the NoSuch family), values in range, and the "no cascades" checks of
   card E L40 are all here, each in the command's module.
3. Only for a fresh request (not a replay or an undo): what a block's kind can carry
   (AxisNotCarried) and rules made for new authoring only [code: preflight; note: P8-355].
4. The no-op test (see L92). A no-op returns here.
5. Revision room: a revision at its largest value is refused (RevisionExhausted). It sits
   after the no-op test so a no-op is never refused for want of a revision [note: preflight].
   The revision count stops at its limit (saturating) and the change is refused: an error, not
   a wrap or a panic [code: Revision::next].
6. Inside the candidate boundary: the inverse is captured, then the command is carried out
   ("perform"); a value the grid cannot hold or a lookup validation did not establish is
   refused as Unperformable [code: perform_candidate, OffGrid].
7. After perform, two judges of the changed state: the restore door's reader
   (RestoreDoorRefuses), then, for a document with a journal, the journal's encoder and its
   size ceiling (JournalRefuses) [code: judge_candidate]. A replay is performed and not
   judged [code].
8. On any refusal at steps 6 to 7 the snapshot (publication, id maker, selection) is put back
   [code: apply_inner doc; test: pubapp-doc/tests/model.rs a_refused_command_changes_nothing].

Checks in front of the document, in order [code]:
- The browser window (pubapp-harness/web) refuses before sending: a body holding a non-finite
  number (wireJson, EX-53), a typed number that is blank, not decimal or not whole
  (typedNumber), and, since O-25, any change while the tab's last save state says the
  document takes none (runP6Steps) [code: engine.js, projection.js].
- The harness route class: every route is classed, and a Mutation route passes the currency
  gate before its handler reads the body: no expected field is 400, a wrong one is 409. The
  gate runs under the same lock as the apply [code: routing.rs currency, currency_gate].
- The handler: body parse and unknown keys (400), building the command (400), and some
  routes' own state checks (409 RouteError::Conflict, e.g. a named asset that is not there)
  [code: gesture_routes.rs, reply.rs]. Routes then hand the document the current revision,
  read under the lock, so step 1 above cannot fail from these routes [code: gesture_routes.rs
  line near the apply].
- The durable document (DurableDocument::apply): writable or not (NotWritable, 403), the
  command's asset references, and composition support, then the service [code:
  persistence/mod.rs apply].
- After the service accepts: the disk. A disk failure is not a refusal; the edit stands in
  memory and the reply is 202 with durable false [code: reply.rs; note: template/apply.rs].

Was every check finished before anything changed?
- For one command: yes since the candidate boundary; steps 1 to 5 read only, and 6 to 7 put
  back what perform wrote [code]. Faults on the way there:
  - P8-577 (MUST FIX, closed per the ledger): perform panicked after writing part of a
    command, so the live document diverged from its package [note].
  - P8-578 (SHOULD FIX, closed per the ledger): a command the service committed was then
    refused by the journal, and the edit was lost on reopen; now step 7 [note].
  - P8-576 (SHOULD FIX, closed per the ledger): both previews accepted a command the apply
    then refused at the restore door [note].
  - P8-238 (MUST FIX, closed per the ledger): a locked layer did not refuse three commands,
    because the lock's list ended in a wildcard [note]. Held now by
    a_locked_layer_refuses_every_command_that_changes_a_member [note: validate.rs comment].
- For a group sent as one request: since commit 97e8d37 the whole group is judged on one
  cloned candidate first (judge_group), so a group the document refuses commits nothing; a
  later refusal the candidate does not judge (asset registry, composition support, disk) is
  undone [code: apply_as_one_undo_item; note: P8-589]. If that undo itself fails the reply is
  Stranded, 500 [code: ApplyRefusal]. Tests: pubapp-harness/src/tests/gestures.rs
  a_boolean_consuming_an_absent_shape_moves_no_revision and
  a_strength_change_refused_at_its_second_member_moves_no_revision; pubapp-doc
  service.rs a_group_refused_part_way_leaves_the_service_as_it_stood [test].
  Earlier fault: P8-57 (SHOULD FIX, closed per the ledger): a design applied and the page
  move refused left the design applied and the caller told 409 [note].
- Requests that could be refused part-way and leave a half-made change:
  - The browser's multi-request gestures (delete, group, ungroup, align, distribute,
    multi-move, duplicate, thread start, frame draw, style redefine, copy furniture,
    duplicate page, overprint toggle, the template's variant triple) stop at the first
    refusal but keep the steps already accepted, each its own undo item [note: P8-589
    residue]. P8-589 itself (SHOULD FIX, closed per the ledger): a refused Boolean outline
    still deleted the second shape (the door list's earlier answers, L42, L47, L52).
    P8-596 (open per the sweep): copy furniture stops at the third group member (card H
    L52). P8-244 (MUST FIX, closed per the ledger): two mutations posted with the revision
    from before the first; the second was refused and the document half-applied [note].
  - The picture edits door (SetAssetEdits and its kin) runs without a transaction and
    compensates by undo, so a refusal still moves the revision and journal and leaves a
    redo: P8-594 (open per the sweep) [note].
  - A rescue restore uses all_or_nothing, which puts everything back [code].

Locks [code]: the layer lock (step 2); the harness's one document lock, under which currency
and apply run; a merge run that owns the document refuses other writers ("a merge run owns
the document", card Q). P8-351 (open per the sweep): the merge run counts undo items under
one lock and spends the count under a later one, so a concurrent edit is walked back [note].

Checks only a window made (older system):
- Protection: the document computes which layer protects a command's subject but never
  enforces it; only the browser asks a question before posting [code: validate.rs
  protected_subject doc, "It is read and never enforced"]. Fault: P8-663 (open per the
  sweep): the multi-shape Delete guarded an aspect no layer can carry, so it never asked;
  reproduction pubapp-harness/web/repro_multi_delete_guard_aspect.test.mjs [note, test].
- Non-finite numbers and typed-number shape: browser only; its comment says the server needs
  no twin because JSON cannot spell a non-finite number [note: engine.js].
- The read-only save state is checked by both: the browser stops the gesture, the document
  refuses NotWritable [code].

### Newer engine (verity-engine, verity-journal, verity-shell native)

- One way in: an action goes to action.rs apply, which calls the one Project function it
  stands for; each function checks every rule before it changes anything, so a refused action
  leaves the project as it was [code: action.rs, project.rs headers; card E L40]. Test:
  verity-package/src/tests.rs a_refused_shape_changes_nothing_and_uses_up_no_id [test].
- Order inside one function, e.g. renaming a docket: the docket exists, then the name's
  shape (blank, control character, length limit of 200 characters after trimming), then the
  name not held by another docket [code: rename_docket]. An exhausted id counter is refused
  (IdRefused), never wrapped, and moves no count [code: ids.rs; card F L41].
- Before the engine, the journal: a journal whose record number cannot count further refuses
  (TakeRefused::Full) and the action is not sent to the engine [code: journal.rs take].
- Before the journal, the native session (verity-shell): a pending layout choice, then for
  typing the expected showing, the text's frame, the caret place, then each typed intent in
  turn; for history, the expected showing [code: new_engine.rs apply_typing, move_history].
- Part-way: a typing batch is not all or nothing. If an input is refused after one was taken,
  the taken prefix stays and comes back with the refusal; the rest of the batch is dropped
  [code: typing.rs TypeApplied doc; new_engine.rs apply_typing]. Card M: each intent is its
  own record and undo step.
- Lock: none found in verity-engine (grep for lock, locked, protect in verity-engine/src);
  only the document thread changes the project [note: new_engine.rs comment]. Card Q: no
  package lock.
- Checks only the window or session made: the typing checks above (MissingText, BadOffset,
  TooMuchText, RevisionExhausted) and the refusal of a plain picture-edit action ("Use the
  picture controls to prepare image data.") are the shell session's, not the engine's
  [code]. The window itself holds back a queued panel edit or print profile whose stamp is no
  longer the one shown (L91) [code: model.rs]. Card E L40: Project::check is not called on
  open.
- Faults: none found on the ledger for the newer engine's checking (grep of the open section's
  rows naming verity-engine, verity-shell or verity-journal; those found are about drawing,
  zoom, pictures and import, not about refusing a change).

## L90. What form a refusal took, how many, and where the words were made

### Older system

Form [code]:
- In the document: a typed value, CommandError, with one variant per condition and no
  catch-all string variant [note: errors.rs header]. Most variants carry the thing in the way
  (an id, a byte place, a count). The words are made in one place, its Display, in
  pubapp-doc/src/command/errors.rs.
- Counted at HEAD: 157 CommandError variants [code: counted in the enum]. Beside it:
  TransactionError 2, UndoError 5 (card M gives their words), DurableMutationError 5
  (Command, Undo, Transaction, Persistence, NotWritable).
- In the harness: RouteError, 7 variants (Malformed, Conflict, Mutation, Asset, Stranded,
  TextLane, Rescue) [code: reply.rs]. One function maps a variant to a status: Malformed 400;
  Conflict 409; a document refusal 409; NotWritable 403; Persistence 500; Stranded 500; text
  lane 409; rescue 400 or 409 [code: RouteError::status]. One function maps a variant to a
  "remedy" sentence [code: remedy, mutation_remedy].
- On the wire: a body with ok false, the sentence under "error", the remedy under "remedy",
  and for the text lane and rescue a stable code too [code: Reply::parts, wire::error_json].
  The text lane's codes are "text-sequence-gap" and "text-session-superseded" [code].
- In the browser: "Refused: " then the sentence, then " -- " and the remedy when there is
  one [code: runP6Steps, p6ErrorMessage]. The browser's own checks use the same "Refused: "
  head with their own words [code: chrome.js and panels].
- The native window over the older system: an EditRefusal of a code and a sentence; for a
  harness reply the code is the reply's code or else the status line [code: core/edit.rs].

Where the words were made:
- Document refusals: one place (errors.rs Display); the harness passes them verbatim [code:
  gesture_routes.rs comments; reply.rs].
- Harness refusals: written at each route. Counted outside tests: 190 Malformed and 44
  Conflict constructions, 4 Stranded [code: git grep count]. Some doors still write a status
  to the socket themselves; RefusalKind (6 kinds) is the newer path [note: reply.rs].
- Browser refusals: at each site.

One cause, different words by way in:
- A stale revision has two sentences. The document says "the command expected revision rN
  and the publication is at rM"; the harness gate says "the request expected revision rN and
  the publication is at rM" [code; N and M stand for numbers]. The remedies differ too:
  a document refusal carries "change what the message names, or undo, and try again", a
  route Conflict carries "reload the document; what this names is not what it holds" [code].
  From the routes only the gate's sentence is reachable (L89) [code].
- The revision at its limit: "publication revision rN is exhausted; no further state change
  is safe" [code: errors.rs].

Refusals that name no cause, or two causes under one name [code]:
- Unperformable: "the command cannot be performed: FACT (DETAIL); nothing changed", where
  FACT is either a geometry name or, from unperformable_here, the source file and line of the
  check, and DETAIL is another type's debug text [code: outcome.rs, model.rs OffGrid].
- RestoreDoorRefuses and JournalRefuses each stand for every rule of another door, told apart
  only by the carried code and detail [code]. Card O: many checksum refusals share one code.
- RouteError::Conflict carries only a sentence for every route-level conflict; by design
  "there is no variant to carry" [note: reply.rs].
- Status 409 is shared by a stale revision, every document refusal, route conflicts, the text
  lane and a rescue that does not belong [code].
- LayerIsLocked writes the item in the program's debug form [code: errors.rs].
- The native core's fallback sentence "the document declined the operation" when a reply
  carries none [code: core/edit.rs].
- Tests that each refusal carries its own name: pubapp-doc/tests/model.rs
  the_container_refusals_each_carry_their_name, the_variant_refusals_each_carry_their_name;
  tests/history.rs each_cascade_refusal_names_its_own_reason (card E) [test].
- Fault: P8-224 (closed per the ledger): a lost gesture, a refused gesture and an accepted
  no-op printed identically in the browser suite [note].

### Newer engine

Form [code]:
- The engine gives back Refused: the action's kind (for code, not shown) and the project's
  own refusal, ProjectError, unchanged; its sentence is the refusal's Display alone [code:
  action.rs]. Counted: ProjectError 24 variants, three of which carry another's refusal
  (ChainError 12, TableError 11, IdError 4) [code]. The journal adds TakeRefused (2) and
  HistoryRefused (5) [code]. The native session adds TypeRefusal (9) [code: typing.rs].
- Words are made once per type, in each type's Display, and passed up unchanged; the window
  shows the session's sentence whole (Event::ActRefused) [code: model.rs; test:
  verity-shell new_engine.rs a_refused_change_says_the_engines_sentence_and_changes_nothing].
  Many engine sentences are marked "A placeholder sentence, for the owner to reword" [code].
- Style differs by type: ProjectError's docket and page sentences start lower case with no
  full stop; the picture, shape, table and typing sentences start with a capital and end with
  one [code].

One cause, different words: a stale request has three sentences in the native session:
"The document changed before the typing arrived.", "The document changed before the history
request arrived.", "The publication changed before the rotation could be accepted." [code].
The native window adds two of its own for requests it holds back (L91): "The publication
changed before the panel edit. Select the item again." and "The publication changed before
the profile could be added." [code: model.rs]. Five sentences for one cause in all.

Two causes under one name [code]:
- InvalidPicture: "The picture placement or source is invalid."
- InvalidShape: no width or height, or past the largest length, one sentence.
- TableError InvalidGrid ("empty or exceeds the supported cell count"), OutOfRange ("width or
  right edge"), InvalidCellText ("text or marks").
- TypeRefusal::Stale is also given for a selection removal whose span is past the text, empty,
  or not at the caret, under the same "The document changed before the typing arrived." [code:
  typing.rs prepare].
- Faults: none found on the ledger for the newer engine's refusal words.

## L91. Did a request name the state it was made against, and what followed

### Older system

- Yes. Every command carries an expected revision [code: CommandService::apply]. Over HTTP,
  every route classed Mutation must carry the expected field; the text lane carries it too,
  judged after its duplicate check [code: routing.rs]. The native window's requests carry an
  expected snapshot whose revision goes through the same currency rule [code: core/edit.rs
  admit].
- When the document had changed: a refusal, nothing applied. Words at the gate: "the request
  expected revision rN and the publication is at rM", 409, remedy "reload the document; what
  this names is not what it holds" [code]. No field: 400, "a publication mutation requires the
  field `expected`: the revision its gesture was authored against" [code]. A retried splice
  already applied is re-acknowledged, not refused (card Q). The native core also refuses a
  moved selection: "the displayed selection changed; select text again" [code].
- Tests (card Q): pubapp-harness/src/tests/currency.rs, e.g.
  a_mutation_that_names_no_revision_is_refused_and_changes_nothing,
  a_splice_against_text_another_door_changed_is_refused_and_lands_nowhere; also
  pubapp-harness/src/tests/dormant_list_gesture.rs
  a_clear_against_a_stale_revision_is_refused_and_changes_nothing; pubapp-doc/tests/model.rs
  a_dry_run_refuses_a_stale_revision_the_way_the_apply_would [test].
- What the browser did next: re-read the whole state from the server and repaint, then
  announce the refusal [code: recoverP6Projection, runP6Steps]. A refused reply is not
  acknowledged, so a gesture queued behind it names its old basis [note: P8-594].
- Faults:
  - P8-586 (MUST FIX, closed per the ledger): the text lane ignored the revision; a splice
    landed mid-word, a silent overwrite (card Q).
  - P8-180 (SHOULD FIX, closed per the ledger): undo and redo skipped the refusal path, so a
    stale refusal reached the console unhandled (cards M, Q).
  - P8-594 (open per the sweep): a refusal a door rolls back still moves the revision, so the
    tab's queued gestures are refused as stale [note].
  - P8-596 (open per the sweep): copy furniture's later adoptions name the mirror's revision
    and the third is refused stale (card H) [note].
  - P8-244 (MUST FIX, closed per the ledger): see L89 [note].
  - P8-477 (closed per the ledger): after a stale reply reverted a block another writer moved,
    the next ack stamped the server's digest onto the reverted text (card Q) [note].
  - P8-351 (open per the sweep): a merge run's count, see L89 [note].
  None caught P8-594, P8-596 or P8-351 by a test (cards H, M, Q).

### Newer engine

- An engine action names no state; it is taken against the project as it is [code: action.rs,
  worker.rs Job::Act]. Card Q: verity-package has no revision check, and of two saves to one
  path the later stands.
- The native window checks some panel requests itself before it sends them. A panel edit
  (tables, swatches and others) and adding a print profile are queued with the stamp of the
  showing they were asked from. When the queue reaches one, the window sends it only if the
  stamp is still the one shown. Otherwise it sends nothing and shows "The publication changed
  before the panel edit. Select the item again." or "The publication changed before the
  profile could be added." [code: model.rs, the queue that sends caret inputs].
- The native session's typing and history requests carry the exact showing they were made
  against, and it must be the very same value, not one with an equal stamp [code: current;
  test: verity-shell new_engine.rs
  typing_refuses_wrong_bases_and_no_ops_keep_the_same_showing]. A picture rotation carries a
  stamp number [code: edit_picture]. Each refuses with the sentences in L90; nothing is taken.
- What the window did next after a stale typing refusal: the keys typed after the request stay
  queued and the window redraws [test: verity-shell model.rs
  refusing_typing_keeps_the_next_completed_frame_and_its_words].
- After a stale history (undo or redo) refusal: the window takes the answer only for the move
  it is waiting on. It keeps the sentence as its last refusal and redraws, so the words are
  shown. It does not re-read the document, does not retry, and keeps its showing and caret as
  they were; the request is dropped. It then sends any queued typing [code: model.rs
  history_answer, show_refusal, finish_ordered_input].
- After a stale picture-rotation refusal: the same. The sentence is kept and shown with a
  redraw; there is no re-read and no retry, and the request is dropped. Queued typing is then
  sent [code: model.rs, the PictureEdited arm of update].
- No test was found for either of these two stale refusals: no test names either sentence
  (grep of verity-shell/src for both sentences finds only the two lines that make them).
- Faults: none found on the ledger.

## L92. A request that would change nothing

### Older system

- Accepted with no record: no revision, no journal record, no undo item, no cleared redo
  [code: preflight, apply_for_persistence; card M]. Tests: pubapp-doc/tests/model.rs
  an_accepted_no_op_does_not_advance_the_revision; tests/history.rs
  an_accepted_no_op_records_no_history; tests/persistence.rs
  an_accepted_no_op_writes_no_journal_record; tests/splice.rs
  replacing_a_range_with_itself_is_an_accepted_no_op; tests/template.rs
  re_applying_the_same_design_changes_nothing [test].
- A no-op is still judged: it must pass the revision and every domain rule first; deleting
  a thing that is not there is a refusal, never a no-op [note: no_op.rs].
- How "nothing" was judged: a declared predicate per command, not a hash of the document. 82
  of the 125 commands state one; the rest (every creation and deletion) answer "never a no-op",
  and a test lists those modules by name: pubapp-doc/tests/pins.rs
  only_the_listed_modules_answer_the_default_no_op [code, test]. Floating values compare as
  canonical bits (scalar_bits), the same bits the state hash reads [code: no_op.rs]. The state
  hash is the test-time cross-check: pubapp-doc/tests/history.rs
  every_declared_no_op_leaves_the_state_hash_unchanged; command/inverse_tests.rs
  every_declared_inverse_no_op_leaves_the_state_hash_unchanged [test].
- The reply says so: an accepted no-op carries no_op true on the wire, and the browser
  announces a sentence beginning "Nothing to change" and ending "the document already held
  that." [code: p6.js; test: pubapp-harness/src/tests.rs an_accepted_no_op_says_so_on_the_wire].
- Pairs that cancel are not no-ops: a flip twice on a picture's edit stack is a change (card
  H L50).
- Faults beyond P8-199 (P8-199 closed per the ledger; card H):
  - P8-140 (closed per the ledger): the browser's millimetre round trip drifted a point value,
    so a gesture that changed nothing moved the revision, a record and an undo item. Held by
    pubapp-harness/src/tests.rs a_live_chain_geometry_round_trip_is_a_canonical_no_op [note,
    test].
  - P8-225 (closed per the ledger): an accepted no-op was announced "Applied"; a second quick
    Link click was lost silently. Held by an_accepted_no_op_says_so_on_the_wire [note, test].
  - P8-580 (MUST FIX, closed per the ledger): an undo whose inverse was a no-op wrote a
    zero-width journal record and the package no longer opened. Tests:
    pubapp-doc/tests/atomicity.rs rev2b_an_undo_whose_inverse_is_a_no_op_is_judged_as_written
    and rev2b_an_undo_whose_inverse_is_a_no_op_leaves_a_package_that_opens [note, test].
  - P8-581 (closed per the ledger; P8-660 its duplicate): a no-op or a refusal inside an open
    gesture reported the package Clean while the edit was only buffered. Tests in
    pubapp-doc/tests/repro_clean_inside_gesture.rs, e.g.
    a_no_op_command_inside_a_gesture_does_not_report_clean [note, test].
  - P8-48 (closed per the ledger): the no-op census exercised 7 of 20 predicates then
    declared [note].

### Newer engine

- Accepted with a record and an undo step spent, where the engine takes it: moving a page or
  a frame to its own place "changes nothing" and is taken; renaming a docket to its own name
  passes; inserting empty text is taken [code: project.rs move_page, rename_docket; chains.rs;
  docket_text.rs]. The journal appends a sealed record for every taken action and the history
  takes it as an edit [code: journal.rs take].
- A test that applies a change-nothing action and counts records or undo steps: not found.
  Searched every file in verity-engine/tests, verity-journal/tests and verity-shell/tests for
  own place, same place, same name, changes nothing, no-op and empty letters. Near misses:
  - verity-engine/tests/change_count.rs, e.g. no_letter_typed_leaves_the_count and
    an_empty_span_deleted_leaves_the_count: they count one text's change count, on a project
    with no journal, not records or undo steps [test].
  - verity-engine/tests/actions.rs report_cases holds an empty insert, and its list of
    generated letters holds the empty string, which "changes nothing". Neither counts records
    [test].
  - verity-engine/tests/project.rs the_only_page_is_not_moved_past_its_place is a refusal,
    not a move to the page's own place [test].
  - verity-shell/tests/idml_recovery.rs uses "no_op" for an unchanged import control, not
    an action [test].
- How "nothing" was judged: not judged in the engine (grep for no-op, changes nothing,
  unchanged in verity-engine/src and verity-journal/src).
- The native session drops typing that changes nothing before the engine: Backspace at the
  start, Delete at the end and an empty insert make no action, and the same showing comes back
  [code: typing.rs prepare; test: typing_refuses_wrong_bases_and_no_ops_keep_the_same_showing].
- Faults: none found on the ledger.
