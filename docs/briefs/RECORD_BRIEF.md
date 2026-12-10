# Record: the brief for step 3

**Draft 1, 2026-12-10. Proposed; not ruled.** The owner asked the lead on 2026-12-10 to start the
briefs ahead ("Yes, commit and start tracks B, C and D"), so that step 3 is ready for his ruling
when its turn comes. Record decides what is saved: records, the project journal, seals, undo,
snapshots, the save file and the clean copy. A gap left to a builder here becomes a published
save that is hard to change, and the part is built twice by builders working apart (W1), from
this text alone. This draft has had no second opinion (W4) and no blind read. Whatever the guide
has not ruled is **proposed** here.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`; the roles and W1 to
W4 are those of `docs/AGENT_ROSTER.md`. "Gap 1" to "gap 11" are the lead's
`RECORD_GUIDE_GAPS.md`; "triage A" to "triage G" are the seven of its gap 12, set out in
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_2_3.md`. L61 to L85 are the look-backs in
`RECORD_LOOKBACKS.md`, answered by cards L to Q in `docs/lessons/`. "The Document brief" is
`DOCUMENT_BRIEF.md`, which is not ruled. This brief was written against the guide and its
draft 1; its draft 2 arrived as this one was finished. Section 2 says what this brief needs
from it, and where draft 2 meets that and where it does not. "The door brief" is
`DOOR_BRIEF.md`, also not ruled; section 2 answers what it assumes of Record. Cards L, O, P and
Q are read as the seer corrected them on 2026-12-10, and three later cards are used: Text 6
(L147), Placement 2 (L157) and Script 3 (L184 to L187). "The old engine" is the newer of the
two old systems; "the older system" is the other.

**Words.** These are not in guide section 2 and would go there first (H10). Each is defined where
it is first used: write, earlier values and new values, own values, list and run (decision 1);
in force (decision 8); fingerprint and seal form (decisions 6 and 7); part, head and sound
(decision 7); form number and upgrade snapshot (decision 9); join, fit, unsound run, set-aside
mark and repair snapshot (decision 10); roll (decision 12); given (decision 14); worked from
(decision 8); full copy (Cop 1); open burst (decision 4).

## 1. Decisions for the owner

Every item is **proposed**. Each gives the recommended answer, the reason, the cost and the other
choice. Five open rulings hold up step 3 (section 24 of the guide), and each has its decision
here: open 3 (decisions 3 to 5 and 8), open 5 (decision 9), open 6 (decision 16), open 11
(decision 15) and open 14 (decision 17). Open 4 and open 10 hold up steps 17 and 18; decision 18
asks only whether step 3 leaves room for them. Decisions 2, 5, 10 and 18 differ from the lead's
recommendation in the gaps file, and each says so.

1. **What a record holds: the values written, or an instruction to be worked again? (R2, T6,
   G4.)** Recommended: values. A record holds **writes**. A write names one thing, or one **run**
   of one **list** a thing holds (a paragraph's places, a page's order of objects), and gives its
   **earlier values** and its **new values**. No record holds an instruction that must be worked
   again to learn what changed. Reason: T6 already says a change "stores the earlier values in
   its own record. Undo puts them back." Building a document from its records then uses no rule
   of Document's: each write is put in place and checked against what it says was there. The old
   engine saved instructions and rebuilt by working each again; it needed a refusal for an edit
   that "could not be reproduced", and the older system's check gave things new identities on
   the way and disagreed with the opening (L61, L71; P8-583). With values, another program can
   read the present state from the published description alone (E1), and R8's worry, old
   records replayed by new code, goes away (decision 9). Cost: Document must hand back the writes
   of every change in a fixed order and spell every thing one way (section 2); and a record made
   by another program is not passed through Document's rules for a change, so opening must check
   that it fits and leaves nothing broken (decision 20). Other choice: the Document brief's
   form in both its drafts, a change and its reverse change, each an instruction. Cost: opening
   works every instruction again, and an upgrade must then find an answer for the records that
   follow the latest snapshot (triage B).
2. **A grouped edit is one record, and so is a burst (gap 4; R5, R7).** Recommended: one record
   holds one change, or all the changes of one grouped edit, or one burst, and is whole or
   absent. **This differs from the lead**, who recommends several records under one group mark.
   Reason: no group can be left open on the disk. Three old faults were exactly that: an undo
   inside an open group wrote the journal out of order and the save never opened again
   (P8-136); a crash inside a restore of several records reopened as its first part (P8-754);
   and merged typing was not saved, so a reopened document undid in finer steps than the live
   one (L69). A large import was once half written by a crash (L186). Section 2's "Record:
   one saved change" would read "one saved change, or the changes of one grouped edit or one
   burst". Cost: a grouped edit is held in memory until it is complete and a crash before then
   loses all of it; it is limited by the size of one record (decision 23); and R4's refusal
   names the whole grouped edit, not one change in it. Other choice: the lead's. Cost: a rule
   for a group a crash left open, and for an undo that arrives while one is open.
3. **When a record reaches the disk (open 3 in part; triage D; gap 11).** Recommended: at once.
   Each record is added at the end of the save file, and the disk is made to finish writing
   before the record is accepted and before the next is taken. The save file only grows; no
   byte in it is ever written over. The author's Save then does one thing: it closes the open
   burst. Reason: this is what protects typing from a crash. A crash loses the open burst and
   nothing else, with no second file to bring back in. The older system's second file was where
   its reopening faults lay (P8-757, P8-763, P8-771); the old engine kept every edit in memory
   until Save, so a crash lost all of it, and no test said so (L73). Adding at the end also
   never rewrites the pictures. Cost: one finished write for each record, its time measured at
   the build (P5); there is no closing "without saving", so taking work back is undo; and the
   file grows until a clean copy sheds its history. Other choice: keep records in memory and
   write the whole file afresh at each Save. Cost: a crash loses everything since the last Save
   unless a second file guards it, and each Save writes every picture again.
4. **Bursts (open 3).** Recommended, in three parts he may rule apart. (a) *What closes one:* the
   caller's word (the author paused, moved the caret, pressed Save or closed the project); the
   burst reaching 100 typing changes; anything else that adds a record (a change, an undo or
   redo, an actor, a copy); or another actor typing. Record reads no clock, so the pause is the
   window's to time: 1 second is proposed, to be fixed by trial at step 10. (b) *What a crash
   loses:* the **open burst**, which is in the document but not yet in the journal, and nothing
   else; so at most 100 typing changes, and usually only what was typed since the last pause.
   (c) *How much one undo takes back:* one change record, which is one burst, one grouped edit
   or one single change. Reason: the older system closed a burst at 24 accepted changes or 2
   seconds idle, the only old numbers there are, both set in its code (L72). The count is his
   to choose. Cost: (b) and (c) are tied, so a larger burst means both a larger loss and a
   coarser undo. Other choice: also write the open burst into the save as it grows, in a part
   of its own, and bring it back on reopening. Cost: a second way for typing to reach a
   document, which is where the older system lost typing or joined it to saved work (P8-702,
   P8-771).
5. **Snapshots, one meaning (gap 3; R5; open 3).** Recommended: a snapshot is always the whole
   state, and R5's "with snapshots between" is read as: taken between bursts, never inside one,
   and not after each. **This differs from the lead**, who recommends a second, smaller thing
   called a checkpoint. None is needed: every record carries its own earlier values, so neither
   undo nor opening needs the text restated. A snapshot is a record in the chain, taken: as
   record 2 of every save file; when the records added since the latest snapshot come to at
   least twice that snapshot's size and at least 1,048,576 bytes; at an upgrade (decision 9); at
   a repair (decision 10); and in a clean copy (decision 11). Reason: opening starts from the
   latest snapshot, so the rule bounds what opening reads, and a damaged file has a later place
   to start again. The older system took one every 100 changes or 4,194,304 bytes and kept
   three (L74). Cost: every snapshot stays in the file until a clean copy; the two numbers are
   choices, to be set again from measurement (P5). Other choices: the lead's checkpoint; or
   snapshots at upgrades only. Cost of the last: opening reads every record since.
6. **Seals (gap 1; a new rule).** Recommended for section 8: "R13. Every record is sealed. Its
   seal is the fingerprint of its seal form, the one fixed spelling of its values, which holds
   the seal of the record before. Seals are checked whenever a save file is opened. A seal that
   fails never refuses the whole file (R9)." A **fingerprint** is the SHA-256 of some bytes, 256
   bits, written in full. Record works it out with its own code, proved against the standard's
   published cases, so no outside code is asked for (H14). Reason: the old engine sealed a
   spelling of values, chained, at 256 bits (L76). SHA-256 is in every language's own library,
   so another program can check a seal and make one (E1, X15), and it is small enough to own.
   What a seal does not do: with no key, anyone who can run the published rule can alter a
   record and seal it and every later one again (L76). A seal shows damage and careless
   alteration; only signing (V8, step 18) shows who. Cost: a piece of code to own and prove;
   and its speed on large pictures is not known until the build measures it (P5). Other
   choices: the old engine's function, or an outside SHA-256, each as outside code with a
   pinned version, which needs a ruling.
7. **The written form (E1; L63).** Recommended: the seal form is also what is written. A save
   file is a row of **parts**. Each part is a **head**, a body and the fingerprint of the body;
   a record's part holds its seal form, and that fingerprint is its seal. The spelling is
   binary: a tag, then the value (Sea 1). A reader that meets a value spelled any other way
   treats the part as not **sound**. Reason: one value with two spellings was an old trap three
   times over: an angle written at two widths, a length written as a double in points by early
   versions, and a group's number written in two ways, so that a record judged to fit a limit
   of 271 bytes was written at 272 and refused after the change had been made (L63). With one
   spelling, "sealed over its values" and "sealed over those bytes" are the same thing, and a
   later program can check the seal of a record it can no longer read (decision 9). No item
   spells a double, so none can be saved (G1). Cost: a save cannot be read in a text editor;
   the command-line tool (step 4) prints one. Other choice: a text form for the file, with the
   seal taken over a separate spelling. Cost: two spellings to keep in step, and whole numbers
   above 2^53 misread by tools that take every number as a double.
