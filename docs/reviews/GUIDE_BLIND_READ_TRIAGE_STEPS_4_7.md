# Blind read of the guide: triage of the findings for steps 4 to 7

**Who asked and why.** The owner asked the lead on 2026-12-10 to prepare later steps ahead
("Yes, commit and start tracks B, C and D"). The 66 findings of
`docs/reviews/GUIDE_BLIND_READ.md` were sorted for steps 0 to 3 already. This file sorts
those that bear on step 4 (the door, the command-line tool and a very small XHTML writer),
step 5 (the script host), step 6 (the package return trip) and step 7 (shape work), so the
writers of those briefs have each finding checked and worded before the owner rules. The
blind reader saw only the guide. This file tries to disprove each finding first.

**What was read.** `docs/BUILD_GUIDE.md` (draft 5, with N7 as updated on 2026-12-10),
`docs/CODE_STANDARD.md`, `docs/AGENT_ROSTER.md`, the blind read, the two earlier triage
files, `docs/briefs/DOCUMENT_GUIDE_GAPS.md`, `docs/briefs/RECORD_GUIDE_GAPS.md`,
`docs/briefs/BLIND_PROPOSAL_GUIDE_GAPS.md`, `docs/briefs/NUMBERS_RULING_SHEET.md`,
`docs/briefs/DOOR_LOOKBACKS.md` and `docs/briefs/SHAPE_WORK_LOOKBACKS.md`. Looked up for
single facts: section 1 (decisions 20 to 25) and section 3 of `docs/briefs/DOCUMENT_BRIEF.md`
(draft 1, unruled), `clippy.toml`, `gate-budget.txt`, and in `xtask/src/` the file `parts.rs`
and the opening comments of `maps.rs` and `gate.rs`. No gate and no map tool was run. The
door and shape work lesson cards were not used; the brief writers have them.

**The three verdicts.** *True:* the guide's own words bear the finding out. *True in part:*
some of it stands, and some is answered by the guide's own words or by another document.
*Not a fault:* the guide's own words do not say what the finding claims, or both rules can
hold. Where a disproof leaves a small real question behind, that is said under the finding.
"Door gap 3" means item 3 under "New gaps for the door brief" below, and so on.
**Everything proposed here is a proposal, not a ruling.** A recommendation is the checker's.

## Which findings the two earlier files left

The file for steps 0 and 1 took 21 findings (0.1 to 0.11, 1.1 to 1.10). The file for steps
2 and 3 took 24 (2.1 to 2.16, 3.1 to 3.8). That leaves 21 of the 66:

| Finding | The reader's step | Here |
|---|---|---|
| 4.1, 4.2 | 4 | Taken |
| 5.1, 5.2, 5.3, 5.4 | 5 | Taken |
| 6.1, 6.2 | 6 | Taken |
| 7.1 | 7 | Taken |
| 8.2 | 8 | Taken in part: X11 is first built at step 7. The Typst half is left |
| 8.4 | 8 | Taken: X14 joins the Deep gate at step 6 and X11 at step 7 |
| 8.5 | 8 | Taken: the word names the part built at step 7 |
| 10.1 | 10 | Taken: the first script is built at step 5 |
| 8.1, 8.3, 8.6 | 8 | Left for a later triage |
| 13.1, 13.2, 13.3 | 13 | Left for a later triage |
| 15.1, 15.2 | 15 | Left for a later triage |

Thirteen are taken here. Eight are left whole, and the Typst half of 8.2 with them.

**Counts.**

| Verdict | Count | Findings |
|---|---|---|
| True | 4 | 6.1, 7.1, 8.2 (the half taken), 8.5 |
| True in part | 5 | 4.2, 5.1, 5.3, 5.4, 6.2 |
| Not a fault | 4 | 4.1, 5.2, 8.4, 10.1 |
| Total | 13 | |

The roster settles none of the thirteen. The standard bears on three: its section 9 makes a
command-line option and a package interface published things (4.2, 5.3), and its section 2
bans "the system's `sin`, `cos` and the rest where doubles are strict" (8.2). Each of the
four disproofs leaves a small real question behind. Five things were noticed on the way
that are not among the 66; they are marked "noticed" in the closing lists.

## Step 4 findings

### 4.1 F4 against T4. Not a fault.

- **The finding.** "F4: free doubles are for drawing and live interaction, and 'nothing
  drawn is ever read back into the document'. T4 commits a drag's result on release. Fix:
  F4 says 'except the one release of T4'."
