# Package card 1: extra data, and features built for one kind of user

Date: 2026-12-10
Repository: C:\Users\John\Desktop\Projects\verity-design
Commit: a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9 (main line)

What I read:
- seer-cards: SCRIPT_HOST_LOOKBACKS.md; cards G (L48), K and P whole.
- PUBAPP_OPEN_FINDINGS.md rows P8-641, P8-646, P8-640, P8-42, P8-52, P8-83, P8-100, P8-239,
  P8-240, P8-304, P8-336, P8-592; commits f378e6ef3, 469886eb8, 17fc17e2b, 330f269ce.
- docs/audit/workers/REV-5b.md; docs/audit/exception_register.csv (line EX-133).
- PUBAPP_LEDGERS.md: questions Q1, Q4, Q19, Q29 and the table of save versions (DC-67);
  archive/PUBAPP_LEDGERS_FULL_2026-08-31.md: DC-6, DC-81, DC-91, DC-150.
- pubapp-doc/src: persistence/mod.rs, checkpoint.rs, command_wire.rs, journal.rs, layout.rs,
  refusal.rs, source_package.rs; kinds/shape_orders.rs, kinds/terms.rs; capability.rs, lesson.rs,
  class_section.rs, brand.rs, workflow.rs; the version notes of persistence/mod.rs as they stood
  at commit 489dc56cb.
- pubapp-prefs/src/lib.rs and its tests; pubapp-import/src/fountain.rs;
  pubapp-validation/src/font_registry.rs.
- pubapp-harness/src: fields.rs, http/routing.rs, job_store.rs, routes/library.rs, save.rs,
  merge.rs, fonts.rs, job_artifacts.rs; web/layout.js, web/arrangement.js.
- pubapp-worker/src: adapter.rs, source.rs.
- verity-package/src: lib.rs, source_import.rs, diary.rs, tests.rs;
  verity-journal/src/seal_form/decode.rs; verity-shell/src/native/saved_pour.rs, new_engine.rs,
  pdf_export.rs; verity-witness/src: checked_frame.rs, page_diary.rs, recovery_inputs.rs,
  source_diary/boundary.rs.
- plugins/family-history: README.md, app.js, index.html, publish.mjs, structure.mjs, all of src
  by name and kin.js, facts.js, privacy.js, review.js, structure.js in part or whole; test names.
- proposals/plugins at HEAD: README.md, the family history plan and roadmap, the plugin and
  template platform plan, the AI authoring proposal (its family book section).
- archive/PUBAPP_PLUGIN_BOUNDARIES.md (sections 1 to 8 and 11.5) and
  archive/PUBAPP_EDUCATION_STRATEGY.md (section 3).

This card holds no old code.

Sources legend: [code] read in source; [test] read in a test; [note] a comment, document, ledger
row or commit message. "Outside the repository" marks a note from the simplicity-audit folder.
Sweep: the saved ledger sweep does not list P8-641, P8-646, P8-52, P8-100, P8-239, P8-240 or
P8-592; their own text says closed.

Old words, once: "checkpoint", the older system's whole-document snapshot. "Journal", its file of
edit records. "Schema version", the number its save states. "Cohort" or "class section", a named
group of pupils. "Placement record", the newer engine's kept copy of where text once sat.

## L188. Why an unknown field and a repeated key were refused

**Short answer.** The reason given was that a file nothing wrote would open as something a person
could have written, with nothing said. Data not understood was kept and written back in six places,
none of them a field of a document in the older system (listed below). One reader in the newer
engine drops unknown data without a word.

### P8-641: a field the reader does not have

- The row is SHOULD FIX, raised 2026-10-04 by an audit, closed 2026-11-12 in commit f378e6ef3
  [note].
- The fault: one slot in a page's stacking order could be a shape, a frame or a group. A slot that
  named both a group and a frame was read as the group, and the frame was dropped [note].
- The trap: the reader tried each form in turn and took the first that fitted. A form that did not
  refuse extra fields fitted too easily [note].
- Two cases were reproduced. A slot naming a frame and a group in a checkpoint was refused, but
  for the wrong reason: a group that did not exist. A frame slot with one stray field in a journal
  record was replayed as the plain frame [note].
