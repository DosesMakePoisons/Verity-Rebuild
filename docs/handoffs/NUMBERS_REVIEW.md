# Hand-off: the review of Numbers

**For a ChatGPT reviewer, the strongest model available, at high effort. Written 2026-12-10
by the lead, on the owner's word ("Yes, do both").**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. Step 1 is the Numbers part: lengths, child steps,
ratios, decimals, angles, skews, quarter turns, named rounding, and the rounding from a
double's bits. Every later part computes with these types, and what they hold is what gets
saved. A Claude model built the part. The roster's rule A3 says the reviewer comes from
the other model family, and the guide's rule B10 says no part reaches the main line
without that review. You are that review. Your job is to break the part.

You are not shown the builder's reasoning, and you should not ask for it. Use a
conversation that has not seen the twin build of this part, and do not let the twin
builder see this one.

## What you are given

The joined work, uncommitted, in the worktree
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-build`. Read it there, or
from a copy the owner gives you. Change nothing in it.

Read these first, as your rules:

- `docs/BUILD_GUIDE.md`: sections 2 to 5 (the words, the principles, Numbers N1 to N8,
  where doubles are allowed), 19 (hygiene) and 20 (tests). Labels say what is ruled.
- `docs/CODE_STANDARD.md`: how code is written here.
- `docs/briefs/NUMBERS_BRIEF.md`: the brief. Every decision in it is ruled. Its numbered
  statements (Gen, Len, Rat, Rnd, Dec, Ang, Skw, Chi, Dbl) are what the part must do.
- `docs/plans/NUMBERS_PLAN.md`, sections 2, 3, 3.12 and 7 only: the public interface, what
  each item promises, where `working_fault` is returned, and the 128-bit working.

Then review:

- `crates/numbers/src/`: the part.
- `crates/numbers/tests/`: 50 tests holding about 1,600 named cases. All but
  `build_cases.rs` were written from the brief by a case writer who never saw the code.

Do not read `docs/plans/NUMBERS_BUILD_NOTES.md`, `docs/plans/NUMBERS_CASES_NOTES.md` or
`docs/reviews/`: they hold the builder's and the readers' reasoning. Do not read the old
Verity repositories or look for them.

## What is already known, so you need not find it again

- All 50 tests pass, and the Full gate passes in the worktree.
- A fault planter planted 74 faults by hand from the brief's own list; all 74 were caught.
  `docs/proofs/NUMBERS_FAULTS.md` holds the record. You may read it: it is evidence, not
  reasoning.
- **The owner ruled that a branch no input can reach returns one refusal of its own,
  `working_fault`.** The builder counts 48 such lines in 27 functions. The fault planter
  changed 24 of those branches to return a wrong value, and every test still passed. No
  case can reach them. The only guard on each is the bound written in its function's
  comment.

## What to look for

Order your effort as the list is ordered.

1. **The bounds beside the `working_fault` branches.** For each function that returns
   `working_fault`, read the bound in its comment and try to find an input that reaches
   the branch. An input that makes any public operation return `working_fault` is the most
   valuable finding you can make: give the input. Equally, a bound that is stated but does
   not follow from what is written is a finding even without an input.
2. **Wrong answers.** An input for which a public operation returns a value, a loss, a
   mark or a refusal that differs from what the brief's statements require. Work the
   expected answer exactly, with whole numbers or exact fractions, and show the working.
   Aim at the limits (plus and minus 2^53 - 1 for a length, 2^63 - 1 for a ratio's top and
   bottom, 18 digits and 18 places for a decimal), at exact halves on both sides of zero,
   at zero, and at the largest and smallest finite doubles.
3. **A refusal under the wrong name, or the wrong one of two.** Where two causes hold, the
   brief's table fixes which is returned.
4. **A working value that does not fit 128 bits** where the plan's section 7 says it does,
   or an operation refused only because a working value is large (brief, Gen 7).
5. **Two spellings of one value** that compare as different, or one that compares as equal
   to a different value (G1; brief, Gen 1).
6. **A double anywhere in the crate,** including a bare literal such as `1.5`, which the
   cases do not scan for.
7. **Cases that cannot fail.** A case that would pass against a wrong build, or a brief
   statement that no case guards. Name the statement and the wrong build that would pass.
8. **Breaks of the code standard or of the guide's section 19** that the lints would not
   catch.

## What to give back

A written reply the owner will paste to the lead. For each finding:

- the rule or brief statement it breaks, and whether that rule is ruled or only proposed;
- the file, the line and the function;
- **a failing case** (roster rule W3): the exact input, what the part returns, what it
  should return, and your exact working. A finding without one is marked "no case" and
  says what evidence is missing;
- how much harm it would do if it reached a saved document.

Order findings by harm. Then say what you tried that found nothing, by item of the list
above, so the owner knows what was covered: a review that confirms nothing says what it
tried. Write in plain words.

A finding checker will try to disprove each finding before it reaches the owner. Your
findings are advice: the owner rules, and nothing you recommend is ruled until he says so.