- **Words.** F4: "Free doubles are used only for drawing and live interaction. The graphics
  card may be used freely there. Nothing drawn is ever read back into the document." F4
  names two uses and bars the reading back of one of them: what was "drawn". T4 commits the
  other: "Live work runs in free doubles and commits in whole numbers ... On release there
  is one named rounding and one record." What a release commits is where the pointer was
  let go, pulled by snapping ("Snapping picks the whole number that the release commits").
  It is not a picture read back from the graphics card. G1 foresees the path: "A double
  reaches a record only through one named rounding." The section 6 table agrees: "Drag,
  live resize, animation | Nothing until release | Free doubles, then T4". Both hold.
- **Weakness of this disproof.** It reads "drawn" as narrower than "worked in free
  doubles". A snap to an edge as drawn, where the edge's place on screen came from free
  doubles, is close to the line. The finding's fix costs a few words and ends the doubt.
- **What the disproof leaves.** The window "may use" only the door (section 9), and the
  door's numbers are "None of its own". No rule says the door takes no double, or where the
  release's one named rounding is made and where its loss goes. See door gap 1.
- **Proposed wording for F4's last sentence:** "Nothing drawn is ever read back into the
  document; a live result reaches it only as the whole number T4 commits on release."

### 4.2 An outside program's way to the door. True in part.

- **The finding.** "O11 and section 9 say a separate program 'talks to the door from
  outside'. The door is a crate; no part gives the channel, and G6 rules out a server. Fix:
  say it is the command-line tool, or name it."
- **Checked.** The quotes are right. O11: "a separate program that talks through the door".
  Section 9: "a separate program talks to the door from outside." Section 9 also says "A
  package's plugins are not rows here", and section 2 says they "are not crates in the
  workspace at all", so such a program cannot be built against the door's crate.
- **Disproved in part.** The guide names one channel. X13: "an outside tool, going through
  the command-line tool, must be able to change one named value in the native save and
  reopen it", and X15 calls that proof "that an outside program can drive Verity". The
  reader's view is a second way in (V5, V6). And G6 does not rule out talk between two
  programs on one machine: "Verity needs no server. Everything works on one machine."
- **Left.** No words say the command-line tool is the way O11's third kind of plugin talks,
  or the only way. No rule says a request has a written form another program can produce.
  The standard treats "a package interface, a command-line option" as published, so the
  form chosen at step 4 is hard to change later. The AI connector (step 18) and a live
  value fed "from outside the document by a plugin" (O10) both need talk with a project
  that is open, which a tool run once on a closed file does not give.
- **Near it.** Record gap E (from 3.4) asks whether an outside program may add sealed
  records to the save itself. L88 and L100 to L102 of `DOOR_LOOKBACKS.md` ask the seers
  how many forms one request had and which programs drove the old system.
- **Choices.** (a) The command-line tool is the one channel from step 4 to step 17. A
  separate program runs the tool, one run for one request or one grouped edit, and reads
  its answer. Requests and answers have one written form, published with the tool. Talk
  with an open project waits for step 18. (b) A channel between two programs on one
  machine is built at step 4, with the tool as its first user. (c) Each outside item finds
  its own way.
- **Recommended: (a).** It is what X13 already proves, it adds no part, and it keeps one
  form of a request (G2). Proposed wording, added to O11 and to the note in section 9: "A
  separate program talks to the door by running the command-line tool, which takes and
  gives requests in one published written form. Talk with a project that is open in the
  window comes with the AI connector at step 18." See door gaps 2 to 4.

## Step 5 findings

### 5.1 The door calls the script host with no seam. True in part.

- **The finding.** "Section 9: the door passes a request to the script host, which may use
  the door; the door may not use the script host. The text engine has the text seam for
  this; the script host has nothing. Fix: a row or a line saying where the script host's
  question and answer live."
- **Checked.** The table is as quoted: the script host's last column is "The door", and the
  door's is "All the parts above except the two engines". The gate program holds the same:
  in `xtask/src/parts.rs` the script host may use Numbers, Document and the door, and the
  door may not use the script host.
- **Disproved in part.** There is no contradiction, and the guide gives the way: "A request
  to run a script goes to the door. The door passes it to the script host, which the
  program also hands it at the start. The script's changes come back through the door."
  The door can only pass a request to a thing it was handed if the door itself holds the
  question and the answer, since the door is the one part of the two that the other may
  use. The text seam has a row of its own because two engines and placement work share it,
  and placement work may not use the door.
