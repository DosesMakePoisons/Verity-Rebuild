# Record brief, draft 1: a blind read

**Written 2026-12-10 for the lead, before the brief goes to the owner.** The reader saw only
`docs/BUILD_GUIDE.md`, `docs/CODE_STANDARD.md`, `docs/briefs/RECORD_BRIEF.md` (draft 1) and
`docs/briefs/RECORD_RULING_SHEET.md`: what a builder sees. No other brief, lesson card, review,
triage or gaps file was read, and no old code. Findings are numbered by section so a redraft
can answer each. "Walked by hand" means the rules were followed on paper; "run" means a script
was run (section 6 says which).

**Verdict:** needs another draft. The byte layout it does work out is right, and every worked
number was reproduced. But the rules for opening, repair and undo have cases that lose a
document or leave Undo stuck, and several saved bytes are not yet fixed by the words.

## The ten most harmful, in order

1. **(3.1) One flipped bit in record 2 loses a small document for ever.** A file with under
   1,048,576 bytes of records has one snapshot. If it is not sound, Opn 7 refuses the opening
   (`no_snapshot_readable`), though every later record is whole. R9 and R13 say never.
2. **(4.1) The plain Undo key can be refused, and stay refused.** Und 6 is false: an undo out
   of turn can remove a thing that the latest record's reverse points to. Walked below.
3. **(3.2) Opening starts from the latest snapshot in the file's order, joined or not.** An
   old snapshot written twice, or found inside a damaged asset, becomes the state, and the next
   record takes a number already used.
4. **(4.2) A redo out of turn can build a document that never existed.** A redo's write that
   only puts items in has nothing earlier to check, so Rec 4 passes it at the wrong place.
5. **(1.2, 1.3) Bytes of the records Record makes by itself are not fixed.** The time of a due,
   repair, first or clean-copy snapshot, and fields 8 and 9 of roll, snapshot, undo and redo
   records, are not stated. Two builders write different seals.
6. **(1.5) When an asset's bytes are checked has two answers.** Fil 4 and Dmg 5 need every
   part fingerprinted at opening; Ast 2, Opn 10 and section 5 say at first read.
7. **(2.2) A burst can be refused at its closing after the typing is in the document.**
   `record_too_large`, `journal_full` and `unknown_actor` are judged at the closing. Only
   `disk_refused` has a stated result. This is the old trap of L63 again.
8. **(1.9) What opening checks in a record, beyond its writes fitting, is not stated.** With
   decision 20 this is the published rule for records from other programs.
9. **(1.8) What a form 1 program does with another form, or another layout number, is not
   settled.** Fil 4 makes such a record not sound before Opn 4 can refuse by name. This is
   fixed for ever in every program released.
10. **(2.4) The counter of identities after a refusal.** Gen 1 says the document is as it was;
    need 5 says nothing lowers the counter. The two give different identities to the next
    thing made, and so different saved bytes.

## 1. Statements two builders could read two ways

### The saved form

- **1.1** Sea 1, the row for tag 0x00, ends in the middle of a sentence: "It stands for a
  value that may be left out, and is". The rest is missing. A builder cannot tell what was
  meant to follow, such as where nothing is allowed.
- **1.2** The time (field 7) of a record nobody asked for is not stated. Add 1 gives the time
  of a change, and Bur 2 of a burst. Nothing gives it for: the first snapshot (Sea 7 names one
  time, for record 1); a due snapshot (Snp 4); a repair snapshot (Dmg 3); an upgrade snapshot;
  and the two records of a clean copy (Cop 2). Reading A: nothing. Reading B: the time of the
  record that made it due, or of the caller's word. The seals differ.
- **1.3** Fields 8 and 9 (given, worked from) are stated only for a change (Add 1, Add 5). For
  roll, snapshot, undo and redo records nothing says they are empty. Reading A: always empty.
  Reading B: an undo copies its target's names, or takes what its caller hands in.
- **1.4** Add 5: "without a name of a thing the same record made". Reading A: only the name of
  the thing itself is left out. Reading B: the names of its lists too. Not said either: a name
  of a thing the record removed; a name the caller adds for a thing that does not exist.
- **1.5** Fil 4 says a part is sound when "the body has the fingerprint written after it", for
  every kind. Opn 2 walks by soundness. So opening fingerprints every asset, up to
  1,099,511,627,776 bytes each. But Ast 2 says an asset's bytes are "checked against it the
  first time they are read after an opening", section 5 says they "are not checked until first
  read", and Opn 10 puts "Every asset's bytes are checked as well" in the long check that an
  opening never runs. Dmg 5's second row ("One bit in an asset's bytes ... 1 mark") needs the
  first reading. The two readings give different findings, a different word owed, and a
  different answer to Ast 1's "already holds a sound part".
