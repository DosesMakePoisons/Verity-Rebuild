# Record: look-backs for the seers

**Proposed 2026-12-04 by the brief writer. Approved by the owner on 2026-12-05 ("Yes, approve
the Record list").**

The owner said on 2026-12-04 to keep preparing later steps ahead of time while the Numbers brief
waits for his ruling. Step 3 is Record. The brief writer asks these questions because the Record
brief must say how the old system saved a change and where that went wrong, and the brief writer
may not read old code to find out (A2). No seer starts until the owner approves this list (A3;
guide section 25, item 3). Each answer is then written into the brief, so it is never asked
twice (A5). This is the list of questions only, not the brief.

## How every card answers

- It says what the old system did, the numbers, the trap it fell into and the test that caught
  it, in words and with no old code (A4). It gives no advice on the new design and no view on an
  open ruling; the guide and the owner decide.
- Where the old code, tests and notes hold no answer, it says "not found" and where the seer
  looked. It never guesses. Each fact is marked as read from code, a test or a note.
- A question about a limit has four possible answers, and the card says which: the number
  wrapped round, stopped at the limit, caused a panic, or came back as an error.
- The old tree holds a newer engine and an older system. Each answer says which it is about, and
  answers for both where both have the thing. A fault is given with its ledger row, if any.
- The questions use the guide's words, and the seer finds each old thing by what it does. Where
  the old code used another word, the card gives it once and says what it meant. The Numbers
  cards name `verity-journal`, `verity-witness` and `verity-package`; the card says in a line
  what each was for. The guide's package, a file a community shares, may be another thing.
- The save file is told by what it did, not by its bytes. A size is given in bytes, as measured,
  with the document it was measured on. No timings (B3, P5).

## Earlier answers this list relies on (A5)

The Numbers cards answer these, and they are not asked again. Cards here are lettered from L.

- **L27:** the newer engine's journal wrote an angle as a signed 32-bit count of microdegrees
  when that was exact and as nanodegrees otherwise, and its reader took both. One value had two
  written forms. L63 asks whether other numbers did, and what compare and a seal made of it.
- **L5, L10:** a length was written as a ratio of points in lowest terms; any other was refused.
- **L17, L18, L26:** the nesting prototype saved a child's positions as 64-bit whole numbers in
  a sealed part of the save, bound to one revision. One changed seal byte, or a later journal
  set beside it, was refused on opening, both under the name "metadata". A fraction the save
  could not hold went into a sealed side file. Card O asks what else was bound so.
- **L13:** moves of a length, done and then undone, ended exactly where they began.

No Document card (E to K) was in `docs/lessons/` when this list was written. This list leans on
their questions and repeats none: L40 (stored states that counted as broken, and the check on
opening); L41, L42 (identity, through an undone delete and a reopening); L48 (extra data kept
unread); L52 (a finished result read back as the truth); L53 (a lasting place in text); L56 (an
asset inside the save or beside it); L60 (an answer that differed after reopening).

## Card L: records and the journal

- **L61.** What was the smallest saved change, and what did the old code call it? List its kinds
  and count them. Did each kind hold the new values only, the earlier values as well, or an
  instruction to be worked again? Could an importer or an add-on add a kind? *Feeds R1, T6, O2.*
- **L62.** What did each record name: who or what made it, when, and what it changed? Down to
  what grain was the changed thing named: the document, a page, one object, a run of text? Did a
  record also name what it had only read? *Feeds R2, R4.*
- **L63.** How was each kind of number written in a record (a length, a ratio, an angle, a
  decimal), and in what width? Could one value be written in two ways, as L27 found for an
  angle, and did compare or a seal then treat the two as different? Did a double ever reach a
  record, and through which rounding? *Feeds G1, N3, N5, E1.*
- **L64.** Which records were made by something other than the author's hand: a script, an
  importer, an add-on, a number fed from outside, the program repairing something? Did the
  record name that maker and hold its inputs and results? Did reopening use the saved results or
  run the maker again? *Feeds R2, O2, C8, C9, open 11.*
- **L65.** Was there one ordered list of every record, or several (for each page, each asset,
  each run of text)? What fixed a record's place: a counter, the clock, its place in the file?
  Give the counter's type and width and what happened at its limit. Could two records hold one
  place, or a record's place change after it was written? *Feeds R1, G4, H7.*
- **L66.** Which lists were worked out from the journal: one for each page or asset, a diary a
  person could read (L27 names a page diary)? Was each saved, or rebuilt on opening? When a
  saved one disagreed with the journal, which won, and which faults came of it? *Feeds G4, V4.*
- **L67.** Give the sizes measured in tests or notes: bytes for one typed character, for one
  moved object, and the largest journal seen. Was the journal ever shortened, packed or cut off,
  and what could no longer be undone or read afterwards? *Feeds R1, R3, R8, R12.*

**Must not hold:** a real document's record. **Numbers as:** whole counts; widths in bits; bytes.

## Card M: undo, redo and grouped edits

- **L68.** How was an undo carried out: by removing the last record, by moving a mark back along
  the journal, or by adding a new record? What became of undone records when the author then
  made a new change? Could an undo reach past a save, a reopening or a snapshot? *Feeds R3, R8.*
- **L69.** How much did one undo take back: one record, one run of typing, everything since a
  pause? How were several changes made one step (a drag, a paste, a script's run), and was the
  grouping saved in the journal or known only to the window? *Feeds R5, R7, C5, open 3.*
- **L70.** Was undo always of the latest change, or could an earlier one be undone while later
  ones stood? When a later record had changed or deleted the thing an undo would put back, what
  happened: a refusal (give its words), a wrong result, or a silent overwrite? *Feeds R4, R10.*
- **L71.** Did an undo put back earlier values held in the record, or work the change backwards?
  For which kinds of change did do, undo and redo, repeated, not end exactly where they began,
  counting identities (L42) and order within lists as well as numbers? Give each test with its
  count of repeats, and each fault no test caught. *Feeds T6, R3, X6, X10.*

**Must not hold:** how the window offered undo. **Numbers as:** whole counts; drift in units.

## Card N: bursts, crashes and snapshots

- **L72.** How was typing saved: a record for each key, each word or each run? What closed a
  run: a pause (how long), a count of characters, a move to another place, a change of format, a
  save? Give each number and say where it was set. *Feeds R5, open 3.*
- **L73.** Between two saves, was each record put on disk as it was made, at a fixed interval, or
  only on a save, and when was the disk made to finish writing? By test or note, how much work
  could a crash lose at most, and what did the author meet on reopening? *Feeds R5, R9, open 3.*
- **L74.** Did the old system keep a record of the whole state at one moment? When was one taken
  (every so many records, on a save, on closing, on a new version of the program)? What did it
  hold and leave out, and at what measured size? Did it sit in the journal's order and under its
  seals, or beside them? *Feeds R5, R8, G4.*
- **L75.** Did opening replay every record from the first, or start from the latest snapshot and
  replay the rest? Did a test prove that both ways gave the same state, and which faults made
  them differ? What happened when a snapshot was damaged or missing? *Feeds R8, R9, G4, X9.*

**Must not hold:** a view on open ruling 3 or 5. **Numbers as:** pauses as set in code; bytes.

## Card O: seals

- **L76.** What carried a fingerprint: each record, a snapshot, a part of the save, the whole
  file? Did it cover the written bytes or the values (L63), was each chained to the one before,
  and by which function and width? What did no seal cover? *Feeds section 2 (Seal), G1, F6, V3.*
- **L77.** When was a seal checked: on opening, on adding a record, only on request? On a
  mismatch, was the whole file refused, opened up to the break, or repaired? Give each refusal's
  words. L26 found two faults refused under one name; which others shared one? *Feeds R9, R10, X8.*
- **L78.** Which ordinary acts made seals be worked again or broke the chain: an undo, a
  snapshot, a save under a new name, a new version of the program, a save without history? Which
  faults refused an untouched file as altered, or accepted an altered one, and which test caught
  each? *Feeds R3, R8, R12, X6.*

**Must not hold:** a seal or key from a real file. **Numbers as:** widths in bits; what was covered.

## Card P: the save file: writing, reopening and refusing

- **L79.** List the steps of one save, in order. Was the file written over in place, added to at
  its end, or written afresh and swapped in, and was it one file or several? After each step,
  what would the disk hold if the program died there, and what did reopening do? *Feeds R9, E1.*
- **L80.** Which tests stopped a save part-way: at every step or at a sample, and by what means?
  Which leftover files did a crash leave, and what cleared them? Which faults in saving, crashing
  or reopening, by the ledger or the notes, got past every test? *Feeds R9, X5, X6, X8.*
- **L81.** How did a save say which version wrote it? How did newer code read an older save: by
  replaying its records, by changing them once, from a snapshot, or by refusing? What did older
  code do with a newer save? Which faults came from a record whose meaning changed between
  versions? Were older saves kept as fixtures? *Feeds R8, R11, E1, open 5, open 14.*
- **L82.** List everything refused on opening, each with its words and its cause. Was a damaged
  file opened as far as it could be, repaired, or left unopened? What was reported, and how many
  questions was the user asked? *Feeds R9, R10.*
- **L83.** What did the save carry besides records: settled lines of text, drawn pages, small
  pictures, the lists of L66, assets (L56), extra data (L48)? On opening, was each loaded as the
  truth, compared, or rebuilt? Did a part the opening code did not understand survive an open
  and a save? *Feeds G4, V4, O4, X14, open 6.*

**Must not hold:** the old file's layout or field names. **Numbers as:** numbered steps; bytes.

## Card Q: the clean copy, and two copies of one document

- **L84.** Could the old system save the present state without its history? What did that save
  still carry: undone records, deleted text or objects, earlier values, assets no longer used,
  makers' names, seals? Did a test search the result for something deleted? *Feeds R12, X8.*
- **L85.** What happened when one save was opened twice at once, or when two copies of one
  document were each edited and then brought together: was the second opening stopped, did the
  last save win, or were the changes combined? If combined or followed, what settled their
  order, and what happened when both had changed one thing? Give the tests and the faults. If
  the old system had none of this, say so and where the seer looked. *Feeds R1, R6, R9, G6.*

**Must not hold:** a view on open ruling 4. **Numbers as:** each thing left behind, by name.

## Considered and left out

- **The bytes of the old save file.** E1 gives the new save its own description, and R11 (open
  14) does not ask the rebuild to open old saves. Card P asks what the file did.
- **What the document held, identity and links.** Cards E to K.
- **Timings of saving, opening and replaying.** B3 and P5 trust no figure from the old machine.
  Sizes are asked, because a size does not depend on the machine.
- **The reader's view (V1 to V7), signing (V8), the form of a package file, and an add-on's own
  history (O3).** Steps 15, 18, 6 and 5. L83 and L64 ask only what the old save and journal held.
- **How the window offered undo or reported a recovery; how a drag became one record (T4).**
  Step 10. Trial runs and the door are step 4.
- **What the new part's types, names, save form or tests should be, and any view on open
  rulings 3, 5, 6, 11 or 14.** A seer reports what was, not what should be.

## Open rulings that hold up step 3

The guide's table (section 24) sets these five against step 3. The Record brief needs each.

- **3.** What closes a burst, what protects typing from a crash, and how much one undo takes back
  (R5). L69, L72 and L73 bring the old facts.
- **5.** Whether a snapshot at every upgrade is accepted (R8). L74, L75 and L81.
- **6.** Whether the engine's lines are saved as records or only kept as rebuildable answers. L83.
- **11.** Whether a live value changing counts as an edit, and so makes a record. L64.
- **14.** Whether R11 is accepted, so that the rebuild need not open old saves. L81.
- Rulings 4 (two people on one page, R6) and 10 (signing, V8) are set against steps 17 and 18.
  Whether step 3 must leave room for either in the save is not yet asked of the owner.