- **Left.** No line says so. No rule says what the question holds (the script, its inputs,
  its grants) or what the answer holds (the changes asked for, a result, a fault), though
  C8 needs "Its inputs and results" recorded. Nor is it said whether the door's side is
  built at step 4 or added at step 5. Section 10 has the door take in "each later core
  part", and the script host is not a core part.
- **Choices.** (a) The door holds the question and the answer; no new row. (b) A script
  seam with a row of its own, as the text seam has. (c) Document holds them, as plain
  types.
- **Recommended: (a).** Proposed wording, added to the note in section 9: "The question and
  the answer between the door and the script host are held by the door. The question is
  the script, its inputs and its grants. The answer is the changes the script asks for,
  made as one grouped edit, and its result or its fault. The door never names the
  WebAssembly runtime (section 19)." See door gap 5 and script and package gap 1.

### 5.2 C9 against C5 and C8. Not a fault.

- **The finding.** "C5's script runs once as a grouped edit; C8 says it is never run again
  on reopening. C9 speaks of a 'missing script' whose 'last recorded results stand', which
  fits a script that is run again and again. Fix: say which kind C9 means."
- **Words.** C5 does not say "once". It says the author "runs it as one grouped edit that
  can be undone", which is true of each run, and an author may run a script many times. C8
  bars only one cause of a run: "reopening a project never runs it again." C9: "A failed or
  missing script changes nothing. The last recorded results stand and the fault is
  reported." Read with C5: a run that fails drops its whole grouped edit; a script that
  cannot be found is not run; what earlier runs recorded stays. All three hold, and there
  is one kind of script for C9 to mean (C7: "There is one script host, for authoring
  scripts").
- **Weakness of this disproof.** "Missing" has no meaning until some rule says where a
  script is kept and what points to it. Section 2 says a script is "a small program a
  project carries or a package supplies", and no D rule stores one. Section 3 of the
  Document brief lists what Document holds, and a script is not in the list.
- **What the disproof leaves.** Whether a failed run makes a record: O2 records "inputs and
  results", and C9 says such a run "changes nothing". And where a carried script is
  stored. See script and package gaps 2 and 3.
- **Proposed wording for C9:** "A run that fails makes no change: its grouped edit is
  dropped whole. A script that cannot be found is not run. In both cases what earlier runs
  recorded stands, and the fault is reported."

### 5.3 C7's grant. True in part.

- **The finding.** "'No files, network or clock unless granted': nobody is named as
  granting, and no record of the grant is required. Fix: one clause."
- **Checked.** C7: "Authoring scripts run as WebAssembly, with no files, network or clock
  unless granted. **(proposed; open 8)**". No rule names who grants, for how long, or
  where the grant is kept.
- **Answered in part by the guide.** What a script reads under a grant is an input, and O2
  (ruled, and applied to scripts by C8) says "A plugin's inputs and results are recorded
  in the project journal". So a file's contents or a reading of the clock, once used, is
  recorded. O9 has a package declare "what it needs" and be "inspected before it is
  installed", which gives the person who installs a say for a package's script.
- **Left.** Who grants for a script the project carries. Whether a grant lasts for one
  run, one project or one machine. Whether a grant is saved in the document, so that a
  document sent to someone else arrives already allowed to read that person's files. Who
  grants when the command-line tool runs a script and nobody is there to ask (step 5).
- **Choices.** (a) The author grants, by script and by project, when a run first asks. The
  grant is kept on the machine and never in the save, so a received document arrives with
  no grants. Each run's record names the grants it ran under. On the command line a grant
  is an option the caller gives. (b) A grant is a record in the project journal and
  travels with the document. (c) Step 5 builds no grants: the first script of C5 needs
  none, and a script that asks for a file, the network or the clock is refused until a
  later step builds (a).
- **Recommended: (c) at step 5, with (a) ruled now as the rule to build later,** so that
  the question between the door and the script host leaves room for grants from the start
  (5.1). (b) lets a document carry leave to read files on a machine its author never saw.

### 5.4 "Script". True in part.

- **The finding.** "Section 2 says the script host runs scripts. C7 says a reader
  interaction, also script (E6), does not run there. Fix: 'authoring scripts'."
- **Checked.** Section 2: "Script: a small program a project carries or a package supplies.
  The script host is the part that runs scripts." C7: "There is one script host, for
  authoring scripts. A reader interaction runs in the reader's own program". These two
  agree if "script" always means an authoring script, and the guide never calls a reader
  interaction a script: section 2 calls it "something a reader of an exported publication
  can operate".
- **What stands.** The word has a second sense that section 2 does not give. E6: "Formulas
  go out as script in XHTML and EPUB". E3: "a complete reading with scripts turned off".
  X13: "with scripts off". There it means what a browser or reading program runs. So it is
  a loose term (kind T), not a clash of rules. H10 takes names from section 2, and the
  crate's public names will use the word.
- **Proposed wording for section 2:** "Script: a small program that changes a project
  through the door (an authoring script, C5). A project carries it or a package supplies
  it. The script host runs authoring scripts and nothing else. Page script: the code an
  exported page carries for the reader's own program to run (E3, E6, X13)." E3, E6 and X13
  then say "page script". Section 9's row says "Running authoring scripts".

## Step 6 findings

### 6.1 The package installer has no step. True.

- **The finding.** "It is an outside item in section 2 and section 9. Step 6 needs 'one
  small package' installed on one of two installations. Fix: name it in step 6."
- **Checked.** Section 2 lists "the package installer" among the outside items, and "Each
  is its own crate outside the core." Step 6: "The package return trip (X14), with one
  small package, using the command-line tool and the XHTML writer." Step 18 names "more
  packages" and no installer. No other step names it. X14 needs it: "A document is made
  with a package on the first" of "two separate installations", and "The trip is repeated
  after the package is upgraded", which is a second install over the first.
- **Tried against section 10's own rule.** "A part is begun at its own step and extended by
  any later step that names something it holds." The installer has no step of its own and
  no step names something it holds, so the rule does not place it. Not disproved.
- **Also unsaid, and needed by the same step.** What an "installation" is. X5 says tests
  write "nothing ... to the machine's real settings", so two installations on one machine
  must be two places the test names. And which legs of X14 run at step 6: of "opened,
  shown, edited, copied, printed, saved and exported", showing and printing have no part
  to run them until steps 10 and 13. Step 6 says only that the trip "is run again in full
  at step 14, once the window and print exist".
- **Proposed wording for step 6:** "6. The package return trip (X14), with one small
  package and the package installer, which is begun here and run from the command-line
  tool, and the XHTML writer. At this step the trip opens, edits, copies, saves and
  exports; showing and printing join at step 14, when the trip is run again in full." And
  for O9: "An installation is one folder, named to the program when it starts." See script
  and package gap 8. Open ruling 16 already holds this step.

### 6.2 O5, O7 and O8 cannot be proved by X14 alone. True in part.

- **The finding.** "'Every result is saved in a form ordinary Verity understands' and
  'never silently' regenerates: X14 tries one package twice. Nothing checks every result.
  Fix: say the door refuses a specialised object that has no rendition."
- **Checked.** O5: "Every result is saved in a form ordinary Verity understands." O7:
  "never silently replaced". O8: "never silently regenerates a result with a different
  package version, swaps it for a poorer preview, or drops its source when saving." X8: "A
  claim of 'never' is checked against every item, not a sample." X14 walks one package.
  The standard's own X6 row for X14 is one planted fault. The finding stands for O7 and O8.
- **Answered in part, if the Document brief is ruled as it recommends.** Its decision 25
  (E and H, unruled) makes a specialised object "a group of ordinary objects, which is its
  rendition", with its source as extension data, and a rendition "paths, text and pictures
  that ordinary Verity draws". Extension data sits only on a thing the core already
  understands (D8). There is then no kind of object that ordinary Verity cannot open, and
  O5's "every" holds by the form of the document. The finding's fix has nothing left to
  refuse.
- **Left.** (1) "A thumbnail is not a rendition" (O5) is a judgement of quality; no tool
  can hold it. (2) O7 needs a check at the door: R2 has each record name its actor, so the
  door can tell that what a plugin is about to replace was last written by a person. No
  rule says it does. (3) O8 needs the package's version among the recorded inputs (O2), or
  nothing can tell a different version made the new result. (4) "Offered, not done" (O7)
  names no way of offering.
- **Choices.** (a) Hold O5 by form, and add a door rule for O7 and O8 that X8 can walk over
  every kind of request. (b) Leave all three to X14 and say in each that X14 is a sample.
- **Recommended: (a).** Proposed wording, added to O7: "The door does not carry out a
  plugin's change to a thing a person last wrote. It holds the change as an offer, which
  the author previews and accepts or refuses, as V6." Added to O2: "The inputs name the
  package and its version." Added to O5: "A reviewer, not a tool, judges whether a
  rendition is of print quality." See door gap 6 and script and package gap 9.

## Step 7 findings

### 7.1 T5's "turning text into outlines". True.

- **The finding.** "Shape work bakes, but may not use the text engine, and S2's answer
  gives positions and text ranges, not letter outlines. S3 keeps font handling inside the
  engine. Fix: say whether the seam's answer carries outlines; the window and the PDF
  exporter need the same."
- **Checked.** T5: "Flattening a transform, outlining a stroke, combining shapes,
  offsetting a path and turning text into outlines are worked in strict doubles". Section
  9 gives baking to shape work, which may use "Numbers, Document". S2's answer holds "the
  shapes drawn, each with its position in units and the range of the text it stands for".
  The window may use only the door, and an exporter the door and shape work.
- **Tried.** "The shapes drawn" could be read as the outlines themselves. The words do not
  say so, and S2 goes on to treat a shape as one thing with a place ("One shape may stand
  for several letters"). One part of the finding is overstated: S3 bars a "Typst name"
  outside the engine, not font handling, and the fonts are named in S1's question ("the
  pinned fonts"). But no part is given the reading of a font's outlines, and H14 lets a
  part add outside code "only by ruling". Not disproved.
- **Already seen, not yet asked.** `SHAPE_WORK_LOOKBACKS.md` ends: "T5 lists turning text
  into outlines, but section 9 does not let shape work use the text engine. Which part
  hands over a letter's outline is not yet asked of the owner."
- **Choices.** (a) The seam's answer carries each drawn shape's outline. Every answer grows
  large. (b) The answer names each drawn shape by its font and its number in that font,
  and the seam gains a second question, "the outline of this shape", answered by the
  engine. The window, the exporters and shape work all ask it through the door. (c) The
  engine does the whole of turning text into outlines and hands back finished curves in
  units; shape work never sees a letter, and T5's list says so.
- **Recommended: (b), settled at step 8 with the trial of S10, not at step 7.** At step 7
  shape work bakes paths and curves whatever their source, so the choice changes nothing
  it builds. Proposed wording for T5: "Turning text into outlines takes each letter's
  outline from the text engine, through the seam, and bakes it in shape work. It is built
  when the seam is fixed (step 8)." See shape gap 1.

### 8.2 F3 against X11, the half that bears on step 7. True.

- **The finding, this half.** "X11 builds twice on one machine and so cannot show 'every
  machine gets the same answer'." (The other half, what F3 asks of Typst, is left for the
  later triage.)
- **Why here.** Shape work is the first strict-double code (section 9, "Strict doubles"),
  and B2 adds X11 to the Deep gate "from the step that builds it". That is step 7, not 8.
- **Checked.** Section 2: "Strict doubles: doubles used under fixed rules so every machine
  gets the same answer (rule F3)." X11: "Strict-double code is built a second time with
  different compiler settings. Both builds must give the same bits." X11 does not claim to
  prove every machine, so the two do not clash. But "every machine" is a claim of every,
  X8 asks that such a claim be checked "against every item", and no other proof is named.
  Not disproved.
- **A second gap in the same rule.** F3 names "Verity's own sine and cosine" only. Shape
  work also needs a tangent for a skew (T1; the Document brief leaves it to shape work),
  and an arc tangent and a square root to take a matrix apart (I7). The standard already
  bans "the system's `sin`, `cos` and the rest where doubles are strict"; `clippy.toml`
  holds no such ban yet. L111 of `SHAPE_WORK_LOOKBACKS.md` asks the seers the same.
- **Proposed wording for X11:** "Strict-double code is built a second time with different
  compiler settings, named in the part's brief. Both builds must give the same bits, and
  the same bits as a saved table of cases a person has looked at (X7). A run of that table
  on any other machine is then a proof for that machine."
- **Proposed wording for F3:** "Verity's own sine, cosine, tangent and arc tangent, and its
  own form of any other function that the standard for doubles does not fix exactly. Add,
  subtract, multiply, divide and square root are fixed exactly and are used as they are."
  See shape gap 2.

### 8.4 The Deep gate's budget. Not a fault.

- **The finding.** "From this step Deep must hold X11 (a second build of the strict crates,
  Typst among them), later X13, X14 on two installations and X15, in 180 seconds raised
  only by ruling. Fix: say X11 to X15 are timed apart, or expect the ruling."
