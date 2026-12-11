# The package return trip: the brief for step 6

**Draft 1, 2026-12-10. Proposed; not ruled.** The owner asked on 2026-12-10 whether everything that
can run in parallel is running while step 1 (Numbers) waits for its review. Step 6 of the build
order is the package return trip (X14), with one small package, the command-line tool and the XHTML
writer. Community packages are a product principle he has ruled in outline (G7, O4). Nothing is
built before he rules, so every decision that is his is in section 1, stated so that no other file
is needed to rule on it. This draft has had no second opinion (W4) and no blind read. Whatever the
guide has not ruled is **proposed** here.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L188 to L199 are
look-backs in `SCRIPT_HOST_LOOKBACKS.md`, answered by cards Package 1 to 3
(`docs/lessons/LESSON_PACKAGE_1.md` to `3`); cards Script 1 to 3 answer L176 to L187; "list gap 6"
is a gap at the end of that list. "The triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`, and "finding 6.1" is a finding of
`docs/reviews/GUIDE_BLIND_READ.md`. "The host brief" is `SCRIPT_HOST_BRIEF.md`, written beside this
one; its words (run, script text, sealed off, input, grant, preview, interface) are used as it
defines them. The door brief (`DOOR_BRIEF.md`, draft 1, being revised), the Record brief
(`RECORD_BRIEF.md`, draft 1) and the Document brief (`DOCUMENT_BRIEF.md`, draft 3) are not ruled;
their statements are cited by their own names.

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
   file and is the package's fingerprint. Nothing is compressed, and no part holds a file name.
   Reason: no outside code and no second spelling. With no compression, no file unpacks to a
   thousand times its size; with no names inside, there is no path to check. The older worker had to
   check every member of an archive for a leading slash, "..", a backslash, device names and names
   alike but for case; the older importers bounded expansion at 1,000 to 1 (L181, L186). An old
   draft pictured "an archive with a manifest" and left the container open (L179). Cost: a package
   cannot be made or opened with an ordinary archive tool; the command-line tool makes one and
   prints one. Other choice: an archive such as ZIP, with a declaration in text. Cost: outside code
   by ruling (H14) or an unpacker of Verity's own, those checks, and a second spelling.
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
5. **The installer and an installation (finding 6.1).** Recommended: (a) the installer is an outside
   item with its own crate, begun at step 6 and run from the command-line tool. (b) An installation
   is one folder, named to the program when it starts. With none named the program has no packages
   and is ordinary Verity. Step 6 sets no default folder; where an author's installation lives is
   the window's choice (step 10). (c) The door learns of installed packages as it learns of the
   script host: a field in its starting parts, an answerer of two questions, "which packages are
   installed" and "the script text of this script in this package". The installer answers; the
   door's crate describes the questions. Reason: X5 bars a test from the machine's real settings.
   Old tests once wrote into a person's real settings, under a comment that said they owned "nothing
   durable" (P8-289; L192). Other choice for (b): a default folder in the user's own data now. Cost:
   a test or a tool run that forgets the option changes the real machine.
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
8. **A package's object, and who owns what (O5, O6).** Recommended: a package's object is a group.
   The group holds the ordinary objects that are its rendition, and carries the package's settings
   as pieces under the package's name. Verity owns the group's identity, its six, its anchor, its
   description, its place in a reading order, its relations and its caption. The package owns its
   pieces and what is inside the group. A package's script reads and writes the bytes of its own
   package's pieces only. An object is recognised by its label, a stored name, never by making its
   result again and comparing. Reason: there is then no kind of object ordinary Verity cannot open,
   so O5's "every result" holds by form (triage, finding 6.2). The old picture made from a stack of
   edits was found again by working the stack afresh and matching bytes; one change of rounding, for
   one afternoon, left figures on a picture their stack no longer described, with no word (L194).
   Cost: an author can ungroup the object, and it is then ordinary objects for good. Other choice: a
   kind of object of its own, as the equation has. Cost: the core learns a kind for every package.
