# Record: the ruling sheet

**Written 2026-12-10 by the brief writer. A checklist only; the brief governs.**

The owner rules on `RECORD_BRIEF.md` (draft 1, 2026-12-10). This sheet puts its 24 decisions on
one page so he can rule in a line, such as "Yes to all but 2 and 8". Each line gives the
recommended answer and the other choice. The reasons and the costs are in the brief's section 1,
under the same numbers. **Nothing here is ruled.** The brief has had no second opinion (W4) and
no blind read yet.

## The decisions

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | What a record holds | The values written, earlier and new | An instruction, worked again |
| 2 | A grouped edit; a burst | One record each, whole or absent | Several, one mark (the lead's) |
| 3 | When a record reaches the disk | At once; the file only grows | At Save, the file afresh |
| 4a | What closes a burst | The caller's word; 100 typing changes; another record | Another count |
| 4b | What a crash loses | The open burst and nothing else | Also save the burst as it grows |
| 4c | How much one undo takes back | One change record | None offered |
| 5 | Snapshots | The whole state; due by size; no checkpoint | A checkpoint too (the lead's) |
| 6 | Seals (new R13) | SHA-256 over the seal form; own code | Outside code, by ruling |
| 7 | The written form | The seal form itself; binary; one spelling | A text form, sealed apart |
| 8a | Undo and redo name a target | Any change record in force, by number | Only the latest |
| 8b | When one is refused | R4's two causes; "not as it was"; left broken | None offered |
| 8c | "The same thing" for text | The whole paragraph, at step 3 | Judge by runs now |
| 8d | "Worked from" | What Document says a change read, and what the caller adds | None offered |
| 9 | Upgrades (open 5) | Accept R8: form numbers; undo stops there | Drop old records; read all |
| 10 | A damaged file | Latest readable snapshot, then forward; nothing destroyed | The lead's |
| 11 | The clean copy | New identity; one snapshot; names no origin | Carry the origin; renumber |
| 12 | Actors | A roll; seven kinds; Verity itself is actor 0 | The name in every record |
| 13 | The time | In each record, handed in by the caller, or none | No time |
| 14 | What a maker was given | Up to 64 labelled items of bytes, never read | No such field |
| 15 | Live values (open 11) | A record only when a reading is taken in | One for every reading |
| 16 | The engine's lines (open 6) | Not records; a kept placing is fixed breaks | Save them |
| 17 | Old-system files (open 14) | Accept R11: no reader | Build a reader |
| 18a | When the save's form is published | At the first release to a user | At step 3 |
| 18b | Fields for shared work and signing | None now | The copy and its place now (the lead's) |
| 19 | Lists worked out from the journal | Two answers, kept in memory, never saved | Save them |
| 20 | Records added by another program | Allowed; must join and fit | Not allowed; or previewed |
| 21 | A rule for the save file (new R14); E1 | As worded; step 3 owns E1 | None offered |
| 22 | One file opened twice | The system's own lock; a second writer is refused | None offered |
| 23 | Limits | The table in the brief | Other numbers |
| 24 | Guide wording that would follow | A pointer, not a decision | |

## Which ones need the most thought

- **Decision 1 decides everything after it.** With values in records, opening needs no rule of
  Document's, undo is exact by construction, and an upgrade is simple. It also asks Document to
  hand back writes for every change, where the Document brief, in both its drafts, hands back
  a reverse change. The Document brief and this one must be ruled together on this point.
- **Decisions 2, 5, 10 and 18b differ from the lead's recommendations** in
  `RECORD_GUIDE_GAPS.md`. Each says why.
- **Decision 3 is a product choice:** there is no "unsaved" state but the open burst, and no
  closing without saving. Taking work back is undo.
- **Decision 4's numbers are his:** 100 typing changes, and a pause of 1 second timed by the
  window. A larger burst means a larger loss in a crash and a coarser undo.
- **Decision 8c has a real cost.** Until runs are judged, an earlier run of typing cannot be
  taken back alone once a later one in the same paragraph stands, nor an object's adding once
  another was added to the same page. The plain Undo key is never affected.
- **Decision 11 keeps the counter.** A clean copy shows how many things were ever made, and
  nothing else of the history.
- **Decisions 6 and 20 say what a seal cannot do.** Without a key, a careful alteration that
  is sealed again cannot be seen. Only signing (step 18) closes that.
- **Decision 16 rests on corrected cards.** The old engine did print from a saved placing that
  lay beside its save, and put it in its journal when the author kept it. The brief keeps the
  author's choice, as breaks fixed in the document, and drops the saved answer.
- **Decision 20 and the door brief's decision 13 differ.** The door brief says the
  command-line tool is the one way in from outside; decision 20 reads a record another program
  added if it joins, fits and breaks nothing. The brief's section 2 says how both can stand.
- **Decision 2 and the door brief differ on one detail.** The door brief expects a group mark
  and does Document's changes itself on a working state; this brief has one record and no
  mark, and has Record put the changes to Document. Section 2 carries it as open.

## Which open rulings these answer

| Open ruling | Decision | Holds up |
|---|---|---|
| 3: bursts, crashes, undo | 3, 4, 5, 8 | Step 3 |
| 5: a snapshot at each upgrade | 9 | Step 3 |
| 6: are lines saved | 16 | Steps 3, 8 and 11 |
| 11: live values | 15 | Steps 3 and 18 |
| 14: old-system files | 17 | Step 3 |
| 4 and 10: shared work; signing | 18b only asks whether step 3 leaves room | Steps 17 and 18 |

## What cannot be fixed until the Document brief is ruled

The table of every kind of thing and its fields (the brief's section 2, need 6). Until it
exists, the seal of a snapshot or of a change cannot be worked, and no case can name a kind of
thing. The brief's worked seals stop at the header and record 1 for that reason. The Numbers
decisions the brief leans on are ruled (2026-12-10, as the lead reports).

## What follows a ruling

1. The lead writes each ruling into the brief and the guide, with the date.
2. A second opinion from the other model family is taken before he rules, if not yet (W4).
3. The planner writes need 6's table from the ruled Document brief; the owner sees it.
4. The planner fixes the public interface and the task list. The agreement check runs.
5. The case writer, the builder and the twin builder start, each apart from the others.
