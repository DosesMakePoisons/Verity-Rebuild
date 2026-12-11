# The door: the brief for step 4

**Draft 2, 2026-12-10. Proposed; not ruled.** The owner asked on 2026-12-10 whether everything that
can run beside step 1 is running, while Numbers waits for its review. Step 4 of the build order is
the door, the command-line tool and a very small XHTML writer; the program is begun there too. Draft
1 was read blind (`docs/reviews/DOOR_BRIEF_BLIND_READ.md`), and this draft answers every finding of
that read, so that the brief is ready for a second opinion from the other model family (W4) and then
for his ruling when its turn comes. Whatever the guide has not already ruled is **proposed** here.
Section 10 lists the changes, one line to a finding.

**What can be ruled from this text, and what cannot.** Every decision that is the door's own is in
section 1, and 1.1 puts them on one page. But the door is built on Document (step 2) and Record
(step 3), and neither brief is ruled. So this brief cannot be ruled before them, and step 4 cannot
be planned before them. Section 2 names every unruled decision of theirs that this brief leans on,
in words, with what changes here if he rules the other way; decisions 27, 29 and 30 here are each
one question with the Record brief and are ruled with it. Once the three briefs are ruled, a
planner, a case writer and a builder build from this text, from the two ruled briefs where section 2
names them, and from two tables that the planners write and he sees before the build (decision 28).

**Who reads what.** Sections 1, 2 and 10 are for the owner; where a decision cites a statement of
section 4, the statement adds detail for the builder and no new choice. Sections 3 to 9 are for the
planner, the case writer and the builder.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L86 to L105 are the
look-backs in `DOOR_LOOKBACKS.md`, answered by cards 1 to 6 (`docs/lessons/LESSON_DOOR_1.md` to
`6`), read as the seer corrected cards 3, 4 and 5 on 2026-12-10. "Gap 1" to "gap 15" are those of
`DOOR_GUIDE_GAPS.md`; that file was written before draft 1, and where it and this brief differ this
brief is the later text (section 10 lists the six places). "The Document brief" is
`DOCUMENT_BRIEF.md`, draft 3, and "the Record brief" is `RECORD_BRIEF.md`, draft 1. Neither is
ruled, and the Record brief is being revised as this is written, so its decisions are cited by
number and said in words; its statement names (Rec 10, Add 3) may change. "The Numbers brief" is
`NUMBERS_BRIEF.md`, every decision of which was ruled on 2026-12-10. "C16" and "C13" are rows of
`docs/plans/NUMBERS_OPEN_POINTS.md`. "Finding 4.2", with no other name, is a finding of
`docs/reviews/GUIDE_BLIND_READ.md`; "the triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`, and the end of section 9 says where each of its
nine gaps for this brief is met. "The older system" and "the newer engine" are the two old systems,
as the cards name them.

**Words.** These are not in guide section 2 and would go there first (H10). A **caller** is whatever
asks the door: the window, the command-line tool, a script, a plugin, an AI. A **way in** is a part
or an outside item that carries a caller's requests to the door: at step 4 the command-line tool,
and from step 10 the window. A **request** is the one thing a caller hands the door, its **kind** is
which sort of request it is, and an **answer** is what comes back. An **outcome** is which of three
an answer is: done, nothing to do, or a refusal. A **session** is one caller's use of one document
through the door, from making or opening it to closing it. A **state** is the document as it stands
after one given record. A **working state** is the document as it stands inside an open grouped
edit, before anything of it is kept. A **member** is one change inside a grouped edit, and
its **number** is its count in the grouped edit, from 1. An **undo step** is what one undo takes
back: one change, or one grouped edit; R7 calls it a step. A **written form** is a request spelled
out in characters, and a **field** is one named piece of a written form. The **counter** is
Document's count of the identities it has handed out (the Document brief's decision 1). "For real"
is the opposite of "as a trial run".

Five words are the Document and Record briefs' own, proposed there, and are used here as those
briefs use them. A **write** is one thing a change did to what is stored, with the earlier values
and the new. The **roll** is the save's list of actors. A **finding** is one thing Record found
wrong in a save file as it opened it. An undo step is **in force** when it has not been undone, or
has been redone since. A **word is owed** when Record has a new finding and will add nothing to the
file until its caller says "go on".

Four words carry one sense each here. *Part* is one of Verity's parts and nothing else; a piece of a
written form is a field. *Step* alone is a step of the build order; what an undo takes back is
always written "undo step", and the walk in section 5 has items. *Place* is a place in an order or
in a paragraph, as the Document brief has it; a member has a number, not a place. *State* has the
sense above only; what the Document brief calls a broken state is here "what Document's check finds
broken".

## 1. Decisions for the owner

Every item is **proposed**. Each gives the recommended answer, the reason, the cost and the other
choice, so that no other file is needed to rule. A decision in lettered parts may be ruled part by
part. All hold up step 4 unless the item names another step. Draft 1's numbers are kept, so its
blind read can still be followed; decisions 24 to 31 are new. The one-page table and the notes on
how to rule are in 1.1, after the list.

1. **Rule G2, with two checks (gap 1).** G2 is the rule the door exists to keep, and it is only
   proposed. Recommended: rule it, and add: "A caller reaches a document that can be changed only by
   a request to the door, and the door lends a document out only to be read. One request asked
   through two ways in gives the same answer and adds the same record." "The same record" means the
   same writes, actor, time handed in and names worked from; its number and its seal follow from the
   journal it joins, so two save files made alike through two ways in are equal byte for byte. Draft
   1's sentence began "Only the door holds a document that can be changed"; under the Record brief
   it is Record that holds it (decision 27), so the sentence now says what a caller can reach, which
   is true whichever part holds it. Reason: H8 checks which crate uses which, and would pass a door
   with a second path of its own. The newer engine held its one way in by a scan of its code (L86,
   L104). Cost: one scan of the door's public items (Rea 4) and one walk of every kind by two ways
   in (section 7), kept for good. Other choice: leave G2 as it stands, with H8 its only check. Cost:
   a second path passes the gate; the older system had five (L86).
2. **What a request is (gap 2).** Two parts.
   - (a) *One typed value, described once, in the door.* A change inside it is Document's own
     change, carried and not written out again. The door adds no written form and no saved form:
     what is saved is a record, which is Record's. Reason: the older request lived in five forms and
     was restated in full twelve times; ten ledger rows came from two forms disagreeing (L88). Other
     choice: each way in describes its own. Cost: those faults.
   - (b) *How the one written form is made.* At step 4 a request has exactly one written form, the
     command-line tool's, and it lives in the tool's crate. It is made from one table of data: each
     kind's name and, for each field, its name and its kind of value. One reader reads any line
     against the table and one writer writes any. Beside them each kind has one hand-written pair,
     which builds the typed request from the named values and takes it apart again. A walk over
     every kind, each way (Cli 4), holds every pair to the table. Cost: each kind is stated in the
     table and again in its pair, and every new kind of change touches both in the same commit.
     Other choices: a macro of our own that makes both from one statement, which needs a ruling
     (standard, section 5) and hides code from the reader and from the maps; or outside code that
     reads and writes typed values, which needs a ruling too (H14).
3. **Every request that adds a record names the state it was made against (gap 3).** A change, an
   undo, a redo, the opening of a grouped edit, adding or renaming an actor, and the word to go on
   (decision 16) each name a state. If the document is not at that state the request is refused as
   out of date, and nothing changes. Every answer names the state the document is then at. Reason:
   the older system refused a stale change everywhere, and its faults came where one path forgot to
   (P8-586, a splice that landed in the middle of a word); the newer engine left the check to each
   window request, two of its stale refusals had no test, and the one cause came out in five
   different sentences (L90, L91). Cost: a caller must read before it changes, and a change made a
   moment too late is refused, not merged. Other choices: (b) a request may name a state; cost: the
   careless caller overwrites. (c) None does; cost: every caller does. What the command-line tool
   asks of its own caller is decision 14(c).
4. **Three outcomes, and "nothing to do" (gap 2).** An answer is *done*, *nothing to do*, or
   a *refusal*; the table in 4.1 says which each kind can have. A request that would leave the
   document as it is makes no record, spends no undo step and moves no state, and its answer says so
   in words that differ from done. "Nothing" is judged in two places and nowhere else. Document
   judges one change (its Gen 2). Record judges the closing of a grouped edit: it is nothing to do
   when the members' writes, joined as Record joins them, leave none, so a grouped edit whose
   members cancel out makes no record. The door never compares two documents to find out. Reason:
   the older system once showed such a request as applied and lost a second click (P8-225), once
   spent a record on a move from 0 to minus 0 (P8-199), and once wrote an empty record after which
   the save never opened again (P8-580); the newer engine spends a record and an undo step on every
   one (L92). Cost: whether members that cancel out leave a write is Record's rule for joining
   writes, so a case for it is written from the Record brief. Other choice: refuse a request that
   does nothing. Cost: a caller that sets a value twice must treat a refusal as success.
5. **What a trial run promises (gap 4).** A trial run does everything the real request would do, by
   the same operation of Document and the same judgement of Record, and keeps nothing: the document,
   the counter, the journal, the state and every byte of the save file are exactly as before. Asked
   next at the same state, by the same actor, the real request gives the same answer, field for
   field, the identities it makes included; two fields differ, the one that says it was a trial and
   the state named (Tri 4). A trial may be of one change, of an undo or a redo, or of a whole
   grouped edit (C5, V6). It does not foretell the disk, and its answer never says "saved". Reason:
   the older trial once answered from its first checks alone and previewed seven built cases as
   accepted that the real change refused (P8-576); it reported no identities and never judged the
   saving layer (L93, L94). Cost: a trial costs what the change costs, and the door keeps the
   document from before, which is cheap only if the Document brief's Gen 13 is ruled as written. It
   also asks of Record a judgement that adds nothing (need 5 of Record, in section 2), which the
   Record brief's draft 1 does not yet offer. Other choice: separate, cheaper code that foretells.
   Cost: that fault, by construction.
6. **A grouped edit is all or nothing (gap 5).** It is opened, takes members, and is closed or
   abandoned. Members are worked on a working state that only the opener can read. Nothing reaches
   the journal while it is open. The first refused member ends it, and nothing of it is kept.
   Closing keeps every member as one undo step. A grouped edit does not hold another, and a document
   has at most one open. If the session ends first, it is abandoned. Reason: C9 and V6 already ask
   exactly this of a script and of an outside change. Seventeen acts of the older window were
   several requests each, and a refusal left the earlier ones standing (L96); its importers kept the
   first part of a refused import as one undo step and once answered as if it were whole (P8-602).
   Cost: an importer cannot drop one refused item and go on; section 8 says what step 12 would ask
   for instead. Other choice: a refusal leaves the grouped edit open and closing keeps what was
   taken. Cost: a half-made undo step is one forgotten check away, and "never half-made" can no
   longer be tested against every kind (X8).
7. **Undo and redo are requests to the door (gap 6). Not a choice of its own: it follows from
   decision 1.** The door passes each to Record and adds three things: the state check, the actor,
   and the refusal of either while a grouped edit is open. An undo names the undo step it takes
   back, and a redo names the undo step it brings back (Und 2). Reason: section 9 lets the window
   and the tool use only the door, and letting them use Record for undo is the second way in that
   decision 1 rules out. The older system once let an undo into an open group, and the save never
   opened again (P8-136).
8. **Making, opening, the copies, the roll, an asset's bytes and the word to go on are requests to
   the door (gap 6). Not a choice of its own: it follows from decision 1.** Each is a request the
   door passes to Record, adding the state check where decision 3 names it and nothing else. What
   Record finds on opening comes back in the opening's answer. There is no request to save at step
   4: under the Record brief's decision 3 a request that is done is already on the disk (section 2).
   Reason: as decision 7; the older system's paths of their own were chiefly these (L86).
9. **The actor (gap 10; R2).** Four parts.
   - (a) *Stated once.* A session states its actor when it starts, or states none. Every record the
     session adds names that actor, and no request changes it, but for (c). A session with no actor
     may read; a request of its that would add a record is refused (`no_actor`). An actor is a
     claim: nothing proves it before signing (V8, step 18). Reason: neither old system kept a maker
     in any record, so an import looked like a hand edit (L62, L64, L87). Other choice: every
     request names its actor. Cost: one more field in every request, and nothing ties the records of
     one sitting together.
   - (b) *Named by its entry on the roll.* This follows the Record brief's decision 12, which is not
     ruled: the save keeps a roll of actors, each with an identity, a kind and a name, and a record
     holds the identity. Making a project states a kind and a name, which become actor 1. A session
     that opens a save names an identity on the roll. A further actor is entered, and a name
     changed, by a request of its own, which adds a record like any other. Other choice: a session
     states a kind and a name, and the door finds the entry or adds one. Cost: two actors may share
     a name, so the door would be matching by name; and a record would be written because a session
     said who it was. If he rules the roll out, a session states a kind and a name and nothing is
     entered.
   - (c) *One exception: a grouped edit may name another actor.* The opening of a grouped edit may
     name an actor on the roll other than the session's, and the undo step it makes then names that
     actor. Reason: V6 records an accepted outside change with "the outside program as the actor",
     in a session a person started, and C8 records a script's results as a script's; both are
     grouped edits (V6, C5). Without this, and with one session for change to a document (decision
     31), step 5 could not record a script as a script. Cost: any caller can open a grouped edit in
     another actor's name; that is no more than (a) already allows, since every actor is a claim.
     Other choice: no exception. Cost: V6, C5 and C8 are each recorded under the person who started
     the session.
   - (d) *The command-line tool has no actor of its own.* A run names an actor by the option
     `--actor` and an identity on the roll; `new` takes `--actor-kind` and `--actor-name`. With no
     option a run can read, and anything that would add a record is refused (`no_actor`). Reason:
     the tool cannot tell a person from a program driving it, and a default actor would need an
     entry on the roll that nobody asked for. Cost: every run that changes carries one more word
     that proves nothing, X13's included. Other choice, which draft 1 recommended: with no option,
     the actor is a program named "command-line tool". Cost: under (b) the tool writes a record to
     the roll unasked, and a person at a terminal is recorded as a program.

   The kinds of actor are Record's list. Guide section 2 has five; the Record brief's decision 12
   proposes seven, adding an importer and Verity itself, which no caller may state.
