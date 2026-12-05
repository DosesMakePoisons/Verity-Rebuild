# Record: gaps in the guide to settle before its brief

**Drafted 2026-12-04 by the lead. Proposed; not ruled. The guide itself is unchanged.**

The owner asked on 2026-12-04 for later steps to be made ready while the Numbers brief
waits for his ruling. While listing the seers' questions for step 3, Record, the brief
writer found eleven places where the guide's rules for records and saving contradict each
other or say nothing. Each is set out here as a question for the owner: what the guide says
now, what is missing, the choices, and the lead's recommendation. A recommendation is not a
ruling. Where the old code may bear on the answer, the look-back that asks is named.

Record decides what is saved, so a gap left to a builder here becomes a published save
that is hard to change. Gaps 1 to 5 are the ones the Record brief cannot be written past.

## 1. Seals have no rule

- **Now.** Section 2 defines a seal. G1, F6 and V3 lean on it. Section 8 has no rule for it.
- **Missing.** What a seal covers, when it is checked, and what a failed seal does under R9
  ("a document is never stranded").
- **Recommended, as a new rule in section 8:** every record is sealed over its values, not
  its written bytes, and each seal is chained to the one before; seals are checked on
  opening; a break opens the document as far as the last good record, reports the break,
  and never refuses the whole file.
- **Waits on:** L76, L77, L78.

## 2. What an upgrade snapshot does to history (R8 against R3, R4 and G4)

- **Now.** R8: a project saved by an earlier version opens from its latest snapshot, "so
  new code never has to replay old records". R3: history is never rewound. R4: an undo is
  judged against later records.
- **Missing.** Whether records from before the snapshot are kept. Whether undo can reach
  behind it. How R4 judges a record the new code cannot read.
- **Choices.** (a) Old records are kept in the save but never read by new code; undo stops
  at the snapshot, and says so. (b) Old records are dropped at the upgrade. (c) New code
  must read every old record for ever, and R8 is given up.
- **Recommended: (a).** Nothing is lost, the clean copy (R12) remains the one way to shed
  history, and new code still never replays an old record. Open ruling 5 covers this.
- **Waits on:** L68, L74, L75, L81.

## 3. "Snapshot" carries two meanings

- **Now.** R5: typing is saved as bursts "with snapshots between". R8: a snapshot at each
  upgrade. Section 2: a snapshot is the whole state.
- **Missing.** The whole state between every two bursts of typing would be very large, so
  R5 seems to mean something smaller.
- **Recommended:** keep "snapshot" for the whole state (R8), and give R5's thing its own
  word and its own line in section 2, for example a "checkpoint": the state of the one run
  of text being typed in. Open ruling 3 then also says how often each is taken.
- **Waits on:** L72, L73, L74.

## 4. The saved form of a grouped edit

- **Now.** R7: a grouped edit is one step to the user and to undo. Section 9 gives grouped
  edits to the door and undo to Record. A burst is "a single record".
- **Missing.** Whether a grouped edit is one record or several under one mark, which part
  owns that form, and how a burst relates to a grouped edit.
- **Recommended:** a grouped edit is several records under one group mark held in each of
  them; Record owns the saved form and the door only opens and closes a group; a burst is
  one record and may sit inside a group. One undo then takes back one group.
- **Waits on:** L69.

## 5. What step 3 must fix so that later steps need not change a published save

- **Now.** The code standard treats a field in the save file as published. Shared work is
  in Record's row but built at step 17; signing is step 18; lines may be saved under open
  ruling 6; the reader's view is step 15.
- **Missing.** No ruling says when the save's form becomes published, or what a record
  must already carry at step 3 for those later steps: its place in the order, which copy
  made it, room for a signature.
- **Recommended:** the save's form is published at the first release to a user, not at
  step 3, and until then a change to it needs only the owner's word. Even so, each record
  carries from step 3 the copy that made it and its place in that copy's order, since
  adding those later would touch every record. Open rulings 4 and 10 are asked now only as
  far as "does step 3 leave room", not in full.
