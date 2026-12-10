Not fully answered: L67 (moved-object bytes; newer per-character bytes), L64 (older script/add-on).

# Lesson card L: records and the journal

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design, main line,
commit a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9

What I read:
- verity-engine/src/action.rs (action kinds, ThingId, GivenBack)
- verity-journal/src/lib.rs, record.rs, journal.rs, seal_form.rs, seal_form/decode.rs
- verity-journal/tests/seal_form.rs (one test read whole)
- verity-witness/src/lib.rs, page_diary.rs (head), journal_copies.rs (head)
- verity-package/src/lib.rs (head), witness.rs, diary.rs (status words), source_import.rs (head)
- pubapp-doc/src/command/mod.rs (head, Command and Inverse enums counted), command/outcome.rs
  (CommittedCommand), ids.rs (IdMinter), persistence/journal.rs (record wire, framing),
  persistence/mod.rs (PersistencePolicy), persistence/retention.rs (head)
- PUBAPP_OPEN_FINDINGS.md rows P8-583 and P8-767
- docs/audit/logs/sweep-k8-run-all-1.log (record sizes), docs/audit/experiments/snapshot_undo.md
- seer-cards/RECORD_LOOKBACKS.md, seer-cards/LESSON_NUMBERS_C.md (L27)

This card holds no old code.

Sources legend: [code] read in source; [test] read in a test; [note] read in a doc comment
written as a note, the ledger, a log or an experiment write-up.

Old crate purposes (newer engine):
- verity-journal: holds the project and a hash-chained, sealed, in-memory list of every edit and
  undo/redo move made to it; replays them to rebuild the project [code].
- verity-witness: second, non-authoritative copies of what the journal and pages say (page
  diary, per-page and per-object journal copies), kept to catch drift between close and open
  [code, crate doc].
- verity-package: the single save file of the newer engine; its manifest holds page order and
  an index of journal parts, grouped by docket and page; opening checks and orders records then
  replays them [code, crate doc].

Old words used below, once each:
- "docket": in the newer engine a project holds dockets, and every page belongs to exactly one
  docket from the moment it is made [code: project.rs doc].
- "seal": a BLAKE3 hash, 32 bytes, over a record's spelled bytes plus the seal before it [code].
- "Command" / "Inverse": older system's forward edit / crate-private undo edit; "Operation" is
  either one [code].
- "revision": older system's whole-document counter of applied changes [code].
- "minted": ids a command created, recorded so replay reuses them [code].

## L61. Smallest saved change, its kinds

Newer engine:
- Called an "action" (type Action); its kind is ActionKind. 27 kinds, numbered 1 to 27
  [code: action.rs] [test: a seal_form test asserts the kind list has 27 entries].
- Kinds: add docket, rename docket, clear docket name, delete docket, add page, move page,
  resize page, delete page, add text frame, place text frame, delete text frame, join chains,
  split chain, move frame in chain, insert text, insert marked text, delete text, set text
  mark, clear text mark, give homeless text a frame, discard homeless text, edit picture, edit
  swatch, edit print, edit table, edit shape, choose text placement [code].
- Two more record kinds live outside the action list: Undo and Redo, numbered 0x8000_0001
  and 0x8000_0002 [code: record.rs, HistoryDirection].
- Each record holds the action's exact inputs, i.e. the new values / instruction to be applied
  again; earlier values are NOT kept: "What the engine gives back besides its report (the words a
  delete took out, and the like) is not sealed, and it is not kept at all" (paraphrase of the
  seal_form spec) [code]. Undo/Redo records hold only a direction and the target edit number;
  undo rebuilds the active edits by replay [code: lib.rs doc].
- Adding a kind: the list is a closed enum in verity-engine; the record keeps the kind as a
  number so an unknown kind can be held and then refused by the check [code: RecordParts doc].
  No door for an importer or add-on to add a kind was found (looked in action.rs, record.rs).

Older system:
- Called a "Command" (enum Command in pubapp-doc/src/command/mod.rs); 125 variants counted in
  the enum block [code]. 132 files in command/commands/ [code]. Plus 6 crate-private Inverse
  variants (RestoreLive, RestoreVariant, RestoreSection, RestoreStoryDesign,
  RestoreCursorInsertion, RestoreFigureBases), moved out of Command under P8-582 [note: ledger].
- Commands are absolute ("There is no MoveFrameBy"), each must declare an inverse, an
  invalidation function and a no-op test; a generic field setter is excluded [code: mod doc].