- The row's reason: "a malformed checkpoint or journal record may open as something else,
  silently" [note].
- The repair made six choice types refuse unknown fields. Four others already did, and every saved
  structure of the document already did [note].
- Tests that now hold it, none ignored [test]:
  `a_page_item_slot_stating_a_field_its_arm_lacks_is_refused_by_its_path` and
  `a_journalled_page_item_slot_carrying_a_stray_key_is_refused` (pubapp-doc/tests/persistence.rs);
  `every_wire_arm_with_a_body_refuses_a_field_it_does_not_have` (kinds/shape_orders.rs).
  No test caught it before the audit [note].

### P8-646: a key given twice

- SHOULD FIX, raised 2026-10-04 by the review of another repair, closed 2026-11-12 in commit
  469886eb8 [note].
- The fault: a checkpoint that stated one key twice opened with the last value, even when the
  first was not of the right type. The reviewer gave a page measure first as words and then as
  its number; it opened as the number [note].
- The trap: the file was first read into a general tree of values, and that tree keeps only the
  last of two equal keys. The checksum still agreed, because it was taken over the tree after the
  first value had gone [note, code].
- A journal record had the same fault: a text given twice replayed as the last one [note].
- The repair reads the bytes once for a repeated key before the tree is used. The words are: "key
  `K` is stated more than once in one object; a repeated key is refused rather than read as its
  last statement", where K is the key [code].
- Tests, none ignored: `a_checkpoint_stating_a_key_twice_is_refused_by_the_key`,
  `a_journal_record_stating_a_key_twice_is_refused_by_the_key` (pubapp-doc/tests/persistence.rs),
  `a_creation_record_stating_a_key_twice_is_refused_by_the_key` and
  `an_archived_record_stating_a_key_twice_is_refused_by_the_key`
  (pubapp-doc/tests/layout_repeated_keys.rs) [test]. None caught it before the review [note].
- Both repairs were tried against every committed old save; all still opened [note].

### Other reasons the notes give

- **Loss at the next save.** The settings file's test says a field this build cannot read is one
  a newer build wrote, and taking the file in would drop it on the next save [note].
- **No guessing forward.** Question Q1 of the decision ledger: an unknown version, record, kind,
  field or reference refuses the whole open, "and nothing guesses forward" [note].
- **The version must tell the truth.** An older build must refuse newer bytes by their version,
  not by accident of a field it meets. So each new field, even an optional one, raised the version
  [note: archive/PUBAPP_COMMAND_PLAYBOOK.md, PUBAPP_TEMPLATES_WORK_UNIT.md].
- **A mistyped name.** A typing slip that does nothing is the same fault as a bad value that does
  nothing [note: pubapp-harness/src/fields.rs].
- **A cost the notes name.** An older build that meets a newer journal's extra field calls it
  damage, not a newer file. P8-100 (closed 2026-08-07) left that open on purpose [note].
- **A trap the notes name.** If a dead field were removed from the reader, every real old file
  that held it would be refused. Tests that made their old files with the current writer would
  stay green. P8-42 (closed 2026-08-04) answered it with committed old files [note].
- Newer engine: no note giving a reason was found (searched every .md file for "unknown field",
  "unknown key" and "forward compat", and the source notes of the verity crates).

### Faults from a field let through, dropped or given a default

| Where | What happened | Row | Caught by |
| --- | --- | --- | --- |
| Document save | Second name in a slot dropped | P8-641 | none; an audit |
| Document save | First of two equal keys dropped | P8-646 | none; a review |
| Request | Misspelt name ignored; the sample's text laid out, called a success | P8-52 | none |
| Request | The same on one more way in | P8-83 | none; an audit |
| Request | Missing part took a default and reset a section's stored rule | P8-239 | none; reading |
| Request | Value of the wrong type took the default | P8-240 | none; reading |
| Browser | A mistyped number was sent as "nothing" and cleared the value | P8-592 | none |

- All seven are older system, and each row's text says closed [note].
- P8-592 hit the teaching and brand features most: a mistyped lesson estimate, meeting length,
  taught minutes or brand size floor was a deletion [note].
