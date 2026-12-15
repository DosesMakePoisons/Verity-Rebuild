# The exact decimal cases: the clarity read

**2026-12-14. The clarity reader (Sonnet) read the case writer's five exact decimal test
files against the code standard, without the notes, the reviews or the build. It proposed
and changed nothing. Its proposals are set down here in its order, shortened, and then
sorted by the lead. Paths are under `crates/numbers/tests/` in the worktree
`numbers-decimal-cases`.**

The reader ran no tool: its line counts and arithmetic are from reading. The code standard
is a draft, so every rule cited is proposed unless marked; guide X1, X5 and H11 are ruled,
and X7's reading was ruled on 2026-12-14.

## The proposals

**1. `cases.rs`, lines 16 to 27: the opening comment carries history.** (Standard 8.) "Rows
added", "supplied pairs" and "what each had seen" tell how the file came to be, and name one
case file's notes in a shared header. Proposed: say only that the three files write out every
expected result apart from the scan, and that the scan computes its own. Also "the three
tests in `decimal_scan.rs`" should be "each test".

**2. `decimal_scan.rs`, lines 1 to 33: the self-check claims, read against the code.** Each
claim is true, but four are looser than the code:

- "The first side is the greater" means the order of the written pair, digits then places,
  not the decimal's own order by amount. A reader will take it as amount.
- "Reaches values of many digits" means at least 15 digits, not an end digit, at least once
  on each side.
- The fourth check, that a walk reaches a decimal and a refusal, is missing from the list,
  and it counts what the rule gave, not what the build gave.
- "Every pair was visited" should say every pair of the grid.
- The second working of the end digits is another build of the same rule. It guards a slip
  in the arithmetic, not a misreading of the rule.

Wording: "Under the owner's X7 ruling that stands only while two things are reviewed" has no
clear subject; "of the test's own, apart from the part" is hard to read.

**3. Names in `decimal_scan.rs` that clash or mislead.** (Standard 3.)

- `SHOWN` beside an imported function `shown` that means something else; the field it limits
  is `first_differing`. Proposed `MOST_DIFFERENCES_SHOWN` and `shown_differences`.
- `Walk.reversed` is a promised count and `Tally.reversed` a counted one, and "reversed" does
  not say from what. Proposed `promised_greater_first` and `greater_first`.
- `Tally.taken` counts the rule's decimals; "taken" elsewhere means accepted by the build.
  Proposed `rule_decimals` and `rule_refusals`.
- `Walk` as a type name: the word list gives "walk" to carrying a point through nested pages.
- Shadowing: `let ends = ends(...)`; `for &digits in digits`; a parameter `end_digits` with a
  function's name.
- The three seeds are bare numbers. Proposed three named constants and how they were chosen.
- Bare 18 where `MOST_PLACES` is meant, and a 19 that is a different number.
- `WIDE` is signed and used only by its size.
- The five rule functions are not verb phrases, but nor are their neighbours (`seen`,
  `plain`, `refused`). Decide the convention once; do not rename these alone.

**4. `decimal_cases.rs`: `joined`, `NINES` and the repeated pair type.** `joined` joins
nothing: it works an operation on two decimals. `NINES` is named for its value, not its
meaning, and its comment calls the largest digits "the most digits". `Result<(i64, u8),
Named>` is written out in every test, while the scan has its own alias `Written`. Three
other files import these helpers from a case file. Proposed: `combined`, `LARGEST_DIGITS`,
one shared alias, and all of them moved to `support.rs`.

**5. `decimal_sum_cases.rs`: the families are interleaved.** (Standard 5; X2.) The first
table was extended in rounds: zero-plus rows, then limits, then zero-minus, then limits,
then zero-plus again. The second holds three families: the 18 gaps, four rows at 2^64 that
are limits, and seven middling rows. Proposed: reorder the rows by family, or better, one
test per family, with the 2^64 rows moved to the edge file. Drop the opening comment's
remark about the 400-line limit.