8. **Undo and redo (R3, R4; open 3).** Recommended, in four parts. (a) An undo names its target,
   a change record **in force** (not undone, or redone since); it never means "the last n". A
   redo names a change record that is not in force. Each is a new record that holds its own
   writes. (b) It is refused when a later change record in force wrote the same thing, or names
   it as **worked from**; the refusal names the latest such record. It is also refused when a
   thing is not as the target left it, naming the record that last wrote it. (c) At step 3 "the
   same thing" is a thing's own values, or one whole list of it: two runs of typing in one
   paragraph count as the same thing. (d) "Worked from" is every thing Document says a change
   read, and any the caller adds; a look that nobody hands in is "merely looked at". An undo
   out of turn is refused, too, if it would leave the document broken, such as a pointer to a
   thing it removes. Reason: with (b) and (c) an undo puts back exactly what was there and
   changes nothing else, and the latest change record in force can always be undone, so the
   plain Undo key is never refused (Und 6). The older system counted undo items and then
   walked back that many, and a change made meanwhile was undone with them (P8-351). Cost of
   (c): an earlier run of typing cannot be taken back alone once a later record in force typed
   in the same paragraph, nor the adding of an object once a later record in force added
   another to the same page. The saved form already names the run, so a finer rule later
   changes nothing saved. Other choice: judge by runs now. Cost: a rule for carrying every
   place through every later change, undone and redone.
9. **Upgrades (open 5; gap 2; triage B; R8).** Recommended: accept R8, in this form. Every
   record states its **form number**; step 3 writes form 1. A program reads snapshots of its
   own form and of every earlier form since the first release. It reads other records of its
   own form. It reads records of an earlier form only where they follow that form's latest
   snapshot, forward and once, to build the state; under decision 1 that costs nothing more,
   because a write is spelled as a snapshot's things are. Before it first adds a record to
   such a project it adds an **upgrade snapshot** in its own form. Undo and redo do not reach
   behind it, and say so. The earlier records stay in the file and are still checked, as bytes;
   nothing is dropped: gap 2's choice (a). A program that meets a form newer than its own
   refuses to open, by name, and changes nothing. Reason: this answers triage B: the newer
   program takes the snapshot, at its first write, and the records an older program left after
   its last snapshot are read forward. The older system read 75 versions of its saved state,
   kept 78 saved files to prove it, and refused two versions for ever (L81). Cost: every later
   program carries a reader for the things of every earlier form; undo is lost across an
   upgrade; from form 2 on, one saved file of each form is kept as a fixture. Other choices:
   gap 2's (b), drop the old records, which sheds history without the author's word; or (c),
   every form's records read and undone for ever.
10. **A damaged file (R9; gaps 1 and 9).** Recommended, in five parts. (a) Opening writes
    nothing. (b) The state opened is built from the latest snapshot that can be read, with the
    records after it applied for as long as each **joins** the one before and **fits** the
    document. So damage before that snapshot costs history, not the document. (c) Nothing
    unreadable is destroyed: a file found damaged is never cut or written over. When the author goes
    on, Record adds a **set-aside mark** that vouches for each **unsound run** of bytes and,
    where records after the opened state could not be used, a **repair snapshot** holding that
    state. The file is then sound, and the next opening reports history only. (d) Record asks
    nothing. It needs one word from its caller, "go on", before it adds anything to a file with
    new findings. The door gives that word itself after a crash's unfinished last write, and
    asks the author otherwise: that is R9's one question. (e) Every finding has its own fixed
    name. **This goes further than the lead**, whose rule opens "as far as the last good
    record": one flipped bit early in a long journal would then cost everything after it, even
    with the whole state readable in a later snapshot. Reason: the old engine refused the whole
    file for any fault, many causes under one sentence (L77, L82); the older system fell back
    to an earlier state in silence and asked again about work already accepted (L75; P8-763).
    Cost: a reader that searches forward past an unsound run, and more cases to prove (section
    7); undo does not reach behind a repair or a break. Other choice: the lead's.
11. **The clean copy (R12; gap 6; triage C).** Recommended: a clean copy is a new project with a
    new identity. Its file holds a header, record 1 naming the one actor who made it, record 2,
    a snapshot of the present state, and the bytes of each asset that state still holds. It
    holds nothing else: no earlier record or value, no other actor, nothing given to a script
    or plugin, no time but the copy's own, no part Verity does not understand, no plugin's
    journal, no set-aside bytes, no bytes of an asset the document no longer holds. Extension
    data stays wherever the thing that carries it is still there, as it is part of the state. It
    keeps every identity and the counter, so a pointer into the copy means what it meant. It
    names nothing of the project it came from, so a trace from an earlier PDF (E4) leads to the
    original and not to the copy. It is written under a new name only. A test searches its
    bytes for something deleted. Reason: the older system's copy took every asset it had stored,
    used or not, and no test searched it (L84). Cost: the counter shows how many things were
    ever made; nobody can prove from the copy what it was copied from. Other choices: carry the
    original's identity and last seal, which proves where it came from and ties the copy to the
    file that holds the history; or renumber every identity, which hides the count and breaks
    every pointer held outside.
12. **Actors (R2; gap 7).** Recommended: the save keeps a **roll** of actors. An entry has an
    identity, a kind and a name the person chose. A record holds the actor's identity, never the
    name. The kinds are a closed list of seven: a person, a script, a plugin, an AI, another
    program, an importer, and Verity itself. Verity itself is actor 0 and is never on the roll.
    No machine name, account or address is saved. Until signing (V8), an actor is a claim, not a
    proof. Reason: neither old system saved who made a change; an importer's records looked like
    the author's hand (L62, L64). Other choice: the name in every record. Cost: a rename cannot
    be told from a new person, and a clean copy must rewrite records to shed names.
13. **The time.** Recommended: a record carries the time its caller hands in, in whole seconds
    from the start of 1970, universal time, or none. Record reads no clock. The time orders
    nothing and decides nothing. Reason: a diary for reading needs a date, and neither old
    system saved one (L62). Cost: a save file shows when its author worked; a clean copy sheds
    that. Other choice: no time. Cost: adding it later needs a new form.
14. **What a maker was given (O2, C8).** Recommended: a record may carry up to 64 labelled items
    of bytes, **given** by its caller: what a script, a plugin or an importer was handed. They
    are saved and sealed and never read (F6). Its results are the record's writes. Reopening
    runs nothing. A clean copy drops them; what a package needs to carry on lives as extension
    data on the thing (O6), which is state. Reason: the old engine kept an import's evidence
    beside its journal, sealed, and reused it on opening without importing again (L64). No old
    maker kept all four of its source's fingerprint, its options, the row it worked on and its
    own version with the document. The fullest account, of a run that merged rows into pages,
    lay in a file beside the document under no seal, while the journal showed the same run as
    changes with no mark; and the older importers kept nothing, not even their list of losses
    (L184, L185). Here the record is the run: its actor names the maker, its writes are the
    results, and what it was given is sealed with them. Other choice: no such field. Cost: a
    script's own inputs, such as C5's list of figures, have no place. What a script puts
    there is step 5's brief; those four are the least it should ask.
15. **Live values (open 11; triage A).** Recommended: triage A's choice (b). A reading becomes a
    value only when it is taken into the document, by a record like any other; nothing else is
    saved. C1 and O2 stand as ruled, and open 11 closes. Whether a plugin may take readings on
    the author's standing word, how often, and whether the Undo key steps over such records are
    step 18's. None changes what step 3 saves, since every record names its actor. Neither old
    system had a value fed from outside (L64). The nearest thing, a file of rows, was replaced
    whole at each loading, and only the merging run's own account kept what it had read (L184).
    Cost: a document does not update by itself. Other choices: (a) every change of a reading is a
    record, and the journal grows with the feed; (c) reword C1, which is ruled.
