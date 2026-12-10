# The door: the brief for step 4

**Draft 1, 2026-12-10. Proposed; not ruled.** The owner asked on 2026-12-10 for the briefs of
later steps to be started ahead ("Yes, commit and start tracks B, C and D"). Step 4 of the build
order is the door, the command-line tool and a very small XHTML writer; the program is begun there
too. A planner, a case writer and a builder will build from this text alone, and nothing is built
before he rules, so every decision that is his is in section 1. The brief waits for a second
opinion from the other model family (W4), then for his ruling. Whatever the guide has not already
ruled is **proposed** here.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L86 to L105 are the
look-backs in `DOOR_LOOKBACKS.md`, answered by cards 1 to 6 (`docs/lessons/LESSON_DOOR_1.md` to
`6`). "Gap 1" to "gap 15" are those of `DOOR_GUIDE_GAPS.md`. The Document brief
(`DOCUMENT_BRIEF.md`, draft 1) and the Record gaps (`RECORD_GUIDE_GAPS.md`) are not ruled, and
there is no Record brief yet; section 2 says where this brief rests on each. Statements of the
Document brief are cited by its names (Gen 4, Fmt 4); its draft 2 may renumber them. "Finding
4.2" is a finding of `docs/reviews/GUIDE_BLIND_READ.md`, and "triage D" and "triage E" are the
Record items of `docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_2_3.md`. A triage of the findings for
steps 4 to 7 (`GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`, in the same folder) was written beside this
draft; the end of section 9 says where each of its nine gaps for this brief is met.

**Words.** These are not in guide section 2 and would go there first (H10). A **caller** is
whatever asks the door: the window, the command-line tool, a script, a plugin, an AI. A **request**
is the one thing a caller hands the door, and an **answer** is what comes back. A **session** is
one caller's use of one document through the door, from opening it to closing it. A **state** is
the document as it stands after one given record. A **working state** is the document as it stands
inside an open grouped edit, before anything of it is kept. A **member** is one change inside a
grouped edit. An **undo step** is what one undo takes back: one change, or one grouped edit; R7
calls it a step, and this brief keeps "step 4" for the build order. A **written form** is a
request spelled out in characters. "For real" is the opposite of "as a trial run".

## 1. Decisions for the owner

Every item is **proposed**. Each gives the recommended answer, the reason, the cost and the other
choice. All hold up step 4 unless the item names another step.

1. **Rule G2, with two checks (gap 1).** G2 is the rule the door exists to keep, and it is only
   proposed. Recommended: rule it, and add: "Only the door holds a document that can be changed,
   and it lends that document out only to be read. One change asked through two ways in gives the
   same answer and the same record." Reason: H8 checks which crate uses which, and would pass a
   door with a second path of its own. The newer of the old engines held its one way in by such a
   scan (L86, L104). Cost: none known. No other choice is offered.
2. **What a request is (gap 2).** One typed value, described once, in the door. A change inside it
   is Document's own change, carried and not written out again. A request has exactly one written
   form at step 4, the command-line tool's line (decision 14), and that form is read and written
   from one table, so it cannot fall behind. The door adds no saved form: what is saved is a
   record, which is Record's. Reason: the older request lived in five forms and was restated in
   full twelve times; ten ledger rows came from two forms disagreeing (L88). Other choice: each way
   in spells its own. Cost of that: those faults. Cost of this: every new kind of change touches
   the tool's table in the same commit.
3. **Every change names the state it was made against (gap 3).** A change, an undo, a redo and the
   opening of a grouped edit each name a state. If the document is not at that state the request
   is refused as out of date, and nothing changes. Every answer names the state it shows. Reason:
   the older system refused a stale change everywhere and its faults came where one path forgot to
   (P8-586, a splice that landed in the middle of a word); the newer engine left the check to each
   window request, and one cause came out in five sentences (L90, L91). Cost: a caller must read
   before it changes, and a change it made a moment too late is refused, not merged. Other choices:
   (b) a change may name a state; cost: the careless caller overwrites. (c) None does.
4. **Three outcomes, and "nothing to do" (gap 2).** An answer is *done*, *nothing to do*, or a
   *refusal*. A request that would leave the document as it is makes no record, spends no undo
   step and moves no state, and its answer says so in words that differ from done. Document judges
   "nothing" (its Gen 2); the door never compares documents to find out. Reason: the older system
   once showed such a request as applied and lost a second click (P8-225), and once spent a record
   on a move from 0 to minus 0 (P8-199); the newer engine spends a record and an undo step on
   every one (L92). Other choice: refuse it. Cost: a caller that sets a value twice must treat a
   refusal as success.
5. **What a trial run promises (gap 4).** A trial run does everything the real request would do,
   by the same code, on a copy, and keeps nothing: the document, the counter, the journal, the
   state and the save file are exactly as before. Asked next at the same state, the real request
   gives the same answer, field for field, the identities it makes included. A trial may be of one
   change, of an undo or a redo, or of a whole grouped edit (C5, V6). It includes Record's judgement
   that the record can be made. It does not foretell the disk, and its answer never says "saved".
   Reason: the older trial once answered from its first checks alone and previewed seven built
   cases as accepted that the real change refused (P8-576); its trial reported no identities and
   never judged the saving layer (L93, L94). Cost: a trial costs as much as the change. Other
   choice: separate, cheaper code that foretells. Cost: that fault, by construction.
6. **A grouped edit is all or nothing (gap 5).** It is opened, takes members, and is closed or
   abandoned. Members are worked on a working state that only the opener can read. Nothing reaches
   the journal while it is open. The first refused member ends it, and nothing of it is kept.
   Closing keeps every member as one undo step. A grouped edit does not hold another, and a
   document has at most one open. If the session ends first, it is abandoned. Reason: C9 and V6
   already ask exactly this of a script and of an outside change. Seventeen acts of the older
   window were several requests each, and a refusal left the earlier ones standing (L96); its
   importers kept the first part of a refused import as one undo step and once answered as if it
   were whole (P8-602). Cost: an importer cannot drop one refused item and go on; at step 12 it
   would try that item as a trial first, which this brief leaves out (section 8). Other choice: a
   refusal leaves
   the group open and closing keeps what was taken. Cost: a half-made undo step is one forgotten
   check away, and "never half-made" can no longer be tested against every kind (X8).
7. **Undo and redo are requests to the door (gap 6).** The door passes each to Record and adds
   three things: the state check, the actor, and the refusal of either while a grouped edit is
   open. An undo names the undo step it takes back. Reason: section 9 lets the window and the tool
   use only the door. The older system once let an undo into an open group, and the save never
   opened again (P8-136). Other choice: the window uses Record for undo. Cost: a second way in.
8. **Opening, making, saving and the clean copy go through the door (gap 6).** Each is a request
   the door passes to Record, adding nothing of its own. A repair Record makes on opening comes
   back in the opening's answer. Reason: as decision 7; and the older system's paths of their own
   were chiefly these (L86). Other choice: section 9 lets outside items use Record. Cost: as 7.
9. **The actor (gap 10).** The actor is stated once, when a session starts, as one of section 2's
   five kinds with a name. Every record made in the session names it, and no request can change
   it. The command-line tool takes it as an option: a person's name, or a program's name. With
   neither, the actor is a program named "command-line tool". An actor is a claim: nothing proves
   it before signing (V8, step 18). Reason: neither old system kept a maker in any record, so an
   import looked like a hand edit (L62, L64, L87). Cost: a person at a terminal who gives no
   option is recorded as a program. Other choice: refuse any change with no actor option. Cost:
   every run of the tool, X13's included, carries one more word that proves nothing.
