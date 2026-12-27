# The breaker's first build: the builder's report

Written on branch `breaker-build`, on `553923f`. The lead added the last section on 2026-12-27, when
the case writer's and the checker's tests were joined to it and it was brought into `main`.

## Files

Added: `crates/breaker/Cargo.toml`; `src/lib.rs`, `answer.rs`, `exact.rs`, `limits.rs`, `piece.rs`,
`refusal.rs`, `scheme.rs`, `search.rs`, `search/first_fit.rs`, `search/line.rs`, `set.rs`;
`tests/cases.rs`, `tests/cases/build_cases.rs`, `tests/fixtures/build.cases`; this report.
Changed: the root `Cargo.toml` and `Cargo.lock`; `xtask/src/parts.rs`; `xtask/tests/cases.rs`;
`xtask/tests/cases/test_use_cases.rs`; the "Used by" comments in `crates/numbers/src/` `lib.rs`,
`line.rs`, `rounding.rs`, `length.rs`, `ratio.rs`, `decimal.rs` and `refusal.rs` (comments only);
`maps/`.

Addenda 1, 2 and 3 were taken in.

## Gates, as printed

- T18: `quick gate: passed in 6 s`, exit 0.
- T19: `quick gate: passed in 2 s`, exit 0.
- T20: `quick gate: passed in 1 s`, exit 0.
- T21: `quick gate: passed in 1 s`, exit 0.
- T22 to T24, one gate: `quick gate: passed in 1 s`, exit 0, after one run that failed with
  `FAILED: crates/breaker/tests/cases/build_cases.rs: 738 code lines, over 700`. The tables were then
  moved to a fixture. T22's line measuring has no user until T23's first fit, and an answer
  needs T24's places, so neither could pass the lints alone. The last Quick gate printed
  `quick gate: passed in 4 s`, exit 0.
- Full: the first run gave `full gate: FAILED in 68 s`, exit 1, with a wildcard dependency
  (cargo-deny bans) and the 60-second budget passed. After the dependency was pinned, the second
  run printed `full gate: passed in 21 s`, exit 0.

## Readings beyond the order and the addenda

1. A glue's shrink counts at most its natural width ("it never closes up past nought"), in the
   line facts and in sharing. The proved stop depends on it.
2. A break point with no box after it is not an end, since it would leave a line with no box
   (addendum 3). So a paragraph with no box at all is one line.
3. For a shortfall above nought, the give tested against the ranges is the finite stretch plus
   the try's added give, and each infinite order on its own.
4. `attempt` counts from 0. Line numbers count from 1 and stop at the first slot of the last run
   of equal widths; `ahead` is `Same` from there on. "No more room" numbers the lines the same way.
5. An overrun's `excess` is the natural width less the width, so it can be nought or below when
   the line was ruled out by the ranges alone.
6. The work count saturates at 2^64 − 1; a count of lines or glue past 2^32 − 1 is `piece_range`;
   a total past 128 bits is `scheme_range`. No refusal is ruled for any of these.
7. Setting shares by the highest stretch order the line holds. The try's added give takes no
   share.
8. Exact's `succeeded`: a try succeeds when any way exists.
9. `rest()` is `None` when there are no pieces, even when no line was set.
10. Reading 1: `work()` reports first fit's work.
11. Sharing by shrink cannot be reached through first fit, which never takes a line wider than
    its slot. It is built as section 4.4 states it.

## Where the documents disagreed

- The order says not to run the Full gate; the lead's brief asked for it at the end. I ran it.
- The order's interface gives `verity-numbers = { path = "../numbers" }`. The workspace and
  cargo-deny need `version = "=0.0.0"` as well, so I added it.
- The order allows no other test file, but the standard puts large tables in `.cases` fixtures
  and the gate's line count made one necessary. So the tables are in
  `tests/fixtures/build.cases`, and `build_cases.rs` carries an H9 reason (554 code lines).
- The brief's section 4a gives Exact two tries; ruling A1 gives one. I built one.

## Names not in guide section 2

`Spacing`, `Perfect`, `LoneWord`, `GlueWithoutGive`, `NothingToShrink`, `Strained`, `Measure`,
`Running`, `kept`, `waiting`, `settle`, `Walk`, `LineWalk`, `Walked`, `Chosen`, `End`, `visit`,
`note`, `within`, `advance`, `natural_lengths`, `tail_from`, `count_of`, `length_of`,
`next_stop`, `Work`, `done`, `HOLDS_CLASS`, `MOST_SIZE`, `HUNDREDTHS`, `TEN_THOUSANDTHS`; in
the checks, `TestScheme`, `box_of`, `units`, `table`, `rows`, `judge`, `broken`, `placed`,
`tested`, `written`, `declare`.