- The journal record holds the command (new values) and, for undo, an Inverse holding the
  earlier values; retention of displaced values sits beside the journal in a separate manifest,
  "The journal record is an event and carries no displaced value" (retention.rs) [code].
- Adding a kind: closed enum; the wire list is an exhaustive macro list; no add-on door found.

## L62. What a record names

Newer engine, per record [code: RecordParts]:
- number (u64, from one), kind number (u32), the docket acted in and the page acted on "as it
  stood then" (each optional), every thing acted on in the engine report's order (ThingId: a
  docket, page, text frame, chain, docket text, picture, shape, asset, swatch, table, table row,
  table column), every id made, exact inputs, seal before, own seal.
- Grain: down to one object or one docket text; a run of text is named by a span (start and end
  as u64 places) inside the inputs [code: seal_form spec].
- Who made it and when: not found; no author, maker or clock field (looked in RecordParts,
  seal_form spec).
- What it only read: not found; acted_on is what the engine reports it acted on.

Older system, per record [code: JournalRecordWire, CommittedCommand]:
- journal version (u32), command id (u32), transaction id (optional u32), revision before and
  after (u64 each), the command as JSON, minted ids (15 kinds, each with a u32 id).
- Who and when: not found in the record (looked in JournalRecordWire, CommittedCommand).
- Grain: whatever the command names (page, frame, story, block ids); no read-set found.

## L63. How numbers were written

Newer engine [code: seal_form.rs spec]:
- Every number big-endian at full width: u64, u32, or i64 as two's complement.
- Length: whole count of quarter-EMU units (1 unit = 1/50,800 pt) as a 64-bit i64.
- Place in characters or order: engine usize written as u64.
- Ratio (letter/word spacing, adjustment, line start, widening): two i64 numbers, top then
  bottom, 128 bits; a ratio not in lowest terms is read and then refused by decode_record
  [code: decode.rs].
- Angle (picture rotation): 32-bit i32 microdegrees when exact, otherwise 64-bit i64
  nanodegrees (see L27).
- Grey/RGB channel: 32-bit in parts of 1,000,000; CMYK inks 16-bit; sRGB three 8-bit bytes
  [code].
- Two forms of one value: the writer always picks microdegrees when exact. The reader decodes,
  respells and refuses a nanodegree field holding an exact-microdegree angle as InvalidField, so
  only one form is accepted [test: verity-journal tests/seal_form.rs,
  picture_rotation_keeps_legacy_bytes_and_seals_finer_angles].
- Double in a record: not found in the journal crate (no f64 in verity-journal/src).

Older system:
- Record body is JSON via serde_json [code: frame_records_with]; numbers are written as JSON
  text. Some command fields are doubles (GradientAngle in degrees, Transform's nine doubles; see
  LESSON_NUMBERS_C L27), so doubles reach the record as JSON decimal text. Example: the
  gradient commands MintGradient and SetGradient carry angle_deg as a double on the wire
  [code: persistence/command_wire.rs]. pubapp-doc takes serde_json version 1 with no extra
  features named in its Cargo.toml (no float_roundtrip, no arbitrary_precision) [code], so the
  writer is serde_json's default float formatting; no custom double writer found [code].
- Lengths, older system: from schema 64 the journal and checkpoint write page lengths as
  signed LayoutUnit counts (64-bit whole numbers). Schemas 1 to 63 wrote doubles in points
  under *_pt keys; these are translated on reading, after the old frame hash is checked, to the
  nearest unit, a positive length that rounds to zero becoming 1 unit, and a bleed rounded
  outward (up) [code: persistence/geometry_wire.rs]. So one old length had two written forms
  across schemas; the old bytes stay the ones whose hash is checked [code: module doc].
- Two widths for one value, older system: the record's transaction id is written null when
  absent and as decimal digits when present, so a record judged against the size ceiling with
  no id was shorter than the record then written; at 10,000 and over the written record is 1
  to 6 bytes longer [note: docs/audit/workers/REV-2.md, tests
  rev2_undo_of_a_gesture_is_judged_on_a_different_record_than_it_writes and
  rev2_redo_..., record 272 against a 271-byte ceiling: error LimitExceeded after the
  revision moved, save Failed].
- Frame: u32 little-endian length, the JSON payload, then a 32-byte BLAKE3 of the payload
  [code].

## L64. Records not made by the author's hand