10. **How a refusal is shown (gap 11; R10).** A refusal is a value with three things: a short
    fixed name, the thing in the way, and words. The words for a name are made in one place, by
    the part that owns the cause. The door passes a lower part's refusal on whole, under that
    part's own name, and adds only the place of a member in a grouped edit. Every way in shows
    the name, the thing and the words unchanged; it may put a head before them and nothing else.
    One cause has one name, and one name has one cause. Reason: card 2. The older system wrote 234
    refusals by hand at its routes; one cause had two sentences there and five in the newer
    engine; two refusals each stood for every rule of another part; one gave the source file and
    line of a check as its cause (L90). Other choice: each way in words its own. Cost: those.
11. **Reading (gap 12).** A read lends the session's whole document, as Document's own types, to
    be looked at and not changed, with the name of its state. The door makes no second set of
    types for callers. At step 4 it pushes no notice of a change: a caller learns from the answer
    to its own request, which lists what was written. Reason: the newer engine lent its project
    only for reading and had no stale-copy fault on the ledger; the older window kept a copy of
    its own, and seventeen rows came from that copy falling behind (L97 to L99). Cost: every
    caller sees Document's types, so a change to them reaches every caller; the map shows it
    (M4). Other choice: the door's own reading types. Cost: a second statement of the document.
12. **One program, and the hand-off at the start (gaps 7 and 8; finding 5.1).** The program is
    the one thing that runs. It makes the door, hands it to the command-line tool with the
    arguments, and exits with the tool's result. The door's maker takes one value, the starting
    parts, with a named field for each part handed in: an engine, and the script host. The door's
    crate describes what it asks of a script host, since the script host may use the door and
    not the other way round. Each field is built by the step that builds its part: the script
    host at step 5, an engine at step 8. At step 4 there is nothing to hand in. Reason: an outside
    item may not name an engine, so the tool cannot make the door from step 8 on; and the
    standard forbids code "for later". Other choice, which the triage of steps 4 to 7 recommends:
    build the script host's side at step 4, proved by a stand-in that the door's own tests
    supply, so that step 5 changes no public item of the door (M4). Cost: a request to run a
    script, a question and a stand-in with no real user for one step; and what the question
    holds, its grants among it, waits on step 5's brief and on open rulings 8 and 15.
13. **An outside program's way in (gap 9; finding 4.2).** Until step 15 the one channel from
    outside the program is the command-line tool. Its written requests, the names in its output
    and its exit results are published from their first release (standard, section 9). Reason:
    G6 rules out a server and X13 already says "through the command-line tool". Other choices:
    adding sealed records to the save directly, or a channel between programs. Cost: either is a
    second way in, to be built and proved; triage E of the Record gaps asks the same question.
14. **What the command-line tool can do at step 4 (gap 13).** Everything the door can: every kind
    of request has exactly one written spelling, and a test fails on a kind with none. One run is
    one session: it makes or opens one save file, asks, saves if anything was done, and closes. A
    file of written requests is run as one grouped edit. Any change can be asked as a trial run.
    It prints in two forms, words for a person and fixed lines for a program. It uses no outside
    code. Reason: the older system had changes no way in could reach (P8-230, P8-500, and P8-564
    with five rows like it), and tests that passed on prepared data the real way in never gave
    (P8-595). Cost: a written form for every kind of change Document offers, which is many, and
    the reading of it written by hand. Other choice: a dozen named commands at step 4. Cost: the
    rest is reached only from tests, and steps 5 and 6 each add what they need by hand.
15. **The exit results (gap 13).** Five numbers, in Cli 16: 0 done; 1 refused; 2 the command line
    could not be read; 3 a file could not be read or written; 4 a damaged save and no answer to
    R9's question. A trial run exits as the real run would. Reason: a program driving the tool
    (X13) must tell "your request was refused" from "your request never reached the door" from
    "nothing was saved". The old tools used up to fifteen numbers, some with two meanings (L100).
    Other choice: 0 and 1 only. Cost: the caller must read words to tell them apart.
16. **R9's one question when there is no window (gap 13).** The tool never waits for a key. The
    question is answered by an option given with the run. Without it, a damaged save stops the
    run: the tool prints Record's report, changes nothing and exits 4. Reason: a tool that asks
    and waits hangs every script that drives it. Cost: two runs to repair. Other choice: repair
    without asking. Cost: against R9. The wording waits on the Record brief.
17. **The project map is a command of the tool (gap 12; M7).** The tool writes the project map
    from a read; the map tool runs the tool. Reason: the map tool has no row in section 9, so
    H8 has no rule for it, and this way nothing new uses the door. Other choice: a row for the
    map tool. Cost: one more caller of the door, for a tool that is not part of Verity.
18. **The XHTML writer's crate and its rule (gap 14).** It is the XHTML exporter's own crate, an
    outside item, begun at step 4 and extended at step 13. Its rule: "The writer takes meaning
    only from what is stored as meaning, never from how a thing looks, and it reports whatever it
    leaves out." It reads through the door, changes nothing and makes no record. Reason: step 4
    calls it a running proof, and a proof thrown away at step 13 stops running. The older writer
    read heading levels as stored, but its importers had set them from font size and from a
    style's name (L103). Other choice: a throwaway inside the tool. Cost: the proof ends at step
    13, and the tool gains a job.
19. **What the writer carries at step 4, and how (gap 14; E2, D9 to D11).** The table in 4.12.
    Three points he may rule apart.
    - (a) *Headings.* A title is `h1`. Heading levels 1 to 5 are `h2` to `h6`. Level 6 is a `div`
      with `role="heading"` and `aria-level="7"`, the standard way past six. Other choice: levels
      1 to 6 as `h1` to `h6`, a title as `h1` too. Cost: a title and a first heading read alike.
    - (b) *One file for the project,* every docket a `section`, in the project's stored order of
      dockets. The Document brief's draft 1 does not say that order is stored (section 9, P10).
    - (c) *Left out at step 4, and reported:* a picture's bytes, an equation's notation, a link
      to an address outside the document, reader interactions, formulas as script, and page
      numbers. Each waits on a later step or on a rule the guide lacks (Xht 16).
20. **The writer's proof, and no outside code (gap 14; H14, X7).** The writer writes its
    characters itself, through one escaping function. Its proof is three checks: two documents
    alike in every stored meaning and unlike in look give the same bytes; each change of a stored
    meaning changes the bytes; and a saved expected file for the proof document, which the owner
    opens in a browser once before it is trusted. Other choice: an outside checker of XHTML in the
    tests, by ruling. Cost: outside code in the workspace for one test.
21. **Limits that are choices.** Each can be widened later without stranding a document.

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | One written request | 1 to 16,777,216 bytes | Holds a paragraph of 1,000,000 places |
    | A file of written requests | 1 to 1,000,000 requests | A choice |
    | An actor's name | 1 to 200 Unicode scalar values | Document's limit for a name |
    | Members of a grouped edit | No limit of the door's own | Record's limits bound it (Ged 10) |
    | Sessions on one document | 1 | Widened at step 10 (section 9, P12) |

22. **New terms for section 2, and guide wording that would follow.** Terms: *caller*, *request*,
    *answer*, *session*, *state*, *working state*, *member*, *undo step*, *written form*.
    Wording: G2 (decision 1); a rule for a trial run in section 8 (5); R7 (6); section 9's notes
    on the program, the hand-off and the outside channel, and O11 (12, 13); R10 (10); M7 (17); E2
    and a rule for the writer (18); F4 (gap 15). The brief writer may not edit the guide.

