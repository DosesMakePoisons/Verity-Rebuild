# The text engine: the brief

**Draft 6, 2026-12-19, written by the lead on the owner's word. Proposed; not ruled, except the
two things marked "the owner, 2026-12-19".** It has had no second opinion (W4) and no blind
read. Nothing is built from it before he rules.

The owner asked for this brief on 2026-12-19: "yes, write the text engine brief and where it
should go and how it gets stored and considered and all that on saves and reopens." Draft 2
takes in five things from primary sources read the same day; section 15 lists them and section
16 gives the sources. His word for it: "yes, work those five into the text engine brief".
Draft 3 corrects the brief against the sources the owner then supplied in one file. Draft 4
takes in the twenty-six changes asked for by the plan,
`docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md`, which has the file and line for what the code does
today. His word for it: "yes, fold the plan's corrections into the text engine brief".
Draft 5 corrects the brief against the two originals the owner then supplied: the paper TeX's
breaker came from, and the thesis on widening letters. Draft 6 fixes the contradictions that two
reviews found, with `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`. His word for it: "lets do a
blind review and a knowing reviewer to both look to consolidate the plan and then compare and
consolidate that". Section 15 says what changed in each draft.

It is the companion to `DISTRIBUTOR_BRIEF.md` (draft 4). That brief says who lands a line and
how a line's width is found. This one says how a paragraph is broken into lines of those
widths, where the code for that lives, and what a saved file holds about it.

Rules are cited by their guide names. "The plan" is `docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md`.
"The distributor plan" is `docs/plans/DISTRIBUTOR_PLAN_2026-12-19.md`. "The seam sheet" is
`TEXT_SEAM_RULING_SHEET.md`.
Where this brief says what the code does today, the source is named beside it. Nothing was run
for this brief.

## 0. Why this brief exists

The guide lists a text engine part: "the sealed part that turns text and frame shapes into
lines" (section 2). It was to be Typst. No crate for it exists, and its two open rulings, 6 and
8 in section 24, were never ruled.

- **Typst is retired.** The owner, 2026-12-19: "Typst is being retired for our own code. we are
  working it out of the program."
- **The only real line breaker is in the Windows host.** It has three ways of breaking and
  limits typed in as bare numbers. Only its whole-paragraph way lets spaces shrink, and only in
  justified text. None of the three has a limit on how far a space may stretch. It calls
  itself a Latin trial:
  left to right only, the basic Latin letters, a paragraph of at most 4,096 bytes
  (`desktop/src/font/composition.rs`).
