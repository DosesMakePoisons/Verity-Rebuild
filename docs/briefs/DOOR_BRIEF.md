# The door: the brief for step 4

**Draft 3, 2026-12-10. Proposed; not ruled, except the cross-brief rulings it cites.** Step 4 of
the build order is the door, the command-line tool and a very small XHTML writer; the program is
begun there too. One reader took the eight unruled briefs together
(`docs/reviews/BRIEFS_CROSS_READ.md`, "the cross-read") and found 40 places where they conflict,
20 of them touching this brief. The owner then ruled twelve cross-brief choices on 2026-12-10
(`docs/briefs/BRIEFS_RULING_SHEET.md`, "the sheet"). This draft applies those rulings and answers
the cross-read. Only what is marked **ruled 2026-12-10** is ruled; all else is **proposed**. Section
10 lists the changes.

**What can be ruled from this text, and what cannot.** Every decision that is the door's own is in
section 1, and 1.1 puts them on one page. But the door is built on Document (step 2) and Record
(step 3), and neither brief is ruled. So this brief cannot be ruled before them, and step 4 cannot
be planned before them. Section 2 names what this brief leans on in each. Decisions 27, 29 and 30
are each one question with the Record brief and are ruled with it. A planner, a case writer and a
builder then build from this text, from the two ruled briefs where section 2 names them, and from
two tables that the planners write and he sees before the build (decision 28).

**Who reads what.** Sections 1, 2 and 10 are for the owner. Where a decision cites a statement of
section 4, the statement adds detail for the builder and no new choice. Sections 3 to 9 are for the
planner, the case writer and the builder.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. A statement or decision
of another brief is always cited with that brief's name, since several briefs use the same labels
(cross-read C31); one with no name is this brief's. The other briefs were being revised as this was
written, so each is cited by subject as well as by number. L86 to L105 are the look-backs in
`DOOR_LOOKBACKS.md`, answered by cards 1 to 6 (`docs/lessons/LESSON_DOOR_1.md` to `6`). "Gap 1" to
"gap 15" are those of `DOOR_GUIDE_GAPS.md`; where it and this brief differ, this brief is the later
text. A number of the cross-read's is always written with its name, "cross-read C16"; a bare "C5",
or "guide C5", is a rule of the guide; "open point C16" is a row of
`docs/plans/NUMBERS_OPEN_POINTS.md`. "The triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`. "The older system" and "the newer engine" are
the two old systems, as the cards name them.

**Words.** These are not in guide section 2 and would go there first (H10).

| Word | Meaning here |
|---|---|
| Caller | Whatever asks the door: the window, the tool, a script, a plugin, an AI |
| Way in | A part or outside item that carries a caller's requests to the door |
| Request; its kind | The one thing a caller hands the door; which sort it is |
| Answer; its outcome | What comes back; done, nothing to do, or a refusal |
| Session | One caller's use of one document, from making or opening it to closing it |
| State | The document as it stands after one given record |
| Working state | The document inside an open grouped edit, before anything of it is kept |
| Member; its number | One change inside a grouped edit; its count in it, from 1 |
| Undo step | What one undo takes back: one change or one grouped edit (R7's "step") |
| Written form | A request spelled out in characters. A **field** is one named piece of it |
| Written read | A read spelled out: one question about a document (decision 2c) |
| Fixed line | One line of an answer spelled out for a program |
| Counter | The count of the identities handed out: Record's, and handed to Document (Record Rec 11) |
| For real | The opposite of "as a trial run" |

Five words are the Document and Record briefs' own and are used as they use them. A **write** is one
thing a change did to what is stored, with the earlier values and the new. The **roll** is the
save's list of actors. A **finding** is one thing Record found wrong in a save file, and nothing
else here: what Document's check finds is a **broken state**. An undo step is **in force** when it
has not been undone, or has been redone since. A **word is owed** when Record has a new finding and
will add nothing to the file until its caller says "go on".

Four words carry one sense each. *Part* is one of Verity's parts. *Step* alone is a step of the
build order; what an undo takes back is always "undo step". *Place* is a place in an order or in a
paragraph. *Identity* alone is a thing's number; an actor's is always "an identity on the roll", and
a project's is always "the project's identity".

## 1. Decisions for the owner

Every item is **proposed** unless it says **ruled 2026-12-10**. Each gives the recommended answer,
the reason, the cost and the other choice, so that no other file is needed to rule. A decision in
lettered parts may be ruled part by part. All hold up step 4 unless the item names another step.
Earlier numbers are kept; 2(c), 9(e), 32 and 33 are new in this draft.

1. **Rule G2, with two checks (gap 1).** Recommended: rule it, and add: "A caller reaches a document
   that can be changed only by a request to the door, and the door lends a document out only to be
   read. One request asked through two ways in gives the same answer and adds the same record." "The
   same record" means the same writes, actor, time handed in and names worked from; so two save
   files made alike through two ways in are equal byte for byte. Reason: H8 checks which crate uses
   which, and would pass a door with a second path of its own; the older system had five (L86).
   Cost: one scan of the door's public items (Rea 4) and one walk of every kind by two ways in
   (section 7). Other choice: H8 its only check. Cost: a second path passes the gate.
2. **What a request is, and how it is spelled (gap 2).** Three parts.
   - (a) *One typed value, described once, in the door.* A change inside it is Document's own
     change, carried and not written out again. What is saved is a record, which is Record's.
     Reason: the older request lived in five forms and was restated twelve times; ten ledger rows
     came from two forms disagreeing (L88). Other choice: each way in describes its own. Cost: those
     faults.
   - (b) *The written form and the answer lines are the door's. **Ruled 2026-12-10** (the sheet,
     question 7; cross-read C16, T22):* "The door owns the written form of a request and the answer
     lines a script and the tool both rely on. The tool owns shell quoting, help, colour and how a
     terminal is laid out." So the table of written forms, its one reader, its one writer and the
     fixed lines of an answer live in the door's crate; 4.13 says exactly where the line falls.
     *Proposed, as how it is made:* one table of data gives each kind's name and, for each field,
     its name and its kind of value. One reader reads any request against it and one writer writes
     any. Beside them each kind has one hand-written pair, which builds the typed request from the
     named values and takes it apart again, and a walk holds every pair to the table (Cli 4). Cost:
     each kind is stated in the table and again in its pair. Other choices: a macro of our own,
     which needs a ruling and hides code from the reader and the maps; or outside code (H14).
   - (c) *A read has a written form too (cross-read C17).* The typed door has one read of the
     document, which lends it whole (decision 11a). A script cannot be lent a document, so the
     door's crate also holds a closed list of written reads (Wfm 3), each worked on what a read
     lends and answered in fixed lines. Reason: without it the script host writes a second table.
     Cost: some of Document's questions are named a second time, as words. Other choice: changes
     alone are written. Cost: a script changes a document it cannot read.
3. **Every request that adds a record names the state it was made against (gap 3).** If the document
   is not at that state the request is refused as out of date, and nothing changes. Every answer
   names the state the document is then at. Reason: the older system's faults came where one path
   forgot to check (P8-586, a splice that landed in the middle of a word); in the newer engine the
   one cause came out in five different sentences (L90, L91). Cost: a caller must read before it
   changes, and a change made a moment too late is refused, not merged. Other choices: a request
   may name a state; cost: the careless caller overwrites. Or none does; cost: every caller does.
   What the tool asks of its own caller is decision 14(c).