- **Words.** B3 already expects the ruling: the budget "is first set by timing the gate at
  step 0 on the new machine, and is raised only by ruling as parts are added." The second
  half of the reader's fix is the rule as it stands. The gate program agrees: `gate.rs`
  says Deep "will add the checks of rules X6, X10, X11, X13, X14, X15 and F8 as each is
  built", and `gate-budget.txt` holds "deep 180".
- **One correction to the finding.** The first of these proofs comes sooner than step 8:
  X14 joins at step 6 and X11 at step 7 (B2, "each from the step that builds it").
- **What the disproof leaves.** No rule says who asks for the new budget, or when. A
  builder who adds X14 or X11 would meet a failing Deep gate first. B5 gives a worktree
  one build folder, and a second build with other settings needs a second one or builds
  everything again each time.
- **Proposed wording, added to B3:** "A brief whose part adds a proof to the Deep gate says
  so. The measurer times the gate with the proof in it, and the new budget is ruled
  before that part is merged." See script and package gap 10 and shape gap 3.

### 8.5 "Shape". True.

- **The finding.** "'Frame shapes' (S1), 'the shapes drawn' for letters (S2, placer),
  'combining shapes' (T5) and 'shape work'. Fix: a word for the drawn letter-shape."
- **Checked.** Each use is on the page. S1: "the frame shapes in units". S2: "the shapes
  drawn". Section 2, under placer: "It sets every drawn shape in whole units." T5:
  "combining shapes". Section 2 defines "Shape work" and has no entry for "shape". Triage
  J for the Document brief also lists "a shape" as a kind of object. That is three senses:
  the outline of a frame, a drawn letter, and a drawing object.