- **The core has only the stand-in,** which is simple on purpose.
- **Nothing saved says which rules set a page.** An engine's name and rules number live only in
  memory (the distributor plan, section 7, item 17).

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
| 1 | What is a paragraph to the breaker? | A list of four kinds of piece: boxes, glue, break points and tabs (section 3) | Words and spaces | Whether languages without spaces, and anything set in a line, can ever be handled |
| 2 | What numbers does it work in? | Whole steps and exact ratios throughout. The breaker counts steps and does not know their size; the measurer says. Every rounding named (N3) | Strict doubles, as the guide's parts table has it for the text engine | Whether the same paragraph breaks the same on every machine; the parts table |
| 3 | How is a line judged? | By its strain: the shortfall over the give, as an exact ratio (section 4) | By a count of words or of spaces | Every line break |
| 4 | Is what makes a paragraph good one table of named numbers? | Yes: a breaking style (section 5) | Numbers inside the code, as today | Whether a newspaper, a magazine and a headline can differ by settings alone |
| 5 | Is the way of searching apart from the judging? | Yes. First fit and whole paragraph are searches under one way of judging. Best fit is not built at first | Each way of breaking has its own idea of good | Whether changing how hard it looks changes what good means |
| 6 | Who chooses the way of searching? | The author, for each paragraph, as today | The program | A value already saved in every paragraph: 0, 1 or 2 |
| 31 | What does the stored value 1, "balanced", mean from the first rules number on? | Whole paragraph, with the paragraph's own numbers for ragged text. A heading is evened by the headline style | A search of its own | Every paragraph saved with that value |
| 35 | How is spare room shared between spaces and letters? | In proportion to the give each has. The author of TeX proposed this, and the thesis calls it desirable | Letters first and nearly free, as the thesis built it and called a guess; or spaces first, as the host does | Justified text. Decision 7 of draft 4 said letters first, against this row |
| 36 | What does the limit on searching count? | Work done, by a published number. Never break points and never time | Break points, as today | Which paragraphs fall back. Today's limit of 300 counts every space, so a paragraph of about 300 words meets it |
| 7 | What may give, beside spaces? | Hyphens, and a little give in the letters, counted as a pool of its own with its own limit: two parts in a hundred either way unless the author raises it. How that give is drawn, by widening the letters or by spacing them, is a choice that moves no break | Spaces only | Narrow and odd-shaped lines. The thesis found it helps little in the narrowest columns |
| 8 | May the breaker leave a place empty? | Yes, at a cost, when setting it would be worse than the gap | No: every place offered is filled | Slivers beside a picture or in an odd-shaped frame |
| 9 | When the search gives up | It keeps one candidate alive (decision 30), sets the lines from it and says so, with a fixed name for why. The limit on searching is a named, published limit; what it counts is decision 36 | It gives up silently, as today | Whether an author can tell that a paragraph was not set as asked |
| 10 | Which scripts first? | Latin, left to right, as the trial has it. Anything else is refused with a fixed name | Wait until more are built | What can be set on day one |
| 25 | In what order is a line's give spent? | By a numbered list in the breaking style that says which kinds of give may be used, and each one's limit: what may be squeezed, then what may be stretched. Within what is allowed, the room is shared in proportion, as decision 35 says | One sum of all the give, with no order | Whether a rule for fitting a line can be read and checked |
| 26 | When are characters that hang past the edge counted? | A setting of three: not at all; after the breaks are chosen, which moves no break; or while they are chosen, which can. To start: while they are chosen | One fixed way | Whether hanging can change where a line breaks. The middle setting exists so an old document keeps its breaks |
| 41 | Is a line possible? | Judged on the strain itself, compared exactly: from minus one up to the paragraph's tolerance | Judged through the badness, as TeX's code does | Which lines are allowed at all |
| 42 | Does the charge for breaking at a place go inside the square or outside it? | Outside, as TeX's code has it | Inside, as the paper has it | How dear a hyphen is on a loose line |
| 43 | Is ragged text judged in its own way? | Yes, by numbers of its own in the breaking style | By the same sums, using space that stretches backwards, as the paper does | Ragged and centred text |
| 44 | May the author ask for a line more or a line fewer? | Yes: a setting on the paragraph | No | A lone last line; a column that must end level; a heading that must fit |
| 45 | Are hyphens tried at once, or only when a first try without them fails? | Only when a first try fails, and the first try's tolerance is a setting of quality | Always at once | How often a paragraph is hyphenated |
| 28 | How is the last line of a paragraph judged? | By a stated rule of its own: a short last line is not charged as a loose one | Like any other line | Every paragraph's last line. TeX gets this from space that stretches without limit, which Verity will not have |
| 29 | When two sets of breaks cost the same, which wins? | A written rule, the same on every machine | Whichever the search meets first | Whether two machines can ever differ |
| 30 | Is there always an answer? | Yes. On the last try the search keeps one candidate however bad, and the answer says the line overran | The paragraph is refused | Whether a paragraph can fail to set |
| 11 | Does the answer carry what is needed to draw? | Yes: each line's glyphs and their places, shaped once | No: each part that draws shapes the text again | Whether the page, a selection and an export can disagree |

**Where it lives**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 12 | One part or two? | Two crates. The breaker: whole numbers, no outside code, in the core, and it uses Numbers and nothing else. The measurer: reads fonts, uses the breaker, and may use outside code for shaping | One crate |
| 40 | Where is the measurer at first? | It stays in the Windows host, so no outside code needs ruling into the core yet | Moved into the core now | When the ruling on outside shaping code is needed | Which lints and which rules on outside code apply to each |
| 13 | Does the breaker ever see a letter or a font? | No. It sees boxes, glue and break points only | Yes | Whether the breaker can be proved without fonts |
| 14 | Is the stand-in kept? | Yes, as the test engine. One set of cases runs against it and against the real engine (S8) | Dropped once the real engine exists | What the tests of the door, placement and the window lean on |
| 15 | Is the engine built twice (W1)? | The breaker, yes: it decides every line. The measurer, no | Neither | Cost |

