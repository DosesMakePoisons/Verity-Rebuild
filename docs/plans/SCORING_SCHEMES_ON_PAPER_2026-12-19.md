# Scoring schemes, worked on paper against TeX

2026-12-19. For the owner and the brief writers. Everything here is **proposed**, except what
section A says was ruled.

Sources read for this paper:

- `docs/briefs/TEXT_ENGINE_BRIEF.md`, draft 7, sections 3 to 6 (called "the brief").
- `docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md`, sections 2 and 4.3 (called "the plan").
- `docs/reviews/DISTRIBUTOR_TEXT_ENGINE_SECOND_OPINION_2026-12-19.md`, findings 12, 13 and 24.
- **TeX's own source, `tex.web`**, fetched today from the TeX Live source tree on GitHub. It was
  read in full where it deals with line breaking. Each fact below names its module as §n. The
  module numbers were counted from the fetched file, and they agree with the usual ones (§108 for
  `badness`, §829 for `try_break`, §877 for `post_line_break`).
- `plain.tex`, fetched today from CTAN, for the values plain TeX sets.
- SILE's `core/break.lua` and `core/utilities/init.lua`, and Typst's
  `crates/typst-layout/src/inline/linebreak.rs`, each fetched today from its main branch.

Nothing was run. Every sum was worked by hand, twice.

## A. What was ruled, and what this paper tests

The lead asked: "Do you rule the three layers, with the scheme as a swappable part behind a fixed
list of questions, Exact built first and TeX worked on paper now to test the list?" The owner
answered: "yes, rule the three layers and work TeX on paper now". **When the TeX scheme is built
is not ruled.**

So the owner ruled today that line breaking has three layers. A **line breaking preset** is a set of
numbers an author can change. A **scheme** is a part that can be swapped; it answers a fixed list of
questions for the search. The **search** is fixed. The first scheme, "Exact", is the project's
own. Its badness is 100 × strain³, rounded once to the nearest hundredth and capped at 10,000.
That rounding is named `line_badness` (decisions 51 and 52). The owner wants other schemes, "TeX
or whatever other typesetting language does", to be addable later without touching the search.
This paper tests the proposed list of six questions by working TeX's real method through it,
piece by piece. It asks whether TeX fits, and if not, what the list and the search must change.

**Terms used throughout.** A *line* runs from a *start* (the break before it) to a *break point*.
Its *shortfall* is its width less its usual width. Its *give* is what its glue may stretch or
shrink. Its *strain* is shortfall over give. *Badness* is a line's score for being stretched or
squeezed. *Demerits* are a line's whole cost; the search adds them up and keeps the least. A
*try* (TeX calls it a pass) is one run of the search over the paragraph. A *penalty* is TeX's
word for a break point's own charge. A *discretionary* is TeX's break point inside a word, such as
a hyphen.

## B. TeX's answers to the six questions

TeX's lengths are whole numbers of **scaled points**: 1 point is 2¹⁶ = 65,536 of them (§101).
All of its judging of lines is in whole numbers. Its author writes that every copy of TeX
"should use precisely this method" (§108).

### B1. Can this line be set at all?

From `try_break`, §851, §853 and §854, and the try's limit, §828:

- If the shortfall is above nought, the line stretches. Its badness comes from B2.
- If the shortfall is nought or below, the line shrinks. If it needs more shrink than it has, its
  badness is set to **10,001**. That means it cannot be set (§853).
- The line is **feasible**, which means it may be chosen, when its badness is at most the try's
  **threshold**. The threshold is `pretolerance` on the first try and `tolerance` after that. It is
  never more than 10,000 (§863). The badness is tested **before** any penalty is added (§828).
- A penalty of 10,000 or more means there is no break point there at all. A penalty of −10,000 or
  less is a forced break (§831).
- **An overfull line** is one whose usual width, less all its shrink, is still wider than its
  line. TeX takes one only on the **final try**, and only by the rescue rule of §854. That rule
  is reached only inside the branch of §851 taken when the badness is **above 10,000** (the line
  cannot be set) **or the break is forced**. A line whose badness is merely over the threshold
  is skipped there, and its start stays open. The rescue applies only if no feasible way to this
  break point has yet been found, and only if that start is the last one still open. The line
  is then kept with demerits of **nought**. On the page, `hpack` reports "Overfull \hbox" when
  the excess is more than `\hfuzz` (plain TeX: 0.1pt), or whenever `\hbadness` is below 100 (§666). It
  reports an underfull line when the badness is above `\hbadness` (plain TeX: 1,000) (§660).

### B2. What is its score?

The `badness` function, §108. It is given `t`, the shortfall (or the excess, when shrinking), and
`s`, the give:

