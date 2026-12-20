# The text engine: the plan

**Written 2026-12-19 by a planning session, on the owner's word, from
`docs/briefs/TEXT_ENGINE_BRIEF.md` (draft 1). Proposed. Nothing here is ruled and nothing was
built, run or measured.** The owner asked for the brief with these words: "write the text engine
brief and where it should go and how it gets stored and considered and all that on saves and
reopens."

This is a plan for his ruling. It is not yet the roster's plan and task list (W2); those follow
a ruled brief. Three workers read the code. Every claim of theirs used here was checked against
the file, except where a line says "reported, not checked".

## The two-minute summary

**The path, in six lines.**

1. Build the breaker as a new crate that uses Numbers and nothing else. It takes lists of whole
   numbers and gives line ends. It can be proved by hand, with no font. Nothing else changes.
2. Give it the whole-paragraph search against a list of widths, and the named fallback.
3. Put the stand-in engine on top of it, so one set of cases runs against both engines (S8).
4. In the Windows host, make the pieces from today's shaping code and run the new breaker
   beside the old one, on the same paragraphs, until every difference is listed and accepted.
5. Switch the host to the new breaker and delete the old one. This is the distributor plan's
   step 7, done once and not twice.
6. Only then the saved fields: the rules number, the breaking style, and the proof of the
   result. They are the only steps that touch a saved file.

**The three decisions that matter most.**

- **Decision 12, with a change: the breaker uses Numbers only.** The brief lets the breaker use
  Document and the seam. It needs neither. A breaker that sees only numbers can be proved
  without a font, built twice cheaply, and kept for years. Recommended: yes, two crates, and
  the breaker's row in the parts table reads "Numbers".
- **Decision 20, narrowed: keep every released set of the breaker's rules, but do not promise
  that outside shaping code never moves a line.** The breaker is Verity's own and small; an old
  copy costs little. The shaping code is someone else's. Keeping every old version of it inside
  the program is a cost the brief did not see (section 6.6). Recommended: old breaker rules are
  kept and an old document is set with them. If the shaping code changes, the program proves
  page by page whether anything moved, and says so. It never moves a line unsaid.
- **Decision 19, widened: the proof covers where each line stands and how much its spaces
  gave, not only where it ends, and it is kept page by page.** Line ends alone miss a line that
  moves to the next frame, and miss a shift in spacing. One fingerprint for a whole docket can
  say "something moved" and not where. Recommended: one fingerprint for each page of a docket.

**The biggest risk.** The first rules number. Whatever the new breaker does on the day a file
first records "rules 1" is kept for as long as Verity keeps its promise. So rules 1 must not be
the host's trial engine with its cut-off fractions, and must not be a half-tuned first build.
That is why the saved fields come last in the path, after the new breaker has replaced the old
one and its differences have been looked at by a person.

**Three things the brief has wrong** (section 8 has all twenty-six):

- The host has no "greatest width of a space". A justified line may be stretched without limit;
  the cost only stops rising (`desktop/src/font/composition/breaks.rs` 76;
  `desktop/src/font/composition.rs` 261-265).
- The host's "balanced" is not what the brief calls balanced. It is the best ragged setting,
  with a last line allowed to be a quarter empty (`breaks.rs` 11-46). And there is no "best
  fit" anywhere: three values are stored, not four (`crates/document/src/publication.rs`
  135-137).
- The 300-break-point limit is not for "a very long paragraph". It counts every space, so a
  paragraph of about 300 words meets it (`composition.rs` 79-81, 102, 137).

## How to read this plan

- **"Today"** is the code at commit 1e94754, with file and line.
- **"My design"** marks a thing that is not in the code. Sections 1 to 6 are mostly my design;
  each says where the code stops and the design starts.
- Short names: the host is `desktop/src/`; `composition.rs`, `breaks.rs` and `raster.rs` are the
  host's files under `desktop/src/font/` unless a path says otherwise; `font.rs` is
  `desktop/src/font.rs`. "The distributor plan" is `docs/plans/DISTRIBUTOR_PLAN_2026-12-19.md`.
- Where I lean on general knowledge of typesetting and not on this code, the line says
  "general knowledge". None of it was checked against a source, and I did not use the web.
- The worked examples use small numbers so they can be done by hand.
- New words this plan uses, each needing a line in guide section 2 before code uses it (H10):
  **breaker**, **measurer**, **piece**, **box**, **glue**, **break point**, **shortfall**,
  **give**, **strain**, **badness**, **breaking style**, **rules number**, **proof of the
  result**. "Box" already means a frame's rectangle in the guide ("outer box"); the word keeper
  should rule on it.

---

## 1. The pieces

### 1.1 What the host has today

The host turns a paragraph into a list of `Unit`s, one for each glyph or joined group of
glyphs (`font.rs` 126-136; made in `raster.rs` 47-108). A unit holds:

| Field | What it is |
|---|---|
| `end` | The byte in the text where this unit stops |
| `style`, `size` | The run's settings and its type size |
| `advance` | How far the pen moves, in the host's own fine steps |
| `id`, `dx`, `dy` | The glyph to draw and its offset |
| `space` | True if the unit is one ordinary space |
| `tab` | True if the unit is a tab |

Three facts about these numbers matter for everything that follows.

- **The host does not work in the guide's units.** It works in steps of 1/10,240 of its own
  "page unit" (`desktop/src/display.rs` 30; `font.rs` 137). Type sizes there are numbers like
  16 and 21. The guide's unit is 1/50,800 of a point, so 12 point type is 609,600 units. The
  distributor plan found the same thing from the other side (its section 7, item 18).
- **An advance is worked by plain division that cuts off the fraction,** with no named
  rounding, and is never less than one page unit (`raster.rs` 93).
- **Shaping is done in runs** that stop after each space, at each tab and at each change of
  style (`raster.rs` 75-82). So letters are never fitted to each other across those places.

### 1.2 The pieces, exactly (my design)

Every number is a whole count of **steps**. The breaker does not know what a step is. The
measurer says. At the guide's scale a step is one unit. In the host today a step would be
1/10,240 of a page unit, as now. This keeps the breaker out of the unsettled question of the
host's scale.

There are four kinds of piece. The brief has three; a tab needs the fourth (section 8,
item 9).

**A box.** One number.

| Number | Meaning | Limit |
|---|---|---|
| width | How much of the line it takes. It cannot be split, stretched or shrunk | 0 or more |

**Glue.** Three numbers.

| Number | Meaning | Limit |
|---|---|---|
| usual | Its width when nothing gives | 0 or more |
| stretch | The most it is meant to grow. A strain of one grows it by this much | 0 or more |
| shrink | The most it may close up. It never closes up more | 0 to usual |

**A break point.** A place a line may end. It takes no room unless the line ends there.

| Number | Meaning |
|---|---|
| kind | Ordinary, hyphen, last resort, or forced |
| charge | What ending a line here adds to the cost. 0 or more |
| width if taken | Added to the end of the line that ends here: the hyphen's width |
| width carried | Added to the start of the next line. Nought for Latin text |
| width if not taken | Counted only when the line does not end here |

The last three are what let a break change the shape of the text. Latin hyphenation uses only
the first. The other two are there for a joined pair of letters that a hyphen splits ("ff-" and
"i" where the unbroken word has one joined "ffi"), and for languages where a broken word is
spelt differently. This form is the usual one in typesetting programs (general knowledge).

**A tab.** No numbers of its own. It moves the pen to the next tab stop. The stops are given
once with the question, as a list of distances from the line's start, or one repeating step.

**Two rules about glue at a line's end.** Glue next to a break that is taken is dropped: the
spaces at the end of a line take no room, and neither does glue at the start of the next. Glue
before the last tab on a line does not give, as today (`composition.rs` 13, 64-66).

### 1.3 How each thing is expressed, and how the host expresses it today

| Thing | My design | The host today | Where |
|---|---|---|---|
| A letter or joined group | A box | A unit with an advance | `raster.rs` 87-105 |
| A space between words | Glue: usual width from the font; stretch and shrink from the breaking style, worked once by the measurer with a named rounding | A unit marked `space`. It has no stretch or shrink of its own. A half and a third of the line's total are taken when a line is judged | `composition.rs` 31, 42-44 |
| A place a line may end | A break point after each space | After each space, before a tab, and at the end. No charge | `composition.rs` 79-81 |
| Several spaces in a row | One break point after the last of them | A break after each one | `composition.rs` 80 |
| A hyphen point | A break point of kind hyphen, with the hyphen's width as "width if taken" and the style's hyphen charge | None. The host never hyphenates. The seam has a line end called `Hyphen` that only the stand-in uses | `crates/text-seam/src/flow.rs` 66-67; `crates/stand-in/src/lib.rs` 179-196 |
| A hyphen the author puts in | The same, made where the text holds the soft hyphen character (U+00AD). No new saved field | Refused: the character is outside the host's set. Document allows it in the text | `composition.rs` 184-189; `crates/document/src/story.rs` 245-253 |
| A forced break | A break point of kind forced | Only the end of the paragraph. Document refuses the line and paragraph separator characters | `story.rs` 248 |
| A forbidden break | No break point is made there. A no-break space is glue with no break point after it | None. The no-break space is outside the host's set | `composition.rs` 184-189 |
| The inside of a word | Break points of kind last resort between its boxes. Used only when a word alone is wider than its line | The line is cut before the unit that overran, and at least one unit is kept | `breaks.rs` 4-10 |
| A tab | A tab piece and a list of stops | A unit with no advance. The pen jumps to the next multiple of 48 page units. The 48 is typed into the code | `raster.rs` 60-74; `composition.rs` 61-67 |
| A first-line indent | Not a piece. The distributor takes it off the first width (the distributor plan, 5.2) | The engine reads the indent itself and adds it back to guess later widths | `composition.rs` 201-203 |
| Spacing between letters | Glue of no usual width between two boxes, with stretch and shrink from the breaking style | A running total of type sizes at each place two letters meet. 1/80 and 1/125 of it may be used | `composition.rs` 18-19, 28-31, 74 |
| Tracking the author sets | Added to the box's width by the measurer | Added to the advance, in tenths of a page unit | `raster.rs` 93 |
| Hanging punctuation | Not built at first. It would be two more numbers on a box: how much of it is not counted when it stands first or last on a line | None | |
| An object set in a line | A box of the object's width. Ruled 2026-12-10: "its width along the line and no more" | Refused: a paragraph with any attachment is not set | `composition.rs` 182 |
| The end of a paragraph | A forced break point. The last line's own rule is in the breaking style (section 3) | The last line is never stretched and never shrunk | `composition.rs` 32, 37-38, 261 |

### 1.4 What is lost and what is gained

**Lost, on purpose.**

- **The one page unit kept for the caret after a line's last space** (`composition.rs` 3-11).
  Today a space where a line breaks still counts as one page unit wide, so that the caret after
  it has somewhere to stand. In my design that space takes no room. Where a caret is drawn is
  the window's affair. A line that fits by exactly that one page unit will break differently.