**What is saved, and what happens on opening**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 16 | Are the lines saved? | No. They are worked out again on opening | Yes, as records | What a file holds (open ruling 6, first half) |
| 17 | Are the author's settings saved? | Yes: the way of searching, the alignment, the breaking style, and any hyphen the author put in. The language is on the base style and the project, as today, not on the paragraph | Some only | The file |
| 18 | Does the file record which rules set it? | Yes: one rules number for how text is set, and for each font used, a fingerprint of the font file | No | Whether a shift can be known |
| 32 | Whose is the rules number? | The author's. It is stored in the project, changed by a record, and undone like any change. One number for the project | A note the program keeps | Whether moving a document to newer rules is an edit that can be undone |
| 37 | May the step that adds the rules number make older builds refuse newer files? | Yes, now, before any release to users. A file from before that step opens and says so once | No: older builds must open them | Every file saved after that step |
| 19 | Does the file hold a proof of the result? | Yes: one fingerprint for each page of a docket, made from where each line breaks, how it ended, which frame it stands in, where it stands, and how much its spaces gave. No line is saved | One fingerprint for a docket, from line ends only | Whether "nothing moved" can be proved on opening, and which pages moved |
| 33 | Where does the proof live? | Beside the records, never among them: a part of its own in the native save, and an optional attachment in the host's journal, which today's builds accept and ignore | Among the records | Whether an older build can open the file; whether Undo touches it |
| 34 | What of a save made while a docket is not settled? | No proof is written for that docket, and the file says so | The last proof is kept | Whether a proof can ever be stale |
| 20 | When a file was set with older rules | The program keeps every released set of Verity's own rules. A document goes on being set with the rules it was made with, until the author says to move it. Outside shaping code is held to a lesser promise: nothing moves without the author being told, page by page | Set it with the newest rules and report what moved; or keep every old version of the outside code too | Whether an old document can come back as it was; how much old code is kept |
| 39 | A file from a newer Verity, whose rules this program lacks | It opens for reading, and says why it cannot be edited | It is refused | Sharing a file with someone on an older version |
| 21 | When a font is missing or has changed | The text is set with a stated substitute and the author is told, page by page. Never silently | Refuse to open | Opening a document on another machine |
| 22 | Is the kept work of the breaker saved? | No. Kept answers are rebuilt | Yes | The file |
| 27 | After an edit, what is broken again? | Only the paragraph that changed, and any paragraph whose line widths changed. A kept answer is found by what made it: the pieces, the widths, the breaking style and the rules number | Everything, every time | Speed while typing; whether a kept answer can ever be stale |

**Presets and the settings page**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 46 | Is every rule for setting a text box a setting, with none fixed in the code? | Yes. The code holds the method; every number and every choice in section 5 is a field with a published range | Some rules stay in the code | Whether a new house style needs a programmer |
| 47 | What is a preset? | A named set of those fields. The program ships some; an author can make, change, copy and share his own | Only the shipped ones | The settings page |
| 48 | When a preset is used, what does the document hold? | A copy of its numbers, and the name it came from. A later change to the preset does not reach into old documents unless the author says so | A pointer to the preset | Whether a document opens the same on another machine or after a preset is changed |
| 49 | Where is a preset chosen? | To start, in two layers: the project, and a paragraph. Each field is either set there or taken from the project. A named style, a docket or a frame waits on a Document decision of its own, since Document allows only the base style today | On the paragraph only | How much an author must set by hand |
| 50 | Do the distributor's choices sit in the same preset? | Yes: which opening beside a picture, the least width, and how far a blocked line moves. Hold and grow stay on the docket, as the published words they are. Spill and filling a column wait, since both pull against "by the leading alone" | Two presets, one for breaking and one for fitting | Whether "the rules for this text box" is one thing to the author |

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

**A tab is a fourth kind.** Its width depends on where it falls on the line, which no box and
no glue can say.

**Steps.** Every number the breaker sees is a whole count of steps. The breaker does not know
how big a step is. At the guide's scale a step is one unit. In the host today it is 1/10,240 of
a page unit, since whole page units are far too coarse for type. This keeps the breaker clear
of the unsettled matter of the host's scale.

## 4. Judging a line (decisions 2, 3, 7, 8, 25 and 26)

For a line that must be `W` wide:

- its **usual width** is the sum of its boxes and the usual width of its glue;
- its **shortfall** is `W` less the usual width;
- its **give** is the sum of its glue's stretch if the shortfall is above zero, or of its glue's
  shrink if below;
- its **strain** is the shortfall over the give.

A strain of nought is a perfect line. A strain of one is a mark on the scale: the spaces are
stretched by the whole of their stated give. It is not a stop. The host today has no limit on
stretching, and if the greatest width of a space is to be a true limit, that is new behaviour
and the breaking style must say so. A strain below minus one cannot be set and overruns.

**An example.** A line 200 wide holds five words that come to 150, and four spaces of 10 that
may each stretch 5 or shrink 3. Usual width 190. Shortfall 10. Give 20. Strain one half.

A line with one space must take the whole shortfall in that one space. That is why narrow lines
set badly, and why decision 7 allows other things to give.

**Judging the paragraph.** A line's cost rises steeply with its strain, so one very loose line
costs more than three slightly loose ones. To the lines' costs are added a charge for a hyphen,
for hyphens on lines that follow each other, for a tight line beside a loose one, and for a
place left empty (decision 8). The best set of breaks has the lowest total.