## Not done or not checked

The refusals' sentences are proposed, and no check pins them. The lone-last-word charge on a
paragraph's only line is not pinned: those rows set field 11 to nought. No faults were planted.
The whole-paragraph search was not built in this order; see the second order below.

# The second order: the whole-paragraph search (T26 to T29)

## What was built

- `search/whole_paragraph.rs`: the search. One candidate for each break point, line number and
  memory; the proved stop; the tie order; the three limits; the tries; no more room. A candidate
  holds its last line and a link back, never a route.
- `search/walk.rs`: the walk both ways of searching share, moved out of `first_fit.rs`, which
  now uses it. First fit's own answers and work are meant to be unchanged; its cases are to be
  run again, since its code moved.
- `limits.rs`: the limits on pieces and on candidates, and the budget. `piece.rs` now keeps the
  work limit. `lib.rs` runs the search and the fallback in place of reading 1's stopgap.
- `scheme.rs`: comments only. `Scheme::can_set` states the lead's obligation: never yes for a
  line squeezed past its full shrink.
- Checks: `tests/cases/build_whole_paragraph_cases.rs` and `tests/fixtures/build_whole_paragraph.cases`. The
  test scheme in `build_cases.rs` gained a few words and now keeps that obligation.

The public interface is unchanged.

## Gates, as printed

T26 to T29 were written together, so there was no Quick gate after each task: the search cannot
pass the lints without its tie order, its limits and its way in.

- Quick, twice: `quick gate: passed in 5 s` and `quick gate: passed in 1 s`, both exit 0.
- Full, first run: `full gate: FAILED in 50 s`, exit 1. One row of my own checks had the wrong
  work for a tab (12; it is 13, with the comparison of two ways at the end). The row was mended,
  not the search.
- After it, Quick: `quick gate: passed in 1 s`, exit 0. Full, second run:
  `full gate: passed in 15 s`, exit 0. Only this report's text changed after that.

## Section 4.4 needs one more line

Each try after the first costs one unit of work, charged when it begins (decision 36, ruled by
the owner). Section 4.4 leaves it out. Built as ruled, on the lead's word of 2026-12-26.

## Readings beyond the order

1. The line number in a candidate's key is the next line's, so two candidates count as one when
   every width still to come is the same.
2. The candidate at the paragraph's start, and each at its end, count among the 50,000 kept.
3. An empty list with "no more room" gives the method `whole_paragraph`, no work and no fallback
   reason, whatever the scheme. The limit on pieces is tested before it.
4. A break point the try does not allow costs nothing.
5. A line within the declared ranges whose unused give is past a length's limits is ruled out
   alone, since it cannot be stated. It needs more than 65,000 glues of the largest stretch.
6. A scheme that says a try with no way to the end succeeded is not believed: the next try runs.
7. A scheme with no tries falls back as `fell_back_no_legal_answer`.
8. A line that ends at a last-resort break on a try that allows them carries no finding, as in
   first fit. `Finding::LastResortBreak`'s own comment could be read the other way. Exact never
   allows one, so nothing shows it today.
9. A refusal the scheme gives for any line tried refuses the paragraph, even if that line would
   not have been chosen. 4.4 says so for `scheme_range`; it is read the same for the others.

## What was compared outside the repository

A throwaway program listed every set of breaks for 400,000 random paragraphs of up to nine
groups, under Exact and under a scheme with random costs below and above nought, memories, tries
and stops. It measured lines and counted work by its own code. Breaks, costs, `rest()`, work, and
the fallback at one unit under the limit all agreed. With its tie order turned round it reported
2,505 differences, so it can fail. It was written by the builder, from the same readings, so
it is not independent of them. It is not kept.

Times seen once, in a release build, one width, no last-resort breaks: 300 words, 5,206 units,
under 1 ms; 12,000 words in lines of about 4 to 5 words, 207,181 units, 23 ms.

## Doubts and what was not checked

- Long paragraphs can still fall back, now with the reason given. 12,000 words in lines of about
  30 words passed the 2,000,000 limit, after about 0.2 s, and were set by first fit.
