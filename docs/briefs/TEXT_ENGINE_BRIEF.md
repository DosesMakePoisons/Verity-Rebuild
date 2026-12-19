# The text engine: the brief

**Draft 1, 2026-12-19, written by the lead on the owner's word. Proposed; not ruled, except the
two things marked "the owner, 2026-12-19".** It has had no second opinion (W4) and no blind
read. Nothing is built from it before he rules.

The owner asked for this brief on 2026-12-19: "yes, write the text engine brief and where it
should go and how it gets stored and considered and all that on saves and reopens."

It is the companion to `DISTRIBUTOR_BRIEF.md` (draft 2). That brief says who lands a line and
how a line's width is found. This one says how a paragraph is broken into lines of those
widths, where the code for that lives, and what a saved file holds about it.

Rules are cited by their guide names. "The plan" is
`docs/plans/DISTRIBUTOR_PLAN_2026-12-19.md`. "The seam sheet" is `TEXT_SEAM_RULING_SHEET.md`.
Where this brief says what the code does today, the source is named beside it. Nothing was run
for this brief.

## 0. Why this brief exists

The guide lists a text engine part: "the sealed part that turns text and frame shapes into
lines" (section 2). It was to be Typst. No crate for it exists, and its two open rulings, 6 and
8 in section 24, were never ruled.

- **Typst is retired.** The owner, 2026-12-19: "Typst is being retired for our own code. we are
  working it out of the program."
- **The only real line breaker is in the Windows host.** It has three ways of breaking, spaces
  that stretch and shrink, and limits typed in as bare numbers. It calls itself a Latin trial:
  left to right only, the basic Latin letters, a paragraph of at most 4,096 bytes
  (`desktop/src/font/composition.rs`).
- **The core has only the stand-in,** which is simple on purpose.
- **Nothing saved says which rules set a page.** An engine's name and rules number live only in
  memory (the plan, section 7, item 17).

So Verity has no text engine of its own in the gated code, and no rule for what happens to a
document's lines when the rules for breaking them change.

## 1. What the owner has said

- **Typst is retired** (above).
- **What the engine is for.** The owner, 2026-12-19: "we need a number for the width of the line
  and an equation on how to break up a paragraph based on how the widths of the words and it
  needs to be dynamic enough to account for irregular lines without losing fluency", and "How
  can we build it from the ground up to be flexible enough to do whatever we want it to?"

## 2. Decisions for the owner

Each line gives the recommended answer and the other choice. The reasons are in sections 3 to
9 under the same numbers.

**How it works**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 1 | What is a paragraph to the breaker? | A list of three kinds of piece: boxes, glue and break points (section 3) | Words and spaces | Whether languages without spaces, and anything set in a line, can ever be handled |
| 2 | What numbers does it work in? | Whole units and exact ratios throughout. Every rounding named (N3) | Strict doubles, as the guide's parts table has it for the text engine | Whether the same paragraph breaks the same on every machine; the parts table |
| 3 | How is a line judged? | By its strain: the shortfall over the give, as an exact ratio (section 4) | By a count of words or of spaces | Every line break |
| 4 | Is what makes a paragraph good one table of named numbers? | Yes: a breaking style (section 5) | Numbers inside the code, as today | Whether a newspaper, a magazine and a headline can differ by settings alone |
| 5 | Is the way of searching apart from the judging? | Yes. First fit, best fit and whole paragraph are three searches under one way of judging | Each way of breaking has its own idea of good | Whether changing how hard it looks changes what good means |
| 6 | Who chooses the way of searching? | The author, for each paragraph, as today | The program | A value already saved in every paragraph |
| 7 | What may give, beside spaces? | Hyphens, and a little spacing between letters, each allowed or not by the breaking style | Spaces only | Narrow and odd-shaped lines |
| 8 | May the breaker leave a place empty? | Yes, at a cost, when setting it would be worse than the gap | No: every place offered is filled | Slivers beside a picture or in an odd-shaped frame |
| 9 | When the search gives up | It sets the lines first fit and says so, with a fixed name for why. The limit on break points is a named, published limit | It gives up silently, as today | Whether an author can tell that a paragraph was not set as asked |
| 10 | Which scripts first? | Latin, left to right, as the trial has it. Anything else is refused with a fixed name | Wait until more are built | What can be set on day one |
| 11 | Does the answer carry what is needed to draw? | Yes: each line's glyphs and their places, shaped once | No: each part that draws shapes the text again | Whether the page, a selection and an export can disagree |

