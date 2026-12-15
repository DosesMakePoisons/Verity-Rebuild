# Hand-off: the twin build of Numbers

**For a ChatGPT model, the strongest available, at high effort, working through Codex.
Written 2026-12-10 by the lead, on the owner's word ("Yes, start it").**

**Brought up to date later on 2026-12-10,** after the owner's rulings of that evening. What
changed: the plan and the task list were amended for the refusal ruling (`working_fault`),
two bounds in the plan's section 7 were corrected, and the owner froze what you build (see
"Exactly what to build"). The worktree is at `main`'s commit `71f06f3`.

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. Step 1 is the Numbers part: lengths, child steps,
ratios, decimals, angles, skews, quarter turns, named rounding, and the rounding from a
double's bits. Numbers decides what is saved, so the roster's rule W1 has it built twice,
by builders who do not see each other's work. A Claude model is building it now. You are
the twin builder: you build the same part, from the same texts, apart.

The two builds are then run against one set of cases, written from the brief by a case
writer who has seen neither build. Where the builds differ, the difference is a fault in
one build, a faulty case, or a question the brief did not answer. One build is kept and
the other is thrown away. A build that follows the plan's interface exactly can be
compared; one that does not cannot.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-twin`, on the branch
`numbers-twin`, at the same commit as `main`. Open Codex in that folder. Do not read or
write the main checkout, the worktrees `numbers-build` and `numbers-cases`, or any other
Verity folder. Never read the old Verity repositories or look for them.

The guards described in `docs/handoffs/GUARDS_FOR_CHATGPT.md` apply to you, and their files
are in this worktree under `.codex/`. The owner trusts them through `/hooks` before you start;
until he has, they do nothing. Do not edit them. They do not stop you opening the other
worktrees, so keeping out of those is yours to do.

## What to read first, in the worktree

- `docs/BUILD_GUIDE.md`: the rules. Labels say what is ruled.
- `docs/CODE_STANDARD.md`: how code is written here.
- `docs/briefs/NUMBERS_BRIEF.md`: the brief. Every decision in it is ruled.
- `docs/plans/NUMBERS_PLAN.md`: the crate, its files, the public interface (section 2),
  what each item promises (section 3), the lints, and the 128-bit working (section 7).
- `docs/plans/NUMBERS_TASKS.md`: the ordered tasks (section 2) and the open points
  (section 3). Do not use section 4, the cases owed, as a source of tests to copy.
- `docs/plans/NUMBERS_OPEN_POINTS.md`: the lead's answer to each open point. Follow it.

## What you must not read

These are in the worktree because they are on `main`, and each describes the first build or
what its readers found in it. Reading one would make the two builds the same build:

- `docs/reviews/`, every file in it;
- `docs/proofs/NUMBERS_FAULTS.md`;
- `docs/WORDS.md`;
- `docs/handoffs/NUMBERS_REVIEW.md`.

If you have already seen any of them, or reviewed the first build in this conversation, say
so before you start and stop. The twin must be built by a conversation that has not.

## Exactly what to build

The ruled interface of step 1 and nothing else: plan section 2 as amended, with its 78
functions and the eleven refusals, `working_fault` the last of them. The later briefs ask
Numbers for more (seven causes, roundings from a double that take an origin, equal shares of
a length, a double rounded to a ratio). The owner ruled on 2026-12-10 that none of it is built
now, so that the two builds can be compared. Plan section 3.12 says where `working_fault` is
returned: a step that no input can reach returns it, never a made-up value and never another
cause's name, and the bound that shows why is written beside the step.

## What to build

The crate `verity-numbers` in `crates/numbers/`, task by task in the plan's order, with
the one line added to `members` in the top `Cargo.toml`.

- **The public interface is the plan's,** name for name and signature for signature.
  Private modules and everything inside a function are yours.
- **No other part and no outside code,** in the build and in the tests (H8, H14). The
  gate refuses it.
- **Whole numbers only.** No `f32` or `f64` anywhere in the crate.
- **The lint list is strict:** no `unwrap`, `panic`, indexing or `as`. Files hold at most
  400 lines and functions at most 60.
- **Your own checks** while building go in `crates/numbers/tests/cases/build_cases.rs`,
  taken in by `crates/numbers/tests/cases.rs`. Write no other test file: the rest of
  `tests/` is the case writer's.
- **Comments are a first draft.** The owner rewrites them (H11). Give each public item a
  short comment, its used-by list, and an `# Errors` section on every function that
  returns a `Result`.
- **Refusal wording is the plan's,** word for word, so the two builds do not differ.

## How to check

After each task: the crate builds; `cargo clippy -p verity-numbers --all-targets -- -D
warnings` passes; `cargo fmt --check` passes; `cargo nextest run -p verity-numbers` runs.
At the end, in the worktree: `cargo xtask maps`, then `cargo xtask gate quick`, and read
its exit code. Then run `cargo xtask gate full` and note its time.

If the plan and the brief disagree, or a signature cannot be built as written, do not
choose in secret. Build the plan's reading and write the point down.

## What you must not do

Do not commit, merge or push. Leave your work uncommitted in the worktree. Do not edit the
guide, the standard, the brief, the plan or the task list. Do not add outside code.

## What to give back

Write `docs/plans/NUMBERS_TWIN_NOTES.md` in your worktree, and paste its text to the owner:

- the tasks done;
- anything in the plan or the brief you could not build as written, and what you did;
- the private modules you added, and why;
- the gates you ran, with their exit codes and times, quoted and not summarised;
- what you did not check.

You propose; the gate decides. Do not call the part done, correct or safe.