- The tests written afterwards for the request rows live in pubapp-harness/src/tests.rs. Two I
  checked are ignored with the words "archived: the web harness is stopped (the owner's ruling,
  2026-11-16)": `an_unknown_top_level_key_is_refused_rather_than_ignored` and
  `an_envelope_request_carries_forward_what_it_does_not_name` [test].
- **Still so at this commit, with no ledger row found.** A journal record that sets an interruption
  in a school calendar takes a default. An unknown word for its effect is read as "no class". So is
  a shortening with no length, and a length given beside "no class" is dropped. The comment says
  a later check refuses it, but the value is already a legal "no class" by then. The checkpoint
  reader refuses all three [code: command_wire.rs and kinds/terms.rs]. An outside audit names this
  fault and asked the owner [note, outside the repository: simplicity-audit DECISIONS.md Q17,
  PLAN.md]. No test for it was found (searched pubapp-doc for tests on interruptions).
- **Still so, by reading, no row found.** The fonts folder's list of faces and licences does not
  refuse unknown fields. A misspelt permission is read as "not allowed". Adding a licence through
  the program rewrites the whole list, so an unknown field is lost [code: font_registry.rs,
  routes/fonts.rs].

### Did any reader keep data it did not understand and write it back?

Yes, in these places. No saved structure inside an older document did (card G, L48).

1. **Older system, settings file: named window arrangements.** The store keeps each one as it
   came. Its comment says one written by a later build must survive being read and rewritten by
   this one, since "refusing is how a person loses an arrangement by opening an old build once"
   [note, code]. The rest of that file refuses unknown fields. The browser keeps each arrangement
   whole too, but drops one whose name it would not itself write, and the next save then omits it
   [code: web/arrangement.js]. No test was found that a later build's arrangement survives;
   `arrangement: stored presets are read as a proposal` (web/harness.test.mjs) tests the dropping
   [test].
2. **Older system, library file** (styles, colours and lesson templates shared between documents).
   Publishing one entry reads the file as a general tree, replaces or adds that entry, and writes
   the rest back as found. Unknown parts survive, except inside the replaced entry. It looks for
   no repeated key [code: routes/library.rs]. No note says this was meant, and no test was found.
3. **Older system, approval records.** An approval is copied into a source package byte for byte
   and checked by its digest, not field by field [code: source_package.rs].
4. **Newer engine, parts of an imported PDF.** Fonts, drawing resources and streams are kept as
   general trees of PDF values with every entry they had. An export writes them out again, except
   the stream's length, which is made new [code: source_import.rs, pdf_export.rs].
5. **Newer engine, the placement record.** The engine and the journal keep it as plain bytes. Only
   the shell unpacks it. When it cannot be unpacked, every text that the pour sets (Typst's lines)
   is shown as refused, with the reason, not only the text it covers (corrected 2026-12-10 by
   cross-check); the bytes stay in the journal and are saved again [code: decode.rs, saved_pour.rs,
   new_engine.rs]. One refusal reads "The journal names an unsupported saved placement format."
   [code]. No test for an unknown format was found.
6. **Plugin prototype.** Its command-line tool writes a new snapshot that holds everything the old
   one held, unknown parts too, plus the accepted dates (L190) [code: structure.mjs, structure.js].

### Readers that drop unknown data without a word

- **Newer engine, the import evidence in a save.** Its outer levels refuse unknown fields. Twelve
  record types and three choice types below them do not: those for a page's graphics, text and
  holds, and two for measured places. An unknown field there is read past. The next save writes
  the evidence again from what was read and seals it anew, so the field is gone [code:
  source_import.rs, boundary.rs, lib.rs]. A changed payload is refused only when its seals were not
  made again too: the one beside it, the copy in the manifest, and the manifest's own (completed;
  corrected 2026-12-10 by cross-check). No ledger row and no test was found for this.
- Those types gained optional parts over several commits from 2026-11-21 to 2026-11-22, while the
  package version stayed at 3 [note: git log; code].
- A key given twice: the newer engine has no check of its own. Its typed records refuse a repeated
  field; its maps of PDF objects keep the last one [code, by reading]. No test was found (searched
  verity crates for "twice", "duplicate" and "unknown").