**Irregular lines.** `W` is the width of that line, read from the distributor's list. The
judging of a line does not change. The search does, and draft 4 was wrong to say nothing else
changes. The paper says that with lines of different widths a candidate break must be kept
apart for each line number it could fall on, or the best set of breaks can be missed (source
10, lines 1878 to 1885). TeX's first version kept one candidate for each place and missed
settings that were possible; it was written again for that reason (lines 3101 to 3111). So a
candidate is known by its place in the text, its line number and its class of tightness.

Once the list of widths has reached its last entry and that width repeats, all later line
numbers count as one (lines 2191 to 2200). That is the distributor's "the last width repeats",
and it is why a plain frame costs no more than today.

The cost is real. The paper says the number of candidates can "substantially exceed" the words
in a line, that the tolerance should then be set low, and that set too low nothing fits the
shape at all. It gives no sum for the cost. Its text set in a circle needed a tolerance of two.

The paper's own examples are text in a circle, in a triangle, and a magazine page set round a
photograph. Two things in this brief are not in the paper and have no precedent in it: setting
part of a paragraph and stopping when the room ends, and leaving a place empty (decision 8).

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

**Where the paper differs from TeX's code** (source 10). The paper judges whether a line is
possible on the strain itself: from minus one up to a tolerance. It gives a line with no give
no badness at all; such a line is simply not possible. It puts the charge for a break inside
the square. Its classes of tightness are edges on the strain, at one half and at one; TeX's 12
and 99 are those edges as whole numbers. This brief takes the paper's test of what is possible
(decision 41) and TeX's place for the charge (decision 42), and the owner should rule on both.

**Running sums.** The paper keeps the width, the stretch and the shrink as sums from the start
of the paragraph, and finds a line's totals by taking one sum from another. This brief does the
same. A tab breaks that: its width depends on where it lands, so a line with a tab cannot be
summed by taking away. The planner must say how a tab is handled.

**Where a line may break.** At a break point, or at glue that directly follows a box. Glue and
break points at the start of a line are dropped (lines 331 to 349).

This brief recommends starting from those steps. Three things in them must be changed or added:

- **The running total has no guard in TeX.** Each line's cost is guarded; the sum is not. Verity
  must guard it, and the planner must show every step stays inside the limits of Numbers.
- **TeX's last line is free only by a trick** (decision 28). It ends every paragraph with space
  that stretches without limit, so any last line counts as perfect. Verity has no such space
  and must state the rule for a last line.
- **Ties** (decision 29). TeX has two rules in two places: among candidates at one point a later
  one wins, and at the very end the first one wins. Verity must write one rule.

One of TeX's habits is not recommended: it keeps its sums as differences between neighbours,
which its author did for a 32-bit machine.

**The choice of formula is the owner's.** One choice is TeX's whole-number steps, above. The
other is the paper's definition: one hundred times the exact cube of the strain, an exact ratio,
rounded once. The plan, section 2, gives that form exactly and recommends it. It is the better
choice only if every step can be shown to stay inside the limits of Numbers.

**Hyphens only on a second try** (decision 45). Draft 4 called this a saving of time. The paper
says otherwise: the first try's tolerance is a limit of quality, and hyphenating made no
difference to the time worth counting. On one book of 5,526 paragraphs only one in twenty
needed the second try, and 2.6 in a hundred lines ended in a hyphen (lines 2388 to 2452).

**The charge for a tight line beside a loose one** is about the contrast between neighbours. It
is not what keeps a paragraph even, as draft 4 said, and the paper's authors doubt its worth
(lines 2023 to 2026). It stays as a number in the breaking style, which may be nought.

**Ragged and centred text** (decision 43). The paper builds both from the same pieces by using
space that stretches backwards, and then says ragged text really wants a way of judging a line
of its own (lines 656 to 668 and 1280 to 1293). This brief gives it numbers of its own and
does not ask the breaker to take stretch below nought.

**A line more or a line fewer** (decision 44). The paper lets a paragraph be asked for one
line more or fewer than the best, and uses it to cure a lone last line and to make columns end
level (lines 2027 to 2048). It serves decisions 23 and 24. While it is in use, line numbers
cannot be counted as one.

**There is always an answer** (decision 30). On its last try TeX keeps one candidate alive
however bad it is, and the line overruns. Its author warns in the source to think three times
before changing that. It supports decision 8 of the distributor brief: an overrun line is set
and reported, and never refused.

