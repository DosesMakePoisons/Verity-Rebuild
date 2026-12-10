# The door brief, draft 1: a blind read

**Written 2026-12-10 for the lead, before the brief goes to the owner.** The reader saw only
`docs/BUILD_GUIDE.md`, `docs/CODE_STANDARD.md`, `docs/briefs/DOOR_BRIEF.md` (draft 1) and
`docs/briefs/DOOR_GUIDE_GAPS.md`, as a builder would. No other brief, lesson card, review or
triage file was read. Where the brief rests on another brief, only the clearness of what it
assumes is judged. Findings are numbered by section so a redraft can answer each.

**Verdict:** needs another draft. The door's own behaviour (4.1 to 4.9) is close. The
command-line tool and the XHTML writer are not yet stated so that two builders would make the
same thing, and several statements cannot hold beside the guide's section 9.

## The ten most harmful, in order

1. **Step 4 cannot be built from this text alone (4.14).** The brief says every decision that
   is the owner's is in section 1, yet P3, P4, P5, P6, P9 and P10 each "hold up step 4" and
   wait on a Record brief that does not exist. Ruling all 23 decisions leaves the builder
   without a state's name, the holder of the document, the group mark, opening and undo.
2. **The published face of the tool is left to the planner (5.1, 5.2, 5.6, 5.8).** Every
   spelling, the list of commands, the names in the fixed lines and the tool's own cause names
   are "the planner's", and decision 13 publishes them from the first release. The owner would
   rule a tool he has not seen, and two builders would make two tools.
3. **Three uses the guide's section 9 does not allow (4.2, 4.3, 4.4).** The tool calls the
   XHTML writer, one outside item using another. Every caller is handed Record's types. The
   writer and the tool call Document's functions. H8 fails on each, or "plain types" is
   stretched to cover them; the gaps file notes the term is undefined and no decision fixes it.
4. **Xht 4 is false as written, so the writer's proof cannot be written (4.11, 6.17).**
   Identities are in the bytes and are not meaning. Several changes of meaning change no byte.
   The three checks of decision 20 also pass a writer that emits wrong or ill-formed XHTML.
5. **The writer's bytes are not fixed (6.1 to 6.16).** Sixteen places are left to the
   builder, from the first line of the file to the order of attributes. The saved expected
   file then records one builder's guesses, and the owner's look in a browser cannot see them.
6. **A file of requests must name identities that do not exist yet (4.5).** Line 2 of
   `page1.txt` puts a frame on a page that line 1 has not yet made. No spelling says how.
   Req 5 promises that a caller "never has to guess an identity"; the walk of A7 guesses five.
7. **The actor cannot change in a session, but V6, C5 and C8 need it to (4.7).** An accepted
   outside change must name the outside program, and a script is its own kind of actor. With
   one session to a document and one actor to a session, step 5 cannot record a script.
8. **The door's list of causes and outcomes is not closed (2.2, 2.5, 2.6, 2.8).** A member
   sent to an ended grouped edit, a closing with none open, a trial member in a real grouped
   edit and an actor's name of 201 values each need a refusal, and none of the three names
   fits. The outcome of opening, abandoning, saving and reading is not stated.
9. **Cli 9's default gives up decision 3 where it matters most (4.6).** A run with no state
   option "names the state it opened", so it is never out of date. That is choice (b) of
   decision 3, whose stated cost is "the careless caller overwrites", for every program that
   drives the tool. Cli 6 also says no part has a default.
10. **A state can move with no change asked (3.1, 3.2).** A snapshot is a record (G4, R5, R8)
    and a repair on opening alters the save. So a request can be out of date against an equal
    document, and "the save file is as before" after a read or a trial run can be false.

## 1. Statements two builders could read two ways

- **1.1 "the counter".** Used in Req 6, Tri 3, Ged 4, Ged 9, Sta 5 and decision 5, and never
  defined, here or in guide section 2. Reading A: Document's count of identities handed out.
  Reading B: the count of states, which Chg 4 calls "its count of states". Section 7 adds
  "every counter of Record". Decision 22 does not list it as a new term.
- **1.2 "state" has two senses.** The Words paragraph makes it "the document as it stands
  after one given record". Ses 6, Rea 5 and Cli 11 speak of "broken states", meaning faults
  inside one document. A case writer citing "the check for broken states" may test either.