**Where it lives**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 12 | One part or two? | Two crates. The breaker: whole numbers, no outside code, in the core. The measurer: reads fonts and may use outside code for shaping | One crate | Which lints and which rules on outside code apply to each |
| 13 | Does the breaker ever see a letter or a font? | No. It sees boxes, glue and break points only | Yes | Whether the breaker can be proved without fonts |
| 14 | Is the stand-in kept? | Yes, as the test engine. One set of cases runs against it and against the real engine (S8) | Dropped once the real engine exists | What the tests of the door, placement and the window lean on |
| 15 | Is the engine built twice (W1)? | The breaker, yes: it decides every line. The measurer, no | Neither | Cost |

**What is saved, and what happens on opening**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 16 | Are the lines saved? | No. They are worked out again on opening | Yes, as records | What a file holds (open ruling 6, first half) |
| 17 | Are the author's settings saved? | Yes: the way of searching, the alignment, the breaking style, the language, and any hyphen the author put in | Some only | The file |
| 18 | Does the file record which rules set it? | Yes: the breaker's name and rules number, and for each font used, its name and a fingerprint of the font file | No | Whether a shift can be known |
| 19 | Does the file hold a fingerprint of the result? | Yes: one fingerprint for each docket, made from where its lines end. Small, and no line is saved | No | Whether "nothing moved" can be proved on opening |
| 20 | When a file was set with older rules | The program keeps every released set of rules. A document goes on being set with the rules it was made with, until the author says to move it | Set it with the newest rules and report what moved | Whether an old document can come back as it was; how much old code is kept |
| 21 | When a font is missing or has changed | The text is set with a stated substitute and the author is told, page by page. Never silently | Refuse to open | Opening a document on another machine |
| 22 | Is the kept work of the breaker saved? | No. Kept answers are rebuilt | Yes | The file |

**What it must serve**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 23 | Finding a size that fits a frame | The engine can measure a paragraph at a size without setting it, so placement work can search for the size that fits | Not provided | Headlines and fixed-size pieces |
| 24 | Filling a column to its bottom | A setting that adds space between paragraphs first, and between lines only if the author allows it | Not provided | Columns that end level; it bends "by the leading alone" |

Decisions 1, 2 and 5 carry the rest.

## 3. Boxes, glue and break points (decisions 1 and 13)

- **A box** cannot be split or resized. A word, or a piece of one.
- **Glue** is a space with three numbers: its usual width, how far it may stretch, and how far
  it may shrink.
- **A break point** is a place a line may end, with a cost. Free at a space. Dear at a hyphen,
  which also adds the hyphen's width. Forbidden where the author wants two words kept together.
  Forced at the end of a paragraph.

The measurer makes these pieces from the text and its fonts. The breaker works on the pieces
and never sees a letter. That is why the answer to "is it the number of words or of spaces" is
neither: it is where a line may break, and how much give it has.

A language with no spaces has break points and no glue between words. A picture set in a line
is a box. Neither needs a new kind of piece.

## 4. Judging a line (decisions 2, 3, 7 and 8)

For a line that must be `W` wide:

- its **usual width** is the sum of its boxes and the usual width of its glue;
- its **shortfall** is `W` less the usual width;
- its **give** is the sum of its glue's stretch if the shortfall is above zero, or of its glue's
  shrink if below;
- its **strain** is the shortfall over the give.

A strain of nought is a perfect line. A strain of one has its spaces stretched to their limit.
A strain below minus one cannot be set and overruns.

**An example.** A line 200 wide holds five words that come to 150, and four spaces of 10 that
may each stretch 5 or shrink 3. Usual width 190. Shortfall 10. Give 20. Strain one half.

A line with one space must take the whole shortfall in that one space. That is why narrow lines
set badly, and why decision 7 allows other things to give.

**Judging the paragraph.** A line's cost rises steeply with its strain, so one very loose line
costs more than three slightly loose ones. To the lines' costs are added a charge for a hyphen,
for hyphens on lines that follow each other, for a tight line beside a loose one, and for a
place left empty (decision 8). The best set of breaks has the lowest total.

**Irregular lines.** `W` is the width of that line, read from the distributor's list. Nothing
else changes. The charge for a tight line beside a loose one is what keeps a paragraph even as
its lines narrow and widen.

Everything is in whole units. The strain is an exact ratio. The costs are whole numbers. So two
machines cannot disagree about which set of breaks is best.

## 5. The breaking style (decisions 4, 6 and 7)

A breaking style is a small table of named numbers:

- the least, usual and greatest width of a space;
- how much the spacing between letters may give, if at all;
- whether words may be hyphenated, the least length of the pieces, and how many lines in a row
  may end in a hyphen;