Newer engine:
- PDF import (verity-shell/src/pdf_import.rs) builds the document through the same
  Journal take door with ordinary actions (add docket, rename docket, add page, add text frame,
  insert marked text) [code]. Those records name no maker; they look like hand edits [code:
  RecordParts has no maker field].
- Import evidence (measured source fonts, page paint counts, placement adjustments) is kept
  beside the journal in verity-package/src/source_import.rs, "Sealed evidence and placement
  history for a foreign import" [code]. It is written into the package as one JSON part whose
  32-byte BLAKE3 seal the manifest holds [code: verity-package lib.rs encode].
- On opening, the saved evidence is reused and the importer is not run again [code]: open reads
  the part, refuses it with PackageError::SourceImport ("The retained import evidence is invalid
  or damaged.") when its seal differs from the manifest's, it does not parse, or its own
  validity check fails; it is returned in OpenedPackage beside the journal rebuilt by replay
  [code: verity-package lib.rs open]. verity-shell new_engine.rs feeds the saved source fonts
  into the width table and hands the evidence to the session [code]. No re-import call found
  on the open path (looked in verity-package open and verity-shell new_engine.rs open sites).
- Undo/Redo records are made by the journal itself [code].
- No maker field in any record [code: RecordParts].
Older system:
- Inverse records are made by reversal.rs, not typed by the author [note: P8-583 row].
- Reopening reuses recorded results for ids: replay runs CommandService::replay under the
  record's command id, transaction and minted ids; P8-583 was the audit re-minting ids through
  CommandService::apply and so disagreeing with open, or panicking at reversal.rs unreachable
  [note: P8-583, CLOSED 2026-10-03 at ec5b614]. Catching test names: not found in the row text
  read.
- Importers: the IDML, docx and PDF imports, the scan accept and the merge run each open
  their own transaction (IDML inside apply_plan; docx, PDF, scan and merge in their harness
  routes; docx and PDF open a second one for the overflow pages, append_import_flow, door
  card 5; the merge run one per row), then apply each command one at a time through
  DurableDocument::apply, which judges it as it is applied (IDML records a refusal as a loss
  and goes on; docx, PDF and scan stop at the first refusal, door card 5) [code:
  pubapp-import idml/apply.rs apply_plan, docx.rs apply; pubapp-harness routes/assets.rs,
  scan.rs, merge.rs] (corrected 2026-12-05 by cross-check: commit c8ece28df's phrase
  "commands it has already judged" is not borne out by that code). Their records are
  ordinary commands sharing one transaction id; no maker field names the importer [note:
  P8-587; code: JournalRecordWire has no maker field]. Whether reopening re-runs an older
  import: not found; replay applies the recorded commands under their recorded ids [note:
  P8-583].
- Script / add-on / outside-number makers: not found (looked in JournalRecordWire, the
  minted-kinds list, the P8-583 and P8-767 rows).

## L65. Order and counters

Newer engine:
- One ordered list per journal, held in blocks of 1,024 records [code: RECORDS_PER_BLOCK].
- Place fixed by a counter: record number u64 from one, plus the seal chain (each seal takes in
  the one before) [code].
- At the limit: next number computed with a checked add; on failure take refuses with Full and
  move_history with Full: error, not wrap [code: journal.rs].
- A record dropped, repeated or moved is caught by check; replay stops at the first failing
  record [code: lib.rs doc].
- In the save file the parts are grouped by docket and page, and opening "verifies and orders the
  records before replay" [code: verity-package crate doc].
Older system:
- One journal per package, in segments between checkpoints [code]. Place: revision before/after
  (u64) and command id (u32); transaction id u32 optional [code].
- At the limit: IdMinter adds one with a plain add (no checked add) [code: ids.rs]. No
  overflow-checks setting found in Cargo.toml files. P8-767 (SHOULD FIX; listed open by
  tools/ledger_sweep.py on 2026-12-05; repair on main at a934f718a: the command service
  checks the transaction counter, and refuses at the maximum, only where undo or redo
  mints a reversal, where a prepared asset edit opens its group, and where a rescue restore
  mints a new group (mint_rescue_transaction, persistence/rescue_file.rs; corrected
  2026-12-05 by cross-check);
  opening an ordinary transaction still adds one with no check [code: command/service.rs;
  corrected 2026-12-05 after door card 3]): a checksum-valid journal whose
  transaction is the u32 maximum opened, then undo panicked (before the repair) "attempt to
  add with overflow" in
  IdMinter::transaction: panic [note]. Regression tests
  named in the row: p8_767_a_maximum_transaction_refuses_undo_without_changing_state and three
  more, in pubapp-doc/tests/persistence.rs [note].

## L66. Lists worked out from the journal

Newer engine:
- Page and object journal copies (verity-witness journal_copies.rs): one sealed payload per
  record with ordered page and object indexes pointing back to the record number [code]. Saved
  as a separate file beside the package (name plus ".journals"), after the package [code].
  On disagreement the saved project journal wins; status words: Current, Missing, Different
  ("Opened from the saved project journal. Save to refresh the copy."), Unavailable [code].
- Page diary (verity-witness page_diary.rs): the page as placed, in the witness's own spelling,
  naming the journal seal it observed [code]. Published separately after the package; on
  opening compared with the reopened layout; statuses Current, Missing, Stale, Damaged, Changed
  (a list), Unavailable [code: diary.rs]. The journal replay wins for the document itself; the
  diary never changes words, marks, pages or frames [code, crate doc]. But it is used to build
  the placing of text set by the pour (Typst's lines), since 2026-11-23 (corrected 2026-12-10 by
  cross-check; the first version said it was never used to build) [code: `saved_pour.rs`,
  `new_engine.rs`; text card 2, L132]:
  - On opening, if any saved place, font or line differs from the fresh one and every drawn
    shape was saved, the saved placing is rebuilt and shown first, and the author is asked to
    keep it or fit the document anew. Until then edits and saving are refused.
  - If he keeps it, the saved placing goes into the journal as an edit. From then on that text
    is built from it, as long as its words, marks and frames are unchanged.
  - The PDF export command, which opens a save with no window, uses a differing saved placing
    at once and asks nothing.
  - For text set by the simple placer, and for a diary with no drawn shapes, a difference is
    only reported, and the fresh placing is used.
- Faults from disagreement: none found in the ledger rows read.
Older system:
- Retention set (figure placements) sits beside the journal and is reconciled at open, "from
  the revision the journal actually recovered" - the journal wins [code: retention.rs doc].
- Per-page lists: not found.

## L67. Sizes, shortening

- Older system, typing: the text lane's record is a whole-block edit (EditBlockText /
  SetBlockText), not a character. Measured: a SetBlockText undo record on a test block "b-1"
  written at 272 bytes (transaction id 10,000 and over) [note: REV-2.md, synthetic test]. The
  undo inverse of an EditBlockText on a block with many inline marks is a whole-block record
  of 3,075 bytes, refused under a 2,048-byte test ceiling [note: commit c8ece28df message,
  P8-587]. A pin-clearing repair record of 186 bytes [note: commit a4bd48265 message]. None is
  "one typed character" as such.