16. **The engine's lines (open 6; gap 10; triage F).** Recommended, in three parts. (a) Lines
    are not saved as records and are never read to build the document. They are rebuildable
    answers. (b) A later step may keep a placing to compare after a reopening, in a labelled
    part naming the seal it was made from; it is compared and reported, never loaded, and
    nothing is printed from it (Ast 4; V4's rule). (c) If the author chooses to keep a placing
    that the engine would now set otherwise, that choice is an ordinary change to the document:
    the breaks become breaks fixed in advance in the seam's question (S1, I13), which Document
    holds and steps 8 and 11 define. S4 and the "Text" row of the table in section 6 should
    carry "(open 6)" until he rules. Reason: the old engine did what open 6 asks about, by a
    side road. It kept each settled page in a file beside the save. On opening, where text set
    through Typst differed from the fresh setting, it rebuilt the saved placing and showed that
    first, and refused edits and saving until the author chose; if he kept it, it went into the
    journal and that text was built from it for as long as its words, marks and frames stayed
    the same; and the command that writes a PDF from a save used the saved placing and asked
    nothing (L66 and L83, as corrected; L157). So a file that named the journal's last seal,
    but was no record in it, decided what was shown and printed. The old engine kept no other
    placing on disk; its other kept answers lived in memory for one opening (L147, L157). The
    older system refused two versions of its own save for ever, because they held a measured
    line height that only the engine which measured it could explain (L81). Cost: after a
    change of engine or of fonts a document may set otherwise until its breaks are fixed, and
    a PDF made from a save with no window sets afresh. If he rules the other way: Document
    must hold lines as things, and every change of engine becomes a change of form. This holds
    up steps 3, 8 and 11.
17. **Files saved by the old system (open 14; R11).** Recommended: accept R11. Record builds no
    reader for either old system's saves. Reason: decision 9 already asks every later program
    to read every earlier form of the rebuilt save; the older system alone had 75 forms of its
    own to read (L81). Cost: none known. No such file exists outside tests.
18. **What step 3 fixes for later steps (gap 5; open 4; open 10).** Recommended: (a) the save's
    form is published at the first release to a user. Until then a change to it needs only the
    owner's word, and no reader is kept for the form before. (b) Nothing is saved for later: no
    mark of which copy made a record, no place in a copy's order, no room for a signature.
    **Part (b) differs from the lead**, who would carry the copy and its place from step 3.
    Reason: the standard keeps out code for later (section 9); the form number and the upgrade
    snapshot let step 17 add fields without touching an earlier record; every record before
    step 17 was made by the one copy there was; and a signature is a part of its own, beside
    the records. Cost: if step 17 needs a fact about records made before it, the fact cannot be
    added to them. Other choice: the lead's.
19. **The lists worked out from the journal (gap 8).** Recommended: Record's row in section 9
    gains "the lists worked out from the journal" and "the clean copy". Step 3 builds two
    answers: the list of change records, which is what a diary shows; and, for any thing, the
    records that wrote it. A page journal and an asset journal are the second answer, asked for
    a page's things or for an asset. Both are rebuilt at opening, kept in memory and never
    saved. If a later step saves one for speed, it is a labelled part naming the seal it was
    made from, compared and never trusted. Reason: the old engine saved copies of its journal,
    by page and by object, beside the save, and the journal won every disagreement, so those
    copies decided nothing (L66). Its saved placing of text was another matter: decision 16.
20. **Records added by another program (triage E).** Recommended: allowed, by the published
    rule, with no preview: triage E's choice (a). Verity cannot tell such a record from its own,
    since no key signs either (V8). So every record, whoever wrote it, must join, fit and leave
    the document unbroken, and one that does is applied. The ways in that the author previews
    are the reader's view (V6) and the command-line tool. Cost: such a record skips Document's
    rules for a change, and the check for broken states at opening is the only guard. Other
    choices: (b) hold them for a preview, which cannot be enforced without a key; (c) say that
    no other program may add records, which the published form makes untrue.
21. **A rule for the save file, and who owns E1 (triage D).** Recommended for section 8: "R14.
    The save file holds the project journal and the bytes of the assets the project uses, as a
    row of parts that is only ever added to. It may carry other labelled parts that opening
    never depends on. A part Verity does not understand is kept. A record is on the disk before
    the next is accepted." And in section 10: "3. Record, with the save file, its published
    description (E1) and the clean copy." "Save" is the act; "save file" is the file. A
    plugin's journal (O3) is not in the save file at step 3; step 5's brief says whether it may
    ride as a labelled part, and a clean copy never carries one. The published description
    holds a table of every kind of thing and its fields; the planner writes that table from the
    ruled Document brief, and the owner sees it before the build (section 2).
22. **One save file opened twice (L85).** Recommended: opening for change takes the operating
    system's own lock on the file. A second opening for change is refused by name; an opening
    for reading is not. The claim is never a file whose existence is the claim: that left saves
    refused until someone deleted a file by hand (P8-613, P8-653). Two copies of one file, each
    edited and then brought together, are step 17's (open 4): at step 3 both open, and nothing
    notices.
23. **Limits that are choices.** Each can be widened later without stranding a document. Each is
    one named number in one place, and the tests hand in small ones (section 7).

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | A record's number | 1 to 9,007,199,254,740,991 | The Document brief's identities |
    | A record's seal form | 1,073,741,824 bytes | Old ceilings: 8,388,608 and 67,108,864 (L, P) |
    | An asset's bytes | 0 to 1,099,511,627,776 | A choice |
    | A burst | 100 typing changes | Decision 4 |
    | The items given in one record | 64, of 16,777,216 bytes each | The Document brief |
    | A label; an actor's name | 1 to 200 Unicode scalar values | The Document brief |

    The roll has no limit of its own: each actor takes a record to add, so the record numbers
    run out first.

24. **Guide wording that would follow.** The brief writer may not edit the guide. Section 2:
    the new terms under "Words"; "Record" as in decision 2; "fingerprint", with V3's "a seal of
    itself" becoming "a fingerprint of its own bytes" and G1's "sealed" becoming "sealed in
    records" (triage G). Section 8: R13 and R14 (decisions 6 and 21); R5 and R8 as decisions 5
    and 9 read them. Section 9: Record's row (decision 19). Section 10: step 3 (decision 21).
    Section 20: a proof for R9, as gap 9 asks, which section 7 here sets out. Section 24: open
    3, 5, 6, 11 and 14 as ruled.

## 2. Where this brief leans on briefs that are not ruled

**On the Document brief.** This brief leans only on what the guide fixes (section 7, C1 to C4,
T1 to T6) and on these six needs. Each is a need, not a ruling; if Document's ruled brief does
not meet one, the statement named is redrafted. Draft 2 of that brief, read once this draft was
written, meets need 5, and its Gen 4 gives "what it wrote" in the grains of Und 5 (a thing's
own fields, an order, a whole paragraph) and "what it read" as decision 8d wants it. It does
not meet need 2 or need 3: it hands back a reverse change, an instruction, where decision 1
wants writes. The two briefs must be ruled together on that point.

1. *One spelling of a stored document, as things.* Each thing has an identity, a kind, its **own
   values** and any lists it holds. Equal documents are spelled alike. The project's own facts
   are one more thing, the project's own entry, with identity 0. Used in Sea 3 and Snp 1.
2. *The writes of each change done,* in the order made, in the four shapes of Rec 3; and the
   names of what the change read. A change with nothing to do hands back no write.
   Used in Add 2 to Add 5.
3. *A way to put one write into a document, or its reverse,* that checks only that the write
   fits (Rec 4); and a way to learn whether a record's writes, once put in, left anything
   broken, for which need 4 serves if Document offers nothing quicker. Used in Opn 6, Und 2
   and Und 4.
4. *One check that names every broken state in a whole document.* Used in Opn 7.
5. *The counter of identities is not a written value.* Making a thing raises it to that
   identity if it is lower; nothing lowers it; a snapshot holds it, in the project's own entry.
   Used in Rec 4 and Und 7.
6. *The table for E1,* which the planner writes from the ruled Document brief: every kind of
   thing, its own values and its lists in order, each with its number and its item from Sea 1.
   Used in decision 21. Until it exists, no seal of a snapshot or a change can be worked.

**On the Numbers brief.** The lead reports that the owner ruled yes to every open decision of
the Numbers brief on 2026-12-10, so each is ruled as that brief recommends. They bear on this
brief in one way: every number Numbers defines must fit an item of Sea 1. A length, a count of
child steps, an angle, a skew, a decimal's digits and each half of a ratio fit a whole (64
bits), by its decisions 1 to 3, 12 and 13. What a rounding lost (its decision 4) is two wide
wholes (128 bits). A mark or a cause (its decisions 5 and 20) is a whole, numbered in need 6's
table.

**On the door brief.** Its section 2 and its open points P3 to P9 lean on Record. Each is
answered here, or carried as open.

- *The name of a state* (its Sta 1, P3): answered, by Rec 10.
- *Which part holds the document while it is edited* (P4): Record does (Gen 2). **Open:** Add 2
  has Record put each change to Document, while the door brief has the door do that on a
  working state and hand Record what Document handed back. Under decision 1 either serves,
  since what Record must end with is the writes. The two briefs must be ruled alike.
- *The group mark* (its Ged 5, P5): answered otherwise. There is no mark; a grouped edit is one
  record (decision 2). At a closing Record needs the members in order, the actor, the time,
  any names worked from and anything given (Add 1). If Record refuses the closing, nothing
  is kept (Gen 1), as its Ged 8 wants.
- *The actor* (its Ses 3, P15): answered, by the roll (4.9). The door brief has five kinds;
  this one has seven. Record never matches an actor by name, since two may share one, so which
  entry on the roll a session takes is the door's to say.
- *A save is whole or not at all* (its Cli 13): answered, by Gen 1 and Wri 1 to Wri 4, with one
  thing to carry into its words: after a refused write the file is as it was, unless Record
  could not shorten it again, and then an unsound run is left at its end.
- *When a record reaches the disk* (its Tri 6, P7): answered, by decision 3. A request that is
  done is already on the disk, so the tool has no later saving step that can fail apart.
- *Triage E* (its decision 13): **the two briefs differ.** The door brief takes choice (c): the
  command-line tool is the one way in from outside. Decision 20 here takes (a). They can stand
  together if he rules that the tool is the one way in Verity offers and proves, while a
  record another program adds by the published rule is still read if it joins, fits and
  breaks nothing, since Verity cannot tell it from its own.
- *What opening reports and repairs* (its Ses 6, P6): answered, by 4.12 and 4.13. The document
  Record hands out at opening is never broken (Opn 7), so the list in its Ses 6 is empty and
  the names of what was broken ride on the finding `state_broken`.
- *An asset's bytes* (P8): answered, by Ast 1 and decision 6.
- *Which undo steps may be named, and how far back* (its Und 2, P9): answered, by Und 2 and
  Dmg 6. One difference to settle: a redo here names the change record it brings back, where
  the door brief has it name the undo.

## 3. What the part holds, and what it does not

**Holds** (section 9; R1 to R12; R13 and R14 as proposed): records and their seal forms; the
project journal; seals and the fingerprint; the roll of actors; undo and redo; bursts;
snapshots; the save file, its parts and the bytes of assets; opening, with its findings and
repair; the full copy and the clean copy; the two answers worked out from the journal; and the
part's one list of refusals (H7). **Uses** Numbers and Document, the language's own library for
files, and no outside code (H8, H14).

**Not in this part, and why:**

- What a document is, what a change may do, and the check for broken states: Document.
- Collecting a grouped edit, trial runs, and deciding which reads to hand in: the door (step 4).
  Which record the Undo key names, and timing a pause: the window (step 10).
- Shared work between a master copy and a slave copy: in Record's row, built at step 17 (R6).
- The reader's view (V1 to V7), signing (V8), a package's file and a plugin's journal: steps
  15, 18, 6 and 5. Step 3 only keeps their parts (Ast 4).