23. **Accepting what a trial run showed (V6, C5, O7).** Each of those rules shows a change first
    and makes it only if it is accepted. Recommended: the door holds nothing between the two.
    The caller asks for the same members again, for real, naming the trial's state: Tri 4 then
    promises the answer that was shown, and Sta 2 refuses if the document has moved. Where
    something other than the caller made the members (a script, the comparison of V5, a
    package), the trial's answer would carry the members themselves, so that accepting never
    runs their maker a second time. In the tool that is a file of written requests with the
    state option (Cli 7, Cli 9), which is also how a gate with no person accepts (X15). Reason:
    a script granted a clock (C7) could do something on its second run that the author never
    saw. Other choice, which the triage of steps 4 to 7 recommends: the door keeps a held
    grouped edit that can be listed, accepted or refused later. Cost: something new to keep, in
    the door for one session, or in the save file between two runs of the tool, where it would
    be Record's to hold and a published thing. Holds up steps 5 and 15, not step 4, which
    builds only Tri 4 and Cli 7.

## 2. Where this brief leans on what is not ruled

| Proposal | What here leans on it | If he rules the other way |
|---|---|---|
| Document Gen 1: a refused change alters nothing | Req 6, Ged 4, Tri 3 | The door copies first |
| Document Gen 2: three outcomes | Decision 4, Chg 3 | The door has no way to know "nothing" |
| Document Gen 3 and 4.13: no broken state | Req 9, Ses 6 | The door would need checks of its own |
| Document Gen 4: what a change hands back | Req 5, Chg 2 | Answers cannot list what was written |
| Document Gen 5: the reverse change | Chg 2, Und 1 | Undo is Record's to rethink |
| Document decision 1: identities | Req 5, Rea 7, Xht 8 | Things are named another way |
| Document decisions 16, 18; Rel 1; Txt 8; Tbl 2 | All of 4.12 | The writer's table is redrawn |
| Document Fmt 4: the answer for a format | Xht 12 (language) | Language needs its own rule |
| Document decision 22: a fingerprint handed in | P8 in section 9 | P8 changes |
| Record gap 1: seals chained | Sta 1, the name of a state | Record names a state another way |
| Record gap 4: one group mark; Record owns it | Ged 5, decision 6 | Ged 5 is redrafted |
| Record gap 7: an actor is a lasting identity | Decision 9, Ses 3 | Ses 3 follows |
| Record gap 9: a save is whole or not at all | Cli 13, exit 3 | "As it was" cannot be said |
| Record triage D: when a record reaches the disk | Tri 6, Cli 13 | The words of Cli 13 change |
| Record triage E, choice (c) | Decision 13 | A second way in is designed |
| Numbers decision 5: fixed names for causes | Decision 10 | Refusals are named another way |

## 3. What the three parts hold, and what they do not

**The door** (section 9; G2): sessions; requests and answers; the state check; grouped edits and
their working state; trial runs; passing undo, opening and saving to Record; its own three
refusals; and the description of the starting parts. It uses Numbers, Document and Record at step
4, and no outside code. It has no numbers of its own: it computes nothing and rounds nothing.

**The command-line tool** (an outside item): reading its arguments; the one table of written
forms; running one session; one module that prints; the exit results. It uses the door only.

**The XHTML writer** (an outside item): turning one read of a document into characters, and its
report. It uses the door only, and no doubles at step 4.

**The program:** starts the door and the tool, and has no logic of its own.

**Not in these parts, and why:**

- What a document may hold, every check on a change, the reverse change, formulas' answers:
  Document. Records, the journal, seals, the group mark, undo's rules, the save file, repair:
  Record. The door adds no rule about a document's contents (Req 9).
- Running a script, and the first script of C5: step 5. Lines of text and where things sit: steps
  8 and 9. Outer boxes and baking: step 7. The door takes each in at that step (section 10).
- The window, the selection, a drag before release, quick answers, bursts of typing: step 10.
- Importers (step 12), the other exporters (step 13), the reader's view (step 15), shared work
  (step 17), the AI connector and signing (step 18).

## 4. The behaviour

Statements are numbered so a case can cite them. Names of types, requests, options and fields are
the planner's; a new term goes into guide section 2 first (H10).

### 4.1 Every request (G2)

- **Req 1.** A caller asks the door by a request made in a session, and always gets an answer.
  Nothing else reads or changes a document the door holds.
- **Req 2.** The kinds of request are a closed list. At step 4: a read; a change, one kind for
  each change Document offers, none left out; an undo; a redo; opening, closing and abandoning a
  grouped edit; saving; saving a clean copy. Making a project or opening a save file starts a
  session, and closing ends it (Ses 1).
- **Req 3.** A request is one typed value, described once, in the door. The change inside it is
  Document's own, not a second statement of it (L88).
- **Req 4.** An answer has one of three outcomes: done, nothing to do, or a refusal (Ref 1). It
  always names the state it shows (Sta 3).
- **Req 5.** A done answer lists the identities made, the identities removed and the things
  written, as Document handed them back (its Gen 4). A caller never has to guess an identity or
  read the whole document again to find it (L87; P8-195).
- **Req 6.** A change is worked in this order, and all of it comes before anything is kept: (1)
  the state check (Sta 2); (2) the rules of grouped edits (4.7); (3) Document's change, with all
  its checks; (4) Record's judgement that the record can be made and added. A refusal at any of
  the four leaves the document, the counter, the journal and the save file exactly as they were
  (R10; L89; P8-577, P8-578).
- **Req 7.** No request, answer or refusal carries a double. The door computes no number and
  rounds nothing (G1, F1, H3; section 9, "None of its own").
- **Req 8.** Requests on one document are taken one at a time, each finished before the next is
  begun.
- **Req 9.** Every rule about what a document may hold is Document's or Record's, so every caller
  meets it. The door checks nothing about a document's contents, and no way in adds a check that
  another lacks. The older window refused what its server allowed, and asked a question the
  server never asked (L89; P8-349, P8-663).

### 4.2 Sessions and the actor (R2)

- **Ses 1.** A session starts by making a new project or by opening a save file, and at that
  moment states one actor. It ends by closing.
- **Ses 2.** At step 4 a document has at most one session. Opening a save file that is open
  elsewhere, in this program or another, is refused by Record; the door passes that refusal on
  (L85). That the refusal names who holds the file is Record's to say (R10).
- **Ses 3.** An actor is one of five kinds (a person, a script, a plugin, an AI, another program)
  with a name of 1 to 200 Unicode scalar values. No request changes a session's actor.
- **Ses 4.** The door hands the session's actor to Record with every change, grouped edit, undo
  and redo. It never makes one up and never leaves one out, so every record names its maker (R2;
  L62, L64).
- **Ses 5.** An actor is what the caller said. Nothing in step 4 proves it (V8).
- **Ses 6.** The answer to opening carries Record's report of what it found and repaired (R9), and
  every broken state Document's one check finds in the opened document, each by its fixed name.
  The newer engine had such a check and did not run it on opening (card E, L40). What is done
  about a broken state is Record's rule (section 9, P6).
- **Ses 7.** Closing a session abandons a grouped edit left open (Ged 7) and saves nothing.

### 4.3 States (R4, R6, V6)

- **Sta 1.** A state is the document as it stands after one given record, or before the first.
  Record gives each state its name, and two names are equal only when the journals up to them
  are equal. The door only asks whether two names are equal.
- **Sta 2.** A change, an undo, a redo and the opening of a grouped edit each name the state they
  were made against. If that is not the document's present state, the request is refused as out
  of date; the refusal names both states; nothing changes. No request is ever brought up to date
  and applied anyway (L91; P8-586).
- **Sta 3.** Every answer names a state: after a done request, the new one; otherwise the
  unchanged one. A read names the state it lent.
- **Sta 4.** A done change, a closed grouped edit, an undo and a redo each move the state on,
  once. A read, a trial run, a refusal, "nothing to do", an abandoned grouped edit and a save move
  nothing.