- the cost of a hyphen, of a tight line beside a loose one, and of a place left empty;
- how the last line of a paragraph is treated.

A newspaper, a magazine and a headline are three such tables. An author picks one, or changes a
number. No number about spacing is typed into the code.

**What exists today.** A paragraph already saves its way of searching as one of three values,
and its alignment (`crates/document/src/publication.rs`, `valid_paragraph`;
`crates/document/src/story.rs`, `Composition`). The host's engine holds its space limits as
bare numbers. The catalogue of 2026-12-19 lists them among the numbers with no stated reason.

## 6. Searching (decisions 5, 6 and 9)

- **First fit:** take as much as fits on each line, in turn. Fast, and typing at the end of a
  paragraph never moves an earlier line.
- **Best fit:** choose each line's break by that line's cost alone.
- **Whole paragraph:** choose the set of breaks with the lowest total. Typing at the end may
  move earlier lines.
- **Balanced:** whole paragraph, judged so that the lines come out near one length. For
  headings.

All four judge a line the same way. They differ only in how hard they look.

**When the search gives up.** A whole-paragraph search over a very long paragraph has too many
sets of breaks to try. Today the host's engine stops at 300 break points and sets the lines
another way without saying so. Under decision 9 the limit has a name, it is published, and the
answer says that the breaker fell back and why.

## 7. Where it lives (decisions 12 to 15)

**Two crates.**

- **The breaker.** Boxes, glue, break points, breaking styles, the four searches. Whole numbers
  only. No outside code. It is in the core, and it takes the lint against double arithmetic
  (H3) with the rest of the core.
- **The measurer.** Reads font files, shapes text into glyphs, measures them, finds where a word
  may be hyphenated, and makes the boxes, glue and break points. Shaping a script well is a
  large body of work that others have done; this brief recommends outside code for it, by
  ruling (H14). The host uses such code today.

**The parts table** (guide, section 9) has one row for the text engine: "Typst, line breaking,
the placer", with strict doubles. Under this brief it becomes two rows:

| Part | Holds | Numbers | May use |
|---|---|---|---|
| Text breaker | Boxes, glue, break points, breaking styles, the searches | Whole | Numbers, Document, Text seam |
| Text measurer | Fonts, shaping, hyphenation, making the pieces | Whole at its edge; whatever the outside code uses inside | Numbers, Document, Text seam |

"The placer" leaves the row: placing is the distributor's.

**Guide rules that must change.** S3, S7 and S10 name Typst. S7 says Typst breaks the lines in
strict doubles. F3 and section 10 name Typst. Open rulings 6 and 8 in section 24 are answered
in part by the owner's word on Typst, and in part by decisions 16 and 20 here.

**Hyphenation.** Where a word may be hyphenated comes from patterns for a language. The
patterns are data. They are part of the rules number (section 8): new patterns can move a line.

**The build order.** The guide's step 11 is the text engine, and nothing of it is built. The
plan's steps 1 to 6 can go ahead with today's engines. The breaker is needed at the plan's
step 7, where the host's engine is given a true answer.

## 8. Saving and opening (decisions 16 to 22)

**What a file holds.**

- **The text, and the author's settings:** for each paragraph, its way of searching, its
  alignment, its breaking style, its language, and any hyphen the author put in by hand.
- **Which rules set it:** the breaker's name and rules number. For each font used, its name and
  a fingerprint of the font file, by Verity's own SHA-256.
- **A fingerprint of the result,** one for each docket, made from where each line ends.
- **Not the lines.** Not the pieces. Not any kept answer.

**What a rules number covers.** Everything that can move a line when the text, the settings and
the fonts are the same: the way of judging, the searches, the hyphenation patterns, and the
measurer's way of turning text into pieces. It rises whenever any of those changes.

**On opening.** The program sets the text again and makes the fingerprint again.

| What it finds | What it does |
|---|---|
| Same rules number, same fonts, same fingerprint | Nothing. This is the usual case, and it is the proof that nothing moved |
| Same rules and fonts, a different fingerprint | A fault in Verity. It is reported as one. It must never happen, and section 10 owes the proof |
| An older rules number | The document is set with those older rules, which the program still holds. The author may move it to the newest rules and is shown what moves |
| A font missing, or its fingerprint changed | The text is set with a stated substitute. The author is told which pages are affected |
| A rules number newer than the program knows | The file was made by a newer Verity. It opens for reading with a warning, or is refused; the owner rules which |

