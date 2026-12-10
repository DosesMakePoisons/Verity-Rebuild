# The script host and the package return trip: look-backs for the seers

**Proposed 2026-12-10 by the brief writer. Approved by the owner on 2026-12-10 ("Yes, approve
the three look-back lists").**

The owner asked on 2026-12-10 for later steps to be made ready ahead of the build ("Yes, commit
and start tracks B, C and D"). Step 5 is the script host, proved by the first authoring script of
rule C5. Step 6 is the package return trip (X14) with one small package. The brief writer asks
these questions because the two briefs must say what code the old system ran that was not its
own, what a document needed that was not inside it, and where that went wrong, and the brief
writer may not read old code to find out (A2). No seer starts until the owner approves this list
(A3; guide section 25, item 3). Each answer is then written into a brief, so it is never asked
twice (A5). This is a list of questions, not a brief.

## How every card answers

- It says what the old system did, the numbers, the trap it fell into and the test that caught
  it, in words and with no old code (A4). It gives no advice on the new design and no view on an
  open ruling. Where the old tree holds no answer, it says "not found" and where the seer
  looked. It never guesses. Each fact is marked as read from code, a test or a note.
- The old system had no script host and no package in the guide's sense. Where it had no such
  thing, the card says so plainly, then names the nearest thing it did have and answers for that.
- In the old tree "package" meant the save file. In these questions it always means the guide's
  package, a file a community shares. "A maker" means anything but the author's hand that changed
  a document or made a stored or exported result: an importer, a data-merge run, a generated
  list, a job. "A run" is one working of a maker from start to end. Where the old code used
  another word, the card gives it once and says what it meant.
- The old tree holds a newer engine, an older system and design notes. Each answer says which it
  is about. A note is reported as a note: what it proposes, its status and the reasons it
  records. A fault is given with its ledger row, if any.
- A question about a limit has four possible answers, and the card says which: the number
  wrapped round, stopped at the limit, caused a panic, or came back as an error.
- A refusal's words are given exactly as the user or the caller met them. No timings (B3, P5). A
  limit on time that the code sets is a number, not a timing, and is given.

## Earlier answers this list relies on (A5)

The Document, Record, door and shape cards answer these, and they are not asked again.

- **L48 (card G):** neither system kept extra data on an object. Every saved structure refused a
  field it did not know (P8-641) and a key given twice (P8-646). The one plugin folder was a
  separate prototype for a browser with a snapshot format of its own. The newer engine kept a
  PDF import's evidence beside the document under its own seal, and a shape edited afterwards
  was no longer drawn from it.
- **L61, L62, L64 (card L):** the kinds of record were a closed list, 27 and 125, and nothing let
  a plugin add one. No record named its maker or the time. Reopening used the saved import
  evidence and did not run the importer again. No script or plugin was found as a maker; the
  card leaves the older system's part of L64 open, and L176 finishes it.
- **L81 to L83 (card P):** a save stated one version; older code refused a newer save; a part
  the opening code did not understand was refused, not kept. A template's measured line height
  named the engine that measured it, and two versions of the save are refused for ever.
- **L59, L60 (card K):** no formula and no expression language. A data merge filled named places
  in the text from a file of at most 500 rows kept beside the save, exported once for each row
  and undid the row. A generated list was written into the text as stored words, in at most 5
  passes, and replaced a person's words there without warning (P8-710). A plan for refreshing
  linked data, with "local kept" and "conflict", was never wired to the document.
- **L56, L58 (card J):** a small picture of at most 32 KiB was kept in case a picture's bytes
  went missing; export refused a picture whose original could not be checked. Replacing a
  picture kept its place, caption link and crop choice. A new asset could be made from a stack
  of edits on a source picture.
- **L76, L84 (cards O, Q):** an approval was taken against a state and an engine. The older
  system's copy without history named the state's fingerprint, the engine and the approval.
- **L93 to L96 (door card 3):** one request could be tried on a copy. One way in judged a whole
  group on a copy and wrote nothing when any member was refused; the others kept what came
  before a refusal. A group could not hold a group. The newer engine had no groups.
- **L100 to L102 (door card 5):** no AI tool was built; its proposal was a draft. Outside tools
  drove the older system through the same ways in as its window. A worker ran unattended jobs
  outside the document's process and changed no document. The newer window took at most 16
  steps from a command line. An importer that met a refused request stopped or went on, and the
  part result stood (P8-602).
- **L107 (shape card 1):** the older system was once built for WebAssembly by hand and gave the
  same layout fingerprint. A browser and a server that converted one length differently spent a
  record and an undo step on nothing (P8-140).

The text seam list (L126 to L150) is proposed and not yet answered. This list repeats none of
it: L139 (Typst source typed by an author), L140 (where fonts came from, and a missing font) and
L141 (how Typst's version was pinned, and the line height that named its engine).

## Script card 1: code that was not the program's own

- **L176.** List every place where the old system ran, or carried to be run later, anything not
  built into the program: a formula, a macro, an author's script, a plugin, a list of steps, a
  condition on a job, script inside an export. For each: who wrote it, whether it was a plain
  list of steps or could loop, branch and read the document, what ran it, and where (the
  program's own process, another process, a browser). If there was none, say so plainly and name
  the nearest thing. *Feeds C5, C7, O11, open 8, open 15.*
- **L177.** L139 asks whether an author could type Typst source. This asks what Typst source, the
  author's or the old system's own, could reach when it ran: a file, a Typst package (from
  inside the program, the disk or the network), a WebAssembly plugin, the date. Which of these
  did the old system close off, by what means, and which test held it? Which faults followed?
  *Feeds open 8, C7, S3, G6.*
- **L178.** What was the hand-run WebAssembly trial of L107 for, and what did it find could not
  be built or behaved otherwise there: files, the clock, threads, random numbers, the size of
  memory? Did the old program ever hold a WebAssembly runtime to run other code? If so: which
  runtime and version, what limits on memory and steps, and what passed in and out.
  *Feeds C7, F3, H14, section 19 (outside code confined).*
- **L179.** Door card 5 names a draft proposal on AI authoring and defined formats, kept among
  proposals on plugins. List the old notes that propose plugins, scripts, shared packages or a
  plugin platform. For each: its status (authorised, draft, rejected), the kinds of plugin it
  names, the language or runtime, what a plugin might reach (files, network, clock, the
  document), and the reasons it records for and against. Was any of it tried, and with what
  result? *Feeds O11, C7, G5, open 8, open 15, open 16.*

**Must not hold:** a note copied out at length; a view on open ruling 8 or 15. **Numbers as:**
whole counts; versions as written.

## Script card 2: what a run could reach

- **L180.** List every outside program the old system started. Card G names one that made
  pictures during a PDF import (P8-775); door card 5 names others in the PDF audit. For each:
  how it was found on the machine, what it was handed and what came back, any limit on its time
  or output, and what happened when it was missing, failed or was another version. Was its
  version saved with its result? Did reopening, saving or exporting start it again?
  *Feeds C7, C8, C9, O8, O11, G6.*
- **L181.** The worker for unattended jobs opened a checked snapshot and wrote only below one
  folder (door card 5). What held it to that folder: a check on each path, the operating system,
  or only its own code? What could a job read? Give every limit on a job as set in code (time, a
  lease, size of output, count of tries) and what happened at each. After a fault, a panic or a
  job cut short, what was left on disk, and what was reported, where?
  *Feeds C7, C9, H7, O11, R10.*
- **L182.** Which saved or exported results took in the clock, the machine's name or settings,
  the environment or a random source: a date in an export, an identity, a file name? Which code
  asked the network for anything, and when? Shape card 1 names a test of six changed
  environments; what did it change, and what else held this? Which faults made a result differ
  between runs or machines for these causes? *Feeds C7, C8, G6, E4, X5.*
- **L183.** Which acts needed a grant, a key, a token or an approval before they ran: control of
  jobs, the export that passes over a blocking refusal (door card 5), an approval of a state and
  an engine (card O)? For each: who gave it, in what form, what it covered, when it lapsed, and
  where it was recorded. Could a tool give itself one? Which faults let an act run without one,
  or on a stale one? *Feeds C7, R2, O9, V6.*

**Must not hold:** a key or token from a real run; a path on the old machine. **Numbers as:**
limits as set in code, with their measures; whole counts.

## Script card 3: what a run left in the record

- **L184.** Card L found no record that named its maker. For each maker, what was kept of its
  inputs: the source file's fingerprint, its options, the row of data, the maker's version?
  Where: in the journal, in a file beside the save, or nowhere? From the saved project alone,
  could a reader tell which changes one run had made, and from what? Cards G and L answer for
  the newer PDF import. *Feeds O2, C8, R2, E4.*
- **L185.** The older system kept records beside the document: jobs, approvals, deliveries,
  merge runs and the file of rows. For each: what it held, whether the state's fingerprint or
  any seal covered it, and whether it went with the document on a save under a new name, a copy
  or the copy without history (card Q). What happened when it was lost, or older than the
  document? Did the document ever need one to open, show or export? *Feeds O3, G4, O4, R12.*
- **L186.** Known limits on a run are 16 steps, 5 passes and 500 rows. Which runs had no limit
  on steps, records made or memory used, and which faults followed: a run with no end, a journal
  grown too large? When a run failed, where did the author meet the fault: in one reply only, in
  a stored report, in the document? Was a failed run's part result marked as such anywhere but
  the reply (P8-602)? *Feeds C9, C5, R10, H7.*
- **L187.** Which makers could be run again over their own earlier result: a second import of
  one file (P8-195), a settle, a merge, a design applied twice, a picture's edits worked again?
  For each: was a second run on unchanged inputs judged to change nothing, with no record made
  and no undo step spent, and which test held it? Which faults made a second run double, shift
  or refuse? *Feeds C8, C9, O8, R1.*

**Must not hold:** a real file of rows or a real job's output. **Numbers as:** whole counts;
steps in order.

## Package card 1: extra data, and features built for one kind of user

- **L188.** What reasons do rows P8-641 and P8-646 and the notes give for refusing an unknown
  field and a key given twice? Which fault had come of such a field being let through, dropped
  or given a default? Did any reader, in either system, ever keep data it did not understand and
  write it back? *Feeds D8, F6, O4, X14.*
- **L189.** The older document held features made for one kind of user: lessons, terms, class
  sections and a calendar for teaching; a screenplay import; a brand; workflow jobs. For each:
  count its kinds of request and its saved tables, and say how many of the 77 versions of the
  save it caused. Could a build without the feature have opened such a document? What do the
  notes say on keeping such features inside the document or outside it?
  *Feeds G5, G7, O1, O4.*
- **L190.** For the family history prototype of card G: what was its own snapshot format, and who
  wrote the snapshot? What did the prototype do with a document: read it, show it, change it,
  write anything back? What did it need to be present on the machine? What did its notes promise
  that was not built? *Feeds G7, O4, O11, O2.*

**Must not hold:** a family's data; names of saved fields beyond a count. **Numbers as:** whole
counts.

## Package card 2: what a document needed that was not inside it

- **L191.** What did opening, showing, editing, saving and exporting need from outside the save:
  an outside program, a colour profile, the file of rows, a setting? Card J answers for linked
  pictures, and L140 asks for fonts. For each thing that was missing: was the document refused,
  opened with a stand-in, or opened whole? Give the words. Did a save made in that state, or
  with a font missing, drop, replace or change anything stored? *Feeds O4, X14, G6, R9.*
- **L192.** What did the old programs keep on the machine outside any document: settings, a list
  of recent files, caches, fonts, anything fetched? Where was each kept, and did a document
  open, look or export differently because of it? How did tests keep away from the machine's
  real settings? Was there an installer, or any step that asked the network on first run?
  *Feeds O9, G6, X5, X14.*
- **L193.** List every case where something poorer stood in for the real thing: the small
  picture of card J, a carried preview, a scaled copy for the screen, a vector drawing kept as a
  rendered picture (card G). For each: was it shown, printed or exported in place of the real
  thing, was the author told, and was it ever saved over the real thing? Give the tests and the
  faults. *Feeds O5, O8, O4, R10.*
- **L194.** For the asset made from a stack of edits (card J): was the made asset saved, or made
  again on opening? When made again, could its bytes differ from the saved ones, and what then?
  Card J cites a rounding kept unchanged so that no figure would be stranded. Which of the two
  did print and export use? Could the document be shown and printed where the code that made
  the asset had changed? *Feeds O5, O8, C8, O6.*

**Must not hold:** a real picture. **Numbers as:** bytes; whole counts.

## Package card 3: shared files, versions, regeneration and tests

- **L195.** The older window brought in a library of templates, one request for each entry
  (P8-243). What was a library: one file or several, what it held (designs, styles, colours,
  fonts), who could make one, and could it be looked over before it was brought in? Did it state
  a version, or what it needed? What happened on a clash of names or identities with the
  document? Did the document need the library afterwards? What did bringing in a changed library
  a second time do (shape card 1 names a fingerprint that differed)?
  *Feeds O9, G7, O4, open 16.*
- **L196.** How did an outside tool learn what it could ask of the old system: a written list, a
  file made from the code, or only by reading the code? Did that list carry a version? When a way
  in was renamed, removed or changed its form, what broke in the tools, and how was it found
  (P8-650 lists the senders)? The acceptance tool marked some steps as having no way in; how
  many, and of what kinds? *Feeds O9, O11, open 16, code standard section 9.*
- **L197.** Which stored results named the version of what made them? Known: the template's line
  height (card P; L141 asks more), an approval's engine (card O), the outer-box method (L108).
  List the others.
  When a result's maker had changed by the time it was opened, was the result kept, made again
  without a word, refused, or offered to the author? Which faults came of a result silently
  made again? *Feeds O8, C8, R8, X14.*
- **L198.** List every place where the old system made content again over content a person could
  have changed: a generated list (P8-710, P8-712, P8-713), a design applied to a story already
  designed, a second import, a merge. How did each tell a person's change from its own earlier
  output: a fingerprint (as for card G's imported shapes), a kept last value, a mark, or
  nothing? What did it then do: replace, refuse or offer? Give the words. *Feeds O7, O6, D15.*
- **L199.** Which tests carried a document from one build, machine or clean folder to another
  and back, and what did each compare? Which proved that every stored field survived an open and
  a save, walking all fields and not a sample (card O names one for templates, after P8-36)?
  Which passed only because the prepared document lacked the thing at risk? Which faults on
  plugins, jobs, libraries, outside programs or versions, in the ledger or the notes, are not
  named above? For each: the numbers, the trap, and the test that caught it or that none did.
  *Feeds X14, X6, X8, X9.*

**Must not hold:** advice on a package's form. **Numbers as:** whole counts; versions as written.

## Considered and left out

- **How a request was checked, tried and grouped, and what a refused group left.** Door cards 2
  and 3 (L89 to L96). The first script's trial run and grouped edit are built on those answers.
- **What a record held, the save's versions, and parts the opening code did not know.** Cards L
  and P. L176 and L184 only finish what card L left open of L64.
- **Formulas (C4).** Card K found no formula in either system. Step 2.
- **Reader interactions and script in an exported publication (C6, E2, E3, E6).** Step 13. L176
  asks only whether the old system carried any.
- **Live values (O10, open ruling 11).** Step 18. Card K found only the file of rows and a
  refresh plan that was never wired in.
- **What an importer kept or lost of a file, and a source's own numbers written back (I11).**
  Step 12. L180 asks only about the outside programs an importer started.
- **Writing and previewing a script in the app, and the selection as its list.** Step 10.
- **Whether an author could type Typst source; where fonts came from and what a missing font
  did; how Typst's version was pinned.** L139 to L141 of the text seam list. L177 asks only what
  Typst source could reach, and L191 only whether a save then changed what was stored.
- **Signing a package or a save (V8, open ruling 10); the AI connector.** Step 18.
- **Timings of runs and jobs.** B3 and P5 trust no figure from the old machine.
- **Which language, runtime, grant or package form the new parts should use.** Open rulings 8,
  15 and 16 are the owner's. A seer reports what was, not what should be.

## Open rulings that hold up these steps

The guide's table (section 24) sets rulings 8 and 15 against step 5 and ruling 16 against step 6.

- **8.** Whether anything besides WebAssembly runs in the app. L177 to L179 bring the old facts,
  with L139 of the text seam list.
- **15.** What language an author writes a script in, chosen by writing the first script of C5
  in each candidate. L176 and L179 say whether the old system or its notes ever named one.
- **16.** The form of a package file, and how its versions and needs are declared. L195 to L197.
- **11** is set against steps 3 and 18 and bears on O10 only. Nothing here waits on it.
- C5, C7, C9, O5 to O9, O11 and X14 are labelled proposed, and G7 and O4 ruled in outline. Both
  steps are built on the door, so G2, also proposed, comes first.

## Gaps noticed in the guide

These are for the lead and the owner. The brief writer may not edit the guide.

**Already raised.** `docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`, written the same day
and not yet ruled, sorts the blind read's findings on these steps (4.2, 5.1 to 5.4, 6.1, 6.2
and 10.1) and lists ten gaps for the script host and package briefs. They cover: the
question and answer between the door and the script host; a failed run and the journal; where a
project keeps a script; grants; the word "script"; the first script's list; a preview and the
run that follows; the installer and what an installation is; what the first package holds; and
X14 in the Deep gate. A plugin's own journal (blind read 3.6) is item 12D of
`RECORD_GUIDE_GAPS.md`. None of these is repeated below.

Seven more were met while writing this list.

1. **Who the actor of a script's records is (R2, C5, O2).** A script's changes come back
   through the door as ordinary records in one grouped edit. The guide does not say whether
   their actor is the script, its package or the person who ran it, or whether O2's "results"
   are those records alone or something kept besides them.
2. **A run that does not end (C7, C9).** C9 covers a failed or missing script. No rule limits a
   run's time, memory or count of changes, or says what the author sees at the limit.
3. **What "sealed off" leaves out (C7, section 9).** C7 lists files, the network and the clock.
   It does not name a random source, the machine's own facts (its language, its count of
   cores) or other projects open at the time. Section 2 does not define "sealed off".
4. **A script cannot reach the named rounding (G1, N3, A6).** Door gap 1 of the triage has a
   caller that works in doubles round first, by the named rounding of Numbers. A script is
   sealed off and may use only what the script host hands it. No rule says the host offers
   that rounding, so a script's own rounding would have no name and report no loss.
5. **Two pieces of outside code with no ruling (H14, section 19).** Open ruling 15 covers the
   author's language and open ruling 8 what else may run. Neither names the WebAssembly
   runtime the script host holds, or the tool that turns an author's source into WebAssembly.
   H14 asks a ruling and a pinned version for each, and the guide does not say which part
   holds the second.
6. **An upgraded package and its earlier data (X14, O8, O4).** X14 repeats the trip after an
   upgrade. No rule says what an upgraded package may do to extension data its earlier
   version wrote, or what an earlier version does when it meets data a later one wrote.
7. **A sealed-off script's own journal (O3, C8).** C8 applies O3 to a script. A script with no
   files has nowhere to keep a working history of its own, and no rule says the script host
   keeps one for it.
