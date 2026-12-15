# The package return trip: the brief for step 6

**Draft 2, 2026-12-10. Proposed; not ruled, except the cross-brief rulings it cites.** Step 6 of the
build order is the package return trip (X14), with one small package, the command-line tool and the
XHTML writer. Community packages are a product principle he has ruled in outline (G7, O4). One
reader took the eight unruled briefs together (`docs/reviews/BRIEFS_CROSS_READ.md`, "the
cross-read"), and the owner then ruled twelve cross-brief choices on 2026-12-10
(`BRIEFS_RULING_SHEET.md`; "question 3" is its third). This draft follows both by the smallest
change in each place; section 9 lists the changes. Where it says **ruled 2026-12-10**, that sheet or
the guide rules the point. Everything else is proposed, and nothing is built before he rules. No
second opinion (W4) or blind read yet.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L188 to L199 are
look-backs in `SCRIPT_HOST_LOOKBACKS.md`, answered by cards Package 1 to 3
(`docs/lessons/LESSON_PACKAGE_1.md` to `3`); cards Script 1 to 3 answer L176 to L187; "list gap 6"
is a gap at the end of that list. "The triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`, and "finding 6.1" is a finding of
`docs/reviews/GUIDE_BLIND_READ.md`. "The host brief" is `SCRIPT_HOST_BRIEF.md`, draft 2, written
beside this one; its words (run, script text, sealed off, input, grant, preview, interface) are used
as it defines them. The neighbouring briefs are not ruled. Each is cited by subject as well as
number, and always by name; a label with no brief's name is this brief's own. Read for this draft:
the door and Record briefs' draft 3 and the Document brief's draft 4.

**Words.** These are not in guide section 2 and would go there first (H10). An **installation** is
one folder, named to the program when it starts, that holds the packages installed there. To
**install** a package is to put its file in that folder; to **remove** it is to take that file out.
The **declaration** is the first part of a package file: what the package is, what it needs and what
it holds. A **need** is a thing a package states it cannot work without. To **make** a package is to
write its file; to **inspect** one is to read its declaration and parts and change nothing. To
**take** a style is to bring it from a package into a project. A **package's object** is what O5
calls a specialised object. **Hand-changed** work is anything a person last wrote. **Piece** and
**label** are the Document brief's words for one part of a thing's extension data and its two names.
"Ordinary Verity" is the guide's phrase: Verity on an installation without the package.

## 1. Decisions for the owner

Every item is **proposed**, with the recommended answer, the reason, the other choice and its cost.
Open ruling 16 holds up step 6 (section 24); it is decisions 1 to 3.

1. **Open ruling 16, first part: the form of a package file (O9).** Recommended: one file in the
   save file's own form: a row of parts, each a head, a body and the fingerprint of the body, in the
   one binary spelling of the Record brief's decision 7. The first part is the declaration. It lists
   every other part with its fingerprint, so the declaration's own fingerprint stands for the whole
   file and is the package's fingerprint. *Ruled 2026-12-10 (question 3):* a fingerprint is Record's
   operation and Verity's own SHA-256, so the installer asks for each there, through the door.
   Nothing is compressed, and no part holds a file name. Reason: no outside code and no second
   spelling. With no compression, no file unpacks to a thousand times its size; with no names
   inside, there is no path to check. The older worker had to check every member of an archive for a
   leading slash, "..", a backslash, device names and names alike but for case; the older importers
   bounded expansion at 1,000 to 1 (L181, L186). An old draft pictured "an archive with a manifest"
   and left the container open (L179). Cost: a package cannot be made or opened with an ordinary
   archive tool; the command-line tool makes one and prints one. Other choice: an archive such as
   ZIP, with a declaration in text. Cost: outside code by ruling (H14) or an unpacker of Verity's
   own, those checks, and a second spelling.
2. **Open ruling 16, second part: what the declaration states.** Recommended: exactly these, in one
   typed form with one spelling. The form's number, 1 at step 6. The package's name, which is also
   the first name on every piece of its extension data (Document brief, decision 25G). Its version.
   A title and a description for people. The maker's name, which is a claim (decision 14). Its
   needs. Its parts, each with its kind, name, length and fingerprint. For each script, the names of
   its inputs. The names of the styles it offers. A declaration with a field missing, unknown, given
   twice or of the wrong kind is refused, naming the field; nothing has a default. Reason: a
   declaration is read in order to decide, so a field nobody wrote must not pass. The older system
   let a stray field through and a saved slot could "open as something else, silently"; a key given
   twice was read as its last value while the checksum still agreed (P8-641, P8-646; L188). The old
   design library stated no needs and could not be looked over before it came in (L195). Other
   choice: keep unknown fields, as extension data is kept. Cost: a package made for a later Verity
   installs here and half works.
3. **Open ruling 16, third part: versions and needs.** Recommended, in four parts.
   - (a) *A package's version is one whole number from 1,* raised by its maker at each release. Two
     files with one name, one version and different fingerprints are different packages, and every
     refusal and record names the fingerprint too. Other choice: three numbers with a promise in
     each, such as 1.4.2. Cost: the promise is the maker's, and nothing checks it.
   - (b) *The version is the package's own,* not the save's and not the program's. The old design
     library carried the save's version and had to match it exactly, so every new save version ended
     every library made before it (L195).
   - (c) *Needs are a closed list.* At step 6 there are two: the lowest interface number its scripts
     need (host brief, Ask 1); and the grants its scripts need, which must be none, since no grant
     is built. A later step that adds a kind of need raises the form's number. A need for another
     package is left out.
   - (d) *An unmet need refuses the install by name,* saying what was found and what is wanted. The
     old worker's refusal for a wrong form number gave neither (L196).
4. **What a package may hold.** Recommended: a closed list of kinds of part. At step 6 there are
   three: the declaration; a script, as script text; and one example document, required by O9, which
   is a whole save file. *Styles* are offered from the example document by name and need no part of
   their own. *Assets* ride inside the example document; a part of their own comes with the first
   package that needs one. *Plugins:* of O11's three kinds, only a script exists at step 6. A data
   file comes with the importers (step 12) and a separate program with step 18. Each new kind raises
   the form's number, and a file of a higher form is refused whole, by name, as needing a newer
   Verity; nothing is half installed. Reason: the standard keeps out code for later; and each kind
   is proved when something can use it. Other choice: parts for assets, styles and templates now.
   Cost: three kinds with no package to prove them.
5. **The installer and an installation (finding 6.1).** Recommended: (a) the installer is an
   outside item with its own crate, begun at step 6 and run from the command-line tool. (b) An
   installation is one folder, named to the program when it starts. With none named the program has
   no packages and is ordinary Verity. *Who reads the name:* the door brief's Beg 7 says it. The
   folder must be known before the door is made, so the program first hands its arguments to one
   reader that the tool offers, which gives back the folder named by `--inst`, or none; the program
   makes the installer with that, and the door with the installer. Step 6 sets no default folder;
   where an author's installation lives is the window's choice (step 10). (c) The door learns of
   installed packages as it learns of the script host: a field in its starting parts, an answerer
   of two questions, "which packages are installed" and "the script text of this script in this
   package". The installer answers; the door's crate describes the questions. With each question
   the door hands the installer the way to ask for a fingerprint, so none is asked before there is
   a door. Reason: X5 bars a test from the machine's real settings. Old tests once wrote into a
   person's real settings, under a comment that said they owned "nothing durable" (P8-289; L192).
   Other choice for (b): a default folder in the user's own data now. Cost: a test or a tool run
   that forgets the option changes the real machine.
6. **What installing does, to a project and to the journal.** Recommended: nothing to either.
   Installing checks the file (decision 13) and copies it whole into the installation's folder,
   under a name worked from its fingerprint. It changes no project, adds nothing to any journal,
   works no script and asks no network (G6, C8). The same file again is "nothing to do". Another
   version of a name already installed is refused by name unless the caller asks to replace it.
   Reason: O9 says a package "installs on the machine". The old system had no installer, and its
   packed program once worked only on the machine that built it: "nothing caught it because no gate
   runs the package" (L192). Other choice: install into a project, as a record or as a part the save
   file carries. Cost: a document then brings code with it. An old note called a pasted script
   "executable supply chain", and another listed scripts hidden in templates among the things to
   keep out (L179).
7. **What using a package does, to a project and to the journal (O2, C8, D13).** Two acts. Each is
   an ordinary grouped edit through the door, previewed by a trial run: one record, one undo step.
   - (a) *Running a package's script* is a run as the host brief has it. Its record is given the
     package's name, version and fingerprint.
   - (b) *Taking a style* makes, in the project, a style with the offered style's name and every
     format it states, with the styles it is based on. A name the project already holds with the
     same formats is "nothing to do". With other formats it is refused by name, unless the author
     asks to replace his own; the preview then says how much text points to it.

   After either, what was taken is the project's own, and the project needs nothing from the package
   (O4). Reason: the old library brought in one entry for each request, and of 12 designs 1 arrived
   (P8-243). Its "Adopt (overwrite)" replaced a style without saying how many things used it. A
   style once lost its weight, slant, language and kind on its way into a library, and both sides
   read "current" (P8-464; L195).
8. **A package's object, and who owns what (O5, O6).** Recommended: a package's object is two
   groups, one inside the other. The **outer group** is the author's: its six, anchor, description,
   place in a reading order, relations and caption are Verity's side of O6. The **inner group** is
   the package's: it carries the package's settings as pieces under the package's name, and holds
   the ordinary objects that are the rendition. A package's script reads and writes the bytes of its
   own package's pieces only. An object is recognised by its label, a stored name, never by making
   its result again and comparing. Reason for a group: there is then no kind of object ordinary
   Verity cannot open, so O5's "every result" holds by form (triage, finding 6.2). The old picture
   made from a stack of edits was found again by working the stack afresh and matching bytes; one
   change of rounding, for one afternoon, left figures on a picture their stack no longer described,
   with no word (L194). **Reason for two, changed from draft 1:** a piece is part of its thing's own
   values, beside the six and the anchor, and a record names no single piece (Document brief, Gen
   12; Record brief, Lst 2). With one group, an author who moved his scale bar would have written
   the package's settings too, and every later update would ask his word. With two, the line between
   the sides of O6 is a line between two things. Cost: an author can ungroup the object, and it is
   then ordinary objects for good; and each package's object is one group deeper. Other choices: one
   group, with step 6 comparing the piece itself in each write's earlier and new values, as the
   Record brief suggests; it too changes nothing saved. Not taken, since the same own values also
   hold the author's six and anchor, so the door would need two grains of "wrote" where one now
   serves. Or a kind of object of its own, as the equation has. Cost: the core learns a kind for
   every package.
9. **Hand-changed work, and another version (O7, O8; finding 6.2).** Recommended, as rules that can
   be walked over every kind of request (X8).
   - (a) *Nothing is made again unasked.* No opening, saving, copying, installing, replacing or
     removing changes a package's object. Only a run the author starts does, and he sees its preview
     first.
   - (b) *O7.* For each thing or list a package's script would write or remove, the door looks at
     the latest record in force that wrote it (door brief, Ltr 2). That is the grain: a thing's own
     values, its pieces among them, or one of its lists, unless the run only adds to that list. If a
     person wrote it, it is hand-changed. A run that touches hand-changed work is refused by name
     and lists each such target, unless the author has said he accepts replacing it; the preview
     lists them either way. Where the journal no longer says who wrote a thing, as after a clean
     copy, it counts as a person's.
   - (c) *O8.* The preview names, for each such target, the package version that last wrote it and
     the version that would write now, or says that the first is not known. It is read from what
     that record was given, which Record hands back to be shown and never to decide (Record brief,
     decision 14b). No version is compared in order to refuse an opening or an edit.
   - (d) Whether a rendition is of print quality, and so not a thumbnail (O5), is judged by a
     reviewer, not a tool.

   Reason: card Package 3 lists eight older cases of making content again, and finds that only a
   plan never wired in, and the newer engine's reopened page, ever put the choice to the person. A
   design applied again resized figures a person had sized by hand and showed only their count; a
   list wrote over "My own reading list" (L198; P8-710). Cost: (b) is a new check in the door; and a
   copy a person made, or anything in a clean copy, counts as his, so an update there must be
   accepted. Other choice: leave O7 and O8 to X14, and say X14 is a sample. Cost: two rules of
   "never" with nothing that walks them.
10. **An upgraded package and its earlier data (X14; list gap 6).** Recommended: (a) a piece's
    second name states the form of its bytes, such as "settings 1". A version that changes the form
    writes under a new second name, and still reads the old. (b) A script that meets a piece under
    its package's name with a second name it does not know stops, says the object was made by a
    newer version, and changes nothing. (c) Replacing a package changes no document: an object keeps
    its old piece until a previewed run rewrites it. Reason: the core then stores and compares no
    version, and an older package that meets newer data is harmless by form. The older reader met a
    newer file's extra field as damage, not as a newer file (P8-100; L188). Other choice: the core
    stores the writing version in the label. Cost: a third name on every label, and a core that
    compares versions it cannot understand.
11. **Without the package (O4): what a document needs that is not inside it.** Recommended: nothing.
    On an installation without the package a project opens, is edited, copied, saved, saved as a
    clean copy and exported, with no refusal and no question on the package's account. Every piece
    is kept byte for byte through all of these. Opening never reads an installation. The project
    stores no list of packages; a written read works out, from the labels, which packages' data it
    carries and which of those are not installed here. That is a notice, never a refusal. Other
    things a document may lack come at later steps, and each owes the same promise: a font (step 8),
    a linked file (step 12), a colour profile (step 13). Reason, from the cards: the older system
    refused a whole save when one listed picture file was gone, used or not. The old engine, with
    one picture's bytes damaged, refused every later save, so the author's other work could not be
    saved. A question at opening blocked every edit and every save until it was answered (L191). The
    old engine's import evidence dropped fields it did not know at the next save, with no word
    (L188). A build of the older system without its teaching feature could not have opened even a
    magazine (L189). Other choice: the project records the packages it uses. Cost: one more stored
    thing to fall out of step with the labels.
12. **Removing a package.** Recommended: removing deletes that package's one file from the
    installation's folder, and nothing else. It opens no project and changes none. Afterwards the
    installation behaves as one that never had the package (decision 11). Reason: an old draft's
    rule, that removing a plugin must not make ordinary content unreadable, and its test of removal,
    were never built (L189, L190).
13. **What is checked on install, and what is trusted.** Recommended. *Checked, before anything is
    written:* the file is a sound row of parts; the declaration reads; the form's number is one this
    program reads; every part is listed and every listed part is there, with its length and
    fingerprint; every limit holds; every need is met; each script's text is the ruled language and
    would start (host brief, Qst 3); the example document opens for reading with no finding; every
    offered style is in it. *Checked again at each use:* the installed file's fingerprint. *Not
    checked, because nothing at step 6 can:* who made the package; that its scripts do what its
    description says; that its rendition is of print quality. *What bounds a package's script is not
    trust:* it is sealed off, and it changes a project only through the door, as one grouped edit
    the author previews and can undo. Inspecting and installing work no script. Reason: the old
    import found its picture maker by a bare name on the machine's search path, and checked nothing
    about it (L180).
14. **What is left for signing (step 18; V8; open 10).** Left: any proof of who made a package; a
    key, where it is kept and what happens when it is lost; a list of makers an installation trusts;
    taking a package back once it is out; and finding packages anywhere but in a file the author
    already has (G6). Step 6 fixes one thing for it: a package has one fingerprint (decision 1), so
    a signature can later be a part of its own that signs it, with no change of form. Until then a
    package's name and maker are claims, and two communities can use one name; the installer names
    the fingerprint wherever two packages of one name meet.
15. **The one small package.** Recommended: a scale bar. It holds two scripts and an example
    document that offers one style. The script *make* adds a scale bar at a stated true length and
    scale. The script *update* finds scale bars by their label and remakes the inside of each from
    changed settings. Reason: it uses only what exists at step 6; it needs no rounding, because the
    scale is a stored ratio (T1, N4); it has settings to change on the way back; and it is the
    engineer's case of section 23. Version 2, for the upgrade leg, adds one setting and a new form
    of piece. Statements Bar 1 to Bar 5 give it in full. Other choice: a package of styles only.
    Cost: nothing for O5 to O8 to be proved on.
16. **X14 at step 6, the gate, and limits.** (a) At step 6 the trip opens, edits, copies, saves,
    makes a clean copy and exports XHTML; showing and printing join at step 14, when it is run again
    in full (triage, finding 6.1). Trp 1 to Trp 8 give the trip step by step: make, install and use,
    the second installation, the way back, hand-changed work, the upgrade, the removal, and what
    must be identical after. (b) The two installations of a test are two scratch folders the test
    names, and nothing is ever installed in the second (X5). (c) X14 joins the Deep gate at step 6;
    the measurer times the gate with it in, and the budget is ruled before the merge (B3). (d)
    Limits, each a choice that can be widened later:

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | A package file | 1,073,741,824 bytes | The Record brief's limit for one record |
    | Parts in one package | 2 to 1,024 | A choice |
    | Scripts in one package | 0 to 256 | A choice |
    | Styles offered | 0 to 1,024 | A choice |
    | A package's version | 1 to 9,007,199,254,740,991 | The Document brief's identities |
    | A name or a title | 1 to 200 Unicode scalar values | The Document brief |
    | A description | 0 to 10,000 Unicode scalar values | A choice |
    | Extension data | 16,777,216 bytes a thing; 536,870,912 a project | Document brief, 46 |

17. **Pointers, not decisions.** *Other parts:* 3.10 states what the door gains at step 6, in the
    form of its own table 4.14, and section 8 what this brief needs of each neighbour. *Guide
    wording that would follow:* section 2, the terms under "Words"; O2 ("the inputs name the package
    and its version"); O7 and O9, as the triage words them; step 6 in section 10; open 16 in section
    24.

### The ruling table

One line each; the reasons and the costs are above. **Nothing here is ruled but what is marked so.**
Items with no other choice have no row.

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | A package file's form (open 16) | The save's row of parts; one fingerprint | An archive |
| 2 | What the declaration states | Ten things; none unknown, none defaulted | Keep unknown fields |
| 3a | A package's version | One whole number, with the fingerprint | Three numbers |
| 3b | Whose version it is | The package's own | The save's |
| 3c | Needs | A closed list: the interface; no grants | An open list |
| 4 | What a package holds at step 6 | Scripts; an example document with styles | More kinds now |
| 5b | An installation | One folder, named at the start; no default yet | A default now |
| 6 | Installing, to a project and journal | Nothing; one file into the folder | Into a project |
| 7b | Taking a style | One grouped edit; a clash is refused by name | Replace unasked |
| 8 | A package's object | Two groups, the inner with pieces | One, pieces compared; or a kind |
| 9b | Hand-changed work (O7) | Refused unless accepted; each thing listed | Leave it to X14 |
| 9c | Another version (O8) | Named in the preview; never compared | Leave it to X14 |
| 10 | Data after an upgrade | A piece's second name states its form | A version in the label |
| 11 | Without the package | Nothing is needed; pieces kept; a notice | A stored list of packages |
| 15 | The one small package | A scale bar: two scripts, one style | Styles only |
| 16a | X14's legs at step 6 | All but showing and printing | Wait for step 14 |
| 16d | Limits | The table in decision 16 | Other numbers |

**Which rulings only he can answer.** Decisions 1 to 3: open ruling 16 is his. 4: what a community
may ship at first. 5b: where an author's packages live. 6: whether a document may ever carry its
package with it. 9b: whether unknown history counts as a person's. 14: what is promised about trust
before signing exists. 15: which package is the proof. The rest follow from O1 to O9 and from the
host, door and Record briefs, and a second opinion can test them.

**Ruled with another brief, once for both.** 1 with the Record brief's 4.17 (a row of parts that is
not a save); 5c with the door brief's decision 12 (the hand-off at the start); 9b with the door
brief's Ltr 2; 9c with the Record brief's decision 14b.

**Where this brief leans on what is not ruled.** O5 to O9, O11 and X14 are proposed, and G7 and O4
are ruled in outline. Beyond them and those pairs: the Record brief's decisions 7 (the row of parts)
and 11 (a clean copy keeps extension data and drops what was given); the Document brief's decisions
17 (styles), 25G (labels) and 46 (how much extension data), and its Idn 5 (a copy carries its
pieces); the door brief's decision 23 (accepting a preview); and the whole host brief. If any is
ruled the other way, the statements that cite it are redrafted.

## 2. What the parts hold, and what they do not

**The installer** (an outside item, begun at step 6): making, inspecting, installing, replacing and
removing a package file; the list of what is installed; and answering the door's two questions. It
uses the door only (section 9). **The first package** is not a crate: it is script text, a save file
and a written declaration, kept with the tests and made into a package file by the tool (section 2:
"A package's plugins are not crates in the workspace at all").

**Not in the installer, and why.** Reading and writing a row of parts, and every fingerprint:
Record, reached through the door. Running a script, sealing it off, its limits and its preview: the
script host. The grouped edit, the check for hand-changed work and what a caller reads about pieces:
the door. Styles, groups and pieces: Document. The command-line spellings: the tool. Signing: step
18.

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and requests are the planner's. The
fixed names of refusals are published (3.9).

### 3.1 The file and its declaration (decisions 1 to 4)

- **Pkf 1.** A package file is a row of parts in the save file's form: each part a head, a body and
  the fingerprint of its body. Nothing in it is compressed. No part holds a path, a file name, a
  time, or the name of a machine or a user.
- **Pkf 2.** The first part is the declaration. After it come the parts it lists, in the order it
  lists them, and nothing else. A part not listed, a listed part missing, or a length or fingerprint
  that differs from the declaration's makes the file unsound.
- **Pkf 3.** The package's fingerprint is the fingerprint of its declaration. Two package files with
  equal fingerprints hold equal parts.
- **Pkf 4.** At step 6 the kinds of part are three, numbered on from a save's four (Record brief,
  Rop 1): 5, the declaration; 6, a script, which is script text; and 7, the example document, which
  is a whole save file. There is exactly one example document.