```
if t = 0:            badness = 0
else if s <= 0:      badness = 10,000
else:
    if t <= 7,230,584:        r = floor(297 × t / s)
    else if s >= 1,663,497:   r = floor(t / floor(s / 297))
    else:                     r = t
    if r > 1,290:  badness = 10,000
    else:          badness = floor((r³ + 131,072) / 262,144)
```

131,072 is 2¹⁷ and 262,144 is 2¹⁸, so the last line is r³ / 2¹⁸ rounded to the nearest whole
number. 297³ is 99.94 × 2¹⁸, so the result is close to 100 × (t/s)³. The cut-off is r above
1,290, so the largest finite badness is ⌊(1,290³ + 131,072)/262,144⌋ = **8,189**. Every
badness from there up is 10,000. (§108's own comment puts the line at 2¹³ = 8,192.)

Two more rules apply when a line stretches (§852):

- If the line has any stretch of the orders fil, fill or filll (B6 explains these), its badness is
  **0**.
- A quick test comes first. If the shortfall is over 7,230,584 and the finite stretch is under
  1,663,497, the badness is 10,000.

7,230,584 scaled points is about 110.3 points. **Above that shortfall, the result depends on the
absolute size of the numbers, not only on their ratio.**

### B3. Which class is it?

§817, §852 and §853. TeX's classes are numbered **very loose 0, loose 1, decent 2, tight 3**.

| The line | Badness | Class |
|---|---|---|
| Stretched | above 99 | very loose |
| Stretched | 13 to 99 | loose |
| Stretched | 12 or less, or any infinite stretch | decent |
| Shrunk | above 12 | tight |
| Shrunk | 12 or less | decent |

A line squeezed past its stated shrink still gets a class. §853 gives it badness 10,001, and
since that is above 12 it is **tight**. When the rescue of B1 keeps such a break (an overfull
line), §855 records that class and §836 stores it on the new candidate. The next line's
`adj_demerits` test (§859) then reads it. **Before line one, TeX assumes a decent line** (§864).

### B4. How do the line's score and the break's charge combine?

From "Compute the demerits", §859. `l` is `line_penalty` and `pi` is the break point's penalty:

```
d = l + badness
if |d| >= 10,000:  d = 100,000,000      else: d = d²
if pi > 0:                      d = d + pi²
if -10,000 < pi < 0:            d = d - pi²
if pi = -10,000 (forced):       nothing is added
```

The square is capped on `l + badness`, not on the badness alone. A negative penalty is a reward
and lowers the demerits; the result can fall below nought. A forced break adds nothing. The
rescued overfull line of B1 gets demerits of nought (§855).

Where the penalty comes from (§869): at a discretionary with text before the break, it is
`hyphen_penalty`. At one with nothing before the break, such as the break after an explicit "-",
it is `ex_hyphen_penalty`. At an explicit `\penalty`, it is that number. At glue, a kern or the
edge of a formula, it is 0.

### B5. Charges for neighbouring lines, hyphens in a row, and the last line

Also §859. These are added after B4:

- If this line ends at a discretionary and the line before it also did:
  - add `double_hyphen_demerits` if this is not the paragraph's end;
  - add `final_hyphen_demerits` if it is. The paragraph's end counts as a discretionary for this
    test (§829). So this charge falls on the **last line** when the **line before last** ended
    in a hyphen.
- If this line's class and the class of the line before differ by more than one,
  add `adj_demerits`. So very loose (0) beside decent (2) is charged, and loose beside decent is
  not.
- **There is no rule for the last line.** TeX ends every paragraph with `\parfillskip` glue,
  `0pt plus 1fil` in plain TeX, after a penalty of 10,000 so that it is never a break (§816). Its
  fil stretch makes the last line's badness 0 and its class decent. A last line that must shrink
  is judged normally.
- **There is no charge for a lone last word.** `\widowpenalty`, `\clubpenalty` and their kin are
  placed between lines by `post_line_break` (§877) for the page builder. They never enter the
  demerits.

### B6. Which tries, in what order, and when does it give up?

From "Find optimal breakpoints", §863, and the end of the paragraph, §873 to §875:

| Try | When | Threshold | What changes |
|---|---|---|---|
| First | Only if `pretolerance` ≥ 0 | `pretolerance` | No automatic hyphenation. Discretionaries already in the text, such as `\-` and the break after "-", are tried |
| Second | If the first found nothing, or was skipped | `tolerance` | Words are hyphenated as the try goes (§866, §894) |
| Third | Only if `emergency_stretch` > 0 | `tolerance` | `emergency_stretch` is added to the finite stretch of **every** line (§863) |

- The final try is the second when `emergency_stretch` ≤ 0, and the third otherwise.
- **A try succeeds** when, after the forced break at the end, at least one way to the end is
  still open (§873). If `looseness` is 0, the cheapest of them is taken. If not, TeX looks for a
  set of breaks with `looseness` lines more (or, when negative, fewer) than the best (§875). It
  takes the closest it can find, the cheapest among those. **Missing the asked count makes a
  non-final try fail**, so TeX moves to the next try.
- **It never gives up.** The final try always finishes, because of the overfull rescue of B1.

The values plain TeX sets, from `plain.tex`: `\pretolerance=100`, `\tolerance=200` (IniTeX sets
10,000, §240), `\linepenalty=10`, `\hyphenpenalty=50`, `\exhyphenpenalty=50`,
`\doublehyphendemerits=10000`, `\finalhyphendemerits=5000`, `\adjdemerits=10000`,
`\hbadness=1000`, `\hfuzz=0.1pt` and `\parfillskip=0pt plus 1fil`. Plain TeX does not set
`\emergencystretch` or `\looseness`, so both stay at nought. IniTeX sets every dimension to
nought (§250).

## C. The two schemes side by side

The Exact column is taken from the brief, sections 4 to 6, and the plan, section 2.

| Question | TeX | Exact |
|---|---|---|
| 1. Can it be set | Badness ≤ the try's threshold. A line that needs more shrink than it has gets 10,001 and cannot be set. A penalty ≥ 10,000 means no break point | Strain ≥ −1. Also the loosest strain allowed (field 4) and the tolerance of a try (field 22), if set. A hard limit on hyphens in a row. A short justified line with no give is open (section 17 of the brief) |
| 2. Score | §108's whole-number steps: about 100 × strain³, with guards; 0 for any infinite stretch | 100 × strain³ exactly, rounded once to a hundredth by `line_badness`, capped at 10,000.00 |
| 3. Class | Edges on the badness: 12 and 99. Four classes. Decent assumed before line one | Edges on the exact strain: −1/2, 1/2 and 1. Four classes. No class before line one (decision 57) |
| 4. Combine | (line penalty + badness)², capped at 10⁸ when the sum reaches 10,000; + penalty² if positive; − penalty² if negative; nothing if forced | (line charge + badness)², with badness already capped; the break's own charge added once, unsquared. All charges are ≥ 0 |
| 5. Neighbours, hyphens, last line | `adj_demerits` when classes differ by more than one; `double_hyphen_demerits`; `final_hyphen_demerits`. Last line free only through `\parfillskip`. No lone-word charge | Uneven neighbours when classes differ by more than one; hyphens on following lines; a hard limit on how many; a lone last word; the last line free, free down to a fraction, or judged. No final-hyphen charge |
| 6. Tries | Up to three: `pretolerance`; then `tolerance` with hyphenation; then `emergency_stretch`. Looseness can force a further try. Never gives up | A first try without hyphens at a tolerance (later); then with hyphens. On failure, a named first-fit fallback, `no_set_of_breaks`. On the work limit, `too_much_work` |

## D. The test: what TeX does that the six questions do not hold

Each row says where the thing belongs: in the **scheme**, the **search**, the **pieces** the
measurer makes, or the **line breaking preset**. It also says whether the list needs a new or
changed question.

| # | What TeX does | Belongs to | Does the list hold it? |
|---|---|---|---|
| 1 | **Emergency stretch** adds give to every line on the third try (§863). Badness and class depend on the try only through that added give: `try_break` reads nothing else about the try except the threshold (§851) and, for the rescue, whether this is the final try (§854) | Scheme | **Partly.** Questions 2 and 3 need the give, which E2 already hands over, not the try. Question 1 needs the try, for its threshold. Question 6 must say what each try adds to a line's give |
| 2 | **The threshold** and **which break points are allowed** (automatic hyphens only from the second try) change per try | Scheme, with the pieces marking each break point's kind | Partly. Question 6 must name, per try, the threshold and the kinds of break point allowed |
| 3 | **Looseness** asks for a line more or fewer, and missing it fails a try (§875) | Preset (the number); search (keeps line counts apart, picks at the end); scheme (what counts as success) | Partly. Question 6 must say what counts as a successful try. The search already keeps counts apart (decision 44) |
| 4 | **`final_hyphen_demerits`** needs to know whether the line before last ended in a hyphen | Scheme | Yes, if the search hands over "this is the last line" and "the line before ended in a hyphen". That is the same memory `double_hyphen_demerits` needs |
| 5 | **What is remembered about earlier lines.** TeX remembers the class and whether the last break was a hyphen. Exact remembers the class and a count of hyphens in a row. Typst remembers whether the last line ended in a dash. TeX also assumes a decent line before line one | Scheme declares it; search keeps candidates apart by it | **No.** A new question 7 is needed: what must be remembered, and what is assumed before line one |
| 6 | **Infinite glue orders.** Stretch comes in four orders: finite, fil, fill and filll. Any stretch of a higher order makes the badness 0 (§852). On the page, only the highest order is used (§658). Infinite shrink is refused and made finite (§826) | Pieces (each stretch carries its order); search (keeps four running sums); scheme (reads them) | **No** for the pieces as drafted. Verity's glue has one stretch number. The search must hand the scheme the give by order |
| 7 | **`\parfillskip`** makes the last line free by glue, not by a rule (§816) | Pieces (the measurer adds it for the TeX scheme) | Yes, once row 6 is done. The TeX scheme then needs no last-line rule |
| 8 | **`\leftskip` and `\rightskip`** form a "background": a usual width, stretch and shrink added to every line (§827). Plain TeX's ragged right is `\rightskip=0pt plus 2em` with fixed spaces, so its give is a fixed amount, not a fraction of the width | Pieces or the question (a background per line); the search adds it | **No.** The search must take a background for each line and hand it over as part of the line's facts. It is not the same as Exact's ragged give (field 8) |
| 9 | **Discretionaries** with text before the break, text after it, and text used if there is no break (§840, §869). Glue, penalties, math edges and explicit kerns after a break are dropped (§837, §879) | Pieces | Mostly. The brief's break points already carry "adds if taken, carries on, adds if not taken". Each break point must also say what is dropped after it. TeX drops more kinds than spaces |
| 10 | **Kerns, math edges and penalties as break points.** Glue is a break only after a box or similar. An explicit kern or a formula's end is a break when glue follows it. Inside a formula glue is not a break (§866, §868) | Pieces (the measurer places the break points) | Yes. This fits decision 55: only the measurer makes break points |
| 11 | **Signed penalties.** A penalty may be a reward (below nought), and it enters differently (§859) | Pieces (a signed charge); scheme (how it enters) | **Changed.** Question 4 must cover positive, negative and forced charges. Verity's charges are all ≥ 0 today (fields 13 and 20), so the pieces must allow a sign. The search must then not assume that a running total never falls, which affects any pruning by cost |
| 12 | **`\prevgraf`** makes a paragraph that continues after a display start at a later line number. That matters for `\parshape`. It also carries the language and the hyphen minimums (§816, §864) | Search (the starting line number, already in "how the question starts", brief section 6); measurer (language) | Yes |
| 13 | **Dropping a start.** TeX drops a start for good at the first break point where the line from it has badness above 10,000 (it needs more shrink than it has), or where the break is forced (§851, §854). That includes a discretionary whose hyphen makes the line too wide (§869). TeX does **not** prove that no later line from that start could be set. Glue whose shrink exceeds its width, negative widths, and the brief's compulsory case (a line 10 wide; a box 9; a hyphen adding 2; a box 1) all break that. TeX simply accepts the loss. Read from the code; not run | Scheme says when; search obeys | **No.** Question 1 needs a third answer, a command: "stop considering this start". It is kept apart from any proof. A scheme that uses it may miss a line that fits. The Exact scheme gives it only with a proof (decision 56). The TeX scheme gives it where TeX does |
| 14 | **The overfull rescue** (§854) depends on the search's own state. It is reached only when the badness is above 10,000 or the break is forced (§851). It applies when no feasible way to this break point has been found and this start is the last one still open | Search (a named fallback); scheme (chooses it) | **No.** Question 6's "when does it give up" must name a fallback from a list the search offers. TeX's is "keep the last start alive with demerits of nought". Exact's is first fit (brief section 6) |
| 15 | **Thinning the candidates** (§836). TeX keeps a candidate for a class only if its total is within `|adj_demerits|` of the best at that break point. This never changes the cheapest answer, because classes differ later by at most that charge. But it changes which starts exist, and so when the rescue of row 14 fires | Search, with a bound the scheme states | An optional declaration: "the most that a difference in memory can change any later cost". Without it the search keeps everything. To match TeX's overfull lines exactly, the TeX scheme must state it |
| 16 | **Ties.** At one break point, within one line class and one fitness class, TeX keeps the later of equal totals: it compares `d <= best` (§855). That is the one met later in its walk of the open starts. Within one line class this is usually the start later in the text (§819 allows other orders past `easy_line`). At the end of the paragraph, the **first** with strictly fewest demerits wins (§874). So when the ends of one line class hold equal totals, the very loose one wins, since nodes at one break are made in class order, very loose first (§836) | Search (it holds the walk order); scheme (which order) | **No.** A new question 8: how are exact ties settled. The answer is chosen from orders the search provides. The brief has one order of its own (decision 29) |
| 17 | **Collapsing line numbers.** TeX counts all line numbers past the last special width as one, but only while `looseness` is 0 (§848) | Search | Yes. This is decision 54 already |
| 18 | **Arithmetic.** Widths are in scaled points. `badness` has guards whose results depend on absolute size above about 110pt of shortfall (B2). The square is capped at 10⁸. Totals are never checked for overflow. The "no answer yet" value is 2³⁰ − 1 (§833). Glue is set on the page in floating point, which TeX says does not affect any choice (§109) | Scheme (its steps); measurer (the unit) | **No.** The brief says the breaker does not know the size of a step (section 3). The TeX scheme can only match TeX if a step is one scaled point, or for lines whose shortfall stays under 7,230,584 steps. A scheme must declare the unit it needs and its number ranges |
| 19 | **Emergency stretch is not drawn.** The extra give helps choose the breaks. The line is then set with its real glue (§889), so it may come out looser than its recorded badness, and be reported as underfull | Scheme (the give seen by the score); drawing (the real give) | Yes, once row 1 is done. The search must keep "the give the scheme saw" apart from "the give the drawing uses" |
| 20 | **TeX's last line can be shrunk** and judged normally. Exact's free last line is never shrunk | Scheme | Yes |
| 21 | **No limit on hyphens in a row.** TeX only charges. Exact forbids more than a set number | Scheme | Yes, under question 1 and question 7 |
| 22 | **Lines between lines.** `\interlinepenalty`, club and widow penalties and `final_widow_penalty` are placed after the breaks are chosen (§877, §890) | The distributor and the page | Yes. Not the breaker's affair |

A note on row 16. Matching TeX's ties means reproducing the order in which TeX walks its list of
open starts. Leave that out, and the TeX scheme matches TeX in every paragraph except those with
two exactly equal totals. Such ties are common in short display lines, and rare in body text
(general judgement; not counted).

## E. The revised list, and what the search must hand over

### E1. The questions a scheme answers (proposed)

1. **Can this line be set on this try?** Yes; no; or no, and **stop considering this start**.
   The third answer is a command, kept apart from any proof; a scheme that uses it may miss a
   line that fits. *Changed: it needs the try, for its threshold, and TeX drops starts without
   proof (D13). The Exact scheme gives the command only with a proof.*
2. **What is its score?** It is given the line's give, including any give the try adds; it does
   not need the try itself. *Changed only in what it is handed: tex.web shows badness depends on
   the try through the added give alone (D1).*
3. **Which class is it?** It must also answer for a line that question 1 refused but the fallback
   kept, since that class is recorded and charges the next line. *Changed: TeX's rescued overfull
   line is classed tight (B3). The class before line one moves to question 7.*
4. **How do the line's score and its break's charge combine?** For a positive, a negative and a
   forced charge. *Changed: TeX's charges have a sign, and each case has its own formula (D11).
   So the search must not assume a running total never falls.*
5. **What does it charge for the lines before this one, for hyphens, and for the last line?** It
   reads only what question 7 says is remembered. *Unchanged in scope (D4).*
6. **Which tries does it make, and in what order?** For each try: the threshold, which kinds of
   break point are allowed, any give added to every line, and what counts as success. When the
   last try fails: which named fallback the search runs. *Changed: TeX's tries change more than a
   threshold, and its last resort differs from Exact's (D1 to D3, D14).*
7. **New: what must be remembered about the lines so far, and what is assumed before line one?**
   *Each scheme remembers different things, and the search keeps candidates apart by them (D5).*
8. **New: how are exact ties settled?** The answer is one of the orders the search provides.
   *TeX's tie rule differs from Exact's, and both are deterministic (D16).*

Questions 7 and 8 are needed only for **exact** matching. Without them, the search keeps one fixed
memory and its own tie order. That memory is the class and the count of hyphens in a row, which
already covers what TeX's charges read; TeX's "decent before line one" would have to be the fixed
start. A TeX scheme then gets TeX's cheapest totals, but may break ties differently. Whether to
match TeX exactly is open for the owner (section I).

Two declarations go with each scheme. Neither is a per-line question.

- **Its arithmetic:** the size of step it needs, if any, and the published ranges of every number
  it takes and gives back (D18).
- **Optionally, a bound** on how much a difference in memory can change any later cost, so that
  the search may safely thin its candidates (D15).

### E2. What the search hands a scheme

For every line it tries:

- the try number;
- the line's number, and whether the widths still differ from here on;
- the line's width;
- its usual width, including the background (D8) and what the break adds if taken;
- its stretch by order (finite, fil, fill, filll), its shrink, and the letters' give kept apart;
- any give the try adds;
- the break point: its kind (space, hyphen made by the measurer, hyphen in the text, last resort,
  forced, other), its signed charge, and whether it is the paragraph's end;
- whether this is the first line;
- the candidate's memory, as declared in question 7.

At the end of a try:

- the open ways to the end, each with its total, its count of lines and its route, so that the
  scheme can judge success (question 6).

## F. What "matching TeX" can and cannot promise

**What it can promise.** Suppose the TeX scheme reproduces TeX's badness, classes, demerits, tries,
dropping of starts, thinning (§836) and tie order. Give it pieces that are TeX's node list, one
for one, with the same widths in scaled points. Then it chooses the same breaks as Knuth's TeX.
With TeX's tie order left out, it chooses the same breaks except where two totals are exactly
equal.

**What it cannot promise alone.** The same breaks on a real page need the same pieces, and those
come from much more than the breaker:

- **Font metrics:** TeX's widths, kerns and ligatures come from its `.tfm` files. An OpenType font
  gives other numbers. Engines that read OpenType (XeTeX, LuaTeX) were not checked here.
- **Hyphenation:** the same patterns and exceptions, `\lefthyphenmin` and `\righthyphenmin`,
  `\uchyph` and the language.
- **Glue values:** the font's space, stretch and shrink (`\fontdimen` 2 to 4). Also the space
  factor: plain TeX widens the space after a full stop through `\sfcode`, and that is part of the
  measurer, not the breaker. Also `\spaceskip`, `\xspaceskip`, `\parindent`, `\parfillskip`,
  `\leftskip` and `\rightskip`.
- **The shape:** `\hsize`, `\parshape`, `\hangindent` and `\hangafter`.
- **Every parameter** in B6, and the penalties inside formulas.
- **The engine.** Knuth's TeX is not pdfTeX, e-TeX or LuaTeX. Those add letter expansion and
  hanging marks (pdfTeX), `\lastlinefit` (e-TeX) and a rewritten breaker (LuaTeX). None of their
  sources was read for this paper, so these are unverified.

**One concrete proof.** Make the TeX scheme's input and real TeX's input the same by using no
fonts at all:

1. Write small plain TeX paragraphs from boxes of stated widths (`\hbox to 30pt{}`), glue of
   stated widths (`\hskip 12pt plus 6pt minus 4pt`), `\penalty` and `\discretionary`.
2. Run real TeX on them with `\tracingparagraphs=1`. Its log prints every feasible break as `@
   via @@n b= p= d=` and every kept candidate as `@@n: line l.f t=` (§846, §856).
3. Feed the same pieces to the TeX scheme and compare its trace with TeX's: break by break,
   badness, class, demerits and totals.
4. Begin with examples C and D of section H, then use many seeded, generated paragraphs, including
   long shortfalls over 110pt, negative penalties, looseness, and paragraphs that need the
   emergency try and the overfull rescue.

This needs a TeX installation, which is a download (section I).

## G. Other candidates

- **SILE.** Its `core/break.lua` is a port of TeX's procedure. It uses TeX's parameter names, the
  four classes, tries named "second" and "emergency", and TeX's thinning by `adjdemerits`. Its
  defaults: tolerance 500 (plain TeX uses 200), pretolerance 100, adjdemerits 10,000,
  linePenalty 10, hyphenPenalty 50, doubleHyphenDemerits 10,000 and finalHyphenDemerits 5,000.
  **Its badness is not TeX's.** `rateBadness` in `core/utilities/init.lua` computes
  `floor(100 × |shortfall/give|³)` in floating point, capped at 10,000. So SILE could be a
  scheme that shares TeX's answers to questions 3 to 8 and answers question 2 its own way. To
  match it exactly, the scheme must repeat its floating-point steps, since an exact cube and a
  floored floating-point cube can differ at whole-number edges. Its setting `doLastLineFit` is
  marked "unimplemented" in the file. Nothing else about SILE was checked.
- **Typst.** In `linebreak.rs` on the main branch, costs are floating-point numbers. A line's
  ratio is limited to the range from −2 to 10. Past 1, the ratio is measured another way: the
  extra room per stretchable place, over half the font size. An overfull line costs 1,000,000.
  Otherwise the badness is 100 × |ratio|³, or 0 for a line that is not justified, ends at a
  mandatory break and needs no shrink. Its cost is (1 + badness + penalty)². The penalty
  includes a hyphen cost of 135, raised by 15% for each letter of closeness to a word's edge
  under five. It also includes a lone-word cost of 100, and the hyphen cost again after two
  dashes in a row. So Typst puts its hyphen charge **inside** the square. Both costs are
  multiplied by a user setting (`costs.hyphenation()`, `costs.runt()`). There are no classes and
  no neighbour charge. It makes one try, cut down by an upper bound taken from a rough first
  run. Typst could be a scheme. Its question 3 is "no classes", its question 7 remembers only
  "the last line ended in a dash", and its question 6 is one try. Matching it exactly needs its
  floating-point steps and its own pieces, since it has no glue. These facts hold for the main
  branch as fetched today; no release was checked. Settings for widows and orphans were not
  found in this file and are unverified.
- **InDesign and QuarkXPress.** Their methods are not published, and none was checked here. Neither
  can be a scheme that claims to match. Either could be imitated by eye as a **line breaking
  preset** of the
  Exact or TeX scheme, and it should be named as an imitation.

## H. Two worked examples, under both schemes

These are examples C and D of the plan, section 2.6. A space is 12 wide and may stretch 6 or
shrink 4. The text is justified. **The Exact scheme** uses the plan's charges: line charge 10,
uneven neighbours 3,000 and lone last word 2,500, with the last line free. **The TeX scheme** uses
plain TeX's values: `\linepenalty=10`, `\adjdemerits=10000`, `\pretolerance=100`,
`\tolerance=200` and `\emergencystretch=0`, with a decent line before line one and
`\parfillskip` making the last line's badness 0.

The review's whole-paragraph totals (finding 12: 11,578; 9,793; 2,690,076) use Verity's charges
and no class before line one, so they differ from plain TeX's totals here; the per-line values
agree.

The units do not change TeX's numbers here. Read as points, the largest shortfall, 38pt, is
2,490,368 scaled points. That is under 7,230,584, so `r` is ⌊297 × shortfall / give⌋, a ratio,
in every line below.

### H1. Example C: every line 134 wide

Words a to i: 30, 28, 26, 24, 30, 28, 26, 24 and 20.

**Whole paragraph: a b c d / e f g h / i.**

| Line | Shortfall / give | Exact badness | Exact class | Exact cost | TeX r | TeX badness | TeX class | TeX demerits |
|---|---|---|---|---|---|---|---|---|
| 1 a b c d | −10 / 12 | 100 × 125/216 = 57.87 | very tight | 67.87² = 4,606.3369 | ⌊2,970/12⌋ = 247 | ⌊(15,069,223 + 131,072)/262,144⌋ = 57 | tight | 67² = 4,489 |
| 2 e f g h | −10 / 12 | 57.87 | very tight | 4,606.3369 | 247 | 57 | tight | 4,489 |
| 3 i | last | 0 | normal | 10² = 100, + 2,500 lone word | fil | 0 | decent | 10² = 100 |

Neighbour charges. Exact: very tight beside very tight, then very tight beside normal; each is at
most one step, so nothing is charged. TeX: decent (before line one) beside tight is one step;
tight beside tight; tight beside decent is one step; so nothing is charged.

- **Exact total:** 4,606.3369 + 4,606.3369 + 2,600 = **11,812.6738**.
- **TeX total:** 4,489 + 4,489 + 100 = **9,078**. Every badness is at most 100, so TeX finds this
  on its **first try**, with no hyphenation.

**First fit: a b c / d e f / g h i.**

| Line | Shortfall / give | Exact badness | Exact class | Exact cost | TeX r | TeX badness | TeX class | TeX demerits |
|---|---|---|---|---|---|---|---|---|
| 1 a b c | 26 / 12 | 100 × 2,197/216 = 1,017.13 | very loose | 1,027.13² = 1,054,996.0369 | ⌊7,722/12⌋ = 643 | ⌊(265,847,707 + 131,072)/262,144⌋ = 1,014 | very loose | 1,024² = 1,048,576 |
| 2 d e f | 28 / 12 | 100 × 343/27 = 1,270.37 | very loose | 1,280.37² = 1,639,347.3369 | ⌊8,316/12⌋ = 693 | ⌊(332,812,557 + 131,072)/262,144⌋ = 1,270 | very loose | 1,280² = 1,638,400 |
| 3 g h i | last | 0 | normal | 100 | fil | 0 | decent | 100 |

Neighbour charges. Exact: very loose to normal is two steps, so 3,000 on line 3; there is
nothing before line one. TeX: decent (before line one) to very loose is two steps, so 10,000 on
line 1; very loose to decent is two steps, so 10,000 on line 3.

- **Exact total:** 1,054,996.0369 + 1,639,347.3369 + 100 + 3,000 = **2,697,443.3738**.
- **TeX:** lines 1 and 2 have badness over 200, so **plain TeX never allows this set of breaks**.
  At IniTeX's tolerance of 10,000 it would cost 1,048,576 + 10,000 + 1,638,400 + 100 + 10,000 =
  **2,707,076**.

**Is TeX's answer the only one it allows?** At tolerance 200 a line may have a badness of at most
200, which needs r ≤ 374. A three-word line stretches by 12, so it needs a shortfall of at most
15. That means words summing to at least 95, and no three words in a row here do (the largest is
84). A five-word line is too long to shrink. So every line but the last has four words, and
a b c d / e f g h / i is the only set of breaks TeX allows.

### H2. Example D: widths 134, then 96, then 134

Words a to h: 30, 28, 26, 24, 22, 30, 26 and 24.

**Whole paragraph: a b c d / e f g / h.**

| Line | Width | Shortfall / give | Exact badness | Exact cost | TeX r | TeX badness | TeX class | TeX demerits |
|---|---|---|---|---|---|---|---|---|
| 1 a b c d | 134 | −10 / 12 | 57.87, very tight | 4,606.3369 | 247 | 57 | tight | 4,489 |
| 2 e f g | 96 | −6 / 8 | 100 × 27/64 = 42.19, very tight | 52.19² = 2,723.7961 | ⌊1,782/8⌋ = 222 | ⌊(10,941,048 + 131,072)/262,144⌋ = 42 | tight | 52² = 2,704 |
| 3 h | 134 | last | 0, normal | 100 + 2,500 lone word | fil | 0 | decent | 100 |

No neighbour charge in either scheme (every step is at most one).

- **Exact total:** 4,606.3369 + 2,723.7961 + 2,600 = **9,930.1330**.
- **TeX total:** 4,489 + 2,704 + 100 = **7,293**. TeX finds it on the first try.

**The plan's next best: a b c / d e f / g h.**

| Line | Width | Shortfall / give | Exact badness | Exact cost | TeX r | TeX badness | TeX class | TeX demerits |
|---|---|---|---|---|---|---|---|---|
| 1 a b c | 134 | 26 / 12 | 1,017.13, very loose | 1,054,996.0369 | 643 | 1,014 | very loose | 1,048,576, + 10,000 |
| 2 d e f | 96 | −4 / 8 | 100 × 1/8 = 12.50, normal | 22.5² = 506.25, + 3,000 | ⌊1,188/8⌋ = 148 | ⌊(3,241,792 + 131,072)/262,144⌋ = 12 | decent | 22² = 484, + 10,000 |
| 3 g h | 134 | last | 0, normal | 100 | fil | 0 | decent | 100 |

- **Exact total:** 1,054,996.0369 + 506.25 + 3,000 + 100 = **1,058,602.2869**.
- **TeX:** line 1's badness is over 200, so plain TeX does not allow it. At tolerance 10,000:
  1,048,576 + 10,000 + 484 + 10,000 + 100 = **1,069,160**.

**First fit: a b c / d e / f g h.** Line 2, "d e" at 96, has a shortfall of 38 and a stretch of 6.
Exact gives it 10,000.00 and a cost of 10,010² = 100,200,100, for a total of
**101,258,196.0369**. TeX gives r = ⌊11,286/6⌋ = 1,881. That is over 1,290, so the badness is
10,000. Then 10 + 10,000 ≥ 10,000, so the demerits are 100,000,000. TeX does not allow this line;
at tolerance 10,000 the total would be 1,048,576 + 10,000 + 100,000,000 + 100 + 10,000 =
**101,068,676**.

**Is TeX's answer the only one it allows?** Line 1 must be a b c d, as in C. Line 2, at 96, starts
at e. Alone, e has no give, so its badness is 10,000. "e f" has r = 1,584, so 10,000.
"e f g h" is 138 wide, which is too long. So line 2 is e f g, and h is last. It is the only set
of breaks TeX allows.

### H3. Which breaks each scheme prefers

| Example | Exact prefers | TeX prefers | Agree? |
|---|---|---|---|
| C | a b c d / e f g h / i, 11,812.6738 | The same, 9,078, the only set of breaks plain TeX allows | Yes |
| D | a b c d / e f g / h, 9,930.1330 | The same, 7,293, the only set of breaks plain TeX allows | Yes |

The two schemes agree on both, as the review found with the plan's charges (finding 12). They do
not agree for the same reasons:

- **Plain TeX's tolerance rules the loose sets out.** The Exact scheme merely makes them dear.
- **TeX charges the first line** for being far from an imagined decent line. Exact does not.
- **Exact charges the lone last word 2,500.** TeX has no such charge.
- **At a strain of exactly 1**, Exact calls a line loose. TeX gives it r = 297, badness 100, and
  calls it very loose. A neighbour charge can therefore appear in one scheme and not the other.

## I. Open points for the owner

1. Must the TeX scheme match TeX even in exact ties, which means the search reproduces TeX's walk
   of its open starts, or may it differ there?
2. Should the TeX scheme drop starts where TeX does, even though that loses the perfect line in
   the brief's hyphen case (D13)?
3. May the pieces carry stretch of the infinite orders (fil, fill, filll) and a background for
   each line, which the Exact scheme does not need (D6, D8)?
4. May a break point's charge be below nought, as TeX's rewards are (D11)?
5. When the TeX scheme is used, must a step be exactly one scaled point, since TeX's badness
   depends on absolute size above about 110pt of shortfall (D18)?
6. May each scheme choose its fallback from a list the search offers, so that TeX's "keep the last
   start alive" can sit beside Exact's first fit (D14)?
7. Which TeX is the target: Knuth's TeX only, or also e-TeX's and pdfTeX's additions?
8. May the project install TeX, which is a download, to prove the TeX scheme against real TeX's
   traces (section F)?
9. Is adding a scheme a new rules number, with documents keeping the scheme they were set with
   (brief section 5a)?
10. Should the scheme be a field of the line breaking settings, so that a line breaking preset
    names its scheme as well as its numbers?