10. **How a refusal is shown (gap 11; R10).** Two parts.
    - (a) *Its form.* A refusal is a value with four things: the part that owns the cause; a short
      fixed name; what is in the way; and one sentence. One cause has one name and one name has one
      sentence, made in one place by the part that owns the cause. The door passes a lower part's
      refusal on whole, under that part and that name, and adds only a member's number. A branch of
      the door that no request can reach returns a refusal under one fixed name of its own,
      `working_fault`, never a made-up answer and never another cause's name. Reason: this is the
      form he ruled for Numbers on 2026-12-10 (the Numbers brief's Gen 4; C16, "Yes, a refusal");
      here it is proposed for the door. The older system wrote 234 refusals by hand at its routes;
      one cause had two sentences there and five in the newer engine; two refusals each stood for
      every rule of another part; one gave the source file and line of a check as its cause (L90).
      Draft 1 had three things, and asked that one name have one cause across all parts. The part is
      added because the Document and Record briefs each have a `name_not_allowed`, and
      `does_not_fit` is a refusal in one and a finding in the other; so a name is the only one of
      its kind within its part, and not across them. Other choice: each way in words its own
      refusals. Cost: the 234, and the five sentences.
    - (b) *What a way in may add.* Every way in shows the part, the name, what is in the way and the
      sentence, unchanged. Around them it may show only what the same answer holds: a head such as
      "Refused:", the member's number, the state, and the words "Nothing changed", which every
      refusal makes true (Ref 9). It never swaps in a sentence of its own and never shows the name
      alone. Other choice: a head and nothing else, as draft 1 had it. Cost: the state and the
      member's number, which the caller needs next, must be asked for again.

    The sentences themselves are his to write; the builds use the plan's words until he does (C13).
11. **Reading (gap 12).** Three parts.
    - (a) *A read lends the session's whole document, as Document's own types,* to be looked at and
      not changed, with the name of its state. The door makes no second set of types for a document.
      Reason: the newer engine lent its project only for reading and had no stale-copy fault on the
      ledger. The older window kept a copy of its own, and sixteen faults came from that copy
      falling behind, fifteen ledger rows and one audit finding; a seventeenth, a ledger row that is
      still open (P8-747), foretold the same in the native window, where the code as it stands shows
      an empty page and not a stale one (L97 to L99; card 4 as corrected). Cost: every caller sees
      Document's types, so a change to them reaches every caller; the map shows it (M4). Other
      choice: the door's own reading types. Cost: a second statement of the document.
    - (b) *No pushed notice at step 4.* A caller learns of a change from the answer to its own
      request, which lists what was written, or by reading again. Other choice: the door tells every
      session. Cost: a thing with no user while a document has one session for change (decision 31).
    - (c) *A working state has a name no state has.* A read inside an open grouped edit names three
      things: the state the grouped edit was opened at, the grouped edit, and the count of members
      done so far. So nothing read from a working state can be kept as if it were read from a state.
      Reason: the older window's key for a held page needed a part for "which what-if layout is
      active", beside the document's fingerprint and the layout's revision (card 4, L98, as
      corrected); draft 1 gave a working state the bare name of the state it was opened at. Other
      choice: the bare name, and a mark on the read. Cost: a cache that keys on the name alone shows
      a trial's page for the real document.
12. **One program, and the hand-off at the start (gaps 7 and 8; finding 5.1).** The program is the
    one thing that runs. It makes the door, hands it to the command-line tool with the arguments,
    and exits with the tool's result. From step 5 the door's maker takes one value, the starting
    parts, with a named field for each part handed in: the script host at step 5, an engine at
    step 8. The door's crate describes what it asks of a script host, since the script host may use
    the door and not the other way round. At step 4 there is nothing to hand in, so the door's maker
    takes nothing and the starting parts are not built. Reason: an outside item may not name an
    engine, so the tool cannot make the door from step 8 on; and the standard forbids code "for
    later". Cost: step 5 changes one public item of the door, its maker, and with it the program and
    every test that makes a door; M4 points it out, and no caller changes. Other choice, which the
    triage recommends: build the script host's side at step 4, proved by a stand-in that the door's
    own tests supply, so that step 5 changes no public item of the door. Cost: a request to run a
    script, a question and a stand-in with no real user for one step; and what the question holds,
    its grants among it, waits on step 5's brief and on open rulings 8 and 15.
13. **An outside program's way in (gap 9; finding 4.2).** Until step 15 the one channel Verity
    offers and proves from outside the program is the command-line tool. Its commands, options,
    written forms, fixed lines, exit results and the names in them are published from the first
    release to a user (standard, section 9); until then a change to one needs only his word. Reason:
    G6 rules out a server, and X13 already says "through the command-line tool". Cost: at that
    release every spelling is frozen, and a later change to one needs a ruling on compatibility; so
    he rules the tables of 4.11 here and the two tables of decision 28 before the build. Other
    choices: a channel between two programs on one machine, built at step 4; cost: a second way in
    to build and prove. Or each outside item finds its own way; cost: G2. The Record brief's
    decision 20 says that a record another program adds to the save by the published rule is read
    like any other, if its seal follows on from the record before and its writes fit the document,
    since Verity cannot tell it from its own. The two stand together: the tool is the way in Verity
    offers and proves, and such a record is a fact about a file, guarded by Record on opening.
14. **What the command-line tool can do at step 4 (gap 13).** Eight parts.
    - (a) *Every kind of request can be reached through the tool,* and a test fails on a kind that
      cannot. Cli 19 says how each is reached: a kind that carries fields has exactly one written
      form, and the kinds that open and close things are done by the run itself. Reason: the older
      system had changes no way in could reach (P8-230, P8-500, and P8-564 with five rows like it),
      and tests that passed on prepared data the real way in never gave (P8-595). Cost: a written
      form for every kind of change Document offers, which is many. Other choice: a dozen named
      commands at step 4. Cost: the rest is reached only from tests, and steps 5 and 6 each add what
      they need by hand.
    - (b) *One run is one session:* it makes or opens one save file, asks, and closes. No run leaves
      a session or a grouped edit open. Other choice: a run that stays and takes requests one after
      another. Cost: a channel between programs, which decision 13 puts off.
    - (c) *The state is said, never assumed.* Every run that adds a record gives `--at`, with a
      state's name or the one word `opened`, which means "whatever state this run opens, unread".
      With neither, the run is not asked. Reason: draft 1 let a run with no state option name the
      state it opened, which is choice (b) of decision 3 for every program that drives the tool and
      forgets. Cost: a person types one word more; a program that passes `opened` can still
      overwrite, but only by saying so. Other choices: no such word, so that every run gives a full
      name, which is a record's number and its seal in 64 digits; cost: a person copies some 70
      characters for each change. Or draft 1's silent default; cost: that.
    - (d) *A file of written requests is run as one grouped edit,* all of it or none, and may hold
      changes only. Other choice: each line its own request. Cost: a refused line leaves the earlier
      ones standing (L96).
    - (e) *A change, an undo, a redo or a file can be asked as a trial run,* by one option. Other
      choice: no trial in the tool. Cost: C5's preview cannot be driven from the command line at
      step 5.
    - (f) *It prints in two forms:* words for a person, which are not published, and fixed lines for
      a program, which are. Both come from the same answer. Other choice: one form. Cost: a program
      reads sentences, or a person reads names.
    - (g) *It uses no outside code* (H14). Cost: the reading of its arguments and of written forms
      is written by hand. Other choice: an outside reader of arguments, by ruling.
    - (h) *One request is one argument.* The whole written request is handed to the tool as one
      argument, so the same characters serve on a command line and on a line of a file, and there is
      one reader. Cost: a person quotes the request once for the shell, and how is the shell's
      affair. Other choice: each field its own argument. Cost: the shell strips the quotation marks
      a text needs, so a command line and a file are read by two readers, and Cli 4's walk covers
      one of them.
15. **The exit results (gap 13).** Five numbers, in Cli 16: 0 answered; 1 refused; 2 not asked,
    because the command line or a file of requests could not be read as a request, a limit of
    decision 21 among the causes; 3 a file could not be read, made or written; 4 the save has a new
    finding and the word to go on is owed (decision 16). A trial run exits as the real run would.
    Where two hold, the first met in the order of Cli 2 decides. Reason: a program driving the tool
    (X13) must tell "your request was refused" from "your request never reached the door" from "the
    disk failed". The old command-line program used exits 0 to 16, where 1, 3 and 6 each meant two
    things (L100). Cost: five published numbers. Other choice: 0 and 1 only. Cost: the caller must
    read words to tell them apart.
16. **R9's one question when there is no window (gap 13).** Two parts. Both follow the Record
    brief's decision 10, which is not ruled: opening writes nothing; a save with a new finding still
    opens and can be read; and Record adds nothing to it until its caller gives one word, "go on".
    - (a) *The word is a request of its own.* The tool never waits for a key. A run that asks only
      to read is answered, and prints what Record found. A run that would add to the save is refused
      by Record and exits 4, with what Record found, and nothing is written. The author answers R9's
      question by one more run, the written request `go-on`. Reason: a tool that asks and waits
      hangs every program that drives it. Cost: two runs to go on after damage. Other choices: an
      option on any run that gives the word first; cost: a trial run or a read with that option
      writes to the save. Or go on without asking; cost: against R9.
    - (b) *The door never gives the word unasked, and at step 4 the tool does not either.* The
      Record brief has the door give it by itself after a crash's unfinished last write. Recommended
      here: a way in may; the door does not. At step 4 the tool does not, so a program learns that
      its last request was lost. Step 10's brief says whether the window does. Cost: after a crash,
      one run more. Other choice: the door gives the word itself whenever the one new finding is an
      unfinished last write. Cost: the first request after a crash writes to the save before it is
      judged, a trial run among them, or a trial answers otherwise than the real run.
17. **The project map is a command of the tool (gap 12; M7).** The tool writes the project map from
    a read, on request, to a file the caller names. The gate's map tool does not run it, and no
    project map is saved in the repository: M2 to M5 cover the three code maps. Reason: the map tool
    is the gate program, which uses no part; and a project map is of a project, not of the code.
    Cost: nothing in the gate shows a project's shape but the cases of Cli 25. Other choice, which
    draft 1 took: the map tool runs the tool. Cost: the program must be built before the gate starts
    (M2), a project file must be kept for it, and its time counts against B3. A third: a row in
    section 9 for the map tool. Cost: the whole core inside every Quick gate.
18. **The XHTML writer's crate and its rule (gap 14).** It is the XHTML exporter's own crate, an
    outside item, begun at step 4 and extended at step 13. Its rule: "The writer takes meaning only
    from what is stored as meaning, never from how a thing looks, and it reports whatever it leaves
    out." It is handed one read of a document, changes nothing and makes no record. The tool runs
    it, which needs decision 24(c). Reason: step 4 calls it a running proof, and a proof thrown away
    at step 13 stops running. The older writer read heading levels as stored, but its importers had
    set them from font size and from a style's name (L103). Cost: an exporter's crate exists nine
    steps before the other exporters. Other choice: a throwaway inside the tool. Cost: the proof
    ends at step 13, and the tool gains a job.
