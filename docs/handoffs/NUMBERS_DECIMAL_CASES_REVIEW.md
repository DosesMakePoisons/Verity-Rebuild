# Hand-off: review of the exact decimal cases, and a second opinion on the decimal's form

**For a ChatGPT reviewer, the strongest model available, at high effort. Written 2026-12-14
by the lead, on the owner's word ("Yes, write it").**

## Who is asking, and why

The owner is rebuilding Verity part by part in the repository `verity-rebuild`. Numbers,
step 1, is built and on `main`. Your independent review of 2026-12-14 found that the lead's
candidate cases for the exact side of the decimal missed a planted fault, and that the
candidate could not honestly be called a case writer's work. Both points were accepted.

What happened next: the candidate was dropped. A case writer (Claude Opus) that has not seen
the build wrote the cases again from the brief, in its own worktree. The lead replayed the
planted faults against them three times and sent the case writer back twice for what the
replays showed. The owner ruled on two points on the way. That work is now in front of you.

The roster's rule A3 says the reviewer comes from the other model family, and rule W4 says
the same of a second opinion. This hand-off asks you for both, as two separate jobs:

- **Job 1** is the review of the case writer's cases. Your task is to break them.
- **Job 2** is a second opinion on a written comparison of three ways the decimal could be
  held. Nothing in Job 2 is built, and nothing is to be built until the owner has ruled.

Do Job 1 first and write its reply before you open the comparison, so that an opinion about
where the decimal might go does not colour a finding about what it must do today.

## The owner's rulings of 2026-12-14, which bind both jobs

His words are quoted in `docs/briefs/NUMBERS_RULING_SHEET.md`, in the packet.

1. **N8 stands as it is.** 999,999,999,999,999,999 plus 0.0 is `decimal_range`: the sum
   carries the larger count of places and then needs 19 digits. No value is silently
   normalised and zero gets no exception. A finding that rests on the opposite reading is
   not a finding against the cases; put it under Job 2.
2. **X7 allows an expected result computed in the test**, "subject to the reference method
   and representative examples receiving appropriate review". You are that review. This is
   the heart of Job 1.
3. **The decimal's form is not ruled.** Three alternatives are to be compared and reviewed
   before any change.

## What you are given

A packet, `Numbers-Decimal-Cases-Review.zip`. Its `SHA256SUMS` lists every file.

| Folder | Contents |
|---|---|
| `cases/` | The four changed or new test files in full: `cases.rs`, `decimal_cases.rs`, `decimal_scan.rs`, `decimal_sum_cases.rs` |
| `cases.patch` | The same change as one patch against `main` at `7fb3412` |
| `notes/` | The case writer's notes, 1,140 lines, in four parts. See "What not to read first" |
| `rulings/` | The ruling sheet and the guide's section 20 as they now stand |
| `comparison/` | `DECIMAL_REPRESENTATION_COMPARISON.md`, for Job 2 only |
| `replay/` | The runner and fault definitions, the result lines of all three replays, and the tally script |

The baseline is the one you already checked: the Numbers tree
`7215ce381ac042db43105bedd91ff6936b4d0896`, which is what `main` holds. The patch changes
test files only. `crates/numbers/src/` is untouched, and you may read it: unlike the case
writer, a reviewer reads the build.

Your rules are `docs/BUILD_GUIDE.md` (N8, G1, sections 19 and 20), `docs/CODE_STANDARD.md`,
`docs/briefs/NUMBERS_BRIEF.md` (section 3.5 and the refusal table) and
`docs/plans/NUMBERS_PLAN.md` (sections 2, 3.7 and 7), all in the repository you have.

## What not to read first

`notes/` holds the case writer's reasoning. A reviewer is not shown reasoning before it has
looked for itself (roster section 3). So: read the brief and the four case files, form your
findings, and only then open the notes. One part of them you must then read: section A1, the
rule written out, because X7's review is of that rule against the brief. Say in your reply
what you had concluded before you opened the notes and what changed after.

## Job 1: the cases

### What is already known, so you need not find it again

- The case writer reports 70 tests passing and the Quick gate exiting 0 in its worktree. The
  lead ran the test program itself in scratch copies and saw it pass, but did not run the
  gate. **The Full gate has not been run.**
- The 134 planted faults and six sound controls of the earlier package were replayed three
  times. `replay/` holds every result line.

  | Replay | Caught by the scan | Caught by a hand-written case | Controls passing |
  |---|---|---|---|
  | After the first writing | 134 | 63 | 6 of 6 |
  | After the first return | 134 | 131 | 6 of 6 |
  | After the second return | 134 | 134 | 6 of 6 |

- Your own fault, a product of exactly 18 nines refused when neither side is 0, 1 or -1, was
  planted against the first writing. Two named cases and the multiply scan failed. Those
  files' code has not changed since.
