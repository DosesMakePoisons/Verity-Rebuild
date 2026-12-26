# Page states and page dependencies: the brief

**Draft 1, 2026-12-20, written by the brief writer on the lead's order, on the owner's word
("write a brief for hot, warm and cold pages and page dependencies"). Proposed; not ruled,
except the owner's rulings quoted in section 1.** It has had no second opinion (W4), no blind
read and no read by the word keeper. Nothing is built from it before he rules. Nothing was run
for this brief.

The owner asked on 2026-12-20: "Is the hot, warm, and cold pages of the docket and page
dependencies wired in yet?" The lead found that they are not, and that nothing defines them.
The owner then said: "write a brief for hot, warm and cold pages and page dependencies".

Rules are cited by their guide names. "The distributor brief" is
`docs/briefs/DISTRIBUTOR_BRIEF.md`, draft 5. "The text engine brief" is
`docs/briefs/TEXT_ENGINE_BRIEF.md`, draft 7. Lesson cards are cited as "Placement 2", with the
question's number where it helps. A statement about the code is marked "read by the lead on
2026-12-20". The brief writer may not read the code, and has checked none of those statements.
This draft was written in the shared checkout, a departure from roster rule A8 that the lead
has told the owner about. It changes no other file.

## The brief in ten lines

1. A **page state** says how soon a page is worked and how much of its worked-out answer is on
   hand. It is never a fact of the document, never saved, and never changes an answer.
2. **Hot** is wanted now. **Warm** is not wanted now, with kept answers on hand. **Cold** is not
   wanted now, with nothing worked out on hand.
3. Whether what is on hand is still right is a separate matter: a kept answer is **current** or
   **in doubt**. "Stale" is kept as the name of the fault.
4. No answer in doubt is ever given or shown as current. A cold page still answers, in full,
   everything the records alone can answer.
5. A **dependency** is nothing new to record. It is one entry in a kept answer's own list of
   inputs, which the distributor and text engine briefs already give.
6. Doubt only orders the work. Reuse is still permitted only by comparing inputs.
7. A change puts a story in doubt from one paragraph on, and the work stops by the
   distributor's own rule.
8. No new part, no new crate, no stored state, nothing saved.
9. Synthetic dockets are the same design seen from the side of the work: the unit that a spare
   core is given.
10. Inside the alpha only the counting is built. The states come at step 16, or sooner if the
    four measurements ask for them.

## 0. Why this brief exists

**The words are used and not defined.** They stand in five places:

- the Document brief, Gen 16, as the owner's direction of 2026-12-11 (section 1);
- the Record brief, decision 8d: "Whether a page is hot, warm or cold changes the work to fetch
  it, not the scope of a stored result";
- the door brief, Wfm 4: "Linked placements can be in other dockets or cold", and "The encoding
  for that dependency is still open";
- the script host brief, Rds 4: "A cold docket is included when it has a matching link";
- the alpha's speed test SP1, which measures "cold pages".

The guide gives two lines that lean the same way: P2, "Synthetic dockets keep an edit's cost
small", and P4, "Pages near the edit are worked first; distant pages later". Neither says what
a page is while it waits.

**Nothing of it is in the code** (read by the lead on 2026-12-20):

- No page has a state called hot, warm or cold. Where the words stand in Rust they are names
  of test variables with another meaning (decision 5).
- The door has a `Dependency` type in `crates/door/src/story/observed.rs`: the count of
  paragraphs, one paragraph, one paragraph's format, the headings, and the inline picture
  positions with their sources. A caller hands a stamp and a list of these to `observe` and
  gets an `Observation`, "evidence for an explicit set of reads" that "cannot authorize a
  write", for "hosts checking whether a cached answer is still valid". It is about one story's
  text, not pages. The only caller found outside tests is in `crates/door/src/trial.rs`.
- Document works formulas out in dependency order and marks the users of a changed value
  (`crates/document/src/calculation.rs`). That is values, not pages.
- Studio's page allocation keeps, with each Undo step, the identities the change read
  (`last_reads` in `crates/studio/src/pagination/session.rs`) and a `dirty` flag. Its review of
  removing a surplus page can be told that a page is kept because of Artwork, a PageTarget, or
  a Dependency, with evidence Clear, Blocked or Incomplete
  (`crates/studio/src/pagination/contraction.rs`).
- The text seam crate keeps answers and reuses them only when its tests of sameness pass (the
  distributor brief, section 6a, has the files and lines).
- Nothing records that one page's layout depends on a frame's width, a picture, or another
  page. No live code hands a picture to a frame. No font's rise or fall is read.

**The old program proposed it and never built it.** Placement 4's table "What was proposed"
has the row "Pages hot, warm or cold, with far pages shown as pictures", built: no.

**The risk is known.** The richest source of old faults is one kind: a kept answer that
outlived its inputs. Placement 2 (L158) and Placement 7 list them. The trap, in Placement 7's
words: "a frame's answer was kept under the text it showed, and it depended on text it did not
show." A design for page states that adds one more kept thing adds one more place for that
fault. So this brief adds as little as it can.

**A picture of the subject.** `docs/plans/DOCKET_ON_THE_PAGE_DIAGRAMS_2026-12-20.html` shows a
docket on the page. Its figures come from a throwaway script and prove nothing here.

## 1. What the owner has said

- **Hot, warm and cold are about fetching and scheduling.** The owner's direction of
  2026-12-11, in the Document brief, Gen 16: "Hot, warm and cold determine which data must be
  fetched or scheduled. A linked cold placement still belongs in the answer." A question about
  links alone can use current, complete link information for that revision without reading the
  artwork or laying out its pages. Incomplete coverage is told apart from an empty result.
- **A late result belongs to its own revision.** Noted by the owner on 2026-12-11, in the
  placement work brief, decision 14, for the step 16 hardware pass: a background job "takes the
  exact revision and rendering inputs requested by editing, Save, or a successful print or
  export. Keep the last complete witness available while it runs. A late result belongs to its
  original revision."
- **A docket can hold several stories.** Ruled 2026-12-19: each story has its own chain of
  frames, and chains never join. The word: "story, keep it as the code has it".
- **Three kept answers, with two softenings.** Ruled 2026-12-19: "yes, rule it with both
  softenings". The measured pieces, a paragraph's breaks, and where its lines landed are kept
  apart. Each is reused only when everything that could change it is unchanged. They must
  equal a layout made with nothing kept, and reuse is proved by comparison with a fresh answer.
  Softening one: the search resumes from the first break a change can affect. Softening two: a
  provisional layout while the author types.
- **The settling need.** Ruled 2026-12-19: a document's settling need is page numbers,
  footnotes, or neither. One needing neither is laid out once. The others get up to five laps.
  An unsettled layout is handed back whole, flagged, naming what keeps moving: "yes, the last
  layout marked with what keeps moving".
- **The full check runs on every path.** Ruled 2026-12-19: "A for now, possible run at
  snapshots and saves later."
- **Words.** Ruled 2026-12-20: a lap is one whole layout of the project, and observation laps
  are the extra ones. A place where a line may stand is a slot. The strip across a frame that
  one line sits in is a strip, and a free stretch within it is a band. A rules number is
  "frozen", never "sealed".
- **His aim for the code's layout.** 2026-12-20: "We are looking for the most economical and
  efficient, yet dynamic and open way to layer and scaffold all of this code."
- **The alpha.** Ruled 2026-12-20: the alpha is for the owner alone and is the program through
  build step 15. In his words, "All of it in except shared work and synthetic documents." So
  synthetic dockets (step 16) and shared work (step 17) are outside it.
- **Speed.** Ruled 2026-12-20: "yes, measure first, but tech debt it". No speed number is set
  now. Each speed test is measured at 4, 40, 400 and 4,000 pages, and budgets are set after.
- **How he likes a decision put.** Beside how other publishing programs handle it, with what it
  touches, a recommended answer and the other choice. He prefers graded states to one rule of
  allow or refuse, and designs that give way gently and say so. He attaches "tech debt it" to
  rulings made on paper, so each decision below names the moment to look at it again.

## 2. Decisions for the owner

The table lists every decision. The list after it gives, for each, the recommended answer, the
other choice, how other programs handle it where the brief writer knows, what it touches, and
when to revisit it. The reasons are in sections 3 to 10.

| # | Question, in short | Recommended, in short |
|---|---|---|
| 1 | What is a page state, and what is it for? | How soon worked; how much on hand |
| 2 | What do hot, warm and cold mean? | Wanted; kept; nothing kept |
| 3 | Is "still right" kept apart from the state? | Yes: current or in doubt |
| 4 | What does a state belong to? | A page |
| 5 | Are these the right words? | Yes, for pages only |
| 6 | Who decides a state? Is it stored? Is it seen? | Worked out; no; no |
| 7 | When does a page cool? Is there a limit? | By want; by room, one at a time |
| 8 | What must any page answer truthfully? | The rule of truth, section 4 |
| 9 | What is shown for a page that is not current? | Last picture, flagged waiting |
| 10 | Are far pages shown as pictures? | Within a session; none saved |
| 11 | What is a dependency, and what is its grain? | A kept answer's own inputs |
| 12 | May doubt permit reuse? | No: only comparison does |
| 13 | How does a change travel, and where does it stop? | Down the story, to the stop |
| 14 | How do cycles, laps and cold pages fit? | Laps carry the one cycle |
| 15 | Are dependencies ever saved? | No |
| 16 | Where does it live? | No new part |
| 17 | Is it one design with synthetic dockets? | Yes |
| 18 | What is the order of work, and what is "near"? | Wants, then chain, then pages |
| 19 | How does background work give way to an edit? | Between whole units |
| 20 | How is it proved? | Equal to all cold, for every change |
| 21 | What should test SP1 measure? | Counts and times, section 16 |
| 22 | When is it built? | Counting now; states at step 16 |