- **1.3 "part", "step" and "place" each carry several senses.** "Part" is a crate (Ref 2,
  "the part that owns the cause") and a field of a written form (Cli 3, "each of its parts
  by name"). "Step" is a build step, an undo step and the option `step=2`. "Place" is a
  position in text, a member's number in a grouped edit (Ged 4) and a spot on a page.
- **1.4 Req 2, "a read".** Reading A: one kind of read, which lends the whole document
  (Rea 1). Reading B: several kinds, since Rea 8 reads the journal's undo steps, Rea 5 lists
  five worked-out answers and Cli 11 lists seven reads. Cli 3 needs one written form for
  each kind, so the count decides the tool.
- **1.5 Is making, opening or closing a request?** Req 2's closed list leaves them out and
  says they start and end a session. Decision 8 says "Each is a request the door passes to
  Record". Reading A: they are kinds, with written forms and answers with an outcome.
  Reading B: they are something else, and Cli 3's test does not cover them.
- **1.6 "on a copy" (decision 5, Tri 2, Ged 3).** Reading A: the door copies the whole
  document, and perhaps the journal, for each trial and each grouped edit. Reading B:
  Document applies and takes back in place. Section 2's table says that only if Gen 1 fails
  "the door copies first", which suggests B for a real change and A for a trial; then
  "by the same code" is not quite true. P4, who holds the document, decides who can copy.
- **1.7 Req 6, part (4), for a member.** "Record's judgement that the record can be made and
  added." Reading A: Record judges each member as it is taken, so a refusal names that
  member's place. Reading B: Record judges only at the closing (Ged 8), so its refusal names
  no member. The two give different answers for the same file of requests.
- **1.8 Rea 2, "no request that changes the document is taken".** Reading A: the language's
  borrow rules make it impossible to write. Reading B: such a request is refused at run time,
  which needs a fourth door cause. Reading C: it waits. Req 8 does not choose.
- **1.9 Ref 1, "the thing in the way, by identity, or the two states, or a member's place".**
  Reading A: exactly one of the three. Reading B: Ged 4 and Ref 4 add the place beside the
  member's own thing, so a refusal can hold two. The table's "Nothing more" is a third case:
  a refusal with no thing, which Ref 1's "three things" and Cli 14's print do not allow for.
- **1.10 Ref 7, "across all three parts".** Numbers, Document, Record and the door are four.
  The door, the tool and the writer are three. The X8 walk covers different names under each.
- **1.11 "one table" (decision 2, Cli 3, section 3).** Decision 2 says the written form "is
  read and written from one table". Decision 14's cost says "the reading of it written by
  hand". Reading A: a table of data drives one general reader and writer. Reading B: a
  hand-written reader and writer for each kind, listed in a table. B is two statements of
  each kind, the fault L88 describes. A needs typed values built from data, which in Rust
  means a macro of our own or outside code, each needing a ruling (standard, section 5; H14).
- **1.12 Sta 3 for a done member.** "After a done request, the new one." Ged 3 says the state
  does not move while a grouped edit is open. Reading A: a member's answer names the opening
  state. Reading B: it names a working state that has no name.
- **1.13 Rea 8, "the journal's undo steps".** The Words paragraph makes an undo step "one
  change, or one grouped edit". Reading A: undos and redos are not undo steps and are not
  listed, so a caller cannot find the undo that a redo must name (Und 2). Reading B: they are
  listed, and then an undo of an undo and a redo are two requests for one thing.
- **1.14 Beg 2 and Beg 6, the starting parts at step 4.** Reading A: the maker takes a value
  with no fields, which is code "for later" (standard, section 9; decision 12 cites that very
  rule). Reading B: the maker takes nothing at step 4, and then Beg 2 is not built and step 5
  changes a public item, which is the cost decision 12 gives for neither choice.
- **1.15 Section 7, X10: "1,000 changes of every kind, each undone and redone through the
  door, ending where they began".** After change, undo, redo the document is as changed, not
  as it began. Reading A: compare after the undo. Reading B: compare after the redo with the
  state after the change.
- **1.16 Cli 14, "An answer goes to standard output; a refusal ... goes to standard error".**
  By Req 4 a refusal is an answer. Reading A: in the fixed-lines form too, so a program reads
  two streams. Reading B: only the words form splits. Nothing says where a trial's "would be
  refused" goes.
- **1.17 Saving.** Req 2 has "saving" with no path; `new` in A7 takes a path. Reading A: a
  session is bound to one path when it starts and saving always writes there. Reading B:
  saving names a path. The clean copy must name one, and nothing says so.
- **1.18 Sta 5, "the document equals the earlier one in all but the counter".** True only
  when the newest undo step is undone. A7 item 8 undoes state 2 while state 3 stands, and the
  result equals no earlier document.
- **1.19 One door, how many documents?** Beg 1 makes one door for the program's life; Req 1
  speaks of "a document the door holds". Reading A: one door holds one document at a time.
  Reading B: one door holds many, one session each. The door's public face differs.

## 2. Results not stated at a limit, when empty, on a loop, or against one state

- **2.1 A file of requests that is empty, or holds blank lines.** Decision 21 sets 1 to
  1,000,000 requests. Nothing says whether 0 is exit 2, exit 3 or "nothing to do" (Ged 6),
  whether a blank line is a member, an error or skipped, or what 1,000,001 exits with.
- **2.2 A request about a grouped edit that is not open.** A member naming a grouped edit
  that was ended by a refusal (Ged 4), abandoned, closed or never opened; a closing with none
  open; an abandoning with none open ("always taken", Ged 7). None of the three door causes
  fits, and 4.9 says the door has only three. How a grouped edit is named at all (Sta 7,
  Chg 1) is not said.
- **2.3 A grouped edit whose members cancel out.** Each member is done, and together they
  leave the document as it was. Ged 5 makes a record and an undo step. Decision 4 says a
  request that leaves the document as it is "makes no record". Ged 6 covers only "no member
  was done". Section 6 recalls an empty record that stopped a save opening again (P8-580).
- **2.4 An undo whose reverse does nothing.** Section 6 lists it as a test under Und 1, but
  no statement gives the outcome. R3 says an undo is a new record; Chg 3 covers changes only.
- **2.5 The outcome of a request that is not a change.** Req 4 allows done, nothing to do or
  a refusal. Not stated: opening a grouped edit, a done member, abandoning, a read, a save,
  a save when nothing was done since the last one, a clean copy, closing a session.
- **2.6 An actor's name of 0 or 201 values.** Section 7 tests 200 and 201. Not stated: who
  refuses (the door, whose causes are three; Record; or the tool before the door), under what
  name, and with which exit. Which characters a name may hold (a line break) is not said.
- **2.7 A written request of 16,777,217 bytes.** Not stated: exit 2 or exit 3, and its name.
  A file of 1,000,000 requests of that size is 16,777,216,000,000 bytes; no limit is set on
  the file itself, and Cli 6 implies it is all read before the door is asked (5.9).
- **2.8 A trial flag that disagrees with its grouped edit.** Chg 1 lets a member carry "for
  real or as a trial run"; Ged 1 sets that at the opening. A trial member in a real grouped
  edit is "left out on purpose" (section 8), yet the typed request can say it. Refused under
  what name, or made impossible to write? The reverse case is not mentioned.
- **2.9 An option where it has no meaning.** The state option on a read or a save; the trial
  option on a read or a save (Tri 1 says neither can be tried); both actor options at once.
- **2.10 `new` onto a file that exists, and an output file that exists.** Overwritten,
  refused, or exit 3? A7 item 10 writes `handout.xhtml` without saying.
- **2.11 Two failures at once.** A command line that cannot be read and a save file that
  is missing or damaged; a damaged save and a refused request. Cli 16 gives no order. "With
  exit 2 the door was not asked at all" implies reading comes first, but it is not said.
- **2.12 The writer on an empty thing.** An empty author (Xht 16 names only title and
  language); an empty docket name for `aria-label`; an empty description for a figure's `p`;
  a docket with nothing in its reading order; a table with no rows; a list item with no text.

## 3. Broken states a stated operation can leave behind

- **3.1 A repair on opening, followed by a read, a trial run or a refusal.** With the R9
  option given, Record repairs as it opens. Cli 2 saves only "if anything was done for real".
  Either the repair is saved, and then a read or a trial run has changed the save file
  against Cli 8 and Cli 16, or it is not, and every later run repairs again. Decision 16's
  cost, "two runs to repair", suggests the first. Whether a repair is a record, who its
  actor is and whether it moves the state are not said.
- **3.2 A state that moves with no change asked.** G4 says snapshots are part of the
  journal, R5 takes them between bursts and R8 at each upgrade. By Sta 1 each record gives a
  new state. A caller that read state N then meets "out of date" against an equal document,
  and a newer program that opens a file for a read may write to it. Section 2's table does
  not list this as something the brief leans on.
- **3.3 Broken states found on opening (Ses 6).** The answer carries them. Not stated: does
  the tool print them, go on with the request, save, or stop, and with which exit. "What is
  done about a broken state is Record's rule" leaves the tool's part unbuilt.
- **3.4 Done, then not saved.** The door answers "done", the state moves, the caller holds
  new identities, and then the save is refused or the session closes (Ses 7, "saves
  nothing"). In the tool Cli 13 handles the words. At the door a caller has a done answer for
  a record that no longer exists anywhere, and no answer says so. This rests on P7.
- **3.5 A trial run in one run of the tool, the real run in the next.** Tri 4 promises equal
  answers "at the same state". Between two runs the file of requests can be edited, the actor
  option can differ, and a repair or a snapshot can come between (3.1, 3.2). The brief should
  say that Tri 4 holds only for the same members, and what the author sees otherwise.
- **3.6 An output file half written.** Exit 3 covers "an output could not be ... written" and
  says the save file is as before. It does not say whether `handout.xhtml` or a clean copy
  may be left partly written, or is written whole or not at all.
- **3.7 A session that ends because the process is killed.** Ses 2 has Record refuse a file
  that is "open elsewhere". If that is a mark left on disk, a killed run strands the document
  against R9. The brief says the refusal is Record's, but section 2's table does not list
  the lock as something it leans on.
- **3.8 A grouped edit ended by a refusal, with a caller that does not notice.** After Ged 4
  the grouped edit is gone. The caller's next members now name nothing (2.2). If they are
  read as changes that name no state, or refused under a borrowed name, a script at step 5
  keeps part of its work outside the group. This is the fault decision 6 exists to stop.

## 4. Contradictions

**Within the brief**

- **4.1 Decision 1 against P4.** Decision 1 would add to G2: "Only the door holds a document
  that can be changed". P4 says which part holds the document, Record or the door, is open
  and waits on the Record brief. If Record holds it, the ruled sentence is untrue.
- **4.5 Req 5 against Ged 11 and Cli 7.** Req 5: "A caller never has to guess an identity."
  Ged 11: "a member may use an identity an earlier member made." In a file every line is
  written before any runs, so line 2 must hold the identity line 1 will make. A7 item 3 does
  exactly this. No spelling stands for "what line 1 made", and a trial run cannot be made
  first, because the trial needs the finished file.
- **4.6 Decision 3 against Cli 9; Cli 6 against Cli 9 and Cli 10.** See the ten, item 9.
  Cli 6: "No part has a default that decides anything unsaid." Cli 9 gives the state a
  default and Cli 10 gives the actor one. If options are not "parts", the brief should say so.
- **4.8 Decision 14 against Cli 2 and Cli 7.** "Everything the door can." Req 2 has opening,
  closing and abandoning a grouped edit as kinds, so Cli 3 gives each a written form. One run
  is one request, and no run leaves a grouped edit open, so an opening is abandoned at once.
  In a file, the file is already the one grouped edit, so those lines, and an undo or a save,
  are refused. Three kinds have spellings that can never succeed, and a member's "grouped
  edit" part (Chg 1) has no spelling at all. Cli 4's round trip is then not of whole requests.
- **4.9 Decision 23 against Tri 4.** Tri 4: the trial's answer equals the real one "field for
  field. One field differs". Decision 23: "the trial's answer would carry the members
  themselves". That is a second differing field, or the real answer carries members too.
- **4.10 Decision 10 against Cli 14 and A7.** Decision 10: a way in "may put a head before
  them and nothing else". Cli 14 adds "that nothing changed", and A7 item 5 adds the state.
  The order also differs three ways: Ref 5 (name, thing, words), Cli 14 (head, words, name,
  thing) and item 5 (head, words, thing, nothing changed, state, name).
- **4.11 Xht 4 against Xht 8, Xht 9 and Xht 16.** "Unlike in everything else give the same
  bytes": identities are not in Xht 3's list, and Xht 8 writes them as `id`. "A change to
  anything Xht 3 lists ... changes the bytes": not for U+FFFE changed to U+FFFF (both become
  U+FFFD), a description on anything but an object, a relation other than the three written,
  an anchor on a thing not written, or a value whose answer is a refusal. The true statement
  is "changes the bytes or the report".
- **4.12 Xht 8 against Xht 11.** "Every element written for a thing with an identity carries
  `id` ... No two are alike." A quotation is `blockquote` holding `p`, and code is `pre`
  holding `code`: two elements for one paragraph. Both carry the id, or the brief says which.
- **4.13 Beg 4 against decision 12.** Beg 4 states what the script host's question holds.
  Decision 12 says "what the question holds, its grants among it, waits on step 5's brief".
- **4.14 The opening paragraph against section 9.** "Every decision that is his is in section
  1", and the three "will build from this text alone". Section 9 lists P2 to P7, P9 and P10
  as holding up step 4, on rulings and briefs outside this text. The brief should say plainly
  that it cannot be ruled, or cannot be planned, before the Record brief.
- **4.19 "All three crates" (section 7, X6).** The door, the tool, the writer and the program
  are four. The program has no statement of what tests it owes.

**Between the brief and its gaps file**

- **4.17a Gap 2 against Cli 3.** Gap 2, choice (a): "Any written form is made from that one
  description." The brief keeps a separate table in the tool that "every new kind of change
  touches ... in the same commit" (decision 2). Gap 13 says the table is "kept ... with the
  typed request", which reads as the door's crate; section 3 puts it in the tool.
- **4.17b Gap 4 against Tri 1.** The rule gap 4 would add to the guide allows a trial "of one
  change or of a whole grouped edit". Tri 1 and decision 5 add an undo and a redo.
- **4.17c Gap 5 against section 8.** Gap 5: "the brief says how it would ask for that at step
  12." The brief leaves it out on purpose and says step 12 "asks for it if it is wanted".
- **4.17d Gap 8 against decision 12.** Gap 8: "The brief fixes the shape of the hand-off now."
  Decision 12 builds nothing of it at step 4 and Beg 6 leaves the starting parts empty.
- **4.17e Gap 13 against Cli 2.** Gap 13: "one run opens, asks, saves and closes." Cli 2
  saves only if something was done for real.
- **4.17f Decisions 21 and 22 answer no gap,** and gap 15's last point (rulings 3, 5, 6, 7,
  11 and 14 come first) is P2 in the brief but no decision.