- **Why here.** The part built at step 7 is named for the word, and H10 says "Names are
  plain words taken from section 2. A new term is added there first."
- **Choices for the drawn letter.** (a) "Glyph", added to section 2: "one drawn form from a
  font; it may stand for several letters, and one letter may need several." (b) "Letter
  shape". (c) Keep "shape" for all three.
- **Recommended: (a).** S2 itself says "One shape may stand for several letters", so
  "letter shape" would mislead, and a builder will meet "glyph" in every font. Proposed
  lines for section 2: "Shape: an object drawn from lines and curves (D7)." "Outline: the
  lines and curves that bound a thing." S1 then says "the frames' outlines", and S2 and
  the placer say "glyphs". See shape gap 4.

## A step 10 finding that bears on step 5

### 10.1 The selection and scripts. Not a fault.

- **The finding.** "C5: in the app the script's list 'is the selection'. The selection 'is
  not part of the document' and lives in the window; a script reaches only the door (G2).
  Fix: say the window passes the list as an input."
- **Words.** C5 makes the list something given to the script, not something it fetches:
  "for every figure in a given list, add a numbered caption in the caption style". "In the
  app the list is the selection" says where the app takes the list from. Step 5 gives the
  other source: the script is "run from the command-line tool on a list of figures given
  by name". C8 makes a script's inputs recorded. So the list is an input, whoever starts
  the run supplies it, and the script never needs the selection. The reader's fix is what
  the guide already says in other words.
