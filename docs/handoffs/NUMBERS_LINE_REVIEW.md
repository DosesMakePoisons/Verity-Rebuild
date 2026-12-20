# Hand-off: the review of Numbers' line operations

**For a ChatGPT reviewer, the strongest model available, at high effort. Written 2026-12-20
by the lead, on the owner's word: "yes, keep the Claude build, but tech debt it".**

## Stop first: who may do this review

Roster rule A3 says the reviewer comes from the family that did not write the build being
kept, and that whoever wrote the other build sits the review out. Two builds of this change
were made. A Claude model wrote the one kept. A ChatGPT model wrote the other, the twin, in
the worktree `numbers-line-twin`. So you must be a ChatGPT model, in a fresh conversation.

**Stop, and tell the owner at once, if any of these is true of this conversation:**

- it built the twin, or any part of it;
- it has read the worktree `numbers-line-twin`, its files or its report;
- it reviewed the plans or the brief for this change;
- it has seen the builder's report or the notes named under "Do not read" below.

The owner then starts a clean conversation. Do not carry on and say nothing: a review by
someone who has seen the other build is not a review (rules A2 and A3).

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. Step 1 is the Numbers part. The owner has added two
operations to it: the badness of a line, and a length shared out by weights. The line breaker
will call them later, and what they work out ends up saved in documents. Two builders made
them apart. The owner chose to keep the Claude build on a close call, and asked for that
choice to be looked at again in the light of this review. The guide's rule B10 says no change
reaches the main line without a blinded review, and rule B10a says part of that review is
done on a copy of the code with the comments hidden. You are that review. Your job is to
break the change. This is task T21 of the plan.

You are not shown the builder's reasoning, and you should not ask for it.

## What you are given

The kept build, uncommitted, in the worktree
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-line-build`
(branch `numbers-line-build`, on commit `c504463`). Work there and only there. Read it
there, or from a copy the owner gives you. You change nothing in it, with the one exception
under "What to give back".

What the change is:

- a new file `crates/numbers/src/line.rs` with two public functions, `line::badness` and
  `line::share_by_weights`;
- one new cause, `LineBadness`, and three new refusals, `StrainRange`, `NoWeight` and
  `WeightRange`;
- "Used by" lines and small comment changes in `rounding.rs`, `refusal.rs`, `lib.rs`,
  `working.rs`, `decimal.rs`, `length.rs` and `ratio.rs`;
- the case writer's cases under `crates/numbers/tests/`: `line_badness_cases.rs`,
  `line_share_cases.rs`, `line_scan.rs`, `line_draws.rs`, `line_reckoning.rs`,
  `line_control_cases.rs`, two fixtures, and lines added to `interface_cases.rs` and
  `refusal_cases.rs`.

`git diff --cached c504463` in that worktree shows all of it. (If it shows nothing, try
`git diff c504463` and `git status`, then say which you used.)

Read these first, as your rules:

- `docs/BUILD_GUIDE.md`: section 2 (the words: shortfall, give, strain, badness, weight,
  share, ceiling), rules N2, N3 and N4, rules B10 and B10a, H11, and section 20 (tests,
  rules X1 to X15). Labels say what is ruled and what is only proposed.
- `docs/CODE_STANDARD.md`: how code is written here.
- `docs/AGENT_ROSTER.md`: rules A1 to A9 and W3.
- `docs/briefs/NUMBERS_BRIEF.md`: the brief. **Section 3.9 is the contract**: statements
  Lin 1 to Lin 8, its two tables of worked rows, and its closing list. Every decision in it
  is ruled, but the closing list says which workings are the brief writer's and not the
  owner's own words. Where a working there is wrong, say so.
- `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`: tasks T21 to T23 only, and the
  eight points Q1 to Q8 in its section 4.

### Do not read

These hold the builders' and the readers' reasoning, or work that would let you copy it:

- `docs/plans/NUMBERS_LINE_BUILD_REPORT.md` (the builder's own report);
- `docs/plans/NUMBERS_LINE_TWIN_NOTES.md`;
- `docs/proofs/` for this change;
- `docs/reviews/` (the one file you write goes there; read no other);
- `docs/handoffs/NUMBERS_LINE_BUILDER.md`, `NUMBERS_LINE_TWIN_BUILDER.md` and
  `NUMBERS_LINE_CASE_WRITER.md`;
- the other worktrees (`numbers-line-twin`, `numbers-line-cases` and any other), and the
  main checkout;
- any old Verity repository. Do not look for one.

## How to read: two passes (rule B10a)

**Pass 1: a reading copy with the comments hidden.** Make one numbered copy of each changed
source file under `crates/numbers/src/`, with every comment taken out: line comments (`//`,
`///`, `//!`) and block comments (`/* ... */`). Keep the line numbers of the real files, so
a finding can name a real line. Keep whole files, so you see the types, callers and callees
the new code touches, not only the changed lines. Keep the real checkout and its tests
untouched.

Do not make the copy inside the worktree. Make it in your own scratch folder outside every
repository, by a short script that reads the worktree's files and writes the stripped,
numbered copies elsewhere. Take care that a `//` inside a string is not a comment. If your
tooling can write nowhere outside the worktree, tell the owner and ask where; do not write
into `src/` or `tests/`.

Before you open any comment, write down for each function in `line.rs`, and for each place
the other six files changed, what the code does: its answers, its refusals and the order of
its checks, its limits, and any side effect. Write down what you could not tell without a
comment. This first reading is part of your findings file.

