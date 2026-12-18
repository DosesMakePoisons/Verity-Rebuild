# The script host: the brief for step 5

**Owner decision · 18 December 2026.** Ruling 15 selects Verity's own scripting language.
The [active sequence](../plans/DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md)
and [authoring trials](../plans/DOCKET_AUTHORING_2026-12-18.md) supersede the language
competition in decision 1 and rows 1a–1d below. Test the caption task, faults and limits
in Verity. Retain the earlier analysis for context. Execution, grants, external code and
script access to layout remain separate decisions.

**Draft 2, 2026-12-10. Proposed; not ruled, except the cross-brief rulings it cites.** Step 5 of the
build order is the script host, proved by the first authoring script (C5), run from the command-line
tool. Code is "in early" by his ruling (section 12). One reader took the eight unruled briefs
together (`docs/reviews/BRIEFS_CROSS_READ.md`, "the cross-read"), and the owner then ruled twelve
cross-brief choices on 2026-12-10 (`BRIEFS_RULING_SHEET.md`; "question 7" is its seventh). This
draft follows both by the smallest change in each place; section 9 lists the changes. Where it says
**ruled 2026-12-10**, that sheet or the guide rules the point. Everything else is proposed, and
nothing is built before he rules. It has had no second opinion (W4) and no blind read.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L176 to L187 are
look-backs in `SCRIPT_HOST_LOOKBACKS.md`, answered by cards Script 1 to 3
(`docs/lessons/LESSON_SCRIPT_1.md` to `3`); card K is `LESSON_DOCUMENT_K.md`, as corrected; a "list
gap" is one at the end of that list. "The triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`, and "finding 5.3" is a finding of
`docs/reviews/GUIDE_BLIND_READ.md`. The neighbouring briefs are not ruled. Each is cited by subject
as well as number, and always by name; a label with no brief's name is this brief's own. Read for
this draft: the door and Record briefs' draft 3 and the Document brief's draft 4. "The package
brief" is `PACKAGE_BRIEF.md`.

**Words.** These are not in guide section 2 and would go there first (H10). A **run** is one working
of one script. **Script text** is a script as its author wrote it; C5 calls it "readable source",
and section 2 gives "source" another meaning. A **module** is a piece of WebAssembly the script host
can work; the **translator** makes one from script text; the **runtime** is the outside code that
works one. **Sealed off** means: able to reach its own memory and the requests the script host
offers, and nothing else. An **input** is a named value handed to a run by whoever starts it; that
is the **starter**. A **grant** is leave for a run to reach one named thing outside the seal. A
**message** is a line of text a script says to its author. A **preview** is the answer to a trial
run of a script. The **interface** is the numbered set of requests the host offers a module. An
**instruction** is one step of a module's work, as the runtime counts it. "Script" always means an
authoring script; a **page script** is code an exported page carries for the reader's own program.
The **language trial** now tests Verity's syntax with authors. A trial alone is a trial run. The
door brief's words are used as it defines them, such as caller, session, state, member, undo step
and written form; the **roll** is the Record brief's list of actors.

## 1. Decisions for the owner

Items remain proposals unless marked as ruled. Ruling 15 now selects Verity's language.
Ruling 8 and H14 still apply to the execution model and outside code in decisions 2 and 3.

1. **Historical options for ruling 15, superseded 2026-12-18.** The earlier guide said it was "chosen by
   writing the first script of rule C5 in each candidate and judging the result". The following
   options document that earlier proposal. The owner chose A directly.
   - (a) *The candidates.* Four are recommended.

     | | Candidate | How its text is run | Outside code it brings |
     |---|---|---|---|
     | A | A small language of Verity's own | Verity's own translator | None beyond the runtime |
     | B | A stated subset of JavaScript | An interpreter, kept as a module | The interpreter |
     | C | Starlark, small, in Python's style | An interpreter, kept as a module | The interpreter |
     | D | Lua | An interpreter, kept as a module | The interpreter |

     *A* can hold whole numbers, ratios and decimals only, refuse a sum that does not fit, and speak
     in Verity's words; but it must be designed and kept (standard section 9), and no author knows
     it yet. *B* is the most widely read, and a reader interaction (C6) will be page script in a
     browser; but its one kind of number is a double (decision 5). *C* is small, made to be run
     sealed off, with whole numbers of any size. *D* is small and widely used; its whole numbers
     wrap round. For B, C and D the interpreter is outside code twice over: its text, and the module
     built from it. This is general knowledge, to be checked in the trial. Old facts: neither old
     system ran anything an author brought, so no card holds a lesson on a language. The old notes
     left it open "until the sandbox spike", and no such trial was made. One draft records his
     approval of "the engine interprets no source language" (L176, L179); all four keep that, since
     the core holds no language. Not candidates: Typst's own scripting (decision 2); a language
     translated outside the app, such as Rust (C5); Python, for its size.
   - (b) *What is written,* in each: the first script of C5, as Cap 1 to Cap 7 describe it, and a
     second script with one fault and one loop that never ends, both against the same four requests
     (3.3).
   - (c) *What he judges.* Can he read the first script aloud and say what it does? How many ideas
     must an author learn? Does a length stay a whole number, with no double anywhere? Does a sum
     that does not fit refuse, or wrap round? Does the author see the fault's line, in plain words?
     Does the endless loop stop at the limit, with nothing changed? Do two runs in two processes ask
     for the same members? What outside code comes with it: how much, under what licence, built by
     what tools?
   - (d) *How it is run.* Round 1 is on paper: the scripts as text, read by him. It needs no outside
     code and can start at once. Round 2 runs the two he prefers in a throwaway folder outside the
     workspace, on his word, since it brings outside code onto the machine before any is ruled in
     (H14). Nothing from the trial becomes product code.

   Other choice: choose now, with no trial. Cost: against the guide's own rule for this ruling.
   Three things wait on the choice: decision 5b, the line number in a refusal (Flt 2), and the first
   script's own cases (section 6).
2. **Open ruling 8: does anything besides WebAssembly run in the app?** Recommended: (a) *No.* The
   only code that runs in the app and is neither Verity's own nor ruled outside code is a module in
   the script host: no second runtime, no plugin loaded as machine code, no interpreter joined to
   the program directly. A separate program (O11) and a reader interaction (C6) run outside the app,
   and a formula is a stored form, not code (C4). (b) *Typst text typed by an author is not run.* An
   equation keeps its source as text the core does not read (Document brief, decision 25E); what
   makes its rendition is asked again at steps 8 and 12, which this ruling also holds up. Reason:
   one wall to prove. Both old systems kept an author's text from becoming Typst source; Typst's own
   wall was never asked by a test for a file, a package or the date (L177). With (b), nothing an
   author types can reach the WebAssembly runtime Typst brings for its own plugins (L178). Other
   choice for (a): plugins as machine code. Cost: nothing seals them off, and loading one needs the
   unsafe code H6 bars. Other choice for (b): let an author type Typst. Cost: documents are tied to
   Typst and S3 no longer holds.
3. **The runtime, as outside code (H14; list gap 5).** Recommended: one runtime of the interpreter
   kind, pinned, used by the script host's crate and no other (section 19). The candidate is wasmi:
   it makes no machine code, is small, and counts instructions, so a limit on work is exact and the
   same on every machine. The old trees carried wasmi 1.1.0 for Typst 0.15.1, and no old code used
   it (L178). The rest is general knowledge: none was built, run or looked up for this brief. Its
   version, licence, size and unsafe code are checked when it is pinned (standard section 1), and
   round 2 of decision 1 tries it. Other choices: (b) a runtime that makes machine code, such as
   wasmtime. Cost: far more outside code, for speed the first script does not need. (c) A runtime of
   Verity's own. Cost: a large part to own and prove, at the one place where a fault lets a script
   out. *One H14 ruling with the text seam brief's Typst as outside code:* if Typst is used as it is
   (open 6) it brings a WebAssembly runtime too, and the gate refuses two versions of one crate, so
   the two pins move together.
4. **What a run can reach (C7; list gap 3; finding 5.3).** Recommended, in three parts.
   - (a) *Sealed off, by form.* A module may ask only for the requests of the interface. One that
     asks for anything else is refused before it starts, and nothing is supplied that only pretends
     to answer. So a run has no files, no network, no clock, no random source, no fact of the
     machine (its name, language, time zone, count of cores or settings), no other project, program
     or module, and no second thread.
   - (b) *No grants at step 5.* The first script needs none, and the standard keeps out code for
     later.
   - (c) *The rule for grants, ruled now and built later.* The author grants, by script and by
     project, when a run first asks. A grant is kept on the machine and never in the save file, so a
     document sent to someone arrives with none. A script cannot grant itself anything. What a run
     reads under a grant is an input and is recorded (O2), and its record names its grants.

   Reason: the old job worker ran any program an operator named, held by a time limit and nothing
   else (L176, L181), and seven of the ten old grants could be given by a tool to itself (L183).
   Other choice for (b): build (c) now. Cost: it needs a place to ask the author, which is the
   window's (step 10). Other choice for (c): a grant is a record and travels with the document.
   Cost: a document carries leave to read files on a machine its author never saw.
5. **Doubles inside a script (G1; list gap 4).** Recommended: (a) no request of the interface takes
   or gives a double; a script hands the door whole numbers, ratios and decimals in the door's
   written form. (b) At step 5 a module that holds any floating-point instruction is refused before
   it starts. Reason: "same script, same inputs, same state, same members" then holds by form.
   WebAssembly's doubles agree on every machine except in the bits of a result that is not a number,
   which an old note named as a way for answers to differ (L179); and a script that made whole
   numbers out of doubles would round with no name and no stated loss (N3). Cost: (b) rules out any
   candidate whose interpreter needs doubles, as JavaScript's does, so (b) is ruled with the
   language. Other choice: allow doubles inside a module, with the named rounding of Numbers as a
   fifth request, a double going in as its raw bits (G1). Cost: one more published request.
6. **How a script asks (G2).** *Ruled 2026-12-10 (question 7):* the written form of a request and
   the answer lines are the door's, and a script and the command-line tool share them. The tool
   keeps shell quoting, help, colour and how a terminal is laid out; a script meets none of those.
   *Proposed, on that:* a script hands the host one written request, as characters, and gets back
   the door's answer lines. The interface is four requests: ask the door; read an input; say a
   message; stop with a message. Reason: both callers then exchange the same requests and answers,
   and every kind of change is open to a script with no second table of kinds. The older system
   restated its set of requests twelve times in five forms, and ten ledger rows came from two forms
   disagreeing (door brief, decision 2). Cost: a script builds and reads characters. Other choice,
   for the four: one typed request for each kind. Cost: that second table.
7. **What a script may read (R2, R4).** Recommended: the stored document of its own project, at the
   working state of its own run, and what Document works out from it alone, by the door's written
   reads (door brief, decision 2c and its Wfm 3). Not the journal, the roll, an asset's bytes,
   another project, a settled line or an outer box (decision 17 asks this again for steps 7 and 9);
   not the selection, which a starter may hand in as an input (C5). Every thing whose values a run
   was given is named in its record as worked from (Record brief, decision 8d); a list of
   identities and kinds names nothing. Reason: R2 has a record name what it reads; and an old
   ruling let an extension see "intent, never solved values", because a place once shown to
   outsiders could never change again (L179). **To be ruled together with the door brief's decision
   29** (what a request was worked from), which has the same rule: a listing is not a reading.
   Cost, as the case to rule with: the first script is given its pictures, the text, the docket,
   every relation, and styles until it finds the named one, so an earlier change to any of those
   cannot be undone out of turn until the run is undone. A change to anything else, such as a
   heading's words, can, and the plain Undo key is not affected. Other choice: name only what the
   script says it used. Cost: an undo can leave a result standing on a value that is gone.
8. **Limits, and what stops a run (C9; list gap 2).** Recommended: no limit is a time. A run is
   stopped by a count, so it stops at the same place on every machine (B3, P5); the numbers are in
   decision 15. A run ends in one of seven ways: the script finishes; it stops itself with a
   message; the door refuses a request; a limit is reached; the module faults; the module is refused
   before it starts; or its starter stops it. All but the first leave nothing (C9). Reason: the old
   limits sat on a run's inputs, hardly ever on its steps, its records or its memory. A Typst run
   could "recurse and hang the process", and nothing could stop one (L177, L186). Other choice: a
   limit in seconds as well. Cost: a run that passes on one machine and fails on another, and a
   clock in the host.
9. **A refused request ends the run (C9, R7).** Recommended: the first request the door refuses ends
   the run and nothing of it is kept; the script is not handed the refusal to carry on from (door
   brief, Ged 4). One run is one grouped edit, so a script cannot ask the door to run a script, to
   undo, to save or to open a grouped edit. Reason: "all or nothing" can then be tested for every
   kind. The old importers kept what landed before a refusal, with nothing to mark it as a part
   (L186; P8-602). Cost: a script cannot try one thing and fall back; it reads first. Other choice:
   hand the refusal to the script. Cost: the door needs a trial of one change inside an open grouped
   edit, which its brief leaves out.
10. **A trial run, and what binds it (C5; triage gap 7).** Recommended: (a) a trial works the script
    whole, by the same code as a real run, on a working state, and keeps nothing. Its answer is a
    preview: every member the script asked for, in written form, with the messages and what the
    record would hold (Prv 2). (b) The preview names the state it was made on and carries a
    fingerprint of its own contents. (c) Accepting a preview is one kind of request in the door
    (door brief, decision 23, the same question): it carries the whole preview, and the door runs
    its members for real, at its state. The door holds nothing in between, and the script is not
    worked a second time. A script can also be run for real with no preview. Reason: what the author
    saw is what is done; and once a clock or a file can be granted, a second working could differ
    from the first. Cost: a preview is a file the tool writes and reads back. Its fingerprint shows
    damage, not who made it, as with every actor until signing (V8). Other choices: the tool runs
    the members as a file of requests. Cost: the window writes the same checks again. Or the real
    run works the script again, bound by the state, the text's fingerprint and the inputs. Cost: the
    rule must be built again when grants arrive.
11. **What is recorded of a run (C8, O2, R2; list gap 1; triage gap 2).** In four parts.
    - (a) *One record.* A run that changed something is one grouped edit, so one change record and
      one undo step (Record brief, decision 2). Its writes are the run's results.
    - (b) *Its actor is the script,* an entry on the roll of the kind script, under the script's
      name; the starter is among the items given. The door can then tell what a person last wrote
      from what a script wrote, which O7 needs. *How it gets on the roll* is one question with the
      door brief's 9(e) and the Record brief's 12(b): the run's grouped edit names its actor by kind
      and name; the door takes the first entry with exactly those; and if there is none, one is
      entered only if the closing keeps something, by a roll record just before the run's own. So a
      trial, a failed run and a run with nothing to do enter nobody. Cost: a script's first run
      moves the state on by two records, and its entry stays when the run is undone. Other choices:
      a roll record of its own before the first run. Cost: a run that fails leaves a record behind,
      against C9. Or the actor is the person. Cost: O7 has nothing to go by.
    - (c) *What is given* (Record brief, decision 14), each as a labelled item: the script's name;
      the fingerprint and length of its script text; the language's name and the translator's
      version; the interface's number; every input, as written; the starter, by identity on the
      roll, or none; the limits in force; and, for a package's script, the package's name, version
      and fingerprint. Not given: the script text, the module, the messages, or the script's steps
      (O2). *Ruled 2026-12-10 (question 3):* a fingerprint is Record's operation and Verity's own
      SHA-256, so the door asks for the script text's there and the host works none out.
    - (d) *A run that changed nothing, failed or was stopped makes no record.* What it said is shown
      and not saved.

    What is given is saved, sealed and handed back to be shown; nothing is decided by it (Record
    brief, decision 14b): an old approval named its program's build, so every new build made it
    stale (L183, L197). Reason for (c): no old maker kept its source's fingerprint, its options, its
    inputs and its own version with the document; the fullest account lay beside it under no seal
    (L184, L185). Cost: the save tells which script ran, but not what it said. Other choice: give
    the script text too. Cost: every run adds its script's length to the save file. Other choice for
    (d): a failed run makes one record of its refusal. Cost: C9 says such a run "changes nothing".
12. **How a reader interaction is kept out (C6, C7; finding 5.4).** Recommended, by four things a
    tool can check. (a) The host works authoring scripts only; the door has one request that runs
    one, and none hands it a page script. (b) Everything a run changes is a member of a grouped edit
    at the door, so the host cannot change "only that reader's copy". (c) No exporter uses the
    host's crate, and nothing of the host, the runtime or a module is written into an exported
    publication (H8). (d) Section 2 takes the triage's lines: "script" is an authoring script, and
    "page script" is what E3, E6 and X13 mean. Other choice: one host for both kinds. Cost: against
    C7, and a published page would need the runtime to be read.
13. **What the first script does, exactly (C5; finding 10.1; triage gap 6).** "For every figure in a
    given list, add a numbered caption in the caption style." Five points need his word; 3.8 states
    them in full.
    - (a) *The list* holds objects, each named on the command line by its anchor or its identity.
    - (b) *Where a caption goes:* a new paragraph at the end of one linked text, which is a second
      input. Other choice: a new frame under each figure. Cost: it needs the figure's outer box and
      a place for the frame, which are steps 7 and 9.
    - (c) *Its words:* a label, an input such as "Figure"; a space; a pointer that shows the
      figure's number; a full stop. The script writes no digit.
    - (d) *The caption style* is named by an input; if the project has no style of that name, the
      script stops and names it (R10). No rule ties a role to a style.
    - (e) *The number* is Document's answer, never the script's or a writer's. For a footnote's
      number that was ruled on 2026-12-10 (question 10): counted through its docket in reading order
      and never stored. *Proposed:* a figure's follows the same rule from step 5 (Document brief,
      decisions 21 and 45), shown by a text pointer that Document gains, but is counted through the
      whole project among captioned objects. Other choice: afresh in each docket, as a footnote's
      is. Cost: two figures called "Figure 1" in one handout. Reason: the one old worked-out answer
      that was saved, a contents list written into the text as words, stayed stale until someone
      asked again, and nothing did (card K, L60).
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

16. **Pointers, not decisions.** *Other parts:* 3.9 states what the door gains at step 5, and
    section 8 what this brief needs of each neighbour. *The gate:* the runtime adds build time to
    every gate; the measurer times Quick and Full with it in, and the budgets are ruled before the
    part is merged (B3). *Guide wording that would follow:* section 2 (the terms under "Words"); C5,
    C7 and C9, the notes in sections 9 and 19, and open ruling 8.
17. **New, for his ruling: from steps 7 and 9, may a script read outer boxes and settled lines?**
    (The second cross-read, O2.) It holds up those steps and not step 5. Recommended: *no.* A
    person or a separate program can ask the door for either (`read-outer-box`, `read-placing`); a
    script's request is refused (`not_for_a_script`). Reason: as in 7, a place once shown to
    outsiders could never change again; and the result would rest on an engine and on methods that
    the run's record does not name. Cost: a script cannot put a caption under its figure, or say
    which page a heading is on. Other choice: *yes,* and each counts as read. Cost: what is given
    (11c) must then name the engine and the program's version.

### The ruling table

**Nothing here is ruled but what is marked so.** Those with no other choice have no row.

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1a–1d | Language choice and trials | Verity's own language, ruled 2026-12-18. See the active sequence above. | Earlier comparison retained in decision 1 |
| 2a | Anything besides WebAssembly (open 8) | No | Plugins as machine code |
| 2b | Typst text typed by an author | Not run | Allow it |
| 3 | The runtime (H14) | wasmi, pinned, in the host only | wasmtime; or Verity's own |
| 4b | Grants at step 5 | None built | Build them now |
| 4c | The rule for grants, built later | The author's; on the machine only | A record in the save |
| 5b | Doubles inside a module, at step 5 | Refused before it starts | Allowed, with a rounding |
| 6 | How a script asks | The door's form (ruled); four requests | A typed request per kind |
| 7 | What a script reads | The stored document; what it got in full is named | Name less |
| 8 | Limits | Counts, never a time | Seconds as well |
| 9 | A refused request | Ends the run; nothing kept | Hand it to the script |
| 10c | Accepting a preview | A request in the door | The tool's file; or work it again |
| 11b | Its actor | The script, entered by its first kept run | Entered before; or the person |
| 11c | What is given | Fingerprint, versions, inputs, starter, limits | The text too |
| 11d | A failed or empty run | No record | One record of the fault |
| 12 | Reader interactions | Kept out by form and by words | One host for both |
| 13b | Where a caption goes | A paragraph at the end of one text | A frame under each |
| 13c | Its words | Label, space, number pointer, full stop | Other words |
| 13e | The figure number | Document's; through the project; never stored | Afresh in each docket |
| 14 | Where a script is kept | A file now; an asset, ruled before step 10 | In the project now |
| 15 | Limits | The table in decision 15 | Other numbers |
| 17 | Boxes and settled lines, from steps 7 and 9 | Not for a script | Yes, and counted as read |

**Remaining owner decisions.** Decisions 2 and 3 cover ruling 8 and H14, 4c covers what a
document may carry to another machine and 5b covers arithmetic inside a module. Decisions
13b through 13e, 15 and 17 remain open. A second opinion can test the rest.

**Ruled with another brief, once for both.** 3 with the text seam brief's Typst as outside code; 7
with the door brief's 29 and the Record brief's 8(d), worked from; 10c with the door brief's 23,
accepting; 11b with the door brief's 9(e) and the Record brief's 12(b), the roll; 13e with the
Document brief's 21 and 45.

**Where this brief leans on what is not ruled.** C5, C7, C9, O11 and G2; those pairs; the door
brief's 6 (a grouped edit is all or nothing: 9, Run 5) and 12 (the hand-off at the start: Qst 1);
the Record brief's 2 and 14 (one record; what is given: 11); and the Document brief's 16 to 18 and
its Rel 1 (13). If one is ruled the other way, the statements named are redrafted.

## 2. What the part holds, and what it does not

**Holds** (section 9, "Running scripts"): the translator for the ruled language; the runtime,
confined to this crate (section 19); the check of a module before it starts; the interface; the
limits; the working of one run; messages; and the part's own refusals, as one error type (H7).
**Uses** the door, the plain types of Numbers and Document, and the outside code ruled under
decision 3 and, if the language needs any, decision 1. It computes no number that a document stores.

**Does not hold, and why.** The question and the answer between the door and the host, the written
form, the written reads, the answer lines, the grouped edit, the trial, the state check and the
accepting of a preview: the door (section 9's note; finding 5.1), which never names the runtime. The
record of a run, the roll and every fingerprint: Record. The figure's number and its pointer,
captions, relations and styles: Document. The command-line spellings: the tool. Finding a package's
script: the installer (step 6). Writing and previewing in the app: the window (step 10). Page
scripts: the exporters (step 13) and the reader's own program. The first script: at step 5 a file of
script text kept with the host's tests; from step 6 it can ride in a package.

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
- **Run 5.** After a run that ended any other way, the document, the counter, the roll, the journal,
  the state's name, what undo and redo would take, and every byte of the save file are as before the
  run (door brief, Ged 4, Tri 3).
- **Run 6.** Two runs share nothing. A script keeps no value from one run to the next; what it needs
  later it writes into the document.
- **Run 7.** A script cannot start a run, an undo, a redo, a save, a clean copy or a grouped edit.
  Each such request is refused and ends the run.

### 3.2 The hand-off, and before a module starts (section 9)

- **Qst 1.** The door's crate describes the question and the answer. The question holds: the script
  text; the inputs; whether the run is a trial; and the way to ask the door for this run's grouped
  edit. It holds no grant. Whose script it is, the door knows and keeps (door brief, Ltr 1). The
  host never names the program, the tool, Record or a file, and the door never names the runtime or
  the translator (H8).
- **Qst 2.** The answer is one of two. *Finished:* the messages, the count of instructions, the
  things the run read (Rds 4), and the host's own items of decision 11c, which are the language, the
  translator's version, the interface's number and the limits; the door closes the grouped edit with
  them. Or *a refusal* (3.7), with the messages said before it.
- **Qst 3.** A second question checks a script and does not run it: the host translates the text,
  checks the module as Mod 2 says, and answers "would start" or a refusal. It needs no document, so
  it is asked of the door outside any session, and the door passes it to the host.
- **Mod 1.** Script text that is not the ruled language is refused, with the place of its first
  fault: the line, and the position in the line, each counted from 1.
- **Mod 2.** A module is checked whole before any instruction is worked: it is within its limit of
  size; it is valid WebAssembly; it asks only for requests of the interface, each in its stated
  form; and it holds no floating-point instruction (decision 5b).
- **Mod 3.** A module that fails is refused under the name of the first check that fails, in Mod 2's
  order. Nothing has been worked and the door has been asked nothing. No request a module asks for
  is ever answered by something that does nothing: the old WebAssembly trial found that a silent
  zero from a missing system call makes "a module that behaves almost correctly" (L178).

### 3.3 The interface, and reading (decisions 6 and 7)

- **Ask 1.** The interface has a number; at step 5 it is 1. It has four requests: *ask*, *input*,
  *say* and *stop*. The interface, its number and the form of each request are published (standard
  section 9).
- **Ask 2.** *Ask* takes one written request, in the door's one written form, and gives back the
  door's answer lines, the very characters the tool prints (ruled 2026-12-10, question 7; door
  brief, Wfm 1). Every read of Rds 1 and every kind of change Document offers can be asked, but for
  setting, replacing or removing a piece of extension data. That is refused (`not_for_a_script`)
  until the package brief opens it (its Use 3). No request takes or gives a double (G1; door brief,
  Cli 5).
- **Ask 3.** A change asked by a script is a member of the run's grouped edit. It names no state:
  the grouped edit is its place (door brief, Sta 7).
- **Ask 4.** *Input* takes a name and gives back that input's value, as written, or says there is
  none of that name. *Say* takes text and adds one message. *Stop* takes text, adds it as the last
  message, and ends the run with the refusal `script_stopped`.
- **Ask 5.** A written request that cannot be read as a request ends the run (`request_unreadable`).
  The door was not asked.
- **Rds 1.** Through *ask* a script may make the written reads of the door brief's Wfm 3, at the
  run's working state, but for those Rds 2 bars: the state's name; the list of things, all or of
  one kind; one thing in full, by its identity or its anchor; the check for broken states; and what
  Document works out, such as a page's number or a formula's answer. A script asking for
  `read-shown` receives Document's visible text through Door (Document 47). It sees its own
  earlier members.
- **Rds 2.** A script may not read the journal's undo steps, what a run was given, the roll, what
  Record found at the opening, an asset's bytes, another project, the project map or the XHTML.
  Each such request is refused and ends the run.
- **Rds 3.** A read of a thing's extension data gives, to a script, each piece's label and the
  count of its bytes, and the bytes of none at step 5 (door brief, Wfm 3); the package brief opens
  a package's own pieces to its scripts.
- **Rds 4.** Each answer to a written read says which things it counts as read (door brief, Wfm 4).
  A plugin reads docket and asset relationships through the door. The query scope and the
  returned links tell it which placements its proposed operation affects. A cold docket is
  included when it has a matching link. The host can use the coverage of that answer to tell
  a complete empty set from links still to be fetched.
  The host gathers them, none twice, and the run's record names each as worked from. A list counts
  none. So after the first script's run an earlier change to a heading's words can be undone alone,
  and an earlier change to a listed picture cannot.

### 3.4 Limits (decisions 8 and 15)

- **Lim 1.** The host counts every instruction a module works. One more than the limit ends the run
  (`instruction_limit`), at the same count on every machine. No limit is a time; the host reads no
  clock.
- **Lim 2.** A module's memory grows only when the module asks; a request to grow past the limit
  ends the run (`memory_limit`). Calls inside calls, deeper than the limit, end it too
  (`call_depth_limit`).
- **Lim 3.** One request more, or one byte more of messages, than its limit ends the run
  (`request_limit`, `message_limit`). Script text, a module or inputs above their limits are
  refused before the run starts (`script_too_long`, `module_too_large`, `input_limit`).
- **Lim 4.** At step 5 a run can be stopped from outside only by ending the program, and the save
  file is then as it was. Stopping a run and going on working comes with the window (step 10).

### 3.5 Trial runs and previews (decision 10)

- **Prv 1.** Any run can be asked as a trial. A trial is worked by the same code as a real run, and
  changes nothing (Run 5). A trial of a run that would end in a refusal answers with that refusal,
  whole, and its exit result is the real run's (door brief, Cli 18).
- **Prv 2.** A trial's answer is a preview. It is written as the door's fixed lines with those of
  3.9, and holds: the state it was made on; the outcome; each member, in order, in written form; the
  identities that would be made and removed, and the things that would be written; the actor, and
  whether the closing would enter it on the roll; the things read; the messages; the count of
  instructions; the items a record would be given; and, last, the fingerprint of all the lines
  before it, which the door asks of Record.
- **Prv 3.** Accepting a preview asks the door for its members for real, as one grouped edit, with
  its actor, its given items and its things read. The host is not asked. The answer equals the
  preview field for field, but for the fields of the door brief's Tri 4. The starter given is the
  one who asked for the trial.
- **Prv 4.** An accepting is refused, and nothing changes, in three cases. The preview's fingerprint
  does not fit its contents (`preview_altered`). Its outcome was a refusal or nothing to do
  (`preview_not_acceptable`). The document is not at the preview's state: `out_of_date`, the door's
  own name; so a preview can be accepted once, and only in its own project.
- **Prv 5.** A real run with no preview, and the accepting of a preview made at the same state from
  the same script text and inputs by the same starter, leave equal documents, and records that are
  equal apart from the time the caller hands in.

### 3.6 The record of a run (decision 11)

- **Rcd 1.** A run that finishes with one or more members done makes exactly one change record and
  one undo step, at the closing of its grouped edit. Its writes are its members' writes. Its actor
  is the script: the kind script, and the script's name, for which the tool gives the file's name
  without its folder. If that is a new entry for the roll, one roll record stands just before it.
  The two are judged together and written in one write, and if it is refused neither stands (Record
  brief, Rol 6). A crash inside that write can leave the entry alone, which alters nothing in the
  document.
- **Rcd 2.** Its given items are those of decision 11c, each under a fixed label. No given item
  holds a path, a machine's name, a user's name or a time.
- **Rcd 3.** A run that finishes with no member done is "nothing to do": no record, no entry on the
  roll, no undo step, no state moved and no counter moved (door brief, Ged 6).
- **Rcd 4.** One undo takes back a whole run and nothing else (R7); the script's entry stays on the
  roll. The undo is the record of whoever asked for it, not the script's. A redo brings the run's
  writes back and works no script.
- **Rcd 5.** Opening, saving, copying and making a clean copy of a project never work a script (C8).
  The given items come back byte for byte after a reopening and after a full copy. A clean copy
  holds none (Record brief, decision 11).
- **Rcd 6.** From the save file alone a reader can list, for any run: the things it wrote, with
  their earlier and new values; the things it read; and its given items, by the read of Gan 5.
  Given items are handed back to be shown (Record brief, Lst 4), and none is compared in order to
  refuse anything.

### 3.7 Refusals (R10)

A refusal is a returned value with four things: the part that owns the cause, here `script-host`; a
short fixed name; what is in the way; and one sentence, made in one place by this part (**ruled
2026-12-10**, questions 5 and 6; door brief, Ref 1 and Ref 2). The first three are fields a program
can act on. Where two causes hold, the one higher in the table is named. Another part's refusal is
passed on whole, under its own part and name. Beside any refusal met while a script is worked, the
host adds the count of the request, from 1, and the line of Flt 2.

| Refusal | Cause | In the way | Met in |
|---|---|---|---|
| `script_too_long` | Script text above its limit | The limit | Lim 3 |
| `script_unreadable` | Script text that is not the ruled language | Its place | Mod 1 |
| `module_too_large` | A module above its limit | The limit | Lim 3 |
| `module_invalid` | A module that is not valid WebAssembly | Nothing | Mod 2 |
| `request_not_offered` | A module asks outside the interface | The name it asks for | Mod 2 |
| `double_in_module` | A module holds a floating-point instruction | Nothing | Mod 2 |
| `input_limit` | Too many inputs, or too many bytes of them | The limit | Lim 3 |
| `instruction_limit` | One instruction more than the limit | The limit | Lim 1 |
| `memory_limit`, `call_depth_limit` | Memory, or calls inside calls, too many | The limit | Lim 2 |
| `request_limit`, `message_limit` | One request or message byte too many | The limit | Lim 3 |
| `module_fault` | The module divided by zero or left its memory | Nothing | Run 4 |
| `request_unreadable` | A written request that cannot be read | The door's cause | Ask 5 |
| `not_for_a_script` | A request a script may not make | The kind of request | Run 7, Ask 2, Rds 2 |
| `script_stopped` | The script stopped itself | Nothing | Ask 4 |
| `working_fault` | A branch no input can reach | Nothing | Flt 3 |

`module_fault` also covers an instruction that does nothing but stop. A place is a line and a
position in it. The door's cause is one of its Wfm 2, with the word it names.

The sentences, in the table's order, proposed until he writes them: "The script is longer than
Verity allows." "This line of the script cannot be read." "The script is too large once it is
translated." "The translated script is not sound, so it was not started." "The script asks for
something no script can have." "The script uses a kind of number that scripts may not use." "The
script was given more than a script may be given." "The script took more steps than a script may
take." "The script needed more memory than a script may use." "The script's calls inside calls went
too deep." "The script made more requests than a script may make." "The script said more than a
script may say." "The script went wrong and could not go on." "The script made a request that cannot
be read." "A script may not ask for this." "The script stopped itself." "Verity reached a point it
should never reach."

- **Flt 1.** Every refusal ends the run. Its answer carries every message said before it, and names
  the unchanged state (door brief, Ref 9). For `script_stopped` the script's own words are the last
  message. Messages are shown after a finished run too (P8-450).
- **Flt 2.** No refusal gives, as its cause, a source file of Verity, a debug form of a value, or a
  place in the module in the runtime's own numbers; and its detail is never dropped for a count of
  faults (door brief, Ref 8; P8-264). Where the ruled language can give it, a refusal met while a
  script is worked names the line of the script text being worked; this waits on decision 1.
- **Flt 3.** A branch of the host that no input can reach returns `working_fault` under the part
  `script-host`, and never a made-up value (**ruled 2026-12-10**, question 5).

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
  to the object. That is five members, or four with an empty label: the paragraph, the label and its
  space, the pointer, the full stop, the relation. They make three things, in that order.
- **Cap 5.** It changes nothing else: no object, no reading order, no style, no other text. It
  writes no digit; the number shown is Num 2's.
- **Cap 6.** The run is one grouped edit. One undo removes every paragraph, pointer and relation it
  added, and nothing else.
- **Cap 7.** Run again on the same list at the next state, it is "nothing to do" (Rcd 3).

Num 1 to Num 4 and Num 6 belong to Document (its decision 45) and Num 5 to the tool. All are added
at step 5.

- **Num 1.** A figure-number pointer is a text pointer that names one object.
- **Num 2.** An object's figure number is its count, from 1, among the objects that are listed in a
  reading order and are the end of at least one *caption of* relation, taken through the project:
  its dockets in stored order, and each docket's reading order. A table is not counted, nor an
  equation, which I3 gives a number of its own.
- **Num 3.** The pointer shows the number in decimal digits, with no sign and no leading zero. For
  an object with no number Document refuses an answer, as `no_figure_number`: never 0, never a
  blank.
- **Num 4.** The number is never stored. A change to a reading order or to a *caption of* relation
  changes the answer, and makes no record of its own. The page and the XHTML ask Document the same
  question.
- **Num 5.** In the tool a figure is named by its anchor or its identity. The tool finds each
  anchor's identity by a read before it asks for the run; one that names nothing stops the run
  there, by name.
- **Num 6.** Deleting the object a figure-number pointer names sets the pointer to nothing in the
  same change, as a write, and leaves it in the text (Document brief, decision 45b); its answer is
  then `no_figure_number`. When the pointer's own item is deleted, only the pointer goes.

### 3.9 What the door gains at step 5

In the door brief's terms, as its decision 33 asks, and ruled with this brief. Only the last has a
written form; a run of the tool carries each of the others.

| Kind of request | Names a state | Outcomes |
|---|---|---|
| Run a script, for real or as a trial | Yes | All three |
| Accept a preview | Yes: the preview's | Done; refusal |
| Check a script; asked of the door itself, with no session | No | Done; refusal |
| Read what one change record was given (Gan 5) | No | Done; refusal |

- **Gan 1.** The closing of any grouped edit may carry items given. The door hands them to Record
  unread.
- **Gan 2.** *New fixed lines,* each written once for each thing it lists: `enters`, the kind and
  name of an actor the closing enters and, for real, the number of its roll record; `member-form`,
  a member in written form; `given`, a label and its bytes; `said`, a message; `instructions`, a
  count; beside a refusal, `script-place`, a line and a position, and `asked`, the count of the
  request; and last, `preview`, the fingerprint.
- **Gan 3.** *New causes of the door's:* `preview_altered` ("This preview has been changed since it
  was made.") and `preview_not_acceptable` ("This preview has nothing in it to accept."), with
  nothing in the way. *New parts:* `script-host`. *New things in the way:* `name`, a text, and
  `place`, a line and a position.
- **Gan 4.** *New commands of the tool:* `run-script`, which takes the save file, the script's file
  and the inputs, with `--at`, `--actor`, `--trial`, `--preview` (the file a trial is written to),
  `--time` and `--no-time`; `accept`, with `--file` and the two for the time; and `check-script`,
  which takes the script's file and no save file.
- **Gan 5.** *A written read,* `read-given`, with the field `record`, gives each item given of one
  change record in a line `given` (Record brief, Lst 4), and counts nothing. A script may not ask
  it.
- **Gan 6.** *The XHTML writer's row* (the door's 4.14). A text pointer that shows a figure's
  number is a `span` with its id, and its words are the number. Where the answer is refused nothing
  is written, and it is reported as `figure_number_refused`.

## 4. The four questions (A6), and one session (A7)

1. **What goes in the journal?** One change record for each run that changed something: its writes,
   what it read, the script as its actor, and the given items of decision 11c. Just before a
   script's first such record, one roll record that enters the script. Never: a trial, a run that
   failed or had nothing to do, the messages, the script text or the module.
2. **Where does it round?** Nowhere. The host computes no number that a document stores. No request
   carries a double (Ask 2), and at step 5 no module holds one (Mod 2). The Verity language proposal
   refuses an unrepresentable sum. Door checks each submitted number like any caller's.
3. **What shows before it settles?** Nothing of a run. A preview is whole when it comes and says
   that it is a trial. The tool prints nothing until the run has ended. A quick answer is the
   window's (P3, step 10).
4. **What does its cache depend on?** There is none at step 5: each run translates its script text
   afresh. A module kept by a later step would depend on three things and no others: the script
   text's fingerprint (Record's), the translator's version and the interface's number. It is never
   saved in a project.

**A7.** At step 5 the author meets the host through the command-line tool. The new commands are
examples for the planner to fix, in the door brief's order: the command, then the save file, then
the rest. `x` stands for the ending of the ruled language; state names are shown as record numbers.
The project is a handout at state 7 with two pictures, anchored `rig` and `plot`, both in the
reading order; a linked text anchored `body`; a style named "Caption"; and himself as actor 1. The
last identity made is 20. Each item gives what he does, what he sees, the exit result, and what the
save file then holds.

1. **Writes the first script,** in a text editor, as `caption.x`, beside the project and not in it,
   and checks it: `verity check-script caption.x`. Sees: "Would start." Exit 0. No project was
   opened.
2. **Previews it.** `verity run-script handout.verity caption.x figures=rig,plot text=body
   style=Caption label=Figure --at opened --actor 1 --trial --preview p1`. Sees: "Trial run at state
   7. Would be done as one undo step: 10 of 10. Would make 21 to 26. Would enter the script
   caption.x on the roll. The script said: 2 captions added. Nothing was changed. Preview written to
   p1." Exit 0. Holds: every byte as before.
3. **Mends a heading by hand,** with one ordinary request, which moves the project to state 8. Then
   he accepts the preview, which names its own state: `verity accept handout.verity --file p1`.
   Sees, on standard error: "Refused: The document has changed since this request was made. State 7;
   state 8. door, out_of_date. Nothing changed. State 8." Exit 1. Holds: as before the accepting.
4. **Previews again, and accepts.** The new preview names state 8. Sees: "Done as one undo step: 10
   of 10. Made 21 to 26. The script was not run again. State 10." Exit 0. Holds: two records more.
   Record 9 enters "caption.x" on the roll as actor 2. Record 10 is the run, by actor 2; it is given
   the text's fingerprint, the four inputs, and actor 1 as the starter. Paragraphs [21] and [24] end
   the text `body`; pointers [22] and [25] show the numbers; relations [23] and [26] tie the
   paragraphs to the pictures. The XHTML's two captions now read "Figure 1." and "Figure 2."; the
   save file holds neither digit.
5. **Runs the script again on the same list,** with no preview. Sees: "Nothing to do. The script
   said: 2 figures already have a caption. State 10." Exit 0. Holds: no new record.
6. **Writes a second script,** `caption-all.x`, and runs it with `style=Legend`. Sees, on standard
   error: "Refused: The script stopped itself. It said: no style is named Legend. script-host,
   script_stopped. Nothing changed. State 10." Exit 1. He mends the input; a fault in the script's
   loop then gives: "Refused: The script took more steps than a script may take. Line 14, after 3
   requests; limit 1,000,000,000. script-host, instruction_limit. Nothing changed. State 10." Exit
   1. Holds: as after item 4, both times; "caption-all.x" is not on the roll.
7. **Undoes the first script's run.** `verity ask handout.verity "undo record=10" --at opened
   --actor 1`. Sees: "Done. Took back the undo step of record 10. Removed 21 to 26. State 11." Exit
   0. Holds: one undo record, naming him. The two captions and the two relations are gone, and
   "caption.x" is still on the roll. The pictures and the mended heading are as they were.

## 5. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here.

- **Script 1: L176.** The old worker is in decision 4. Trap: its time limit ended the child and not
  what the child had started (P8-652), and the test's own program started nothing, so it could not
  see that. Tests: Mod 2, walked over every kind of thing a module can ask for (X8); Lim 1 with a
  module that truly loops, in a fixture that says it must; Run 5 after every way of ending.
- **Script 1: L177.** Typst's four layers are in decision 2. Two faults lost what the author needed:
  a refusal's detail thrown away for a count (P8-264), and warnings thrown away, so that a document
  which had lost words reported success (P8-450). Tests: each thing of decision 4a is asked for by a
  real module, and the refusal is seen, not read from source; Flt 1; Flt 2.
- **Script 1: L178.** The WebAssembly trial of 2026-08 got the server's fingerprint. Trap: its first
  demo had only the fast path, and served 21 of 200 keys. Tests: Mod 3; the first script's cases
  work the whole script, not its first request.
- **Script 1: L179.** No note on plugins was ever accepted whole. Drafts warned that "WASM/WASI is a
  useful portable execution option, not the security model by itself", that a pasted script is
  "executable supply chain", and that replaying the journal is no macro, because its records hold
  one document's identities. Tests: Rds 2; a preview made in one project is refused in another (Prv
  4).
- **Script 2: L180, L181.** The old systems started outside programs at eight places, and none saved
  the program's version with an author's result. A half-written output once blocked every later try
  (P8-611). The worker told two cases apart by the wording of a sentence, in a test that typed the
  sentence by hand. Tests: a scan that the host's crate starts no program and opens no file or
  socket; Rcd 2; Lim 4, by ending the program in the middle of a run and opening the save file;
  refusals told apart by part and fixed name.
- **Script 2: L182.** The older rule was "Drop the wall clock from anything that reaches the
  journal" (DC-43), yet a timer of 700 ms still joined two changes into one undo step. Trap: a date
  read once at start is the same twice in one process, so a test in one process cannot see it.
  Tests: Run 3 across two processes, with the time zone, the language settings and the working
  folder changed; the two records equal byte for byte, the handed-in time apart.
- **Script 2: L183.** The old grants are in decision 4, and the stale approvals in 11. Tests: Rcd 6,
  by changing the translator's version and each limit between a run and a reopening.
- **Script 3: L184, L185.** What no old maker kept is in decision 11. Here a run is one record,
  whole or absent. Tests: Rcd 6, from the save file alone, after a reopening; a crash at the closing
  of a run leaves the whole run or none of it, the roll's entry apart (Rcd 1; Record brief, 4.11).
- **Script 3: L186.** A large import pushed its own undo out of the store: 700 paragraphs could not
  be undone, and 300 could. A failed run was met in the reply only. Tests: a run of 1,000,000
  members is undone by one undo; Run 5 for every name in 3.7; Lim 2.
- **Script 3: L187.** Four older makers judged a second run on the same inputs as no change; imports
  and merges never did. One test claimed to walk all 20 such cases and walked 7. A failed second run
  once undid another action of the person's. Tests: Cap 7; Rcd 3, with the counter and what redo
  would take unmoved; each walk takes its list from a table, never from a count.
- **Card K, as corrected.** The old data merge refused the whole run before its first row when named
  places had no column, and named every one. Used in Cap 2. Test: a list with two failing things
  names both.

**Not fully answered, carried as open:** for L178, how much memory the old trial used and what
limits Typst sets on a plugin. The second matters only if decision 2b is ruled the other way.
**Answered "not found", so not asked again:** any code an author could bring, in either system; a
WebAssembly runtime held to run other code; a trial of a sandbox or of a script language; a test of
Typst's innermost wall; a grant of any kind in the newer engine; a way to stop a merge run part way.

## 6. Proofs this part owes

**The proof of step 5** is C5's first script, run from the command-line tool on a list of figures
given by name (section 10): items 2 to 7 of the session above, as cases. X1 to X10 and X12 apply,
and each case cites its rule and its statement. X11 does not: the host does no double arithmetic.
One test program for the crate (X3). **The proof document** is built once, by requests through the
door (X1), and the test fails if it does not hold: two dockets; five objects in a reading order and
one left off it; one object already captioned; an equation; a table; a linked text; a style named
"Caption"; and a thing with an anchor. **Modules for the host's own cases** are a few fixed ones,
kept as bytes with a plain account beside each, which a person reads before they are trusted (X7):
one that finishes, and one for each of Mod 2's checks, Lim 1, Lim 2 and `module_fault`.

**X8, each "never" walked over every item:** every kind of change (Document brief, 4.16) and every
written read, through *ask* (Ask 2); every way a run ends, for Run 5, each with a script already on
the roll and with a new one; every name in 3.7, its part, its name and what is in the way checked as
fields and never by the sentence; every refusal of the door, passed on whole; every limit, at the
limit and one past it; every given item, for Rcd 2. **X9, each direction alone:** a trial against
the real run, and the real run against a trial made first (Prv 3, Prv 5).

**X6, faults the tests must catch.** C5: write a digit where the pointer goes; caption a figure
twice. C7: supply a clock to a module; let a module with a floating-point instruction start. C8:
work a script when a project is opened; leave an input out of what is given. C9: keep the members
done before a refusal; make a record for a run that failed; enter the script on the roll in a trial.
G2: let the host change the document past the door; answer a script in lines that differ from the
tool's. R2: name the person as the actor; enter a script on the roll twice; name as worked from a
thing only listed; leave out one given in full. R10: return a host fault under another part.
Decision 8: count no instructions inside one kind of loop. Decision 10: work the script again when a
preview is accepted; accept a preview at another state, or one altered by a byte.

**X10, by repetition:** 1,000 runs of the first script, each undone and redone, ending where they
began, the counter apart; 1,000 trials, after which every byte of the save file is as before; one
run worked 100 times in fresh processes, with the same members each time.

**Cannot be proved until a later step:** the language's own cases, and the line in Flt 2, until
decision 1 is ruled; a package's script (step 6); the figure number on a placed page (steps 8 and
9); what comes with the window (step 10); a grant; a reader interaction kept apart in an export
(step 13).

## 7. Left out on purpose

- **Writing, previewing and stopping a script in the app; the selection as the list.** Step 10.
  **Grants, and with them files, the network and the clock** (decision 4). **Doubles in a module,
  and the named rounding as a request** (5). **A script that handles a refusal and carries on** (9).
  **A project that carries its own script** (14).
- **A script's own journal (O3), and anything kept between runs.** A sealed-off script has nowhere
  to keep one (list gap 7), so no plugin's journal rides in the save file at step 5, which answers
  the Record brief's decision 21(c).
- **A script that reads settled lines, outer boxes or page breaks.** Decision 17. **Helpers shared
  between scripts; a second language; a step-by-step view of a run for finding faults.** The first
  script needs none. **Several runs at once on one document; timings** (door brief, Req 8; B3, P5).

## 8. What this brief needs of its neighbours

- **Door.** What 3.9 states: room is left (its 4.14). Offered: the written form and reads, a thing
  in full without its pieces' bytes among them (its Wfm 3), and the script's entry on the roll (its
  9e).
- **Record.** Nothing more. Offered: an actor entered with its first change (its Rol 6), the
  fingerprint of any bytes (Sea 4; ruled, question 3), and given items handed back (Lst 4).
- **Document.** The count of Num 2. Offered: the pointer, its fate on a delete and
  `no_figure_number`, at step 5 (its decision 45b); a script kept in the project, at step 10 (45a).
- **Text seam.** One ruling with decision 3 on the two pinned runtimes.

## 9. Changes from draft 1

Numbers and labels are kept; Num 6 and Gan 1 to Gan 4 are new. C, T, N and S are the cross-read's.

- Questions 3, 5, 6, 7 and 10 (with C3, C8, C16, T16, T17, T22, N14, S14): 11c and Prv 2; Flt 3;
  3.7; decision 6, Ask 2 and section 2; 13e, ruled for a footnote and proposed for a figure.
- C11: what is given is shown, and decides nothing; 11, Rcd 6. C15, C39, N17: 3.9. C17, N15: Rds 1.
- C20: the walk is counted again: ten members, and six things, 21 to 26.
- C21, T6, N16: 11b, Rcd 1. C22, T19: 10c, Prv 3, Prv 4. C23: the walk's commands take the door's
  order and its options. C24: Qst 3. C25: Qst 1. C26, T8: decision 7, Rds 4.
- C31, S13: a neighbour is cited by name and draft. C40: no "stand-in"; the language trial is
  named.
- N10, N39: Num 3, Num 6. N12: no plugin's journal rides in the save at step 5; section 7. T24: one
  H14 ruling, in decision 3. T2, T18, T20, N11, N13: agreed or met in draft 1; no change.
- The walk gave the record the starter's *name*, against Rcd 2; it is now the starter's identity.

**After the second cross-read** (`docs/reviews/BRIEFS_SECOND_CROSS_READ.md`; F numbers are its
failures).

- F3: decision 17 puts O2 to him; 7, Rds 2 and section 7 stand as they were. O1 is Document's 47.
- F6: Gan 6. F7: Gan 5, Rcd 6. F9: Rds 3 and section 8. F12: Ask 2. F16: Gan 2, `enters`.
- Found: Lim 3 had lost the end of its last sentence since draft 1; it is put back.

**Not acted on, and why.** The terms under "Words", and the rest of C40: the lead's and the word
keeper's. Ruling 8 and the runtime (H14) remain open. Additions to the door, Record and
Document: theirs to take.