- **The 134 are the lead's faults and yours, and the case writer was told the families that
  the scan alone caught** before it wrote the rows that now catch them. So "134 of 134 by
  hand" measures rows written to a described target. It says little about a fault nobody
  has yet thought of. The header of `cases.rs` records what the case writer had been told.
- The 134 entries repeat one another on purpose; the earlier reconciliation counted 100
  distinct behaviours. That grouping was not redone.
- **Not re-run:** the nine shared-misreading experiments, which test a misreading the scan's
  rule shares with the build.

### What to look for, in this order

1. **The scan's rule against the brief (X7).** `decimal_scan.rs` computes its expected
   results with five functions: `kept`, `at_places`, `rule_sum`, `rule_difference` and
   `rule_product`. For each, say whether it gives what N8, Dec 1, Dec 3 and Dec 4 give, for
   every pair of valid decimals, and show an input where it does not. A wrong rule that
   agrees with a wrong build is the worst outcome here, so compare the rule with the brief
   and not with the build.
2. **The rule's own working.** Every step is meant to stay inside 128 bits with its bound
   written beside it, and to report a failed step as a failing case and never as an expected
   refusal. Find a walked or sampled pair where a step passes its bound, or where a failure
   of the test's arithmetic would be read as the right answer.
3. **A sound build the cases reject.** Any correct way to write `plus`, `minus` or `multiply`
   that fails a named case or the scan. The six controls are a start, not a proof.
4. **A wrong build the cases pass.** A realistic fault that survives all 70 tests. Aim first
   at what the replay could not: faults outside the eight described families, faults that
   show for only one order of the sides or one operation, and a misreading shared by the
   rule and the build. Plant it and show the run.
5. **The hand-written examples, as examples.** X7's ruling asks for representative examples
   to be reviewed. For the 21 rows added to `decimal_cases.rs` and the 69 in
   `decimal_sum_cases.rs`: is any expected answer wrong by the brief; does any row use the
   scan's rule or depend on it; can any row not fail (the case writer names some zero rows
   that cannot, by its own account; say whether they should stay); is any family thinly held.
6. **What the walk leaves out.** The scan walks 109 digit values at every count of places and
   a seeded sample. Name a class of pair it cannot reach that a named case does not cover.
7. **The headers.** `cases.rs` and the scan now say who wrote what, having seen what, and
   which results are computed. Say whether each sentence is true, and whether anything a
   later reader would need is missing.
8. **The code standard and the guide's section 19,** where the lints would not catch a break.

### What to give back for Job 1

For each finding: the rule or brief statement, and whether it is ruled or proposed; the file,
line and function; **a failing case** (roster rule W3), meaning the exact input, what was
returned, what should have been, and your exact working; and the harm if it stood. A finding
without a case is marked "no case" and says what evidence is missing. Order by harm. Then say
what you tried that found nothing, by item of the list above.

## Job 2: the comparison

`comparison/DECIMAL_REPRESENTATION_COMPARISON.md` compares three forms for the decimal: (1)
significant digits with an exponent and the places kept, (2) a packed 128-bit decimal of 36
digits and 36 places, and (3) today's decimal with a wider exact result between steps. It
recommends 3 now with the range of 2 for the unsaved wide result, 1 in a narrow form as a
separate ruling on N8, and against 2 as the saved form. The lead wrote it without building
or measuring anything, and says so.

Try to break it. In particular:

- **Three claims it asks a reviewer to attack** (its section 7): that the narrow form of
  alternative 1 accepts every value today's type accepts and answers the same wherever
  today's type answers; that the wide result of alternative 3 never needs more than 128 bits
  in any operation offered on it; and that no brief needs a saved value of more than 18 real
  digits. For the third, read the briefs, not the comparison's account of them.
- **The case against alternative 2.** Is it fair? The comparison says a product needs about
  240 bits, that a loss could no longer always be an exact fraction, and that the digits no
  longer fit a saved 64-bit item. Say if any of these has a cheap answer the lead missed.
- **What is missing.** A fourth form worth comparing; a cost of alternative 3 the comparison
  does not count, such as what a chain of exact steps must do; anything in the save, the
  door or the script host that one of the forms breaks and the table does not show.
- **The owner's words.** He asked for the most exact capability and flexibility "without
  sacrificing deterministic behavior, preventing silent information loss or introducing
  unnecessary complexity into ordinary operations", and for no zero-specific exceptions.
  Say whether the recommendation meets that, and whether the one rule about zero that
  alternative 1 needs is an exception in his sense.

Give back, for Job 2: each claim you checked and how; each you could not check; where you
would recommend differently and why; and the questions the owner should be asked before he
rules. Keep it apart from the Job 1 reply.

## What you must not do

Change nothing in the repository or its worktrees, and commit nothing. Do not read the old
Verity repositories or look for them. If you cannot run a check, say so; never report what an
unrun check would show.

Your findings are advice. A finding checker will try to disprove each one before it reaches
the owner, and nothing you recommend is ruled until he says so.