- **Dcl 1.** The declaration states, each exactly once: the form's number; the package's name; its
  version; a title; a description; the maker's name; its needs; its parts, each with kind, name,
  length and fingerprint; for each script, its input names; and the names of the styles it offers.
- **Dcl 2.** A declaration with a field missing, unknown, given twice or of the wrong kind is
  refused, naming the field. No field has a default.
- **Dcl 3.** The names of a package, a script and a style are names by Document's rule. No two
  scripts of one package share a name. The version is a whole number from 1.
- **Dcl 4.** The needs are two: the lowest interface number the scripts need, and the grants they
  need. At step 6 a package that states any grant is refused.

### 3.2 Making and inspecting

- **Pack 1.** The tool makes a package file from a written declaration, one file of script text for
  each script, and one save file. The maker writes no length and no fingerprint; the tool works them
  out.
- **Pack 2.** Making applies every check of Ins 2. A file that installing would refuse is not made.
- **Pack 3.** The same inputs make the same bytes, on every machine and in every process.
- **Pack 4.** Making writes one file, which must not already exist, and changes nothing else.
- **Pack 5.** Inspecting prints the declaration, each part with its kind, name, length and
  fingerprint, and the package's fingerprint; and, for this installation, each need as met or unmet,
  and any installed package of the same name with its version. It marks the maker's name as a claim.
  It works no script and writes nothing.