**Give in the letters** (decisions 7 and 35). A second engine, pdfTeX, lets the letters
themselves widen or narrow a little. Its author's thesis (source 11) keeps that give in running
totals of its own, apart from the spaces', with its own limit. As built, the letters' give is
spent first and costs nothing in the judging; the thesis calls that a guess. The author of TeX
proposed sharing in proportion instead, and the thesis calls that desirable (lines 4194 to
4219). This brief takes the pool and its limit from the thesis and the sharing from that
proposal. Draft 4 said both at once, in decisions 7 and 35, and they disagreed. Its usual limit
is two parts in a hundred
either way (section 16, sources 4 and 5). The thesis reached that figure by showing samples to
readers: most did not notice widening even when told of it, and eight in a hundred looked bad
(source 11, lines 3993 to 4041). It reports no counts of hyphens or loose lines. The amount is
in thousandths of a font's average letter width, so one letter may change more than another.
The thesis used steps of five and ten thousandths; one is the least. Its manual says
that more than two in a hundred "should be justified by a typographically trained eye", that the
limits may not change inside one paragraph, and that widening is weighed while the paragraph is
broken, so it changes where lines break. This brief takes the same shape: a third pool, counted
apart, in whole thousandths, with its limit in the breaking style.

**Widening or spacing is a choice of drawing.** The thesis lets the same give be drawn two
ways: by widening each letter, or by leaving the letter as it is and adding the room beside it.
The breaks are the same either way (source 11, lines 2992 to 3020). The author of TeX preferred
the second. Draft 3 said spacing between letters is never a way to fit a line; that came from a
manual's remark about spacing used as a style, and was too strong.

**What it does not do.** In the narrowest columns the thesis found it often changes nothing,
and giving each letter its own factor gained little and made lines differ in darkness. This
brief leaves letter-by-letter factors out.

**Punctuation that hangs** (decision 26). The same engine adds a hanging mark's overhang to the
line's width while it is choosing breaks, and only afterwards pushes the mark out. Judged that
way, a hanging comma can let one more word onto a line. Each character has a left and a right
amount, in thousandths of its own width. Letters such as A, T, V and W hang a little as well as
the marks, and an amount may be below nought. The thesis found its amounts by trial: the full
stop, the comma and the hyphen at 700, the letters at 50, and never the whole width, since the
line then looks long (source 11, lines 1367 to 1446).

**Three settings for hanging** (decision 26). Not at all. After the breaks are chosen, which
moves no break and loosens the spaces a little. Or while they are chosen, which can move a
break and change the number of lines. The thesis keeps the middle one so that an old document
keeps its breaks.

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
- how the last line of a paragraph is treated: set short, set full, or kept from ending in one
  lone word;
- the charge for each line, and the loosest strain a line may have;
- how much a ragged line may give;
- when a place may be left empty, and not only what that costs;
- the order in which give is spent, as a numbered list, each step with its limit;
- how far the letters themselves may widen or narrow, and in what steps;
- which characters may hang past the edge, by how much on each side, and which of the three
  settings of decision 26 is used;
- whether the letters' give is drawn by widening them or by spacing them;
- the tolerance for a first try without hyphens, and for the try with them;
- whether the paragraph is asked for a line more or fewer.

A newspaper, a magazine and a headline are three such tables. An author picks one, or changes a
number. No number about spacing is typed into the code.

**What exists today.** A paragraph already saves its way of searching as one of three values,
and its alignment (`crates/document/src/publication.rs`, `valid_paragraph`;
`crates/document/src/story.rs`, `Composition`). The host's engine holds its space limits as
bare numbers. The catalogue of 2026-12-19 lists them among the numbers with no stated reason.

## 5a. Presets and the settings page (decisions 46 to 50)

The owner, 2026-12-19: "How could we make flexible settings so we could use any set of rules
for the text boxes? Greedy, knuth plass, NYT/LAT, social media, magazine, so on. we can make it
a user setting page and program in presets".

**The rule that makes it possible.** The code holds the method: the pieces, the way of judging
and the searches. Everything else is a field. If a house style can be written as a set of
fields, no programmer is needed to add it.

**The fields, as a settings page would group them.**

| Group | Fields |
|---|---|
| How breaks are found | First fit or whole paragraph. The tolerance for a first try, and for a try with hyphens. A line more or fewer |
| Spaces | Least, usual and greatest width. Whether the greatest is a true stop |
| Letters | How much they may give each way. Whether that is drawn by widening or by spacing |
| Hyphens | Allowed or not. Fewest letters before and after. Most in a row. Their cost. The language, shown from the base style and the project (decision 17) |
| Hanging | Off, after breaking, or while breaking. The amount for each character and side |
| The last line | Set short, set full, or no lone last word |
| Ragged text | How much a line may give. How even the right edge should be |
| Evenness | The charge for each line. The charge for a tight line beside a loose one |
| Beside a picture | Which opening takes the text. The least width. No line left alone |
| When a line is blocked | Move down by one leading, or by one unit |
| When text does not fit | Not in the preset: hold and grow stay on the docket. Spill and filling a column wait (decision 50) |
| Limits | How much work a search may do before it falls back |

The first group gives the starting way of searching. A paragraph may choose another, as
decision 6 says; the preset does not take that choice away.