**Between the brief and the guide**

- **4.2 Section 9's table; brief section 3 against Cli 11.** Section 3: the tool "uses the
  door only". Cli 11: the tool writes "the XHTML, through the writer". The table lets an
  outside item use "The door, Shape work", not another outside item. The program may use
  everything but has "no logic of its own" and "reads nothing of the command line" (Beg 7).
  Step 6 needs the pair. A line for section 9 is missing from decision 22.
- **4.3 Section 9's table; decision 11 and Ref 3.** The guide lets any part use "the plain
  types of Numbers and Document", not Record's. Yet callers are handed Record's state names
  (Sta 1), its undo steps (Rea 8, "The form is Record's"), its repair report (Ses 6) and its
  refusals "under that part's own name" (Ref 3). Decision 11 says the door makes no second
  set of types. H8 fails, or the guide changes; decision 22 does not list it.
- **4.4 Section 9's table; Rea 5 and Xht 12.** "The writer asks Document's answer for
  language at each place." That is a call to Document's code by an outside item, not a plain
  type. Either the door offers each worked-out answer as a request (then Req 2 has more
  kinds, 1.4) or outside items use Document. Gap 12 records that "plain types" is undefined;
  no decision defines it.
- **4.7 V6, C5, C8 and section 2's five actors; decision 9 and Ses 3.** V6: an accepted
  outside change has "the outside program as the actor", in a session the user started. C8: a
  script is a plugin whose results are recorded, and a script is one of the five kinds.
  Ses 3: "No request changes a session's actor", and decision 21 allows one session. Cli 10
  can state two of the five kinds. So a script, a plugin and an AI can never be recorded as
  what they are through the tool, which is how step 5 runs the first script.