- **Sta 5.** After an undo the state is a new one. It does not take back the earlier state's name,
  though the document equals the earlier one in all but the counter (R3; Document Gen 5).
- **Sta 6.** "Out of date" is one fixed name with one sentence, for every kind of request and
  every way in (L90).
- **Sta 7.** A member of an open grouped edit names the grouped edit, not a state (Ged 3).

### 4.4 Reading (G2, M7)

- **Rea 1.** A read lends the session's document, whole, as Document's own types, to be looked at
  and not changed, together with the name of its state.
- **Rea 2.** While anything a read lent is still held, no request that changes the document is
  taken (Req 8). A read never shows a change half made (L98).
- **Rea 3.** Inside an open grouped edit the opener's read lends the working state, and says that
  it is one. Its name is the state the grouped edit was opened at.
- **Rea 4.** No public item of the door hands out a document that can be changed. A test scans
  for one (L86, L104).
- **Rea 5.** At step 4 the worked-out answers a caller can have are those Document works out from
  the stored document alone: a page's number, a formula's answer, the answer for a format at a
  place, whether a note's target is gone, and the check for broken states. The door stores none.
  A page's number there is a count in the stored order of pages (Document Val 9) and needs no
  placing. Outer boxes come at step 7 and settled lines at step 9.
- **Rea 6.** The door pushes no notice of a change at step 4. A caller learns of one from the
  answer to its own request (Req 5), or by reading again.
- **Rea 7.** Every request and answer names a thing by its identity, never by its place in a
  list (Document Gen 8; L99; P8-241).
- **Rea 8.** A session can read the journal's undo steps, newest last: for each, its state's name,
  its actor, and what it wrote, as Record hands them over (R2). The form is Record's.

### 4.5 Changing (R1, R2)

- **Chg 1.** A change request carries one of Document's changes; the state, or the grouped edit,
  it belongs to; and whether it is asked for real or as a trial run.
- **Chg 2.** A change done for real, outside a grouped edit, makes exactly one record and one
  undo step. The record names the session's actor and holds what Document handed back, the reverse
  change included (R2, T6). No single request makes two undo steps (L87).
- **Chg 3.** "Nothing to do" makes no record and no undo step and moves no state. The answer says
  "nothing to do", never "done" (L92; P8-199, P8-225).
- **Chg 4.** A refused change is Req 6: nothing moved. A caller whose request was refused, and who
  then names the state the refusal's answer gave, is not refused as out of date. The older system
  once moved its count of states while refusing (P8-594).

### 4.6 Trial runs (C5, V6)

- **Tri 1.** A change, an undo, a redo and a whole grouped edit can each be asked as a trial run.
  A read and a save cannot: neither has anything to try.
- **Tri 2.** A trial run goes through all four parts of Req 6, by the same code as the real
  request, on a copy. No separate code foretells an answer (L93; P8-576).
- **Tri 3.** A trial run changes nothing. After it the document, the counter, the journal, the
  state's name, what undo and redo would take, and every byte of the save file are as before.
- **Tri 4.** A trial's answer equals, field for field, the answer the real request gives when it
  is asked next at the same state: the outcome, the identities made and removed, the things
  written, and a refusal's name, thing and words. One field differs, the one that says it was a
  trial (X9).
- **Tri 5.** A trial's answer names the state it was made on. It holds nothing back for later:
  the real request names its own state and is refused if the document has moved (L94).
- **Tri 6.** A trial run does not foretell the disk. Its answer never says that anything was or
  would be saved.
