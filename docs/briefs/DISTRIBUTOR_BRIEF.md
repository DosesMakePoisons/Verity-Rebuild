# The distributor: the brief

**Draft 4, 2026-12-19, written by the lead on the owner's word. Proposed; not ruled, except the
three things marked "the owner, 2026-12-19".** It has had no second opinion (W4) and no blind
read. Nothing is built from it before he rules.

The owner asked for this brief on 2026-12-19: "write out a proper brief and start a new fable
chat with opus and sonnet workers to start planning out the cleanest way to get that going,
including grading text frames by width per line and the prospective text that may fit into and
how it may be distributed." Draft 2 takes in the nineteen changes that the planning session
asked for; section 13 lists them. The owner's word for it: "yes, bring the plan over and revise
the brief". Draft 3 takes in what four readers found in the sources the owner then supplied in
one file (`Typesetting sources.txt`); section 13 lists that too. Draft 4 fixes what two reviews
found, with `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`. His word for it: "lets do a blind
review and a knowing reviewer to both look to consolidate the plan and then compare and
consolidate that".

Rules are cited by their guide names. "The plan" is
`docs/plans/DISTRIBUTOR_PLAN_2026-12-19.md`, which has the file and line for each statement
about the code. "The seam sheet", "the placement sheet" and "the shape sheet" are the three
ruling sheets of 2026-12-19 in this folder. Nothing was run for this brief or for the plan.

## 0. Why this brief exists

The guide gives the distributor one line: "the part that sends linked text into frames"
(section 2), and puts it in placement work (section 9). No brief says how it does that. The
placement work brief and the text seam brief each describe part of it, neither is ruled, and
the code was built from both.

The result, read from the code on 2026-12-19:

- **The distributor's job is in three places.** The code that puts lines into frames is inside
  the text seam crate. Growing a docket's text into new frames is in Studio. The Placement
  crate is small, and 27 of the 48 rows of the placement sheet are not built there.
- **The engine is asked too little.** It is asked for one line, from one place in the text, at
  one width. It never learns the widths of the lines that follow.
- **So the engine has to assume them.** The one engine that can choose the best breaks for a
  whole paragraph plans the rest of the paragraph as if every later line had the width of the
  line it was asked for. When the next line turns out to have another width, it plans the rest
  again at that width. It takes lines one at a time, first fit, only when it finds no plan. It
  reports none of this.
- **Where that bites today.** No frame in the window has an obstacle, so text never runs around
  a shape there. The assumption fails today only where a paragraph crosses into a frame of
  another width. It will fail on every line beside a picture once frames can hold one.
- **The rule for how much width a line has is nowhere written.** Its pieces are in shape work,
  the seam and Placement, each built without a ruling, and they reach each other through a
  callback.

This brief puts the distributor in one place, gives it one written rule for a line's width, and
changes what the engine is asked so that it can plan a paragraph across lines of different
widths.

## 1. What the owner has said

- **The distributor lands the lines.** The owner, 2026-12-19: "it seems like seam lands the
  lines is the answer", and then, to the layering in section 3 of this brief, "yes that
  matches".
- **Typst is retired.** The owner, 2026-12-19: "Typst is being retired for our own code. we are
  working it out of the program." The engine in this brief is Verity's own.
- **The old builds are not the record.** The owner, 2026-12-19: "some of these ideas and
  verbiage is from the previous builds, but they may not be a good record to consult." This
  brief uses the guide's words as defined in section 2 of the guide and asks for no look-backs.

## 2. Decisions for the owner