- **4.15 R2.** Each record "names what it reads and writes". The brief hands Record "what
  Document handed back" and speaks only of what was written (Req 5, Rea 8). Nothing says who
  supplies what a change read, which R4 needs to judge "worked out from it".
- **4.16 The code standard.** (a) Section 5, no macros without a ruling: see 1.11. (b)
  Section 9, no code "for later": see 1.14. (c) H9, 400 lines to a file: one table holding
  every kind and its parts, when Document's kinds are "many", will not fit, and the brief
  does not say it may be split.
- **4.18 M2 against decision 17.** "The map tool runs before the gate." If the map tool runs
  the command-line tool, the program must be built before the gate starts, and the map needs
  a project file to read. Which project, where it is kept, and the cost in gate time (B3) are
  not said. Decision 17 gives no cost for the recommended choice.
- **4.20 G2 as decision 1 words it: "the same record".** Nothing says whether a record holds
  a time. If Record stamps one, no two askings give the same record, and Tri 4's promise
  about a later real run needs the same care.
- **4.21 X8 and Cli 3.** "A kind with no written form fails a test", and "every walk here
  takes its list of kinds from the one table". A kind dropped from the table (an X6 fault the
  brief plants) is dropped from the walk too. The test needs a second list, from Document,
  and the brief does not say where it comes from.