### 3.3 Installing, replacing and removing (decisions 5, 6, 12 and 13)

- **Ins 1.** An installation is one folder, named to the program when it starts. With none named,
  every act on a package is refused (`no_installation`), and everything else works as ordinary
  Verity.
- **Ins 2.** Before anything is written, installing checks, in this order, and refuses under the
  first that fails: the file is a sound row of parts; the declaration reads; the form's number is
  one this program reads; the parts are as Pkf 2 says; every limit of decision 16 holds (a file
  past its own limit of bytes is not read at all); every need is met; each script would start (host
  brief, Qst 3); the example document opens for reading with no finding; every offered style is in
  it.
- **Ins 3.** Installing then copies the file whole into the folder, under a name worked from its
  fingerprint. The copy is written under another name and then given its own. Its bytes equal the
  given file's.
- **Ins 4.** Installing changes no project and no journal, opens no project for change, works no
  script and asks no network. It writes one file in the folder and nothing outside it.
- **Ins 5.** Installing a file that is already installed is "nothing to do".
- **Ins 6.** Where the folder holds another package of the same name, installing is refused
  (`name_installed`), naming both versions and both fingerprints, unless the caller asks to replace.
  Replacing puts the new file in place first, then removes the old.
- **Ins 7.** At the first question the door asks of it, and before each use, an installed file's
  fingerprint is checked. One that fails is not used and is reported by name. Two installed
  packages of one name, as a crash inside a replace can leave, are both reported and neither is
  used until one is removed (`name_twice`). A file in the folder that is no package is left alone
  and reported.