Each line gives the recommended answer and the other choice. The reasons are in sections 3 to
8 under the same numbers. Decisions 13 to 21 are new in draft 2.

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 1 | Where does the distributor live? | In placement work, as the guide says. The seam crate keeps only the question and the answer | Leave the landing code in the seam crate | Which crate holds the landing code; the parts table |
| 2 | What decides where a line stands, up and down? | The leading alone. A line gap the author sets is kept, and the engine is asked again from that line. The line height in percent scales the letters and no longer moves the line | Each line's own rise and fall, from its fonts | Every baseline; the gap tool's two settings; whether widths can be known before the engine is asked |
| 3 | What is the engine asked? | One paragraph from a start, against a list of line widths in order | One line at one width, as today | The engine interface; both engines and the seven test engines |
| 4 | Is there one written rule for a line's width? | Yes: the wrapping rule of section 5 | Leave it to the code in three parts | Text beside pictures, in odd-shaped frames, and in plain ones |
| 5 | When a band has more than one opening, which is used? | The widest; on a tie, the one nearest the start of the line | Every opening that is wide enough, so text sets on both sides of a picture | How text looks beside a picture in the middle of a frame |
| 6 | Is a frame graded before any text is asked about? | Yes: the grade of section 6 | No grade; widths are found line by line as the text lands | Whether the distributor can plan ahead and work in pieces |
| 7 | How is the text that may fit worked out? | From the grade and a measure of the text's natural length, as an estimate that the landing then corrects | Not estimated; found only by landing | Where a long docket is cut into working pieces (P2) |
| 8 | An overrun line | Placed, and reported as a finding | The whole placement refused, as today | A line that one letter, or one joined pair, is too wide for; later, an object set in a line |
| 9 | Lines that would overprint | Refused where the line is placed, with a fixed name | A floor of one unit, as today | Two settings that are each allowed alone |
| 10 | The check of a landed result | The full check always runs, in every build | The narrower check on the reused path, as today | The build a user runs |
| 11 | When the text does not fit its frames | Hold by default; grow as a setting; and spill, meaning lines run on below the last frame, as a second setting | Hold and grow only, as today | A fourth stored word beside `inherit`, `manual` and `automatic`; older builds would refuse a file that uses it |
| 12 | Is the grade or the landed result saved? | No. Both are worked out again on opening | Save the lines as records | What a file holds |
| 13 | What follows the list of widths? | The question says one of two things: the last width repeats, or there is no more room. A whole-paragraph plan that meets "no more room" plans as if the last width repeated, and hands back only the lines that fit | The list simply ends, and each engine decides | Whether lines already set change when a frame is added |
| 14 | May a paragraph be planned across a frame break? | Yes | No: each frame's part of a paragraph is planned alone | Resizing a later frame can change the same paragraph's breaks in the frame before it; kept lines can be reused only from a paragraph's start |
| 15 | Who owns the keep rules (lines kept together, a heading kept with what follows)? | The distributor: it removes the places a rule forbids and asks again, a bounded number of times | The engine | Where a paragraph may break across frames; the number of tries must not become a second unruled round |
| 16 | Where are indents measured from? | From inside the chosen opening, not the frame's edge. An indent that leaves less than the least width is refused | From the frame's edge | A paragraph beside a picture is indented from the picture |
| 17 | The least width of a line | One leading | A share of the full line: the written rules for setting Japanese leave the space empty at a quarter of the line or less | Which openings count; known without text, which the grade needs |
| 18 | How far down a line moves when its band is blocked | One leading, as today | One unit | Whether lines stay on the steps the frame's first line set |
| 19 | How an obstacle is grown | By a square of its clearance on all four sides, with half its stroke added, as the code does. The clearance is stored on the object | By its true outline | A new saved field on the object |
| 20 | Does the file record which rules made a layout? | Struck: see text engine 18 and 32. Their one rules number covers the distributor's rules too, and the distributor hands back the values the proof of a result is made from. A docket whose round ends "not settled" gets no proof | — | — |
| 22 | How does something taller than a line stand on a fixed leading? | It takes a whole number of lines, and stands within that space. Headings, space between paragraphs, and anything set large are sized this way, so the text after them is back on its steps | It takes the room it needs, and what follows is off the steps | Headings and large letters; columns that line up |
| 23 | May one line be left alone above or below an obstacle? | No. A single line stranded beside a picture is moved | Yes | How text looks around a picture |
| 24 | What if a mark above or below a line is too big for the gap? | It is drawn and reported as a finding. The line does not move | The line moves to make room | Raised figures, notes between lines, accents on capitals |
| 21 | Is an odd-shaped frame wanted soon? | Not yet. Prove the rule's shaped case in tests only | Yes: a Document decision, since nothing can store such a frame today | Whether Document changes now |

Decisions 2 and 3 carry the rest. If 2 is yes, the widths of the coming lines can be known
before the engine is asked, and 3 is cheap. If 2 is no, a line's width depends on the break
chosen and the break on the width, and 3 needs a round of passes.