- **Weakness of this disproof.** "Passes" is nowhere written; it follows only because the
  window alone knows the selection. One clause would end the doubt. Proposed, added to C5:
  "Whoever starts a run gives the list as an input (C8): the window gives the selection,
  the command-line tool the things named to it."
- **What the disproof leaves, for step 5.** What "given by name" means on a command line:
  an anchor is optional (D10), and the Document brief (decision 1, unruled) gives every
  thing an identity apart from its name. Whether "a figure" in the list is a source or one
  placement of it (D14). And what the script adds for "numbered": the Document brief
  (decision 21, unruled) works a number out and never stores it. See script and package
  gap 6.

## New gaps for the door brief

All wording is proposed, not ruled. "Noticed" marks a gap that is not one of the 66.

1. **The door takes no double (from 4.1).** G1, F1 and T4 imply it; no rule says it.
   Proposed: "A request carries whole numbers, ratios and decimals only. A caller that
   works in doubles rounds first, by the one named rounding of Numbers, and may hand the
   door what was lost, to be kept in the record." Choice for the owner: whether the loss
   is kept in the record (T5 says a loss "is reported"; T4 does not say where).
2. **A request has one written form, published with the command-line tool (from 4.2).**
   Recommended with choice (a) of 4.2. The brief says which step publishes it; the
   standard makes a command-line option a published thing. Waits on L87, L88 and L100.
3. **Who furnishes the door when the tool runs (noticed, with 4.2 and 5.1).** Section 9:
   "The program hands the door one engine when it starts", and the script host too. The
   command-line tool is an outside item, which may use only "The door, Shape work", so it
   cannot name the script host to hand it over; yet step 5 runs a script "from the
   command-line tool". Choices: (a) the tool is a crate the program starts, with a door
   the program has already furnished, and one program serves both the window and the
   command line; (b) the tool is a program of its own, and section 9 lets it name the
   script host and the engines only to hand them to the door. Recommended: (a); it needs
   no exception in section 9 or in `parts.rs`.