- **Rmv 1.** Removing deletes the one file of the named package, and nothing else. After an install
  and a remove the folder holds what it held before, byte for byte.
- **Rmv 2.** Removing opens no project and changes none. Removing a package that is not installed is
  refused by name (`not_installed`).

### 3.4 Using a package in a project (decision 7)

- **Use 1.** A package's script is run by naming the package and the script. The door asks the
  installer for the script text, so it knows for the whole run whose script it is (door brief, Ltr
  1). The run is then a run as the host brief has it: sealed off, with a trial and a preview, one
  grouped edit, one change record.
- **Use 2.** That record is given, besides the host brief's items, the package's name, version and
  fingerprint. Its actor is the script, under the script's name, entered on the roll as any script
  is (host brief, Rcd 1); what is given tells two packages' scripts apart.
- **Use 3.** A package's script may read, set, replace and remove a piece whose label's first name
  is its own package's name. It may read the label of every piece. From step 6 a script that belongs
  to no package may do so for no piece. A request for any other piece's bytes, or to set, replace or
  remove one, is refused by the door and ends the run (`piece_not_yours`). Deleting a thing takes
  its pieces with it and asks nothing here.
- **Use 4.** Taking styles is one grouped edit. For each style asked for, it makes a style of that
  name with every format the offered style states, and likewise each style it is based on, down to
  the example document's base style, which is not taken. A style based there is based on the
  project's own base style. A style the package does not offer is refused by name
  (`style_not_offered`).