**Pass 2: with the comments.** Now read the real files. Compare each comment and each
"Used by" line with your first reading, with the brief, with the real callers, and with the
tests. Mark each claim that has no match in the code, or no evidence. A mismatch may be a
code defect, or a comment that says what is not true.

The owner rewrites every comment in his own words (H11) and judges a "Used by" line on
whether it is true. So judge them on accuracy only, and do not propose dropping any. Both
operations are called by nothing yet; their lines should say so.

## What is already known, so you need not find it again

These are facts to test, not reasons to trust. Your job is to find what they missed.

- The Full gate passes in the worktree, and 81 of 81 Numbers tests pass.
- The kept build and a second build, made apart from it, gave identical answers and
  identical refusals on 608,534 seeded inputs.
- 69 faults were planted by hand. 64 of the 68 that compiled were caught. Of the four not
  caught: one is a change that can never alter an answer; three change the wording of a
  refusal's one-line sentence, which no case reads, because the owner has not yet worded
  those sentences.

## What to look for

Order your effort as the list is ordered, which is the order of harm.

1. **A wrong answer, loss, cause or refusal.** An input for which `line::badness` or
   `line::share_by_weights` gives an answer, a loss, a cause or a refusal that differs from
   what section 3.9 requires. Work the expected answer with whole numbers or exact
   fractions, and show the working. Aim at: the limits of Lin 1 (2^37 and 1/2^37, a ratio
   held in lowest terms, such as 2^38 over 2); the two sides of the ceiling (4,641/1,000
   against 4,642/1,000, and 4,442/957, which is below it by the test but answers 10,000.00);
   exact halves of both signs in sharing; a total of 0; a total of plus and minus
   2^53 - 1; a weight list of one; zero weights among others; weights up to 2^63 - 1.
2. **An overflow.** Any step that could pass 128-bit working, or 64-bit sums, for inputs
   inside the stated ranges. Redo the bounds of Lin 4 and the working of Lin 7 yourself, then
   find the actual order of the operations in the code. In particular, check that no
   product the brief says is formed only after a test is formed before it.
3. **A refusal that should come and does not, or the wrong one of two.** Check the order of
   Lin 5 (the range check first, before any working) and of Lin 8 (weights taken in order,
   the sum checked at each step; a negative weight is `weight_range` even among zeros).
4. **Whether `no_weight` and `weight_range` can ever both hold.** The lead judged they
   cannot, against a reader who thought the header of the refusals file was made untrue.
   Say which of them is right, and show why: an input that makes both hold, or the reason
   none can.
5. **The loss.** Is the loss handed back always the result minus the exact value, as an
   exact fraction in lowest terms, both below the ceiling and at it? Below the ceiling it
   must lie strictly between -1/2 and +1/2; at the ceiling it must be the true loss, below
   nought. Does the last place of a sharing always lose nothing?
6. **Each place taken once from the running total.** Is every place worked from the running
   sum of weights, never as a sum of rounded shares, never share by share? Can a build that
   does it share by share pass the cases? (Ten among 1, 1, 1 is the row that tells them
   apart.)
7. **A "Used by" line that is not true,** and a comment that says what the code does not.
   Judge on accuracy only (see above).
8. **Cases that would let a wrong build through.** For each statement Lin 1 to Lin 8 and
   each worked row, is there a case that would fail against a wrong build? Name a wrong
   build the cases would pass, and say what you changed in your mind to make it. Look at the
   scan and draw files in particular: do they check answers against a separate reckoning, or
   against the same working as the code?
9. **Anything the brief leaves a builder to decide alone,** and the builder decided. State
   the choice and what else could have been chosen.
10. **Breaks of the code standard or of the guide's section 19** that the lints would not
    catch.

## What you may run

You change nothing and commit nothing. Run only read-only commands, and the tests if you
wish. These two are safe:

- `cargo nextest run -p verity-numbers --no-fail-fast`
- `git diff --cached c504463`

`git status`, `git log` and `git diff --stat` are read-only too. Do not run `git add`,
`commit`, `merge`, `pull`, `push`, `reset`, `checkout` or anything else that changes
history or files (roster A7; a guard blocks them). If a gate is running in the worktree (the
file `target/gate.lock` exists), shell commands there are blocked; wait, or tell the owner.
If you cannot run something, say so and stop on that point. Do not report what it "would"
show (roster A4).

You may write a small scratch program or script to check an answer, but only outside the
worktree and outside every repository, and only with your own exact arithmetic. Say what you
wrote and what it showed.

## What to give back

Write your findings to one file in the worktree:
`docs/reviews/NUMBERS_LINE_REVIEW_FINDINGS.md`. It is the only file you create there. Then
paste the same text to the owner in the conversation. Write in plain words; the owner is not
a programmer by trade and reads this himself.

Open the file with your first reading from pass 1, then the findings. For each finding:

- the rule or the brief statement it breaks (Lin 1 to Lin 8, N2, N3, a standard rule), and
  whether that rule is ruled or only proposed;
- the file and the line, and the function;
- **a failing case** (roster rule W3): the exact input, the answer the code gives, the answer
  section 3.9 requires, and your exact working. Where no input shows the fault, the exact
  reason it is a fault, and the evidence you could not get. **A finding with neither a case
  nor a reason is not a finding. Leave it out.**
- what you would change, in a sentence or two. You do not change it yourself;
- how much harm it would do if it reached a saved document.

Order findings by harm. After them, say what you tried that found nothing, by item of the
list above, so the owner knows what was covered. **If you find nothing, say what you tried;
a review that confirms nothing still says what it tried.**

A finding checker will then try to disprove each finding. Your findings are advice: the
owner rules, and nothing you recommend is ruled until he says so.