**1. What is a page state, and what is it for?** Recommended: a page state says two things
about one page and nothing else: how soon the page is worked, and how much of its worked-out
answer is on hand. It is never a fact of the document. It is never saved. It never changes what
an answer says; it changes only when the answer comes and what is shown meanwhile. Other
choice: no states; every change works the whole project through before anything is shown.
Other programs: InDesign's display settings choose how much of a picture is fetched and drawn:
a grey box, a low-resolution stand-in, or the full picture. That is the nearest thing known to
the brief writer to "which data must be fetched". A browser can skip the layout and drawing of
parts that are off screen. TeX has no such thing; each run sets everything. Quark: not known.
Touches: every part that shows or answers anything about a page. Revisit: when the four
measurements of test SP1 are in.

**2. What do hot, warm and cold mean?** Recommended: **hot** is wanted now. **Warm** is not
wanted now, with kept answers on hand. **Cold** is not wanted now, with nothing worked out on
hand. The state does not say whether what is on hand is right; that is decision 3. Other
choice: hot holds a true, current layout; warm holds kept answers known good; cold holds
nothing. That ties the state to rightness. A page in view whose text has just changed would
then have no name, and "hot" could not be used to order the work. Other programs: none is
known to use these words. Touches: the words in the Document, Record, door and script host
briefs, and in the alpha's test SP1. Revisit: after the owner has used the first slice that
shows a flag.

**3. Is "still right" kept apart from the state?** Recommended: yes. A kept answer is
**current** or **in doubt**. It is in doubt when one of its inputs has been written since it
was made, or when it follows such an answer in its story. An answer in doubt is never used and
never shown as current. "Stale" is kept as the name of the fault: an answer given as current
when it is not. Other choice: a fourth state, "stale", beside the three. One word would then
carry both how soon and how right. Other programs: a browser marks layout as needing work in
this sense, and a spreadsheet marks the cells that use a changed cell. Touches: every kept
answer; one flag. Revisit: with decision 12, when the first comparison has run.

**4. What does a state belong to?** Recommended: a page. A page is what is wanted, fetched and
drawn. The work beneath it is by frame and by paragraph, along each story's chain, so a wanted
page reaches through its frames to the stories that run through them. A docket, a story, a
frame and a placement have no state of their own. "A cold docket" means every page of it is
cold. "A cold placement" means a placement on a cold page. Other choice: a state for each
frame, or for each stretch of a story. That is finer, but the author and the window think in
pages, and the owner's words are of pages. Touches: phrases in the Document, door and script
host briefs. Revisit: when one page holds frames of several long stories and one of them costs
far more than the rest.

**5. Are these the right words?** Recommended: keep hot, warm and cold, for page states only.
For how a layout was made, say "with kept answers" and "with nothing kept", as the distributor
brief does. The old cards' "warm" and "cold" keep their meaning where they stand, and new
writing does not use them that way. Test names change when their files are next touched. Give
"dependency" one meaning in guide section 2, with its two kinds named apart (section 13).
Other choice: new words for page states, such as wanted, kept and bare, leaving warm and cold
to the old meaning. Other programs: not known. Touches: guide section 2; `docs/WORDS.md`; test
names in three crates (read by the lead). Revisit: when the word keeper reads this brief.

**6. Who decides a state? Is it stored? Does the author see it?** Recommended: nobody sets a
state. It is worked out, when asked for, from two facts: the wants, and what is on hand. It is
stored nowhere, so it cannot fall behind. The author never sees the three names. He sees flags
only: provisional (ruled), waiting, and not settled (ruled). Other choice: a stored state on
each page, set by a scheduler and shown as a colour in the Pages panel. A stored state is one
more kept answer that can be wrong. Other programs: not known. Touches: the window; the door.
Revisit: when the owner has typed in a long document. If he then wants to see the states, the
project map (M1) can show them as a study tool.

**7. When does a page cool? Is there a limit?** Recommended: a page goes from hot to warm when
it is no longer wanted. It goes from warm to cold only when the room for kept answers is used
up. Then the pages furthest from any want cool first, one at a time, never all at once. The
limit comes from measurement (P5). Cooling costs time and never truth. Other choice: no limit;
nothing cools while the project is open. Old lessons: an outside typesetter's own memory, kept
with no limit, grew from 3.4 MB to 5.78 GB over 2,000 edits (Placement 7, L175), and two
stores threw out all 64 entries at once when full (Placement 2, L157). Other programs: not
known. Touches: memory; the P5 budgets.
Revisit: when 400 and 4,000 pages have been measured.

**8. What must any page answer truthfully, and what forces work?** Recommended: the rule of
truth of section 4. A question the records alone can answer is answered in every state, in
full. A question that needs a worked answer gets a current one at once, or after a wait, or in
part with what was not reached named, or a refusal by name. It never gets an answer in doubt,
silently. A save's proof, a print and an export wait for the whole project. Other choice:
answer from what is on hand, labelled as older. The door brief's Ltr 5 leaves room for that
from step 16. Its cost: a script could store a decision made from an older answer. Other
programs: a browser works layout at once when a script reads a measured value, and never hands
back the old one. Word brings a contents list or a page reference up to date only when asked,
or before printing if that option is set; until then it shows the old number with no mark.
InDesign brings a contents list up to date by a command. LaTeX keeps reference values from
the run before and warns that a rerun is needed. Touches: the door's reads; the script host;
exporters; the save. Revisit: when the first script reads a worked answer.

**9. What is shown for a page that is not current?** Recommended: a wanted page in doubt shows
its last picture with a quiet flag, "waiting". A wanted page with nothing on hand shows its
frames and pictures, which the records give, with no text and the same flag. The paragraph
being typed shows the provisional layout (ruled). No text is drawn at guessed positions. Other
choice: a quick layout begun from the distributor's estimate. Its cost: text that is drawn and
then moves, and placement work handing out a quick answer, which P3 and the placement work
brief's decision 12 keep to the window. Other programs: a browser can draw a stated
placeholder size for a part it has skipped, until the part comes near the view. Touches: the
window. Revisit: after the jump to a far page has been measured at 400 and 4,000 pages.

**10. Are far pages shown as pictures?** Recommended: yes, within a session. A warm page may be
shown from its last picture, at any zoom and in the Pages panel, with the waiting flag whenever
it is in doubt. A picture is kept with its page's identity and the name of the state it was
drawn from. No picture is saved with the file for now. Other choice: save small pictures, so a
long document shows its far pages at once on reopening, flagged "as last saved". Its cost: a
saved worked-out answer, which the text engine brief's section 8.1 keeps out of the file.
Other programs: InDesign has a setting to save preview pictures with a document. Old lessons:
proposed and never built (Placement 4); a drawn page was once kept under its place in the order
and not its revision (P8-747, Placement 7). Touches: the window's memory; perhaps the save.
Revisit: when opening has been measured at 4,000 pages.

**11. What is a dependency, and what is its grain?** Recommended: nothing new is recorded. A
dependency is one entry in a kept answer's own list of inputs, which the distributor brief
(section 6a) and the text engine brief (section 6) give in full. Its grain is the grain of
those kept answers: a paragraph for pieces, breaks and landing; a frame for a grade; a page
for a picture. There is no separate graph of pages. Other choice: a graph of pages, each
listing the pages it depends on. That is coarse, since one edit would put whole pages in
doubt, and it is a second statement of what the kept answers already say. Other programs: a
spreadsheet keeps such a graph of cells. Typst reuses a result when what it read is unchanged,
which is the recommended way. Touches: the kept answers' types. Revisit: when the work counts
show time spent finding what to reconsider.

**12. May doubt permit reuse?** Recommended: no. Doubt only orders the work and sets the flag.
Whether a kept answer is reused is decided only at the moment of reuse, by comparing its
inputs, as the distributor brief's section 6a says. So a doubt that was missed costs time and
not truth, as long as every kept answer is compared before it is used or shown as current.
Other choice: trust the doubt; an answer not in doubt is reused without comparing. That is
faster, and one missed tie then gives a stale answer in silence, which is the old fault. Other
programs: not known. Touches: speed; every reuse path. Revisit: when the cost of comparing has
been measured at the four sizes. If it is too dear, it comes back to the owner with numbers.

**13. How does a change travel, and where does it stop?** Recommended: from the things written,
to the kept answers that name them as inputs. Then down the story from the first paragraph in
doubt, which is the story's **frontier**. It goes back only as far as the distributor's rule
says: to the start of a paragraph that crosses into a changed frame, with any heading or keep
chain that can move with it. It stops by the distributor's rule too: at the start of a
paragraph whose starting state is what it was. Everything in a story after its frontier is in
doubt until the work passes it or stops. Other choice: put in doubt only what is known to have
changed, and show later pages as current until the work reaches them. Its cost: a page shown
with no flag, which then moves. Other programs: not known. Touches: the distributor; the
waiting flag. Revisit: when the first cascade has been measured.