- **Use 5.** A style the project already holds under that name, with the same stated formats and the
  same basis, is left as it is; if every style is so, the taking is "nothing to do". One that
  differs refuses the whole taking and is named (`style_differs`), unless the caller asks to
  replace. Replacing changes the project's style in place, so everything that points to it still
  does, and the preview gives the count of paragraphs and runs that point to it.
- **Use 6.** Every format a style can state crosses. A style taken into an empty project and read
  back equals the offered one, format for format.
- **Use 7.** The record of a taking names the session's actor. It is given the package's name,
  version and fingerprint, and the names of the styles. The tool asks for a taking with a trial
  first or without, and asks again for real what the trial showed (door brief, decision 23).
- **Use 8.** A request to run a script, or to take a style, of a package that is not installed is
  refused by name (`not_installed`), and nothing changes (C9).

### 3.5 A package's object: hand-changed work and versions (decisions 8 to 10)

- **Own 1.** A package's object is an outer group, and inside it, as a direct member, one inner
  group that carries at least one piece under the package's name. Its rendition is the ordinary
  objects the inner group holds. Nothing else marks it.
- **Own 2.** At the closing of a package's script's grouped edit, trial or real, the door takes each
  thing and list the run wrote: a thing made or removed, its own values with its pieces, or one of
  its lists. For each it finds the latest record in force and in reach that wrote the same (Record
  brief, Lst 2). If that record's actor is a person, or there is no such record, the target is
  hand-changed. A target the run itself made is not; nor is a list into which the run only puts
  things, since that replaces nothing. For a thing the run removes, any earlier write to it counts.
- **Own 3.** A run with a hand-changed target is refused (`hand_changed`), naming every such target,
  unless whoever started it passed the author's word that he accepts replacing them. Its preview
  lists every such target by identity, either way. A preview made with the word carries it, so
  accepting it needs no second word.
- **Own 4.** A preview names, for each thing or list the run would write, the package version given
  in the record that last wrote it (Record brief, Lst 4), or that none is known; and the version
  that would write now.
- **Own 5.** No opening, saving, copying, installing, replacing or removing writes to a package's
  object. Only a run does (host brief, Run 1).
- **Own 6.** No version, name or fingerprint of a package is ever compared in order to refuse an
  opening or an edit.

### 3.6 Without the package (decision 11; O4)

- **Ord 1.** On an installation without the package, opening a project, every change to it, a copy
  of any object in it, a save, a full copy, a clean copy and the XHTML export are done with no
  refusal, no finding and no question on the package's account.
- **Ord 2.** Every piece is kept byte for byte through each of those. A copy of an object carries
  its pieces and those of all it holds (Document brief, Idn 5), within the limits of decision 16
  like any change. Deleting a thing removes its pieces, and an undo brings them back, byte for byte.
- **Ord 3.** Opening never reads the installation to build the document. One save file opens to the
  same document on every installation, and with none.
- **Ord 4.** A written read, `read-packages`, answers for a project: each package name found on a
  piece; the count of things that carry it; and whether that package is installed here, and at what
  version. It is worked out when asked and never stored.
- **Ord 5.** The XHTML of one state is the same bytes on every installation.

### 3.7 The first package (decision 15)

It rests on the Document brief's groups, rectangles, six and pieces, and is redrawn if those are
ruled otherwise.

- **Bar 1.** The package is named `scale-bar`. Version 1 holds the scripts `make` and `update`, and
  an example document that offers one style, "Scale caption", and holds one scale bar.
- **Bar 2.** `make` takes a page, two offsets, a true length, a scale as a ratio, a count of
  divisions from 1 to 100, and words for a description. It adds one outer group at the offsets, with
  the words as its description. That group holds one inner group, whose two scale ratios are the
  scale. The inner group holds one rectangle for each division, at true size, and carries one piece,
  labelled `scale-bar` and `settings 1`, that holds the length, the scale and the count.
- **Bar 3.** Nothing is rounded. If the true length does not divide by the count exactly, the script
  stops and says so.
- **Bar 4.** `update` takes a list of scale bars, each named by its outer group, and new settings.
  In each it finds the inner group that carries the package's piece, and rewrites that piece, that
  group's scale ratios and its rectangles; a new rectangle is put in before an old one goes, since a
  group is never empty (Document brief, Grp 4). It never writes the outer group's own values (its
  six, its anchor, its description), its list, its relations or its place in a reading order, nor
  anything outside it; a message says the description is the author's to bring up to date. A listed
  thing that holds no such group stops the run, by name.
- **Bar 5.** Version 2 adds one setting, whether the ends are marked, and writes pieces labelled
  `settings 2`. It reads `settings 1`; its `update` removes that piece and writes the new one in the
  same run. Version 1's scripts stop at a bar whose piece is `settings 2`, saying it was made by a
  newer version.

### 3.8 The trip (X14 at step 6)

A and B are two installations: two scratch folders the test names. Nothing is ever installed in B.
The fixture states what each leg needs and fails before the leg if it is absent (L199).

- **Trp 1. Make.** The package file is made twice from the same inputs: the bytes are equal (Pack
  3). It is inspected on A: nothing is written.
- **Trp 2. Install and use, on A.** The file is installed. In a new project the style is taken and
  `make` is previewed and accepted. The editor then, as a person: lists the bar's outer group in the
  reading order; adds a caption paragraph in the taken style, with a *caption of* relation; and
  anchors the outer group. Save file F1.
- **Trp 3. On B, without the package.** F1 is opened, and Ord 1 to Ord 5 are checked. The editor
  moves the outer group, changes the caption's words, copies the outer group and changes the taken
  style. Then: a save (F2), a clean copy (F3) and the XHTML. The pieces in the bar and in its copy
  equal F1's byte for byte, in F2 and in F3. F2 holds every record F1 held, with what each was
  given.
- **Trp 4. Back on A.** F2 is opened and `update` is previewed for the bar and for its copy, with a
  new length. Both are recognised. The bar needs no word, though a person has moved, anchored and
  captioned it, because all of that is written on the outer group. The copy's inner group is listed
  as hand-changed, because a person made it (Own 2), and is updated on the author's word. Afterwards
  each outer group's identity, own values, relations and place in the reading order, and the
  caption's words and style, are as B left them; each piece holds the new settings; the inside is
  remade. Each run is one undo step, and one undo puts back exactly what B left.
- **Trp 5. Hand-changed work.** On A the editor changes one rectangle of a bar by hand. `update` is
  refused (`hand_changed`), naming that rectangle, and nothing changes. With the author's word it is
  done, and its preview had listed the rectangle. Run on F3, the clean copy, `update` names every
  target as hand-changed.
- **Trp 6. Upgrade.** Version 2 replaces version 1 on A. No project file changes by a byte. A
  preview of version 2's `update` on a version 1 bar names versions 1 and 2. It is accepted and
  saved (F4). Legs 3 and 4 are repeated with F4. On a third installation that holds version 1,
  `update` on F4 stops, names the newer version, and changes nothing.
