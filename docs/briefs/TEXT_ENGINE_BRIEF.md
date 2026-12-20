# The text engine: the brief

**Draft 7, 2026-12-19, written by the brief writer on the owner's word.** The owner's rulings
that this brief keeps are these: the outside typesetter is retired; the distributor lands the
lines; halves round away from zero; up to five laps, with its order of stopping (ruled
2026-12-10); exact values at 30 and 45 degrees (N6); a six-second limit for Record's tests;
ruled 2026-12-19, "yes, the exact form with line_badness in Numbers" (decisions 51 and 52); and,
ruled the same day, "yes, rule the three layers and work TeX on paper now": line breaking has
three layers, line breaking preset, scheme and search, and Exact is the first scheme (section 4a,
decision 63); the settling need, ruled the same day: a document needing neither page numbers nor
footnotes is laid out once, recorded as technical debt (section 1); and the owner's
statement that one docket can hold several stories, each with its own chain of frames (section 1).
Ten more, all 2026-12-19, are
listed in section 1: the word "story"; no class before line one; the Exact class edges; sharing
in proportion; a lone word on a justified line; the two strengths of a line more or fewer; the
tie order; two builds of the breaker with a checker; the last layout flagged when it does not
settle; and the three kept answers with two softenings. Four last ones of that day: when the room
ends (decision 61); what "balanced" means (decision 31); all eight scheme questions with an exact
TeX match (decision 63); and the TeX scheme built once before rules number 1 is frozen (decision
69). And the
window's scale, ruled the same day: one window count is exactly one point, 50,800 guide units,
and everything new works in the guide's unit (section 3). And sixteen decisions needed before
Milestone 1, ruled the same day, each with its tech debt entry (section 1).
**Everything else here is proposed,** including the owner's requests of 2026-12-19 quoted below,
which are requests and not rulings.
It has had its second opinion from the other model family (W4), and three finding checkers then
tried to disprove that opinion. It has had no blind read. Nothing is built from it before he
rules.

The owner asked for this brief on 2026-12-19: "yes, write the text engine brief and where it
should go and how it gets stored and considered and all that on saves and reopens." Drafts 2 to
6 followed on his word the same day; section 15 says what each changed. Draft 7 was ordered by
the lead on his word "yes, start the redraft", after the second opinion came back.

It is the companion to `DISTRIBUTOR_BRIEF.md`, which is being redrafted beside this one. That
brief says who lands a line and how a line's width is found. This one says how a paragraph is
broken into lines of those widths, where the code for that lives, and what a saved file holds
about it.

Rules are cited by their guide names. The three plans are named by their file names, all in
`docs/plans/`: `TEXT_ENGINE_PLAN_2026-12-19.md`, `DISTRIBUTOR_PLAN_2026-12-19.md` and
`CONSOLIDATED_PLAN_2026-12-19.md`. A decision of the last is written "merged decision N", and a
worked example is named with the document it is in. "The seam sheet" is
`TEXT_SEAM_RULING_SHEET.md`.
"The review" is `docs/reviews/DISTRIBUTOR_TEXT_ENGINE_SECOND_OPINION_2026-12-19.md`, the second
opinion. "The checkers" are the three finding checkers who tested it; their verdicts reached this
writer in the lead's order of 2026-12-19 and are followed where they differ from the review.
Decision numbers here are this brief's own; a merged decision is always marked so. This brief
says **position** for a place in the text, and **slot** for where a line may stand, as the
distributor brief does (ruled 2026-12-20).

Where this brief says what the code does today, the source is named beside it; most such facts
in draft 7 come from the review, which read the code. This writer read no code and ran nothing.

## What changed in draft 7 and why