4. **One project, two programs at once (noticed, with 4.2).** No rule says what happens
   when the tool is run on a save the window has open. Proposed: "A save that is open is
   refused to a second program, and the refusal names who holds it (R10)." Bears on Record
   gap D (the save file) and open ruling 4.
5. **The door holds the script host's question and answer (from 5.1).** Wording under 5.1.
   The brief says whether the door's side is built at step 4 with nothing to run, or added
   at step 5. Recommended: at step 4, proved with a stand-in the door's own tests supply,
   so step 5 changes no public item of the door (M4).
6. **One way to offer a change (from 6.2; touches 15.1).** V6, C5's preview and O7 each
   need a grouped edit that is held, shown, and then accepted or refused. Proposed: the
   door has one such thing, a held grouped edit, bound to the state it was tried on; if
   the document has changed since, accepting is refused and the trial is run again. The
   command-line tool can list, accept and refuse one, so a test with no person can (X15).
   The door also makes O7's check. Waits on L93 to L95.
7. **Who makes the project map (noticed; closes the leftover of 0.6).** Step 4: "the
   project map (M7) joins the map tool." M7: it "is read through the door." But the map
   tool is the gate program, and `parts.rs` has `xtask` use nothing. Choices: (a) the
   command-line tool makes the project map on request, and the gate program never builds
   the door; (b) `xtask` may use the door. Recommended: (a), with the wording of 0.6: "M2
   to M5 cover the three code maps. The project map is made on request from an open
   project (M7) and is never saved in the repository." (b) puts the whole core inside
   every Quick gate.
8. **What the very small XHTML writer writes (noticed).** Step 4 calls it "a running proof
   that the document holds enough meaning" and lists nothing. E2 promises far more than
   "very small". Proposed for the brief: headings from roles (D9), the reading order,
   each figure with its caption from the relation (D11), descriptions (D10) and the
   project's facts (D12); every fact read as stored and none guessed from appearance
   (G3). It writes values as settled answers and no page script, so E6 and finding 13.1
   wait for step 13. X9 asks for a check of the outward step alone. Waits on L103.
9. **What the door reads before step 9 (noticed).** At step 4 there is no engine and no
   placement work, so no outer box, no settled line and no page number. Proposed: the
   brief lists what a read answers at step 4 (the stored document only) and says each
   later answer is added by the step that builds its part.

## New gaps for the script host and package briefs

All wording is proposed, not ruled. Open rulings 8 and 15 hold step 5 and open ruling 16
holds step 6 (section 24); none of the items below answers them.

1. **The script host's side of the question (from 5.1).** The host takes the script, its
   inputs and its grants, and gives back requests and a result or a fault. It never names
   the program. Proposed also: "A script cannot ask the door to run a script; that request
   is refused", so one run is always one grouped edit (C5).
2. **A failed run and the journal (from 5.2).** C9's proposed wording is under 5.2. Choice
   for the owner: (a) a failed run makes no record, and the fault is shown and not saved;
   (b) a failed run makes one record of its inputs and its fault and changes nothing
   else. Recommended: (a), since C9 says it "changes nothing" and G4 makes every record
   part of the truth.
3. **Where a carried script is stored (from 5.2).** Section 2 has a project carry a
   script; Document holds none. Choices: (a) an asset, kept as its readable source (C5:
   "share its readable source"), and made into WebAssembly when run; (b) both the source
   and the made WebAssembly are stored; (c) step 5 runs only a script handed to the
   command-line tool as a file, and carrying comes with the window at step 10.
   Recommended: (c) for step 5, and (a) to be ruled before step 10. The record of a run
   names the script by its fingerprint, so "missing" has a meaning. Waits on open 15.
4. **Grants (from 5.3).** Choices under 5.3. Recommended: none built at step 5; a grant is
   kept on the machine and never in the save; each run's record names its grants.
5. **The word "script" (from 5.4).** Section 2's lines under 5.4. The crate's public names
   follow them (H10).
6. **The first script's list (from 10.1).** The list is an input. The brief must say: how
   a thing is named on the command line (recommended: by its anchor, and refused by name
   if two things share it); that the list holds placements, not sources; that the caption
   holds a pointer to a worked-out number and no digit; and what happens when no style
   named for captions exists (recommended: a refusal that names the style, R10).