## 5. The command-line tool

**What is not stated**

- **5.1 No spelling is fixed.** "The spellings below are examples only; the planner fixes
  them", and "Names of types, requests, options and fields are the planner's". Decision 13
  publishes them "from their first release", after which the standard asks a ruling to
  change one. The owner should rule the list of commands, options and exit results itself.
- **5.2 Commands that are not kinds of request have no list.** `new`, `run`, `write-xhtml`,
  the seven reads of Cli 11, the project map, the clean copy's target, the R9 answer and the
  choice of print form. Cli 3's table and its test cover kinds only. An unknown command, no
  arguments, and a request for help or a version have no stated result.
- **5.3 A written request on a command line is not the same characters as in a file.** Cli 5
  puts text "between quotation marks". In `text="Lab handout 3"` the shell removes them, so
  the tool sees none; in a file they stay. Is one request one argument or several? Cli 4's
  round trip and decision 21's count of bytes need the answer. Decision 2 says there is
  "exactly one written form".
- **5.4 Options against parts.** The state, the trial and the actor are parts of the typed
  request (Chg 1, Ses 1) but options of the tool (Cli 8 to Cli 10). The written form is then
  not the whole request, and nothing says where an option may stand or how it is spelled in
  a file's line, if at all.
- **5.5 The file of requests.** Its encoding, its line ending (the tool runs on Windows too),
  whether a last line needs an ending, blank lines, comments, and whether a raw line break
  inside quoted text is an error. Cli 5 gives "any Unicode scalar value by number" but not
  the spelling, nor which characters must be written that way.
- **5.6 The fixed lines for a program (Cli 12).** "Each a name and a value." Not stated: the
  names, the separator, how a value with a line break or the separator is written, how a list
  or "one thing in full" becomes lines, the order of lines, and the output's encoding.
- **5.7 The words for a person.** Refusal words are made by the part that owns the cause.
  Nothing says where "Done. Wrote the project's facts. State 1." is made, or whether A7's
  sentences bind the builder. If the door makes them, the answer carries English.
- **5.8 The tool's own causes (Ref 6).** Each "has its own name". No list is given for exit
  2, 3 and 4: missing part, unknown part, given twice, wrong kind, unknown command, too long,
  too many, file not found, file exists, output not written, damaged save.
- **5.9 Order of work in one run.** Is a whole file of requests read and checked before the
  door is asked? "With exit 2 the door was not asked at all" needs it. If a part's kind can
  only be judged against the document, it cannot be.
- **5.10 Where a read goes.** Cli 11 says each read "prints". A7 item 10 writes the XHTML to
  a named file and prints a report. Whether the XHTML or the project map can go to standard
  output, and where the writer's report goes in the fixed-lines form, is not said.
- **5.11 The project map.** M1 says it shows "dockets, pages, frames, text flow and nesting".
  Its form, and what stands for text flow and nesting before steps 8 and 9, are not stated.
  Two builders would write two files, and M2 compares a saved one.
- **5.12 The actor through the tool.** See 4.7. Also not stated: what `new` records, since
  making a project makes no record, yet A7 gives the actor on that run.