The second opinion kept the design: the distributor in Placement, the paragraph request with
its list of widths, and a breaker that works in whole numbers and never sees a font. It asked
for four contracts to be rewritten before anything is built: the search, the kept answers, the
ink rule (the distributor brief's), and saving and reopening. The checkers confirmed most of it.
In plain words, this draft:

- **Stops the search losing the only answer.** Draft 6 told two ways of reaching a break apart by
  three things. That is too few: two ways that differ only in how many hyphens they have ended
  in a row can lead to different futures. The search now keeps apart every difference that can
  change what is allowed later (decisions 53 and 54).
- **Lets a line end only where the measurer said it may.** Draft 6 let a line end at any space
  that follows a word, which would allow a break inside a word or at a no-break space. The
  letters' give is no longer a kind of space (decision 55).
- **Forbids a shortcut that can miss a perfect line** (decision 56), with a worked case.
- **Gives the true size of the search.** `TEXT_ENGINE_PLAN_2026-12-19.md`'s "90,000 at worst" was
  wrong. The work limit is now said to be unmeasured, and there are three limits, not one (decision
  36).
- **States the cost of stopping where the room ends.** The rule can set one word where two fit.
  That is on purpose, and the promise is now "the best within the request made", never "the best"
  (decision 61).
- **Bounds every number.** `TEXT_ENGINE_PLAN_2026-12-19.md` said a line costs at most about 100
  million. Its own limits allow 134 million, and some charges had no limit at all (decision 62). The
  test for the ceiling on badness is written so it cannot overflow.
- **Keeps apart things draft 6 ran together:** a line with no give, a search that gives up, and a
  line that is truly too wide (decision 58). A loose line is no longer called an overrun.
- **Rewrites saving and reopening as requirements.** The reviewer read the three saved forms and
  found draft 6's account wrong in ways that would break later saves and leave stale proofs. The
  checkers found it worse. Section 8 no longer picks a storage layout. It says what any layout
  must do, and leaves the layout to the owner and the save safety watch.
- **Says what a kept answer depends on, in full** (decision 27), in three kinds.
- **Says which limits are hard and which soft** (decision 59).
- **Makes one field list for the presets,** and says what presets cannot do (decisions 46 to 49).
- **Makes the first line follow no line** (decision 57). Today's host pretends a "normal" line
  came before it.
- **Answers the guide's four questions (A6) in one place, and walks one editing session (A7).**
  Draft 6 did neither.
- **Corrects its account of the sources,** and drops its claim that every original was read.
- **Repairs the decision table.** Rows 12 and 40 are mended, 38 is marked unused, and nineteen
  new decisions are numbered 51 to 69.
- **Records the owner's ruling of 2026-12-19** on decisions 51 and 52: "yes, the exact form with
  line_badness in Numbers".
- **Records his second ruling of that day: three layers.** "yes, rule the three layers and work TeX
  on paper now". A line breaking preset is numbers the author changes. A scheme is a swappable
  part that answers a fixed list of questions for the search. The search is fixed. Exact is the
  first scheme, and TeX was worked on paper to test the list (section 4a, decision 63).
- **Calls the second build of the breaker by its true standing.** Draft 7 first called it a
  proposal, since roster rule W1 names only Numbers, Record and the text seam; the owner then
  ruled it (decision 15), which goes beyond W1's three parts, so the roster is owed an amendment.
- **Takes in the TeX paper.** `docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md` found that the
  six questions did not hold. Section 4a now has its eight, proposed.
- **Records the settling need,** ruled the same day: a document that needs neither page numbers
  nor footnotes is laid out once, with no settling check, so observation laps are not run for
  every document.
- **Records that a docket can hold several stories,** each with its own chain of frames, and
  that a frame's title never reaches the engine. Whether a proof covers a story, a docket or the
  project is open.
- **Records the sixteen rulings needed before Milestone 1** (section 1): decisions 1, 5, 6, 9,
  12, 13, 28, 30, 36, 40, 41, 42, 53 to 56, 58, 59 and 60 are marked ruled, each with its tech debt
  entry. The fallback names are now the ruled spellings of the sixteenth ruling, and section
  10's list of differences is the ruled causes, fourteen then and seventeen since 2026-12-20.
- **Records the window's scale,** ruled the same day: the breaker's steps are guide units, the
  measurer makes its pieces in guide units, and the window's own move to the guide's unit is tech
  debt (section 3). It also records that no font's rise or fall is read anywhere today.
- **Records four final rulings of the same day:** decisions 61, 31, 63 (all eight questions) and
  69 (TeX built once, before rules number 1 is frozen). Profiles for other programs are
  recorded as an aim, not a design (section 4a).
  The roster and guide P3 are owed amendments (section 14).
- **Records ten more rulings of the same day** (section 1), and marks decisions 15, 27, 29, 35,
  44, 57, 58 (its lone-word row), 70 and 71 ruled, with the class edges in decision 51. The word
  is "story", as the code has it. Typing now gets a provisional layout that settles at a pause
  (section 6), and section 9a walks it.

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
  memory (`DISTRIBUTOR_PLAN_2026-12-19.md`, section 7, item 17).

So Verity has no text engine of its own in the gated code, and no rule for what happens to a
document's lines when the rules for breaking them change.

## 1. What the owner has said

- **Typst is retired** (above).
- **What the engine is for.** The owner, 2026-12-19: "we need a number for the width of the line
  and an equation on how to break up a paragraph based on how the widths of the words and it
  needs to be dynamic enough to account for irregular lines without losing fluency", and "How
  can we build it from the ground up to be flexible enough to do whatever we want it to?"
- **Fixed ground this brief keeps,** from his earlier rulings: the distributor lands the lines;
  an exact half rounds away from zero (N3), with the exact values at 30 and 45 degrees (N6);
  up to five laps; and Record's tests stay inside six seconds.
- **Up to five laps, and the order of stopping,** ruled 2026-12-10 (question 4) as "a round of
  five passes", as `docs/briefs/PLACEMENT_WORK_RULING_SHEET.md` line 75 records. By his ruling of
  2026-12-20 a round's pass is now called a lap; the quotation is kept as he said it. The run
  ends when it has settled, on the fifth lap too; else before it asks a question already asked;
  else after five laps. What stays proposed is what "settled" is judged over for a proof: a
  story, a docket or the project.
- **The settling need,** ruled 2026-12-19 (then called "the mark"): "Fine, but mark as tech debt
  because we should just be running extra passes for these use cases, I don't want to be doing it
  every time." A document's settling need is page numbers, footnotes, or neither. One whose need
  is "neither" is laid out once, with no check for settling, and its layout is settled by
  definition. The limit of five laps stays for a document that needs them: its extra laps, run
  only to see whether anything moved, are observation laps. The owner asked for this to be
  recorded as technical debt, "Observation laps run for every document".
- **Stories.** The owner, 2026-12-19: "A docket may own the text and group it, but it doesn't
  necessarily only have one. Multiple articles can appear in a docket so a few would be chained
  together but to the other one because they don't belong to them." So one docket can hold
  several stories, each with its own text and its own chain of linked frames, and chains never
  join. The distributor works one story at a time. The word is ruled: "story, keep it as the code
  has it".
- **Titles,** confirmed by the owner the same day: a title tied to a story is part of its text;
  a title tied to a frame is not part of the flow (section 3).
- **Ten rulings of 2026-12-19,** each written into the section named:
  1. **The first line** ("a"): in the Exact scheme line one has no class before it, so no
     neighbour charge applies to it. Today's code and TeX pretend a normal line came before; the
     TeX scheme keeps that (decision 57, section 4).
  2. **The class edges** ("A"): drawn on the strain itself, with no rounding (section 4a). The TeX
     scheme keeps TeX's 12 and 99. The edges are fixed in the scheme, not preset fields, for now.
  3. **Sharing spare room** ("A"): among the spaces, in proportion to each one's give. This
     replaces the ruling of 2026-12-10 (text seam questions 11 and 12) for equal shares. Numbers
     gains "share a length by weights"; equal sharing is the case of equal weights (decision 35).
  4. **A lone word on a justified line** ("A") is allowed (decision 58, section 6).
  5. **A line more or fewer** ("yes, rule both strengths"): "if possible" and "must" (decision
     44, section 4).
  6. **The tie order** ("yes, rule the tie order"), for the Exact scheme (decision 29).
  7. **Two builds** ("yes, build it twice with the checker, but mark them as tech debt to revisit
     and possible consolidate"): the search and the Exact scheme are built twice, with a checker
     (decision 15).
  8. **When a layout does not settle** ("yes, the last layout marked with what keeps moving")
     (decision 70, section 2a).
  9. **Kept answers, with two softenings** ("yes, rule it with both softenings") (decisions 27
     and 71, section 6).
  10. **The word** ("story, keep it as the code has it").
- **Four final rulings of 2026-12-19:**
  1. **When the room ends** ("A, but mark as tech debt to revisit on headlines"): a paragraph that
     can only be partly placed is broken as a whole, and the lines that fit are placed, so adding
     a frame never moves lines already there. In `docs/TECH_DEBT.md`: "Running out of frames is
     ruled without having been tried on headlines" (decision 61).
  2. **"Balanced"** ("A, but mark as tech debt to try balancing on headlines"): from rules number
     1 the saved value means a whole-paragraph break with the paragraph's own numbers for
     unjustified text; a heading is evened by the Headline preset's charges; no mapping keeps
     today's quarter-empty last line. A true balancing search is to be tried on headlines. In
     `docs/TECH_DEBT.md`: '"Balanced" does not yet balance' (decision 31).
  3. **All eight questions** ("yes, all eight questions with an exact TeX match"): the search is
     built with all eight scheme questions, so a scheme can match its original exactly, and the TeX
     scheme matches real TeX's breaks on a stated subset of ordinary paragraphs (decision 63).
  4. **TeX built once, before rules number 1 is frozen** ("yes, build TeX once before sealing,
     proved against real TeX"): after Milestone 1 and before rules number 1 is frozen, once,
     not twice, and proved by comparing its breaks with real TeX. A built second scheme tests
     the join of the eight questions before the search is frozen (decision 69).
- **An aim, not a ruling:** profiles for other programs (section 4a).
- **Sixteen rulings needed before Milestone 1,** all 2026-12-19, each with a tech debt entry in
  `docs/TECH_DEBT.md`, cited by its heading:
  1. **The full check** ("A for now, possible run at snapshots and saves later."): a landed result
     is checked in every build and on every path, including the one handing back a whole kept
     answer. Debt: "The full check runs on every layout".
  2. **The pieces** ("A, but we will revisit later, tech debt it"): boxes, glue, break points and
     tabs; a line ends only at a supplied break point; letter give is carried on the boxes
     (decisions 1, 13 and 55). Debt: "The pieces of a paragraph are ruled on paper".
  3. **Two parts** ("A, but revisit later, tech debt it"): the breaker may use Numbers alone; the
     measurer stays in the window for now (decisions 12 and 40). Debt: "The measurer is still in
     the window".
  4. **The window uses the breaker directly** ("A"): the guide's rule and the gate's list change
     together in one commit, and the breaker's answer still goes through the seam's check before
     anything is landed (section 7).
  5. **A line's cost** ("A"): in the Exact scheme, the square of the score plus the per-line
     charge, with the break's charge added once outside the square (decision 42).
  6. **The last line** ("A") (decision 28).
  7. **The searches** ("first fit and whole paragraph first, User choice."): those two for
     Milestone 1, chosen by the author; best fit waits until asked for; true balancing waits for
     the headline trial (decisions 5 and 6).
  8. **The comparison** ("yes, the list fixed beforehand, but tech debt it"): the causes of
     section 10, then fourteen. Debt: "The comparison of the old breaker with the new rests on a
     list made on paper". On 2026-12-20 the list gained three causes, making seventeen (section 10).
  9. **The fallback** ("yes, first fit with the six states, but tech debt it") (decisions 9, 30
     and 58; section 6). Debt: "A failed search starts again where it might have kept its work".
  10. to 12. **The search contract** ("yes, rule the search contract, but tech debt it")
     (decisions 41, 53, 54 and 56). Debt: "The search contract is ruled before the search has
     run".
  13. **The three limits** ("yes, rule the three limits, but tech debt it"), with provisional
     starting numbers (decision 36). Debt: "The search's limits are guesses".
  14. and 15. **Firm and soft limits; letters give nothing** ("yes, rule both, but tech debt it")
     (decisions 59 and 60). Debt: "Letters give nothing, and the firm limits are untried".
  16. **Names and `line_place`** ("yes, rule both, but tech debt it") (section 6). Debt: "The
     names an author is told are fixed before any state has been seen".
- **The window's scale** ("B now, A as the stated destination."): one window count is exactly one
  point, which is 50,800 guide units. Everything new, the breaker first, works in the guide's
  unit: counts are multiplied going in, which is exact, and answers are kept fine and turned into
  pixels only when drawn. The window's full move to the guide's unit, with real paper sizes, is
  the destination. It is tech debt, "The window has no stated scale" in `docs/TECH_DEBT.md`, to be
  done before the save is promised to anyone outside (section 3).
- **Ruled in the distributor brief the same day,** and touching this one: a line's reach against a
  picture uses the font's stated rise and fall, so the measurer must supply them (section 2a);
  a set gap that takes effect fixes the lines above it, and the rest is broken afresh (section 6);
  and a title belonging to a frame is its own box and never reaches the engine (section 3). See
  `DISTRIBUTOR_BRIEF.md`.
- **The badness.** The owner, 2026-12-19: "yes, the exact form with line_badness in Numbers". So
  a line's badness is one hundred times the cube of its strain, to the nearest hundredth, and
  never more than 10,000; Numbers gains the operation; and its rounding cause is `line_badness`
  (decisions 51 and 52).
- **Three layers.** The owner, 2026-12-19: "yes, rule the three layers and work TeX on paper
  now" (section 4a, decision 63). His reasons, in his words: "I think I want to be able to change
  the formula or setting to Tex or whatever other typesetting language does. We want to be
  deterministic and this is an important vehicle towards it." and "How can we build it so we can
  just keep adding profile that change to whatever the typesetter does, but we can still continue
  being productive now?"
- **These are requests, not rulings:** his words above on what the engine is for, and his words
  on presets in section 5a.

## 2. Decisions for the owner

Each line gives the recommended answer and the other choice. The reasons are in sections 3 to
9 under the same numbers. A decision whose answer moved in this draft says "changed in draft 7".

**How it works**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 1 | What is a paragraph to the breaker? | **Ruled, the owner, 2026-12-19: "A, but we will revisit later, tech debt it".** Tech debt: "The pieces of a paragraph are ruled on paper" in `docs/TECH_DEBT.md`. A list of four kinds of piece: boxes, glue, break points and tabs (section 3). A line ends only at a break point (decision 55). *Changed in draft 7* | Words and spaces | Whether languages without spaces, and anything set in a line, can ever be handled |
| 2 | What numbers does it work in? | Whole steps and exact ratios throughout. The breaker counts steps and does not know their size; the measurer says. Every rounding named (N3) | Strict doubles, as the guide's parts table has it for the text engine | Whether the same paragraph breaks the same on every machine; the parts table |
| 3 | How is a line judged? | By its strain: the shortfall over the give, as an exact ratio (section 4). The formula from strain to cost is decision 51. *Changed in draft 7* | By a count of words or of spaces | Every line break |
| 4 | Is what makes a paragraph good one table of named numbers? | Yes: line breaking settings (section 5) | Numbers inside the code, as today | Whether a newspaper, a magazine and a headline can differ by settings alone |
| 5 | Is the way of searching apart from the judging? | **Ruled, the owner, 2026-12-19: "first fit and whole paragraph first, User choice.".** Yes. First fit and whole paragraph are searches under one way of judging. Best fit is not built at first | Each way of breaking has its own idea of good | Whether changing how hard it looks changes what good means |
| 6 | Who chooses the way of searching? | **Ruled, the owner, 2026-12-19: "first fit and whole paragraph first, User choice.".** The author, for each paragraph, as today | The program | A value already saved in every paragraph: 0, 1 or 2 |
| 31 | What does the stored value 1, "balanced", mean from the first rules number on? | **Ruled, the owner, 2026-12-19: "A, but mark as tech debt to try balancing on headlines".** A whole-paragraph break with the paragraph's own numbers for unjustified text. A heading is evened by the Headline preset's charges. No mapping keeps today's quarter-empty last line. A true balancing search is to be tried on headlines (`docs/TECH_DEBT.md`, '"Balanced" does not yet balance'). *Changed in draft 7* | A search of its own; or a mapping that keeps today's free last line until the author moves the document | Every paragraph saved with that value. Existing headings may move |
| 35 | How is spare room shared between spaces and letters? | **Ruled for spaces, the owner, 2026-12-19 ("A"):** among the spaces in proportion to each one's give, replacing the equal shares ruled 2026-12-10 (text seam questions 11 and 12). Numbers gains "share a length by weights". How letters join in is open: proposed, the smooth case of the rule the author of TeX suggested, applied to the steps where letters change only in steps (section 4). *Changed in draft 7* | Letters first and nearly free, as the thesis built it and called a guess; or spaces first, as the host does | Justified text |
| 36 | What do the limits on searching count? | **Ruled, the owner, 2026-12-19: "yes, rule the three limits, but tech debt it".** Tech debt: "The search's limits are guesses" in `docs/TECH_DEBT.md`. Three published limits, kept apart: pieces in a paragraph, candidates kept, and work done. Work counts every line judged, every trial rejected, every extra try, every comparison of candidates and every scan a tab needs. Never time. Provisional starting numbers: work 2,000,000; pieces 100,000; candidates kept 50,000 (ruled as "ways kept"); to be measured before rules number 1 is frozen (section 6). *Changed in draft 7* | One limit on break points, as today | Which paragraphs fall back. Today's limit of 300 counts every space, so a paragraph of about 300 words meets it |
| 7 | What may give, beside spaces? | Hyphens, and a little give in the letters, as a bounded adjustment of its own, never as glue (decision 55). Its limit is hard. Two parts in a hundred either way is a starting value only; it is not shown to be safe for every face and size. How that give is drawn moves no break. *Changed in draft 7* | Spaces only | Narrow and odd-shaped lines. The thesis found it helps little in the narrowest columns |
| 8 | May the breaker leave a slot empty? | Yes, at a cost, when setting it would be worse than the gap. Skipping is a choice of its own in the search (section 6). Only where the next slot is wider; never in the repeating tail, never after the paragraph ends. Deferred until slivers are seen on a page. *Changed in draft 7* | No: every slot offered is filled | Slivers beside a picture or in an odd-shaped frame |
| 9 | When the search gives up | **Ruled, the owner, 2026-12-19: "yes, first fit with the six states, but tech debt it".** Tech debt: "A failed search starts again where it might have kept its work" in `docs/TECH_DEBT.md`. It says so with a fixed name and sets the lines by a fully stated fallback (decision 58). The limits are decision 36's. *Changed in draft 7* | It gives up silently, as today | Whether an author can tell that a paragraph was not set as asked |
| 10 | Which scripts first? | Latin, left to right, as the trial has it. Anything else is refused with a fixed name | Wait until more are built | What can be set on day one |
| 25 | In what order is a line's give spent? | By a numbered list in the line breaking settings that says which kinds of give may be used, and each one's limit, hard or soft (decision 59). Within what is allowed, the room is shared as decision 35 says. *Changed in draft 7* | One sum of all the give, with no order | Whether a rule for fitting a line can be read and checked |
| 26 | When are characters that hang past the edge counted? | A setting of three: not at all; after the breaks are chosen, which moves no break; or while they are chosen, which can. To start: while they are chosen | One fixed way | Whether hanging can change where a line breaks. The middle setting exists so an old document keeps its breaks |
| 41 | Is a line possible? | **Ruled, the owner, 2026-12-19: "yes, rule the search contract, but tech debt it".** Tech debt: "The search contract is ruled before the search has run" in `docs/TECH_DEBT.md`. Judged on the exact strain: from minus one up to the paragraph's tolerance. A line with no give is judged by the cases of decision 58, since it has no strain to compare. *Changed in draft 7* | Judged through the score, as TeX's code does | Which lines are allowed at all |
| 42 | Does the charge for breaking at a place go inside the square or outside it? | **Ruled, the owner, 2026-12-19: "A".** Outside, added once and not squared. It is Verity's own scale of charges: a TeX penalty cannot be copied across, since TeX squares a positive penalty. *Changed in draft 7* | Inside, as the paper has it for a positive charge | How dear a hyphen is on a loose line |
| 43 | Is ragged text judged in its own way? | **Ruled, provisional, the owner, 2026-12-20: "yes, rule ragged text at 3/10, but tech debt it".** Tech debt: "Ragged text is judged by a fraction nobody has seen" in `docs/TECH_DEBT.md`. Yes, by numbers of its own in the line breaking settings: a line that is not justified is judged by its shortfall over a fixed fraction of its width, its spaces neither stretching nor shrinking. Field 8, about 1/5 to 1, starting at 3/10 | By the same sums, using space that stretches backwards, as the paper does | Ragged and centred text |
| 44 | May the author ask for a line more or a line fewer? | **Ruled, the owner, 2026-12-19: "yes, rule both strengths".** Yes, saved with the paragraph, at one of two strengths, "if possible" or "must" (section 4). It is one more try. *Changed in draft 7* | No | A lone last line; a column that must end level; a heading that must fit |
| 45 | Are hyphens tried at once, or only when a first try without them fails? | Only when a first try fails, and the first try's tolerance is a setting of quality. The answer is then the best of the try that succeeded, not of every try. *Changed in draft 7* | Always at once | How often a paragraph is hyphenated |
| 28 | How is the last line of a paragraph judged? | **Ruled, the owner, 2026-12-19: "A".** Free to be short at no cost; scored as usual if it must be squeezed; and scored like any other line only where the author's alignment justifies the last line too. The last line that fits of a partly placed paragraph gets no free treatment. **Ruled, the owner, 2026-12-20: "B".** "Free" means unscored for falling short only. The last line is still classed by its spacing, and the charge for uneven neighbours still applies to it. *Changed in draft 7* | Like any other line | Every paragraph's last line. TeX gets this from space that stretches without limit, which Verity will not have |
| 29 | When two sets of breaks cost the same, which wins? | **Ruled for the Exact scheme, the owner, 2026-12-19: "yes, rule the tie order".** Lower total cost; then fewer lines; then, at the first break where the two differ, the one that breaks later in the text; then the earlier slot when a slot may be left empty; then the kind of break: space, typed hyphen, added hyphen, last resort (section 4). Used also when the search drops one of two equal candidates. *Changed in draft 7* | Whichever the search meets first; or draft 6's "fewer lines, then the longer first differing line", which can be read three ways | Whether two machines can ever differ |
| 30 | Is there always an answer? | **Ruled, the owner, 2026-12-19: "yes, first fit with the six states, but tech debt it".** Tech debt: "A failed search starts again where it might have kept its work" in `docs/TECH_DEBT.md`. Yes. A fallback always finishes (decision 58). An overrun, a line that one letter or one joined group is too wide for after last-resort breaks are tried, is set, placed and reported. Ink outside a line's reach is not an overrun; the distributor reports it as ink beyond the reach. A line that is only looser than the settings like is reported as loose, never as an overrun. *Changed in draft 7* | The paragraph is refused | Whether a paragraph can fail to set |
| 11 | Does the answer carry what is needed to draw, and what the distributor needs? | Proposed: yes. Each line's glyphs and where they stand, shaped once; and each line's actual ink above and below its baseline. Before breaking, the measurer also gives the font's rise and fall, so the distributor can set a line's reach (section 2a). Needed before any proof of the result is written, since the recommended proof is made from them (section 8). *Changed in draft 7* | No: each part that draws shapes the text again | Whether the page, a selection and an export can disagree |

**Where it lives**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 12 | One part or two? | **Ruled, the owner, 2026-12-19: "A, but revisit later, tech debt it".** Tech debt: "The measurer is still in the window" in `docs/TECH_DEBT.md`. Two crates. The breaker: whole numbers, no outside code, in the core, and it uses Numbers and nothing else. The measurer: reads fonts, uses the breaker, and may use outside code for shaping. *Changed in draft 7:* the row's cells are put back in line | One crate | Which lints and which rules on outside code apply to each |
| 40 | Where is the measurer at first? | **Ruled, the owner, 2026-12-19: "A, but revisit later, tech debt it".** Tech debt: "The measurer is still in the window" in `docs/TECH_DEBT.md`. It stays in the Windows host, so no outside code needs ruling into the core yet. *Changed in draft 7:* the row's cells are put back in line | Moved into the core now | When the ruling on outside shaping code is needed |
| 13 | Does the breaker ever see a letter or a font? | **Ruled, the owner, 2026-12-19: "A, but we will revisit later, tech debt it".** Tech debt: "The pieces of a paragraph are ruled on paper" in `docs/TECH_DEBT.md`. No. It sees boxes, glue, break points and tabs only. *Changed in draft 7:* tabs named | Yes | Whether the breaker can be proved without fonts |
| 14 | Is the stand-in kept? | Yes, as the test engine. One set of cases runs against it and against the real engine (S8). Letting it use the breaker changes the parts it may use, and needs the guide and the gate changed together. *Changed in draft 7* | Dropped once the real engine exists | What the tests of the door, placement and the window lean on |
| 15 | Is the engine built twice? | **Ruled, the owner, 2026-12-19: "yes, build it twice with the checker, but mark them as tech debt to revisit and possible consolidate".** The search and the Exact scheme are built twice, once by each model family, and must agree on every case before rules number 1 is frozen. A simple checker tries every set of breaks on small paragraphs. Recorded in `docs/TECH_DEBT.md` as "Two builds of the breaker". Later schemes are decided each time. The measurer, no. *Changed in draft 7* | Neither | Cost |

**What is saved, and what happens on opening**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 16 | Are the lines saved? | No. They are worked out again on opening. No grade and no reusable answer is saved either; only information for comparing may be (section 8). *Changed in draft 7* | Yes, as records | What a file holds (open ruling 6, first half) |
| 17 | Are the author's settings saved? | Yes: the way of searching, the alignment, the line breaking settings, and any hyphen the author put in. The language is on the base style and the project, as today, not on the paragraph | Some only | The file |
| 18 | Does the file record which rules set it? | Yes: one rules number for how text is set, as the author's setting. Each font used is known by a fingerprint of its file, and the version of the outside shaping code is known. The version used on reopening is kept apart from the one the document was made with. Where these live is open (section 8). *Changed in draft 7* | No | Whether a shift can be known |
| 32 | Whose is the rules number? | The author's. It is stored in the project, changed by a record, and undone like any change. One number for the project. A missing or damaged proof never changes it. *Changed in draft 7* | A note the program keeps | Whether moving a document to newer rules is an edit that can be undone |
| 37 | May the step that adds the rules number make older builds refuse newer files? | Yes, now, before any release to users. But today's readers do not all refuse cleanly: Record can open an earlier readable state instead (section 8). So that step must add explicit version handling, and no refusal name is promised until an older reader is shown to give it. A file from before that step opens and says so once. *Changed in draft 7* | No: older builds must open them | Every file saved after that step |
| 38 | *Unused.* No decision was ever given this number. It is kept empty so that no other number moves | | | |
| 19 | Does the file hold a proof of the result? | Recommended: yes, made from the finished positions actually drawn, page by page. No line and no glyph is saved. Draft 6's seven recorded facts of each line cannot prove that nothing moved. *Changed in draft 7* | Keep the seven recorded facts, and narrow the promise to "the recorded facts of each line agree" | Whether "nothing moved" can be proved on opening, and which pages moved |
| 33 | Where does the proof live? | **Open.** Section 8 gives what any place must do; the place is for the owner and the save safety watch. Draft 6's answer is withdrawn: in the native save it would break every later ordinary save, and in the host's journal it sits inside a sealed block and can be carried forward stale. *Changed in draft 7* | Among the records | Whether an older build can open the file; whether every later save still works |
| 34 | What of a save made while the layout is not settled? | No proof is written for what is not settled, any older proof of it is removed and never carried forward, and on opening it reads as unverified. Whether "settled", and the proof itself, are judged per story, per docket or per project is open (section 17). A document whose settling need is neither page numbers nor footnotes is settled by definition. *Changed in draft 7* | The last proof is kept | Whether a proof can ever be stale |
| 20 | When a file was set with older rules | The program keeps every released set of Verity's own rules, as a versioned description of the whole set with permanent cases for each number (section 8). A document goes on being set with the rules it was made with, until the author says to move it. Outside shaping code is held to a lesser promise: nothing moves without the author being told, page by page, and a changed shaping program is reported even when the lines agree. *Changed in draft 7* | Set it with the newest rules and report what moved; or keep every old version of the outside code too | Whether an old document can come back as it was; how much old code is kept |
| 39 | A file from a newer Verity, whose rules this program lacks | When the saved form is one this program knows and only the rules number is newer: it opens for reading, and says why it cannot be edited. A form it does not know goes to Record's version handling (decision 37). *Changed in draft 7* | It is refused | Sharing a file with someone on an older version |
| 21 | When a font is missing or has changed | The text is set with a stated substitute and the author is told, page by page. The result is unverified, never proved. *Changed in draft 7* | Refuse to open | Opening a document on another machine |
| 22 | Is the kept work of the breaker saved? | No. Kept answers are rebuilt | Yes | The file |
| 27 | After an edit, what is broken again? | **Ruled, the owner, 2026-12-19: "yes, rule it with both softenings".** Three kept answers: the measured pieces; a paragraph's breaks; where its lines landed. Each is reused only when everything that could change it is unchanged. They are the truth for what is saved, printed and proved, and must equal a layout with nothing kept. Softening one: the search resumes from the first break the change can affect. Softening two: a provisional layout while typing (decision 71; section 6). *Changed in draft 7* | Everything, every time; or draft 6's four things | Speed while typing; whether a kept answer can ever be stale |

**Presets and the settings page**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 46 | Is every rule for setting a text box a setting, with none fixed in the code? | Yes, within a stated limit: a preset can hold any combination of the published rules and settings the program understands. A new value needs no programmer. A new kind of rule may need new information, or a new method. *Changed in draft 7* | Some rules stay in the code | Whether a new house style needs a programmer |
| 47 | What is a preset? | A named set of those fields. The program ships some; an author can make, change, copy and share his own | Only the shipped ones | The settings page |
| 48 | When a preset is used, what does the document hold? | Its resolved numbers, the name it came from, and for each field whether it was set there or taken from the project. The values and the overrides decide the result, never the name. A later change to the preset does not reach into old documents unless the author says so. *Changed in draft 7* | A pointer to the preset | Whether a document opens the same on another machine or after a preset is changed |
| 49 | Where is a preset chosen? | To start, in two layers: the project, and a paragraph. Each field is either set there or taken from the project, and that difference is saved. A named style, a docket or a frame waits on a Document decision of its own, since Document allows only the base style today. *Changed in draft 7* | On the paragraph only | How much an author must set by hand |
| 50 | Do the distributor's choices sit in the same preset? | Yes: which band beside a picture, the least width, and how far a blocked line moves. Hold and grow stay on the docket, as the published words they are. Spill and filling a column wait, since both pull against "by the leading alone" | Two presets, one for breaking and one for fitting | Whether "the rules for this text box" is one thing to the author |

**What it must serve**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 23 | Finding a size that fits a frame | The engine can measure a paragraph at a size without setting it, so placement work can search for the size that fits. The measure is an estimate, never a bound (section 9). *Changed in draft 7* | Not provided | Headlines and fixed-size pieces |
| 24 | Filling a column to its bottom | A setting that adds space between paragraphs first, and between lines only if the author allows it | Not provided | Columns that end level; it bends "by the leading alone" |

**Added in draft 7**

| # | Question | Recommended | Other choice | What it touches |
|---|---|---|---|---|
| 51 | Which badness formula? | **Ruled, the owner, 2026-12-19: "yes, the exact form with line_badness in Numbers".** The exact form: one hundred times the cube of the strain, to the nearest hundredth, never more than 10,000. Numbers gains the operation. **The class edges, ruled the same day ("A"),** are drawn on the strain with no rounding (section 4a). Still proposed beside them: the exact test of decision 41 | TeX's whole-number steps, with its class edges at 12 and 99 | Every line's cost; which neighbours are charged |
| 52 | What is the rounding's cause called? | **Ruled, the owner, 2026-12-19, in the same words:** `line_badness`, in Numbers | `line_cost`, as `TEXT_ENGINE_PLAN_2026-12-19.md` and merged decision 3 had it | Numbers' list of causes, which is published |
| 53 | What makes two candidates different? | **Ruled, the owner, 2026-12-19: "yes, rule the search contract, but tech debt it".** Tech debt: "The search contract is ruled before the search has run" in `docs/TECH_DEBT.md`. Every difference that can change what is allowed after them or what it costs (section 4) | The position, the line number and the class, as draft 6 had it | Whether the search can lose the only answer that fits |
| 54 | When may line numbers be counted as one? | **Ruled, the owner, 2026-12-19: "yes, rule the search contract, but tech debt it".** Tech debt: "The search contract is ruled before the search has run" in `docs/TECH_DEBT.md`. Only once every remaining width is the same and no remaining rule tells line numbers apart | Once the list reaches its last entry, as draft 6 had it | Shaped frames |
| 55 | Where may a line end? | **Ruled, the owner, 2026-12-19: "A, but we will revisit later, tech debt it".** Tech debt: "The pieces of a paragraph are ruled on paper" in `docs/TECH_DEBT.md`. Only at a break point the measurer supplied. Glue never grants a break. The letters' give is carried on the boxes, not as glue | Also at glue that follows a box, as the paper's own pieces allow | Breaks inside words and at no-break spaces |
| 56 | May the search stop trying later ends early? | **Ruled, the owner, 2026-12-19: "yes, rule the search contract, but tech debt it".** Tech debt: "The search contract is ruled before the search has run" in `docs/TECH_DEBT.md`. Only when a proved lower bound on every later end is wider than the line. Until that proof exists, it does not stop | At the first end too long to shrink, as `TEXT_ENGINE_PLAN_2026-12-19.md` has it | Whether a perfect line can be missed |
| 57 | What line does line one follow? | **Ruled for the Exact scheme, the owner, 2026-12-19 ("a"):** none. Line one is never charged for being unlike a line before it. The TeX scheme keeps TeX's normal line before line one | A "normal" line, as the host seeds it today | The first line of every paragraph |
| 58 | Zero give, giving up, and overrunning | **Ruled, the owner, 2026-12-19: "yes, first fit with the six states, but tech debt it".** Tech debt: "A failed search starts again where it might have kept its work" in `docs/TECH_DEBT.md`. Kept apart, each with its own result, as the table in section 6. **Its lone-word row is ruled, the owner, 2026-12-19 ("A"):** a single word alone on a justified line is allowed. The other rows are proposed | One event, as draft 6 had it | What an author is told, and how a fallback finishes |
| 59 | Which limits are hard? | **Ruled, the owner, 2026-12-19: "yes, rule both, but tech debt it".** Tech debt: "Letters give nothing, and the firm limits are untried" in `docs/TECH_DEBT.md`. As the table in section 4: a space's shrink, the letters' limit, hyphens in a row, the loosest strain when set, and the published limits are hard; a space's greatest width is soft | All soft | Whether a stated limit can be passed |
| 60 | What gives between letters in the first build? | **Ruled, the owner, 2026-12-19: "yes, rule both, but tech debt it".** Tech debt: "Letters give nothing, and the firm limits are untried" in `docs/TECH_DEBT.md`. Nothing, until the letters' own adjustment is built. The loss is one of the differences listed before the host is switched | Build the letters' adjustment first | Narrow justified lines at Milestone 1 |
| 61 | When the room ends | **Ruled, the owner, 2026-12-19: "A, but mark as tech debt to revisit on headlines".** A paragraph that can only be partly placed is broken as a whole, and the lines that fit are placed, so adding a frame never moves lines already there. This can set fewer words than would fit. The promise is the best within the request made, never as much as fits (section 6). In `docs/TECH_DEBT.md`: "Running out of frames is ruled without having been tried on headlines" | Set as much as the room allows | The last frame of a held docket |
| 62 | Does every charge have an upper limit? | Yes: the break point's own charge, a charge for the last-resort break, and a limit on slots skipped before one line. Then one line costs at most 134,000,000 (section 4). **The ranges are ruled, provisional, the owner, 2026-12-20: "yes, rule the four ranges, but tech debt it"** (`docs/TECH_DEBT.md`, "The breaker's ranges are sizes chosen on paper"): a break point's own charge, 0 to 1,000,000; the last-resort charge, 0 to 1,000,000; a piece's charge, -1,000,000 to 1,000,000; every width, stretch, shrink and tab interval, nought to 2^37 units. The limit on slots skipped waits on decision 8. **For the first build the last-resort charge starts at its cap, 1,000,000, until it is set by eye: ruled, provisional, the owner, 2026-12-20, "yes, rule the ten settings, but tech debt it" (field 13; `docs/TECH_DEBT.md`, "The first build's line breaking settings are starting values nobody has seen")** | As `TEXT_ENGINE_PLAN_2026-12-19.md` has it, with some charges unbounded | Whether the total can be proved to fit |
| 63 | How is line breaking divided? | **Ruled, the owner, 2026-12-19: "yes, rule the three layers and work TeX on paper now"; and the same day, "yes, all eight questions with an exact TeX match".** The search is built with all eight questions. Three layers: preset, scheme and search (section 4a). Exact is the first scheme and the only one built for Milestone 1. The eight questions of `docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md`, which replaced the first six | One fixed way of judging | Whether another typesetter's way of judging can be added without touching the search |
| 64 | Do the line breaking settings name their scheme? | Proposed: yes, a field naming it (section 5, field 0) | The scheme is fixed for the program | The saved line breaking settings |
| 65 | May a preset be used with any scheme? | Proposed: no. Every preset belongs to one scheme, since its charges mean different things under each | Charges shared across schemes | The settings page; shared presets |
| 66 | What does a document hold about its scheme? | Proposed: it names its scheme. A build that does not know the name opens the document for reading and says so | Unknown schemes fall back to Exact | Sharing a file with an older build |
| 67 | How is a scheme added? | Proposed: by a new rules number that lists it. Old documents are untouched. It never touches the search, the distributor or the shape of a saved file | A scheme added without a rules number | Whether old documents keep their lines |
| 68 | How is a scheme proved? | Proposed: one set of cases every scheme must pass: the same answer on every run, every number in range, ties settled (section 4a) | Each scheme proved its own way | Whether a new scheme can be trusted |
| 69 | When is the TeX scheme built? | **Ruled, the owner, 2026-12-19: "yes, build TeX once before sealing, proved against real TeX".** After Milestone 1 and before rules number 1 is frozen, once, not twice, proved by comparing its breaks with real TeX. A built second scheme tests the join of the eight questions before the search is frozen | After Milestone 1, when someone asks | Whether rules number 1 can hold more than one scheme |
| 70 | What does the author get when a layout does not settle? | **Ruled, the owner, 2026-12-19: "yes, the last layout marked with what keeps moving".** For a document whose settling need is page numbers or footnotes, the last complete layout, flagged not settled, naming the reference or footnote that keeps moving and the pages it moves between. So each lap must be a whole usable layout (section 2a) | A refusal, as Studio's code does today | Every document whose page numbers or footnotes do not settle |
| 71 | What shows while the author types? | **Ruled, the owner, 2026-12-19, with decision 27: "yes, rule it with both softenings".** A provisional layout, which settles to the true best breaks at a pause or on leaving the paragraph (section 6). A save, a print or a proof waits for the true answer | The true answer at every keystroke | Typing speed; what the window shows |

Decisions 1, 2, 5, 12, 16 and 20 carry the rest. Of the new ones, 51 and 52 are ruled, and 53, 55
and 58 shape the breaker's interface and should come first.

## 2a. The guide's four questions (rule A6)

**What goes in the journal.** Only what the author chose, as records, as today: the text; each
paragraph's way of searching, alignment and line breaking settings, field by field, with
which fields are set there and which are taken from the project, the settings' scheme among
them (decision 64);
any hyphen he put in; and the one rules number. Moving a document to newer rules is one record,
undone like any other. No line, no piece, no grade and no kept answer is ever written. Whether a
proof of the result is saved, and where, is open (section 8); whatever its form, it is never a
record of a change, Undo never touches it, and it is never trusted.

**Where it rounds.**

- In the measurer: each advance, from the font's units to whole guide units, once, by a named
  rounding.
  Today the host cuts the fraction off with no name (`TEXT_ENGINE_PLAN_2026-12-19.md`, 1.1), which
  N3 forbids.
- In the measurer: each space's and each box's give, from the settings' fractions to whole steps,
  once, by a named rounding, before the breaker sees it.
- **The causes of those two roundings.** Ruled, the owner, 2026-12-20: "yes, rule scale and
  line_place, but tech debt it" (`docs/TECH_DEBT.md`, "The window's roundings borrow two causes
  that were named for other work"). A glyph's advance, from the font's units to guide units, and the
  space's give and the ragged give, from fractions to whole units, are rounded under `scale`.
  Places brought back from guide units to window counts are rounded under `line_place`. No new
  cause is made.
- In the breaker: the badness, to hundredths, nearest, an exact half away from zero. It is the one
  rounding in the judging. Its cause is `line_badness`, in Numbers (ruled 2026-12-19). The
  strain is never rounded.
- In the breaker's setting of a line: where each piece stands along the line, worked from the
  running total by the cause `line_place`, so no error builds up and the last piece ends exactly
  on the width.
- In the measurer: each font's rise and fall, read from the font and handed over before a
  paragraph is broken, and each line's ink above and below its baseline, from the font's units to
  whole guide units, by a named rounding. No font's rise or fall is read anywhere today: the
  window reads only a font's whole height.
- In the measurer, carried over from the window: the tab stops and a title's width, each a
  division with no name today, get named roundings (section 3).
- When the host draws today it uses bare whole-number divisions (`desktop/src/font/raster.rs`
  93-101, as the review read it). Under N3 those are roundings with no name. They are owed names
  before the drawn positions become part of any proof (section 8).
- Tab positions, if a stop falls between steps, need a named rounding of their own; the planner
  says where.
- A scheme other than Exact, such as TeX's steps, brings named roundings of its own (section 4a).
- The distributor's roundings are in its brief.

**What shows before it settles.** The breaker gives no part answer: a paragraph is broken, or it is
not yet. While a changed paragraph is being worked, the window may go on showing its lines from
before the change, as a quick answer (P3); that is never saved. During a drag or a live resize the
window shows a quick answer in free doubles and stores nothing until release (T4). Observation
laps are not run for every document. A document whose settling need is neither page numbers nor
footnotes is laid out once, and that layout is settled by definition (ruled 2026-12-19). Only a
document that needs them runs up to five laps, which, as ruled on 2026-12-10, end when it has
settled, on the fifth lap too; else before it asks a question already asked; else after five
laps. When it ends without settling, the author gets the last complete layout, flagged not
settled, naming the reference or footnote that keeps moving and the pages it moves between (ruled
2026-12-19, decision 70). So each lap must be a whole usable layout. Today's Studio code refuses
instead. While the author types, the window shows a provisional layout, flagged as provisional,
until the paragraph settles
at a pause or when he leaves it (decision 71, section 6). A fallback, a loose line
and an overrun each show as a finding on the paragraph. How a fallback and an overrun are shown is
ruled in section 9a.

**What its kept answers depend on.** Section 6 gives the three kinds and every input of each. In
short: a kept answer is used again only when every input it was made from is the same.

**What it hands the distributor** (decision 11). Proposed, each of the three:

- **Before breaking,** from the measurer: the font's stated rise above the baseline and fall
  below it, at the paragraph's size, so the distributor can set each line's reach before it asks
  for breaks. The distributor brief ruled on 2026-12-19 that the reach uses these stated numbers,
  not the actual letters on the line, so the measurer must supply them.
- **In the answer,** for each line: its actual ink above and below its baseline, so the
  distributor can report ink beyond the reach.
- **In the answer,** for each line: its glyphs and where each stands, shaped once (decision 11).

None of the three changes where a line breaks.

## 3. Boxes, glue and break points (decisions 1, 13 and 55)

- **A box** cannot be split. A word, or a piece of one. It may carry a small, bounded give of its
  own letters (decision 7): how far its letters may widen and narrow in all. That give never
  makes a position to break.
- **Glue** is a space with three numbers: its natural width, how far it may stretch, and how far
  it may shrink. It never closes up past nought.
- **A break point** is a position where a line may end, with a cost. Free at a space. Dear at a
  hyphen, which also adds the hyphen's width. Forced at the end of a paragraph. It is the only
  position where a line may end (decision 55). Where the author wants two words kept together,
  no break point is made. Two choices at one position that add or carry different material are
  two break points.

The measurer makes these pieces from the text and its fonts. The breaker works on the pieces and
never sees a letter. **What reaches the engine:** a title tied to a story is part of the
story's text and reaches the engine like any heading; a title tied to a frame is not part of the
flow, is its own box and never reaches the engine; the distributor brief, which ruled this on
2026-12-19, handles it. That is why the answer to
"is it the number of words or of spaces" is neither: it is where a line may break, and how much give
it has.

A language with no spaces has break points and no glue between words. A picture set in a line
is a box. Neither needs a new kind of piece.

**A tab is a fourth kind.** Its width depends on where it falls on the line, which no box and
no glue can say.

**Steps.** Every number the breaker sees is a whole count of steps, and under the window's scale
ruled on 2026-12-19 ("B now, A as the stated destination.") a step is one guide unit. The breaker
itself still does not depend on the size of a step.

**What was found in the window today.** It stores plain counts in `Length`: a page is 640 by 840,
and a 14-point font is 14. Its engine works in steps of 1/10,240 of a count and returns line stops
by the named rounding `line_place`. A glyph's advance, the tab stops and a title's width are each
worked by a division with no name. The old breaker scores lines in floating-point numbers.

**What the ruling means here.** One window count is exactly one point, 50,800 guide units. So:

- the measurer makes its pieces in guide units, and the window's 1/10,240 sub-step goes;
- a window count going in is multiplied by 50,800, which is exact; answers are kept in guide
  units and turned into pixels only when drawn;
- each division with no name that is carried over, the advance, the tab stops and a title's
  width among them, gets a name under N3;
- the range proof for the exact cube is in guide units (section 4);
- the comparison of the old breaker with the new must expect differences from the old one's
  floating-point scoring and its coarser steps (section 10);
- the window's own move to the guide's unit, with real paper sizes, is tech debt, "The window has
  no stated scale" in `docs/TECH_DEBT.md`, to be done before the save is promised to anyone
  outside.

**Worked examples.** Every worked example in this brief counts in steps, read as guide units, not
window counts. The examples of `TEXT_ENGINE_PLAN_2026-12-19.md` are owed the same statement.

## 4. Judging a line (decisions 2, 3, 7, 25, 26, 51 and 53 to 59)

For a line that must be `W` wide:

- its **natural width** is the sum of its boxes, the natural width of its glue, and the width a
  break adds if taken there;
- its **shortfall** is `W` less the natural width;
- its **give** is the sum of its glue's stretch if the shortfall is above zero, or of its glue's
  shrink if below, together with its letters' give, each pool counted at no more than its hard
  limit;
- its **strain** is the shortfall over the give.

A strain of nought is a perfect line. A strain of one is a mark on the scale: the spaces are
stretched by the whole of their stated give. It is not a stop. A strain below minus one cannot
be set: the line is too long to shrink.

**An example.** A line 200 wide holds five words that come to 150, and four spaces of 10 that
may each stretch 5 or shrink 3. Natural width 190. Shortfall 10. Give 20. Strain one half.

A line with one space must take the whole shortfall in that one space. That is why narrow lines
set badly, and why decision 7 allows other things to give.

**Hard and soft limits** (decision 59). Ruled, the owner, 2026-12-19: "yes, rule both, but tech
debt it" (`docs/TECH_DEBT.md`, "Letters give nothing, and the firm limits are untried"). A **firm**,
or hard, limit is never crossed in any state: the shrink of spaces and letters, letter stretching,
and the line's edge. A **soft** limit is crossed only when no legal answer exists or the author
asks "must", and then only to the forcing limit: a space's stretch, and the loosest allowed line.
Leftover give is shared among the sources that still have room. The rows below not named in the
ruling are proposed.

| Limit | Kind | What happens at it |
|---|---|---|
| A space's least width (its shrink) | Hard | A line that needs more is not possible |
| A space's greatest width (its stretch) | Soft | It marks a strain of one. A line may stretch past it unless the loosest strain allowed is set. The host today has no limit at all |
| The loosest strain allowed, when the settings set it | Soft | A looser line is not chosen in the ordinary search; it may be crossed only when no legal answer exists, or when the author asks "must", and then only to the forcing limit |
| The letters' limit, each way: their shrink and their stretching | Firm | Never crossed in any state. When the letters reach it, the rest of the room goes to the sources that still have room, and the line is scored by what can be drawn. In the first build letters give nothing: the pieces keep a place for letter give, set to nought |
| The line's edge | Firm | Never crossed, except by an overrun: a single letter or joined group too wide for the line |
| Most lines in a row ending in a hyphen | Hard | A set of breaks over it is not allowed; it is not merely charged |
| Fewest letters before and after a hyphen | Hard | No break point is made there |
| The tolerance of a try | Hard for that try | The next try, or the fallback |
| The limits on pieces, candidates and work | Hard | A named fallback (section 6) |
| A shortfall, a give or a running sum past its published range | Hard | A refusal with a fixed name, or that one line ruled out |

**Judging the paragraph.** A line's cost rises steeply with its strain, so one very loose line
costs more than three slightly loose ones. To the lines' costs are added a charge for a hyphen,
for hyphens on lines that follow each other, for a tight line beside a loose one, and for a
slot left empty (decision 8). The best set of breaks has the lowest total. "Best" always means
best within the request made: the search that succeeded, its allowed breaks, the widths it was
given, and its rules. It never means best of every possible setting (section 6).

**An overrun** is a line that one letter, or one joined group of letters, is too wide for,
measured by advance, after last-resort breaks have been tried. It is set, placed and reported.
Ink that reaches outside a line's reach is not an overrun; the distributor reports it as "ink
beyond the reach". A line that is only loose is not an overrun either.

**Irregular lines.** `W` is the width of that line, read from the distributor's list. The
judging of a line does not change. The search does. The paper says that with lines of different
widths a candidate break must be kept apart for each line number it could fall on, or the best
set of breaks can be missed (source 10, lines 1878 to 1885). TeX's first version kept one
candidate for each place and missed settings that were possible; it was written again for that
reason (lines 3101 to 3111).

**What makes two candidates different** (decision 53). A **candidate** is one way, found so far,
of reaching a break point with every line before it chosen. The search keeps the cheapest
candidate at each break point, separately for every difference that can change what is allowed
after it or what it costs. Those differences are:

- the break itself: its position in the text and, where two choices at one position add or
  carry different material, which choice;
- the next slot in the list of widths, which is the line number while the widths still differ;
- the class of the last line set; before line one there is none (decision 57);
- how many lines in a row have ended in a hyphen. Where there is no limit on that (a limit of
  nought), the search must still know whether the last line ended in a hyphen, while there is a
  charge for hyphens on following lines;
- anything the break carries onto the next line;
- whether a line more or fewer is still asked for (decision 44).

Two candidates may be counted as one only when every way on that is open to one is open to the
other at the same added cost. Each candidate also keeps its count of lines and its route, since
ties, the answer and stopping where the room ends all need them.

Draft 6 knew a candidate by three things only: its place, its line number and its class. The
plan already kept the hyphen count (its section 4.3); draft 6 left it out, and that loses
answers. A case, confirmed by the checkers: two ways reach a hyphen at the same place, on the
same line, in the same class. The cheaper has ended two lines running in hyphens, the other only
one. The limit is two. If the next line can only end in a hyphen, only the dearer way can go
on. A search that kept only the cheaper would find no answer there.

**When line numbers count as one** (decision 54). Only once every remaining width is the same,
and no remaining rule tells line numbers apart (the paper, lines 2191 to 2200). For widths of
100, 100, 40, 100, 100 and so on, the first two being equal shows nothing: line three still
matters. Once the list has passed its last different width, all later line numbers count as
one. That is the distributor's "the last width repeats", and it is why a plain frame costs no
more than today. While a line more or fewer is asked for, counts stay apart throughout.

**The size of the search.** The paper says the number of candidates can "substantially exceed"
the words in a line, that the tolerance should then be set low, and that set too low nothing fits
the shape at all. Its text set in a circle needed a tolerance of two. The review gives a bound,
which the checkers confirmed as a ceiling for a search with no early stop and no empty slots.
With `n` break points and `P` stages in the list of widths (a stage is a width that differs from
the next; the repeating tail is one stage), the lines judged are at most `n` plus the sum, over
each break point `i` before the last, of the smaller of `i` and `P`, times the break points after
`i`. For 300 break points:

| Widths | At most, lines judged |
|---|---|
| One width throughout | 45,150 |
| Up to 25 stages | 1,034,150 |
| A different width on every line | 4,500,250 |

These are ceilings, not what ordinary text will do. `TEXT_ENGINE_PLAN_2026-12-19.md`'s "90,000 at
worst" is wrong. The checkers count a realistic hard case, 25 widths with up to 60 break points on a
line, at about 357,630. On top of the judging, each line judged may meet up to 40 pairs of earlier
class and hyphen count (four classes, a hyphen limit of nine), and keeping candidates costs memory.
So the claim that the new search is cheaper than today's even at its worst is withdrawn. Nothing was
timed. The work limit's number has only a provisional start, 2,000,000 (section 6).

**A formula to start from.** TeX judges a line in whole numbers only. Its author says in the
source that every copy must use precisely the same steps, because they decide where lines break
(source 1, file lines 27115 to 27146). Read from that source:

- **TeX's badness.** Take the shortfall and the give, both whole numbers. No shortfall: 0. No give:
  10,000. Otherwise form a ratio scaled by 297, with two guards so that no product overflows.
  A ratio above 1,290 gives 10,000. Otherwise the answer is the ratio cubed, divided by 262,144
  and rounded. That is about 100 times the cube of the strain.
- **Tightness.** A stretched line is very loose above a TeX badness of 99, loose from 13 to 99, and
  decent up to 12. A squeezed line is tight above 12. A charge is added when neighbouring lines
  are more than one class apart. It is added outside the square, as TeX does (ruled 2026-12-20).
- **A line's cost.** A fixed charge for each line is added to that badness and the sum is
  squared; if the sum reaches 10,000 the square is replaced by 100,000,000. The break's own
  charge is then added, squared if it is positive, and a charge for two hyphenated lines in a
  row.
- **Whether a line is possible is judged before those charges are added.**

TeX's class edges, its scale of charges and what it does in an emergency are each more exact
than this summary. Verity's choices below are its own and are named as such.

**Where the paper differs from TeX's code** (source 10). The paper judges whether a line is
possible on the strain itself: from minus one up to a tolerance. Where a line has no give, its
strain has no value, and the paper scores it as infinitely bad (lines 428 to 430); Verity's own
treatment of that case is decision 58. The paper puts a positive charge for a break inside the
square; a charge below nought has a different formula (lines 494 to 504). Its classes of
tightness are edges on the strain, at one half and at one. TeX's 12 and 99 come near those edges
but are not the same: at a strain of exactly one the paper's edge calls a line loose, while TeX
gives it a TeX badness of 100 and calls it very loose; and a strain just over one half can still get
TeX's badness of 12. A change of class can add the neighbour charge, 3,000 at its starting
value, which matters far more than the small difference in score.

**The formula is ruled** (decision 51). The owner, 2026-12-19: "yes, the exact form with
line_badness in Numbers". It is the paper's definition, not TeX's whole-number steps above: one
hundred times the exact cube of the strain, an exact ratio, rounded once to the nearest
hundredth, and never more than 10,000. Under the three layers it is the Exact scheme's answer
to the question "its score" (section 4a). The reasons it was recommended follow. The review
recommended the exact cube, chosen together with the
exact class edges and the exact test of what is possible, and keeping a break's charge outside the
square, added once. It worked `TEXT_ENGINE_PLAN_2026-12-19.md`'s examples A to E both ways; every
row reproduces, and the two ways prefer the same whole-paragraph answers in C and D, which does not
show that they always agree. In `TEXT_ENGINE_PLAN_2026-12-19.md`'s heading example, shortfalls of 9
and 18 in a width of 134 get exact badnesses of 0.03 and 0.24, and TeX gives both nought: the exact
form can tell the more even heading, the coarser one leaves it to the tie order.

**Does the exact cube fit?** When the shortfall and the give are each at most 2 to the power 37
steps, their cubes are at most 2 to the power 111, and 10,000 times the cube of the shortfall is
below 2 to the power 125. That is inside Numbers' signed 128-bit working (N2). The steps are
guide units (section 3), so 2 to the power 37 steps is about 954 metres. Four things must be held:

- **The ceiling test is written so it cannot overflow:** the badness is 10,000.00 when the cube
  of the shortfall is at least 100 times the cube of the give. Written instead as "10,000 times
  the cube of the shortfall against 1,000,000 times the cube of the give", the second product
  can pass 128 bits.
- **A limit on the line's width alone is not enough.** The give of many spaces and letters can be
  larger than the width. So the published limit is on the shortfall and the give themselves, and
  on every running sum, tab position, carried width and product used in sharing out.
- **The settings' fractions become whole steps in the measurer,** by a named rounding, before the
  breaker sees them; otherwise the products before that point would need their own proof.
- **A candidate line past a limit is ruled out on its own.** It does not make the paragraph fail.

A cubed ratio cannot be held in Numbers' published `Ratio` (N4). The operation works in 128-bit
working values and hands back only the rounded badness and its loss. As ruled on 2026-12-19,
the operation is added to Numbers, and its rounding cause is `line_badness` (decision 52). Its
contract must be narrow and proved, with cases of its own, since Numbers' public face is
published.

**The size of a line's cost** (decision 62). `TEXT_ENGINE_PLAN_2026-12-19.md` said one line costs at
most about 100 million. Its own limits (its section 3.1) allow more. With badness at most 10,000 and
a line charge at most 1,000, the square is at most 121,000,000. The break's own charge, the charge
for hyphens on following lines and the neighbour charge add at most 1,000,000 each. The neighbour
charge, like the break's own charge, is added outside the square, as TeX does (ruled 2026-12-20).
A lone last word
adds at most 10,000,000. So one line costs at most **134,000,000**, which is 1.34 million million
ten-thousandths, and each slot left empty before it at most 10,000,000 more. That holds only if
every charge has an upper limit, and `TEXT_ENGINE_PLAN_2026-12-19.md` leaves three gaps: a break
point's own charge has no upper limit; the last-resort break has no charge field at all; and several
empty slots may be skipped before one line. Draft 7 closes all three: the break's own charge is
capped like the hyphen charge, the last-resort break gets a charge field with the same cap, and the
settings limit how many slots may be skipped before one line. **Ruled, provisional, the owner,
2026-12-20: "yes, rule the four ranges, but tech debt it"** (`docs/TECH_DEBT.md`, "The breaker's
ranges are sizes chosen on paper"). A break point's own charge runs from 0 to 1,000,000, and so
does the last-resort charge. A piece's charge runs from -1,000,000 to 1,000,000, so that a scheme
may reward a break; the Exact scheme declares nought upward. Every width, stretch, shrink and tab
interval runs from nought to 2^37 units. The cap on slots skipped is not set and waits on
decision 8.
A paragraph's total is then bounded by
its count of lines and of skipped slots, each under a published limit; ten thousand lines fit in 64
bits. The total is added with checked 128-bit adding. An overflow is never turned into a ceiling,
since that would invent ties. The total is kept apart from Numbers' published 18-digit decimal
limit.

**Running sums.** The paper keeps the width, the stretch and the shrink as sums from the start
of the paragraph, and finds a line's totals by taking one sum from another. This brief does the
same. A tab breaks that: its width depends on where it lands, so a line with a tab cannot be
summed by taking away. The planner must say how a tab is handled, and count any scan a tab needs
as work.

**Where a line may break** (decision 55). A line may end only at a break point the measurer
supplied. Glue alone never grants a break. The paper lets a line end at glue that follows a box
(lines 331 to 349), but that rests on how its own pieces are laid out, with charges that forbid a
break placed wherever one is not wanted. Verity's pieces are laid out differently: a no-break
space is glue with no break point after it, and must stay unbreakable.

The letters' give is not glue either. `TEXT_ENGINE_PLAN_2026-12-19.md` made it glue of no natural
width that could shrink (its section 1.3), but its own section 1.2 lets glue shrink only down to
nought, so such glue could not shrink at all. And a gap between every pair of letters would be a
candidate place, which multiplies the work. So the letters' give is carried on the boxes, as section
3 says.

The small rules the review asked to be stated, left to the planner and now ruled (below).

| Case | The rule |
|---|---|
| Several spaces in a row | One break point, after the last of them (`TEXT_ENGINE_PLAN_2026-12-19.md`, 1.3). Today two spaces in a row can be parted across lines |
| Spaces on either side of a break that is taken | They take no room: dropped at the end of the line and at the start of the next (`TEXT_ENGINE_PLAN_2026-12-19.md`, 1.2) |
| Where the dropped spaces are in the text | The measurer keeps their byte ranges, so selecting, copying and reading aloud still find them (S2) |
| Where the caret may stand | At every place in the text, including after a dropped space. Drawing it is the window's affair. Today one page unit is kept for it, so a line that fits by that unit will break differently (`TEXT_ENGINE_PLAN_2026-12-19.md`, 1.4) |
| An empty paragraph | One line with no pieces, ended by its forced break. Confirmed by the ruling below |
| A forced break | Always taken. At the end of a paragraph only, until Document allows a line separator; today it refuses one (`TEXT_ENGINE_PLAN_2026-12-19.md`, 1.3) |

**Ruled, the owner, 2026-12-20: "yes, rule the small rules, but tech debt it".** Tech debt: "The
breaker's small rules leave out line breaks inside a paragraph and settable tabs" in
`docs/TECH_DEBT.md`. The rules are those of the table above, with no room kept for the caret and
the empty paragraph confirmed. For tabs they are those of section 2.1, A5, of
`docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md`.

**May the search stop trying later ends early?** (decision 56). `TEXT_ENGINE_PLAN_2026-12-19.md`
suggests trying ends from a start until a line becomes too long to shrink, then stopping. That is
safe only if every later end must be at least as wide, at its narrowest, as the one that failed.
Verity does not require that, and the paper itself requires a limit on narrowest widths before
taking this saving (lines 2075 to 2088 and 2303 to 2309). **A compulsory case, confirmed by the
checkers:** a line 10 wide; a box 9 wide; a hyphen point that adds 2 if taken; then a box 1 wide.
Ending at the hyphen makes 11, too wide. Leaving the hyphen untaken and taking the next box makes
exactly 10. A search that stopped at the failed hyphen would miss a perfect line. So the search
stops trying later ends from a start only when a proved lower bound on every later end is wider than
the line, leaving out material that appears only at the break being tried. Until that proof exists,
it does not stop. Hanging marks, a break's "width if not taken", and tabs need particular care in
that proof.

Three things in TeX's steps must be changed or added:

- **The running total has no guard in TeX.** Each line's cost is guarded; the sum is not. Verity
  guards it, as above.
- **TeX's last line is free only by a trick** (decision 28). It ends every paragraph with space
  that stretches without limit, so any last line counts as perfect. Verity has no such space
  and states the rule for a last line. Only the paragraph's true last line is free.
- **Ties** (decision 29). TeX has two rules in two places: among candidates at one point a later
  one wins, and at the very end the first one wins. Verity has one order.

**The tie order** (decision 29). Ruled for the Exact scheme, the owner, 2026-12-19: "yes, rule
the tie order". When two sets of breaks, or two candidates, are compared:

1. the lower total cost wins;
2. then the one with fewer lines;
3. then, at the first break where they differ, the one that breaks later in the text;
4. then the earlier slot, when a slot may be left empty;
5. then the kind of break, in this order: a space, a typed hyphen, an added hyphen, a last-resort
   break.

The same order is used when the search drops one of two candidates of equal cost. Draft 6,
`TEXT_ENGINE_PLAN_2026-12-19.md` and `CONSOLIDATED_PLAN_2026-12-19.md` said "the longer first
differing line", which could mean more text, a greater natural width or a greater width once set,
and justified lines can all end the same width. Comparing two long routes can itself be costly; it
is counted as work.

One of TeX's habits is not recommended: it keeps its sums as differences between neighbours,
which its author did for a 32-bit machine.

**The first line** (decision 57). Ruled, the owner, 2026-12-19 ("a"): in the Exact scheme the
first line of a paragraph has no class before it, so no neighbour charge applies to it. The
host's search today starts as if a "normal" line came before the first, so it can charge the
neighbour amount, 3,000, to an unusually loose first line (`desktop/src/font/composition/breaks.rs`,
as the review read it), and TeX does the same. The TeX scheme keeps that.

**Hyphens only on a second try** (decision 45). The paper says the first try's tolerance is a
limit of quality, and hyphenating made no difference to the time worth counting. On one book of
5,526 paragraphs only one in twenty needed the second try, and 2.6 in a hundred lines ended in a
hyphen (lines 2388 to 2452). The paper also says that this way can miss a cheaper set of breaks
that uses hyphens (lines 2310 to 2333). So the answer is the best of the try that succeeded.

**The charge for a tight line beside a loose one** is about the contrast between neighbours. It
is not what keeps a paragraph even, and the paper's authors doubt its worth (lines 2023 to 2026).
It stays as a number in the line breaking settings, which may be nought.

**Ragged and centred text** (decision 43). The paper builds both from the same pieces by using
space that stretches backwards, and then says ragged text really wants a way of judging a line
of its own (lines 656 to 668 and 1280 to 1293). This brief gives it numbers of its own and
does not ask the breaker to take stretch below nought.

**A line more or a line fewer** (decision 44). The paper lets a paragraph be asked for one line
more or fewer than the best, and uses it to cure a lone last line and to make columns end level
(lines 2027 to 2048). It serves decisions 23 and 24. Ruled, the owner, 2026-12-19: "yes, rule
both strengths". Asking for one has two strengths, and the strength is saved with the paragraph.

- **"If possible."** When the asked count cannot be had within the settings' limits, the paragraph
  keeps its ordinary breaks, and the author is told at the paragraph.
- **"Must."** The search may go past the settings' limits, up to a separate forcing limit, which is
  new preset fields. It spends give in a stated order: the spaces first; letter spacing left out
  until its limits are settled; then one more hyphen than usual. It chooses the best forced
  answer by the same score and tie order, and never goes past the line's edge. Past the forcing
  limit even "must" fails, and says so. Every forced paragraph is flagged on the page and listed
  with how far it went.

Either strength is one more try, which the scheme's question on tries provides for (section 4a,
question 6). The search first finds the ordinary best count, then seeks the asked count. Counts are
kept apart throughout, so line numbers are never counted as one while it is in use. A forcing try
relaxes the hard limits of decision 59 only up to the forcing limit; an ordinary try never does.

**Sharing spare room among the spaces** (decision 35). Ruled, the owner, 2026-12-19 ("A"): spare
room on a line is shared among its spaces in proportion to each one's give. This replaces the
ruling of 2026-12-10 (text seam questions 11 and 12) for equal shares. Numbers gains an operation,
"share a length by weights"; equal sharing is the case of equal weights. Each place along the line
is taken once from the running total, to the nearest, under the existing named rounding
`line_place`. How the letters join in is still open.

**Give in the letters** (decisions 7 and 35). A second engine, pdfTeX, lets the letters
themselves widen or narrow a little. Its author's thesis (source 11) keeps that give in running
totals of its own, apart from the spaces', with its own limit. As built, the letters' give is
spent first and costs nothing in the judging; the thesis calls that a guess. The author of TeX
suggested a rule instead: make the larger of the two shares, each taken as a fraction of its own
pool, as small as it can be (lines 4194 to 4219). Simple sharing in proportion is that rule when
the letters may change by any amount. When they may change only in steps, the rule picks among
the steps, and the answer can differ. **An example, from the source's own numbers:** a space pool
of 500, a letter pool of 200, and 100 to add. Shared in proportion, the letters take about 28.57.
If the letters may change only by 0, 50, 100 and so on, 50 would already use a quarter of their
pool, against a fifth of the space pool if the spaces took all 100; so the rule gives the letters
nought and the spaces all 100. The difference can move a break.

Its usual limit is two parts in a hundred either way (section 16, sources 4 and 5). The thesis
reached that figure by showing samples to readers: most did not notice widening even when told
of it, and eight in a hundred looked bad (source 11, lines 3993 to 4041). That supports trying a
little widening. It does not show that two in a hundred is safe for every face, size and reader,
so it is a starting value only. The thesis reports no counts of hyphens or loose lines. The
amount is in thousandths of a font's average letter width, so one letter may change more than
another. The thesis used steps of five and ten thousandths; one is the least. Its manual says
that more than two in a hundred "should be justified by a typographically trained eye", that the
limits may not change inside one paragraph, and that widening is weighed while the paragraph is
broken, so it changes where lines break. This brief takes the same shape: a pool of its own, with
a hard limit in whole thousandths, in the line breaking settings.

**The limit binds sooner than `TEXT_ENGINE_PLAN_2026-12-19.md`'s example shows.** In
`TEXT_ENGINE_PLAN_2026-12-19.md`'s example E a space takes 2.25 and the letters 15.75. But 15.75 of
a letter width of 170 is about 9.26 in a hundred, where the starting limit of two in a hundred
allows 3.4. Example E proves proportional sharing only for its generous numbers. When the letters
reach their hard limit, the rest goes to the pools still allowed to give, the line is judged by what
can be drawn, and each place is worked by the named running rounding `line_place`.

**Widening or spacing is a choice of drawing.** The thesis lets the same give be drawn two
ways: by widening each letter, or by leaving the letter as it is and adding the room beside it.
The breaks are the same either way (source 11, lines 2992 to 3020). The author of TeX preferred
the second.

**What it does not do.** In the narrowest columns the thesis found it often changes nothing,
and giving each letter its own factor gained little and made lines differ in darkness. This
brief leaves letter-by-letter factors out.

**The first build** (decision 60). The letters' own adjustment comes as a step of its own (step
L1 of `CONSOLIDATED_PLAN_2026-12-19.md`), before the first rules number. Until then, recommended,
the letters give nothing. The host gives its letters a little today, so its narrow justified
lines may set looser in the meantime; that is listed as a known difference before the host is
switched. Merged decision 14 had the letters as ordinary glue for that first build; decision 55
forbids it.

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
strictness. The line breaking settings should state the order in the same form,
each limit hard or soft.

## 4a. Three layers: preset, scheme and search (decisions 63 to 69)

**Ruled.** The owner, 2026-12-19: "yes, rule the three layers and work TeX on paper now". Line
breaking has three layers.

- **A line breaking preset** is a set of numbers an author can change on the settings
  page (section 5a).
- **A scheme** is a swappable part that answers a fixed list of questions for the search.
- **The search** is fixed. It walks the break points, keeps the candidates apart (decision 53),
  counts work against the limits (decision 36), stops where the room ends (decision 61) and
  finishes a fallback (decision 58). It changes only with a new rules number.

**Exact is the first scheme,** and the only one built for Milestone 1. TeX was worked on paper to
test the list of questions, in `docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md` ("the scoring
paper"), which has reported and been checked. The six questions first proposed did not hold:
TeX drops a start without proof, signs its charges, changes more than a threshold from try to
try, remembers different things about earlier lines, and settles ties its own way (the scoring
paper, section D).

**The questions a scheme answers.** The scoring paper's final list (its section E1). All eight are
ruled in (2026-12-19); the wording of each is the scoring paper's.

1. **Can this line be set on this try?** Yes; no; or "stop considering this start". The third
   answer is a command with a known cost: a scheme that gives it may miss a line that fits, as
   TeX does in the brief's compulsory case of the box 9, the hyphen of 2 and the box 1. The Exact
   scheme never gives it. Under Exact, any early stop is the search's own, and only with a proof
   (decision 56).
2. **Its score,** worked from the line's give, including any give a try adds.
3. **Its class,** also for a line that question 1 refused but the fallback kept, since that class
   is recorded and charges the next line.
4. **How the score and the break's signed charge combine** into one cost: for a positive, a
   negative and a forced charge.
5. **The charges for earlier lines and for the last line:** unlike neighbours, hyphens, and the
   last line, reading only what question 7 says is remembered.
6. **The tries and the fallback:** for each try, its threshold, which kinds of break point it
   allows, any give it adds to every line, and what counts as success; and, when the last try
   fails, which of the ways the search provides then runs. Under Exact that is the fallback:
   setting the lines by first fit (guide section 2, ruled 2026-12-20).
7. **What is remembered about earlier lines,** and what is assumed before line one.
8. **How exact ties are settled,** chosen from orders the search provides.

**All eight are ruled in.** The owner, 2026-12-19: "yes, all eight questions with an exact TeX
match". Questions 7 and 8 are what let a scheme match its original exactly, so the search is
built with all eight. **The tie order therefore belongs to the scheme:** the search only provides
the orders a scheme may choose from, and the ruled tie order of decision 29 is the Exact scheme's
answer to question 8. The TeX scheme is to match real TeX's breaks on a stated subset of ordinary
paragraphs.

**Each scheme makes a declaration,** besides its answers, in two parts:

- **its arithmetic:** the size of step it needs, if any, and the published range of every number
  it takes and gives back. TeX's badness depends on absolute size above about 110 points of
  shortfall, so the TeX scheme matches TeX only if a step is one scaled point, or while
  shortfalls stay small (the scoring paper, D18);
- **optionally, a bound** on how much a difference in memory can change any later cost, so the
  search may safely thin its candidates.

**Signed charges.** TeX's break charges may be below nought, as rewards. Exact's are all nought or
more. So the search must never assume that a running total does not fall, and must not prune by
cost on that assumption.

**The Exact scheme's answers.** These gather what section 4 says, question by question.

| Question | The Exact scheme's answer | Ruled or proposed |
|---|---|---|
| 1. Can this line be set on this try? | Yes when its exact strain is from minus one up to the try's tolerance, within every hard limit; a line with no give by the cases of decision 58 (decision 41). Never "stop considering this start" | Proposed |
| 2. Its score | Its badness: one hundred times the cube of the strain, to the nearest hundredth, never more than 10,000, by the cause `line_badness` in Numbers (decisions 51 and 52) | Ruled 2026-12-19 |
| 3. Its class | Drawn on the strain itself, with no rounding: normal within half the allowance either way, edges included; loose above half up to the full allowance, so a strain of exactly 1 is loose; very loose beyond it; tight when squeezed by more than half. A refused line kept by the fallback is classed the same way. The edges are fixed in the scheme, not preset fields, for now | Ruled 2026-12-19 ("A") |
| 4. Score and charge into one cost | The line charge plus the badness, squared, then the break's own charge, which is never below nought, added once and not squared (decision 42) | Proposed |
| 5. Earlier lines and the last line | The neighbour charge when two lines are more than one class apart; the charge for hyphens on following lines, under the hard limit on hyphens in a row; the last line free, free down to a fraction, or judged, with the lone-last-word charge (decision 28). The neighbour charge is added outside the square, as TeX does. "Free" means unscored for falling short only: the last line is still classed, and the neighbour charge still applies to it (ruled 2026-12-20) | Proposed; the last line's class and the place of the neighbour charge ruled 2026-12-20 |
| 6. Tries and fallback | A first try without hyphens at the first-try tolerance, then a try with them (decision 45). No give added. On failure, the search's first-fit fallback, `fell_back_no_legal_answer` (decision 58) | Proposed |
| 7. What is remembered | The class of the last line and the count of hyphens in a row. No class before line one (decision 57, ruled) | The memory proposed; no class before line one ruled 2026-12-19 |
| 8. Ties | Decision 29's order | Ruled 2026-12-19 for the Exact scheme |

TeX's answers differ in nearly every row: whole-number steps for its score, class edges at 12 and
99, signed and squared charges, up to three tries with emergency give, "keep the last start
alive" when its last try fails (which is not a fallback in the guide's ruled sense, since it sets
no line by first fit), a decent line assumed before line one, and its own tie order (the scoring
paper, sections B and C). Worked on examples C and D of `TEXT_ENGINE_PLAN_2026-12-19.md`, the two
schemes choose the same breaks, for different reasons (the scoring paper, section H3). That is why
the owner wanted a scheme to be swappable: so another typesetter's way of judging can be had
deterministically, without touching the search.

**What follows from the ruling.** Each is proposed.

- **The line breaking settings gain a field naming its scheme** (decision 64; section 5, field 0).
- **Every preset belongs to one scheme** (decision 65). A charge of 3,000 means one thing under
  Exact and another under TeX, so a preset's numbers cannot be carried from one to the other.
- **A document names its scheme** (decision 66). A build that does not know the name opens the
  document for reading, and says so.
- **A new scheme takes a new rules number that lists it** (decision 67). Old documents are left
  untouched, still set with their own rules number. Adding a scheme never touches the search, the
  distributor or the shape of a saved file: the scheme's name is a value in a field that already
  exists.
- **One set of cases every scheme must pass** (decision 68): the same answer on every run; every
  number inside its published range; and ties settled, so no two answers are left equal.
- **Each scheme's roundings are named.** A scheme that rounds, as TeX's steps do, needs its own
  named roundings (N3), each with a cause.

**What a scheme cannot do.**

- **Use information the breaker is not given,** such as where a page turns (section 5a). That is
  a new kind of rule, and the request must change first.
- **Search in another way.** The search is one layer, and changes only with a new rules number.
- **Use a method that is not published.** A scheme is described as fully as the Exact scheme
  above, or it is not a scheme.

**When TeX is built is ruled** (decision 69): after Milestone 1 and before rules number 1 is
frozen, once, and proved against real TeX. **Building twice is ruled** (decision 15): the search
and the Exact scheme, once by each model family, with a checker; later schemes are decided each
time.

**An aim, not a design: profiles for other programs.** The owner, 2026-12-19: "It's not just tex,
we want to be able to make profiles for any typesetting language, so we can import and exactly
copy them too. indesign, typst, all of them." and "Just put it as an aspiration or in tech debt
and we can finish this up". So it is an aim, not ruled. The proposal is held in
`docs/TECH_DEBT.md`, "Profiles for other programs are an aim, not yet a design". Which TeX is the
target, and whether TeX may be installed as a tool, stay open (section 17).

## 5. The line breaking settings (decisions 4, 6, 7, 25, 46 and 59)

The line breaking settings are a small table of named fields.
**This is the one list of its fields.** The
settings page, the presets, Document's saved form and the planner all take it from here. Every
field may be set on a paragraph or taken from the project, and which of the two is saved
(decision 49).

"From" says where a range or a starting value comes from: (p) `TEXT_ENGINE_PLAN_2026-12-19.md`'s
section 3.1 or 3.2, (h) the host's number today, (t) the thesis, (d) this draft's proposal. "Applies
to" names the search: first fit (FF), whole paragraph (WP), or both. "First rules" says whether the
field is meant to be in the first rules number, or to come later (`CONSOLIDATED_PLAN_2026-12-19.md`,
section 3, item j). A field marked "waits" is deferred and is not shown as usable.

| # | Field | Unit and range | Starting value, body text | Applies to | Hard or soft | First rules |
|---|---|---|---|---|---|---|
| 0 | Scheme | The name of a scheme the rules number lists (section 4a). Every other field is read under it | Exact | Both | | 1 |
| 1 | Way of searching to start | First fit or whole paragraph. The paragraph's own stored value overrides it (decision 6) | Whole paragraph (ruled 2026-12-20) | Both | | 1 |
| 2 | Space, least width | A fraction of the font's own space, above 0 to 1 (p) | 2/3 (h; ruled 2026-12-20) | Both | Hard | 1 |
| 3 | Space, greatest width | A fraction, 1 to 10 (p). It marks a strain of one | 3/2 (h; ruled 2026-12-20) | Both | Soft | 1 |
| 4 | Loosest strain allowed | An exact fraction above 0, or none (p). Set to one, the greatest width becomes a true stop | None (h; ruled 2026-12-20) | Both | Hard | 1 |
| 5 | Letters, how far they may widen and narrow | Whole thousandths of the font's average letter width, each way, 0 to 100 (d) | 20 and 20 (t) | Both | Hard | 1 |
| 6 | Letters, the step | Whole thousandths, at least 1 (t) | 5 (t) | Both | | 1 |
| 7 | Letters, how their give is drawn | Widening, or spacing. Moves no break | Spacing | Both | | 1 |
| 8 | Ragged give | A fraction of the line's width, from about 1/5 to 1; below about 1/5 the badness goes flat (`TEXT_ENGINE_PLAN_2026-12-19.md`, 4.4) | 3/10 (h; ruled 2026-12-20, decision 43) | Both | | 1 |
| 9 | Line charge | Whole, 0 to 1,000 (p) | 10 (h; ruled 2026-12-20) | WP | | 1 |
| 10 | Uneven neighbours | Whole, 0 to 1,000,000 (p) | 3,000 (h; ruled 2026-12-20) | WP | | 1 |
| 11 | Lone last word | Whole, 0 to 10,000,000 (p) | 2,500 (h; ruled 2026-12-20) | WP | | 1 |
| 12 | The last line | Free; free down to a fraction of the width; or judged like the rest (p). "Free" means unscored for falling short only; its class and the charge for uneven neighbours still apply (ruled 2026-12-20) | Free (h; ruled 2026-12-20, for the first build free or judged only) | WP | | 1 |
| 13 | Last-resort break charge | Whole, 0 to 1,000,000 (d, decision 62) | To be set by eye; until then its cap, 1,000,000 (ruled 2026-12-20) | Both | | 1 |
| 14 | Hanging, the setting | Off; after breaking; while breaking (decision 26) | While breaking | Both | | 1 |
| 15 | Hanging, the amounts | Thousandths of the character's own width, left and right, may be below nought (t) | 700 for full stop, comma and hyphen; 50 for A, T, V, W (t) | Both | | 1 |
| 16 | Work limit | A count of work, up to a published ceiling | 2,000,000, provisional (decision 36), with a ceiling of the same number (ruled 2026-12-20) | WP | Hard | 1 |
| 17 | Hyphenation | Yes or no (p) | Yes | Both | | Later |
| 18 | Fewest letters before and after a hyphen | Whole, 1 to 9 each (p) | 2 and 3 | Both | Hard | Later |
| 19 | Most lines in a row ending in a hyphen | Whole, 0 to 9; nought for no limit (p) | 2 | Both | Hard | Later |
| 20 | Hyphen charge | Whole, 0 to 1,000,000 (p) | 2,500 | WP | | Later |
| 21 | Hyphens on following lines | Whole, 0 to 1,000,000 (p) | 3,000 | WP | | Later |
| 22 | Tolerance of a first try without hyphens | An exact fraction above 0 | To be set by eye | WP | Hard for that try | Later |
| 23 | Which band beside a picture | The distributor's rule (decision 50) | The widest; a tie to the line's start | Both | | 1 |
| 24 | Least width of a band | Leadings | One leading | Both | | 1 |
| 25 | How far a blocked line moves | One leading or one unit | One leading | Both | | 1 |
| 26 | Empty slot charge | Whole, 0 to 10,000,000 (p) | 10,000 | WP | | Waits |
| 27 | When a slot may be left empty | Only where the next slot is wider (d) | | WP | Hard | Waits |
| 28 | Most slots left empty before one line | Whole, to be set (d, decision 62) | | WP | Hard | Waits |
| 29 | Order of give | A numbered list of kinds of give, each with its limit | | Both | Each step's own | Waits |
| 30 | A line more or fewer | Minus one, nought or one | Nought | WP | | Waits |

**Ruled for the first build, provisional, the owner, 2026-12-20: "yes, rule the ten settings, but
tech debt it".** Tech debt: "The first build's line breaking settings are starting values nobody
has seen" in `docs/TECH_DEBT.md`. The ten are fields 1, 2, 3, 4, 9, 10, 11, 12, 13 and 16, at the
starting values in the table: field 1 is whole paragraph, the paragraph's own stored value
winning; field 4 is none; field 9 may run from 0 to 1,000; field 10 from 0 to 1,000,000; field 11
from 0 to 10,000,000. Field 12 is free or judged; "free down to a fraction" waits. Field 13
starts at its cap until it is set by eye. Field 16 has a ceiling equal to its starting value. None
of the ten is shown to the author or saved in the first build.

**Ruled the same day, provisional: "yes, rule ragged text at 3/10, but tech debt it"** (decision
43). Field 8 is about 1/5 to 1, starting at 3/10. Tech debt: "Ragged text is judged by a fraction
nobody has seen".

**Not in the line breaking settings:** the language (decision 17: on the base style and the
project); the tab stops (a paragraph setting in Document); the alignment (already stored);
hold, grow, spill and
filling a column (decision 50); the class edges, the cube and the greatest badness (fixed in the
rules); and the limits on pieces and on candidates kept, which are the program's published
limits (section 6), not the author's.

The host's letter numbers today are another measure: 1/125 and 1/80 of the type size at each place
two letters meet (`TEXT_ENGINE_PLAN_2026-12-19.md`, 2.5). `TEXT_ENGINE_PLAN_2026-12-19.md`'s two
letter fields used that measure. This list uses the thesis's measure instead, so field 5's range is
this draft's proposal and needs the owner's look.

A newspaper, a magazine and a headline are three such tables. An author picks one, or changes a
number. No number about spacing is typed into the code.

**What exists today.** A paragraph already saves its way of searching as one of three values,
and its alignment (`crates/document/src/publication.rs`, `valid_paragraph`;
`crates/document/src/story.rs`, `Composition`). The host's engine holds its space limits as
bare numbers. `TEXT_ENGINE_PLAN_2026-12-19.md`'s section 2.5 lists them.

## 5a. Presets and the settings page (decisions 46 to 50)

The owner, 2026-12-19: "How could we make flexible settings so we could use any set of rules
for the text boxes? Greedy, knuth plass, NYT/LAT, social media, magazine, so on. we can make it
a user setting page and program in presets".

**The rule that makes it possible.** The code holds the method: the pieces, the way of judging
and the searches. Everything else is a field of section 5. If a house style can be written as a
set of those fields, no programmer is needed to add it.

**What presets cannot do** (decision 46). A preset can hold any combination of the published
rules and settings the program understands. Adding new values needs no programmer. A new kind of
rule may need new information, or a new method. Some real house rules are of that kind:

- **No hyphen on the last line before a page turn,** while hyphens are allowed elsewhere. The
  breaker is given widths and knows nothing of pages, so no field alone could obey it.
- **Keep the last two words of a headline together.**
- **No break between a person's initials and the surname.**
- **A charge for several short lines in a row,** without making any one of them illegal.

Each would need a new kind of rule, and so a new rules number. The settings page shows a field
that is not usable yet as not usable, never as a field that silently does nothing.

**The settings page groups the fields of section 5** as: how breaks are found (1, 4, 16, 22,
30); spaces (2, 3); letters (5, 6, 7); hyphens (17 to 21), with the language shown from the base
style and the project; hanging (14, 15); the last line (11, 12); ragged text (8); evenness (9,
10); breaks inside a word (13); beside a picture (23, 24); when a line is blocked (25); and
slots left empty (26 to 28). When text does not fit is not in the preset: hold and grow stay on
the docket, and spill and filling a column wait (decision 50).

The first group gives the starting way of searching. A paragraph may choose another, as
decision 6 says; the preset does not take that choice away.

**Presets to ship first.** The numbers are starting values only, and experiments: none has been
tried on a page. `TEXT_ENGINE_PLAN_2026-12-19.md`'s question 13 stands: none should be released
under a rules number before the owner has looked at pages set with them.

| Preset | Breaks | Hyphens | Letters and hanging | Meant for |
|---|---|---|---|---|
| First fit | First fit | As the language allows | None | Fast, and typing never moves an earlier line |
| Book | Whole paragraph, two tries | Sparing, no more than two in a row | A little give; hanging on | Long reading text |
| Newspaper column | First fit, or whole paragraph with a loose tolerance | Freely | A little give | Narrow justified columns; filling them to the bottom waits (decision 50) |
| Magazine | Whole paragraph | Sparing | Give and hanging on; bands chosen for each picture | Text round pictures and in shapes |
| Headline | Whole paragraph, ragged or centred, lines evened | None | None | Headings and short display text; a size found to fit |
| Caption | First fit, ragged | Sparing | None | Short text beside a picture |

A newspaper's or a publisher's own house style is not shipped, since this brief does not know
any of them. It is what an author's own preset is for: copy the nearest shipped one, change the
numbers, name it, and share the file. Where the house style holds a rule of a new kind, the copy
cannot hold it (above).

**Layers** (decision 49). A project has a preset, and one paragraph may set some fields. A
field that is not set takes the value from the project. The file must tell "set here" from "take
the project's value" for each field; a link to a second, wholly filled table cannot. An author
who never opens the page gets the project's preset everywhere. Layers for a named style, a
docket or a frame wait: Document refuses every style but the base one
(`crates/document/src/validation.rs` 100-101), so they need a Document decision of their own.

**What the document holds** (decision 48). The resolved numbers, the name of the preset they came
from, and which fields were set where. So a document sets the same on a machine that has never
seen that preset, and a preset changed next year does not move last year's pages. The name is
for the author. The numbers and the overrides decide the result.

**Presets and the rules number.** A preset is numbers within one method. Changing a preset
never changes the rules number. A new method, a new scheme, a new kind of rule, or a new field is
a new rules number, and old presets go on working under the old one.

**Presets and schemes** (decision 65, proposed). Every preset belongs to one scheme, named in its
field 0. The shipped presets of the first rules number all belong to Exact. A preset made for TeX
would be a preset of the TeX scheme, with numbers read as TeX reads them; copying a preset to
another scheme starts it again from that scheme's own starting values.

**What the page should show.** Each field's range. The paragraph under the cursor set with the
preset as it stands. Lines over or short. And lines whose strain is past a mark, coloured, so a
change to a number can be seen at once. The page saves nothing until the author applies it.

## 6. Searching (decisions 5, 6, 8, 9, 27, 30, 36, 58 and 61)

- **First fit:** take as much as fits on each line, in turn. Fast, and typing at the end of a
  paragraph never moves an earlier line.
- **Best fit:** choose each line's break by that line's cost alone.
- **Whole paragraph:** choose the set of breaks with the lowest total. Typing at the end may
  move earlier lines.
- **Balanced:** whole paragraph, judged so that the lines come out near one length. For
  headings.

All four judge a line the same way. They differ only in how hard they look. In the ruled three
layers (section 4a) these ways of searching belong to the search, and the judging belongs to the
scheme: the search asks the scheme its questions and never judges a line itself. The limits, the
rule for when the room ends and the fallback below are the search's, the same under every scheme;
a scheme only chooses what runs when its last try fails. The tie order is the scheme's (question
8, ruled in; decision 29 is the Exact scheme's order).

**What exists today** is three stored values and no best fit. The value called balanced lets the
last line be a quarter empty and does not even the lines (`TEXT_ENGINE_PLAN_2026-12-19.md`, section
4.4). So this brief builds first fit and whole paragraph, gives the stored value 1 a stated meaning
(decision 31, ruled 2026-12-19), and leaves best fit until someone asks for it. Giving value 1 its
new meaning may move saved headings, and no mapping keeps today's quarter-empty last line. A true
balancing search is owed on headlines (`docs/TECH_DEBT.md`, '"Balanced" does not yet balance').

**Separate cases** (decision 58). Draft 6 ran together a line with no give, a search that gives
up, and a line that is truly too wide. They are different things and get different results.
Each row is proposed.

| What happens | Proposed result |
|---|---|
| An exact fit, including a line with no give at all | Strain nought |
| A line longer than its shrink allows | Not possible in the ordinary search |
| A short last line, where the settings make the last line free | No charge for being loose |
| A ragged line | Judged by the ragged rule |
| A single word alone on a justified line | **Ruled, the owner, 2026-12-19 ("A"):** allowed. Set at the start of the line, unstretched, and scored as the worst line the settings allow, so it is chosen only when nothing better exists. Not reported as a fault. A preset field for how the lone word is set is left for later |
| The whole-paragraph search reaches a work limit | The fallback `fell_back_out_of_budget`: first fit from the paragraph's start, by the method below |
| No set of breaks keeps every line within the settings' hard limits | The fallback `fell_back_no_legal_answer`: first fit, with the emergency permissions below |
| A line that one letter or one joined group is too wide for, by advance, after last-resort breaks are tried | An overrun: set and placed, and the excess reported |
| Ink reaching outside a line's reach | Not an overrun. Reported by the distributor as ink beyond the reach, from the ink the answer carries (section 2a) |
| A line looser than the settings like | Set and reported as loose. Never called an overrun |
| A number outside its published range | A refusal with a fixed name: `piece_range` for a number a piece carries, `width_range` for a line's width (ruled 2026-12-20) or its standing give (the lead's reading) |

**How a fallback finishes** (decisions 9 and 30). Ruled, the owner, 2026-12-19: "yes, first fit
with the six states, but tech debt it" (`docs/TECH_DEBT.md`, "A failed search starts again where it
might have kept its work"). When the whole-paragraph search runs out of budget or finds no legal
answer, the paragraph is set afresh by first fit. The six states:

1. found;
2. found on the second try, with hyphens allowed;
3. out of budget, flagged as set by first fit;
4. no legal answer: lines looser than the limit, and flagged;
5. a word too wide, broken at a last-resort point, and flagged;
6. a single letter too wide, placed past the edge and reported as an overrun.

Every line takes at least one piece, so it always finishes. "Keep one candidate alive", as draft
6 had it, did not say which candidate, at what point, with which rules relaxed, or how it
finishes. The fallback is a fully stated first fit from the paragraph's start, with the same pieces,
widths and settings. Each line takes as much as fits with nothing shrunk. Where one word alone is
wider than its line, its last-resort break points may be used. Where one box alone is wider
than its line, it is set alone and reported as an overrun. Each line takes at least one piece,
so the fallback always moves forward and always ends. Enough work for it is set aside before the
search starts, so the work limit can never stop the fallback itself. The other choice is TeX's:
on the last try keep one candidate alive however bad; it needs those four things stated first.
Merged decision 8 in `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md` chose that other way; the owner
ruled the review's.

**The answer's names and `line_place`.** Ruled, the owner, 2026-12-19: "yes, rule both, but tech
debt it" (`docs/TECH_DEBT.md`, "The names an author is told are fixed before any state has been
seen"). The engine's answer carries the method used and any fallback reason, under names fixed
before any code uses them. An overrun line is placed and reported. `line_place` is the ruled name
for rounding a position along a line, to the nearest, once from the running total, and sharing by
weights rounds under it, which settles which share takes leftover units. The spellings are ruled
(2026-12-19): `whole_paragraph`, `whole_paragraph_with_hyphens`, `first_fit`,
`fell_back_out_of_budget`, `fell_back_no_legal_answer`, `last_resort_break`, `overrun`, `forced`.
The refusal for a width outside its range, now `width_range`, is published with the others (merged
decision 29 in `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`).

**The breaker's refusals.** Ruled, the owner, 2026-12-20: "yes, rule the four refusals, but tech
debt it" (`docs/TECH_DEBT.md`, "The breaker's refusals are named before one has been given").
Respelled the same day: "yes, rule the short pattern, but tech debt it" (`docs/TECH_DEBT.md`, "The
breaker's refusals were respelled the same day they were ruled"). The four are `width_range`, for a
width, stretch, shrink or tab interval outside its range; `no_widths`, for a request that gives no
line widths; `setting_range`, for a line breaking setting outside its range; and `scheme_range`, for
a scheme that declares a number outside what it said it would use. They replace the long spellings
first ruled, `width_out_of_range` and `setting_out_of_range`, and the proposal
`scheme_out_of_range`. A Numbers refusal is passed on under its own name.

**A fifth refusal.** Ruled, the owner, 2026-12-20: "yes, rule piece_range, but tech debt it"
(`docs/TECH_DEBT.md`, "A fifth refusal, `piece_range`, was ruled when the orders were written").
`piece_range` is for any number a piece carries outside its range: a width, a stretch, a shrink,
a break point's own charge, a piece's charge, a tab interval, and a letter give that is not
nought while letters give nothing. `width_range` is now for a line's width outside its range,
only. `setting_range`, `scheme_range` and `no_widths` stand as above.

**A request in another step than its scheme's.** The lead's reading, not the owner's words: a
declaration states its step (guide section 2), so the request states the step its numbers are
counted in, and the breaker refuses a request whose step is not its scheme's. The refusal is
ruled, the owner, 2026-12-20: "yes, rule step_differs, but tech debt it" (`docs/TECH_DEBT.md`, "A
sixth refusal, `step_differs`, guards against a fault that cannot yet happen"). It is
`step_differs`. The breaker's refusals are now six: `piece_range`, `width_range`,
`setting_range`, `scheme_range`, `no_widths` and `step_differs`. A line's standing give comes
in with the line's width, so a standing give outside its range is `width_range` (the lead's
application of the ruling that `width_range` is for the widths of the lines).

**The limits** (decision 36). Three published limits, kept apart, each named, and none of them
time, since a clock would make the answer depend on the machine (S4):

- **pieces in one paragraph,** which bounds the measuring and the memory;
- **candidates kept at once,** which bounds the search's memory;
- **work done,** which bounds the search's time. Work counts every line judged, every trial that
  is rejected, every further try (such as the try with hyphens), every comparison of candidates,
  including ties, and every scan a tab needs.

The order in which the search walks, and the point at which a limit stops it, are fixed, so two
machines stop at the same position. Width lists that mean the same, such as one that repeats its
last width once more, are made the same before work is counted: adding another copy of the repeating
width must never make an otherwise identical request fall back. Ruled, the owner,
2026-12-19: "yes, rule the three limits, but tech debt it" (`docs/TECH_DEBT.md`, "The search's
limits are guesses"). Work is one unit for each line judged, rejected ones included, for each
extra try, and for each comparison; the search stops at a fixed point in a fixed order. The
starting numbers are provisional: work 2,000,000; pieces 100,000; candidates kept at once 50,000
(ruled as "ways kept at once"); and enough held back for one first-fit pass. It is to be
set from timings of: the 300-break-point case, a deliberately broad search, a long word that cannot
be broken, tabs, and a paragraph with many tied answers (P5). A limit can be raised later, but
raising one can move a line, so each is under the rules number.

**When the room ends** (decision 61). Ruled, the owner, 2026-12-19: "A, but mark as tech debt to
revisit on headlines". A paragraph that can only be partly placed is broken as a whole, and the
lines that fit are placed, so adding a frame never moves lines already there. It is recorded in
`docs/TECH_DEBT.md`, "Running out of frames is ruled without having been tried on headlines".
The rule of `DISTRIBUTOR_PLAN_2026-12-19.md` (its section
5.4), which the distributor brief's decision 13 keeps, is kept here: plan as if the last width
repeated, and hand back only the lines that fit. Its purpose is stability: when a frame of
that width is added later, the lines already set do not move. Its cost must be said plainly. It
finds the start of the best imagined whole paragraph, which need not be the start that places
the most text in the room. **A case, from the review, confirmed by the checkers:** one line of
room, 10 wide; three words of widths 6, 3 and 3; spaces of 1.

| Numbers used | Imagined whole paragraph | Its cost | Words placed in the one real line |
|---|---|---|---|
| The review's: ragged give the whole width, line charge 10, lone last word 2,500 | `6`, then `3 3` | 368.96 | 1 |
| The same | `6 3`, then `3` | 2,700 | 2 |
| The headline preset's: ragged give the whole width, line charge 1, last line judged | `6`, then `3 3` | 68.45 | 1 |
| The body preset's: ragged give 3/10, line charge 10 | `6`, then `3 3` | 64,128.76 | 2, since `6 3` then `3` costs 2,700 |

How the body preset's 64,128.76 is made. The first line (`6`) has a shortfall of 4 and a give of 3,
so a strain of 4/3. Its badness is 100 x 64/27, which is 237.04 to the nearest hundredth. It is
very loose, and costs (10 + 237.04) squared, 61,028.76 (exactly 61,028.7616). The free last line
(`3 3`) is normal and costs 10 squared, 100. The two lines are more than one class apart, so the
charge for uneven neighbours, 3,000, is added outside the square. The total is 61,028.76 + 100 +
3,000 = 64,128.76 (ruled 2026-12-20); exactly, 64,128.7616, which a cost counted in ten-thousandths
holds as 641,287,616. The conclusion is unchanged: the other split, 2,700, wins.

So with the review's numbers and the headline preset the search sets one word where two fit; with
the body preset it sets two. The distributor brief accepts this trade on purpose, and the two
briefs must be ruled alike. The other choice, in both briefs, is: set as much as the room
allows. The promise is: the best within the request made, that is, the search that succeeded,
its allowed breaks, the widths it was given and its rules. Never "as much as the room holds", and
never best of every possible setting.

The distributor brief's decision 13 also settles the rest, and this brief follows it: the last
line that fits is an ordinary line, not a free last line, unless the paragraph truly ends there;
an empty list of widths with "no more room" sets no line, and with "the last width repeats" is
refused, since nothing repeats; the answer says where the text stopped, so the next frame can go
on after the last real slot; and the repeating width never carries the first-line indent.

**Keep rules and set gaps are the distributor's.** A keep-rule retry and a restart at a set gap
happen between whole-paragraph requests, inside the distributor's lap. The engine sees each as
a fresh request and keeps nothing between them. A set gap that takes effect fixes the lines
above it and the rest is broken afresh, as the distributor brief ruled on 2026-12-19 (its decision
30), so the lines after it are the best within the request made
from there, not the best for the whole paragraph.

**A slot left empty** (decision 8). The review found that this does not of itself break the
search, if skipping is a choice of its own: it moves to the next slot, uses no text, adds its
charge, and keeps the class and hyphen count of the last line set. A search that kept only the
cheapest candidate at each position in the text would otherwise drop the paid one, since no text
moved. A case: widths 4 and 10, and one word 8 wide that cannot be broken. The first slot cannot
hold it; paying to skip it gives an answer. Skipping is allowed only where the settings say: only
where the next slot is wider, never again and again in the repeating tail, and never after the
paragraph ends. The skipped slots are named in the answer, and count as work. Example F of
`TEXT_ENGINE_PLAN_2026-12-19.md` does not prove its conclusion: without the rest of the paragraph
and its later widths, the cheapest whole answer is not known. This stays deferred (merged
decision 50 in `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`).

**After an edit: kept answers** (decision 27). Draft 6 said a paragraph's breaks depend on four
things only: its pieces, its widths, its line breaking settings and the rules number.
That is enough only
if those four hold the whole request, and they do not. There are three kinds of kept answer, and
each is used again only when every one of its own inputs is the same.

1. **The measured pieces,** and how they map back to the author's text, with the font's rise and
   fall that come with them (section 2a). Inputs: the text, its styles and its format marks; each
   run's font, by the fingerprint of its file, which also fixes its version; its face, size and
   tracking; the shaping features; how letters are joined into groups; the widths of objects set
   in the line; the language and its hyphenation patterns and exceptions; the version of the
   outside shaping code; the settings' fractions for space and letter give; and the rules number.
2. **The breaker's answer to a whole resolved paragraph request.** The **resolved paragraph
   request** is everything that can change where the lines break, after every layer of settings
   has been applied:
   - the pieces, with every number of each, including each break point's kind, charge, and the
     widths it adds if taken, carries on, or adds if not taken;
   - the tab stops and where they are measured from;
   - the list of widths, in order; what follows it, "the last repeats" or "no more room"; and
     where the real slots end;
   - how the request starts: the position in the text it starts from, whether its first line is
     the paragraph's first line, what indent was taken off, and any class or hyphen count carried
     in;
   - the way of searching chosen by the author;
   - the alignment, and whether the text is justified;
   - every resolved field of the line breaking settings (section 5);
   - any line count asked for, the limits, and which tries are made with which tolerance;
   - hyphenation data and any replacement material, unless it is wholly expressed in the
     pieces;
   - the rules number.
3. **The distributor's landing** of that answer in real frames. Its full list of inputs is the
   distributor brief's (its section 6a): among them frame identity and order, where each frame
   stands, paragraph spacing, leading, rise, fall, gap settings, direction, keep rules, forced
   starts, obstacles and clearance.

This section is the home of the first two lists; the distributor brief refers to them. They were
checked against the review's finding 5, item by item.

A case worked again for this draft from the review's numbers (words 6, 3 and 3; spaces of 1;
ragged give the whole width; the lone-word charge): with widths 10 then 7, the best answer starts
`6 | 3 3`; with widths 10 then 3, it starts `6 3 | 3`. The first frame did not change, yet its
best line did. So a kept first line cannot be reused just because the first frame is the same,
and a full check that the old line still fits does not prove it is still the best.

**Ruled, the owner, 2026-12-19: "yes, rule it with both softenings".** The three kept answers
above are the truth for what is saved, printed and proved, and must equal a layout made with
nothing kept. Two softenings make typing cheap.

**Softening one: resuming.** The best way to reach a break depends only on what comes before it.
So after a change the search resumes from the first break the change can affect. Proposed detail:
to resume, the candidates kept at each break before that point must be kept, with everything
decision 53 keeps apart. A resume is unsafe, and the paragraph is searched from its start, when a
line more or fewer is still asked for, when a forcing try ran, or when anything in the
request looks ahead.

**Softening two: a provisional layout while typing.** A line of width W, natural width N, total
stretch Y, total shrink Z and allowed strain T absorbs a change d in its natural width when
W − N − T×Y ≤ d ≤ W − N + Z. Worked: with W 200, N 190, Y 20, Z 12 and T 1, the line absorbs
any d from −10 to 22 (200 − 190 − 20 = −10; 200 − 190 + 12 = 22). The range holds while the
change adds or removes no space, since a space changes Y and Z. While the author types:

- lines above the caret stay still;
- a change inside the range is taken by the line it falls on;
- a change outside it makes the lines from there down reflow by first fit;
- the paragraph settles to its true best breaks at a pause or when he leaves it, and the pause's
  length is a setting to try;
- a save, a print or a proof waits for the true answer;
- the window shows which layout is provisional.

The provisional layout is never saved.

Changing the widths ahead of a paragraph, by resizing, adding or removing a frame, or moving a
picture, breaks the affected paragraph again from the first break the new widths can affect, with
any earlier heading or keep chain that can move with it.
The paragraphs after it are broken again only if they now meet different widths or a different
start. A system that works everything out again on every change pays for it: the authors of one
frame-based typesetter say as much of their own solver in its source (section 16, source 3).

## 7. Where it lives (decisions 12 to 15 and 40)

**Two crates.**

- **The breaker.** Boxes, glue, break points, tabs, line breaking settings, the searches.
  Whole numbers
  only. No outside code. It is in the core, and it takes the lint against double arithmetic
  (H3) with the rest of the core.
- **The measurer.** Reads font files, shapes text into glyphs, measures them, finds where a word
  may be hyphenated, and makes the pieces. Shaping a script well is a large body of work that
  others have done; this brief recommends outside code for it, by ruling (H14). The host uses
  such code today. At first the measurer stays in the host (decision 40). Proposed, it also gives
  the font's rise and fall before breaking, and each line's ink above and below its baseline
  after, for the distributor (section 2a).

**The parts table** (guide, section 9) has one row for the text engine: "Typst, line breaking,
the placer", with strict doubles. Under this brief it becomes two rows:

| Part | Holds | Numbers | May use |
|---|---|---|---|
| Text breaker | Boxes, glue, break points, tabs, line breaking settings, the searches | Whole | Numbers |
| Text measurer | Fonts, shaping, hyphenation, making the pieces | Whole at its edge; whatever the outside code uses inside | Numbers, Document, Text seam, Text breaker |
| Stand-in engine | A measurer that makes boxes of one width | Whole | Numbers, Document, Text seam, Text breaker |

"The placer" leaves the row: placing is the distributor's. Shape work leaves it too: neither
part needs it. A breaker that uses Numbers and nothing else can be proved with no font, and a
frozen copy of it for an old rules number depends on nothing that can change under it. That is
true of the breaker only; the measurer and the distributor are not so simple (section 8).

**What may use what.** Ruled, the owner, 2026-12-19 ("A"): the window may use the breaker
directly. The guide's rule and the gate's list change together in one commit, and the breaker's
answer still goes through the seam's check before anything is landed. Placement never calls the
breaker: it asks through the seam, which keeps a
plain question and answer of its own and uses no breaker type. Document owns its own saved form
of the line breaking settings and never stores a breaker type.
The host's use of the breaker needs the
guide's ruled host list and the gate's check changed together (merged decision 12 in
`docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`). **The stand-in on the breaker** changes the parts
the stand-in may use: its row in the guide's parts table and its entry in the gate's check must
change together, by ruling. The review checked each of these against the gate's lists.

**Guide rules that must change.** S3, S7 and S10 name Typst. S7 says Typst breaks the lines
in strict doubles. F3, the parts table, the definition of the text engine and section 10 name
Typst. Open rulings 6 and 8 in section 24 are answered in part by the owner's word on Typst, and
in part by decisions 16 and 20 here. S7 is ruled in outline; the owner's word on Typst is the
reason to change it.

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

**The build order.** The guide's step 11 is the text engine, and nothing of it is built.
`CONSOLIDATED_PLAN_2026-12-19.md` replaces step 7 of `DISTRIBUTOR_PLAN_2026-12-19.md` with the
switch in the host. The review
adds that the facts needed to draw, which decision 11 asks for, must come before any proof of
the result is written, and that telling the author of a fallback needs a field the seam's
one-line answer lacks today.

## 8. Saving and opening (decisions 16 to 22, 32 to 34, 37 and 39)

Draft 6 picked a place for a proof of the result in each saved form. The review read those forms
and found the account wrong in ways that would break later saves and leave stale proofs; the
checkers confirmed every point and found some worse. So this section no longer picks a layout.
It says what is settled enough to keep, what the saved forms really do today, what any proof
must do, and what is left for the owner and the save safety watch.

### 8.1 What is settled enough to keep

- **No line is saved.** Nor a piece, a grade, or any answer that could be reused (decisions 16
  and 22). Only information for comparing may be saved, and only if decision 19 is taken.
- **The author's settings are saved as records,** as today: the way of searching, the
  alignment, the line breaking settings field by field with which fields are set where,
  and any hyphen
  he put in. The language is on the base style and the project (decision 17).
- **The rules number is the author's** (decision 32). One number for the project, changed by a
  record, undone like any change. It covers everything that can move a line when the text, the
  settings and the fonts are the same: the way of judging, the searches, the hyphenation
  patterns, the measurer's way of making pieces, the distributor's rules, the published limits,
  and the version of the outside shaping code. It rises whenever any of those changes.
- **A missing proof never changes an authored fact.** Above all, it never changes the rules number.
  `TEXT_ENGINE_PLAN_2026-12-19.md`'s opening table had a row "no note, or no rules number: set with
  the newest rules" (its section 6.7). That contradicts its own section 6.2 and the guide's G4. When
  the rules number is present and every proof is missing, the document is set with that number and
  the author is told the earlier result cannot be checked. Only when the rules number itself is
  absent is the file treated as one from before rules were recorded.

### 8.2 What the three saved forms really do today

From the review's reading of the code (its findings 6 and 7), confirmed by the checkers.

| Saved form, and what it meets | What today's code does |
|---|---|
| Native save: a part of a kind it does not know | Skipped when the file is read. **But** a trailing unknown part breaks the ordinary way of adding to the file, for every later save, for good. And Record cannot write a part of an unknown kind at all |
| Native save: an authored row it cannot apply | Not always a clean refusal of the whole file. Record can open an earlier readable state instead |
| Native save: a newer layout of the file | Refused by version, explicitly |
| The project row with a fifth value, such as a rules number | Refused: the project has exactly four values and refuses any other count |
| A paragraph with a tenth setting, or a base style with a fourteenth value | Refused by the exact count |
| A new kind of row | Fails to decode |
| A hyphen the author put in | Stored in the text. Both of today's engines refuse to set it |
| Host's journal: an attachment named `optional/` and a further name | Accepted. **But** the attachment is inside a sealed block, sealed with it. The host puts back the attachments it opened with *after* building fresh ones, so a stale note would overwrite a new one. Saves through the door merge attachments and keep an old one |
| Host's journal: an incomplete block | Rejected by the ordinary reader. Recovery is a separate path with its own rules |
| The `VPUB` form | Read from disk by the host; only writing it is done by tests alone. Draft 6's "used by tests only" was wrong. Its reader needs major version 1 and ignores the minor version byte. It skips a section tagged 128 to 255 |
| Pictures | Kept in the host's own artwork data, not as Document rows |

So draft 6's "each form has exactly one place where an older build ignores a thing, and
everywhere else a new thing makes it refuse the whole file" is not true as written.

### 8.3 What any proof of the result must do

These are requirements, whatever form is ruled.

1. **The document is built from the records alone** (G4, V4). A proof is never loaded and never
   trusted. It is only compared, and it changes nothing.
2. **A proof never overrules an authored fact** (8.1).
3. **What it proves is stated honestly** (decision 19). The seven recorded facts of each line in
   draft 6 (paragraph, start and end in the text, how the line ended, frame, baseline, start along
   the line, total give) cannot prove that nothing moved. **A case, confirmed by the checkers:** two
   letters of advances 5 and 7 become 6 and 6 under a changed shaping library, with the same font
   file. The line is still 12 wide, and all seven facts are the same, yet the second letter has
   moved one unit. Others the seven miss: the same total give shared differently over three spaces;
   an accent or offset moved; a ligature or glyph swapped at the same advance; a widened letter
   drawn differently; a frame moved on its page; an inline object moved. **Recommended:** make the
   proof from the finished positions actually drawn: stable page, story and frame identities, final
   page positions, glyph identities and faces, text ranges, offsets, advances, scales, any
   replacement material at a break, inline objects, where the placed text ends, the drawing
   direction and the transforms. This can be gathered while visiting the finished layout; it saves
   no glyph. **The other choice:** keep fewer facts and narrow the promise to "the recorded facts of
   each line agree".
4. **It is bound to what it is a proof of, without containing itself.** In the host's journal a
   note inside a block cannot hold the seal of that same block, since the seal covers the note.
   So a proof is bound to a fingerprint, defined on its own, of the authored state used for the
   layout, leaving the proof out. That state includes the artwork and frame settings that can move
   lines; since pictures are host data, the definition must name them.
5. **Saving never carries an old proof forward as if new.** On every save each proof is written
   fresh or removed, explicitly, whatever it covers: a story, a docket or the project. Today's
   carrying of attachments, by the host and through the door, must change to obey this.
6. **The ordinary save path survives it.** Save, open, edit, save and open again must keep
   working, in every form. Today a trailing unknown part would end the native save's ordinary
   way of adding to the file.
7. **If a proof sits inside a sealed block, the brief says so:** it is sealed with its block,
   takes no part in Undo, and does not decide the document. Draft 6's "it is in no chain of seals"
   was wrong for the host's journal.
8. **Stale, absent, partial or unsettled means unverified.** Never "proved", never "a fault". What
   is not settled at the save gets no proof, and any older proof of it is removed (decision 34). The
   distributor brief has one run of laps for the project; draft 6 spoke of a docket being settled;
   and a docket can hold several stories. Whether settled, and the proof, are judged per story, per
   docket or per project is open (section 17).
   A document whose settling need is neither page numbers nor footnotes is settled once laid out. A
   missing font or a changed shaping program is reported even when every line end agrees. After a
   recovery, unresolved fidelity is surfaced on opening (R9).
9. **The version used on reopening is recorded apart** from the version the document was made
   with, so an old rules number never claims a shaping version that was not used.
10. **Older readers are tested, not assumed.** Three cases are kept apart: a saved form the
    reader does not know needs explicit version or required-feature handling, and must never be
    opened quietly as an earlier state that looks current; a known form with a newer rules number
    may open for reading, clearly labelled (decision 39); an unknown optional note may be ignored,
    with no claim that fidelity was checked. Each is tried against a real older reader. No
    refusal name is promised until that reader is shown to give it.
11. **The save safety watch proves these sequences** before a form is chosen: save, open, edit,
    save, open; two saves with different proofs; a change added by a program that ignores the
    proof; a partial proof, a damaged one, and an older valid one; a clean copy followed by
    another edit; a crash between the records and the proof; and the real recovery path. Opening
    once is not evidence.
12. **Who builds it** is open. Proposed: the door, from the answers handed to it by the
    distributor (the distributor brief, section 7a) and the engine, so that it never calls or
    imports the breaker.
13. **The save stays inside its limits.** The owner's six-second limit on Record's tests is not
    stretched to make room for this work. The cost a proof adds to a save is measured on its own
    and reported apart.
14. **Every rounding in it is named.** The host's bare divisions when drawing (section 2a) are
    owed names under N3 before drawn positions become part of a proof.

### 8.4 Left for the owner and the save safety watch

- Whether a proof is saved at all, and what it promises (decision 19).
- Which part builds it: proposed, the door (requirement 12).
- Whether settled, and the proof, are judged per story, per docket or per project.
- Where each form keeps it, and how the native save's way of adding to the file and the host's
  carrying of attachments change to allow it (decision 33).
- What the fingerprint of the authored state covers, pictures included (requirement 4).
- How an older proof is removed (decision 34).
- How older builds are made to refuse cleanly, given that Record may open an earlier readable
  state and the project row refuses by count (decision 37); and whether the `VPUB` minor version
  should start to mean anything.
- Where the font fingerprints and the shaping version live (decision 18).

### 8.5 On opening

The program builds the document from the records, sets the text, and, if a proof exists and
fits, compares.

| What it finds | What it does |
|---|---|
| The same rules number, fonts and shaping program, and the proof agrees | Nothing. The document is verified |
| The same, but the proof differs | A fault in Verity; or something that moves lines was left outside the rules number, which is why that number is drawn wide; or another program wrote the proof. The text stays as freshly set, and the pages are named |
| An older rules number | The document is set with those older rules, which the program still holds. The author may move it to the newest rules and is shown first what moves |
| A font missing or changed, or a changed shaping program | The text is set with a stated substitute, or the changed file. The author is told which pages differ. Unverified, even if the lines agree |
| A newer rules number, in a form this program knows | It opens for reading, and says why it cannot be edited (decision 39) |
| A scheme this program does not know | It opens for reading, and says which scheme it lacks (decision 66, proposed) |
| A saved form this program does not know | Record's version handling (decision 37). Never quietly an earlier state as if current |
| The rules number present; the proof absent, stale, partial, or for a layout not settled | Set with the saved rules number. Unverified: the earlier result cannot be checked |
| No rules number at all | Once: "This file was saved before Verity recorded how its text was set." Set with the newest rules; the number is recorded as a change the author can undo |

**How old rules are kept** (decision 20). A rules number names the methods and tables of the whole
set: breaker, measurer and distributor. Most changes will be to tables: a limit, a set of patterns,
a starting value. Those copy no code. When a method changes, its folder is copied, the copy becomes
the new number's, and the old folder is not edited again (`TEXT_ENGINE_PLAN_2026-12-19.md`, section
6.6). The review adds four things. The rules are kept as a versioned description of the whole set
that points to methods and tables kept apart, so an unchanged method is shared between numbers. Each
number keeps permanent worked cases and saved-document cases. There must be a controlled way to
repair an old copy without changing the answers it promised. And the cost is more than
`TEXT_ENGINE_PLAN_2026-12-19.md` counted: twenty copies of a 1,400-line breaker are about 28,000
lines, but the distributor, the measurer's own steps, old tables, the joins to old code and compiler
changes all add to it. The claim that old copies need almost no care is withdrawn.

**Why keep old rules** (decision 20). The standard says a published thing is not removed without
a ruling, because "Verity's promise that an older document or package can come back depends on
this" (section 9). A document that reflows when a new version opens it has not come back. The
cost is real: every released set of rules stays in the program and keeps its cases.

**Why a proof and not the lines** (decisions 16 and 19). Saved lines would make the file the
authority on where text breaks, and two authorities can disagree. A proof saves no line and, if
it is made from what is drawn, still lets the program say that a document opened as it was saved.

**The settings of today that this touches.** A line gap and a line height in percent are stored
against a place in the text (`crates/document/src/publication.rs`, `valid_advance`,
`valid_height`), and are read only if a line happens to start there. What becomes of them is
decision 2 of the distributor brief. When a document moves to newer rules, or after any reflow,
including ordinary typing and resizing, such a setting can be left pointing at the middle of a
line and go dead. The author must be shown those.

**Printing and sending.** A layout that must never move is exported. This brief does not cover
exporters.

## 9. What it must serve (decisions 23 and 24)

- **A size that fits.** The measurer can say how long a paragraph is at a size without setting
  it. With a frame's grade, placement work can find the size at which a heading fills its
  frame. The search belongs to placement work; the measure belongs here. The measure is an
  estimate: dropped spaces at breaks, shrinking, narrow bands, tabs, forced breaks and words
  that cannot be broken can each make the true count of lines differ. It is never used as leave
  to drop text, or as proof that a page can be removed.
- **A column that ends level.** Newspapers add a little space so that a column fills to its
  bottom. One publishing program does it in a stated order: space between paragraphs first, up
  to a stated limit, and only then between lines (section 16, source 7). Under "by the leading
  alone", space between paragraphs comes in whole lines. Filling a column adds space finer than
  that, so it bends "by the leading alone" wherever the space goes. It is deferred (decisions 24
  and 50).
- **A count of how far over or short.** The same maker's editing program shows lines, words
  and depth as the author types, with the amount over or short (section 16, source 6). The
  distributor's estimate is that readout; the engine's measure feeds it.

## 9a. One ordinary editing session (rule A7)

Proposed throughout: what the author sees once this brief is built as recommended. Where a step
rests on an open decision, it says so.

1. **He opens a document he saved yesterday on this machine.** He sees his pages as they were.
   If a proof is ruled in and agrees, nothing is said. If it is absent or stale, nothing is
   claimed, and the document is flagged unverified; how plainly that is shown is the owner's.
2. **He types a word in the middle of a paragraph set whole paragraph.** The window shows a
   provisional layout, flagged as provisional. The lines above the caret stay still. If the word
   fits the room the line can absorb, only that line changes; if not, the lines from there down
   reflow by first fit. When he pauses, or moves to another paragraph, the paragraph settles to
   its true best breaks, and lines before the word may then move. Other paragraphs stay put
   unless this one now ends on a different line. If he saves at once, the save waits for the
   true answer.
3. **He pastes in a very long paragraph.** If the search reaches its work limit, the paragraph is
   set by first fit, and a finding on it says so in plain words, with the fixed name
   `fell_back_out_of_budget`. Nothing about it is saved. Today the same paragraph falls back at 300
   break points without a word.
4. **A long word meets a narrow column.** It is broken at a last-resort point inside it. If a
   single letter or joined group is still wider than the column, it is set alone, and a finding
   names the overrun and its amount. A line that is only loose is flagged loose. A tall mark whose
   ink reaches outside the line's reach is reported by the distributor as ink beyond the reach,
   not as an overrun.

**How a fallback and an overrun are shown** (steps 3 and 4). Ruled, the owner,
2026-12-20: "yes, rule the margin mark, but tech debt it" (`docs/TECH_DEBT.md`, "How a fallback
and an overrun are shown is ruled before a mark has been drawn"). A mark in the margin beside the
paragraph; pointing at it shows one sentence; nothing prints. The two fallbacks are quiet notes. A
last-resort break and an overrun are warnings, the overrun the stronger. The four sentences are
the lead's proposals, not the owner's words:

- `fell_back_out_of_budget`: "This paragraph was too long to search in full, so its lines were
  set one at a time."
- `fell_back_no_legal_answer`: "No way of breaking this paragraph kept every line within its
  limits, so its lines were set one at a time."
- `last_resort_break`: "A word was too long for its line and was broken inside."
- `overrun`: "A line runs past the edge, because nothing in it could be broken."
5. **He drags the edge of the second linked frame to make it narrower.** During the drag the
   window shows a quick answer and stores nothing (T4). On release there is one record. The
   paragraph that runs into that frame is planned again across both widths, so lines in the
   first frame may change too.
6. **He opens the settings page and raises the charge for uneven neighbours.** The paragraph under
   the cursor is shown set with the new number, strained lines coloured. Nothing is saved. He
   applies it: one record. Undo puts the old number back.
7. **He undoes the resize.** The frame goes back, and its lines are worked out again, not loaded.
8. **He saves.** Saving never waits for the layout. What is not settled gets no proof, and any
   old one is removed. Whether and where a proof is written is decision 33.
9. **He sends the file to a colleague whose machine lacks one font.** She sees the text set with
   a named substitute and a list of the pages set differently. The document is unverified, not
   changed.
10. **A year later a newer Verity holds rules 2.** His document is still set with rules 1, as it
    was. A command offers to move it. A trial run lists the pages that would change and any gap
    or height setting that would no longer fall at a line's start. On his yes, one record; Undo
    puts rules 1 back.
11. **His colleague, still on the older Verity, opens the moved file.** If the saved form is one
    her program knows, the file opens for reading and says it was set by newer rules. If not,
    Record's version handling decides, and it must never show an earlier state as if current.

## 10. Proofs this brief owes

- **The same breaks everywhere.** One set of paragraphs, widths and line breaking settings gives the
  same breaks in a debug build and a release build, and the breaker uses no double (H3, X11).
- **Small cases worked out in full.** For small paragraphs, every allowed set of breaks is listed
  by an independent check, and the search's winning cost and breaks must match it. A search that
  merely beats first fit proves nothing.
- **The compulsory cases of this draft:** the hyphens-in-a-row case (section 4); the case of the
  box 9, the hyphen of 2 and the box 1 in a line 10 wide (section 4); the room of one line with
  words 6, 3 and 3, under both the headline and the body numbers (section 6); widths 100, 100,
  40, 100 where line three must still be told apart; each step of the tie order; a first line
  that is very loose, charged nothing for a line before it; a line with no give that fits
  exactly.
- **The arithmetic at its edges:** a shortfall and a give at 2 to the power 37; the ceiling test
  written as the cube of the shortfall against 100 times the cube of the give; a running total
  near its limit, refused and never turned into a ceiling.
- **The letters' limit binds:** a case like example E where two in a hundred binds, and one where
  no space remains to take the rest.
- **The old breaker against the new.** Ruled, the owner, 2026-12-19: "yes, the list fixed
  beforehand, but tech debt it" (`docs/TECH_DEBT.md`, "The comparison of the old breaker with the
  new rests on a list made on paper"). Both are run on the same paragraphs. Every difference is
  assigned to one cause on a list fixed beforehand; a difference that fits none is a fault; the
  dated results are kept. The list holds seventeen causes. The fourteen first ruled: no class before
  the first line; class edges on the strain; the exact score against floating-point; finer steps;
  sharing in proportion; a line ending only at a supplied break point; several spaces as one place
  to break; tabs and a break before a tab; the old breaker's least stretch of one step; its giving
  letters no room when no space is left; the tie order; the free last line; a lone word on a
  justified line; and trailing spaces and the caret's room. No catch-all such as "nearly tied" is
  allowed.
  **Three causes were added, the owner, 2026-12-20: "yes, add the three causes, but tech debt
  it"** (`docs/TECH_DEBT.md`, "The comparison's list grew by three before the comparison has
  run"). The fourteen become seventeen: letters give nothing in the first build (decision 60); the
  stored value "balanced" given its ruled meaning (decision 31); and the old breaker's silent
  limit of 300 break points. A cause is accepted for a paragraph only when it is shown to account
  for the difference.
- **Irregular widths.** The same paragraph under even widths and under changed later widths,
  where the earlier break must change, and each answer says how it was made.
- **Kept answers.** The answer with every kept answer used is compared with a fresh one with
  nothing kept: after edits, two separate frame resizes, adding and removing frames, moving a
  picture, changing tabs and changing a keep rule. Methods, findings and positions are compared,
  not only breaks.
- **The limits:** the work limit passed and reported; the fallback always finishing; another copy
  of the repeating width never causing a fall back.
- **Opening proves itself,** if a proof is ruled in: a document saved and opened with the same
  rules and fonts gives the same proof across every case of the suite; and the proof must catch
  each of a changed glyph offset, a moved frame origin and a different sharing of space, each
  changed on its own. The save sequences of section 8.3 pass.
- **Old rules still set old documents.** Once there is a second rules number, a document saved
  under the first opens with the first and gives its saved proof.
- **A missing font is told, never hidden.**
- **The stand-in passes the same cases as the real engine** (S8).
- **Faults planted and caught** (X6), with whole-function faults built: among them, the hyphen
  count left out of a candidate, the early stop put back, and the first line seeded "normal".

## 11. What this brief holds, and what it does not

**It holds:** the pieces a paragraph is made of; how a line and a paragraph are judged; the
line breaking settings; the searches; what a kept answer depends on; where the code lives; what any
saved proof must do; what happens on opening.

**It does not hold:**

- **Who lands the lines and how a width is found,** nor where ink may fall. The distributor brief.
- **Which outside code shapes the text.** A ruling of its own (H14), with its licence and its
  size.
- **A storage layout for a proof of the result.** Section 8 gives the requirements only.
- **Scripts beyond Latin,** text that runs right to left, and text set top to bottom.
- **Tables, equations and the other inserts** that the host renders through Typst today. Saved
  files hold Typst maths source, so removing that needs its own brief.
- **Exporters,** and what a reader's view shows.

## 12. Where this brief meets its neighbours

- **The distributor brief** (being redrafted beside this one). Its paragraph question is the
  request this engine answers (that brief does not yet use the ruled word), and its rule for
  when room ends is decision 61 here; the two must be ruled alike. Its decision on saved lines is
  decision 16 here. Its engine-name decision was struck in its draft 4: the one rules number of
  decisions 18 and 32 here covers its rules too. The third kind of kept answer, the landing, is
  its.
- **The text seam brief** (unruled). Its decisions 18, 20 and 21 fall away with Typst. Its
  decision 7, on what the answer holds, is decision 11 here. Its decision 17(a), whether lines
  are saved, is decision 16 here. The seam's answer must gain the method and the fallback name
  before the first answer that uses them.
- **The seam sheet, row 23.** Equal shares and `line_place` have an earlier ruling history. The
  move to sharing in proportion (decision 35) must be squared with that history explicitly.
- **Record.** Decision 18 adds a saved field to the project; decision 19 may add a proof. Record's
  decision 16 and open ruling 6 are answered by decision 16 here. Guide step 3 asks that the two
  Record builds write identical bytes and reopen each other's files; any change of section 8 is
  held to that.
- **Document.** The line breaking settings are Document's own saved form;
  the language stays on the base
  style and the project. Document's limits, which are unruled, would gain the limits of
  section 5.
- **Numbers.** As ruled on 2026-12-19, it gains the badness operation and the cause
  `line_badness` (decisions 51 and 52).
- **The stand-in engine.** It stays, as a fake that makes boxes of one width.

## 13. What this brief has not checked

- **Any code.** This writer read none. The facts about today's code in draft 7 come from
  `TEXT_ENGINE_PLAN_2026-12-19.md`, `CONSOLIDATED_PLAN_2026-12-19.md` and the review.
- **How the host's engine judges a line today** is set beside this brief, formula by formula, in
  `TEXT_ENGINE_PLAN_2026-12-19.md`'s section 2.5. This brief has not been checked against that
  section line by line.
- **How much old code decision 20 would keep,** over years.
- **Cost and speed.** Nothing was built, run or timed. The work limit has a provisional start of
  2,000,000 and is unmeasured. The figure of about 357,630 for the hard case is the checkers'
  reasoning, not a timing.
- **Whether the proof of the result can be made from drawn positions cheaply** on every save.
- **The host's recovery path,** which the review read and nobody has run.
- **Whether the Record alpha branches named for the two model families** are two complete, current
  builds. `TEXT_ENGINE_PLAN_2026-12-19.md` said no second Record build exists; the review says that
  needs qualifying.
- **Whether leaving a slot empty keeps the search sound** in every case. The review argues it
  does if skipping is a choice of its own; nobody has built it.
- **Whether widened letters can be drawn** by every font and every exporter Verity will have.

## 14. What follows

1. The owner rules on what remains. Of the decisions the breaker's interface hangs on, 1, 5, 12,
   51, 52, 53, 55 and 58 are ruled; 2, 16 and 20 are not. The points of section 17 need his word.
2. The save safety watch takes section 8.3 and 8.4, and proposes a form, with the end-to-end
   watch on the reopening proofs.
3. A blind read of this brief, which it has not had.
4. The word keeper, on the words this draft adds or leans on: candidate, resolved paragraph
   request, hard limit, soft limit, unverified, stage, last-resort break, fallback, overrun, and
   the clashes the review lists (box, measure, placer, stretch, mark, step, note, style). Two words
   are used differently in the two briefs: **stretch** is glue's give here and a run of slots in
   the distributor brief; **piece** is a box, glue, break point or tab here, and a working piece of
   a long docket there. **Story** is one text with its own chain of frames inside a docket, as the
   code has it (ruled 2026-12-19); its meaning goes in the word list. This brief keeps "position"
   for a place in the text and "slot" for where a line may stand, as the distributor brief does.
5. The lead writes each ruling into the guide: the parts table, S3, S7, S10, F3, the
   definition of the text engine, section 10, the host's allowed list, and open rulings 6 and 8.
6. A ruling on the outside code for shaping (H14).
7. **Owed: an amendment to the roster.** Rule W1 names only Numbers, Record and the text seam; the
   owner's ruling of 2026-12-19 to build the search and the Exact scheme twice goes beyond it.
8. **Owed: guide P3 squared with the ruled provisional layout.** P3 says a quick answer is worked
   out by the window alone; the ruled provisional layout while typing (decision 71) is worked by
   the engine and the distributor. The guide is not changed here.
9. The planner fixes the public interface and the task list, and the agreement check runs (W2).

## 15. Changes in each draft

**Draft 7,** from the second opinion and the checkers' verdicts. The plain account is near the
top, "What changed in draft 7 and why". Changed decisions: 1, 3, 7, 8, 9, 11, 12 and 40 (cells
mended), 13, 16, 18, 19, 20, 21, 23, 25, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 39, 41, 42,
44, 45, 46, 48 and 49. Decision 38 is marked unused. New decisions: 51 to 69, of which 51, 52 and 63
were ruled by the owner on 2026-12-19. Sections added: 4a (the three layers),
2a (rule A6) and 9a (rule A7). Section 5 is now the one field list, and 5a groups it. Section 8
is rewritten as requirements. Section 16 is corrected, and section 17 lists what needs the owner.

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

**Draft 5,** from the paper and the thesis, which the lead then said had each been read whole.

- **Corrected.** With lines of different widths the search does change: a candidate is kept for
  each line number. Hyphenating on a second try is a matter of quality, not of time. The charge
  for a tight line beside a loose one is not what keeps a paragraph even. Decisions 7 and 35 of
  draft 4 disagreed on how letters and spaces share; decision 35 stands.
- **Softened.** Spacing between letters is one way of drawing the letters' give, not a thing
  apart. The promise for narrow lines.
- **Decisions added.** 41 to 45. Decision 26 is now a setting of three.
- **Said plainly.** Setting part of a paragraph, and leaving a slot empty, are not in the
  paper.
- **Added on the owner's word.** Section 5a and decisions 46 to 50: presets and a settings
  page.

**Draft 4,** from `TEXT_ENGINE_PLAN_2026-12-19.md`, section 8.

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

**Draft 2.** Five things, from sources read on 2026-12-19 by a research agent.

- **A formula to start from** (section 4): TeX's whole-number way of judging a line.
- **Widening the letters as a pool of its own** (decision 7, section 4). Draft 1 had only
  spacing between letters.
- **Hanging punctuation judged while breaking** (decision 26).
- **The order of give as a numbered list with limits** (decision 25, section 5).
- **Only what changed is broken again** (decision 27, section 6).

## 16. Sources read

Each was read on 2026-12-19 by the writers of earlier drafts. Where a paper or thesis could not be
read, the program's own source was read in its place. Sources 1, 2, 3, 5, 8 and 9 were read again,
more fully, in the file the owner supplied (`Typesetting sources.txt`, 49,808 lines); the line
numbers given in this brief are lines of that file, or of the paper's and the thesis's own files
for sources 10 and 11. Those files are on the owner's desktop and are not in the repository.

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
    (1981), pages 1119 to 1184. Supplied by the owner as `1981 Knuth.txt`, 3,456 lines. Its
    figures survive only as captions, and some signs in its code are garbled.
11. Hàn Thế Thành, "Micro-typographic extensions to the TeX typesetting system", thesis,
    Masaryk University, Brno, 2000. Supplied by the owner as `Micro-typographic
    extensions.txt`, 5,075 lines. Its equations are partly garbled.

**Corrected in draft 7, from the review's check of the sources** (its finding 24):

- Source 10, lines 428 to 430: a line with no give is scored as infinitely bad in the paper, not
  "no badness at all", as draft 6 said.
- Source 10, lines 494 to 504: a positive and a negative charge have different formulas; "inside
  the square" is the positive case.
- Source 10, lines 2075 to 2088 and 2303 to 2309: the limit on narrowest widths that the paper
  needs before it stops trying ends early. Draft 6 left it out.
- Source 10, lines 2310 to 2333: the paper qualifies what "best" means when tries are made in
  turn. Draft 6 did not carry that over.
- Source 1: TeX's class edges, scale of charges and emergency behaviour are more exact than draft 6
  suggested; Verity's own choices are now named as its own.
- Source 11, lines 4194 to 4219: the suggestion of TeX's author keeps the larger relative use of
  the two pools as small as it can be, with steps; plain sharing in proportion is the smooth case.
- Source 11, lines 3993 to 4041: the readers' trial supports modest widening. It does not show two
  in a hundred is safe for every face, size and reader.

**What has and has not been checked.** The review checked the passages of the paper, the thesis
and the owner's file that this brief cites, and the public TeX and Japanese-layout sources. It did
not reproduce the claims about SILE, Adobe's programs, the whole of pdfTeX and microtype, Liang's
experiments or Cassowary. The transcriptions have damaged mathematical signs. Draft 6 said that
every source this brief rests on had been read in the original; nobody can now vouch for that, so
the claim is withdrawn. The references stay.

## 17. Points this draft could not settle

Each needs the owner's ruling. None is ruled here. Ruled on 2026-12-19 and no longer on this list:
the badness formula and `line_badness`; the three layers; the word "story"; no class before line
one; the Exact class edges; sharing spare room among spaces; a lone word on a justified line; the
two strengths of a line more or fewer; the tie order; two builds with a checker; the last layout
when a layout does not settle; the three kept answers with both softenings; when the room ends; what
"balanced" means; all eight scheme questions with an exact TeX match; building TeX once before
rules number 1 is frozen; the window's scale; and the sixteen decisions needed before Milestone 1.
Their
provisional numbers are still to be measured before rules number 1 is frozen.

1. **A preset field for how the lone word is set** (decision 58), left for later by the ruling.
2. **The forcing limit's fields and numbers** for asking "must" (decision 44), and the limits of
   letter spacing it waits on.
3. **How the letters join in the sharing of spare room** (decision 35), once the letters' own
   adjustment exists (in the first build they give nothing, decision 60); whether two in a hundred
   stands as the starting limit (decision 7), measured as section 5 proposes.
4. **What a proof promises** (decision 19): the drawn positions, or the narrower promise.
5. **The save-and-reopen design** (decisions 33, 34 and 37, and section 8.4), with the save safety
   watch: where a proof lives in each form; how the native save's way of adding to the file and
   the host's carrying of attachments change; what the authored-state fingerprint covers; how an
   older proof is removed; how older builds refuse cleanly when Record can open an earlier state;
   whether the `VPUB` minor version should mean anything; where font fingerprints and the shaping
   version live.
6. **How plainly "unverified" is shown** on opening, outside the case of a recovery, where R9
   already decides.
7. **How old rules are kept and repaired** (decision 20): the versioned description and the
   controlled repair of an old copy.
8. **The new limits of decision 62:** how many slots may be skipped before one line. The cap on a
   break's own charge and the last-resort charge are ruled, provisional, with the breaker's other
   ranges (2026-12-20, "yes, rule the four ranges, but tech debt it"; section 4).
9. **Is settled judged per project or per docket for the purpose of a proof** (decision 34)? The
   distributor brief has one run of laps for the project. Since a docket can hold several stories
   there is a third reading, per story, and the same question stands for the proof itself: per
   story, per docket or per project.
10. **Which part builds the proof** (section 8.3, requirement 12). Proposed: the door, from the
    answers handed to it.
11. **What else the engine hands the distributor** (decision 11): each line's ink in the answer,
    proposed. The font's stated rise and fall must be supplied, by the distributor brief's ruling
    of 2026-12-19. Neither is in today's answer, and no font's rise or fall is read today.
12. **The consequences of the three layers** (decisions 64 to 68): a scheme field, presets tied to
    one scheme, a document naming its scheme, a new rules number for each new scheme, and the
    cases every scheme must pass. The eight questions themselves are ruled (decision 63).
13. **Which TeX is the target:** Knuth's TeX alone, or also e-TeX's and pdfTeX's additions (the
    scoring paper, section I, point 7)?
14. **May the project install TeX,** which is a download, to prove the TeX scheme against real
    TeX's traces (the scoring paper, section F and section I, point 8)?
15. **The resume detail** of softening one (section 6): what is kept, and what makes a resume
    unsafe. Proposed.
16. **The pause's length** before a provisional layout settles (decision 71): a setting to try.
17. **On a line with more than one size, whose rise and fall count — the largest on the line or
    the largest in the paragraph?** Today a line's height is taken from the paragraph's size and
    the settings at the line's first letter only, though a size is kept for each letter.
18. **The TeX scheme and the guide's unit.** The scoring paper finds the TeX scheme matches TeX
    exactly only if a step is one scaled point, or while shortfalls stay small; the ruled step is
    one guide unit. How the exact TeX match of decision 63 is kept under that is open.
