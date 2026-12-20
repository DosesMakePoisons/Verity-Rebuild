# The text engine: the brief

**Draft 3, 2026-12-19, written by the lead on the owner's word. Proposed; not ruled, except the
two things marked "the owner, 2026-12-19".** It has had no second opinion (W4) and no blind
read. Nothing is built from it before he rules.

The owner asked for this brief on 2026-12-19: "yes, write the text engine brief and where it
should go and how it gets stored and considered and all that on saves and reopens." Draft 2
takes in five things from primary sources read the same day; section 15 lists them and section
16 gives the sources. His word for it: "yes, work those five into the text engine brief".
Draft 3 corrects the brief against the sources the owner then supplied in one file; section 15
says what changed.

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
| 7 | What may give, beside spaces? | Hyphens, and a little widening or narrowing of the letters themselves, counted as a pool of its own and spent before the spaces: two parts in a hundred either way unless the author raises it. Spacing between letters is a matter of style and is not used to fit a line unless the breaking style says so | Spaces only | Narrow and odd-shaped lines |
| 8 | May the breaker leave a place empty? | Yes, at a cost, when setting it would be worse than the gap | No: every place offered is filled | Slivers beside a picture or in an odd-shaped frame |
| 9 | When the search gives up | It sets the lines first fit and says so, with a fixed name for why. The limit on break points is a named, published limit | It gives up silently, as today | Whether an author can tell that a paragraph was not set as asked |
| 10 | Which scripts first? | Latin, left to right, as the trial has it. Anything else is refused with a fixed name | Wait until more are built | What can be set on day one |
| 25 | In what order is a line's give spent? | By a numbered list in the breaking style, each step with its own limit: what is squeezed first, then what is stretched | One sum of all the give, with no order | Whether a rule for fitting a line can be read and checked |
| 26 | Is punctuation that hangs past the edge judged while breaking? | Yes: its overhang is part of the line's width when breaks are chosen | Added after the breaks are chosen | Whether hanging punctuation can change where a line breaks |
| 28 | How is the last line of a paragraph judged? | By a stated rule of its own: a short last line is not charged as a loose one | Like any other line | Every paragraph's last line. TeX gets this from space that stretches without limit, which Verity will not have |
| 29 | When two sets of breaks cost the same, which wins? | A written rule, the same on every machine | Whichever the search meets first | Whether two machines can ever differ |
| 30 | Is there always an answer? | Yes. On the last try the search keeps one candidate however bad, and the answer says the line overran | The paragraph is refused | Whether a paragraph can fail to set |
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
| 27 | After an edit, what is broken again? | Only the paragraph that changed, and any paragraph whose line widths changed. A kept answer is found by what made it: the pieces, the widths, the breaking style and the rules number | Everything, every time | Speed while typing; whether a kept answer can ever be stale |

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

## 4. Judging a line (decisions 2, 3, 7, 8, 25 and 26)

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

**A formula to start from.** TeX judges a line in whole numbers only. Its author says in the
source that every copy must use precisely the same steps, because they decide where lines break
(source 1, file lines 27115 to 27146). Read from that source, and checked against its code:

- **Badness.** Take the shortfall and the give, both whole numbers. No shortfall: 0. No give:
  10,000. Otherwise form a ratio scaled by 297, with two guards so that no product overflows.
  A ratio above 1,290 gives 10,000. Otherwise the answer is the ratio cubed, divided by 262,144
  and rounded. That is about 100 times the cube of the strain.
- **Tightness.** A stretched line is very loose above a badness of 99, loose from 13 to 99, and
  decent up to 12. A squeezed line is tight above 12. A charge is added when neighbouring lines
  are more than one class apart.
- **A line's cost.** A fixed charge for each line is added to its badness and the sum is
  squared; if the sum reaches 10,000 the square is replaced by 100,000,000. The break's own
  charge is then added, squared, and a charge for two hyphenated lines in a row.
- **Whether a line is possible is judged before those charges are added.**

This brief recommends starting from those steps. Three things in them must be changed or added:

- **The running total has no guard in TeX.** Each line's cost is guarded; the sum is not. Verity
  must guard it, and the planner must show every step stays inside the limits of Numbers.
- **TeX's last line is free only by a trick** (decision 28). It ends every paragraph with space
  that stretches without limit, so any last line counts as perfect. Verity has no such space
  and must state the rule for a last line.