### Count of the settings, for all crates

- I counted every type read from saved or sent data in the `src` folders of the pubapp and verity
  crates: 167. Of these, 129 refuse unknown fields and 38 do not (my count by a script) [code].
- Of the 38: 6 in pubapp-doc, all plain lists of words or a yes/no with no fields to add; 7 in
  pubapp-validation (the sample document and the font list); 16 in verity-package; 8 in
  verity-witness; 1 in verity-shell, for a test register built into the program [code].
- Jobs, exports, deliveries and the worker's input check by hand that the count and names of
  fields match exactly, with words such as "job resource has missing or extra fields" [code]. They
  read into the general tree first and do not look for a repeated key [code].
- The newer engine's journal is not text with names. It is a fixed order of numbered parts; an
  unknown number, a wrong length or a byte left over is "The journal record contains an invalid
  field." [code].

## L189. Features for one kind of user, inside the older document

**Newer engine:** it has none of these. I searched every verity crate's `src` for lesson, cohort,
calendar, teacher, screenplay, fountain, brand, workflow and job, and found no such feature [code].

### The counts (older system)

| Feature | Kinds of record | Web requests | Saved tables | Save versions caused |
| --- | --- | --- | --- | --- |
| Lessons | 5 | 5 | 1 | 2 (47, 49) |
| Terms, with the calendar | 9 | 10 | 1 | 5 (48, 50, 51, 52, 54) |
| Class sections | 3 | 3 | 1 | 1 (53) |
| Screenplay import | 0 | 2 | 0 | 0 |
| Brand | 1 | 1 | 0, one single value | 1 (44) |
| Workflow jobs | 0 | 7 | 0 | 0 |
| All | 18 of 125 | 28 | 3 tables, 1 value | 9 of 77 |

- Record kinds, tables and requests: [code: command_wire.rs, checkpoint.rs, http/routing.rs]. The
  total of 125 is asserted in pubapp-doc/tests/pins.rs [test]. Versions: [note: the table under
  DC-67]. The sums are arithmetic.
- The requests for jobs count reading ones too (2 of the 7). Teaching and brand values are read
  with the whole document's state, so they have no reading request of their own [code].
- The calendar has no table or record kind of its own. It is the dates, weekly meetings and
  interruptions of a term. Testing days were put there too, so as not to have the same thing
  twice (DC-91) [note].
- Version 53 also added a class section to each recorded day of a term [note].
- The extra term request carries a plan to a new year. It added no record kind [note].
- Each teaching table also had a counter of its own in the save: 3 more [code].
- Two of the seven classes of record, planning a course and recording teaching, existed only for
  teaching. They hold 16 and 1 of the 17 teaching kinds [code: capability.rs].
- Lesson templates were kept outside the document, in the library file, and became a lesson by an
  ordinary record when taken in [code, note].
- The screenplay import writes ordinary text blocks wearing six named styles. It and its export
  are the 2 requests [code].
- Jobs live in a folder beside the document, with version numbers of their own: 5 for a job, 2 for
  its progress [code]. A job changes no publication [note: workflow.rs].
- The 77 reasons: versions 29 to 77 are in the DC-67 table. Versions 4 to 8 and 11 to 28 are in
  source notes at commit 489dc56cb. 2 and 3 are in DC-6 and DC-7, 9 and 10 in notes on templates.
  None of these names any feature above but for the nine listed [note].
- One note counts teaching as "eight consecutive schema versions -- 47 through 55" [note]. 47 to
  55 is nine numbers; the table gives 55 to footnote marks. Eight, 47 to 54, is right by the table.

### Could a build without the feature have opened such a document?

- **Lessons, terms, class sections: no.** An older build refuses the newer version number first:
  "checkpoint schema N; this build reads [...]" and a sentence on 4 and 5 [code]. If it got past
  that, it would refuse the unknown table [note: each row of the DC-67 table]. A journal record
  of an unknown kind is refused: "unknown journal command" and the kind [code].
- **Even a document with no lesson was refused.** Every save of the current version writes the
  three teaching tables, empty, and their three counters [code: checkpoint.rs; the committed
  version 77 save]. So a build that lacked the tables would refuse a magazine too. An empty table
  added nothing to the document's fingerprint [note].