**Presets to ship first.** The numbers are starting values only. The plan's question 13 stands:
none should be released under a rules number before the owner has looked at pages set with
them.

| Preset | Breaks | Hyphens | Letters and hanging | Meant for |
|---|---|---|---|---|
| First fit | First fit | As the language allows | None | Fast, and typing never moves an earlier line |
| Book | Whole paragraph, two tries | Sparing, no more than two in a row | A little give; hanging on | Long reading text |
| Newspaper column | First fit, or whole paragraph with a loose tolerance | Freely | A little give | Narrow justified columns; filling them to the bottom waits (decision 50) |
| Magazine | Whole paragraph | Sparing | Give and hanging on; openings chosen for each picture | Text round pictures and in shapes |
| Headline | Whole paragraph, ragged or centred, lines evened | None | None | Headings and short display text; a size found to fit |
| Caption | First fit, ragged | Sparing | None | Short text beside a picture |

A newspaper's or a publisher's own house style is not shipped, since this brief does not know
any of them. It is what an author's own preset is for: copy the nearest shipped one, change the
numbers, name it, and share the file.

**Layers** (decision 49). A project has a preset, and one paragraph may set some fields. A
field that is not set takes the value from the project. An author who never opens the page gets
the project's preset everywhere. Layers for a named style, a docket or a frame wait: Document
refuses every style but the base one (`crates/document/src/validation.rs` 100-101), so they
need a Document decision of their own.

**What the document holds** (decision 48). The numbers themselves, with the name of the preset
they came from. So a document sets the same on a machine that has never seen that preset, and
a preset changed next year does not move last year's pages.

**Presets and the rules number.** A preset is numbers within one method. Changing a preset
never changes the rules number. A new method, such as a new way of searching, is a new rules
number, and old presets go on working under the old one.

**What the page should show.** Each field's range. The paragraph under the cursor set with the
preset as it stands. Lines over or short. And lines whose strain is past a mark, coloured, so a
change to a number can be seen at once.

## 6. Searching (decisions 5, 6, 9 and 27)

- **First fit:** take as much as fits on each line, in turn. Fast, and typing at the end of a
  paragraph never moves an earlier line.
- **Best fit:** choose each line's break by that line's cost alone.
- **Whole paragraph:** choose the set of breaks with the lowest total. Typing at the end may
  move earlier lines.
- **Balanced:** whole paragraph, judged so that the lines come out near one length. For
  headings.

All four judge a line the same way. They differ only in how hard they look.

**What exists today** is three stored values and no best fit. The value called balanced lets
the last line be a quarter empty and does not even the lines (the plan, section 4.4). So this
brief builds first fit and whole paragraph, gives the stored value 1 a stated meaning
(decision 31), and leaves best fit until someone asks for it.

**When the search gives up.** A whole-paragraph search over a very long paragraph has too many
sets of breaks to try. Today the host's engine stops at 300 and sets the lines another way
without saying so. That 300 counts every space, so a paragraph of about 300 words meets it, and
many ordinary paragraphs do. Under decision 36 the limit counts work done and never time. Under
decision 9 the limit has a name, it is published, and the answer says that the breaker fell back
and why.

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
| Text breaker | Boxes, glue, break points, tabs, breaking styles, the searches | Whole | Numbers |
| Text measurer | Fonts, shaping, hyphenation, making the pieces | Whole at its edge; whatever the outside code uses inside | Numbers, Document, Text seam, Text breaker |
| Stand-in engine | A measurer that makes boxes of one width | Whole | Numbers, Document, Text seam, Text breaker |

"The placer" leaves the row: placing is the distributor's. Shape work leaves it too: neither
part needs it. A breaker that uses Numbers and nothing else can be proved with no font, and a
sealed copy of it for an old rules number depends on nothing that can change under it.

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
distributor plan's steps 1 to 6 can go ahead with today's engines. The breaker is needed at
that plan's step 7, where the host's engine is given a true answer; the consolidated plan
replaces that step with the switch in the host.

## 8. Saving and opening (decisions 16 to 22)

**There are three saved forms, not one** (the plan, section 6.1). The native save is Record's
file, written by the door and the command-line tool. The host's journal is what the Windows
host writes, and so what is saved with today. A third form is used by tests only. All three
write a row the same way. Each has exactly one place where an older build ignores a thing it
does not know; everywhere else a new thing makes an older build refuse the whole file.

**What a file holds.**

- **The text, and the author's settings:** for each paragraph, its way of searching, its
  alignment, its breaking style, and any hyphen the author put in by hand. The language is on
  the base style and the project, as today (decision 17).
- **Which rules set it:** one rules number, in the project, as the author's setting. For each
  font used, a fingerprint of the font file, by Verity's own SHA-256. A run of text stores a
  font as a number today, not a name.