- **Waits on:** L65, L85.

## 6. The clean copy (R12 against G4)

- **Now.** R12: a clean copy carries no deleted text or earlier values. G4: the journal is
  the truth.
- **Missing.** What a clean copy's journal holds, whether its seal chain starts afresh, and
  whether actors' names, unused assets and extension data go into it.
- **Recommended:** a clean copy is a new project whose journal starts with one snapshot and
  a fresh chain; it carries no actor but the one who made the copy, no unused asset, and
  extension data only where the object carrying it is still there. A test searches the copy
  for something deleted.
- **Waits on:** L84.

## 7. Who is an actor (R2)

- **Now.** R2: each record names its actor.
- **Missing.** What identifies a person: a name they typed, an account, a machine. It
  matters for the clean copy (gap 6) and shared work (R6).
- **Recommended:** an actor is a lasting identity kept in the project with a name the
  person chose; a record holds the identity, not the name. A script, an importer and the
  program's own repair are actors too. No machine name or account is saved.
- **Waits on:** L62, L64.

## 8. Lists worked out from the journal belong to no part

- **Now.** Section 2 names a page journal, an asset journal and a diary. Record's row in
  section 9 names none of them, nor the clean copy.
- **Recommended:** add them to Record's row, with the rule that each is a rebuildable
  answer: never saved as the truth, and rebuilt from the journal when the two disagree.
- **Waits on:** L66, L83.

## 9. No proof for a crash mid-save or a damaged file

- **Now.** Section 20 has X10 for undo and redo and X13 to X15 for reopening by outside
  tools. The roster has a save safety watch. R9 has no test rule.
- **Recommended, as a new proof in section 20:** a save is stopped after every one of its
  steps, not a sample, and each time the project reopens to the state before the save or
  after it, never between; and a file damaged at each of a fixed set of places opens as far
  as it can, with a report. It runs in the Deep gate.
- **Waits on:** L79, L80, L82.

## 10. S4 half-answers open ruling 6

- **Now.** S4 says the engine "writes no records". V4 says opening builds "from the records
  alone". Open ruling 6 still asks whether the engine's lines are saved as records.
- **Recommended:** mark S4 "(open 6)" until he rules, so no brief reads it as settled.

## 11. Smaller points

- **R5 and open ruling 3** do not say how much work a crash may lose at most. The Record
  brief needs a figure, such as "no more than the burst being typed".
- **R10** says a refusal "names its cause"; the Numbers brief proposes fixed names for
  causes. Record would follow the same form if that is ruled.

## 12. Seven more, from the blind read of the whole guide (added 2026-12-05)

A reader who saw only the guide found further gaps, and a checker sorted them. The full
text of each, with choices or proposed wording, is under "New gaps for the Record brief" in
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_2_3.md`. In one line each:

- **A. Live values.** Open ruling 11 asks whether a live value changing makes a record, but
  C1 and O2, which are ruled, already seem to answer it. Three choices.
- **B. Adds to gap 2.** Who takes the upgrade snapshot, and what becomes of records made
  after the latest snapshot. Three choices.
- **C. Adds to gap 6.** Whether a clean copy keeps a plugin's recorded inputs, and whether
  an export's trace back to a revision (E4) survives the copy.
- **D. The save file has no rule.** Nothing says what it holds or when a record reaches the
  disk, and E1 is named in no build step. One product choice rides on it: whether a
  plugin's own journal travels in the save.
- **E. Adds to gap 1.** Whether an outside program may add sealed records directly, and
  whether they are previewed first. Three choices.
- **F. Adds to gap 10.** The "Text" row of the section 6 table also needs "(open 6)".
- **G. Adds to gap 1.** The reader's view has "a seal of itself" over doubles, which is not
  a seal as section 2 defines one. Proposed: call it a fingerprint of its own bytes.