- Newer engine: one typed character, bytes: not found.
- One moved object, either system: not found.
- Earlier search for both (kept for the record): not found as measured bytes (looked in
  verity-journal tests, verity-package tests, docs/audit grep for "bytes per", pubapp-doc
  tests grep for journal growth and keystroke).
- Largest journal record seen [note: docs/audit/logs/sweep-k8-run-all-1.log, synthetic fuzz
  sweep]: 249,000,426 bytes for a RestoreFigureBases record with 1,000,001 entries; also
  32,000,253 bytes (MintGradient, 1,000,001 stops) and 14,500,031 bytes. Each was refused after
  commit with LimitExceeded against the 8 MiB (8,388,608 bytes) per-record ceiling [code:
  PersistencePolicy default max_journal_record_bytes]. Not a real document.
- Older shortening: checkpoints every 100 commands or 4 MiB of journal; 3 checkpoints kept;
  pruned journal segments are archived not deleted by default (archive_journals true, DC-19);
  with it false, the pre-DC-19 deletion returns [code: PersistencePolicy]. An archived segment
  sits in a sibling folder "archive" that replay never reads: the doc calls it a record of what
  happened, "never a mechanism for travelling back" [code: persistence/mod.rs ARCHIVE doc]. So
  records pruned before the oldest kept checkpoint can be read as files but are not replayed.
  Which undo steps were lost with them: not found (card M's ground).
- Newer engine: no shortening, packing or cutting found in verity-journal [code]. The
  package saves an undo floor (u64 record number); records up to it (exact boundary not
  checked), such as the actions that built an opened or imported document, stay in the
  journal and are replayed but are kept out of the window's Undo
  [code: verity-package OpenedPackage, Journal::move_history doc].

## Gaps

- L64: older script/add-on makers.
- L67: bytes for one moved object (both); newer-engine bytes per typed character; which undo
  steps older pruning removed.
