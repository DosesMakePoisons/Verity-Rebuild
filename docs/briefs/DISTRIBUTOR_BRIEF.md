# The distributor: the brief

**Draft 1, 2026-12-19, written by the lead on the owner's word. Proposed; not ruled, except the
three things marked "the owner, 2026-12-19".** It has had no second opinion (W4) and no blind
read. Nothing is built from it before he rules.

The owner asked for this brief on 2026-12-19: "write out a proper brief and start a new fable
chat with opus and sonnet workers to start planning out the cleanest way to get that going,
including grading text frames by width per line and the prospective text that may fit into and
how it may be distributed."

Rules are cited by their guide names. "The seam sheet", "the placement sheet" and "the shape
sheet" are the three ruling sheets of 2026-12-19 in this folder. Where this brief says what the
code does today, the source is one of those sheets or the trace named beside it. Nothing was
run for this brief.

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
- **So good line breaking works only in a plain rectangle.** The one engine that can choose the
  best breaks for a whole paragraph plans as if every line had the width of the line it was
  asked for. Around a shape the widths differ, the plan stops matching, and it falls back to
  taking each line greedily. It does not say so.
- **The rule for how much width a line has is nowhere written.** Its pieces are in shape work,
  the seam and Placement, each built without a ruling.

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
7 under the same numbers.

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 1 | Where does the distributor live? | In placement work, as the guide says. The seam crate keeps only the question and the answer | Leave the landing code in the seam crate | Which crate holds the landing code; the parts table |
| 2 | What decides where a line stands, up and down? | The leading alone. Line `k` of a paragraph stands `k` leadings below the first | Each line's own rise and fall, from its fonts | Every baseline; whether widths can be known before the engine is asked |
| 3 | What is the engine asked? | A stretch of one paragraph against a list of line widths, in order | One line at one width, as today | The engine interface; every engine and its cases |
| 4 | Is there one written rule for a line's width? | Yes: the wrapping rule of section 5 | Leave it to the code in three parts | Text beside pictures, in odd-shaped frames, and in plain ones |
| 5 | When a band has more than one free run, which is used? | The widest; on a tie, the one nearest the start of the line | Every run that is wide enough, so text sets on both sides of a picture | How text looks beside a picture in the middle of a frame |
| 6 | Is a frame graded before any text is asked about? | Yes: the grade of section 6, a list of line places with their widths | No grade; widths are found line by line as the text lands | Whether the distributor can plan ahead and work in pieces |
| 7 | How is the text that may fit worked out? | From the grade and a measure of the text's natural length, as an estimate that the landing then corrects | Not estimated; found only by landing | Where a long docket is cut into working pieces (P2) |
| 8 | An overrun line | Placed, and reported as a finding | The whole placement refused, as today | Whether a long word can be typed into a narrow frame |
| 9 | Lines that would overprint | Refused where the line is placed, with a fixed name | A floor of one unit, as today | Two settings that are each allowed alone |
| 10 | The check of a landed result | The full check always runs, in every build | The narrower check on the reused path, as today | The build a user runs |
| 11 | When the text does not fit its frames | Hold by default, grow as a setting, and spill as a second setting | Hold and grow only, as today | A third stored word; older builds would refuse a file that uses it |
| 12 | Is the grade or the landed result saved? | No. Both are worked out again on opening. The file records which rules made them | Save the lines as records | What a file holds, and whether a page can shift between versions |

Decisions 2 and 3 carry the rest. If 2 is yes, the widths of the coming lines can be known
before the engine is asked, and 3 is cheap. If 2 is no, a line's width depends on the break
chosen and the break on the width, and 3 needs a round of passes.

## 3. The layers (decisions 1 and 3)

1. **The docket owns the whole linked text.** Nothing in this brief changes that.
2. **The distributor picks the stretch of text to work on.** It walks the docket's frames in
   order and grades each one (section 6).
3. **The distributor asks the engine** for one paragraph, or the rest of one, against the
   widths of the lines that paragraph will stand on.
4. **The engine chooses the breaks and the spacing** across all of those widths, and hands back
   the lines.