- **1.6** A header that is not sound. Opn 5 says "record 1 joins the header (Sea 6)". Reading
  A: with no sound header record 1 cannot join, and there is a break (`does_not_join`).
  Reading B: the header's body is rebuilt from Fil 3 and the project found, and record 1
  joins. Also: Opn 8 makes only "an unsound run or a break" history. `header_unsound` is
  neither, so it reads as new at every opening, a word is owed each time, and Dmg 4's "reports
  history only" fails for Dmg 5's seventh row.
- **1.7** Opn 3 is circular. A record is sound only when it is "of this file's project" (Fil
  4). With no sound header the project is "that of the first record found". A record of
  another project placed first then names the project, and every true record is not sound.
- **1.8** Records of another form. Fil 4 asks that a record be "spelled as Sea 1 to Sea 5 and
  Rec 1 to Rec 3 say". A form 2 record with another content is then not sound: an unsound run,
  and the file opens without it. Opn 4 wants `newer_form` instead. Which is judged first is not
  said, nor whether a later form may hold more than ten fields (Sea 5 fixes only the first
  five). The header's "whole 1, the number of this layout of parts" has no rule at all: a
  layout 2 header is only "not spelled as Fil 3 says", so `header_unsound`, and the program
  walks a layout it does not know.
- **1.9** Opening applies a record when it joins and its writes fit (Opn 6) and the state is
  not broken (Opn 7). Nothing says what opening does with a record that is spelled right but
  could not have come from these rules: an actor not on the roll; a roll record whose identity
  is not the next, whose earlier name is wrong, or whose name breaks Rol 3; more than 64 items
  given, or a bad label; writes not in normal form; names worked from out of order or twice; a
  change with no write; an undo whose target is not in force, or is not a change record, or
  whose writes are not the target's reverse. Each could be "not sound", `does_not_fit`, or
  taken as it is. Under decision 20 this decides what another program may write.
- **1.10** Rec 4, shape 4: "The list holds exactly the earlier items at that place." With no
  earlier items, a place past the end of the list either fits (nothing was there) or does not.
  A negative place is not covered either. See 4.2 for where it bites.
- **1.11** The project's own entry. Need 5 says the counter "is not a written value" and "a
  snapshot holds it, in the project's own entry". Rec 4 says "The counter of identities is not
  in any write". So thing 0's own values are spelled with the counter in a snapshot and
  without it in a write of shape 3, or the counter is a fifth part of that one thing. Neither
  is said, and Rec 4's "exactly the earlier own values" depends on it.
- **1.12** Rec 2: "the number of one of its lists". Places are "counted in items from 0" (Rec
  3). List numbers have no stated base, and Sea 3's "a list of its lists" does not say whether
  a list's number is its position there or a number from need 6's table.
- **1.13** What an item of text is. Rec 6 writes `new "Hello"` and counts a backspace as one
  item. Sea 3 says a list is "a list of items". Whether a typed letter is one scalar value, one
  byte or one cluster, and which tag spells it, is left to need 6, but need 1 does not say
  that it must be settled there. The same holds for "two wide wholes" for a rounding's loss:
  a group of two, or two fields.
- **1.14** Rol 3: "no control character and no space at either end". Which characters are
  control characters, and which are spaces (U+0020 alone, or every white space), is not said.
  Two builders refuse different names, and Add 4 uses the same rule for labels.
- **1.15** Rol 1 gives a roll entry "one of the seven kinds". Kind 7 is Verity itself, which
  "is never on the roll" (decision 12). Whether a roll record of kind 7 is refused, and under
  which name, is not said.
- **1.16** Fil 2 names kinds 1 to 5 and "Any other kind from 6 to 255". Kind 0 is not covered.
- **1.17** Sea 3 says a value Numbers would not make is not sound. Nothing says the same for
  Record's own values: a true-or-false of 2; a negative identity, place, count or record
  number; an identity above the top; a count whose highest bit is set.

### Order, and words with two senses

- **1.18** Add 7 ("After a record is accepted, a snapshot that is due is added") stands under
  "Adding a change". Whether a due snapshot also follows a roll record, an undo, a redo, or
  the word of Dmg 1 is not said. The twin files differ if the builders differ.
- **1.19** Add 2 puts the changes to Document before Add 4's checks, "in this order". Reading
  A: a project opened for reading answers `change_refused` when Document also refuses. Reading
  B: `read_only` is judged first. The same for `word_needed` and `unknown_actor`.
- **1.20** Gen 1: "Record shortens the file to the length it had before that write". Some
  operations write several parts: the word of Dmg 1 (marks, then a snapshot), a record and its
  due snapshot, a burst's closing and then the operation that forced it, an asset and then its
  record. Reading A: only the failed write is taken back. Reading B: the whole operation.