- **Tri 7.** A trial of a grouped edit is opened as a trial. Each member is worked on the working
  state its predecessors left, and the opener can read that state. Closing answers as the real
  closing would and keeps nothing (L93, the older trial's "approximate" second answer).
- **Tri 8.** An identity seen only in a trial's answer names nothing until the real request makes
  it. Tri 4 means the real request then makes the same one.

### 4.7 Grouped edits (R7, C9, V6)

- **Ged 1.** A grouped edit is opened by a request that names a state and says whether it is for
  real or a trial. A document has at most one open. Opening a second is refused, and the first
  stays as it was (L95).
- **Ged 2.** Its members are changes. An undo, a redo, a save, a clean copy and a change that
  names a state instead of the grouped edit are each refused while one is open, and the grouped
  edit stays as it was (P8-136).
- **Ged 3.** The working state starts as the state the grouped edit was opened at. Each done
  member changes the working state and nothing else. The journal and the document's state do not
  move while it is open.
- **Ged 4.** The first refused member ends the grouped edit. Nothing of it is kept: the document,
  the counter, the journal and the state are as they were before it was opened. The answer is the
  member's own refusal, whole, with the member's place in the grouped edit, counted from 1.
- **Ged 5.** Closing keeps every done member as one undo step. Record writes them under one
  group mark, naming the session's actor (Record gap 4). The state moves on once, and one undo takes
  all of it back (R7). The one answer lists the identities made and removed and the things
  written by all members, and counts the members done and those with nothing to do.
- **Ged 6.** Closing a grouped edit in which no member was done is "nothing to do", and makes no
  record.
- **Ged 7.** A grouped edit is abandoned by request or by its session ending. Abandoning is
  always taken, keeps nothing, and its answer names the unchanged state. From step 5 a script's
  failure abandons the grouped edit it ran in (C9).
- **Ged 8.** If Record refuses the closing, nothing is kept, as in Ged 4, and the answer is
  Record's refusal.
- **Ged 9.** After a grouped edit is ended or abandoned the counter is where it was at the
  opening. Identities its members made name nothing (Tri 8).
- **Ged 10.** The door sets no limit on the members of a grouped edit. Whatever numbers a group
  in Record refuses at its limit and never wraps: the older count of groups was 32 bits, added
  with no check (L95; P8-767).
- **Ged 11.** A grouped edit holds changes of any kinds, in any order, and a member may use an
  identity an earlier member made.

### 4.8 Undo and redo (R3, R4)

- **Und 1.** An undo and a redo are requests to the door, which passes them to Record. The door
  adds the state check (Sta 2), the session's actor (Ses 4) and Ged 2.
- **Und 2.** An undo names the undo step it takes back, by that undo step's state. A redo names
  the undo it takes back. Which undo steps may be named is Record's (R4).
- **Und 3.** A refused undo is Record's refusal, passed on whole. Under R4 it names the later
  change in the way.
- **Und 4.** An undo or a redo asked as a trial run answers what the real one would (Tri 4).
- **Und 5.** A grouped edit is undone as one undo step, and redone as one.

### 4.9 Refusals (R10)

- **Ref 1.** A refusal is a value with three things: a short fixed name; the thing in the way,
  by identity, or the two states, or a member's place; and words.
- **Ref 2.** The words for a fixed name are made in one place, by the part that owns the cause:
  Numbers, Document, Record, or the door for its own three. Each sentence is on one line of the
  source (standard, section 6).
- **Ref 3.** The door passes a lower part's refusal on whole, under that part's own name. It
  never gives two causes one name and never renames one.
- **Ref 4.** The door adds one thing only: a member's place in a grouped edit (Ged 4).
- **Ref 5.** Every way in shows the fixed name, the thing in the way and the words, unchanged. It
  may put a head before them, such as "Refused:". It never swaps in a sentence of its own, and
  never shows the name alone. Of 48 places where the older window showed a refusal, 29 had a
  sentence of their own to fall back on (L100).
- **Ref 6.** What a way in turns away before asking the door is not a refusal of the door. It
  has its own name, says the door was not asked, and never borrows a door refusal's name.
- **Ref 7.** One cause has one name, and one name has one cause, across all three parts (X8).
- **Ref 8.** No refusal gives a source file, a line number or a debug form of a value as its
  cause (L90).
- **Ref 9.** The answer that carries a refusal names the unchanged state (Sta 3), which is how a
  caller knows nothing moved.

The door's own causes, each one fixed name. The names are published (standard, section 9).

| Cause | Met in | The thing in the way |
|---|---|---|
| Out of date | A change, an undo, a redo, opening a grouped edit | The two states |
| A grouped edit is already open | Opening a grouped edit | Nothing more |
| Not while a grouped edit is open | Ged 2's five requests | Nothing more |

Every other refusal a caller meets is Numbers', Document's or Record's, under its own name.

### 4.10 The start (section 9)

- **Beg 1.** The program makes the door once, when it starts. Nothing else in a running Verity
  makes one. A part's own tests make their own.
- **Beg 2.** The door's maker takes one value, the starting parts, with a named field for each
  part handed in, written out at the call (standard, section 5).
- **Beg 3.** An engine is handed in as an answerer of the text seam's question, the real engine
  or the stand-in. The door never learns which and never names either (section 9; S3, S8). This
  field is built at step 8.
- **Beg 4.** The script host is handed in as an answerer of a question the door's own crate
  describes: the script, its inputs, and the grouped edit it may change through; and back, its
  results or its failure. This field, and the request to run a script, are built at step 5.
- **Beg 5.** What is handed in is kept for the door's whole life. No request swaps it, and no
  caller reaches it except by a request.
- **Beg 6.** At step 4 the starting parts are empty, and the door has no request about a script
  or about lines. Adding a field later changes the program and the tests that make a door, and
  no caller.
- **Beg 7.** The program reads nothing of the command line. It makes the door, hands the door and
  the arguments to the command-line tool, and exits with the number the tool gives back.

### 4.11 The command-line tool (G2, X13)

- **Cli 1.** The tool is handed a door and the arguments, and hands back an exit result. It
  never makes a door (Beg 1), and reaches Document and Record only through the door (H8).
- **Cli 2.** One run is one session. It makes or opens one save file, asks, saves if anything
  was done for real, closes, and exits. No run leaves a session or a grouped edit open.
- **Cli 3.** Every kind of request has exactly one written form: the kind's name, then each of
  its parts by name. One table holds the kinds and their parts, and both the reading and the
  writing of a written form come from it. A kind with no written form fails a test (X8; L105).
- **Cli 4.** Reading a written form and writing it out again gives the same request, for every
  kind; and writing a request and reading it back does too. Each direction has its own check
  (X9; L88, L104).
- **Cli 5.** A written value is a whole number in decimal digits, a ratio as two whole numbers,
  an identity as a whole number, one of a closed list of words, or text between quotation marks,
  with a stated spelling for a quotation mark, a backslash and any Unicode scalar value by
  number. A length is a whole number of units. Nothing is written as a decimal fraction (G1).
- **Cli 6.** A part that is missing, unknown, given twice or of the wrong kind stops the run
  before the door is asked: exit 2, naming the part. No part has a default that decides anything
  unsaid. The older routes ignored unknown parts and read a mistyped number as "clear this
  field" (P8-52, P8-592, P8-644).
- **Cli 7.** One written request on the command line is one request to the door. A file of
  written requests, one to a line, is run as one grouped edit: all of it or none (4.7). The run
  names the line of a refused member.
- **Cli 8.** One option asks for a trial run of the change, the undo, the redo or the file of
  requests. The run then saves nothing, and every byte of the save file is as before (Tri 3).
- **Cli 9.** One option names the state the request was made against. Without it the run names
  the state it opened.
- **Cli 10.** One of two options names the actor: a person's name, or a program's name. With
  neither, the actor is a program named "command-line tool" (decision 9).
- **Cli 11.** Reads at step 4: the project's facts; the dockets, pages, objects, texts, styles
  and values, each with its identity; one thing in full, by identity; the journal's undo steps
  (Rea 8); the check for broken states; the project map (M7); and the XHTML, through the
  writer. Each prints the name of the state it read.
- **Cli 12.** One module prints everything (standard, section 2). It prints one answer in one of
  two forms, chosen by an option: words for a person, or fixed lines for a program, each a name
  and a value. Both come from the same answer. The names in the fixed lines are published.
- **Cli 13.** After a request done for real the tool saves. If the save is refused, it prints
  that nothing was saved and that the save file is as it was, and exits 3. It never prints
  "done" before the save is taken. The older window once told a person a write was refused that
  the server had accepted, and once called a document saved that was only in memory (P8-287,
  P8-581).
- **Cli 14.** A refusal is printed as a head, the words, the fixed name, the thing in the way,
  and that nothing changed (Ref 5). An answer goes to standard output; a refusal, and anything
  that ends in exit 2, 3 or 4, goes to standard error.
- **Cli 15.** The tool never waits for a key. A damaged save with no answer to R9's question
  given as an option stops the run: Record's report is printed, nothing changes, exit 4.

**Cli 16: the exit results.** Each is a fixed number, and published.

| Exit | Meaning | What the save file holds |
|---|---|---|
| 0 | Done, or nothing to do; a read answered; a trial that would be either | What the run saved |
| 1 | The door refused the request; a trial that would be refused | As before |
| 2 | The command line, or a line of a file, could not be read as a request | As before |
| 3 | The save file, a file of requests or an output could not be read or written | As before |
| 4 | The save is damaged and the run gave no answer to R9's question | As before |

With exit 2 the door was not asked at all. With exit 0 after a read, a trial run or "nothing to
do", the save file is as before too.

- **Cli 17.** A refusal of opening, making, saving, a clean copy or an output file exits 3, or 4
  for Cli 15. A refusal of any other request exits 1.
- **Cli 18.** A trial run exits with the number the real run would give at the same state, a
  failure of the disk apart (Tri 6).

### 4.12 The XHTML writer (E2, G3, D9 to D11)

- **Xht 1.** The writer takes one read of a document, at one state, and hands back characters and
  a report. It changes nothing and makes no record.
- **Xht 2.** The same stored meaning gives the same bytes, on every machine and every run. Every
  order it writes in is a stored order (H4).
- **Xht 3.** It takes meaning only from what is stored as meaning: a role, a reading order, a
  relation, an anchor, a description, the project's facts, a table's rows, columns and cells, a
  text pointer, a value, and the language (Xht 12). It never reads a size, a weight, a font, a
  style's name, a thing's place on a page, the order of objects on a page, or a frame (G3; L103).
- **Xht 4.** Two documents alike in everything Xht 3 lists and unlike in everything else give the
  same bytes. A change to anything Xht 3 lists, on a thing that is read, changes the bytes.
- **Xht 5.** Whatever it does not carry it lists in its report, by identity, under a fixed name
  for the reason. Nothing that is read is left out unsaid.
- **Xht 6.** The output is XHTML in the XML form of HTML5, in UTF-8: one file for the project,
  with the namespace `http://www.w3.org/1999/xhtml`. It names no other file: no style sheet, no
  script, no picture, no font. So it opens with no network (E2).
- **Xht 7.** It writes nothing of appearance: no `style`, no `class`, no size, no colour.
- **Xht 8.** Every element written for a thing with an identity carries `id`, the letter `v` and
  the identity in decimal digits. No two are alike. A link is written only when its target is
  written; otherwise the link is left out and reported (L103; P8-463, P8-420).
- **Xht 9.** In text, `<`, `>` and `&` are escaped; in an attribute, the quotation mark too.
  U+FFFE and U+FFFF, which Document allows and XML does not, are written as U+FFFD and reported
  (P8-421).
- **Xht 10.** Dockets are written in the project's order. Inside a docket, things are written in
  its reading order. A text, a table or an object in no reading order is decoration and is not
  written (Document decision 18). The report gives the count of them, leaving out frames, which
  are never meaning.

**Xht 11: what is written, and from what.**

| Stored meaning | Written as |
|---|---|
| The project's title and author | `title`, and `meta` with the name `author` |
| The project's language | `lang` and `xml:lang` on `html` |
| A docket | `section`, with its name as `aria-label` |
| A paragraph with the role title | `h1` |
| Heading, level 1 to 5; level 6 | `h2` to `h6`; `div`, `role="heading"`, `aria-level="7"` |
| Body | `p` |
| List item, numbered or not, level 1 to 9 | `li`, in `ol` or `ul`, nested by level |
| Quotation; code | `blockquote` holding `p`; `pre` holding `code` |
| A run's role: emphasis, strong, citation, code | `em`, `strong`, `cite`, `code` |
| A table, its rows and its cells | `table`, `tr`, `td` |
| A cell with the role row header or column header | `th`, with `scope` |
| A cell covering a block | `colspan` and `rowspan` |
| A relation *heads* | `headers` on each cell of the row or column it ends at |
| An object in the reading order | `figure`, holding its description as `p` |
| A relation *caption of* | `figcaption` in its figure, or `caption` in its table |
| An anchor | `data-anchor` on the element of its thing |
| A text pointer with a relation *cites* | `a`, pointing at the `id`; its words are the anchor |
| A text pointer to a footnote | `a` with `role="doc-noteref"`, numbered in reading order |
| A footnote | `aside` with `role="doc-footnote"`, at the end of its docket |
| A text pointer to a value | `data`: the exact value in `value`, the shown text inside |
| A text pointer to an inline object | `span` holding the object's description |

- **Xht 12.** Language is the one thing read from a format, because Document stores it as one.
  The writer asks Document's answer for language at each place (Fmt 4) and never reads a mark or
  a style itself. A run whose answer differs from the project's language is a `span` with `lang`
  and `xml:lang`. The older writer read only a run's own mark, and delivered German text as the
  publication's language (L103; P8-614).
- **Xht 13.** A list is the list items that follow one another in one text. A change between
  numbered and not, at one level, ends one list and starts another (P8-440). Where a level is
  passed over, the missing level is written as a list of one item that holds only the deeper
  list, so no level is made up or lost.
- **Xht 14.** A caption is written inside its figure or table, wherever its paragraph sits in the
  text, and not again at its own place. The older writer used a caption only when it was the
  very next block (L103). A paragraph with the role caption and no relation is written as `p` and
  reported.
- **Xht 15.** A footnote's number is its count, from 1, among the footnote pointers of the
  project in reading order. This is the writer's own rule until Document gives one (section 9,
  P11).
