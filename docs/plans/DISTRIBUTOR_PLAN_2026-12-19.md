# The distributor: the plan

**Written 2026-12-19 by a planning session, on the owner's word, from
`docs/briefs/DISTRIBUTOR_BRIEF.md` (draft 1). Proposed. Nothing here is ruled and nothing was
built, run or measured.** The owner asked: "start planning out the cleanest way to get that
going, including grading text frames by width per line and the prospective text that may fit
into and how it may be distributed."

This is a plan for his ruling. It is not yet the roster's plan and task list (W2); those follow
a ruled brief. Three workers read the code; every claim of theirs used here was checked against
the file, except where a line says "reported, not checked".

## The two-minute summary

**The path, in six lines.**

1. Make the full check run in every build. It is five lines, and every later step leans on it.
2. Move the landing code from the seam crate into Placement, with no change in behaviour.
3. Add the new question to the engine ("one paragraph against a list of widths") beside the old
   one, answered at first by the old one, so every engine keeps working unchanged.
4. Write the wrapping rule as one rule in Placement, then build the grade on it.
5. Give the Windows host's engine a real answer to the new question, and retire the old one.
6. Only then the estimate, and last the working pieces. Both can wait, and should.

**The three decisions that matter most.**

- **Decision 2, lines stand by the leading alone. Recommended: yes, with one addition the
  brief does not have.** Today a line can carry its own gap, stored against the byte the line
  starts at (`crates/text-seam/src/cursor.rs` 47-56). So where a line stands depends on where
  the line before it broke. The addition: a line gap set by the author stays, and the
  distributor asks the engine again from that line. Without decision 2 nothing else in the
  brief is cheap.
- **Decision 3, the engine's question. Recommended: a list of widths, with a plain statement
  of what follows the list** ("the last width repeats" or "there is no more room"). The old
  one-line question stays for one step as the default answer, then goes.
- **A decision the brief does not ask: may a paragraph be planned across a frame break?
  Recommended: yes.** It is the reason for grading frames ahead. Its cost is that changing a
  later frame can change the breaks of the same paragraph in the frame before it, so kept
  lines can be reused only from a paragraph's start.

**The biggest risk.** The kept answers. Today the code reuses lines by rules that are safe only
because the engine never sees a later width (`crates/text-seam/src/cursor/composition.rs`
118-156). The day the engine sees a list, those rules can hand back stale lines. In a release
build the full check does not run on that path (`crates/text-seam/src/cache.rs` 96-99), so the
build the author runs would not notice. That is why step 1 is the check, and why the reuse
rules change in the same step as the engine's question.

**Three corrections to the brief** (section 7 has all nineteen):

- The host's engine does not fall back to greedy around a shape. It plans the rest of the
  paragraph again as if every coming line had the present line's width
  (`desktop/src/font/composition/breaks.rs` 117-125). It goes greedy only when it finds no plan
  at all (`desktop/src/font/composition.rs` 223). It reports neither.
- No frame in the window has anything to wrap round today. Every frame the host builds has an
  empty list of obstacles (`desktop/src/paper.rs` 49; the placement sheet, row J).
- The brief's "spill" reads the same as "grow". The placement sheet means something else by it.

## How to read this plan