- **1.21** Bur 3: a burst closes when "it has taken its 100th typing change", and "The 101st
  typing change opens a new burst". If the closing fails (Bur 5) "the burst stays open". The
  101st then either joins it, so it passes 100, or opens a second, which Bur 2 forbids. Is the
  100th change, which "asked for the closing", itself refused, and is it then still in the
  document? Does a typing change with nothing to do, or one Document refused, count?
- **1.22** Four words carry two or more senses, and one sentence depends on which: **mark** (a
  set-aside mark, a format mark, Numbers' mark); **name** (Rec 2's name, an actor's name, the
  name of a state, a fixed name); **kind** (of part, record, actor, thing); **place** (in a
  list, in the file). Add 4's "each label is one a name may be" means Rol 3 only by its
  citation. H10 asks for one plain word each.
- **1.23** "The last sound record" (Wri 2, Dmg 3, Opn 8): the last in the file's order, or the
  one with the highest number? They differ when a part is repeated or moved (3.2, 3.3).
- **1.24** Opn 10: "the state is built from the snapshot before it and compared". Built up to
  which record, and what happens at a break, at a record that does not fit, or at a repair
  snapshot, which by design differs from the records before it? And `snapshot_differs` has no
  stated result: is it new, is a word owed, what does the word add?
- **1.25** Wri 3 step 4 gives the file its name, "which fails if that name is taken". The
  language's own rename writes over a taken name on every system. How to get a rename that
  fails (a hard link, a check first, a system call) is left to each builder, and a check first
  is a race. Step 1 does not say what happens when the `.verity-new` file exists; Wri 4 says
  it is written over, beside "No whole file is ever written over an existing one".
- **1.26** Ast 4 says a labelled part's body "is a group of two". Fil 4 says "Nothing more is
  asked of ... a labelled part". A kind 4 part with any other body is then sound and has no
  label; whether it is kept, and what "in force" means for it, is not said.
- **1.27** Opn 6 builds from the latest snapshot "that the program can read". Opn 7 defines
  not readable as broken or not spellable. A snapshot whose part is not sound is not a record
  at all. Whether `snapshot_unreadable` is reported for it, beside `unsound_run`, is not said.
- **1.28** Cop 2 does not name the actor of the clean copy's snapshot (Snp 3 names it only for
  reason 1; Rol 4 rules out actor 0), nor say that record 1 names itself as its actor.

## 2. Results not stated at a limit, when empty, or on a loop

- **2.1** The word given when no word is owed. Section 7's crash proof gives the word after
  every stop, also those that leave no finding. Refused, or done with nothing added?
- **2.2** A burst refused at its closing. Bur 1 puts each typing change "to Document at once".
  Add 4's checks run at the closing (Bur 4). Bur 5 covers `disk_refused` alone. For
  `record_too_large` (a typing change may be a large paste), `journal_full`, `unknown_actor`
  and `read_only` the typing is already in the document and can never become a record. Rec 8
  says a size is judged "before anything is changed"; for a burst it is not. Bur 1 does not
  say that typing is refused in a project opened for reading, or from an unknown actor.
- **2.3** Rec 10 says two states have equal names "only when ... their open bursts have taken
  the same changes". Walked by hand: type "x", "y" (the count is 2); delete both (4); the
  caller closes the burst, which has no write left, so no record; type "a", "b" (2). The name
  (same number, same seal, count 2) now stands for "xy" and for "ab" within one opening. The
  door leans on this name to refuse a change that names an out-of-date state.
- **2.4** The counter after a refusal. Add 2: a grouped edit's first changes make things, the
  third is refused, "the document is as it was before the first". Need 5: "nothing lowers" the
  counter. If it stays raised, the next thing made takes a higher identity than a reopened
  file would give, and Gen 2 fails. If it is lowered, need 5 fails. The same after
  `disk_refused` (Add 6), and after a trial run. Linked: a thing made and removed in one
  burst (Enter, then backspace) is not joined by Rec 5, so the burst leaves a record that
  changes nothing, where Rec 6 says "x" typed and deleted leaves none.
- **2.5** At the top record number, 9,007,199,254,740,991, every operation that adds a record
  is refused. Not said: that the plain Undo is then refused (against Und 6); that a due or a
  repair snapshot cannot be taken, so a damaged file there cannot be repaired; and how the
  test's "made file" is made, since by Opn 6 a chain may begin at any number after a break.
- **2.6** Decision 23: "The roll has no limit of its own ... the record numbers run out first."
  Not so: every snapshot holds the whole roll (Rec 1), so Rec 8's size limit is met long
  before, and from then on no snapshot can be taken (Snp 5).
- **2.7** 64 items of 16,777,216 bytes are 1,073,741,824 bytes, the whole of a seal form's
  limit. So 64 full items never fit. Not wrong, but the two limits are not independent, and
  the table reads as if they were. Not said either: an item of no bytes; two items under one
  label.