- Lines, outer boxes and every other rebuildable answer: never in a record (decision 16).
- The published description's wording and its example file: written at step 3 from this brief
  and need 6, after the Document brief is ruled.

## 4. The behaviour

Statements are numbered so a case can cite them. Names of types and operations are the
planner's; the fixed names of refusals and findings are published and are given here.

### 4.1 Every operation

- **Gen 1.** An operation is done or it is refused. After a refusal the document, the roll, the
  journal and the bytes of the file are as they were. If a write stopped part-way, Record
  shortens the file to the length it had before that write; those are bytes it wrote itself in
  the same operation. If that fails too, they are an unsound run (Dmg 1).
- **Gen 2.** After any operation, the document Record hands out is exactly what opening the file
  afresh would build, with the open burst and nothing else on top (Bur 2).
- **Gen 3.** A refusal is a returned value with a short fixed name (4.16) and names the record
  or the thing in the way (R10). No two causes share a name.
- **Gen 4.** Record reads no clock, draws no random number and learns nothing of the machine or
  its user. The caller hands in the time, a new project's identity and the actor (X5, X12).
- **Gen 5.** Record does no arithmetic on a document's values and never rounds. There is no
  spelling for a double, so none reaches a record (G1, F1, H3).
- **Gen 6.** The file is only ever added to at its end. No operation writes over, moves or
  removes a byte that a finished operation put there.
- **Gen 7.** Nothing wraps round, stops at a limit unsaid, or panics (H7). A value at its limit
  is taken; one past it is refused under its own name.

### 4.2 The seal form and the fingerprint (decisions 6 and 7)

- **Sea 1.** A seal form is made of items. Each item is one tag byte, then its content. Every
  count and every whole number is written with its highest byte first.

| Tag | Item | Content |
|---|---|---|
| 0x00 | Nothing | No content. It stands for a value that may be left out, and is |
| 0x01 | Whole | 8 bytes: a signed whole number, two's complement |
| 0x02 | Wide whole | 16 bytes: a signed whole number, two's complement |
| 0x03 | Text | 8 bytes counting the bytes that follow, then the text in UTF-8 |
| 0x04 | Bytes | 8 bytes counting the bytes that follow, then the bytes |
| 0x05 | List | 8 bytes counting the items that follow, then the items, in order |
| 0x06 | Group | 8 bytes counting the fields that follow, then the fields, in a fixed order |

- **Sea 2.** One value has one spelling. A field's type fixes its tag: a whole is always 8
  bytes, however small. Text is the exact UTF-8 it was given, never changed to another
  normal form, and bytes that are not UTF-8 are not text. A group has exactly the fields its
  kind lists. A reader that finds another tag, another count, or bytes left over, treats the
  part as not sound (Fil 4).
- **Sea 3.** A length, a count of child steps, an angle, a skew, an identity, a place and a
  count are each a whole. True and false are the wholes 1 and 0. A ratio is a group of two
  wholes, top then bottom; a decimal is a group of two wholes, digits then places. A value
  that Numbers would not make (a bottom of zero, a ratio out of lowest terms, an angle out of
  range) is not sound. One of a closed list (a kind, a role, a cause) is a whole, numbered in
  need 6's table. Extension data is bytes, never looked into (F6). A thing is a group of four:
  its identity, its kind, a group of its own values, and a list of its lists, each a list of
  items.
- **Sea 4.** The fingerprint of some bytes is their SHA-256, 32 bytes. The fingerprint of no
  bytes is `e3b0c442 98fc1c14 9afbf4c8 996fb924 27ae41e4 649b934c a495991b 7852b855`.
- **Sea 5.** A record's seal form is a group of ten fields, in this order. In every form, now
  and later, the first five keep their place and meaning, so any program can follow the chain
  and find the snapshots of a record it cannot otherwise read (decision 9).

| # | Field | Item | Holds |
|---|---|---|---|
| 1 | Form number | Whole | 1 at step 3 |
| 2 | Project | Bytes | The project's identity, 32 bytes |
| 3 | Number | Whole | The record's place in the journal, from 1 |
| 4 | Seal before | Bytes | 32 bytes: the seal of the record before (Sea 6) |
| 5 | Kind | Whole | 1 roll, 2 snapshot, 3 change, 4 undo, 5 redo |
| 6 | Actor | Whole | 0, or an identity on the roll |
| 7 | Time | Whole, or nothing | Seconds from the start of 1970, universal time |
| 8 | Given | List | Groups of a label (text) and bytes; may be empty |
| 9 | Worked from | List | Names (Rec 2), in order, none twice; may be empty |
| 10 | Content | Group | By kind (Rec 1) |

- **Sea 6.** A record's seal is the fingerprint of its seal form. Its field 4 is the seal of
  the record numbered one less. For record 1 it is the fingerprint of the header's body (Fil
  3), so a chain is tied to its project. The seal is not a field of its own seal form.
- **Sea 7.** Worked, for a project whose identity is the 32 bytes 0x00 to 0x1F in order, made
  by a person named "Ada" at 12:00:00 on 2026-12-10, universal time, which is 1,796,904,000.
  The header's body is 79 bytes and its part 132. Record 1 is a roll record that adds actor 1.
  Its seal form is 194 bytes and its part 247, so the file is 379 bytes before its first
  snapshot. With the name's last byte changed from 0x61 to 0x60, the fingerprint is the third
  line, which is not the seal.

```
header's fingerprint  af8a904b 46240452 b0f299a9 99743c00 2c5b6a40 1bedcb82 bc4064ae d917cccc
record 1's seal       1ff48510 383a9b46 4f4fdfc6 bb43ed0f bb12bdc9 a62c010b 090a1dc1 f560a294
one bit changed       f1cbb68e d33d537a 5784673e 7d4e752f 9badfb57 27ad4323 ceb2d140 7494f708
```

### 4.3 Parts and the file (decision 7)

- **Fil 1.** A part is a head of 21 bytes, a body, and the 32-byte fingerprint of the body. The
  head is: 8 marker bytes, `89 56 45 52 49 54 59 0A`; 1 byte for the kind; 8 bytes counting the
  body's bytes; and 4 check bytes, the first 4 of the fingerprint of the 17 bytes before them.
  So a part costs 53 bytes beyond its body. The head is not under any seal.
- **Fil 2.** The kinds: 1 the header; 2 a record; 3 an asset's bytes; 4 a labelled part; 5 a
  set-aside mark. Any other kind from 6 to 255 is a part Verity does not understand: it is
  kept, carried by a full copy and left out of a clean copy (decision 21).
- **Fil 3.** The header is the first part, at place 0, and there is one. Its body is a group of
  three: the text "Verity save"; the whole 1, the number of this layout of parts; and the
  project's identity, 32 bytes. For Sea 7's project the head is
  `89564552 4954590a 01000000 00000000 4fec6d68 bd`.
- **Fil 4.** A part is **sound** when its marker and check bytes are right, the file holds all
  the bytes its head counts, and the body has the fingerprint written after it; and besides: a
  header lies at place 0 and is spelled as Fil 3 says; a record is a seal form spelled as Sea 1
  to Sea 5 and Rec 1 to Rec 3 say, of this file's project; a mark is spelled as Dmg 2 says.
  Nothing more is asked of an asset's bytes, a labelled part or a part of an unknown kind.
- **Fil 5.** A record's body is its seal form and nothing else, so the fingerprint at the end
  of its part is its seal. An asset's part is its bytes and nothing else, so that fingerprint
  is the asset's own, the 32 bytes Document stores for it.

### 4.4 Records (decisions 1, 2, 12 to 14)

- **Rec 1.** The content of each kind, as a group:

| Kind | Content | Changes the document |
|---|---|---|
| Roll | The actor's identity; its kind; its earlier name, or nothing; its new name | No |
| Snapshot | A reason; the roll, as a list; every thing, as a list | No |
| Change | A list of writes | Yes |
| Undo | The number of its target; a list of writes | Yes |
| Redo | The number of its target; a list of writes | Yes |

  Each content is a group of exactly the fields listed, in that order. An entry of the roll is
  a group of three: identity, kind, name. Identities, kinds, reasons and numbers are wholes;
  names are text.

- **Rec 2.** A name is a group of two: a thing's identity, and either nothing, for the thing
  itself, or the number of one of its lists.
- **Rec 3.** A write has one of four shapes, each a group that begins with the shape's number:
  1. *A thing made:* the thing, whole (Sea 3).
  2. *A thing removed:* the thing, whole, as it was.
  3. *Own values changed:* the thing's identity; its earlier own values; its new own values.
  4. *A run changed:* the thing's identity; the list's number; the place, counted in items
     from 0; the earlier items; the new items. Either list of items may be empty.
- **Rec 4.** A write **fits** a document when what it says was there is there. Shape 1: no
  thing has that identity. Shape 2: the thing is there and equals the write in every value and
  list. Shape 3: the thing is there with exactly the earlier own values. Shape 4: the list
  holds exactly the earlier items at that place. The reverse of a write is the same write read
  backwards: shape 1 becomes shape 2 and the other way; earlier and new change places. The
  counter of identities is not in any write (need 5).
- **Rec 5.** A record's writes are kept in one normal form, so that equal work seals alike. The
  writes are taken in the order made, and each is joined to the last one kept when:
  - both are shape 3 for one thing: the result has the first's earlier values and the second's
    new ones; or
  - both are shape 4 for one list, and they touch. Say the first put n1 items in place of e1
    at place a, and the second, counted after the first, put n2 in place of e2 at place c.
    They touch when c is at most a + n1 and c + e2 is at least a. The joined write is at the
    lesser of a and c. Its earlier items are: what the second removed below a; then the first's
    earlier items; then what the second removed above a + n1. Its new items are: the first's
    new items below c; the second's new items; the first's new items from c + e2 on.

  A write whose earlier and new values are equal is dropped, and the one before it becomes the
  last kept. Nothing else is joined or reordered.