- Comparing two tied routes counts one unit however long they are, as ruled, so the time of a
  paragraph with very many ties is not bounded by its work. None that was slow was found.
- `build_cases.rs` was over 400 code lines before and is now 579.
- A debug build and a release build were not compared case by case. No faults were planted in
  the search itself. T30 and T31 are not done. The desktop does not call the breaker yet.

## Names not in guide section 2

`Candidate`'s fields `before` and `memory`; `Reached`, `Search`, `NotFound`, `FellBack`,
`Refused`, `Key`, `Budget`, `OutOfBudget`, `MOST_PIECES`, `MOST_CANDIDATES`, `Start`, `open`,
`ends`, `kinds`, `winner`, `goes_before`, `later_break_first`, `back_from`, `in_real_slots`,
`choose_lines`, `take_line`; in the checks, `reached`, `limits`, `allowing`, `is_bare`, `stops`.

## After the joined run and the blinded review (the lead, 2026-12-27)

The independent tests and the checker were joined, and T30 was run: 1,000 draws from the pinned
seed and 1,000 from each of 40 others, with no wrong answer. Of 15 faults planted in the search the
independent tests caught 14. The other, an extra try that costs no work, was caught by the
builder's table alone. The blinded reviewer compared 120,000 more paragraphs with a program of
their own and found no wrong breaks.

Fixed after the review: a line past the declared ranges because it is too loose was reported as
an overrun, with an excess below nought. The brief says such a line is not an overrun. Three rows
of the builder's own tables had pinned the wrong report and were corrected. Two rules without a
test have one: the highest order of infinite stretch, and the refusal of a line whose stretch is
past what a length holds.

**To settle before J1.** None gives a wrong break.

1. Work is counted for each end, not for each piece stepped over. A run of 48,000 space break
   points with no box between took 3 s inside the limit. Ruling A5 makes one break point of a run
   of spaces, so the window should not send it.
2. When a try ends, each way's breaks are copied out for the scheme, and no limit counts them. The
   Exact scheme keeps few ways. A scheme with a richer memory may not.
3. First fit has no limit, as ruled. Where every glue can shrink to nothing it is slow: 20,000
   such words took 5 s.
4. A tab at the end of a nearly full paragraph has no break before it, since no box follows. The
   paragraph then falls back and reports an overrun.
5. A line that fits exactly is refused when its glue adds up to more stretch than a length holds.
   It needs 65,536 glues of the largest stretch.
6. An overrun that ends at a last-resort break reports only the overrun. Whether it should report
   both is not ruled.

T31's timings on ordinary paragraphs, and a debug build's breaks against a release build's, are
not yet recorded.

## After the blind attack, and the fixes the owner asked for (the lead, 2026-12-27)

A fresh reviewer who was told no earlier finding tried to break the engine. It gave no wrong
answer by its rules, but some rules gave a reader bad lines. The owner said "Yes fix". The new
rules are `docs/handoffs/BREAKER_ADDENDUM_4.md`, readings 30 to 37.

| Weakness | Before | After |
|---|---|---|
| Of 400 paragraphs of 60 words, those with a line far looser than first fit's, at 150 pt | 57 | 1 |
| The same at 110 pt | 215 | 5 |
| Lines past a full stretch in 300 words at 330 pt with a word 407 pt wide | 43% | 0% |
| 96,002 pieces, mostly space break points with no box between | 8.3 s | 0.02 s |
| Two words, a tab and a word that fit one line | two lines | one line |

The first two rows need `extra_give`; they were measured with a twentieth of the line's width.
**J1 must pass it,** as a twentieth of the *narrowest* line's width: at nought there is no
second try. The widths of letters were estimates, not
a real font's.

A case writer who did not read the engine wrote the new cases and the checker's new rules. 4,000
draws in the ordinary run and 160,000 more from 40 other seeds agree with the checker. They found
one fault, a line looser than the settings allow and not reported, which is fixed. Of 51 planted
faults 47 were caught. Of the other four, three change no answer, and the fourth now has a row.

Of the points listed above, 1 is fixed. Points 2, 3, 5 and 6 stand. Point 4 no longer sets the
whole paragraph by first fit, but a tab at the end of a line too full to hold it still moves the
last word down or reports an overrun. Two more stand: a one-letter edit can move lines above it, as
a whole-paragraph search does, and text with a different width for every line passes the work
limit at about 80 lines.

