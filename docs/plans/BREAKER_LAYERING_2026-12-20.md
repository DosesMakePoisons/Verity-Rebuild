# The breaker: how its code is layered and scaffolded

**Written 2026-12-20 by the planner, on the lead's order, from the owner's word of that day:
"yes, commit and push, then start the planner. We are looking for the most economical and
efficient, yet dynamic and open way to layer and scaffold all of this code."** Everything here is
proposed, except what section 1 quotes as ruled. Nothing was built, compiled, run or timed.
Its words were brought in line the same day with the words the owner ruled then: the request
(once "the question"), the standing give (once "the background") and line facts (once "the
facts"), as guide section 2 defines them. Later that day "fallback" was kept to its ruled sense
alone, on the lead's order. Later still, on the lead's order, sections 4.3, 5 and 8 were brought
in line with the task list's revised interface (its sections 4 and 9).

For the breaker's builder and twin builder, the case writer and the owner. It sets the shape the
breaker's own plan and task list (owed, W2) will fill in; the first build step has its own,
`docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`.
Sources: `docs/briefs/TEXT_ENGINE_BRIEF.md` draft 7 ("the brief");
`docs/plans/CONSOLIDATED_PLAN_2026-12-19.md` revision 2 ("the plan");
`docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md` ("the scoring paper"), sections D and E;
`docs/TECH_DEBT.md`; the guide; and Numbers' public surface.

## 0. The test of every choice

The owner's four words, read as tests. **Economical:** the least code and the fewest parts that
do the job. **Efficient:** no work done twice, and nothing built before it is needed.
**Dynamic:** a new scheme, preset or way of searching is added without reopening what is built.
**Open:** nothing he has marked as an aim is closed off; the aim on record is profiles for other
programs (`docs/TECH_DEBT.md`, "Profiles for other programs are an aim, not yet a design"). Where
two layerings are both sound, the one with fewer parts is chosen, and what the other would have
bought is said.

## 1. What is ruled

From the brief; nothing else here is ruled. Three layers: a **preset** is numbers an author can
change, a **scheme** is a swappable part answering eight questions for the search, and the
**search** is fixed (decision 63). Exact is the first scheme; TeX is built once, before rules
number 1 is frozen, and must match real TeX (decision 69); profiles for other programs are an aim.
The breaker may use Numbers alone; the measurer stays in the window; the window may use the
breaker directly (decisions 12 and 40). Badness and sharing by weights are worked in Numbers
(guide N3). Also ruled: whole steps of the guide's unit; class edges on the strain; a break's
charge outside the square; three limits; the search contract; first fit and whole paragraph
first; two builds of the search and Exact, with a try-everything checker (decision 15). Each
scheme declares its own step and ranges, and charges may be rewards (section 4a).

## 2. The parts

```
  window (the Windows host, outside the core)
    measurer: fonts, shaping, pieces in guide units (window counts x 50,800)
    resolves one paragraph's line breaking settings
    calls the breaker; hands its answer to the seam's check; then lands it
          |  a request and a scheme
          v
  breaker (new crate, in the core, whole numbers, uses Numbers alone)
          |  the badness of a strain; a length shared by weights
          v
  Numbers (exists; gains two operations, one cause and their refusals)
```

Three places, and no fourth.

- **Numbers** gains the two operations and nothing else of line breaking. Both are named
  roundings, and N3 keeps every rounding and its cause in Numbers. Neither knows what a line is
  beyond its cause's name.
- **The breaker** is one new crate, proposed as `crates/breaker` (`verity-breaker`). It holds the
  pieces, the search, the join to schemes, the Exact scheme, the limits, the answer and the
  setting of a chosen line. The gate's `verity-text-engine` row and the guide's parts table change
  with it, in one commit (the plan, step B1b).
- **The window** keeps everything that reads a font or a document: the measurer, the resolving of
  a paragraph's settings from the project and the paragraph, and the hand-over to the seam.

Placement, the door and the seam never name the breaker (brief, section 7). Document will store
the line breaking settings in a form of its own, and never a breaker type.

**One crate for every scheme, not a crate each.** A crate costs a manifest, a row in the parts
table, a gate entry and a test program of its own (X3). While every scheme is Verity's own and in
the core, that buys nothing. A crate for each scheme would let a scheme be gated alone, and let a
profile be added without touching the breaker's crate. That is worth it only once profiles for
other programs are a design. The join of section 4 is what would then move, unchanged, into a
crate of its own.

## 3. Inside the breaker

At most two levels of module (standard, section 7). Proposed files:

| File | Holds | Uses |
|---|---|---|
| `lib.rs` | The crate's comment, its modules, and the one way in: break a paragraph | All below |
| `piece.rs` | The four kinds of piece; the request: pieces, the list of widths and what follows it, how it starts, the step it counts in, the way of searching, the work limit | Numbers |
| `scheme.rs` | The join: the eight questions, the line facts handed over, the declaration, and the two lists the search offers (what runs when the last try fails, and tie orders) | `piece.rs` |
| `exact.rs` | The Exact scheme's answers, and its settings: the preset's resolved numbers, made by a checked maker | `scheme.rs`, Numbers |
| `search/line.rs` | Judging one line: its line facts from the running sums (one sum taken from another, except across a tab), checked against the scheme's ranges, the work counted, the scheme asked | `scheme.rs`, `limits.rs` |
| `search/first_fit.rs` | First fit, and the fallback, which is a stated first fit from the paragraph's start | `search/line.rs` |
| `search/whole_paragraph.rs` | Candidates kept apart (decision 53), line numbers counted as one (54), ties by the scheme's order, when the room ends (61) | `search/line.rs` |
| `limits.rs` | The three limits and the count of work, with work set aside for the fallback | Nothing |
| `answer.rs` | The answer: the lines, the method, any fallback reason and the findings, under fixed names | `piece.rs` |
| `set.rs` | Setting a chosen line: where each piece stands, by Numbers' sharing under `line_place` | `answer.rs`, Numbers |
| `refusal.rs` | The crate's one error type (H7), each refusal with a fixed name | Nothing |

**Why each line between them is where it is.**

- **The pieces apart from the search.** The measurer makes them, and later the stand-in (J3).
  They are fixed into rules number 1 (`docs/TECH_DEBT.md`, "The pieces of a paragraph are ruled on
  paper"). The search reads them, and nothing in the breaker makes them.
- **The search apart from the scheme.** The search walks, sums, keeps candidates, counts work and
  runs the fallback. The scheme judges one line from the line facts it is handed. The scheme never
  sees the paragraph, the candidates or the work count. The search never works out a score, a
  class or a charge. So a scheme can be checked alone against its original, and swapped.
- **The join apart from Exact.** `scheme.rs` names only questions and line facts. No file of the
  search names Exact.
- **The limits apart from both.** The limits, the rule for when the room ends and the fallback
  are the search's, the same under every scheme (brief, section 6).
- **The answer apart from the search.** The window reads the answer, and later the seam does. Its
  names are published (`docs/TECH_DEBT.md`, "The names an author is told are fixed before any
  state has been seen"), so a change inside the search must not touch them.
- **Setting a line apart from breaking.** It runs after the breaks are chosen, for the chosen
  lines only, and it moves no break.

**One way in.** The window calls one function with a request and a scheme. A new way of
searching is one file under `search/` and one value in the request; the call does not change.

**A trait for the join, used through a reference.** The standard allows a trait only at a seam
(section 5). This is the ruled seam, and it has two users from the first build: Exact, and the
case writer's test scheme with signed charges and a step of its own (the plan, step B1b). Used
through a reference, it spreads no generic parameter through the search. The other choice, a
closed list of schemes that the search matches on, would give exhaustive matching and no
indirect call, but every new scheme would reopen the search's files.

## 4. The join between search and scheme

### 4.1 What the search hands over for every line it tries

From the scoring paper, E2:

- the try number;
- the line's number, and whether the widths still differ from here on;
- the line's width;
- its natural width, including the standing give and what the break adds if taken;
- its stretch by order (finite, fil, fill, filll), its shrink, and the letters' give, kept apart;
- any give the try adds to every line;
- the break point: its kind (space, hyphen made by the measurer, hyphen in the text, last resort,
  forced, other), its signed charge, and whether it is the paragraph's end;
- whether this is the first line;
- the candidate's memory, in the form question 7 declares.

### 4.2 The eight questions

| # | The question (ruled wording) | When it is asked | The search hands over | What comes back |
|---|---|---|---|---|
| 1 | Can this line be set on this try? | Each line tried | The line facts of 4.1 | Yes; no; or no, and stop considering this start |
| 2 | Its score | Each line tried | The line facts, with any give the try adds | A score, a whole number in the scheme's declared range (Exact: hundredths, from Numbers' badness) |
| 3 | Its class | Each line kept, and one refused but kept by the fallback | The line facts and the score | A class: a small whole number whose meaning is the scheme's |
| 4 | How the score and the break's signed charge combine | Each line kept | The score, the charge, and whether the break is forced | The line's cost, a signed whole number (Exact: ten-thousandths) |
| 5 | The charges for earlier lines and for the last line | Each line kept | The line facts, this line's class, and the memory | A signed charge to add |
| 6 | The tries and the fallback | Once for each paragraph asked | Nothing beyond the scheme's own settings | The tries, each with its threshold, the kinds of break point it allows, any give it adds and what counts as success; and what runs when the last try fails, which under Exact is the fallback |
| 7 | What is remembered about earlier lines | Once, then for each line kept | At first nothing; then the memory before, the line facts and the class | The memory before line one; then the memory after this line |
| 8 | How exact ties are settled | Once for each paragraph asked | Nothing | One of the tie orders the search provides |

At the end of each try the search also hands the scheme the open ways to the end, each with its
total, its count of lines and its route, so the scheme can judge success (question 6).

The memory is the scheme's own small value. The search only asks whether two memories are the
same, and puts them in a fixed order. It never reads inside one. Its exact form is fixed in the
breaker's plan, before B1b.

### 4.3 What a scheme declares

- **Its name and version.** The name is the value of the settings' field 0. The version says which
  rules number first listed it (decisions 64 and 67, proposed).
- **Its step:** the size of the step its numbers count, as an exact ratio of guide units, above
  nought. Exact declares one unit; TeX will declare one scaled point, 3,175/4,096 of a unit (the
  scoring paper, D18). The request states its own step, and the way in refuses a request whose
  step is not its scheme's. This is the lead's reading of the ruled word "declaration", not the
  owner's words; the refusal, `step_differs`, he ruled on 2026-12-20.
- **Its ranges:** the published range of every number it takes and gives back. Exact's: a
  shortfall and a give each within 2^37 steps; charges from nought up to their caps; scores from
  0.00 to 10,000.00.
- **Optionally, a bound** on how much a difference in memory can change any later cost, so that
  the search may thin its candidates safely (the scoring paper, D15). It is held now, as
  `most_memory_difference`; Exact declares none, and no search thins by it before TeX.

### 4.4 What each side promises

**The search** assumes no unit. It never assumes that a total does not fall, and never prunes by
cost on that assumption. It checks every number against the scheme's ranges before asking, and a
line past them is ruled out on its own. It asks in a fixed order, and counts every question as
work.

**The scheme's** answers depend only on what it is handed. The same question gives the same
answer on every run. Every number it gives back is within its declared range (decision 68,
proposed).

### 4.5 Built now, though Exact does not need it

Stretch by order, and the standing give, change the running sums and the line facts of every
line. Reopening them later would reopen both builds of the search. So they are built now. Exact
is handed a standing give of nought and reads only the finite order. The other choice, building
only what Exact needs, is less code at B1b, at the price of reopening the sums in both builds at
BT.

## 5. How a second scheme is added

When TeX is built (the plan, step BT):

**What changes.**

- A new file, `crates/breaker/src/tex.rs`, with the TeX scheme's answers and its own settings.
- One entry in the list of schemes the program knows, under a new rules number (decision 67).
- The search's two offered lists gain one entry each: what TeX does when its last try fails,
  which is to keep the last start alive (the scoring paper, D14), and TeX's tie order, which
  follows its walk (D16). Keeping the last start alive is not a fallback: the guide's fallback
  is setting the lines by first fit after the whole-paragraph search could not finish (ruled
  2026-12-20). This is the one planned reopening of the search, and it is why TeX comes before
  rules number 1 is frozen.
- Numbers gains a rounding cause for TeX's whole-number steps. TeX divides and drops the
  remainder, and N3 makes that a named rounding. The cause's name is published, so it is ruled
  with the scheme.
- TeX's own cases, and the cases every scheme must pass, are run on it.
- The measurer makes TeX's pieces, such as its last-line glue of infinite order (D7). That is
  the window's work, not the breaker's.

**What does not change:** `limits.rs`, `exact.rs`, the window's call, the seam, Placement, and
Document's saved form, where the scheme's name is a value in a field that already exists. The
task list's section 9 corrects the earlier list: `piece.rs`, `scheme.rs`, `answer.rs`, `set.rs`,
and the walk with its proved stop, will change when TeX is built, in both builds together.

A new preset changes no file: it is numbers in one scheme's settings.

## 6. How a preset reaches the scheme and the search

```
  the author's preset fields (the project's layer, the paragraph's layer)
     -> the window resolves one paragraph's fields
     -> the scheme named in field 0 makes its settings, by a checked maker
     -> the scheme, holding its settings
  the window's measurer
     -> the request (pieces, widths, start, step, way of searching, work limit)
  break a paragraph (request, scheme)  ->  the answer
```

The search reads only two of the preset's numbers itself: the way of searching (field 1, which
the paragraph's own stored value overrides) and the work limit (field 16). The scheme reads every
other field. The limits on pieces and on candidates kept are the program's published limits, not
the author's (brief, section 5).

| What is checked | Where | How often |
|---|---|---|
| Each field within its range | The scheme's settings maker | Once, when the settings are made |
| Field 0 names a scheme this program knows | The window, when it picks the scheme | Once |
| The count of pieces, and every piece's numbers, within the breaker's published ranges | The request's maker | Once |
| The request's step is the step the scheme needs | The way in, before any work | Once |
| A line's numbers within the scheme's ranges | `search/line.rs` | Each line; a line past them is ruled out alone |
| A strain within 2^37 steps | Numbers' badness | Each call; a second guard, never expected to refuse |
| Work done, and candidates kept | `limits.rs` | Throughout the search |

## 7. What is deliberately not built now

| Not built | Why not now | What would bring it in | Where it would go |
|---|---|---|---|
| Best fit | Ruled to wait until asked (decision 5) | The owner asks for it | One file under `search/`, on `search/line.rs` |
| True balancing | Ruled tech debt, to be tried on headlines ('"Balanced" does not yet balance') | Headings still uneven under the Headline preset's charges | A search of its own, under `search/` |
| Letter give | Ruled: nothing gives at first (decision 60). The box keeps a place for it, set to nought | Step L1, before rules number 1 is frozen | `exact.rs` and `set.rs`; the line facts already carry it apart |
| Leaving a slot empty | Deferred until slivers are seen (decision 8) | Slivers beside a picture on a real page | A choice inside `search/whole_paragraph.rs`, one more line fact, and a field in the answer; a new rules number |
| Working pieces | Nothing needs them (the plan, section 8) | Step 16, synthetic dockets | Outside the breaker |
| The measurer in the core | Ruled tech debt ("The measurer is still in the window") | A ruling on outside shaping code (H14), once the breaker works in the window | A crate of its own; the breaker unchanged |

Each with a later step of its own in the plan: resuming (K2), kept answers (K1), the estimate
(E1), hyphenation (S4), hanging (L2), a line more or fewer (the tries exist, asking for one does
not), the TeX scheme (BT) and the presets page (P1).

## 8. The twin builds and the checker

**Shared:** the brief; the public names and signatures, fixed in the breaker's plan before B1b
(the plan, section 3, item k); one set of case files, run unchanged against each build, with their
fixtures' form and fixed seeds (X12); and the checker. **Never shared:** any code under `src/`,
the builders' own checks, notes and reasoning, until both are done (roster A2 and W1).

**The checker** (the plan, step BK) is written by the most capable model available (roster W1,
ruled 2026-12-20), from the brief alone, in the breaker's tests. It lists every allowed set of
breaks for paragraphs of up to about a dozen break points. It works each line's Exact cost
itself, from the brief, with Numbers' badness, and picks the winner by the Exact tie order. So
it checks the search and the Exact scheme together, and agrees with neither build by
construction. The case writer's test scheme, with signed charges and
its own step, is run through each build's search to check the join.

**The comparison.** Each build writes its answers for one seeded list in one plain text form, and
the two files are compared line by line. Each difference is sorted as W1 says: a fault in one
build, a faulty case, or a question for the owner.

**Numbers comes first.** For B1a both builders extend the same kept Numbers crate, each in its
own worktree. One extension is kept and the other is thrown away, as W1 says. For the breaker both
builds are kept until the debt is revisited ("Two builds of the breaker"). Roster W1's "one build
is then kept" is owed an amendment for that ("The guide carries three of twenty-five owed
amendments").

## 9. Where this layering could turn out wrong

1. **The join is short of a question or a line fact.** It would show when TeX is built, which is
   late. To see it early and cheaply: before the interface is fixed, walk the scoring paper's table
   D, row by row, against the fixed join, on paper; and run B1b's test scheme, with signed charges,
   a step of its own and a different memory, through the search.
2. **The memory makes too many candidates.** With a hyphen limit of nine and four classes, up to
   forty may be kept at one break ("The search contract is ruled before the search has run"). It
   would show in B2's timed case of 300 break points, and in its counts of work (P5). The cure is
   inside the search, through the optional bound of 4.3. The layers would not change.
3. **The step.** The breaker counts steps of the request's own step; Numbers' sharing counts
   units. For Exact in the window one step is one unit, so the two agree. For a scheme in scaled
   points the arithmetic is the same but the label is wrong, when its lines are set. It would show
   on BT's paper, beside the brief's open point 18. The cure then is a ruling: convert in `set.rs`,
   or give sharing a form that names no unit.
4. **Rounding causes are one closed list in Numbers.** Each scheme whose steps round adds a cause
   there. So "a new scheme without reopening what is built" holds for the breaker, but not for
   Numbers. It would show when TeX's paper counts its roundings. If profiles for other programs
   become a design, a scheme may need a way to name its roundings without a new Numbers cause each
   time, by ruling.