- **Rec 6.** Worked. Seven typing changes into an empty paragraph, "H", "e", "l", "o", a
  backspace, "l", "o", are one write: at place 0, earlier nothing, new "Hello". "x" typed and
  then deleted is no write. "de" typed at place 3 of "abc" and then three backspaces are one
  write: at place 2, earlier "c", new nothing. Two writes to one list, the first putting one
  item in at place 0 and the second one item in at place 5, do not touch and stay two.
- **Rec 7.** Records are numbered from 1, each one more than the one before. Record 1 is a roll
  record and record 2 is the first snapshot. At 9,007,199,254,740,991 the next record is
  refused (`journal_full`); the number is never reused and nothing wraps (L65).
- **Rec 8.** A record's size is judged on the very bytes that would be written, before
  anything is changed. One of exactly 1,073,741,824 bytes of seal form is taken; one byte more
  is refused (`record_too_large`), and the document is as it was (L63, L67).
- **Rec 9.** Fixed costs, worked: a change record with no write, nothing given, nothing worked
  from and a time has a seal form of 172 bytes and a part of 225; an undo record, 181 and 234.
- **Rec 10.** The name of a state is three things: the number of the last record accepted,
  that record's seal, and the count of typing changes the open burst has taken, 0 when none
  is open. Before record 1 the number is 0 and the seal is the header's fingerprint. Within
  one opening of a project, two states have equal names only when their journals are equal
  record for record and their open bursts have taken the same changes. Every accepted record
  and every typing change gives a new name; a refusal, "nothing to add" and a reading give
  none. An undo gives a new name, never an earlier one again (R3). A name whose count is 0
  means the same in every opening, and is what E4's trace to a revision can use.

### 4.5 Adding a change (decisions 2 and 3)

- **Add 1.** The caller hands in: the actor; the time, or none; one change or, for a grouped
  edit, several in order; names worked from, which may be none; and items given, which may be
  none.
- **Add 2.** Each change is put to Document in order, each on the document the one before
  left. If Document refuses any, the whole is refused (`change_refused`), saying which change
  and passing on Document's own refusal, and the document is as it was before the first (R7).
- **Add 3.** The writes of all the changes, in order, are put in normal form (Rec 5). If none
  is left, the answer is "nothing to add": no record, no number used (L78; P8-199).
- **Add 4.** Before anything is written these are checked, in this order: the project is open
  for change (`read_only`); no word is owed (`word_needed`, Dmg 1); the actor is on the roll,
  and is not 0 (`unknown_actor`); what is given is within its limits and each label is one a
  name may be (`given_not_allowed`, Rol 3); the size (`record_too_large`); the number
  (`journal_full`).
- **Add 5.** Field 9 holds the names of what Document says the changes read, with any the
  caller added, without a name of a thing the same record made, in order of identity and then
  of list, the thing itself first, none twice.
- **Add 6.** The record is written as Wri 1 says, and only then accepted. If the disk refuses
  (`disk_refused`), the document is as it was before the first change, and the refusal passes
  on the operating system's own words.
- **Add 7.** After a record is accepted, a snapshot that is due is added (Snp 4).

### 4.6 Bursts (decision 4; R5)

- **Bur 1.** A typing change is a change its caller marks as typing. It is put to Document at
  once. Its writes join the open burst's, by Rec 5. If Document refuses it, the burst is as it
  was and stays open.
- **Bur 2.** There is at most one open burst. It has one actor, and the time handed in with its
  first typing change. It is in the document and not in the journal: the answers of 4.15 do
  not show it, and another program reading the file does not see it.
- **Bur 3.** A burst closes when: the caller says so; it has taken its 100th typing change; any
  other operation is asked that adds a record or copies the file; a typing change arrives from
  another actor; or the project is closed. The 101st typing change opens a new burst.
- **Bur 4.** A closed burst with no write left adds no record. Any other becomes one change
  record, added as Add 4 to Add 7 say.
- **Bur 5.** If the record cannot be written (`disk_refused`), the burst stays open and in the
  document, and the operation that asked for the closing is refused under that name. The next
  closing tries again. A full copy to another disk carries it (Cop 1).
- **Bur 6.** A crash loses the open burst, and no accepted record (Wri 2).

### 4.7 Undo and redo (decision 8; R3, R4, T6)

- **Und 1.** A change record is **in force** from when it is accepted until an undo record
  names it, and again from a redo record that names it.