9. **Hand-changed work, and another version (O7, O8; finding 6.2).** Recommended, as rules that can
   be walked over every kind of request (X8).
   - (a) *Nothing is made again unasked.* No opening, saving, copying, installing, replacing or
     removing changes a package's object. Only a run the author starts does, and he sees its preview
     first.
   - (b) *O7.* For each thing, list or piece a package's script would write or remove, the door
     looks at the latest record in force that wrote it. If a person wrote it, it is hand-changed. A
     run that touches hand-changed work is refused by name and lists each such thing, unless the
     author has said he accepts replacing it; the preview lists them either way. Where the journal
     no longer says who wrote a thing, as after a clean copy, it counts as a person's.
   - (c) *O8.* The preview names, for each piece a run would write, the package version that last
     wrote it and the version that would write now, or says that the first is not known. No version
     is compared in order to refuse an opening or an edit.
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
    stores no list of packages; a read works out, from the labels, which packages' data it carries
    and which of those are not installed here. That is a notice, never a refusal. Other things a
    document may lack come at later steps, and each owes the same promise: a font (step 8), a linked
    file (step 12), a colour profile (step 13). Reason, from the cards: the older system refused a
    whole save when one listed picture file was gone, used or not. The old engine, with one
    picture's bytes damaged, refused every later save, so the author's other work could not be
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

17. **Pointers, not decisions.** *Other parts:* the door gains a field in its starting parts for the
    installer, the check of 9b, the answer of 11 and requests to read and write a row of parts,
    which it passes to Record; the host lets a package's script read and write its own pieces; the
    tool gains the written forms. *Guide wording that would follow:* section 2, the terms under
    "Words"; O2 ("the inputs name the package and its version"); O7 and O9, as the triage words
    them; step 6 in section 10; open 16 in section 24. The brief writer may not edit the guide.

### The ruling table

One line each; the reasons and the costs are above. **Nothing here is ruled.**

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | A package file's form (open 16) | The save's row of parts; one fingerprint | An archive |
| 2 | What the declaration states | Ten things; none unknown, none defaulted | Keep unknown fields |
| 3a | A package's version | One whole number, with the fingerprint | Three numbers |
| 3b | Whose version it is | The package's own | The save's |
| 3c | Needs | A closed list: the interface; no grants | An open list |
| 3d | An unmet need | Refused, naming found and wanted | None offered |
| 4 | What a package holds at step 6 | Scripts; an example document with styles | More kinds now |
| 5a | The installer | An outside item, begun here, run from the tool | None offered |
| 5b | An installation | One folder, named at the start; no default yet | A default now |
| 5c | How the door learns of packages | A field in its starting parts | None offered |
| 6 | Installing, to a project and journal | Nothing; one file into the folder | Into a project |
| 7a | Running a package's script | A run; its record names the package | None offered |
| 7b | Taking a style | One grouped edit; a clash is refused by name | Replace unasked |
| 8 | A package's object | A group, with pieces; known by its label | A kind of its own |
| 9a | Making again unasked | Never | None offered |
| 9b | Hand-changed work (O7) | Refused unless accepted; each thing listed | Leave it to X14 |
| 9c | Another version (O8) | Named in the preview; never compared | Leave it to X14 |
| 10 | Data after an upgrade | A piece's second name states its form | A version in the label |
| 11 | Without the package | Nothing is needed; pieces kept; a notice | A stored list of packages |
| 12 | Removing | One file out; no project touched | None offered |
| 13 | On install | Form, parts, needs, scripts, example checked | None offered |
| 14 | Left for signing | Who made it; keys; trust; one fingerprint to sign | None offered |
| 15 | The one small package | A scale bar: two scripts, one style | Styles only |
| 16a | X14's legs at step 6 | All but showing and printing | Wait for step 14 |
| 16d | Limits | The table in decision 16 | Other numbers |