- **2.8** Snp 5: a due snapshot too large "is then not taken". Whether it is tried again after
  every later record, building the whole state each time to learn its size, is not said. Nor
  what a program does on reading a record above its own limit, which decision 23's "can be
  widened later" needs for an older program.
- **2.9** Rec 10: "Before record 1 the number is 0". No project can be in that state: a file
  of only a header is refused (Opn 3), and a new project is written whole (Wri 3).
- **2.10** Lst 1 gives, for each change record, "whether it is in force". It does not give
  which was undone last, so the caller cannot name the target of a plain Redo from it, nor
  tell that there is nothing to redo.
- **2.11** Cop 1: when the burst "could not be closed into the original ... it is closed into
  the copy". The copy then holds a record the original lacks, under the same project
  identity. If the author stays in the original and the burst later closes there, do the two
  files hold the same record under that number? Only if the time and actor are the same;
  not said.
- **2.12** An undo of an undo is not a case: an undo record is `not_a_change_record`. That is
  stated and has one answer. An empty journal cannot exist (2.9). A burst of one change and a
  record of no changes (Add 3) have stated results.

## 3. Crash and damage

### The steps, walked

Wri 1 and Wri 2 give a result for a crash after each of the four steps of one record, and Wri
3 and Wri 4 for each of the five of a whole file. Those are complete for one part. The gaps
are in operations made of more than one write:

- **3.5** The word of Dmg 1 writes one mark for each run and break, then perhaps a repair
  snapshot. A crash after the first mark leaves some findings vouched for and others new, and
  perhaps a half-written mark. The next opening owes a word again. The door "gives that word
  itself after a crash's unfinished last write, and asks the author otherwise": here both hold,
  so the author is asked a second time about the same damage. Section 7 expects "no question"
  for every stop inside "the word of Dmg 1".
- **3.6** No stated result for a crash, or a refused write, at these points:
  1. After a record that made a snapshot due, before the snapshot. Snp 4 says "tried again
     after the next record" for a write that failed; for a crash, nothing, and opening writes
     nothing.
  2. After a burst's closing record, before the undo, change or copy that forced it. The
     state after the burst is implied, not said.
  3. After a failed write that could not be shortened (Gen 1: "they are an unsound run"). The
     session goes on. Is a word owed at once? Is a mark written before the next record? Opn 9's
     "every byte lies in a sound part ... after every operation" is false from then on.
  4. In a full copy whose burst is closed "into the copy": after the copy's bytes, before the
     added record. Wri 3 writes a whole file, then this adds to it.
- **3.7** Ast 2 checks an asset "the first time [it is] read". If that check fails in the
  middle of a session, nothing says what follows: a finding, a word owed, a refusal to the
  reader of the bytes.
- **3.9** Decision 20 lets another program add records; decision 22 trusts the system's lock.
  On systems where that lock only advises, another program can add to the file while Verity
  has it open for change. Nothing says what Verity's next write then does.
- **3.10** Wri 4: the `.verity-new` file "is never read, and the next whole-file write to that
  name writes over it". If another running program is still writing it (a clean copy under
  way), its work is written over with no refusal.

### Damage

- **3.1** A file with one snapshot. Snp 4 takes a second only after 1,048,576 bytes of
  records. Until then record 2 is the only snapshot. One bit changed in it, or the file cut
  inside it, gives `no_snapshot_readable` (Opn 7): refused whole. Records 3 onward are sound
  and hold every write. R9 says "A document is never stranded"; the proposed R13 says "A seal
  that fails never refuses the whole file". The first snapshot is "the project as Document
  makes it new" (Snp 3), which the program could make again, but no rule uses that.