- **Xht 16.** Left out at step 4, each reported under its own fixed name where it is met:

| Left out | Why | Comes at |
|---|---|---|
| A picture's bytes, and anything drawn | A crop must be drawn; an asset has no kind | Step 13 |
| An equation's notation | Open 8; it is written as a figure with its description | Steps 12, 13 |
| A link to an address outside the document | No D rule stores one | A ruling |
| Reader interactions; formulas as script | C6, E6 | Step 13 |
| A text pointer that shows a page's number | XHTML has no pages | Never, or a ruling |
| The words of a reference with no anchor | Numbering is not yet Document's | A ruling |
| A description on anything but an object | Kept small | Step 13 |
| A value whose answer is a refusal | Nothing to show | Stays reported |
| An empty title or language | Nothing to write | Stays reported |

## 5. The four questions (A6), and one session (A7)

1. **What goes in the journal?** The door writes no record itself. For each change done for
   real it hands Record what Document handed back, the session's actor, and the group mark if it
   was a member (Chg 2, Ged 5); an undo and a redo are records too (R3). Never in the journal: a
   read, a trial run, a refusal, "nothing to do", a grouped edit that ended or was abandoned, a
   save, anything the tool printed, and anything the XHTML writer wrote.
2. **Where does it round?** Nowhere. No request carries a double and the door computes no number
   (Req 7). Whatever rounding a change needs was a named rounding before the request was made
   (T4 at the window, I5 in an importer) or is Document's own (its Val 6 and Val 8). The tool
   writes and reads whole numbers only (Cli 5). The writer shows a value as Document shows it.
3. **What shows before it settles?** Nothing. An answer is whole when it comes: done, nothing to
   do, or a refusal. Inside an open grouped edit its opener sees the working state and is told
   that it is one (Rea 3); nobody else sees it. A quick answer is the window's own (P3, step 10).
4. **What does its cache depend on?** There is none at step 4. A working state is not a cache:
   it is thrown away or kept whole. The tool and the writer keep nothing between runs. A cache
   in a later part depends on the things it read, by identity, at one named state; each done
   answer lists what was written (Req 5), so its holder drops exactly those. The older window
   kept its own copy and its own count of states, and both fell behind (L99).

**A7.** The author meets these parts through the command-line tool. The spellings below are
examples only; the planner fixes them. State names are shown as counts for reading; their true
form is Record's. Identities are in brackets and follow the Document brief: a new project holds
the master docket [1] and the base style [2]. He gives `--person "A. Author"` on every run; it
is shown once. Each numbered item gives what he types, what he sees, the exit result, and what
the save file then holds.

1. **Makes a project.** `verity new handout.verity --person "A. Author"`. Sees: "Made
   handout.verity. State 0." Exit 0. Holds: a project with [1] and [2].
2. **Gives it a title.** `verity handout.verity set-fact name=title text="Lab handout 3"`. Sees:
   "Done. Wrote the project's facts. State 1." Exit 0. Holds: a record of the change, naming him.
3. **Tries a first page before making it.** He has a file `page1.txt` of four written requests:
   an A4 page, 30,240,000 by 42,768,000 units; a frame on it; a text holding a title paragraph,
   "Measuring g"; and a body paragraph after it. `verity handout.verity run page1.txt --trial`.
   Sees: "Trial run at state 1. Would be done as one undo step: 4 of 4. Would make 3, 4, 5, 6
   and 7. Nothing was changed." Exit 0. Holds: every byte as after item 2.
4. **Makes it.** The same line without `--trial`. Sees: "Done as one undo step: 4 of 4. Made 3,
   4, 5, 6 and 7. State 2." Exit 0. Holds: page [3], frame [4], linked text [5], paragraphs [6]
   and [7], under one group mark. They are the identities the trial named.
5. **Asks for something Document refuses.** `verity handout.verity delete-style style=2`. Sees,
   on standard error: "Refused: the base style cannot be deleted. In the way: style 2. Nothing
   changed. State 2." with the refusal's fixed name. Exit 1. Holds: as after item 4.
6. **Asks from an old reading.** `verity handout.verity set-fact name=author text="A. Author"
   --at 1`. Sees: "Refused: out of date. Made against state 1; the document is at state 2.
   Nothing changed." Exit 1. He runs it again with `--at 2`: "Done. State 3." Exit 0.
7. **Sets the title to what it already is.** Sees: "Nothing to do. State 3." Exit 0. Holds: no
   new record and no new undo step.
8. **Takes the page back.** `verity handout.verity undo step=2`. Sees: "Done. Took back the undo
   step made at state 2: 4 changes. State 4." Exit 0. Holds: one more record. The page, the frame
   and the text are gone, the author's name of item 6 stands (R4), and the next thing made would
   still be [8].
9. **Brings it back.** `verity handout.verity redo step=4`. Sees: "Done. State 5." Exit 0. Holds:
   [3] to [7] again, under their old identities, in their old places.
10. **Writes the XHTML.** `verity handout.verity write-xhtml handout.xhtml`. Sees: "Wrote
    handout.xhtml from state 5. Left out: nothing. Not in the reading order: 0." Exit 0. The file
    holds `<title>Lab handout 3</title>`, then `<h1 id="v6">Measuring g</h1>` and `<p id="v7">`.
    Frame [4] is not written: a frame is a box, not meaning (Xht 3). The save file is as after
    item 9, with no new record.