**Which rulings only he can answer.** Decisions 1 to 3: open ruling 16 is his. 4: what a community
may ship at first. 5b: where an author's packages live. 6: whether a document may ever carry its
package with it. 9b: whether unknown history counts as a person's. 14: what is promised about trust
before signing exists. 15: which package is the proof. The rest follow from O1 to O9 and from the
host, door and Record briefs, and a second opinion can test them.

**Where this brief leans on what is not ruled.** O5 to O9, O11 and X14 are proposed, and G7 and O4
are ruled in outline. Beyond them: the Record brief's decisions 7 (the row of parts), 11 (a clean
copy keeps extension data and drops what was given) and 14 (given items); the Document brief's
decisions 17 (styles) and 25G (labels), and its Idn 5 (a copy carries its pieces); the door brief's
decisions 12 (starting parts) and 23 (accepting a preview); and the whole host brief. If any is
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
- **Pkf 4.** At step 6 the kinds of part are three: the declaration; a script, which is script text;
  and the example document, which is a whole save file. There is exactly one example document.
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
  one this program reads; the parts are as Pkf 2 says; every limit of decision 16 holds; every need
  is met; each script would start (host brief, Qst 3); the example document opens for reading with
  no finding; every offered style is in it.
- **Ins 3.** Installing then copies the file whole into the folder, under a name worked from its
  fingerprint. The copy is written under another name and then given its own. Its bytes equal the
  given file's.
- **Ins 4.** Installing changes no project and no journal, opens no project for change, works no
  script and asks no network. It writes one file in the folder and nothing outside it.
- **Ins 5.** Installing a file that is already installed is "nothing to do".
- **Ins 6.** Where the folder holds another package of the same name, installing is refused
  (`name_installed`), naming both versions and both fingerprints, unless the caller asks to replace.
  Replacing puts the new file in place first, then removes the old.
- **Ins 7.** At each start, and before each use, an installed file's fingerprint is checked. One
  that fails is not used and is reported by name. Two installed packages of one name, as a crash
  inside a replace can leave, are both reported and neither is used until one is removed
  (`name_twice`). A file in the folder that is no package is left alone and reported.
- **Rmv 1.** Removing deletes the one file of the named package, and nothing else. After an install
  and a remove the folder holds what it held before, byte for byte.
- **Rmv 2.** Removing opens no project and changes none. Removing a package that is not installed is
  refused by name (`not_installed`).

### 3.4 Using a package in a project (decision 7)

- **Use 1.** A package's script is run by naming the package and the script. The door asks the
  installer for the script text, and the run is then a run as the host brief has it: sealed off,
  with a trial and a preview, one grouped edit, one record.
- **Use 2.** That record is given, besides the host brief's items, the package's name, version and
  fingerprint. Its actor is the script, under the script's name; what is given tells two packages'
  scripts apart.
- **Use 3.** A package's script may read and write the bytes of a piece whose label's first name is
  its own package's name. It may read the label of every piece. A request for any other piece's
  bytes is refused and ends the run (`piece_not_yours`).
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
  version and fingerprint, and the names of the styles.
- **Use 8.** A request to run a script, or to take a style, of a package that is not installed is
  refused by name (`not_installed`), and nothing changes (C9).

### 3.5 A package's object: hand-changed work and versions (decisions 8 to 10)

- **Own 1.** A package's object is a group that carries at least one piece under the package's name.
  Its rendition is the ordinary objects the group holds. Nothing else marks it.
- **Own 2.** For each write a package's script asks for, the door finds the latest record in force
  that wrote the same target: a thing's own values, one of its lists, or one piece. Removing a thing
  counts as a write to it. If that record's actor is a person, or no such record is in the file, the
  target is hand-changed. A target the run itself made is not.
- **Own 3.** A run with a hand-changed target is refused (`hand_changed`), naming every such target,
  unless whoever started it passed the author's word that he accepts replacing them. Its preview
  lists every such target by identity, either way.