7. **A preview and the run that follows (noticed, with door gap 6).** C5 has the author
   preview "by a trial run" and then run. If the script runs twice, the second run can
   differ from the first once a clock or a file is granted. Proposed: "Accepting a preview
   commits the changes the trial made. The script is not run a second time."
8. **The installer, an installation, and step 6's legs (from 6.1).** Wording under 6.1.
   The brief also says how the trip's second installation is shown to lack the package:
   proposed, a second folder into which nothing was installed.
9. **What the first package holds, and the checks for O5, O7 and O8 (from 6.2).** At step
   6 only a script can be a package's plugin: importers come at step 12 (O11). Proposed:
   the one small package holds one script that makes one specialised object, stored as a
   group that is its rendition, with extension data (Document brief decision 25E), plus
   an example document (O9). The X6 list for X14 plants, at the least: a save that drops
   extension data it does not understand; a run that replaces hand-changed artwork with
   no offer; and a result made again under the upgraded package with no word to the
   author.
10. **X14 in the Deep gate (from 8.4).** The brief says X14 joins Deep at step 6, and
    brings the measurer's timing so the budget is ruled with the part (B3).

## New gaps for the shape work brief

All wording is proposed, not ruled.

1. **Letters' outlines (from 7.1).** Step 7 bakes paths and curves only. Which part hands
   over a letter's outline is put to the owner with the seam, before step 8; recommended,
   a second question in the seam. Wording for T5 under 7.1.
2. **Which functions are Verity's own, and what X11 proves (from 8.2).** Wordings for F3
   and X11 under 8.2. The brief names the two builds' settings and holds the saved table
   of bits. The ban on the system's functions goes into `clippy.toml` when the crate is
   begun (standard, section 2). Waits on L106, L107 and L109 to L111.
3. **X11's cost in the Deep gate (from 8.4).** X11 joins Deep at step 7. The brief says
   where the second build's folder is (B5) and brings a timing for the budget ruling (B3).
4. **The words "shape", "outline" and "glyph" (from 8.5).** Section 2's lines under 8.5,
   ruled before the crate's public names are fixed (H10).
5. **The outer box at a right angle (leftover of 1.4, still open).** T7 as it stands gives
   every "turned or slanted object" to strict doubles, against N6. Proposed for T7, from
   the first triage: "For a right angle or a half turn with no skew, the box is worked
   exactly in whole numbers with the quarter turn of Numbers (N6), and nothing is
   rounded." The brief also says who works the box of an unturned curve, which T7 does
   not name.
6. **Combining levels (Document gap A, still open).** Proposed for section 9: "Document
   stores each level's six and never combines them. Shape work combines levels (step 7);
   placement work asks it to (step 9)." N7, ruled 2026-12-10, has the scales "combined
   first and the point ... rounded once". The brief must say where the exact walk of
   Numbers ends and strict doubles begin: recommended, exact while every level's angle is
   a quarter turn with no skew, strict doubles from the first level that is not.
7. **Rounding after combining shapes (gap 6 of `BLIND_PROPOSAL_GUIDE_GAPS.md`).** Two
   promises under T5: "rounding never makes a crossing that was not there" and "a point
   two pieces share is rounded once". Waits on L115, L123 and L124.
8. **Shape work's causes of rounding (noticed).** Numbers decision 14 (ruled) has a double
   reach Numbers "as its raw bits", and decision 5 (unruled) leaves later parts to add
   their causes. The brief lists its own: at the least the outer box (T7, outward), a
   bake (T5) and a matrix taken apart (I7).

## Findings that bear only on steps 8 and later

Left for a later triage. Nothing here is checked.

- **8.1 (step 8).** The distributor and S2's "which frame" seem to do one job.
- **8.2, the Typst half (steps 8 and 11).** What F3 asks of unchanged Typst; "open 6".
- **8.3 (step 8).** S9's Quick gate for an engine change against B2's "and what uses it".
- **8.6 (step 8).** What a seam case asserts (S8); what the placer "adds" (S7).
- **13.1 (step 13).** E6's exported script against C3's arithmetic. Door gap 8 keeps the
  step 4 writer clear of it.
- **13.2 (step 13).** E6 is labelled "open 9 for ODF" and never names ODF.
- **13.3 (step 13).** "Revision" (E4, X13) is not defined.
- **15.1 (step 15).** V6's preview by the user against X15 in a gate with no user. Door
  gap 6 leaves room for the reader's fix.
- **15.2 (step 15).** Whether X15's outside tool rewrites the view's own seal (V3).
