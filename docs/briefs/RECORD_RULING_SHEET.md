# Record: the ruling sheet

**Written 2026-12-10 by the brief writer, for draft 2. A checklist only; the brief governs.**

The owner rules on `RECORD_BRIEF.md` (draft 2, 2026-12-10). This sheet puts its 25 decisions on one
page so he can rule in a line, such as "Yes to all but 2 and 8e". Each line gives the recommended
answer and the other choice. The reasons and the costs are in the brief's section 1, under the same
numbers and letters. **Nothing here is ruled.** Draft 1 was read blind, and draft 2 answers that
read. The brief has had no second opinion (W4); one is taken before he rules.

## The decisions

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | What a record holds | The values written, earlier and new | An instruction, worked again |
| 2 | A grouped edit; a burst | One record each, whole or absent | Several, one mark (the lead's) |
| 3 | When a record reaches the disk | At once; the file only grows | At Save, the file afresh |
| 4a | What closes a burst | Caller's word; 100 changes; another record or actor | Another count |
| 4b | What a crash loses | The open burst and nothing else | Also save the burst as it grows |
| 4c | How much one undo takes back | One change record | Less than a burst |
| 5a | What a snapshot is | Always the whole state | A checkpoint too (the lead's) |
| 5b | When one is taken | Record 2; due; upgrade; repair; clean copy | At upgrades only |
| 5c | Due by size | Twice the last one, and 65,536 bytes | 1,048,576 (draft 1); none |
| 6 | Seals (new R13) | SHA-256 over the seal form; own code | Outside code, by ruling |
| 7 | The written form | The seal form itself; binary; one spelling | A text form, sealed apart |
| 8a | What undo and redo name | Undo: a change in force. Redo: one not in force | Only the latest |
| 8b | When an undo is refused | R4's two causes; a misfit; left broken | R4's two causes alone |
| 8c | "The same thing" for text | The whole paragraph, at step 3 | Judge by runs now |
| 8d | "Worked from" | What Document says was read; what the caller adds | None at step 3 |
| 8e | The plain Undo is never stuck | Try the later undos first | Latest only; no check |
| 8f | A redo out of turn | Only into the surroundings it left | Later records only (draft 1) |
| 9a | Form numbers | In every record; form 1 at step 3 | No form number |
| 9b | What a later program reads | Old snapshots; old records forward, once | All, for ever |
| 9c | The upgrade snapshot | At a newer program's first write; undo stops there | R8 as it stands |
| 9d | Old records | Kept, and checked as bytes | Dropped at the upgrade |
| 9e | A newer form or layout | Refused by name; nothing changed | Open what can be read |
| 10a | Opening | Writes nothing | Repairs unasked |
| 10b | What is opened | Latest readable snapshot, then forward | Last good record (the lead's) |
| 10c | Damaged bytes | Never destroyed; a mark, then a repair snapshot | Cut the file back |
| 10d | The one question | One word; a caller may give it after a crash | A question each |
| 10e | Findings | Each has its own fixed name | One name for all |
| 10f | A damaged due snapshot | Made again and proved; nothing lost | No passing |
| 10g | No sound snapshot | Open one whose seal fails, if spelled; ask | Refuse the file |
| 10h | What R9 cannot promise | Three refusals, stated | None known |
| 11 | The clean copy | New identity; one snapshot; names no origin | Carry the origin; renumber |
| 12 | Actors | A roll; six kinds on it; Verity itself is actor 0 | The name in every record |
| 13 | The time | In each record, from the caller, or none | No time |
| 14 | What a maker was given | Up to 64 labelled items of bytes, never read | No such field |
| 15 | Live values (open 11) | (b) a record only when a reading is taken in | (a) each one; (c) C1 |
| 16a | The engine's lines (open 6) | Not records | Saved as records |
| 16b | A kept placing | Compared only, never loaded | Loaded when it differs |
| 16c | Keeping a placing | The author's choice becomes fixed breaks | No way to keep one |
| 17 | Old-system files (open 14) | Accept R11: no reader | Build a reader |
| 18a | When the save's form is published | At the first release to a user | At step 3 |
| 18b | Fields and parts for later steps | None now | The copy and its place (lead's) |
| 19a | Lists worked out from the journal | Record's; two answers | The door or the window |
| 19b | Whether they are saved | No; rebuilt at opening | Save them |
| 20 | Records from another program | (a) read, if made by the rules | (b) previewed; (c) barred |
| 21a | A rule for the save file (new R14) | One file of parts, only added to | A folder of files |
| 21b | Who owns E1 | Step 3 | Step 4 |
| 21c | A plugin's journal | Not at step 3; step 5 says | Settle it now |
| 22 | One file opened twice | The system's lock; a check of length | A claim file; no guard |
| 23 | Limits | The seven below | Other numbers |
| 24 | Guide wording that would follow | Each line ruled with its decision | Strike any line |
| 25 | The form of a refusal | As ruled for Numbers; `record_working_fault` | Numbers' own name |

Decision 23's seven limits, each a number he may change:

| # | Thing | Limit |
|---|---|---|
| 23a | A record's number | 1 to 9,007,199,254,740,991 |
| 23b | A record's seal form | 1,073,741,824 bytes |
| 23c | An asset's bytes | 0 to 1,099,511,627,776 |
| 23d | A burst | 100 typing changes |
| 23e | The items given in one record | 64, of 16,777,216 bytes each |
| 23f | A label; an actor's name | 1 to 200 Unicode scalar values |
| 23g | A time | 0 to 9,007,199,254,740,991 |

## Which ones need the most thought

- **Decision 1 decides everything after it.** With values in records, opening needs no rule of
  Document's for a change, undo is exact by construction, and an upgrade is simple. The Document
  brief's draft 3 now recommends the same, so the two briefs agree; they are ruled together.
- **Decisions 2, 5, 10 and 18b differ from the lead's recommendations** in `RECORD_GUIDE_GAPS.md`.
  Each says why.
- **Decision 3 is a product choice:** there is no "unsaved" state but the open burst, and no closing
  without saving. Taking work back is undo. With the disk full, Undo is refused too.
- **Decision 4's numbers are his:** 100 typing changes, and a pause of 1 second timed by the window.
  A larger burst means a larger loss in a crash and a coarser undo.
- **Decision 5c is changed from draft 1.** The second number is 65,536 where draft 1 had 1,048,576,
  so that an ordinary document has more than one snapshot to start again from.
- **Decision 8e is new and has a cost in time.** An undo out of turn is tried against every later
  change before it is accepted, so that the plain Undo key can never be left stuck. The other honest
  choice is 8a's: only the latest change may be undone.
- **Decision 8c has a real cost.** Until runs are judged, an earlier run of typing cannot be taken
  back alone once a later one in the same paragraph stands, nor an object's adding once another was
  added to the same page.
- **Decision 9 changes R8,** which says a snapshot is taken at each upgrade and that new code never
  replays old records. Here the snapshot is taken at a newer program's first write, and old records
  after the old snapshot are read forward once. A form may change at any release that changes what
  is saved, and undo does not reach across.
- **Decision 10g opens a document that may be wrong in one value,** rather than refuse it. Decision
  10h lists the three files that are still refused, which R9's "never stranded" does not now allow
  for.
- **Decision 11 keeps the counter.** A clean copy shows how many things were ever made, and nothing
  else of the history. It also drops what a script was given, so C8's "inputs are recorded" holds
  for the original only.
- **Decisions 6 and 20 say what a seal cannot do.** Without a key, a careful alteration that is
  sealed again cannot be seen. Only signing (step 18) closes that.
- **Decision 16 rests on corrected cards.** The old engine kept a placing beside its save as no
  authority, then showed it first, put it in its journal when the author kept it, and printed from
  it unasked. The brief keeps the author's choice, as breaks fixed in the document, and never loads
  a saved answer.
- **Decision 20 and the door brief's decision 13 differ,** and the guide's V6 is on the door brief's
  side: it previews every outside change. The brief's section 2 says how both can stand.
- **Decision 24 touches rules that are already ruled.** G1, G4, R5 and R9 would each gain or change
  a few words. Each line of it can be struck alone.
- **Three things are one question with the door brief,** whose draft 2 recommends the same as this
  brief on each: which part works a change that is kept (its decision 27), what a request was worked
  from (its 29), and the time in a record (its 30). He rules each once, for both.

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

The table of every kind of thing and its fields (the brief's section 2, need 6). Until it exists,
the seal of a snapshot cannot be worked, and no case can name a kind of thing. The brief's worked
seals are a header, two roll records, one change record and its undo, for that reason. One
difference with the Document brief is left to settle: where the counter of identities is spelled
(need 5). The Numbers decisions the brief leans on are ruled (2026-12-10).

## Before he rules

1. A second opinion is taken from the other model family (W4).
2. The word keeper reads the brief's words (roster section 4).

## What follows a ruling

1. The lead writes each ruling into the brief and the guide, with the date.
2. The planner writes need 6's table from the ruled Document brief; the owner sees it.
3. The planner fixes the public interface and the task list. The agreement check runs.
4. The case writer, the builder and the twin builder start, each apart from the others.