**Why keep old rules** (decision 20). The standard says a published thing is not removed without
a ruling, because "Verity's promise that an older document or package can come back depends on
this" (section 9). A document that reflows when a new version opens it has not come back. The
cost is real: every released set of rules stays in the program and keeps its cases.

**Why a fingerprint and not the lines** (decisions 16 and 19). Saved lines would make the file
the authority on where text breaks, and two authorities can disagree. A fingerprint is a few
bytes, saves no line, and still lets the program prove that a document opened as it was saved.

**Saving.** Nothing about lines is written into the journal. A change to the text or to a
setting is recorded as today. The fingerprint and the rules number are written with the docket
when it is saved.

**The settings of today that this touches.** A line gap and a line height in percent are stored
against a place in the text (`crates/document/src/publication.rs`, `valid_advance`,
`valid_height`). What becomes of them is decision 2 of the distributor brief.

**Printing and sending.** A layout that must never move is exported. This brief does not cover
exporters.

## 9. What it must serve (decisions 23 and 24)

- **A size that fits.** The measurer can say how long a paragraph is at a size without setting
  it. With a frame's grade, placement work can find the size at which a heading fills its
  frame. The search belongs to placement work; the measure belongs here.
- **A column that ends level.** Newspapers add a little space so that a column fills to its
  bottom. Added between paragraphs it leaves "by the leading alone" standing. Added between
  lines it does not, so that part is the author's to allow.

## 10. Proofs this brief owes

- **The same breaks everywhere.** One set of paragraphs, widths and breaking styles gives the
  same breaks in a debug build and a release build, and the breaker uses no double (H3, X11).
- **The same lines as today in a plain frame,** for each of the three ways of searching the
  host has, or a written account of each difference.
- **Opening proves itself.** A document saved and opened with the same rules and fonts gives the
  same fingerprint, across every case of the suite.
- **Old rules still set old documents.** Once there is a second rules number, a document saved
  under the first opens with the first and gives its saved fingerprint.
- **A missing font is told, never hidden.**
- **The stand-in passes the same cases as the real engine** (S8).
- **Irregular widths.** A paragraph across narrowing and widening lines, where the whole-
  paragraph search gives different breaks from first fit, and each answer says how it was made.
- **Faults planted and caught** (X6), with whole-function faults built.

## 11. What this brief holds, and what it does not

**It holds:** the pieces a paragraph is made of; how a line and a paragraph are judged; the
breaking style; the searches; where the code lives; what is saved; what happens on opening.

**It does not hold:**

- **Who lands the lines and how a width is found.** The distributor brief.
- **Which outside code shapes the text.** A ruling of its own (H14), with its licence and its
  size.
- **Scripts beyond Latin,** text that runs right to left, and text set top to bottom.
- **Tables, equations and the other inserts** that the host renders through Typst today. Saved
  files hold Typst maths source, so removing that needs its own brief.
- **Exporters,** and what a reader's view shows.

## 12. Where this brief meets its neighbours

- **The distributor brief** (draft 2, unruled). Its decision 3 is the question this engine
  answers. Its decision 12 is decision 16 here, and its decision 20 is decision 18 here; the
  two briefs must be ruled alike.
- **The text seam brief** (unruled). Its decisions 18, 20 and 21 fall away with Typst. Its
  decision 7, on what the answer holds, is decision 11 here. Its decision 17(a), whether lines
  are saved, is decision 16 here.
- **Record.** Decisions 18 and 19 add saved fields to a docket. Record's decision 16 and open
  ruling 6 are answered by decision 16 here.
- **Document.** The breaking style and the language are values on a paragraph. Document's
  limits, which are unruled, would gain the limits of a breaking style.
- **The stand-in engine.** It stays, as a fake that makes boxes of one width.

## 13. What this brief has not checked

- **How the host's engine judges a line today.** This brief describes the usual way of judging;
  it was not set beside the host's code line by line.
- **How much old code decision 20 would keep,** over years.
- **Whether a fingerprint of line ends is enough,** or whether it must also cover the spacing
  inside a line.
- **Cost and speed.** Nothing was built, run or timed.
- **Other programs.** What this brief says of newspapers, magazines and other engines is the
  lead's own knowledge, not checked against a source, and no decision rests on it.

## 14. What follows

1. This brief gets its second opinion from the other model family (W4).
2. The owner rules. Decisions 1, 2, 5, 12, 16 and 20 first, since the rest hang on them.
3. The lead writes each ruling into the guide: the parts table, S3, S7, S10, F3, section 10 and
   open rulings 6 and 8.
4. A ruling on the outside code for shaping (H14).
5. The planner fixes the public interface and the task list, and the agreement check runs (W2).