- **Brand:** the same refusal by version. The value is left out when none is declared, so only a
  document with a brand carries it [code].
- **Screenplay import:** yes. Nothing in the document says it came from one [code].
- **Jobs:** yes. They are not in the document [code].
- No such build was ever made, so this is by reading. The only build switch was for crash tests,
  and a rule (DC-150) forbids a build that cannot read what another can write [note]. The test,
  not ignored, is `no_feature_gate_decides_whether_a_package_opens`
  (pubapp-doc/tests/dependencies.rs) [test].
- The other way round worked: a save from before a feature opened in a later build with none of it.
  Tests named `a_frozen_v46_package_opens_under_v47_holding_no_lesson` and on to
  `a_frozen_v53_package_opens_under_v54_with_every_interruption_unscoped` check each step, and
  `a_frozen_v43_package_opens_under_v44_declaring_no_brand` the brand
  (pubapp-doc/tests/template.rs) [test].

### What the notes say on keeping them inside or outside

**Inside, for teaching.** DC-81 (the owner, 2026-08-18): a course is one publication, and its
lessons are kinds inside it. Reason: only a publication had an identity, a journal, an exact undo
and a crash-safe save. A course kept as a library "could not be undone, could not be compared
between two machines" [note]. The cost it states: one course is one document and one lock [note].

**A limit on what went in.** Pupils and grades were kept out [note: class_section.rs]. School,
grade and subject were named as outside the document (DC-91) [note]. The strategy note says handing
out and returning work must not be in the document engine, and official records must never be built
[note: archive/PUBAPP_EDUCATION_STRATEGY.md, section 3].

**A way to avoid versions.** Lesson fields are a list of names and words the teacher chooses, not
fixed fields, since else every new field would be a version [note: lesson.rs].

**Brand.** Declared in the document, checked and reported, never enforced [note: brand.rs].

**Screenplay.** The import was to prove a format could come in "without putting Fountain-specific
syntax into the native document model" [note: fountain.rs].

**Jobs.** Their notes say reviews, approvals and jobs have lifetimes of their own, outside the
publication [note: workflow.rs].

**The test for what is a plugin.** archive/PUBAPP_PLUGIN_BOUNDARIES.md (2026-08-19, archived): a
plugin adds no record kind, no table and no version. One that needs these is "a core change
wearing a plugin's name" [note].

**The draft platform plan** (3 September 2026, a draft that authorizes nothing) [note: proposals/
plugins/platform at HEAD]:
- A feature is core work if a document cannot keep its meaning without it, or if it needs a new
  kind, field or version. It is a plugin if the document stays valid without it.
- A third party may not add opaque fields to parts of a document. If a place for such data is ever
  made, unknown payloads "can be preserved byte-for-byte" but may not affect layout, checks or
  export, and the document must open and export without reading them.
- Removing a plugin must not make ordinary content unreadable.
- It lists lesson field sets as something a template may carry. I found no note that proposes
  moving lessons, terms or class sections out of the core (searched proposals, docs and archive
  for education, teacher, course and lesson beside plugin, outside, core and separate).
- None of the plan's storage for extension data was built (card G, L48; no "ExtensionBundle" in
  any source file) [code].

## L190. The family history prototype

**Which system.** It is a separate browser page and two command-line tools in
plugins/family-history. It is in neither the older system nor the newer engine, and no crate names
it [code]. Its README calls it a "Disposable prototype" [note]. It came to main in commit
b80a950a7 on 2026-11-18 [note].

### The snapshot format, and who wrote it

- The format is one JSON file marked `verity-family-viewer-v1` [code]. It has 10 top parts: the
  mark, a title, seven lists of records, and a note on where it came from (counted in the
  invented sample) [code].
- The prototype does not own it. The format, its rules and its writer belong to another program, a
  family evidence viewer on a branch that is not on main. An adapter there made the snapshot from
  the owner's research folder [note: README.md, the plan]. I did not read that branch, and no
  viewer code or contract is on main (searched the whole tree for the format's name).
- The prototype adds two parts of its own to a dated reading, and says they are not in the
  viewer's contract. An accepted date adds three more [note:
  README.md].
