# Record: the brief for step 3

**Draft 4, 2026-12-11. Candidate following the independent second opinion on draft 3.** Existing
cross-brief rulings keep their dates. On 2026-12-11 the owner ruled on ordinary Undo capacity
(23h), fresh allocations after detected loss (26b), and saving the earlier and new values of
each change (Record 1 with Document 38). The owner also ruled on journal recovery after a
failed save (3 and 12b), including author-visible warnings about rebuilding and fidelity.
On 2026-12-12 John approved draft-4 layout 1 and record form 1 for native four-page alpha saves.
The [alpha ruling](RECORD_RULING_SHEET.md#native-alpha-saves) covers the first actor and snapshot,
the newer-version refusal and the independent save-and-reopen proof. Public compatibility is
technical debt for review before the first user release.
The remaining choices are recommendations
for the owner. The [review](../reviews/RECORD_BRIEF_SECOND_OPINION_REPLY.md) gives the examples
behind this revision. Decisions 3, 8, 10, 11, 23 and 26 have choices that reach the caller or the
saved form. Sections 1 and 4 give the proposed answers and section 7 gives the cases they must pass.
The [ruling sheet](RECORD_RULING_SHEET.md) lists the decisions separately. The older cross-read
and the draft 1 blind read are identified in section 9.

**Who reads what.** Sections 1, 2 and 9 and `RECORD_RULING_SHEET.md` are for the owner, and he can
rule from section 1 alone: where a decision cites a statement of section 4, the statement adds
detail for the builders and no new choice. Sections 3 to 8 are for the planner, the case writer and
the builders.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`; the roles and W1 to W4
are those of `docs/AGENT_ROSTER.md`. "Gap 1" to "gap 11" are the lead's `RECORD_GUIDE_GAPS.md`;
"triage A" to "triage G" are the seven of its gap 12, and each decision that answers one states the
choices in its own words. L61 to L85 are the look-backs in `RECORD_LOOKBACKS.md`, answered by cards
L to Q in `docs/lessons/`. Cards L, O, P and Q are read as the seer corrected them on 2026-12-10,
and three later cards are used: Text 6 (L147), Placement 2 (L157) and Script 3 (L184 to L187). "The
old engine" is the newer of the two old systems; "the older system" is the other. "The Numbers
brief" is `NUMBERS_BRIEF.md`, ruled on 2026-12-10. The Document candidate (draft 5), door (draft 3), shape
work (draft 3), script host ("host"), package and text seam ("seam") briefs are not ruled. The last
three are being revised beside this one, so each is cited by its subject as well as by the number
the cross-read found; a statement of another brief always carries that brief's name, and a bare
label is this brief's own. Section 2 says where this brief meets each. A number of the cross-read's
is written "cross-read C9"; a bare C5 is the guide's. "The blind read" is the read of draft 1 named
above.

**Words.** These are not in guide section 2 and would go there first (H10). Each is defined where it
is first used: write, earlier values and new values, own values, list and run (decision 1); open
burst (decision 4); fingerprint and seal form (decisions 6 and 7); part, head, sound and doubtful
(decision 7; Fil 4); layout number (Fil 3); in force, worked from, meet and reach (decision 8; Und
5, Dmg 6); form number and upgrade snapshot (decision 9); finding, in turn, join, break, passed,
fit, unsound run, the word, set-aside mark and repair snapshot (decision 10); roll (decision 12);
given (decision 14); full copy (Cop 1). Thing, identity, kind of thing, change, item and stored
state are the Document brief's words, proposed there.

Seven words carry more than one sense, and each use says which (the blind read, 1.22; cross-read
C40).

- *Mark:* here always a **set-aside mark**, and "a mark" alone means that. A format mark is
  Document's, and Numbers' mark is called "Numbers' mark".
- *Name:* Rec 2 names a thing, one list of a thing, or a whole-document dependency. The
  others are said in full there, unless the sentence is already about one of them: an actor's name,
  the name of a state (Rec 10), and a fixed name, which is a refusal's or a finding's.
- *Kind:* of part, of record, of actor or of thing. Section 4 says which, unless the sentence is
  already about one of them.
- *Place:* in a list, counted in items from 0; in the file, counted in bytes from 0. Each use says
  which, or stands beside a list or a file.
- *Run:* a run of a list is some items that follow one another in it; an unsound run is bytes of the
  file.
- *Identity:* of a thing, of an actor on the roll, or of a project, which is 32 bytes. Each use says
  which, unless the sentence is already about one of them.
- *Finding:* here always something Record found wrong in a save file. What Document's check names is
  "a broken state".

## 1. Decisions for the owner

Every item is **proposed**, but for what decisions 6, 25 and 26 mark **ruled 2026-12-10**. Each
gives the recommended answer, the reason, the cost and the other choice with its cost, so that no
other file is needed to rule. Where a decision has parts he may rule apart, they are lettered, and
the sheet has a line for each. Five open rulings hold up step 3 (section 24 of the guide), and each
has its decision here: open 3 (decisions 3, 4, 5 and 8), open 5 (decision 9), open 6 (decision 16),
open 11 (decision 15) and open 14 (decision 17). Open 4 and open 10 hold up steps 17 and 18;
decision 18 asks only whether step 3 leaves room for them. Decisions 2, 5, 10 and 18 differ from the
lead's recommendation in the gaps file, and each says so. The table after decision 26 says what a
yes would fix from the first release on.

1. **What a record holds: the values written, or an instruction to be worked again? (R2, T6, G4.)**
   **Ruled with Document 38 on 2026-12-11.** A change record holds **writes**. A write names one thing, or one **run** of one
   **list** a thing holds (a paragraph's items, a page's order of objects), and gives its **earlier
   values** and its **new values**. No record holds an instruction that must be worked again to
   learn what changed. Reason: T6 already says a change "stores the earlier values in its own
   record. Undo puts them back." Building a document from its records then uses no rule of
   Document's for a change: each write is put in place and checked against what it says was there.
   The old engine saved instructions and rebuilt by working each again; it needed a refusal for an
   edit that "could not be reproduced", and the older system's check gave things new identities on
   the way and disagreed with the opening (L61, L71; P8-583). With values, another program can read
   the present state from the published description alone (E1), and R8's worry, old records replayed
   by new code, goes away (decision 9). Document supplies these values under decision 38.
   Cost: Document must hand back the
   writes of every change in a fixed order and spell every thing one way (section 2); a record made
   by another program is not passed through Document's rules for a change, so opening must check
   that it fits and leaves nothing broken (decision 20); and a value that changes is in the file
   more than once, in the latest snapshot and as the earlier and the new value of each write since,
   so E1's "each fact that can be edited is held in one place" is read as one place in the
   document's state (decision 24). Other choice: a record holds a change and its reverse, each an
   instruction. Cost: opening works every instruction again by whatever rules the program then has,
   and an upgrade must find an answer for the records that follow the latest snapshot.
2. **A grouped edit is one record, and so is a burst (gap 4; R5, R7).** Recommended: one record
   holds one change, or all the changes of one grouped edit, or one burst, and is whole or absent.
   **This differs from the lead**, who recommends several records under one group mark. Reason: no
   group can be left open on the disk. Three old faults were exactly that: an undo inside an open
   group wrote the journal out of order and the save never opened again (P8-136); a crash inside a
   restore of several records reopened as its first part (P8-754); and merged typing was not saved,
   so a reopened document undid in finer steps than the live one (L69). A large import was once half
   written by a crash (L186). Section 2's "Record: one saved change" would read "one saved change,
   or the changes of one grouped edit or one burst". Cost: a grouped edit is held in memory until it
   is complete and a crash before then loses all of it; it is limited by the size of one record
   (decision 23); and R4's refusal names the whole grouped edit, not one change in it. Other choice:
   the lead's. Cost: a rule for a group a crash left open, and for an undo that arrives while one is
   open.
3. **When a record reaches the disk (open 3 in part; gap 11).** Recommended: at once. Each record is
   added at the end of the save file, and the disk is made to finish writing before the record is
   accepted and before the next is taken. The save file only grows: no byte that a finished write
   put there is ever written over or removed (Gen 6). The author's Save then does one thing: it
   closes the open burst. On a disk that honours a completed finish, a crash during normal append
   can lose the open burst. Separate damage, loss of a suffix and an uncertain finish are reported
   under Wri 6 and Dmg 7. The older system's second file was
   where its reopening faults lay (P8-757, P8-763, P8-771); the old engine kept every edit in memory
   until Save, so a crash lost all of it, and no test said so (L73). Adding at the end also never
   rewrites the pictures. Cost: one finished write for each record, its time measured at the build
   (P5); there is no closing "without saving", so taking work back is undo; with the disk full
   nothing can be added, and Undo also needs a record. Wri 6 reopens the journal and reports the
   recovered state and its fidelity before retrying or copying a
   pending burst. Publication uses a fresh exclusively created temporary file on each attempt.
   Other choice: keep records in memory and write the whole file afresh at each Save. Cost: a crash
   loses everything since the last Save unless a second file guards it, and each Save writes every
   picture again.

   **Recovery after a failed finish (3 and 12b), ruled 2026-12-11.** Use ordinary journal
   opening to establish the saved state before taking another write. If the storage error is
   still present, keep the last checked state available for inspection. On a readable file,
   Opn 5–7 establish the joined history and document. An actor entry alone leaves the actor
   registered and the document as before. Replay applies saved writes once. It never runs
   the caller's command or plug-in again. A caller still holding an edit can compare its
   expected seal at its original position under the lock. Door Sta 2 rejects an original
   request against a state that has advanced. Leave an unsaved in-memory burst visible to
   its author while it is available. A fresh process can report what the journal contains.
   Warn the author whenever Record reconstructs the document after a known failure or
   cannot verify its fidelity. Wri 6 gives the contents of that warning.
4. **Bursts (open 3).** Recommended, in three parts he may rule apart.
   - (a) *What closes one:* the caller's word (the author paused, moved the caret, pressed Save or
     closed the project); another typing change arriving when the burst already holds 100; anything
     else that adds a record or copies the file (a change, an undo or redo, an actor, a copy); or
     another actor typing. Record reads no clock, so the pause is the window's to time: 1 second is
     proposed, to be fixed by trial at step 10. Other choice: another count, or a count of bytes.
     The older system closed a burst at 24 accepted changes or 2 seconds idle, the only old numbers
     there are, both set in its code (L72).
   - (b) *What a crash loses.* With earlier finished bytes intact, at most the open burst, up to
     100 typing changes. During its append the burst may already have reached the file. Loss of a
     completed suffix cannot be detected from the remaining prefix. Other choice: also write the
     open burst into the save as it grows, in a part of
     its own, and bring it back on reopening. Cost: a second way for typing to reach a document,
     which is where the older system lost typing or joined it to saved work (P8-702, P8-771).
   - (c) *How much one undo takes back:* one change record, which is one burst, one grouped edit or
     one single change. Other choice: less than a burst, such as one word. Cost: a burst saved as
     several records, or an undo of part of a record, and a reopened document that undoes in other
     steps than the live one, the old fault of L69.

   Cost of all three: (b) and (c) are tied, so a larger burst means both a larger loss and a coarser
   undo. The count is his to choose.
5. **Snapshots (gap 3; R5; open 3).** Recommended, in three parts.
   - (a) *One meaning.* A snapshot is always the whole state, and R5's "with snapshots between" is
     read as: taken between bursts, never inside one, and not after each. **This differs from the
     lead**, who recommends a second, smaller thing called a checkpoint. None is needed: every
     record carries its own earlier values, so neither undo nor opening needs the text restated.
     Other choice: the lead's checkpoint. Cost: a second kind of saved state, with its own rule for
     when it is read.
   - (b) *When one is taken.* A snapshot is a record in the chain, taken: as record 2 of every save
     file; when it is due by size; at an upgrade (decision 9); at a repair (decision 10); and in a
     clean copy (decision 11). Other choice: at upgrades only. Cost: opening puts in every record
     since, and one damaged record anywhere costs all the work after it.
   - (c) *The two numbers.* One is due when the records added since the latest snapshot come to at
     least twice that snapshot's size and at least 65,536 bytes. **The second number differs from
     draft 1,** which had 1,048,576. Reason for the change: a damaged record costs the work after it
     unless a later snapshot stands, and with 1,048,576 an ordinary document of a few pages has one
     snapshot, record 2, for most of its life (the blind read, 3.1). With 65,536 only the last
     stretch of a file lies behind no snapshot. Other choices: 1,048,576, as the older system's
     4,194,304 was of that order (L74); or no second number. Cost of the first: as just said. Cost
     of the second: a document takes a snapshot every few records for as long as it stays small.

   A snapshot gives opening a later verified state. The threshold schedules an attempt. A large
   record or a failed snapshot can leave a longer stretch to replay. It does not bound what
   opening reads: every record is read and its seal checked (decision 6). The older system took a
   snapshot every 100 changes or 4,194,304 bytes and kept three (L74). Cost: every snapshot stays in
   the file until a clean copy. By the rule, the due snapshots before the latest come to at most
   half the bytes of the other records; the latest is extra. Both numbers are choices, to be set
   again from measurement (P5).
6. **Seals (gap 1; a new rule). Ruled 2026-12-10, in part** (the briefs' sheet, question 3): Record
   owns the fingerprint operation and the exact bytes it covers, and the code behind it is Verity's
   own SHA-256; no outside code is added for it. It owes the cases of Sea 4 and Sea 10. *Still
   proposed,* for section 8: "R13. Every record is sealed. Its seal is the fingerprint of its seal
   form, the one fixed spelling of its values, which holds the seal of the record before. Seals are
   checked whenever a save file is opened. A seal that fails never refuses the file while a state
   can still be built from it (R9)." A **fingerprint** is the SHA-256 of some bytes, 256 bits,
   written in full. Reason: the old engine sealed a spelling of values, chained, at 256 bits (L76).
   SHA-256 is in every language's own library, so another program can check a seal and make one (E1,
   X15), and it is small enough to own. A seal takes in nothing of the program but the form number:
   the older system's approvals took in the program's own source commit, so every new build made
   every approval stale though nothing in the document had changed (L78, as corrected). What a seal
   does not do: with no key, anyone who can run the published rule can alter a record and seal it
   and every later one again (L76). A seal shows damage and careless alteration; only signing (V8,
   step 18) shows who. Cost: a piece of code to own and prove, against the standard's published
   cases and those of Sea 4; and its speed on a long journal is not known until the build measures
   it (P5). Not taken: the old engine's function, or an outside SHA-256.
7. **The written form (E1; L63).** For native alpha saves, the seal form is also what is written
   ([alpha ruling](RECORD_RULING_SHEET.md#native-alpha-saves)). A save file
   is a row of **parts**. Each part is a **head**, a body and the fingerprint of the body; a
   record's part holds its seal form, and that fingerprint is its seal. The spelling is binary: a
   tag, then the value (Sea 1). A reader that meets a value spelled any other way treats the part as
   not **sound**. Reason: one value with two spellings was an old trap three times over: an angle
   written at two widths, a length written as a double in points by early versions, and a group's
   number written in two ways, so that a record judged to fit a limit of 271 bytes was written at
   272 and refused after the change had been made (L63). With one spelling, "sealed over its values"
   and "sealed over those bytes" are the same thing, and a later program can check the seal of a
   record it can no longer read (decision 9). No item spells a double, so none can be saved (G1).
   Cost: a save cannot be read in a text editor; the command-line tool (step 4) prints one. Other
   choice: a text form for the file, with the seal taken over a separate spelling. Cost: two
   spellings to keep in step, and whole numbers above 2^53 misread by tools that take every number
   as a double.
8. **Undo and redo (R3, R4; open 3).** **Asset and page Undo scope ruled 2026-12-11.**
   The whole-document command journal supplies one authoritative linear order. Derive an
   asset's history from the commands that affect that asset, and a page's history from the
   commands that affect that page. Hash the affected asset or page with the command using
   BLAKE3. The journal position supplies the chronology. Selecting an asset and pressing
   Undo takes its latest still-in-force command. Page Undo does the same in page order of
   edits, across the assets on that page. Repeated Undo walks the chosen history backwards.
   Both views refer to the same command wherever it appears. Record its inverse once in the
   document journal and derive its new standing in every affected view. An edit to a circle
   after a scale bar move on the same page heads the page history. The move still heads the
   bar's history. The proposals below about arbitrary targets and dependencies are separate
   from the ruled choice of target for these two Undo actions.
   - (a) *A target, by number.* An undo names its target, a change record **in force** (not undone,
     or redone since); it never means "the last n". A redo names a change record that is not in
     force. Each is a new record that holds its own writes. Other choice: only the latest change
     record in force may be undone. Cost: R4's undo out of turn is given up; parts (b) to (f) then
     shrink to almost nothing.
   - (b) *When an undo is refused.* For R4's two causes: a later change record in force wrote the
     same thing, or names it as **worked from**; the refusal names the latest such record. And for
     three more, which R4 as worded leaves out: what the undo would put back does not fit, because a
     thing is not as the target left it; the document would be left broken, such as a pointer to a
     thing the undo removes; or a later Undo would be (part e). Other choice: R4's two causes alone.
     Cost: an undo is taken that leaves a pointer to nothing, and the next opening finds the
     document broken.
   - (c) *"The same thing" for text.* At step 3 it is a thing's own values, or one whole list of it:
     two runs of typing in one paragraph count as the same thing. Other choice: judge by runs now.
     Cost: a rule for carrying every place through every later change, undone and redone. Cost of
     the recommended: an earlier run of typing cannot be taken back alone once a later record in
     force typed in the same paragraph, nor the adding of an object once a later record in force
     added another to the same page. The saved form already names the run, so a finer rule later
     changes nothing saved.
   - (d) *Worked from.* For docket and asset queries, the plugin reads the links supplied by
     Verity. During recovery, use the links and inputs for the revision being checked. Whether
     a page is hot, warm or cold changes the work to fetch it, not the scope of a stored result.
     Record the inputs of a stored decision, including a branch taken because a
     lookup was empty. A specific thing or list is enough when it covers the entire answer. Use
     `whole_document` when an aggregate or absence can depend on changes anywhere. Merely browsing
     a list adds nothing. A host may conservatively carry every dependency a run reads when that
     run stores a change. Record accepts the supplied evidence and checks its spelling (Add 5).
     Cost: that run can block an earlier Undo even for a read it only logged. Dropping aggregate
     reads instead would let an Undo leave a saved page count or warning stale.
     **Owner direction, 2026-12-11.** The recorded result of a plugin transform survives
     uninstall. On the original verified history, replay the saved Verity writes with their
     assets, using the native content or saved rendition. Reopening runs no plugin (C8, O4).
     When an earlier edit changes, try the recovery in the background. Check the inputs on
     which the result depended as well as the output and the resulting document. If the
     original basis still holds, the saved result can be carried forward exactly. If the basis
     changed or remains unknown, pause and show the author the last verified result, the
     changed or missing input, and the available witness evidence. The author can keep a
     valid result as a fresh correction. A separately reproducible answer for changed inputs
     can be offered at that pause. The choice of how broadly to record dependencies in 8d
     remains open.
   - (e) *The plain Undo key is never stuck.* The latest change record in force can always be
     undone. To keep that true, an undo or redo out of turn is taken only if, after it, each later
     change record in force could still be undone in turn, latest first, without a misfit and
     without a broken document. Record tries exactly that, on a copy, before it accepts. Reason:
     draft 1 claimed this without the check, and the blind read walked a case that broke it (its
     4.1): a thing is made; a second change points to it; a third points away again; the making is
     undone out of turn, which breaks nothing then; and now the plain Undo of the third change would
     point at a thing that is gone, so Undo is refused until the author finds and redoes the making.
     Cost: an undo k records back costs k trial undos, each with a check of the document, so a far
     one may be slow; its time is measured at the build (P5), and a limit on how far back one may
     reach can be ruled then. Other choices: part (a)'s other choice, which needs no check; or no
     check, as draft 1. Cost of the last: the plain Undo key can be refused, and stays refused until
     the author finds the record to redo.
   - (f) *A redo goes back only into the surroundings it left.* A redo is refused while any other
     change record meets the target under Und 5 in either direction and stands otherwise than when
     the target was undone. A change made since then counted as out of force at that time. Name the
     latest such record. Draft 1 looked only at later records. The
     blind read walked a case (its 4.2): "abc" is typed into a paragraph, then "X" inside it; both
     are undone, the later first; the later is then redone alone, and "X" lands among letters it was
     never typed between. Cost: after an undo out of turn, the redos must be asked in an order that
     puts the surroundings back first; the refusal says which record that is. Other choice: draft
     1's rule. Cost: a redo out of turn can build a document that never existed.

   Reason for the whole: with these parts an undo or a redo puts back exactly what was there and
   changes nothing else. The older system counted undo items and then walked back that many, and a
   change made meanwhile was undone with them (P8-351). R4 would be reworded to carry parts (b), (e)
   and (f) (decision 24).
9. **Upgrades (open 5; gap 2; R8).** Recommended: accept R8 in a changed form, in five parts. R8 as
   it stands says a snapshot is taken "at each upgrade of the program" and that "new code never has
   to replay old records"; parts (b) and (c) change both, and decision 24 gives the new words.
   - (a) *Form numbers.* Every record states its **form number**; step 3 writes form 1. The form
     changes when what is saved changes: a new field, a new kind of thing, a wider limit. Other
     choice: no form number. Cost: a later program cannot tell what it is reading.
   - (b) *What a later program reads.* Snapshots of its own form and of every earlier form since the
     first release; other records of its own form; and records of an earlier form forward and once,
     from whichever of that form's snapshots the opening starts at (decision 10), to build the
     state. Under decision 1 that costs little more, because a write is spelled as a snapshot's
     things are. New code never undoes, redoes or judges an old record.
   - (c) *The upgrade snapshot.* Before a later program first adds a record to such a project it
     adds an **upgrade snapshot** in its own form. Undo and redo do not reach behind it, and say so.
     This answers who takes the snapshot and what becomes of the records an older program left after
     its last one: the newer program takes it, at its first write, and those records are read
     forward.
   - (d) *Old records stay.* The earlier records stay in the file and are still checked, as bytes;
     nothing is dropped.
   - (e) *A newer form.* A program that meets a form newer than its own, or a layout of parts newer
     than its own, refuses to open, by name, and changes nothing. Other choice: open as much of a
     newer file as can be read. Cost: a program adds records to a file whose rules it does not know.

   Reason: the older system read 75 versions of its saved state, kept 78 saved files to prove it,
   and refused two versions for ever (L81). Cost: every later program carries a reader for the
   things of every earlier form; undo is lost across each upgrade, and a form may change at any
   release that changes what Document stores, so that may be often; a program one form behind cannot
   open the file at all; from form 2 on, one saved file of each form is kept as a fixture. Other
   choices: drop the old records at an upgrade, which sheds history without the author's word; or
   every form's records read and undone for ever, which gives R8 up. Step 3 builds parts (a) and (e)
   only: there is no second form yet, so (b), (c) and (d) are stated here to be ruled and are built
   by the step that first changes the form.
10. **A damaged file (R9; gaps 1 and 9).** Recommended, in eight parts. **This goes further than the
    lead**, whose rule opens "as far as the last good record": one flipped bit early in a long
    journal would then cost everything after it, even with the whole state readable in a later
    snapshot.
    **Author-guided replay after a correction, ruled 2026-12-11.** Check later saved edits
    in their original order. Carry an independent edit into the repair preview when its source
    record is verified, its earlier values fit, its dependencies are verified and still agree,
    and Document validates its result. Pause before the first edit whose basis changed or
    cannot be verified. Show what the edit would change and which input changed or is unknown.
    The author decides how to handle it before replay continues. Recheck the following edit
    against the state the author chose. **Saved Undo and Redo at this pause, ruled 2026-12-11.**
    When the saved effect passes the checks in Opn 11, show it alongside what the surviving
    placement witness confirms, where it disagrees, and what it cannot establish.
    The author may choose the effect as a fresh correction before replay continues.

    - (a) *Opening writes nothing.* Other choice: opening repairs what it finds, unasked. Cost: a
      file is changed by being looked at, and a file on a disk that cannot be written cannot be
      opened.
    - (b) *What is opened.* The state is built from the latest snapshot that can be read, with the
      records after it applied for as long as each **joins** the one before, is made by the rules,
      and **fits** the document. When a saved Undo or Redo reaches across a break and its target
      or standing cannot be proved, pause as ruled in Opn 11. Report which record was reached and where new Undo stops.
      Other choice: the lead's rule, as above.
    - (c) *Nothing unreadable is destroyed.* Opening and repair never cut a file or write over a
      byte of it. When the author goes on, Record adds one **set-aside mark** that vouches for each
      **unsound run** of bytes and each **break**, and then, where records after the opened state
      could not be used, a **repair snapshot** holding that state. After a complete repair the
      next opening reports the findings already acknowledged. An interrupted repair continues only
      if its bytes match the intended repair in the mark (Dmg 8). Other choice: cut the file back,
      as the older system cut a torn end (L80). Cost: bytes that a later and better reader might have
      used are gone.
    - (d) *One word.* Give the author the last recovered record and unreadable byte range,
      including at end of file. Require a word before continuing. A torn write and damage to an
      accepted record can leave identical bytes. Once a complete mark is durable its consent also
      covers an exact prefix of the repair it describes. Other choice: continue automatically at
      EOF, accepting possible undisclosed loss. A complete suffix can disappear without a finding.

      **Provisional ruling, 2026-12-11. Technical debt for hands-on review.** Open the verified
      page for inspection. Flag the affected object when known and offer **Review recovery**
      immediately. Ask for a choice when the author selects review or first tries to edit.
      Show the verified position, any checked command, and what the layout witness observed.
      Describe save status only as far as the surviving evidence permits. A missing receipt
      alone does not interrupt editing of a verified journal.

      For the scale bar, offer **Keep 20 mm**, **Use the command’s 35 mm**, and **Set a position…**.
      Make a witnessed 30 mm available in the last option. Preview each choice, leave conflicting
      options unselected, and let the author keep inspecting. Bind consent to this damage and
      correction under Dmg 1. Resume replay from the chosen state and pause at the next edit
      whose basis cannot be verified.

      Revisit the timing and wording after the owner opens a damaged scale bar and first drags
      an unrelated circle. The editor holds the gesture through review and applies it once if
      its basis still verifies. Check whether the interruption feels justified and whether
      the author can finish that move without dragging twice.
    - (e) *Every **finding** has its own fixed name.* Other choice: one name for damage of every
      kind, as the old engine had (L77). Each name describes observed damage without attributing its cause.
    - (f) *A damaged snapshot that Record made by itself is made again.* A snapshot taken because it
      was due holds nothing that the records before it do not give. Where one is damaged, Record
      builds the state from the snapshot before, spells the due snapshot afresh, and takes the
      damage as **passed** if the next record's seal proves the remade one is the very record that
      was lost. Nothing after it is then lost. Other choice: no passing. Cost: one bit in the latest
      snapshot, the largest record in most files, costs every record after it (the blind read, 3.4).
    - (g) *A last resort.* When no sound snapshot can be read, Record tries a snapshot whose seal
      fails: if its bytes can still be spelled and its state is not broken, it is opened, with a
      finding that says the document may differ from what was saved, and the one question. Other
      choice: refuse the file. Cost: a small document, which has one snapshot for its first 65,536
      bytes of records, is lost whole to one flipped bit in it, which R9 as ruled does not allow.
      Cost of the recommended: a document may open with one value wrong and no way to say which.
    - (h) *What R9 cannot promise.* Three files are refused whole, by name, and left untouched: one
      that holds no record at all; one of a newer form or layout (decision 9e); and one in which no
      snapshot can be spelled. From such bytes no state can be built. R9's "never stranded" would be
      reworded to say so (decision 24). Other choice: none is known; this part only states a limit.

    Reason: the old engine refused the whole file for any fault, many causes under one sentence
    (L77, L82); the older system fell back to an earlier state in silence and asked again about work
    already accepted (L75; P8-763). Cost: a reader that searches forward past an unsound run, and
    more cases to prove (section 7); undo does not reach behind a repair or a break. Other choice
    for the whole: the lead's.
**Document 9a, ruled 2026-12-11.** A retained page-format original is project content,
including while hidden. Preserve its exact input bytes and the working definition's reference
to it across save and reopen. Store changes to working definitions and page membership by the
ordinary saved-write rules. Replaying those writes restores the authored format. The reference
supplies the original for comparison. A clean copy that keeps the reference also keeps its
asset bytes under decision 11.

11. **The clean copy (R12; gap 6).** Recommended: a clean copy is a new project with a new identity.
    Its file holds a header, record 1 naming the one actor who made it, record 2, a snapshot of the
    present state, and the bytes of each asset that state still holds. It holds nothing else: no
    earlier record or value, no other actor, nothing given to a script or plugin, no time but the
    copy's own, no part Verity does not understand, no plugin's journal, no set-aside bytes, no
    bytes of an asset the document no longer holds. Extension data stays wherever the thing that
    carries it is still there, as it is part of the state. It keeps every identity and the counter,
    so a pointer into the copy means what it meant. It names nothing of the project it came from, so
    a trace from an earlier PDF (E4) leads to the original and not to the copy. It is written under
    a new name only. A test searches its bytes for something deleted. Reason: the older system's
    copy took every asset it had stored, used or not, and no test searched it (L84). Cost: the
    counter shows how many things were ever made; nobody can prove from the copy what it was copied
    from; and what a script or plugin was given is gone, so C8's "its inputs and results are
    recorded" holds for the original only: the copy keeps the results, which are state, and
    reopening runs nothing in either file. Other choices: carry the original's identity and last
    seal, which proves where it came from and ties the copy to the file that holds the history; or
    renumber every identity, which hides the count and breaks every pointer held outside.
12. **Actors (R2; gap 7).** Recommended, in two parts.
    - (a) *The roll.* The save keeps a **roll** of actors. An entry has an identity, a kind of actor
      and a name the person chose. A record holds the actor's identity, never the name. There are
      seven kinds of actor. Six are on the roll, numbered 1 to 6: a person, a script, a plugin, an
      AI, another program and an importer. The seventh is Verity itself, which is actor 0, is never
      on the roll and has no number among the kinds of actor. No machine name, account or address is
      saved. Until signing (V8), an actor is a claim, not a proof. Reason: neither old system saved
      who made a change; an importer's records looked like the author's hand (L62, L64). Cost: the
      guide's word list names five kinds of actor and would gain two (decision 24); a rename is a
      record, so an old name stays in the history until a clean copy; and the list is closed, so a
      new kind of maker needs a new form. Other choice: the name in every record. Cost: a rename
      cannot be told from a new person, and a clean copy must rewrite records to shed names.
    - (b) *An actor not on the roll yet is entered by its first change, and only if that change is
      kept* (cross-read C21; the same question, and the same answer, as the door brief's decision
      9(e)). An adding may name its actor by a kind and a name. Record judges the entry and the
      change together and, if the change is kept, writes both in one write: a roll record and,
      straight after it, the change record (Rol 6). So a trial, a run that fails and one that
      changes nothing leave no trace. It is built at step 5, with its first user. Cost: a script's
      first run adds two records, of which Undo takes back the second; and a crash inside that write
      can leave the entry alone, which alters nothing in the document. Other choices: one change
      record that also holds the entry; cost: a field in every change record for what happens once.
      Or an entry made before the first run; cost: it stands after a trial and after a run that
      failed.
13. **The time.** Recommended: a record carries the time its caller hands in, in whole seconds from
    the start of 1970, universal time, or none. Record reads no clock. A record that Record adds by
    itself, such as a due snapshot, carries none. The time orders nothing and decides nothing.
    Reason: a diary for reading needs a date, and neither old system saved one (L62). Cost: a save
    file shows when its author worked; a clean copy sheds that. Other choice: no time. Cost: adding
    it later needs a new form.
14. **What a maker was given, and what a rounding lost (O2, C8, T5).** Recommended, in three parts.
    - (a) *A place for it.* A record may carry up to 64 labelled items of bytes, **given** by its
      caller: what a script, a plugin or an importer was handed. They are saved and sealed, and
      Record never looks into them (F6). Its results are the record's writes. Reopening runs
      nothing. A clean copy drops them; what a package needs to carry on lives as extension data on
      the thing (O6), which is state. Reason: the old engine kept an import's evidence beside its
      journal, sealed, and reused it on opening without importing again (L64). But it read that
      evidence, and an unknown field inside it was read past with no word and was gone after the
      next save (L83, as corrected). Bytes that are never read cannot lose a field that way. No old
      maker kept all four of its source's fingerprint, its options, the row it worked on and its own
      version with the document. The fullest account, of a run that merged rows into pages, lay in a
      file beside the document under no seal, while the journal showed the same run as changes with
      no mark; and the older importers kept nothing, not even their list of losses (L184, L185).
      Here the record is the run: its actor names the maker, its writes are the results, and what it
      was given is sealed with them. Cost: bytes Verity itself never reads ride in the file until a
      clean copy, up to the size of a record. Other choice: no such field. Cost: a script's own
      inputs, such as C5's list of figures, have no place. What a script puts there is step 5's
      brief; those four are the least it should ask.
    - (b) *Handed back to be shown, and never used to decide* (cross-read C11). A caller that asks
      gets a record's given items back, byte for byte (Lst 4), so a reader can list what a run was
      given (the host brief's Rcd 6) and a preview can say which version of a package wrote a thing
      (the package brief's decision 9c). Nothing given is read to build, to refuse or to choose.
      Other choice: never handed back. Cost: those two promises go.
    - (c) *What a baking, or any other rounding, lost is not kept in a record* (cross-read C19). The
      answer to the request that baked lists each loss, and that is T5's "is reported". The record
      keeps what T6 asks, the earlier values and the new. Reason: a saved cause would make each
      cause added to Numbers a new form (decision 9), and steps 2 to 9 ask for seven. Cost: nobody
      can list an old baking's losses without working the baking again, and a later program may work
      it otherwise. A caller that wants its report kept may hand it in as a given item. Other
      choice: a field for losses. Cost: as just said.
15. **Live values (open 11).** Open ruling 11 asks whether a live value changing makes a record.
    Three choices: (a) every change of a reading is a record; (b) a reading becomes a value only
    when it is taken into the document, by a record like any other, and nothing else is saved; (c)
    reword C1, which is ruled. Recommended: (b). C1 and O2 stand as ruled, and open 11 closes.
    Whether a plugin may take readings on the author's standing word, how often, and whether the
    Undo key steps over such records are step 18's. None changes what step 3 saves, since every
    record names its actor. Neither old system had a value fed from outside (L64). The nearest
    thing, a file of rows, was replaced whole at each loading, and only the merging run's own
    account kept what it had read (L184). Cost: a document does not update by itself. Cost of (a):
    the journal grows with the feed. Cost of (c): a ruled rule is reopened.
16. **The engine's lines (open 6; gap 10).** Recommended, in three parts.
    - (a) *Lines are not saved as records* and are never read to build the document. They are
      rebuildable answers. Other choice: save them as records. Cost: Document must hold lines as
      things, and every change of engine becomes a change of form.
    - (b) *A kept placing is only ever compared.* A later step may keep a placing to compare after a
      reopening, in a part of a kind of its own that names the seal it was made from. It is compared
      and reported, never loaded, and nothing is printed from it (V4's rule). Step 3 defines no such
      part; it keeps any part it does not understand (Ast 4). Other choice: load it when it differs,
      as the old engine did. Cost: the trap set out below.
    - (c) *The author's choice is an ordinary change.* If the author chooses to keep a placing that
      the engine would now set otherwise, the breaks become breaks fixed in advance in the seam's
      question (S1, I13), which Document holds and steps 8 and 11 define. Fixed breaks keep where
      each line ends, not where each letter stands (the seam brief's decision 17, on open 6), so
      this keeps less than the old engine's kept placing did. Other choice: no way to keep one.
      Cost: after a change of engine or of fonts a document sets otherwise with no remedy.

    S4 and the "Text" row of the table in section 6 should carry "(open 6)" until he rules. Reason:
    the old engine did what open 6 asks about, by a side road, and the cards as corrected on
    2026-12-10 say how. It kept each settled page in a file beside the save, which named the
    journal's last seal but was no record in it. On opening, where text set through Typst differed
    from the fresh setting and every drawn shape had been saved, it rebuilt the saved placing and
    showed that first, and refused edits and saving until the author chose. If he kept it, it went
    into the journal, and that text was built from it for as long as its words, format marks and
    frames stayed the same. The command that writes a PDF from a save, which has no window, used a
    differing saved placing at once and asked nothing. For text set by the simple placer a
    difference was only reported (L66 and L83, as corrected; L157). The trap: an answer kept only to
    compare came to decide what was shown and what was printed, without being a record, and one tool
    took that decision unseen. The old engine kept no other placing on disk; its other kept answers
    lived in memory for one opening (L147, L157). The older system refused two versions of its own
    save for ever, because they held a measured line height that only the engine which measured it
    could explain (L81). Cost of the whole: after a change of engine or of fonts a document may set
    otherwise until its breaks are fixed, and a PDF made from a save with no window sets afresh.
    This holds up steps 3, 8 and 11.
17. **Files saved by the old system (open 14; R11).** Recommended: accept R11. Record builds no
    reader for either old system's saves. Reason: decision 9 already asks every later program to
    read every earlier form of the rebuilt save; the older system alone had 75 forms of its own to
    read (L81), and the old engine's saves hold instructions of 27 kinds to be worked again (L61),
    which decision 1 gives up. Cost: a document made in an old system, if one is ever wanted, comes
    in through an importer or is made again. No such file exists outside tests. Other choice: build
    a reader for one old system or both. Cost: its forms and its instructions are carried by every
    later program, and its rules for working an instruction again must be built a second time, from
    lesson cards alone.
18. **What step 3 fixes for later steps (gap 5; open 4; open 10).** Recommended, in two parts.
    - (a) *The save's form is published at the first release to a user.* Until then a change to it
      needs only the owner's word, and no reader is kept for the form before. Other choice:
      published at step 3. Cost: from step 3 on, every change to the form needs a ruling on
      compatibility and a kept reader, while the form is still being proved by its first builds.
    - (b) *Nothing is saved for later:* no mark of which copy made a record, no place in a copy's
      order, no room for a signature, no kind of part for a later step. **This differs from the
      lead**, who would carry the copy and its place from step 3. Other choice: the lead's. Cost:
      fields nothing reads, proved by nothing, in every record from the first release.

    Reason: the standard keeps out code for later (section 9); the form number and the upgrade
    snapshot let step 17 add fields without touching an earlier record; every record before step 17
    was made by the one copy there was; and a signature is a part of its own, beside the records.
    Cost of (b): if step 17 needs a fact about records made before it, the fact cannot be added to
    them; and every field added later is a new form, which by decision 9 costs each document an
    upgrade snapshot and its undo across it, and leaves every older program refusing the file. Steps
    17 and 18 would each cost that once.
19. **The lists worked out from the journal (gap 8).** Recommended, in two parts.
    **Figure placement witness, initial scope ruled 2026-12-11.** A completed layout may
    supply evidence for comparing repairs. Identify its project, journal state, evaluator,
    resources and coverage. Capture the figure's holder and placement basis, source and crop,
    typed local dimensions and transform, labelled corners, page bounds, material rounding
    and relevant line context. Keep the last good witness when layout is incomplete. This is
    placement evidence produced when layout is available. The two step 3 lists below are
    derived from the journal. **Trial cadence and retention approved 2026-12-11.** Request
    a complete capture about every five minutes of active editing and on explicit Save
    or successful print/export. Keep the latest three distinct complete captures and the
    last complete capture from each of the preceding seven active days, counting overlaps once.
    The hardware optimization pass covers background capture against the requested revision
    and rendering inputs. See Placement work decision 14 for the measurements. The saved
    encoding and longer-term publication history remain open.
    - (a) *Whose they are.* Record's row in section 9 gains "the lists worked out from the journal"
      and "the clean copy". Step 3 builds two answers: the list of change records, which is what a
      diary shows; and, for any thing, the records that wrote it. A page journal and an asset
      journal are the second answer, asked for a page's things or for an asset. Other choice: the
      door or the window builds them. Cost: a second reader of the journal outside Record.
    - (b) *Never saved.* Both are rebuilt at opening, kept in memory and never saved. If a later
      step saves one for speed, it is a part of a kind of its own naming the seal it was made from,
      compared and never read to build anything. Other choice: save them at step 3. Cost: a second
      copy that can disagree with the journal, and a rule for which wins.

    Reason: the old engine saved three such things beside its save: copies of its journal by page
    and by object, and a diary of each page as placed. The copies of the journal lost every
    disagreement and decided nothing. The diary did not: where it differed, its placing of text was
    shown first, entered the journal if the author kept it, and was printed by the PDF command with
    no question (L66, as corrected; decision 16). So one of the saved answers, named as no
    authority, became one. Cost: opening reads every record that undo can reach, to rebuild both.
20. **Records added by another program.** Three choices: (a) allowed, by the published rule, with no
    preview; (b) held for the author's preview; (c) not allowed. Recommended: (a). Verity cannot
    tell such a record from its own, since no key signs either (V8). So every record, whoever wrote
    it, must join, be made by the rules (Opn 11), fit and leave the document unbroken, and one that
    does is applied. The ways in that the author previews are the reader's view (V6) and the
    command-line tool. Cost: such a record skips Document's rules for a change, so the checks at
    opening are the only guard; and the guide's own rule for outside changes, V6, previews each one,
    so under (a) V5 and V6 would say that they cover the reader's view only (decision 24). Another
    program must not add to a file while Verity holds it open for change (decision 22). Cost of (b):
    it cannot be enforced without a key. Cost of (c): the published form makes it untrue. The door
    brief says the same from its side (its decision 13, an outside program's way in): the
    command-line tool is the one way in Verity offers, and such a record is a fact about a file.
21. **A rule for the save file, and who owns E1.** Recommended, in three parts.
    - (a) *A new rule for section 8:* "R14. The save file holds the project journal and the bytes of
      the assets the project uses, as a row of parts. A finished part is never written over or
      removed. The file may carry parts of other kinds that opening never depends on, and a part
      Verity does not understand is kept. A record is on the disk before the next is accepted."
      "Save" is the act; "save file" is the file. Other choice: a folder of files, as the older
      system had. Cost: a save that can be copied in part, and a rule for each file a crash can
      leave behind (L79, L80).
    - (b) *Step 3 owns E1.* In section 10: "3. Record, with the save file, its published description
      (E1) and the clean copy." The published description holds a table of every kind of thing and
      its fields; the planner writes that table from the ruled Document brief, and the owner sees it
      before the build (section 2). Other choice: the description is written at step 4, with the
      command-line tool. Cost: it is written by a part that did not fix the bytes.
    - (c) *A plugin's journal* (O3) is not in the save file at step 3, and the host brief leaves it
      out at step 5 too. A later brief that needs one there brings its own kind of part, and a clean
      copy never carries it. Other choice: settle it now. Cost: a kind of part defined before
      anything writes it.

    Reason: the old engine refused any part it did not understand, and where it did read past one,
    inside its kept import evidence, the next save dropped it in silence (L83, as corrected). Kept
    byte for byte, an unknown part cannot be lost that way. Cost: one file that only grows; and
    bytes Verity cannot account for travel in every full copy until a clean copy sheds them.
22. **One save file opened twice (L85).** Recommended: opening for change takes the operating
    system's own lock on the file. A second opening for change is refused by name; an opening for
    reading is not. Before each write Record also checks that the file is as long as Record left it,
    and refuses the write if not. The claim is never a file whose existence is the claim: that left
    saves refused until someone deleted a file by hand (P8-613, P8-653). Two copies of one file,
    each edited and then brought together, are step 17's (open 4): at step 3 both open, and nothing
    notices. Cost: a lock is only as good as the system's. On some systems and on some shared disks
    it only advises, and then a second writer is caught only by the check of length, which a writer
    that adds between the check and the write escapes. Other choices: the claim file, with the cost
    just given; or no guard. Cost of the last: two writers put parts into one file in turn, and it
    opens as one writer's work with the other's set aside.
23. **Limits that are choices.** Each is one named number in one place, and the tests hand in small
    ones (section 7). A refusal names the limit it met by the last column. Each is part of the form:
    a part past a limit is not sound, so widening one is a new form, with decision 9's cost.

    | Thing | Limit | Where the number comes from | Name |
    |---|---|---|---|
    | A record's number | 1 to 9,007,199,254,740,991 | N1's top, as identities | `record_number` |
    | A record's seal form | 1,073,741,824 bytes | Old: 8,388,608; 67,108,864 | `record_bytes` |
    | An asset's bytes | 0 to 1,099,511,627,776 | A choice | `asset_bytes` |
    | A burst | 100 typing changes | Decision 4 | None: it closes |
    | Items given in one record | 64 | A choice | `given_items` |
    | One item given | 0 to 16,777,216 bytes | A choice | `given_bytes` |
    | A label; an actor's name | 1 to 200 Unicode scalar values | The Document brief | `label` |
    | A time | 0 to 9,007,199,254,740,991 | N1's top (ruled) | `time` |
    | Lists and groups, one inside another | 16 deep | A choice (ruled, 23i) | None: not sound |

    Cost of each, in order. A project can take no record after its last number; a clean copy starts
    again at 1. A grouped edit, a burst or a snapshot larger than one record is refused; what that
    means for a snapshot is set out below. A picture or font above the limit cannot be stored. A
    burst's size ties loss to undo (decision 4). The items given count toward the record's limit, so
    64 full items never fit: 64 times 16,777,216 is the whole 1,073,741,824. A longer name is
    refused, never cut. A time before 1970 is refused. The roll has no limit of its own, but every
    snapshot holds the whole roll, so the record's limit bounds it. Other choice for each: another
    number.
    **23h. Capacity for ordinary Undo. Ruled 2026-12-11.** Keep the single-record snapshot and admit
    an edit, actor change or out-of-turn operation only if the resulting state and each state on its
    ordinary Undo path fit a timed snapshot with the resulting roll. Rec 8 gives the checks and
    Snp 5 gives the escape for an existing oversized state. A roll rename alone can otherwise make
    a previously fitting Undo leave an unrepairable state. Cost: more checks and sometimes a
    refused rename or edit near the limit. The alternative, a snapshot spanning bounded parts,
    changes the file format and the crash proof. Judge change-record bytes independently. Extension
    payload limits leave labels, other state, and repeated earlier and new values to be counted.
    **23i. How deep lists and groups may stand. Ruled 2026-12-12 ("Yes, rule it in").** In a
    seal form, lists and groups stand one inside another at most 16 deep, the outermost counted
    as the first. A part that goes deeper is not sound (Sea 2). The first build read no deeper,
    and the brief did not say so until the review of slice 1a found the number unstated. Every
    shape of form 1 lies within it. Cost: a later form that needs more is a new form. Other
    choice: another number.
24. **Guide wording that would follow.** The brief writer may not edit the guide. Each line below is
    ruled with the decision it names, and he may strike any line.
    - *Section 2, new terms:* those under "Words" above. *"Record"* as in decision 2. *"Actor":*
      "who made a record: a person, a script, a plugin, an AI, another program, an importer or
      Verity itself" (decision 12). *"Fingerprint",* with V3's "a seal of itself" becoming "a
      fingerprint of its own bytes" and G1's "sealed" becoming "sealed in records" (decision 6).
      *"Project journal":* "the single ordered list of every record. The document is what the latest
      snapshot and the records after it give; a repair snapshot marks where earlier records were set
      aside" (decision 10).
    - *G4,* which is ruled, gains: "An asset's bytes and the set-aside marks are kept beside the
      journal in the save file and cannot be rebuilt from it" (decisions 10 and 21).
    - *R4:* "An undo out of turn is refused when a later record in force wrote the same thing or
      stored a result worked out from it; when what it would put back no longer fits; or when it
      would leave the document, or a later undo, broken. A later record that merely looked at the
      thing does not block. A redo is refused while what its target touched or was worked from
      stands otherwise than when the target was undone. The refusal names the record in the way"
      (decision 8).
    - *R5* and *R8* as decisions 5 and 9 read them. R8: "A snapshot is taken when a program of a
      newer form first adds to a project. A project saved in an earlier form opens from a snapshot
      of that form and the records after it, read forward once; new code never undoes, redoes or
      judges an old record."
    - *R9,* which is ruled, gains: "A file from which no state at all can be built is refused by
      name and left untouched" (decision 10h).
    - *R13* and *R14* (decisions 6 and 21).
    - *Section 9:* Record's row (decision 19), with "the counter of identities" and "the
      fingerprint" (decisions 6 and 26). *Section 10:* step 3 (decision 21).
    - *E1:* "Each fact that can be edited has one place in the document's state" (decision 1).
    - *V5 and V6:* "These cover a change that comes by the reader's view. A record another program
      adds by the published rule is read as any record is" (decision 20).
    - *Section 20:* a proof for R9, as gap 9 asks, which section 7 here sets out.
    - *Section 24:* open 3, 5, 6, 11 and 14 as ruled.
25. **The form of a refusal (R10; gap 11). Ruled 2026-12-10, in part** (the briefs' sheet, questions
    5 and 6): a refusal carries the part, the fixed name, what is in the way, and one sentence made
    by the owning part; the owner writes the words. All but the sentence stay as fields a script can
    act on. A branch that no input can reach returns `working_fault` in every part, told apart by
    the part, so a caller tells a fault in Numbers from one in Record without reading a sentence.
    *Still proposed:* the names and sentences in 4.16, including the result for an uncertain
    write and the boundary for unverified history. Once published, changing one requires a
    compatibility ruling under standard section 9.
26. **The counter of identities. Ruled 2026-12-10** (the briefs' sheet, question 2): it is Record's,
    beside the project's own entry and never among that entry's values, and undoing or replacing
    those values never winds it back. Record owes the proof that no identity ever names two things
    (cross-read C9; Rec 11; section 7).
    - (a) *What opening checks. Proposed.* A change record that makes a thing under an identity the counter
      has already reached is one these rules could not have written (Opn 11). Other choice: no
      check. Cost: a record that another program adds (decision 20) can give one identity to two
      things unseen.
    - (b) **After detected damage. Ruled 2026-12-11.** Reserve every typed identity recoverable from a sound record,
      including an identity named only in an earlier value or a reference. Reserve actor identities
      independently. If lost history may have allocated a higher number, permit restoration of a
      known identity but require a new project identity for fresh allocations (Opn 14). This
      protects outside references across a detected loss. Other choice: allocate above the known
      maximum in the original and accept that an outside reference can acquire a new meaning.
      No rule in a single surviving file detects removal of a clean suffix without other evidence.

**What a yes fixes from the first release on (decision 18a).** Until the first release a change
needs only his word. After it, each of these is published, and a change is a new form or a ruling on
compatibility.

| Decision | What is fixed |
|---|---|
| 1 | Records hold values; the four shapes of a write; the normal form (Rec 5) |
| 2 | One record for a grouped edit and for a burst |
| 5 | The reasons for a snapshot and their numbers (Snp 2) |
| 6 | SHA-256; what a seal is taken over; record 1 tied to the header |
| 7 | Tags, widths, byte order, the head, the marker, the kinds of part |
| 9 | A record's first five fields; what a program does with a newer form |
| 10 | The set-aside mark's body (Dmg 2); the findings' fixed names |
| 11 | A clean copy keeps identities and the counter |
| 12 | The kinds of actor and their numbers; actor 0; entering an actor is a roll record |
| 13 | Whole seconds from 1970 |
| 14 | The shape of a given item; no record holds a loss |
| 21 | Kinds of part 1 to 4; a part of any other kind is kept |
| 23 | Each limit |
| 25 | Every refusal's and finding's fixed name (4.16); the part's name, `record` |
| 26 | The counter is a field of a snapshot, and in no write |

## 2. Where this brief leans on other briefs

**On the Numbers brief, which is ruled.** Every decision of the Numbers brief was ruled on
2026-12-10, and the rulings are in the guide's G1 and N1 to N8. Nothing here can still go the other
way on them. They bear on this brief in three ways.

- *Every number Numbers defines fits an item of Sea 1.* A length, a count of child steps, an angle,
  a skew, a decimal's digits and each half of a ratio fit a whole of 64 bits (N1, N4, N5, N7, N8).
  What a rounding lost, Numbers' mark and a cause are in no record (decision 14c), so a cause added
  to Numbers later changes nothing that is saved.
- *Top numbers.* A record's number and a time stop at N1's top, 9,007,199,254,740,991, so a tool
  that reads every number as a double reads each exactly.
- *The form of a refusal* is the one ruled for Numbers (decision 25; Gen 3, Gen 8).

**On the Document draft 5 candidate.** These nine needs are shared proposals except where an
existing ruling is named. Check them against both ruled briefs before fixing the form.

1. *One spelling of a stored document, as things.* Each thing has an identity, a kind of thing, its
   **own values** and any lists it holds. Equal documents are spelled alike. The project's own facts
   are one more thing, the project's own entry, with identity 0. The spelling says what an item of
   each list is. An ordered holder list contains identities. A paragraph item contains one Unicode
   scalar or pointer with its marks. A docket reading-order item contains the listed identity and
   the optional identity of the paragraph after which it is read. Use this in Sea 3 and Snp 1.
2. *The writes of each change done,* in the order made, in the four shapes of Rec 3; and the things
   the change read. A change with nothing to do hands back no write. Met by its Gen 2 and Gen 4.
   Used in Add 2 to Add 5.
3. *A way to put one write into a document, or its reverse,* that checks only that the write fits
   (Rec 4). Met by its Gen 5, whose refusal `does_not_fit` is the cause this brief reports under the
   same fixed name. Used in Opn 6, Und 2 and Und 4.
4. *One check that names every broken state in a whole document.* Document 39 was ruled on
   2026-12-11. Apply each write to a candidate after checking its earlier value. Publish the
   result only when the complete state passes. Return all findings in Document 4.13 order.
   That check walks the whole document, which is what decision 8e's cost rests on. Used in Opn 7,
   Und 2 and Und 3.
5. *The counter of identities is Record's* (**ruled 2026-12-10**; decision 26). It stands beside the
   project's own entry and is not among its own values, in a snapshot or in a write (Rec 1, Rec 11,
   Sea 3). Document is handed it with the document, takes each new identity from it, and hands it
   back raised; making a thing raises it to that identity if it is lower; no write lowers it; a
   refused change leaves it as it was. Met by its Gen 11, and by its Gen 12 and decision 39(a),
   which spell the counter by itself, beside entry 0. Its Gen 11 asks three things of Record: that
   snapshots hold the counter and later writes raise it (Rec 11); that a record which gives an old
   identity to a new thing is not taken (Opn 11); and the proof (section 7). Used in Rec 1, Rec 4,
   Rec 11 and Und 7.
6. *The table for E1,* which the planner writes from the ruled Document brief: every kind of thing,
   its own values and its lists in order, each with its number and its item from Sea 1, and which
   own values may be nothing. Used in decision 21. Until it exists, no seal of a snapshot can be
   worked, nor of a change that makes a thing.
   The table identifies every typed reference, including a docket reading-order item's listed thing
   and optional after-paragraph identity. Recover both in Opn 14. Rows 83–85 in the Document
   candidate use the existing four write shapes.
7. *What counts as read.* Record takes Document's Gen 4 and Gen 16 dependencies, or
   `whole_document` when a stored decision used an aggregate without a complete narrower set.
   A lookup used only for navigation records nothing. The door and host pass these names under Add 5.
8. *A document can be kept from before a change, cheaply,* so that Record can go back to it after a
   refusal and can try an undo on a copy. Met by its Gen 13. Used in Gen 1, Gen 10, Add 2, Add 4,
   Bur 1, Bur 4, Und 2 and Und 3.
9. *A list of every kind of change, with one example of each, that a test can walk* (cross-read N2).
   The undo test of section 6 walks it. Met by its Gen 15 and 4.16.

An asset's fingerprint is handed to Document (its Fig 1), and Record works it out (Ast 1; decision
6). Document stores nothing of what a baking lost, and nor does Record (decision 14c). Its decision
46, not ruled, keeps one thing to 16,777,216 bytes of extension data and a project to 536,870,912.
The proposal limits extension payload to half a record. Its labels, framing and earlier and new
values still count. Changing crops on 32 placements with 16 MiB each writes at least 1 GiB before
framing. Rec 8 measures the actual change and snapshot independently before committing either.

**On the door brief, draft 3, which is not ruled.** Its section 2 lists seventeen things it needs of
Record, the fourteen of its draft 2 among them. Each is answered here, by its number there:

| Its need | Answer |
|---|---|
| 1 to 4: make, open, lend the document, name the state | Snp 3; Opn 1, Opn 8; Gen 2; Rec 10 |
| 5 and 6: add, undo and redo, each also as a judgement | Add 1 to Add 6; Und 2 to Und 4; Gen 10 |
| 7 to 9: the list of changes; the roll; the word | Lst 1; Rol 2; Dmg 1 |
| 10 and 11: an asset's bytes in and out; both copies; closing | Ast 1, Ast 2; Cop 1, Cop 2; Opn 1 |
| 12 and 13: names, fields and sentences; the order of judging | Gen 3 and 4.16; Add 4 |
| 14: which refusals are about a file | Taken: marked *File* in 4.16 |
| 15: a name and a sentence for bytes that are missing | Taken: `asset_bytes_missing` (Ast 2) |
| 16, step 5: an actor not on the roll, entered with its change | Taken: Rol 6, built at step 5 |
| 16, step 5: the fingerprint of any bytes handed in | Taken: Sea 4, the same operation |
| 17, step 6: read and write a row of parts; open the save in one | Taken: Rop 1 to Rop 5 (4.17), built at step 6 |
| 17, step 6: who last wrote a thing or a list; a piece counts as own values | Taken: Lst 2 |

Where the two briefs meet:

- *The name of a state* (its Sta 1): Rec 10. Its third part is a count of the typing changes done
  since the project was opened. At step 4 nothing types, so it is 0 either way. No state lies
  "before the first record": a new project is written whole, with records 1 and 2.
- *Which part works a change that is kept* (its decision 27): it recommends what Add 2 has. Record
  holds the document (Gen 2) and puts each change to Document. It is one question for both briefs.
- *A grouped edit* (its Ged 5): one record and no group mark (decision 2). At a closing Record needs
  the members in order, the actor, the time, any names worked from and anything given (Add 1). If
  Record refuses the closing, nothing is kept (Add 4).
- *The actor* (its decision 9, Ses 3): the roll (4.9). This brief has six kinds of actor on the
  roll, and Verity itself; the guide has five. Record never matches an actor by the actor's name,
  since two may share one, so which entry on the roll a session takes is the door's to say. For any
  maker but a person, the door takes the first entry of that kind and name, and Record enters one
  only if it is handed none (Rol 6).
- *How the door reports a save* (its need 1 and Cli 16). Carry Wri 6's recovery warning,
  verified state, remaining uncertainty and storage error to the author.
- *When a record reaches the disk* (its Tri 6): decision 3. A request that is done is already on the
  disk, so the tool has no later saving step that can fail apart.
- *What a request was worked from, and the time* (its decisions 29 and 30): Add 1 and Add 5 take the
  names a caller adds, and decision 13 the time. Each is one question for both briefs.
- *Records from another program* (its decision 13, an outside program's way in): the two stand
  together. The tool is the one way in that Verity offers and proves. A record that another program
  adds by the published rule is still read if it joins, is made by the rules, fits and breaks
  nothing, since Verity cannot tell it from its own (decision 20).
- *Who gives the word* (its decision 16). The door must carry the unreadable range and last
  recovered record and obtain the author's word even at EOF. Revise the door's automatic consent.
- *What opening reports and repairs* (its Ses 6): 4.12 and 4.13. The document Record hands out at
  opening is never broken (Opn 7), so the names of what was broken ride on the finding
  `state_broken`.
- *An asset's bytes:* taken in by Ast 1, and read out, checked, by Ast 2. The door's request to read
  them is its decision 32 (cross-read C35).
- *Undo and redo* (its Und 2): Und 2, Und 3 and Dmg 6. Both briefs have a redo name the change
  record it brings back. One thing to carry into the door's words: an undo asked while a burst is
  open is judged as named, after the burst is closed (Und 8), so a caller that means the typing
  closes the burst first.

**On the host, package, seam and shape work briefs, none of them ruled.**

- *A run's record* (the host brief's decision 11, and its Rcd 1). A run that changed something is
  one change record and one undo step, made by the script; at its first run the roll record that
  enters it comes straight before (decision 12b). Any adding can carry what a run is given (Add 1).
- *Who last wrote one piece of extension data* (the package brief's Own 2; cross-read C28). As the
  Document and door briefs have it, a piece counts as its thing's own values (Lst 2). The package
  brief now makes a package's object two groups (its decision 8): the author's moves are written on
  the outer one and the settings lie on the inner one, so its Trp 4 stands. Its other choice, one
  group with the piece compared in a write's earlier and new values, would also change nothing
  saved.
- *Which version of a package wrote it* (its Own 4): from the items given, by Lst 4 (decision 14b).
- *A package file* (its decision 1; cross-read N18). Step 6 adds three things to Record, stated in
  4.17 and ruled with that brief: reading and writing a row of parts that is not a save; its kinds
  of part, 5, 6 and 7; and opening for reading the save held inside one.
- *A kept placing* (the seam brief's decision 17): decision 16 here, worded as it asks. *A baking's
  report* (the shape work brief's decision 11a and Bak 9): no part of it is kept (decision 14c); the
  earlier values are (T6).

## 3. What the part holds, and what it does not

**Holds** (section 9; R1 to R12; R13 and R14 as proposed): records and their seal forms; the project
journal; seals and the fingerprint; the counter of identities; the roll of actors; undo and redo;
bursts; snapshots; the save file, its parts and the bytes of assets; opening, with its findings and
repair; the full copy and the clean copy; the answers worked out from the journal; and the part's
one list of refusals (H7). **Uses** Numbers and Document, the language's own library for files, and
no outside code (H8, H14).

**Not in this part, and why:**

- What a document is, what a change may do, and the check for broken states: Document.
- Collecting a grouped edit, trial runs, and deciding which reads to hand in: the door (step 4).
  Which record the Undo key or the Redo key names, and timing a pause: the window (step 10).
- Shared work between a master copy and a slave copy: in Record's row, built at step 17 (R6).
- The reader's view (V1 to V7), signing (V8), a package's file and a plugin's journal: steps 15,
  18, 6 and 5. Step 3 defines no part for any of them; it keeps a part it does not understand (Ast
  4). A later step takes the next free number of Fil 2 for each kind it brings, and no number ever
  has two meanings; step 6 takes 5, 6 and 7 (Rop 1).
- Lines, outer boxes and every other rebuildable answer: never in a record (decision 16).
- An upgrade snapshot and everything else a second form needs (Upg 2 to Upg 4): the step that first
  changes the form.
- The published description's wording and its example file: written at step 3 from this brief and
  need 6, after the Document brief is ruled.

## 4. The behaviour

Statements are numbered so a case can cite them, and draft 1's labels are kept; new statements take
the next number in their group. Names of types and operations are the planner's; the fixed names of
refusals and findings are published and are given here.

### 4.1 Every operation

- **Gen 1.** A completed operation reports what was accepted. A known refusal leaves the previous
  document, counter, burst and roll intact except for an earlier completed step of Gen 9. Rollback
  of a failed append truncates only that attempt and finishes the rollback. If rollback or publish
  cannot be established, use Wri 6 to read the journal and report the result.
- **Gen 2.** While the outcome is known, the lent document equals the state a fresh opening would
  build, with the in-memory burst on top. During an uncertain outcome a read identifies the last
  confirmed state and the pending burst separately. No new write or rescue replays that burst
  while the saved state is unverified.
- **Gen 3.** A refusal is a returned value with four things (**ruled 2026-12-10**; R10; decision
  25): the part, `record`; a short fixed name (4.16); what is in the way, as fields, in the words of
  the door brief's Ref 1: a record, a thing, an actor, a fingerprint, a limit by its name, another
  part's fixed name, the system's own words, or nothing; and one sentence. No two causes share a
  fixed name. Where two causes hold, the one that comes first in the order its statement gives is
  the one named. Record makes, in one place, the one sentence that goes with each of its fixed
  names, a finding's among them; 4.16 proposes them and the owner writes them. A refusal of
  Document's or Numbers' is carried whole, under its own part.
- **Gen 4.** Record reads no clock, draws no random number and learns nothing of the machine or its
  user. The caller hands in the time, a new project's identity and the actor (X5, X12).
- **Gen 5.** Record does no arithmetic on a document's values and never rounds. There is no spelling
  for a double, so none reaches a record (G1, F1, H3).
- **Gen 6.** The file is only ever added to at its end. No operation writes over, moves or removes a
  byte that a finished write put there. The one shortening is Gen 1's.
- **Gen 7.** Nothing wraps round, stops at a limit unsaid, or panics (H7). A value at its limit is
  taken; one past it is refused under its own fixed name.
- **Gen 8.** A branch that no input can reach returns the refusal `working_fault`, with the part
  `record`: never a made-up value and never another cause's fixed name (**ruled 2026-12-10**;
  decision 25).
- **Gen 9.** Some operations make more than one write. A durably finished earlier step remains.
  Wri 6 reports any uncertain step separately. The combinations are these:
  - *An operation that first closes the open burst* (Bur 3). The closing is done first, as an
    operation of its own. If what follows is refused, the burst's record stands.
  - *A record and the snapshot it makes due* (Snp 4). If the snapshot cannot be written the record
    stands; the answer says so, and that is no refusal.
  - *The word* (Dmg 1): one mark, then a repair snapshot if one is owed. If the snapshot cannot be
    written, the mark stands and the snapshot stays owed (Dmg 8).
  - *An asset's bytes and then the record that makes the asset* are two operations of the caller's
    (Ast 1). Bytes whose record never came are kept (Ast 3).

  A whole file (Wri 3) is one write in this sense.
- **Gen 10.** Adding a change, an undo, a redo and a roll record can each be asked as a judgement,
  which is what the door's trial run needs. Everything is judged as for the real operation, up to
  the write, and the answer is the one the real operation would give at that state if the disk took
  the write. Nothing is kept and nothing is written. A judgement asked while a burst is open is
  judged as though the burst had been closed into its record, and closes nothing. From step 5 an
  actor handed in by a kind and a name (Rol 6) is judged as though entered, and is not.

### 4.2 The seal form and the fingerprint (decisions 6 and 7)

- **Sea 1.** A seal form is made of items. Each item is one tag byte, then its content. Every count
  and every whole number is written with its highest byte first.

| Tag | Item | Content |
|---|---|---|
| 0x00 | Nothing | No content. It stands for a value that is left out (Sea 2) |
| 0x01 | Whole | 8 bytes: a signed whole number, two's complement |
| 0x02 | None | Given to nothing: no item has this tag |
| 0x03 | Text | 8 bytes counting the bytes that follow, then the text in UTF-8 |
| 0x04 | Bytes | 8 bytes counting the bytes that follow, then the bytes |
| 0x05 | List | 8 bytes counting the items that follow, then the items, in order |
| 0x06 | Group | 8 bytes counting the fields that follow, then the fields, in a fixed order |

- **Sea 2.** One value has one spelling. A field's type fixes its tag: a whole is always 8 bytes,
  however small. Text is the exact UTF-8 it was given, never changed to another normal form, and
  bytes that are not UTF-8 are not text. A group has exactly the fields listed for it. Nothing
  stands only where a field is said to take it: a time (Sea 5), the earlier name in a roll record
  (Rec 1), a thing name's second field (Rec 2), absent witnesses and repair descriptors (Dmg 2),
  an absent after-paragraph identity in a reading-order item, and those own values that need 6's table
  says may be nothing. A reader that finds another tag, another count, nothing where it may not
  stand, lists and groups more than 16 deep (decision 23i), or bytes left over, treats the part
  as not sound (Fil 4).
- **Sea 3.** A length, a count of child steps, an angle, a skew, an identity, a place in a list and
  a count are each a whole. True and false are the wholes 1 and 0. A ratio is a group of two wholes,
  top then bottom; a decimal is a group of two wholes, digits then places. A value that Numbers
  would not make (a bottom of zero, a ratio out of lowest terms, an angle out of range) is not
  sound. One of a closed list (a kind of thing, a role) is a whole, numbered in need 6's table.
  Extension data is bytes, never looked into (F6). A thing is a group of four: its identity; its
  kind of thing; a group of its own values; and a list of its lists, in the order of need 6's table,
  each a list of items. Every list the kind of thing has is spelled, empty or not, so the number of
  a list is its place in that order, counted from 1. An item is spelled as need 6's table says: an
  identity is a whole. The counter of identities is never among the own values of the project's own
  entry (Rec 11).
- **Sea 4.** The fingerprint of some bytes is their SHA-256, 32 bytes, worked by Record's own code
  (**ruled 2026-12-10**; decision 6). The operation takes any bytes, and from step 5 the door may
  ask it of bytes a caller hands in, for a preview. SHA-256 works in blocks of 64 bytes and adds at
  least 9 of its own: 55 bytes are the most that fit one block, 56 the fewest that need two, and 63,
  64 and 65 lie about a full block. Worked, where the input of n bytes is the bytes 0x00, 0x01, 0x02
  and so on, each one more than the last, up to n - 1:

```
no bytes  e3b0c442 98fc1c14 9afbf4c8 996fb924 27ae41e4 649b934c a495991b 7852b855
55 bytes  463eb28e 72f82e0a 96c0a4cc 53690c57 1281131f 672aa229 e0d45ae5 9b598b59
56 bytes  da2ae4d6 b36748f2 a318f23e 7ab1dfdf 45acdc9d 049bd80e 59de82a6 0895f562
63 bytes  29af2686 fd53374a 36b08466 94cc3421 77e428d1 647515f0 78784d69 cdb9e488
64 bytes  fdeab9ac f3710362 bd2658cd c9a29e8f 9c757fcf 9811603a 8c447cd1 d9151108
65 bytes  4bfd2c8b 6f1eec7a 2afeb48b 934ee4b2 69418202 7e6d0fc0 75074f2f abb31781
```

- **Sea 5.** A record's seal form is a group of ten fields, in this order. In every form, now and
  later, the body of a record's part is a group whose first five fields keep their place and
  meaning, so any program can follow the chain and find the snapshots of a record it cannot
  otherwise read (decision 9). A later form may change fields 6 to 10 and add fields after them.

| # | Field | Item | Holds |
|---|---|---|---|
| 1 | Form number | Whole | 1 at step 3 |
| 2 | Project | Bytes | The project's identity, 32 bytes |
| 3 | Number | Whole | The record's place in the journal, from 1 |
| 4 | Seal before | Bytes | 32 bytes: the seal of the record before (Sea 6) |
| 5 | Kind of record | Whole | 1 roll, 2 snapshot, 3 change, 4 undo, 5 redo |
| 6 | Actor | Whole | 0, or an identity on the roll |
| 7 | Time | Whole, or nothing | Seconds from the start of 1970, universal time |
| 8 | Given | List | Groups of a label (text) and bytes; may be empty |
| 9 | Worked from | List | Names (Rec 2), in order, none twice; may be empty |
| 10 | Content | Group | By kind of record (Rec 1) |

  Fields 8 and 9 are empty lists in every record but a change record. A roll record, an undo and a
  redo carry the time their caller hands in, or nothing. A snapshot's actor and time are in Snp 3
  and Snp 6.

- **Sea 6.** A record's seal is the fingerprint of its seal form. Its field 4 is the seal of the
  record numbered one less. For record 1 it is the fingerprint of the header's body (Fil 3), so a
  chain is tied to its project. The seal is not a field of its own seal form.
- **Sea 7.** Worked, for a project whose identity is the 32 bytes 0x00 to 0x1F in order, made by a
  person named "Ada" at 12:00:00 on 2026-12-10, universal time, which is 1,796,904,000. The header's
  body is 79 bytes and its part 132. Record 1 is a roll record that adds actor 1. Its seal form is
  194 bytes and its part 247, so the file is 379 bytes before its first snapshot. With the name's
  last byte changed from 0x61 to 0x60, the fingerprint is the third line, which is not the seal.

```
header's fingerprint  af8a904b 46240452 b0f299a9 99743c00 2c5b6a40 1bedcb82 bc4064ae d917cccc
record 1's seal       1ff48510 383a9b46 4f4fdfc6 bb43ed0f bb12bdc9 a62c010b 090a1dc1 f560a294
one bit changed       f1cbb68e d33d537a 5784673e 7d4e752f 9badfb57 27ad4323 ceb2d140 7494f708
```

- **Sea 8.** Worked, as spelling, for a change and its undo. Two things here are taken and not yet
  fixed, and the lines say so: the seal before of record 3, which stands in for the seal of record 2
  until need 6's table exists, and the number 1 for a page's list of objects. In Sea 7's project,
  record 3 is the roll record of Rol 5. Record 4 is a change record by actor 1 at 1,796,904,060.
  Thing 3, a page, holds the objects 4 and 5, in that order, in its list 1, and the change moves 4
  behind 5. Its two writes do not touch (Rec 5), so they stay two: a run of list 1 of thing 3 at
  place 0, earlier the one item 4, new nothing; and a run of the same list at place 1, earlier
  nothing, new the one item 4. The caller gave one item, labelled "src", of the three bytes 0x01,
  0x02, 0x03, and added one name, thing 5 itself. Each write is 72 bytes, the seal form 368 and the
  part 421. Record 5 is the undo of record 4, by actor 1 at 1,796,904,120: its target is 4, and its
  writes are record 4's in reverse order, each reversed. Its seal form is 325 bytes and its part
  378.

```
record 4's seal       7bbc9e70 1a6f1893 1dfc73d3 80481133 e8877b40 c0974b4b 63e9c417 c520a894
record 5's seal       f830c4f4 a9ada041 393df8b6 287468c9 f769ff3d e6122df6 1b1f9fa6 546c1fb0
```

- **Sea 9.** Record's own values have ranges, and a part that holds one out of range is not sound. A
  count of bytes, items or fields is from 0 to 2^63 - 1. A form number is 1. A record's number is
  from 1 to 9,007,199,254,740,991; an undo's or a redo's target is lower than the record's own
  number. An actor is from 0 to 9,007,199,254,740,991. A time is from 0 to 9,007,199,254,740,991. A
  kind of record is 1 to 5, a kind of actor 1 to 6, a shape 1 to 4, a reason 1, 2, 4 or 5 (Snp 2). A
  thing's identity is from 0 to 9,007,199,254,740,991, a list number at least 1, and a place
  in a list at least 0. The second zero of Rec 2's (0,0) is a sentinel in field 9 only and
  never names a list. A project's identity, a seal before and a fingerprint are each exactly 32
  bytes. An actor's name and a label pass Rol 3's rule. A snapshot's counter is from 0 to
  9,007,199,254,740,991. No thing in a valid snapshot has a higher identity than that
  snapshot's counter. On a decodable snapshot, assess this relationship at Opn 7 together
  with the other Document findings. Keep the decoded entries, including duplicate identities,
  until the whole-state check has seen them.
- **Sea 10.** One whole record, with every byte (owed by the ruling of 2026-12-10; decision 6). It
  is record 1 of Sea 7, the one record of a project that needs nothing from need 6's table. Its seal
  form is these 194 bytes, in this order; its fingerprint is record 1's seal in Sea 7. Its part is
  the head `89564552 4954590a 02000000 00000000 c2722597 61`, then these bytes, then that seal: 247
  bytes.

```
a group of 10 fields  06 000000000000000a
1 form number, 1      01 0000000000000001
2 project, 32 bytes   04 0000000000000020 0001020304050607 08090a0b0c0d0e0f
                                          1011121314151617 18191a1b1c1d1e1f
3 number, 1           01 0000000000000001
4 seal before         04 0000000000000020 af8a904b46240452 b0f299a999743c00
                                          2c5b6a401bedcb82 bc4064aed917cccc
5 kind of record, 1   01 0000000000000001
6 actor, 1            01 0000000000000001
7 time                01 000000006b1a9440
8 given, none         05 0000000000000000
9 worked from, none   05 0000000000000000
10 a group of 4       06 0000000000000004
   actor's identity   01 0000000000000001
   kind of actor, 1   01 0000000000000001
   earlier name, none 00
   new name, "Ada"    03 0000000000000003 416461
```

### 4.3 Parts and the file (decision 7)

- **Fil 1.** A part is a head of 21 bytes, a body, and the 32-byte fingerprint of the body. The head
  is: 8 marker bytes, `89 56 45 52 49 54 59 0A`; 1 byte for the kind of part; 8 bytes counting the
  body's bytes; and 4 check bytes, the first 4 of the fingerprint of the 17 bytes before them. So a
  part costs 53 bytes beyond its body. The head is not under any seal.
- **Fil 2.** The kinds of part: 1 the header; 2 a record; 3 an asset's bytes; 4 a set-aside mark.
  Any other, 0 or 5 to 255, is a part Verity does not understand: it is kept, carried by a full
  copy and left out of a clean copy (decision 21). Step 3 writes none. From step 6, 5 to 7 are the
  parts of a package's file (Rop 1); in a save file they are still of no meaning, and are kept.
- **Fil 3.** The header is the first part, at place 0 in the file, and there is one. Its body is a
  group of three: the text "Verity save"; the whole 1, the **layout number**, which numbers this
  layout of parts; and the project's identity, 32 bytes. In every layout, now and later, the first
  two fields keep their place and meaning. For Sea 7's project the head is `89564552 4954590a
  01000000 00000000 4fec6d68 bd`.
- **Fil 4.** A part is **sound** when its marker and check bytes are right and the file holds all
  the bytes its head counts and the 32 bytes after them; and besides, by its kind of part:
  - *the header:* it lies at place 0 in the file, its body has the fingerprint written after it, and
    the body is spelled as Fil 3 says, with layout number 1;
  - *a record:* its body has the fingerprint written after it; the body is a seal form of form 1,
    spelled as Sea 1 to Sea 5, Sea 9 and Rec 1 to Rec 3 say; and it names the file's project (Opn
    3);
  - *a mark:* its body has the fingerprint written after it and is spelled as Dmg 2 says;
  - *an asset's bytes, or a part Verity does not understand:* nothing more. Opening reads no such
    body. An asset's body is checked against its fingerprint when it is first read (Ast 2).

  A record's part is **doubtful** when it is sound in every way but one: the fingerprint written
  after its body is not the body's. Opn 4 says what a newer form or layout does.
- **Fil 5.** A record's body is its seal form and nothing else, so the fingerprint at the end of its
  part is its seal. An asset's part is its bytes and nothing else, so that fingerprint is the
  asset's own, the 32 bytes Document stores for it.

### 4.4 Records (decisions 1, 2, 12 to 14)

- **Rec 1.** The content of each kind of record, as a group:

| Kind of record | Content | Changes the document |
|---|---|---|
| Roll | The actor's identity; its kind of actor; its earlier name, or nothing; its new name | No |
| Snapshot | A reason; the roll, as a list; the counter; every thing, as a list | No |
| Change | A list of writes | Yes |
| Undo | The number of its target; a list of writes | Yes |
| Redo | The number of its target; a list of writes | Yes |

  Each content is a group of exactly the fields listed, in that order. An entry of the roll is a
  group of three: identity, kind of actor, the actor's name. Identities, kinds, reasons, numbers and
  the counter are wholes; an actor's name is text.

- **Rec 2.** A name is a group of two fields. For a thing it holds the identity and nothing. For a
  list it holds the identity and the positive list number. For `whole_document` it holds whole 0
  and whole 0. Entry 0 itself is (0, nothing). This 27-byte group appears only as a worked-from name.
- **Rec 3.** A write has one of four shapes, each a group that begins with the shape's number:
  1. *A thing made:* the thing, whole (Sea 3).
  2. *A thing removed:* the thing, whole, as it was.
  3. *Own values changed:* the thing's identity; its earlier own values; its new own values.
  4. *A run changed:* the thing's identity; the list's number; the place in the list, counted in
     items from 0; the earlier items; the new items. Either list of items may be empty.
- **Rec 4.** A write **fits** a document when what it says was there is there. Shape 1: no thing has
  that identity. Shape 2: the thing is there and equals the write in every value and list. Shape 3:
  the thing is there with exactly the earlier own values. Shape 4: the thing is there and has that
  list; the place is from 0 to the count of the list's items; and the list holds exactly the earlier
  items from that place on. So with no earlier items a place at the very end fits and a place past
  it does not. The reverse of a write is the same write read backwards: shape 1 becomes shape 2 and
  the other way; earlier and new change places. The counter of identities is not in any write (Rec
  11).
- **Rec 5.** The same ordered writes have one normal form. Preserve the supplied order. The
  writes are taken in the order made, and each is joined to the last one kept when:
  - both are shape 3 for one thing: the result has the first's earlier values and the second's new
    ones; or
  - both are shape 4 for one list, and they touch. Say the first put n1 items in place of e1 at
    place a, and the second, counted after the first, put n2 in place of e2 at place c. They touch
    when c is at most a + n1 and c + e2 is at least a. The joined write is at the lesser of a and c.
    Its earlier items are: what the second removed below a; then the first's earlier items; then
    what the second removed above a + n1. Its new items are: the first's new items below c; the
    second's new items; the first's new items from c + e2 on.

  Drop a result with equal earlier and new values. After a join compare the result with the
  preceding kept write again until no pair can join or the result drops. A thing made and removed
  keeps both writes unless Add 3 drops the whole record. From `X`, insert `a` before it, insert
  `b` after it, then delete `X`. Save one write at 0 replacing `X` by `ab`. Reopen and undo to
  `X`. Independent changes made in different orders can have different seals.
- **Rec 6.** Worked. The letters stand for a paragraph's items, each spelled as need 6's table says.
  Seven typing changes into an empty paragraph, "H", "e", "l", "o", a backspace, "l", "o", are one
  write: at place 0, earlier nothing, new "Hello". "x" typed and then deleted is no write. "de"
  typed at place 3 of "abc" and then three backspaces are one write: at place 2, earlier "c", new
  nothing. Two writes to one list, the first putting one item in at place 0 and the second one item
  in at place 5, do not touch and stay two.
- **Rec 7.** Records are numbered from 1, each one more than the last record in turn (Opn 5). Record
  1 is a roll record and record 2 is the first snapshot. At 9,007,199,254,740,991 the next record is
  refused (`journal_full`). A due or repair snapshot cannot take another record number. The file
  can still be inspected and copied. Snp 5's recovery copy and clean copy start again at record 1.
  A sound record number in turn is never reused (L65). A damaged final part does not establish
  that its attempted record number was ever accepted.
- **Rec 8.** A record's size is judged on the very bytes that would be written, before anything is
  kept. One of exactly 1,073,741,824 bytes of seal form is taken; one byte more is refused
  (`record_too_large`), and the document is as it was (L63, L67). For a burst the size is judged at
  each typing change (Bur 1), so a burst that is open always fits. A change record is judged as 17
  bytes larger than it is, so that its undo and its redo always fit: an undo record holds the same
  writes, with the target's number besides, 9 bytes, and it may carry a time where the change
  carried none, 8 bytes more. Every change reserves the full 17 even with a time. Before accepting
  a change, burst, roll addition or rename, undo out of turn or redo, check the timed snapshot size
  in the proposed state and after taking back every reachable change in force, latest first, keeping
  the proposed roll. Refuse `state_too_large` before any part is written if any exceeds the bound.
  An equivalent incremental proof may reuse verified sizes. A plain Undo on an admitted path has
  already passed. For Rol 6 check both the roll-only prefix and the completed change.
- **Rec 9.** Fixed costs, worked. A change record with no write, nothing given, nothing worked from
  and a time would have a seal form of 172 bytes and a part of 225; an undo record with no write,
  181 and 234. Neither can exist (Add 3): they are floors for reckoning sizes, not cases.
- **Rec 10.** The name of a state is three things: the number of the last record accepted; that
  record's seal; and the count of typing changes done since the project was opened, which starts at
  0 and never goes back. Within one opening of a project, two states have equal names only when
  their journals are equal record for record and the same typing changes have been done. Every
  accepted record and every typing change that is done gives a new name; a refusal, "nothing to
  add", a typing change with nothing to do and a reading give none. An undo gives a new name, never
  an earlier one again (R3). The first two alone name a state in every opening when no burst is
  open; that pair, taken after the burst is closed, is what E4's trace to a revision can use.
- **Rec 11.** The counter of identities is one whole for each project, kept by Record (**ruled
  2026-12-10**; decision 26). It is a field of a snapshot (Rec 1) and is in no write. A write that
  makes a thing, put in forwards or backwards, raises it to that thing's identity if it is lower.
  Nothing lowers it: not an undo, a redo, the removing of a thing, or a write of the project's own
  entry. It goes back only with a change that was never kept: one that is refused (Add 4), leaves
  nothing to add (Add 3, Bur 4), is only judged (Gen 10), or was lost with an open burst (Bur 6); no
  record names an identity so handed out. So an identity that a record in the journal gave to one
  thing is never given to another in a healthy history. Opn 14 gives the limit for undetectable loss.
  An undo or a redo that
  makes a thing brings back the same thing under its own identity.

### 4.5 Adding a change (decisions 2 and 3)

- **Add 1.** The caller hands in: the actor, by its identity on the roll or, from step 5, by a kind
  of actor and a name (Rol 6); the time, or none; one change or, for a grouped edit, several in
  order; names worked from, which may be none; and items given, which may be none.
- **Add 2.** Each change is put to Document in order, each on the document the one before left, with
  the document from before the first change kept beside it (need 8). If Document refuses any, the
  whole is refused (`change_refused`), saying which change and passing on Document's own refusal
  (R7).
- **Add 3.** The writes of all the changes, in order, are put in normal form (Rec 5). The answer is
  "nothing to add" when no write is left, or when every thing the writes name stands after them
  exactly as it stood before the first: equal in its own values and in every list, or absent both
  times. Then no record is added and no number used (L78; P8-199).
- **Add 4.** The order of judging is the one the door brief asks for (its Req 6), and all of it
  comes before anything is kept. First Add 2, then Add 3. Then Record's own causes, in this order:
  the project is open for change (`read_only`); no word is owed (`word_needed`, Dmg 1); the actor is
  on the roll, and is not 0 (`unknown_actor`), or the name handed in for a new one is allowed
  (`name_not_allowed`, Rol 3); the time is none or in range (`time_not_allowed`, Sea 9); what is
  given is within its limits (`given_not_allowed`); each name the caller added is found
  (`name_not_found`, Add 5); any new allocation is allowed (`fresh_project_needed`, Opn 14);
  the size (`record_too_large`, then `state_too_large`, Rec 8); and a
  record number is left (`journal_full`). Then the write (Add 6). After a refusal at any point, and
  after "nothing to add", the document is the one kept from before the first change, counter and
  all. The limits on what is given: at most 64 items; each of at most 16,777,216 bytes, and an item
  may have none; each label passing Rol 3's rule; no label twice. Items are kept in the order handed
  in.
- **Add 5.** Combine Document's complete read evidence with all the caller's supplied names.
  Validate every explicit thing or list against either the state before the first change or the
  state after the last, even if the caller also supplies `whole_document`. An invalid explicit name
  gives `name_not_found`. The sentinel itself requires no lookup. If present, write it alone.
  Otherwise omit names of things made or removed by the record and omit a list whose thing
  is already named. Sort by identity and then list number, and remove duplicates. At reopening
  reject a mixed sentinel and name list. Where a writer cannot name dependencies more narrowly,
  its whole-document name meets every Document write, including a making or removal.
- **Add 6.** Answer with the accepted number, writes and state name only after Wri 1 finishes.
  A known refusal gives its cause. If the write may have committed, use Wri 6. Include
  the system's words for a disk failure and the recovery warning with the resulting state.
- **Add 7.** After a record is accepted, Record judges whether a snapshot is due, and adds one that
  is (Snp 4).

### 4.6 Bursts (decision 4; R5)

- **Bur 1.** A typing change is a change its caller marks as typing. It is judged when it arrives,
  in the order of Add 4, and nothing is kept until all of it has passed. First it is put to
  Document, with the document from before it kept beside (need 8): if Document refuses it
  (`change_refused`), or it has nothing to do, the burst is as it was and stays open. Then Record's
  own causes: the project is open for change (`read_only`); no word is owed (`word_needed`); the
  actor is on the roll, and is not 0 (`unknown_actor`). If a burst is open that already holds 100
  typing changes, or is another actor's, that burst is closed first (Bur 3); if the closing is
  refused, the typing change is refused under the same fixed name. If no burst is then open, this
  typing change would open one: its time is none or in range (`time_not_allowed`), and a record
  number is left for the burst (`journal_full`). Last, its writes are joined to the burst's by Rec
  5; if the burst's record or the state would then pass a limit of Rec 8, the typing change is
  refused (`record_too_large`, `state_too_large`). A typing change that is refused leaves the
  document, its counter and the burst as they were before it.
- **Bur 2.** There is at most one open burst. It has one actor, and the time handed in with its
  first typing change. Nothing is given to it, and its names worked from are those Document says its
  typing changes read, built as Add 5 says. It holds from 1 to 100 typing changes that were done;
  one that was refused, or had nothing to do, is not counted. It is in the document and not in the
  journal: the answers of 4.15 do not show it, and another program reading the file does not see it.
- **Bur 3.** A burst closes: when the caller says so; before a typing change, when the burst already
  holds 100 or the typing change is another actor's (Bur 1); before any other operation that adds a
  record or copies the file; and when the project is closed.
- **Bur 4.** A burst that closes with nothing to add (Add 3) adds no record, and the document goes
  back to the one kept from before the burst, counter and all. Any other becomes one change record,
  written as Add 6 says, and Add 7 follows. The answer to a closing is that record's number, or
  "nothing to add".
- **Bur 5.** A closing can fail at its write. A confirmed rollback keeps the burst pending and
  permits a retry. A changed file requires reopening. Before retry, closing without the burst,
  or carrying it into a copy, check the reopened journal under Wri 6. Keep a still-pending
  in-memory burst distinct from recovered edits and identify it in the warning.
- **Bur 6.** With earlier finished bytes retained, a crash can lose the open burst. An append in
  progress can also survive whole. Wri 5 and Dmg 7 state the storage assumptions.

### 4.7 Undo and redo (decision 8; R3, R4, T6)

- **Und 1.** A change record is **in force** from when it is accepted until an undo record names it,
  and again from a redo record that names it.
- **Und 2.** An undo is refused, in this order of causes. Its own working comes first, as a change's
  does in Add 4:
  1. The number is below 1 or above the last record's (`no_such_record`).
  2. The number is out of reach (Dmg 6): `before_repair` or `before_break`, and for a later form
     `before_upgrade` (Upg 4). This is judged by the number alone, so it has an answer even where
     the record itself cannot be read.
  3. It is not a change record (`not_a_change_record`).
  4. It is not in force (`not_in_force`).
  5. A later change record in force wrote the same thing (`later_change_in_the_way`, Und 5).
  6. A later change record in force names as worked from something the target wrote
     (`worked_from_in_the_way`, Und 5).
  7. The reverse of one of its writes does not fit (`does_not_fit`, the name Document gives the same
     cause; need 3).
  8. The document would be left broken (`would_leave_broken`). Return Document's complete
     ordered findings, with the name and identities of each, and keep the last valid document.
  9. A later undo would fail (`later_undo_would_break`). Record takes the document as this undo
     would leave it and, on a copy, takes back each later change record in force, latest first. If
     the reverse of any of their writes does not fit, or any of them leaves the document broken, the
     undo is refused. If a trial reversal fits but fails the whole-state check, include that
     reversal's complete Document findings beside the later record number.

  After these come those of Record's own causes in Add 4 that an undo can meet, in the same order:
  `read_only`, `word_needed`, `unknown_actor`, `time_not_allowed`, `state_too_large` for an
  out-of-turn Undo or a redo (Rec 8), and `journal_full`. Last comes the
  write. An undo record is never too large (Rec 8). Causes 5 and 6 name the latest record in the
  way. Cause 7 names the latest record, of any kind of record, that wrote the thing. Cause 9 names
  the later record whose taking back failed. A check that a thing exists is not a read (need 7), so
  causes 8 and 9 are what stop an undo from removing a thing that a later record points to, or once
  pointed to.
- **Und 3.** A redo is refused in the same order, with four differences. Cause 4 is
  `still_in_force`. Causes 5 and 6 become one: another change record that meets the target (Und 5)
  does not stand as it stood when the target was last undone, being in force then and not now, or
  now and not then (`not_as_when_undone`); it names the latest such record. Cause 7 tries the
  target's writes as they stand. Cause 9 takes back each later change record in force, latest first,
  and then the target itself.
- **Und 4.** An undo that is not refused adds an undo record: the asker as its actor, the time
  handed in or nothing, the target's number, and the target's writes in reverse order, each
  reversed. A redo adds a redo record with the target's writes as they stand. Each is written and
  accepted as any record is (Add 6, Add 7). The target itself is never altered or removed (R3).
- **Und 5.** Two writes are to "the same thing" when: both are to one thing's own values; or both
  are to one list of one thing; or either makes or removes the thing the other touches in any way. A
  name worked from that is a thing covers every write to that thing; one that is a list covers every
  write to that list, and the making or removing of its thing. Two change records **meet** when a
  write of one and a write of the other are to the same thing, or when a name worked from in one
  covers a write of the other.
  A `whole_document` name covers every Document write. A record created after an undo was out of
  force when that undo was made. Check worked-from names in both directions for a redo.
- **Und 6.** The standing rule for verified, reachable history (Opn 7). After every operation this holds: from the document as it stands,
  the change records in force can be taken back one at a time, latest first, down to the first
  record in reach, and each reverse fits and leaves no broken document. A new change keeps it true,
  because taking it back gives the document before it. An undo and a redo keep it true by causes 7
  to 9. So, in a file made by these rules, an undo of the latest change record in force is never
  refused under causes 5 to 9: the plain Undo works whenever a record can be added. It can still be
  refused under Record's own causes or at the write, as when the disk is full, the record numbers
  are used up or the project is open for reading. Which record the plain Undo names is the caller's
  to ask (Lst 1).
- **Und 7.** Undo, redo and undo again, any number of times, leave the document equal each time to
  what it was at that point before, in every value, list and order. The counter of identities alone
  never goes back (Rec 11), and a redo brings a thing back under its old identity (X10).
- **Und 8.** An undo or a redo first closes the open burst (Bur 3), and is then judged as it was
  named. A caller that means to take back the typing closes the burst itself, reads the new record's
  number from the answer (Bur 4), and names that.
- **Und 9.** Which records are in force, and how each stood when another was last undone, are worked
  out from the journal alone. So they are the same after a reopening, and a redo is not lost by
  closing the project (L68).

### 4.8 Snapshots (decisions 5, 9 and 10; R8)

- **Snp 1.** A snapshot holds a reason, the roll in order of identity, the counter, and every thing
  of the document as it stands, in order of identity, so the project's own entry comes first. It
  holds no earlier value. It changes nothing and is no target for undo.
- **Snp 2.** The reasons: 1 the first; 2 due; 3 an upgrade; 4 a repair; 5 a clean copy. Reason 3
  belongs to a later form (Upg 3); no record of form 1 has it (Sea 9).
- **Snp 3.** A new project is made from what Document's making takes, the project's identity, the
  first actor's kind of actor and name, and a time or none, all handed in. Its file is written whole
  (Wri 3): a header, record 1 and record 2. Record 2 is the first snapshot: the project as Document
  makes it new. Its actor is the one record 1 added, and its time is record 1's: the time, or none,
  that the caller handed in when the project was made.
- **Snp 4.** After every accepted record that is not a snapshot, Record judges whether a snapshot is
  due. One is due when the parts of the records in turn after the latest sound snapshot in turn come
  to at least twice the bytes of that snapshot's part, and at least 65,536 bytes. It is added
  straight after the record that made it due. Count Rol 6's two parts together after the pair,
  or its roll alone if that alone survived. A failed due attempt leaves all counted bytes due.
  Retry after the next accepted record. A due snapshot reconstructed and proved by Opn 12 resets
  the count at its reconstructed part, using that part's size. Opening writes nothing.
- **Snp 5.** For an existing oversized state, or a repair that cannot take another record number,
  keep inspection and byte-for-byte copying available. Offer a separate recovery copy with a fresh
  project identity and one actor. If its snapshot still exceeds the bound, let the author stage
  size-reducing edits in memory against the recovered state, show their effects, and publish a
  Cop 2 file only after the result fits and the author accepts it. Cancellation or failure keeps
  the source intact. Report that history and any omitted assets are absent from the new copy.
- **Snp 6.** A snapshot that Record adds by itself, due or repair, has actor 0, no time, nothing
  given and no name worked from. So every byte of a due snapshot follows from the records before it,
  which is what Opn 12 leans on.

### 4.9 The roll (decision 12; R2)

- **Rol 1.** The roll is a list of actors. Each has an identity, increasing in order of addition
  (with gaps reserved by Opn 14 after repair), one
  of the six kinds of actor the roll holds, numbered 1 to 6 in decision 12's order; and an actor's
  name. The kind of actor never changes. Two actors may share a name. Verity itself is no kind on
  the roll, and no roll record can add it.
- **Rol 2.** A roll record adds one actor or changes one actor's name. An add carries the next
  identity and nothing for the earlier name; it may name as its own actor the one it adds, and
  record 1 does. A change of name must fit: the identity is on the roll (`unknown_actor`) and the
  earlier name is the one on the roll (`does_not_fit`). A change to the name the actor already has
  is "nothing to add". Its actor is any actor on the roll. A roll record is judged in Add 4's order:
  this working first, with `name_not_allowed` for a name Rol 3 bars; then Record's own causes; then
  the write (Add 6), and Add 7 follows.
- **Rol 3.** An actor's name is 1 to 200 Unicode scalar values. Refused anywhere in it: the control
  characters U+0000 to U+001F and U+007F to U+009F, and U+2028 and U+2029. Refused as its first or
  its last character: U+0020, U+00A0, U+1680, U+2000 to U+200A, U+202F, U+205F and U+3000. These are
  the Document brief's two lists for a name (its Obj 6), taken whole. One that is not allowed is
  refused (`name_not_allowed`), never trimmed or altered. A label is held to the same rule (Add 4).
- **Rol 4.** Actor 0 is Verity itself. It makes due, upgrade and repair snapshots and nothing else,
  and no caller may add a record as actor 0.
- **Rol 5.** Worked. In Sea 7's project, record 3 is a roll record by actor 1, with no time, that
  changes actor 1's name from "Ada" to "Ada L.". Its seal before is taken as 32 bytes of 0xAA, which
  stand in for the seal of record 2 until need 6's table exists. Its seal form is 200 bytes and its
  part 253, and its seal is `ee976d98 5ad93d3f 0a76675b c412aa80 ab594ffb a69ccbe9 a2ed0390
  dea3ce45`.
- **Rol 6.** An actor entered by its first change (decision 12b). Built at step 5 and not at step 3;
  it changes nothing that is saved. An adding that hands in a kind of actor and a name is judged
  whole (Add 4), and it needs two record numbers. If it is refused, has nothing to add or is only
  judged, no actor is entered, and a judgement answers with the identity the actor would have had.
  If it is done, two records are written, the parts of both in one step 2 of Wri 1, and accepted
  together: a roll record that adds the actor, names it as its own actor and carries the adding's
  time; and the change record, made by it. Whether a snapshot is due is judged once, after the
  second. A confirmed rollback leaves neither. If the result is uncertain Wri 6 distinguishes no
  part, the roll alone and both parts. The normal answer names both records. Undo takes back
  the second and leaves the actor on the roll. Record never looks for an actor of the same kind and
  name: a caller that finds one on the roll hands in its identity. A typing change, an undo, a redo
  and a roll record name an actor by identity only.

### 4.10 Assets and other parts (decision 21)

- **Ast 1.** The caller hands in an asset's bytes. The project must be open for change and no word
  owed (`read_only`, `word_needed`). More than 1,099,511,627,776 bytes are refused
  (`asset_too_large`). Record works out their fingerprint. If the file holds an asset's part of that
  count of bytes with that fingerprint written after it, and its body is right (checked now, unless
  it was already checked in this opening), nothing is written. Otherwise the part is added and the
  disk made to finish, before the record that makes the asset is taken: the bytes before the pointer
  (L79). The answer is the fingerprint and the count of bytes.
- **Ast 2.** An asset's bytes are read by fingerprint, from the latest sound asset's part that has
  that fingerprint written after it. The body is checked against it the first time it is read after
  an opening, and in the long check (Opn 10). If it is wrong, the next earlier such part is tried.
  If none is right, or there is none, the read is refused (`asset_bytes_missing`), the finding of
  the same name joins the report, no word is owed and nothing is written. At opening Record reads
  the fingerprint written after each asset's part, so an asset in the document that no part carries
  is reported then; one whose bytes are there but wrong is found at its first read. Either way the
  document opens.
- **Ast 3.** Bytes whose asset the document does not hold, such as those a crash left between Ast 1
  and the record, are kept. A clean copy leaves them out.
- **Ast 4.** A part Verity does not understand (Fil 2) is kept where it lies, and opening never
  reads its body. A full copy carries it and a clean copy leaves it out (O4). Step 3 defines no kind
  of part beyond the four of Fil 2: the reader's view (step 15), a kept placing (decision 16) and a
  saved list (decision 19) would each bring a kind of part of their own, later.

### 4.11 Writing, and a crash at each point (decision 3; gap 9)

- **Wri 1.** Adding a part has four steps. For a record:
  1. The record is built and sealed in memory.
  2. Its part's bytes are written at the end of the file.
  3. The disk is made to finish writing.
  4. The record is accepted: the caller is answered and the next operation may begin.

  An asset's bytes and a mark are added by the same steps.
- **Wri 2.** What a crash leaves, and what the next opening builds:

| The crash comes | The disk holds | Opening builds |
|---|---|---|
| After step 1 | The file as it was | The state before |
| Within step 2, after any count of bytes | An unsound run at the end | The state before |
| After step 2 | All of the part, some of it, or none | The state after, or before |
| After step 3 or 4 | All of the part | The state after |

  It never builds a state between the two, never refuses, and writes nothing (Opn 1). Where one
  write holds two parts (Rol 6), a crash between them leaves the first: the document is as before
  and the roll has one actor more. An unsound run at the end is the finding `unsound_run`; when the
  author goes on, a mark vouches for it and the next record joins the last record (Dmg 1).
- **Wri 3.** A whole file is written in five steps, for a new project, a full copy and a clean copy.
  1. Exclusively create a fresh temporary file in the target folder and lock the open handle.
     On a name collision choose another name. Never reuse, truncate or clean up any pre-existing
     path. A temporary name belongs only to the attempt that created it.
  2. Every part is written into it.
  3. The disk is made to finish it.
  4. It is given the target's name, by an operation of the system that itself fails when the name is
     taken (`file_exists`): a move that does not replace, or a hard link to the target's name
     followed by removing the first name. It is never a check followed by a rename, which another
     program can slip between.
  5. The folder is made to finish, where the system allows it.

  No save file is ever written over by a whole file.
- **Wri 4.** Before publication a crash leaves the target as it was and may leave the temporary
  file. With the hard-link method it can leave two names for the same complete file. A retry uses
  another exclusively created file and publication refuses a taken target. Remove only this
  attempt's temporary name while its ownership is established. A failure after publication can
  leave the target whole but its name's durability uncertain. Inspect the target under Wri 6.
  A possible leftover is information only (`leftover_beside`), never permission to overwrite it.
- **Wri 5.** What these steps cannot prove: that a disk which said it had finished had in fact kept
  the bytes. The tests fix the order of the steps and every state between them (L80).
- **Wri 6. Recovery after a failed write (ruled 2026-12-11).** A confirmed durable rollback to
  the prior length returns `disk_refused`. When a write, finish, rollback or publication leaves
  the saved outcome uncertain, stop further writes and have Record reopen the journal using
  Opn 1–8. For publication, inspect the intended target and verify its identity and contents.
  A readable target alone cannot certify a failed directory finish. Apply verified saved writes
  once. Never replay a command or plug-in to find out what happened.

  Return an author-visible warning for a rebuild following a known failure, even when all the
  recovered records verify. Warn also whenever opening finds unresolved damage or fidelity
  uncertainty. Name the failure or finding, the last verified point, what the author now has,
  and any edits, assets or history that could not be verified. Use the existing opening findings
  and their extents. If only an actor entry survived, distinguish registration from the edit.
  If storage still cannot be read, show the system error and identify the last checked state
  available, if any. A pending burst held in memory is identified separately. A sound journal
  alone cannot prove a missing final edit ever existed. Report only what the evidence supports.
  A routine verified opening has no recovery warning. The existing damage and repair rules
  govern when an author must choose. The warning itself adds no confirmation step.
- **Wri 7.** Before each write Record checks that the file is as long as Record left it. If it is
  not, another program has added to it: the write is refused (`changed_elsewhere`), and so is every
  further addition in that opening. The next opening reads whatever is there, by 4.12.

### 4.12 Opening (decisions 9, 10 and 22; R9)

- **Opn 1.** Opening writes nothing. Open for change under the system lock (`open_elsewhere` on
  contention). A read-only opening captures its handle and byte extent once, reads no later append,
  and returns `file_not_read` with the system's words for an unreadable file or a failed read within
  that extent. Closing releases the lock.
- **Opn 2.** The parts are walked from place 0 in the file. Where a sound part begins, it is taken
  and the walk goes on after it. Where none does, the walk moves on one byte at a time to the next
  place where a sound part begins, or to the end; the bytes passed are one **unsound run**. The
  finding is `unsound_run`, or `header_unsound` for a run that begins at place 0; a header that is
  missing altogether is `header_unsound` with a run of no bytes. A header found anywhere but place
  0, and a record of another project, are not sound. An unsound run is reported whatever its bytes
  once were, a record, an asset or a part Verity never read, because Record cannot tell.
- **Opn 3.** Use a sound header's project, else the first fully sound record's project. With neither,
  take the unique project among structurally valid doubtful starting snapshots under Opn 13.
  Conflicting project identities require `no_snapshot_readable`; with no candidate and no record
  use `not_a_save`. Read-only inspection of bytes never invents a project identity.
- **Opn 4.** A newer form or layout is judged before soundness. A header at place 0 whose head is
  sound, whose body has its fingerprint, and whose body begins with the text "Verity save" and a
  layout number above 1, refuses the opening (`newer_layout`). A record's part whose head is sound,
  whose body has its fingerprint, and whose body begins as Sea 5's first five fields do, for this
  file's project and with a form number above 1, refuses the opening (`newer_form`). Each refusal
  names both numbers, and nothing is changed. A layout number or a form number below 1 is not sound.
  Step 3 meets no lower form, since form 1 is the first.
- **Opn 5.** A sound record is **in turn** when its number is higher than that of every sound record
  before it in the file. One that is not is the finding `record_out_of_turn`, and is left out of all
  that follows but Opn 14, as if its bytes were no record. "The last record" always means the last
  record in turn. A record in turn **joins** the record in turn before it when its number is one
  more and its seal before is that record's seal. Record 1 joins the header: its seal before must be
  the fingerprint of the header's body as Fil 3 spells it for the file's project, whether or not the
  header's own part is sound. Where a record in turn does not join, there is a **break** before it:
  `record_missing` when its number is more than one higher, or when the first record in turn is not
  record 1; `does_not_join` otherwise.
- **Opn 6.** The state is built from the latest snapshot in turn that the program can read (Opn 7).
  The records in turn after it are applied in order, each write put in place as Rec 4 says, for as
  long as each joins the one before or the break before it is passed (Opn 12), is made by the rules
  (Opn 11), and has every one of its writes fit. A roll record changes the roll; a snapshot met on
  the way changes nothing. The building stops before the first record that fails, at a break, at
  `not_by_the_rules` or at `does_not_fit`; or it reaches the last record.
- **Opn 7.** Before using any starting snapshot, check the roll's sorted distinct positive identities,
  names and actor kinds, the valid snapshot reason and actor, its typed counter and covered
  identities, and Document's entire state, including ordering and ownership. A bad candidate is
  `snapshot_unreadable`. Attach every finding returned by Document to that candidate, even
  if an earlier snapshot opens successfully. Try an earlier snapshot, then Opn 13. On replay,
  test each write against the preceding candidate values. A mismatch is `does_not_fit`.
  After the last write of each record, check the document. If it fails, report `state_broken`
  with all the Document findings in 4.13 order. In both cases keep the last valid record's
  document. Later records cannot repair a rejected record during this replay.
  **Shared fingerprints, grouping ruled 2026-12-15.** For each fingerprint claimed by
  multiple distinct assets, carry one `bytes_already_held` finding with all distinct asset
  identities, lowest first. Preserve Document's ordered groups, even if two groups have the
  same identities. Keep the last valid document and its verified links. When
  no valid state is available, return the findings without exposing the candidate for editing.
  Before exposing any change behind a snapshot as undoable, verify its reachable prefix from a
  checked base: compare intervening due snapshots with replay, apply runtime Undo and Redo checks,
  and establish Und 6 and Rec 8's capacity invariant. A snapshot can be used for the document
  while earlier history remains fenced. Where proof is missing expose only the verified later
  stretch, report `history_unverified` and the boundary, and return `before_break` for new Undo
  outside it. Verify eagerly or before the history answer, with equivalent results.
- **Opn 8.** The opening hands back the document, the roll, and a report: every finding, each with
  its fixed name, its place in the file, its count of bytes, and the record numbers on either side.
  An unsound run has its own place and count. A finding about one record has those of that record's
  part. A break has the place where the record after it begins, and a count of 0.
  `snapshot_seal_fails` names the doubtful part's own extent. Dmg 2 defines exactly when a mark
  vouches for a reported finding, including an adjoining break. A matching finding is history.
  Unacknowledged damage requires the author's word before editing. Missing assets and possible
  leftover temporary files are informational. For a snapshot disagreement, show the snapshot and
  replay candidates and require a choice of recovered state before writing. Return the last applied
  record, the first unapplied record, the verified Undo boundary, any allocation restriction and
  whether repair is owed. Show the Wri 6 warning and findings alongside the recovered state,
  even when the document is editable. Distinguish uncertainty about earlier history from
  uncertainty about the document now on screen. EOF supplies no evidence of consent.
- **Opn 9.** A file that these rules wrote, in which no write ever failed and no word was ever
  given, gives an empty report: every byte lies in a sound part, every record is in turn and joins,
  and the building reaches the last record. That holds after every operation (X8; card O's open
  question on L78). After a crash and the word, the report holds history and nothing new (Dmg 4).
- **Opn 10.** The caller can request a long check beyond the verification Opn 7 needs. It does two
  things. Every asset's body is checked against its fingerprint (Ast 2). And each due snapshot is
  checked against the records before it: where a sound snapshot in turn of reason 2 has a readable
  snapshot in turn before it, with every record between them joined and applied without a finding,
  the state is built from the earlier one through those records and compared with the later in the
  roll, counter and every thing. A discrepancy is `snapshot_differs`. Offer inspection of each valid
  candidate and require the author to choose one before making an editable recovery copy. Keep the
  original. A first, repair or clean-copy snapshot has no earlier state to compare. Opn 7 also
  performs the comparisons necessary to expose verified Undo history.
- **Opn 11.** A record that Opn 6 applies must be one these rules could have written. It is judged
  against the roll and the journal as built up to it, from the first record in reach (Dmg 6):
  - its actor is on the roll, or is 0 on a snapshot of reason 2 or 4; a roll record that adds an
    actor may name the one it adds;
  - a roll record adds the next identity, with nothing for the earlier name, or it changes the name
    of an actor on the roll from the name it has to another;
  - a snapshot met after the starting one has reason 2 or 4;
  - a change record has at least one write; every thing it makes has an identity above the counter
    as it stood before that record, and no two have the same (Rec 11); its writes are in normal
    form, with no two neighbours that Rec 5 would join and none whose earlier and new values are
    equal; what it was given is within Add 4's limits; and its names worked from are as Add 5 leaves
    them, in order, none twice, none of a thing its own writes make or remove, and no list beside
    its own thing;
  - a saved undo or redo names a lower positive change number. Within verified history, check
    standing, the target's exact forward or reversed writes, and all the runtime conditions of
    Und 2 or Und 3. An operation that fails is `not_by_the_rules`.
  - **Ruled under 10b and the replay rule in 20.** Pause before a saved Undo or Redo whose
    target or eligibility at the time cannot be verified because of a break.
    If the target is behind an established recovery boundary, check all still verifiable facts.
    If target bytes survive, require the right kind and exact writes. Only if its old standing
    or target bytes are unverifiable for that reason, try the joined record's own writes in a
    trial state. Require each earlier value to fit, the final state to pass Document's checks and
    all independently verifiable record fields to agree. Report `history_unverified`.
    In the preview, identify the witness revision, rendering inputs, placement and coverage.
    Show the observed facts that agree or conflict, and identify missing or incomparable evidence.
    An older witness can describe its own revision only. Preserve the last complete witness.
    A placement match cannot establish a missing Undo target. The author may adopt the checked
    effect as a fresh correction, supply another valid correction, or skip it. Keep the original
    journal and its history boundary. Resume in order from the author's chosen state only after
    that choice. A known record contradiction, value mismatch or invalid document rules out
    offering the saved writes as a checked effect.
- **Opn 12.** Passing a damaged due snapshot. Say the building has applied record n and the next
  record in turn is numbered n + 2. Record spells the snapshot that Snp 4 and Snp 6 would have added
  after record n: number n + 1, seal before the seal of record n, reason 2, actor 0, no time, with
  the roll, the counter and the things as built. If its fingerprint is the seal before of record n +
  2, the missing record was that snapshot, byte for byte. The break is then **passed**: record n + 2
  is applied next, and reach is not cut (Dmg 6). The break, and any unsound run there, are still
  findings. Test for this reconstruction when computing reach even if a later sound snapshot
  supplies the starting document. If fingerprints differ, the break stands.
- **Opn 13.** With no usable sound snapshot, consider doubtful snapshots of Opn 3's project in
  strictly increasing record-number order in the bounded file walk, dropping duplicates or
  out-of-turn candidates. Require the Opn 7 checks. Prefer the latest whose recomputed body hash
  is named by a joined successor. Otherwise take the latest structurally valid one, mark its state
  uncorroborated, and allow inspection. Apply a successor only if it names the candidate's
  computed or stored fingerprint, its number is one higher, and Opn 6–11 pass. A match to the
  stored fingerprint alone cannot corroborate the recovered body. Report `snapshot_seal_fails`,
  the precise stop and need for consent before writing. When none qualifies return
  `no_snapshot_readable`.
- **Opn 14.** Raise the counter to the largest typed thing identity or snapshot counter recoverable
  from any sound record of the project, including out-of-turn and set-aside records. Scan targets,
  references, earlier and new fields, lists, snapshots and worked-from names using Document's table.
  Exclude arbitrary integers, actor numbers and opaque bytes. For actors separately reserve every
  recoverable typed actor number (including actor fields and roll entries). Derive a field's type
  from a recoverable kind and the E1 table. Missing type evidence leaves the ceiling unproved.
  Apply reservations after replay, so a later reference does not invalidate its original creation.
  The next actor identity
  exceeds both the current roll and this reservation. Keep gaps. Rebuild the reservations from the
  file at every opening, including after a repair snapshot.
  If detectable loss could hide allocations, require `fresh_project_needed` before allocating
  under the old project. A verified later snapshot from the original history that covers the
  damaged interval and carries its allocation ceiling proves the ceiling for things. For actors a
  complete original roll at such a point proves it only if no prior unresolved actor reservation
  existed. A post-loss repair snapshot is never proof of previously missing allocations. A clean
  recovery copy starts a different project namespace (Cop 2). Replaying or restoring a known old
  identity remains possible in the original. An undetectable clean suffix loss cannot be covered
  from the remaining file alone.

### 4.13 Damage and repair (decision 10; R9)

- **Dmg 1.** While a report holds new damage requiring acknowledgement under Opn 8, a word is owed: every typing change, and every
  operation that would add to the file, is refused (`word_needed`) until the caller gives the word,
  once. Reading and copying can proceed separately. Record the covered findings in one durable mark.
  When a repair snapshot is owed the mark fixes its expected part before any repair bytes are added.
  Wri 6 applies to an ambiguous mark write. A durable matching mark covers one repair attempt
  resumed under Dmg 8. New unrelated damage requires a new decision.
- **Dmg 2.** The mark body is a group of two: a list of finding entries in file order, then the
  expected repair part or nothing. One entry is a group of five: file offset, byte count, fingerprint
  of those bytes, immediate left record witness, immediate right record witness. A witness is
  nothing at a boundary, otherwise a group of the record number and its 32-byte seal. Bind a break
  even at a zero-byte run to its original two witnesses. For an EOF witness use the recorded
  pre-mark extent, so the mark's own append never changes it. An entry can also cover the adjoining
  break if both witnesses and the position agree. The expected repair is a group of its number,
  total part length and SHA-256 of the complete intended part. It starts immediately after the mark.
  On readback compare the findings' extents, bytes and witnesses at their original positions.
  The old draft's 68-byte run and its 77/130-byte mark fixture described a different format.
  With one zero-length run, both witnesses absent and no expected repair, the new body is 89 bytes
  and its part is 142 bytes (9 + 9 + 9 + 9 + 9 + 41 + 1 + 1 + 1). With two present witnesses
  (59 bytes each) and a repair descriptor (68 bytes), the body is 272 bytes and the part is 325.
- **Dmg 3.** A repair snapshot holds the state that was opened, with reason 4 (Snp 6). It is
  numbered one more than the last record and joins it. The records between the opened state and it
  stay in the file and in the journal. The repaired roll contains only actors in the recovered
  state. Their numbers and the separate reserved numbers under Opn 14 cannot be reassigned.
  Lst 1 and Lst 2 expose the reachable history. The recovery report explains its boundary.
- **Dmg 4.** After the word, the next opening builds the same state and reports history only. No
  byte was removed or written over (Gen 6).
- **Dmg 5.** Worked. In each row the file held records 1 to 60, with snapshots at 2 and 40, the
  second a due one.

| # | Damage | Opening builds | On the word |
|---|---|---|---|
| 1 | The file ends inside record 60 | The state after 59 | Ask before continuing, then 1 mark |
| 2 | One bit in an asset's bytes | The state after 60 | No word is owed |
| 3 | One bit in the head of an asset's part | The state after 60 | 1 mark |
| 4 | One bit in record 20 | The state after 60 | 1 mark |
| 5 | One bit in record 50 | The state after 49 | 1 mark; repair snapshot 61 |
| 6 | Record 50 cut out cleanly | The state after 49 | 1 mark; repair snapshot 61 |
| 7 | One bit in snapshot 40 | The state after 60 | 1 mark |
| 8 | One bit in the header | The state after 60 | 1 mark |
| 9 | Record 50 altered; 50 to 60 sealed again | The state after 49 | 1 mark; repair snapshot 61 |
| 10 | Record 30 written again at the end | The state after 60 | 1 mark |
| 11 | Records 50 and 51 exchanged | The state after 49 | 1 mark of 2 runs; repair snapshot 61 |

  In row 1 the author sees the unreadable range before giving the word. In
  row 2 the asset is `asset_bytes_missing` when it is first read; in row 3 its part is an unsound
  run, and the asset is missing too. In row 4 the mark's one run vouches for the unsound run and for
  the break that follows it (Dmg 2). In row 6 the run is of no bytes. In row 7 the building starts
  from snapshot 2 and snapshot 40 is passed. Count from its reconstructed part for Snp 4.
  Row 4 assumes later writes pass Opn 11. In row 9 the altered record 50 no longer fits and nothing is
  unsound, so the mark's one run is record 50's part. In row 10 the second copy is out of turn. In
  row 11 record 51 comes in turn after 49 and does not join it, and record 50 is then out of turn.

  Three more, in a file of records 1 to 10 whose only snapshot is record 2. One bit in record 2 that
  leaves it spelled and its state unbroken: start at 2. Build through 10 only if every later
  record joins, fits and passes Opn 11. If the snapshot title changed from Cat to Bat and a later
  write expects Cat, stop before that write. Report `snapshot_seal_fails` and the actual stop.
  On the word add the mark and, if possible, repair snapshot 11. One bit that leaves the state
  unspelled or broken: `no_snapshot_readable`. The file cut
  short inside record 2 is refused the same way, and one cut short inside record 1 or the header is
  `not_a_save`. No crash can leave such a file (Wri 3), but damage can.
- **Dmg 6.** **Reach** is the stretch of records that an undo or a redo may name: from the first
  record in turn after the latest of a repair snapshot, a break that was not passed and a doubtful
  snapshot the building started from, up to the last record the building applied. A later form
  counts its upgrade snapshot too (Upg 4). Behind reach, what a later record did to the same thing
  can no longer be known for certain, so a target there is refused: `before_break` where a break
  bounds reach, and `before_repair` where a repair snapshot does, or a doubtful snapshot, after
  which one is owed. Opn 7 and Opn 11 can move the verified boundary forward. In row 4, record
  10 is behind the break. Record 30 is available only if its standing can be verified. In row 7
  a proved reconstruction alone removes no reachable history.
- **Dmg 7.** A clean suffix lost at a part boundary can leave exactly the bytes of a healthy earlier
  file. There may be no evidence, even for previously acknowledged work. Other limits:
  - A record altered and sealed again, with every later one, so that all still join, pass Opn 11 and
    fit, and the document is not broken. It opens with an empty report. Only a key can show it (V8;
    decision 6).
  - A copy of the same project that went on apart, then stored in this file as an asset, whose
    part's head is later damaged. The walk finds the copy's records inside the unsound run, and
    those numbered above the last record before them are in turn and may join.
  - With the header unsound, a record of another project placed before every true record names the
    file's project (Opn 3).
  - A program that adds to the file between Record's check of its length and Record's write (Wri 7).
- **Dmg 8.** A repair snapshot is owed when replay stops before the last record, uses a doubtful
  starting state, passes a structurally invalid snapshot, recovers an unverified target, or raises
  an allocation ceiling. For a known break behind an otherwise verified snapshot a mark suffices.
  If the snapshot cannot be encoded or numbered, keep the source readable and use Snp 5.
  When the mark commits, reconstruct its intended
  bytes from the acknowledged pre-mark state and verify the expected part's length and digest.
  At the locked, checked extent after the mark, a complete exact match settles the debt. An exact
  prefix, including empty, authorizes appending only the missing suffix and finishing it. A second
  crash leaves a longer prefix of the same part. Do not interpret bytes inside a matching prefix as
  independent parts or fresh findings. A mismatch or unrelated damage needs a new decision.
  Never overwrite an existing byte. If size, the number ceiling or loss of proof prevents repair,
  preserve the source for inspection and offer Snp 5's recovery copy.

### 4.14 Copies (decision 11; R12)

- **Cop 1.** A **full copy** is the file's bytes, written under a new name as Wri 3 says, after the
  open burst is closed. It is the same project, with all its history and every part, and it needs no
  word. Choose whether to continue in the copy. If its burst is proven absent after a failed write,
  safely carry it once as the last part. With ambiguous bytes, use Wri 6 first. A
  byte-for-byte inspection copy is still available, with no pending record appended.
- **Cop 2.** A clean copy is written as Wri 3 says, after the open burst is closed, and holds
  exactly: a header with the new identity the caller hands in; record 1, a roll record adding as
  actor 1 the kind of actor and the name of the actor who asked, with itself as its actor; record 2,
  a snapshot with reason 5 and actor 1. Require a project identity different from the source
  (`same_project_identity`). Write one part per distinct present asset fingerprint in ascending
  unsigned bytewise fingerprint order, after verifying its bytes. Both records carry the caller's
  time or none. Return the sorted missing fingerprints. A failed burst closing follows Bur 5.
  The source stays open. Snp 5 defines the separate agreed recovery-copy operation.
- **Cop 3.** No byte of the original's journal is in a clean copy unless it is also in the present
  state. The test plants a token, some bytes found nowhere else, in each of these: a text, a
  picture, a value, an actor's name on the roll, extension data on a thing, an item given, a time,
  an unsound run, a part of a kind Verity does not understand, and the bytes of an asset that no
  record ever made (Ast 3). It deletes or changes each that can be changed, and finds no token
  anywhere in the copy's bytes (X8). It also reads the copy back: its roll has one entry, and its
  file has exactly the parts Cop 2 lists.
- **Cop 4.** An asset in the state whose bytes are missing does not stop a clean copy; the answer
  names it. Both copies are refused onto an existing name (`file_exists`), and onto the project's
  own file.

### 4.15 Forms, and answers worked out (decisions 9 and 19)

- **Upg 1.** Step 3 writes form 1 and reads form 1. Opn 4 is the whole of what a program of form 1
  does with a newer form or layout. Upg 2 to Upg 4 are for the step that first changes the form.
  Step 3 builds none of them; they stand here so that decision 9 can be ruled.
- **Upg 2.** A later program, opening a file whose latest records are of an earlier form, builds as
  Opn 6 says, reading that form's snapshot and the records after it forward.
- **Upg 3.** Before it adds its first record to such a file, it adds an upgrade snapshot, reason 3,
  actor 0, in its own form, joined to the last record.
- **Upg 4.** Undo and redo do not reach a record of an earlier form (`before_upgrade`).
- **Lst 1.** The list of change records in reach, latest first: for each, its number, actor, time,
  whether it is in force, the names it wrote, and, where it is not in force, the number of the undo
  record that last took it out. The latest one in force is what a plain Undo names. What a plain
  Redo names is the caller's choice. Label the lists as undoable history, return their verified
  boundary and its reason, and keep older readable records on disk. A new project's list is empty.
- **Lst 2.** For any thing, the records in reach that wrote it, latest first. For each: its number,
  its actor, whether it is in force if it is a change record, and what of the thing it wrote: the
  thing made or removed, its own values, or which of its lists by number. A piece of extension data
  counts as its thing's own values.
- **Lst 3.** Both lists are worked out at opening from the records in reach (Dmg 6), kept up as
  records are added, and never saved. Neither shows the open burst (Bur 2).
- **Lst 4.** The items given in one change record in reach, with their labels, in order and byte
  for byte (decision 14b). Record hands them out and does nothing else with them. A number that
  names none is refused by causes 1 to 3 of Und 2. The door asks this from step 5 (the host brief's
  Gan 5).

### 4.16 Refusals and findings

Each fixed name is proposed, and once ruled is published (standard sections 6 and 9; decision 25). A
fixed name is told apart from another part's by the part. Two stand in both tables, and each is one
cause met in two places: `does_not_fit`, which is also Document's name for it, and
`asset_bytes_missing`. The cause is in the statement named under "Met in". What is in the way is
said in the words of the door brief's Ref 1; `change_refused` carries Document's refusal whole, and
`would_leave_broken` carries Document's complete list of findings. Each sentence is a proposal, since the
owner writes the words; one name has one sentence, on one line of the source (standard section 6).
The entries marked *(file)* concern the file or disk. Door carries the Wri 6 warning and opening
findings alongside the outcome. If the saved outcome still cannot be established, the file error
identifies that uncertainty (cross-read C14). `before_upgrade` is not built at
step 3.

| Refusal | Met in | In the way | Sentence |
|---|---|---|---|
| `read_only` | Add 4, Opn 1 | Nothing | This project was opened for reading only. |
| `word_needed` | Dmg 1 | Nothing | This file is damaged, and your word is needed to go on. |
| `unknown_actor` | Add 4, Rol 2, Rol 4 | Actor | Nobody of that number is on this project's roll. |
| `time_not_allowed` | Add 4, Sea 9 | Limit `time` | A record cannot hold that time. |
| `given_not_allowed` | Add 4 | Limit | Something given with this change is too large or misnamed. |
| `journal_full` | Rec 7 | Limit `record_number` | This project can hold no more records. |
| `change_refused` | Add 2 | Document's refusal | One of the changes cannot be made, so none was. |
| `name_not_found` | Add 5 | Thing | This change names a source that is not in the document. |
| `record_too_large` | Rec 8 | Limit `record_bytes` | This is too large to save as one step. |
| `state_too_large` | Rec 8 | Limit `record_bytes` | This would make the document too large. |
| `disk_refused` | Add 6, Wri 6 | Words *(file)* | The disk could not be written. |
| `changed_elsewhere` | Wri 7 | Nothing *(file)* | Another program has changed this open file. |
| `write_outcome_unknown` | Wri 6 | Words *(file)* | The write may have reached the file. |
| `file_not_read` | Opn 1, Rop 2 | Words *(file)* | That file could not be read. |
| `fresh_project_needed` | Opn 14 | Nothing | This recovery needs a new project before assigning fresh identities. |
| `same_project_identity` | Cop 2 | Nothing | A clean copy needs its own project identity. |
| `asset_too_large` | Ast 1 | Limit `asset_bytes` | That file is too large to keep in a project. |
| `asset_bytes_missing` | Ast 2 | Fingerprint | The bytes of a picture or font are lost or wrong. |
| `no_such_record` | Und 2 | Record | This project has no record of that number. |
| `not_a_change_record` | Und 2 | Record | That record is not a change, so it has no undo or redo. |
| `before_repair` | Dmg 6 | Record | That change came before a repair, and Undo stops there. |
| `before_break` | Dmg 6 | Record | That change came before damage in the file; Undo stops there. |
| `before_upgrade` | Upg 4 | Record | An older Verity saved that change, and Undo stops there. |
| `not_in_force` | Und 2, Und 3 | Record | That change is already undone. |
| `still_in_force` | Und 2, Und 3 | Record | That change is not undone, so it cannot be redone. |
| `later_change_in_the_way` | Und 2 | Record | A later change wrote the same thing; undo it first. |
| `worked_from_in_the_way` | Und 2 | Record | A later change was worked from this; undo it first. |
| `not_as_when_undone` | Und 3 | Record | Another change must first stand as it did before. |
| `does_not_fit` | Und 2, Rol 2 | Record, or actor | A change here does not fit the document. |
| `would_leave_broken` | Und 2 | Ordered Document findings | This would leave part of the document broken. |
| `later_undo_would_break` | Und 2 | Record and any Document findings from its failed trial reversal | After this, a later change could not be undone. |
| `name_not_allowed` | Rol 3 | Nothing | That name is empty, too long or holds a barred character. |
| `file_exists` | Wri 3 | Nothing *(file)* | There is already a file of that name. |
| `open_elsewhere` | Opn 1, Wri 3 | Nothing *(file)* | This file is open in another program. |
| `not_a_save` | Opn 3 | Nothing *(file)* | No Verity project can be found in this file. |
| `no_snapshot_readable` | Opn 7 | Nothing *(file)* | The document in this file cannot be built. |
| `newer_form` | Opn 4 | Both numbers *(file)* | This project was saved by a newer Verity. |
| `newer_layout` | Opn 4 | Both numbers *(file)* | This file is laid out by a newer Verity. |
| `working_fault` | Gen 8 | Nothing | Verity reached a point in its records it should never reach. |

A finding carries its place, its count of bytes and the record numbers on either side (Opn 8).
If Document rejected a candidate's whole state, its complete ordered findings belong to
that candidate's Record finding. Preserve them on an opening refusal as well as on recovery.

| Finding | Met in | Sentence |
|---|---|---|
| `unsound_run` | Opn 2 | Part of this file is unfinished or damaged and was not used. |
| `header_unsound` | Opn 2 | The start of this file is damaged. |
| `record_out_of_turn` | Opn 5 | A change in this file is out of its order and was not used. |
| `record_missing` | Opn 5 | One or more changes are missing from this file. |
| `does_not_join` | Opn 5 | A change in this file does not follow from the one before it. |
| `not_by_the_rules` | Opn 11 | A change in this file breaks Verity's rules and was not used. |
| `does_not_fit` | Opn 6 | A change here does not fit the document. |
| `state_broken` | Opn 7 | A change in this file would have left the document broken. |
| `snapshot_unreadable` | Opn 7 | A whole state saved in this file is broken and was passed over. |
| `snapshot_seal_fails` | Opn 13 | The document was built from a damaged state and may be wrong. |
| `history_unverified` | Opn 7, Opn 11 | Some saved work could be recovered but its earlier Undo history could not be verified. |
| `snapshot_differs` | Opn 10 | A whole state saved in this file is not what the changes give. |
| `asset_bytes_missing` | Ast 2 | The bytes of a picture or font are lost or wrong. |
| `leftover_beside` | Wri 4 | A file from a save that did not finish lies beside this one. |

### 4.17 What Record gains at step 6 (the package brief's decision 1; the door's need 17)

Proposed, ruled with the package brief and built at step 6. It changes nothing that is saved: no
save file written at step 6 differs by a byte from one of step 3. Record knows a package's file only
as a row of parts; what its declaration says, and which parts must be there, is the installer's to
judge (the package brief's Pkf 2 and Ins 2). The door passes each request on and adds nothing (its
Ltr 3).

- **Rop 1.** *The kinds of part,* the next free numbers of Fil 2: 5 a package's declaration; 6 a
  script, which is script text; 7 an example document, whose body is a whole save file. A package's
  file has no header, so the kind of its first part tells it from a save.
- **Rop 2.** *Reading a row.* It takes a file's name and a limit of bytes. The file is opened for
  reading, with no lock, and nothing is written. If it is longer than the limit it is not read, and
  the answer is its count of bytes. Otherwise the answer is each part in order, from place 0: its
  kind, its body and its fingerprint. A part is taken when its marker and check bytes are right,
  the file holds all of it, and its body has the fingerprint written after it (Fil 4). At the first
  place where no such part begins the reading stops, and the answer says so with that part's
  number, counted from 1: Record never searches forward, as it does in a save (Opn 2). That is an
  answer and not a refusal, since the fault and its name are the installer's (`package_unsound`). A
  kind of part above 7 is handed back like any other, so that the installer can say the package
  needs a newer Verity.
- **Rop 3.** *Writing a row.* It takes a new file's name and the parts in order, each a kind of Rop
  1 and a body. They are written as a whole file is (Wri 3): whole or not at all, under a name that
  is not taken. The answer is each part's fingerprint. Equal parts give equal bytes, since a row
  holds nothing else.
- **Rop 4.** *Opening the save inside one.* It takes the body of a part of kind 7 and opens it for
  reading, as Opn 1 to Opn 14 open a file, from those bytes and not from a disk: no lock is taken,
  nothing is ever written, and every adding is refused (`read_only`). It answers with the document,
  the roll and the findings.
- **Rop 5.** Rop 2 reuses step 3's `file_not_read` and the system's words. Rop 3 reuses Wri 3
  and Wri 6's outcomes. Rop 4 uses Opn 3, 4 and 7's refusals. Test each complete part and every
  cut inside a part. A cut at a part boundary is a valid shorter row. The installer checks whether
  the declaration requires any missing parts. Run the same save inside a row and on its own.

## 5. The four questions (A6), and one editing session (A7)

1. **What goes in the journal?** Records of five kinds, and nothing else: roll, snapshot, change,
   undo, redo. Each names its actor and its time. A change record also holds what it wrote, with the
   earlier and new values, what it was worked from, and what its maker was given. Never in the
   journal: the open burst; the selection and the camera; a quick answer; lines and every other
   rebuildable answer; a formula's answer; the lists of 4.15; the reader's view. Two things lie
   beside the journal in the save file and cannot be rebuilt from it: an asset's bytes, and the
   set-aside marks.
2. **Where does it round?** Nowhere. Record stores what it is handed and compares values for being
   equal. What a rounding lost is in the answer to its request (T5) and in no record (decision 14c).
3. **What shows before it settles?** The open burst: typed text is in the document before it is a
   record, and a crash loses it. A change that is not typing is handed back only once its record is
   on the disk; what the window draws meanwhile is its own quick answer (P3). An asset's bytes are
   not checked until they are first read (Ast 2), so a damaged picture shows as missing then and not
   at opening. Nothing else is shown before it is exact.
4. **What does its cache depend on?** Five kept answers, none saved. The two lists of 4.15, with
   which records are in force, depend on the records in reach (Lst 3). Where each asset's bytes lie
   depends on the parts walked at opening and those added since; which bodies have been checked
   lasts for one opening. The document kept from before the open burst (Bur 4) lasts until the burst
   closes. The size a snapshot of the state would have (Rec 8) follows from the writes since the
   latest one. Each is rebuilt at every opening, and none is read to build the document.

**A7.** The author meets this part as typing that survives, as Undo, and as a file that opens after
a crash. The window is step 10, so "sees" is what it will show. Record numbers are in brackets.

1. **Ada makes a new project, "Notes".** She sees an empty document. The file holds a header, the
   roll record that adds her [1] and the first snapshot [2].
2. **She makes a page and draws a frame.** She sees each at once. The file gains two change records
   [3] and [4], each on the disk before the next thing she does is taken.
3. **She types "Hello wr", a backspace, and "orld", without stopping.** She sees each letter as she
   types it. The file gains nothing: these 13 typing changes are the open burst.
4. **She pauses.** She sees no change. The burst closes into one change record [5], which holds the
   text as it ended, not each key.
5. **She moves the frame, then makes it wider.** The file gains [6] and [7].
6. **She presses Undo.** She sees the frame at its earlier width. The file gains an undo record [8]
   naming [7]. Record [7] is still there and is no longer in force.
7. **In the list of changes she asks to take back the drawing of the frame [4] alone.** She sees a
   refusal: "A later change wrote the same thing; undo it first." (`later_change_in_the_way`), and
   beside it the change in the way: 6, the move by Ada. Nothing is added and nothing moves.
8. **She types " again" and presses Save.** She sees no change. The burst closes into [9]. Had no
   burst been open, Save would have written nothing: everything else was already there.
9. **She types " more" and pauses; the power fails as the burst is being written.** The disk holds
   the first part of what would have been record 10.
10. **She opens "Notes" again.** She sees the document as record [9] left it: the text ends "again",
    the frame is moved and at its earlier width. A notice says: "Part of this file is unfinished or
    damaged and was not used." (`unsound_run`), and that it lies at the end of the file, after
    change 9. Nothing has been written, and she has been asked nothing.
11. **She asks to type again.** Ada sees the affected range after record 9 and gives the word
    after inspecting the recovered text. The file gains a set-aside mark. She retypes the text
    using its existing paragraph. At her pause record 10 joins record 9. The broken bytes remain.
12. **She presses Undo twice.** She sees " more" go, then " again": the second was typed before the
    crash. The file gains undo records [11] and [12], naming [10] and [9].

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here. Four cards say
on their first line that a question is not fully answered. Each is carried as open below; none holds
up this brief.

- **L: L61.** The old engine had 27 kinds of saved instruction and kept no earlier value; undo
  rebuilt the project from the first record. The older system had 125 kinds and 6 more that only
  undid. Neither let an importer add a kind. Trap: a rebuilt edit that no longer gave what its
  record said. Here: decision 1. A record holds no instruction, so opening has nothing to work
  again. Test: a made record whose writes fit, and which no change of Document's would make, is
  applied exactly as written.
- **L: L62, L64.** No old record named who made it, when, or what it had read; imports looked like
  the author's hand. An import's evidence was kept sealed and reused on opening. An older import
  judged each change as it applied it; one importer went on past a refused change and three stopped
  at it, and what was already done stood (as corrected). Here: decisions 12 to 14; Add 2, Add 5.
  Tests: a grouped edit refused at its last change leaves no record and the counter where it was.
  That opening runs nothing outside Record and Document is held by the parts test (H8): Record may
  use nothing else. *Open on the card:* what the older system's scripts or add-ons recorded was not
  found; Script card 3 below now answers most of it.
- **Script 3: L184 to L187.** No old maker kept its source's fingerprint, its options, its row and
  its own version with the document. Accounts kept in files beside the document were under no seal,
  and one changed by hand went unnoticed. One kind was numbered by counting the files, so a deleted
  one made the next number collide. A change that would leave the document as it was made no record
  in the older system; the old engine's journal took a record for every action, even one that
  changed nothing. Here: decision 14; Rec 7; Add 3. Tests: what was given comes back byte for byte
  after a reopening and a full copy, and is under the seal; a change with nothing to do adds no
  record and uses no number; a paragraph split and joined again in one burst adds none either.
- **L: L63.** Three values with two written forms each. Here: decision 7; Sea 2; Rec 8. Tests: for
  each item of Sea 1, a second spelling is not sound; a record at the limit and one past; a typing
  change that would take a burst past the limit.
- **L: L65.** The old engine's 64-bit number was added with a check and refused when full. The older
  system's 32-bit counter was added with no check: a file at its top panicked on undo (P8-767), and
  opening an ordinary group there still adds with none (as corrected). Test: Rec 7 at its top, from
  a made file whose last record is one below it.
- **L: L66; Text 6: L147; Placement 2: L157.** As corrected on 2026-12-10. The old engine saved
  three things beside its save: copies of its journal by page and by object, which decided nothing,
  and a diary of each page as placed. Where text set through Typst differed, the diary's placing was
  shown first on opening, entered the journal if the author kept it, and was printed by the PDF
  command with no question. A kept placing was used only while a fingerprint of the words with their
  format marks, the text's identity and each frame's identity and rectangle still matched; otherwise
  the text was set afresh. Trap: a saved answer, kept to compare, that came to decide. Here:
  decisions 16 and 19. Tests: the answers of 4.15, and any part Verity does not understand, never
  change what opening builds; with such a part's body altered, opening builds the same document with
  an empty report.
- **L: L67.** The largest old record seen was 249,000,426 bytes, refused after the change was made.
  The older system cut its journal and moved the cut pieces aside; the old engine kept everything
  and held a floor below which Undo did not go. Here: Rec 8; Gen 6. *Open on the card:* the bytes
  for one typed character and for one moved object were not found. They are not needed: Rec 9 gives
  the fixed cost, and the build measures the rest (P5).
- **M: L68, L69.** The old engine's undo was a new record and survived a reopening; the older
  system's redo was lost on closing, and its undo reached back only to the saved state it had opened
  from. Old typing was merged for undo by a 700 millisecond rule that was never saved. Here:
  decisions 2 and 4; Und 4, Und 9. Tests: reopen between an undo and its redo; a reopened document
  undoes in the same steps as the live one; an undo while a burst is open (Und 8).
- **M: L70, L71.** Neither old system could undo any change but the latest. Old refusals of undo
  once reached the author as nothing at all (P8-180). Kinds that did not come back exactly: a
  deleted paragraph without its format marks (P8-269); a deleted frame on top of its page instead of
  in its place (P8-277). Here: decision 8; Rec 3, Rec 4, Und 6. Tests: for every kind of change
  Document has (need 9), done, undone and redone, the document is equal each time (X8); the walks
  and the seeded sessions of section 7.
- **N: L72, L73.** Here: decisions 3 and 4. The older system made each accepted piece of typing
  durable and still lost accepted typing when its core was dropped in a panic (P8-702). Tests: Bur 3
  for each closer; Wri 2. *Open on the card:* what a crash lost in the old engine was never tested.
  Here it is stated (Bur 6) and proved (section 7).
- **N: L74, L75.** Old snapshots lay beside the journal, tied to it by a count; one of 83,460 bytes
  and one of 222,992 were measured. Opening fell back to an older one in silence. One old document
  wrote snapshots it could not read back (P8-37). Here: decision 5; Opn 6, Opn 7, Opn 10, Opn 12.
  Tests: building from each due snapshot gives the state that building from the one before gives
  (X9); damage every snapshot but the first; damage them all. *Open on the card:* the old engine's
  snapshot size, and an older test that damaged every saved state. The second is owed here, in
  section 7.
- **O: L76, L77.** Here: decisions 6, 7 and 10. The old engine named its function in a byte beside
  every seal; here the form number does that. Its many causes under one sentence, and the older
  system's one code for every failed check, are why each finding has its own fixed name. Test: every
  fixed name in 4.16 is caused by a case, but for the two that section 7 names (X8).
- **O: L78.** Ten old tests each altered one field of a record and were caught. A document whose
  state changed while its fingerprint did not was an old fault twice (P8-36, ST-32). As corrected:
  no test caught P8-36. The test meant to passed on its 18 rows while the fingerprints were equal,
  and its rows, 31 now and written by hand, still do not cover every field. And every new build of
  the older program made every approval stale, because what it compared took in the program's own
  source commit, while two different unsaved trees on one commit compared equal. Here: no seal takes
  in anything of the program but the form number (Sea 5). Tests: alter each of the ten fields of Sea
  5 in turn; for every field of every kind of thing, changing it changes a snapshot's seal, the list
  of fields being read from need 6's table and never written by hand (X8); the same document saved
  by two builds has the same seals (the twin check). *Open on the card:* which old faults refused an
  untouched file as altered was not found. Opn 9 is the proof owed here.
- **P: L79, L80.** The old engine wrote its whole file afresh and tested one stopping point; the
  older system's crash test covered 24 points and listed 2 as owed. Files a dead process left behind
  were cleared by nothing. A rename over a file another program held open failed. The older system
  took a new name by a hard link, which fails when the name is held. Here: Wri 1 to Wri 7; one name
  for the file of Wri 3, under the system's lock; no save file is written over by a whole file.
- **P: L81, L82, L83; Document cards G (L48) and J (L56).** Here: decisions 9, 16, 17 and 21; 4.16.
  As corrected: the old engine refused a part it did not understand, except inside its kept import
  evidence, where an unknown field was read past with no word and the next save wrote the evidence
  without it; some of the older system's files beside the document did the same. And a picture's
  file missing from an older save refused the whole save on opening, used or not, while the old
  engine left a damaged picture out in silence. Here: a spelling with anything unknown in it is not
  sound, never read past (Sea 2); a part not understood is kept and nothing rewrites it (Ast 4, Gen
  6); what a maker was given is never read at all (decision 14); a missing picture is a named
  finding and the document opens (Ast 2). Tests: an unknown part, and bytes given under any label,
  are equal byte for byte after any number of changes and a full copy; with each asset's bytes
  damaged in turn, the document opens. Old sizes, for scale: a small saved project of 1,337 bytes in
  the old engine, and 8,452 bytes in 10 files in the older system.
- **Q: L84.** Here: decision 11; Cop 2 to Cop 4. *Open on the card:* whether the old copy's saved
  state kept deleted or earlier values, and whether any record named its maker, were not found.
  Neither is needed: Cop 3 searches the new copy's bytes.
- **Q: L85.** Here: decision 22. The older system refused a change that named an out-of-date state
  of the document; that check is the door's (step 4). Test: Opn 1, with a lock left by a process
  that has gone.

**Answered "not found", so not asked again:** a way for an importer or add-on to add a kind (L61); a
record naming what it had only read (L62); a list for each page in the older system (L66); grouping
of several changes in the old engine (L69); a test of undo repeated many times, and any drift from
undo in the old engine (L71); a move of the caret or a change of format as what closed a burst
(L72); a snapshot taken at a new version of the program (L74); a key for any seal (L76); a save
under a new name or without history in the old engine (L78, L84); a test that killed a process while
the old engine saved (L80); two edited copies brought together, in either system (L85).

## 7. Proofs this part owes

**Rules that apply at step 3:** X1 to X10 and X12; each case cites its rule and its statement here.
X11 does not apply: the part holds no double. Every test writes only inside a folder of its own
(X5). Record reaches the disk through one small seam, so a test can stop it after any step or any
count of bytes, refuse any write, and refuse a shortening.

**X7: the worked numbers.** The numbers and fingerprints of Sea 4, Sea 7, Sea 8, Sea 10, Fil 3, Rol
5, Rec 6 and Rec 9 agree with the independent review's byte and digest checks on draft 3. The
revised Dmg 2 examples replace the earlier mark sizes and need independent byte fixtures in the
cases. For Rec 5 include a three-write bridge and compare normalized replay and its inverse with
the actual edits. The case writer checks each whole record's bytes before its fingerprint so that
a correct SHA-256 over the wrong fields fails the gate.

For Sea 8, close and reopen after the change, after its Undo, and after a Redo of change 4.
The page's object list must be [5, 4], [4, 5], then [5, 4]. Reopening uses the writes saved
in each record. Also try a record whose first write fits and whose last write has the wrong
earlier value. It must leave the document just before that record intact.

**The outward check of the spelling (X9).** The twin check below shows that two builds agree; it
does not show that either is right. The worked bytes are what does: Sea 7, Sea 8, Sea 10, Rol 5 and
Dmg 2 now, and, once need 6's table exists, one whole example file whose every byte the case writer
works from this brief and that table, apart from both builds, and a person looks at (X7). So that
Sea 8 can be checked before the table exists, the spelling of items into bytes, and back, can be
reached by a test with the items handed in directly.

**The twin check (W1).** One fixed session is run through both builds. The two files must be equal
byte for byte, and each build must open the other's file to the same document. A difference is a
fault in one build, a faulty case, or a question this brief did not answer.

**The undo rules (X8 for Und 6).** Und 6 is a claim of "never", and an argument is not its proof.
Two sets of cases are.

- *The walks, each by name.* A thing is made, pointed to, pointed away from, and its making undone
  out of turn: refused (`later_undo_would_break`), and the plain Undo then works three times. An
  anchor is freed by one change, taken by a second and changed again by a third, and the first is
  undone out of turn: refused the same way. "abc" is typed, then "X" inside it; both are undone, the
  later first; the later is redone alone: refused (`not_as_when_undone`, naming the first). A value
  is worked from a thing, both changes are undone, and the worked one redone alone: refused the same
  way.
- *Seeded sessions.* Many sessions of changes, undos and redos, in turn and out of turn, chosen by a
  fixed seed (X12). After every step: on a copy, every change record in force can be taken back,
  latest first; an undo or a redo that was accepted put back exactly what its target's things held
  before the target last changed standing; and no plain Undo was refused under causes 5 to 9. At the
  end, taking everything back gives the first document, the counter apart.

  The brief writer tried the rules of Und 2, Und 3 and Und 5 this way on a toy: things with a value,
  a pointer and an anchor, and one list. In 3,000 sessions of 60 steps none failed. With cause 9
  left out, 6 sessions ended with a stuck Undo. With draft 1's rule for a redo, 681 sessions held an
  undo or a redo that put back something else. A toy is not the part: those numbers say only that
  the rules were tried, and the cases above are the proof owed.

**No identity ever names two things (decision 26; Rec 11; cross-read C9).** By the Document brief's
Idn 8 a new project holds its starting docket [1] and its base style [2], and the counter stands at 2. A later snapshot may omit docket [1] after deletion; its number stays spent and another docket must exist.
These are walked, each with the file closed and opened again where it says "reopen":

- *As ruled:* make a value [3]; undo it; reopen; make another: it is [4], and the counter is 4. The
  same with a snapshot between the undo and the reopening, so that the counter is read from its
  field. Then a redo of the first, if it is taken, brings back [3] and no other.
- *The entry's own values:* change the title; make a value [3]; undo the title, out of turn; reopen;
  make another: [4]. The same with the title set anew in place of undone.
- *After repair:* damage the creation of thing 3 and retain a sound change merely referring to 3.
  Verify the reservation for 3 and, separately, the highest actor in a set-aside record. A future
  allocation in the original requires a proved ceiling. Otherwise use a fresh project namespace.
  Repeat with a broken creation followed by a verified original snapshot covering the missing ID.
- *A made file* in which a change record makes a thing at the counter, or below it:
  `not_by_the_rules`.

The seeded sessions above keep a list of every identity given and what it named, and look in it
after every making (X8). The brief writer tried Rec 11 and Opn 14 on a toy, 3,000 sessions of 80
steps with damage and repair among them: no identity named two things, where 2,957 sessions had one
that did with Opn 14 left out. A toy is not the part; the walks are the proof owed.

**Owed at step 5: an actor entered by its first change (Rol 6).** A script's run is judged, is
refused at its last change, and leaves nothing to add: each time the roll, the state's name and
every byte of the file are as before. It is then done: two records, and the actor of the second is
the one the first enters. Run again by that identity, it adds one. Undone, the actor stays on the
roll. The crash proof below is run on this adding too, whose one new result is a roll record with no
change after it.

**Refusals (decision 25).** Every refusal a case causes is checked for its four things as fields,
never by its sentence alone. A refusal of Numbers and one of Document, each met through Record, keep
their own part. A planted branch shows `working_fault` with the part `record`.

**A crash after every step (gap 9).** The operations that write are twelve: a change, a burst's
closing, an undo, a redo, a roll record, a due snapshot, an asset's bytes, the word's mark, the
word's repair snapshot, a new project, a full copy and a clean copy. For each, the disk is stopped
after every step of Wri 1 or Wri 3, and within step 2 after every count of bytes from 1 to one less
than the part: 252 stopping points for Rol 5's record 3. Each time the file is opened afresh and
must give the state before or the state after, as Wri 2 and Wri 4 say, with exactly the findings
they name, and nothing written by the opening. What is asked is fixed too:

- after a stop inside a normal append, compare with the same bytes caused by truncation of an
  acknowledged record. Require identical findings and explicit consent for both;
- after a stop that leaves no finding, the word is "nothing to add" (Dmg 1);
- after a stop inside the word's mark, the findings that were new are new again and the word is owed
  again, once;
- after the mark, and before or inside the repair snapshot, no word is owed, and the snapshot is
  added before the next record (Dmg 8).

Then the word is given where it is owed, one more change is added, and a second opening must report
history only. Repeat with a failed write and a confirmed rollback. The document and file must
be as before (Gen 1). If the rollback also fails, compare the recovered state and warning with
the bytes actually left by that attempt (Wri 6).

**A file damaged at each of a fixed set of places (gap 9).** On one small fixture with two
snapshots, the second a due one, a picture, a part of a kind Verity does not understand and a mark,
each of these is done alone:

1. One bit changed in each field of the head of each kind of part; in each of the ten fields of a
   record; in a write's earlier value and in its new one; in a seal; in an asset's bytes; in the
   body of the part not understood; in a mark; in the bytes a mark vouches for.
2. That, in turn, for the header, record 1, the first snapshot, a record before the latest snapshot,
   the latest snapshot, the record after it, and the last record.
3. The file cut short at every length from 0 to one less than whole.
4. 256 bytes set to zero at every multiple of 256.
5. One record removed cleanly; one written twice; two neighbours exchanged; a record from another
   project put in; bytes that are no part added at the end; a sound record of form 2 put in; the
   header given layout 2.
6. Every snapshot but the first damaged; then every snapshot, once so that the first can still be
   spelled and once so that it cannot.
7. A record altered and sealed again with all after it: once so that it no longer fits, once so that
   it fits but is not made by the rules (Opn 11), and once so that it passes everything (Dmg 7).

For each, the expected result is fixed beforehand by the rules of 4.12 and 4.13 and looked at by a
person (X7): the state built, named by the record it follows; every finding; whether a word is owed,
and that at most one is; that the opening wrote nothing; and that after the word and one more
change, a second opening builds the same and reports history only. The rows of Dmg 5 are among them:
a part written twice costs nothing, a damaged due snapshot costs nothing, and exchanged neighbours
cost the records after them. No opening panics (H7).

**X6: what the save safety watch would plant.** At step 3 the whole part is changed code (B3). This
is a minimum; the case writer adds one for any other rule a case cites.

- Decision 26: lower the counter at an undo, or at a write of the project's own entry; spell it
  among that entry's values; take a made file's record that gives an old identity to a new thing;
  leave out Opn 14. Decision 12b, at step 5: enter an actor in a trial, or before a change that is
  then refused. Decision 25: leave the part out; return Document's refusal as Record's own. Rec 8:
  take a change that no snapshot could hold; refuse an undo for it. Lst 2: leave out the writer of a
  piece of extension data.
- R1, Gen 6: write a record over the unsound run before it; number a record after a repair from the
  last one applied, so that two records hold one number; take a record that is out of turn.
- R2: leave a removed thing out of a record's writes; drop a name worked from; keep the name of a
  thing the record itself made.
- R3: carry out an undo by removing the target. R4: let an undo through with a later change in force
  on the same thing; refuse one where the later record only looked; skip the check that the reverse
  fits; name the earliest record in the way; let an undo remove a thing that a later record points
  to; leave out cause 9; judge a redo by later records alone.
- R5: put a snapshot inside a burst; let a burst take a 101st typing change; judge a burst's size
  only at its closing. R7: accept the first changes of a grouped edit whose third is refused; leave
  the counter raised after it.
- R8: apply a record of a newer form; take it for an unsound run. R9: refuse a file for an unsound
  run; cut the file at one; build from the first snapshot when a record before the latest is
  damaged; lose the records after a damaged due snapshot; build from a snapshot that is out of turn;
  write the repair snapshot before the mark; report the same damage again after the word. R10:
  refuse under another's fixed name; hand back a made-up value where Gen 8 asks a refusal.
- R12: keep, in a clean copy, an undone record, an earlier name, the bytes of a deleted picture, a
  part not understood, or what a script was given.
- R13: take the seal over the head as well; chain a record to the one two before; leave the project
  out of the seal form; accept a second spelling of a whole; take record 1's seal before from
  nothing; give a due snapshot a time.
- R14, decision 3: answer the caller before the disk has finished; write an asset's bytes after the
  record that points to them; give a whole file its name before it is finished; write a whole file
  over an existing one; take a name by a check and then a rename; take the lock as a file that
  merely exists; write without checking the file's length.
- T6: save a write without its earlier values; put a thing back in the wrong place in a list.
- G1: spell two equal values differently. G4: read a part not understood to build the document; let
  a list of 4.15 decide what is in force. H7: wrap the record number.
- Opn 7: skip Document's check at opening. Opn 11: apply an undo record whose writes are not its
  target's. Rec 4: let a run with no earlier items fit past the end of its list. Rec 5: join two
  writes that do not touch; keep a write whose earlier and new values are equal. Snp 4: take a
  snapshot on every record. Ast 2: hand out an asset's bytes unchecked.

**Worst-case inputs:** each limit of decision 23 at its edge and one past it, with small limits
handed in for the sizes; the record number at its top, from a made file of a header and one snapshot
numbered just below the top, since a chain may begin at any number after a break (Opn 5); a grouped
edit of 100,000 changes; a burst of exactly 100; a file of nothing but a header; a file of no bytes;
a paragraph's list written by 1,000 bursts.

**X10, by repetition.** Each has a single step checked beside it, since a round that ends at its
start would also pass if nothing were done. One change undone and redone 1,000 times: the document
is equal to its two states in turn, and the file has gained 1,000 undo records and 1,000 redo
records. 500 changes, undone latest first and redone earliest first, with a reopening after every 50
changes. 1,000 bursts typed and undone. One document built two ways is equal both times (X9): as its
file opens; and from a copy of the file in which the test has damaged every due snapshot, so that
the building starts from record 2 and passes each (Opn 12). A full copy is proved apart: its bytes
are the original's.

**The real disk.** Three things cannot be proved through the seam, and are run against the real file
system of the machine the gate runs on: Wri 3's step 4 onto a taken name fails and leaves both files
as they were; the lock refuses a second opening for change from another process, and is free once
that process has been killed; and the folder's finish does not fail. They prove that one system.
Another system is owed its own run when Verity is first built for it.

**The budgets (B3).** Whether these cases fit the budgets is not known, because nothing has been
run. What drives the time: the crash proof opens a file once for every byte of every part the twelve
operations write, and the cut-short list opens the fixture once for every byte of its length. The
fixture is kept small for that reason, and the measurer times both. If the Full gate cannot hold
them, the byte-by-byte lists would move to Deep and Full would keep the step-by-step ones; that is a
change to B2 and needs his word.

**Not provable until a later part exists:** that the door passes the right reads and requires the
author's word before editing with newly damaged bytes (steps 4 and 10); that the window names
the right record for Undo and times a pause (step 10); Upg 2 to Upg 4, reason 3 and
`before_upgrade`, which need a second form; that a finished write survives a power cut (Wri 5); X13
to X15; shared work (step 17); a signed save (step 18). The seals of a whole file and every case
that names a kind of thing wait on need 6. Two fixed names of 4.16 have no case at step 3:
`before_upgrade`, and `working_fault`, which by its meaning no input reaches.

## 8. Left out on purpose

- **Judging undo by runs of text,** not whole lists (decision 8c). The saved form allows it.
- **A limit on how far back an undo out of turn may reach** (decision 8e). It waits on a measured
  time.
- **Shortening a save file while keeping its history,** such as dropping parts that later parts have
  replaced. The clean copy is the one way to make a file smaller (R12).
- **A snapshot in several records.** A document can hold no more than one record can (decision 23h).
  Raising that takes a new form; this is flagged, not solved. **Anything kept of what a baking
  lost** (decision 14c).
- **Passing a damaged repair snapshot or a damaged first snapshot.** Only a due snapshot is made
  again (Opn 12). **Going on past a damaged change record:** the work after it is lost (Dmg 5, row
  5).
- **Fields for shared work and room for a signature** (decision 18). **Bringing two edited copies
  together** (decision 22). **A plugin's journal** (decision 21).
- **Any kind of part beyond the four of Fil 2.** A later step that needs one brings it (Ast 4).
- **Naming a time zone, or a time finer than a second.** No rule asks for either.
- **A second fingerprint function, or a keyed one.** The form number names the one in use; a change
  of function is a change of form.
- **How the window words a finding, offers Undo and Redo or shows a list of changes.** Step 10.
- **Timings.** No timing from the old machine is trusted (B3, P5). The time of one finished write,
  of opening, and of an undo out of turn are measured on the new machine at the build.

## 9. Revision history

### Draft 4 following the independent review of draft 3

The following cases are owed before either build can be accepted. The proposed policies remain on
the ruling sheet. Run each at its ordinary public operation once the interface exists.

| Review finding | Operation and required observation |
|---|---|
| 1. Publication | Interrupt between link and unlink, reopen and retry under the same target name. Target bytes and the existing alias stay intact. Repeat with an unrelated temporary-looking file. |
| 2. Lost tail | Compare indistinguishable tails and a clean suffix cut. Only a damaged extent produces a finding. An author decision precedes further writes after detected damage. |
| 3. Undo behind a break | Damage record 20, start at sound snapshot 40 and pause before 55 undoing 10 when its standing cannot be proved. Show witness agreement, disagreement or missing coverage. Exercise accepting the checked effect as a fresh correction and skipping it, then check each later record. Preserve the history boundary. A known misfit blocks the saved effect. Repeat for redo. |
| 4. Identity reuse | Cover a reference, earlier value, after-paragraph identity and actor that occur only in surviving set-aside records. Never interpret an opaque byte string or arbitrary count as an identity. |
| 5. Snapshot ceiling | Under a 1,000-byte limit, deleting 200 from a 995-byte state then adding 20 to the roll would make plain Undo leave 1,015 bytes. Refuse the roll growth before writing. Test an oversized prior file's recovery copy and the exhausted record number. |
| 6. Failed finish | Fail finish and rollback with zero bytes, a prefix, a full part, the roll alone and both parts on disk. Check the warning and recovered state in each case, including complete recovery. Also test an unreadable file and a routine verified open. |
| 7. Consent | Crash after each prefix of the planned repair, then again during resumption. Only the missing suffix is appended. Alter either adjacent witness of a zero-length break or a byte in the prefix and require a new decision. |
| 8. Standing and dependency | Test stored counts and empty lookups, independent navigation, and symmetric redo conflict after reopening. A dangling pointer introduced then removed by another writer never becomes a usable intermediate Undo state. |
| 9. Doubtful snapshot | Exercise conflicting projects, an out-of-turn duplicate, stored-only vs recomputed seals, later writes that fail to fit, and damage preceding a sound later snapshot. Report the exact stop. |
| 10. Normal form | Save the three edits of Rec 5, reopen and undo. Try the bridge replacing a, d and bc of abcd so all three writes join. |
| 11. Format edges | Count a surviving roll alone, consume a reconstructed due snapshot once, and pin both Dmg 2 mark sizes. Check asset part order, duplicate fingerprints, missing-file refusal and the dependency sentinel. An installer detects a required whole part omitted from a package. |

### Draft 3 changes from draft 2

Numbers are those of the briefs' sheet (questions) and of the cross-read (C, T, N and S, and the
rows of its section 4). Draft 2's answers to the blind read stand, and the repository keeps its list
of them. Labels are kept; what is new or changed in meaning is in the last lines.

**The rulings applied.**

- **Question 2 (C4, C9, T10, N7, N9; asked by Document's Gen 11).** Decision 26, Rec 11, need 5 and
  the walks of section 7. Two things follow and are proposed: the check at opening (Opn 11) and the
  counter after damage (Opn 14).
- **Question 3 (C10, T9).** Decision 6; Sea 4 has the five lengths, and Sea 10 one whole record with
  every byte.
- **Question 5 (C3, T16).** `working_fault` in place of `record_working_fault` (Gen 8, decision 25).
- **Question 6 (C8, T17, N4).** The four things a refusal carries (Gen 3), with a proposed sentence
  for each fixed name (4.16).

**The other items of the cross-read.**

- **C6, T18.** A change that would leave no snapshot possible is refused (decision 23h, Rec 8, Snp
  5), beside the Document brief's decision 46.
- **C11, N21; row "a given item that is read".** Handed back to be shown, never used to decide
  (decision 14b, Lst 4).
- **C12(a).** `not_as_it_was` is gone: one cause, one name, `does_not_fit` (Und 2, Rol 2).
  **C12(b).** The part tells names apart.
- **C14, N6.** Eight refusals are marked *(file)* in 4.16.
- **C19, N26; row "a baking's losses".** Not kept (decision 14c). So the spelling of a loss, a mark
  and a cause is gone from Sea 3, and tag 0x02 is given to nothing (Sea 1).
- **C21, T6, N16; row "a roll entry for each script".** Entered with its first change that is kept,
  at step 5 (decision 12b, Rol 6).
- **C26, T8 (draft 3).** Draft 4 distinguishes browsing from a listing that contributes to a
  stored decision (decision 8d).
- **C28, N20; row "the writer of one piece".** A piece counts as its thing's own values (Lst 2);
  section 2 says what that means for the package brief's Trp 4.
- **C31.** Another brief's statement always carries that brief's name.
- **C35, N32.** Ast 2 reads an asset's bytes out; bytes that are missing are now a refusal with a
  name.
- **C40.** "Words" gives *identity* and *finding* their senses; *run* had its own.
- **N2.** Need 9, met by the Document brief's Gen 15.
- **N12.** The host brief leaves a plugin's journal out of the save (decision 21c).
- **N18; row "a row of parts".** Named for step 6, ruled with the package brief (sections 2 and 3).
- **N33, T11; row "decision 16(c) reworded".** Fixed breaks keep where lines end, not where letters
  stand.
- **S9.** The door's Cli 13, which is struck, is no longer cited.
- **T4.** Section 2 now says that decision 20 and the door's decision 13 stand together.

**Not acted on, and why.**

- **T1, T2, T3, T5, T7, T29.** The briefs agree, and nothing here changes. He rules each once for
  all.
- **N3, N5, N11.** Already met in draft 2 (Gen 10; Rol 2) or by the host brief.
- **N8.** The table of every kind of thing is the planner's, after the Document brief is ruled.
- **C13, C38; S1 to S8, S11, S13, S15, S16, S19.** Words of other briefs about this one, for their
  writers.
- **C40, the word list.** The word keeper's. **Questions 1, 4 and 7 to 12** ask nothing of Record.

**Labels.** New: decisions 12b, 14b, 14c, 23h and 26; Sea 10, Rec 11, Rol 6, Opn 14, Lst 4;
`state_too_large` and, as a refusal, `asset_bytes_missing`. Built later than step 3: Rol 6, and the
fingerprint of bytes a caller hands in (step 5). Changed in meaning: Lst 2 says what was written;
Snp 5 is now a rare case. No number, seal or size that draft 2 gave has changed.

**After the second cross-read** (`docs/reviews/BRIEFS_SECOND_CROSS_READ.md`; F numbers are its
failures). New: Rop 1 to Rop 5.

- F5: 4.17 states what Record gains at step 6: the operations, their refusals, and kinds of part 5,
  6 and 7. Fil 2, sections 2 and 3 and the answer to the door's need 17 point to it.
- F4: nothing changes here. Decision 14(c) is proposed, and the other briefs now cite it.
- F7: Lst 4 says what is refused when a number has no items to give, since the door now asks it.
- F8: nothing changes here. The door's table now keeps the rule of decision 8(d).
- Old words: section 2, on the package brief's Trp 4.
- Found, and left for the lead: no fixed name covers a save file that is not there or cannot be
  read. Opn 1 and 4.16 give none at step 3; Rop 5 names one, at step 6 and for a package's file
  only.