**One thing must be settled before any of the numbers above can be ruled** (the plan, section 7,
item 18). A unit is 1/50,800 of a point. The Windows host hands frame boxes such as 40, 60, 240
and 120 straight in as lengths, and its line gap is 8 to 96 raw units. Those make sense only at
the host's own scale. A least width, a clearance and a leading cannot be given as numbers until
the host's scale is settled.

## 3. The layers (decisions 1, 3, 13 and 14)

1. **The docket owns the whole linked text.** Nothing in this brief changes that.
2. **The distributor picks the paragraphs to work on.** It walks the docket's frames in order
   and grades each one (section 6).
3. **The distributor asks the engine** for one paragraph, from a start, against the widths of
   the lines that paragraph will stand on.
4. **The engine chooses the breaks and the spacing** across all of those widths, and hands back
   the lines.
5. **The distributor lands the lines** in their places and checks the result.

The seam is steps 3 and 4: one question and one answer. It holds no frames and lands nothing.

**The question, in words.** Here is one paragraph, and the place in it to start from. Here is
a list of widths, one for each coming line, in order. After the list, either the last width
repeats, or there is no more room. Set as many lines as the text and the room allow.

**The answer, in words.** Here are the lines. For each: where it ended and how, how far short
of its width it fell or how far over it ran, and how much was added to or taken from its
spaces. Here is why I stopped: the text ended, or the room ended at this place. Here is how I
chose the breaks: as asked, or I fell back, with a fixed name for why.

**Why the engine is given a list.** A breaker that plans a whole paragraph needs every line's
width before it starts. Given one width it must assume the rest. That is the fault of
section 0.

**Across a frame break** (decision 14). The list of widths may run from the end of one frame
into the next. The plan is then better, and it has a cost: resizing the later frame can change
the breaks in the frame before it.

**The first-line indent is the distributor's.** It takes the indent off the first width. Today
the host's engine reads the indent itself and adds it back to guess later widths. That guess
goes.

## 4. Lines stand by the leading alone (decision 2)

The leading is the distance from one baseline to the next. Decision 2 asks whether that distance
is the only thing that sets where a line stands.

- **By the leading alone:** the first line of a paragraph stands at a known place. Every later
  line stands one leading below the line before it. A tall letter, a large word or a raised
  figure does not move the line or its neighbours. Lines that are set too close overlap, and
  that is the author's setting to change.
- **By each line's own rise and fall:** a line with a tall letter takes more room, and every
  line below it moves down.

The first is how a page is designed: a body text on a regular grid, facing columns that line up
across the page, and a result that does not change when a font draws one letter a little
taller. It is also what makes this brief work. If the leading alone sets a line's place, the
place of line `k` is known before any text is set, so its width is known too.

**What it costs.** An author who wants a large letter inside a paragraph must add the room by a
setting. The program will not make room unasked.

**Tall things take whole lines** (decision 22). The written rules for setting Japanese hold a
page to a fixed pitch and still allow large headings: a heading is given a whole number of the
page's lines and stands within that space, so the text after it is back on its steps. Space
between paragraphs is given in whole lines for the same reason (`Typesetting sources.txt`,
lines 15629, 19167 and 20891). One frame-based typesetter ships the same thing as a grid mode
and calls the other way "fiddly" (lines 1949 and 2788).

**Where those rules let lines leave the pitch.** Notes and quotations in smaller type, a
paragraph whose size or gap is not the page's, and several pictures spaced evenly (lines 16155,
20968, 20863 and 20950). So "by the leading alone" is a rule with named exceptions, and each
exception is a paragraph with a leading of its own, which section 6 already allows.

**What those rules leave unsaid** (decision 24). Marks above and below a line sit in the gap and
may narrow it, but the gap must be made big enough for them, and the rules do not say what
happens when it is not. This brief does: the mark is drawn, the overlap is reported, and the
line stays. They also let ink reach outside the frame on a column's first and last lines.

**The two settings of today.** The host's gap tool stores a line gap and a line height in
percent. Both are stored against the place in the text where a line starts, so where a line
stands depends on where the line before it broke. Under decision 2:

- a line gap the author sets is kept, and the engine is asked again from that line, since the
  lines below it have moved;