**14. How do cycles, laps and cold pages fit?** Recommended: within one lap every shown value
is fixed, as the lap before left it, so nothing in a lap depends on itself. A shown value that
the layout itself decides is carried from one lap to the next. That is the only cycle allowed
to run, and it runs as laps: up to five (ruled), and named when it does not settle (ruled).
Every other cycle is refused when it is made. Dependencies narrow what an observation lap
reconsiders; the lap's answer is still whole, and must equal a lap made with nothing kept. A
layout with any page not current is not a lap, and is never called settled. Other choice: every
lap works every page again. Other programs: LaTeX carries reference values from one run to the
next and warns; Typst lays out up to five times and warns when it has not converged; a
spreadsheet reports a circular reference, or repeats up to a set count. Touches: Studio's
laps; the not settled flag. Revisit: when the first document with a settling need is laid out.

**15. Are dependencies ever saved?** Recommended: no. Lists of inputs, doubt, wants, states,
pictures and the order of work are never saved. That agrees with the distributor brief's
decision 12 and the text engine brief's section 8.1. Record's "worked from" is another thing,
and Record's: the saved inputs of a stored decision. This brief owns the first only. Where the
two meet is section 8. Other choice: save the lists of inputs to make opening cheap. Its cost:
a saved answer that can go stale, and open ruling 6. Other programs: LaTeX saves its reference
values in a file of their own between runs. Touches: nothing saved. Revisit: when opening has
been measured at 4,000 pages.

**16. Where does it live?** Recommended: in no new part and no new crate. Placement work holds
the rule of travel and the order of work, as pure functions with no state of their own. The
door holds the kept answers for the session, and their doubt with them, and answers reads by
the rule of truth. The window states its wants, keeps its pictures and shows the flags. Studio
keeps the laps. The program runs background work. Other choice: a new part for scheduling; or
leave it in the window, where the host does this work today. Other programs: not known.
Touches: the door's interface; placement work's interface; the parts table not at all.
Revisit: when the planner fixes the interface (W2).

**17. Is it one design with synthetic dockets?** Recommended: yes. A **working piece** is a
stretch of one story between two paragraph starts, each with its starting state on hand. It is
the unit a spare core is given. It is never saved and never seen, and it may fall at any
paragraph start. The page state says which pieces are worked first. The starting state says
whether a piece's old answer still stands. Open ruling 12 stays open; this is the answer this
design would give it. Other choice: synthetic dockets as a separate, later design, with splits
the author sets. Other programs: not known. Touches: the guide's word "synthetic docket"; open
ruling 12. Revisit: at step 16.

**18. What is the order of work, and what is "near"?** Recommended: wants first, in their
order of strength; then down the edited story's chain; then outward by pages from the view.
"Near" is counted along the chain before it is counted in pages, so the next frame of a story
is near even when it is many pages away. Other choice: by page number alone. Other programs:
how InDesign, Quark and Word order their work is not known. The old window drew the page with
the caret, then the pages in view from the middle out, then the pages next to the view
(Placement 5, L169). Touches: the wording of P4. Revisit: when a story with a far jump has
been typed in.

**19. How does background work give way to an edit?** Recommended: work is done in whole
units, each small. Between units the program looks again at the edits and the wants, and an
edit goes before any waiting unit. A unit is never stopped part-way. A finished unit that was
made for an older state is kept only if its inputs agree with the new state; otherwise it is
dropped. Background work reads one named state of the document. Other choice: stop a unit
part-way. Other programs: Word has an option that paginates in the background while the author
types; how it gives way is not known. Old lesson: the older server never stopped a running job
part-way, since that was "untested"; overtaken work was finished and thrown away (Placement 5,
L168). Touches: the breaker's work limit, which bounds a unit; P1. Revisit: when typing is
timed with background work running.

**20. How is it proved?** Recommended: by comparison. After every kind of change, the layout
reached through states, doubt and kept answers must equal a layout made with every page cold
and nothing kept. Faults are planted and must be caught: a missed doubt, an input left off a
list, a late answer for an older state, a picture kept for the wrong state. At step 16 a
standing check joins the tests: when the program is idle, one page at a time is worked cold
and compared. Other choice: tests only. Other programs: not known. Touches: the gate's time;
the Deep gate. Revisit: when the first planted stale answer has been tried.

**21. What should test SP1 measure?** Recommended: for each session operation, counts of work
and three times, at 4, 40, 400 and 4,000 pages (section 16). "Cold pages read" is then the
count of pages worked with nothing kept. Other choice: times only. Other programs: does not
apply. Touches: the alpha plan's test SP1; the 500-page benchmark of the Studio plan's row
C12, which the four ruled sizes replace. Revisit: when the November scorecard is brought into
the repository.

**22. When is it built?** Recommended: in slices (section 17). Inside the alpha, only the
counting and the rule of truth, which ride on work the distributor brief already owes. The
states proper come with step 16. One slice, hot pages first on the document's own thread, is
pulled forward only if the measurements at 40 and 400 pages ask for it. Other choice: build
that slice now, before measuring. Other programs: does not apply. Touches: build order step
16; the alpha. Revisit: when the four measurements are in.

## 3. What a page state is (decisions 1 to 7)

### 3.1 Two questions, kept apart

Two questions can be asked of a page.

- **Is it wanted now?** The answer gives its state.
- **Is what is on hand for it still right?** The answer is current, or in doubt.

The old cards show what happens when the two are mixed. A picture's height was "measured at
revision 9, judged stale at 12, the same engine both times", and the card names the trap:
"'older' was taken for 'wrong'" (P8-643, Placement 7). So this brief gives each question its
own words.

### 3.2 The three states

The owner's direction is that the states "determine which data must be fetched or scheduled".
So each state is set out by what is fetched and what is scheduled.

| State | Meaning | Fetched | Scheduled |
|---|---|---|---|
| Hot | Wanted now | All the page draws, in full | At once, before all else |
| Warm | Not wanted; kept answers on hand | What is on hand stays | After every hot page |
| Cold | Not wanted; nothing worked out | Nothing | Last, or when wanted |

"Fetched" covers a picture's bytes and a font's file. "Scheduled" covers breaking, landing and
drawing.

A hot page may be in doubt for a moment: it has just been wanted, or its text has just
changed. The program then works it before anything else. A hot page with nothing on hand is
the same case at its largest: a cold page that has just been asked for.

### 3.3 What each state may skip, and what it may never skip

- **Hot.** It skips nothing. While the author types, the provisional layout stands in for the
  true one for a moment (ruled). The full check runs on every landing (ruled).
- **Warm.** It may skip being worked again now. It may skip fetching artwork in full, and
  being drawn. It may never skip three things: being put in doubt when an input of it is
  written; the comparison of inputs before any kept answer of it is reused; and a truthful
  answer to any question (section 4).
- **Cold.** It may skip everything that is worked out. It may never skip an answer the records
  alone can give: its links, its identities, its stored facts. "A linked cold placement still
  belongs in the answer." It may never give a worked answer without first being worked. And it
  is always worked before a save's proof, a print or an export.

No state skips the full check of a landed result, and no state changes a line. A layout
reached through states must equal a layout made with every page cold.

### 3.4 What a state belongs to

A story runs through frames on several pages, and a docket holds several stories. So there are
four things a state could belong to: a page, a frame, a story, or a stretch of a story.

Recommended: the page. It is what the author looks at, what the window draws, and what a
picture's bytes are fetched for. The owner's words, and the Record brief's, are of pages.

The work is not by page. It is by frame and by paragraph, along a story's chain (the
distributor brief, decision 34). So a want reaches down:

1. A page is wanted.
2. So every frame on it is wanted, with its grade.
3. So, for each such frame, its story must be landed up to the end of that frame.
4. So every paragraph of that story before it must be current, back to the story's start or to
   the nearest paragraph whose starting state is on hand and current.

Step 4 is the cost that no page state removes. A page cannot be true before the pages its
stories pass through on the way to it. Section 7 says how far that reaches after a change, and
section 12, step 8, shows the worst case.

Two phrases follow, and no more. A **cold docket** is a docket whose pages are all cold. A
**cold placement** is a placement on a cold page. Neither has a state of its own.

### 3.5 Who decides, and when it changes

Nobody sets a state. It is worked out from the wants and from what is on hand.

A **want** is a call on a page. These are the wants, strongest first.

1. The paragraph that holds the caret, while the author types.
2. The pages in view in the main window, from the middle out.
3. A waiting request that names pages: a save's proof, a print, an export, a read through the
   door that needs a worked answer, a found word to be shown.
4. The small pictures in view in the Pages panel.
5. The pages next to the view, above and below.

A want is not part of the document, any more than the selection or the camera is. It is never
saved and never recorded.

**What makes a page hot:** any want. **What cools it to warm:** the last want on it ending.
The author scrolls away; the caret leaves; the request is served. **What cools it to cold:**
only the room for kept answers running out (decision 7). **What warms a cold page:** being
worked, by a want or by background work reaching it.

A save, a print or an export wants every page. For that moment every page is hot, and the
order of work is story by story down each chain.

### 3.6 Why the state is not stored