**After the second blinded review** (the lead, 2026-12-27). The reviewer matched the engine with a
reference of their own on 6,000,000 random paragraphs, and found ordinary paragraphs unchanged from
the first commit, work included, on 600,000. Fixed: a tab after the last word could hide that the
word was too wide for every line; comments that had gone stale; two rules without a test. The
review also found that a narrow run of lines opening into a wider one could set one word to a line,
to keep a long word whole for the wide line. The owner said "Yes, fix it first", and reading 38 does:
a last try may split such a word, at a charge. Six texts set in 540 shapes of narrow and wide lines
each, with an extra give of a twentieth of the narrow width and estimated letter widths, gave these
counts of lines over a fifth empty with no space in them:

| Text | Before | After |
|---|---|---|
| A long web address | 204 | 0 |
| Two web addresses | 368 | 28 |
| A long chemical name | 310 | 24 |
| A long German word | 462 | 0 |
| Many long words | 453 | 212 |
| Plain words | 24 | 24 |

Plain paragraphs came out the same, work included, on 99,996 random draws. Two points about the
rules stand, for the owner:

- **A split can leave one letter alone** at the edge of a line. The window can prevent it by
  offering no last-resort break within two letters of either end of a word.
- **Without `extra_give`, a split word can leave a half-empty line.** J1 must pass it.

Two break points side by side with equal totals are taken by the later one, whatever their kinds.
It cannot be seen in print.

**After the third blinded review**, of reading 38 (the lead, 2026-12-27). The reviewer's own
reference agreed on 10,000,000 random paragraphs, and 300,000 draws from three other seeds agree
with the checker. Fixed: two faults no Exact paragraph can reach, in how a charge of nought is
range-checked and in which earlier winner a charged try is held against. Standing:

- **Widths that keep alternating** between narrow and wide, for 60 lines, with many long words,
  can pass the work limit. The second try's lines then stand, after about a third of a second on
  every edit. One narrow run beside a picture took 6 to 77 ms for 150 to 2,500 words.
- **Columns about 5 em wide** split ordinary words of 10 to 14 letters about twice as often as
  before, and about a quarter of those splits leave one or two letters before the break. Where no
  line is under 8 em, no such word was split.

## Letters give, step L1 (the lead, 2026-12-27)

The owner said "Yes, start" to teaching the engine to adjust the spacing between letters. The
rules are `docs/handoffs/BREAKER_ADDENDUM_5.md`, readings 39 to 44. Beside today's engine, on 400
mixed paragraphs of real type at each width, these lines were a lone word or had spaces over
three times their usual width. The new engine's last column has letters and an extra give of a
fiftieth, which **J1 should now pass** in place of a twentieth.

| Column | Today's engine | New, before | New, after |
|---|---|---|---|
| 12 ems | 872 of 4,940 | 1,808 of 4,951 | 992 of 4,891 |
| 16 ems | 266 of 3,524 | 624 of 3,532 | 323 of 3,496 |
| 24 ems | 38 of 2,200 | 88 of 2,205 | 38 of 2,178 |
| 32 ems | 2 of 1,577 | 18 of 1,578 | 2 of 1,555 |
| 40 ems | 0 of 1,216 | 5 of 1,211 | 0 of 1,204 |

From 24 ems up the two now do as well as each other. In narrower columns the new engine leaves
more lines over three times and fewer alone or over five times: 341 against 427 at 12 ems, and 67
against 107 at 16. It shares a line's room between spaces and letters from the start, where
today's moves the spaces first, so more of its lines have their letters moved a little.

A case writer who did not read the engine found one fault, now fixed: in a slot whose standing
give shrinks, a word that fits once its letters close could still be split. The checker then
agreed on 7,200 random paragraphs in the ordinary run. The blinded reviewer's own reference agreed
on 5,600,000 more, and with no letter give the engine answers exactly as before, work included, on
3,000,000. Of 30 planted faults 29 were caught, and the last now has a row. One older fault stands:

- **With a loosest strain and an extra give both set,** the second try can put a line that is too
  wide in place of a first answer that was legal, against reading 36. For example, widths 100, 50
  and 100, loosest 1/2, extra give 10, boxes of 60, 40 and 70 with fixed glue of nought between.
  Nothing sets a loosest strain today. Fix it before anything does.