- **Own 4.** A preview names, for each piece the run would write, the package version given in the
  record that last wrote it, or that none is known; and the version that would write now.
- **Own 5.** No opening, saving, copying, installing, replacing or removing writes to a package's
  object. Only a run does (host brief, Run 1).
- **Own 6.** No version, name or fingerprint of a package is ever compared in order to refuse an
  opening or an edit.

### 3.6 Without the package (decision 11; O4)

- **Ord 1.** On an installation without the package, opening a project, every change to it, a copy
  of any thing in it, a save, a full copy, a clean copy and the XHTML export are done with no
  refusal, no finding and no question on the package's account.
- **Ord 2.** Every piece is kept byte for byte through each of those. A copy of a thing carries its
  pieces. Deleting the thing removes them, and an undo brings them back, byte for byte.
- **Ord 3.** Opening never reads the installation to build the document. One save file opens to the
  same document on every installation, and with none.
- **Ord 4.** A read answers, for a project: each package name found on a piece; the count of things
  that carry it; and whether that package is installed here, and at what version. It is worked out
  when asked and never stored.
- **Ord 5.** The XHTML of one state is the same bytes on every installation.

### 3.7 The first package (decision 15)

It rests on the Document brief's groups, rectangles, six and pieces, and is redrawn if those are
ruled otherwise.

- **Bar 1.** The package is named `scale-bar`. Version 1 holds the scripts `make` and `update`, and
  an example document that offers one style, "Scale caption", and holds one scale bar.
- **Bar 2.** `make` takes a page, two offsets, a true length, a scale as a ratio, a count of
  divisions from 1 to 100, and words for a description. It adds one group at the offsets. That group
  holds one inner group, whose two scale ratios are the scale; the inner group holds one rectangle
  for each division, at true size. The outer group carries one piece, labelled `scale-bar` and
  `settings 1`, that holds the length, the scale and the count; and its description is set to the
  words.
- **Bar 3.** Nothing is rounded. If the true length does not divide by the count exactly, the script
  stops and says so.
- **Bar 4.** `update` takes a list of scale bars and new settings. For each, it rewrites the piece,
  and the inner group's scale ratios and rectangles. It never writes the outer group's own values
  (its six, its anchor, its description), its relations or its place in a reading order, nor
  anything outside the group; a message says the description is the author's to bring up to date. A
  listed thing that carries no piece of the package's stops the run, by name.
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
  `make` is previewed and accepted. The editor then, as a person: lists the bar in the reading
  order; adds a caption paragraph in the taken style, with a *caption of* relation; and anchors the
  bar. Save file F1.
- **Trp 3. On B, without the package.** F1 is opened, and Ord 1 to Ord 5 are checked. The editor
  moves the outer group, changes the caption's words, copies the group and changes the taken style.
  Then: a save (F2), a clean copy (F3) and the XHTML. The pieces on the bar and on its copy equal
  F1's byte for byte, in F2 and in F3. F2 holds every record F1 held, with what each was given.
- **Trp 4. Back on A.** F2 is opened and `update` is previewed for the bar and for its copy, with a
  new length. Both are recognised. The bar needs no word. The copy is listed as hand-changed,
  because a person made it (Own 2), and is updated on the author's word. Afterwards each outer
  group's identity, own values, relations and place in the reading order, and the caption's words
  and style, are as B left them; each piece holds the new settings; the inside is remade. Each run
  is one record, and one undo puts back exactly what B left.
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

A refusal is a returned value with a short fixed name, the thing in the way, and words (door brief,
Ref 1). Where two causes hold, the one higher in the table is named. A refusal of the host, the
door, Document or Record is passed on whole, under its own name.