- A second small format, `verity-family-structuring-v1`, is the prototype's own. It holds a
  person's decisions on proposed dates [code].
- Its check on opening is of shape only: the mark, the seven lists, no identity used twice, no
  link to a missing person. Unknown fields pass and are kept. The README says real admission is
  the viewer's [code, note]. A wrong mark gives "Expected verity-family-viewer-v1." [code]
- The sample in the folder is invented people [note]. Tests:
  `the fixture is admitted and a wrong version is refused` (test/prototype.test.mjs) [test].

### What it did with a document

- **With a Verity document: nothing.** It did not read, show, change or write one. Its limits say
  "No document writes, no Verity commands, no plugin gateway, no network." [note; code agrees].
- **With a snapshot:** it read it and showed it as charts and reports. It never changed the one it
  read. Test: `every presentation of every person leaves the snapshot unchanged` [test].
- **What it wrote:** a family book as one HTML file that fetches nothing, in a scrolling or a
  printed form; a file of proposed dates; a file of decisions; and, from the command line, a
  **new** snapshot with accepted dates beside the old readings [code].
- A date was only proposed, and was used after a person accepted it with a name and a reason.
  Test: `nothing is structured until it is accepted, and an accepted offer stands beside its
  reading` (test/structure.test.mjs) [test].
- Limits: 5,000 boxes in a chart and 3,000 entries in a book. Past either it refuses, with the
  size reached and a remedy. A fan chart stops at 7 generations and says so [code].

### What had to be on the machine

- A web browser, and any simple web server for the folder, since the page loads its code as
  modules. The README uses Python's [note].
- Node for the two tools and the tests [code].
- A snapshot file. The page starts with the invented one [code].
- No Verity program, no Rust build and no outside library [code: the imports]. The page reads the
  clock for the year; the book tool does too unless given a year [code].
- Since b80a950a7 its 3 test files, 40 tests, run in VERIFY.bat, the full check [code; counted].

### What the notes promised and was not built

The plan and roadmap (both 2026-11-10, drafts that authorize nothing) [note]. Not built at this
commit [code: the folder holds none of it]:
- reading a chosen folder into one archive, with a report of what was read, skipped or lost;
- reading GEDCOM, the common exchange file for family trees, and writing it;
- reading the folder again as a reviewed list of changes;
- places, name forms, unions, pictures, writings, health and DNA as structured data;
- a map, a medical pedigree, a genogram, pictures on charts;
- a chart saved as a drawing, PDF or image; a wall chart over many pages; an interactive file for
  relatives (the book is plain HTML);
- **a chart placed in a Verity document** as ordinary shapes and text, so that it survives with the
  plugin gone; the plan's stage F3 and later;
- running behind a plugin gateway with grants, and the uninstall test;
- the archive kept beside the document as "extension-owned package data";
- correcting the data itself.

Built beyond the plan's first stage: the family book (as HTML only) and the proposed dates [note:
commits 2f61744a3, 3d8f40506, 43c0fb6c4].

**Left unanswered by the notes:** whether the plugin lays out a chart as ordinary shapes or the
core gains a chart of its own; and where the archive lives. The plan lists both as the owner's to
decide [note]. The AI authoring proposal later offers a third way for the first: each placed box
is a named kind that says which record it came from. It says nothing in it was tried [note].

## Places where this card differs from an earlier one

All three were read again in the code on 2026-12-10. This card was right, and cards G and P now say
the same (corrected 2026-12-10 by cross-check).

- **Card P, L81 to L83, newer engine.** It says a part the opening code does not understand is
  refused and does not survive. That holds for the manifest, the journal and the outer levels of
  the import evidence. In the inner levels an unknown field is dropped, not refused (L188) [code].
- **Cards G (L48) and P (L83), newer engine.** They say a changed evidence payload is refused at
  open. The check is a seal over the bytes, so it finds a change only when the seal was not made
  again [code].
- **Card G, L48, "every saved struct refuses unknown fields".** True of the older document. Not of
  the files beside it: the library file, the font list and named window arrangements [code].