- **A proof of the result:** for each page of a docket, one fingerprint, made from each line's
  paragraph, where it starts and ends in the text, how it ended, which frame it stands in, its
  baseline, where it starts along the line, and how much its spaces gave. Places left empty are
  counted in. It lives beside the records and not among them (decision 33).
- **Not the lines.** Not the pieces. Not any kept answer.

**What a rules number covers.** Everything that can move a line when the text, the settings and
the fonts are the same: the way of judging, the searches, the hyphenation patterns, the
measurer's way of turning text into pieces, the distributor's rules (the wrapping rule, the
least width, the step past a blocked band, the keep rules), the published limits, and the
version of the outside shaping code. It is one number for how text is set, not a number for the
breaker alone. It rises whenever any of those changes.

**How old rules are kept.** A rules number names a sealed copy of the method and a set of
tables. Most changes will be to tables: a limit, a set of patterns, a starting value. Those
copy no code. When the method itself changes, its folder is copied, the copy becomes the new
number, and the old folder is never edited again (the plan, section 6.6).

**Why the proof is more than line ends.** Line ends alone miss a line that moves to the next
frame and breaks at the same place, a line whose spacing shifts while its break holds, and a
hyphen that appears where a line already ended. And one fingerprint for a docket can say that
something moved but not where, while decisions 20 and 21 promise the author is told page by
page. Each glyph's place is left out: it follows from the pieces and the give, by arithmetic
that is under the rules number.

**On opening.** The program sets the text again and makes the fingerprint again.

| What it finds | What it does |
|---|---|
| Same rules number, same fonts, same fingerprint | Nothing. This is the usual case, and it is the proof that nothing moved |
| Same rules and fonts, a different fingerprint | Reported as a fault. It is a fault in Verity, or something that moves lines was left outside the rules number, which is why that number is drawn wide. Section 10 owes the proof that it does not happen |
| An older rules number | The document is set with those older rules, which the program still holds. The author may move it to the newest rules and is shown what moves |
| A font missing, or its fingerprint changed | The text is set with a stated substitute. The author is told which pages are affected |
| A rules number newer than the program knows | The file was made by a newer Verity. It opens for reading, and says why it cannot be edited (decision 39) |

**Why keep old rules** (decision 20). The standard says a published thing is not removed without
a ruling, because "Verity's promise that an older document or package can come back depends on
this" (section 9). A document that reflows when a new version opens it has not come back. The
cost is real: every released set of rules stays in the program and keeps its cases.

**Why a fingerprint and not the lines** (decisions 16 and 19). Saved lines would make the file
the authority on where text breaks, and two authorities can disagree. A fingerprint is a few
bytes, saves no line, and still lets the program prove that a document opened as it was saved.

**Saving.** No line is written anywhere. A change to the text, to a setting or to the rules
number is a record, as today, and is undone like any other. The proof is a worked-out note
beside the records: it is in no chain of seals and Undo does not touch it. In the host's
journal it would sit as an optional attachment inside the block of that save; it holds
fingerprints and no line, so this brief counts that as keeping its own rule, and the owner
should say if he reads it otherwise. A docket that is not settled when the file is saved gets
no proof, and the file says so (decision 34).

**The settings of today that this touches.** A line gap and a line height in percent are stored
against a place in the text (`crates/document/src/publication.rs`, `valid_advance`,
`valid_height`), and are read only if a line happens to start there. What becomes of them is
decision 2 of the distributor brief. When a document moves to newer rules and its lines break
elsewhere, such a setting can be left pointing at the middle of a line and go dead. The author
must be shown those too.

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
- **The same lines as today in a plain frame, for first fit.** For the other two ways the host
  has, line for line cannot hold; every difference is listed and accepted before the host is
  switched over.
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

- **The distributor brief** (draft 4, unruled). Its decision 3 is the question this engine
  answers. Its decision 12 is decision 16 here; the two must be ruled alike. Its decision 20 is
  struck in its draft 4: the one rules number of decisions 18 and 32 here covers its rules too.
- **The text seam brief** (unruled). Its decisions 18, 20 and 21 fall away with Typst. Its
  decision 7, on what the answer holds, is decision 11 here. Its decision 17(a), whether lines
  are saved, is decision 16 here.
- **Record.** Decisions 18 and 19 add saved fields to a docket. Record's decision 16 and open
  ruling 6 are answered by decision 16 here.
- **Document.** The breaking style is a value on a paragraph; the language stays on the base
  style and the project. Document's limits, which are unruled, would gain the limits of a
  breaking style.
- **The stand-in engine.** It stays, as a fake that makes boxes of one width.

## 13. What this brief has not checked

- **How the host's engine judges a line today** is now set beside this brief, formula by
  formula, in the plan's section 2.5. This brief has not been checked against that section
  line by line.