**Writing A7's command lines from the brief alone: each guess**

- **5.13 Item 1.** Guessed: the command's name, that the path is a bare word and not a named
  part (Cli 3 says parts are "by name"), the spelling of the person option, and that a new
  project is saved at once with no record.
- **5.14 Item 2.** Guessed: the kind's name `set-fact`, its parts `name` and `text`, the
  word `title` from a closed list, and the quoting (5.3).
- **5.15 Items 3 and 4.** Guessed: the four kinds' names and parts, which the brief cannot
  give because Document's list is not ruled; that "a text holding a title paragraph" makes
  two identities; the identities 3, 4 and 5 written into lines 2 to 4 (4.5); the spelling
  `run`; the trial option. The linked text [5] is made here, though D1 has a docket own its
  linked text, so a reader expects it to exist with the docket [1].
- **5.16 Item 5.** Guessed: the order of the printed pieces (4.10) and which stream carries
  the state.
- **5.17 Item 6.** Guessed: the spelling `--at` and the written form of a state. "State
  names are shown as counts"; if the true name is a seal, the author types a long number
  copied from earlier output. Nothing says so.
- **5.18 Item 7.** No command line is given. Guessed: the same line as item 2.
- **5.19 Items 8 and 9.** Guessed: `step=` for both the undo step and the undo to redo, and
  how the author learns that the undo's state is 4 if undos are not listed (1.13).
- **5.20 Item 10, "Left out: nothing".** No request in the walk sets the project's language.
  Xht 16 reports "An empty title or language". Either a new project has a language, which
  is not said, or the walk's output is wrong.
- **5.21 Item 10, "Not in the reading order: 0".** No request in the walk puts paragraphs [6]
  and [7] into a reading order. Either Document does so when text is made, which is not
  said, or `page1.txt` needs more lines and the count "4 of 4" is wrong.
- **5.22 Item 10, the file.** Guessed: everything in section 6 below; and that the docket
  [1], written as `section`, has a name to put in `aria-label`.
- **5.23 Item 11.** Guessed: that the command line is read before the save file is opened.

## 6. The XHTML writer

**Where two builders would not produce the same bytes**

- **6.1 The first lines.** An XML declaration or none; a DOCTYPE or none; a `meta` for the
  character set or none; the order of `title` and `meta` in `head`.
- **6.2 White space.** Line breaks and indents between elements, the line ending, a last
  line ending. Inside `p` and `pre`, whether runs of spaces and line breaks are kept.
- **6.3 Small forms.** The order of attributes on one element; which quotation mark wraps a
  value and which is escaped ("the quotation mark too"); `&lt;` against `&#60;`; an empty
  element as `<meta ... />` or with an end tag; a `colspan` or `rowspan` of 1 written or not.
- **6.4 Characters XML forbids or alters.** Xht 9 names only U+FFFE and U+FFFF. Not stated:
  U+0000 to U+001F apart from tab and the line breaks, which XML 1.0 forbids, if Document
  allows them; a carriage return, which a reader turns into a line feed unless written by
  number; a tab or line break inside an attribute, which a reader turns into a space.
- **6.5 Which things get an element.** Linked text [5] has an identity and no row in Xht 11.
  `ol`, `ul`, `tr` and `blockquote` stand for no single thing. See also 4.12.
- **6.6 Paragraphs that follow one another.** Two quotations: one `blockquote` holding two
  `p`, or two. Two code paragraphs: one `pre` or two, and what joins them.
- **6.7 Lists (Xht 13).** A deeper list inside the `li` before it, or beside it. Whether the
  made-up list for a level passed over is `ol` or `ul`. Whether a numbered list that resumes
  carries a start number. Whether a change of kind at a deep level ends the outer list.
- **6.8 Tables.** What a cell holds: bare text or `p`. The values of `scope`, above all for
  a header cell that covers a block. The order of several ids in `headers`. Whether `thead`
  and `tbody` are written. What stands at a position a merged block covers.
- **6.9 Figures and captions.** `figcaption` first or last in `figure`. Caption text bare or
  in `p`. Which element takes the caption paragraph's `id`. A thing with two captions.
- **6.10 A `cites` pointer.** "Its words are the anchor": the anchor's name, as stored?
  With no anchor the words are left out (Xht 16); is an `a` with no words written, or
  nothing? The form of the address (`#v12`) is implied, not stated.
- **6.11 Footnotes.** Where the number is written, and in what element. Xht 15 counts
  "among the footnote pointers", so a footnote pointed at twice has two numbers and one
  `aside`. "Of the project in reading order": a reading order is a docket's (Xht 10); the
  order across dockets must be said. The order of several `aside` at a docket's end. A
  footnote with no pointer. A pointer inside a footnote.
- **6.12 `data`.** "The exact value in `value`": the written form of a decimal with its
  places, a ratio, a unit, an uncertainty and a count of significant figures (C2).
- **6.13 Language and run roles together.** A run that is emphasis and in German: `em`
  holding `span`, or `span` holding `em`. A run with two roles. A whole paragraph in another
  language: `lang` on the `p`, or a `span` inside it. Where one span ends and the next starts.