5. **The distributor lands the lines** in their places and checks the result.

The seam is steps 3 and 4: one question and one answer. It holds no frames and lands nothing.

**What the engine must be able to do.** Take the first fit for each line, or choose the best
set of breaks for the whole stretch, across lines of unequal width. Report, for each line, how
it ended, how far short or over it fell, and what spacing it used. Say plainly when it could
not do what it was asked and fell back.

**Why the engine is given a list.** A breaker that plans a whole paragraph needs every line's
width before it starts. Given one width it must assume the rest. That is the fault of
section 0.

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
setting. The program will not make room unasked. A paragraph may change its leading where the
author says so; that is still by the leading alone, since the author set it.

**What the code does today** (the seam sheet, row 9): lines stand from the leading, but a line's
own advance and height can change it, through a rounding with no name and a floor of one unit.
The trace of 2026-12-19 found the desktop's gap tool limits those two settings apart, with no
check on the pair, so an author can set lines one unit apart with no refusal. Decision 9 is the
answer to that.

## 5. The wrapping rule (decisions 4 and 5)

One rule gives the width of a line in a plain frame, an odd-shaped frame, and a frame with
things in it.

1. **The band.** A line stands in a band: from the line's top down one leading.
2. **The free space.** Take the inside of the frame across the whole of that band. Take away
   every obstacle, each grown by its clearance. A place is free only if it is free for the full
   height of the band.
3. **The runs.** What is left is one or more runs, side by side.
4. **The choice.** Use the widest run. On a tie, use the one nearest the start of the line.
   A run narrower than the least a line may be is not a run.
5. **No run.** If the band has no run, the line does not stand there. Move down one step and
   try again. A frame with no band that has a run holds no line.

Everything in the rule is whole numbers, and every rounding is named (N3). Shape work does the
cutting of a shape by a band. The distributor owns the rule.

**What exists today** (the three sheets): shape work cuts shapes into strips, with half-open
edges, and grows an obstacle by a square where the brief has no decision. Placement picks the
widest run, keeping the leftmost when text runs left to right. The seam moves down past blocked
strips. None of these has a ruling, and they are not written as one rule anywhere.

**Decision 5** is the one an author will see. Text on both sides of a picture is common in
magazines and hard to read when the picture is wide. The recommendation is the widest run only,
with both sides left as a later setting.

## 6. Grading a frame (decision 6)

The owner's words: "grading text frames by width per line".

A frame's **grade** is the list of places a line may stand in it, top to bottom, each with the
width the wrapping rule gives it. It is worked out from the frame, its obstacles and a leading.
No text is needed.

A grade says:

- how many lines the frame can hold at that leading;
- the width of each;
- where the widths change, and so where a paragraph will meet a shape;
- the total width of all its lines, which is how much text the frame can hold.

A grade changes only when the frame, an obstacle, or the leading changes. Typing does not
change it. So a grade can be kept while its inputs stand, and an edit to the text reuses it.

**Paragraphs with different leadings.** A grade is made for one leading. Where the next
paragraph has another, the distributor grades the rest of the frame again from where the last
line ended. The plan must say how this is done without grading a frame once for every
paragraph.

## 7. The text that may fit, and how it is shared out (decisions 7 and 11)

The owner's words: "the prospective text that may fit into and how it may be distributed".

**The estimate.** The engine can measure a paragraph's natural length: the width it would have
on one endless line. Set beside a frame's grade, that says roughly how many of the frame's lines
the paragraph will take, before any break is chosen. Summed along a docket, it says roughly
which paragraphs fall in which frames and on which pages.

The estimate is not the answer. Breaks do not fall exactly, a paragraph may have to keep lines
together, and a heading may have to stay with what follows it. The landing is the answer. The
estimate tells the distributor where to start, what to work on first, and where a long docket
can be cut into working pieces so that one edit works again only its own piece (P2, P4).

**Sharing out.** With grades and estimates the distributor can decide, before it asks the
engine anything:

- which paragraphs to ask about for this frame;
- whether the docket's text will not fit its frames, and by about how much;
- where the text may be cut into pieces that can be worked apart;
- which pieces are near the edit and worked first.

**When the text does not fit** (decision 11): hold, grow, or spill. The owner's note of
2026-11-12 names three outcomes, the third a setting. Today's code has hold and grow, chosen by
a setting stored on the docket. Spill, which runs the text on into another frame or a new page,
would be a third stored word, and an older build would refuse a file that uses it.

**What the plan must settle.** How good the estimate must be to be useful. What happens when
the landing and the estimate disagree across a cut between two pieces. Whether the estimate is
ever shown to the author, for instance as "about two lines over".

## 8. What this brief holds, and what it does not

**It holds:** where the distributor lives; the wrapping rule; the grade; the estimate; the
question the engine is asked and the answer it gives; how an overrun line, overprinting lines
and a text that does not fit are handled; the check of a landed result.

**It does not hold:**

- **The engine's inside.** How breaks are chosen, hyphenation, kerning, shaping, the scripts it
  can set. That is the text engine's brief, which does not exist yet.
- **What the answer carries for drawing.** Whether the answer holds glyphs and a caret place for
  every character (the seam sheet, decision 7). It matters, and it is the next decision to put
  to the owner, but it does not change how lines are landed.
- **Child pages, columns, footnotes and the round of shown words.** They are in the placement
  work brief. This brief changes only who lands a line and how its width is found.
- **Removing Typst from the desktop.** Saved files hold Typst maths source, so that needs its
  own brief.

## 9. Where this brief meets its neighbours

- **The text seam brief** (unruled). Its decisions 1, 3, 4 and 7 describe an engine that lands
  the lines. Decision 1 of this brief answers the first of those the other way. Its decisions
  18, 20 and 21 fall away with Typst.
- **The placement work brief** (unruled). Its decision 4 never refuses an overrun line;
  decision 8 here agrees with it and not with the code. Its decision 3 is decision 11 here.
- **The shape work brief** (unruled). The wrapping rule needs a shape cut by a band, an
  obstacle grown by a clearance, and both in whole numbers. The shape sheet shows four rows
  against rules already ruled; two of them, the rounding of a half and child steps taken as
  lengths, are in the code this rule would call.
- **The ruling on a round of passes** (2026-12-10, question 4). If decision 2 is no, the
  distributor needs that round for line widths as well.

## 10. Proofs this brief owes

- **The wrapping rule, by cases.** A plain frame; a frame with a picture at one side, in the
  middle, and across the full width; an odd-shaped frame; a band with two equal runs; a frame
  too small for one line. Each with its expected runs worked out by hand.
- **The same lines in a plain frame as today.** For a plain rectangle the new question must give
  the lines the old one gave, for each way of breaking.
- **Better lines around a shape.** A case where planning the whole paragraph across unequal
  widths gives a different, better set of breaks than taking each line greedily, and the
  engine's answer says which it did.
- **Faults planted and caught** (X6), with whole-function faults built, as the Deep gate now
  does.
- **The stand-in engine passes the same cases as the real one** (S8), for the new question.

## 11. What this brief has not checked

- **How much better the breaks would be.** Nobody has measured the present engine against a
  whole-paragraph plan across unequal widths.
- **What the new question costs.** Every engine and its cases change. The trace of 2026-12-19
  counted three engines, six test engines and 61 tests in the seam, the stand-in and Placement;
  it did not size this change.
- **Speed.** Whether grading every frame of a long docket, and estimating its text, is fast
  enough to be worth it.
- **Other programs.** The claims in the lead's report of 2026-12-19 about how other publishing
  programs wrap text were partly from memory and are not relied on here.

## 12. What follows

1. A planning session, started the same day, works out the cleanest way to build this and
   returns a plan and questions. It builds nothing.
2. This brief gets its second opinion from the other model family (W4).
3. The owner rules on the twelve decisions. The lead writes each ruling into the guide and
   into the seam and placement briefs.
4. The planner fixes the public interface and the task list, and the agreement check runs (W2).