**6. `decimal_edge_cases.rs`: one test, three subjects.** Narrow workings, zero products and
cancelling sums share one table of 108 lines behind a lint allowance. Proposed three tests,
each under 60 lines, so the allowance goes. Delete the sentence about 23 free lines: it is a
count true only on the day.

**7. Case names.** "Minus 18 nines" is also the operation's name, giving "0.0 minus minus 18
nines"; write "-18 nines". Places are "with 18 places" in some rows and "at 18 places" in
others; use "at". One row spells 17 and 18 places out in zeros that cannot be counted. "Gap"
is not a word in the guide.

**8. Split `decimal_scan.rs`, which is at 399 of 400 lines.** Proposed a second file for which
decimals the scan walks (the end digits, the ends, their checks, the draw and its constants,
about 110 lines), leaving how a walk compares a pair. Put `ends` before `check_ends`, which
checks it.

**9. Comments on items in the scan.** The comment on `end_digits` is a run-on. `Tally::check`
does not say that a pair the rule could not work counts as differing. The comment above
`PROMISED_DIGITS` speaks for four constants. `Walk` does not say what no promised count means.

**10. `scan` does two jobs,** the grid and the sample. Proposed `walk_ends` and `walk_sample`.
A pair of booleans read as `.0` and `.1`, and two draws hidden in one `zip`, are harder than
two named values.

**11. Smaller.** The loop that walks a table and finishes is written 23 times in the crate;
a shared `expect_all` would be a ruling for the whole crate. `shown`'s comment should say
what it does.

**Found sound.** Every row carries a rule and a statement. The reader worked many case names
against their values and found none untrue. The promised counts 109, 2,071, 4,289,041 and
2,143,485 are right. The bounds written beside the rule functions hold. Functions are within
the standard's length, nesting and parameter limits; imports are in order.

## The lead's sorting

**Take now.** These make a comment true or exact, or stop a reader being misled, and touch
only the new files.

- 2, in full: the scan's opening comment is what an X7 reviewer is told to rely on.
- 3, except the type name `Walk` and the rule functions' names.
- 5 and 6: one test per family. Rows move; none changes. The lead will check by machine
  that the set of rows (name, call and expected result) is the same before and after.
- 7, for the new rows only.
- 8: the split is needed anyway, since nothing more fits in the file.
- 9 and 10.

**Take in part.**

- 1. The history goes, but not the one fact a reviewer needs. The other family's reviewer
  asked, twice, that the header keep apart the rows written from the brief and the rows aimed
  at described wrong builds, because X7's ruling makes the written-out rows evidence and
  their independence is what they are worth. That is the state of the file, not its history.
  Keep one sentence of it, without "added", dates or who saw what, and keep the pointer to
  the notes.

**Leave for a separate change.**

- 4. Renaming `joined` and `NINES` and moving the helpers to `support.rs` touches older rows
  and two files outside this change. The shared alias can come with it. Worth doing, apart.
- 11, `expect_all`: a change to the whole crate's tests, for the owner to rule.
- `Walk` as a word: for the word keeper.
- The naming convention for test helpers (verbs or participles): one decision for the crate.

**Not taken.** Renaming the five rule functions. Two outside reviews have accepted them as
written, and the reader itself advises against renaming them alone.

After the changes: the rows compared by machine, the fourteen targeted checks, the replay and
the Full gate again. A file split and renamed fields change text the other family has read,
so the result needs to be shown to it once more, as a comparison and not a fresh review.

## What the owner chose, 2026-12-14

The lead's hand-off (`docs/HANDOFF_2026-12-14.md`) then recommended narrowing the sorting
above: land the cases, take only what makes a comment true, split the scan file, no third
reading by Codex. The owner said "Yes, land them". So the order is:

- **Take:** 2, in full; and 8, the split.
- **Everything else above is left** for the next time someone works in these files: 1, 3, 5,
  6, 7, 9 and 10 as well as 4 and 11. No row is added, removed or changed.
- **No comparison for the other family.** The split moves text; the lead checks by machine
  that every row and every promised count is unchanged, and replays the planted faults.