- **3.2** Opn 6 builds "from the latest snapshot, in the file's order, that the program can
  read". It does not ask that the snapshot join. Walked by hand: records 1 to 60, snapshots at
  2 and 40; the part of snapshot 2 is written again at the end (section 7 lists "one written
  twice"). The latest snapshot is now the copy of 2. Its record does not join, so there is a
  break; the building "reaches the last sound record"; the state is that of record 2. On the
  word there is one mark and no repair snapshot (Dmg 1), and the next record "joins the last
  sound one": it is numbered 3. Fifty-eight records of work are gone from the document, and two
  records hold the number 3. The same follows from Opn 2's byte-by-byte walk inside a damaged
  asset whose bytes hold an older copy of the same project: its parts are found and are sound.
- **3.3** A record written twice. The second copy does not join (`does_not_join`), and Opn 6
  "stops before the first record that does not join". The record after the copy does join the
  copy. So one harmless repeat of record 30 costs records 31 to 60 at the repair. "Two
  neighbours exchanged" costs the same.
- **3.4** Dmg 5's sixth row: one bit in snapshot 40 gives "the state after 39". Records 41 to
  60 are sound and would fit, since a snapshot "changes nothing", but 41 does not join 39. So
  one bit in the latest snapshot costs everything after it. Decision 10 rejects the lead's
  rule for just this ("one flipped bit early in a long journal would then cost everything
  after it").
- **3.8** A bit changed in each place asked about, by the rules as written: in a head, the
  check bytes fail and the part is an unsound run; in a body or in a seal, the fingerprint
  fails, the same. Both have stated results for a record (Dmg 5). For a labelled part or a
  part of an unknown kind the same rules make the author answer a question about bytes Verity
  never reads; that follows from the words but is nowhere said to be meant.
- **3.11** A file cut short has a stated result at every length except those inside record 2
  or before it (3.1), which no crash can produce (Wri 3) but damage can.

## 4. Undo

- **4.1** The plain Undo refused. Walked by hand against Und 2, with every record in force:
  - E makes a thing X.
  - R changes C's own values, so that C points to X.
  - L changes C's own values, so that C points to nothing.
  - Undo of E, out of turn. R and L wrote C, not X, so nothing is `later_change_in_the_way`.
    "A check that a thing exists is not a read", so nothing is worked from X. X is as E left
    it. Nothing points to X, so nothing is broken. The undo is taken, and X is gone.
  - Plain Undo now names L, the latest change record in force. Its reverse points C to X,
    which is not there: `would_leave_broken`.
  - Undo of R is refused too (`later_change_in_the_way`, naming L).

  Undo is stuck until the author finds and redoes E. Und 6 ("the latest change record in
  force is never refused for the last four causes"), decision 8 ("the plain Undo key is never
  refused") and the sheet ("The plain Undo key is never affected") are all wrong. Und 6's
  argument covers `not_as_it_was` only.
- **4.2** Redo out of turn. Walked by hand: a paragraph's list holds "pq". E puts "abc" in at
  place 0. T puts "X" in at place 1. Undo T, then undo E (allowed: T is not in force). Redo T:
  no later change record in force wrote the list (Und 3); T's write has no earlier items, so it
  fits wherever place 1 exists (Rec 4). The list becomes "pXq", which never existed. Und 3
  looks only at later records; a redo also rests on the earlier records that were in force
  when its target was made. With an empty list, place 1 is past the end (1.10). The same holds
  for an object put into a page's order. Decision 8's "an undo puts back exactly what was there
  and changes nothing else" is not true of a redo.
- **4.3** Redo and "worked from". T stored a result worked from a thing E wrote. Undo T, undo
  E, redo T: nothing refuses, and the stored result is back without what it was worked from.
  R4 speaks of undo only; the brief gives redo no matching rule.
- **4.4** Und 8 closes the open burst before an undo is judged. But the undo "names its
  target" (decision 8a), and the caller chose that name before the closing. A window that
  named the latest record in force then undoes the change before the burst, not the typing.
  The brief should say the caller closes the burst and then asks Lst 1, or that Record does.
- **4.5** Und 2's order puts `no_such_record` first. For a target number that is the damaged
  record itself (Dmg 5, row three, record 20), the answer could be `no_such_record` or
  `before_break`. For one behind a break whose kind cannot be read, `not_a_change_record`
  cannot be judged.
- **4.6** An undo record added by another program need not hold its target's reverse (1.9).
  Und 1 then counts the target as not in force though the document still holds its work.

Sequences tried that gave one answer and no broken document: an undo of a record whose thing
a later record removed (refused, naming the later record, by Und 5); an undo out of turn
across a grouped edit (the whole record is judged); a redo after a new change to the same
thing (refused by Und 3) and to another thing (taken); an undo while a burst is open, apart
from 4.4; two actors, one typing when the other types or asks an undo (Bur 3).

## 5. Contradictions

### With the guide

- **5.1 R4** says an undo "is refused only when" one of two things holds. Und 2 adds
  `not_as_it_was`, `would_leave_broken`, `not_in_force` and the three `before_` causes. The
  sheet's line 8b owns up to two of them. Decision 24's list of guide wording does not name R4.
- **5.2 R8** says "new code never has to replay old records". Decision 9 has new code read
  "records of an earlier form ... where they follow that form's latest snapshot, forward". R8
  also says a snapshot "is taken at each upgrade of the program"; decision 9 takes it at the
  first write by a program of a new form. The sheet's line 9 says only "Accept R8". The owner
  would be ruling a changed R8 under that word.
- **5.3 Section 2, "Actor"** lists five: "a person, a script, a plugin, an AI or another
  program". Decision 12 saves seven, numbered. Decision 24 does not list this change, and the
  numbers are saved in every roll record.
- **5.4 R9** ("never stranded ... opened as far as it can be") against `no_snapshot_readable`
  (3.1), `not_a_save` and `newer_form`, each of which refuses the whole file.
- **5.5 G4** says everything but a plugin's journal "can be rebuilt from" the project journal.
  An asset's bytes are not in the journal (section 5, answer 1) and cannot be rebuilt. The
  set-aside marks are outside it too, and they decide whether the author is asked. R14 as
  proposed covers the assets; G4's wording is not on decision 24's list.
- **5.6 R1** and the word list ("the single ordered list of every record. It is the truth").
  After a repair, records stay in the file that "are not applied again" (Dmg 3), and after a
  cut-short last write a new record 60 stands after the bytes of the old one.
- **5.7 E1** says "Each fact that can be edited is held in one place". Under decision 1 a
  value is in the latest snapshot and again, as earlier and new, in every write since. To
  "change and write" the save, another program must add a sealed record in normal form.
- **5.8 V6** has each outside change previewed and accepted. Decision 20 applies a record
  another program added "with no preview". The brief says the two briefs differ; it does not
  say that the guide's own rule is on the other side.
- **5.9 O2 and C8** ("inputs and results are recorded ... reopening a project never runs it
  again"). A clean copy drops what was given (decision 14). What a script host does on opening
  a clean copy whose inputs are gone is not said.
- **5.10 Standard, section 9** ("No code for later"), which decision 18b itself cites. Step 3
  still fixes: part kind 4, which it "writes none" of; snapshot reason 3; `before_upgrade`;
  Upg 2 to Upg 4. None can be used or proved at step 3 (section 7 says so).
- **5.11 Rules checked with nothing found:** G1 (no item spells a double), G6, R2, R3, R5 as
  decision 5 reads it, R6, R7, R10, R11, R12, V3, V4, V5, O3, F6, X5, X10; open rulings 4, 10,
  11 and 14. Open 3, 5 and 6 are each given a decision.

### Within the brief

- **5.12** Decision 5: "opening starts from the latest snapshot, so the rule bounds what
  opening reads". Opn 2 walks every part and fingerprints every body; Lst 3 works its lists
  out "from the records after the latest upgrade snapshot, repair snapshot or break"; decision
  6 checks seals "whenever a save file is opened". Opening reads the whole file every time.
- **5.13** Decision 3 ("no byte in it is ever written over"), R14 ("only ever added to") and
  decision 10c ("never cut") against Gen 1 ("Record shortens the file"). Gen 6 is worded with
  care; the three others are not.
- **5.14** Cop 2: "The original is not changed", after "the open burst is closed", which adds
  a record to the original.
- **5.15** Decision 23: "Each can be widened later without stranding a document". Section 8: a
  document past Rec 8's limit "cannot be upgraded or repaired".
- **5.16** Section 6 (card O): "every name in 4.16 is caused by a case". Section 7:
  `before_upgrade` cannot be caused until a second form exists.
- **5.17** Decision 9: earlier-form records are read "only where they follow that form's latest
  snapshot". Decision 10b and Opn 7 fall back to the snapshot before when the latest cannot be
  read, which reads earlier-form records from further back.
- **5.18** Und 2 rests on "A check that a thing exists is not a read (the Document brief's Gen
  4)". That is a seventh need of Document, and section 2 lists six. A builder working from
  this text alone cannot see that rule.
- **5.19** Decision 4b says a crash loses "at most 100 typing changes". By Bur 3 the burst
  closes on taking its 100th, so an open burst holds at most 99.

### Between the brief and its sheet

- **5.20** Line 8a: undo and redo name "Any change record in force". A redo names one that is
  not in force (decision 8a).
- **5.21** Line 20: "must join and fit". The brief adds "and leave the document unbroken".
- **5.22** Line 18a gives another choice ("At step 3"); the brief gives none. Lines 17 and 19
  give other choices ("Build a reader", "Save them") that the brief does not set out or cost.
- **5.23** Line 4a leaves out "another actor typing". Line 15 leaves out choice (c).
- **5.24** "What follows a ruling" puts the second opinion, to be "taken before he rules",
  second in a list of what follows the ruling.

## 6. Worked numbers and worked seals

Run with `python -I` and `hashlib`, exact whole numbers, from the brief's words alone. The
script is `worked.py` in the scratchpad folder `blind_record` named in the order.

- **6.1 Every number and every seal matched.** Sea 4's fingerprint of no bytes. The time
  1,796,904,000. The header: body 79, part 132, head `89564552 4954590a 01000000 00000000
  4fec6d68 bd`, fingerprint `af8a904b ...`. Record 1: seal form 194, part 247, file 379, seal
  `1ff48510 ...`, and the one-bit line `f1cbb68e ...`. Rec 9: 172 and 225, 181 and 234. Dmg 2:
  68 and 121. Decision 23's limits are 2^53 - 1, 2^30, 2^40 and 2^24; Snp 4's is 2^20. A7's
  13 typing changes and its record numbers 1 to 12. Section 7's 246 stopping points.
- **6.2** The words did fix the bytes of record 1: the count of a group is its fields, nothing
  included; the actor is 1 (Rol 2); a person is kind 1 (Rol 1); the seal before is over the
  header's body, not its part. Each other choice was run and gave a different seal, so the
  example does tell a wrong build from a right one on these points.
- **6.3** Rec 5 was run against Rec 6: all four examples came out as written. Joining was then
  tried against doing the two writes in turn, and against the joined write's reverse, 200,000
  times with a fixed seed; 140,994 pairs touched and none was wrong.
- **6.4** Dmg 5 was walked by hand. All eight rows follow from 4.12 and 4.13, given reading A
  of 1.5 for the second row. The seventh row gives "1 mark" under either reading of 1.6, but
  the findings differ.
- **6.5** What the worked examples do not reach: no bytes or seal is worked for a change, an
  undo, a snapshot, a mark's part, a time of nothing, an item given, or a name worked from.
  The brief says these wait for need 6. They need not: one made-up kind of thing with two
  fields would let a change, its undo and a snapshot be worked now (see 7.1).
- **6.6** "246 stopping points for Sea 7's record 1" is right as a count, but record 1 is
  never written by Wri 1. It is written only inside a whole file (Wri 3), where a stop leaves
  the target untouched. The example should name a record that Wri 1 writes.
- **6.7** Rec 9's change record "with no write" cannot exist (Add 3). It is a floor, not a
  case; say so, or a case writer will ask for one.

## 7. The proofs it owes

- **7.1** The twin check is the only proof of most saved bytes, and it is an agreement, not a
  check of the outward step (X9). Where the brief can be read two ways (1.2 to 1.4, 1.11 to
  1.14, 1.18) the twins either agree on the same wrong reading or differ with nothing to say
  which is right. Worked seals exist for the header and record 1 only.
- **7.2** Und 6 is a "never" proved by an argument, and no case tries to break it (X8). Every
  proof in section 7 passes on a build that has fault 4.1, because the rounds of X10 undo
  "latest first" and redo "earliest first" and never out of turn. The same for 4.2.
- **7.3** Opn 9 claims an empty report "for every file these rules write, after every
  operation (X8)". That is a sample of sessions, and it is false after a failed write that
  could not be shortened (3.6, point 3) and after any crash and word.
- **7.4** Cop 3 claims "No byte of the original's journal is in a clean copy" and proves it
  with five planted marks (X8). Not planted: bytes in a set-aside run; a part of an unknown
  kind; an asset's bytes left by a crash (Ast 3); a time; an actor's identity. X6 plants a
  kept labelled part and kept given items, which the five marks would not catch.
- **7.5** "Every name in 4.16 is caused by a case" cannot hold at step 3 (5.16). Say which
  names are owed later, or the claim is untrue from the first gate.
- **7.6** The crash proof expects "no question" and then "the word is given" at every stop. It
  is wrong for stops inside the word (3.5) and unstated for stops with no finding (2.1).
- **7.7** "One document built three ways ... and by a full copy opened". A full copy is the
  same bytes read by the same opening, so the third way proves the copy, not the building.
  Replaying from record 2 needs a way to choose the snapshot that the part does not offer.
- **7.8** The expected results of the damage list are to be "fixed beforehand by the rules of
  4.12 and 4.13". For items 5 and 6 of that list the rules give the results of 3.1 to 3.3. A
  person looking at them (X7) should see a document lost by a repeated part, not pass it.
- **7.9** X6 plants "number a record after a repair ... so that two records hold one number".
  The rules themselves do that in 3.2, so the planted fault and the right build can agree.
- **7.10** "Opening calls no change of Document's" and "opening runs nothing outside Record
  and Document" are "never" claims with no stated way to see them. Without a seam that counts
  calls, a test of them cannot fail (X6).
- **7.11** Everything reaches the disk "through one small seam", so no proof touches the real
  rename that must fail on a taken name, the real lock "left by a process that has gone", or
  the folder's finish. Those differ by system and are where 1.25 leaves builders apart.
- **7.12** "The cases must fit the budgets of B3" (30, 60 and 180 seconds) is asserted. The
  crash proof stops at every byte of eleven kinds of operation, and the damage proof opens the
  fixture at every length, each with a word, a change and a second opening. No count is given.

## 8. The decisions list

- **8.1 Not rulable in one line.** The sheet splits 4, 8 and 18. It does not split: 10 (five
  parts, (a) to (e)); 16 (three); 9 (accept R8, form numbers, what is read, where undo stops,
  what a newer form does); 21 (R14's wording, who owns E1, section 10's wording, where a
  plugin's journal rides); 5 (one meaning, five triggers, two numbers); 23 (six limits). A
  "yes" to any of these rules several things at once.
- **8.2 No other choice given:** 4c, 8b, 8d, 21, 22, and in the brief 17, 18a and 19.
- **8.3 No cost given for the recommended answer:** 12, 19, 21, 22; 17 says "none known"; 23
  gives no cost for any single limit.
- **8.4 Costs that are missing:**
  1. Decision 3: with the disk full, nothing can be added, so Undo is refused too; and opening
     reads the whole file (5.12), which grows until a clean copy.
  2. Decision 18b: every field added later is a new form. By decision 9 that means an upgrade
     snapshot in every document, undo lost across it, and every older program refusing the
     file (`newer_form`). Steps 17 and 18 would each cost that.
  3. Decision 9: how often a form changes is not said, so the cost "undo is lost across an
     upgrade" cannot be weighed. A program one form behind cannot even read the file.
  4. Decision 8: the plain Undo can be refused (4.1). The stated cost says it cannot.
  5. Decision 5: a small file has one snapshot and no second place to start from (3.1).
- **8.5 Pairs that cannot both be ruled as recommended:**
  1. 5 and 10: "whole state, due by size" leaves most files with one snapshot, and 10 then
     cannot keep its promise that damage "costs history, not the document" (3.1).
  2. 5 and 6 with 19: opening cannot both be bounded by the latest snapshot and check every
     seal and rebuild both lists from every record (5.12).
  3. 8b and 8's stated reason: `would_leave_broken` and "the plain Undo key is never refused".
  4. 9 and 10: 9 limits which earlier-form records are read; 10 must read further back when
     the latest snapshot is damaged (5.17).
  5. 9 and 23: an upgrade needs a snapshot; a document past the record limit can take none.
  6. 18b and 16b with 19: "Nothing is saved for later" against a labelled part defined now for
     a later step's kept placing and saved lists (5.10).
  7. 20 and 22: another program may add records, but only Verity's own lock keeps two writers
     apart (3.9). And 20 against the guide's V6 and the door brief's decision 13.
  8. 12 and the guide's word list, until that is changed (5.3).
  9. 1 and the Document brief as it stands (needs 2 and 3). The brief says so plainly.
- **8.6 What cannot be changed after the first release, and whether the brief says so.**
  Decision 18a says once that the form is published then. Only 13 ("adding it later needs a
  new form") and 23 ("can be widened later") speak for themselves. The others do not say it:

  | Decision | What is fixed for ever | Said there? |
  |---|---|---|
  | 1 | Records hold values; the four shapes of a write | No |
  | 2 | One record for a grouped edit and for a burst | No |
  | 6 | SHA-256; what a seal is taken over; record 1 tied to the header | No |
  | 7 | Tags, widths, byte order, the head, the marker, part kinds | No |
  | 9 | The first five fields; what a program does with a newer form | In part (Sea 5) |
  | 11 | A clean copy keeps identities and the counter | No |
  | 12 | The seven kinds and their numbers; actor 0 | No |
  | 13 | Whole seconds from 1970 | Yes |
  | 14 | The shape of a given item | No |
  | 21 | Part kinds 1 to 5; unknown kinds kept | No |
  | 23 | Each limit | Yes, as "can be widened"; see 2.8 |
  | 4.16 | Every refusal's and finding's fixed name (standard, section 9) | In 4.16 only |

  Rec 5's normal form, Snp 2's reasons and Dmg 2's mark are fixed as well, under no decision.
- **8.7** Decision 24 is "a pointer, not a decision" on the sheet, but it carries rulings: G1's
  and V3's wording, and R5 and R8 "as decisions 5 and 9 read them". It leaves out R4 (5.1),
  "Actor" (5.3), G4 (5.5) and E1 (5.7).

## Sections that gave nothing to report

- **The layout of bytes that is worked out:** Sea 1's tags and widths, Sea 5's ten fields,
  Sea 6, Fil 1 and Fil 3. Read one way and reproduced to the bit (6.1, 6.2).
- **Rec 5's joining and Rec 6's examples.** Reproduced; none wrong in 200,000 trials (6.3).
- **Wri 1 and Wri 2, and Wri 3 and Wri 4, for a single part and a single whole file.** Each
  step has a stated result.
- **Rec 7 and Rec 8 at their limits,** for a change that is not typing.
- **Section 5's four answers (A6) and the session (A7),** apart from the asset check (1.5).
  The session's record numbers, refusal and notices follow from the rules.
- **Section 6, the look-backs.** Judged only for what they assume; each names its statement.
- **Section 3 (what the part holds) and section 8 (left out on purpose).**
- **Decisions 13 and 15.** Each is rulable in a line with its cost and other choice plain.
- **Guide rules** listed in 5.11.