- **Trp 7. Remove.** The package is removed from A. A's folder is as it was before the first
  install, byte for byte. Every read of F4 on A then equals the same read on B, and so does the
  XHTML.
- **Trp 8. What must be identical.** (a) Every save file, across an inspect, an install, a replace
  and a remove: no byte changes. (b) The package file given in, and its installed copy. (c) A's
  folder before the install and after the remove. (d) Every piece, across every act on B. (e) What
  the editor made and changed on B, across every `update` on A, apart from what he accepted. (f) The
  XHTML of one state, on A, on B and on A after the remove.

### 3.9 Refusals (R10)

A refusal is a returned value with four things: the part that owns the cause; a short fixed name;
what is in the way; and one sentence, made in one place by the owning part (**ruled 2026-12-10**,
questions 5 and 6; door brief, Ref 1 and Ref 2). The part, the name and what is in the way are
fields a program can act on. The part is `installer`, but for `piece_not_yours` and `hand_changed`,
which are the door's. Where two causes hold, the one higher in the table is named. A refusal of the
host, the door, Document or Record is passed on whole, under its own part and name.

| Refusal | Cause | In the way | Met in |
|---|---|---|---|
| `no_installation` | No installation was named to the program | Nothing | Ins 1 |
| `package_unsound` | Not a sound row of parts, or not as declared | The part | Pkf 2, Ins 2 |
| `declaration_unreadable` | A field missing, unknown, twice or wrong | The field | Dcl 2 |
| `package_newer` | A form's number this program does not read | Found, wanted | Ins 2 |
| `package_limit` | A limit of decision 16 is passed | The limit | Ins 2 |
| `need_unmet` | A need is not met | The need; found, wanted | Ins 2 |
| `grant_stated` | The package states a grant | The grant | Dcl 4 |
| `script_would_not_start` | A script is refused by the host | The script; that refusal | Ins 2 |
| `example_unsound` | The example document does not open clean | That finding | Ins 2 |
| `style_not_offered` | A style not in the example, or not offered | Its name | Ins 2, Use 4 |
| `name_installed` | The name is installed already | Both versions, fingerprints | Ins 6 |
| `name_twice` | Two installed packages have one name | Both fingerprints | Ins 7 |
| `not_installed` | The package named is not installed here | The name | Rmv 2, Use 8 |
| `style_differs` | The project holds that name with other formats | The style | Use 5 |
| `piece_not_yours` | A script asks for a piece not its package's | The thing | Use 3 |
| `hand_changed` | A run would write what a person last wrote | Each target | Own 3 |
| `working_fault` | A branch no input can reach | Nothing | Below |

The sentences, in the table's order, proposed until he writes them: "No folder of packages was
named." "This file is not a sound package." "The package's declaration cannot be read." "This
package needs a newer Verity." "This package is larger than Verity allows." "This package needs
something that is not here." "This package asks for leave that no package can have yet." "A script
in this package would not start." "The example document in this package does not open cleanly."
"This package does not offer that style." "Another package of this name is installed." "Two packages
of this name are installed." "This package is not installed here." "The project has a different
style of this name." "A script may use only its own package's data." "This would replace work that a
person did by hand." "Verity reached a point it should never reach."

A branch of the installer that no input can reach returns `working_fault` under the part
`installer`, and never a made-up value (**ruled 2026-12-10**, question 5). `name_twice` is also the
name of one of the Document brief's broken states; the part tells them apart.

### 3.10 What the door gains at step 6

Stated in the form of the door brief's table 4.14, as its decision 33 asks, and ruled with this
brief. No request here has a written form.

| Kind of request | Session | Names a state | Outcomes |
|---|---|---|---|
| Read a package file; write one | None | No | Done; refusal |
| Open the save inside a package file, for reading | Starts one | No | Done; refusal |
| What is installed here; the fingerprint of some bytes | None | No | Done |
| Run a package's script, by the two names, for real or as a trial | Yes | Yes | All three |

- **Dor 1.** *The check for hand-changed work,* at the closing of a package's script's grouped edit
  (Own 2, Own 3). The request to run one carries whether the author accepts replacing.
- **Dor 2.** *Two written reads.* `read-piece`, with the fields `thing`, `package` and `data`,
  gives one piece's bytes and counts the thing as read; from a script it is judged by Use 3.
  `read-packages`, with no field, is Ord 4's and counts nothing; a script may not ask it, since
  what is installed is a fact of the machine (host brief, decision 4a).
- **Dor 3.** *New fixed lines,* each written once for each thing it lists: `piece`, bytes;
  `carried`, a package's name, a count, and the version installed here or `none`; `installed`, a
  name, a version and a fingerprint; `hand-changed`, a target; `last-written`, a target, the version
  that wrote it or `none`, and the version that would; and `replaces`, `yes` or `no`.
- **Dor 4.** *New causes of the door's:* `piece_not_yours` and `hand_changed`. *New part:*
  `installer`. *New things in the way:* `field`, the name of a field; and `file-part`, the number
  of a part of a package file, from 1. `found` and `wanted` are the door's from step 4 (its Cli
  23), and give the version installed and the one offered for `name_installed`. A name is the host
  brief's `name` (its Gan 3).
- **Dor 5.** *New commands of the tool:* `make-package`, `inspect`, `install` and `remove`, which
  take no save file; and `take-style` and `packages`, which take one. `run-script` gains
  `--package`, in place of a script's file, and `--replace-hand-changed`. `--inst` names the
  installation; `install` and `take-style` gain `--replace`.

## 4. The four questions (A6), and one session (A7)

1. **What goes in the journal?** Making, inspecting, installing, replacing and removing a package
   put nothing in any journal. Using one puts in one change record for each run that changed
   something, with a roll record before a script's first, and one for each taking of styles, each
   given the package's name, version and fingerprint. No record and no stored thing lists the
   packages a project uses.
2. **Where does it round?** Nowhere. The installer computes no number a document stores. The first
   package's arithmetic is exact, and its scale is a stored ratio (Bar 2, Bar 3).
3. **What shows before it settles?** Nothing. An install is whole or absent. What an inspect shows
   of the maker and the description is marked as a claim.
4. **What does its cache depend on?** One kept answer, never saved: the list of installed packages,
   with each name, version and fingerprint. It depends on the bytes of the files in the
   installation's folder, and is built at the first question after a start, and again after each
   install, replace and remove.

**A7.** Two people meet these parts through the command-line tool. The new commands are examples for
the planner to fix, in the door brief's order: the command, then the save file where it takes one,
then the rest. State names are shown as record numbers. Each item gives what is done, what is seen,
the exit result, and what the files then hold.