The guide stores the instruction and never its result (section 6, T2), and the Document brief
works a page number out when it is asked for and never stores it (its decision 21). That
brief gives the reason in its decision 10: "what the old systems worked out afresh was never
stale, and the one worked-out answer they saved was". A page state is a worked-out answer. If
it were a field on a page it could disagree with the wants or with what is on hand. Worked
out when asked, it cannot.

### 3.7 The words

In the old cards and in today's tests, "warm" is a placing made with kept answers at hand and
"cold" is one made with none (Placement 2 and Placement 7; the tests named in section 0, read
by the lead). The plans use the words the same way: "cold layout", "cold trials", "cold and
incremental".

That is **not** the page state the owner means, and this brief keeps the two apart.

- **Of a page:** hot, warm, cold. A state. This brief's meaning.
- **Of how a layout was made:** "with kept answers", or "with nothing kept". The distributor
  brief already writes it this way.

The two do meet at one point, which is why the old usage was not wrong: a layout made with
nothing kept is a layout in which every page began cold. But old "warm" covers pages that are
hot in the new meaning, and old "hot" in the test names means the same as old "warm". So the
words are not shared.

## 4. What every page must answer: the rule of truth (decision 8)

**The rule.** No answer is ever given, and no page is ever shown as current, from a kept
answer in doubt. A question either needs no worked answer, and is answered in any state; or it
needs one, and gets a current one.

### 4.1 What needs no worked answer

These are answered from the records, in full, for hot, warm and cold pages alike.

| Question | Answered from |
|---|---|
| Which placements has this source, in which dockets? | Links (the owner, 2026-12-11) |
| Which notes belong to those placements? | Links |
| The identity of a page, a frame, a story, a placement | Records |
| The order of pages; which frames a page holds | Records |
| Which frames a story is linked through, in order | Records |
| A page's own number | Document's answer, from the docket |
| A footnote's number | Document's answer |
| The words of a story; where a word is found in them | Records |
| A value; a formula's answer; what a pointer shows | Document's answers |

The owner's direction covers the first two: such a question uses "current, complete link
information for that revision without reading the artwork or laying out its pages". The
Document brief's Gen 16 says what each of Document's answers depends on.

**Coverage.** An answer of this kind says whether it is complete. If some links cannot be
reached, the answer says so and names what was not reached. An empty answer that is complete
and an answer that is incomplete are never spelled alike (the owner, 2026-12-11; the door
brief, Wfm 4; the script host brief, Rds 4).

### 4.2 What needs a worked answer

| Question | Needs |
|---|---|
| Which text stands on this page? Where is this line, this caret? | The story landed to there |
| On which page did this heading or anchor land? | The same, for its story |
| The page a reference shows ("see page 31") | That, and laps that have settled |
| A footnote's room | The landing, and laps that have settled |
| Is text left over, and about how much? | The story landed to its end |
| The page's picture | Its landings, and its artwork fetched |
| A save's proof; a print; an export | Every page current; laps settled |
| The reader's view's computed fields (V2) | Every page current |

### 4.3 The graded states of an answer

A question of 4.2 meets one of four states. They run from quiet to loud, as the owner prefers.

1. **Answered at once.** Everything it needs is on hand and current. Nothing is said.
2. **Answered after a wait.** The pages it needs are worked first. They are hot while the
   question waits. The asker sees only a wait.
3. **Answered in part, and said so.** The answer covers what is current and names what was not
   reached. Proposed: only the window asks in this form, since it draws a flag for what is
   missing. A script, a save, a print and an export never get a part answer.
4. **Refused by name.** The answer cannot be worked at all: a font is missing, or the laps did
   not settle and the question needs a settled answer. The refusal names its cause (R10).

How long state 2 may last before the window falls back to state 3 is a budget, set from
measurement (P5). No number is proposed.

### 4.4 Why nothing older is handed out through the door

The door brief's Ltr 5 says a request for a placing "is answered when it has settled; until
step 16 no older answer is handed out in its place". That leaves room for older answers from
step 16. This brief recommends that the room is not used for reads: the window may *show* a
last picture with a flag, but the door never *answers* with an older landing. The reason is
the Record brief's 8d. A script may store a change decided from what it read, and a decision
made from an older answer would be recorded as if made from the current one.

## 5. What is shown (decisions 9 and 10)

P3 lets the window "show a quick answer before the exact one settles", worked out by the
window alone. The provisional layout is ruled for the paragraph being typed. This section
adds the pages that are not being typed in.

| The page | What the author sees |
|---|---|
| Hot and current | The page. No flag |
| Hot; the paragraph being typed | The provisional layout, flagged provisional (ruled) |
| Hot; in doubt; a picture on hand | The last picture, flagged waiting |
| Hot; nothing on hand | Frames and pictures from the records; no text; flagged waiting |
| Warm; shown small or in the Pages panel | The last picture; flagged waiting if in doubt |
| Cold; shown small or in the Pages panel | A plain page of the right size; flagged waiting |
| Any page, laps not settled | The last whole layout, flagged not settled (ruled) |
| A page that cannot be worked | A stated look, with its reason in words (R10) |

**The waiting flag.** It is quiet: a small mark on the page, not a message. It appears only
if the true page has not come within a short time, so an ordinary edit shows no flag at all.
The old window did the same with a small bar after a short fixed wait (Placement 5, L170). The
length of that time is set by trial. The flag's look is the owner's to settle by eye, with the
margin mark he ruled on 2026-12-20.

**What the last picture may not do.** It may not be clicked into as if it were current. The
old window refused such a click in words (Placement 5, L170). Proposed here: a click on a
waiting page makes it the strongest want, and the caret is placed when the page is current.

**Outlines do not run ahead.** In the old window a frame's new outline was drawn over the old
picture (Placement 5, L170). Proposed: a waiting page is drawn wholly from one state, the last
picture's or the records', never a mix.

**Far pages as pictures.** The old program proposed it and did not build it. Proposed here,
within a session only:

- A warm page keeps its last picture while there is room.
- The picture is kept with its page's identity and the name of the document's state it was
  drawn from, never with its place in the order (the fault of P8-747).
- It is shown with no flag only when the page's answers are current and are the ones it was
  drawn from. Otherwise it carries the waiting flag.
- A picture is the window's, in free doubles. Nothing in it is ever read back (F4).

**Not proposed now: saved pictures.** A small picture saved with the file would let a long
document show every page at once on opening. It would also be a saved worked-out answer shown
before anything is checked. If it is ever built it must be flagged "as last saved" until the
page is worked. It is listed in section 19.

**Not proposed now: text at guessed positions.** The distributor's estimate says roughly which
paragraphs fall on which pages, and is "never used to leave text out" (its section 7). A page
could be drawn from an estimated start while the true work comes down the story. That would be
a second kind of provisional layout. It waits for the measurements (section 19).

## 6. Dependencies (decisions 11 and 12)

### 6.1 What a dependency is

A **dependency** is a recorded statement that this answer was worked from that input.

The kept answers already carry such statements. The owner ruled that each kept answer "is
reused only when everything that could change it is unchanged", and the two briefs give each
kind its full list of inputs. Those lists are the dependency record. This brief adds no second
one.

What this brief adds is the use of those lists in the other direction: from an input that has
been written, to the answers that named it.

### 6.2 The grain

| Kept answer | Grain | Its list of inputs is in |
|---|---|---|
| The measured pieces | One paragraph | The text engine brief, section 6, item 1 |
| The breaker's answer | One paragraph | The text engine brief, section 6, item 2 |
| The landing | One paragraph, from its starting state | The distributor brief, section 6a |
| The grade | One frame | The distributor brief, section 6 |
| The picture | One page | Section 6.3 here, row A |

A page is the coarsest grain and belongs only to the picture. Nothing about lines is kept by
page. Placement 7's trap is the reason: an answer kept by the page or the frame it shows
depends on text it does not show.

### 6.3 The full list, and what exists today

Each row reads: this answer is worked from these inputs. "Today" is from the lead's reading of
2026-12-20, from the two briefs, and for row H from the Studio plan's C4 checkpoint. The brief
writer has not checked the code.

- **A. A page's picture** is worked from the landings in the frames it holds; its pictures and
  shapes; the contents of its parent page (D5); its format; its own number, where a running
  head shows it; and the colours those use. Today: not checked. An old window missed the
  parent page here: a moved shape on the parent left the wearing page as it was (Placement 2,
  L160).
- **B. A page** holds frames. That is a stored fact (D1), not a worked answer. It is how a want
  on a page reaches its frames.
- **C. A frame's grade** is worked from the frame's place, size and outline; each obstacle over
  it, with its outline, transform, place, clearance and stroke; any title tied to the frame;
  the rules for using bands; and the rules number. Today: shape work can cut a shape by a
  strip, and only tests call it so. No live code hands a picture to a frame.
- **D. A paragraph's measured pieces** are worked from its text, styles and format marks; its
  fonts, each by the fingerprint of its file; the language and its hyphenation; the widths of
  objects set in the line; the words any pointer in it shows; and the rules number. Today:
  the door's `Dependency` names reads of this kind for one story, and `observe` gives evidence
  about them.
- **E. A paragraph's breaks** are worked from its pieces (D); the list of widths, which comes
  from the grades (C) and the starting state; what follows that list; the line breaking
  settings; and the rules number. Today: the text seam crate keeps answers and reuses them
  when its tests of sameness pass.
