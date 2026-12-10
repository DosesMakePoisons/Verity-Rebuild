Not fully answered: L78, which faults refused an untouched file as altered. Detail at line 5.

# Lesson card O: seals

Not yet answered in full: L78 "which faults refused an untouched file as altered" has only
the facts listed below; no ledger row naming such a fault was found in the time given.

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9

What I read:
- verity-journal: lib.rs, journal.rs, seal_form.rs (its specification comment),
  seal_form/decode.rs (refusal words), tests/forged.rs (case names), tests/seal_form.rs (names)
- verity-package: lib.rs (save and open, refusal words), diary.rs, tests.rs (test names)
- verity-witness: lib.rs, page_diary.rs (seal uses only)
- pubapp-doc: state_hash.rs (header), persistence/journal.rs, persistence/error.rs,
  persistence/refusal.rs (words), persistence/mod.rs (rescue restore), workflow/approval.rs
- docs/GLOSSARY.md (Approval), PUBAPP_OPEN_FINDINGS.md (searched for seal, checksum, digest,
  state hash, stale)
- seer-cards/RECORD_LOOKBACKS.md (L26 earlier answer)

This card holds no old code.

Sources: [code] read from source; [test] read from a test's name or assertion; [note] read
from a comment, a document or the ledger.

Old crate purposes:
- verity-journal: the newer engine's journal; it owned the project and kept a sealed, chained
  list of every accepted edit and every Undo or Redo, and could rebuild the project from it.
  [code]
- verity-witness: second, non-authoritative copies of the document (page and object journals,
  a "witness diary" of what is on each page) kept to catch drift; nothing in it decided what
  the document is. [note]
- verity-package: the newer engine's single save file: a manifest plus the sealed records
  grouped by docket and page, pictures and kept import evidence; opening checks and replays.
  [code] (Not a file a community shares.)

Old words, once: "seal" = a fingerprint (a hash) of a record or a part; "start link" = the
seal that stands before the first record of a project's journal; "docket" = the newer
engine's container of pages; "state hash" = the older system's fingerprint of a whole
document's content; "checkpoint" = the older system's saved whole-document state; "commit
marker" = the older system's small file naming which checkpoint is current; "frame" = one
record in the older system's journal file; "diary" = a side file of per-page facts beside the
newer save; "basis" = what an older-system approval was taken against.

## L76. What carried a fingerprint, over what, chained or not, by which function and width

Newer engine (verity-journal, verity-package, verity-witness):
- Each journal record carries a seal. [code] The function is BLAKE3, kept at full length,
  never shortened: 256 bits (32 bytes). The algorithm's name is kept beside every seal, as a
  one-byte code (BLAKE3 is code 1). [code] [test: a_seal_is_full_length_and_carries_its_
  algorithm_name, in verity-journal tests/seal_form.rs]
- The seal covers values, not the stored bytes as such: it is taken over a "seal form"
  (edition 2, marked provisional until saving) built only to be sealed. Every number is
  written big-endian at the full width of its type (64-bit or 32-bit whole numbers, a signed
  64-bit length in quarter-EMU units). Each field is a tag byte, then a 64-bit length, then
  the content, so two different records cannot spell the same bytes. [code] [note]
- What the record seal covers: a form marker and edition; the project id; the record's
  number; the seal of the record before; the kind; the docket and page acted in as they stood
  then; every thing the engine reported acting on, in order; every id the action made; the
  action's exact inputs (text as its exact UTF-8, unnormalised). For Undo and Redo: the
  direction and the target edit's number. [code]
- Chained: each record's seal takes in the seal of the one before; the first takes in the
  start link, which is itself a BLAKE3 seal over a few bytes naming the project. [code]
- The save (verity-package): the manifest carries its own BLAKE3 seal (256 bits) over its
  bytes, and holds the last record's seal ("final seal"). Each record, each picture and the
  kept import evidence is written with its seal. Pictures are named by a 256-bit BLAKE3
  digest of their bytes. [code]