| Refusal | Cause | Met in |
|---|---|---|
| `no_installation` | No installation was named to the program | Ins 1 |
| `package_unsound` | Not a sound row of parts, or parts not as declared | Pkf 2, Ins 2, Ins 7 |
| `declaration_unreadable` | A field missing, unknown, twice or of the wrong kind | Dcl 2 |
| `package_newer` | A form's number this program does not read | Ins 2 |
| `package_limit` | A limit of decision 16 is passed | Ins 2 |
| `need_unmet` | A need is not met; found and wanted are named | Ins 2 |
| `grant_stated` | The package states a grant | Dcl 4 |
| `script_would_not_start` | A script is refused by the host; its refusal follows | Ins 2 |
| `example_unsound` | The example document does not open clean | Ins 2 |
| `style_not_offered` | An offered style is not in the example, or is not offered | Ins 2, Use 4 |
| `name_installed`, `name_twice` | The name is installed already; or twice | Ins 6, Ins 7 |
| `not_installed` | The package named is not installed here | Rmv 2, Use 8 |
| `style_differs` | The project holds that name with other formats | Use 5 |
| `piece_not_yours` | A script asks for another package's piece | Use 3 |
| `hand_changed` | A run would write what a person last wrote | Own 3 |
| `installer_working_fault` | A branch no input can reach | Below |

A branch of the installer that no input can reach returns `installer_working_fault`, under no other
name, and never a made-up value: the form ruled for Numbers on 2026-12-10. `piece_not_yours` and
`hand_changed` are the door's.

## 4. The four questions (A6), and one session (A7)

1. **What goes in the journal?** Making, inspecting, installing, replacing and removing a package
   put nothing in any journal. Using one puts in one record for each run that changed something and
   one for each taking of styles, each given the package's name, version and fingerprint. No record
   and no stored thing lists the packages a project uses.
2. **Where does it round?** Nowhere. The installer computes no number a document stores. The first
   package's arithmetic is exact, and its scale is a stored ratio (Bar 2, Bar 3).
3. **What shows before it settles?** Nothing. An install is whole or absent. What an inspect shows
   of the maker and the description is marked as a claim.
4. **What does its cache depend on?** One kept answer, never saved: the list of installed packages,
   with each name, version and fingerprint. It depends on the bytes of the files in the
   installation's folder, and is rebuilt at each start and after each install, replace and remove.

**A7.** Two people meet these parts through the command-line tool. The spellings are examples for
the planner to fix; `--inst` names the installation. Each item gives what is done, what is seen, the
exit result, and what the files then hold.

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
4. **Uses it in his own project.** He takes the style: "Done as one undo step. Made style 31. State
   13." He previews `make` and accepts the preview: "Done as one undo step. Made 32 to 37. The
   script was not run again. State 14." He captions the bar by hand. Holds: two records that are
   given "scale-bar, version 1" and its fingerprint, and his own records.
5. **Removes it.** `verity remove scale-bar --inst packs`. Sees: "Removed scale-bar, version 1. No
   project was changed." Exit 0. He opens his project: the bar, its caption and the style are there.
   `verity report.verity packages --inst packs` shows: "scale-bar: 1 thing carries its data. Not
   installed here." He tries `update`: "Refused: the package scale-bar is not installed here
   (not_installed). Nothing changed." Exit 1. He moves the bar and exports XHTML as usual.
6. **Installs it again and updates the bar.** The preview reads: "Would rewrite the settings of bar
   32, last written by scale-bar version 1, with version 1. Hand-changed: nothing." He accepts. The
   bar's place and caption are as he left them.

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
  carry one (X8); a version 1 package file kept as bytes once released, never made again.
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
hand-changed rectangle with no refusal; a preview that gives a count and no identities. O8: a result
made again at install or at a replace; a preview that leaves out the earlier version. O9: an install
that keeps going after a failed check; a declaration field given a default; a file made with the
time in it. Decision 12: a remove that leaves a file behind, or touches a project.

**X8, each "never" walked over every item:** every act of Ord 1, for every kind of thing that can
carry a piece; every field of the declaration, for Dcl 2; every check of Ins 2, each failing alone;
every name in 3.9; every format a style can state (Use 6); every kind of write, for Own 2. **X9,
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
