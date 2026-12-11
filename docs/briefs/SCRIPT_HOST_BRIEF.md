# The script host: the brief for step 5

**Draft 1, 2026-12-10. Proposed; not ruled.** The owner asked on 2026-12-10 whether everything that
can run in parallel is running while step 1 (Numbers) waits for its review. Step 5 of the build
order is the script host, proved by the first authoring script (C5), run from the command-line tool.
Code is "in early" by his ruling (section 12). Nothing is built before he rules, so every decision
that is his is in section 1, stated so that no other file is needed to rule on it. This draft has
had no second opinion (W4) and no blind read. Whatever the guide has not ruled is **proposed** here.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L176 to L187 are
look-backs in `SCRIPT_HOST_LOOKBACKS.md`, answered by cards Script 1 to 3
(`docs/lessons/LESSON_SCRIPT_1.md` to `3`); card K is `LESSON_DOCUMENT_K.md`, as corrected; "list
gap 1" to "list gap 7" are the gaps at the end of that list. "The triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`, and "finding 5.3" is a finding of
`docs/reviews/GUIDE_BLIND_READ.md`. The door brief (`DOOR_BRIEF.md`, draft 1, being revised), the
Record brief (`RECORD_BRIEF.md`, draft 1) and the Document brief (`DOCUMENT_BRIEF.md`, draft 3) are
not ruled; their statements are cited by their own names (Tri 4, Ged 4). "The package brief" is
`PACKAGE_BRIEF.md`, written beside this one.

**Words.** These are not in guide section 2 and would go there first (H10). A **run** is one working
of one script. **Script text** is a script as its author wrote it; C5 calls it "readable source",
and section 2 gives "source" another meaning. A **module** is a piece of WebAssembly the script host
can work; the **translator** makes one from script text; the **runtime** is the outside code that
works one. **Sealed off** means: able to reach its own memory and the requests the script host
offers, and nothing else. An **input** is a named value handed to a run by whoever starts it. A
**grant** is leave for a run to reach one named thing outside the seal. A **message** is a line of
text a script says to its author. A **preview** is the answer to a trial run of a script. The
**interface** is the numbered set of requests the host offers a module. An **instruction** is one
step of a module's work, as the runtime counts it. "Script" always means an authoring script; a
**page script** is code an exported page carries for the reader's own program. The door brief's
words are used as it defines them: caller, request, answer, session, state, working state, member,
undo step, written form.

## 1. Decisions for the owner

Every item is **proposed**, with the recommended answer, the reason, the other choice and its cost.
Open rulings 15 and 8 hold up step 5 (section 24); they are decisions 1 and 2. Decision 3 is a
ruling H14 asks for and no open ruling names.

1. **Open ruling 15: the language an author writes a script in.** The guide says it is "chosen by
   writing the first script of rule C5 in each candidate and judging the result". So this decision
   is the trial, not the choice. He rules on (a) to (d) now, and on the language after the trial.
   - (a) *The candidates.* Four are recommended.

     | | Candidate | How its text is run | Outside code it brings |
     |---|---|---|---|
     | A | A small language of Verity's own | Verity's own translator | None beyond the runtime |
     | B | A stated subset of JavaScript | An interpreter, kept as a module | The interpreter |
     | C | Starlark, small, in Python's style | An interpreter, kept as a module | The interpreter |
     | D | Lua | An interpreter, kept as a module | The interpreter |

     *A* can hold whole numbers, ratios and decimals and nothing else, refuse a sum that does not
     fit, and speak in Verity's own words; but it must be designed, described and kept (standard
     section 9), and no author knows it yet. *B* is the most widely read, and a reader interaction
     (C6) will in the end be page script in a browser; but its one kind of number is a double
     (decision 5). *C* is small, made to be run sealed off, with whole numbers of any size. *D* is
     small and widely used; its whole numbers wrap round. For B, C and D the interpreter is outside
     code twice over: its text, and a module built from it outside the workspace. This is general
     knowledge, to be checked in the trial.
     Old facts: neither old system ever ran anything an author brought, so the cards hold no lesson
     on a language. The old notes left it open ("a restricted JavaScript/TypeScript subset, a
     purpose-built language, or another isolated runtime? Do not answer until the sandbox spike"),
     and no such trial was made. One draft records his approval of "the engine interprets no source
     language" (L176, L179); all four keep that, since the core holds no language. Not candidates:
     Typst's own scripting (decision 2); a language translated outside the app, such as Rust (C5);
     Python, for its size.
   - (b) *What is written,* in each: the first script of C5, as Cap 1 to Cap 7 describe it, and a
     second script with one fault and one loop that never ends, both against the same four requests
     (3.3).
   - (c) *What he judges.* Can he read the first script aloud and say what it does? How many ideas
     must an author learn? Does a length stay a whole number, with no double anywhere? Does a sum
     that does not fit refuse, or wrap round? What does the author see for the fault: the line, in
     plain words? Does the endless loop stop at the limit, with nothing changed? Do two runs in two
     processes ask for the same members? What outside code comes with it: how much, under what
     licence, built by what tools?
   - (d) *How it is run.* Round 1 is on paper: the scripts as text, read by him. It needs no outside
     code and can start at once. Round 2 runs the two he prefers in a throwaway folder outside the
     workspace, on his word, because it brings outside code onto the machine before any is ruled in
     (H14). Nothing from the trial becomes product code.

   Other choice: choose now, with no trial. Cost: against the guide's own rule for this ruling.
   Three things here wait on the choice and nothing else does: decision 5b, the line number in a
   refusal (Flt 2), and the first script's own cases (section 6).
2. **Open ruling 8: does anything besides WebAssembly run in the app?** Recommended: (a) *No.* The
   only code that runs in the app and is neither Verity's own nor ruled outside code is a module in
   the script host: no second runtime, no plugin loaded as machine code, no interpreter joined to
   the program directly. A separate program (O11) and a reader interaction (C6) run outside the app,
   and a formula is a stored form, not code (C4). (b) *Typst text typed by an author is not run.* No
   text an author types becomes Typst source. An equation keeps its source as text the core does not
   read (Document brief, decision 25E); what makes its rendition is asked again at steps 8 and 12,
   which this ruling also holds up. Reason: one wall to prove. Both old systems held Typst in by
   never letting an author's text become Typst source, and in the older one that layer was tested;
   the innermost wall was never asked by a test for a file, a package or the date (L177). With (b),
   nothing an author types can reach the WebAssembly runtime Typst brings for its own plugins
   (L178). Other choice for (a): plugins as machine code. Cost: nothing seals them off, and loading
   one needs the unsafe code H6 bars. Other choice for (b): let an author type Typst. Cost:
   documents are tied to Typst and S3 no longer holds.
3. **The runtime, as outside code (H14; list gap 5).** Recommended: one runtime of the interpreter
   kind, pinned, used by the script host's crate and no other (section 19). The candidate is wasmi:
   it works a module one instruction at a time and makes no machine code; it counts instructions, so
   a limit on work is exact and the same on every machine; it is small. The old trees carried wasmi
   1.1.0, because Typst 0.15.1 asks for it, and no old code used it (L178). How a runtime works is
   said here from general knowledge: none was built, run or looked up for this brief. Its version,
   licence, size and unsafe code are checked when it is pinned (standard section 1), and round 2 of
   decision 1 tries it. Other choices: (b) a runtime that turns a module into machine code, such as
   wasmtime. Cost: far more outside code, for speed the first script does not need. (c) A runtime of
   Verity's own. Cost: a large part to own and prove, at the one place where a fault lets a script
   out. He should also know: if Typst is used as it is (open 6), it brings a WebAssembly runtime
   into the workspace too, and the gate refuses two versions of one crate; the two pins would move
   together.
4. **What a run can reach (C7; list gap 3; finding 5.3).** Recommended, in three parts.
   - (a) *Sealed off, by form.* A module may ask only for the requests of the interface. One that
     asks for anything else is refused before it starts, and nothing is supplied as an empty
     stand-in. So a run has no files, no network, no clock, no random source, no fact of the machine
     (its name, language, time zone, count of cores or settings), no other project, program or
     module, and no second thread.
   - (b) *No grants at step 5.* The first script needs none, and neither the interface nor the
     door's question has a place for one (the standard keeps out code for later).
   - (c) *The rule for grants, ruled now and built later.* The author grants, by script and by
     project, when a run first asks. A grant is kept on the machine and never in the save file, so a
     document sent to someone arrives with no grants. A script cannot grant itself anything. What a
     run reads under a grant is an input and is recorded (O2), and its record names its grants.

   Reason: the old job worker ran any program an operator named, held by a time limit and nothing
   else, with the worker's own files, settings and network (L176, L181). Seven of the ten old grants
   could be given by a tool to itself (L183). Other choice for (b): build (c) now. Cost: it needs a
   place to ask the author, which is the window's (step 10). Other choice for (c): a grant is a
   record and travels with the document. Cost: a document carries leave to read files on a machine
   its author never saw.
5. **Doubles inside a script (G1; list gap 4).** Recommended: (a) no request of the interface takes
   or gives a double; a script hands the door whole numbers, ratios and decimals in the door's
   written form. (b) At step 5 a module that holds any floating-point instruction is refused before
   it starts. Reason: "same script, same inputs, same state, same members" then holds by form.
   WebAssembly's doubles agree on every machine except in the bits of a result that is not a number,
   which an old note named as a way for answers to differ (L179); and a script that made whole
   numbers out of doubles would round with no name and no stated loss (N3). Cost: (b) rules out any
   candidate whose interpreter needs doubles, and JavaScript's does, so (b) is ruled with the
   language. Other choice: allow doubles inside a module, and offer the named rounding of Numbers as
   a fifth request, a double going in as its raw bits (G1). Cost: one more published request.
6. **How a script asks (G2).** Recommended: in the door's one written form. A script hands the host
   one written request, as characters, and gets back the answer as the fixed lines the tool prints
   for a program (door brief, Cli 3, Cli 12). The interface is four requests: ask the door; read an
   input; say a message; stop with a message. Reason: every kind of read and change the tool has is
   then open to a script, with no second table of kinds. The older system restated its set of
   requests twelve times in five forms, and ten ledger rows came from two forms disagreeing (door
   brief, decision 2). Cost: a script builds and reads characters; and the table of written forms
   must live in the door's crate, not the tool's, so that the host may use it. Other choice: one
   typed request for each kind. Cost: that second table.
7. **What a script may read (R2, R4).** Recommended: the stored document of its own project, at the
   working state of its own run, and what Document works out from it alone, thing by thing (Rds 1 to
   Rds 4). Not the journal, an asset's bytes, another project, or a settled line or outer box; not
   the selection, which whoever starts a run may hand in as an input (C5). Every thing a run reads
   is named in its record as worked from (Record brief, decision 8d). Reason: R2 has a record name
   what it reads; and an old ruling let an extension see "intent, never solved values", because a
   place or a page number once shown to outsiders could never change again (L179). Cost: under R4 a
   later undo of something a run read is refused until the run is undone, so a script that reads
   widely blocks more; the plain Undo key is not affected. Other choice: name only what the script
   says it used. Cost: an undo can leave a run's result standing on a value that is gone.
8. **Limits, and what stops a run (C9; list gap 2).** Recommended: no limit is a time. A run is
   stopped by a count, so it stops at the same place on every machine (B3 and P5 trust no timing);
   the numbers are in decision 15. A run ends in one of seven ways: the script finishes; it stops
   itself with a message; the door refuses a request; a limit is reached; the module faults, as by
   dividing by zero; the module is refused before it starts; or whoever started it stops it. All but
   the first leave nothing: the grouped edit is abandoned and no record is made (C9). Reason: the
   old limits sat on a run's inputs, hardly ever on its steps, its records or its memory. A Typst
   run could "recurse and hang the process", and nothing could stop one (L177, L186). Other choice:
   a limit in seconds as well. Cost: a run that passes on one machine and fails on another, and a
   clock in the host.
9. **A refused request ends the run (C9, R7).** Recommended: the first request the door refuses ends
   the run and nothing of it is kept; the script is not handed the refusal to carry on from (door
   brief, Ged 4). A script cannot ask the door to run a script, to undo, to save or to open a
   grouped edit: one run is one grouped edit. Reason: "all or nothing" can then be tested for every
   kind of request. The old importers kept what landed before a refusal, as one undo step, with
   nothing to mark it as a part (L186; P8-602). Cost: a script cannot try one thing and fall back to
   another; it reads first. Other choice: hand the refusal to the script. Cost: the door needs a
   trial of one change inside an open grouped edit, which its brief leaves out.
10. **A trial run, and what binds it (C5; triage gap 7).** Recommended: (a) a trial works the script
    whole, by the same code as a real run, on a working state, and keeps nothing. Its answer is a
    preview: every member the script asked for, in written form, with the messages and what the
    record would be given (Prv 2). (b) The preview names the state it was made on and carries a
    fingerprint of its own contents. (c) Accepting a preview asks the door for its members, for
    real, naming its state. The script is not worked a second time. If the document has moved, the
    accepting is refused as out of date and nothing changes. A script can also be run for real with
    no preview; it is then worked once. Reason: what the author saw is what is done; and once a
    clock or a file can be granted, a second working could differ from the first. Cost: a preview is
    a thing the tool writes to a file and reads back. Its fingerprint shows damage, not who made it:
    anyone can write a preview by hand, and its record would name a script that never ran. Until
    signing (V8) that is true of every actor. Other choice: the real run works the script again,
    bound by the state, the text's fingerprint and the inputs. Cost: little at step 5, where a run
    can reach nothing that changes; the rule must be built again when grants arrive.
11. **What is recorded of a run (C8, O2, R2; list gap 1; triage gap 2).** Recommended, in four
    parts.
    - (a) *One record.* A run that changed something is one grouped edit, so one record and one undo
      step (Record brief, decision 2). Its writes are the run's results.
    - (b) *Its actor is the script,* of the kind script, under the script's name; who started the
      run is among the items given. The door can then tell what a person last wrote from what a
      script wrote, which O7 needs.
    - (c) *What is given* (Record brief, decision 14), each as a labelled item: the script's name;
      the fingerprint and length of its script text; the language's name and the translator's
      version; the interface's number; every input, as written; the actor who started the run; the
      limits in force; and, for a package's script, the package's name, version and fingerprint. Not
      given: the script text, the module, the messages, or the script's steps (O2).
    - (d) *A run that changed nothing, failed or was stopped makes no record.* Its messages and its
      refusal are shown and not saved.

    Nothing given is ever compared in order to refuse an opening or an edit: an old approval named
    the build of its program, so every new build made every approval stale (L183, L197). Reason for
    (c): no old maker kept its source's fingerprint, its options, its inputs and its own version
    with the document; the fullest account lay in a file beside the document under no seal (L184,
    L185). Cost: from the save alone a reader learns which script ran, by fingerprint, but not what
    it said. Other choice: give the script text too. Cost: every run adds its script's length to the
    save file. Other choice for (d): a failed run makes one record of its refusal. Cost: C9 says
    such a run "changes nothing", and G4 makes every record part of the truth.
12. **How a reader interaction is kept out (C6, C7; finding 5.4).** Recommended, by four things a
    tool can check. (a) The host works one kind of thing, an authoring script; the door has one
    request that reaches it, and none hands it a page script. (b) Everything a run changes is a
    member of a grouped edit at the door, so the host cannot change "only that reader's copy". (c)
    No exporter uses the host's crate, and nothing of the host, the runtime or a module is written
    into an exported publication (H8). (d) Section 2 takes the triage's lines: "script" is an
    authoring script, and "page script" is what E3, E6 and X13 mean. Other choice: one host for both
    kinds. Cost: against C7, and a published page would need the runtime to be read.
13. **What the first script does, exactly (C5; finding 10.1; triage gap 6).** C5 says: "for every
    figure in a given list, add a numbered caption in the caption style". Five points need his word;
    Cap 1 to Cap 7 and Num 1 to Num 5 state them in full.
    - (a) *The list* holds objects, each named on the command line by its anchor or its identity.
    - (b) *Where a caption goes:* a new paragraph at the end of one linked text, which is a second
      input. Other choice: a new frame under each figure. Cost: it needs the figure's outer box and
      a place for the frame, which are steps 7 and 9.
    - (c) *Its words:* a label, an input such as "Figure"; a space; a pointer that shows the
      figure's number; a full stop. The script writes no digit.
    - (d) *The caption style* is named by an input; if the project has no style of that name, the
      script stops and names it (R10). No rule ties a role to a style, so it cannot be found any
      other way.
    - (e) *The number,* which the Document brief's decision 21 leaves to step 5: Document gains a
      text pointer that shows an object's figure number, counted through the whole project in
      reading order among captioned objects, never stored. Other choice: count afresh in each
      docket. Cost: two figures called "Figure 1" in one handout.

    Reason: the one old worked-out answer that was saved, a contents list written into the text as
    words, stayed stale until someone asked again, and nothing did (card K, L60).
14. **Where a script is kept (finding 5.2; triage gap 3).** Recommended: at step 5 a script is a
    file of script text handed to the command-line tool; from step 6 a package may supply one. A
    project that carries its own script is ruled before step 10; recommended then: as an asset
    holding its script text. A script that cannot be found is not run, and what earlier runs
    recorded stands (C9). Other choice: carry scripts in the project now. Cost: Document gains a
    kind of asset before anything can show or edit one.
15. **Limits that are choices.** Each is one named number in one place, and tests hand in small
    ones. Each can be widened later without stranding a document.

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | Instructions worked in one run | 1,000,000,000 | A choice; set again by measuring (P5) |
    | A module's memory | 67,108,864 bytes | A choice: 1,024 pages of 65,536 |
    | Calls inside calls | The runtime's own, stated when pinned | The runtime |
    | Script text | 1 to 1,048,576 bytes | A choice |
    | A module | 1 to 16,777,216 bytes | The Record brief's limit for one item |
    | Requests asked in one run | 1,000,000 | The door brief's file of requests |
    | Messages of one run, together | 1,048,576 bytes | The old worker's limit on output (L181) |
    | Inputs of one run | 0 to 32; 16,777,216 bytes together | The Record brief's given items |

16. **Pointers, not decisions.** *Other parts:* the door gains a request to run a script, one to
    accept a preview and one to check a script (Qst 3); a field in its starting parts for the host
    (door brief, Beg 4); and the table of written forms (decision 6). The tool gains their written
    forms. Document gains the figure-number pointer, and the XHTML writer a row for it. Record
    changes nothing. *The gate:* the runtime adds build time to every gate; the measurer times Quick
    and Full with it in, and the budgets are ruled before the part is merged (B3). *Guide wording
    that would follow:* section 2 (the terms under "Words"); C5, C7 and C9; the notes in sections 9
    and 19; open 8 and 15. The brief writer may not edit the guide.

### The ruling table

One line each; the reasons and the costs are above. **Nothing here is ruled.**

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1a | Candidates for the language (open 15) | Own; JavaScript; Starlark; Lua | Another list |
| 1b | What the trial writes | The first script; one with a fault and a loop | Other scripts |
| 1c | What is judged | Eight questions, by him | Other questions |
| 1d | How the trial is run | On paper; then two, outside the workspace | Choose with no trial |
| 2a | Anything besides WebAssembly (open 8) | No | Plugins as machine code |
| 2b | Typst text typed by an author | Not run | Allow it |
| 3 | The runtime (H14) | wasmi, pinned, in the host only | wasmtime; or Verity's own |
| 4a | What a run reaches | Its memory and the interface only | None offered |
| 4b | Grants at step 5 | None built | Build them now |
| 4c | The rule for grants, built later | The author's; on the machine only | A record in the save |
| 5a | Doubles in a request | None | None offered |
| 5b | Doubles inside a module, at step 5 | Refused before it starts | Allowed, with a rounding |
| 6 | How a script asks | The door's written form; four requests | A typed request per kind |
| 7 | What a script reads | The stored document; all of it named | Name less |
| 8 | Limits | Counts, never a time | Seconds as well |
| 9 | A refused request | Ends the run; nothing kept | Hand it to the script |
| 10a | What a trial shows | A preview: members, messages, what is given | None offered |
| 10b | What binds a preview | Its state, and a fingerprint of itself | None offered |
| 10c | Running after a preview | Its members are accepted; no second working | Work it again |
| 11a | A run in the journal | One record, one undo step | None offered |
| 11b | Its actor | The script; the starter is given | The person |
| 11c | What is given | Fingerprint, versions, inputs, starter, limits | The text too |
| 11d | A failed or empty run | No record | One record of the fault |
| 12 | Reader interactions | Kept out by form and by words | One host for both |
| 13a | The first script's list | Objects, by anchor or identity | None offered |
| 13b | Where a caption goes | A paragraph at the end of one text | A frame under each |
| 13c | Its words | Label, space, number pointer, full stop | Other words |
| 13d | The caption style | Named by an input; refused if absent | None offered |
| 13e | The figure number | Counted through the project; never stored | Afresh in each docket |
| 14 | Where a script is kept | A file now; an asset, ruled before step 10 | In the project now |
| 15 | Limits | The table in decision 15 | Other numbers |

**Which rulings only he can answer.** Decision 1: the judging is his, and round 2 needs his word for
outside code on the machine. Decisions 2 and 3: open rulings and H14 are his by the guide. 4c: what
a document may carry to another person's machine. 5b: it removes a candidate. 13b to 13e: what the
product does. 15: the numbers. The rest follow from rules he has ruled or from the door and Record
briefs, and a second opinion can test them: 4a, 4b, 5a, 6 to 12, and 14.

**Where this brief leans on what is not ruled.** C5, C7, C9, O11 and G2 are all proposed. Beyond
them: the door brief's decision 6 (all or nothing: decision 9, Run 5), its decision 23 (accepting
asks the members again: decision 10c, Prv 3), its decision 12 (the host handed in at the start: Qst
1) and its Cli 3 (one table of written forms: decision 6, Ask 2); the Record brief's decisions 2, 12
and 14 (one record, the roll, given items: decision 11); and the Document brief's decisions 16 to 18
and 21 and its Rel 1 (decision 13). If any is ruled the other way, the statements named are
redrafted.

## 2. What the part holds, and what it does not

**Holds** (section 9, "Running scripts"): the translator for the ruled language; the runtime,
confined to this crate (section 19); the check of a module before it starts; the interface; the
limits; the working of one run; messages; and the part's own refusals, as one error type (H7).
**Uses** the door, the plain types of Numbers and Document, and the outside code ruled under
decision 3 and, if the language needs any, decision 1. It computes no number that a document stores.

**Does not hold, and why.**

- The question and the answer between the door and the host, the grouped edit, the trial, the state
  check and the accepting of a preview: the door (section 9's note; finding 5.1). The door never
  names the runtime.
- The record of a run, the roll and every fingerprint: Record. The figure-number pointer, captions,
  relations and styles: Document. The command-line spellings: the tool. Finding a package's script:
  the installer (step 6). Writing and previewing in the app: the window (step 10). Page scripts: the
  exporters (step 13) and the reader's own program.
- The first script is not part of the host. At step 5 it is a file of script text kept with the
  host's tests; from step 6 it can ride in a package.

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and requests are the planner's. The
fixed names of refusals are published (3.7).

### 3.1 Every run (C5, C7, C8, C9)

- **Run 1.** A run is started only by a request to the door, which passes it to the host the program
  handed it at the start. Nothing else starts one: not opening, saving or copying a project, not an
  undo or a redo, not installing a package, not an export (C8).
- **Run 2.** A run works one script, on one project, inside one grouped edit. While it is worked, no
  other request on that document is taken (door brief, Req 8).
- **Run 3.** The same script text, inputs, state, translator and runtime give the same members in
  the same order, the same messages, the same count of instructions and the same outcome, on every
  machine and in every process.
- **Run 4.** A run is worked whole before its answer is given; nothing of it is shown or kept before
  it ends. It ends in exactly one of decision 8's seven ways, and only the first, with at least one
  member done, makes a record.
- **Run 5.** After a run that ended any other way, the document, the counter, the journal, the
  state's name, what undo and redo would take, and every byte of the save file are as before the run
  (door brief, Ged 4, Tri 3).
- **Run 6.** Two runs share nothing. A script keeps no value from one run to the next; what it needs
  later it writes into the document.
- **Run 7.** A script cannot start a run, an undo, a redo, a save, a clean copy or a grouped edit.
  Each such request is refused and ends the run.

### 3.2 The hand-off, and before a module starts (section 9)

- **Qst 1.** The door's crate describes the question and the answer. The question holds: the script
  text; the inputs; whether the run is a trial; and the way to ask the door for this run's grouped
  edit. It holds no grant. The host never names the program, the tool, Record or a file, and the
  door never names the runtime or the translator (H8).
- **Qst 2.** The answer is one of two: finished, with the messages and the count of instructions; or
  a refusal (3.7), with the messages said before it.
- **Qst 3.** A second question checks a script and does not run it: the host translates the text,
  checks the module as Mod 2 says, and answers "would start" or a refusal. It needs no document. The
  tool reaches it through the door.
- **Mod 1.** Script text that is not the ruled language is refused, with the place of its first
  fault: the line, and the position in the line, each counted from 1.
- **Mod 2.** A module is checked whole before any instruction is worked: it is within its limit of
  size; it is valid WebAssembly; it asks only for requests of the interface, each in its stated
  form; and it holds no floating-point instruction (decision 5b).
- **Mod 3.** A module that fails is refused under the name of the first check that fails, in Mod 2's
  order. Nothing has been worked and the door has been asked nothing. No request a module asks for
  is ever supplied as a stand-in that does nothing: the old trial found that a silent zero from a
  missing system call makes "a module that behaves almost correctly" (L178).

### 3.3 The interface, and reading (decisions 6 and 7)

- **Ask 1.** The interface has a number; at step 5 it is 1. It has four requests: *ask*, *input*,
  *say* and *stop*. The interface, its number and the form of each request are published (standard
  section 9).
- **Ask 2.** *Ask* takes one written request, in the door's one written form, and gives back the
  door's answer as fixed lines. Every kind of read in Rds 1 and every kind of change Document offers
  can be asked, none left out. No request takes or gives a double (G1; door brief, Cli 5).
- **Ask 3.** A change asked by a script is a member of the run's grouped edit. It names no state:
  the grouped edit is its place (door brief, Sta 7).
- **Ask 4.** *Input* takes a name and gives back that input's value, as written, or says there is
  none of that name. *Say* takes text and adds one message. *Stop* takes text, adds it as the last
  message, and ends the run with the refusal `script_stopped`.
- **Ask 5.** A written request that cannot be read as a request ends the run (`request_unreadable`).
  The door was not asked.
- **Rds 1.** Through *ask* a script may read, at the run's working state: the project's facts; the
  dockets, pages, objects, texts, tables, styles, values, relations and reading orders, each with
  its identity; one thing in full, by its identity or its anchor; the check for broken states; and
  what Document works out from the stored document alone. It sees its own earlier members.
- **Rds 2.** A script may not read the journal's undo steps, the roll, an asset's bytes, another
  project, the project map or the XHTML. Each such request is refused and ends the run.
- **Rds 3.** A read of a thing's extension data gives the label of every piece. At step 5 it gives
  the bytes of none; the package brief opens a package's own pieces to its scripts.
- **Rds 4.** The host hands the door the identity of every thing a run read. The run's record names
  each as worked from, none twice.

### 3.4 Limits (decisions 8 and 15)

- **Lim 1.** The host counts every instruction a module works. One more than the limit ends the run
  (`instruction_limit`), at the same count on every machine. No limit is a time, and the host reads
  no clock.
- **Lim 2.** A module's memory grows only when the module asks; a request to grow past the limit
  ends the run (`memory_limit`). Calls inside calls, deeper than the limit, end it too
  (`call_depth_limit`).
- **Lim 3.** One request more, or one byte more of messages, than its limit ends the run
  (`request_limit`, `message_limit`). Script text, a module or inputs above their limits are refused
  before the run starts (`script_too_long`, `module_too_large`, `input_limit`).
- **Lim 4.** At step 5 a run can be stopped from outside only by ending the program. The save file
  is then as it was before the run. Stopping a run and going on working comes with the window (step
  10).

### 3.5 Trial runs and previews (decision 10)

- **Prv 1.** Any run can be asked as a trial. A trial is worked by the same code as a real run, and
  changes nothing (Run 5). A trial of a run that would end in a refusal answers with that refusal,
  whole, and its exit result is the real run's (door brief, Cli 18).
- **Prv 2.** A trial's answer is a preview. It holds: the state it was made on; the outcome; each
  member, in order, in written form; the identities that would be made and removed, and the things
  that would be written; the messages; the count of instructions; the items a record would be given;
  and a fingerprint of all of these.
- **Prv 3.** Accepting a preview asks the door for its members for real, as one grouped edit, with
  its given items and the script as the actor. The host is not asked. The answer equals the preview
  field for field, the mark of a trial apart (door brief, Tri 4).
- **Prv 4.** An accepting is refused, and nothing changes, in three cases. The document is not at
  the preview's state: out of date, under the door's own name; so a preview can be accepted once,
  and only in its own project. The preview's fingerprint does not fit its contents
  (`preview_altered`). The preview's outcome was a refusal or nothing to do
  (`preview_not_acceptable`).
- **Prv 5.** A real run with no preview, and the accepting of a preview made at the same state from
  the same script text and inputs, leave equal documents, and records that are equal apart from the
  time the caller hands in.

### 3.6 The record of a run (decision 11)

- **Rcd 1.** A run that finishes with one or more members done makes exactly one record and one undo
  step, at the closing of its grouped edit. Its writes are its members' writes. Its actor is the
  script: the kind script, and the script's name, for which the tool gives the file's name without
  its folder.
- **Rcd 2.** Its given items are those of decision 11c, each under a fixed label. No given item
  holds a path, a machine's name, a user's name or a time.
- **Rcd 3.** A run that finishes with no member done is "nothing to do": no record, no undo step, no
  state moved and no counter moved (door brief, Ged 6).
- **Rcd 4.** One undo takes back a whole run and nothing else (R7). The undo is the record of
  whoever asked for it, not the script's. A redo brings the run's writes back and works no script.
- **Rcd 5.** Opening, saving, copying and making a clean copy of a project never work a script (C8).
  The given items come back byte for byte after a reopening and after a full copy. A clean copy
  holds none (Record brief, decision 11).
- **Rcd 6.** From the save file alone a reader can list, for any run: the things it wrote, with
  their earlier and new values; the things it read; and its given items. Nothing given is ever
  compared in order to refuse an opening, an edit, an undo or a later run.

### 3.7 Refusals (R10)

A refusal is a returned value with a short fixed name, the thing in the way, and words (door brief,
Ref 1). Where two causes hold, the one higher in the table is named. A refusal of the door,
Document, Record or Numbers is passed on whole, under its own name; the host adds the place: the
count of the request, from 1, and the line of Flt 2.

| Refusal | Cause | Met in |
|---|---|---|
| `script_too_long` | Script text above its limit | Lim 3 |
| `script_unreadable` | Script text that is not the ruled language | Mod 1 |
| `module_too_large` | A module above its limit | Lim 3 |
| `module_invalid` | A module that is not valid WebAssembly | Mod 2 |
| `request_not_offered` | A module asks for something outside the interface | Mod 2 |
| `double_in_module` | A module holds a floating-point instruction | Mod 2 |
| `input_limit` | Too many inputs, or too many bytes of them | Lim 3 |
| `instruction_limit` | One instruction more than the limit | Lim 1 |
| `memory_limit`, `call_depth_limit` | Memory, or calls inside calls, past the limit | Lim 2 |
| `request_limit`, `message_limit` | One request, or one byte of messages, too many | Lim 3 |
| `module_fault` | The module divided by zero or reached past its memory | Run 4 |
| `request_unreadable` | A written request that cannot be read | Ask 5 |
| `not_for_a_script` | A request a script may not make | Run 7, Rds 2 |
| `script_stopped` | The script stopped itself; its own words follow | Ask 4 |
| `host_working_fault` | A branch no input can reach | Flt 3 |

The door owns two more, met when a preview is accepted: `preview_altered` and
`preview_not_acceptable` (Prv 4). `module_fault` also covers an instruction that does nothing but
stop.

- **Flt 1.** Every refusal ends the run. Its answer carries every message said before it, and its
  words say that nothing changed. A script's messages are shown after a finished run too (P8-450).
- **Flt 2.** No refusal gives, as its cause, a source file of Verity, a debug form of a value, or a
  place in the module in the runtime's own numbers; and its detail is never dropped for a count of
  faults (door brief, Ref 8; P8-264). Where the ruled language can give it, a refusal met while a
  script is worked names the line of the script text being worked; this waits on decision 1.
- **Flt 3.** A branch of the host that no input can reach returns the refusal `host_working_fault`,
  under no other name, and never a made-up value. This is the form ruled for Numbers on 2026-12-10;
  the words users read are the owner's.

### 3.8 The first script (decision 13; C5)

- **Cap 1.** Its inputs are four, all required, none with a default. `figures` is a list of 1 to
  10,000 identities, none twice. `text` is the identity of one linked text. `style` is a style's
  name. `label` is text of 0 to 200 Unicode scalar values.
- **Cap 2.** Before its first change the script checks every input against the document: each listed
  thing is an object, and not an equation; each is in a reading order; the text is a linked text; a
  style has the name. If any check fails the script stops, and its message names every listed thing
  and every input that failed, not only the first.
- **Cap 3.** It then takes the listed objects in the list's order. Where a *caption of* relation
  already ends at an object, it changes nothing for that object and says so in a message.
- **Cap 4.** Otherwise it adds one paragraph at the end of the text, with the role caption and the
  named style, holding in order: the label; one space, if the label is not empty; a figure-number
  pointer to the object; and a full stop. Then it adds one *caption of* relation from that paragraph
  to the object.
- **Cap 5.** It changes nothing else: no object, no reading order, no style, no other text. It
  writes no digit; the number shown is Num 2's.
- **Cap 6.** The run is one grouped edit. One undo removes every paragraph and relation it added,
  and nothing else.
- **Cap 7.** Run again on the same list at the next state, it is "nothing to do" (Rcd 3).

These belong to Document and to the tool, and are added at step 5.

- **Num 1.** A figure-number pointer is a text pointer that names one object.
- **Num 2.** An object's figure number is its count, from 1, among the objects that are listed in a
  reading order and are the end of at least one *caption of* relation, taken through the project:
  its dockets in stored order, and each docket's reading order. A table is not counted, nor an
  equation, which I3 gives a number of its own.
- **Num 3.** The pointer shows the number in decimal digits, with no sign and no leading zero. For
  an object with no number its answer is a refusal with a fixed name, never 0 and never a blank.
- **Num 4.** The number is never stored. A change to a reading order or to a *caption of* relation
  changes the answer, and makes no record of its own.
- **Num 5.** In the tool a figure is named by its anchor or its identity. The tool finds each
  anchor's identity by a read before it asks for the run. An anchor that names nothing stops the run
  there, by name, and the door is not asked to run.

## 4. The four questions (A6), and one session (A7)

1. **What goes in the journal?** One record for each run that changed something: its writes, what it
   read, the script as its actor, and the given items of decision 11c. Never: a trial, a preview, a
   run that failed or was stopped or had nothing to do, the messages, the script text, the module,
   or the count of instructions.
2. **Where does it round?** Nowhere. The host computes no number that a document stores. No request
   carries a double (Ask 2), and at step 5 no module holds one (Mod 2). Whether a script's own
   whole-number sums refuse or wrap round is the language's affair, judged in the trial (decision
   1c). Whatever number a script hands the door is checked by Document and Numbers like any
   caller's.
3. **What shows before it settles?** Nothing of a run. A preview is whole when it comes and says
   that it is a trial. At step 5 the tool prints nothing until the run has ended. A quick answer
   while a script is worked is the window's (P3, step 10).
4. **What does its cache depend on?** There is none at step 5: each run translates its script text
   afresh. If a later step keeps a module, it depends on three things and no others: the script
   text's fingerprint, the translator's version and the interface's number. It is never saved in a
   project.

**A7.** At step 5 the author meets the host through the command-line tool; writing and previewing in
the app come at step 10. The spellings are examples for the planner to fix; `x` stands for the
ending of the ruled language; state names are shown as counts. The project is a handout at state 7
with two pictures, anchored `rig` and `plot`, both in the reading order; a linked text anchored
`body`; and a style named "Caption". Each item gives what he does, what he sees, the exit result,
and what the save file then holds.

1. **Writes the first script,** in a text editor, as `caption.x`, beside the project and not in it,
   and checks it: `verity check-script caption.x`. Sees: "Would start." Exit 0. No project was
   opened.
2. **Previews it.** `verity handout.verity run-script caption.x figures=rig,plot text=body
   style="Caption" label="Figure" --trial --preview p1`. Sees: "Trial run at state 7. Would be done
   as one undo step: 4 of 4. Would make 21, 22, 23 and 24. The script said: 2 captions added.
   Nothing was changed. Preview written to p1." Exit 0. Holds: every byte as before.
3. **Mends a heading by hand,** with one ordinary request, which moves the project to state 8. Then
   he accepts the preview: `verity handout.verity accept p1`. Sees, on standard error: "Refused: out
   of date. Made against state 7; the document is at state 8. Nothing changed." Exit 1. Holds: as
   before the accepting.
4. **Previews again, and accepts.** The new preview names state 8. Sees: "Done as one undo step: 4
   of 4. Made 21, 22, 23 and 24. The script was not run again. State 9." Exit 0. Holds: one record
   more. Its actor is the script "caption.x"; it is given the text's fingerprint, the four inputs
   and his name as the one who started it. Paragraphs [21] and [23] end the text `body`; relations
   [22] and [24] tie them to the pictures. The XHTML's two captions now read "Figure 1." and "Figure
   2."; the digits come from the pointers, and the save file holds none.
5. **Runs the script again on the same list,** with no preview. Sees: "Nothing to do. The script
   said: 2 figures already have a caption. State 9." Exit 0. Holds: no new record.
6. **Writes a second script,** `caption-all.x`, and runs it with `style="Legend"`. Sees, on standard
   error: "Refused: the script stopped itself (script_stopped). It said: no style is named Legend.
   Nothing changed. State 9." Exit 1. He mends the input; a fault in the script's loop then gives:
   "Refused: the script worked more than 1,000,000,000 instructions (instruction_limit), at line 14,
   after 3 requests. Nothing changed. State 9." Exit 1. Holds: as after item 4, both times.
7. **Undoes the first script's run.** `verity handout.verity undo step=9`. Sees: "Done. Took back
   the undo step made at state 9: 4 changes. State 10." Exit 0. Holds: one undo record, naming him.
   The two captions and the two relations are gone. The pictures and the mended heading are as they
   were.

## 5. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here. "Older" is the
older system and "newer" the newer engine, as the cards name them.

- **Script 1: L176.** An author could bring nothing that ran, in either system. The nearest outside
  code was the older job worker's adapter: any program an operator named, with the worker's own
  environment and no wall. Trap: its time limit ended the child and not what the child had started
  (P8-652), and the test could not see that where its stand-in started nothing. Tests: Mod 2, walked
  over every kind of thing a module can ask for (X8); Lim 1 with a module that truly loops, in a
  fixture that says it must; Run 5 after every way of ending.
- **Script 1: L177.** Typst was held in by four layers. The outer ones were tested; the innermost
  was never asked by a test for a file, a package, a plugin or the date. Two faults lost what the
  author needed: a refusal's detail thrown away for a count (P8-264), and warnings thrown away, so
  that a document which had lost words reported success (P8-450). Tests: each thing of decision 4a
  is asked for by a real module, and the refusal is seen, not read from source; Flt 1; Flt 2.
- **Script 1: L178.** The WebAssembly trial of 2026-08 built the older engine unchanged and got the
  server's fingerprint. Its clock readings worked and its random numbers came from the host; no
  limit was set on memory. Trap: the first demo had only the fast path, and served 21 of 200 keys.
  Tests: Mod 3; the first script's cases work the whole script, not its first request.
- **Script 1: L179.** No note on plugins was ever accepted whole. Drafts asked for reach denied
  unless granted, and for hard limits on memory, time, depth and output, with no numbers. They
  warned that "WASM/WASI is a useful portable execution option, not the security model by itself",
  that a pasted script is "executable supply chain", and that replaying the journal is no macro,
  because its records hold one document's identities. Tests: Rds 2; a preview made in one project is
  refused in another (Prv 4).
- **Script 2: L180, L181.** The old systems started outside programs at eight places, and none saved
  the program's version with an author's result. Two were found by a bare name on the machine's
  search path, and one of those made part of what an import held (P8-775). A half-written output
  once blocked every later try (P8-611). The worker told two cases apart by the wording of a
  sentence, in a test that typed the sentence by hand. Tests: a scan that the host's crate starts no
  program and opens no file or socket; Rcd 2; Lim 4, by ending the program in the middle of a run
  and opening the save file; every case tells refusals apart by fixed name, never by words.
- **Script 2: L182.** The older rule was "Drop the wall clock from anything that reaches the
  journal" (DC-43). One timer still reached the author: two changes less than 700 ms apart became
  one undo step, and after a reopening they could be two. Trap, from an old test's comment: a date
  read once at start is the same twice in one process, so a test that works twice in one process
  cannot see it. Tests: Run 3 across two processes, with the time zone, the language settings and
  the working folder changed; the two records equal byte for byte, the handed-in time apart.
- **Script 2: L183.** Seven of the ten older grants could be given by a tool to itself, and one key
  was off unless asked for, while its contract called it required (P8-664). An approval was compared
  with the build of its program, so every build made every approval stale. Tests: Rcd 6, by changing
  the translator's version and each limit between a run and a reopening.
- **Script 3: L184, L185.** No old maker kept all four of its source's fingerprint, its options, its
  inputs and its own version. The merge kept the fullest account, in one of eight kinds of record
  that lay beside the older document under no seal; the importers kept nothing. Here nothing lies
  beside the save, and a run is one record, whole or absent. Tests: Rcd 6, from the save file alone,
  after a reopening; a crash at the closing of a run leaves the whole run or none of it (Record
  brief, 4.11).
- **Script 3: L186.** Old limits sat on inputs. A large import pushed its own undo out of the store:
  700 paragraphs could not be undone, and 300 could. A failed run was met in the reply only, and a
  part result was marked nowhere in the document. Tests: a run of 1,000,000 members is undone by one
  undo; Run 5 for every name in 3.7; Lim 2.
- **Script 3: L187.** Four older makers judged a second run on the same inputs as no change: no
  record and no undo step. Imports and merges never did. One test claimed to walk all 20 such cases
  and walked 7. A failed second run once undid another action of the person's. Tests: Cap 7; Rcd 3,
  with the counter and what redo would take unmoved; each walk takes its list from the table of
  kinds, never from a count.
- **Card K, as corrected.** The old data merge refused the whole run before its first row when a
  named place had no column, and named every such place. Used in Cap 2. Test: a list with two
  failing things names both.

**Not fully answered, carried as open.** Card Script 1 says so on its first line, for L178: how much
memory the old trial used, and what limits Typst itself sets on a plugin, were not found. Neither
holds up this brief; the second matters only if decision 2b is ruled the other way.

**Answered "not found", so not asked again:** any code an author could bring, in either system; a
WebAssembly runtime held to run other code; a trial of a sandbox or of a script language; a test
that asked Typst's innermost wall for a file, a package, a plugin or the date; a grant of any kind
in the newer engine; a way to stop a merge run part way.

## 6. Proofs this part owes

**The proof of step 5** is C5's first script, run from the command-line tool on a list of figures
given by name (section 10): items 2 to 7 of the session above, as cases. X1 to X10 and X12 apply,
and each case cites its rule and its statement here. X11 does not: the host does no double
arithmetic. One test program for the crate (X3).

**The proof document** is built once, by requests through the door (X1). It states what it must
hold, and the test fails if it does not: two dockets; five objects in a reading order and one left
off it; one object already captioned; an equation; a table; a linked text; a style named "Caption";
and a thing with an anchor.

**Modules for the host's own cases** are a few fixed ones, kept as bytes with a plain account beside
each, which a person reads before they are trusted (X7): one that finishes, and one for each of Mod
2's checks, Lim 1, Lim 2 and `module_fault`.

**X8, each "never" walked over every item:** every kind of request in the door's table, through
*ask* (Ask 2); every way a run ends, for Run 5; every name in 3.7; every refusal of the door, passed
on whole; every limit, at the limit and one past it; every given item, for Rcd 2. **X9, each
direction alone:** a trial against the real run, and the real run against a trial made first (Prv 3,
Prv 5).

**X6, faults the tests must catch.** C5: write a digit where the pointer goes; caption a figure
twice. C7: supply a clock to a module; let a module with a floating-point instruction start. C8:
work a script when a project is opened; leave an input out of what is given. C9: keep the members
done before a refusal; make a record for a run that failed. G2: let the host change the document
past the door. R2: name the person as the actor of a run. Decision 8: count no instructions inside
one kind of loop. Decision 10: work the script again when a preview is accepted; accept a preview at
another state.

**X10, by repetition:** 1,000 runs of the first script, each undone and redone, ending where they
began, the counter apart; 1,000 trials, after which every byte of the save file is as before; one
run worked 100 times in fresh processes, with the same members each time.

**Cannot be proved until a later step:** the language's own cases, and the line in Flt 2, until
decision 1 is ruled; a package's script (step 6); the figure number on a placed page (steps 8 and
9); writing and previewing in the app, the selection as the list, and stopping a run (step 10); a
grant (the step that builds one); a reader interaction kept apart in a real export (step 13).

## 7. Left out on purpose

- **Writing, previewing and stopping a script in the app; the selection as the list.** Step 10.
- **Grants, and with them files, the network and the clock** (decision 4). **Doubles in a module,
  and the named rounding as a request** (decision 5).
- **A script that handles a refusal and carries on** (decision 9). **A project that carries its own
  script** (decision 14).
- **A script's own journal (O3), and anything kept between runs.** A sealed-off script has nowhere
  to keep one (list gap 7). The first plugin that needs one brings the question back; the Record
  brief's decision 21 asks only that a clean copy never carry it.
- **A script that reads settled lines, outer boxes or page breaks.** Steps 7 and 9, and a ruling on
  what an outsider may see.
- **Helpers written in the script language and shared between scripts; a second language; a
  step-by-step view of a run for finding faults.** The first script needs none.
- **Several runs at once on one document; timings.** The door takes one request at a time, and no
  timing from the old machine is trusted (B3, P5).