4. **Three outcomes, and "nothing to do" (gap 2).** An answer is *done*, *nothing to do*, or a
   *refusal* (4.1). A request that would leave the document as it is makes no record, spends no undo
   step and moves no state, and its answer says so. Document judges one change (Document's Gen 2).
   Record judges the closing of a grouped edit: it is nothing to do when the members' writes leave
   none, or leave every thing as it stood (Record's Add 3). The door never compares two documents.
   Reason: the older system once showed such a request as applied and lost a second click (P8-225),
   and once wrote an empty record after which the save never opened again (P8-580). Other choice:
   refuse it. Cost: a caller that sets a value twice must treat a refusal as success.
5. **What a trial run promises (gap 4).** A trial run does everything the real request would do, by
   the same operation of Document and the same judgement of Record, and keeps nothing. Asked next at
   the same state, by the same actor, the real request gives the same answer, field for field, the
   identities it makes included; Tri 4 names the fields that differ. A trial may be of one change,
   of an undo or a redo, or of a whole grouped edit (guide C5, V6). It does not foretell the disk.
   Reason: the older trial previewed seven built cases as accepted that the real change refused
   (P8-576). Cost: a trial costs what the change costs, and the door keeps the document from before,
   which Document's Gen 13 makes cheap. Other choice: separate, cheaper code. Cost: that fault.
6. **A grouped edit is all or nothing (gap 5).** It is opened, takes members, and is closed or
   abandoned. Only the opener can read its working state. The first refused member ends it, and
   nothing of it is kept. Closing keeps every member as one undo step. A grouped edit does not hold
   another, and a document has at most one open. Reason: guide C9 and V6 ask exactly this. Seventeen
   acts of the older window were several requests each, and a refusal left the earlier ones standing
   (L96); its importers kept the first part of a refused import (P8-602). Cost: an importer cannot
   drop one refused item and go on; section 8 says what step 12 would ask for. Other choice: a
   refusal leaves it open and closing keeps what was taken. Cost: a half-made undo step is one
   forgotten check away.
7. **Undo and redo are requests to the door (gap 6). It follows from decision 1.** The door passes
   each to Record and adds three things: the state check, the actor, and the refusal of either while
   a grouped edit is open. The older system once let an undo into an open group, and the save never
   opened again (P8-136).
8. **Making, opening, the copies, the roll, an asset's bytes and the word to go on are requests to
   the door (gap 6). It follows from decision 1.** There is no request to save: a request that is
   done is already on the disk (Record's decision 3).
9. **The actor (gap 10; R2).** Five parts.
   - (a) *Stated once.* A session states its actor when it starts, or states none. Every record the
     session adds names that actor, but for (c). A session with no actor may read; a request of its
     that would add a record is refused (`no_actor`). An actor is a claim: nothing proves it before
     signing (V8). Reason: neither old system kept a maker in any record (L62, L64, L87). Other
     choice: every request names its actor. Cost: one more field everywhere, and nothing ties one
     sitting's records together.
   - (b) *Named by its entry on the roll* (Record's decision 12, the roll, not ruled). Making a
     project states a kind and a name, which become actor 1. A session that opens a save names an
     identity on the roll. A further actor is entered, and a name changed, by a request of its own,
     which adds a record. Other choice: a session states a kind and a name and the door finds the
     entry. Cost: two people may share a name, and a record is written because a session said who it
     was.
   - (c) *A grouped edit may name another actor,* one on the roll other than the session's, and its
     undo step then names that actor. Reason: V6 and C8 record an outside program's and a script's
     work as theirs, in a session a person started. Cost: any caller can do it; that is no more than
     (a) allows. Other choice: none may. Cost: those are recorded under the person.
   - (d) *The command-line tool has no actor of its own.* A run names one by `--actor`; `new` takes
     `--actor-kind` and `--actor-name`. With neither, a run can only read. Reason: the tool cannot
     tell a person from a program driving it. Cost: every run that changes carries one more word.
     Other choice: the actor is a program named "command-line tool". Cost: the tool writes a record
     to the roll unasked, and a person at a terminal is recorded as a program.
   - (e) *An actor that is not on the roll yet (cross-read C21). Holds up step 5.* From step 5 the
     opening of a grouped edit may name its actor by a kind and a name instead, for any kind but a
     person. The door takes the first entry on the roll with exactly that kind and name. If there
     is none, the actor is entered **only if the closing keeps something**: Record judges the
     roll's record and the change's record together, then writes the one and, straight after it,
     the other. So a script's first run that fails, its first trial, and one that changes nothing
     leave no trace on the roll, as the host brief's Run 5, and Tri 3 here, both ask. In the
     answer, the line `record` gives the change record; `enters` gives the actor entered before it,
     with that record's number (the host brief's Gan 2). Reason: a person is picked by entry, since
     two may share a name; a script is the same maker under the same name. Cost: two records for a
     first run, of which undo takes back the second only; and one thing more asked of Record, which
     takes it (its Rol 6). Other choice: a script is entered by a request of its own before its
     first run. Cost: that record stands after a run that failed.
10. **How a refusal is shown (gap 11; R10).** Two parts.
    - (a) *Its form. **Ruled 2026-12-10** (the sheet, questions 5 and 6; cross-read C3, C8):* "A
      refusal carries the part, the fixed name, what is in the way, and one sentence made by the
      owning part. The owner writes the words." The part, the name and the thing or limit in the way
      stay as fields a script can act on, beside the sentence. A branch that no input can reach
      returns `working_fault` **in every part**, so a caller tells a fault in Numbers from one in
      Record by the part alone, without reading a sentence. *Proposed:* the door passes a lower
      part's refusal on whole, and adds only a member's number (Ref 3, Ref 4). Reason: the older
      system wrote 234 refusals by hand at its routes, and one cause had five sentences in the newer
      engine (L90).
    - (b) *What a way in may add.* Every way in shows all four things unchanged. Around them it may
      show only what the same answer holds: a head such as "Refused:", the member's number, the
      state, and the words "Nothing changed", which every refusal makes true. It never swaps in a
      sentence of its own and never shows the name alone. Other choice: a head and nothing else.
      Cost: the state and the member's number must be asked for again.
11. **Reading (gap 12).** Three parts.
    - (a) *A read lends the session's whole document, as Document's own types,* to be looked at and
      not changed, with the name of its state. Reason: the newer engine lent its project only for
      reading and had no stale-copy fault; the older window kept a copy of its own, and sixteen
      faults came from that copy falling behind (L97 to L99). Cost: a change to Document's types
      reaches every caller; the map shows it (M4). Other choice: the door's own reading types. Cost:
      a second statement of the document.
    - (b) *No pushed notice at step 4.* A caller learns of a change from the answer to its own
      request, or by reading again. Other choice: the door tells every session. Cost: a thing with
      no user while a document has one session for change.
    - (c) *A working state has a name no state has:* the state the grouped edit was opened at, the
      grouped edit, and the count of members done so far. Reason: the older window's key for a held
      page needed a part for "which what-if layout is active" (L98). Other choice: the bare name.
      Cost: a cache that keys on it shows a trial's page for the real document.
12. **One program, and the hand-off at the start (gaps 7 and 8).** The program makes the door, hands
    it to the tool with the arguments, and exits with the tool's result. From step 5 the door's
    maker takes one value, the starting parts, with a named field for each part handed in: the
    script host at step 5, the package installer at step 6, an engine at step 8. At step 4 there is
    nothing to hand in, so none of this is built. Reason: an outside item may not name an engine,
    and the standard forbids code "for later". Cost: step 5 changes the door's maker, the program
    and every test that makes a door, and no caller. Other choice: build the host's side now, proved
    by a test double. Cost: a request with no real user for one step.
13. **An outside program's way in (gap 9; cross-read T4).** Until step 15 the one channel Verity
    offers and proves from outside is the command-line tool. Its commands, options, written forms,
    fixed lines, exit results and names are published from the first release to a user; until then a
    change needs only his word. Reason: G6 rules out a server, and X13 says "through the
    command-line tool". Cost: every spelling freezes at that release. Other choice: a channel
    between two programs, at step 4. Cost: a second way in to build and prove. Record's decision 20
    (records another program adds) stands beside this: such a record is read if it joins, is made by
    the rules, fits and breaks nothing, since Verity cannot tell it from its own.
14. **What the command-line tool can do at step 4 (gap 13).** Eight parts.
    - (a) *Every kind of request can be reached,* and a test fails on one that cannot. Reason: the
      older system had changes no way in could reach (P8-230, P8-500, P8-564). Other choice: a dozen
      named commands. Cost: the rest is reached only from tests.
    - (b) *One run is one session;* none is left open. Other choice: a run that stays. Cost: the
      channel that decision 13 puts off.
    - (c) *The state is said, never assumed:* `--at` takes a state's name, or the one word `opened`,
      "whatever state this run opens, unread". Reason: a silent default is a careless overwrite.
      Other choice: a full name always. Cost: a person copies some 70 characters for each change.
    - (d) *A file of written requests is one grouped edit,* and holds changes only. Other choice:
      each line alone. Cost: a refused line leaves the earlier ones standing (L96).
    - (e) *A change, an undo, a redo or a file can be asked as a trial,* by one option. Other
      choice: none. Cost: no preview from the command line at step 5.
    - (f) *Two forms of printing:* words for a person, not published, and fixed lines for a program,
      published. Other choice: one form. Cost: a program reads sentences, or a person reads names.
    - (g) *No outside code* (H14). Other choice: an outside reader of arguments, by ruling.
    - (h) *One request is one argument,* so the same characters serve a command line, a file and a
      script. Other choice: an argument to a field. Cost: the shell strips a text's quotation marks.
15. **The exit results (gap 13).** Five numbers, in Cli 16: 0 answered; 1 refused; 2 not asked; 3 a
    file could not be read, made or written; 4 the word to go on is owed. Where two hold, the first
    met in the order of Cli 2 decides. Reason: a program driving the tool (X13) must tell these
    apart; the old program's exits 1, 3 and 6 each meant two things (L100). Cost: five published
    numbers. Other choice: 0 and 1. Cost: the caller must read words.
16. **R9's one question when there is no window (gap 13).** Both parts follow Record's decision 10
    (a damaged file), not ruled: opening writes nothing, and Record adds nothing to a save with a
    new finding until its caller says "go on".
    - (a) *The word is a request of its own.* The tool never waits for a key. A run that only reads
      is answered and prints what Record found. A run that would add is refused by Record and exits
      4. The author answers by one more run, `go-on`. Cost: two runs to go on after damage. Other
      choice: an option on any run. Cost: a trial or a read with that option writes to the save.
    - (b) *The door never gives the word unasked, and at step 4 the tool does not either.* Record's
      decision 10(d) leaves this to the door. A way in may; step 10's brief says whether the window
      does after a crash's unfinished last write. Cost: after a crash, one run more. Other choice:
      the door gives it then. Cost: a trial run could write to the save.
17. **The project map is a command of the tool (gap 12; M7),** written on request to a file the
    caller names. The gate's map tool does not run it: M2 to M5 cover the three code maps. Cost:
    nothing in the gate shows a project's shape but the cases of Cli 25. Other choice: the map tool
    runs the tool. Cost: the program is built before every gate starts.
18. **The XHTML writer's crate and its rule (gap 14).** It is the XHTML exporter's own crate, begun
    at step 4 and extended at step 13. Its rule: "The writer takes meaning only from what is stored
    as meaning, never from how a thing looks, and it reports whatever it leaves out." It is handed
    one read, changes nothing and makes no record. Reason: a proof thrown away at step 13 stops
    running. Other choice: a throwaway inside the tool. Cost: that.
19. **What the writer carries at step 4, and how (gap 14; E2, D9 to D11).** Four parts.
    - (a) *Headings.* A title is `h1`; levels 1 to 5 are `h2` to `h6`; level 6 is a `div` with
      `role="heading"` and `aria-level="7"`. Other choice: levels 1 to 6 as `h1` to `h6`. Cost: a
      title and a first heading read alike.
    - (b) *One file for the project,* every docket a `section`, in the stored order of dockets.
      Other choice: one file to a docket. Cost: a reference between dockets becomes a link between
      files.
    - (c) *Left out at step 4, and reported:* the rows of Xht 16, which say what each would need.
    - (d) *A footnote's number is Document's answer. **Ruled 2026-12-10** (the sheet, question 10;
      cross-read C18, T25):* Document answers it "from step 2, counted through a docket in reading
      order and never stored. The page and the XHTML then cannot count differently." The writer asks
      and has no rule of its own (Xht 15).
20. **The writer's proof, and no outside code (gap 14; H14, X7).** Two parts.
    - (a) *The proof is six checks* (section 7). Cost: a small reader of our own in the tests. Other
      choice: the first three alone. Cost: they pass a writer that puts each meaning in the wrong
      element.
    - (b) *No outside code.* Other choice: an outside checker of XHTML in the tests, by ruling.
21. **Limits that are choices.** Each is one named number in one place, can be widened later without
    stranding a document, and is tested with a small one handed in. Each row may be ruled alone.

    | | Thing | Limit | Where the number comes from |
    |---|---|---|---|
    | (a) | One written request | 1 to 67,108,864 bytes | Worked below |
    | (b) | A file of written requests | 1 to 1,000,000 requests | A choice |
    | (c) | A file of written requests | 1 to 1,073,741,824 bytes | Record's limit for one record |
    | (d) | Members of a grouped edit | None of the door's own | Record's limits (Ged 10) |

    For (a): 67,108,864 is 2^26. One piece of extension data, 16,777,216 bytes, is 33,554,432
    characters in hexadecimal (Cli 5). A source's 65,536 part names of 200 Unicode scalar values, at
    four bytes each, are 52,428,800 bytes, and 52,625,408 with their quotation marks and spaces.
    2^25 is 33,554,432, which holds neither with the rest of its request, so 2^26 is the first power
    of two that holds either. These are the limits of Document's decision 23; when the table of
    decision 28(a) is written, any change that could carry more raises this limit first. A request
    too long for a command line comes in a file.
22. **A pointer, not a decision: guide wording that would follow.** The words under "Words"; G2 (1);
    a rule for a trial run in section 8 (5); R7 (6); R2 and section 2's "actor" (9); R10 (10);
    section 9's table and notes (12, 13, 24); O11 (13); M2 and M7 (17); E2 and a rule for the writer
    (18). The lead drafts these when he rules.
23. **Accepting what a trial run showed (V6, guide C5, O7; cross-read C22, T19). Holds up steps 5
    and 15, not step 4.** Recommended: the door holds nothing between the two. The caller asks for
    the same members again, for real, naming the trial's state: Tri 4 promises the answer that was
    shown, and Sta 2 refuses if the document has moved. Where a script made the members, the
    trial's answer is a preview that lists them, and the host brief's decision 10 writes it to a
    file. **From step 5, accepting a preview is one kind of request in the door,** which carries
    the whole preview: the door has Record work its fingerprint, and runs its members as one
    grouped edit with its actor, its given items and its things read, as the preview holds them.
    The script is not run again. Reason: the tool at step 5 and the window at step 10 both accept
    previews, and G2 says they do it alike; what is checked is then checked in one place. Cost: the
    door learns the form of a preview. Other choices: the tool runs the members as a file; cost:
    the window writes the same checks again. Or the door keeps a held grouped edit; cost: something
    new to keep between two runs. At step 4 a person who tried a file simply runs it.
24. **What a caller may use of the parts below the door (gap 12).** Three parts.
    - (a) *Numbers and Document.* Recommended wording for section 9: "A plain type is a public type
      of Numbers or Document, with every operation on it that changes no document the door holds.
      Any part may use these." Other choice: the door restates each question as a kind of request.
      Cost: every question stated twice in the typed door.
    - (b) *Record.* No caller uses Record. The name of a state, an entry of the list of undo steps,
      an entry of the roll, a finding and a refusal are handed over as plain values of the door's
      own. Reason: H8 then shows that nothing but the door can open a save. Cost: five small things
      stated twice. Other choice: Record's plain types too. Cost: only a scan of every call could
      show that.
    - (c) *The tool runs other outside items.* Recommended wording: "The command-line tool may also
      use the outside items it runs": the XHTML writer at step 4, the package installer at step 6.
      Other choice: the program hands each over. Cost: logic in the program, which has none.
25. **How a line of a file names what an earlier line made.** In a file, where an identity is
    wanted, a line may write `made:L:N`: the Nth thing made by request L, both counted from 1.
    Document fixes the order of what one change makes (its Idn 8). Reason: no change takes an
    identity from its caller, and a file is written whole before any line runs; a guessed identity
    is an old fault (P8-195). Other choice: a trial first, and the identities written in by hand.
    Cost: the file must already be whole to be tried.
26. **The door's own causes, and how the list grows (R10; cross-read C15).** At step 4 the door
    refuses for six causes of its own (4.9). Every other refusal a caller meets is another part's,
    under that part and name. **Both lists grow by ruling with each later part:** a later brief that
    needs a new cause of the door's states it in its own section on the door (decision 33), and the
    published line `part` takes the name of any part. Reason: four later briefs already bring causes
    and parts. Cost: a program that reads the fixed lines must expect a name it does not know, and
    the published description says so from the first. Other choice: closed for good. Cost: a later
    cause is passed off as another.
27. **Which part works a change that is kept (with Record's decision on it; cross-read T3).** One
    question for both briefs, and both recommend the same: Record holds the document and puts each
    change to Document itself (Record's Gen 2 and Add 2). The door works a member, to answer it, on
    a document it keeps beside the real one; at the closing it hands Record the members in order,
    and Record works them again and adds one record. Reason: one part alone alters the document that
    is kept. Cost: each member is worked twice, and the two must agree, which Ged 12 checks. Other
    choice: the door works every change and Record checks that the writes fit. Cost: Record must run
    Document's whole check after each change.
28. **The published face of the tool.** Fixed here, in 4.11 and 4.13, once he rules: the commands,
    options, values, lines, causes and exits. Two tables come later, and he sees both before the
    build: (a) the written name of each kind of change and of each of its fields, which the door's
    planner takes from Document's ruled plan by the rule of Cli 3; (b) the form that prints one
    thing in full, which follows the table of every kind of thing that Document's Gen 12 has its
    planner write. Other choice: fix the names of changes here. Cost: this brief would name
    Document's changes before Document's plan does.
29. **What a request says it was worked from (R2, R4; with Record's decision 8(d) and the host
    brief's decision 7; cross-read T8, C26).** A request that adds a record may carry a list of
    things, by identity, that the caller worked from; the door passes it to Record unchanged. **A
    listing is not a reading:** a written read that gives only identities, kinds and counts names
    nothing as worked from, and one that gives a thing's values, or an answer worked out from them,
    names those things (Wfm 4). Reason: the host brief names everything a run read; if a list
    counted, one script that lists the document would block every earlier undo out of turn. Cost: a
    caller that leaves its list out weakens R4 for its own records. Other choice: the door counts
    all that a session read. Cost: a read lends the whole document, so every undo out of turn would
    be refused.
30. **The time in a record (with Record's decision 13; cross-read T7).** The door reads no clock. A
    request that adds a record carries the time, in whole seconds, or none. The tool reads the
    machine's clock once, as a run starts, unless the run gives `--time` or `--no-time`. Reason: the
    same request then gives the same record (decision 1), and a test states the time it expects (X5,
    X12). Cost: like the actor, a time is a claim. Other choice: the door reads the clock. Cost: a
    core part that differs from run to run.
31. **Sessions and documents at step 4.** One door serves any number of documents, each in a session
    of its own. A save file has at most one session open for change (Record's decision 22, the
    lock); sessions for reading are not limited. Cost: until steps 10 and 17 the window and a script
    cannot both change one open project. Other choice: one door, one document. Cost: a test cannot
    hold two side by side.
32. **An asset's bytes can be read out (cross-read C35, N32).** Recommended: a kind of request, from
    step 4: it names a fingerprint and is lent the bytes, which Record has checked (its Ast 2).
    Reason: without it nobody can hand placement work a font, since a caller may not use Record and
    placement work may not either; and taking bytes in, which step 4 builds, cannot be proved by its
    way out (X9). From step 9 the door itself reads the bytes of each font that a question needs and
    hands them to placement work; no caller carries them. Cost: one command of the tool. Other
    choice: from step 9. Cost: step 8's trial builds its fonts by hand, and nothing at step 4 shows
    that what was taken in can be had again.
33. **Who states the door's later requests (cross-read C39).** The sheet leaves this open.
    Recommended: each later part's brief carries a section, ruled with it, that states what the door
    gains at that step in this brief's terms: the kind of request, its outcomes, its written form,
    its fixed lines and any new cause. Table 4.14 here names each, and its owner, so that none has
    two owners or none. **Outer boxes and baking: the shape work brief, step 7. Placings, and the
    kept answers that the door holds for a session: the placement work brief, step 9.** Reason: the
    part that gives an answer knows what it holds; the form is the door's. Cost: this brief is
    complete for step 4 only. Other choice: this brief is redrafted at each step. Cost: four more
    drafts of one text.

### 1.1 The rulings on one page

"Follows" means the item is not a choice of its own. A letter is a part that can be ruled alone.

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | Is G2 ruled, with two checks? | Yes | H8 alone checks it |
| 2a | What is a request? | One typed value, in the door | Each way in has its own |
| 2b | Whose are the written form and lines? | **Ruled:** the door's | None |
| 2b | How is the written form made? | One table; one pair to a kind | A macro, or outside code |
| 2c | Has a read a written form? | Yes, a closed list | Changes alone |
| 3 | Must a request name its state? | Yes, if it adds a record | It may; or none does |
| 4 | A request that changes nothing? | "Nothing to do"; no record | Refuse it |
| 5 | What does a trial promise? | The real answer; keeps nothing | Cheaper code that foretells |
| 6 | A refused member of a grouped edit? | Ends it; nothing is kept | The rest may still be kept |
| 7, 8 | Undo, opening, copies, the roll through the door? | Yes | Follows from 1 |
| 9a | When is the actor stated? | Once, as a session starts | With every request |
| 9b | How is it named? | By its entry on the roll | By kind and name |
| 9c | May a grouped edit name another? | Yes | No |
| 9d | The tool's actor with no option? | None: it may only read | A program, "command-line tool" |
| 9e | A script not yet on the roll? | Entered if its run keeps something | Before its first run |
| 10a | A refusal's form; `working_fault`? | **Ruled:** four things; in every part | None |
| 10b | What may a way in add? | Head, member, state, "Nothing changed" | A head only |
| 11a | What does a read lend? | The document, as Document's types | Types of the door's own |
| 11b | A pushed notice of a change? | Not at step 4 | The door tells every session |
| 11c | A working state's name? | Its own, of three things | The opening state's name |
| 12 | The hand-off at the start? | Built from step 5 | Built now, with a test double |
| 13 | An outside program's way in? | The command-line tool alone | A channel between programs |
| 14a | What can the tool reach? | Every kind of request | A dozen named commands |
| 14b | One run? | One session | A run that stays open |
| 14c | The state in a run? | Said: a name, or `opened` | A name always |
| 14d | A file of requests? | One grouped edit | Each line its own request |
| 14e | Trial runs in the tool? | By one option | None |
| 14f | What it prints? | Words, and fixed lines | One form |
| 14g | Outside code in the tool? | None | An outside reader, by ruling |
| 14h | A request on the command line? | One argument | An argument to a field |
| 15 | The exit results? | Five: 0 to 4 | 0 and 1 only |
| 16a | R9's question with no window? | A request of its own, `go-on` | An option on any run |
| 16b | Who gives the word unasked? | Never the door; not the tool | The door, after a crash |
| 17 | The project map? | A command of the tool | The gate's map tool runs it |
| 18 | The writer's crate? | The exporter's own, begun now | A throwaway in the tool |
| 19a | Headings? | Title `h1`; levels from `h2` | Levels 1 to 6 as `h1` to `h6` |
| 19b | How many files? | One for the project | One to a docket |
| 19c | Left out at step 4? | The rows of Xht 16 | Carry a row now |
| 19d | A footnote's number? | **Ruled:** Document's answer | None |
| 20a | The writer's proof? | Six checks | Three |
| 20b | Outside code in its tests? | None | An outside checker, by ruling |
| 21a-d | Limits | The table in 21 | Other numbers |
| 23 | Accepting a preview (step 5)? | A request; nothing is held | The tool runs the members |
| 24a | What is a "plain type"? | Types and questions; no change | The door restates each question |
| 24b | May a caller use Record? | No; five values of the door's | Record's plain types too |
| 24c | May the tool run the writer? | Yes | The program hands it over |
| 25 | Naming what an earlier line made? | `made:L:N` | A trial first, by hand |
| 26 | The door's own causes? | Six at step 4; grows by ruling | Closed for good |
| 27 | Which part works a kept change? | Record | The door; Record checks fit |
| 28 | Where are the tool's spellings ruled? | Here, and two tables later | All of them here |
| 29 | What was it worked from? | The caller says; a listing is none | All the session read |
| 30 | The time in a record? | Handed in; the door reads no clock | The door reads the clock |
| 31 | Sessions on a document? | One for change | One door, one document |
| 32 | May an asset's bytes be read out? | Yes, from step 4 | From step 9 |
| 33 | Who states the door's later requests? | Each later part's brief | This brief, redrafted |

- **Only he can answer these,** because each decides what an author or an outside program meets: 9,
  13, 14c, 14h, 16, 19, 23 and 31. The sentence of every refusal is his too.
- **Ruled with another brief, once for both:** 27, 29 and 30 with Record (and 29 with the host
  brief's decision 7); 9b with Record's decision 12; 13 with its decision 20; 16 with its decision
  10; 9e and 23 with the host brief's decisions 11(b) and 10.
- **Rule these first:** 1 before 7, 8, 11 and 24; 27 before 5 and 6; 3 before 14c; 33 before 26.
- **Defaults he can let stand:** 2b, 11b, 14b, 14e to 14g, 15, 17, 20, 21, 25, 26, 28 and 32.

## 2. Where this brief leans on other briefs

**On the Numbers brief: ruled.** G1 and N3: a double reaches a record only through one named
rounding, so no request carries a double (Req 7). Numbers' Gen 4 and open point C16: its refusals
are returned values with short fixed names, `working_fault` among them; they are passed on under
the part `numbers`. Its decision 4: a loss is an exact fraction of one step, or a mark (Ltr 4 and
Cli 23 here). N1: a length is a whole number of units (Cli 5). Nothing the sheet asks of Numbers
later changes the door at step 4.

**On the sheet: ruled 2026-12-10.** Questions 5, 6, 7 and 10 are decisions 10(a), 2(b) and 19(d).
Question 3: the fingerprint is Record's operation, worked by Verity's own code; the door makes none
and compares none of its own, and asks Record wherever it needs one (an asset at step 4, a preview
at step 5). Question 2: the counter is a field of Record's snapshot and never an own value of the
project's entry, so no written thing and no line `wrote` shows it. Questions 1, 4, 8, 9, 11 and 12
change nothing here: the door places nothing, rounds nothing and draws nothing.

**On the Document brief.** The earlier shared rulings and Document 38 and 39 are settled.

| Document's, by subject | What here leans on it | If he rules the other way |
|---|---|---|
| Decision 1: a lasting identity | Req 5, Rea 7, Cli 5, Xht 8 | Every written identity follows |
| Decision 38, Gen 4: a change hands back earlier and new values | Req 5, Chg 2 | Ruled 2026-12-11 |
| Decision 35: one fixed name for one cause | Ref 1 to Ref 3 | Ref 1 follows |
| Gen 1 to Gen 3: a refusal alters nothing | Req 6, Ged 4 | The door needs checks of its own |
| Gen 11, Idn 8: a fixed order of making | Tri 4, Cli 22 | A trial cannot promise identities |
| Gen 13: the one before is kept cheaply | Decision 5, Ged 3 | The counts of section 7 are cut |
| Decisions 16, 18, 34, 42: lists; reading order | 4.12 | Xht 11 and Xht 16 are redrawn |
| Gen 10: the order of dockets is stored | Xht 10 | Xht 10 is redrafted |
| Decision 17, Fmt 4: language is a format | Xht 12 | Language needs its own rule |
| Decisions 19, 30, 47, Val 13: values, and showing one | Xht 17, Wfm 3 | Door uses Document's spelling (47, ruled 2026-12-11) |
| Decision 31: a new project's starting values come from the caller | `new` | Fewer fields |
| Decision 23: the limits | Decision 21(a) | The number follows |
| Decision 39: check the whole state and return every broken relationship | Wfm 3, Ref 3 and Cli 23 | Validation behavior ruled 2026-12-11. The individual names and CLI spelling remain proposals. |
| Decisions 21 and 44: a footnote's number, **ruled** | Xht 15, Wfm 3 | Ruled |

**Five things the door needs of Document.**

1. A change that takes a document and hands back the changed one, its writes and what it read; or
   nothing to do; or a refusal with its fixed name, one thing as a field, and one sentence made in
   Document (ruled: the sheet, question 6).
2. The questions of Rea 5, asked of a document that was lent, a footnote's number among them, each
   with the things it read to answer (its Gen 16).
3. One spelling of a thing as its identity, kind, own values and lists (its Gen 12).
4. A list of every kind of change that a test can walk, with one example of each. Its Gen 15 and
   4.16, new in its draft 4, offer it (cross-read N2).
5. One count of its published names for refused changes, agreeing between its decision 35 and its
   4.14; the walk of Ref 7 needs the one.

**On the Record brief (not ruled, but for what the sheet rules).**

| Record's, by subject | What here leans on it | If he rules the other way |
|---|---|---|
| Decision 1: a record holds writes | Und 6 | As Document's 38 |
| Decision 2: a grouped edit is one record | Ged 5, 21(c) | Ged 5 reads "under one group mark" |
| Decision 3: on the disk before it is answered | Decision 8, Cli 2 | Saving is a request again |
| Decision 4: bursts of typing | Not used at step 4 | Nothing |
| Decision 5, Gen 9: a due snapshot follows the record that made it due | Sta 4, Sta 8 | Nothing |
| Decision 8, Und 2, Und 3: undo and redo, by number, with causes | Und 1 to Und 6 | Und 2 follows |
| Decision 10, Dmg 1: opening writes nothing; one word | Ses 6, 16, exit 4 | 16 is redrafted |
| Decision 11, Cop 2: a clean copy is a new project | Req 2, `--project` | `--project` goes there |
| Decision 12, Rol 1 to Rol 3: the roll, six kinds of actor on it | 9(b), Ses 3 | As 9(b) says |
| Decision 13: a time handed in, or none | Decision 30 | As 30 says |
| Decision 14: items given, saved and handed back to be shown | From step 5 (4.14) | Step 5's section |
| Decision 20: records another program adds | Decision 13 | Nothing |
| Decision 22, Opn 1: the system's own lock | Ses 2, 31 | A killed run strands a save |
| Decision 25: the form of a refusal | Decision 10(a), **ruled** | Ruled |
| Rec 10: a state's name: number, seal, count of typing changes | Sta 1, Cli 5 | Cli 5 follows |
| Gen 2, Add 2: Record holds the document and works each change | Decision 27 | Its other choice |

**What the door needs of Record.** Its draft 3 takes all seventeen, at the statements named.

1. To make a save file for a new project, whole or not at all.
2. To open one, for change or for reading, writing nothing, and hand back the document, the roll and
   the findings (Opn 1).
3. To lend the document it holds, as Document's own type.
4. The present state's name, and whether two names are equal (Rec 10).
5. To add one change, or the members of a grouped edit in order, with the actor, the time and the
   names worked from (Add 1 to Add 6); and the same as a judgement that adds nothing (Gen 10).
6. To undo and to redo a named change record, and each as a judgement (Und 2, Und 3, Gen 10).
7. The list of change records (Lst 1).
8. To add an actor to the roll, and to change an actor's name (Rol 2).
9. To take the word to go on (Dmg 1).
10. To take in an asset's bytes and answer their fingerprint and count (Ast 1), and to read them out
    by fingerprint, checked (Ast 2).
11. A full copy and a clean copy, each under a new name (Cop 1, Cop 2), and to close.
12. For every refusal and finding: its fixed name, what is in the way as fields, and one sentence
    made in Record (Gen 3; ruled, the sheet, question 6).
13. The order of judging of Req 6 (Add 4).
14. Which of its refusals are about a file: marked *(file)* in its 4.16, so that Cli 17 need not
    keep a list of its own (cross-read C14, N6).
15. A fixed name and a sentence for a read of an asset's bytes that are missing: its
    `asset_bytes_missing` (Ast 2; decision 32).
16. *From step 5:* an adding whose actor is a kind and a name not on the roll, judged and written
    as decision 9(e) says (Rol 6); and the fingerprint of any bytes handed in, for a preview (Sea
    4).
17. *From step 6:* to read and write a row of parts that is not a save, and to open the save held
    inside one, for reading (Rop 1 to Rop 5; cross-read N18); and the latest record in force that
    wrote one thing or one of its lists (its Lst 2), in which a piece of extension data counts as
    its thing's own values (cross-read C28).

**What a rounding lost (cross-read C19, N26).** No record keeps it: that is the Record brief's
answer, proposed and not ruled (its decision 14c). The door's own part is fixed here: the answer to
the request that rounded lists each loss, in lines `lost` (Cli 23), which is guide T5's "is
reported". Two written reads give them from step 4, and a baking from step 7.

**Open rulings that come first.** Section 24 of the guide sets none against step 4, but the door is
built on Record (rulings 3, 5, 6, 11 and 14) and on Document (ruling 7). The two briefs carry them.

## 3. What the four crates hold, and what they do not

**The door** (section 9; G2): sessions; requests and answers; the state check; grouped edits and
their working state; trial runs; passing undo, the roll, the copies, an asset's bytes and the word
to go on to Record; its own causes of refusal; **the written form of a request and the fixed lines
of an answer** (4.13; ruled, decision 2b); and, from step 5, the starting parts. It uses Numbers,
Document and Record at step 4, and no outside code. It computes nothing, rounds nothing, makes no
fingerprint and reads no clock.

**The command-line tool** (an outside item): reading its arguments; running one session; reading a
file of requests as lines; one module that prints, with the words for a person, help and colour; its
own causes; the exit results. It uses the door, the plain types of Numbers and Document, and the
XHTML writer (decision 24).

**The XHTML writer** (an outside item): turning one read of a document into characters, and its
report. It uses the plain types of Numbers and Document, asks Document's questions, and uses no
doubles at step 4. It is handed what it reads and does not ask the door itself.

**The program:** makes the door, starts the tool, and has no logic of its own.

**Not in these crates, and why:**

- What a document may hold, every check on a change, the writes a change hands back, formulas'
  answers: Document. Records, the journal, seals, undo's rules, the roll, the save file, what is
  found on opening and the word to go on: Record. The door adds no rule about a document's contents
  (Req 9).
- What the door takes in at steps 5 to 9 (scripts, packages, outer boxes, lines, placings): 4.14
  says what each is and which brief states it.
- The window, the selection, a drag before release, quick answers, bursts of typing: step 10.
- Importers (step 12), the other exporters (step 13), the reader's view (step 15), shared work (step
  17), the AI connector and signing (step 18).

## 4. The behaviour

Statements are numbered so a case can cite them. Earlier labels are kept for the same subjects, so
Cli 3 to Cli 5, Cli 22 and Cli 23 keep their labels though they are now the door's and stand in
4.13. Names of types and operations are the planner's. The names a caller or a program can see are
not: they are given here.

### 4.1 Every request (G2)

- **Req 1.** A caller asks the door by a request and always gets an answer. A request is made in a
  session, or it starts one. From step 5 a few kinds concern no document and are asked of the door
  itself, with no session; their answers name no state (4.14; cross-read C24). A caller reaches a
  document that can be changed in no other way.
- **Req 2.** At step 4 the kinds of request are these, and each has only the outcomes the table
  gives it. Later steps add the kinds of 4.14, by ruling. "All three" is done, nothing to do, or a
  refusal.

| Kind of request | Names a state | Outcomes |
|---|---|---|
| Make a project, which starts a session | No | Done; refusal |
| Open a save file, for change or for reading, which starts one | No | Done; refusal |
| Close the session | No | Done |
| Read the document | No | Done |
| Read the list of undo steps | No | Done |
| Read the roll | No | Done |
| A change, one kind for each change Document offers | Yes, or its grouped edit | All three |
| An undo; a redo | Yes | Done; refusal |
| Open a grouped edit | Yes | Done; refusal |
| Close a grouped edit | No | All three |
| Abandon a grouped edit | No | Done; nothing to do |
| Add an actor to the roll | Yes | Done; refusal |
| Rename an actor | Yes | All three |
| The word to go on | Yes | All three |
| Take in an asset's bytes | No | All three |
| Read an asset's bytes | No | Done; refusal |
| A full copy; a clean copy | No | Done; refusal |

  A read is done when it lends. Going on is nothing to do when no word is owed. An asset's bytes
  are nothing to do when the save already holds them; the answer gives their fingerprint and count
  either way. Renaming an actor to the name it has is nothing to do (Record's Rol 2). A written
  read (Wfm 3) is no kind of its own: it spells a read of this table, most often the read of the
  document with a question asked of what was lent. A later step may add a kind of read and the
  written read that spells it.

- **Req 3.** A request is one typed value, described once, in the door. The change inside it is
  Document's own, not a second statement of it (L88). The value is so made that a request which
  cannot be meant cannot be written: a change names a state and says whether it is for real or a
  trial, or it names a grouped edit and says neither (standard, section 4).
- **Req 4.** An answer has one of three outcomes: done, nothing to do, or a refusal (Ref 1). It
  always names a state (Sta 3), but for the kinds that have no session.
- **Req 5.** A done answer lists the identities made, in the order made, the identities removed and
  the things written, as the writes say (the Document brief's Gen 4), and, when it was for real, the
  number of the record added. A caller never has to guess an identity or read the whole document
  again to find it (L87; P8-195).
- **Req 6.** A request that would add a record is worked in this order, and all of it comes before
  anything is kept: (1) the door's own causes, in the order of the table in 4.9; (2) Document's
  change, with all its checks; (3) nothing to do, when no write is left; (4) Record's own judgement
  that the record can be made and added; (5) for real only, the write to the disk. A refusal at any
  of them leaves the document, the counter, the journal and the save file exactly as they were (R10;
  L89; P8-577, P8-578). For an undo, a redo and the roll, (2) and (3) are Record's own working. For
  a member of an open grouped edit only (1) and (2) are worked as it comes, and (3) to (5) at the
  closing (Ged 4).
- **Req 7.** No request, answer or refusal carries a double. The door computes no number and rounds
  nothing (G1, F1, H3; section 9, "None of its own").
- **Req 8.** Requests on one document are taken one at a time, each finished before the next is
  begun.
- **Req 9.** Every rule about what a document may hold is Document's or Record's, so every caller
  meets it. The door adds no rule about a document's contents, and no way in adds a check that
  another lacks. What one asker may touch is another matter, and is the door's: from step 6 it
  judges whose piece a package's script asks for, and whether a person last wrote what the script
  would write over (4.14). The older window refused what its server allowed, and asked a question
  the server never asked (L89; P8-349, P8-663).
- **Req 10.** A request that adds a record may carry a list of the things it was worked from, by
  identity, and carries a time in whole seconds, or none (decisions 29 and 30). The door hands both
  to Record unchanged. It adds no name of its own to the first, and it reads no clock.
- **Req 11.** One door serves any number of sessions, each on its own document (decision 31). A
  session is a thing its caller holds, and closing gives it up, so no request can be made in a
  session that has ended. That is held by how the door is built, not by a refusal.

### 4.2 Sessions and the actor (R2)

- **Ses 1.** A session starts by making a new project or by opening a save file, for change or for
  reading, and is bound to that one save file until it ends. It ends by closing. Making takes the
  project's starting values (the Document brief's decision 31), the project's identity, the first
  actor's kind and name, and a time or none. No request names a path for the session's own file
  after that; a copy names the new file it makes.
- **Ses 2.** A save file has at most one session open for change. Opening one that is open for
  change elsewhere, in this program or another, is refused by Record, and the door passes that on
  (L85). An opening for reading is not refused for that reason, and reads the file as it stood at
  the opening.
- **Ses 3.** A session states one actor, by its identity on the roll, or none (decision 9). Making a
  project states actor 1 by a kind and a name. The kinds, and what a name may be, are Record's. No
  request changes a session's actor.
- **Ses 4.** The door hands Record an actor with every request that adds a record: the session's, or
  for a grouped edit the one its opening named (Ged 1). It never makes one up. With none to hand
  over, the request is refused (`no_actor`). Adding an actor is the one exception: in a session with
  no actor, the record names the actor it adds. A clean copy adds no record to the session's file,
  but its new file opens with the session's actor as its first; with none it is refused the same
  way.
- **Ses 5.** An actor is what the caller said. Nothing at step 4 proves it (V8). An identity that is
  not on the roll is refused by Record when a record is first asked for, not when the session
  starts.
- **Ses 6.** The answer to opening carries what Record found: every finding by its fixed name, and
  whether a word is owed (decision 16). The document Record hands out is never one that Document's
  check finds broken, so the door runs no check of its own on opening. The newer engine had such a
  check and did not run it on opening (card E, L40); here it is Record's to run.
- **Ses 7.** Closing a session abandons a grouped edit left open (Ged 7), frees Record's lock, and
  writes nothing.

### 4.3 States (R4, R6, V6)

- **Sta 1.** A state is the document as it stands after one given record. A new project is written
  whole, so no state lies before its first record. Record gives each state its name, and two names
  are equal only when the journals up to them are equal. The door only asks whether two names are
  equal.
- **Sta 2.** A request of a kind that the table of Req 2 marks names the state it was made against.
  If that is not the document's present state, the request is refused as out of date; the refusal
  names both states; nothing changes. No request is ever brought up to date and applied anyway (L91;
  P8-586).
- **Sta 3.** Every answer names a state: the one the document is at when the answer is given. After
  a refusal, nothing to do, a read, a trial run or an abandoned grouped edit, that is the state from
  before. An answer given inside an open grouped edit names the working state instead (Rea 3).
- **Sta 4.** The state moves when a record is added, and never otherwise. A done change, a closed
  grouped edit, an undo, a redo, an added actor and a renamed one each add one record; from step 5,
  two where an actor is entered (decision 9e). In the same request Record may add a snapshot of its
  own straight after, or a snapshot after a repair on the word to go on; the answer names the state
  after everything the request added. A read, a trial run, a refusal, "nothing to do", an abandoned
  grouped edit, an asset's bytes, a copy, an opening and a closing move nothing.
- **Sta 5.** After an undo the state is a new one. It never takes back an earlier state's name, even
  where the document then equals an earlier one in all but the counter (R3).
- **Sta 6.** "Out of date" is one fixed name with one sentence, for every kind of request and every
  way in (L90).
- **Sta 7.** A member of an open grouped edit names the grouped edit, not a state (Ged 3).
- **Sta 8.** A state does not move unasked. Opening writes nothing, and a snapshot is added only
  with a record that a request added. So a caller that read a state and asks next is out of date
  only when some request was done between. This rests on the Record brief's decisions 5 and 10
  (section 2).

### 4.4 Reading (G2, M7)

- **Rea 1.** A read lends the session's document, whole, as Document's own types, to be looked at
  and not changed, together with the name of its state.
- **Rea 2.** While anything a read lent is still held, a request that changes the document cannot be
  made. That is held by how the door is built: such a request cannot be written, and nothing is
  refused or made to wait. A read never shows a change half made (L98).
- **Rea 3.** Inside an open grouped edit its opener's read lends the working state, and names it by
  three things: the state the grouped edit was opened at, the grouped edit, and the count of members
  done so far (decision 11c). That name equals no state's name.
- **Rea 4.** No public item of the door hands out a document that can be changed. A test scans for
  one (L86, L104).
- **Rea 5.** At step 4 the worked-out answers a caller can have are those Document works out from
  the stored document alone, asked of Document on what a read lent (decision 24a): a page's number,
  a formula's answer, the answer for a format at an item, what a pointer shows, a footnote's number
  (ruled, decision 19d), which notes have lost their target, and which references cite nothing. The
  door stores none and restates none. A page's number is a count in the stored order of pages and
  needs no placing. Outer boxes come at step 7 and settled lines at step 9.
- **Rea 6.** The door pushes no notice of a change at step 4. A caller learns of one from the answer
  to its own request (Req 5), or by reading again.
- **Rea 7.** Every request and answer names a thing by its identity, never by its place in a list
  (the Document brief's Gen 8; L99; P8-241).
- **Rea 8.** A session can read the list of undo steps, latest first: for each, the number of its
  record, its actor, its time, whether it is in force, and the names of what it wrote. An undo and a
  redo are records and not undo steps: they are not in the list, and what each did shows as whether
  its undo step is in force. The door hands each entry over as a plain value of its own (decision
  24b).
- **Rea 9.** A session can read the roll: each actor's identity, kind and name.
- **Rea 10.** A session can read the bytes of an asset by fingerprint (decision 32). They are lent
  as Record hands them over, checked against the fingerprint, and the door reads nothing in them.
  Bytes that are missing are a refusal of Record's, `asset_bytes_missing`, which names the
  fingerprint; the document is not harmed by it. A working state does not matter to it, so it can
  be asked inside a grouped edit.

### 4.5 Changing (R1, R2)

- **Chg 1.** A change request carries one of Document's changes, and either a state and whether it
  is asked for real or as a trial run, or the grouped edit it is a member of.
- **Chg 2.** A change done for real, outside a grouped edit, adds exactly one record and one undo
  step. The record names the actor and holds the change's writes, the earlier values among them (R2,
  T6). No single request makes two undo steps (L87).
- **Chg 3.** "Nothing to do" makes no record and no undo step and moves no state. The answer says
  "nothing to do", never "done" (L92; P8-199, P8-225).
- **Chg 4.** A refused change is Req 6: nothing moved. A caller whose request was refused, and who
  then names the state the refusal's answer gave, is not refused as out of date. The older system
  moves its count of revisions while it refuses (P8-594, still open).

### 4.6 Trial runs (C5, V6)

- **Tri 1.** A change, an undo, a redo and a whole grouped edit can each be asked as a trial run. No
  other kind can: a read has nothing to try, and the rest are left out at step 4 (section 8).
- **Tri 2.** A trial run goes through Req 6 as the real request does, by the same operation of
  Document and the same judgement of Record, and stops before the disk. No separate code foretells
  an answer (L93; P8-576).
- **Tri 3.** A trial run changes nothing. After it the document, the counter, the journal, the
  state's name, what undo and redo would take, and every byte of the save file are as before.
- **Tri 4.** A trial's answer equals, field for field, the answer the real request gives when it is
  asked next at the same state by the same actor: the outcome, the identities made and removed, the
  things written, and a refusal's part, name, what is in the way and sentence. Two fields differ:
  the one that says it was a trial, and the state named, which for a trial is the state from before;
  and a trial names no record added (X9). A failure of the disk is apart (Tri 6).
- **Tri 5.** A trial's answer names the state it was made on. It holds nothing back for later: the
  real request names its own state and is refused if the document has moved (L94). Tri 4 is a
  promise about the same request. A file of requests that was edited between the two runs is another
  request, and nothing is promised for it.
- **Tri 6.** A trial run does not foretell the disk. Its answer never says that anything was or
  would be saved.
- **Tri 7.** A trial of a grouped edit is opened as a trial. Each member is worked on the working
  state its predecessors left, and the opener can read that state. Closing answers as the real
  closing would and keeps nothing. The older trial judged each of several requests against the
  present state and called its second answer approximate (L93).
- **Tri 8.** An identity seen only in a trial's answer names nothing until the real request makes
  it. Tri 4 means the real request then makes the same one.

### 4.7 Grouped edits (R7, C9, V6)

- **Ged 1.** A grouped edit is opened by a request that names a state, says whether it is for real
  or a trial, and may name an actor on the roll other than the session's (decision 9c; for one not
  on the roll yet, 9e). The answer
  gives the grouped edit a name: a count, from 1, of the grouped edits opened in the session, never
  used twice. A document has at most one open. Opening a second is refused, and the first stays as
  it was (L95). Opening one with no actor to name is refused at the opening (`no_actor`).
- **Ged 2.** Its members are changes that name it. While one is open these are each refused, and the
  grouped edit stays as it was: an undo, a redo, a change that names a state, adding or renaming an
  actor, the word to go on, taking in an asset's bytes, and either copy (P8-136). A read is taken
  (Rea 3).
- **Ged 3.** The working state starts as the state the grouped edit was opened at. Each done member
  changes the working state and nothing else. The journal, the document's state and the save file do
  not move while it is open. A member's answer has one of the three outcomes and names the working
  state.
- **Ged 4.** The first refused member ends the grouped edit. Nothing of it is kept: the document,
  the counter, the journal, the state and the save file are as they were before it was opened. The
  answer is the member's own refusal, whole, with the member's number. A member is judged by
  Document as it comes; Record judges at the closing only, so a refusal of Record's names no member.
- **Ged 5.** Closing keeps every done member as one undo step, which names the actor of Ged 1. Under
  the Record brief's decision 2 that is one record. The one answer lists the identities made and
  removed and the things written by all members, and counts the members done and those with nothing
  to do. One undo takes all of it back (R7).
- **Ged 6.** Closing is "nothing to do", and makes no record, when no member was done, and when the
  members that were done leave no write between them (decision 4).
- **Ged 7.** A grouped edit is abandoned by request or by its session ending. Abandoning keeps
  nothing, and its answer names the unchanged state. Abandoning one that is not open is "nothing to
  do", and is never refused. From step 5 a script's failure abandons the grouped edit it ran in
  (C9).
- **Ged 8.** If Record refuses the closing, nothing is kept, as in Ged 4, and the answer is Record's
  refusal.
- **Ged 9.** After a grouped edit is ended or abandoned the counter is where it was at the opening.
  Identities its members made name nothing (Tri 8).
- **Ged 10.** The door sets no limit on the members of a grouped edit. Whatever numbers a record in
  Record refuses at its limit and never wraps. The older count of groups was 32 bits, and opening a
  group added to it with no check (L95; P8-767, still open).
- **Ged 11.** A grouped edit holds changes of any kinds, in any order, and a member may use an
  identity an earlier member made.
- **Ged 12.** What a closing keeps is what its members' answers said. The identities made and
  removed and the things written, as the closing's answer lists them, are those of the members'
  answers joined in order. Should Record's working of the members ever differ from the door's, the
  closing is refused as a working fault and nothing is kept (decision 27).
- **Ged 13.** A member, or a closing, that names a grouped edit which is not open is refused
  (`no_such_grouped_edit`): one that was ended by a refusal, closed, abandoned or never opened. It
  is never taken as a change that names a state. So a caller that missed a refusal keeps nothing of
  what it sends after it (decision 6).

### 4.8 Undo and redo (R3, R4)

- **Und 1.** An undo and a redo are requests to the door, which passes them to Record. The door adds
  the state check (Sta 2), the actor (Ses 4) and Ged 2.
- **Und 2.** An undo names the undo step it takes back, by its record's number. A redo names the
  undo step it brings back, by the same number. Which may be named, and how far back, is Record's
  (R4; its decision 8).
- **Und 3.** A refused undo is Record's refusal, passed on whole. Under R4 it names the later change
  in the way.
- **Und 4.** An undo or a redo asked as a trial run answers what the real one would (Tri 4).
- **Und 5.** A grouped edit is undone as one undo step, and redone as one.
- **Und 6.** An undo or a redo is done or refused. It is never "nothing to do": an undo step holds
  at least one write (decision 4), and a write taken back always alters what is stored. This rests
  on Record's decision 1. The older system once wrote an empty record for an undo whose
  reverse did nothing, and the save never opened again (P8-580).

### 4.9 Refusals (R10)

- **Ref 1.** A refusal is a value with four things (ruled, decision 10a; the list of what may be in
  the way is proposed): the part that owns the cause; a short fixed name; what is in the way; and
  one sentence. The part, the name and what is in the way are fields, so a script acts on them and
  never reads the sentence. At step 4 the part is Numbers, Document, Record or the door; each later
  part joins the list as it is built (decision 26). What is in the way is nothing, or one or more of
  these, in the order its owner gives: a thing, by identity; an actor, by identity on the roll; a
  record, by number; a fingerprint; the two states; two numbers, the one found and the one known (as
  Record's `newer_form` and `newer_layout` carry); a grouped edit, by name; a limit, by name;
  another part's fixed name, where one refusal rests on another's finding (as Record's
  `would_leave_broken` does); or the operating system's own words (as Record's `disk_refused` hands
  on). A member's refusal holds the member's number beside it.
- **Ref 2.** The sentence for a fixed name is made in one place, by the part that owns the cause.
  One name has one sentence. Each sentence is on one line of the source (standard, section 6).
- **Ref 3.** The door passes a lower part's refusal on whole, under that part and that name. It
  never gives two causes one name and never renames one. Where Record refuses because Document
  refused a change, the caller is given Document's refusal, so Record's `change_refused` is never
  shown.
  Where the whole-state check failed, carry every Document finding in its order, including
  each identity it names. During opening, keep each list with its candidate's Record finding.
  A later successful recovery must still show why an earlier candidate failed.
- **Ref 4.** The door adds one thing only: a member's number (Ged 4).
- **Ref 5.** Every way in shows the part, the fixed name, what is in the way and the sentence,
  unchanged. Around them it may show only what decision 10(b) lists. It never swaps in a sentence of
  its own, and never shows the name alone. Of 48 places where the older window showed a refusal, 29
  had a sentence of their own to fall back on (L100).
- **Ref 6.** What a way in turns away before asking the door is not a refusal of the door. It has
  its own name, says the door was not asked, and never borrows a refusal's name (Wfm 2, Cli 20).
- **Ref 7.** Within one part, one cause has one name and one name has one cause; each part's brief
  holds that for its own list. Across parts a name is told apart by its part, so a caller always
  compares the two together. `working_fault` is in every part (ruled, decision 10a), and
  `name_not_allowed`, `does_not_fit` and others are in more than one (cross-read C12).
- **Ref 8.** No refusal gives a source file, a line number or a debug form of a value as its cause
  (L90).
- **Ref 9.** The answer that carries a refusal names the unchanged state (Sta 3), which is how a
  caller knows nothing moved.
- **Ref 10.** A branch of the door that no request can reach returns `working_fault` under the part
  `door`; one of Record's comes through as `working_fault` under `record`, and so for each part. No
  case reaches the door's own through its public face; a planted fault shows that it is returned,
  and not a made-up answer.

The door's own causes, each one fixed name: where two hold, the one higher in the table is named.
The names are published (standard, section 9), and later steps add to them by ruling (4.14).

| Fixed name | Cause | Met in | In the way |
|---|---|---|---|
| `grouped_edit_open` | One is already open | Opening a grouped edit | That grouped edit |
| `grouped_edit_in_the_way` | Barred while one is open | The kinds of Ged 2 | That grouped edit |
| `no_such_grouped_edit` | The one named is not open | A member; a closing | The name given |
| `no_actor` | A record is asked for, and no actor | Ses 4, Ged 1 | Nothing |
| `out_of_date` | The state named is not the present one | Kinds naming a state | The two states |
| `working_fault` | A branch no request can reach | Ref 10, Ged 12 | Nothing |

The sentences, proposed until he writes them: "A grouped edit is already open." "This cannot be
asked while a grouped edit is open." "No grouped edit of that name is open." "This session named no
actor, so it can add no record." "The document has changed since this request was made." "Verity
reached a point it should never reach."

### 4.10 The start (section 9)

- **Beg 1.** The program makes the door once, when it starts. Nothing else in a running Verity makes
  one. A part's own tests make their own.
- **Beg 2.** From step 5 the door's maker takes one value, the starting parts, with a named field
  for each part handed in, written out at the call (standard, section 5). At step 4 it takes nothing
  (decision 12).
- **Beg 3.** An engine, from step 8, is handed in as an answerer of the text seam's question, the
  real engine or the stand-in. The door never learns which and never names either (section 9; S3,
  S8).
- **Beg 4.** The script host, from step 5, and the package installer, from step 6, are each handed
  in as an answerer of questions that the door's own crate describes. What the questions hold is
  stated by those steps' briefs (the host brief's Qst 1 to Qst 3; the package brief's decision 5c).
- **Beg 5.** What is handed in is kept for the door's whole life. No request swaps it, and no caller
  reaches it except by a request.
- **Beg 6.** A field added at a later step changes the door's maker, the program and the tests that
  make a door, and no caller.
- **Beg 7.** The program reads nothing of the command line itself. At step 4 it makes the door,
  hands the door and the arguments to the tool, and exits with the number the tool gives back. From
  step 6 the installation's folder must be known before the door is made (cross-read C27). Then the
  program first hands the arguments to one reader that the tool offers, which gives back the folder
  named by `--inst`, or none; it makes the installer with that answer, and the door with the
  installer. It still decides nothing.

### 4.11 The command-line tool (G2, X13)

What a caller types and a program reads is fixed here and in 4.13, and is published with the tool
(decision 13), but for the two tables of decision 28.

- **Cli 1.** The tool is handed a door and the arguments, and hands back an exit result. It never
  makes a door (Beg 1). It reaches Record only through the door, Document's types and questions as
  decision 24(a) allows, and the XHTML writer as 24(c) allows (H8).
- **Cli 2.** One run is one session, and does these in this order: (1) it reads the command line
  whole; (2) it reads its file of requests whole, if it has one, and checks every line by its form
  alone; (3) it makes or opens the save file; (4) it asks; (5) it writes an output file, if it has
  one; (6) it closes. The first of these to fail ends the run and decides the exit. Whether a
  written request can be read never depends on the document, so (1) and (2) come before the save
  file is touched. No run leaves a session or a grouped edit open, and no run waits for a key.
- **Cli 6.** A command, an option or a field that is missing, unknown, given twice, out of order or
  of the wrong kind of value stops the run before the door is asked: exit 2, under the cause's own
  name, with the word it names (Wfm 2, Cli 20). No field has a default. Three options have one,
  stated in Cli 21. The older routes ignored unknown fields and read a mistyped number as "clear
  this field" (P8-52, P8-592, P8-644).
- **Cli 7.** A file of written requests is run as one grouped edit (4.7). The file is UTF-8 with no
  byte-order mark. A line ends with a line feed, or with a carriage return and a line feed, and the
  last line may end with neither. A line with no character, or with spaces and tabs only, is
  skipped; every other line is one request, and there are no comments. Lines are counted from 1
  with the skipped ones, and requests from 1 without them. Every request must be a change; any other
  kind stops the run at (2). So does a file with no request, and one past a limit of decision 21.
- **Cli 8.** The option `--trial` asks for a trial run. The run opens the save for change, so that
  Record judges as it would for the real run, and writes nothing (Tri 3).
- **Cli 9.** The option `--at` names the state a request was made against: a state's name, or the
  word `opened` (decision 14c). A run of a kind that names a state and gives neither is stopped,
  exit 2.
- **Cli 10.** The option `--actor` names the session's actor by its identity on the roll. `new`
  takes `--actor-kind` and `--actor-name` instead, both. With no actor a run can read, and what
  would add a record is refused by the door (decision 9d).
- **Cli 11.** The command `read` takes one written read (Wfm 3), as one argument, and opens the save
  for reading. The project map and the XHTML are commands of their own.
- **Cli 12.** One module prints everything (standard, section 2), in one of two forms: words for a
  person, or, with `--lines`, the fixed lines that the door makes (Cli 23) and, after them, the few
  that are the tool's own. Both come from the same answer. The words are not published: but for a
  refusal's sentence, which is printed unchanged, they are the tool's, drafted in the plan and his
  to rewrite.
- **Cli 13.** Struck in draft 2: there is no saving step that could fail apart. "Done" is printed
  only for an answer that is done (P8-287, P8-581).
- **Cli 14.** In the words form a refusal is printed in this order: the head "Refused:"; the
  sentence; what is in the way; for a file, the member's request number and line; the part and the
  fixed name; "Nothing changed."; the state. A done answer, nothing to do and a read go to standard
  output; a refusal, a trial that would be refused, and a run that was not asked go to standard
  error. In the fixed-lines form everything goes to standard output.
- **Cli 15.** When a word is owed (decision 16), a run that reads is answered and prints the
  findings; a run that would add to the save is refused by Record, prints the refusal and the
  findings, and exits 4. The written request `go-on` gives the word.

**Cli 16: the exit results.** Each is a fixed number.

| Exit | Meaning | What the save file holds |
|---|---|---|
| 0 | Done, or nothing to do; a read answered; a trial that would be either | What the run added |
| 1 | Refused; a trial that would be refused | As before |
| 2 | Not asked: the command line or a file of requests could not be read | As before |
| 3 | A file could not be read, made or written | Report the checked state or what remains unknown (Record Wri 6) |
| 4 | A new finding, and the word to go on is owed | As before |

With exit 2 the door was not asked at all, with one exception: for `made_nothing_there` members were
asked and then abandoned, and nothing was kept. After a failed save, pass Record's recovery
warning to the author with the checked state and all opening findings (Wri 6 and Opn 8).
The warning accompanies the result even when reopening verifies the whole recovered document.

- **Cli 17.** A refusal exits 1, but for these of Record's. `word_needed` exits 4. The entries that
  its table marks as about a file (its 4.16) exit 3: `disk_refused`, `file_exists`,
  `open_elsewhere`, `changed_elsewhere`, `not_a_save`, `no_snapshot_readable`, `newer_form` and
  `newer_layout`, and the proposed `write_outcome_unknown` if the journal still cannot settle
  the saved outcome. The tool takes the mark and keeps no list of its own (cross-read C14). A
  `working_fault` of any part exits 1.
- **Cli 18.** A trial run exits with the number the real run would give at the same state, a failure
  of the disk apart (Tri 6).

**Cli 19: the commands.** The first argument is the command. The second, for a command that takes
one, is the save file; `help` and `version` take none. Options come after what the command takes,
in any order. Later steps add commands by ruling with their own briefs.

| Command | Takes, after the save file | Does |
|---|---|---|
| `new` | A written request (Wfm 5) | Makes a project and its save file |
| `ask` | A written request | One request that adds a record |
| `run` | `--file` | A file of changes, as one grouped edit |
| `read` | A written read (Wfm 3) | A read |
| `asset` | `--from` | Takes in an asset's bytes from a file |
| `asset-out` | `--fingerprint`, `--out` | Writes an asset's bytes to a file (Rea 10) |
| `copy` | `--out` | A full copy, under a new name |
| `clean-copy` | `--out` | A clean copy, under a new name |
| `xhtml` | `--out` | Writes the XHTML, and prints the writer's report |
| `map` | `--out` | Writes the project map |
| `help`, `version` | Nothing | Prints the commands and options, or the version; exit 0 |

  Every run opens the save and closes it, which reaches those two kinds: `read`, `asset-out`,
  `xhtml` and `map` open it for reading, and every other command for change. `run` opens a grouped
  edit, closes it when every member is taken, and abandons it otherwise. No command, and a first
  argument that is no command, exit 2.

**Cli 20: the tool's own causes.** Each is printed after the head "Not asked:" with the word or the
line it names, and is not a refusal of the door (Ref 6). The causes of a written request that cannot
be read are the door's, in Wfm 2, and are printed the same way.

| Fixed name | Cause | Exit |
|---|---|---|
| `unknown_command` | No command, or one not in Cli 19 | 2 |
| `unknown_option` | An option not in Cli 21 | 2 |
| `option_not_allowed` | An option the command does not take, or two that shut each other out | 2 |
| `option_missing` | An option the command needs | 2 |
| `option_twice` | An option given twice | 2 |
| `option_not_read` | An option whose value is not of its kind | 2 |
| `not_a_member` | A line of a file that is not a change | 2 |
| `no_request` | A file of requests with no request | 2 |
| `too_many_requests` | A file past limit (b) of decision 21 | 2 |
| `file_too_long` | A file past limit (c) | 2 |
| `not_text` | A file of requests that is not UTF-8, or has a byte-order mark | 2 |
| `file_not_read` | A file of requests or of bytes that cannot be opened or read | 3 |
| `output_exists` | An output file's name is taken | 3 |
| `output_not_written` | An output file that cannot be written | 3 |

**Cli 21: the options.**

| Option | Value | Commands | If left out |
|---|---|---|---|
| `--at` | A state's name, or `opened` | `ask`, `run` | Exit 2 |
| `--actor` | An identity on the roll | `ask`, `run`, `clean-copy` | No actor |
| `--actor-kind`, `--actor-name` | A word; a name | `new` | Exit 2 |
| `--trial` | None | `ask`, `run` | For real |
| `--file` | A path | `run` | Exit 2 |
| `--from` | A path | `asset` | Exit 2 |
| `--fingerprint` | 64 hexadecimal digits | `asset-out` | Exit 2 |
| `--out` | A path | `asset-out`, `copy`, `clean-copy`, `xhtml`, `map` | Exit 2 |
| `--time` | Whole seconds from the start of 1970 | `new`, `ask`, `run`, `clean-copy` | The clock |
| `--no-time` | None | The same four | The clock |
| `--project` | 64 hexadecimal digits | `new`, `clean-copy` | Drawn |
| `--lines` | None | Every command | Words |

  An option on a command that the table does not give it, `--time` together with `--no-time`, and
  `--trial` with a request that cannot be tried (Tri 1), each exit 2. The value of `--actor-name` is
  its characters as the shell hands them over, not a text in quotation marks.

- **Cli 24.** An output file is written whole or not at all. It is written beside its target, under
  the target's name with `.verity-new` added, and is then given the target's name. A name that is
  taken is never written over (`output_exists`). A failure leaves the target absent, and may leave
  the file beside it. The two copies are Record's to write, and a taken name there is Record's
  refusal.
- **Cli 25.** The project map (M1, M7) is, at step 4, lines of text, one to a thing: its kind, its
  identity, and its name where it has one, set in by two spaces for each level of holding. The
  project comes first; then its dockets in order; under a docket its pages in the order of its run,
  then its parent pages, then its linked texts and tables, each followed on its line by the
  identities of the frames that show it, in order; under a page its objects from back to front; and
  under an object what it holds. The map's form is not published at step 4.
- **Cli 26.** The tool reads the machine's clock once, as a run starts, and hands that time in with
  every request of the run that adds a record (decision 30). `new` and `clean-copy` hand in the
  project's identity of 32 bytes: the one `--project` gives, or one drawn from the operating
  system's source of random bytes. The tool does both because the door and Record may do neither
  (X5, X12).

### 4.12 The XHTML writer (E2, G3, D9 to D11)

The kinds of role, relation, cell role, text pointer and object below are the Document brief's
closed lists (section 2). Every one has a row in Xht 11 or in Xht 16.

- **Xht 1.** The writer is handed one read of a document, at one state, and hands back characters
  and a report. It changes nothing and makes no record.
- **Xht 2.** The same stored meaning, under the same identities, gives the same bytes on every
  machine and every run. Every order it writes in is a stored order (H4).
- **Xht 3.** It takes meaning only from what is stored as meaning: the characters of a text; a
  paragraph's role and a run's; a cell's role; the order of a project's dockets, a docket's reading
  order, and the order of paragraphs, rows, columns and items; a relation; an anchor; a
  description; the project's facts; a docket's name; a table's rows, columns, cells and blocks; a
  text pointer, with what it holds or shows; a value; a footnote's number, as Document answers it;
  and the language (Xht 12). An identity is written as a name for links to use and carries no
  meaning of its own. It never reads a size, a weight, a font, a style or its name, where a thing
  sits on a page, the order of objects on a page, a frame, or extension data (G3, F6; L103).
- **Xht 4.** Two documents alike in everything Xht 3 lists, and with the same identities, give the
  same bytes, however unlike they are in everything else. Two alike in everything Xht 3 lists and
  with other identities give the same bytes once every `v` number in each file is replaced by its
  rank of first appearance in that file. A change to anything Xht 3 lists, on a thing that is
  written or reported, changes the bytes or the report. One exception is known: U+FFFE changed to
  U+FFFF, or back, since both are written as U+FFFD (Xht 9).
- **Xht 5.** Whatever it meets and does not carry it lists in its report: a fixed name for the
  reason, and the identity of the thing, 0 for the project. The report is in the order the things
  are met, which is the order of the file. Nothing that is met is left out unsaid. The names are
  those of Xht 16.
- **Xht 6.** The output is XHTML in the XML form of HTML5, in UTF-8: one file for the project. It
  names no other file: no style sheet, no script, no picture, no font. So it opens with no network
  (E2). Its first line is `<?xml version="1.0" encoding="UTF-8"?>` and its second is `<!DOCTYPE
  html>`, each ended by one line feed. Then comes `html`, with
  `xmlns="http://www.w3.org/1999/xhtml"`, holding `head` and then `body`. `head` holds `title` and
  then the author's `meta`; `body` holds the dockets. One line feed follows `</html>` and ends the
  file. The writer writes no other character between elements: no line break and no indent.
- **Xht 7.** It writes nothing of appearance: no `style`, no `class`, no size, no colour.
- **Xht 8.** An element written for a thing carries `id`: the letter `v` and the identity in decimal
  digits. Where two elements are written for one thing, the inner one carries it: the `p` in a
  `blockquote`, the `code` in a `pre`. An element that stands for no one thing carries none: `html`,
  `head`, `title`, `meta`, `body`, `ol`, `ul`, a `li` made up for a level passed over, `blockquote`,
  `pre`, `figcaption`, `caption`, a description's `p`, a language's `span`, and `br`. No two ids are
  alike. A link is `href` with `#` and the target's id. It is written only when its target is
  written; otherwise the link is left out and reported (L103; P8-463, P8-420).
- **Xht 9.** Between tags, `&`, `<` and `>` are written `&amp;`, `&lt;` and `&gt;`. In an
  attribute's value those three are written the same way, the quotation mark as `&quot;`, and a tab
  and a line feed by number, `&#x9;` and `&#xA;`. U+2028 in a paragraph is written `<br/>`. U+FFFE
  and U+FFFF, which Document allows and XML does not, are written as U+FFFD and reported (P8-421).
  Every other character Document allows is written as itself. Document refuses the other characters
  XML forbids, the carriage return among them.
- **Xht 10.** Dockets are written in the project's order. Inside a docket, things are written in its
  reading order: a linked text, a table or an object. A text, a table or an object in no reading
  order is decoration and is not written (the Document brief's decision 18). The report gives one
  count of them for the project. The count leaves out what can never be listed: frames; inline
  objects and footnotes, which are written where their pointers stand; objects on parent pages; and
  objects held by a thing that is listed. After the last thing of a docket come its footnotes (Xht
  15).

**Xht 11: what is written, and from what.** An element's attributes are written in this order: `id`,
`data-anchor`, then those of its row in the order the row gives them.

| Stored meaning | Written as |
|---|---|
| The project's title | `title` |
| The project's author | `meta`, with `name="author"` and `content`; none when it is empty |
| The project's language | `lang` and `xml:lang` on `html`; neither when it is empty |
| A docket | `section`, with its name as `aria-label` |
| A linked text in the reading order | `div`, holding its paragraphs |
| A paragraph with the role title | `h1` |
| Heading, level 1 to 5 | `h2` to `h6` |
| Heading, level 6 | `div`, with `role="heading"` and `aria-level="7"` |
| Body | `p` |
| List item, numbered or not, level 1 to 9 | `li`, in `ol` or `ul` (Xht 13) |
| Quotation | `blockquote` holding `p`, one pair to a paragraph |
| Code | `pre` holding `code`, one pair to a paragraph |
| Caption, with a *caption of* relation | `p`, in `figcaption` or `caption` (Xht 14) |
| Caption, with none | `p`, and reported |
| A run's role: emphasis, strong, citation, code | `em`, `strong`, `cite`, `code` |
| A run in another language than the project's | `span`, with `lang` and `xml:lang` (Xht 12) |
| A table in the reading order | `table`, holding its `caption`, then a `tr` for each row |
| A cell with the role data | `td`, holding its paragraphs |
| A cell with the role row header | `th`, with `scope="row"` |
| A cell with the role column header | `th`, with `scope="col"` |
| A cell that covers a block | `colspan` and `rowspan`, each only when above 1 |
| A covered cell | Nothing |
| A relation *heads* | `headers` (Xht 18) |
| An object in the reading order | `figure`, holding its description as `p`, then `figcaption` |
| An anchor | `data-anchor`, on the element that carries its thing's id |
| A reference | `a`, with `href`; its words are the cited thing's anchor |
| A footnote's text pointer | `a`, with `role="doc-noteref"` and `href`; its words are its number |
| A footnote | `aside`, with `role="doc-footnote"`, holding its paragraphs |
| A text pointer that shows a value | `data`, with `value` (Xht 17) |
| A text pointer that holds an inline object | `span`, with the object's id and its description |
| A bare text pointer | `span`, holding nothing |

- **Xht 12.** Language is the one thing read from a format, because Document stores it as one. The
  writer asks Document's answer for language at each item (its Fmt 4) and never reads a mark or a
  style itself. A paragraph's items are cut into runs: the longest rows of items that follow one
  another with one answer for language and one run's role, or none. A run whose language is not the
  project's is a `span` with `lang` and `xml:lang`. A run with a role is that role's element, and it
  lies inside the `span` where there are both. No paragraph's own element carries `lang`. The older
  writer read only a run's own mark, and delivered German text as the publication's language (L103;
  P8-614).
- **Xht 13.** A list is built from list items that follow one another in one text with no other
  paragraph between. For an item of level L and one kind, numbered or not: every open list deeper
  than L is closed; an open list at level L of the other kind is closed; then a list is opened at
  each level up to L that has none open, each of the item's kind, and each inside the last `li` of
  the list one level up; and the item's `li` is written in the list at level L. Where the list one
  level up has no `li` yet, because a level was passed over, a `li` with no id is made up to hold
  the deeper list, so no level is made up or lost. A paragraph that is no list item closes every
  list. A change of kind at one level therefore ends that list and those inside it, and no outer one
  (P8-440). No list carries a start number: Document does not number list items (P11).
- **Xht 14.** A paragraph with the role caption and a *caption of* relation to a thing that is
  written as a `figure` or a `table` is written inside that thing, wherever the paragraph sits, and
  not at its own place. It is a `p` in the figure's one `figcaption`, which comes last in the
  `figure`, or in the table's one `caption`, which comes first in the `table`. Several captions of
  one thing are written in the order of their paragraphs' identities. The older writer used a
  caption only when it was the very next block (L103). Three cases are written at their own place,
  by their role, and reported: a caption with no such relation; a caption whose thing is not
  written; and a paragraph of another role that has such a relation.
- **Xht 15.** A footnote's number is Document's answer, asked for each footnote (**ruled
  2026-12-10**, decision 19d; Document's decision 44): counted through a docket in reading order,
  from 1, never stored, with a footnote inside a footnote after those of the texts (its decision
  44a, proposed). The writer counts nothing. The pointer's words are that number in decimal digits.
  A docket's footnotes are written as `aside` after the last thing of its reading order, in the
  order of their numbers. The page asks Document the same question from step 9, so the two cannot
  count differently; and when one footnote's pointer is moved past another, both number the two
  afresh while each footnote keeps its identity.

**Xht 16: left out at step 4, and reported under these names where it is met.**

| Left out | Fixed name in the report | To carry it would need |
|---|---|---|
| What is drawn: picture, shape, group, child page | `not_drawn` | Step 13; an asset's kind |
| An equation's notation | `notation_not_written` | Open 8; steps 12, 13 |
| A pointer that shows a page's number | `page_number_not_written` | Pages, which XHTML lacks |
| The words of a reference to a thing with no anchor | `reference_without_words` | Numbering (P11) |
| A reference that cites nothing | `reference_cites_nothing` | The author's mending |
| A link whose target is not written | `target_not_written` | The target listed |
| Each of Xht 14's three cases | `caption_not_placed` | The author's mending |
| A description on a thing that is no object | `description_not_written` | Step 13 |
| An anchor on a thing that has no element | `anchor_not_written` | Step 13 |
| A note on a placement | `note_not_written` | Step 13 |
| A value's uncertainty and its count of figures | `value_detail_not_written` | Step 13 |
| A value whose answer is refused | `value_refused` | Nothing |
| U+FFFE or U+FFFF, written as U+FFFD | `character_replaced` | Nothing |
| An empty title; an empty language | `empty_title`, `empty_language` | Nothing |

  Where the first column gives no other form, nothing is written for the thing: a pointer that shows
  a page's number, a reference that cites nothing, and a value whose answer is refused. A reference
  to a thing with no anchor is an `a` with its `href` and no words. An equation, and each drawn
  thing in the reading order, is a `figure` with its description. Not stored, so never met and never
  reported: a link to an address outside the document, which no D rule stores; reader interactions;
  and formulas as script (C6, E6), since a formula's answer is written as a settled value. An empty
  author and an empty description are not reported: nothing is left out.

- **Xht 17.** Use Document's scalar spelling and visible text (decision 47, ruled 2026-12-11).
  Apply Xht 9 when writing them to XML. For a shown value, `value` holds the value as
  stored, or for a formula its answer, and the words of `data` are what the pointer shows (the
  Document brief's Val 13). Each is written so: a whole number as decimal digits, with `-` first
  when below zero; a ratio as its top, `/`, and its bottom; a decimal as its digits with a point
  set before its last places, at least one digit before the point, and no point when it has no
  places, followed, when its power of ten is not 0, by `e` and the power; text as itself; a date as
  a year of four digits, a month of two and a day of two, with hyphens between; true and false as
  `true` and `false`. A unit of measure follows the words, after one space. So 20.695475, with the
  unit of measure "m", shown to two places, is `<data id="v31" value="20.695475">20.70 m</data>`.
- **Xht 18.** A `tr` carries its row's id, and a column has no element. A header cell's `scope` is
  `rowgroup` or `colgroup`, in place of `row` or `col`, when the cell covers more than one row or
  column. A *heads* relation from a cell to a row or a column gives every other written cell of that
  row or column a `headers` attribute that names the cell's id; several ids are written in order of
  identity with one space between. No `thead` and no `tbody` is written.
- **Xht 19.** An attribute's value is always wrapped in quotation marks. `meta` and `br` are written
  with no end tag, closed by `/>` with no space before it. Every other element has a start tag and
  an end tag, also when it holds nothing: a paragraph with no item, a docket with nothing listed,
  and a figure with no description and no caption are each written as an element that holds nothing.
  A character written by number is `&#x`, its number in upper-case hexadecimal with no leading zero,
  and `;`.

### 4.13 The written form and the fixed lines: the door's own (G2)

- **Wfm 1. Where the line falls** (ruled, decision 2b; the detail is proposed).

| In the door's crate, for every caller | In the tool's crate |
|---|---|
| The table of written forms, its reader, writer and pairs | The command and the options |
| How each kind of value is written, a state's name among them (Cli 5) | Quoting for a shell |
| The written reads (Wfm 3) and the requests of Wfm 5 | A file: its lines, its counts, its limits |
| `made:L:N` as a spelling (Cli 22) | Putting the identity in for it |
| The causes of a request that cannot be read (Wfm 2) | The causes of Cli 20; the exit results |
| Every fixed line of an answer (Cli 23) | Its few own lines; words, help, colour, layout |

  A script hands the host one written request and is handed back the door's fixed lines, the very
  characters that the tool prints with `--lines` for the same answer. Neither way in makes a line of
  the door's itself.

- **Wfm 2.** Reading a written request gives its kind and named values, or one cause below, with the
  word it names. A cause is not a refusal (Ref 6): no session was asked. The tool prints it as "Not
  asked"; the script host ends the run by its own refusal and hands the cause on. Where two hold,
  the first met in reading from left to right is named.

| Fixed name | Cause |
|---|---|
| `request_too_long` | A written request past limit (a) of decision 21 |
| `unknown_kind` | A first word that is no kind |
| `unknown_field`, `field_missing` | A field the kind does not have; one it needs |
| `field_twice` | A field given twice |
| `field_out_of_order` | A field before one that the table puts first |
| `value_not_read` | A value not written as Cli 5 says for its kind |
| `made_not_earlier` | `made:L:N` where L is no earlier request, or outside a file |
| `made_nothing_there` | `made:L:N` where request L made fewer than N things |

- **Cli 3.** Every kind of change, and each request of Wfm 3 and Wfm 5, has exactly one written
  form: the kind's name, then each of its fields as a name, an equals sign and a value, in the
  table's order, each once, with one space between. The table is one list that a test can walk, and
  may lie in several files, a file to a subject (H9). The name of a kind of change, and of each of
  its fields, is the word Document's ruled plan uses for it, in lower case with hyphens between
  words (decision 28a). A kind with no written form fails a test, and that test takes its list of
  kinds from Document, not from the table (X8; L105).
- **Cli 4.** Reading a written form and writing it out again gives the same characters, for every
  kind; and writing a request and reading it back gives the same request. Each direction has its own
  check (X9; L88, L104). The reader takes one spelling only: a field out of order, a second space, a
  leading zero, or a character written by number that need not be, is not read.
- **Cli 5.** How a value is written. The table of decision 28(a) gives each field one of these
  kinds.

| Kind of value | Written as |
|---|---|
| Nothing | `none` |
| A whole number | Decimal digits; `-` first when below zero; no `+`, leading zero or `-0` |
| An identity | A whole number; in a file also `made:L:N` (Cli 22) |
| A ratio | Two whole numbers with `/` between: the top, then the bottom |
| One of a closed list | The word the table gives it, in lower case with hyphens |
| Text | Its characters between quotation marks, as below |
| Bytes | `x`, then two lower-case hexadecimal digits for each byte |
| A list | `[`, its values with one space between, `]` |
| A group | `(`, its fields as a name, `=` and a value, with one space between, `)` |
| A state's name | Its record's number, `:`, and that record's seal as 64 hexadecimal digits |

  Between the quotation marks of a text, a quotation mark is written `\"` and a backslash `\\`. A
  Unicode scalar value is written by number, as `\u{`, its number in upper-case hexadecimal with no
  leading zero, and `}`, when it is one of U+0000 to U+001F, U+007F to U+009F, U+2028 or U+2029, and
  only then; every other is written as itself. So no written request holds a line break. A length is
  a whole number of units, or of child steps where Document says so. A decimal is written as whole
  numbers, its digits and its places; nothing is written as a decimal fraction (G1). A state's name
  has a third part in Record's Rec 10, a count of the typing changes done since the project was
  opened; nothing types at step 4, so it is 0 and is not written. A working state is written as the
  opening state's name, `+`, the grouped edit's name, `+` and the count of members done.

- **Wfm 3. The written reads** (decision 2c; cross-read C17, N15). Each is worked on what a read
  lends, a working state inside a grouped edit, so a script sees its own earlier members. "Counts"
  says what it names as worked from (Wfm 4); "All read" is every thing Document read to work the
  answer, in the list that Document hands back with it (its Gen 16). A script may ask all of these
  but `read-undo-steps`, `read-roll` and `read-report` (the host brief's Rds 2). A later brief
  says, of each read it adds, whether a script may ask it; for outer boxes and settled lines that
  is the host brief's decision 17, which is his to answer.

| Read | Fields | Gives | Counts |
|---|---|---|---|
| `read-state` | None | The state's name | Nothing |
| `read-things` | `kind`: a word, or `none` for all | Each thing's identity and kind | Nothing |
| `read-thing` | `thing` | One thing in full; 0 is the project's entry | The thing |
| `read-anchor` | `anchor`: a text | The thing that has it, in full, or none | The thing |
| `read-check` | None | Each broken state Document's check finds | Nothing |
| `read-page-number` | `page` | Document's answer | All read |
| `read-footnote-number` | `footnote` | Document's answer | All read |
| `read-formula` | `value` | Its answer | All read |
| `read-shown` | `pointer` | What the pointer shows | All read |
| `read-format` | `paragraph`, `place`, `format` | The answer at that item | All read |
| `read-lost-notes` | None | Each note whose target is gone | Nothing |
| `read-empty-references` | None | Each reference that cites nothing | Nothing |
| `read-undo-steps` | None | Rea 8 | Nothing |
| `read-roll` | None | Rea 9 | Nothing |
| `read-report` | None | What Record found at this opening | Nothing |

  Things are given in order of identity. An identity that is not in use is Document's refusal,
  whole; an anchor that nothing has is answered `found: none`, since asking is how a caller learns
  it. Where Document refuses an answer (a formula that divides by zero, a footnote in a text that no
  reading order lists), the read itself is done and gives `no-answer`, so a script can go on
  (Document's decision 35 and Val 14).

  To a script, `read-thing` and `read-anchor` give each piece's label and the count of its bytes,
  and not the bytes (the host brief's Rds 3). For `read-shown`, Door returns the visible text
  supplied by Document under decision 47. The script's written read uses Door's string encoding.

- **Wfm 4.** Each answer to a written read carries the identities that the "Counts" column names.
  For a docket link query, supply relationships at the requested revision and distinguish
  complete coverage from a partial result. Linked placements can be in other dockets or cold.
  The Document 26 and Record 8d proposal distinguishes browsing a list from using its
  membership or count to decide a saved change. The encoding for that dependency is still open.
  The script host adds them to its run's names worked from (its Rds 4), none twice; the door adds
  none itself (Req 10). A listing carries none (decision 29; cross-read C26).
- **Wfm 5.** The written requests that are not changes and not reads: `undo` with the field
  `record`, a whole number; `redo` with `record`; `add-actor` with `kind`, a word, and `name`, a
  text; `rename-actor` with `actor`, a whole number, and `name`; `go-on`, with no field; and the
  making of a project, `new-project`, with the starting values of Document's decision 31. The kinds
  of actor are Record's six: `person`, `script`, `plugin`, `ai`, `program` and `importer`. The tool
  gives a state, a trial, an actor and a time as options of the run, never as fields. The requests
  that open and close things, and those that move an asset's bytes or make a copy, have no written
  form: a run of the tool does them.
- **Cli 22.** In a file, where a field takes an identity, a line may write `made:L:N`: the Nth thing
  made by request L, both counted from 1 (decision 25). L must be an earlier request of the file.
  The reader takes the spelling only when its caller says the request is one of a file. As the
  grouped edit runs, the tool puts in the identity from the answer to member L (Req 5), and then the
  request is built. If member L made fewer than N things, the run abandons the grouped edit and
  exits 2.

**Cli 23: the fixed lines.** A line is a name, a colon, one space and a value, in UTF-8, ended by
one line feed on every system. The lines come in the order of this table; one with nothing to say is
left out, and one that lists is written once for each thing. A text is written as Cli 5 writes one.

| Line | Value | When |
|---|---|---|
| `answer` | `1`, the number of this layout of lines | Always, first |
| `outcome` | `done`, `nothing-to-do`, `refused` or `not-asked` | Always |
| `trial` | `yes` or `no` | Always |
| `state` | A state or a working state, as Cli 5 writes it | When a session is open |
| `word-owed` | `yes` or `no` | After an opening |
| `recovery-warning` | Record's account of the failure, recovery and any remaining uncertainty | Whenever Wri 6 or Opn 8 calls for warning, including a verified rebuild after a known failure |
| `finding` | Record's fixed name, then what Record gives with it | After an opening; for each |
| `finding-broken` | The position of the parent `finding` line (counting from 1), then the same fields as `broken` | For each Document finding attached during opening, including a refused opening |
| `record` | The number of the record added | Done, for real |
| `made`, `removed` | An identity | Done; for each, in the order made |
| `wrote` | An identity; for a list, a colon and its number after it | Done; for each |
| `members-done`, `members-nothing` | A count | A closing |
| `part` | `numbers`, `document`, `record`, `door`, or a later part's name | Refused |
| `name` | The fixed name of the refusal, or of the cause of Wfm 2 or Cli 20 | Refused; not asked |
| `in-the-way` | A word and what it names, as below | As `sentence`; for each |
| `member` | The member's number | Refused, in a grouped edit |
| `sentence` | The refusal's sentence, as a text | Refused; with `no-answer` |
| `word` | The word or line that the cause names, as a text | Not asked |
| `found` | `none` | `read-anchor`, when nothing has it |
| `thing` | One thing, as a group (decision 28b) | `read-thing`, `read-anchor` |
| `thing-kind` | An identity, a space, and its kind | A read that lists; for each |
| `broken` | Document's fixed name and the identities it names, in Document's table order | `read-check` and a refused operation carrying Document findings, one line per finding. Opening uses `finding-broken` for these details. |
| `number`, `value`, `shown` | A whole number; a value; a text | The reads that work one out |
| `lost` | What a rounding lost, as below | `read-formula`, `read-shown`; later, any answer that rounded; for each |
| `no-answer` | The part, a space, and the fixed name | A read whose answer is refused |
| `counts` | An identity (Wfm 4) | A written read; for each |
| `undo-step` | Its number, actor, time or `none`, and `in-force` or `not` | `read-undo-steps` |
| `actor` | An identity on the roll, a kind, and a name as a text | `read-roll`; `new` |
| `fingerprint`, `bytes` | 64 lower-case hexadecimal digits; a count | `asset`, `asset-out` |

  What is in the way is written as one of these words and what it names: `thing`, `actor`,
  `record`, `fingerprint`, `states`, `found` and `wanted` (two whole numbers: the one met, and the
  one known or asked for), `grouped-edit`, `limit`, `fault` (another part's fixed name) or `words`
  (the operating system's, as a text). A program that meets a value of `part`, `name` or
  `in-the-way` it does not know must treat the answer as refused all the same; the published
  description says so (decision 26).

  A line `lost` is written for each rounding that lost something, in the order the part that worked
  the answer gives. It holds, with a space between: the identity of the thing whose number or
  answer was rounded; the cause; the loss, as a ratio, or as the name of Numbers' mark; and what
  one step is, which is `unit`, `child-step`, `nanodegree`, or `decimal` with the count of places
  and the power of ten that the step stands at.

  **The tool's own lines,** after those: `line`, the line of a file that a refused member or a cause
  stands on; `left-out`, one for each entry of the writer's report, its fixed name and an identity;
  and `not-listed`, a count (Xht 10).

### 4.14 What the door takes in at later steps (decision 33)

Nothing here is built at step 4. Each row names the brief that states it and is ruled with it; that
brief gives the kind of request, its outcomes, its written form, its lines and its causes. A cause
named here joins the door's table of 4.9 by that ruling.

| Step | What the door gains | Stated by |
|---|---|---|
| 5 | A request to run a script, for real or as a trial, naming a state | Host brief |
| 5 | A request to check a script, asked of the door itself, with no session | Host brief |
| 5 | Accepting a preview (23); `preview_altered`, `preview_not_acceptable` | Host brief |
| 5 | Items given, carried on the closing of any grouped edit, and read back | Host brief |
| 5 | An actor named by kind and name, entered only if something is kept | Decision 9(e) |
| 5, 8, 9 | The writer's row for the new pointer or way of showing (Xht 11, Xht 16) | Host, text seam and placement work briefs |
| 6 | With no session: read and write a package file; open the save inside one, for reading; what is installed | Package brief |
| 6 | A package's script run by name; `piece_not_yours` | Package brief |
| 6 | The check for hand-changed work; `hand_changed` | Package brief |
| 6 | A written read of the package names found on pieces | Package brief |
| 7 | An outer box, in a holder the caller names: a read, never stored | Shape work brief |
| 7 | Dissolving a group that is not plain; baking; the losses in the answer | Shape work brief |
| 8 | The engine handed in (Beg 3); a letter's outline, for a baking | Text seam brief |
| 9 | A page's placing and lines; the kept placings; a font's bytes | Placement work brief |
| 9 | Moving an object between the two grids; its losses | Placement work brief |
| 10 on | Several sessions, notices, bursts, outside changes | Steps 10, 15 and 17 |

What is settled here for each, because the neighbours ask it of the door:

- **Ltr 1. A package's script and its pieces** (cross-read C25). The request names the package and
  the script, and the door itself asks the installer for the text. So the door knows, for the whole
  run, whose script it is, and nothing further is handed in. A script that the project carries
  belongs to no package and may read no piece's bytes.
- **Ltr 2. Hand-changed work** (guide O7; cross-read N22). Declined at step 4, with room left. At
  step 6 the door judges each write of a package's script by the latest record in force that wrote
  the same thing or list, which Record gives (need 17 in section 2). It is a check on who may write
  over whom, not on what a document may hold (Req 9).
- **Ltr 3. A row of parts that is not a save** (cross-read N18). Declined at step 4. At step 6 the
  door passes both requests to Record and adds nothing.
- **Ltr 4. A dissolving and a baking.** Document cannot ask shape work, so the door asks shape work
  for the joined sixes or the finished points, puts them into Document's change, and works that as
  any change (Req 6). A refusal of shape work comes back whole under its own part, before Document
  is asked. Where text is turned into outlines, the door asks the engine for them by the seam's own
  question and hands them to shape work, which may not name an engine (cross-read N27). The answer
  lists each loss, in lines `lost` (Cli 23).
- **Ltr 5. Placings** (cross-read C38, C39, N37). The door asks placement work, and never a caller.
  It hands in the state's name, or the working state's, and takes it back unread on the answer. It
  holds the kept placings for as long as the session is open, hands them in again with the list of
  what was written since, and drops them at the close or, for a working state, when the grouped edit
  ends. They are never saved. A request for a placing is answered when it has settled; until step 16
  no older answer is handed out in its place.

## 5. The four questions (A6), and one session (A7)

1. **What goes in the journal?** The door writes no record itself. For each request done for real it
   hands Record the change or the members, the actor, the time and the names worked from (Chg 2, Ged
   5, Req 10); an undo, a redo and a change to the roll are records too (R3). Never in the journal:
   a read, a trial run, a refusal, "nothing to do", a grouped edit that ended or was abandoned,
   anything the tool printed, and anything the XHTML writer wrote. An asset's bytes and a copy are
   written by Record and are not records.
2. **Where does it round?** Nowhere. No request carries a double and the door computes no number
   (Req 7). Whatever rounding a change needs was a named rounding before the request was made, or is
   one of Document's two questions that round, a formula's answer and what a pointer shows. The
   writer writes a shown value as Document rounded it (Xht 17).
3. **What shows before it settles?** Nothing. An answer is whole when it comes. Inside an open
   grouped edit its opener sees the working state, under a name no state has (Rea 3); nobody else
   sees it. A quick answer is the window's own (P3, step 10).
4. **What does its cache depend on?** There is none at step 4. A cache in a later part depends on
   three things: the things it read, by identity, at one named state, which each done answer's list
   of writes tells it to drop (Req 5); whether it read a working state, whose name says so (Rea 3);
   and whatever is fixed for the door's whole life and is in no state's name, the engine and the
   fonts and settings an engine holds fixed (Beg 3, Beg 5). Ltr 5 says who holds the kept placings.
   The older window kept its own copy and its own count of states, and both fell behind (L98, L99).

**A7.** The author meets these parts through the command-line tool. Each item is one run: `verity`,
then what the second column gives. "..." stands for a written request too long to show. The
spellings of changes (`set-fact`, `delete-style`) and the sentences are examples only (decision 28a,
Cli 12). A state is shown as its record's number alone; its written form adds the seal (Cli 5).
Identities are in brackets: a new project holds the starting docket [1] and the base style [2]. Below,
H is `handout.verity` and W is `--at opened --actor 1`.

| # | He types | He sees | Exit |
|---|---|---|---|
| 1 | `new H "..." --actor-kind person --actor-name "A. Author"` | "Made H. State 2." | 0 |
| 2 | `ask H 'set-fact name=title text="Lab handout 3"' W` | "Done. State 3." | 0 |
| 3 | `run H --file page1.txt W --trial` | "Trial at state 3. Would make 3 to 7. State 3." | 0 |
| 4 | `run H --file page1.txt W` | "Done as one undo step: 8 of 8. Made 3 to 7. State 4." | 0 |
| 5 | `ask H 'delete-style style=2' W` | The refusal below | 1 |
| 6 | `ask H 'set-fact name=author text="A. Author"' --at 3 --actor 1` | The second below | 1 |
| 7 | The same with `--at 4` | "Done. State 5." | 0 |
| 8 | Item 2 again | "Nothing to do. State 5." | 0 |
| 9 | `ask H 'undo record=4' W` | "Done. Took back record 4. State 6." | 0 |
| 10 | `ask H 'redo record=4' W` | "Done. State 7." | 0 |
| 11 | `read H 'read-thing thing=6'` | Paragraph [6] in full. "State 7." | 0 |
| 12 | `xhtml H --out handout.xhtml` | "Wrote it from state 7. Left out: nothing." | 0 |
| 13 | `ask H 'set-fact name=title' W` | "Not asked: field text is missing. field_missing." | 2 |

What the save file holds, and why, item by item:

- **1.** A header; record 1, which enters him on the roll; and record 2, the first snapshot. The
  written request states the title "Draft", no author, the language "en", a starting docket named
  "Main", and the base style with its formats.
- **2.** Record 3, a change that names actor 1.
- **3.** Every byte as before. `page1.txt` has eight requests: (1) an A4 page in docket 1,
  30,240,000 by 42,768,000 units; (2) a frame on the page, `made:1:1`; (3) a linked text in docket
  1, whose one paragraph has the role title; (4) "Measuring g" typed into that paragraph,
  `made:3:2`; (5) a second paragraph, with the role body; (6) a sentence typed into it; (7) the
  frame put in the text's list of frames; (8) the text listed in the docket's reading order.
- **4.** Record 4, one record for the eight: page [3], frame [4], linked text [5], paragraphs [6]
  and [7], the identities the trial named.
- **5.** As before. On standard error: "Refused: the base style is always kept. In the way: thing 2.
  document always_kept. Nothing changed. State 4."
- **6.** As before: "Refused: the document has changed since this request was made. In the way:
  states 3 and 4. door out_of_date. Nothing changed. State 4."
- **7.** Record 5. **8.** No new record and no new undo step.
- **9.** Record 6, an undo that names record 4. The page, the frame and the text are gone, the
  author's name of item 7 stands (R4), and the next thing made would still be [8].
- **10.** Record 7, a redo that names record 4; [3] to [7] again, in their old places, the text
  still listed. **11, 12 and 13.** No new record.

The file of item 12 holds three lines. The third is shown here broken into five; it has no break
there. Frame [4] is not written: a frame is a box, not meaning (Xht 3).

```
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" lang="en" xml:lang="en">
<head><title>Lab handout 3</title><meta name="author" content="A. Author"/></head>
<body><section id="v1" aria-label="Main"><div id="v5">
<h1 id="v6">Measuring g</h1><p id="v7">A ball is dropped and timed.</p>
</div></section></body></html>
```

A run with no `--actor` in items 2 to 10 would be refused (`no_actor`), and one with no `--at` would
not be asked. From step 10 the window makes the same requests, and the author sees the same sentence
for each refusal (Ref 5).

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here.

- **1: L86.** Older: one shared way in, and five paths of their own: the replay on opening, a repair
  on opening that wrote requests no person sends, undo's private requests, a reader that built the
  document straight from a saved whole state, and doors that changed a package's list of assets with
  no record and no undo step. Newer: one way in, held by four tests that scan the code, and three
  paths that left no record. Tests: Rea 4's scan; every kind asked of the door directly and through
  the tool gives the same answer and the same record (decision 1).
- **1: L87.** Older: 125 kinds of request and 6 private ones; a request carried identities and whole
  new values, with the state beside it; no request or record said who asked. One request could make
  several records, and a refused one can leave records behind (P8-594, still open). Newer: 27 kinds;
  no state; no maker. Tests: the count of records and undo steps after each outcome of each kind
  (Chg 2, Chg 3, Req 6); the actor in every record (Ses 4).
- **1: L88.** Older: five forms of one request; twelve full restatements of the set of kinds; a
  reader's list that missed one kind, so a record its own build wrote was refused (P8-1); a mistyped
  number sent as "clear" (P8-592). Newer: two forms, with a reader that writes every record again
  and refuses a different spelling. Tests: Cli 3 and Cli 4, walking every kind.
- **2: L89.** Older: the state, then the request's own rules, then "nothing to do", then room in the
  counters, then the change, then two judges of the result, with everything put back on a refusal.
  Before that order: a change that panicked half written (P8-577), a change the journal refused
  after it was kept (P8-578), a lock that missed three kinds because its list ended in "everything
  else" (P8-238). Newer: each change checked whole first. Tests: for every kind, a refusal planted
  at each of Req 6's five places leaves everything unmoved (X8); Req 9.
- **2: L90.** Older: 157 named refusals in the document, with their words made in one place, and 234
  more written by hand at the routes; one status number shared by five causes. Newer: 67 names in
  seven lists; many sentences marked as placeholders; five different sentences for one cause, a
  request made against a document that had since changed. Tests: Ref 2, Ref 3 and Ref 7, walked over
  every fixed name the door can be made to answer; Ref 5, comparing the tool's output with the
  door's answer; Sta 6.
- **2: L91.** Tests: Sta 2 for every kind of request that names a state; Sta 6; Chg 4. Two of the
  newer window's stale refusals had no test at all; here X6 plants a stale change that is taken.
- **2: L92.** Older: "nothing" was judged by a rule stated for each kind, 82 of 125, checked against
  a fingerprint of the whole document; an undo whose reverse did nothing once wrote an empty record
  and the save never opened again (P8-580). Newer: not judged at all. Tests: Chg 3 and Ged 6 for
  every kind that can do nothing; a grouped edit whose members cancel out (decision 4); Und 6.
- **3: L93, L94.** Older: a trial for any one request, done on a copy; two previews in its window; a
  prepared picture change bound to eight facts of the state it was made on. Newer: one preview, of a
  replaced picture, bound to the new file's fingerprint and not to the document. Its code also held
  a provisional layout of one region, which no route of the program reached (card 3 as corrected);
  that is a preview of drawing, not of a change, and is not counted here. Tests: Tri 3 and Tri 4 for
  every kind, trial first and then for real; a record Record refuses is refused in the trial too
  (Tri 2); Tri 5 with the document moved between; Tri 7.
- **3: L95.** Older: three ways to group, none open to its window; no nesting, a second opening
  refused; no limit on members; an importer's group kept its refused part. Newer: no grouping; a
  typing request of six intents with the fifth refused kept four. Tests: Ged 4 with the refusal at
  the first, a middle and the last member, of 3 and of 100,000; Ged 1; Ged 2; Ged 10; Ged 13.
- **3: L96.** The seventeen acts: deleting, grouping, ungrouping, aligning, distributing and moving
  several things, which are six; a duplicate; starting a thread; drawing a frame, and drawing one
  into a thread, which are two; redefining a style; copying furniture; duplicating a page; an
  overprint toggle; and three acts on variants and libraries. Here each is one grouped edit, which
  the window brief (step 10) owes. Tests at step 4: a copy of a group of 3 and of 300 members as one
  grouped edit is whole or absent (P8-596); grouping and ungrouping through the tool's real written
  forms (P8-595).
- **4: L97, L98.** Older: reading went round the way in for changes, by a borrow spelled out at 342
  places; an answer named its state, though four kinds of answer did not (P8-647); nothing was
  pushed; a change's reply listed what it invalidated, and that list steered one part of three in
  the window's key for a held page. Newer: the project was lent only to be read; every answer came
  from one value bound to one state; a kept placing was checked against its text and frames, and not
  against the fonts, the settings or the placer, which were held to be fixed for a session. Tests:
  Rea 1 to Rea 4; Sta 3 for every kind of answer that has a session; a read of a working state never
  carries a state's name (Rea 3).
- **4: L99.** Sixteen faults from a window's copy falling behind, fifteen ledger rows and one audit
  finding, and a seventeenth (P8-747, still open) that foretold the same in the native window and
  did not happen there; sixteen places that found a page by its place in a list (P8-241); a caret
  counted in two measures, landing inside a character (F-04). Tests: Rea 7 for every request; the
  tool counts a place in text as Document does, in Unicode scalar values, with a letter outside the
  first 65,536.
- **5: L100.** Older: no tool changed a document by itself. Newer: three modes with no window, for
  PDF only; exits 0 to 16, where 1, 3 and 6 each meant two things; a refusal printed as the engine's
  sentence after a head. Its command that writes a PDF from a save with no window used a saved
  placing that differed from the fresh one at once and asked nothing (Record cards L and P, as
  corrected): the one old case of a tool that answers an opening question by itself, unseen. Tests:
  Cli 16 to Cli 18, one case for each row; Cli 14; Cli 15.
- **5: L101.** Older importers sent ordinary requests in groups of their own and kept what landed
  before a refusal; one sent each request alone. Each request did meet every check. The importer
  brief (step 12) owes: one grouped edit for an import (Ged 4), and its own check of each item
  before it asks. Test here: Req 9.
- **5: L102.** Tests that passed on prepared data the real way in never gave: a group with a made-up
  field (P8-595), a page in a shape no answer had (P8-591), a link check that a dangling link passed
  (P8-463). Here: every fixture is built by requests through the door.
- **5: L103.** Older writer: heading levels from the stored kind, three levels only; a caption from
  a stored link, used only when next; reading order of texts worked out from sections and pages.
  Importers set kinds from a size 1.45 or 1.15 times the body's, or from a style named "heading".
  Tests: Xht 3 and Xht 4; Xht 8; Xht 12 to Xht 14.
- **6: L104.** Older: no test asked one change by its route and directly and compared; a list of
  kinds that said 43 while the set had grown to 90 (P8-276). Newer: every kind asked two ways and
  compared by its report and by the next identities handed out. Tests: every walk here takes its
  list of kinds from Document's own list (need 4 of Document), never from a count written in a test
  and never from the tool's table (X8).
- **6: L105.** Fifty-one rows in five groups, and eighty more by kind. Those not named above: a rule
  kept in one route and not in the way in, so equal text checked differently (P8-416): Req 9. A
  request with every field missing that was taken as a valid order to clear (P8-644): Cli 6. A
  refused request that still closed a run of typing (P8-587): Req 6, and step 10 for bursts. Tests
  that could not fail (P8-98, P8-161): X6.

**Not fully answered, carried as open** (section 9, P14): L88, whether any test sent every kind
through the newer engine's saved bytes, and the count of hand-written window forms. L97, a read of
outer boxes in either system, and a shown page number in the newer engine. Smaller: which measure
the newer window's caret used (L99); which of the checks an importer skipped (L101).

**Answered "not found", so not asked again:** who asked, in any request or record; a tool that
changed an older document with no window; an AI that drove either system; a grouping of changes or a
trial offered to a caller in the newer engine; a limit on a group's members; a pushed notice of a
change; an XHTML writer in the newer engine; a wrong heading level in XHTML on the ledger; a test of
one change by two ways in, in the older system; undo checked for each kind in the newer engine.

## 7. Proofs these crates owe

**Rules that apply at step 4:** X1 to X10 and X12; each case cites its rule and its statement here.
X11 does not apply: none of the four crates does double arithmetic. There is one test program for
each crate (X3): the door, the tool, the writer and the program. The program owes one case: started
with arguments, it exits with the number the tool hands back (Beg 7); H8 holds the rest of it. Every
public item carries its used-by list (H11).

**The budgets (B3).** No sum against the gate's budgets can be made before the build, because no
timing exists and none from the old machine is trusted (P5). The counts below are the ones asked
for. Each limit of decision 21 is tested with a small number handed in, not with 67,108,864 bytes.
If the measurer finds that a count does not fit, the lead lowers it, never below the hundreds that
X10 asks for, or asks for a ruling on the budget; the count in this section is then restated (P21).

**Fixtures.** Every fixture is built by requests through the door (X1; L102), never by putting a
document together by hand.

**One request, two ways in (decision 1).** For every kind of request: asked of the door directly and
through the tool, on two new projects made with the same identity, actor and time, the two answers
are equal and the two save files are equal byte for byte.

**The proof document.** One document, built once, holds: the three facts, the author holding a line
feed and a quotation mark; two dockets, one with nothing listed; a title; headings of levels 1, 5
and 6; body text with each of the four run roles, a run in a second language, and a run that is
both; a paragraph with no item; a numbered list and a plain one, with a level passed over and a
change of kind at the second level; a quotation; code; a table with both kinds of header cell, one
covering two rows, a merged block, a *heads* relation and a caption; a figure with two captions, one
of which sits on another page; a caption with no relation, and a body paragraph with one; a
reference to the figure by its anchor, one to a thing with no anchor, one to a thing not listed, and
one that cites nothing; a footnote, and a footnote inside it; a shown value of each of the six
types, one with a unit of measure and an uncertainty, and one whose answer is refused; a page-number
pointer; an inline object; a bare text pointer with an anchor; an equation; a thing left out of the
reading order; and text holding `<`, `&`, a quotation mark, a tab, U+2028 and U+FFFF.

**A refusal read by its fields (decision 10a).** For every fixed name the door can be made to
answer, the test finds the cause from the part, the name and what is in the way alone, never from
the sentence. A fault planted in Numbers and one planted in Record both answer `working_fault`, one
under `numbers` and one under `record`.

**An asset's bytes, each way (decision 32; X9).** Bytes taken in are read out equal, of 0 bytes, 1
byte and a picture's size; the fingerprint answered is checked against one worked separately; and a
save with one bit of the asset changed answers with the refusal, names the fingerprint, and still
opens, reads and changes.

**Footnotes (decision 19d).** Two footnotes in one docket and one in another; then the second's
pointer is moved before the first's. Before and after, the numbers in the file equal the list this
brief's reader expects and Document's own answers, and each footnote keeps its `v` number.

**The writer's six checks (decision 20).**

1. A second document, made by the same requests and then changed in look only (sizes, fonts, styles'
   names, where things sit, the order of objects on a page), gives the same bytes (Xht 4).
2. A third, made by the same requests in another order, so that its identities differ, gives the
   same bytes once the `v` numbers of each file are replaced by their ranks of first appearance (Xht
   4).
3. Each change of one stored meaning, for every row of Xht 11 and Xht 16, changes the bytes or the
   report (Xht 4).
4. The file is well-formed: a small reader in the tests finds every tag closed in order, every
   attribute's value in quotation marks, no name given twice on one element, no `id` twice in the
   file, every `href` naming an `id` that is there, only the escapes of Xht 9, and no character XML
   forbids.
5. That reader's list of what the file holds (each element, its attributes and its words, in order)
   equals the list the proof document should give. The case writer writes that list from this brief,
   never from the writer's output.
6. The expected file is saved, and the owner opens it once in a browser before it is trusted (X7).
   Its name ends in `.xhtml`, so the browser reads it as XML and stops at a fault that it would
   forgive in HTML.

What the six do not show: that the same bytes come out on a machine the gate does not run on (Xht
2). The saved file is compared wherever the gate runs, and that is all.

**X8.** A "never" is checked against every item that can be listed: every kind of request, the
changes from Document's own list (need 4); every outcome that the table of Req 2 gives a kind, and
none it does not; each of Req 6's five places; every fixed name the door can be made to answer, its
own six among them, the sixth by a planted fault; every row of Cli 16, Cli 19, Cli 20, Cli 21, Cli
23, Wfm 2, Wfm 3 and Wfm 5; every row of Xht 11 and Xht 16; every role, relation and kind of text
pointer.

**X9.** Each direction alone: written form to request, and request to written form (Cli 4); a trial
against the real request, and the real request against a trial made before it (Tri 4).

**X6: faults the tests must catch.** At step 4 all four crates are changed code (B3).

- G2: give the door a public way to change its document with no record; let the tool reach Record
  past the door.
- R2: leave the actor out of what Record is handed; name the session's actor for a grouped edit that
  named another; take a request with no actor.
- R7: add a member's record to the journal before the closing; keep the members before a refused
  one; let a second grouped edit open; let an undo into an open one; take a member for a grouped
  edit that has ended as a change of its own.
- R10: pass a Document refusal on under the door's part; answer Record's `working_fault` under
  `door`; leave out what is in the way; change its sentence in the tool; refuse
  with the counter moved; print the name without the sentence; return a made-up answer from the
  branch of Ref 10.
- Decision 3: take a change that names an older state; answer with the earlier state's name after an
  undo; let `ask` run with no `--at`.
- Decision 4: make a record for "nothing to do"; answer it as done; make a record for a grouped edit
  whose members leave no write.
- Decision 5: let a trial move the counter; let it skip Record's judgement; let its answer name
  other identities than the real request makes; let it write one byte of the save file.
- Decision 11: give a working state the name of the state it was opened at.
- Cli: exit 0 on a refusal; exit 1 where a word is owed; drop one kind from the table; take a
  missing field as empty; read a field out of order; put the wrong identity in for `made:2:1`; write
  over an output file that exists.
- E2, G3, D9 to D11: take a heading from a font size or from a style's name; order two things by
  where they sit on the page; lose a caption whose figure moved to another page; write a link whose
  target is not written; leave `&` bare; give two elements one id; write a deeper list beside its
  `li` and not inside it; leave a left-out thing off the
  report; count footnotes through the file and not through each docket.

**Worst-case inputs:** a grouped edit of 100,000 members with the last refused; a written request of
exactly a small limit handed in, and of one byte more; a file of exactly a small limit of requests,
and of one more; a file with no request, and one of blank lines only; Record's count of records at
its top, as far as a test can set it; a list nine levels deep; a table of 65,536 cells, which is the
Document brief's limit; a text of nothing but `&`.

**X10, by repetition:** 1,000 times for each kind of change: the change, then its undo, after which
the document equals the one before the change, the counter apart; then its redo, after which it
equals the one after the change. 1,000 trial runs, after which every byte of the save file is as
before. 1,000 grouped edits opened and abandoned. The XHTML written 100 times from one state, the
same bytes each time.

**Not provable until a later part exists:** that a script's failure abandons its grouped edit (guide
C9, step 5), and that its first run enters it on the roll only when something is kept (decision 9e,
step 5); that a script is handed the same lines the tool prints (step 5); that a grouped edit opened
in a script's name is recorded as the script's (decision 9c; the door proves it at step 4 with an
actor of the kind script, and step 5 with a script); that the package return trip passes (X14, step
6); that the window shows the same sentences (step 10); that an importer's group is whole (step 12);
that the writer's output reads in order in a reading program (step 13); X13 (step 14); several
sessions for change at once (steps 10 to 18).

## 8. Left out on purpose

- **A trial of one change inside an open grouped edit.** What step 12 would ask for: a trial against
  the working state, which keeps nothing and, when refused, does not end the grouped edit.
- **A grouped edit that stays open from one run of the tool to the next.** A file serves (Cli 7).
- **A trial of adding or renaming an actor, of the word to go on, of an asset's bytes and of a
  copy.** Guide C5 and V6 ask for none of them.
- **Taking in an asset's bytes while a grouped edit is open.** Step 12 asks for it if an importer
  needs it. Reading them out is taken at any time (Rea 10).
- **The records that wrote one thing** (Record's Lst 2). Nothing at step 4 asks; step 6's check for
  hand-changed work does (Ltr 2), and the window does (step 10).
- **Lengths typed in millimetres or points.** Turning one into units is a named rounding and belongs
  to the window (T4, step 10).
- **Bursts of typing.** Inserting text is an ordinary change at step 4 (R5, step 10).
- **A pushed notice of a change, and more than one session for change.** Step 10 at the earliest.
- **Scripts, packages, boxes, lines and placings.** Steps 5 to 9 (4.14).
- **Comments in a file of requests, and the XHTML or the map on standard output.**
- **Refusal words in a second language.** The fixed names make it possible later.
- **A style sheet, pictures and page layout in the XHTML.** Step 13 (Xht 7, Xht 16).
- **A mark in the XHTML naming the state it was written from.** It would make two documents alike in
  meaning give different bytes (Xht 4).
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 9. Open points, and the step each holds up

None is decided here. Earlier numbers are kept; those not listed are closed.

- **P1. G2 is not ruled** (decision 1). Holds up step 4.
- **P2. Open rulings ahead of step 4.** 3, 5, 6, 11 and 14 (Record) and 7 (Document). Hold up step
  4.
- **P8. An asset has no stated kind.** Document's. Holds up pictures in XHTML (step 13).
- **P11. Numbers of figures and list items, and the words of a reference** (Xht 13, Xht 16).
  Figures come at step 5, with Document's figure-number pointer and the writer's row that the host
  brief gives (its Gan 6); the rest at step 13.
- **P12. Several sessions for change on one document, and notices between them** (decision 31).
  Steps 10, 15, 17 and 18.
- **P13. Document's closed lists.** If its ruled lists differ, 4.12 is brought into line. The host
  brief's figure-number pointer, the seam's fixed break and placement work's page reference each
  have their row, in those briefs (4.14).
- **P14. Look-backs not fully answered:** L88 and L97, and parts of L99 and L101 (section 6).
- **P16. What a baking lost.** Closed. The answer lists it (section 2, Ltr 4, Cli 23), and no
  record keeps it, as the Record brief proposes (its decision 14c).
- **P17. Accepting a preview, and O7's check.** Decision 23, Ltr 2. Hold up steps 5, 6 and 15. The
  form of a preview is stated: the host brief's Prv 2 and Gan 2.
- **P21. The counts of section 7 against the gate's budgets.** Measured at the build (B3).
- **P22. The two tables of decision 28.** Hold up step 4's build, not its plan.
- **P23. Needs 14 to 17 of Record.** Closed: its draft 3 takes all four (section 2).

**The triage of steps 4 to 7** lists nine gaps for this brief. Where each is met: 1, Req 7 and P16;
2, decisions 2, 13, 14 and 28; 3, decision 12; 4, Ses 2 and decision 31; 5, decision 12, which
recommends the other choice; 6, decision 23, likewise; 7, decision 17; 8, decisions 18 to 20; 9,
Rea 5.

## 10. Changes from draft 2

The list of changes from draft 1 is dropped; it is in the repository's history.

**Labels.** Kept with the same meaning unless named here. Moved to 4.13, labels kept: Cli 3, Cli 4,
Cli 5, Cli 22, Cli 23. Statement changed: Req 1, Req 2, Req 4, Req 9, Sta 1, Rea 5, Ged 1, Ged 2,
Ref 1, Ref 3, Ref 7, Ref 10, Beg 2 to Beg 4, Beg 6, Beg 7, Cli 6, Cli 11, Cli 12, Cli 17, Cli 19 to
Cli 21, Xht 3, Xht 15. New: Rea 10, Wfm 1 to Wfm 5, Ltr 1 to Ltr 5, decisions 2(c), 9(e), 19(d), 32
and 33. The cause `given_twice` is now `option_twice` in the tool and `field_twice` in the door.

**The rulings.**

| Ruling | Where |
|---|---|
| Q3: the fingerprint is Record's operation | Section 2; decisions 23 and 32 |
| Q5: `working_fault` in every part | 10(a), Ref 7, Ref 10 |
| Q6: four things in a refusal, kept as fields | 10(a), Ref 1, Cli 23 |
| Q7: the written form and the shared lines are the door's | 2(b), 4.13 |
| Q10: a footnote's number is Document's answer | 19(d), Xht 15, section 7 |
| Q1, Q2, Q4, Q8, Q9, Q11, Q12 | Nothing changes here; section 2 says why |

**The cross-read, item by item.**

| Item | Where it is answered |
|---|---|
| C3, T16 | 10(a), Ref 7, Ref 10 |
| C8, T17, N1, N4 | 10(a), Ref 1, Ref 2 |
| C10, T9 | Section 2, the sheet's question 3 |
| C12(b) | Ref 7: told apart by the part |
| C13 | Sta 1: "or before the first" is struck |
| C14, N6, S7 | Cli 17 gains two names; Record marks all eight |
| C15 | Decision 26, Ref 1, Cli 23: the lists grow by ruling |
| C16, T22, N14 | 2(b), Wfm 1: ruled |
| C17, N15 | 2(c), Wfm 3, Wfm 4 |
| C18, T25, N36, N39 | 19(d), Xht 15: ruled |
| C19, N26 | Section 2 and Ltr 4: the answer lists it; no record keeps it (Record's 14c, proposed) |
| C21, T6, N16 | 9(e): entered only if the run keeps something |
| C22, T19 | Decision 23: a kind of request from step 5; the door holds nothing |
| C24 | Req 1, 4.14: asked of the door itself |
| C25 | Ltr 1 |
| C26, T8 | Decision 29, Wfm 4: a listing is not a reading |
| C27, N19 | Beg 7 |
| C28, N20 | Need 17 of Record, for step 6 |
| C31 | Another brief's statement is cited with its name |
| C35, N32 | Decision 32, Rea 10, `asset-out` |
| C38 | Ltr 5 |
| C39, N37 | Decision 33, 4.14, Ltr 5 |
| C40(a), (b), (d) | Words: finding, broken state, identity; "test double" in decision 12 |
| N2 | Need 4 of Document, offered by its Gen 15 |
| N27 | Ltr 4: the door asks the engine for a letter's outline |
| N3, S2 | Need 5 and 6 of Record: offered by its Gen 10 |
| N5, S4 | Req 2: nothing to do, by Record's Rol 2 |
| N17 | 4.14: given items, on any closing, from step 5 |
| N18 | Ltr 3: declined at step 4, room left for step 6 |
| N22 | Ltr 2: the same |
| T2, T3, T4, T5, T7, T18, T29 | 6, 27, 13, 16(b), 30, 21, 13: agreed, citations renewed |
| S1, S3, S5, S6, S8 | Head and section 2 rewritten against Record's current text |
| Section 4, the door's 13 additions | 4.14, decisions 26, 32 and 33 |
| Doc 35's two counts | Need 5 of Document |

**Not acted on, and why.**

- **C23,** the command lines of the later walks: the host and package briefs rewrite their examples.
- **C12(a), C20, C29, C36 and the rest of section 2 of the cross-read** name no statement here.
- **C40(c), (e) and (f):** the word keeper's and the lead's.
- **S9 to S19:** stale citations in other briefs.
- **The commands `run-script`, `accept`, `check-script`, `make-package`, `inspect`, `install`,
  `remove` and `packages`** join Cli 19 with the briefs that state them, not here.

**After the second cross-read** (`docs/reviews/BRIEFS_SECOND_CROSS_READ.md`; F numbers are its
failures). Document decision 47 settled F2 on 2026-12-11. F3 belongs to host decision 17.

- F4: section 2, P16 and the row C19 cite Record's decision 14(c), proposed, and no longer call it
  open.
- F6: 4.14 has a line for the writer's three later rows; P11 and P13 say where each is.
- F7: 4.14 names the read of what a run was given; the host brief states it.
- F8: Wfm 3 counts all that Document read to work an answer; need 2 of Document asks for the list.
- F9: Wfm 3 gives a script the label and the count of a piece's bytes, and not the bytes.
- F10: Cli 23 has the line `lost`, from step 4. It also names the thing, which the reader's
  sentence did not, since one answer may round the numbers of several things.
- F11: Cli 23 has the words `found` and `wanted`.
- F15: Cli 23, `broken` gives every identity that a broken state names.
- F16: decision 9(e) and Sta 4 say which line names which of the two records.
- F19: decision 23, an accepting carries the things read.
- F20: 4.14 has the move between the grids. F21: Cli 19. F22: decision 9(e) cites Tri 3 as this
  brief's own.
- Found beside F3: Req 2 now lets a later step add a kind of read with a written read that spells
  it, since an outer box and a placing are not questions asked of a lent document. 4.14, step 6,
  names the opening of the save inside a package file, which need 17 asks and no row had.
- Old words: Words (the counter); needs 14 to 17; Rea 10; Cli 17; P17; P23.