- **How much old code decision 20 would keep,** over years.
- **Whether two glyphs inside a line could swap widths and cancel** without the proof seeing
  it. The plan judges that the font's own fingerprint covers it, and says that is a judgment.
- **The host's journal and its recovery.** The plan took them from a worker's reading.
- **Cost and speed.** Nothing was built, run or timed.
- **How many more candidates an odd-shaped frame makes.** The paper warns of it and gives no
  sum. It should be counted when the search exists.
- **Whether leaving a place empty, and stopping part way through a paragraph, keep the search
  sound.** Neither is in the paper.
- **Whether widened letters can be drawn** by every font and every exporter Verity will have.

## 14. What follows

1. This brief gets its second opinion from the other model family (W4).
2. The owner rules. Decisions 1, 2, 5, 12, 16 and 20 first, since the rest hang on them.
3. The lead writes each ruling into the guide: the parts table, S3, S7, S10, F3, section 10 and
   open rulings 6 and 8.
4. A ruling on the outside code for shaping (H14).
5. The planner fixes the public interface and the task list, and the agreement check runs (W2).

## 15. Changes from drafts 1 and 2

**Draft 6,** from two reviews and `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`.

- **Corrected.** "The plan" is the text engine plan; the distributor plan is named apart. The
  distributor brief is draft 4. The language is on the base style and the project in sections 8
  and 12, as in decision 17.
- **Made to agree.** Decision 25 with decision 35: the order says which kinds of give may be
  used and their limits, and the room is shared in proportion within them. Decision 9 with
  decision 36: what the limit counts is 36's, and one candidate is kept alive, as decision 30
  says. Section 5a with decision 6: a preset gives the starting way of searching, and a
  paragraph may choose another.
- **Narrowed.** Decision 49: two layers to start, the project and a paragraph. Decision 50 and
  section 5a: hold and grow stay on the docket; spill and filling a column wait.
- **Said plainly.** Section 4: the badness formula is the owner's choice.

**Draft 2.** Five things, from sources read on 2026-12-19 by a research agent.

- **A formula to start from** (section 4): TeX's whole-number way of judging a line.
- **Widening the letters as a pool of its own** (decision 7, section 4). Draft 1 had only
  spacing between letters.
- **Hanging punctuation judged while breaking** (decision 26).
- **The order of give as a numbered list with limits** (decision 25, section 5).
- **Only what changed is broken again** (decision 27, section 6).

Section 9 gained two facts about fitting copy. Section 13 says what was and was not read.

**Draft 5,** from the paper and the thesis, each read whole.

- **Corrected.** With lines of different widths the search does change: a candidate is kept for
  each line number. Hyphenating on a second try is a matter of quality, not of time. The charge
  for a tight line beside a loose one is not what keeps a paragraph even. Decisions 7 and 35 of
  draft 4 disagreed on how letters and spaces share; decision 35 stands.
- **Softened.** Spacing between letters is one way of drawing the letters' give, not a thing
  apart. The promise for narrow lines.
- **Decisions added.** 41 to 45. Decision 26 is now a setting of three.
- **Said plainly.** Setting part of a paragraph, and leaving a place empty, are not in the
  paper.
- **Added on the owner's word.** Section 5a and decisions 46 to 50: presets and a settings
  page.

**Draft 4,** from the plan, section 8.

- **Corrected.** What the host's spaces do. That a strain of one is not a stop. What the limit
  of 300 counts. What the host's "balanced" does. That a paragraph has no language of its own
  and a run stores a font as a number. That there are three saved forms.
- **Changed.** Decision 1: a tab is a fourth kind of piece. Decision 2: steps. Decisions 12 and
  the parts table: the breaker uses Numbers only. Decision 18: one rules number for how text is
  set. Decision 19: a proof for each page, covering where a line stands and how its spaces
  gave. Decision 20: what is promised of outside shaping code.
- **Decisions added.** 31 to 37, 39 and 40.
- **Confirmed.** The host shapes text once to break it and again to draw it, and pairs the two
  one for one. A hyphen breaks that pairing. So decision 11 must be ruled before the host
  hyphenates anything.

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

10. Knuth and Plass, "Breaking Paragraphs into Lines", Software: Practice and Experience 11
    (1981), pages 1119 to 1184. Supplied by the owner as `1981 Knuth.txt`, 3,456 lines, read
    whole. Its figures survive only as captions, and some signs in its code are garbled.
11. Hàn Thế Thành, "Micro-typographic extensions to the TeX typesetting system", thesis,
    Masaryk University, Brno, 2000. Supplied by the owner as `Micro-typographic
    extensions.txt`, 5,075 lines, read whole. Its equations are partly garbled.

Every source this brief rests on has now been read in the original. The files are on the
owner's desktop and are not in the repository.