- **6.14 The report.** Its fixed names (Xht 5, Xht 16 give none), its order, its form, and
  what stands for "by identity" when the thing is the project, which has none.
- **6.15 A role, relation or pointer with no row in Xht 11.** Document's lists are not ruled
  (P13). Xht 5 implies "reported", but not what, if anything, is written in its place. The
  same holds for the page-number pointer: nothing, or an empty element.
- **6.16 Xht 3's list.** It does not name the text itself, a docket's name or the order of
  dockets, all of which are written. A builder who holds to "only what Xht 3 lists" writes
  less; P10 leaves the order of dockets unstored.

**Can the proof pass with a wrong writer?**

- **6.17 Yes, in five ways.**
  - (a) Check one, "alike in meaning, unlike in look, same bytes", passes for a writer that
    writes nothing, or the same file every time.
  - (b) Check two, "each change of a stored meaning changes the bytes", passes for any writer
    that dumps each meaning somewhere, in any element. It cannot be met as stated (4.11).
  - (c) Check three is the writer's own output, saved. A browser shows no difference for a
    wrong `id`, `headers`, `scope`, `role`, `aria-level`, `lang`, `data-anchor` or `value`,
    for two elements with one id, or for an `ol` set straight inside an `ol`.
  - (d) Nothing checks that the file is well-formed XML. A browser given the file as HTML
    forgives a bare `&`; only as XHTML does it stop. The brief does not say how he opens it.
  - (e) "The same bytes on every machine" (Xht 2) is tested on one machine, 100 times.
  A small well-formedness check of our own, and a second reading of the file back into the
  list of meanings it should hold, would close (c) and (d) without outside code.
- **6.18 The proof document builds both of its "alike" documents by the same requests,** so
  their identities match and 4.11 stays hidden. A pair made in a different order would show it.

## 7. The decisions list

**Each in turn**

- **7.1 Decision 1.** Rulable, but offers no other choice and "Cost: none known". Its wording
  depends on P4 (4.1) and on whether a record holds a time (4.20).
- **7.2 Decision 2.** Rulable. Hides a second decision: how one table yields typed values
  without a macro or outside code (1.11).
- **7.3 Decision 3.** Rulable, with three plain choices. Cli 9 quietly takes choice (b) for
  the tool (4.6); he should be told that when he rules.
- **7.4 Decision 4.** Rulable. Silent on a grouped edit that cancels out (2.3).
- **7.5 Decision 5.** Rulable. The cost is understated: a trial costs a copy of the document
  as well as the change (1.6), which matters to B3's budgets.
- **7.6 Decision 6.** Rulable; cost and other choice are plain.
- **7.7 Decisions 7 and 8.** Not really decisions once decision 1 is ruled: the other choice
  in each is "a second way in", which decision 1 forbids. One line could cover both.
- **7.8 Decision 9.** Rulable as far as it goes. It does not show the cost that matters:
  a script and an outside change cannot be recorded under their own actor (4.7).
- **7.9 Decision 10.** The other choice's cost is "those", so it is not a real choice. The
  real open point, what a way in may add after the three things (4.10), is not offered.
- **7.10 Decision 11.** Rulable. Its cost omits that callers also see Record's types (4.3).
- **7.11 Decision 12.** Rulable, both choices plain. It recommends against the triage; the
  reason is given. See 1.14 for what is built under the recommended choice.
- **7.12 Decision 13.** Gives no cost for the recommended choice. The cost is real: every
  spelling the planner picks is frozen at the first release (5.1), while Document's draft 2
  "may rename" what those spellings name (P13).
- **7.13 Decision 14.** Six rulings in one item: a spelling for every kind; one run, one
  session; a file is one grouped edit; any change as a trial; two print forms; no outside
  code. The other choice answers only the first. Not rulable in a line.
- **7.14 Decision 15.** Rulable. Leaves the exits for the limits unassigned (2.1, 2.7).
- **7.15 Decision 16.** Rulable in outline only: "The wording waits on the Record brief", and
  what the option's answers are is unknown. See 3.1 for what it leaves unsaid.
- **7.16 Decision 17.** Rulable. No cost given for the recommended choice (4.18).
- **7.17 Decision 18.** Rulable, but its "reads through the door" and the tool's use of the
  writer need section 9 changed (4.2, 4.4), which is not offered.
- **7.18 Decision 19.** Three rulings. (a) is plain. (b) gives no other choice and no cost,
  and rests on an order Document does not store. (c) gives no other choice for any of its six.
- **7.19 Decision 20.** Two rulings in one: the proof, and no outside code. The cost of the
  recommended choice is not stated: nothing checks that the output is XHTML at all (6.17).
- **7.20 Decision 21.** Five rulings in a table. One reason is "A choice". "Sessions on one
  document: 1" is a limit of another sort. "Each can be widened later" sits oddly beside
  decision 13, under which the tool's limits are published things.
- **7.21 Decision 22.** Not a decision. It lists what follows from the others, and cannot
  be ruled before them. Its list of terms lacks "counter" (1.1) and "way in"; its list of
  guide wording lacks section 9's table (4.2, 4.3, 4.4).