11. **Mistypes.** `verity handout.verity set-fact name=title`. Sees: "Could not be read as a
    request: set-fact is missing its part text. The door was not asked." Exit 2. Holds: as
    before.

Item 4 is one grouped edit; every other change is one request and one record. From build step 10
the window makes the same requests, and the author sees the same words for each refusal (Ref 5).

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here. "Older" is
the older system and "newer" the newer engine, as the cards name them.

- **1: L86.** Older: one shared way in, and five paths of their own: the replay on opening, a
  repair on opening that wrote requests no person sends, undo's private requests, a reader that
  built the document straight from a saved whole state, and doors that changed a package's list
  of assets with no record and no undo step. Newer: one way in, held by four tests that scan the
  code, and three paths that left no record. Tests: Rea 4's scan; every kind of change asked of
  the door directly and through the tool gives the same answer and the same record (decision 1).
- **1: L87.** Older: 125 kinds of request and 6 private ones; a request carried identities and
  whole new values, with the state beside it; no request or record said who asked. One request
  could make several records, and a refused one could leave records behind (P8-594). Newer: 27
  kinds; no state; no maker. Tests: the count of records and undo steps after each outcome of each
  kind (Chg 2, Chg 3, Req 6); the actor in every record (Ses 4).
- **1: L88.** Older: five forms of one request; twelve full restatements of the set of kinds; a
  reader's list that missed one kind, so a record its own build wrote was refused (P8-1); a
  mistyped number sent as "clear" (P8-592). Newer: two forms, with a reader that writes every
  record again and refuses a different spelling. Tests: Cli 3 and Cli 4, walking every kind.
- **2: L89.** Older: the state, then the request's own rules, then "nothing to do", then room in
  the counters, then the change, then two judges of the result, with everything put back on a
  refusal. Before that order: a change that panicked half written (P8-577), a change the journal
  refused after it was kept (P8-578), a lock that missed three kinds because its list ended in
  "everything else" (P8-238). Newer: each change checked whole first. Tests: for every kind, a
  refusal planted at each of Req 6's four places leaves all four things unmoved (X8); Req 9.
- **2: L90.** Older: 157 named refusals in the document, with their words made in one place, and
  234 more written by hand at the routes; one status number shared by five causes. Newer: 67
  names in seven lists; many sentences marked as placeholders. Tests: Ref 2, Ref 3 and Ref
  7, walked over every fixed name; Ref 5, comparing the tool's words with the door's answer.
- **2: L91.** Tests: Sta 2 for every kind of request that names a state; Sta 6; Chg 4. Two of
  the newer window's stale refusals had no test at all; here X6 plants a stale change that is
  taken.
- **2: L92.** Older: "nothing" was judged by a rule stated for each kind, 82 of 125, checked
  against a fingerprint of the whole document; an undo whose reverse did nothing once wrote an
  empty record and the save never opened again (P8-580). Newer: not judged at all. Tests: Chg 3
  and Ged 6 for every kind that can do nothing; an undo whose reverse does nothing (Und 1).
- **3: L93, L94.** Older: a trial for any one request, done on a copy; two previews in its
  window; a prepared picture change bound to eight facts of the state it was made on. Newer: one
  preview, of a replaced picture, bound to the new file's fingerprint and not to the document.
  Tests: Tri 3 and Tri 4 for every kind, trial first and then for real; a record Record refuses
  is refused in the trial too (Tri 2); Tri 5 with the document moved between; Tri 7.
- **3: L95.** Older: three ways to group, none open to its window; no nesting, a second opening
  refused; no limit on members; an importer's group kept its refused part. Newer: no grouping; a
  typing request of six intents with the fifth refused kept four. Tests: Ged 4 with the refusal
  at the first, a middle and the last member, of 3 and of 100,000; Ged 1; Ged 2; Ged 10.
- **3: L96.** The seventeen acts: deleting, grouping, ungrouping, aligning, distributing and
  moving several things; a duplicate; starting a thread; drawing a frame, alone or into a
  thread; redefining a style; copying furniture; duplicating a page; an overprint toggle; and
  three acts on variants and libraries. Here each is one grouped edit, which the window brief
  (step 10) owes. Tests at step 4: a copy of a group of 3 and of 300 members as one grouped edit
  is whole or absent (P8-596); grouping and ungrouping through the tool's real written forms
  (P8-595).
- **4: L97, L98.** Older: reading went round the way in for changes, by a borrow spelled out at
  342 places; an answer named its state, though four kinds of answer did not (P8-647); nothing
  was pushed. Newer: the project was lent only to be read; every answer came from one value
  bound to one state. Tests: Rea 1 to Rea 4; Sta 3 for every kind of answer.
- **4: L99.** Seventeen rows from a window's copy falling behind; sixteen places that found a
  page by its place in a list (P8-241); a caret counted in two measures, landing inside a
  character (F-04). Tests: Rea 7 for every request; the tool counts a place in text as Document
  does, in Unicode scalar values, with a letter outside the first 65,536.
- **5: L100.** Older: no tool changed a document by itself. Newer: three modes with no window,
  for PDF only; exits 0 to 16, where 1, 3 and 6 each meant two things; a refusal printed as the
  engine's sentence after a head. Tests: Cli 16 to Cli 18, one case for each row; Cli 14.
- **5: L101.** Older importers sent ordinary requests in groups of their own and kept what
  landed before a refusal; one sent each request alone. Each request did meet every check. The
  importer brief (step 12) owes: one grouped edit for an import (Ged 4), and its own check of
  each item before it asks. Test here: Req 9.
- **5: L102.** Tests that passed on prepared data the real way in never gave: a group with a
  made-up field (P8-595), a page in a shape no answer had (P8-591), a link check that a dangling
  link passed (P8-463). Here: every fixture is built by requests through the door, and X6
  plants the dangling link.
- **5: L103.** Older writer: heading levels from the stored kind, three levels only; a caption
  from a stored link, used only when next; reading order of texts worked out from sections and
  pages. Importers set kinds from a size 1.45 or 1.15 times the body's, or from a style named
  "heading". Tests: Xht 3 and Xht 4; Xht 8; Xht 12 to Xht 14.
- **6: L104.** Older: no test asked one change by its route and directly and compared; a list of
  kinds that said 43 while the set had grown to 90 (P8-276). Newer: every kind asked two ways and
  compared by its report and by the next identities handed out. Tests: every walk here takes its
  list of kinds from the one table (Cli 3), never from a count written in a test (X8).
- **6: L105.** Fifty-one rows in five groups, and eighty more by kind. Those not named above: a
  rule kept in one route and not in the way in, so equal text checked differently (P8-416): Req
  9. A request with every part missing that was taken as a valid order to clear (P8-644): Cli 6.
  A refused request that still closed a run of typing (P8-587): Req 6, and step 10 for bursts.
  Tests that could not fail (P8-98, P8-161): X6.

**Not fully answered, carried as open** (section 9, P14): L88, whether any test sent every kind
through the newer engine's saved bytes, and the count of hand-written window forms. L97, a read
of outer boxes in either system, and a shown page number in the newer engine. Smaller: which
measure the newer window's caret used (L99); which of the checks an importer skipped (L101).

**Answered "not found", so not asked again:** who asked, in any request or record; a tool that
changed an older document with no window; an AI that drove either system; a grouping of changes
or a trial offered to a caller in the newer engine; a limit on a group's members; a pushed
notice of a change; an XHTML writer in the newer engine; a wrong heading level in XHTML on the
ledger; a test of one change by two ways in, in the older system; undo checked for each kind in
the newer engine.

## 7. Proofs these parts owe