- **F. A paragraph's landing** is worked from its breaks (E); its story, and the identity and
  order of every frame in the chain; the grades (C); leading, rise, fall, spacing, set gaps,
  keep rules and forced starts; the overflow setting; the rules number; and its starting
  state. Today: as E. No font's rise or fall is read.
- **G. The starting state** of a paragraph is where the paragraph before it ended: the frame,
  the top, the space owed, and the end of that paragraph. This is the tie from a later frame
  to an earlier one. It runs the other way in one case: a paragraph that crosses into a later
  frame is broken against that frame's widths, so an earlier line depends on a later frame's
  grade (the distributor brief, decision 14).
- **H. The words a page reference shows** are worked from the page on which its target landed
  (F, for the target's paragraph) and that page's number (Document's answer). They are an
  input of the pieces (D) of the paragraph that holds the reference. This is the tie that can
  close a circle (section 7.4). Today: Studio's settling compares resolved references from
  lap to lap; no kept answer names a reference as an input.
- **I. A footnote's room** is worked from where its mark landed (F) and from the landing of the
  footnote's own text. The room above it is shortened by that much, which can move the mark.
  That circle too is run as laps. A footnote's number is Document's answer and needs no
  landing.
- **J. A placement** is worked from its source, its crop and its six parameters. Drawing it
  needs the source's bytes, which is what "fetched" means: in full for a hot page, as much as
  is on hand for a warm one, none for a cold one. The links from a source to its placements
  and their notes are records, and are answered for a cold page.
- **K. A child page and a parent page.** A page shows its parent page's contents beneath its
  own (D5), so its picture depends on them (A). A child page set in a page has an outer box
  (T7), which is an obstacle's outline (C) or an inline object's width (D). A link that would
  close a circle of parents is refused when it is made.
- **L. A caption** is tied to its figure by a relation (D11), which is a record. Its landing
  depends on the figure only through what it shows, such as the figure's number (D).
- **M. A formula's users.** Document works formulas out in dependency order and marks the
  users of a changed value (today, read by the lead). A value shown in text is an input of
  that paragraph's pieces (D). A formula that feeds itself is refused when it is made.
- **N. The pages a docket has.** Where the setting is grow, Studio adds frames and pages when
  a story does not fit, and removes surplus pages after review. So the chain (F) depends on
  the landing's own overflow. Today: Studio keeps the identities a change read and a `dirty`
  flag, and reviews a page's removal with evidence. Section 19, point 4.
- **O. The rules number, the fonts and the shaping code** are inputs of D, E and F for every
  paragraph. A change to one puts everything in doubt.
- **P. A proof, and the reader's view's computed fields,** are worked from every landing, once
  the laps have settled. The text engine brief owns the proof.

### 6.4 Doubt orders the work; comparison permits reuse

Two things could be asked of a dependency record.

- **Which answers should be looked at again, and in what order?** Doubt answers this.
- **May this kept answer be used?** Only the comparison of its inputs answers this, at the
  moment of use (the distributor brief, section 6a).

Keeping them apart is the main guard of this brief. If the travel of section 7 misses a tie,
a page is not worked as soon as it might be. But before that page's kept answers are shown as
current, or used for a save, their inputs are compared, and the difference is found then. A
missed doubt costs time. It cannot cost truth, unless a comparison is skipped.

So one rule has no exception: **every kept answer is compared before it is used or shown as
current, whatever its doubt says.**

**The door's `observe`.** The door can already say, for a stamp and a stated list of reads of
one story's text, whether those reads still hold. Proposed: this is how doubt is found for
text, and its list of reads is widened to the other inputs of section 6.3 as each is built,
so there is one way of asking and not two. Whether an `Observation` may also stand for the
comparison of 6.4, for the inputs it covers, depends on whether it compares values item by
item or compares stamps. The brief writer could not check that (section 19, point 2).

## 7. How a change travels (decisions 13 and 14)

### 7.1 The steps

1. **The door knows what was written.** Every change goes through it. It hands placement work
   the kept answers and the list of what was written since they were made (the door brief,
   Ltr 5).
2. **The written things are matched to inputs.** Each kept answer that names a written thing
   as an input is put in doubt.
3. **The frontier is found.** For each story, the frontier is its first paragraph whose
   landing is in doubt. Everything before the frontier is untouched. Everything after it is
   in doubt, since its starting state may have moved.
4. **The work goes down the story from the frontier,** in the order of section 10, one
   paragraph at a time: pieces if they are in doubt, then breaks, then landing.
5. **The work stops** where the distributor's rule says (7.2). Everything after that point
   is current again, without having been worked.
6. **Each page whose landings changed** has its picture put in doubt, and is drawn again when
   it is wanted.

### 7.2 Where it stops

The distributor brief, section 6a: "Work stops at the start of a paragraph whose starting
state is what it was." This brief adds nothing to that rule and takes nothing away. For pages
it means this. When the work reaches a paragraph that starts in the same frame, at the same
top, with the same space owed, after the same end, and that paragraph's own breaks are
current, then every later landing of the story stands. The doubt on them is lifted at once.

If another paragraph further down is in doubt for a reason of its own, such as a moved picture
on a later page, the frontier moves to that paragraph and the work goes on from there.

**How often it stops early.** The old cards measured it. Of 800 letters typed at four places
in a 93-page book, 797 moved nothing past the page they were typed on, and one moved 70 pages
(Placement 4, L167). A card also warns against reading that as a bound: "1 to 3 pages" was
once written as a general limit and withdrawn, because it came from one magazine's pictures
soaking up a gained line (Placement 2, L156). So the stop is usual, and never promised.

### 7.3 Where it reaches back

A change does not only travel forward. The distributor brief's decision 14 and softening one
say how far back it goes.

- **A later frame's widths change** (a resize, a moved picture, a frame added or removed). The
  paragraph that crosses into that frame is reconsidered from its start, with any heading or
  keep chain before it that can move with it. The frontier is that start.
- **Softening one.** The engine's search resumes from the first break the change can affect,
  and the distributor hands it the line number from which the widths differ. Resuming the
  search there is not keeping the lines above it. So for doubt, the whole paragraph is in
  doubt; softening one only makes working it again cheaper.
- **A set gap** is the one exception the distributor brief gives: the lines before it are
  fixed.

So the frontier of a story is never later than the start of the earliest paragraph a change
can reach, back or forward.

### 7.4 Cycles and laps

A dependency may not loop in silence. There are four ways a circle could be made, and each
has a stated end.

| Circle | What ends it |
|---|---|
| A shown page number whose target the layout places (row H) | Laps: up to five (ruled) |
| A footnote's room that moves its own mark (row I) | Laps: up to five (ruled) |
| A formula that feeds itself (row M) | Refused when made |
| A parent page link, or a tie between objects, that closes a circle | Refused when made |

**How laps and dependencies fit.** Within one lap, the words every reference shows are fixed:
they are what the lap before worked out, or blank in the first lap. They are plain inputs
(row D). So inside a lap nothing depends on itself, and the travel of 7.1 always ends.

At the end of a lap the shown values are worked out again from where things landed. Each one
that differs puts its paragraph's pieces in doubt for the next lap, and the travel of 7.1 runs
from there. An observation lap in which no shown value differs works nothing: every kept
answer is compared and stands.

So dependencies make a lap cheaper. They do not make it smaller. "A lap is one whole layout of
the project" (ruled), and a lap reached with kept answers must equal a lap made with nothing
kept (ruled). The count of laps, the order of the stops, and the layout handed back when the
laps do not settle are all as ruled. That layout names "the reference or footnote that keeps
moving and the pages it moves between", so the circle is named and never looped in silence.

**A further narrowing, proposed.** After a change, no observation lap is needed if no target
of any shown value landed on a different page. The dependency of row H says so exactly.
Whether that is safe for footnotes too is not shown here (section 19, point 6).

**Cold pages and laps.** A layout in which any page is not current is not a lap. It may be
shown, page by page, under the rule of truth. It is never called settled, and it gets no
proof. For a document whose settling need is neither, a page is true as soon as its stories
are landed as far as that page. For a document with a settling need, a page is true in its
lines as soon as that, but any reference on it is flagged not settled until the laps end.

## 8. Saved or not (decision 15)

**Nothing in this brief is saved.** Not a state, a want, a doubt, a list of inputs, a kept
answer, a picture or an order of work. On opening, every page is cold and every answer is
worked out again. This agrees with the distributor brief's decision 12, "Lines, grades and
kept answers, the kept landing included, are never saved", and with the text engine brief's
section 8.1.

**Two things with one name, kept apart.**

- **The inputs of a kept answer.** What a layout answer was worked from. In memory, for the
  session, never saved. This brief's subject.
- **The "worked from" names of a record.** What a stored decision was made from. Saved,
  sealed, and used to decide whether an Undo is refused (R4). The Record brief's subject, in
  its decision 8d, with the door brief's Wfm 4.

The Record brief already says how the page state bears on the second: "Whether a page is hot,
warm or cold changes the work to fetch it, not the scope of a stored result." This brief
agrees and adds nothing to it.

**Where the two meet.** A script may read a worked answer, such as the page a heading landed
on, and store a change decided from it. The door brief says the encoding for that is open.
This brief does not settle it. It offers one sentence to those two briefs: until a finer rule
is ruled there, a read of a worked answer counts as `whole_document`, since a landing can
depend on a change anywhere before it in its story. That is the Record brief's own rule for an
answer that "can depend on changes anywhere".

## 9. Where it lives (decisions 16 and 17)

### 9.1 The smallest arrangement

The owner's aim is "the most economical and efficient, yet dynamic and open way to layer and
scaffold all of this code". The arrangement below adds no part, no crate, no record, no stored
state and no graph. It adds three things: the wants, the doubt on a kept answer, and an order
of work.

| Part | What it holds here | What it hands over |
|---|---|---|
| Document | The records; what each of its answers depends on (Gen 16) | Stored facts; links |
| Placement work | The rule of travel; the order of work. No state | Doubt; ordered units; counts |
| The door | Kept answers for the session, with their doubt | Reads, by the rule of truth |
| Studio | The laps (proposed in the distributor brief) | Settled, or not and why |
| The window | Its wants; its pictures; the flags | The wants |
| The program | The spare cores (P1) | Nothing of its own |

**Placement work** has "the scheduling of background work" in its row of the parts table, and
the placement work brief's decision 14 keeps it without state. Both hold if scheduling is a
pure function: given the wants, the doubt and what is on hand, it returns the units of work in
order. Given the kept answers and what was written, it returns the doubt. It keeps nothing
between calls.

**The door** already holds the kept placings "for as long as the session is open" and hands
them in again "with the list of what was written since" (its Ltr 5, proposed). The doubt
travels with them. The door answers every read, so the rule of truth is the door's to keep.

**The window** may use only the door (and, by ruling, the breaker). It hands the door its
wants with each request. It is never told a page state; it is told, for each wanted page,
that a current answer is ready or that the page is waiting.

**Studio** may use only Numbers and Document, so it cannot ask placement work. It is handed
"this lap is whole" by the host, as it is handed measurements today (the distributor brief,
section 7).

**No lock is needed in the core** by this design, as far as the brief writer can tell without
reading code: a unit of work is a pure function of values, and its result is handed back as a
value (the distributor brief, decision 33). The code standard forbids interior mutability in
the core without a ruling. Which part starts and owns the threads is open (section 19,
point 5).

### 9.2 Synthetic dockets are the same design

The guide: a synthetic docket is "a smaller working piece that a long docket is split into,
so one edit recomputes only its own piece". The distributor brief already notes that a docket
falls apart into its stories, that only a long story needs cutting, "always at a paragraph's
start", and asks whether the word still fits.

Under kept answers and the stop, one edit already reconsiders only from its paragraph to the
stop. So what is left for a working piece to do is three things.

- **Be the unit a spare core is given.** A stretch of one story between two paragraph starts
  can be worked alone if its starting state is known.
- **Be worked ahead, on a guess that is checked.** After a change upstream, a later piece may
  be worked from its *old* starting state on a spare core while the work comes down the story.
  If the work stops before that piece, its starting state was right, the comparison of inputs
  passes, and the piece's answer stands. If not, it is dropped. Nothing is trusted unchecked.
- **Be the unit that cools.** Kept answers are dropped a piece at a time.

So the page state says which pieces are worked first. The starting state, which is a
dependency (row G), says whether a piece's old answer still stands. They are one design.

For open ruling 12 this design would answer: no split is stored and none is seen (the
Document brief's 25I says the same); a split may fall at any paragraph start; and "how large
is too large" is a number found by measurement. The ruling stays open, for step 16.

## 10. The order of work (decisions 18 and 19)

### 10.1 The order

P4: "Pages near the edit are worked first; distant pages later." Proposed in full:

1. **The paragraph with the caret,** by the provisional layout while typing and its true
   breaks at the pause (ruled).
2. **Other wants,** in the order of section 3.5.
3. **Down the edited story's chain** from the frontier to the stop, frame by frame, wherever
   those frames are.
4. **Other stories in doubt,** each from its frontier, those with frames nearest the view
   first.
5. **Pictures of warm pages** that are in doubt, nearest the view first.
6. **Cold pages,** nearest the view first.

A page's lines cannot be worked before the lines that come ahead of them in its story. So a
want on a far page raises the whole stretch of its story from the frontier to that page.

### 10.2 What "near" means

Counted in pages alone, P4 misleads. Take a sidebar that starts on page 3 and is continued on
page 30. A line pushed out of the frame on page 3 lands on page 30. Page 30 is the next thing
that changes, though it is 27 pages away, and pages 4 to 29 do not change at all.

So, proposed: **near is counted along the chain first, and in pages second.** The next frame
of the edited story is the nearest thing to the edit after the view itself. Pages the story
does not pass through are near only by how close they are to the view.

### 10.3 Giving way to an edit

- **Work is done in whole units.** A unit is one kept answer made or compared: one paragraph's
  pieces, breaks or landing; one frame's grade; one page's picture.
- **A unit is small and bounded.** The breaker has a work limit (ruled, provisional), so the
  longest unit has an end.
- **Between units the program looks again.** An edit goes before any waiting unit. So an edit
  waits for at most the one unit in hand on the document's own thread.
- **A unit is never stopped part-way.** The older server did the same: a running job that had
  been overtaken was "finished and thrown away" (Placement 5, L168).
- **Background work reads one named state of the document.** The Document brief's Gen 13 lets
  a caller keep the document from before a change at a cost that does not grow with what the
  change left alone.
- **A unit that finishes for an older state** is kept only if its inputs agree with the new
  state. That is the same comparison as any reuse. Otherwise it is dropped. It is never shown
  as current for a state it was not made from: "A late result belongs to its original
  revision" (the owner, 2026-12-11).
- **Results are taken in a fixed order** (F3), so what is on hand does not depend on which
  core finished first.

The placement work brief's decision 14 proposed a rule that the guide does not yet have. This
brief leans on it and proposes it again: "P6. An answer never depends on the count of cores or
on the order of work. Background work reads one named state of the document, and an answer for
an older state is never shown as current."

## 11. The four questions of guide rule A6

- **What goes in the journal.** Nothing. A page state, a want, a doubt, a list of inputs, a
  picture and an order of work are none of them records. No change to a page state is a
  change to the document, so none can be undone and none is sealed. A read made by a script is
  recorded by Record's own rules, which this brief does not change (section 8).
- **Where it rounds.** Nowhere. Nothing here does arithmetic on a length. Inputs are compared
  as whole numbers, exactly. Nearness is a whole count of frames or of pages. A budget is a
  whole count of units of work, so an answer never depends on a clock. A page's picture is
  the window's, in free doubles, and is never read back (F4).
- **What shows before it settles.** The table of section 5. In short: the provisional layout
  for the paragraph being typed (ruled); the last picture, flagged waiting, for a page in
  doubt; frames and pictures without text, flagged waiting, for a page with nothing on hand;
  the last whole layout, flagged not settled, when the laps do not settle (ruled). Nothing
  from an answer in doubt is shown as current, and nothing in doubt is saved, printed, proved
  or answered through the door.
- **What its cache depends on.** The kept answers depend on their own full lists of inputs,
  which are the two briefs' (section 6.2). A page's picture depends on row A of section 6.3,
  and is kept with the name of the state it was drawn from. Doubt is not a cache: it is a
  hint for the order of work, and nothing is believed on its word. A page state is not a
  cache either: it is worked out from the wants and what is on hand each time it is asked.

## 12. One ordinary editing session (guide rule A7)

This walks the proposed behaviour once every slice of section 17 is built. It is not today's.

The author has a report of 40 pages in one docket, with two stories. The main story runs
through one frame on each of pages 2 to 40. A sidebar starts in a frame on page 3 and is
continued in a frame on page 30. Page 12 has a picture that the main story wraps round. A
sentence on page 4 says "see page 31", where a heading stands. So the settling need is page
numbers.

1. **Opening.** Only records were saved, so every page is cold. Pages 1 and 2 are in view and
   are hot. Their frames and pictures are drawn at once from the records, with the waiting
   flag; the text appears as the main story is landed from its start, which is quick for
   page 2. The work goes on down both stories on spare cores. The first lap has the reference
   on page 4 blank. When all 40 pages are current, the second lap fills in "31". Only that
   paragraph's pieces are in doubt; the number fits its line; the paragraph ends where it
   did, and the work stops. The third lap finds nothing moved, and the layout has settled.
   Until then the reference is flagged not settled. Laps two and three worked a handful of
   units, not 40 pages each.
2. **Scrolling to page 20 while that first lap runs.** Page 20 becomes hot and pages 1 and 2
   warm. If the work has passed page 20 it is shown at once. If not, the author sees its frame
   and the waiting flag, and the text when the work arrives. The order within the story does
   not change, since page 20 needs the pages before it. The drawing does: page 20 is drawn
   before pages 3 to 19.
3. **A word typed on page 38 that fits its line.** The provisional layout respaces the line.
   At the pause the paragraph settles to its true breaks and ends where it did. The work
   stops there. No other page is flagged. The work is one paragraph's pieces, breaks and
   landing, and no other page is visited, whether the document has 4 pages or 4,000.
4. **A sentence typed on page 5 that adds a line.** At the pause the paragraph is one line
   longer, so the next paragraph starts lower and the work does not stop. Pages 5 and 6, in
   view, are worked first. Every later landing of the main story is in doubt; pages 7 to 40
   keep their pictures, and would show the waiting flag if looked at. The work goes on down
   the chain in the background. On page 12 a paragraph beside the picture takes up the extra
   line and ends where it did. The work stops. Pages 13 to 40 are current again without
   having been worked. The heading on page 31 did not move, so the reference on page 4 is
   not in doubt and no observation lap runs.
5. **The same, had nothing taken up the line.** The work runs to page 40. The heading moves
   to page 32. The reference on page 4 is put in doubt; its paragraph is given "32"; the line
   takes it up; an observation lap finds nothing else moved. If something had kept moving for
   five laps, the author would see the last whole layout, flagged not settled, naming the
   reference and pages 31 and 32 (ruled).
6. **A line typed in the sidebar on page 3 that runs over.** The line lands in the sidebar's
   frame on page 30. That frame is next along the chain, so page 30 is worked straight after
   page 3, ahead of pages 4 to 29, which do not change. The main story is not asked again:
   its chain is its own.
7. **Dragging the picture on page 12.** During the drag the window draws a quick answer and
   stores nothing (T4). On release there is one record. The grades of the frames under the
   picture are made again; the paragraphs beside it are asked again whole; the doubt runs
   down the story from the first of them, as in step 4.
8. **Changing the body style's size while looking at page 20.** Every paragraph's pieces are
   in doubt, from the first. Page 20 cannot be true before pages 2 to 19 are landed again. It
   shows its last picture, flagged waiting, until the work arrives. This is the honest worst
   case: the wait grows with the pages before the view. Working pieces do not remove it.
9. **Finding a word that stands on page 33.** It is found in the story's words, which are
   records, at once. Showing it makes page 33 wanted.
10. **Running the numbered captions script.** It reads the figures and their placements. Those
    are records and links, complete for every page, cold ones included. No page is worked for
    it. A script that asked which page a heading is on would wait for a current, settled
    answer.
11. **Saving while the background work of step 8 still runs.** The save waits for every page
    to be current and for the laps to settle, as ruled for the provisional layout. Nothing of
    states or doubt is saved. Whether the records may be written at once and the proof follow
    is open (section 19, point 3).
12. **Printing or exporting.** The same wait. Nothing is printed from an answer in doubt.
13. **Leaving the document open through a long session.** If the room for kept answers fills,
    the pages furthest from the view cool, one at a time. Coming back to one, the author sees
    the waiting flag for a moment, and then the same page as before.
14. **Closing and reopening.** Every page is cold again. The same lines come back.

## 13. Words this brief uses that the guide does not define

These need entries in guide section 2 before the brief is ruled (H10). Each has a proposed
one-line meaning for the word keeper.

- **Page state:** how soon a page is worked and how much of its worked-out answer is on hand;
  one of hot, warm and cold. Never saved.
- **Hot,** of a page: wanted now.
- **Warm,** of a page: not wanted now, with kept answers on hand.
- **Cold,** of a page: not wanted now, with nothing worked out on hand.
- **Want:** a call on a page from the window or from a waiting request. Not part of the
  document.
- **On hand:** kept in memory for this session.
- **Current,** of a kept answer: every one of its inputs agrees with the document as it stands.
- **In doubt,** of a kept answer: an input of it has been written since it was made, or an
  answer before it in its story is in doubt, and it has not yet been compared or made again.
- **Stale,** of an answer: given or shown as current when it is not. Always a fault.
- **Input:** one thing a kept answer was worked from, recorded with that answer.
- **Dependency:** the tie between an answer and one thing it was worked from. Two kinds are
  named apart: a kept answer's **input**, never saved; and a record's **worked from** name,
  saved, which is Record's.
- **Frontier:** the first paragraph of a story whose landing is in doubt.
- **Starting state:** what a paragraph's landing starts from: the frame, the top, the space
  owed and the end of the paragraph before.
- **Unit of work:** one kept answer made or compared.
- **Working piece:** a stretch of one story between two paragraph starts, worked as one unit
  on a spare core. The distributor brief proposed the word; the guide's is synthetic docket.
- **Coverage:** whether an answer is complete, or in part with what was not reached named.
- **Waiting:** the flag on a page shown from an answer in doubt, or with its text not yet set.
- **Cool:** to go from hot to warm, or from warm to cold.

**Words with a second meaning, for the word keeper.**

- **Dependency** has at least four uses today: the door's `Dependency` (a read of one story's
  text); the reason "Dependency" in Studio's review of removing a page; the order Document
  works formulas in; and the Record brief's "every dependency a run reads". The plans also use
  it for outside code. This brief says "input" for its own meaning, to keep clear of them.
- **State** is the door's and Record's word for a named state of the document. This brief
  always writes "page state" in full for its own.
- **Held** already means text that does not fit its frames. This brief says "on hand" for
  what is kept in memory.
- **Warm** and **cold** have the old meaning of section 3.7.
- **Current** is also used of a revision. **Settled** stays as the distributor brief has it: a
  finished, stable answer after laps. A page can be current while the project is not settled.
- **Mark** has three meanings already, so this brief does not use it; what is shown is a flag.
- **Walk** is Numbers' word for the walk through nested levels, so this brief says the work
  "goes down the story".

## 14. What this brief holds, and what it does not

**It holds:** what a page state is and what each of the three means; current and in doubt; the
wants; the rule of truth; what is shown for a page that is not current; what a dependency is,
its grain and its full list; how a change travels and where it stops, for pages; how laps and
cold pages fit; where it lives; the order of work; how it is proved; when it is built.

**It does not hold:**

- **The lists of inputs.** The text engine brief owns the first two and the distributor brief
  the third. This brief refers to them and restates none.
- **The stop itself, softening one, and the provisional layout.** The distributor brief's and
  the text engine brief's, ruled.
- **The laps:** their count, the order of their stops, and what is handed back unsettled.
  Ruled, in the distributor brief.
- **The names a record was worked from.** Record's (its decision 8d), with the door's Wfm 4.
- **The proof of a saved result.** The text engine brief's section 8.
- **How pages are added and removed** as text grows and shrinks. Studio's.
- **Shared work.** Step 17. What a slave copy has on hand is not looked at here.
- **The look of the flags.** The owner's, by eye.

## 15. Where this brief meets its neighbours

Each point names the brief or rule, and says whether this brief agrees, adds or differs.

- **The distributor brief, sections 6, 6a and 6b; decisions 10, 12, 14, 25, 26, 34 and 36.**
  Agrees. This brief builds on its kept answers, its lists, its stop, its laps and its
  provisional layout, and changes none. It adds the use of the lists to find doubt.
- **The text engine brief, section 6 and section 8.** Agrees: nothing is saved; an answer that
  is "stale, absent, partial or unsettled means unverified". Its open point, whether settled
  is judged per story, per docket or per project, is not settled here. This brief adds that
  current is judged per kept answer, which is a different question.
- **The Document brief, Gen 16 and decision 21.** Agrees. Gen 16's statement of what each of
  Document's answers depends on is where rows H, I and M of section 6.3 get their inputs.
- **The Record brief, decision 8d.** Agrees, and keeps apart from it (section 8).
- **The door brief, Wfm 4.** Its open encoding is not settled here; one sentence is offered
  (section 8).
- **The door brief, Ltr 5. Differs in one point.** Ltr 5 allows that from step 16 an older
  answer may be handed out in place of a settled one. This brief recommends the door never
  answers a read with an older landing (section 4.4). The owner should rule which.
- **The placement work brief, decision 13. Differs.** It says that at step 9 "After one typed
  letter the whole text is asked again" and that the early stop "is not built at step 9". The
  distributor brief's kept answers, ruled on 2026-12-19, have the stop. This brief follows the
  distributor brief. The placement work brief is unruled and older.
- **The placement work brief, decision 14.** Agrees: no state in placement work; every answer
  names its state. Its rule P6 is proposed there and is not in the guide; this brief needs it
  (section 10.3).
- **The placement work brief, decision 12, and guide P3.** Agree with section 5 as proposed.
  They would differ from a quick layout begun from the estimate, which is why that is not
  proposed (section 19, point 1).
- **Guide P4. Adds.** "Near the edit" is read as along the chain first (section 10.2). The
  guide's wording should say so if decision 18 is ruled.
- **Guide section 2, "Synthetic docket". Differs in wording.** It speaks of a piece "a long
  docket is split into". With several stories in a docket, the piece is a stretch of a story.
  The distributor brief raised this first.
- **Guide build order, step 16, and the alpha.** Synthetic dockets and background work are
  step 16, outside the alpha by the owner's ruling. So most of this brief is outside the
  alpha unless he rules a slice in (section 17).
- **The alpha plan, test SP1.** "Cold pages" there has no stated meaning. Section 16 proposes
  one. The handoff it comes from says "cold pages read".
- **The alpha plan, test V5.** It asks that one edit shows in "thumbnails and exports
  included" with "No stale answer". Agrees: a small picture in view is a want (section 3.5),
  and a picture in doubt carries a flag and is not a stale answer in this brief's meaning.
  The owner should confirm that a flagged old picture passes V5.
- **The Studio plan, row C12. Differs in size.** It benchmarks 500 pages. The owner's ruling
  of 2026-12-20 sets 4, 40, 400 and 4,000. The ruling is later and governs.
- **The Studio plan, row C12's fast path, and row C7f. Overlap, not settled.** They speak of
  "change reports and reverse dependencies" and of stopping when "remaining dependencies
  agree". That is Studio's own travel, for page counts, folios, contents and references. This
  brief's travel is for kept layout answers, which Studio may not hold. Whether these are one
  mechanism with two holders or two mechanisms is section 19, point 4.
- **The owner's note of 2026-12-11 on Save** (the placement work brief, decision 14) asks for
  "time for Save to return" to be measured apart from "time until the complete witness is
  verified". The ruling of 2026-12-19 says a save "waits for the true answer". These may
  differ; section 19, point 3.

## 16. Proofs this brief owes (decisions 20 and 21)

### 16.1 By comparison

The distributor brief's comparison is the model. A layout reached through page states, doubt
and kept answers is compared with a layout made with every page cold and nothing kept, on one
thread. The breaks, the methods, the findings and the positions must all be equal.

- **After every kind of change.** The distributor brief lists seven: an edit; two separate
  frame resizes; adding a frame; removing a frame; moving a picture; changing tabs; changing a
  keep rule. This brief asks for the walk over every kind of change the Document brief's Gen
  15 lists, since a claim of "never" is checked against every item (X8).
- **Every input moves something.** For each input in each list, one case where changing it
  must move the layout made cold. A case that cannot fail is removed (X6). The old program
  found four such cases only on review (Placement 7).
- **The order of work does not matter.** The same change, worked in several orders of wants,
  on one core and on several, gives equal answers.
- **A want changes no answer.** Scrolling, at any moment of the work, changes no line.
- **Cooling changes no answer.** A page cooled and worked again equals itself.
- **An edit during background work.** The end state equals a layout made cold from the final
  document.
- **Drift** (X10). Many edits, each taken back, end on the first layout exactly. Neither old
  system had this test (Placement 7, L174).
- **The stop.** A local edit visits the same count of pages at 4 and at 4,000.
- **Stories apart.** A change in one story puts no answer of another in doubt, unless a frame
  of the first is an obstacle to the second.

### 16.2 Planted faults (X6)

Each must be caught, and the list says by what.

| Planted fault | Must be caught by |
|---|---|
| A written input puts nothing in doubt | The comparison of inputs at reuse |
| An input is left off a kept answer's list | The comparison with all cold |
| A comparison at reuse is skipped | The comparison with all cold |
| A unit made for an older state is taken as current | A case with an edit mid-work |
| A picture is kept by its place in the order | A case that moves a page |
| A page in doubt is shown with no flag | A case that reads the flags |
| An answer in doubt is given through the door | A case that reads mid-cascade |
| A link on a cold page is left out of an answer | A case with every page cold |
| An incomplete answer is spelled as an empty one | A case with a link out of reach |
| The stop is taken where the starting state differs | The comparison with all cold |

The second row is a fault the old program met four times in one function (Placement 2, L158).
No check short of the comparison with a layout made cold can catch it, since the kept answer
and its own list agree with each other.

### 16.3 A standing check in the running program

The older server placed the text in full on a second thread after each quick answer, and
compared the two line by line. That count found four differences in one month (Placement 5,
L170). Proposed for step 16:
when the program is idle, background work takes one current page at a time, works it with
nothing kept, and compares. A difference is a fault of Verity, named to the author, and the
answer made cold is the one kept. It is not proposed for the alpha.

### 16.4 What test SP1 should measure

The alpha plan's SP1 reads: "Every session operation against November: line ends, first
paint, reflow settled, cold pages." Proposed meaning, for each operation below, at 4, 40, 400
and 4,000 pages:

- **Counts:** pages visited; paragraphs asked again; frames landed again; kept answers
  compared; kept answers reused; laps run; and **pages worked with nothing kept**, which is
  the proposed meaning of "cold pages read".
- **Times:** until the page in view is true; until every page is current; until settled.

The operations: opening; a jump to the last page straight after opening; a local edit in the
middle that moves nothing past its paragraph; an edit that pushes a line through every later
frame; a change to the body style; a save straight after that change.

The counts need no clock, so they can be held by the gate at once. The times are recorded and
judged by the owner until budgets are set (P5; tech debt "The alpha has no speed number").

## 17. When it is built (decision 22)

Nothing here is built ahead of need. The alpha's document has four pages, and at four pages
every page is wanted.

- **Slice 0, inside the alpha.** No page state. Every change is worked through before
  anything is answered, so nothing is ever in doubt when it is shown. What is built rides on
  work the distributor brief already owes: the kept answers with their lists; the stop; the
  comparison with nothing kept. This brief adds three small things: the work counts of 16.4
  on every layout; the rule of truth written as a rule of the door's reads; and the words.
- **Then measure.** Test SP1 at the four sizes. This is the owner's "measure first".
- **Slice 1, only if the measurements ask.** Wants, the order of work, doubt and the waiting
  flag, all on the document's own thread, with warm pages' pictures kept within the session.
  It needs no spare core. If typing at 40 or 400 pages is slow without it, it is pulled into
  the alpha by ruling. Otherwise it comes with step 16.
- **Slice 2, at step 16.** Spare cores (P1), working pieces, cooling and its limit, and the
  standing check.
- **Slice 3, later and by ruling.** Saved pictures; a quick layout from the estimate.

**What each slice leans on.** Slice 0 needs the distributor's landing to be in placement work
(its decisions 1 and 33). Slice 1 needs the door to hold the kept answers (the door brief's
Ltr 5, unruled) and the placement work brief's P6. Slice 2 needs open ruling 12.

## 18. What this brief has not checked

- **Any code.** Every statement about the code is the lead's reading of 2026-12-20 or is taken
  from another brief. The brief writer may not read the code.
- **Any speed.** Nothing was built, run or timed. The cost of comparing inputs before every
  reuse is not known. Nor is the time to land 400 or 4,000 pages from cold, on which several
  recommendations rest.
- **Whether the window keeps pictures of pages today,** and under what.
- **Whether the door's `observe` compares values or stamps.**
- **How the host's own loop orders its work today.**
- **Other programs.** What is said of InDesign, Word, LaTeX, Typst, a browser and a
  spreadsheet is from the brief writer's general knowledge, checked against nothing here. How
  InDesign, Quark and Word schedule their layout work inside is not known.
- **The diagrams** of `docs/plans/DOCKET_ON_THE_PAGE_DIAGRAMS_2026-12-20.html` were not used
  as evidence.
- **Shared work.** Not looked at.

## 19. Points this draft could not settle

Each needs the owner's ruling or a reader of the code. None is settled here.

1. **A quick layout from the estimate** for a far page with nothing on hand (decision 9). It
   would shorten the worst wait of section 12, step 8. It would also draw text that then
   moves, and have placement work hand out a quick answer. Recommended: wait for the
   measurements.
2. **Whether an `Observation` may stand for the comparison of inputs** (section 6.4). It may
   if it compares each read by value. It may not if it compares one stamp for many reads,
   which the distributor brief's section 6a forbids. A reader of the code must say.
3. **Whether a save waits.** The ruling of 2026-12-19 has a save wait for the true answer. The
   owner's note of 2026-12-11 measures Save's return apart from the witness. Proposed for him
   to rule: the records are written at once, and only the proof waits. This brief's session
   walks the ruled wording.
4. **Studio's travel and this one** (section 15). Page counts, folios, contents and references
   are Studio's, and Studio may not use placement work. Rows H and N of section 6.3 cross
   that line. Open: whether Studio hands the shown values in as inputs and is told only "this
   lap is whole", as proposed, or whether one part must own both.
5. **Which part starts and owns the threads** of background work. Proposed: the program (P1),
   handing units that placement work ordered to the spare cores, and results back to the
   door. Not checked against the code standard's ban on interior mutability in the core.
6. **Skipping an observation lap by dependency** (section 7.4). Shown to be safe here only for
   page references. For footnotes it needs its own argument.
7. **A page count read while a story is in doubt.** The count is a record, so the rule of
   truth answers it at once. But where the setting is grow, the work in hand may be about to
   add a page. Open: whether such a read waits.
8. **The limit on what is kept, and the budgets** for the wait of section 4.3 and for the
   waiting flag. All from measurement; none proposed.
9. **Whether the owner wants to see the states.** Recommended: not on the page. The project
   map could show them.
10. **Saved pictures** (decision 10), and what "as last saved" would look like.
11. **The words** of section 13, above all "dependency", "state" and the old "warm" and "cold".
    The word keeper has not read this brief.
12. **Test V5** (section 15): whether a flagged old picture in the Pages panel passes it.

## 20. What follows

1. The second opinion from the other model family (W4), a blind read, and the word keeper's
   read are owed before the owner rules.
2. The owner rules. Decisions 1 to 6, 8, 11, 12 and 22 carry the rest: they fix the meanings,
   the rule of truth, what a dependency is, and that nothing but counting is built now. The
   others can wait for the slice that needs them.
3. The lead writes each ruling into the guide (section 2, P3, P4 and a new P6), into the
   briefs named in section 15, and into `docs/TECH_DEBT.md`, one entry for each ruling, with
   the moment to revisit that its decision names.
4. Slice 0's three additions go to the planner with the distributor's work (W2).
5. Test SP1 is measured at the four sizes, and decision 22 is looked at again.