- **Ties** (decision 29). TeX has two rules in two places: among candidates at one point a later
  one wins, and at the very end the first one wins. Verity must write one rule.

Two of TeX's habits are not recommended: it hyphenates only after a try without hyphens has
failed, which is a saving of time, and it keeps its sums as differences between neighbours,
which its author did for a 32-bit machine.

**There is always an answer** (decision 30). On its last try TeX keeps one candidate alive
however bad it is, and the line overruns. Its author warns in the source to think three times
before changing that. It supports decision 8 of the distributor brief: an overrun line is set
and reported, and never refused.

**Widening the letters** (decision 7). A second engine, pdfTeX, lets the letters themselves
widen or narrow a little. It keeps that give in running totals of its own and spends it before
the spaces, so it is nearly free in the judging. Its usual limit is two parts in a hundred
either way, in steps of one part in a thousand (section 16, sources 4 and 5). Its manual says
that more than two in a hundred "should be justified by a typographically trained eye", that the
limits may not change inside one paragraph, and that widening is weighed while the paragraph is
broken, so it changes where lines break. This brief takes the same shape: a third pool, counted
apart, in whole thousandths, with its limit in the breaking style.

**Spacing between letters is not give.** The same manual treats it as a matter of style, for
capitals and small capitals, and says that spacing out lower-case letters is "held in
abhorrence". So decision 7 leaves it out unless a breaking style asks for it.

**Punctuation that hangs** (decision 26). The same engine adds a hanging mark's overhang to the
line's width while it is choosing breaks, and only afterwards pushes the mark out. Judged that
way, a hanging comma can let one more word onto a line. Each mark has a left and a right
amount, in thousandths of that mark's own width, up to one em (source 5).

**The order of give** (decision 25). The written rules for setting Japanese state how a line is
fitted as two numbered lists, one for squeezing and one for stretching, each step with its own
limit (section 16, source 2). Each step names what it changes, how far, and whether the change
is shared out evenly or is all or nothing. The choice it is really making is whether to squeeze
the next piece onto the line or to push it to the next. It also offers named levels of
strictness. A breaking style should state its order in the same form.

## 5. The breaking style (decisions 4, 6, 7 and 25)

A breaking style is a small table of named numbers:

- the least, usual and greatest width of a space;
- how much the spacing between letters may give, if at all;
- whether words may be hyphenated, the least length of the pieces, and how many lines in a row
  may end in a hyphen;
- the cost of a hyphen, of a tight line beside a loose one, and of a place left empty;
- how the last line of a paragraph is treated;
- the order in which give is spent, as a numbered list, each step with its limit;
- how far the letters themselves may widen or narrow, and in what steps;
- which marks may hang past the edge, and by how much.

A newspaper, a magazine and a headline are three such tables. An author picks one, or changes a
number. No number about spacing is typed into the code.

**What exists today.** A paragraph already saves its way of searching as one of three values,
and its alignment (`crates/document/src/publication.rs`, `valid_paragraph`;
`crates/document/src/story.rs`, `Composition`). The host's engine holds its space limits as
bare numbers. The catalogue of 2026-12-19 lists them among the numbers with no stated reason.

## 6. Searching (decisions 5, 6, 9 and 27)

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

**After an edit** (decision 27). A paragraph's breaks depend on four things only: its pieces,
the widths of its lines, its breaking style and the rules number. So an answer can be kept and
found again by those four, compared item for item. Typing in one paragraph breaks that
paragraph again and no other, unless it now ends on a different line, in which case the
paragraphs after it may meet different widths. A system that works everything out again on
every change pays for it: the authors of one frame-based typesetter say as much of their own
solver in its source (section 16, source 3).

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
method is in the thesis that TeX's patterns came from (source 8). A pattern is a string of
letters with a number in each gap. Every pattern that matches a word applies; in each gap the
highest number wins; an odd number allows a hyphen and an even one forbids it. The English set
of that thesis is 4,447 patterns in about 25,000 bytes, and it finds 89 in 100 of the allowed
hyphens with almost no wrong ones.

The patterns are data, and the thesis says they are made again whenever the word list changes.
So they are part of the rules number (section 8): new patterns can move a line. For each
language Verity must keep, under that number: the exact pattern list; the list of exceptions;
the fewest letters allowed before and after a hyphen; how letters are matched without regard to
case; and what counts as a letter and as the edge of a word.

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
  lines it does not, so that part is the author's to allow. One publishing program does it in
  that order: space between paragraphs first, up to a stated limit, and only then between
  lines (section 16, source 7).