- the height in percent scales the letters and no longer moves the line.

Today the two are limited apart, with no check on the pair, so an author can set lines one unit
apart with no refusal (the seam sheet, rows A and B). Decision 9 is the answer to that.

## 5. The wrapping rule (decisions 4, 5 and 16 to 19)

One rule gives the width of a line in a plain frame, an odd-shaped frame, and a frame with
things in it. Everything is in whole units, measured from the frame's own top left corner.

1. **The band.** A line with top `t` and leading `L` stands in the band from `t` up to, but not
   including, `t + L`. Its baseline is the band's bottom.
2. **The free space.** Take the inside of the frame. Take away every obstacle, each grown by a
   square of its clearance on all four sides, with half its stroke added. A place is free only
   if it is free at every height of the band.
3. **The openings.** What is free is a list of openings, left to right. Each includes its left
   edge and stops just short of its right edge. Two things that only touch do not block each
   other.
4. **The least width.** An opening narrower than one leading is dropped.
5. **The choice.** Take the widest opening. On a tie take the one nearest the start of the
   line: the leftmost for text that runs left to right, the rightmost for right to left.
6. **Indents.** The paragraph's indents are taken off inside the chosen opening, not from the
   frame's edge. An indent that leaves less than the least width is refused.
7. **No opening.** If nothing is left, no line stands in that band. Move the top down by one
   leading and try again.
8. **The end.** A line fits while its baseline is not below the frame's bottom. A baseline
   exactly on the bottom fits. A frame with no band that has an opening holds no line.

**Letters that hang below the baseline** are outside their own band, since the band ends at the
baseline. The clearance is what keeps them off a picture below. An author who sets no clearance
may see them touch.

Every rounding in the rule is named (N3). Four have no name today: the slanted edge, the curve,
the half stroke, and the height of a line. Each needs a cause ruled with the part that first
uses it.

Shape work does the cutting of a shape by a band. The distributor owns the rule, as one function
that takes a band and gives the chosen opening. Nothing else decides a width.

**What exists today.** Shape work can already cut the inside of a shape by a band, and only
tests call it that way. It grows an obstacle by a square. Placement picks the widest opening.
The seam moves down past blocked bands. None of these has a ruling. The plan, section 1.2, sets
each step beside the code.

**No line left alone** (decision 23). The same rules never leave a single line of text above or
below a picture (line 20132). In the grade that is a rule on stretches: a stretch of one place
beside an obstacle is dropped.

**Decision 5** is the one an author will see. Text on both sides of a picture is common in
magazines and hard to read when the picture is wide. The recommendation is the widest opening
only, with both sides left as a later setting.

## 6. Grading a frame (decision 6)

The owner's words: "grading text frames by width per line".

One list of lines for a frame is not enough, because the top of the next line moves at every
paragraph end and a heading has its own leading. So the grade is in three parts.

- **The survey** is the frame with its obstacles made ready, once. It needs no leading and no
  text. It knows the height at which each obstacle starts and ends, so a band that meets
  nothing is answered without any cutting.
- **A place** is where one line may stand: its top, its baseline, and its opening.
- **A stretch** is a list of places read off the survey for one leading, starting at one top,
  going down to the frame's bottom, with blocked bands already left out.

**The grade** of a frame is its survey and the stretches read from it so far.

A place depends on four things only: the survey, the top, the leading, and the direction of the
text. So a place is worked out the first time it is asked for and kept. Body text shares one
long stretch. A heading in the middle starts a second at its own top with its own leading.
Nothing is graded once for every paragraph.

A plain frame needs no list at all. With no obstacle, the count of lines is the height divided
by the leading, rounded down, and every opening is the full width.

A grade says how many lines the frame can hold at a leading, the width of each, where the
widths change, and their sum, which is how much text the frame can hold.

A grade changes only when the frame or an obstacle changes. Typing does not change it. Whether a
kept grade gives the same answer as a fresh one is a proof this brief owes.

## 7. The text that may fit, and how it is shared out (decisions 7, 11 and 15)

The owner's words: "the prospective text that may fit into and how it may be distributed".

