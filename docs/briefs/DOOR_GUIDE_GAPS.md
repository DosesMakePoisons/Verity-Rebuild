# The door: gaps in the guide to settle before its brief

**Drafted 2026-12-10 by the brief writer. Proposed; not ruled. The guide itself is unchanged.**

The owner asked on 2026-12-10 for the briefs of later steps to be started ahead ("Yes, commit
and start tracks B, C and D"). Step 4 is the door, the command-line tool and a very small XHTML
writer. While writing its brief, the brief writer found fifteen places where the guide's rules
for these three contradict each other or say nothing. Each is set out as the earlier gaps files
do: what the guide says now, what is missing, the choices, and the recommendation. A
recommendation is not a ruling. `DOOR_BRIEF.md` carries each as a numbered decision, so he
rules in one place; "decision 5" below means decision 5 there. Where a seer's card bears on the
answer, the look-back is named. Findings 4.1, 4.2, 5.1, 10.1 and 15.1 are those of
`docs/reviews/GUIDE_BLIND_READ.md`. A triage of those findings for steps 4 to 7,
`GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md` in the same folder, was written beside this file and
lists nine gaps for the door's brief; section 9 of the brief says where each is met.

Every gap holds up step 4 unless its last line names another step.

| # | Gap | Decision in the brief |
|---|---|---|
| 1 | G2 is only proposed, and no test can show it | 1 |
| 2 | No rule says what a request is, or what comes back | 2, 4 |
| 3 | Nothing binds a request or a read to one state of the document | 3 |
| 4 | A trial run has one line in section 2 and no rule | 5 |
| 5 | A grouped edit has no rule for a failure in the middle | 6 |
| 6 | Undo, opening and saving are Record's, yet a caller may use only the door | 7, 8 |
| 7 | Which crate starts, the program or the command-line tool | 12 |
| 8 | The hand-off at the start has no seam, and nothing to hand at step 4 | 12 |
| 9 | An outside program's way to the door | 13 |
| 10 | Who states the actor, and when | 9 |
| 11 | How a refusal crosses from one part to the next | 10 |
| 12 | What is read through the door, and by whom | 11, 17 |
| 13 | The command-line tool has no rule of its own | 14, 15, 16 |
| 14 | The XHTML writer: its crate, its proof, and what E2 asks too early | 18, 19, 20 |
| 15 | Smaller points | 23; Req 7; and the brief's sections 8 and 9 |

## 1. G2 is only proposed, and no test can show it

- **Now.** G2: the window, the command-line tool, a script, a plugin and an AI "all read and
  change a document the same way". It is labelled proposed. H8 checks which crate uses which.
  Section 24 sets no open ruling against step 4.
- **Missing.** The rule the door exists to keep is not ruled. "The same way" has no meaning a
  test can check: H8 would pass if the window used the door and the door let a document be
  changed by a second path of its own.
- **Recommended.** Rule G2, and add its two checks to it: "Only the door holds a document that
  can be changed, and it lends that document out only to be read. One change asked through two
  ways in gives the same answer and the same record." Cards 1 and 6 support this. The newer
  engine held one way in by exactly such a scan, and the one path outside the record was
  closed when the journal came to own its project (L86, L105). The older system had no test
  that ran one change by two ways in and compared them (L104).
- **Waits on:** nothing; L86, L104 and L105 are answered.

## 2. No rule says what a request is, or what comes back

- **Now.** Section 2: the door is "the one way to read or change a document". R2 says what a
  record names. No rule names the thing a caller hands the door, or its answer.
- **Missing.** Whether a request is one typed value or also a written form; how many written
  forms there may be; what an answer holds; what a request that would change nothing gets.
- **Choices.** (a) One typed request, described once in the door. Any written form is made
  from that one description, and step 4 has exactly one, the command-line tool's. (b) Each way
  in writes its own form by hand.
- **Recommended: (a).** Card 1: the older request lived in five forms, restated in full twelve
  times, and ten ledger rows came from two forms disagreeing (L88). A request that would change
  nothing is answered "nothing to do" and makes no record; the older system once spent a
  record and an undo step on a move from 0 to minus 0 (L92, P8-199).
- **Waits on:** nothing. L88 is "not fully answered"; the brief carries what is missing.

## 3. Nothing binds a request or a read to one state of the document

- **Now.** R4 judges an undo against later records. R6 and V6 bring changes made elsewhere.
  C5 and V6 preview a change and then make it.
- **Missing.** Whether a change says which state of the document it was made against, what
  happens when the document has moved since, and whether an answer says which state it shows.
- **Choices.** (a) Every change names the state it was made against and is refused if the
  document has moved; every answer names the state it shows. (b) A change may name one.
  (c) None does.
- **Recommended: (a).** Card 2: the older system required it of every change and refused a
  stale one with nothing applied; the newer engine left it to each window request, and one
  cause came out in five different sentences (L90, L91). Card 4: seventeen ledger rows came
  from a window's own copy falling behind (L99). What a state's name is belongs to Record (its
  gap 1).
- **Waits on:** the Record brief, for the form of a state's name.

## 4. A trial run has one line in section 2 and no rule

- **Now.** Section 2: a trial run is "asking the door what a change would do without making
  it". C5 previews a script by one. V6 has the user preview a grouped edit.
- **Missing.** What a trial answers. Whether it must agree with the real change. Whether it
  covers a whole grouped edit, as C5 and V6 need. What it may not foretell.
- **Recommended, as a new rule in section 8:** "A trial run does everything the real change
  would do, by the same code, on a copy, and keeps nothing: not the document, the counter, the
  journal or the save file. Asked at the same state, the real change gives the same answer. A
  trial may be of one change or of a whole grouped edit. It does not foretell the disk."
  Card 3: the older trial once answered from the first checks only, so seven built cases were
  previewed as accepted and then refused (L93, P8-576); and its trial never judged what the
  saving layer would refuse.
- **Waits on:** nothing.

## 5. A grouped edit has no rule for a failure in the middle

- **Now.** R7: a grouped edit is one step to the user and to undo. Section 9 gives grouped
  edits to the door. C9: a failed script changes nothing. Gap 4 of `RECORD_GUIDE_GAPS.md`
  asks for the saved form and has the door "only open and close a group".
- **Missing.** What a refused change in the middle leaves. Whether anyone else can see the
  half-made state. Whether a group may hold a group. What closes a group whose caller is gone.
- **Choices.** (a) All or nothing: the group is worked on a copy only its opener can read; the
  first refusal ends it and nothing is kept; closing keeps all of it as one step. (b) A
  refusal leaves the group open, and closing keeps whatever was taken.
- **Recommended: (a).** It is what C9 and V6 already ask of a script and of an outside
  change. Card 3: seventeen acts of the older window were several requests each, and a refusal
  left the earlier ones standing (L96); its importers kept a refused import's first part as
  one undo step and once answered as if it were whole (L95, L101, P8-602). Cost: an importer
  cannot drop one refused item and go on; the brief says how it would ask for that at step 12.
  A group does not hold a group, as in the older system (L95).
- **Waits on:** the Record brief, for the group mark (its gap 4).

## 6. Undo, opening and saving are Record's, yet a caller may use only the door

- **Now.** Section 9: Record holds undo and the save file; the door holds "reading, changing,
  grouped edits, trial runs". The window, the script host and the outside items may use the
  door and not Record.
- **Missing.** By the table no caller can ask for an undo, open a save file, save, or make a
  clean copy (R12), unless the door carries those requests. No rule says it does.
- **Choices.** (a) The door carries them and passes each to Record, adding nothing. (b) The
  table lets the window and the outside items use Record as well.
- **Recommended: (a).** Under (b) there are two ways in. Card 1: the older system had five
  paths of their own beside the shared one, among them the replay on opening, a repair on
  opening, and doors that changed a package with no record and no undo step (L86).
- **Waits on:** the Record brief, for what opening, saving and a repair hand back.

## 7. Which crate starts, the program or the command-line tool

- **Now.** Section 9: the program starts everything and may use everything; it "hands the door
  one engine when it starts". The command-line tool is an outside item, which may use the door
  and shape work only. Step 4 begins both.
- **Missing.** If the tool were a program of its own it would have to make a door, and from
  step 8 hand it an engine, which the table forbids it to name.
- **Recommended.** One line in section 9: "The program is the one thing that runs. It makes
  the door and hands it to the command-line tool or, from step 10, to the window. The
  command-line tool is a crate the program starts, not a program of its own."
- **Waits on:** nothing.

## 8. The hand-off at the start has no seam, and nothing to hand at step 4

- **Now.** Section 9: the door passes a script request to the script host, "which the program
  also hands it at the start". The door may not use the script host; the script host may use
  the door. The engines come at steps 8 and 11, the script host at step 5.
- **Missing.** Finding 5.1: where the door's question to the script host is described, since
  the text engine has the text seam for this and the script host has nothing. And at step 4
  there is no engine and no script host, while the code standard forbids code "for later".
- **Recommended.** The door's crate describes what it asks of a script host, since the script
  host may use the door. The brief fixes the shape of the hand-off now and each field is built
  by the step that builds its part: the script host at step 5, an engine at step 8.
- **Waits on:** nothing at step 4. Holds up step 5 if left unsaid.

## 9. An outside program's way to the door

- **Now.** O11 and section 9: a separate program "talks to the door from outside". G6: no
  server. X13: an outside tool goes "through the command-line tool".
- **Missing.** Finding 4.2: the door is a crate, and no part gives the channel.
- **Recommended.** "Until step 15 the one channel from outside the program is the
  command-line tool." That is choice (c) of triage E in
  `docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_2_3.md`. The tool's written requests, its output
  and its exit results are then published things (code standard, section 9).
- **Waits on:** nothing.

## 10. Who states the actor, and when

- **Now.** R2: each record names its actor. Section 2 lists five kinds. V6 names the outside
  program as the actor of a change the user accepts. Gap 7 of the Record gaps asks what
  identifies a person.
- **Missing.** Whether the actor comes with each request or once for a caller; what the
  command-line tool states, since it cannot tell a person from a program driving it; and that
  an actor is a claim nothing proves before signing (V8, step 18).
- **Recommended.** The actor is stated once, when a caller opens a document, and every record
  made by that caller names it. The tool takes it as an option. Cards L and 1: neither old
  system kept a maker in any record, so an import looked like a hand edit (L62, L64, L87).
- **Waits on:** the Record brief (its gap 7).

## 11. How a refusal crosses from one part to the next

- **Now.** R10: a refusal is shown plainly and names its cause. H7: each crate has one error
  type. Code standard, section 6: every refusal has a short fixed name.
- **Missing.** Whether the door passes on a lower part's refusal or rewrites it; where the
  words are made; whether every way in must show the same words.
- **Recommended, added to R10:** "A refusal carries a fixed name, the thing in the way, and
  words. The words are made once, by the part that owns the cause. The door and every way in
  pass them on whole." Card 2: the older system wrote 234 refusals by hand at its routes; one
  cause had two sentences, and in the newer engine five; one refusal named the source file and
  line of a check as its cause (L90).
- **Waits on:** nothing.

## 12. What is read through the door, and by whom

- **Now.** G2 covers reading. M7: the project map is read through the door, and step 4 adds
  it to the map tool. Section 9: "any part may also use the plain types of Numbers and
  Document". The map tool has no row in the table.
- **Missing.** Whether a read lends out Document's own types or a second set made for
  callers. "Plain types" is not defined (finding 0.2). Whether the door tells a caller that
  the document changed. Which row lets the map tool read a project.
- **Recommended.** A read lends the whole document, as Document's own types, to be looked at
  and not changed, at one named state. A change's answer lists what it wrote, and at step 4
  nothing is pushed to a caller. The project map is a command of the command-line tool, which
  the map tool runs, so no new use of the door appears. Card 4: the older window kept its own
  copy and fell behind it; the newer engine lent its project for reading and had no such fault
  on the ledger (L97, L99).
- **Waits on:** nothing. L97 is "not fully answered"; the brief carries what is missing.

## 13. The command-line tool has no rule of its own

- **Now.** It is named in G2, steps 4 to 6, X13 and section 2. R9 asks a damaged document's
  user "at most one question".
- **Missing.** What it can ask, in what written form, what it prints, and what it exits with.
  What becomes of R9's one question when there is no window to ask it in.
- **Recommended.** Every kind of request has one written spelling, kept in one table with the
  typed request; one run opens, asks, saves and closes; the exit results are five fixed
  numbers; and R9's question is answered by an option, the default being to stop and change
  nothing. Card 5: the old tools exited with up to fifteen numbers, and the older system had
  changes that no way in could reach (L100, L105).
- **Waits on:** the Record brief, for R9.

## 14. The XHTML writer: its crate, its proof, and what E2 asks too early

- **Now.** Step 4: a very small XHTML writer, "a running proof that the document holds enough
  meaning". Step 13: the exporters, XHTML among them. E2 lists what XHTML carries.
- **Missing.** Whether the step 4 writer is the start of step 13's exporter. What the proof
  is, as a check. E2 also names three things the document cannot hold at step 4: an equation
  (finding 2.7; open 8), a link to an address outside the document (no D rule gives one), and
  a picture's bytes in a form a browser shows (an asset has no stated kind).
- **Recommended.** It is the XHTML exporter's own crate, begun. Its rule: "The writer takes
  meaning only from what is stored as meaning, never from how a thing looks, and it reports
  whatever it leaves out." The proof is that two documents alike in meaning and unlike in
  look give the same bytes. Card 5: the older writer read heading levels as stored, but its
  importers had set them from font size and from a style's name (L103).
- **Waits on:** Document's ruling on roles, reading order and relations.

## 15. Smaller points

- **F4 against T4 (finding 4.1).** F4: "nothing drawn is ever read back". T4 commits a drag
  on release. Recommended: F4 excepts the one release of T4, and the brief states that no
  request, answer or refusal carries a double. Holds up step 10.
- **Who gathers typing into a burst (R5, S5).** Typing reaches the text "through the door";
  nothing says whether the window, the door or Record closes a burst. Recommended: Record
  owns the burst, and the door offers nothing for it until step 10. Waits on open ruling 3.
- **The selection as a script's list (finding 10.1).** The door never sees the selection.
  The window passes the list as an input to the request. Step 10.
- **Accepting an outside change in a gate (finding 15.1).** X15 has no user. The acceptance
  would go through the command-line tool. Step 15.
- **"Takes in each later core part".** Step 4's door uses Numbers, Document and Record only.
  The brief says what each later step adds, and builds none of it now.
- **Accepting what a trial showed (V6, C5, O7).** Each shows a change and makes it only if it
  is accepted; no rule says what is kept between the two. Decision 23 of the brief. Steps 5
  and 15.
- **What a rounding lost before a request.** T4 and T5 report a loss; nothing says whether a
  request carries it or a record keeps it. The brief's section 9, P16. Steps 7 and 10.
- **Section 24** sets no open ruling against step 4, yet rulings 3, 5, 6, 11 and 14 (step 3)
  and 7 (step 2) come first, because the door is built on Record and Document.