1. **A maker makes the package.** She has a project `bars.verity` with the style "Scale caption" and
   one scale bar, two files of script text, and a written declaration `scale-bar.txt`. `verity
   make-package scale-bar.txt --out scale-bar-1.vpk`. Sees: "Made scale-bar-1.vpk: scale-bar,
   version 1. 2 scripts; 1 example document, offering 1 style. Fingerprint 9f2c..." Exit 0. Her
   project is unchanged.
2. **An author, on another machine, looks before installing.** `verity inspect scale-bar-1.vpk
   --inst packs`. Sees the declaration, with "Maker: a claim, not checked", "Needs interface 1: met"
   and "Not installed here". Exit 0. Nothing was written.
3. **Installs it.** `verity install scale-bar-1.vpk --inst packs`. Sees: "Installed scale-bar,
   version 1. No project was changed." Exit 0. The folder `packs` holds one file more.
4. **Uses it in his own project,** at state 12, where he is actor 1 and the last identity made is
   30. `verity take-style report.verity "Scale caption" --package scale-bar --inst packs --at opened
   --actor 1`. Sees: "Done as one undo step. Made style 31. State 13." He previews `make` and
   accepts the preview: `verity run-script report.verity make page=5 ... --package scale-bar --inst
   packs --at opened --actor 1 --trial --preview p1`, then `verity accept report.verity --file p1`.
   Sees: "Done as one undo step. Made 32 to 37. The script was not run again. State 15." Holds:
   record 13, the style, made by him; record 14, which enters the script "make" on the roll; and
   record 15, the run. 13 and 15 are each given "scale-bar", version 1 and its fingerprint. The bar
   is its outer group, [37]. He captions it by hand.
5. **Removes it.** `verity remove scale-bar --inst packs`. Sees: "Removed scale-bar, version 1. No
   project was changed." Exit 0. He opens his project: the bar, its caption and the style are there.
   `verity packages report.verity --inst packs` shows: "scale-bar: 1 thing carries its data. Not
   installed here." He tries `update`: "Refused: This package is not installed here. scale-bar.
   installer, not_installed. Nothing changed." Exit 1. He moves the bar and exports XHTML as usual.
6. **Installs it again and updates the bar.** `verity run-script report.verity update bars=37 ...`,
   as a trial. The preview reads: "Would rewrite the inside of bar 37, last written by scale-bar
   version 1, with version 1. Hand-changed: nothing. Would enter the script update on the roll." He
   accepts. The bar's place and caption are as he left them.

## 5. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here. "Older" is the
older system and "newer" the newer engine, as the cards name them.

- **Package 1: L188.** An unknown field and a repeated key were refused because a file nobody wrote
  could "open as something else, silently" (P8-641, P8-646). One reader dropped such data: the newer
  import evidence read past unknown fields in its inner levels, and the next save sealed the loss
  in. Trap: an old file made by today's writer changes when the writer does, so tests on it stay
  green (P8-42). Here the two rules are kept apart: a declaration refuses (Dcl 2), and a piece is
  carried unread (Ord 2). Tests: each field of the declaration removed, repeated and misspelt; a
  piece under an unknown name carried through every act of Ord 1, for every kind of thing that can
  carry one, the copy for every kind of object (X8); a version 1 package file kept as bytes once
  released, never made again.
- **Package 1: L189.** Features for one kind of user lived inside the older document: 18 of its 125
  kinds of record, and 9 of its 77 save versions. Every save wrote their tables, empty or not, so a
  build without them could not have opened a magazine. An old note's test for a plugin: it adds no
  kind, no table and no version, or it is "a core change wearing a plugin's name". Tests: the table
  of kinds, and the save's form number, are the same with any package installed and with none; Ord
  3.
- **Package 1: L190.** The one old plugin was a browser prototype apart from both systems. Its plan
  promised a chart placed in a document as ordinary shapes, surviving with the plugin gone; that was
  not built. Test: Trp 3.
- **Package 2: L191.** What the cards found when a needed thing was missing is in decision 11. One
  more trap, on the way back, found by reading: a file saved on a machine that lacked a font, opened
  again on one that had it, showed the refusal first; no test covered it. Tests: Trp 4 compares A
  after the trip with what B left, thing by thing; Ord 1; Ord 2 with a save made on B and opened on
  A.
- **Package 2: L192.** The older system kept settings on the machine. Its tests wrote into a
  person's real settings, under a comment that said they owned "nothing durable"; it was found only
  when a list was emptied on purpose and no test failed (P8-289). More than 230 working folders were
  left behind. Tests: every package act with the installation unnamed is refused (Ins 1); a walk of
  the scratch folders shows that an act wrote only what Ins 4 and Rmv 1 allow; Trp 8c.
- **Package 2: L193.** Wherever something poorer stood in for the real thing, it was for the screen,
  and it was never saved over the real thing. Trap: the label saying so was left off when the
  picture was small. Here a rendition is the stored thing itself. Test: Ord 5.
- **Package 2: L194.** A picture made from a stack of edits was saved, and found again only by
  working the stack afresh and matching bytes. A change of rounding made on 2026-09-04, and taken
  back that afternoon, left figures on a picture their stack no longer described; the first test
  written for it passed with the fault in place. Tests: Own 1 and Trp 6, where version 2 would draw
  other shapes and the bar is still recognised; a planted fault that recognises by remaking.
- **Package 3: L195.** Two older things were called a library. The design library was one file with
  no needs stated and no way to look it over; its version was the save's, so each new save version
  ended it; and of 12 designs once brought in, 1 arrived (P8-243). The machine's libraries replaced
  a clashing style without saying what used it, and a style lost its weight, slant, language and
  kind on its way into a library while both sides read "current" (P8-464). Tests: Pack 5; Use 4 to
  Use 6, with each format walked in each direction (X9); Use 5 with the count shown.
- **Package 3: L196.** An outside tool learned the ways in by reading the code; nothing it could ask
  carried a version. One tool printed "NOT MEASURED" for months after a reply changed its form
  (P8-654). The worker's forms did carry numbers, but a wrong one was refused without saying which
  was found or wanted. Tests: `need_unmet` and `package_newer` name both numbers.
- **Package 3: L197.** No single rule said what happened when a result's maker had changed: an
  approval was refused, a saved page was offered, a cached picture was made again without a word. An
  approval was compared with its program's build, so every build made it stale; the tests used a
  made-up engine with no build in it, and passed. Tests: Own 4 and Own 6, with a real second version
  of the package, not an edited name.
- **Package 3: L198.** The cases of making content again are in decision 9. Trap: the design tool
  froze its values when a design was picked, and put a stale margin back (P8-77). Tests: Own 2 and
  Own 3 for every kind of write; a preview is bound to its state (host brief, Prv 4).