- **Und 2.** An undo is refused, in this order of causes: there is no record of that number
  (`no_such_record`); it is not a change record (`not_a_change_record`); it lies behind an
  upgrade snapshot, a repair snapshot or a break (`before_upgrade`, `before_repair`,
  `before_break`; Upg 4, Dmg 6); it is not in force (`not_in_force`); a later change record in
  force wrote the same thing (`later_change_in_the_way`); a later change record in force names
  as worked from a thing the target wrote (`worked_from_in_the_way`); the reverse of one of
  its writes does not fit (`not_as_it_was`); the document would be left broken
  (`would_leave_broken`, with Document's own name for the fault and the thing). The three
  before the last each name a record: the latest one in the way, or the latest of any kind
  that wrote the thing. A check that a thing exists is not a read (the Document brief's Gen
  4), so the last cause is what stops an undo from removing a thing that a later record
  points to.
- **Und 3.** A redo is refused in the same order, with `still_in_force` in place of
  `not_in_force`, with "later" meaning later than the target, and with the target's writes
  tried as they stand.
- **Und 4.** An undo that is not refused adds an undo record: the asker as its actor, the
  target's number, and the target's writes in reverse order, each reversed. A redo adds a redo
  record with the target's writes as they stand. Each is written and accepted as any record
  is. The target itself is never altered or removed (R3).
- **Und 5.** Two writes are to "the same thing" when: both are to one thing's own values; or
  both are to one list of one thing; or either makes or removes the thing the other touches
  in any way. A name worked from that is a thing covers every write to it; one that is a list
  covers that list.
- **Und 6.** In a file made by these rules, the latest change record in force is never refused
  for the last four causes of Und 2. Every later record that wrote one of its things is a
  change record that has since been undone, or an undo or redo of one, and the last of those
  put back exactly what the first had found. So a plain Undo always works; which record it
  names is the caller's to ask (Lst 1).
- **Und 7.** Undo, redo and undo again, any number of times, leave the document equal each
  time to what it was at that point before, in every value, list and order. The counter of
  identities alone never goes back (need 5), and a redo brings a thing back under its old
  identity (X10).
- **Und 8.** An undo closes the open burst first (Bur 3), so the burst is the latest change
  record in force when the undo is judged.
- **Und 9.** Which records are in force is worked out from the journal alone, so it is the same
  after a reopening, and a redo is not lost by closing the project (L68).

### 4.8 Snapshots (decisions 5, 9 and 10; R8)

- **Snp 1.** A snapshot holds a reason, the roll in order of identity, and every thing of the
  document as it stands, in order of identity, so the project's own entry comes first. It
  holds no earlier value. It changes nothing and is no target for undo.
- **Snp 2.** The reasons: 1 the first; 2 due; 3 an upgrade; 4 a repair; 5 a clean copy.
- **Snp 3.** Record 2 of a new save file is the first snapshot: the project as Document makes
  it new. Its actor is the one record 1 added.
- **Snp 4.** A snapshot is due when the parts of the records after the latest snapshot come to
  at least twice the bytes of that snapshot's part, and at least 1,048,576 bytes. It is added
  straight after the record that made it due, with actor 0. No burst is open then (Bur 3). If
  it cannot be written, the record before it stands, the answer says so, and it is tried again
  after the next record.
- **Snp 5.** A snapshot that would pass the size of Rec 8 is refused (`record_too_large`). A
  due one is then not taken, and the answer says so. An upgrade or a repair that needs one is
  refused, and so is a clean copy. That is a document of more than 1,073,741,824 bytes of
  state, pictures apart; the program that made it can still open it, edit it and make a full
  copy. Section 8 flags it.

### 4.9 The roll (decision 12; R2)

- **Rol 1.** The roll is a list of actors. Each has an identity, from 1 up in the order added,
  one of the seven kinds, numbered 1 to 7 in decision 12's order, and a name. The kind never
  changes. Two actors may share a name.
- **Rol 2.** A roll record adds one actor or changes one name. An add carries the next
  identity and nothing for the earlier name; it may name as its own actor the one it adds, and
  record 1 does. A change of name must fit: the earlier name is the one on the roll
  (`not_as_it_was`). Its actor is any actor on the roll.
- **Rol 3.** A name is 1 to 200 Unicode scalar values, with no control character and no space
  at either end; one that is not is refused (`name_not_allowed`), never trimmed.
- **Rol 4.** Actor 0 is Verity itself. It makes due, upgrade and repair snapshots and nothing
  else, and no caller may add a record as actor 0.

### 4.10 Assets and other parts (decision 21)

- **Ast 1.** The caller hands in an asset's bytes. More than 1,099,511,627,776 of them are
  refused (`asset_too_large`). Record works out their fingerprint. If the file already holds a
  sound part with it, nothing is written. Otherwise the part is added and the disk made to
  finish, before the record that makes the asset is taken: the bytes before the pointer (L79).
  The answer is the fingerprint and the count of bytes.
- **Ast 2.** An asset's bytes are read by fingerprint, from the latest sound part that has it,
  and checked against it the first time they are read after an opening. An asset in the
  document with no such part is the finding `asset_bytes_missing`; the document still opens.
- **Ast 3.** Bytes whose asset the document does not hold, such as those a crash left between
  Ast 1 and the record, are kept. A clean copy leaves them out.
- **Ast 4.** A labelled part has a body that is a group of two: a label (text) and bytes. The
  latest sound part of a label is the one in force. Opening never reads one to build the
  document. Step 3 writes none: the reader's view (step 15) and any saved list (decision 19)
  come later. Step 3 keeps every one it finds, and every part of an unknown kind (O4).

### 4.11 Writing, and a crash at each point (decision 3; gap 9)

- **Wri 1.** Adding a record has four steps.
  1. The record is built and sealed in memory.
  2. Its part's bytes are written at the end of the file.
  3. The disk is made to finish writing.
  4. The record is accepted: the caller is answered and the next operation may begin.
- **Wri 2.** What a crash leaves, and what the next opening builds:

| The crash comes | The disk holds | Opening builds |
|---|---|---|
| After step 1 | The file as it was | The state before |
| Within step 2, after any count of bytes | An unsound run at the end | The state before |
| After step 2 | All of the part, some of it, or none | The state after, or before |
| After step 3 or 4 | All of the part | The state after |

  It never builds a state between the two, never refuses, and writes nothing (Opn 1). An
  unsound run at the end is the finding `unsound_run`; when the author goes on, a mark vouches
  for it and the next record joins the last sound one (Dmg 1).
- **Wri 3.** A whole file is written in five steps, for a new project, a full copy and a clean
  copy: (1) a file is made beside the target, under the target's name with `.verity-new` added;
  (2) every part is written into it; (3) the disk is made to finish it; (4) it is given the
  target's name, which fails if that name is taken (`file_exists`); (5) the folder is made to
  finish, where the system allows it. No whole file is ever written over an existing one.
- **Wri 4.** A crash after steps 1 to 3 leaves the target as it was, or absent, and may leave
  the file of step 1. A crash after step 4 leaves the target whole; before step 5 a power cut
  may still lose the name, leaving the state before. The file of step 1, when found beside a
  save file, is the finding `leftover_beside`; it is never read, and the next whole-file write
  to that name writes over it (L80).
- **Wri 5.** What these steps cannot prove: that a disk which said it had finished had in fact
  kept the bytes. The tests fix the order of the steps and every state between them (L80).

### 4.12 Opening (decisions 9, 10 and 22; R9)

- **Opn 1.** Opening writes nothing to the file. Opening for change takes the operating
  system's lock; if another holds it, the opening is refused (`open_elsewhere`). Opening for
  reading takes none, builds from what is sound at that moment, and may add nothing.
- **Opn 2.** The parts are walked from place 0. Where a sound part begins, it is taken and the
  walk goes on after it. Where none does, the walk moves on one byte at a time to the next
  place where a sound part begins, or to the end; the bytes passed are one **unsound run**.
  A header found anywhere but place 0, and a record of another project, are not sound.
- **Opn 3.** The project's identity is the header's. If the header is not sound
  (`header_unsound`), it is that of the first record found. If the walk finds no sound record
  at all, the opening is refused (`not_a_save`): for a file of no bytes, and for one that is
  only a header.
- **Opn 4.** A record of a form above the program's own refuses the opening (`newer_form`),
  naming both form numbers. Records of a lower form are followed by their first five fields.
- **Opn 5.** A record **joins** the sound record before it in the file when its number is one
  more and its seal before is that record's seal; record 1 joins the header (Sea 6). Where a
  record does not join, there is a **break** before it: `record_missing` when its number is
  higher than expected, `does_not_join` otherwise.
- **Opn 6.** The state is built from the latest snapshot, in the file's order, that the
  program can read. The records after it are applied in order, each write put in place as Rec
  4 says, for as long as each joins the one before and every one of its writes fits. A roll
  record changes the roll; a snapshot passed on the way changes nothing. The building stops
  before the first record that does not join (Opn 5) or does not fit (`does_not_fit`), or at
  the end.
- **Opn 7.** Document's check is run once on the state built. If it names anything broken, the
  building is done again, checking after each record, and stops before the first record that
  leaves the document broken (`state_broken`, with Document's own names). A snapshot whose own
  state is broken, or that the program cannot spell, is not one it can read
  (`snapshot_unreadable`), and the one before it is tried. If none can be read, the opening is
  refused (`no_snapshot_readable`).
- **Opn 8.** The opening hands back the document, the roll, and a report: every finding, each
  with its fixed name, its place in the file, and the record numbers on either side. An
  unsound run or a break is **history** when a sound mark vouches for it (Dmg 2), and new
  otherwise. A finding met while building (Opn 6, Opn 7) is always new; after the word it lies
  behind a repair snapshot and is not met again. One new finding is enough for a word to be
  owed (Dmg 1). Two findings never ask for a word: `asset_bytes_missing` and
  `leftover_beside`. The report also says whether the building reached the last sound record.
- **Opn 9.** A sound file gives an empty report: every byte lies in a sound part, every record
  joins, and the building reaches the last record. That holds for every file these rules
  write, after every operation (X8; card O's open question on L78).
- **Opn 10.** The long check, asked for and never run by an opening: for each snapshot the
  program can read, the state is built from the snapshot before it and compared; one that
  differs is the finding `snapshot_differs`. Every asset's bytes are checked as well.

### 4.13 Damage and repair (decision 10; R9)

- **Dmg 1.** While a report holds a new finding, a word is owed: every typing change, and every
  operation that would add to the file, is refused (`word_needed`) until the caller gives it,
  once. Reading, the answers of 4.15 and both copies need no word. On the word, Record adds,
  in this order: one
  set-aside mark for each unsound run and each break not yet vouched for, in the file's order;
  then a repair snapshot, if the building stopped before the last sound record or passed a
  snapshot it could not read.
- **Dmg 2.** A mark's body is a group of three: the place where a run begins, a whole; the
  count of its bytes, a whole; and their fingerprint, as bytes. A mark vouches only while the
  bytes at that place still have that fingerprint. A mark for an unsound run also vouches for
  a break at the place where the run ends. A count of zero vouches for a break at that place
  and for nothing else. Worked: a mark's body is 68 bytes and its part 121.
- **Dmg 3.** A repair snapshot holds the state that was opened. It is numbered one more than
  the last sound record in the file and joins it; its actor is 0. The records between the
  opened state and it stay in the file and are not applied again.
- **Dmg 4.** After the word, the file is sound: the next opening builds the same state and
  reports history only. No byte was removed or written over (Gen 6).
- **Dmg 5.** Worked. In each case the file held records 1 to 60, with snapshots at 2 and 40.

| Damage | Opening builds | On the word |
|---|---|---|
| The file ends inside record 60 | The state after 59 | 1 mark; the next record is 60 |
| One bit in an asset's bytes | The state after 60 | 1 mark; that asset is missing |
| One bit in record 20 | The state after 60 | 1 mark |
| One bit in record 50 | The state after 49 | 1 mark; a repair snapshot, 61 |
| Record 50 cut out cleanly | The state after 49 | 1 mark of no bytes; a repair snapshot, 61 |
| One bit in snapshot 40 | The state after 39 | 1 mark; a repair snapshot, 61 |
| One bit in the header | The state after 60 | 1 mark |
| Record 50 altered, and 50 to 60 sealed again | The state after 49 | A repair snapshot, 61 |

  In the last row the altered record 50 no longer fits; every seal is right and nothing is
  unsound, so there is no mark. In the third row the one mark vouches for the run and for the
  break that follows it (Dmg 2).
- **Dmg 6.** Undo and redo do not reach a record behind the latest repair snapshot
  (`before_repair`) or behind the latest break (`before_break`): what a later record did to
  the same thing can no longer be known. In the third row above, record 10 is out of reach
  and record 30 is not.
- **Dmg 7.** What no rule here catches: a record altered and sealed again, with every later
  one, so that all still join and fit and the document is not broken. It opens with an empty
  report. Only a key can show it (V8; decision 6).

### 4.14 Copies (decision 11; R12)

- **Cop 1.** A **full copy** is the file's bytes, written under a new name as Wri 3 says, after
  the open burst is closed. It is the same project, with all its history and every part. If
  the burst could not be closed into the original (Bur 5), it is closed into the copy. The
  caller says whether to go on in the copy or stay in the original.
- **Cop 2.** A clean copy is written as Wri 3 says, after the open burst is closed, and holds
  exactly: a header with the new identity the caller hands in; record 1, a roll record adding
  as actor 1 the kind and name of the actor who asked; record 2, a snapshot with reason 5; and
  one asset part for each asset in that state whose bytes are sound. The original is not
  changed and stays open.
- **Cop 3.** No byte of the original's journal is in a clean copy unless it is also in the
  present state. The test plants a marked text, a marked picture, a marked value, a marked
  name on the roll and marked extension data on a thing; deletes or changes each; and finds
  none of the marks anywhere in the copy's bytes (X8).
- **Cop 4.** An asset in the state whose bytes are missing does not stop a clean copy; the
  answer names it. Both copies are refused onto an existing name (`file_exists`), and onto the
  project's own file.

### 4.15 Forms, and answers worked out (decisions 9 and 19)

- **Upg 1.** Step 3 writes form 1 and reads form 1. Opn 4 is the whole of what a program does
  with a newer form.
- **Upg 2.** A later program, opening a file whose latest records are of an earlier form,
  builds as Opn 6 says, reading that form's snapshot and the records after it forward.
- **Upg 3.** Before it adds its first record to such a file, it adds an upgrade snapshot,
  reason 3, actor 0, in its own form, joined to the last record.
- **Upg 4.** Undo and redo do not reach a record of an earlier form (`before_upgrade`).
- **Lst 1.** The list of change records, latest first: for each, its number, actor, time,
  whether it is in force, and the names it wrote. The latest one in force is what a plain Undo
  names. It is empty for a new project.
- **Lst 2.** For any thing, the records that wrote it, latest first.
- **Lst 3.** Both are worked out at opening from the records after the latest upgrade
  snapshot, repair snapshot or break, kept up as records are added, and never saved.

### 4.16 Refusals and findings

Each name is fixed and published (standard sections 6 and 9).

| Refusal | Cause | Met in |
|---|---|---|
| `read_only` | The project was opened for reading | Add 4 |
| `word_needed` | A new finding, and no word yet | Dmg 1 |
| `unknown_actor` | An actor not on the roll, or 0 from a caller | Add 4, Rol 4 |
| `change_refused` | Document refused a change; its refusal is passed on | Add 2, Bur 1 |
| `given_not_allowed` | More than 64 items given, one too long, or a bad label | Add 4 |
| `asset_too_large` | An asset's bytes above the limit | Ast 1 |
| `record_too_large` | A seal form above the limit | Rec 8, Snp 5 |
| `journal_full` | The record numbers are used up | Rec 7 |
| `disk_refused` | The system refused a write; its words are passed on | Add 6, Bur 5 |
| `no_such_record`, `not_a_change_record` | The target named | Und 2 |
| `not_in_force`, `still_in_force` | The target's standing | Und 2, Und 3 |
| `before_upgrade`, `before_repair`, `before_break` | The target is out of reach | Und 2 |
| `later_change_in_the_way` | A later record in force wrote the same thing | Und 2 |
| `worked_from_in_the_way` | A later record in force was worked from it | Und 2 |
| `not_as_it_was` | A write, or its reverse, does not fit | Und 2, Rol 2 |
| `would_leave_broken` | An undo or redo would leave a broken state | Und 2 |
| `name_not_allowed` | An actor's name that Rol 3 does not allow | Rol 3 |
| `file_exists` | A whole file would take a name already taken | Wri 3 |
| `open_elsewhere` | Another program has the file open for change | Opn 1 |
| `not_a_save`, `newer_form`, `no_snapshot_readable` | Nothing can be opened | Opn 3, 4, 7 |

| Finding | What was found | Met in |
|---|---|---|
| `unsound_run` | Bytes that are no sound part | Opn 2 |
| `header_unsound` | The header is not sound | Opn 3 |
| `record_missing`, `does_not_join` | A break in the chain | Opn 5 |
| `does_not_fit` | A record whose write does not fit | Opn 6 |
| `state_broken` | A record that leaves the document broken | Opn 7 |
| `snapshot_unreadable`, `snapshot_differs` | A snapshot | Opn 7, Opn 10 |
| `asset_bytes_missing` | An asset with no sound bytes | Ast 2 |
| `leftover_beside` | The file of Wri 3's step 1 | Wri 4 |

## 5. The four questions (A6), and one editing session (A7)

1. **What goes in the journal?** Records of five kinds, and nothing else: roll, snapshot,
   change, undo, redo. Each names its actor, its time, what it wrote with the earlier and new
   values, what it was worked from, and what its maker was given. Never in the journal: the
   open burst; the selection and the camera; a quick answer; lines and every other rebuildable
   answer; a formula's answer; the lists of 4.15; an asset's bytes, which lie beside the
   records in parts of their own; the reader's view.
2. **Where does it round?** Nowhere. Record stores what it is handed and compares values for
   being equal. What a rounding lost reaches a record only as values its caller hands in (T5).
3. **What shows before it settles?** The open burst: typed text is in the document before it
   is a record, and a crash loses it. A change that is not typing is handed back only once its
   record is on the disk; what the window draws meanwhile is its own quick answer (P3). An
   asset's bytes are not checked until first read (Ast 2), and a missing one shows in the
   report at opening. Nothing else is shown before it is exact.
4. **What does its cache depend on?** Three kept answers, none saved. The two lists of 4.15
   depend on the records after the latest upgrade snapshot, repair snapshot or break (Lst 3).
   Where each asset's bytes lie depends on the parts walked at opening and those added since.
   Each is rebuilt at every opening, and none is read to build the document.

**A7.** The author meets this part as typing that survives, as Undo, and as a file that opens
after a crash. The window is step 10, so "sees" is what it will show. Record numbers are in
brackets.

1. **Ada makes a new project, "Notes".** She sees an empty document. The file holds a header,
   the roll record that adds her [1] and the first snapshot [2].
2. **She makes a page and draws a frame.** She sees each at once. The file gains two change
   records [3] and [4], each on the disk before the next thing she does is taken.
3. **She types "Hello wr", a backspace, and "orld", without stopping.** She sees each letter as
   she types it. The file gains nothing: these 13 typing changes are the open burst.
4. **She pauses.** She sees no change. The burst closes into one change record [5], which
   holds the text as it ended, not each key.
5. **She moves the frame, then makes it wider.** The file gains [6] and [7].
6. **She presses Undo.** She sees the frame at its earlier width. The file gains an undo record
   [8] naming [7]. Record [7] is still there and is no longer in force.
7. **In the list of changes she asks to take back the drawing of the frame [4] alone.** She
   sees a refusal: "Change 6, the move by Ada, came later and changed the same frame. Take
   that back first." (`later_change_in_the_way`.) Nothing is added and nothing moves.
8. **She types " again" and presses Save.** She sees no change. The burst closes into [9]. Had
   no burst been open, Save would have written nothing: everything else was already there.
9. **She types " more" and pauses; the power fails as the burst is being written.** The disk
   holds the first part of what would have been record 10.
10. **She opens "Notes" again.** She sees the document as record [9] left it: the text ends
    "again", the frame is moved and at its earlier width. A notice says: "The last change was
    not fully saved and is not in the document." (`unsound_run`, at the end, after record 9.)
    Nothing has been written, and she has been asked nothing.
11. **She types " more" again and pauses.** The door gives the word for an unfinished last
    write itself, before her first key is taken, and the file gains a set-aside mark that
    vouches for the broken bytes. At her pause it gains a change record [10] that joins [9].
    The broken bytes are still in the file.
12. **She presses Undo twice.** She sees " more" go, then " again": the second was typed before
    the crash. The file gains undo records [11] and [12], naming [10] and [9].

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here. Four
cards say on their first line that a question is not fully answered. Each is carried as open
below; none holds up this brief.

- **L: L61.** The old engine had 27 kinds of saved instruction and kept no earlier value; undo
  rebuilt the project from the first record. The older system had 125 kinds and 6 more that
  only undid. Neither let an importer add a kind. Trap: a rebuilt edit that no longer gave
  what its record said. Here: decision 1. Test: opening calls no change of Document's.
- **L: L62, L64.** No old record named who made it, when, or what it had read; imports looked
  like the author's hand. An import's evidence was kept sealed and reused on opening. An older
  import judged each change as it applied it; one importer went on past a refused change and
  three stopped at it, and what was already done stood (as corrected). Here: decisions 12 to
  14; Add 2, Add 5. Tests: opening runs nothing outside Record and Document; a grouped edit
  refused at its last change leaves no record. *Open on the card:* what the older system's
  scripts or add-ons recorded was not found; Script card 3 below now answers most of it.
- **Script 3: L184 to L187.** No old maker kept its source's fingerprint, its options, its row
  and its own version with the document. Accounts kept in files beside the document were under
  no seal, and one changed by hand went unnoticed. One kind was numbered by counting the
  files, so a deleted one made the next number collide. A change that would leave the
  document as it was made no record in the older system; the old engine's journal took a
  record for every action, even one that changed nothing. Here: decision 14; Rec 7; Add 3.
  Tests: what was given comes back byte for byte after a reopening and a full copy, and is
  under the seal; a change with nothing to do adds no record and uses no number.
- **L: L63.** Three values with two written forms each. Here: decision 7; Sea 2; Rec 8. Tests:
  for each item of Sea 1, a second spelling is not sound; a record at the limit and one past.
- **L: L65.** The old engine's 64-bit number was added with a check and refused when full; the
  older system's 32-bit counter was added with none and panicked (P8-767). Test: Rec 7 at its
  top, from a made file whose last record is one below it.
- **L: L66; Text 6: L147; Placement 2: L157.** As corrected on 2026-12-10: the old engine's
  copies of its journal decided nothing, but its saved placing of text set through Typst was
  shown first on opening where it differed, entered the journal if the author kept it, and
  was printed by the PDF command with no question. A kept placing was used only while a
  fingerprint of the words with their marks, the text's identity and each frame's identity
  and rectangle still matched; otherwise the text was set afresh. Here: decisions 16 and 19.
  Tests: the answers of 4.15, and any labelled part, never change what opening builds; with a
  labelled part altered or removed, opening builds the same document and no finding asks for
  a word.
- **L: L67.** The largest old record seen was 249,000,426 bytes, refused after the change was
  made. The older system cut its journal and moved the cut pieces aside; the old engine kept
  everything and held a floor below which Undo did not go. Here: Rec 8; Gen 6. *Open on the
  card:* the bytes for one typed character and for one moved object were not found. They are
  not needed: Rec 9 gives the fixed cost, and the build measures the rest (P5).
- **M: L68, L69.** The old engine's undo was a new record and survived a reopening; the older
  system's redo was lost on closing, and its undo reached back only to the saved state it had
  opened from.
  Old typing was merged for undo by a 700 millisecond rule that was never saved. Here:
  decisions 2 and 4; Und 4, Und 9. Tests: reopen between an undo and its redo; a reopened
  document undoes in the same steps as the live one; an undo while a burst is open (Und 8).
- **M: L70, L71.** Neither old system could undo any change but the latest. Old refusals of
  undo once reached the author as nothing at all (P8-180). Kinds that did not come back
  exactly: a deleted paragraph without its format marks (P8-269); a deleted frame on top of
  its page instead of in its place (P8-277). Here: decision 8; Rec 3, Rec 4. Tests: for every
  kind of change Document has, done, undone and redone, the document is equal each time (X8);
  every refusal of 4.16 is caused by a case and comes back as a value.
- **N: L72, L73.** Here: decisions 3 and 4. The older system made each accepted piece of typing
  durable and still lost accepted typing when its core was dropped in a panic (P8-702).
  Tests: Bur 3 for each closer; Wri 2. *Open on the card:* what a crash lost in the old engine
  was never tested. Here it is stated (Bur 6) and proved (section 7).
- **N: L74, L75.** Old snapshots lay beside the journal, tied to it by a count; one of 83,460
  bytes and one of 222,992 were measured. Opening fell back to an older one in silence. One
  old document wrote snapshots it could not read back (P8-37). Here: decision 5; Opn 6, Opn
  7, Opn 10. Tests: building from each snapshot gives the state that building from the one
  before gives (X9); damage every snapshot but the first; damage them all. *Open on the card:*
  the old engine's snapshot size, and an older test that damaged every saved state. The second
  is owed here, in section 7.
- **O: L76, L77.** Here: decisions 6, 7 and 10. The old engine named its function in a byte
  beside every seal; here the form number does that. Its many causes under one sentence, and
  the older system's one code for every failed check, are why each finding has its own name.
  Test: every name in 4.16 is caused by a case (X8).
- **O: L78.** Ten old tests each altered one field of a record and were caught. A document
  whose state changed while its fingerprint did not was an old fault twice (P8-36, ST-32). As
  corrected: no test caught P8-36. The test meant to passed on its 18 rows while the
  fingerprints were equal, and its rows, written by hand, still do not cover every field. And
  every new build of the older program made every approval stale, because what it compared
  took in the program's own source commit. Here: no seal takes in anything of the program
  but the form number (Sea 5). Tests: alter each of the ten fields of Sea 5 in turn; for
  every field of every kind of thing, changing it changes a snapshot's seal, the list of
  fields being read from need 6's table and never written by hand (X8); the same document
  saved by two builds has the same seals (the twin check). *Open on the card:* which old
  faults refused an untouched file as altered was not found. Opn 9 is the proof owed here.
- **P: L79, L80.** The old engine wrote its whole file afresh and tested one stopping point;
  the older system's crash test covered 24 points and listed 2 as owed. Files a dead process
  left behind were cleared by nothing. A rename over a file another program held open failed.
  Here: Wri 1 to Wri 5; one name for the file of Wri 3; no whole file is written over another.
- **P: L81, L82, L83; Document cards G (L48) and J (L56).** Here: decisions 9, 16 and 17; 4.16.
  As corrected: the old engine refused a part it did not understand, except inside its kept
  import evidence, where an unknown field was read past with no word and the next save wrote
  the evidence without it; some of the older system's files beside the document did the same.
  And a picture's file missing from an older save refused the whole save on opening, used or
  not, while the old engine left a damaged picture out in silence. Here: a spelling with
  anything unknown in it is not sound, never read past (Sea 2); a part not understood is kept
  and nothing rewrites it (Ast 4, Gen 6); a missing picture is a named finding and the
  document opens (Ast 2). Tests: an unknown part, and bytes given under an unknown label, are
  equal byte for byte after any number of changes and a full copy; with each asset's bytes
  damaged in turn, the document opens. Old sizes, for scale: a small saved project of 1,337
  bytes in the old engine, and 8,452 bytes in 10 files in the older system.
- **Q: L84.** Here: decision 11; Cop 2 to Cop 4. *Open on the card:* whether the old copy's
  saved state kept deleted or earlier values, and whether any record named its maker, were not
  found. Neither is needed: Cop 3 searches the new copy's bytes.
- **Q: L85.** Here: decision 22. The older system refused a change that named an out-of-date
  state of the document; that check is the door's (step 4). Test: Opn 1, with a lock left by
  a process that has gone.

**Answered "not found", so not asked again:** a way for an importer or add-on to add a kind of
record (L61); a record naming what it had only read (L62); a list for each page in the older
system (L66); grouping of several changes in the old engine (L69); a test of undo repeated many
times, and any drift from undo in the old engine (L71); a move of the caret or a change of
format as what closed a burst (L72); a snapshot taken at a new version of the program (L74); a
key for any seal (L76); a save under a new name or without history in the old engine (L78,
L84); a test that killed a process while the old engine saved (L80); two edited copies brought
together, in either system (L85).

## 7. Proofs this part owes

**Rules that apply at step 3:** X1 to X10 and X12; each case cites its rule and its statement
here. X11 does not apply: the part holds no double. The cases must fit the budgets of B3. Every
test writes only inside a folder of its own (X5). Record reaches the disk through one small
seam, so a test can stop it after any step or any count of bytes, and refuse any write.

**X7.** The worked numbers of Sea 4, Sea 7, Fil 3, Rec 6 and Rec 9 are expected results. The
brief writer worked each with a script of exact arithmetic kept outside the repository, which
also tried Rec 5's joining against doing the two writes in turn, 200,000 times with a fixed
seed, with none wrong. They have had that one check. The case writer or the agreement check
(W2) works them again. The seals of a whole example file wait for need 6's table.

**The twin check (W1).** One fixed session is run through both builds. The two files must be
equal byte for byte, and each build must open the other's file to the same document.

**A crash after every step (gap 9).** For each operation that writes (a change, a burst's
closing, an undo, a redo, a roll record, a due snapshot, an asset's bytes, the word of Dmg 1,
a new project, a full copy and a clean copy), the disk is stopped after every step of Wri 1 or
Wri 3, and within step 2 after every count of bytes from 1 to one less than the part: 246
stopping points for Sea 7's record 1. Each time the file is opened afresh and must give the
state before or the state after, as Wri 2 and Wri 4 say, with exactly the findings they name,
no question, and nothing written by the opening. Then the word is given, one more change is
added, and a second opening must report history only. The same with a refused write in place
of a stop: the document and the file must be as before (Gen 1).

**A file damaged at each of a fixed set of places (gap 9).** On one small fixture with two
snapshots, a picture, a labelled part and a mark, each of these is done alone:

1. One bit changed in each field of the head of each kind of part; in each of the ten fields
   of a record; in a write's earlier value and in its new one; in a seal; in an asset's bytes;
   in a labelled part; in a mark; in the bytes a mark vouches for.
2. That, in turn, for the header, record 1, the first snapshot, a record before the latest
   snapshot, the latest snapshot, the record after it, and the last record.
3. The file cut short at every length from 0 to one less than whole.
4. 256 bytes set to zero at every multiple of 256.
5. One record removed cleanly; one written twice; two neighbours exchanged; a record from
   another project put in; bytes that are no part added at the end.
6. Every snapshot but the first damaged; then every snapshot.
7. A record altered and sealed again with all after it, once so that it no longer fits and
   once so that it does (Dmg 7).

For each, the expected result is fixed beforehand by the rules of 4.12 and 4.13 and looked at
by a person (X7): the state built, named by the record it follows; every finding; that at most
one word is owed; that the opening wrote nothing; and that after the word and one more change,
a second opening builds the same and reports history only. No opening panics (H7).

**X6: what the save safety watch would plant.** At step 3 the whole part is changed code (B3).
This is a minimum; the case writer adds one for any other rule a case cites.

- R1, Gen 6: write a record over the unsound run before it; number a record after a repair
  from the last one applied, so that two records hold one number.
- R2: leave a removed thing out of a record's writes; drop a name worked from.
- R3: carry out an undo by removing the target. R4: let an undo through with a later change
  in force on the same thing; refuse one where the later record only looked; skip the check
  that the reverse fits; name the earliest record in the way; let an undo remove a thing that
  a later record points to.
- R5: put a snapshot inside a burst; close a burst at 101. R7: accept the first changes of a
  grouped edit whose third is refused.
- R8: apply a record of a newer form. R9: refuse a file for an unsound run; cut the file at
  one; build from the first snapshot when a record before the latest is damaged; ask twice;
  report the same damage again after the word. R10: refuse under another's name.
- R12: keep, in a clean copy, an undone record, an earlier name, the bytes of a deleted
  picture, a labelled part, or what a script was given.
- R13: take the seal over the head as well; chain a record to the one two before; leave the
  project out of the seal form; accept a second spelling of a whole; take record 1's seal
  before from nothing.
- R14, decision 3: answer the caller before the disk has finished; write an asset's bytes
  after the record that points to them; give a whole file its name before it is finished;
  write a whole file over an existing one; take the lock as a file that merely exists.
- T6: save a write without its earlier values; put a thing back in the wrong place in a list.
- G1: spell two equal values differently. G4: read a labelled part to build the document; let
  a list of 4.15 decide what is in force. H7: wrap the record number.
- Opn 7: skip Document's check at opening. Rec 5: join two writes that do not touch; keep a
  write whose earlier and new values are equal. Snp 4: take a snapshot on every record.

**Worst-case inputs:** each limit of decision 23 at its edge and one past it, with small limits
handed in for the sizes; the record number at its top, from a made file; a
grouped edit of 100,000 changes; a burst of exactly 100; a file of nothing but a header; a
file of no bytes; a paragraph's list written by 1,000 bursts.

**X10, by repetition.** Each has a single step checked beside it, since a round that ends at
its start would also pass if nothing were done. One change undone and redone 1,000 times:
the document is equal to its two states in turn, and the file has gained 1,000 undo records
and 1,000 redo records. 500 changes, undone latest first and redone earliest first, with a
reopening after every 50. 1,000 bursts typed and undone. One document built three ways, by
replaying from record 2, from its latest snapshot and by a full copy opened, is equal each
time (X9).

**Not provable until a later part exists:** that the door hands in the right reads and gives
the word only for an unfinished last write (step 4); that the window names the right record
for Undo and times a pause (step 10); Upg 2 to Upg 4, which need a second form; that a
finished write survives a power cut (Wri 5); X13 to X15; shared work (step 17); a signed save
(step 18). The seals of a whole file and every case that names a kind of thing wait on need 6.

## 8. Left out on purpose

- **Judging undo by runs of text,** not whole lists (decision 8c). The saved form allows it.
- **Shortening a save file while keeping its history,** such as dropping parts that later
  parts have replaced. The clean copy is the one way to make a file smaller (R12).
- **A snapshot in several records.** A document whose state passes Rec 8's limit can take no
  snapshot (Snp 5), so it cannot be upgraded or repaired. The limit can be raised by ruling;
  this is flagged, not solved.
- **Fields for shared work and room for a signature** (decision 18). **Bringing two edited
  copies together** (decision 22). **A plugin's journal** (decision 21).
- **Writing a labelled part.** Step 3 keeps them and writes none (Ast 4).
- **Naming a time zone, or a time finer than a second.** No rule asks for either.
- **A second fingerprint function, or a keyed one.** The form number names the one in use; a
  change of function is a change of form.
- **How the window words a finding, offers Undo or shows a list of changes.** Step 10.
- **Timings.** No timing from the old machine is trusted (B3, P5). The time of one finished
  write, and of opening, are measured on the new machine at the build.