- **"Today"** is the code at commit 9d20c46, with file and line.
- **"My design"** marks a thing that is not in the code and not in the brief.
- Short names: the seam is `crates/text-seam/src/`; Placement is `crates/placement/src/`;
  shape work is `crates/shapes/src/`; the host is `desktop/src/`. `cursor.rs`,
  `composition.rs` (the seam's, under `cursor/`), `rules.rs`, `cache.rs` and `flow.rs` are the
  seam's unless a path says otherwise.
- The worked examples use small numbers so they can be done by hand. A real page is far
  larger: one point is 50,800 units, and a 12 point leading is 609,600.
- New words this plan uses, each needing a line in guide section 2 before code uses it (H10):
  **band**, **run**, **place** (where one line may stand), **grade**, **survey**,
  **stretch**, **piece**. Section 7, item 19.

---

## 1. The wrapping rule, exactly

### 1.1 The rule

Everything is in whole units, measured from the frame's own top left corner. Across is `x`,
down is `y`.

1. **The band.** A line with top `t` and leading `L` stands in the band from `t` up to, but not
   including, `t + L`. Its baseline is the band's bottom, `t + L`.
2. **The free space.** Take the inside of the frame. Take away every obstacle, each grown by
   its clearance on all four sides. A stretch of `x` is free only if it is free at every `y` of
   the band.
3. **The runs.** What is free is a list of runs, left to right. Each run includes its left
   edge and stops just short of its right edge. Two things that only touch do not block each
   other.
4. **The least width.** A run narrower than the least width is dropped.
5. **The choice.** Take the widest run. On a tie take the one nearest the start of the line:
   the leftmost for left-to-right text, the rightmost for right-to-left.
6. **Indents.** The paragraph's indents are taken off inside the chosen run, not from the
   frame's edge. So beside a picture, a paragraph is indented from the picture.
7. **No run.** If nothing is left, no line stands in that band. Move the top down by one
   leading and try again.
8. **The end.** A line fits while its baseline is not below the frame's bottom. A baseline
   exactly on the bottom fits. A frame with no band that has a run holds no line.

### 1.2 What the code does today, step by step

| Step | Today | Where | Against the brief or a rule |
|---|---|---|---|
| The band | Top is the baseline less the leading; bottom is the baseline. The first baseline in a frame is one leading below its top | `cursor.rs` 19-26, 63-69 | Agrees. The brief does not say the baseline is the band's bottom |
| The band's height | The line's own leading: a per-line gap if one is stored at the line's first byte, plus an extra from a per-line height in percent, never less than 1 unit | `cursor.rs` 47-56; `crates/document/src/story.rs`, `guide_height`, `advance_at` | Against decision 2 as recommended. The extra is rounded with no name (seam sheet, row B, against N3). The floor of 1 is seam sheet row A |
| The inside of the frame | Always a rectangle: an origin and a size | `crates/placement/src/lib.rs` 18-29, 147-160 | The brief speaks of odd-shaped frames. None can be made. Document stores a frame's box as four numbers (`crates/document/src/publication.rs` 105) |
| Cutting a shape by a band | Exact, over the band's full height. An edge that crosses the band blocks everything from its leftmost to its rightmost reach inside the band | `crates/shapes/src/strip.rs` 111-130, 176-221 | Agrees with "free for the full height" |
| Slanted and curved edges | Rounded outward, so free space only shrinks. By plain whole-number division, with no named rounding. A curve is cut in halves up to 23 deep and each part blocks its whole reach | `strip.rs` 102-109; `crates/shapes/src/bend.rs` | Unnamed (N3). Not on any sheet as a conflict; I count it as one |
| Half-open edges | A piece that only touches the band's top or bottom is left out | `strip.rs` 113; `crates/shapes/src/obstacle.rs` 165-167 | Agrees. Shape sheet row I: no ruling |
| Growing an obstacle | By a square. The pad is half the stroke rounded up, plus the gap, plus a guard of 0, 1 or more units for a turned object | `obstacle.rs` 91-97, 101-131 | The brief says "grown by its clearance" and no more. The round-up has no name (shape sheet, row H). Document has no clearance field (seam sheet, decision 5) |
| A turned obstacle | Its true outline, each point sent through the transform; not its outer box. Where a point's place is uncertain the midpoint is halved toward minus infinity | `obstacle.rs` 29-54; `crates/shapes/src/transform.rs` 165-176 | Shape sheet row B, against N3. This is code the rule calls |
| Finding the runs | Start with the full width; for each obstacle, cut and keep what is common | `obstacle.rs` 140-163 | Agrees |
| The least width | None. The only test is later: a run must be at least 1 unit wider than the indents, or the band counts as blocked | `cursor.rs` 243-247 | The brief names a least width and gives no number |
| The choice | Widest; the tie goes to the start of the line | `crates/placement/src/lib.rs` 172-183 | Agrees with decision 5 |
| Indents | Taken off inside the chosen run. An indent that starts a line before the frame, or leaves no room, fails the whole text | `cursor.rs` 231-251; `crates/text-seam/src/lib.rs` 88-109 | Seam sheet row T: the seam brief would drop the indents for that line and go on |
| No run | The top moves down one leading of that line. Paragraph spacing is not added again | `cursor.rs` 79, 214-222 | The brief says "one step" and does not say how big |
| The end | Baseline not below the frame's height. Also a limit of 65,536 blocked bands, counted over the whole text and never reset | `cursor.rs` 57, 215-217; `flow.rs` 112-113 | Seam sheet rows N and M |
| Refusals | Shape work's refusal is flattened to one name, `Clearance`, and its cause is lost | `crates/placement/src/lib.rs` 161 | Shape sheet 14d and placement sheet K, against ruled question 6 |

**Of the four shape-sheet rows against ruled rules, three are in code this rule calls,** not
two as the brief says:

- **Row B** (a half sent toward minus infinity): called, for turned obstacles only.
- **Row 14b** (the causes `outer_box` and `bake` not built; `parent_grid` used): called, when an
  obstacle's points are placed. The loss is dropped, so no caller sees the cause.
- **Row 14d** (bare refusal names): called; these are the rule's own refusals.
- **Row D** (child steps made into a length): not called. Only `place_across` reaches it
  (`crates/shapes/src/grids.rs` 28), and nothing in wrapping calls that.

### 1.3 What is missing

1. **The rule in one place.** Its steps are in three crates and reach each other through a
   callback (`flow.rs` 223-240). My design: one function in Placement that takes a band and
   gives the chosen run, and nothing else decides a width.
2. **A frame that is not a rectangle.** Shape work can already cut the inside of a shape by a
   band (`strip.rs` 164-175, asked for the inside). Only tests call it that way. Nothing stores
   such a frame. See question 9.
3. **A least width.** My recommendation: one leading. A line then has room for about one
   letter as wide as it is tall. The seam brief's decision 22 proposes the same number. It is
   known without text, which the grade needs.
4. **Names for four roundings:** the slanted edge, the curve, the half stroke, and the per-line
   height. Each needs a cause ruled with the part that first uses it (ruled question 11).
5. **A size for "one step".** My recommendation: one leading, as today. Lines then stay on the
   steps the frame's first line set. The other choice is one unit, which sets the next line as
   close under a picture as it will go and takes it off those steps.
6. **A stored clearance.** Today the caller hands a gap in when it prepares an obstacle
   (`obstacle.rs` 76-82) and Document stores none. That is a saved field, and so a ruling.

### 1.4 Worked examples

The frame is 240 wide and 100 tall. The leading is 20. Text runs left to right. No indents.
The bands are 0-20, 20-40, 40-60, 60-80 and 80-100, each including its top and not its bottom.
The baselines are 20, 40, 60, 80 and 100. The fifth is exactly on the bottom, so it fits. Each
answer below was worked by hand through today's code; none was run.

**A. A plain frame.** Every band has one run, 0 to 240. Five lines, each 240 wide.

**B. A picture at one side.** The picture covers x 0 to 60, y 30 to 70. Clearance 5. Grown, it
covers x -5 to 65, y 25 to 75.

| Band | Runs | Chosen | Width |
|---|---|---|---|
| 0-20 | 0 to 240 (the grown picture starts at 25) | 0 to 240 | 240 |
| 20-40 | 65 to 240 | 65 to 240 | 175 |
| 40-60 | 65 to 240 | 65 to 240 | 175 |
| 60-80 | 65 to 240 (the grown picture ends at 75) | 65 to 240 | 175 |
| 80-100 | 0 to 240 | 0 to 240 | 240 |

Note the first row. The picture reaches into y 25 to 30 only by its clearance, yet the whole
band 20-40 is narrowed, because free means free for the band's full height.

**C. A picture in the middle, off centre.** x 100 to 160, y 30 to 70, clearance 5. Grown: x 95
to 165. Bands 20-40, 40-60 and 60-80 have two runs: 0 to 95 (95 wide) and 165 to 240 (75
wide). The wider is chosen: 0 to 95. The right-hand run stays empty. Bands 0-20 and 80-100 are
240 wide.

**D. A picture across the full width.** x 0 to 240, y 30 to 50, clearance 0.

| Band | Runs | Result |
|---|---|---|
| 0-20 | 0 to 240 | A line, baseline 20 |
| 20-40 | none (blocked from 30) | No line. Move down one leading |
| 40-60 | none (blocked to 50) | No line. Move down one leading |
| 60-80 | 0 to 240 | A line, baseline 80 |
| 80-100 | 0 to 240 | A line, baseline 100 |

Three lines. The space from y 50 to 60 is free but is not a whole band, so nothing stands
there. If "one step" were one unit, the second line would stand in the band 50-70 and the
third in 70-90: still three lines, each 10 higher.

**E. An odd-shaped frame.** A frame whose sides lean in: its top edge runs from x 0 to 240 at
y 0, its bottom edge from x 60 to 180 at y 100. The left side is at `x = 0.6 y` and the right
at `x = 240 - 0.6 y`. Each band is as wide as its narrowest row, which is its bottom.

| Band | Run | Width |
|---|---|---|
| 0-20 | 12 to 228 | 216 |
| 20-40 | 24 to 216 | 192 |
| 40-60 | 36 to 204 | 168 |
| 60-80 | 48 to 192 | 144 |
| 80-100 | 60 to 180 | 120 |

This is what shape work's cut gives when asked for the inside of that outline. **Placement
cannot be given such a frame today.** Where a side crosses at a fraction of a unit, the run is
rounded inward: its left edge up, its right edge down (`strip.rs` 102-109).

**F. Two equal runs.** A picture exactly in the middle: x 90 to 150, y 30 to 70, clearance 5.
Grown: x 85 to 155. Bands 20-40, 40-60 and 60-80 have runs 0 to 85 and 155 to 240, each 85
wide. Left-to-right text takes 0 to 85. Right-to-left text takes 155 to 240
(`crates/placement/src/lib.rs` 177). A case for the proof list: the same picture turned by an
angle that lands a corner on an exact half. Row B of the shape sheet then moves the outline one
unit toward the left, and the right-hand run may win by one unit where the rule calls a tie.
Reported by a worker as likely; not traced.

**G. A frame too small for one line.** Height 15, leading 20. The first baseline would be 20,
below the bottom. The frame holds no line (`cursor.rs` 57-61).

---

## 2. Grading a frame

All of this section is my design, except where a line says "today".

### 2.1 The trouble with one list per frame

The brief's grade is one list for one frame at one leading. Three things in the code break
that picture:

- **Tops come off the steps at every paragraph end.** The next paragraph's first line stands
  lower by the space after the last paragraph and the space before this one
  (`cursor.rs` 19-26). After a blocked band that spacing is dropped (`cursor.rs` 220).
- **Leadings differ by paragraph** (`crates/document/src/story.rs`, `Overrides::leading`).
- **A forced start** sends a paragraph to the next frame or page (`rules.rs` 7-21).

So a frame holding a heading, body text and a caption has no single list.

### 2.2 The design: one survey, many stretches

**The survey** is the frame with its obstacles made ready, once. It needs no leading and no
text. Shape work already prepares an obstacle once for use across many bands
(`obstacle.rs` 66-99). The survey adds the frame's own inside and the `y` at which each
obstacle starts and ends, so a band that meets nothing is answered without a cut.

**A place** is where one line may stand: its top, its baseline, and its run (left and right).

**A stretch** is a list of places read off the survey for one leading, starting at one top,
going down until the frame's bottom. Blocked bands are already skipped in it.

**The grade** of a frame is its survey and the stretches read from it so far.

How it answers the hard case:

- A place depends on four things only: the frame's survey, the top, the leading, and the
  direction of the text. So places are kept by (top, leading). Any paragraph whose line starts
  at that top with that leading gets the same place, whoever asks and however often.
- Body text shares one long stretch. A heading in the middle starts a second stretch at its
  own top with its own leading. The body text after it starts a third. Nothing is graded "once
  for every paragraph": a place is worked out the first time it is asked for and never again
  while the survey stands.
- A stretch is read only as far as it is needed. A frame the text never reaches is surveyed
  and no more.
- **A plain frame needs no list at all.** With no obstacle, the count of lines is the height
  divided by the leading, rounded down, and every run is the full width. That is arithmetic.

A grade can then say what the brief wants of it: how many lines fit at a leading, the width of
each, where the widths change, and their sum.

### 2.3 What changes a grade, and what does not

| Change | Effect |
|---|---|
| Typing, deleting, restyling text | None. The survey and every stretch stand |
| A paragraph's leading or spacing changes | The survey stands. Places at new (top, leading) pairs are read; old ones stay kept |
| The frame is resized or reshaped | That frame's survey and stretches are thrown away. Other frames stand |
| The frame is moved, obstacles unmoved | As a resize: the obstacles sit elsewhere relative to it |
| An obstacle is added, removed, moved, turned, or its clearance or stroke changes | Every frame on that page whose box, grown by the pad, meets the obstacle before or after. Others stand |
| The text's direction changes | Only the tie in the choice. Simplest: throw the stretches away, keep the survey |
| The least width or the step size changes | Stretches thrown away, surveys kept |

Compare today: Placement gives one token for all its frames, new each time the frames are
listed again (`crates/placement/src/lib.rs` 85, 144-146). So one moved picture, or just
building the list again, makes every frame's lines out of date unless no frame has any
obstacle (`cache.rs` 158-162).

### 2.4 Where it is kept

- In Placement, inside the one value the door holds for an editing session (the placement
  brief's decision 1b). Today that value is the seam's `Cache`, held by the door's `Story`
  (`crates/door/src/story.rs` 68, 134).
- Keyed by what it was made from, compared item for item: the frame's size and outline, and
  each obstacle's outline, pad and place. Not by where something sits in memory, which is what
  today's tokens do (`cache.rs` 158, 163) and what the seam brief's decision 11(c) forbids.
- Never saved (decision 12). It is rebuilt on opening.
- With no kept grade the answer is the same, only slower. That is the test of a cache.

### 2.5 What a grade costs

Reasoned from the code. Nothing was timed.

- **A plain frame today, per line:** a few additions, one empty cut, and two small lists made
  and thrown away (`strip.rs` 182, 197), then the widest of one run. And the same again for
  every line when the answer is checked, because the check replays every place
  (`composition.rs` 229), and again in every keep-rule retry (`rules.rs` 149).
- **A plain frame with a grade:** one division for the whole frame. The check reads the same
  kept places.
- **A frame with obstacles today, per band:** one quick test per obstacle on the page; then,
  for each obstacle the band meets, a walk over all of that obstacle's edges, a sort of the
  edges inside the band, and three small lists (`obstacle.rs` 101-131). No band learns from
  the band above it.
- **With a grade:** the same cut, once per place, kept. A page of fifty lines and three
  pictures is about fifty cuts of a dozen edges. That is small beside breaking the text, which
  shapes every letter.
- **Where it could hurt:** an obstacle with thousands of curved edges, cut 23 deep at each
  crossing (`bend.rs`). The cost is bounded and I could not set a close bound by reading. It
  should be timed on a traced outline before it is trusted (P5).

So the grade's gain is not mainly speed in one pass. It is that widths are known ahead, that
the check and the retries stop paying for the geometry again, and that one edit to one frame
stops spoiling the rest.

### 2.6 Does the grade depend on decision 2?

**Yes, wholly.** A place is known ahead only if a line's band is known without its text. That
is "the leading alone".

If he rules the other way, that each line takes its own rise and fall from its fonts:

- A band's height depends on the letters in the line. The run depends on the band. The letters
  in the line depend on the run. That is a circle.
- A grade could only be a first guess at a standard height. Each landing would then need a
  round: set, measure the lines, grade again, set again, until nothing moves. The ruling of
  2026-12-10 on a round of passes would apply to line widths too, as the brief's section 9
  says.
- A whole-paragraph plan across unequal widths would rest on guessed widths.
- Facing columns would stop lining up.

**The one thing in today's data that already breaks "known ahead"** is the per-line gap and
per-line height. The window's gap tool writes them (`desktop/src/editor/tools.rs` 199-203).
They are stored against a byte and read only if a line happens to start at that byte
(`cursor.rs` 47, 55; `crates/document/src/story.rs`, "anchored at the first source byte of a
line"). My recommendation, which is question 1:

- A paragraph with none of these is graded ahead in full. That is nearly every paragraph.
- A paragraph with one is asked up to the line that carries it, landed, and asked again from
  that line with the places that follow. The author set the gap, so this is still "by the
  leading alone" in the brief's own sense.
- The per-line height stops moving the line. It scales the letters and no more. If he wants
  the line moved, he sets the gap.

---

## 3. The text that may fit

My design throughout. The brief's section 7 gives the idea; nothing of it is in the code.

### 3.1 What the engine must be able to measure

One new thing the engine can be asked, per paragraph, with no widths at all:

- **The natural length:** the width of the paragraph on one endless line, in units.
- **The widest piece that cannot be broken:** in plain text, the longest word.
- **The count of places a line may end.**

All three come out of the shaping the engine already does (the host's engine walks every
letter's advance in `desktop/src/font/composition.rs` 60-78; the stand-in counts half-ems in
`crates/stand-in/src/lib.rs` 100-108). A paragraph is not changed in place: each edit makes a
new version of the changed paragraphs only (`crates/document/src/story.rs`, "Immutable
paragraph version"). So a measure is kept per paragraph version and typing in one paragraph
measures one paragraph.

I do not recommend a separate "least and greatest line count at a width" from the engine. The
distributor can work both out from the three numbers above, and then the engine has less to
get wrong.

### 3.2 How the distributor combines them

Walk the places a paragraph would take, in order, across frames, adding up widths:

- **The least count of lines:** the first place at which the sum of the widths reaches the
  natural length.
- **The greatest likely count:** the same walk with each width made narrower by the widest
  piece. A first-fit line is never short by more than one piece and its space.

Worked, with example B's frame followed by a plain frame of the same size. The paragraph's
natural length is 2,000 and its longest word is 40.

- Widths: 240, 175, 175, 175, 240, then 240 for each line of the next frame.
- Least: the first frame holds 1,005. The other 995 need 5 lines of 240. **10 lines.**
- Greatest: 200, 135, 135, 135, 200 hold 805. The other 1,195 need 6 lines of 200. **11.**

So the paragraph ends on the fifth or sixth line of the second frame. Summed along a docket,
the same walk says about which paragraph starts each frame and each page.

### 3.3 How far off it can be, and why

| Cause | Which way | How much |
|---|---|---|
| Lines never fill exactly | More lines than the least | Up to one piece per line. This is the spread between the two counts |
| Hyphenation | Fewer lines | Brings the count toward the least |
| Justified text | Either | Spaces shrink by up to a third and stretch by a half in the host's engine (`desktop/src/font/composition.rs` 30-46). About one line in a long paragraph |
| Spaces at a line's end | Fewer | A space where a line breaks takes no width (`composition.rs` 5-11) |
| First-line and other indents | None | Taken off the widths before the walk. Exact |
| Space before and after, blocked bands, forced starts | None | They are in the places. Exact |
| Keeping lines together, keeping a heading with what follows, lone first and last lines | More frame used | Lines move to the next frame and leave up to a few lines empty (`rules.rs` 54-106). The estimate cannot see this without landing |
| A whole-paragraph plan | More, rarely | It may take one line more than first-fit to space the lines evenly |

The error does not add up without limit along a docket in one way: each paragraph's error is
at most its spread. But it does add. Over forty paragraphs the estimate of "which page" can be
a page out. So the estimate is used only for things where being out costs time and never a
wrong page:

- how many pages to add at once when text grows;
- what to work on first;
- where to cut a long docket into pieces;
- a message such as "about two lines over".

**The landing is always the answer.** No line stands where the estimate put it.

### 3.4 When the landing disagrees

A piece of text is landed from a starting state: which frame, which top, what space is owed
from the paragraph before, and how many blocked bands have been counted. Its lines are right
if and only if that starting state is right.

So the rule is: after a piece is landed, compare the state it ends in with the state the next
piece was started from.

- **The same:** the next piece stands. Work stops.
- **Different:** the next piece is landed again from the true state, and the comparison is made
  again at its end.

The estimate only chose where the cut was. A bad estimate makes a cut that often fails this
comparison, which costs time. It cannot make a wrong page.

### 3.5 Where a long docket is cut, and which piece is first

- **A cut is always at a paragraph's start.** The engine is asked by the paragraph.
- **The best cuts are forced starts:** a paragraph that must begin a new frame or page
  (`rules.rs` 7-21). What comes before can grow or shrink by lines and the forced start still
  begins at the top of a frame. Only its frame number can change.
- **Where forced starts are too far apart,** cut at the paragraph the estimate puts nearest the
  top of a frame, about every few pages. Open ruling 12 asks "how large is too large"; that
  number should come from timing, not from this plan.
- **Which first (P4):** the piece holding the edit, then the pieces that follow it, in order,
  until one ends in the state it ended in before. Pieces before the edit are not touched.
- **Background work** (step 16) would later land far pieces on spare cores. Until then the
  pieces are worked in order on one core, and the gain is only that work stops early.

**My advice: build the estimate and the pieces last, and only what timing shows is needed.**
The first five steps of the path need neither. Today's code already stops early at a
paragraph's start without either (`cursor.rs` 304-332).

---

## 4. How it is shared out

### 4.1 From "an edit happened here" to "these lines are landed"

My design. Each step says what today's code does in its place.

1. **The door changes the text** (S5) and hands the distributor the new text.
   *Today:* the same; the door calls Placement with its kept answer
   (`crates/door/src/story.rs` 259-282).

2. **Find what changed.** The first and last paragraphs that are new versions.
   *Today:* the same, by comparing paragraphs from both ends (`composition.rs` 52-66).

3. **Grades.** Typing changes none. If a frame or obstacle changed, only the frames it touches
   are surveyed again (2.3).
   *Today:* no grade. Every place is cut again on every landing and again in the check.

4. **Find where to start.** The first changed paragraph, or earlier if a keep rule ties it to
   the paragraph before it. Lines before that stand.
   *Today:* lines before the first changed paragraph are kept (`composition.rs` 68-78), and
   the keep rules are then run again over the whole text from kept "natural" lines
   (`cache.rs` 88-95).

5. **For each paragraph from there:**
   - read its places from the grades: this frame from the present top, then the next frame
     from its top, and so on;
   - take the indents off, giving the list of widths;
   - ask the engine once: this paragraph against this list (section 5);
   - set line 1 on place 1, line 2 on place 2;
   - check the answer.

   *Today:* one question per line. The place is found, the engine is asked for one line at
   that width, the line is set, and the next place is found (`cursor.rs` 98-146).

6. **Keep rules.** If the landed lines break a rule at a frame's foot (too few lines left
   behind, too few carried over, a heading parted from its text), take the last places of that
   frame out of the list and ask again. A bounded number of tries, as today.
   *Today:* the same idea, but each try lands everything from that line to the end of the
   whole text (`rules.rs` 127-163).

7. **Stop.** At the start of the first unchanged paragraph whose starting state is what it was
   before the edit, take the old lines from there to the end.
   *Today:* the same, at a paragraph's start, comparing the place and the count of blocked
   bands (`cursor.rs` 304-332). It does not compare the space owed from the paragraph before.
   That looks safe, because the place already includes it, but it should have a case.

8. **Text left over.** Section 4.3.

### 4.2 After a frame is resized

- That frame's grade is rebuilt. Lines in earlier frames stand, **back to the start of the
  paragraph that crosses into the changed frame.** That paragraph is asked again whole.
- Landing goes on until a paragraph starts in the state it started in before.

*Today* (`composition.rs` 118-156; `cursor.rs` 358-388): lines in frames before the changed
one are kept even in the middle of a paragraph, and the old lines are taken up again at any
line, not only at a paragraph's start. That is right only while the engine never sees a later
width. **It must change in the same step as the engine's question.** It is the risk named in
the summary.

Today this path is also used only for plain frames, unchanged text and no forced starts
(`cache.rs` 83). With grades it can serve any frame.

### 4.3 Hold, grow and spill (decision 11)

**Today.** The setting is stored on the docket with the words `manual` and `automatic`
(`crates/document/src/pagination.rs` 84-96, 162). Studio runs the growing, and never calls the
seam: the host hands it a way to measure (`crates/studio/src/pagination/allocation/linked.rs`
135-141). Each turn of its loop measures the whole text, and if text is left over adds one page
and one frame, then measures again (lines 148-194). The new frame copies the last frame's box
(`desktop/src/book/native/gestures.rs` 121, 133-139). The guide lets Studio use only Numbers
and Document (section 9), so this split is by rule and should stay.

**My design.**

- **Hold:** the distributor reports the first text that did not fit, as today
  (`crates/placement/src/placed.rs` 59-62), and adds an estimate: about how many lines are
  over.
- **Grow:** stays in Studio, because adding a page is a change to the document and Placement
  writes none (the placement brief's decision 1a). The gain: the distributor's estimate says
  about how many pages are needed, so Studio can add them in one turn and correct by one,
  where today ten new pages are ten turns. The new frames' grades are known before they exist,
  since they copy the last frame.
- **Spill:** needs a definition first (section 7, item 11). If it means "lines run on below
  the last frame", it is easy with grades: the last frame's stretch simply goes on past its
  bottom. It writes nothing to the document. It needs a third stored word, and an older build
  would refuse a file that holds it.

### 4.4 Side by side

| | Today | This plan |
|---|---|---|
| Who lands lines | The seam crate (`cursor.rs`) | Placement |
| A line's width is found | As each line lands, by a callback into Placement (`flow.rs` 239) | Ahead, from the grade |
| The engine is asked | Once per line (`cursor.rs` 123) | Once per paragraph |
| Kept | One answer for the whole text (`cache.rs` 17-29) | Grades by frame; measures by paragraph; lines by text |
| Kept answers are matched by | The very same objects in memory (`cache.rs` 147, 158) | Equal values |
| One picture moves | Every line is out of date | The frames it touches |
| Work stops | At a paragraph's start in the same place; after a resize, at any line | At a paragraph's start in the same state |
| A keep-rule try | Lands to the end of the text | Asks the paragraphs at that frame's foot again |
| The check | Full in a debug build; on the reused path a release build checks only the changed lines (`cache.rs` 96-99) | Full, always (decision 10) |
| Growing | One page a turn, the whole text measured each turn | Pages by estimate, then corrected |

---

## 5. The engine's new question and answer

### 5.1 Today

The trait is `Engine` (`flow.rs` 124-141). It has four parts:

- a token that lets answers be kept;
- a name and a rules number;
- `supports`: can this paragraph be set at all;
- `line`: one line, from a byte, at one width.

The answer to `line` is a `Run` (`flow.rs` 82-90): the stops (each a byte and how far along
the line it is), how the line ended (end of paragraph, at a space, cut inside a word, or with
a hyphen), and how far it overran if one piece alone was too wide. It does not say how far
short the line fell, what spacing was used, or how the breaks were chosen.

There are nine engines in all (a worker's count, which I checked against the files it named):

| Engine | Where | Kind |
|---|---|---|
| `Fonts` | `desktop/src/font/composition.rs` 168-239 | The window's engine. First-fit, balanced and whole-paragraph |
| `StandIn` | `crates/stand-in/src/lib.rs` 19-42 | The stand-in. First-fit only |
| `One`, `Metrics`, `Meter`, `Cells` | `crates/text-seam/tests/flow/` | Test engines |
| `Alternate`, `WithDash` | `crates/window/tests/cases.rs` | Test engines built on the stand-in |
| `Count` | `desktop/src/book/native/linked.rs` 32-45 | A test wrapper round `Fonts` that counts calls |

### 5.2 The proposed question (my design)

In words:

> Here is one paragraph, and the byte to start from. Here is a list of widths, one for each
> coming line, in order. After the list, either the last width repeats for ever, or there is
> no more room. Set as many lines as the text and the room allow.

And the answer:

> Here are the lines. For each: its stops, how it ended, how far short of its width it fell or
> how far over it ran, and how much was added to or taken from its spaces. Here is why I
> stopped: the text ended, or the room ended at this byte. Here is how I chose the breaks: as
> you asked, or I fell back, and why.

As a sketch, for the planner to fix after the ruling:

```
question:  paragraph, start byte,
           widths: [w1, w2, w3, ...],
           after the list: RepeatLast | NoMore

answer:    lines: [ { stops, end, short_or_over, space_change } ... ],
           stopped: TextEnded | RoomEnded { next byte },
           method:  FirstFit | WholeParagraph | FellBack(why)
```

- `short_or_over` is one signed length: above zero the line is short, below zero it overran.
- `space_change` is the total added to the line's spaces, below zero if they were closed up.
  Whole units, by a named rounding.
- `why` is a fixed name: too many places to break, no plan fits, or not built.
- The first-line indent is not the engine's affair. The distributor takes it off the first
  width. Today the host's engine reads the indent itself and adds it back to guess the width
  of later lines (`desktop/src/font/composition.rs` 201-203). That guess goes.

### 5.3 How each kind of breaker answers

**A first-fit breaker** fills the first width, then the second, and so on. When the list ends
it uses the rule: repeat the last width, or stop and report the byte it reached. It never
needs to look ahead. Its method is `FirstFit`.

**A whole-paragraph breaker** scores every way of breaking the paragraph. Today it scores
"break here, with this looseness" (`desktop/src/font/composition/breaks.rs` 47-109). With a
list it must score "break here, **as line number k**, with this looseness", because line k has
its own width. Once the list is past its last entry and the width repeats, line numbers need
not be told apart any more, so a plain frame costs what it costs today. Its method is
`WholeParagraph`. If it finds no plan (a word wider than its line, or more than 300 places to
break, as today: `composition.rs` 137), it sets the lines first-fit and says `FellBack`, with
the reason.

### 5.4 When the list or the text runs out

- **The text ends first.** The usual case. The answer has fewer lines than the list. The
  unused places stay free for the next paragraph.
- **The list ends, and the last width repeats.** The engine goes on. Used for a plain frame
  (a list of one), for measuring, and when growing, since new frames copy the last.
- **The list ends, and there is no more room.** The engine reports the byte it reached. For a
  whole-paragraph breaker the rule must be fixed, so the same question always has the same
  answer (S4): **plan as if the last width repeated, and hand back only the lines that fit.**
  Then, if a frame of that width is added later, the lines already set do not change.

### 5.5 Four designs, and the one I prefer

**A. A list in, lines out** (5.2). The question is a plain value, so the same question can be
compared, kept and replayed. One call per paragraph.

**B. The engine asks for each width as it needs it.** The list never runs out, and a frame is
graded only when reached. But the answer then depends on what a callback said, not on a value.
That is today's fault in another form: the seam sheet's decision 4 faults "a callback for
kept-clear space" in the question. A test engine is harder to write, and a kept answer has no
plain key.

**C. The engine only measures; one shared breaker does the breaking.** The engine turns a
paragraph into pieces (words, stretchable spaces, places a line may end). One breaker, written
once in whole numbers, chooses the breaks against the widths. Its strengths are real: the
stand-in and the real engine would break alike, which is what S8 asks; no doubles would score
a line; the natural length falls out for nothing. Its costs: it fixes the form of the pieces
as part of the seam before the text engine has a brief; tab stops, letter spacing and anything
that changes shape at a break (a hyphen, a joined pair of letters) do not fit plain pieces
without more design; and the guide gives line breaking to the engine (F2, S7).

**D. Keep `line`; add the paragraph question with a ready-made answer built from `line`.**
Every engine works at once. But two ways in can drift apart, and the old question is the one
decision 3 retires.

**I prefer A, reached through D, with C left open as the inside of Verity's own engine.**

- A is the question the owner agreed to: the engine breaks a paragraph across a list of widths.
- D is how to get there without a day on which nothing works: step 3 of the path adds A with
  D's ready-made answer, step 6 gives the host's engine a true answer, step 7 removes `line`.
- C is the best way to build the breaker inside the engine, and A does not shut it out. An
  engine may measure into pieces and call a shared whole-number breaker behind A. That choice
  belongs to the text engine's brief.

### 5.6 What each engine needs

Rough counts of lines, by reading. None was built.

| Engine | With the ready-made answer (step 3) | For a true answer |
|---|---|---|
| The seam crate itself | About 60 new lines: the question, the answer, the ready-made answer | The same |
| `StandIn` | Nothing | About 25: loop its one-line breaker over the list. First-fit only. It reports `FirstFit` |
| `Fonts` | Nothing | About 150 to 200: the plan takes a list and scores by line number; the "plan again at this width" code (`breaks.rs` 110-126) and the indent guess go; it reports its method |
| `One`, `Metrics`, `Cells`, `Alternate`, `WithDash` | Nothing | About 10 to 15 each when `line` is removed |
| `Meter`, `Count` | Nothing | They count calls to `line`. The counts they pin (`crates/text-seam/tests/flow/reuse.rs`) change meaning: one call per paragraph. Each pinned count is looked at by a person (X7) |

What I am not sure of:

- **The cost of scoring by line number** for a long paragraph beside a tall shape. It is bounded
  by the count of unequal widths, but nobody has timed it.
- **Whether a plan should cross a frame break** when a keep rule may then move the break. My
  design asks again with places removed (4.1, step 6), which keeps one mechanism. It may ask a
  long paragraph three or four times.
- **Whether the host's engine can report spacing in whole units cleanly.** It shares the change
  among spaces by cutting off fractions with no named rounding (`composition.rs` 286-293).

---

## 6. The cleanest path

Each step leaves the gate green and the program working. "Pinned by" names the tests that hold
today's behaviour. Line counts are rough. No step but the last touches a saved file.

### Step 1. The full check in every build (decision 10)

- **Changes:** the reused path runs the full check always (`cache.rs` 96-99). About 5 lines,
  seam crate.
- **Pinned by:** the 7 reuse cases and 4 continuation cases in `crates/text-seam/tests/flow/`.
- **New proof:** the same cases run in a release build as well (the seam sheet, row G).
- **Could go wrong:** typing gets slower in the window, since the check replays every line's
  place. The lead times it. If it is too slow, the answer is the grade (step 5), not a
  narrower check.
- **Needs ruled:** decision 10.

### Step 2. Move the landing code to Placement, changing nothing

- **Moves:** `cursor.rs` (388 lines), `cursor/composition.rs` (264), `cursor/rules.rs` (287)
  and `cache.rs` (183); and from `flow.rs` the frame-side types: `Room`, `Flow`, `Slot`,
  `Row`, `Layout`, `StripRequest` and `Clearance`. About 1,270 lines in all.
- **Stays in the seam:** `Question`, `Band`, `Direction`, `Engine`, `Run`, `Stop`, `End`, and
  the check of one engine answer (`validate`, `cursor.rs` 148-191). That is the brief's "one
  question and one answer".
- **Tests:** the 36 tests under `crates/text-seam/tests/flow/` move to Placement's test
  program, unchanged. The 6 in `tests/cases.rs` stay.
- **Callers:** the door names the seam as `measure` and hands it on
  (`crates/door/src/story.rs` 200, 230-233); the host and the window's tests reach `Engine`,
  `Run` and the rest through that. Those names stay where they are, so no engine changes. Only
  the door's use of `Flow` and `Cache` changes its path.
- **Can it be done with no change in behaviour? Yes.** Placement may already use the seam
  (guide section 9; `xtask/src/parts.rs` 103-106), and nothing the moved code needs is beyond
  Placement's reach. The callback between the two crates stays for now and goes at step 5.
- **Could go wrong:** the move is over the 400 changed lines the code standard allows one
  change (section 10). It is one purpose and no line of logic changes. He should say whether a
  pure move may be one change, or must be three (the cache; the cursor; the tests). The
  used-by lists and the maps change (M3, M4).
- **Needs ruled:** decision 1, which is already his word, written into the guide.
- **A gain worth knowing:** after this the seam crate is about 600 lines. The roster asks for
  the seam to be built twice (W1) and it never was (the seam sheet). A second build of 600
  lines is a small thing.

### Step 3. The new question beside the old

- **Changes:** the seam gains the question and answer of 5.2 and a ready-made answer built
  from `line`. Placement's lander works out a paragraph's places ahead and asks once per
  paragraph. The reuse rules move to paragraph starts (4.2). About 60 lines in the seam, 200
  to 250 in Placement.
- **Until decision 2 is in the code (step 6):** a paragraph with any per-line gap or height is
  asked one line at a time, as a list of one width with "no more room". That is today's
  behaviour, exactly.
- **Pinned by:** all 61 tests of the seam, the stand-in and Placement, and the host's tests of
  `Fonts`. For first-fit and balanced engines every line must be the same as before.
- **New proof:** for each fixture, the lines by the old question and by the new are compared,
  line for line (the brief's "the same lines in a plain frame as today"). A case that resizes
  a later frame while a paragraph crosses into it.
- **Could go wrong:** the summary's biggest risk lives here. Also, the tests that count engine
  calls change their counts.
- **Needs ruled:** decision 3, and whether a plan may cross a frame break (question 3).

### Step 4. The wrapping rule in one place

- **Changes:** one function in Placement owns the rule of 1.1. It gains the least width and
  the inside of a shaped frame (for tests, until a shaped frame can be stored). The roundings
  in its path get names. About 150 lines in Placement, 40 in shape work, and new causes in
  Numbers by ruling.
- **Rows fixed here:** shape row B (the half), shape 14b (the causes), and the unnamed
  roundings of 1.3.
- **Pinned by:** shape work's 13 wrap cases (`crates/shapes/tests/cases/wrap.rs`) and
  Placement's obstacle cases (`crates/placement/tests/cases.rs` 244-258).
- **New proof:** the seven worked examples of 1.4, by hand first (X7).
- **Could go wrong:** fixing row B moves a turned obstacle's outline by one unit in rare
  cases, and so a line's width. No window frame has an obstacle today, so no page an author
  has made can change.
- **Needs ruled:** decisions 4 and 5; questions 4, 5 and 6 below.

### Step 5. The grade

- **Changes:** Placement gains the survey and the stretches of section 2. The lander and the
  check read places from the grade. The callback from the seam's old code into Placement
  (`flow.rs` 223-240; `crates/placement/src/lib.rs` 134-170) is removed. Kept things are keyed
  by value. About 300 new lines, 100 removed.
- **Pinned by:** everything so far. No line may move.
- **New proof:** a grade for each example of 1.4; two leadings in one frame; a moved obstacle
  spoils only the frames it touches; with no kept grade the answer is the same.
- **Could go wrong:** a kept place used after its frame changed. The full check of step 1
  would catch it, which is the reason for the order.
- **Needs ruled:** decision 6.

### Step 6. Lines by the leading alone

- **Changes:** the floor of one unit goes (`cursor.rs` 56), and lines set to overprint are
  refused by a fixed name where the line is placed (decision 9). The per-line height stops
  moving the line, or its rounding gets a name (question 1). A per-line gap starts a new
  stretch. About 80 lines.
- **Rows fixed here:** seam rows A and B.
- **Pinned by:** `crates/text-seam/tests/flow/mixed.rs` (it sets a line gap of 30 and a height
  of 130 at lines 81-82) and the host's `dual_line_height_and_gap`
  (`desktop/src/book/regression/spacing.rs` 96).
- **Could go wrong:** pages that use the gap tool's height change where their lines stand. The
  stored values do not change, so no file is touched, but a page can look different. That is
  his to accept.
- **Needs ruled:** decisions 2 and 9; question 1.

### Step 7. A true answer from the host's engine, and the old question retired

- **Changes:** `Fonts` plans across the list and reports its method (5.6). The stand-in loops
  over the list. Then `line` leaves the trait and the test engines follow. About 200 lines in
  the host, 25 in the stand-in, 60 across the test engines.
- **Pinned by:** the host's tests; the comparison of step 3, now for the whole-paragraph mode.
- **New proof:** the brief's "better lines around a shape": one paragraph beside a picture,
  set first-fit and set by the whole-paragraph plan, with different breaks and a lower score,
  and the answer naming its method. This case must be made, since the window has no obstacles.
  And a case that forces the fall back and sees it reported.
- **Could go wrong:** the host is a separate workspace; only the Deep gate runs its tests
  (guide section 9). Its scores are in doubles with fractions cut off unnamed
  (`desktop/src/font/composition.rs` 30-46, 286-293); a plan may differ between machines. That
  is the text engine's brief, but this step makes it show.
- **Needs ruled:** nothing new.

### Step 8. Findings in place of refusals

- **Changes:** an overrun line is placed and reported (decision 8; today
  `crates/placement/src/placed.rs` 40-42 and 285-287 refuse the whole placement). Refusals in
  Placement, the seam and the wrapping path carry the part, the fixed name, what is in the way
  and a sentence. Shape work's refusals are no longer flattened. About 200 lines over three
  crates, and published names.
- **Rows fixed here:** seam row S, placement row K, shape row 14d.
- **Order:** it does not lean on steps 3 to 7. It can be done any time after step 2. New names
  made in steps 3 to 7 should be in the ruled form from the start.
- **Needs ruled:** decision 8, and the names.

### Step 9. The estimate

- **Changes:** the engine's measure (3.1); the walk of 3.2; "about N lines over" on hold;
  Studio adds pages by the estimate. About 250 lines over the seam, Placement, the stand-in,
  the host, and a number handed to Studio through the host.
- **Needs ruled:** decision 7; whether the author is shown the estimate (question 8).
- **Can wait.** Nothing before it needs it.

### Step 10. Working pieces, and spill

- **Pieces** wait for guide step 16 and open ruling 12. Steps 1 to 9 leave what they need: a
  landing that starts from a stated state and ends in one, and kept things keyed by value.
- **Spill** is the one step that touches a saved file: a third stored word on the docket.
- **Needs ruled:** decision 11, with a definition of spill; open ruling 12.

### The nine rows against ruled rules

| Row | What | When | Why then |
|---|---|---|---|
| Seam C | The cause `line_place` is in use and not ruled | **Before** step 3 | A ruling only, no code. The new answer carries the cause |
| Shape B | A half sent toward minus infinity | **During** step 4 | It is in the rule's path and decides the two-equal-runs case |
| Shape 14b | Causes not built; `parent_grid` stands in | **During** step 4 | The rule's roundings need causes of their own anyway |
| Seam B | The per-line height's unnamed rounding | **During** step 6 | It is decision 2's own subject |
| Seam S | Refusals without part, name and sentence | **During** step 8 | One list for the three crates |
| Placement K | The same, in Placement | **During** step 8 | With seam S |
| Shape 14d | The same, in shape work | **During** step 8 | With seam S; at least stop flattening them |
| Shape D | Child steps made into a length | **After** | Wrapping never calls it. Before any frame on the child grid |
| Placement 5d | The round of shown words runs to eight passes, not five | **After** | It is Studio's round, not the distributor's. One caution: the keep-rule tries of 4.1 must stay bounded and must not become a second unruled round |

### What he must rule before step 1, and what can wait

- **Before step 1:** decision 10.
- **Before step 2:** nothing more; decision 1 is his word. Say whether a pure move may be one
  change.
- **Before step 3:** decisions 2 and 3, question 3, and seam row C.
- **Before step 4:** decisions 4 and 5, and questions 4, 5 and 6.
- **Can wait:** decisions 6 (until step 5), 8 (step 8), 9 (step 6), 7, 11 and 12.
- **Not his alone:** the brief still owes its second opinion (W4), and the roster's planner
  then fixes the public interface and the task list (W2).

---

## 7. What I would change in the brief

I have not edited the brief. These are the changes I would make.

**Where it is wrong**

1. **Section 0, third point, and section 3.** The host's engine does not fall back to greedy
   when its plan stops matching. It plans the rest again at the present line's width
   (`desktop/src/font/composition/breaks.rs` 117-125). It goes first-fit only when it finds no
   plan (`composition.rs` 223). The fault is the same, widths assumed and nothing reported,
   but the words should be right.
2. **"Around a shape."** No frame in the window has obstacles (`desktop/src/paper.rs` 49;
   `desktop/src/editor/sample.rs` 19; `desktop/src/book/native/linked.rs` 58). The plan stops
   matching today only where a paragraph crosses into a frame of another width. Section 10's
   proof "better lines around a shape" needs a case made for it.
3. **Section 9, "two of them".** Three of the four shape rows are in code the rule calls: B,
   14b and 14d (1.2 above).
4. **Decision 8, "whether a long word can be typed into a narrow frame".** Both engines cut a
   long word and go on (`crates/stand-in/src/lib.rs` 170-171;
   `desktop/src/font/composition/breaks.rs` 4-10). An overrun happens only when one letter, or
   one joined pair, is wider than the line. It will matter more when objects sit in lines.
5. **Section 11, "three engines, six test engines".** There are two engines and seven test
   engines (5.1).

**Where it is unclear**

6. **Decision 2 does not name the per-line gap and height.** They are stored per byte and read
   at a line's first byte. The brief should say what becomes of them (question 1).
7. **Section 5, the band.** Say that the baseline is the band's bottom, that the top is
   included and the bottom is not, and that a baseline on the frame's bottom fits. Then
   letters that hang below the baseline are outside their own band. The clearance is what
   keeps them off a picture. That should be said.
8. **Section 5, "one step".** One leading, or one unit (1.3, item 5).
9. **Section 5, "the least a line may be".** Give the number (1.3, item 3).
10. **Section 5, "grown by its clearance".** Say by a square, and say whether half the stroke
    is added, as the code adds it (`crates/shapes/src/obstacle.rs` 91-97).
11. **Section 7, "spill".** The brief says spill "runs the text on into another frame or a new
    page". That is what grow does. The placement sheet, row 3, has "lines run on below the
    last frame". Pick one. Also say that the two stored words today are `manual` and
    `automatic`, on the docket.
12. **Section 6, the grade.** "A grade is made for one leading" is not enough, since tops move
    at every paragraph end. Say: one survey per frame, and places read from it by top and
    leading (2.2).

**Where a decision is missing**

13. **What follows the list of widths** (5.4), and what a whole-paragraph plan does when room
    ends.
14. **Whether a plan crosses a frame break** (question 3).
15. **Who owns the keep rules.** They are in the code (`rules.rs`, the seam sheet's row Q) and
    in no decision. My answer: the distributor, by removing places and asking again.
16. **Where indents are measured from, and what happens when they leave no room** (the seam
    sheet's row T).
17. **Decision 12, "the file records which rules made them".** Nothing records that today; an
    engine's name and rules number live only in memory (`flow.rs` 132). If the file is to
    record it, that is a new saved field and its own decision. If not, strike the sentence.
18. **The scale of the numbers.** A unit is 1/50,800 of a point
    (`crates/numbers/src/length.rs` 3). The host hands frame boxes such as 40, 60, 240, 120
    straight in as lengths (`desktop/src/paper.rs` 43-48), and the per-line gap is 8 to 96 raw
    units (`desktop/src/editor/tools/gaps.rs`, `dragged`). Those make sense only at the host's
    own scale. A least width, a clearance and a leading cannot be ruled as numbers until this
    is settled.
19. **Words.** Band, run, place, grade, survey, stretch and piece are not in guide section 2.
    "Run" is also already the seam's name for a line's contents (`flow.rs` 83) and shape
    work's name for a span (`crates/shapes/src/strip.rs` 54). One of the two should change.

**Proofs to add to section 10**

- A paragraph that crosses from one frame to a narrower one.
- A later frame resized while a paragraph crosses into it, with kept lines.
- Every reuse case in a release build.
- A grade with no kept value gives the same answer as with one.

---

## Questions for the owner

In order of weight. Each has my recommendation.

1. **Lines by the leading alone (decision 2): yes? And the gap tool's two settings?**
   Recommended: yes. A line gap the author sets is kept and the engine is asked again from
   that line. The line height in percent scales the letters and no longer moves the line.
2. **The engine's question (decision 3): a list of widths, then "the last repeats" or "no
   more room"?** Recommended: yes, reached by keeping the one-line question for one step.
3. **May a paragraph be planned across a frame break?** Recommended: yes. The cost: resizing a
   frame can change the breaks of the same paragraph in the frame before.
4. **How far down does a line move when its band is blocked: one leading or one unit?**
   Recommended: one leading, as today.
5. **What is the least width of a line?** Recommended: one leading.
6. **Is an obstacle grown by a square, and is half its stroke part of the growth?**
   Recommended: yes to both, as the code does. Where is the clearance stored? That is a new
   saved field on the object.
7. **Full check in every build (decision 10), as step 1, before anything else?** Recommended:
   yes.
8. **Is the estimate ever shown to the author,** for instance "about two lines over"?
   Recommended: yes on hold, marked "about"; nowhere else.
9. **Is an odd-shaped frame wanted soon?** Nothing can store one. If yes, it is a Document
   decision. If no, the rule's shaped-frame case is proved in tests only.
10. **What is spill?** Lines below the last frame, or something else?
11. **May the pure move of step 2 be one change of about 1,270 lines,** or must it be split?
12. **Is the seam now built a second time (W1),** once it is down to the question and the
    answer?

## What this plan could not determine

- **Any speed.** Nothing was built, run or timed. Section 2.5 is reasoning from the code.
- **How much better the breaks would be.** As the brief says, nobody has measured it.
- **The cost of cutting a heavily curved obstacle** by many bands (2.5).
- **Whether a table cell or a footnote asks the seam as a frame does.** No caller was found,
  as the seam sheet also says.
- **Whether drawing goes wrong after a word is cut inside.** A worker reports that the host
  shapes the text once to break it and again to draw it, and pairs the two one to one
  (`desktop/src/font.rs` 212-226). Reported, not checked.
- **Whether the host's looser lint list lets through what the core forbids.** Reported, not
  checked; it needs a run.
- **Line counts** in section 6 are estimates by reading.
- **`typos`** was run on this file; no other check was.