**The estimate.** The engine can measure a paragraph's natural length: the width it would have
on one endless line. Set beside a frame's grade, that says roughly how many of the frame's lines
the paragraph will take, before any break is chosen. Summed along a docket, it says roughly
which paragraphs fall in which frames and on which pages.

The estimate is not the answer. Breaks do not fall exactly, a paragraph may have to keep lines
together, and a heading may have to stay with what follows it. The landing is the answer. The
estimate tells the distributor where to start, what to work on first, and where a long docket
can be cut into working pieces so that one edit works again only its own piece (P2, P4).

**The keep rules** (decision 15) are in the code today and in no decision. Under this brief the
distributor owns them. Where a rule forbids a break, the distributor removes those places from
the list and asks again. The number of tries is bounded.

**When the text does not fit** (decision 11). The setting is stored on the docket today with
three words: `manual`, `automatic`, and `inherit`, which takes the publication's default
(`crates/document/src/pagination.rs` 84-96).

- **Hold:** the distributor reports the first text that did not fit, as today, and adds an
  estimate of about how many lines are over.
- **Grow:** stays in Studio, since adding a page changes the document and placement work writes
  none. The estimate says about how many pages are needed, so they can be added in one turn
  and corrected by one, where today ten new pages are ten turns.
- **Spill:** lines run on below the last frame's bottom. It writes nothing to the document. It
  needs a fourth stored word, and an older build would refuse a file that holds it.

Draft 1 described spill as running the text into another frame or a new page. That is grow.

**What the plan leaves to settle.** How good the estimate must be to be useful. Whether it is
shown to the author, for instance as "about two lines over". The plan recommends yes on hold,
marked "about", and nowhere else.

## 8. Words this brief uses that the guide does not define

These need entries in section 2 of the guide before the brief is ruled (H10): **band**,
**opening**, **place**, **survey**, **stretch**, **grade** and **working piece**.

The plan calls an opening a "run". That word is taken twice already: the seam uses it for what
a line holds, and shape work for a span across a strip. This brief says "opening" to keep the
three apart. The word keeper should rule on it.

## 9. What this brief holds, and what it does not

**It holds:** where the distributor lives; the wrapping rule; the grade; the estimate; the
question the engine is asked and the answer it gives; how an overrun line, overprinting lines
and a text that does not fit are handled; the check of a landed result.

**It does not hold:**

- **The engine's inside.** How breaks are chosen, hyphenation, kerning, shaping, the scripts it
  can set. That is the text engine's brief, `docs/briefs/TEXT_ENGINE_BRIEF.md`.
- **What the answer carries for drawing.** Whether the answer holds glyphs and a caret place for
  every character (the seam sheet, decision 7). It is the next decision to put to the owner. It
  does not change how lines are landed.
- **Child pages, columns, footnotes and the round of shown words.** They are in the placement
  work brief. Whether a table cell or a footnote asks the seam as a frame does is not known.
- **Removing Typst from the desktop.** Saved files hold Typst maths source, so that needs its
  own brief.

## 10. Where this brief meets its neighbours

- **The text seam brief** (unruled). Its decisions 1, 3, 4 and 7 describe an engine that lands
  the lines. Decision 1 of this brief answers the first of those the other way. Its decisions
  18, 20 and 21 fall away with Typst. Its decision 22 proposes the same least width as
  decision 17 here.
- **The placement work brief** (unruled). Its decision 4 never refuses an overrun line;
  decision 8 here agrees with it and not with the code. Its decision 3 is decision 11 here.
- **The shape work brief** (unruled). The shape sheet shows four rows against rules already
  ruled. Three of them are in code the wrapping rule calls: a half sent toward minus infinity
  (B), causes that are not built (14b), and refusals without names (14d). The fourth, child
  steps taken as lengths (D), is not called by wrapping.
- **Ties between objects,** such as "five millimetres right of that picture, locked". A
  general solver for such ties works in real numbers and its authors say a simpler method is
  far faster for chains (`Typesetting sources.txt`, lines 6526 and 7779). For Verity: refuse a
  tie that would close a circle, and work the ties out in order, in whole units. That is
  Studio's and not the distributor's, but a moved object changes a grade.
- **The ruling on a round of passes** (2026-12-10, question 4). It is Studio's round and not the
  distributor's. If decision 2 is no, the distributor needs a round of its own for line widths.