**Rules that apply at step 4:** X1 to X10 and X12; each case cites its rule and its statement
here. X11 does not apply: none of the three does double arithmetic. One test program for each
crate (X3). The cases must fit the budgets of B3. Every public item carries its used-by list
(H11).

**The proof document.** One document, built once by requests through the door (X1; L102), holds:
the three facts; two dockets; a title; headings of levels 1, 2 and 6; body text with each of the
four run roles and a run in a second language; a numbered list and a plain one, with a level
passed over; a quotation; code; a table with both kinds of header cell, a merged block, a
*heads* relation and a caption; a figure whose caption sits on another page and not next to it;
a reference to that figure by its anchor, and one to a thing with no anchor; a footnote; a shown
value; a page-number pointer; an inline object; a thing left out of the reading order; and text
holding `<`, `&`, a quotation mark and U+FFFF. Its expected XHTML is saved, and the owner opens
it in a browser before it is trusted (X7).

**X8.** A "never" is checked against every item that can be listed: every kind of request, from
the one table; every outcome; each of Req 6's four places; every fixed name of a refusal; every
row of Cli 16 and of Xht 11 and Xht 16; every role, relation and kind of text pointer.

**X9.** Each direction alone: written form to request, and request to written form (Cli 4); a
trial against the real request, and the real request against a trial made before it (Tri 4).

**X6: faults the tests must catch.** At step 4 all three crates are changed code (B3).

- G2: give the door a public way to change its document with no record; let the tool reach
  Record past the door.
- R2: leave the actor out of what Record is handed; name the wrong session's actor.
- R7: add a member's record to the journal before the closing; keep the members before a refused
  one; let a second grouped edit open; let an undo into an open one.
- R10: pass a Document refusal on under a door name; change its words in the tool; refuse with
  the counter moved; print the name without the words.
- Decision 3: take a change that names an older state; answer with the earlier state's name
  after an undo.
- Decision 4: make a record for "nothing to do"; answer it as done.
- Decision 5: let a trial move the counter; let it skip Record's judgement; let its answer name
  other identities than the real request makes; let it write one byte of the save file.
- Cli: exit 0 on a refusal; print "done" when the save was refused; drop one kind from the
  table; take a missing part as empty.
- E2, G3, D9 to D11: take a heading from a font size or from a style's name; order two things by
  their place on the page; lose a caption whose figure moved to another page; write a link whose
  target is not written; leave `&` bare; leave a left-out thing off the report.

**Worst-case inputs:** a grouped edit of 100,000 members with the last refused; a written
request of 16,777,216 bytes and one byte more; a file of 1,000,000 requests and one more; an
actor's name of 200 and of 201 scalar values; every counter of Record at its top, as far as a
test can set it; a list nine levels deep; a table of 65,536 cells; a text of nothing but `&`.

**X10, by repetition:** 1,000 changes of every kind, each undone and redone through the door,
ending where they began, the counter apart; 1,000 trial runs, after which every byte of the save
file is as before; 1,000 grouped edits opened and abandoned; the XHTML written 100 times from
one state, the same bytes each time.

**Not provable until a later part exists:** that a script's failure abandons its grouped edit
(C9, step 5); that the package return trip passes (X14, step 6); that the window shows the same
words (step 10); that an importer's group is whole (step 12); that the writer's output reads in
order in a reading program (step 13); X13 (step 14); several sessions at once (steps 10 to 18).

## 8. Left out on purpose

- **A trial run of one change inside an open grouped edit.** An importer would use it to test an
  item without ending its group (decision 6). Step 12 asks for it if it is wanted.
- **A grouped edit that stays open from one run of the tool to the next.** A file of requests
  serves (Cli 7).
- **Lengths typed in millimetres or points.** The tool writes and reads units (Cli 5). Turning a
  typed measure into units is a named rounding and belongs to the window (T4, step 10).
- **Bursts of typing.** Inserting text is an ordinary change at step 4. What gathers keystrokes
  into a burst is Record's and the window's (R5, open ruling 3, step 10).
- **A pushed notice of a change, and more than one session on a document.** Step 10 at the
  earliest (Rea 6, Ses 2).
- **Running a script; a request about lines, outer boxes or baking.** Steps 5, 7, 8 and 9.
- **Refusal words in a second language.** The fixed names make it possible later; step 4 writes
  each sentence once, in English.
- **A style sheet, pictures and page layout in the XHTML.** Step 13 (Xht 7, Xht 16).
- **A mark in the XHTML naming the state it was written from.** E4 asks that of a PDF only, and
  it would make two documents alike in meaning give different bytes (Xht 4).
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 9. Open points, and the step each holds up

None of these is decided here. Each names who answers it.

- **P1. G2 is not ruled** (decision 1). Holds up step 4.
- **P2. Open rulings ahead of step 4.** Section 24 sets none against it, but the door is built on
  Record (rulings 3, 5, 6, 11 and 14) and on Document (ruling 7). Holds up step 4.
- **P3. The form of a state's name** (Sta 1). The Record brief. Holds up step 4's plan.
- **P4. Which part holds the document while it is edited:** Record, as the newer engine's journal
  did, or the door. The door's public face is the same either way; its plan is not. The Record
  brief. Holds up step 4's plan.
- **P5. The group mark, and what Record needs at a closing** (Ged 5, Ged 8). Record gap 4. Holds
  up step 4.
- **P6. What opening reports and repairs, R9's one question, and what is done about a broken
  state** (Ses 6, Cli 15, exit 4). The Record brief. Holds up the tool's opening.
- **P7. When a record reaches the disk** (Tri 6, Cli 13). Open ruling 3; Record triage D. Holds
  up the wording of exit 3.
- **P8. An asset's bytes.** A change that adds an asset hands Document a fingerprint (its
  decision 22). Who takes the bytes and works the fingerprint out is not said, and hashing is
  outside code (H14). An asset also has no stated kind. Holds up placing a picture through the
  tool, so the package return trip (step 6) and pictures in XHTML (step 13).
- **P9. Which undo steps an undo may name, and how far back** (Und 2). R4; Record gap 2. Holds up
  step 4's undo cases.
- **P10. The order of dockets in a project,** which Document's draft 1 does not state. Document
  draft 2. Holds up Xht 10.
- **P11. Numbers of footnotes and the words of a reference** (Xht 15, Xht 16). Document leaves
  numbering to a later step. Holds up nothing at step 4; step 13 needs it.
- **P12. Several sessions on one document, and notices between them.** Step 10 (the window and a
  script), step 15 (outside changes), step 18 (the AI connector).
- **P13. The Document brief's draft 2** may rename the statements cited here and change the
  lists of roles, relations and text pointers. Section 2 and 4.12 are then brought into line.
- **P14. Look-backs not fully answered:** L88 and L97, and the smaller parts of L99 and L101
  (section 6). Nothing here waits on them; the owner, the asker and a seer decide whether to ask
  again (A3).
- **P15. The actor's lasting identity** (Ses 3; Record gap 7). Holds up Cli 10's two options.
- **P16. What a rounding lost before the request was made.** A caller that works in doubles
  rounds first (T4, T5, I5), and the door takes no double (Req 7). Whether a request may carry
  the loss, and whether a record keeps it, is not said. No caller rounds at step 4. Holds up
  step 7 (baking) and step 10 (a release).
- **P17. Accepting what a trial showed** (decision 23). Holds up steps 5 and 15.

**The triage of steps 4 to 7** lists nine gaps for this brief. Where each is met: 1, Req 7 and
P16; 2, decisions 2, 13 and 14; 3, decision 12; 4, Ses 2 and P12; 5, decision 12, which
recommends the other choice and says why; 6, decision 23, likewise; 7, decision 17; 8,
decisions 18 to 20; 9, Rea 5.