- **A break between two spaces.** Today two spaces in a row can be parted across lines.
- **Refitting letters at a line's start.** Neither design does it; I name it so nobody
  expects it.

**Gained.**

- Hyphens, breaks the author forbids, breaks the author forces, objects in a line, and tab
  stops that are settings and not a number in the code.
- Each space carries its own stretch and shrink. So two sizes of type on one line each give in
  proportion to their own space, where today the line's spaces are pooled.
- Whole numbers. Today a line's score is a double (`breaks.rs` 28-30, 76, 100) and the sharing
  of spare room cuts off fractions with no name (`composition.rs` 286-293, against N3).
- The breaker never sees a letter, so it cannot come to depend on one.

**What does not fit the pieces, and I do not hide it.** Letters that change shape depending on
what stands next to them across a break, beyond the three widths above. Text that runs right
to left inside a line that runs left to right. Both are outside decision 10 and both would
change the pieces, and so the rules number.

---

## 2. Judging, exactly

All of 2.1 to 2.4 is my design. 2.5 sets it beside the host's code.

### 2.1 One line

For a line that must be `W` wide:

- **usual width** `N`: its boxes, the usual width of its glue, and "width if taken" of the
  break point it ends at. Glue next to the break is left out (1.2).
- **shortfall** `s = W - N`. Above nought the line is short. Below nought it is too long.
- **give** `g`: the sum of its glue's stretch if `s` is above nought, of its glue's shrink if
  below.
- **strain** `s / g`, kept as an exact ratio. It is never rounded.

Three cases need no division:

- `s` is nought: the strain is nought.
- `s` is below nought and larger than the shrink: **the line cannot be set.** It is never
  chosen by a search. Only the fallback may make one, and then it is reported as an overrun.
- `s` is above nought and `g` is nought: the line has nothing that can stretch. Its badness is
  the greatest badness.

### 2.2 The badness of a line

> **The badness is one hundred times the cube of the strain, to two decimal places, and never
> more than 10,000.00.**

- A strain of nought has a badness of 0. A strain of one half, 12.50. A strain of one, 100.
  A strain of two, 800. From a strain of about 4.64 upward it is 10,000.00 and stays there.
- It is the same for a tight line and a loose one of the same strain.
- **It is the only rounding in the judging.** The exact value is `100 x s x s x s` over
  `g x g x g`. That is rounded once, to the nearest hundredth, a half going away from nought
  (N3). The rounding needs a cause, which must be ruled and added to Numbers' list
  (`crates/numbers/src/rounding.rs` 33-45 has five causes today). I suggest `line_cost`.
- **Held as a whole number.** The badness is a whole count of hundredths, from 0 to 1,000,000.
  The guide calls this a decimal: a whole number with a fixed count of places.

**Why the cube.** It makes cost rise steeply, as the brief asks. It is the usual choice
(general knowledge), and it is what the host uses (`breaks.rs` 44, 76), so the two can be
compared.

**Why two decimal places.** With none, every strain below about 0.17 has a badness of 0, and a
search cannot tell a slightly uneven setting from an even one. With two, a strain of 0.05
already shows.

**How it avoids overflow.** Numbers multiplies in 128 bits (N2). The largest product here is
`10,000 x s x s x s`. That fits when `s` and `g` are each at most 2 to the power 37, which is
137 thousand million steps. At the guide's scale that is a line about 950 metres wide. The
breaker refuses a width beyond that with a fixed name. The test is made before any multiplying,
and every step is still checked, as Numbers does (`crates/numbers/src/working.rs` 4-7).

**Where the rounding lives.** Numbers has no operation that cubes a ratio. Its `Ratio` holds 63
bits and would refuse (`crates/numbers/src/ratio.rs` 89). So either Numbers gains one small
named rounding, "a whole number times the cube of a ratio, to so many places", or the breaker
does the checked arithmetic itself and only the cause is added. Numbers' public face is ruled,
so this is a question for him (question 6). I recommend the operation goes in Numbers: every
other named rounding is there.

### 2.3 The cost of a line

> **Cost = (line charge + badness) squared, plus the charges that apply.**

It is a whole count of ten-thousandths, since a number with two places squared has four.

The charges, each a whole number from the breaking style:

| Charge | When it is added |
|---|---|
| The break point's own charge | Always. Nought at a space |
| Hyphen charge | The line ends at a hyphen. It is the charge on the break point |
| Hyphens on following lines | This line and the line before both end at a hyphen |
| Uneven neighbours | This line's class is more than one step from the class of the line before |
| Lone last word | The last line of a paragraph holds one word, and is not the only line |
| Empty place | For each place left empty before this line |

**The classes.** A line is very tight (strain below minus one half), normal (from minus one
half to one half), loose (above one half, up to one), or very loose (above one). A very tight
line beside a loose one is two steps apart and is charged. A normal line beside a loose one is
not. The edges are compared exactly, as ratios. These are the host's four classes and edges
(`breaks.rs` 67-75).

**A hard limit beside the charges.** The style gives the most lines in a row that may end in a
hyphen. A set of breaks that goes over it is not charged; it is not allowed.

**The last line.** By the style, one of three: free (a short last line has a badness of 0);
free down to a stated fraction of the width and judged below that; or judged like any other
line. A last line is never shrunk in the first two.

**Text that is not justified.** The spaces do not give at all. The line's give is a stated
fraction of its own width, from the style. So a ragged line is judged by how much of its width
is left empty. Nothing else changes.

**Size of the numbers.** One line costs at most about 100 million, which is 1,000,000 million
ten-thousandths. A paragraph of 10,000 lines is still far inside 64 bits. The total is added
with checked adding all the same.

**Ties.** Two sets of breaks can cost the same. The breaker must then always choose the same
one (S4). My rule: the one with fewer lines; then the one whose first different line is the
longer. The brief has no rule (section 8, item 18).

### 2.4 Letter spacing, alongside spaces

Decision 7 lets the spacing between letters give a little. In the pieces it is glue between
two boxes (1.3). Then nothing new is needed to judge it: the give of a line is the stretch of
all its glue, spaces and letters together.

**Sharing the shortfall out.** Once a line is chosen, its shortfall is shared among its glue in
proportion to each glue's stretch (or shrink). So a strain of one half stretches every space by
half of its stretch and every letter gap by half of its own. Each piece's place is worked once
from the running total, by a named rounding with the cause `line_place`, so no error adds up
along the line and the last piece ends exactly on the line's width.

**The host does this differently** (`composition.rs` 47-50, 268-269). It gives the spaces the
first part, up to a fifth of their width when loose or a sixth when tight. Then the letters,
up to their limit. Then the spaces again for whatever is left. That keeps letters untouched on
a line that is only a little off. It could be had in my design as one more number in the style:
"the strain at which letters begin to give". I leave it out of the first build because plain
sharing is simpler to prove, and say so as question 9.

### 2.5 Beside the host, formula by formula

The host has three ways of breaking and they do not judge alike.

**"Greedy" (first fit).** It does not judge at all. It adds advances until the line is over
and breaks at the last break point (`composition.rs` 83-98; `breaks.rs` 4-10). Nothing shrinks.
If the paragraph is justified, the line's spaces are then stretched by whatever is left over,
with no limit (`composition.rs` 261-265).

**"Balanced"** (`composition.rs` 99-118; `breaks.rs` 11-46).

| | The host | My design |
|---|---|---|
| A line must | Fit with nothing shrunk (`breaks.rs` 25) | The same, as text that is not justified |
| What is measured | The empty part of the line over the line's whole width (`breaks.rs` 28) | Shortfall over give, with the give set to the whole width |
| Badness | 100 times the cube (`breaks.rs` 44) | The same |
| Cost | (1 + badness) squared (`breaks.rs` 30) | (line charge + badness) squared, line charge 1 |
| Last line | Free while no more than a quarter is empty; then 100 times the cube of the rest (`breaks.rs` 41-42) | The style's "free down to a fraction", at three quarters |
| Lone last word | Adds 25 to the badness (`breaks.rs` 42) | A charge added to the cost |
| Uneven neighbours | Not looked at | A charge of nought |
| The plan | Made again for every line asked, and only its first break is used (`composition.rs` 109-118) | Made once for the paragraph |

**"Knuth-Plass" (whole paragraph)** (`composition.rs` 129-167; `breaks.rs` 47-109).

| | The host | My design |
|---|---|---|
| Shrink of a line | A third of its spaces, plus 1/125 of its letter total (`composition.rs` 31) | The sum of each glue's own shrink |
| Stretch of a line | A half of its spaces, plus 1/80 of its letter total; at least 1 (`composition.rs` 44) | The sum of each glue's own stretch |
| A line that cannot be set | Too long to shrink; or any shrinking when the text is not justified (`composition.rs` 32) | The same |
| Text not justified | Shortfall over three tenths of the width (`composition.rs` 40) | The style's ragged give, at three tenths |
| Classes | Edges at minus one half, one half and one (`breaks.rs` 67-75) | The same |
| Badness | 100 times the cube, at most 10,000, in doubles (`breaks.rs` 76) | The same, to two places, by one named rounding |
| Cost | (10 + badness) squared (`breaks.rs` 100) | The same, line charge 10 |
| Uneven neighbours | 3,000 when classes are more than one apart (`breaks.rs` 95-99) | The style's charge, at 3,000 |
| Lone last word | 2,500 (`breaks.rs` 77-81) | The style's charge, at 2,500 |
| The last line | Never shrunk; never charged for being short (`composition.rs` 32, 37-38) | The style's "free" |
| The loosest line allowed | No limit. The cost stops rising at a badness of 10,000 | The same by default; the style may set a limit |
| Later lines' widths | All taken to be the width of the line asked for (`breaks.rs` 110-126) | Each line has its own width from the list |

**Every bare number in the host's code that becomes a named entry.**

| Number | Where | Becomes |
|---|---|---|
| 3 (a third of the spaces may shrink) | `composition.rs` 31, 42 | Style: least width of a space, two thirds |
| 2 (a half may stretch) | `composition.rs` 44 | Style: greatest width of a space, three halves |
| 125 | `composition.rs` 28 | Style: how far letters may close up, 1/125 of the type size |
| 80 | `composition.rs` 29 | Style: how far letters may open, 1/80 |
| 0.30 | `composition.rs` 40 | Style: ragged give |
| 6 and 5 | `composition.rs` 48 | Dropped, or the style's "strain at which letters begin to give" (2.4) |
| 48 | `composition.rs` 62 | The paragraph's tab stops. Not a breaking number; a Document setting |
| Half a page unit | `composition.rs` 63 | Dropped. A tab within half a page unit of a stop jumps to the next one today |
| 300 | `composition.rs` 102, 137 | A published limit of the engine, counted in work done (section 4.5) |
| 4,096 bytes | `composition.rs` 183 | A published limit of the measurer, or none |
| 100 and the cube | `breaks.rs` 42, 44, 76 | Fixed in the rules, not in a style. The scale every charge is read against |
| 0.25 | `breaks.rs` 41 | Style: how short a last line may be |
| 25 | `breaks.rs` 42 | Style: lone last word (the headline style) |
| 1 | `breaks.rs` 30 | Style: line charge (the headline style) |
| 10 | `breaks.rs` 100 | Style: line charge (body text) |
| Minus one half, one half, one | `breaks.rs` 67-73 | Fixed in the rules: the class edges |
| 10,000 | `breaks.rs` 76 | Fixed in the rules: the greatest badness |
| 2,500 | `breaks.rs` 78 | Style: lone last word |
| 3,000 | `breaks.rs` 96 | Style: uneven neighbours |
| 10 (tenths) and one page unit | `raster.rs` 93 | The measurer's: tracking, and the least advance |
| 128 and 64 | `font.rs` 25, 55 | Sizes of kept things. They do not move a line |