- **7.22 Decision 23.** Long, and by its own last line does not hold up step 4. It could be
  moved to the briefs of steps 5 and 15, keeping here only what Tri 4 and Cli 7 build.

**Pairs that cannot both be ruled as recommended**

- **7.23** Decision 1 and P4 left open (4.1).
- **7.24** Decision 3 and Cli 9's default under decision 14 (4.6).
- **7.25** Decision 5 (Tri 4) and decision 23 (4.9).
- **7.26** Decision 9 and decision 14's "Everything the door can" (4.7, 4.8).
- **7.27** Decision 4 and decision 6 as Ged 5 words it (2.3).
- **7.28** Decision 12 and Beg 2 (1.14).
- **7.29** Decision 11 and decision 18, each against section 9's table unless decision 22
  also changes that table (4.2 to 4.4).
- **7.30** Decision 2's "exactly one written form" and decision 14's two carriers, the
  command line and the file (5.3).
- **7.31** Decision 21's 16,777,216 bytes and decision 14's request on a command line (8.1).

**Decisions that are missing**

- **7.32** The list of commands, options and fixed-line names as a published thing (5.1).
- **7.33** Whether callers may use Record's types and Document's functions (4.3, 4.4).
- **7.34** How a line of a file names what an earlier line made (4.5).
- **7.35** Whether a session's actor can be set for one grouped edit (4.7).
- **7.36** The door's further causes and the outcomes of requests that are not changes (2.2,
  2.5).

## 8. Worked numbers and limits

- **8.1 16,777,216 bytes.** It is 2^24; the figure is right. The reason, "Holds a paragraph
  of 1,000,000 places", is not a derivation. A place is a Unicode scalar value (section 6,
  L99). In UTF-8 that is at most 4,000,000 bytes. Written "by number", at ten bytes each if
  the spelling were like `\u{10FFFF}`, it is 10,000,000; 2^23 is 8,388,608, so 2^24 would be
  the first power of two that holds it. The brief should say that, and whether 1,000,000
  places is Document's limit. Also: no command line can carry it. Windows allows about
  32,767 characters for a whole command line, and Linux 131,072 bytes for one argument. So a
  request near the limit can only come in a file, and a file is always a grouped edit.
- **8.2 1,000,000 requests in a file.** "A choice", with no reason. With 8.1 a file may be
  16,777,216,000,000 bytes. Section 7 tests 1,000,000 and one more, and 100,000 members with
  the last refused, under B3's budgets of 30, 60 and 180 seconds. No sum shows they fit.
- **8.3 200 Unicode scalar values for an actor's name.** Given as "Document's limit for a
  name", from a brief that is not ruled; section 2's table does not list it.
- **8.4 An A4 page, 30,240,000 by 42,768,000 units.** Right: 50,800 units to the point is
  144,000 to the millimetre, and 210 and 297 millimetres give those two numbers.
- **8.5 65,536 cells, nine list levels, 100,000 members, 1,000 and 100 repetitions.** 65,536
  is 2^16 and no reason or owner of the limit is given. Nine agrees with Xht 11. The others
  have no reason; X10 asks only for "hundreds". "1,000 changes of every kind", each undone
  and redone, with kinds that are "many", is some hundreds of thousands of requests; no sum
  against B3.
- **8.6 Counts that agree.** Five exit results, 0 to 4. Three door causes. Five requests in
  Ged 2. Four places in Req 6. Four requests making five identities, [3] to [7], with [8]
  next. States 0 to 5 through A7. Heading levels 1 to 5 as `h2` to `h6`, level 6 as
  `aria-level="7"`. Four run roles. Three facts. Fifteen gaps; 23 decisions; nine triage gaps.
- **8.7 "Seventeen acts" (section 6, L96).** The list reaches seventeen only if "drawing a
  frame, alone or into a thread" is counted as two. Otherwise it is sixteen.

## Sections that gave nothing to report

- **Brief 4.3, States,** apart from 1.12, 1.18 and 3.2: Sta 2, Sta 4 and Sta 6 are clear and
  testable, and two requests against one state have a stated result.
- **Brief 4.8, Undo and redo,** apart from 1.13 and 2.4: what is Record's is said to be.
- **Brief 4.6, Trial runs,** apart from 1.6, 3.5 and 4.9: Tri 3 and Tri 5 are clear.
- **Brief section 2,** the table of what is leaned on: clear in form. Three things are
  missing from it (3.2, 3.7, 8.3).
- **Brief section 5, the four questions (A6):** each is answered, and agrees with Req 7.
- **Brief section 6, the look-backs,** apart from 8.7: each names its tests; the old facts
  were not checked, as the cards were not read.
- **Brief section 8, left out on purpose:** each item says where it goes.
- **Guide rules checked and found to agree:** G6 (no server; decision 13), R3 (Sta 5, Und 1),
  R7 (Ged 5, Und 5), R10 (4.9, apart from 4.10), R12 (through the door), M7 (decision 17,
  apart from 4.18), X13 (the tool as the outside way in), X14 (nothing at step 4), H14 (no
  outside code in any of the three), F1 and H3 (Req 7).
- **The code standard,** apart from 4.16: the one printing module, one-line messages and
  fixed names for refusals are all carried.