- **Package 3: L199.** No old test carried a save from one machine to another, and none went there
  and back. Sixteen ledger rows are tests that passed only because the prepared document lacked the
  thing at risk. The every-field tests read their list of fields from the source; one whose rows
  were written by hand had none for two saved fields. Tests: the fixture rule at the head of 3.8;
  every walk here takes its list from a table, never from a count.

**Not fully answered.** None of the three package cards says so on its first line. Card Script 1
does, for L178, which bears on the host brief only.

**Answered "not found", so not asked again:** a package in the guide's sense, an installer, or a
plugin loaded by either system; a test that carried a save between machines, or there and back; a
test that a later build's kept data survives an older build; a version or a statement of needs on
the machine's libraries; any reader's note on why the newer engine refused or kept unknown fields.

## 6. Proofs these parts owe

**The proof of step 6** is X14, as legs Trp 1 to Trp 8. It joins the Deep gate at this step (B2). X1
to X10 and X12 apply, and each case cites its rule and its statement here. The trip is run again in
full at step 14, with showing and printing.

**X6, faults the tests must catch.** X14 and O4: a save that drops a piece it does not understand
while the artwork still looks right (the standard's own row); a copy that leaves its pieces behind;
an opening that reads the installation. O5: a package's object stored as a kind ordinary Verity
cannot open. O6: an `update` that writes the outer group's six. O7: a run that replaces a
hand-changed rectangle with no refusal; a preview that gives a count and no identities; a move of
the outer group that makes the inner one count as hand-changed. O8: a result made again at install
or at a replace; a preview that leaves out the earlier version; a version given that refuses an
edit. O9: an install that keeps going after a failed check; a declaration field given a default; a
file made with the time in it. R10: an installer's fault returned under another part. Use 3: a
script that reads another package's piece. Decision 12: a remove that leaves a file behind, or
touches a project.

**X8, each "never" walked over every item:** every act of Ord 1, for every kind of thing that can
carry a piece, its copies for every kind of object; every field of the declaration, for Dcl 2; every
check of Ins 2, each failing alone; every name in 3.9, its part, its name and what is in the way
checked as fields; every format a style can state (Use 6); every kind of write, for Own 2. **X9,
each direction alone:** making a file and reading it back; a style out of the example and into a
project. The made file is also compared with saved bytes a person has looked at (X7).

**X10, by repetition:** install and remove 100 times, after which the folder is as it began; legs 3
and 4 three times over, after which the pieces and the editor's work are as Trp 8 says.

**Cannot be proved until a later step:** showing and printing on B, and the full trip (step 14); a
package's object that needs an outer box or a line of text (steps 7 to 9); a package with an
importer, an exporter or an asset of its own (steps 12 and 13); two real machines, which a gate on
one machine cannot be; anything about who made a package (step 18).

## 7. Left out on purpose

- **Signing, keys, trusted makers, and taking a package back.** Step 18 (decision 14).
- **Finding, fetching or updating a package over a network.** G6; a package arrives as a file.
- **A package that needs another package; a need for a font.** Decision 3c; fonts come at step 8.
- **Parts for assets, templates, importers, exporters and separate programs.** Decision 4.
- **A document that carries its package inside it.** Decision 6.
- **A package's own journal (O3); grants for a package's scripts.** The host brief leaves both out,
  and a package that states a grant is refused.
- **A default place for an author's installation, and a panel to inspect and install in.** Step 10.
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 8. What this brief needs of its neighbours

- **Door, step 6.** What 3.10 states: room is left for all of it (its 4.14, Ltr 1 to Ltr 3).
  Offered: who reads `--inst` (its Beg 7), and the field for the installer (its decision 12).
- **Record, step 6.** To read and write a row of parts that is not a save; kinds of part 5, 6 and
  7; and to open for reading the save held inside one. Its 4.17 (Rop 1 to Rop 5) states all three,
  to be ruled with decision 1.
- **Record.** Nothing more. Offered: the fingerprint of any bytes (its Sea 4; ruled, question 3);
  who last wrote a thing or a list (its Lst 2); given items handed back to be shown (its Lst 4).
- **Document.** Nothing more. Offered: labels, pieces carried by a copy, and their limits (its
  decisions 25G, 27 and 46).
- **Host.** Its check of a script with no session (its 3.9). A run given the author's word on
  hand-changed work, and the preview's lines of Dor 3: the host passes both on and reads neither.

## 9. Changes from draft 1

Numbers and labels are kept; 3.10 and Dor 1 to Dor 5 are new. C, T, N and S are the cross-read's.

- Question 3, T9, whose fingerprint: Record's, with Verity's own SHA-256; decision 1.
- Question 5, C3, T16, `working_fault`: 3.9, in place of `installer_working_fault`.
- Question 6, C8, T17, S14, a refusal: 3.9 has its four things.
- Questions 7 and 10: the new reads and lines are the door's, 3.10; nothing here numbers anything.
- C11, N21: decision 9c stays. Record hands given items back to be shown, never to decide.
- C12(b): `name_twice` is told from Document's by its part; 3.9. C15, C39, N22: 3.10.
- C23: the walk's commands take the door's order and its options.
- C25: the door asks the installer for the script, so it knows whose it is; Use 1, Use 3.
- C27, N19: the program learns the folder from the tool's reader before it makes the door; 5b.
- C28, N20: no record names one piece, so a package's object is now two groups; 8, Own 1, Own 2, Bar
  2, Bar 4, Trp 4.
- C29: "object" for "thing" in Ord 1 and Ord 2, and in the two walks that cite them.
- N17, N18: 3.10, section 8; ruled with Record. S15: the neighbours are cited by the drafts read.
- T2, T6, T19: one change record for each run, the script its actor, as the host brief has it.
- T18: the limits still come from Record's; Document's new limits on extension data are added to 16.
- Found by this writer: a script that only adds to a page wrote the page's list, which a person
  wrote last, so draft 1 would have refused every `make`; Own 2 now leaves such a list out. The walk
  is counted again, with the roll record of a script's first run.

**Not acted on, and why.** Open 16 (decisions 1 to 3): his to rule, and left as a question. The
terms under "Words": guide section 2 is not the brief writer's. The door's and Record's own
additions: theirs to take.

**After the second cross-read** (`docs/reviews/BRIEFS_SECOND_CROSS_READ.md`; F numbers are its
failures).

- F5: Pkf 4 and section 8. The Record brief's 4.17 states what Record gains, and numbers the parts.
- F11: Dor 4 takes `field` and `file-part`. F14: 5(c), Ins 7 and section 4.
- Found: 3.10 had no request to open the example document, which Ins 2 and Use 4 need. Dor 2 did
  not say whether a script may ask `read-packages`; by the host brief's decision 4(a) it may not.