- The page diary beside the save carries a 256-bit BLAKE3 fingerprint over its body plus its
  header (project and the journal's last seal), so it is bound to one journal state. [code]
- What no seal covered: the record's own seal field (not in its own form, by design) [code];
  anything a person could re-seal: a comment states that anyone able to run the program could
  change a record and re-seal it and every later one, and the check would pass; only the
  save's manifest holding the last seal guards that, and the manifest is itself only
  re-sealed, not keyed. [note] [code] No secret key was found in either system (searched
  verity-journal, verity-package, pubapp-doc persistence for a keyed hash). [code]
- Undo-floor, live page order and docket list are in the manifest, covered by its seal and
  compared against the replayed journal. [code]

Older system (pubapp-doc):
- Each journal frame: a 32-bit little-endian length, the payload, then a 256-bit BLAKE3 hash
  of that payload alone. Frames are not chained to each other. [code] [note]
- The commit marker carries a checksum over its own canonical payload, and a digest of the
  checkpoint file's bytes (BLAKE3, written as hex). [code]
- Large text payloads stored as side files are named and checked by a 256-bit BLAKE3 digest
  plus a byte length. [code]
- The "state hash": BLAKE3 over a canonical serialisation of document content, opened by a
  version label (edition 18 at this commit), with floats hashed as their bit pattern. It
  covers values, not file bytes. [code] [note] It excludes session state, save state,
  diagnostics, timings, derived artifacts, the revision number and the id minter's counters
  ("content identity, not allocation identity"). [note] Templates were added to it by P8-36.
  [note]
- A rescue file records the state hash its records should reach. [code]
- Approvals in the older system are taken against a basis (state and engine). [code] [note]

## L77. When a seal was checked; what a mismatch did; refusal words; shared names

Newer engine:
- On adding a record: no check of earlier records; the new record is sealed after the last
  seal. [code] On request: the journal's whole-chain check walks every record. [code]
  On replay: it stops at the first record that fails and keeps what came before. [code]
- On opening a save: the manifest seal is checked first; then every record is decoded and its
  seal checked; then records are sorted by number and replayed; then the rebuilt journal's
  last seal, docket list, page list and part index must equal the manifest's. Any of these
  refuses the whole file. [code] A torn or damaged record refuses the whole file; it is not
  opened up to the break and not repaired. [code]
- A picture whose bytes do not match its digest is silently left out of the found pictures
  (not refused at open); kept import evidence that does not match is refused. [code]
- A page diary that does not match is reported damaged or stale and the journal still opens.
  [code] [test: missing_stale_and_damaged_diaries_leave_the_saved_journal_readable, in
  verity-package src/tests.rs]
- Chain faults in memory, by name: seal does not match; number out of order; broken link;
  unknown kind; kind does not match action; invalid history record. [code] Words (marked in
  the code as placeholders for the owner to reword): "record N of the journal does not match
  its seal"; "record N of the journal is numbered M, so a record before it is missing,
  repeated or out of order". [code]
- Record decode refusals on opening: "The journal record contains an invalid field.", "The
  journal record belongs to another project.", "The journal record does not match its seal."
  [code]
- Save refusals that share one name: a bad manifest seal, a manifest that will not parse, a
  manifest whose final seal, dockets, pages or part index disagree with the replayed journal,
  an undo floor beyond the records, wrong part order and picture-list faults all come back
  as one refusal: "The package manifest is invalid or disagrees with the journal." [code]
  A bad or mismatched import evidence blob: "The retained import evidence is invalid or
  damaged." Unknown seal algorithm: "The package uses an unsupported seal algorithm."
  A failed replay that the replay itself did not name: "The saved project could not be
  reconstructed." [code]
- L26's earlier answer: the nesting prototype refused a changed seal byte and a later journal
  under one name, "metadata". That name does not appear in main's verity-* sources at this
  commit (searched verity-* src for it). [code]

Older system:
- On opening: the commit marker's checksum, then the checkpoint's digest against the marker,
  then each journal frame's BLAKE3. [code] A frame cut short at the end is read as a torn
  tail and the frames before it kept; a full frame whose BLAKE3 differs refuses. [code]
- Words: "commit marker checksum does not match"; "checkpoint file digest does not match its
  commit marker"; "journal checksum mismatch at byte N"; "the exact approval bytes do not
  match the approved semantic digest"; a rescue whose records do not reach the recorded state
  hash is refused with a sentence beginning "the rescue file's records do not lead this
  document to the state". [code]
- Shared name: every one of those checksum and digest refusals carries one code,
  "persistence-checksum". [code] The ledger notes an oversized payload also used to fail as
  "persistence-checksum" after reading every byte, the right refusal reached the wrong way;
  it was changed to the limit code, in the ledger update block that closes P8-44. [note]
- Repeated keys in a frame are refused on the bytes before parsing (P8-646). [note]

## L78. Which ordinary acts re-worked seals or broke the chain; faults and their tests

Newer engine:
- Undo and Redo do not remove records: each is appended and sealed as its own record, so the
  chain is never re-worked by them. [code]
- A new seal-form edition: the form carries a marker and edition so older seals stay
  readable; a picture rotation kept its old bytes and only finer angles seal in the new way
  (L27's two written forms). [code] [test: picture_rotation_keeps_legacy_bytes_and_seals_
  finer_angles, in verity-journal tests/seal_form.rs]
- Saving re-seals the manifest each time; the page diary is bound to the last seal and so is
  stale after any later record. [code]
- Save under a new name, save without history: not found (looked in verity-package lib.rs
  save path; an undo floor is kept in the manifest, no history-dropping save found).
- Altered records caught, by test (all in verity-journal tests/forged.rs, function caught):
  an_altered_input_is_caught_by_its_seal, an_altered_id_made_is_caught_by_its_seal,
  an_altered_number_is_caught_by_its_seal, an_altered_link_is_caught_by_its_seal,
  an_altered_kind_is_caught_by_its_seal, an_altered_docket_is_caught_by_its_seal,
  an_altered_page_is_caught_by_its_seal, an_altered_thing_acted_on_is_caught_by_its_seal,
  an_altered_seal_is_caught, a_resealed_record_with_another_number_is_caught. [test]
- Re-sealed tampering accepted: stated as a known gap, not a fault row (see L76). [note]
- Save tamper refused: broken_records_and_missing_parts_are_refused and
  retained_source_import_is_self_contained_and_a_changed_payload_is_refused, in verity-package
  src/tests.rs. [test]

Older system:
- The state hash excludes the revision so undo can be shown to return the same state. [note]
  Tests: apply_then_inverse_restores_the_state_hash_for_every_command [note];
  linking_a_frame_then_unlinking_it_returns_the_same_state_hash_and_part_digests and two
  siblings in pubapp-doc tests/link_flow.rs. [test]
- A new program version: the label's edition is bumped when the hashed shape changes, so
  hashes from two editions never compare equal; every bump moves every document's hash. [note]
  EMITTER_VERSION sits inside a hashed identity, so an emitter bump moves it too. [note]
- Approvals: the execution policy says "every commit stales every approval"; that is about
  approvals of the repository's own gate work, bound to one commit. [note] For document export
  approvals, the glossary says an approval speaks for an engine, not for a commit (DC-107),
  and the code checks it against a basis of state and engine. [note] [code]
  - The engine part of that basis still holds the program's source commit, and is compared whole.
    So every build from a new commit makes all approvals stale though the engine is unchanged, and
    two different uncommitted trees on one commit compare equal, both marked "-dirty". The
    engine part also holds each font's licence and its five permissions. DC-107
    (2026-08-19) ruled that this stamp be kept but not checked; that part was not built
    (corrected 2026-12-10 by cross-check) [code: `verified_approval`, `identity_json`; note:
    DC-107 in the full ledgers; script card 2, L183].
- A change recorded with no state move: P8-199, a geometry set to negative zero on a shape at
  zero was taken as a change (revision advanced, a journal record spent) while the state hash
  did not move. Tests named on the row include
  a_zero_to_negative_zero_rect_is_the_no_op_the_hash_says_it_is and
  a_rect_built_at_negative_zero_holds_canonical_zero. [note]
- Altered accepted as unchanged: P8-36, the state hash missed templates, so a changed template
  gave an identical hash. No test caught it: it was found while writing missing undo rows for
  P8-18, because minting a template moved no hash [note]. The test
  every_persisted_template_field_changes_the_reopened_document (pubapp-doc tests/template.rs)
  had passed on its 18 rows while the hashes were identical; the hash check was added to each
  row afterwards. It has 31 hand-written rows now and does not cover every field: see package
  card 3, L199 [test; corrected 2026-12-10 by cross-check].
- ST-32: the composition input identity hashed justify and hyphenate, the state hash did not,
  so two documents differing only there hashed alike.
  [note] Test named on the row: every_typography_field_moves_the_state_hash. [note]
- Untouched refused as altered: not found (searched the ledger for seal, checksum, digest,
  state hash, stale).