19. **What the writer carries at step 4, and how (gap 14; E2, D9 to D11).** The tables in 4.12,
    which rest on the Document brief's lists of roles, relations and text pointers (section 2).
    Three parts.
    - (a) *Headings.* A title is `h1`. Heading levels 1 to 5 are `h2` to `h6`. Level 6 is a `div`
      with `role="heading"` and `aria-level="7"`, the standard way past six. Other choice: levels 1
      to 6 as `h1` to `h6`, a title as `h1` too. Cost: a title and a first heading read alike.
    - (b) *One file for the project,* every docket a `section`, in the project's stored order of
      dockets (the Document brief's Gen 10). Other choice: one file to a docket. Cost: a reference
      from one docket to another becomes a link between files, and Xht 6's "names no other file"
      goes.
    - (c) *Left out at step 4, and reported where there is something to report:* the rows of Xht 16.
      For each row the other choice is to carry it at step 4, and the table gives what that would
      need: a later part, an open ruling, or a rule the guide lacks.
20. **The writer's proof, and no outside code (gap 14; H14, X7).** Two parts.
    - (a) *The proof is six checks* (section 7). Two documents alike in every stored meaning and
      unlike in look give the same bytes. Two alike in meaning and made in another order give the
      same bytes once identities are renumbered by first appearance. Each change of a stored meaning
      changes the bytes or the report. The file is well-formed, by a small check of our own. The
      file, read back, gives the list of meanings the proof document holds, a list written from this
      brief and not from the writer's output. And a saved expected file, which the owner opens in a
      browser once, as XHTML, before it is trusted. Reason: the first three alone pass a writer that
      puts each meaning in the wrong element, and a browser shows no difference for a wrong `id`,
      `headers`, `scope` or `lang`. Cost: a reader of our own in the tests, some hundreds of lines.
      Other choice: draft 1's three checks. Cost: that.
    - (b) *No outside code.* The writer writes its characters itself, through one escaping function,
      and the tests check them themselves. Other choice: an outside checker of XHTML in the tests,
      by ruling. Cost: outside code in the workspace for one test; it would check more of XHTML's
      own rules than our check does.
21. **Limits that are choices.** Each is one named number in one place, and each can be widened
    later without stranding a document; a narrower one would need a ruling once the tool is
    published (decision 13). A test of a limit hands in a small one. Each row may be ruled alone.

    | | Thing | Limit | Where the number comes from |
    |---|---|---|---|
    | (a) | One written request | 1 to 67,108,864 bytes | Worked below |
    | (b) | A file of written requests | 1 to 1,000,000 requests | A choice |
    | (c) | A file of written requests | 1 to 1,073,741,824 bytes | Record's limit for one record |
    | (d) | Members of a grouped edit | None of the door's own | Record's limits (Ged 10) |

    For (a): 67,108,864 is 2^26. Two values of the Document brief set it (its decision 23). One
    piece of extension data, 16,777,216 bytes, is 33,554,432 characters when written in hexadecimal
    (Cli 5). A source's 65,536 part names of 200 Unicode scalar values each, at four bytes to a
    scalar value, are 52,428,800 bytes, and 52,625,408 with their quotation marks and spaces. 2^25
    is 33,554,432, which holds neither with the rest of its request, so 2^26 is the first power of
    two that holds either. A paragraph of 1,000,000 items, each written by number at ten bytes, is
    10,000,000 bytes and fits. This is worked from the Document brief's draft 3; when the table of
    decision 28(a) is written, any one change that could carry more raises the limit before the tool
    is published. No operating system's command line carries a request near this size, so a long one
    comes in a file. For (c): under the Record brief's decision 2 a grouped edit is one record, and
    no record may pass 1,073,741,824 bytes (its decision 23). An actor's name has no limit of the
    door's: it is Record's, 1 to 200 Unicode scalar values.
22. **A pointer, not a decision: new terms for section 2, and guide wording that would follow.**
    Terms: *caller*, *way in*, *request*, *kind*, *answer*, *outcome*, *session*, *state*, *working
    state*, *member*, *undo step*, *written form*, *field*, *counter*. Wording: G2 (decision 1); a
    rule for a trial run in section 8, which names an undo and a redo as well as a change and a
    grouped edit (5); R7 (6); R2 and section 2's "actor" (9); R10 (10); section 9's table and notes,
    for the program, the hand-off, the outside channel, "plain types" and the tool's use of other
    outside items (12, 13, 24); O11 (13); M2 and M7 (17); E2 and a rule for the writer (18); F4 (gap
    15). The brief writer may not edit the guide, so the lead drafts these when he rules.
23. **Accepting what a trial run showed (V6, C5, O7). Holds up steps 5 and 15, not step 4.** Each of
    those rules shows a change first and makes it only if it is accepted. Recommended: the door
    holds nothing between the two. The caller asks for the same members again, for real, naming the
    trial's state: Tri 4 then promises the answer that was shown, and Sta 2 refuses if the document
    has moved. Where something other than the caller made the members (a script, the comparison of
    V5, a package), the answer to that request, trial or real, lists the members themselves, so
    accepting never runs their maker a second time and Tri 4 holds for that kind too. In the tool
    that is a file of written requests with the state option (Cli 7, Cli 9), which is also how a
    gate with no person accepts (X15). Reason: a script granted a clock (C7) could do something on
    its second run that the author never saw. Other choice, which the triage recommends: the door
    keeps a held grouped edit that can be listed, accepted or refused later. Cost: something new to
    keep, in the door for one session, or in the save file between two runs of the tool, where it
    would be Record's to hold and a published thing. Step 4 builds only Tri 4 and Cli 7; the briefs
    of steps 5 and 15 carry the rest, with O7's check that a plugin does not replace what a person
    last wrote (the triage's gap 6).
24. **What a caller may use of the parts below the door (gap 12; finding 0.2).** Section 9 lets a
    caller use the door and "the plain types of Numbers and Document". It does not say what a plain
    type is, and it lets an outside item use no other outside item. Three parts.
    - (a) *Numbers and Document.* Recommended wording for section 9: "A plain type is a public type
      of Numbers or Document, with every operation on it that changes no document the door holds.
      Any part may use these." So a caller reads what it was lent as Document's own types, and may
      ask Document's questions of it: a format's answer, a formula's answer, a page's number. Other
      choice: the door restates each question as a kind of read. Cost: every question stated twice,
      and more kinds in every table here.
    - (b) *Record.* Recommended: no caller uses Record. Five things of Record's reach a caller, and
      the door hands each over as a plain value of its own: the name of a state, an entry of the
      list of undo steps, an entry of the roll, a finding of the opening's report, and a refusal.
      Reason: H8 then still shows, crate by crate, that nothing but the door can open a save. Cost:
      five small things stated twice. Other choice: section 9 adds Record's plain types. Cost: the
      tool's crate may then use Record's, and only a scan of every call could show that it never
      opens a save itself.
    - (c) *The command-line tool runs other outside items.* Recommended wording for section 9's
      table: "The command-line tool may also use the outside items it runs." At step 4 that is the
      XHTML writer; at step 6 the package installer. Other choice: the program hands the tool each
      one at the start. Cost: a seam with one user, and logic in the program, which section 9 says
      has none.
25. **How a line of a file names what an earlier line made.** No change takes an identity from its
    caller (the Document brief's Gen 11), and a file is written whole before any line of it runs.
    Recommended: in a file, where an identity is wanted, a line may write `made:L:N`: the Nth thing
    made by request L of the same file, both counted from 1, L being an earlier request. The tool
    puts the identity in as the grouped edit runs, from the answer to that member; the order of what
    one change makes is fixed (the Document brief's Idn 8). Reason: without it line 2 of a file can
    only guess the identity line 1 will make, which is the made-up identity of an old fault
    (P8-195). Cost: one more spelling, allowed only in a file. Other choice: run a trial first and
    write the identities in by hand. Cost: the file must already be whole to be tried, and the
    identities are right only at one state.
26. **The door's own causes and outcomes are closed lists (R10).** The door refuses for six causes
    of its own and no others: a grouped edit is already open; not while a grouped edit is open; no
    such grouped edit is open; no actor; out of date; and the working fault of decision 10(a). The
    table in 4.9 gives each its name and what is in the way, and the table in 4.1 gives every kind
    of request its outcomes. Every other refusal a caller meets is Numbers', Document's or Record's,
    under its own part and name. Reason: draft 1 had three causes, and its blind read found four
    requests that none of them fitted. Cost: six published names and their sentences. Other choice:
    fewer, wider names. Cost: one name for two causes, which decision 10 rules out.
27. **Which part works a change that is kept (with the Record brief; P4 of draft 1).** One question
    for both briefs. The Record brief's draft 1 has Record hold the document and put each change to
    Document itself when a record is added. Recommended: the same. The door works a member, to
    answer it and to show the working state, on a document it keeps beside the real one; at the
    closing it hands Record the members in order, and Record works them again on the real document
    and adds one record. A trial run asks Record for its judgement without the adding. Reason: one
    part alone alters the document that is kept, and what Record hands out is always what the save
    file would build. Cost: every member of a grouped edit is worked twice, once to answer and once
    to keep. The two must agree, which holds because a change of Document's is worked the same way
    every time (its Gen 6 and Idn 8), and Ged 12 checks it. Other choice: the door works every
    change and hands Record the writes, and Record only checks that they fit. Cost: before it trusts
    what the writes leave, Record must run Document's whole check on it (the Document brief's
    decision 39), one walk of the document for each change. The door's statements in section 4 hold
    under either answer; its plan does not.
28. **The published face of the tool: what is ruled here, and two tables before the build.** Ruled
    here, in 4.11: the commands, the options, how a value is written, the fixed lines, the tool's
    own causes and the exit results. Not ruled here, because they are named from another part's
    plan: (a) the written name of each kind of change and of each of its fields, which the door's
    planner takes from Document's ruled plan by the rule of Cli 3; and (b) the form that prints one
    thing in full, which follows the table of every kind of thing that the Document brief's Gen 12
    has its planner write. He sees both tables before the build. Reason: the blind read found that
    draft 1 left every spelling to the planner while decision 13 published them all. Cost: one more
    thing for him to read before step 4 is built. Other choice: fix the names of changes here. Cost:
    this brief would name Document's changes before Document's plan does, and the two would differ.
29. **What a request says it was worked from (R2, R4; with the Record brief's decision 8).** R2 has
    each record name what it reads, and R4 refuses an undo when a later record stored a result
    worked out from the thing. Document says what each change read (its Gen 4). What a caller read
    before it asked, only the caller knows. Recommended: a request that adds a record may carry a
    list of things, by identity, that the caller worked from; the door passes it to Record unchanged
    and adds nothing of its own. Reason: a script that reads a value and writes a caption from it
    has worked from the value, and no part but the script knows it. Cost: a caller that leaves the
    list out weakens R4 for its own records: an undo goes ahead that a careful caller would have
    stopped. Other choice: the door counts everything a session read since its last request as
    worked from. Cost: a read lends the whole document (decision 11), so every record would be
    worked from every thing, and every undo out of turn would be refused.
30. **The time in a record (with the Record brief's decision 13).** That decision, not ruled, has a
    record carry the time its caller hands in, or none, and has Record read no clock. Recommended:
    the door reads no clock either. A request that adds a record carries the time, in whole seconds,
    or none. The command-line tool reads the machine's clock once, at the start of a run, and uses
    that time for every record of the run, unless the run gives `--time` or `--no-time`. Reason: the
    door then gives the same answer and the same record on every run, which decision 1's second
    check needs, and a test states the time it expects (X5, X12). Cost: a caller can state any time;
    like the actor, it is a claim. Other choice: the door reads the clock. Cost: a core part that
    differs from run to run, and a check of decision 1 that must leave the time out. If he rules
    that a record carries no time, the field and the two options go.
31. **Sessions and documents at step 4.** One door serves any number of documents at once, each in a
    session of its own. A save file has at most one session open for change, in this program or
    another; Record's lock holds that (its decision 22, not ruled). Sessions opened for reading are
    not limited. Reason: nothing at step 4 needs two sessions for change on one document, and what
    several would see of each other is a question for step 10 (the window and a script) and step 17
    (shared work). Cost: until then the window and a script cannot both change one open project.
    Other choice: one door, one document. Cost: a test cannot hold two documents side by side
    through one door, which the writer's proof does; and the door's public face would change at
    step 10.


### 1.1 The rulings on one page

A letter is a part that can be ruled alone. "Follows" means the item is not a choice of its own.

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | Is G2 ruled, with two checks? | Yes | H8 alone checks it |
| 2a | What is a request? | One typed value, in the door | Each way in has its own |
| 2b | How is the written form made? | One table; one pair to a kind | A macro, or outside code |
| 3 | Must a request name its state? | Yes, if it adds a record | It may; or none does |
| 4 | A request that changes nothing? | "Nothing to do"; no record | Refuse it |
| 5 | What does a trial promise? | The real answer; keeps nothing | Cheaper code that foretells |
| 6 | A refused member of a grouped edit? | Ends it; nothing is kept | The rest may still be kept |
| 7 | Undo and redo through the door? | Yes | Follows from 1 |
| 8 | Opening, copies, the roll through it? | Yes | Follows from 1 |
| 9a | When is the actor stated? | Once, as a session starts | With every request |
| 9b | How is it named? | By its entry on Record's roll | By kind and name |
| 9c | May a grouped edit name another? | Yes | No |
| 9d | The tool's actor with no option? | None: it may only read | A program, "command-line tool" |
| 10a | A refusal's form? | Part, name, in the way, sentence | Each way in words its own |
| 10b | What may a way in add? | Head, member, state, "Nothing changed" | A head only |
| 11a | What does a read lend? | The document, as Document's types | Types of the door's own |
| 11b | A pushed notice of a change? | Not at step 4 | The door tells every session |
| 11c | A working state's name? | Its own, of three things | The opening state's name |
| 12 | The hand-off at the start? | Built from step 5; none at step 4 | Built now, with a stand-in |
| 13 | An outside program's way in? | The command-line tool alone | A channel between programs |
| 14a | What can the tool reach? | Every kind of request | A dozen named commands |
| 14b | One run? | One session | A run that stays open |
| 14c | The state in a run? | Said: a name, or `opened` | A name always; or assumed |
| 14d | A file of requests? | One grouped edit | Each line its own request |
| 14e | Trial runs in the tool? | By one option | None |
| 14f | What it prints? | Words, and fixed lines | One form |
| 14g | Outside code in the tool? | None | An outside reader, by ruling |
| 14h | A request on the command line? | One argument | An argument to a field |
| 15 | The exit results? | Five: 0 to 4 | 0 and 1 only |
| 16a | R9's question with no window? | A request of its own, `go-on` | An option; or never asked |
| 16b | Who gives the word unasked? | Never the door; not the tool | The door, after a crash |
| 17 | The project map? | A command of the tool, on request | The gate's map tool runs it |
| 18 | The writer's crate? | The exporter's own, begun now | A throwaway in the tool |
| 19a | Headings? | Title `h1`; levels from `h2` | Levels 1 to 6 as `h1` to `h6` |
| 19b | How many files? | One for the project | One to a docket |
| 19c | Left out at step 4? | The rows of Xht 16 | Carry a row now |
| 20a | The writer's proof? | Six checks | Draft 1's three |
| 20b | Outside code in its tests? | None | An outside checker, by ruling |
| 21a | One written request? | Up to 67,108,864 bytes | Another number |
| 21b | Requests in a file? | Up to 1,000,000 | Another number |
| 21c | Bytes in a file? | Up to 1,073,741,824 | Another number |
| 21d | Members of a grouped edit? | No limit of the door's | A limit of the door's |
| 22 | Terms and guide wording | A pointer | Follows from the rest |
| 23 | Accepting what a trial showed? | Ask again, for real | A held grouped edit |
| 24a | What is a "plain type"? | Types and questions; no change | The door restates each question |
| 24b | May a caller use Record? | No; five values of the door's | Record's plain types too |
| 24c | May the tool run the writer? | Yes | The program hands it over |
| 25 | Naming what an earlier line made? | `made:L:N` | A trial first, by hand |
| 26 | The door's own causes? | Six, a closed list | Fewer, wider names |
| 27 | Which part works a kept change? | Record, as its brief has it | The door; Record checks fit |
| 28 | Where are the tool's spellings ruled? | Here, and two tables later | All of them here |
| 29 | What was a request worked from? | The caller may say | All that the session read |
| 30 | The time in a record? | Handed in; the door reads no clock | The door reads the clock |
| 31 | Sessions on a document? | One for change | One door, one document |

- **Only he can answer these,** because each decides what an author or an outside program meets, and
  no card settles it: 9 (who is recorded, and what a run with no actor may do), 13 (what is
  published, and when), 14c and 14h (what a person types), 16 (what R9's one question is at a
  command line), 19 (what the first XHTML holds), 23 (how a preview is accepted) and 31. The
  sentence of every refusal is his too (C13).
- **Ruled with another brief, once for both:** 27, 29 and 30 with the Record brief's Add 2 and its
  decisions 8 and 13; 9b with its decision 12; 13 with its decision 20; 16 with its decision 10.
- **Rule these first,** because others hang on them: 1 before 7, 8, 11 and 24; 27 before 5 and 6; 2
  before 14 and 28; 3 before 14c; 10 before 26.
- **Defaults he can let stand:** 2b, 11b, 14b, 14e to 14g, 15, 17, 20, 21, 25, 26 and 28.
- **Pairs that draft 1 could not rule together, and how each now stands.** Decision 1 no longer says
  which part holds the document, so it stands beside 27. Decision 3 stands beside 14c, which assumes
  nothing. Tri 4 names its two differing fields, so decision 5 stands beside 23. Decision 9c lets a
  script be recorded as one, beside 14a. Decision 4 says what a grouped edit that cancels out does,
  beside 6. Decision 12 and Beg 2 now say the same. Decision 24 makes 11 and 18 agree with
  section 9. Decision 14h gives the one written form one carrier, beside 2. Decision 21 says a long
  request comes in a file.

## 2. Where this brief leans on other briefs

**On the Numbers brief: all ruled.** Every decision of the Numbers brief was ruled on 2026-12-10, so
nothing in this list can still go the other way.

- *G1 and N3:* a double reaches a record only through one named rounding, which is in Numbers. Req 7
  rests on it: no request carries a double.
- *The Numbers brief's Gen 4:* a refusal is a returned value with a short fixed name. Decision 10(a)
  and Ref 3 pass Numbers' refusals on under those names.
- *C16, ruled "Yes, a refusal":* a branch no input can reach returns one refusal of its own, never a
  made-up value. Decision 10(a) proposes the same form for the door. The name `working_fault` is the
  lead's proposal, there and here, and the words are the owner's.
- *The Numbers brief's decision 4:* what a rounding lost is an exact fraction of one step, or a
  mark. Whether a request may carry a loss is P16; the form of a loss is no longer open.
- *N1:* a length is a whole number of units. Cli 5 writes it so.

**On the Document brief (draft 3; nothing in it is ruled).** Each line gives the decision in words,
what here leans on it, and what changes here if he rules the other way.

- *Decision 1: every thing has a lasting identity, a whole number from one counter, and every
  pointer holds identities.* Req 5, Rea 7, Cli 5, Xht 8. Otherwise: things are named another way,
  and every `id`, every written identity and `made:L:N` follow.
- *Decision 38, as recommended: a change hands back its writes and what it read.* Req 5, Chg 2,
  decision 29. Otherwise (a reverse change): an answer lists what was written from the second list
  that choice keeps, and Und 6 is redrafted, since an undo could then do nothing.
- *Decision 35: one fixed name for one cause, and a refusal names one thing.* Decision 10, Ref 1 to
  Ref 3. Otherwise: Ref 1's "what is in the way" follows Document's form.
- *Gen 1 to Gen 3: a refused change alters nothing; a change has three outcomes; no change leaves
  anything broken.* Req 6, Req 9, decision 4, Ged 4. Otherwise: the door would need checks and a way
  back of its own.
- *Gen 11 and Idn 8: no change takes an identity from its caller, and what one change makes is
  numbered in a fixed order.* Tri 4, Tri 8, decision 25. Otherwise: a trial cannot promise the
  identities, and `made:L:N` has no fixed N.
- *Gen 13: a caller may keep the document from before a change, cheaply.* Decision 5, Ged 3.
  Otherwise: each trial and each grouped edit copies the document whole, and the counts of section 7
  are cut.
- *Decisions 16, 18, 34 and 42: the closed lists of roles, relations, cell roles and text pointers,
  and a stored reading order in which a thing just made is not listed until a caller lists it.* All
  of 4.12, and item 3 of the walk. Otherwise: the tables of Xht 11 and Xht 16 are redrawn.
- *Gen 10: the order of a project's dockets is stored.* Xht 10; decision 19(b). Draft 1 of this
  brief carried this as open; draft 3 of the Document brief states it. Otherwise: the writer has no
  stored order for dockets, and Xht 10 is redrafted.
- *Decision 17 and Fmt 4: the language is a format, and every format has an answer at every item.*
  Xht 12. Otherwise: language needs a rule of its own.
- *Decisions 19 and 30: a value's six types, a decimal's power of ten, and the three ways to show a
  value.* Xht 17. Otherwise: the spelling of a shown value is redrawn.
- *Decision 31: making a project takes every starting value from its caller.* `new` in 4.11; item 1
  of the walk. Otherwise: `new` takes fewer fields.
- *Decision 23: the limits.* Decision 21(a), for a piece of extension data, a source's part names
  and a paragraph; section 7, for a table of 65,536 cells and nine list levels. Otherwise: those
  numbers follow his.
- *Decision 22(a): Document is handed an asset's fingerprint and works none out.* The kind "take in
  an asset's bytes" (Req 2). Otherwise (Document works the fingerprint out): the fingerprint in that
  kind's answer is Document's, and the kind is redrafted.
- *Decision 39: a stored state, and one check that turns it into a document.* Not used by the door
  under decision 27 as recommended; used for every change under its other choice.

**Four things the door needs of Document.** The last is not in its draft 3.

1. A change that takes a document and hands back the changed one, its writes and what it read; or
   nothing to do; or a refusal that names its cause, one thing, and one sentence made in Document.
2. The questions of Rea 5, asked of a document that was lent.
3. One spelling of a thing as its identity, kind, own values and lists (its Gen 12), for Cli 23 and
   decision 28(b).
4. A list of every kind of change that a test can walk, with one example of each. The test of Cli 3
   takes its list from there and never from the tool's own table (X8). If Document offers none, the
   case writer keeps the list by hand, and "every kind" is then only as true as that list.

**On the Record brief (draft 1; nothing in it is ruled, and it is being revised).**

- *Decision 1: a record holds writes, never an instruction to be worked again.* Und 6. As Document's
  decision 38.
- *Decision 2: a grouped edit is one record, whole or absent.* Ged 5, decision 21(c), item 4 of the
  walk. Otherwise (the lead's choice, several records under one group mark): Ged 5 reads "under one
  group mark", limit (c) goes, and a closing moves the state on by as many records as members were
  done.
- *Decision 3: a record is on the disk before its request is answered.* No request to save (decision
  8); Cli 2; Cli 13. Otherwise (records kept in memory, and the whole file written at each save):
  saving is a kind of request again; the tool saves after a request done for real; a refused save
  exits 3 with "nothing was saved"; and a done answer can be followed by a save that fails, so the
  door needs an answer for a record that reached no disk.
- *Decision 4: bursts of typing.* Not used at step 4 (section 8). The count for an open burst in a
  state's name is then always 0.
- *Decision 5: a snapshot is a record, and one that is due is added straight after the record that
  made it due.* Sta 4, Sta 8. Otherwise: nothing here changes while a snapshot is added only with a
  record that a request added.
- *Decision 8: an undo names a change record in force, and a redo one that is not; the refusals of
  each.* Und 2, Und 3, items 8 and 9 of the walk. Otherwise (a redo names the undo record): Und 2
  and the written form of a redo follow.
- *Decision 10: opening writes nothing; what is found has fixed names; one word, "go on", before
  Record adds anything to a file with a new finding.* Ses 6, decision 16, exit 4, Sta 8. Otherwise
  (the lead's choice, open as far as the last good record): the word and exit 4 may go, and decision
  16 is redrafted.
- *Decision 11: the clean copy is a new project, with a new identity, under a new name.* The kind
  "clean copy" (Req 2); `--project`. Otherwise (a copy that carries the original's identity):
  `--project` is not taken for a clean copy.
- *Decision 12: the roll, and seven kinds of actor.* Decision 9(b), Ses 3, Rea 9. Otherwise: as 9(b)
  says.
- *Decision 13: a record carries the time handed in, or none.* Decision 30, Req 10. Otherwise: as
  decision 30 says.
- *Decision 14: what a maker was given.* Not carried at step 4; step 5 adds it (section 8).
- *Decision 20: a record another program adds by the published rule is read like any other.*
  Decision 13 says how the two stand together. Otherwise (no other program may add records): nothing
  here changes.
- *Decision 22: the operating system's own lock; a second opening for change is refused, and an
  opening for reading is not.* Ses 2, decision 31. A run that is killed frees such a lock, so no
  save is stranded (R9). Otherwise (a file whose presence is the claim): a killed run strands the
  save, which is an old fault (P8-613, P8-653).
- *Rec 10: the name of a state is the number of the last record, its seal, and a count for an open
  burst.* Sta 1, Cli 9. Otherwise: the written form of a state follows.
- *Add 2 and Gen 2: Record holds the document and puts each change to Document.* Decision 27.
  Otherwise: its other choice.

**Fourteen things the door needs of Record.** The Record brief's draft 1 offers each, but for the
three marked.

1. To make a save file for a new project, from its starting values, its identity, its first actor
   and a time: whole, or not at all.
2. To open a save file for change or for reading, writing nothing, and hand back the document, the
   roll and what it found.
3. To lend the document it holds, as Document's own type, to be read.
4. The name of the present state, and whether two names are equal.
5. To add one change, or the members of a grouped edit in order, with the actor, the time and the
   names worked from; and to answer done, with the record's number and its writes, or nothing to
   add, or a refusal. And the same as a judgement, which adds nothing and keeps nothing. *The
   judgement is not in draft 1.*
6. To undo and to redo a named change record; and each as a judgement. *The judgement is not in
   draft 1.*
7. The list of change records, each with its number, actor, time, whether it is in force, and the
   names it wrote.
8. To add an actor to the roll, and to change an actor's name.
9. To take the word to go on.
10. To take in an asset's bytes, and answer their fingerprint and count.
11. A full copy and a clean copy, each under a new name.
12. To close, and free the lock.
13. For every refusal and finding: a fixed name, what is in the way, and one sentence made in
    Record. *Draft 1 gives the names and what each names; it does not say where the sentences are
    made.*
14. That an adding judges in this order: Document's refusal of a change; nothing to add; Record's
    own causes; the disk (Req 6).

**Three places where the two briefs differ today.** The Record brief has the door give the word to
go on by itself after a crash; decision 16(b) here says a way in may, and the door does not. The
Record brief says the door hands Record what Document handed back; under decision 27 as recommended
the door hands Record the changes, as that brief's own Add 2 has it. And it has seven kinds of actor
where the guide has five; decision 9 follows whichever is ruled.

**Open rulings that come first.** Section 24 of the guide sets none against step 4, but the door is
built on Record (rulings 3, 5, 6, 11 and 14) and on Document (ruling 7). The two briefs carry them;
none is this brief's to ask.

## 3. What the four crates hold, and what they do not

**The door** (section 9; G2): sessions; requests and answers; the state check; grouped edits and
their working state; trial runs; passing undo, the roll, the copies, an asset's bytes and the word
to go on to Record; its own six refusals; and, from step 5, the description of the starting parts.
It uses Numbers, Document and Record at step 4, and no outside code. It has no numbers of its own:
it computes nothing, rounds nothing and reads no clock.

**The command-line tool** (an outside item): reading its arguments; the one table of written forms;
running one session; one module that prints; its own causes; the exit results. It uses the door, the
plain types of Numbers and Document, and the XHTML writer (decision 24).

**The XHTML writer** (an outside item): turning one read of a document into characters, and its
report. It uses the plain types of Numbers and Document, asks Document's questions, and uses no
doubles at step 4. It is handed what it reads and does not ask the door itself.

**The program:** makes the door, starts the tool, and has no logic of its own.

**Not in these crates, and why:**

- What a document may hold, every check on a change, the writes a change hands back, formulas'
  answers: Document. Records, the journal, seals, undo's rules, the roll, the save file, what is
  found on opening and the word to go on: Record. The door adds no rule about a document's contents
  (Req 9).
- Running a script, and the first script of C5: step 5. Lines of text and where things sit: steps 8
  and 9. Outer boxes and baking: step 7. The door takes each in at that step.
- The window, the selection, a drag before release, quick answers, bursts of typing: step 10.
- Importers (step 12), the other exporters (step 13), the reader's view (step 15), shared work (step
  17), the AI connector and signing (step 18).


## 4. The behaviour

Statements are numbered so a case can cite them, and draft 1's labels are kept for the same
subjects; section 10 says which changed. Names of types and operations are the planner's. The names
a caller or a program can see are not: the fixed names of refusals, the tool's commands, options,
lines and causes, and the writer's report names are given here, and a new term goes into guide
section 2 first (H10).

### 4.1 Every request (G2)

- **Req 1.** A caller asks the door by a request made in a session, and always gets an answer. A
  caller reaches a document that can be changed in no other way.
- **Req 2.** The kinds of request are a closed list, and each has only the outcomes the table gives
  it. "All three" is done, nothing to do, or a refusal.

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
| A full copy; a clean copy | No | Done; refusal |

  A read is done when it lends. Going on is nothing to do when no word is owed. An asset's bytes are
  nothing to do when the save already holds them; the answer gives their fingerprint and count
  either way. Renaming an actor to the name it has is whatever Record answers, which its draft 1
  does not say (P18).

- **Req 3.** A request is one typed value, described once, in the door. The change inside it is
  Document's own, not a second statement of it (L88). The value is so made that a request which
  cannot be meant cannot be written: a change names a state and says whether it is for real or a
  trial, or it names a grouped edit and says neither (standard, section 4).
- **Req 4.** An answer has one of three outcomes: done, nothing to do, or a refusal (Ref 1). It
  always names a state (Sta 3).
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
  meets it. The door checks nothing about a document's contents, and no way in adds a check that
  another lacks. The older window refused what its server allowed, and asked a question the server
  never asked (L89; P8-349, P8-663).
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

- **Sta 1.** A state is the document as it stands after one given record, or before the first.
  Record gives each state its name, and two names are equal only when the journals up to them are
  equal. The door only asks whether two names are equal.
- **Sta 2.** A request of a kind that the table of Req 2 marks names the state it was made against.
  If that is not the document's present state, the request is refused as out of date; the refusal
  names both states; nothing changes. No request is ever brought up to date and applied anyway (L91;
  P8-586).
- **Sta 3.** Every answer names a state: the one the document is at when the answer is given. After
  a refusal, nothing to do, a read, a trial run or an abandoned grouped edit, that is the state from
  before. An answer given inside an open grouped edit names the working state instead (Rea 3).
- **Sta 4.** The state moves when a record is added, and never otherwise. A done change, a closed
  grouped edit, an undo, a redo, an added actor and a renamed one each add one record. In the same
  request Record may add a snapshot of its own straight after, or a snapshot after a repair on the
  word to go on; the answer names the state after everything the request added. A read, a trial run,
  a refusal, "nothing to do", an abandoned grouped edit, an asset's bytes, a copy, an opening and a
  closing move nothing.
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
  a formula's answer, the answer for a format at an item, what a pointer shows, which notes have
  lost their target, and which references cite nothing. The door stores none and restates none. A
  page's number is a count in the stored order of pages and needs no placing. Outer boxes come at
  step 7 and settled lines at step 9.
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
  or a trial, and may name an actor on the roll other than the session's (decision 9c). The answer
  gives the grouped edit a name: a count, from 1, of the grouped edits opened in the session, never
  used twice. A document has at most one open. Opening a second is refused, and the first stays as
  it was (L95). Opening one with no actor to name is refused at the opening (`no_actor`).
- **Ged 2.** Its members are changes that name it. While one is open these are each refused, and the
  grouped edit stays as it was: an undo, a redo, a change that names a state, adding or renaming an
  actor, the word to go on, an asset's bytes, and either copy (P8-136). A read is taken (Rea 3).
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
  on the Record brief's decision 1. The older system once wrote an empty record for an undo whose
  reverse did nothing, and the save never opened again (P8-580).

### 4.9 Refusals (R10)

- **Ref 1.** A refusal is a value with four things: the part that owns the cause, which is Numbers,
  Document, Record or the door; a short fixed name; what is in the way; and one sentence. What is in
  the way is nothing, or one of these: a thing, by identity; a record, by number; the two states; a
  grouped edit, by name; a limit, by name. A member's refusal holds the member's number beside it.
- **Ref 2.** The sentence for a fixed name is made in one place, by the part that owns the cause.
  One name has one sentence. Each sentence is on one line of the source (standard, section 6).
- **Ref 3.** The door passes a lower part's refusal on whole, under that part and that name. It
  never gives two causes one name and never renames one. Where Record refuses because Document
  refused a change, the caller is given Document's refusal.
- **Ref 4.** The door adds one thing only: a member's number (Ged 4).
- **Ref 5.** Every way in shows the part, the fixed name, what is in the way and the sentence,
  unchanged. Around them it may show only what decision 10(b) lists. It never swaps in a sentence of
  its own, and never shows the name alone. Of 48 places where the older window showed a refusal, 29
  had a sentence of their own to fall back on (L100).
- **Ref 6.** What a way in turns away before asking the door is not a refusal of the door. It has
  its own name, says the door was not asked, and never borrows a refusal's name (Cli 20).
- **Ref 7.** Within one part, one cause has one name and one name has one cause; each part's brief
  holds that for its own list. Across parts a name is told apart by its part. The door's six names
  match no name in the Numbers brief, nor in the Document and Record briefs as they stand (X8).
- **Ref 8.** No refusal gives a source file, a line number or a debug form of a value as its cause
  (L90).
- **Ref 9.** The answer that carries a refusal names the unchanged state (Sta 3), which is how a
  caller knows nothing moved.
- **Ref 10.** A branch of the door that no request can reach returns the refusal `working_fault`
  (decision 10a). No case reaches it through the door's public face; a planted fault shows that it
  is what is returned, and not a made-up answer.

The door's own causes, each one fixed name, in the order of naming: where two hold, the one higher
in the table is named. The names are published (standard, section 9).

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
reached a point it should never reach." Every other refusal a caller meets is Numbers', Document's
or Record's, under its own part and name.

### 4.10 The start (section 9)

- **Beg 1.** The program makes the door once, when it starts. Nothing else in a running Verity makes
  one. A part's own tests make their own.
- **Beg 2.** From step 5 the door's maker takes one value, the starting parts, with a named field
  for each part handed in, written out at the call (standard, section 5). At step 4 the maker takes
  nothing, and no such value is built (decision 12).
- **Beg 3.** An engine is handed in as an answerer of the text seam's question, the real engine or
  the stand-in. The door never learns which and never names either (section 9; S3, S8). This field
  is built at step 8.
- **Beg 4.** The script host is handed in as an answerer of a question that the door's own crate
  describes. What the question and its answer hold waits on step 5's brief; this brief fixes only
  where they live. This field, and the request to run a script, are built at step 5.
- **Beg 5.** What is handed in is kept for the door's whole life. No request swaps it, and no caller
  reaches it except by a request.
- **Beg 6.** At step 4 the door has no request about a script or about lines. A field added at a
  later step changes the door's maker, the program and the tests that make a door, and no caller.
- **Beg 7.** The program reads nothing of the command line. It makes the door, hands the door and
  the arguments to the command-line tool, and exits with the number the tool gives back. That is the
  whole of the program at step 4.


### 4.11 The command-line tool (G2, X13)

Everything in this section that a caller types or a program reads is fixed here and is published
with the tool (decision 13), but for the two tables of decision 28.

- **Cli 1.** The tool is handed a door and the arguments, and hands back an exit result. It never
  makes a door (Beg 1). It reaches Record only through the door, Document's types and questions as
  decision 24(a) allows, and the XHTML writer as 24(c) allows (H8).
- **Cli 2.** One run is one session, and does these in this order: (1) it reads the command line
  whole; (2) it reads its file of requests whole, if it has one, and checks every line by its form
  alone; (3) it makes or opens the save file; (4) it asks; (5) it writes an output file, if it has
  one; (6) it closes. The first of these to fail ends the run and decides the exit. Whether a
  written request can be read never depends on the document, so (1) and (2) come before the save
  file is touched. There is no saving: a request that is done is on the disk (section 2). No run
  leaves a session or a grouped edit open, and no run waits for a key.
- **Cli 3.** Every kind of request that carries fields has exactly one written form: the kind's
  name, then each of its fields as a name, an equals sign and a value, in the table's order, each
  once, with one space between. One table holds the kinds and their fields; the one reader and the
  one writer work from it, and each kind's pair is held to it (decision 2b). The table is one list
  that a test can walk, and may lie in several files, a file to a subject (H9). The name of a kind
  of change, and of each of its fields, is the word Document's ruled plan uses for it, in lower case
  with hyphens between words (decision 28a). A kind with no written form fails a test, and that test
  takes its list of kinds from Document, not from the table (X8; need 4 of Document; L105).
- **Cli 4.** Reading a written form and writing it out again gives the same characters, for every
  kind; and writing a request and reading it back gives the same request. Each direction has its own
  check (X9; L88, L104). The reader takes one spelling only: a field out of order, a second space, a
  leading zero, or a character written by number that need not be, is not read (Cli 6).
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

  Between the quotation marks of a text, a quotation mark is written `\"` and a backslash `\\`. A
  Unicode scalar value is written by number, as `\u{`, its number in upper-case hexadecimal with no
  leading zero, and `}`, when it is one of U+0000 to U+001F, U+007F to U+009F, U+2028 or U+2029, and
  only then; every other is written as itself. So no written request holds a line break. A length is
  a whole number of units, or of child steps where Document says so. True and false are the words
  `true` and `false`. A decimal is written as whole numbers, its digits and its places; nothing is
  written as a decimal fraction (G1).

- **Cli 6.** A command, an option or a field that is missing, unknown, given twice, out of order or
  of the wrong kind of value stops the run before the door is asked: exit 2, under the tool's own
  name for the cause, with the word it names (Cli 20). No field has a default. Three options have
  one, each stated in Cli 21: the form of printing, the time, and a new project's identity. The
  older routes ignored unknown fields and read a mistyped number as "clear this field" (P8-52,
  P8-592, P8-644).
- **Cli 7.** A file of written requests is run as one grouped edit: all of it or none (4.7). The
  file is UTF-8 with no byte-order mark. A line ends with a line feed, or with a carriage return and
  a line feed, and the last line may end with neither. A line with no character, or with spaces and
  tabs only, is skipped; every other line is one request, and there are no comments. Lines are
  counted from 1 with the skipped ones, and requests from 1 without them. Every request must be a
  change; any other kind stops the run at (2). So does a file with no request, and one past a limit
  of decision 21. The run names the line and the request number of a refused member.
- **Cli 8.** The option `--trial` asks for a trial run of the change, the undo, the redo or the file
  of requests. The run opens the save for change, so that Record judges as it would for the real
  run, and writes nothing: every byte of the save file is as before (Tri 3).
- **Cli 9.** The option `--at` names the state a request was made against: a state's name, or the
  word `opened` (decision 14c). A run of a kind that names a state and gives neither is stopped,
  exit 2. A state's name is written as its record's number, a colon, and that record's seal as 64
  lower-case hexadecimal digits (the Record brief's Rec 10). Its third part, the count for an open
  burst, is always 0 at step 4 and is not written. Every answer prints the state in that form.
- **Cli 10.** The option `--actor` names the session's actor by its identity on the roll. `new`
  takes `--actor-kind` and `--actor-name` instead, both. With no actor a run can read, and what
  would add a record is refused by the door (decision 9d).
- **Cli 11.** The reads at step 4, each a word after `read`: `state`; `thing` with an identity, 0
  being the project with its facts; `things`, every thing with its identity and kind, in order of
  identity; `undo-steps` (Rea 8); `roll` (Rea 9); and `report`, what Record found at this opening.
  The project map and the XHTML are commands of their own (Cli 19). Each prints the name of the
  state it read. A run that only reads opens the save for reading.
- **Cli 12.** One module prints everything (standard, section 2). It prints one answer in one of two
  forms: words for a person, or, with `--lines`, fixed lines for a program (Cli 23). Both come from
  the same answer. The fixed lines are published. The words are not: but for a refusal's sentence,
  which is printed unchanged, they are the tool's own, made in the printing module, drafted in the
  plan and his to rewrite. The door's answer carries no other English.
- **Cli 13.** Struck. Draft 1 had the tool save after a request done for real, and print that
  nothing was saved when the save was refused. Under the Record brief's decision 3 a done request is
  already on the disk, so no later step can fail apart; section 2 says what returns if he rules
  otherwise. What remains: "done" is printed only for an answer that is done. The older window once
  told a person a write was refused that the server had accepted, and once called a document saved
  that was only in memory (P8-287, P8-581).
- **Cli 14.** In the words form a refusal is printed in this order: the head "Refused:"; the
  sentence; what is in the way; for a file, the member's request number and line; the part and the
  fixed name; "Nothing changed."; the state. In the words form a done answer, nothing to do and a
  read go to standard output, and a refusal, a trial that would be refused, and a run that was not
  asked go to standard error. In the fixed-lines form everything goes to standard output and nothing
  to standard error.
- **Cli 15.** The tool never waits for a key. When a word is owed (decision 16), a run that reads is
  answered and prints the findings; a run that would add to the save is refused by Record, prints
  the refusal and the findings, and exits 4. The written request `go-on` gives the word.

**Cli 16: the exit results.** Each is a fixed number.

| Exit | Meaning | What the save file holds |
|---|---|---|
| 0 | Done, or nothing to do; a read answered; a trial that would be either | What the run added |
| 1 | Refused; a trial that would be refused | As before |
| 2 | Not asked: the command line or a file of requests could not be read | As before |
| 3 | A file could not be read, made or written | As before |
| 4 | A new finding, and the word to go on is owed | As before |

With exit 0 after a read, a trial run or "nothing to do", the save file is as before too. With exit
2 the door was not asked at all, with one exception: for `made_nothing_there` members were asked and
then abandoned, and nothing was kept. With exit 3 "as before" is Record's promise: after a write
that failed the file is as it was, or, where Record could not shorten it again, it ends in bytes
that the next opening reports (its Gen 1).

- **Cli 17.** A refusal exits 1, but for these of Record's: 4 for the one that says a word is owed,
  and 3 for those that say a file could not be read, made or written. As the Record brief's draft 1
  names them, the first is `word_needed`, and the others are `disk_refused`, `file_exists`,
  `open_elsewhere`, `not_a_save`, `newer_form` and `no_snapshot_readable`. The tool's own causes
  exit 2 or 3, as Cli 20 says.
- **Cli 18.** A trial run exits with the number the real run would give at the same state, a failure
  of the disk apart (Tri 6).

**Cli 19: the commands, and how each kind of request is reached.** The first argument is the
command. The second, but for `help` and `version`, is the save file. Options come after what the
command takes, in any order.

| Command | Takes, after the save file | Does |
|---|---|---|
| `new` | A written request | Makes a project and its save file |
| `ask` | A written request | One request that adds a record |
| `run` | `--file` | A file of changes, as one grouped edit |
| `read` | A word of Cli 11 | A read |
| `asset` | `--from` | Takes in an asset's bytes from a file |
| `copy` | `--out` | A full copy, under a new name |
| `clean-copy` | `--out` | A clean copy, under a new name |
| `xhtml` | `--out` | Writes the XHTML, and prints the writer's report |
| `map` | `--out` | Writes the project map |
| `help`, `version` | Nothing | Prints the commands and options, or the version; exit 0 |

  Every run opens the save and closes it, which reaches those two kinds: `read`, `xhtml` and `map`
  open it for reading, and every other command for change. Then `run` opens a grouped edit, closes
  it when every member is taken, and abandons it otherwise. `ask` takes a change, or one of five
  written forms that are fixed here: `undo` with the field `record`, a whole number; `redo` with
  `record`; `add-actor` with `kind`, a word, and `name`, a text; `rename-actor` with `actor`, a
  whole number, and `name`; and `go-on`, with no field. The kinds of actor are written `person`,
  `script`, `plugin`, `ai` and `program`, and `importer` if the Record brief's seven are ruled. The
  request `new` takes is the making's, with the fields of the Document brief's decision 31. No
  command, and a first argument that is no command, exit 2.

**Cli 20: the tool's own causes.** Each has a fixed name, is printed after the head "Not asked:"
with the word or the line it names, and is not a refusal of the door (Ref 6).

| Fixed name | Cause | Exit |
|---|---|---|
| `unknown_command` | No command, or one not in Cli 19 | 2 |
| `unknown_option` | An option not in Cli 21 | 2 |
| `option_not_allowed` | An option the command does not take, or two that shut each other out | 2 |
| `option_missing` | An option the command needs | 2 |
| `given_twice` | An option or a field given twice | 2 |
| `unknown_kind` | A written request whose first word is no kind | 2 |
| `unknown_field` | A field the kind does not have | 2 |
| `field_missing` | A field the kind needs | 2 |
| `field_out_of_order` | A field before one that the table puts first | 2 |
| `value_not_read` | A value not written as Cli 5 or Cli 9 says for its kind | 2 |
| `not_a_member` | A line of a file that is not a change | 2 |
| `made_not_earlier` | `made:L:N` where L is no earlier request, or outside a file | 2 |
| `made_nothing_there` | `made:L:N` where request L made fewer than N things | 2 |
| `no_request` | A file of requests with no request | 2 |
| `request_too_long` | A written request past limit (a) of decision 21 | 2 |
| `too_many_requests` | A file past limit (b) | 2 |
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
| `--out` | A path | `copy`, `clean-copy`, `xhtml`, `map` | Exit 2 |
| `--time` | Whole seconds from the start of 1970 | `new`, `ask`, `run`, `clean-copy` | The clock |
| `--no-time` | None | The same four | The clock |
| `--project` | 64 hexadecimal digits | `new`, `clean-copy` | Drawn |
| `--lines` | None | Every command | Words |

  An option on a command that the table does not give it, `--time` together with `--no-time`, and
  `--trial` with a request that cannot be tried (Tri 1), each exit 2. The value of `--actor-name` is
  its characters as the shell hands them over, not a text in quotation marks.

- **Cli 22.** In a file, where a field takes an identity, a line may write `made:L:N`: the Nth thing
  made by request L, both counted from 1 (decision 25). L must be an earlier request of the file;
  one that is not stops the run at (2). As the grouped edit runs, the tool puts in the identity from
  the answer to member L, whose made identities are in the order made (Req 5). If member L made
  fewer than N things, the run abandons the grouped edit and exits 2; nothing is kept. The spelling
  is not allowed in a request given as an argument.

**Cli 23: the fixed lines.** A line is a name, a colon, one space and a value. The output is UTF-8,
every line ends with one line feed on every system, and the lines come in the order of this table; a
line with nothing to say is left out, and a line that lists is written once for each thing. A text
is written as Cli 5 writes one, so no value holds a line break.

| Line | Value | Printed |
|---|---|---|
| `answer` | `1`, the number of this layout of lines | Always, first |
| `outcome` | `done`, `nothing-to-do`, `refused` or `not-asked` | Always |
| `trial` | `yes` or `no` | Always |
| `state` | A state, as Cli 9 writes it | When a save was opened |
| `word-owed` | `yes` or `no` | When a save was opened |
| `finding` | Record's fixed name, then what Record gives with it | For each finding |
| `record` | The number of the record added | Done, for real |
| `made` | An identity | Done; for each, in the order made |
| `removed` | An identity | Done; for each |
| `wrote` | An identity; for a list, a colon and its number after it | Done; for each |
| `members-done` | A count | A file of requests |
| `members-nothing` | A count | A file of requests |
| `part` | `numbers`, `document`, `record` or `door` | Refused |
| `name` | The fixed name of the refusal, or of the tool's cause | Refused; not asked |
| `in-the-way` | A word and what it names, as below | Refused |
| `member` | The request's number, a space, and its line | Refused, for a file |
| `sentence` | The refusal's sentence, as a text | Refused |
| `word` | The word or line that a tool's cause names, as a text | Not asked |
| `thing` | One thing, as a group | `read thing` |
| `thing-kind` | An identity, a space, and its kind | `read things`; for each |
| `undo-step` | Its number, actor, time or `none`, and `in-force` or `not` | `read undo-steps` |
| `actor` | An identity, a kind, and a name as a text | `read roll`; `new` |
| `fingerprint` | 64 lower-case hexadecimal digits | `asset` |
| `bytes` | A count | `asset` |
| `left-out` | The writer's fixed name, a space, and an identity | `xhtml`; for each |
| `not-listed` | A count | `xhtml` |

  What is in the way is written `thing` and an identity, `record` and a number, `states` and the two
  states, `grouped-edit` and its name, or `limit` and its name. One thing is written as a group of
  four fields, `identity`, `kind`, `own` and `lists`, by the table of decision 28(b). A read that
  answers has the outcome `done`.

- **Cli 24.** An output file is written whole or not at all. It is written beside its target, under
  the target's name with `.verity-new` added, and is then given the target's name. A name that is
  taken is never written over (`output_exists`). A failure leaves the target absent, and may leave
  the file beside it. The two copies are Record's to write, by the same steps, and a taken name
  there is Record's refusal.
- **Cli 25.** The project map (M1, M7) is, at step 4, lines of text, one to a thing: its kind, its
  identity, and its name where it has one, set in by two spaces for each level of holding. The
  project comes first; then its dockets in order; under a docket its pages in the order of its run,
  then its parent pages, then its linked texts and tables, each followed on its line by the
  identities of the frames that show it, in order; under a page its objects from back to front; and
  under an object what it holds. That list of frames is all that "text flow" can mean before step 9.
  The map's form is not published at step 4.
- **Cli 26.** The tool reads the machine's clock once, as a run starts, and hands that time in with
  every request of the run that adds a record; `--time` gives the time instead, and `--no-time`
  gives none (decision 30). `new` and `clean-copy` hand in a project's identity of 32 bytes: the one
  `--project` gives, or one drawn from the operating system's source of random bytes. The tool does
  both because the door and Record may do neither (X5, X12).

### 4.12 The XHTML writer (E2, G3, D9 to D11)

The kinds of role, relation, cell role, text pointer and object below are the Document brief's
closed lists (section 2). Every one has a row in Xht 11 or in Xht 16.

- **Xht 1.** The writer is handed one read of a document, at one state, and hands back characters
  and a report. It changes nothing and makes no record.
- **Xht 2.** The same stored meaning, under the same identities, gives the same bytes on every
  machine and every run. Every order it writes in is a stored order (H4).
- **Xht 3.** It takes meaning only from what is stored as meaning: the characters of a text; a
  paragraph's role and a run's; a cell's role; the order of a project's dockets, a docket's reading
  order, and the order of paragraphs, rows, columns and items; a relation; an anchor; a description;
  the project's facts; a docket's name; a table's rows, columns, cells and blocks; a text pointer,
  with what it holds or shows; a value; and the language (Xht 12). An identity is written as a name
  for links to use and carries no meaning of its own. It never reads a size, a weight, a font, a
  style or its name, where a thing sits on a page, the order of objects on a page, a frame, or
  extension data (G3, F6; L103).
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
  (P8-440). No list carries a start number: numbering is not Document's yet (P11).
- **Xht 14.** A paragraph with the role caption and a *caption of* relation to a thing that is
  written as a `figure` or a `table` is written inside that thing, wherever the paragraph sits, and
  not at its own place. It is a `p` in the figure's one `figcaption`, which comes last in the
  `figure`, or in the table's one `caption`, which comes first in the `table`. Several captions of
  one thing are written in the order of their paragraphs' identities. The older writer used a
  caption only when it was the very next block (L103). Three cases are written at their own place,
  by their role, and reported: a caption with no such relation; a caption whose thing is not
  written; and a paragraph of another role that has such a relation.
- **Xht 15.** A footnote's number is its count, from 1, among the footnote pointers in the order the
  file writes them. The pointer's words are that number in decimal digits. A docket's footnotes are
  written as `aside` after the last thing of its reading order, in the order of their numbers; the
  footnote of a pointer that stands inside a footnote joins the end of that row. Document gives each
  footnote exactly one pointer. This is the writer's own rule until Document gives one (P11).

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

- **Xht 17.** For a shown value, `value` holds the value as stored, or for a formula its answer, and
  the words of `data` are what the pointer shows (the Document brief's Val 13). Each is written so:
  a whole number as decimal digits, with `-` first when below zero; a ratio as its top, `/`, and its
  bottom; a decimal as its digits with a point set before its last places, at least one digit before
  the point, and no point when it has no places, followed, when its power of ten is not 0, by `e`
  and the power; text as itself; a date as a year of four digits, a month of two and a day of two,
  with hyphens between; true and false as `true` and `false`. A unit of measure follows the words,
  after one space. So 20.695475, with the unit of measure "m", shown to two places, is `<data
  id="v31" value="20.695475">20.70 m</data>`.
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


## 5. The four questions (A6), and one session (A7)

1. **What goes in the journal?** The door writes no record itself. For each request done for real it
   hands Record the change or the members, the actor, the time and the names worked from (Chg 2, Ged
   5, Req 10); an undo, a redo and a change to the roll are records too (R3). Never in the journal:
   a read, a trial run, a refusal, "nothing to do", a grouped edit that ended or was abandoned,
   anything the tool printed, and anything the XHTML writer wrote. An asset's bytes and a copy are
   written by Record and are not records.
2. **Where does it round?** Nowhere. No request carries a double and the door computes no number
   (Req 7). Whatever rounding a change needs was a named rounding before the request was made (T4 at
   the window, I5 in an importer) or is one of Document's two questions that round, a formula's
   answer and what a pointer shows. The tool writes and reads whole numbers only (Cli 5). The writer
   writes a shown value as Document rounded it (Xht 17) and rounds nothing itself.
3. **What shows before it settles?** Nothing. An answer is whole when it comes: done, nothing to do,
   or a refusal. Inside an open grouped edit its opener sees the working state, under a name no
   state has (Rea 3); nobody else sees it. A quick answer is the window's own (P3, step 10).
4. **What does its cache depend on?** There is none at step 4. A working state is not a cache: it is
   thrown away or kept whole. The tool and the writer keep nothing between runs. A cache in a later
   part depends on three things. The first is the things it read, by identity, at one named state;
   each done answer lists what was written (Req 5), so its holder drops exactly those. The second is
   whether it read a working state, whose name says so (Rea 3), so that nothing read in a trial is
   shown for the real document. The third is whatever is fixed for the door's whole life and is in
   no state's name: the engine handed in at the start (Beg 3, Beg 5), and with it the fonts and
   settings an engine holds fixed. A later part's brief says whether its cache may lean on "fixed
   for the door's life" or must name it. The older window kept its own copy and its own count of
   states, and both fell behind; its key for a held page had three parts, of which a change's own
   list of what it wrote steered one; and the newer engine compared a kept placing with its text and
   frames and not with its fonts, settings or placer, which it held to be fixed for a session (L98,
   L99; card 4 as corrected).

**A7.** The author meets these parts through the command-line tool. The commands and options below
are those of 4.11. The spellings of changes (`set-fact`, `delete-style`) are examples only: the
table of decision 28(a) fixes them. The sentences are examples too (Cli 12). A state is shown as its
record's number alone; its written form adds the seal (Cli 9). Identities are in brackets and follow
the Document brief: a new project holds the master docket [1] and the base style [2]. Each item
gives what he types, what he sees, the exit result, and what the save file then holds.

1. **Makes a project.** `verity new handout.verity "..." --actor-kind person --actor-name "A.
   Author"`, where the dots stand for the making's written request: the title "Draft", no author,
   the language "en", a master docket named "Main", and the base style with its formats. Sees: "Made
   handout.verity. You are actor 1. State 2." Exit 0. Holds: a header; record 1, which enters him on
   the roll; and record 2, the first snapshot, of a project with [1] and [2].
2. **Gives it a title.** `verity ask handout.verity 'set-fact name=title text="Lab handout 3"' --at
   opened --actor 1`. Sees: "Done. Wrote the project's facts. State 3." Exit 0. Holds: record 3, a
   change that names actor 1.
3. **Tries a first page before making it.** He has a file `page1.txt` of eight written requests: (1)
   an A4 page in docket 1, 30,240,000 by 42,768,000 units; (2) a frame on the page, which line 2
   names as `made:1:1`; (3) a linked text in docket 1, whose one paragraph has the role title; (4)
   the characters "Measuring g" typed into that paragraph, `made:3:2`; (5) a second paragraph in the
   text, with the role body; (6) a sentence typed into it; (7) the frame put in the text's list of
   frames; (8) the text listed in the docket's reading order. `verity run handout.verity --file
   page1.txt --at opened --actor 1 --trial`. Sees: "Trial run at state 3. Would be done as one undo
   step: 8 of 8 done. Would make 3, 4, 5, 6 and 7. Nothing was changed." Exit 0. Holds: every byte
   as after item 2.
4. **Makes it.** The same line without `--trial`. Sees: "Done as one undo step: 8 of 8 done. Made 3,
   4, 5, 6 and 7. State 4." Exit 0. Holds: record 4, one record for the eight members: page [3],
   frame [4], linked text [5], paragraphs [6] and [7]. They are the identities the trial named.
5. **Asks for something Document refuses.** `verity ask handout.verity 'delete-style style=2' --at
   opened --actor 1`. Sees, on standard error: "Refused: the base style is always kept. In the way:
   thing 2. document always_kept. Nothing changed. State 4." Exit 1. Holds: as after item 4.
6. **Asks from an old reading.** `verity ask handout.verity 'set-fact name=author text="A.
   Author"' --at 3 --actor 1`. Sees: "Refused: the document has changed since this request was made.
   In the way: states 3 and 4. door out_of_date. Nothing changed. State 4." Exit 1. He runs it again
   with `--at 4`: "Done. State 5." Exit 0. Holds: record 5.
7. **Sets the title to what it already is.** The line of item 2 again. Sees: "Nothing to do. State
   5." Exit 0. Holds: no new record and no new undo step.
8. **Takes the page back.** `verity ask handout.verity 'undo record=4' --at opened --actor 1`. Sees:
   "Done. Took back record 4. State 6." Exit 0. Holds: record 6, an undo that names record 4. The
   page, the frame and the text are gone, the author's name of item 6 stands (R4), and the next
   thing made would still be [8].
9. **Brings it back.** `verity ask handout.verity 'redo record=4' --at opened --actor 1`. Sees:
   "Done. State 7." Exit 0. Holds: record 7, a redo that names record 4; [3] to [7] again, under
   their old identities, in their old places, the text still listed.
10. **Writes the XHTML.** `verity xhtml handout.verity --out handout.xhtml`. Sees: "Wrote
    handout.xhtml from state 7. Left out: nothing. Not listed: 0." Exit 0. The file holds three
    lines. The third is long, and is shown here broken into five; the file has no break there.

    ```
    <?xml version="1.0" encoding="UTF-8"?>
    <!DOCTYPE html>
    <html xmlns="http://www.w3.org/1999/xhtml" lang="en" xml:lang="en">
    <head><title>Lab handout 3</title><meta name="author" content="A. Author"/></head>
    <body><section id="v1" aria-label="Main"><div id="v5">
    <h1 id="v6">Measuring g</h1><p id="v7">A ball is dropped and timed.</p>
    </div></section></body></html>
    ```

    Frame [4] is not written: a frame is a box, not meaning (Xht 3). The save file is as after item
    9, with no new record.
11. **Mistypes.** `verity ask handout.verity 'set-fact name=title' --at opened --actor 1`. Sees:
    "Not asked: set-fact is missing its field text. field_missing." Exit 2. Holds: as before.

Item 4 is one grouped edit; every other change is one request and one record. A run with no
`--actor` in items 2 to 9 would be refused (`no_actor`), and one with no `--at` would not be asked.
From build step 10 the window makes the same requests, and the author sees the same sentence for
each refusal (Ref 5).

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here. Cards 3, 4 and
5 are read as corrected on 2026-12-10.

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
  Rea 1 to Rea 4; Sta 3 for every kind of answer; a read of a working state never carries a state's
  name (Rea 3).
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
  (P8-463). Here: every fixture is built by requests through the door, and X6 plants the dangling
  link.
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
own six among them, the sixth by a planted fault; every row of Cli 16, Cli 19, Cli 20, Cli 21 and
Cli 23; every row of Xht 11 and Xht 16; every role, relation and kind of text pointer.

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
- R10: pass a Document refusal on under the door's part; change its sentence in the tool; refuse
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
  `li` and not inside it; leave a left-out thing off the report.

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

**Not provable until a later part exists:** that a script's failure abandons its grouped edit (C9,
step 5); that a grouped edit opened in a script's name is recorded as the script's (decision 9c; the
door proves it at step 4 with an actor of the kind script, and step 5 with a script); that the
package return trip passes (X14, step 6); that the window shows the same sentences (step 10); that
an importer's group is whole (step 12); that the writer's output reads in order in a reading program
(step 13); X13 (step 14); several sessions for change at once (steps 10 to 18).

## 8. Left out on purpose

- **A trial run of one change inside an open grouped edit.** An importer would use it to test an
  item without ending its group (decision 6). What step 12 would ask for: a trial of one change
  against the working state, which keeps nothing and, when it is refused, does not end the grouped
  edit.
- **A grouped edit that stays open from one run of the tool to the next.** A file of requests serves
  (Cli 7).
- **A trial of adding or renaming an actor, of the word to go on, of an asset's bytes and of a
  copy.** C5 and V6 ask for none of them.
- **An asset's bytes taken in while a grouped edit is open.** Step 12 asks for it if an importer
  needs it; the bytes would then stay in the save whatever became of the grouped edit.
- **What a maker was given** (the Record brief's decision 14). No request carries it at step 4; step
  5's brief adds it with the request to run a script.
- **The records that wrote one thing** (the Record brief's second list). Nothing at step 4 asks for
  it; the window does (step 10).
- **Document's questions as commands of the tool.** A caller asks them of Document (Rea 5). The tool
  prints none at step 4 but in the XHTML; step 5's numbered caption or step 14's handout adds the
  first that is needed.
- **Lengths typed in millimetres or points.** The tool writes and reads units (Cli 5). Turning a
  typed measure into units is a named rounding and belongs to the window (T4, step 10).
- **Bursts of typing.** Inserting text is an ordinary change at step 4. What gathers keystrokes into
  a burst is Record's and the window's (R5, open ruling 3, step 10).
- **A pushed notice of a change, and more than one session for change on a document.** Step 10 at
  the earliest (Rea 6, Ses 2).
- **Running a script; a request about lines, outer boxes or baking.** Steps 5, 7, 8 and 9.
- **Comments in a file of requests, and the XHTML or the map on standard output.** One form of each
  is enough at step 4 (Cli 7, Cli 24).
- **Refusal words in a second language.** The fixed names make it possible later; step 4 writes each
  sentence once, in English.
- **A style sheet, pictures and page layout in the XHTML.** Step 13 (Xht 7, Xht 16).
- **A mark in the XHTML naming the state it was written from.** E4 asks that of a PDF only, and it
  would make two documents alike in meaning give different bytes (Xht 4).
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 9. Open points, and the step each holds up

None of these is decided here. Each names who answers it. Draft 1's numbers are kept; those that
another brief has since answered say so, and stay open only until that brief is ruled.

- **P1. G2 is not ruled** (decision 1). Holds up step 4.
- **P2. Open rulings ahead of step 4.** Rulings 3, 5, 6, 11 and 14 (Record) and 7 (Document), as
  section 2 says. Hold up step 4.
- **P3. The form of a state's name** (Sta 1). Answered by the Record brief's draft 1 (its Rec 10);
  not ruled. Holds up step 4's plan.
- **P4. Which part holds the document while it is edited.** Now decision 27, ruled with the Record
  brief.
- **P5. What Record needs at a closing** (Ged 5, Ged 8). Answered by the Record brief's decision 2:
  the members in order, and one record; not ruled. Holds up step 4.
- **P6. What opening reports, and R9's one question** (Ses 6, Cli 15, exit 4). Answered by the
  Record brief's decision 10, and here by decision 16; neither is ruled. Holds up the tool's
  opening.
- **P7. When a record reaches the disk.** Answered by the Record brief's decision 3; not ruled.
  Section 2 says what returns here if he rules the other way.
- **P8. An asset's bytes.** Who takes them is answered by the Record brief: Record does, and works
  out the fingerprint, with code of its own (its decision 6). The kind is in Req 2. Still open: an
  asset has no stated kind, which holds up pictures in XHTML (step 13).
- **P9. Which undo steps an undo may name, and how far back** (Und 2). Answered by the Record
  brief's decision 8; not ruled. Holds up step 4's undo cases.
- **P10. The order of dockets in a project.** Closed: the Document brief's draft 3 stores it (its
  Gen 10).
- **P11. Numbers of footnotes, figures and list items, and the words of a reference** (Xht 13, Xht
  15, Xht 16). Document leaves numbering to a later step. Holds up nothing at step 4; step 13 needs
  it.
- **P12. Several sessions for change on one document, and notices between them** (decision 31). Step
  10 (the window and a script), step 15 (outside changes), step 17 (shared work), step 18 (the AI
  connector).
- **P13. The Document brief's lists.** Draft 3's roles, relations, cell roles and text pointers are
  those of 4.12. If its ruled lists differ, section 2 and 4.12 are brought into line.
- **P14. Look-backs not fully answered:** L88 and L97, and the smaller parts of L99 and L101
  (section 6). Nothing here waits on them; the owner, the asker and a seer decide whether to ask
  again (A3).
- **P15. The actor's lasting identity.** Answered by the Record brief's decision 12, the roll, and
  here by decision 9(b); neither is ruled.
- **P16. What a rounding lost before the request was made.** A caller that works in doubles rounds
  first (T4, T5, I5), and the door takes no double (Req 7). The form of a loss is ruled (the Numbers
  brief's decision 4). Whether a request may carry the loss, and whether a record keeps it, is not
  said. No caller rounds at step 4. Holds up step 7 (baking) and step 10 (a release).
- **P17. Accepting what a trial showed** (decision 23), and O7's check. Hold up steps 5 and 15.
- **P18. Renaming an actor to the name it has.** Whether that is nothing to do or a record is
  Record's to say (Req 2). Holds up one row of the cases.
- **P19. Three needs the Record brief's draft 1 does not meet** (section 2): a judgement that adds
  nothing, for an adding and for an undo, and where a refusal's sentence is made. Without the first
  two a trial run is separate code that foretells (decision 5). Hold up step 4.
- **P20. A list of every kind of change, from Document** (need 4 in section 2). Holds up the X8
  walks of Cli 3.
- **P21. The counts of section 7 against the gate's budgets.** The measurer times them at the build
  (B3). Holds up nothing before then.
- **P22. The two tables of decision 28.** The door's planner writes them once Document's plan is
  ruled, and the owner sees them before the build. Hold up step 4's build, not its plan.

**The triage of steps 4 to 7** lists nine gaps for this brief. Where each is met: 1, Req 7 and P16;
2, decisions 2, 13, 14 and 28; 3, decision 12; 4, Ses 2 and decision 31; 5, decision 12, which
recommends the other choice and says why; 6, decision 23, likewise; 7, decision 17, which now takes
the triage's own choice; 8, decisions 18 to 20; 9, Rea 5.


## 10. Changes from draft 1

Draft 1 was read blind (`docs/reviews/DOOR_BRIEF_BLIND_READ.md`). Each finding has one line below,
under the read's own numbers. The ten it ranked first are answered under the findings they name.
Three other files were used: the check of the card corrections
(`docs/reviews/CARD_CORRECTIONS_AGAINST_BRIEFS_2026-12-10.md`), the Record brief's draft 1, which
did not exist when draft 1 was written, and the Document brief's draft 3.

**Labels.** Kept with the same meaning: every label not named here. Kept, with the statement
changed: Req 2, Req 5, Req 6, Ses 1 to Ses 7, Sta 3, Sta 4, Sta 5, Rea 2, Rea 3, Rea 5, Rea 8, Chg
1, Chg 2, Chg 4, Tri 1, Tri 2, Tri 4, Tri 5, Ged 1 to Ged 7, Und 2, Ref 1 to Ref 7, Beg 2, Beg 4,
Beg 6, Cli 1 to Cli 12, Cli 14 to Cli 17, and Xht 2 to Xht 16. Struck: Cli 13. New: Req 10, Req 11,
Sta 8, Rea 9, Ged 12, Ged 13, Und 6, Ref 10, Cli 19 to Cli 26, Xht 17 to Xht 19, decisions 24 to 31,
and P18 to P22. Decision 21's row for an actor's name and its row for sessions are gone, to Record
and to decision 31.

**1. Statements two builders could read two ways**

- 1.1: "the counter" is defined under Words as Document's count of identities, and is used for
  nothing else; Chg 4 and section 7 name the other counts.
- 1.2: "state" keeps one sense; "broken states" is gone (Words, Ses 6).
- 1.3: "part", "step" and "place" keep one sense each (Words); a piece of a written form is a field,
  and a member has a number.
- 1.4: there are three kinds of read, listed in Req 2; the tool's reads are Cli 11; Document's
  questions are asked of Document (Rea 5, decision 24a).
- 1.5: making, opening and closing are kinds in Req 2, each with its outcomes; Cli 19 says how the
  tool reaches each.
- 1.6: "on a copy" is gone; decision 27 says which part works what, and Tri 2 says what "the same"
  is.
- 1.7: Record judges at the closing only, and its refusal names no member (Req 6, Ged 4).
- 1.8: Rea 2 is held by how the door is built: nothing is refused and nothing waits.
- 1.9: what is in the way is nothing or one of five, and a member's number sits beside it (Ref 1).
- 1.10: the parts are four and are named (Ref 1); a name is the only one of its kind within its part
  (Ref 7).
- 1.11: one table, one reader, one writer, and one hand-written pair to a kind; no macro and no
  outside code (decision 2b).
- 1.12: a member's answer names the working state (Sta 3, Ged 3, Rea 3).
- 1.13: undos and redos are not undo steps and are not listed; a redo names the undo step it brings
  back (Rea 8, Und 2).
- 1.14: at step 4 the door's maker takes nothing; the starting parts are built from step 5, and
  decision 12 gives that as its cost (Beg 2).
- 1.15: X10 compares after the undo with before the change, and after the redo with after it
  (section 7).
- 1.16: where each thing is printed is said for both forms, a trial's refusal among them (Cli 14).
- 1.17: there is no request to save; a session is bound to one file, and a copy names the new file
  (Ses 1, decision 8).
- 1.18: Sta 5 is reworded so that it holds for an undo out of turn.
- 1.19: one door serves many documents, one session each (Req 11, decision 31).

**2. Results not stated at a limit, when empty, on a loop, or against one state**

- 2.1: an empty file, blank lines and one request too many are each stated (Cli 7, Cli 20).
- 2.2: a grouped edit has a name (Ged 1); one that is not open is `no_such_grouped_edit` (Ged 13);
  abandoning one that is not open is nothing to do (Ged 7).
- 2.3: a grouped edit whose members leave no write is nothing to do, as Record judges it (decision
  4, Ged 6).
- 2.4: an undo is never nothing to do (Und 6).
- 2.5: every kind has its outcomes in the table of Req 2.
- 2.6: an actor's name is Record's to judge and to refuse, under its own name; the door has no limit
  for it (decision 21, Ses 3, Cli 17).
- 2.7: a request past its limit is `request_too_long`, exit 2, and a file has a limit in bytes as
  well (decision 21, Cli 20).
- 2.8: a member carries no word about a trial, so the two cannot disagree (Req 3, Chg 1).
- 2.9: an option where it has no meaning is `option_not_allowed`, exit 2 (Cli 21).
- 2.10: no file is ever written over: a save by Record's refusal, an output by the tool's (Cli 17,
  Cli 24).
- 2.11: the order of Cli 2 decides between two failures.
- 2.12: each empty thing has a stated result (Xht 11, Xht 16, Xht 19).

**3. Broken states a stated operation can leave behind**

- 3.1: opening writes nothing, and the word to go on is a request of its own, so no read and no
  trial writes to the save (decision 16, Sta 8).
- 3.2: a state moves only with a record that a request added (Sta 4, Sta 8); section 2 lists what
  that leans on.
- 3.3: Record hands out no document that Document's check finds broken; what it found is printed,
  and Cli 15 says what the run then does (Ses 6).
- 3.4: gone under the Record brief's decision 3, where done means on the disk; section 2 says what
  returns if he rules otherwise.
- 3.5: Tri 4 is a promise for the same request, and Tri 5 says so.
- 3.6: an output is written whole or not at all (Cli 24).
- 3.7: the lock is listed in section 2 as something this brief leans on, with what a killed run
  leaves.
- 3.8: a member for a grouped edit that has ended is refused and never taken as a change of its own
  (Ged 13).

**4. Contradictions**

- 4.1: decision 1 says what a caller can reach, not which part holds the document; that is
  decision 27.
- 4.2: the tool may use the outside items it runs, by a line for section 9 (decision 24c).
- 4.3: no caller uses Record; five values are the door's own (decision 24b).
- 4.4: "plain types" is given a meaning that covers Document's questions (decision 24a, Rea 5).
- 4.5: a line names what an earlier line made as `made:L:N` (decision 25, Cli 22).
- 4.6: the state is said in every run (decision 14c, Cli 9); Cli 6 and Cli 21 say which options have
  a default.
- 4.7: a grouped edit may name another actor, and the tool names any actor on the roll (decision 9c,
  9d).
- 4.8: Cli 19 says how each kind is reached; the three kinds for a grouped edit have no written
  form, and a file holds changes only.
- 4.9: Tri 4 names the fields that differ, and under decision 23 the real answer lists the members
  too.
- 4.10: decision 10(b) says what a way in may add, and Cli 14 fixes one order, which the walk
  follows.
- 4.11: Xht 4 is restated in three parts, with its one known exception.
- 4.12: where two elements are written for one thing, the inner one carries the id (Xht 8).
- 4.13: Beg 4 fixes only where the question lives; what it holds is step 5's.
- 4.14: the opening says that this brief cannot be ruled, or step 4 planned, before the Document and
  Record briefs.
- 4.15: a request may say what it was worked from (decision 29, Req 10).
- 4.16: (a) is decision 2(b); (b) is Beg 2; (c) the table may lie in several files (Cli 3).
- 4.17a: the table of written forms is the tool's, and the walk of Cli 4 is what ties it to the
  typed request (decision 2b). The gaps file's wording is the earlier text.
- 4.17b: a trial may be of an undo or a redo, and the guide wording that would follow says so
  (decision 22).
- 4.17c: section 8 now says how step 12 would ask.
- 4.17d: the hand-off's shape is fixed in words (Beg 2 to Beg 6), and nothing of it is built at
  step 4.
- 4.17e: a run has no saving step (Cli 2).
- 4.17f: decisions 21 and 22 answer no gap: 21 is this brief's own and 22 is a pointer. The gaps
  file's last point is P2, and is the other two briefs' to ask.
- 4.18: the gate's map tool no longer runs the tool; the project map is made on request (decision
  17).
- 4.19: the crates are four, and the program owes one case (section 7).
- 4.20: decision 1 says what "the same record" means, and the time is part of the request (decision
  30).
- 4.21: the walk takes its list of kinds from Document, not from the tool's table (Cli 3; need 4 of
  Document).

**5. The command-line tool**

- 5.1: the commands, options, values, lines, causes and exits are fixed in 4.11; the names of
  changes wait for the table of decision 28(a).
- 5.2: Cli 19 lists every command, and says what no command, an unknown one, `help` and `version`
  do.
- 5.3: a request is one argument, the same characters as a line of a file (decision 14h).
- 5.4: the state, the trial, the actor and the time are options of a run and never fields of a line
  (Cli 21, Cli 6).
- 5.5: the file's encoding, line endings, blank lines and comments are stated, and which characters
  are written by number (Cli 7, Cli 5).
- 5.6: the fixed lines are a table (Cli 23).
- 5.7: the tool's own printing module makes the words, which are not published; the door's answer
  carries no English but a refusal's sentence (Cli 12).
- 5.8: the tool's own causes are a table of 21 names (Cli 20).
- 5.9: a file is read and checked whole, by form alone, before the save is opened (Cli 2).
- 5.10: a read prints; the XHTML and the map go to a file named by `--out` (Cli 11, Cli 19).
- 5.11: the project map's form at step 4 is stated (Cli 25).
- 5.12: `new` enters the first actor on the roll, as record 1 (decision 9b; item 1 of the walk).
- 5.13: item 1 uses the fixed command and options.
- 5.14: item 2 says which spellings are fixed and which are examples.
- 5.15: the file has eight requests and uses `made:L:N`; the linked text is made by a request of its
  own.
- 5.16: item 5 follows Cli 14's order.
- 5.17: Cli 9 gives a state's written form, and the walk says it shows the number alone.
- 5.18: item 7 says which line it is.
- 5.19: an undo and a redo name a record's number, which a done answer prints and `read undo-steps`
  lists.
- 5.20: the making states a language, so nothing is left out (the Document brief's decision 31).
- 5.21: line 8 of the file lists the text, so nothing is left unlisted.
- 5.22: item 10 shows the whole file.
- 5.23: the command line is read first (Cli 2).

**6. The XHTML writer**

- 6.1: the first lines and the order in `head` are fixed (Xht 6).
- 6.2: no white space is written between elements, and stored characters are written as stored (Xht
  6, Xht 9).
- 6.3: the order of attributes, the escapes and the empty forms are fixed (Xht 9, Xht 11, Xht 19).
- 6.4: tab, line feed and U+2028 are stated; Document refuses the rest (Xht 9).
- 6.5: a linked text is a `div`, a row is a `tr`, a column has no element, and the elements that
  stand for no one thing are listed (Xht 8, Xht 11, Xht 18).
- 6.6: each quotation and each code paragraph has its own pair of elements (Xht 11).
- 6.7: lists are built by one stated rule (Xht 13).
- 6.8: a cell holds its paragraphs; `scope`, `headers` and covered cells are stated (Xht 11, Xht
  18).
- 6.9: where `figcaption` and `caption` stand, what they hold, and several captions are stated (Xht
  14).
- 6.10: a reference's words, its address and its two empty cases are stated (Xht 8, Xht 11, Xht 16).
- 6.11: a footnote's number, where it is written and the order of the `aside` elements are stated
  (Xht 15).
- 6.12: how each type of value is written is stated (Xht 17).
- 6.13: runs are cut by language and role, with the `span` outside (Xht 12).
- 6.14: the report's names, order and form are stated, with 0 for the project (Xht 5, Xht 16).
- 6.15: every member of the Document brief's closed lists has a row (4.12, P13).
- 6.16: Xht 3 lists the text itself, a docket's name and the stored orders.
- 6.17: the proof is six checks; what they still do not show is said (decision 20a, section 7).
- 6.18: the second check uses a pair whose identities differ.

**7. The decisions list**

- 7.1: decision 1 has another choice and a cost.
- 7.2: decision 2 is in two parts; (b) is the one that was hidden.
- 7.3: decision 3 points to 14(c), which no longer takes its choice (b).
- 7.4: decision 4 covers a grouped edit that cancels out.
- 7.5: decision 5's cost names the kept document and Record's judgement.
- 7.6: nothing was asked of decision 6; its last sentence on step 12 now points to section 8.
- 7.7: decisions 7 and 8 are marked as following from 1; their numbers are kept so that reviews can
  still cite them.
- 7.8: decision 9 is in four parts, and (c) carries the cost that was missing.
- 7.9: decision 10(b) is the open point; (a)'s other choice stays as the old way.
- 7.10: what a caller sees of Record is decision 24(b).
- 7.11: decision 12 gives the cost of its recommended choice.
- 7.12: decision 13 gives its cost, and says when the spellings freeze.
- 7.13: decision 14 is in eight parts.
- 7.14: decision 15 gives the limits an exit.
- 7.15: decision 16 is in two parts and says in words what it takes from the Record brief.
- 7.16: decision 17 gives a cost, and its recommended choice is changed.
- 7.17: decision 18 points to 24(c).
- 7.18: decision 19(b) and (c) have another choice and a cost.
- 7.19: decision 20 is in two parts.
- 7.20: decision 21 is lettered and worked; sessions are decision 31.
- 7.21: decision 22 is marked a pointer, and its lists are filled.
- 7.22: decision 23 is kept, shorter, and is marked as not holding up step 4. It is not moved: step
  4 builds Tri 4 and Cli 7 for it, and the briefs of steps 5 and 15 are not written yet.
- 7.23: decision 1 no longer says which part holds the document, so it stands beside decision 27.
- 7.24: decision 14(c) assumes no state, so it stands beside decision 3.
- 7.25: Tri 4 names the fields that differ, so decision 5 stands beside decision 23.
- 7.26: decision 9(c) lets a script be recorded as a script, beside decision 14(a).
- 7.27: decision 4 says what a grouped edit that cancels out does, beside decision 6.
- 7.28: decision 12 and Beg 2 now say the same.
- 7.29: decision 24 gives section 9 the wording that decisions 11 and 18 need.
- 7.30: one request is one argument, so the one written form has one carrier (decision 14h).
- 7.31: decision 21 says that a long request comes in a file.
- 7.32: the tool's published face is decision 28.
- 7.33: what a caller may use of the parts below is decision 24.
- 7.34: naming what an earlier line made is decision 25.
- 7.35: a grouped edit's own actor is decision 9(c).
- 7.36: the door's causes and outcomes are decision 26.

**8. Worked numbers and limits**

- 8.1: the limit is now 67,108,864 bytes, worked from the Document brief's longest value, and
  decision 21 says a long request comes in a file.
- 8.2: 1,000,000 requests is still a choice; a limit in bytes is added, and section 7 says what
  happens when a count does not fit a budget.
- 8.3: 200 is Record's limit, not the door's (decision 21).
- 8.4: nothing to change.
- 8.5: each number's owner is named in section 7, with the rule for the budgets.
- 8.6: the counts now are: six causes of the door's own, five places in Req 6, eight requests making
  five identities in the walk, states 2 to 7, and 31 decisions.
- 8.7: the list of acts now counts to seventeen (section 6).

**From the check of the card corrections**

- Its 2.1: a working state has a name of its own (decision 11c, Rea 3), and the answer to question 4
  names the three things a later cache depends on.
- Its 2.2: "seventeen rows" is now sixteen faults and a seventeenth that foretold the same and did
  not happen (decision 11a, section 6). The count was checked against card 4: fifteen ledger rows
  and one audit finding of the browser window, and P8-747.
- Its 2.4, 2.8 and 2.9, which it marked as unaffected with a word to watch: the provisional layout
  that no route reached is in L93's line; P8-594 is said to be still open (Chg 4); and the PDF
  command that asked nothing is the trap in L100's line.

**Not acted on, and why.** Finding 8.4 asked for nothing. Finding 7.22 asked that decision 23 be
moved to the briefs of steps 5 and 15; it is kept, for the reason given there. The six differences
from the gaps file (4.17a to 4.17f) are answered in this brief only, because this order allowed one
file to be changed; the gaps file still carries the earlier wording.