The brief speaks of a "catalogue of 2026-12-19" of such numbers. No such file is in the
repository (a worker's search; I found none either).

### 2.6 Worked examples

Each was worked by hand. None was run. From B onward a space is 12 wide and may stretch by 6 or
shrink by 4. In all of them the line charge is 10, uneven neighbours cost 3,000 and a lone last
word costs 2,500. The text is justified.

**A. The brief's own example.** A line 200 wide. Five words that come to 150 and four spaces
of 10 that may each stretch 5.

- Usual width 190. Shortfall 10. Give 20. Strain one half.
- Badness: 100 x 1/8 = 12.50. Class: normal.
- Cost: (10 + 12.50) squared = 506.25.

**B. A tight line, and one that cannot be set.** A line 200 wide. Six words that come to 149
and five spaces of 12.

- Usual width 209. Shortfall minus 9. Give (shrink) 20. Strain minus 9/20.
- Badness: 100 x 729/8,000 = 9.1125, which rounds to 9.11. Class: normal, since minus 9/20 is
  not below minus one half.
- Cost: (10 + 9.11) squared = 365.1921.
- Make the words 161: usual width 221, shortfall minus 21, shrink 20. The line cannot be set.

**C. A whole paragraph, every line 134 wide.** Nine words, of widths 30, 28, 26, 24, 30, 28,
26, 24 and 20. Call them a to i.

*First fit.* a b c come to 108; adding d makes 144, too wide. So:

| Line | Words | Usual | Shortfall | Give | Strain | Badness | Class | Cost |
|---|---|---|---|---|---|---|---|---|
| 1 | a b c | 108 | 26 | 12 | 13/6 | 1,017.13 | very loose | 1,054,996.0369 |
| 2 | d e f | 106 | 28 | 12 | 7/3 | 1,270.37 | very loose | 1,639,347.3369 |
| 3 | g h i | 94 | last | | | 0 | normal | 100 |

Line 3 is two classes from line 2: add 3,000. **Total 2,697,443.3738.**

*Whole paragraph.* Four words on a line come to 144, which is 10 too wide. Their three spaces
can shrink by 12 in all, so the line can be set.

| Line | Words | Usual | Shortfall | Give | Strain | Badness | Class | Cost |
|---|---|---|---|---|---|---|---|---|
| 1 | a b c d | 144 | -10 | 12 | -5/6 | 57.87 | very tight | 4,606.3369 |
| 2 | e f g h | 144 | -10 | 12 | -5/6 | 57.87 | very tight | 4,606.3369 |
| 3 | i | 20 | last | | | 0 | normal | 100 + 2,500 |

**Total 11,812.6738.**

The whole-paragraph search takes the second. Two rather tight lines and a lone word cost far
less than two very loose lines. Whether that is the taste he wants is what the style's numbers
are for: a much larger charge for a lone last word would send it to another set of breaks.

The sums, for checking: 13/6 cubed is 2,197/216, times 100 is 1,017.1296. 7/3 cubed is 343/27,
times 100 is 1,270.3704. 5/6 cubed is 125/216, times 100 is 57.8704. 1,027.13 squared is
1,054,996.0369. 1,280.37 squared is 1,639,347.3369. 67.87 squared is 4,606.3369.

**D. Lines that narrow and widen.** The list of widths is 134, then 96, then 134 for every
line after. This is a paragraph with a picture beside its second line. Eight words: 30, 28,
26, 24, 22, 30, 26 and 24. Call them a to h.

*First fit.*

| Line | Width | Words | Usual | Shortfall | Give | Strain | Badness | Cost |
|---|---|---|---|---|---|---|---|---|
| 1 | 134 | a b c | 108 | 26 | 12 | 13/6 | 1,017.13 | 1,054,996.0369 |
| 2 | 96 | d e | 58 | 38 | 6 | 19/3 | 10,000.00 | 100,200,100 |
| 3 | 134 | f g h | 104 | last | | | 0 | 100 |

Add 3,000 between lines 2 and 3. **Total 101,258,196.0369.** Line 2 has two short words
spread across 96 with one space to take all of it.

*Whole paragraph, knowing all three widths.*

| Line | Width | Words | Usual | Shortfall | Give | Strain | Badness | Cost |
|---|---|---|---|---|---|---|---|---|
| 1 | 134 | a b c d | 144 | -10 | 12 | -5/6 | 57.87 | 4,606.3369 |
| 2 | 96 | e f g | 102 | -6 | 8 | -3/4 | 42.19 | 2,723.7961 |
| 3 | 134 | h | 24 | last | | | 0 | 100 + 2,500 |

**Total 9,930.133.** The search put a fourth word on line 1 so that line 2 would start one
word later and fill its narrow width. That is the "fluency" the owner asked for: line 1 is set
with line 2's width in mind.

The next best is a b c, then d e f, then g h, at 1,058,602.2869. So is every other set of
breaks worse.

*What the host does with the same paragraph today.* Asked for line 1, it plans as if every
line were 134 wide (`breaks.rs` 117). Asked for line 2, it finds the width is 96 and plans the
rest as if every later line were 96 (`breaks.rs` 120-122). It never plans with both widths at
once, and it reports neither plan.

**E. Why letters must give on a narrow line.** A line 200 wide with two words that come to 170
and one space of 12.

- Spaces only: usual width 182, shortfall 18, give 6, strain 3. Badness 2,700. Cost 2,710
  squared, 7,344,100.
- Now let each of the 14 places between letters stretch by 3. Give 6 + 42 = 48. Strain 3/8.
  Badness 100 x 27/512 = 5.27. Cost 15.27 squared, 233.1729.
- Shared out: the space takes 18 x 6/48, which is 2 and a quarter; the letters take the other
  15 and three quarters between them, about one step each.

**F. A place left empty** (decision 8). The widths are 134, then 30, then 134. The second
place is a sliver. The narrowest word is 22. Alone on a line 30 wide it has a shortfall of 8
and nothing to stretch: badness 10,000.00, cost 100,200,100. If the style's charge for an empty
place is 10,000, the search leaves the sliver empty and puts line 2 in the third place. My rule
for when a place may be left empty: only when it is narrower than the place after it. In a
plain frame that never happens, so a plain frame costs nothing more to search.

---

## 3. The breaking style

### 3.1 Its fields (my design)

Fractions are stored as two whole numbers, top and bottom, so a third stays a third (N4).

| # | Field | Unit | Limits |
|---|---|---|---|
| 1 | Least width of a space | A fraction of the font's own space | Above 0, at most 1 |
| 2 | Greatest width of a space | A fraction of the font's own space | 1 or more, at most 10 |
| 3 | How far letters may close up | A fraction of the type size, per place between letters | 0 to 1/10 |
| 4 | How far letters may open | The same | 0 to 1/10 |
| 5 | Ragged give | A fraction of the line's width | Above 0, at most 1 |
| 6 | Hyphenation | Yes or no | |
| 7 | Least letters before a hyphen, and after | Whole numbers | 1 to 9 each |
| 8 | Most lines in a row ending in a hyphen | A whole number; nought for no limit | 0 to 9 |
| 9 | Line charge | A whole number | 0 to 1,000 |
| 10 | Hyphen charge | A whole number | 0 to 1,000,000 |
| 11 | Hyphens on following lines | A whole number | 0 to 1,000,000 |
| 12 | Uneven neighbours | A whole number | 0 to 1,000,000 |
| 13 | Lone last word | A whole number | 0 to 10,000,000 |
| 14 | Empty place | A whole number | 0 to 10,000,000 |
| 15 | The loosest strain allowed | A fraction, or none | Above 0 |
| 16 | The last line | Free; free down to a fraction of the width; or judged like the rest | |

Field 2 is a limit only in name. It says where a strain of one lies; a line may still be
stretched past it unless field 15 forbids. That is how the host behaves and what the brief's
section 5 gets wrong.

The limits are mine and are there so that no sum can overflow and no charge can swamp another
by accident. They are published limits once ruled, and Document's limits are themselves
unruled (the brief, section 12).

**Not in the style:** the way of searching (decision 6: the author's, for each paragraph, and
already stored), the alignment (already stored), tab stops (a paragraph setting), the language
(3.3), and the class edges, the cube and the greatest badness (fixed in the rules).

### 3.2 Starting values

The body column is the host's numbers where it has one, marked (h). The rest are my starting
guesses from general knowledge. None was tried on a page. They should be set by eye, with him,
before any is released under a rules number.

| Field | Body text | Narrow newspaper column | Headline |
|---|---|---|---|
| Space, least and greatest | 2/3 and 3/2 (h) | 3/5 and 2 | 1 and 1 |
| Letters, close and open | 1/125 and 1/80 (h) | 1/80 and 1/50 | 0 and 0 |
| Ragged give | 3/10 (h) | 3/10 | 1 (h, "balanced") |
| Hyphenation | Yes | Yes | No |
| Letters before and after | 2 and 3 | 2 and 2 | |
| Hyphens in a row | 2 | 3 | |
| Line charge | 10 (h) | 10 | 1 (h, "balanced") |
| Hyphen charge | 2,500 | 500 | |
| Hyphens on following lines | 3,000 | 1,000 | |
| Uneven neighbours | 3,000 (h) | 1,000 | 0 (h, "balanced") |
| Lone last word | 2,500 (h) | 0 | 2,500 |
| Empty place | 10,000 | 10,000 | 10,000 |
| Loosest strain allowed | None (h) | None | None |
| The last line | Free (h) | Free | Judged like the rest |

Why the newspaper column differs: a narrow line has few spaces, so each must give more,
letters must help, and a hyphen must be cheap or the lines go very loose. A lone last word is
ordinary in a narrow column.

### 3.3 Where it is stored

**What a saved paragraph holds today** (`crates/document/src/publication.rs` 81-96, written by
`crates/record/src/publication.rs` 112-155):

- its text;
- nine numbers: the way of searching (0, 1 or 2), the alignment, the size, the leading, three
  indents and two spaces;
- the formats of its runs: for each run, three small numbers (a family, a size and flags), a
  tracking and a colour;
- where its text came from;
- the per-line gaps and per-line heights, each against a byte of the text;
- its rules for breaks and keeping together (`crates/document/src/story/rules.rs`; a worker's
  reading of that file).

**What it does not hold.** A breaking style. A language. A named style to point to: Document
has exactly one style, the base style, and refuses any other
(`crates/document/src/validation.rs` 100-101). The language is on the base style and on the
project (`crates/document/src/model.rs` 71, 110). A flag for hyphenation is on the base style
and is saved (`model.rs` 95; `crates/record/src/export.rs` 42); the host's engine never reads
it.

**On the paragraph, on a named style, or both?** Both, in the end. The guide's D13 says text
points to a style and a format mark overrides it. A breaking style is a format like any other.
But named styles are not built, and this plan should not build them. So, my recommendation:

1. **A breaking style is a row of its own in Document,** as a page format is today
   (`model.rs`, `Own::Format`). It has a name and the sixteen fields. A project may hold
   several.
2. **The base style points to one** by its identity. That is the default for every paragraph.
3. **A paragraph may point to another.** That is its local setting, beside the eight it has
   today (`crates/document/src/story.rs` 45-65).
4. When named styles are built, a named style points to one in the same way, and nothing here
   changes.

**The file always holds the sixteen numbers, never only a name like "newspaper".** The three
tables of 3.2 are what a new project is given. If Verity later retunes its newspaper table, a
document made earlier keeps the numbers it was made with.

**What Document would gain:** a new kind of row; a link on the base style; an optional link on
a paragraph; the limits of 3.1; and one check, that a link points to a breaking style. Record
gains the reading and writing of each (section 6.2). The language stays where it is until
somebody needs two languages in one docket.

**Renaming.** The three ways of searching are named `Greedy`, `Balanced` and `KnuthPlass` in
the code (`story.rs` 34-42) and "Greedy", "Balanced" and "Knuth-Plass" in the window (a
worker's reading of `desktop/src/bar.rs` 232-237). H10 asks for plain words from guide section
2. The stored numbers 0, 1 and 2 need not change.

---

## 4. The searches

All my design, except where a line says "today". Every search is given the same things: the
pieces, the breaking style, and the list of widths with what follows it ("the last width
repeats" or "there is no more room"; the distributor plan, 5.2 and 5.4). Every search judges a
line by section 2 and nothing else.

### 4.1 First fit

Fill the first width, then the second, and so on.

- Put pieces on the line while its usual width is within the width. Nothing is shrunk to make
  one more word fit. When the next word will not fit, end the line at the last break point
  passed.
- If one word alone is wider than the line, use the last resort break points inside it. If one
  box alone is wider than the line, set it and report an overrun.
- Hyphens: at the last word that does not fit, take the latest hyphen point that fits, if the
  style allows hyphens and the limit on hyphens in a row is not passed.
- It never looks ahead, so typing at the end of a paragraph never moves an earlier line.
- It still judges each line it makes, so the answer can say how loose each line is. The
  judging chooses nothing.

**Today:** the host's "greedy" is this, without hyphens (`composition.rs` 83-98).

### 4.2 Best fit

For each line in turn, look at every break point that gives a line that can be set, and take
the one whose line costs least. Then go on from there.

- It may shrink a line to take one more word, which first fit never does.
- It looks no further than the line in hand.

**Today:** it does not exist. No code does this and no saved value means it (section 8, item
6). **I recommend it is not built** until somebody asks for it. The code standard forbids code
"for later" (section 9), and a fourth saved value would make an older build refuse the file.

### 4.3 Whole paragraph

Choose the set of breaks whose total cost is lowest.

**What the search must remember.** It walks the break points in order. At each one it keeps
the cheapest way found so far of ending a line there, once for each different **state**. Two
ways of reaching the same break point are in the same state only if everything that could
change a later cost is the same. That is four things:

| Part of the state | Why it matters | How many values |
|---|---|---|
| The line's class | The next line may be charged for being uneven beside it | 4 |
| How many lines in a row have ended in a hyphen | The following-hyphen charge, and the limit | The limit plus one; 3 by default |
| The number of the next place | Each place has its own width | See below |
| The break point itself | | One for each |

**In a plain frame** the widths are one width repeating. With a first-line indent they are the
first width and then one width repeating. Past the end of the list every line has the same
width, so the place's number stops mattering. The states at a break point are then at most 4
classes times 3 hyphen counts, twice over for "first line or not": 24, and in practice two or
three.

**In a shaped frame** the list has many widths. While the search is inside the list, two ways
of reaching one break point that have used a different number of lines are different states,
since their next lines have different widths. How many line numbers can one break point be
reached at? Only those between the fewest and the most lines the text before it can take.
Near the start that is one. It grows slowly down the paragraph. It can never be more than the
count of lines.

**The work, in plain numbers.** A line is judged once for each start, each end and each place
it could stand in. From a start the search tries each break point ahead until the line is too
long to shrink. That is about as many tries as there are break points on one line, say 12 for
body text. The classes and hyphen counts add small steps of bookkeeping, not more judging.

| Case | Starts | Ends tried from each | Places | Lines judged, about |
|---|---|---|---|---|
| Plain frame, 300 break points | 300 | 12 | 2 (first line, or later) | 7,000 |
| Shaped frame, 300 break points, 25 lines, each break point reachable at 4 line numbers | 300 | 12 | 4 | 14,000 |
| The worst a shaped frame can do: reachable at all 25 | 300 | 12 | 25 | 90,000 |
| The host today, plain frame, one plan | 300 | Every later one, since it never stops trying (`breaks.rs` 54, 64-66) | 1 | Up to 45,000 |
| The host today, a paragraph of 25 lines | | | | Up to 25 plans, one for each line asked (`composition.rs` 213-222): over a million |

Each line judged is a few additions and one named rounding. Nothing was timed. By reading, the
new search at its worst in a shaped frame does less work than the host does today in a plain
one.

**What bounds it.** A count of work, not a count of break points, and never a clock. A clock
would make the answer depend on the machine (S4). The breaker counts each line it judges. Past
a published limit it stops and falls back. I suggest two million as a first number, to be set
from a timing (P5).

**The named fallback** (decision 9). The answer always says how the breaks were chosen. When
it fell back, it gives one of three fixed names:

| Name | When | What it does instead |
|---|---|---|
| `too_much_work` | The count passed the limit | First fit |
| `no_set_of_breaks` | No set of breaks sets every line within the style's limits | First fit, with last resort breaks and overruns reported |
| `width_out_of_range` | A width or a piece is beyond the limit of 2.2 | Nothing is set; this one is a refusal |

**When room ends** ("there is no more room" after the list). The distributor plan's 5.4 fixes
the rule and I keep it: plan as if the last width repeated, and hand back only the lines that
fit. Then adding a frame of that width later does not change the lines already set.

### 4.4 Balanced: the same judging, or its own?

**The same judging, with different numbers, on one condition.**

What a heading wants is lines of nearly one length, with as few lines as its width allows.
Take the whole-paragraph search with a style that says:

- the text is not justified, so each line is judged by how much of its width is empty;
- **the last line is judged like the rest;**
- the line charge is small and the uneven charge is nought.

The badness is a cube, so it rises faster and faster. The cheapest way to share a fixed amount
of empty room among lines is then to share it evenly. And fewer lines win, since every extra
line adds more empty room than it removes. Worked for a heading of total width 250 in a frame
of 134: two lines of 125 and 125 leave 9 and 9, badness 0.03 each. Lines of 134 and 116 leave 0
and 18, badness 0 and 0.24. The even pair costs less. (With a ragged give of the whole width:
9/134 cubed times 100 is 0.03; 18/134 cubed times 100 is 0.24.)

The condition is the third field of "the last line" in 3.1. The brief's style has "how the
last line of a paragraph is treated" and does not say that balance hangs on it.

**So the fourth search is not a search.** "Balanced" is whole paragraph with the headline
style. That agrees with the brief's decision 5 more strongly than the brief does: it needs no
fourth way of looking.

**But today's stored value 1 is something else.** The host's "balanced" lets the last line be
a quarter empty for nothing (`breaks.rs` 41). That is "best ragged", good for body text set
ragged, and not good for a heading. Both can be had by style. What value 1 should mean from
rules 1 onward is his to say (question 7). My recommendation: value 1 means "whole paragraph,
judged with the paragraph's ragged numbers", and a heading gets its evenness from the headline
style.

**One weakness I can see.** Past a strain of 4.64 the badness is flat at 10,000 (2.2), and two
flat lines cannot be told apart, so they would not balance. A ragged line's strain is its empty
part over its ragged give. An empty part is never more than the whole width. So the badness can
only go flat if the ragged give is below about a fifth of the width (1 over 4.64). The three
tables of 3.2 are all above that. The limit on field 5 should be drawn there, and a case should
prove a two-line heading in a very wide frame still comes out even.

### 4.5 The limits, in one place

| Limit | First number | What happens past it |
|---|---|---|
| A width, a shortfall or a give | 2 to the power 37 steps | Refused, `width_out_of_range` |
| Lines judged in one search | 2,000,000 | Falls back to first fit, `too_much_work` |
| Pieces in one paragraph | None of its own; bounded by the work limit | |

The host's 300 and 4,096 go. Each published limit can be raised later without stranding a
document, but raising the work limit can move a line, so it is part of the rules number.

---

## 5. The breaker and the measurer

### 5.1 The line between them

**Down, from the measurer to the breaker:** the pieces; the tab stops; the breaking style, as
plain numbers; the widths and what follows them; which search.

**Up, from the breaker to the measurer:** the lines; why it stopped; how it chose.

**Nothing else crosses.** No letter, no font, no byte of text, no Document type, no seam type.
The measurer keeps its own table beside the pieces saying which bytes and which glyphs each
piece stands for. The breaker speaks of pieces by their number in the list.

### 5.2 The breaker's public face (my design; a sketch for the planner to fix)

```
break_paragraph(pieces, tab stops, style, widths, after the widths, search)
    -> lines:   for each, the place it stands in, the piece it ends at, how it ended,
                its shortfall, its strain as an exact ratio, its badness and its class
       empty:   the places left empty
       stopped: the pieces ran out, or the room ended at this piece
       chosen:  first fit, whole paragraph, or fell back, with the name of why
       cost:    the total

set_line(pieces, one line, its width)
    -> where each piece starts along the line, each with what its rounding lost

measure(pieces)
    -> the natural length, the widest run that cannot be broken, the count of break points
```

- `set_line` is the sharing out of 2.4. It is in the breaker so that both engines space a line
  alike.
- `measure` is what the distributor plan's section 3.1 asks of an engine, and what the brief's
  decision 23 needs. It comes almost free once the pieces exist.
- Every failure is a refusal with a fixed name, in the form ruled on 2026-12-10: the part, the
  name, what is in the way, and a sentence.
- **It uses Numbers and nothing else.** No outside code (H14). The lint against double
  arithmetic applies (H3). About 1,000 lines of code and 400 of cases, by guess.

### 5.3 The measurer's public face

The measurer is an engine in the seam's sense. It implements the seam's `Engine`
(`crates/text-seam/src/flow.rs` 124-141), which after the distributor plan's step 3 has the
paragraph question. Inside, it does four things:

1. **Reads the fonts** it is handed, each as bytes with their fingerprint. It reads none from
   the machine by itself (the seam brief's decision 6b).
2. **Shapes** each run of text into glyphs and advances.
3. **Makes the pieces,** rounding each advance once to whole steps by a named rounding.
4. **Calls the breaker,** then `set_line`, and turns the result into the seam's answer: the
   stops, how each line ended, the shortfall, the spacing change, and, when decision 11 is
   ruled, the glyphs.

It may use Numbers, Document, the seam and the breaker.

### 5.4 The outside code the host uses today

From `desktop/Cargo.toml` 20-34, which I read, and `desktop/Cargo.lock`, which a worker read
and I did not.

| Crate | Pinned at | What it does for text | Needed by the measurer? |
|---|---|---|---|
| `rustybuzz` | 0.20.1 | Shaping: turns a run of text and a font into glyph numbers, advances and offsets (`font.rs` 44-60; `raster.rs` 4-21) | Yes, or code of Verity's own in its place |
| `ttf-parser` | 0.25.1, brought in by `rustybuzz` | Reads the tables of a font file; gives the count of font units to the em (`raster.rs` 85) | Yes |
| `ab_glyph` | 0.2.32 | Turns a glyph's outline into pixels for drawing (`font.rs` 61-90; `raster.rs` 22-46). Also measures a title's height (`font.rs` 236-261) | No. Drawing is the window's |
| `ab_glyph_rasterizer`, `owned_ttf_parser` | 0.1.10, 0.25.1, brought in by `ab_glyph` | Parts of the above | No |
| Seven small crates brought in by `rustybuzz` | (in the lock file) | Tables of Unicode facts, and small helpers | With `rustybuzz` |
| `typst` and three companions | 0.15.1 | Not used for the editor's text. It sets inserts into pictures (a worker's reading of `desktop/src/book/insert/typeset.rs`) | No |

**Licences: the repository records none of these.** The lock file holds no licence. The root
`deny.toml` allows no licence by default and lists seven crates by name, all for Record's one
approved dependency; none of the crates above is in it (`deny.toml` 5-15, which I read). The
host is a separate workspace and that file does not cover it. So I cannot state a licence from
the manifest or the lock file, and I did not use the web. Each would have to be read and ruled
under H14.

**What the numbers from the shaping code are.** Whole numbers: a glyph number, a byte, and
advances and offsets in the font's own units (`raster.rs` 7-18). So the measurer's edge can be
whole, as the brief says: an advance is the font's count times the type size over the units to
the em, an exact fraction, rounded once by name. Today that division just cuts off
(`raster.rs` 93).

**What moving the measurer into the core would need.** A row in the parts check and a place in
the workspace (`xtask/src/parts.rs` already has a row named `verity-text-engine`, which may use
Numbers, Document, shape work and the seam; a worker's reading, and I checked the rows beside
it). An entry for each outside crate in the list of approved outside code, which today holds
one crate for the core. A licence line for each in `deny.toml`. And the root lock file gains
them all. That is a ruling of size, and the path puts it late.

**Where the fonts come from today.** The host reads thirteen families of four faces each from
the Windows font folder, by file name (`font.rs` 24-43, 93-113). A run of text stores its
family as a number from 0 to 12, a place in that list (`crates/document/src/story.rs` 100-111;
`crates/document/src/publication.rs` 52-53). So a saved file does not name its fonts. It names
positions in a list that lives in the host's code. Section 6.3 comes back to this.

### 5.5 Can the breaker be proved with no font?

**Yes, wholly.** Its cases are lists of whole numbers: these pieces, this style, these widths,
these line ends, this cost. The six worked examples of 2.6 are its first cases, checked by a
person before they are trusted (X7). Faults can be planted and caught with no font on the
machine (X6). A second build can be compared answer for answer (W1). None of that is true of
the host's engine today, whose three tests need a Windows font or build `Unit`s by hand
(`font.rs` 263-328).

### 5.6 The stand-in

Today the stand-in is a small first-fit breaker of its own: every letter is half an em, "fi"
is one group two halves wide, an accent joins its letter (`crates/stand-in/src/lib.rs` 72-108).
It refuses justified text (24-26) and hyphenates only the first word of a line (173-196).

Under this plan it becomes **a measurer that reads no font.** It makes a box half an em wide
for each letter, one box for "fi", glue for each space, a break point after it, and hands them
to the same breaker.

**One set of cases for both engines (S8).** There are then three layers of case, and each
proves one thing:

| Cases | Run against | They prove |
|---|---|---|
| The breaker's own | The breaker, with no engine | The judging and the searches |
| The seam's | Each engine's own test program | That either engine can be swapped for the other |
| Each measurer's own | That measurer | That its pieces are right for its text |

**What changes for the stand-in, and must be looked at.**

- It gains justified text, the whole-paragraph search and the fallback for nothing. The seam
  sheet's row E asks for justified text.
- Its hyphen rule changes. In pieces, a hyphen point is a property of the word, not of where
  the word falls on the line. So the stand-in would hyphenate the last word that does not fit,
  as a real engine does. The seam sheet's row P let today's rule stand and named this as "the
  other choice". Every pinned stand-in answer with a hyphen changes and is looked at by a
  person (X7).
- It stops being an independent check on breaking, since it shares the breaker. The second
  build of the breaker (W1, decision 15) is that check instead.

---

## 6. Saving and opening, in full

This is what the owner asked about most directly. First the ground as it is, then the design,
then the walk-throughs.

### 6.1 The ground today

**There are three saved forms, not one.** (The first and third I read. The second is a
worker's reading of `crates/record/src/publication_session.rs` and `desktop/src/book/`.)

| Form | What it is | Who writes it |
|---|---|---|
| The native save | The Record brief's file. A run of parts, each with its own fingerprint: a header, then records chained by seals (`crates/record/src/wire.rs` 1-12, 26-54) | The door and the command-line tool. Pinned by tests |
| The host's journal | One block for each save, chained by seals. Each block holds changed rows and named attachments | **The Windows host, which is what he saves with today** |
| The `VPUB` body | A marker, a version, and tagged sections (`crates/record/src/publication.rs` 259-306) | Tests only |

All three write a row the same way (`crates/record/src/export.rs` 130-141).

**What a reader does with something it does not know.** Everything is found by its position
and its count. There are no field names.

| What it meets | What it does | Where |
|---|---|---|
| A paragraph with a tenth number, or one more item at its end | Refuses the paragraph, and so the file | `publication.rs` 16-26, 168-191 |
| A base style with a fourteenth value | Refuses | `crates/record/src/project/values.rs` 40-77 |
| A way of searching other than 0, 1 or 2 | Refuses | `crates/document/src/publication.rs` 135-137 |
| A kind of row it does not know | Refuses (reported, not checked) | `crates/record/src/project/kind.rs` |
| In the native save, a kind of part it does not know | **Skips it.** "Unknown bodies are opaque" | `wire.rs` 8, 26, 47-54 |
| In the host's journal, an attachment whose name begins `optional/` | **Accepts it** and does not read it | `crates/door/src/extensions.rs` 24-33 |
| In the `VPUB` body, a section tagged 128 or above | **Skips it** | `publication.rs` 288-292 |
| A newer form of the native save | Refuses by name, saying the version found and the version it knows (reported, not checked) | `crates/record/src/inspect/versions.rs` |

So each form already has exactly one door for a thing an older build may ignore, and every
other new thing makes an older build refuse the whole file. That is the right way round: an
older build that cannot set the text as asked should not pretend to.

**What is saved today about lines, rules or fonts: nothing.** No line, no engine name, no rules
number, no font file's fingerprint. The engine's name and number are `("latin_toolbar", 2)` and
`("stand_in", 1)`, and they live in memory only (`composition.rs` 176-178;
`crates/stand-in/src/lib.rs` 20-22; `flow.rs` 150).

**There is no place today for a thing that is worked out and saved beside the records.** The
guide describes one, the reader's view (V1 to V4): finished answers saved beside the records,
carrying the seal of the records they were made from, never loaded, only compared. Nothing of
it is built. The proof of the result is the same kind of thing and should follow the same four
rules.

**No second build of Record exists** (a worker's search of the branches; the seam sheet says
the same of the seam). Guide step 3 asks for one before editor integration, and the roster
asks for one for anything that decides what is saved (W1).

### 6.2 The new saved things, decision by decision

Two kinds, and the difference is the heart of this section.

- **An authored fact** is something the author chose. It is in a row, it is changed by a
  record, it can be undone, and it is the truth (G4).
- **A worked-out note** is something the program worked out. It is saved beside the records.
  It is never loaded and never trusted. It is only compared (V4).

| Decision | What is saved | Kind | Where in Document and Record | Its form | An older build, on meeting it |
|---|---|---|---|---|---|
| 16 | No lines | | | | |
| 17 | The way of searching | Authored | Already there: the first of a paragraph's nine numbers | 0, 1 or 2 | Opens |
| 17 | The alignment | Authored | Already there: the second of the nine | -1 to 3 | Opens |
| 17 | A breaking style | Authored | A new kind of row (3.3) | A name and sixteen fields, each a whole number or a pair | Refuses the file |
| 17 | Which breaking style a paragraph uses | Authored | One more item at the end of a paragraph, written only when set | An identity | Opens if none is set; else refuses |
| 17 | Which breaking style is the default | Authored | A fourteenth value on the base style, written only when set | An identity | The same |
| 17 | The language | Authored | Already there, on the base style and the project | Text | Opens |
| 17 | A hyphen the author put in | Authored | Already possible: the soft hyphen character in the text | A character | Opens. It does not set it: both engines refuse the character today |
| 18 | **The rules the document is set with** | **Authored** | A new value on the project row | A name and a whole number | Refuses the file |
| 18 | The rules and fonts that made the proof | Worked out | In the proof | See 6.4 | Skips the proof |
| 19 | The proof of the result | Worked out | Beside the records (6.5) | See 6.4 | Skips it |
| 20 | Nothing more. The old rules are in the program, not in the file | | | | |
| 21 | Nothing more. A substitute font is named in the proof | | | | |
| 22 | No kept answer | | | | |

**The rules number is authored. The brief does not say so, and it follows from its own
decision 20.** "A document goes on being set with the rules it was made with, until the author
says to move it." So which rules a document uses is the author's choice. It belongs in a row.
Moving to newer rules is then an ordinary change through the door: it can be previewed by a
trial run, it is one record, and Undo puts the old number back. If the number lived only in a
worked-out note, a damaged or missing note would lose it.

**One rules number for the project, not one for each docket.** A document is then set by one
set of rules, and "which rules" has one answer. Per docket is possible later; it would make an
older build refuse, like any new field.

**"Written only when set" is the code's own habit** (`export.rs` 152-159; `publication.rs`
142-153). A document that uses no breaking style of its own writes nothing new for
decision 17, and a build from before this plan still opens it.

**The rules number cannot be written "only when set".** From the step that adds it, every file
has one. A build from before that step refuses such a file. That needs his ruling on
compatibility (code standard, section 9). I recommend he gives it: the guide says compatibility
is to be reviewed "before the first user release" (section 10, step 3), no user release has
been made, and a file saved before that step is simply opened as "saved before rules were
recorded" (6.7, the last row).

### 6.3 The trouble with fonts

Decision 18 wants, "for each font used, its name and a fingerprint of the font file".

Today no font has a name in a paragraph. A run's family is a number from 0 to 12, a place in a
list inside the host (5.4). If that list is ever put in another order, every saved document
changes its fonts and nothing in the file can show it. And a font file is found by a name
under the Windows folder, so the same document on another machine reads whatever file is
there.

So before a font's fingerprint means anything:

1. **The proof records what was truly used:** for each family number and face the docket
   used, the file's name as found, and the fingerprint of its bytes. This needs no change to
   Document. It turns "the list was reordered" and "the file changed" from silent into told.
2. **Later, and not in this plan:** the project gains a font list, as the seam brief's
   decision 6 proposes and the guide's own word for an asset allows ("a file the project uses,
   such as a picture or a font"). Document has an asset row with a fingerprint and a label
   today (`model.rs` 249-256). Then a run points to a font by identity, and the number from 0
   to 12 goes. That is a Document decision of its own.

The fingerprint is Record's, by Verity's own SHA-256, and the engine takes it as given: ruled
2026-12-10. Record's `fingerprint` takes all the bytes at once (`crates/record/src/digest.rs`
213-222).

### 6.4 The proof of the result (decision 19)

**What goes into it.** For each page of a docket, in order, one fingerprint. It is made from
these whole numbers, for each line that stands on that page, in reading order:

| Number | Why it is in |
|---|---|
| Which paragraph, by its place in the docket | So a line cannot swap paragraphs unseen |
| The byte the line starts at, and the byte it ends at | Where it broke. This is the brief's "where its lines end" |
| How it ended: paragraph end, space, hyphen, last resort, overrun | A hyphen can appear with the same bytes |
| Which frame it stands in | A line can move to the next frame and still break at the same bytes |
| Its baseline, from the frame's top | The same, up and down |
| Where it starts along the line | Centring, indents, and the opening chosen beside a picture |
| How much its glue was stretched or shrunk in all | Spacing can move while the break stays |

And, once for each place left empty on the page, its number.

**Line ends only, or spacing too? Both, and the line's place too.** This is the check the
brief said it had not made. Line ends alone would miss three real changes:

- **A line that moves to another frame or page** and breaks at the same bytes. A change to a
  keep rule, to the distributor's wrapping rule, or to one leading does exactly this.
- **A line whose spacing shifts** and whose break holds. A font file that changes one letter's
  width by a little does this on most lines and moves a break on few.
- **A hyphen that appears** where a line already ended.

**Not each glyph's place.** Given the pieces, the line's width and the total change in its
glue, every glyph's place follows by the arithmetic of `set_line`, and that arithmetic is
under the rules number. Putting every glyph in would make the proof cost as much as the
letters, to prove nothing more. There is one gap this leaves: two glyphs inside a line could
swap widths and cancel. A changed font file would show in the font's own fingerprint. I think
that is enough and say plainly that it is a judgment.

**A fingerprint for each page, not one for the docket.** The brief has one for the docket. One
can say "something moved" and cannot say where. Decision 21 promises the author is told "page
by page", and decision 20 that he is "shown what moves". When a font is missing the old lines
cannot be worked out again, so the saved proof is all there is to say which pages differ. One
fingerprint is 32 bytes; 300 pages are under 10,000 bytes.

**How it is made.** The numbers for a page are written as a list of whole numbers in Record's
own item form, which is fixed and big end first (`wire.rs` 8-12), and that run of bytes goes
through Record's `fingerprint`. The door does it: it is the one part that may use both
placement work and Record (`xtask/src/parts.rs`, the door's row), and it already holds the
landed result. Neither engine is involved.

**The whole note.** One small saved thing for each save:

```
the seal of the last record it was made from
the rules that set it:      name, number
the fonts that set it:      for each, family number, face, file name, fingerprint,
                            and "in place of" if it was a substitute
for each docket:            its identity, and one fingerprint for each of its pages
```

**When it is written.** On save, after the records of that save. Never while typing. Never
into the undo history.

**What it costs on every save.** Reasoned; nothing was timed.

- The numbers already exist in the landed result. Eight whole numbers a line is 72 bytes in
  Record's form. A page of 50 lines is under 4,000 bytes. A book of 300 pages is about a
  million bytes through SHA-256. I do not know the speed of Verity's own SHA-256; nobody has
  timed it for this. A plain one in software does some tens of millions of bytes a second or
  more (general knowledge). That would be a few hundredths of a second for the book.
- The font fingerprints are the dear part: a font file is from a few hundred thousand to
  several million bytes. They are made once when a face is first loaded and kept for the
  session, not on each save.
- **The real cost is not the hashing. It is that the whole docket must be settled at the
  moment of saving.** Today the text is landed whole on each change, so it is. When synthetic
  dockets and background work arrive (guide step 16), a save may come while far pages are still
  being worked. The rule I propose: a docket that is not settled when the save is made gets no
  proof in that save, and the note says so. Opening then has nothing to compare for that
  docket and says nothing. Saving never waits.

### 6.5 Where the note lives in each saved form

| Form | Where | Why there |
|---|---|---|
| The native save | A new kind of part, after the records | An older build skips a kind of part it does not know (`wire.rs` 47-54). It has its own fingerprint like every part. It is not a record, so it is not in the chain of seals and not in Undo |
| The host's journal | An attachment named `optional/` and a fixed word | Today's builds accept and ignore such a name (`extensions.rs` 24-33) |
| The `VPUB` body | A section tagged 128 or above | Skipped by today's reader (`publication.rs` 291) |

**One thing to rule on.** In the host's journal an attachment is inside the sealed block of
that save (reported, not checked). So the note would be inside the journal, though it is not a
record of any change. The brief says "nothing about lines is written into the journal". The
note holds no line, only fingerprints. I think that keeps the brief's meaning, and he should
say so or say otherwise (question 8).

### 6.6 What "keeping every released set of rules" means in code (decision 20)

**What a rules number must cover.** Everything that can move a line when the text, the
settings and the fonts are the same. The brief lists the judging, the searches, the
hyphenation patterns and the measurer's way of making pieces. It leaves out three:

- **the distributor's rules:** the wrapping rule, the least width, the step down past a
  blocked band, the keep rules. A change there moves lines between frames;
- **the published limits** of 4.5;
- **the outside shaping code and its version.**

So it is a number for **how text is set**, not for the breaker alone. I recommend one number
for all of it, named for that, and not one for each part.

**How the code is organised.** Three choices.

- **(a) One body of code with "if the rules are 3 or later" inside it.** Cheap for the first
  change. After five it is a thicket nobody can read, and every old path must still be tested
  through every new one. I do not recommend it.
- **(b) A sealed copy of the code for each rules number.** The breaker at rules 1 is one
  folder. When the judging changes, the folder is copied, the copy is changed and becomes
  rules 2, and folder 1 is never edited again.
- **(c) Rules as data where they can be.** Most changes will not be to the method. They will
  be to numbers: a limit, a table of hyphenation patterns, a default. Those are tables chosen
  by the rules number. No code is copied.

**I recommend (b) and (c) together.** A rules number names a sealed copy of the method and a
set of tables. A new number that changes only tables copies no code.

**How old copies stay runnable and tested without rotting.**

- A sealed copy uses Numbers and nothing else. Numbers is ruled and published, so the copy
  goes on building.
- Each sealed copy keeps its own table of cases, and they run in the Full gate for ever. They
  are lists of whole numbers and take almost no time.
- **The gate refuses any edit to a sealed copy.** The fingerprints of its files are kept in the
  repository and checked. To change it, a person must change the kept fingerprint too, on his
  word. That is a small tool and it is what stops rot.
- Once there is a second rules number, a case saves a document under the first, opens it under
  a build that has both, and checks the proof matches (the brief's section 10, fourth proof).

**What it costs.** By guess; the breaker is not built. Take 1,000 lines of code and 400 of
cases for one copy.

| | If one number in four changes the method | If every number changes the method |
|---|---|---|
| After 5 rules numbers | 2 copies: about 2,800 lines | 5 copies: about 7,000 lines |
| After 20 rules numbers | 5 or 6 copies: about 8,000 lines | 20 copies: about 28,000 lines |

The lines are never read or changed again, so the cost is in size and in gate time, not in
care. It is small beside one importer.

**The cost the brief did not see: the measurer.** A rules number covers "the measurer's way of
turning text into pieces", and that includes the outside shaping code. If a newer version of
that code gives one letter pair a different fit, lines can move. To keep the brief's promise
in full, the program would have to hold every released version of the shaping code at once.
The root `deny.toml` forbids two versions of one crate (line 19), and the size would be many
times the breaker's.

So decision 20 has to be split, and this is his to rule (question 2):

- **For Verity's own code** (the breaker, the measurer's own steps, the distributor's rules):
  every released set is kept, as above. An old document is set as it was.
- **For outside shaping code:** one version is in the program. The version is part of the
  rules number, and it is recorded in the proof. When it changes, the program cannot set old
  text the old way. It sets the text, compares the proof page by page, and tells the author
  exactly which pages moved, if any. For Latin text set with the same font file, I expect that
  to be "none" nearly always, and I cannot prove it.

**The other choice, and what it costs the author.** Keep no old rules: every document is set
with the newest. Then a book that was ready for the press may break differently after an
update. The author is told which pages (the proof still works), but cannot be shown what they
looked like, and must read them again. A layout that must not move would have to be exported
first, as the brief's section 8 says.

### 6.7 Step by step

**On save.**

1. The door asks each docket's landed result whether it is settled.
2. For each settled docket, page by page, it writes the numbers of 6.4 and fingerprints them.
3. It gathers the rules that set the text and the fonts that were used, each font with the
   fingerprint made when it was loaded.
4. Record writes the records of this save, as today.
5. Record then writes the note, carrying the seal of the last record.

The rows hold no line. The note holds no line.

**On opening.** In every case the document is built from the records alone (V4, G4). The text
is then set. The note is read last and only compared.

| What is found | What happens | What the author is told |
|---|---|---|
| The note's seal is the journal's last seal. Same rules, same fonts, every page's fingerprint the same | Nothing | Nothing. This is the proof that nothing moved |
| The same, but a page's fingerprint differs | The text stays as freshly set. The fault is recorded with the docket, the pages, and both fingerprints | "Verity set these pages differently from when the file was saved: pages 12 to 14. Nothing in the document changed. This is a fault in Verity." It must never happen; it is what the proof is for |
| The project's rules number is older than the newest the program holds | The text is set with the older rules. The note is compared as above | Nothing, unless he asks. A command offers to move the document to the newest rules. It sets the text both ways as a trial run, lists the pages that differ, and on his yes writes one record |
| A font the note names is missing, or its fingerprint differs | The text is set with a stated substitute, or with the changed file. The pages are compared. No fault is recorded | "Georgia Bold was not found; Georgia was used. Pages 3, 7 and 8 are set differently." The document is not changed. On the next save the note names the substitute and what it stands in for, so the warning comes back on every opening until the font does |
| The project's rules number is newer than any the program holds | The file was made by a newer Verity. Recommended: it opens for reading, set with the newest rules the program has, and is not compared | "This document was set by a newer Verity (rules 4; this program knows up to 3). It is shown as this program sets it and cannot be edited here." To edit, he must choose to move it to this program's rules, which is a record |
| The note's seal is not the journal's last seal | The note is out of date. It is ignored | Nothing |
| There is no note, or no rules number | The file was saved before these existed, or the note was lost | Once: "This file was saved before Verity recorded how its text was set." It is set with the newest rules and the number is written at the next save |

**A file made by a newer Verity** may also hold rows or fields this program does not know. That
is refused before any of the above, by Record, as today (6.1). The row above is only for the
case where the form is known and the rules are not.

**On undo and redo.**

- The note is not in the history. Undo of a change to the text changes the text; the lines are
  worked out again; the next save makes a new note.
- Undo of "move to the newest rules" puts the old number back, like any change.
- In the host's journal the undo steps are themselves saved as attachments (reported, not
  checked). The note is another attachment beside them and none of them reads it.

**On a crash in the middle of a save.**

- *The native save.* The records are written first and the note after. A crash between leaves
  the records whole and the note missing or one save old. On opening its seal is not the last
  seal, so it is ignored. The other order, a note for records that are not there, cannot be
  mistaken either: its seal matches nothing. Record's own handling of a half-written part is
  unchanged (reported, not checked: `crates/record/src/append_io.rs`).
- *The host's journal.* The note is inside the block of that save. A block is whole or it is
  cut back to the last sealed one by the recovery that exists today (reported, not checked:
  `desktop/src/book/recovery.rs`). The note always belongs to the block it is in.
- In neither case is the author asked a second question. R9 allows one at most, and the note
  adds none.

**On a file edited by another program between save and open.**

- *The other program added records,* as the command-line tool does. The note's seal is no
  longer the last. It is ignored. The text is set fresh. Nothing is told, because nothing is
  wrong.
- *The other program changed bytes inside a part or a block.* Record's fingerprints and seals
  catch it before the note is looked at, as today.
- *The other program wrote a well-formed note with wrong fingerprints.* It reads as the second
  row of the table: a fault in Verity. The message should allow for this: "or another program
  wrote this file's proof". I see no way to tell the two apart, and no harm, since the note
  changes nothing.

### 6.8 What today's files hold that this would change

- **The per-line gap and the per-line height.** Each is stored against a byte of the text
  (`crates/document/src/publication.rs` 88-91, 127-132) and is read only if a line happens to
  start at that byte (`crates/text-seam/src/cursor.rs` 47-56). So a gap is tied to a line
  break that nothing saves. If anything moves that break, the gap silently stops applying. The
  distributor brief's decision 2 says what becomes of the two settings. This plan adds one
  thing: **when a document is moved to newer rules, the trial run must list every gap and
  height that no longer falls at a line's start.** Otherwise the move loses the author's
  setting without a word.
- **The way of searching.** The stored numbers stay. What 1 means changes from the host's
  "balanced" to the ruled meaning (4.4), and what 2 does changes from doubles to whole
  numbers. Both are covered by the first rules number being a new one.
- **The family number in a run.** Unchanged in the file, and made safe by the note (6.3).
- **The hyphenation flag on the base style.** Saved today and ignored by the host. It becomes
  field 6 of the default breaking style. A document that has it on will start to hyphenate
  when hyphenation is built. That is a move he should be told of when it happens.
- **The engine's name and rules number,** which are in memory only, gain a saved home.

---

## 7. The path

Each step leaves the gate green and the program working. Line counts are guesses by reading;
nothing was built. Steps here are T1 to T9. "D-step" means a step of the distributor plan's
section 6.

### 7.1 The two paths side by side

| This plan | What | Needs first | Runs alongside |
|---|---|---|---|
| T1 | The breaker: pieces, judging, first fit | Nothing of the distributor | D-steps 1 and 2 |
| T2 | The breaker: whole paragraph against a list; fallback; measure. The second build is compared | T1 | D-steps 1 to 6 |
| T3 | The stand-in becomes a measurer over the breaker | T2 and **D-step 3** (the paragraph question exists) | D-steps 4 to 6 |
| T4 | The host makes pieces and runs the new breaker beside the old engine | T2 | D-steps 3 to 6 |
| T5 | The host answers through the new breaker; the old engine is deleted | T3, T4 and **D-steps 3 and 6** | **It is D-step 7** |
| T6 | The rules number and the proof are saved | T5 | D-steps 8 and 9 |
| T7 | The breaking style is saved and can be chosen | T5 | D-steps 8 and 9 |
| T8 | The measurer moves into the core; fonts are handed in by fingerprint | T5, and a ruling on outside code | Any |
| T9 | Hyphenation by patterns; a size that fits; a column that ends level | T8 | Any |

**What this changes in the distributor plan.** Its step 7 has the host's engine rewritten to
plan across a list, "about 150 to 200 lines", in the host's doubles. Under this plan that work
is not done. The host's old planner is never taught about lists; it is replaced. Its step 7
also has the stand-in "loop its one-line breaker over the list", about 25 lines; that becomes
T3. Nothing else in that plan moves. Its steps 1 to 6 need nothing from this one.

### 7.2 The steps

**T1. The breaker, first fit.**

- **Built:** a new crate, the breaker. The four kinds of piece. The judging of section 2. The
  first-fit search of 4.1. `set_line`. Its refusals in the ruled form.
- **Where:** `crates/` in the root workspace, using Numbers only. One new row in the parts
  check and one in the guide's parts table. One new cause in Numbers, and perhaps one new
  operation (2.2).
- **How much:** about 450 lines of code and 200 of cases.
- **Proved by:** the examples of 2.6 as cases, each looked at by a person first (X7). Each
  rule of section 2 has a planted fault (X6): the cube made a square; the rounding sent down;
  a class edge moved; the shrink limit ignored. A case at the overflow limit.
- **Could go wrong:** the judging is ruled, built and pinned, and then the numbers are found
  wrong by eye. That is cheap here, since nothing saved and nothing shown depends on it yet.
- **Saved file:** not touched.

**T2. The breaker, whole paragraph.**

- **Built:** the search of 4.3 with its states, the tie rule, the work limit and the three
  fallback names. Leaving a place empty. `measure`. The second build of T1 and T2 by the other
  model family (W1, decision 15), and the comparison of the two.
- **Where:** the same crate.
- **How much:** about 550 lines of code and 250 of cases. The second build is the same again.
- **Proved by:** example C and D give the totals worked by hand. A paragraph across narrowing
  and widening widths where first fit and whole paragraph differ, with each answer naming how
  it was chosen (the brief's section 10). A case that passes the work limit and reports it. A
  case with no set of breaks. A drift case: the same question a thousand times gives the same
  answer (X10). The two builds agree on every case.
- **Could go wrong:** the count of states in a shaped frame is larger than 4.3 reasons. The
  work limit catches it in use; a timing should be taken here, before anything depends on it
  (P5).
- **Saved file:** not touched.

**T3. The stand-in over the breaker.**

- **Built:** the stand-in makes pieces and calls the breaker (5.6). It answers the paragraph
  question truly.
- **Where:** `crates/stand-in`. It may now use the breaker: a change to its row in the parts
  check and the guide.
- **How much:** about 150 lines changed. Today it is 241 lines of code (a worker's count).
- **Proved by:** every seam case, against the stand-in. Its pinned answers that have no hyphen
  must not move at all. Those with a hyphen are looked at by a person and pinned again.
- **Could go wrong:** tests of the door, placement and the window lean on the stand-in (the
  seam sheet). A pinned page in one of them moves. Each is looked at.
- **Saved file:** not touched.

**T4. The two engines side by side in the host.**

- **Built:** the host turns its `Unit`s into pieces (1.3) and runs the new breaker. Nothing
  the author sees changes: the old engine still answers. A test sets a fixed set of paragraphs
  at a fixed set of widths, in each of the three ways, through both, and writes down every
  line that differs and why.
- **Where:** `desktop/src/font/`. The host may use the breaker as it uses Numbers today.
- **How much:** about 250 lines, most of it the comparison.
- **Proved by:** the written list of differences. I expect these, and no others:
  - a line that fit by the one page unit kept for the caret (1.4);
  - a line whose score tied or nearly tied in doubles (the old scores are doubles, cut off at
    several places with no name);
  - a paragraph past 300 break points, which the old engine set first fit without saying;
  - "balanced" paragraphs, if value 1 is given the meaning of 4.4;
  - where letters gave before spaces (2.4).
- **Could go wrong:** a difference outside that list. Then the pieces or the judging are not
  what section 2.5 says of the host, and this plan is wrong somewhere. Better found here than
  after the switch. The host's tests run only in the Deep gate (guide section 9).
- **Saved file:** not touched.

**T5. The switch.**

- **Built:** the host's engine answers the paragraph question through the new breaker. The old
  `choose`, `paragraph_breaks`, `best_line`, `extend_paths` and `planned_break` are deleted
  (`composition.rs` 83-167; all of `breaks.rs`). The engine's name and number change from
  `latin_toolbar` 2 to the first number of the new rules.
- **Where:** the host.
- **How much:** about 200 lines removed and 100 changed.
- **Proved by:** the list of T4, which he has accepted. The distributor plan's proof of
  "better lines where widths differ", which this step now passes with whole numbers.
- **Could go wrong:** his own pages look different. That is the point of T4's list: he sees it
  first.
- **Saved file:** not touched. But see the next step: no rules number is saved before this.

**Where the Latin trial goes.** It is **kept beside the new one for comparison** through T4,
**replaced** at T5, and its breaking code **deleted** in that same step, not left as a second
way in. Its shaping code (`font.rs` 44-60, 191-211; `raster.rs` 4-21, 47-108) is not rewritten.
It becomes the measurer's first half, where it stands, and is **moved** at T8.

**T6. The rules number and the proof.**

- **Built:** the rules number on the project row. The note of 6.4, written on save and
  compared on opening, in the native save and in the host's journal. The messages of 6.7.
- **Where:** Document (one value), Record (one value; a new kind of part), the door (making and
  comparing the note), the host (showing the messages).
- **How much:** about 400 lines over four crates. Record's change is made in both builds (W1).
- **Proved by:** save and open gives the same fingerprints, for every case of the suite. A
  changed font file is told. A note with a stale seal is ignored. A crash between the records
  and the note opens clean. A file from before this step opens and says so once. An older
  build's refusal of a newer file is by name. The roster's save-safety watch reads this step.
- **Could go wrong:** the note cries fault when nothing is wrong, because something not under
  the rules number moved a line: a kept answer handed back stale, or the per-line gap. That
  would be a true finding, but the author sees it as an alarm. So the comparison should run
  for some time in his own use, reporting to a log only, before it speaks to an author.
- **Saved file: touched.** The first step that does.

**T7. The breaking style, saved.**

- **Built:** the row of 3.3, the two links, the three starting tables, and a way to choose one
  in the window.
- **Where:** Document, Record (both builds), the door, the measurer, the host.
- **How much:** about 500 lines.
- **Proved by:** a paragraph set with each of the three tables gives three different sets of
  breaks from one text. A document with no breaking style of its own writes the same bytes as
  before. A style past a limit is refused by name.
- **Could go wrong:** the limits of 3.1 are published and then found too tight.
- **Saved file: touched.**

**T8. The measurer in the core.**

- **Built:** the measurer as its own crate, with fonts handed in as bytes and fingerprints. The
  host keeps drawing.
- **Needs:** a ruling on each outside crate (H14), with its licence read, and a ruling on
  whether the core may hold outside shaping code at all.
- **Saved file:** not touched. It can wait a long time. Nothing before it needs it.

**T9. What the brief must serve.** Hyphenation by patterns needs the patterns, which are data
from outside with licences of their own, and a ruling. A size that fits a frame (decision 23)
is `measure` with a search in placement work. A column that ends level (decision 24) is the
distributor's. Each can wait.

### 7.3 What he must rule before T1, and what can wait

**Before T1.**

- Decision 1 (pieces), with the tab as a fourth kind.
- Decision 2 (whole numbers), with "a step is whatever the measurer says" (1.2).
- Decision 3 (the strain), with the badness and cost of 2.2 and 2.3.
- Decision 12 and 13 (two crates; the breaker sees no letter), with "Numbers only".
- Decision 15 (the breaker is built twice).
- The cause for the cost's rounding, and whether Numbers gains the operation (question 6).
- The words of "How to read this plan", into guide section 2.

**Before T2.** Decisions 5, 8 and 9. The tie rule. What value 1 means (question 7).

**Before T3.** Decision 14, and that the stand-in's hyphen rule may change.

**Before T5.** The list of differences from T4.

**Before T6.** Decisions 16, 18, 19, 20 and 21, with the changes of section 6. The ruling on
compatibility. Where the note lives in the host's journal (question 8).

**Before T7.** Decisions 4, 6, 7 and 17, and the starting tables, by eye.

**Can wait:** decisions 10 and 11 (they are the measurer's and the seam's), 22, 23 and 24; the
outside code; hyphenation patterns.

**Not his alone:** the brief still owes its second opinion (W4). The roster's planner then
fixes the public interface and the task list (W2). This plan is a path and not that task list.

---

## 8. What I would change in the brief

I have not edited the brief. These are the changes I would make.

**Where it is wrong**

1. **Section 0, "spaces that stretch and shrink".** Only the whole-paragraph way shrinks, and
   only in justified text (`composition.rs` 32). First fit and "balanced" never shrink. In
   justified text they stretch afterwards, by any amount (`composition.rs` 261-265).
2. **Section 4, "a strain of one has its spaces stretched to their limit".** The host has no
   limit on stretching. A strain of one is a mark on the scale, where the class changes
   (`breaks.rs` 71) and nothing stops.
3. **Section 5, "the least, usual and greatest width of a space".** The same. If the greatest
   is to be a true limit, that is a new behaviour and needs field 15 of 3.1.
4. **Section 6, "a very long paragraph".** The limit of 300 counts every space
   (`composition.rs` 79-81). About 300 words meets it. Many ordinary paragraphs do.
5. **Section 6, "balanced ... so that the lines come out near one length. For headings".** The
   host's "balanced" lets the last line be a quarter empty and does not even the lines
   (`breaks.rs` 38-46). See 4.4.
6. **Section 6 lists four searches; decision 6 says "as today".** Today there are three stored
   values and no best fit (`crates/document/src/publication.rs` 135-137).
7. **Section 7, the parts table.** The breaker should use Numbers only. The measurer uses the
   breaker. The stand-in uses the breaker. The guide's row for the text engine also lists
   shape work, which neither needs.
8. **Section 8, "for each paragraph ... its language".** A paragraph has no language. The base
   style and the project do (`crates/document/src/model.rs` 71, 110). And "for each font used,
   its name": a run stores a number from 0 to 12, not a name (5.4).
9. **Section 3, "neither needs a new kind of piece".** A tab does. Its width depends on where
   it falls on the line, which no box or glue can say.
10. **Section 10, "the same lines as today in a plain frame".** This cannot hold line for
    line. T4 lists the kinds of difference to expect. The proof should read "the same for first
    fit; for the other two, every difference listed and accepted".
11. **Section 8, "written with the docket when it is saved".** There are three saved forms and
    the host writes the second (6.1). The brief should name which.

**Where it is unclear**

12. **Decision 2, "whole units".** The host works in steps of 1/10,240 of its own page unit
    (`desktop/src/display.rs` 30), because its type is 16 or 21 of those page units and whole
    ones are far too coarse. The brief should say the breaker counts steps and does not know
    their size.
13. **Section 4, "a line's cost rises steeply".** Give the formula: 2.2 and 2.3.
14. **Section 4, the charges.** Say that a tight line beside a loose one is judged by four
    classes with stated edges, and that hyphens in a row have a hard limit as well as a
    charge.
15. **Section 5, the style.** It lacks the line charge, the ragged give, the lone last word,
    the loosest strain allowed, and the three treatments of a last line. It has "the cost of a
    place left empty" and no rule for when a place may be left empty (2.6, example F).
16. **Section 8, "what a rules number covers".** Add the distributor's rules, the published
    limits and the version of the outside shaping code (6.6). Say it is one number for how
    text is set.
17. **Section 8, the table on opening, second row.** "Same rules and fonts, a different
    fingerprint" is called a fault in Verity. It is also what a change outside the rules
    number looks like. That is why the number must be drawn wide.

**Where a decision is missing**

18. **The tie rule** (2.3).
19. **How the shortfall is shared between spaces and letters** (2.4).
20. **That the rules number is authored and the proof is not** (6.2).
21. **Where a worked-out note lives,** and that it follows the reader's view's rules V1 to V4
    (6.1, 6.5).
22. **What decision 20 means for outside code** (6.6).
23. **What happens to a save made while a docket is not settled** (6.4).
24. **What the limit on searching counts.** Work, not break points, and never time (4.3).
25. **What stored value 1 means** once the host's engine is gone (4.4).
26. **That the per-line gap and height can go dead when rules move** (6.8).

**On the three gaps the brief admits.**

- *It did not set its judging beside the host's code.* Done: 2.5.
- *It did not check whether a fingerprint of line ends is enough.* It is not: 6.4.
- *Nothing was measured.* Still true. Section "What this plan could not determine" says what
  should be timed and when.

**One report in the distributor plan that I can now confirm.** It says a worker reported, and
nobody checked, that the host shapes the text once to break it and again to draw it, and pairs
the two one for one. It does: `draw` shapes the line's bytes again (`font.rs` 218-220) and
pairs each unit with a pair of stops (`raster.rs` 119). It works today because shaped runs are
kept by their text (`font.rs` 45-46) and no line has a stop without a unit. A hyphen adds such
a stop. So the brief's decision 11, that the answer carries what is needed to draw, has to be
ruled before the host hyphenates anything.

---

## Questions for the owner

In order of weight. Each has my recommendation.

1. **May the breaker be a crate that uses Numbers and nothing else,** with the parts table
   changed to say so? Recommended: yes.
2. **Decision 20: are old rules kept for Verity's own code only,** with outside shaping code
   held to "never moved unsaid" and not to "never moved"? Recommended: yes. The other choices
   are to keep every old version of the shaping code, or to write Verity's own shaping for
   Latin and keep that.
3. **Does the proof cover where a line stands and how its spaces gave, page by page,** and not
   only where lines end, once for a docket? Recommended: yes.
4. **Is the rules number the author's, stored in the project, changed by a record and undone
   like any change?** Recommended: yes, one number for the project.
5. **May the step that adds the rules number make older builds refuse newer files?**
   Recommended: yes, now, before any user release. A file from before that step opens and says
   so once.
6. **The one rounding in the judging: what is its cause called, and does Numbers gain the
   operation?** Recommended: `line_cost`, and yes.
7. **What does the stored value 1 ("balanced") mean from the first rules number on?**
   Recommended: whole paragraph with the paragraph's ragged numbers. A heading is evened by
   the headline style. Best fit is not built.
8. **May the note sit inside the host's journal as an optional attachment,** though the brief
   says nothing about lines goes in the journal? Recommended: yes. It holds no line.
9. **How is spare room shared between spaces and letters?** Recommended: in proportion, for the
   first build. The host's way, spaces first and letters only past a point, can be one more
   field later.
10. **A file from a newer Verity whose rules this program lacks: open for reading, or refuse?**
    Recommended: open for reading, and say why it cannot be edited.
11. **May the stand-in's hyphen rule change** when it is put on the breaker? Recommended: yes.
12. **Is the measurer to stay in the host for now,** so that no outside code needs ruling into
    the core before T8? Recommended: yes.
13. **Who sets the starting tables of 3.2 by eye, and on what pages?** They should not be
    released under a rules number before he has looked.

## What this plan could not determine

- **Any speed.** Nothing was built, run or timed. The counts of 4.3 and the costs of 6.4 are
  reasoning. Three things should be timed when they exist: the whole-paragraph search in a
  shaped frame (at T2); Verity's own SHA-256 over a million bytes and over a font file (at T6);
  the comparison on opening a long document (at T6).
- **How often the new breaker's lines differ from the host's.** T4 exists to find out.
- **Whether the starting values of 3.2 look right.** Nobody has seen a page set with them.
- **The licence of any outside crate.** The repository records none for the host's crates, and
  I did not use the web.
- **Where hyphenation patterns would come from,** and under what licence.
- **Whether the host lands the whole docket before every save.** I believe so from the
  distributor plan's reading of the landing code. I did not trace the host's save path.
- **The host's journal and its recovery.** A worker read `publication_session.rs`, `saving.rs`
  and `recovery.rs`. I read the door's list of attachment names and Record's part kinds, and
  took the rest as reported. Each such line above says so.
- **Whether a second build of Record will exist** when T6 needs it.
- **Whether the count of states in a shaped frame stays small** in real paragraphs (4.3).
- **Line counts** in section 7 are guesses by reading.
- **`typos`** was run on this file; no other check was.