## 11. Proofs this brief owes

- **The wrapping rule, by cases.** A plain frame; a picture at one side, in the middle, and
  across the full width; an odd-shaped frame; a band with two equal openings; a frame too small
  for one line. The plan, section 1.4, works each by hand.
- **The same lines in a plain frame as today.** For a plain rectangle the new question must give
  the lines the old one gave, for each way of breaking.
- **Better lines where widths differ.** No frame in the window has an obstacle, so the case has
  to be made: a paragraph that crosses from one frame into a narrower one, and a frame with an
  obstacle built for the test. In each, planning across the true widths gives a different,
  better set of breaks than assuming one width, and the answer says which it did.
- **A later frame resized** while a paragraph crosses into it, with kept lines.
- **Every reuse case in a release build.**
- **A grade with nothing kept gives the same answer as a grade with places kept.**
- **Faults planted and caught** (X6), with whole-function faults built.
- **The stand-in engine passes the same cases as the real one** (S8), for the new question.

## 12. What this brief has not checked

- **How much better the breaks would be.** Nobody has measured it.
- **Any speed.** Nothing was built, run or timed. The plan's section 2.5 reasons about the cost
  of a grade from the code. The cost of cutting a heavily curved obstacle by many bands is not
  known.
- **Size.** The plan estimates by reading: about 1,270 lines and 36 tests move from the seam
  crate to Placement, and two engines and seven test engines take the new question.
- **Two reports from the plan's workers that nobody checked:** that drawing may go wrong after a
  word is cut inside, and that the host's looser lint list lets through what the core forbids.
- **Other programs.** How other publishing programs wrap text is not relied on here.

## 13. Changes from drafts 1 and 2

All nineteen are from the plan, section 7.

- **Corrected.** What the host's engine does when its plan stops matching (section 0). That no
  frame in the window has an obstacle (sections 0 and 11). Three shape rows, not two
  (section 10). What an overrun line is (decision 8). Two engines and seven test engines
  (section 12).
- **Made clear.** The gap and the height in percent (decision 2, section 4). The band's edges
  and letters below the baseline, the size of one step, the least width, and how an obstacle is
  grown (section 5). What spill is (section 7). The grade as a survey, places and stretches
  (section 6).
- **Decisions added.** 13 to 21, and the scale of the host's numbers under the table.
- **Proofs added.** The four of section 11 that draft 1 did not have.
- **Words.** Section 8 is new.

**Draft 3,** from the sources the owner supplied:

- **Decisions added.** 22, tall things take whole lines; 23, no line left alone beside an
  obstacle; 24, a mark too big for the gap.
- **Decision 17** has a second choice: a share of the line.
- **Section 4** names where a fixed pitch is left, and what the Japanese rules leave unsaid.
- **Section 10** notes how ties between objects should be worked out.
- **Supported, not changed.** Decision 14: TeX's own page builder chooses the best break within
  one page and never looks back, and fixes a paragraph's lines before it runs (lines 43651 and
  43903). Planning a paragraph across a frame break is more than TeX attempts.

**Draft 4,** from two reviews and `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`:

- **Corrected.** Section 9 points to the text engine brief, which now exists. The overflow
  setting has three words today, with `inherit`, so spill would be a fourth (decision 11 and
  section 7).
- **Struck.** Decision 20. The text engine's one authored rules number (its decisions 18 and
  32) covers the distributor's rules, and the distributor supplies the values the proof is made
  from.

## 14. What follows

1. This brief gets its second opinion from the other model family (W4).
2. The owner rules. The plan, section 6, says what must be ruled before each step:
   - before step 1, the full check in every build: decision 10;
   - before step 2, the move of the landing code: nothing more, since decision 1 is his word;
   - before step 3, the new question: decisions 2, 3, 13 and 14, and the seam sheet's row C;
   - before step 4, the wrapping rule: decisions 4, 5 and 16 to 19;
   - the rest can wait for the step that needs them.
3. The lead writes each ruling into the guide and into the seam and placement briefs.
4. The planner fixes the public interface and the task list, and the agreement check runs (W2).
   The plan of 2026-12-19 is a path and not that task list.
5. The owner says whether the seam is built a second time (W1), once it is down to the question
   and the answer.