- **A count of how far over or short.** The same maker's editing program shows lines, words
  and depth as the author types, with the amount over or short (section 16, source 6). The
  distributor's estimate is that readout; the engine's measure feeds it.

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
- **The paper TeX came from, and the thesis on widening letters.** Neither could be read; the
  sources of TeX and pdfTeX were read in their place. What this brief says of them beyond
  section 16 is the lead's own knowledge.
- **Whether widened letters can be drawn** by every font and every exporter Verity will have.

## 14. What follows

1. This brief gets its second opinion from the other model family (W4).
2. The owner rules. Decisions 1, 2, 5, 12, 16 and 20 first, since the rest hang on them.
3. The lead writes each ruling into the guide: the parts table, S3, S7, S10, F3, section 10 and
   open rulings 6 and 8.
4. A ruling on the outside code for shaping (H14).
5. The planner fixes the public interface and the task list, and the agreement check runs (W2).

## 15. Changes from drafts 1 and 2

Five things, from sources read on 2026-12-19 by a research agent.

- **A formula to start from** (section 4): TeX's whole-number way of judging a line.
- **Widening the letters as a pool of its own** (decision 7, section 4). Draft 1 had only
  spacing between letters.
- **Hanging punctuation judged while breaking** (decision 26).
- **The order of give as a numbered list with limits** (decision 25, section 5).
- **Only what changed is broken again** (decision 27, section 6).

Section 9 gained two facts about fitting copy. Section 13 says what was and was not read.

**Draft 3.** The owner supplied six sources in one file, and four readers set this brief
against them, with the code of TeX read as well as its prose.

- **Corrected.** The ceiling is on the squared part of a line's cost only, not on the whole
  cost. TeX always gives an answer because it keeps one candidate, not because of its emergency
  try. The fitting steps of the Japanese rules are not two lists run one after the other.
- **Added.** The exact steps and numbers of TeX's judging. Decisions 28, 29 and 30: the last
  line, ties, and that there is always an answer. A guard on the running total. What a language's
  hyphenation must store.
- **Changed.** Decision 7: spacing between letters is style, not give.

## 16. Sources read

Each was read on 2026-12-19. Where a paper or thesis could not be read, the program's own
source was read in its place. Sources 1, 2, 3, 5, 8 and 9 were read again, more fully, in the
file the owner supplied (`Typesetting sources.txt`, 49,808 lines); the line numbers given in
this brief are lines of that file. That file is on the owner's desktop and is not in the
repository.

1. TeX's source, its line breaking and its badness: `tex.web`, parts 38 and 7.
   <https://arusson.codeberg.page/tex-c/part38.html>,
   <https://arusson.codeberg.page/tex-c/part07.html>
2. Requirements for Japanese Text Layout, W3C Working Group Note, 11 August 2020, sections 2.4,
   3.1 and 3.8. <https://www.w3.org/TR/jlreq/>
3. The SILE typesetter: its frame source and its manual's chapter on concepts.
   <https://docs.rs/crate/sile/0.15.7/source/core/frame.lua>
4. pdfTeX's source, `try_break`.
   <https://raw.githubusercontent.com/TeX-Live/texlive-source/trunk/texk/web2c/pdftexdir/pdftex.web>
5. The microtype package's source, for the usual limits.
   <https://mirror.clarkson.edu/ctan/macros/latex/contrib/microtype/microtype.dtx>
6. Adobe InCopy help, copyfitting text.
   <https://helpx.adobe.com/incopy/desktop/write-and-edit/add-and-edit-text/copyfitting-text.html>
7. Adobe InDesign help, aligning text.
   <https://helpx.adobe.com/indesign/using/aligning-text.html>
8. Franklin Mark Liang, "Word Hy-phen-a-tion by Com-put-er", Stanford thesis, 1983. In the
   owner's file, lines 8351 to 14789.
9. Badros, Borning and Stuckey, "The Cassowary Linear Arithmetic Constraint Solving Algorithm".
   In the owner's file, lines 6402 to 8350. It bears on ties between objects and not on this
   brief; see the distributor brief.

Not read by anyone: the paper by Knuth and Plass that TeX's breaker came from, and the thesis
on widening letters. Neither is in the owner's file.
