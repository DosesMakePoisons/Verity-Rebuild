# Hand-off: blinded review of commit af98824

**For a ChatGPT reviewer. Written 2026-12-03 by the lead, on the owner's word.**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. Its first commit, `af98824`, sets up step 0: the gate
program and the rules it enforces. No part of Verity exists yet. The commit was made on the
owner's word without the blinded review that the build guide's rule B10 asks for. You are
that review. The roster's rule A3 says the reviewer comes from the other model family from
the builder. Claude built this, so a ChatGPT model reviews it.

You are not shown the builder's reasoning, and you should not ask for it.

## What you are given

The attached zip, `verity-rebuild-af98824.zip`, is the whole repository at that commit.

Read these first, as your rules:

- `docs/BUILD_GUIDE.md`: sections 10 (step 0), 19 (hygiene), 20 (tests), 21 (build and
  gate) and 22 (maps). Labels say what is ruled. A rule marked **(proposed)** is still worth
  checking against, but say so when a finding rests on one.
- `docs/CODE_STANDARD.md`: how code is written. It is a draft.
- `docs/AGENT_ROSTER.md`: section 7, on the guards.

Then review:

- `xtask/`: the gate program and its one test program.
- `.claude/settings.json` and `.claude/agents/`: the guards and the role files.
- `Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `rust-toolchain.toml`, `.cargo/config.toml`,
  `.editorconfig`, `.gitattributes`, `gate-budget.txt`.
- `docs/proofs/XTASK_FAULTS.md`: the faults planted to prove the tests.

## What to look for

Try to break it. In particular:

1. Can a change pass the gate while breaking a rule the gate claims to check?
2. Can a guard be got round, or does it block something it should allow?
3. Does the code break the code standard where no tool caught it?
4. Is there a test that cannot fail, or a planted fault in `XTASK_FAULTS.md` that the tests
   would not actually catch?
5. Does anything in the commit go further than step 0 asks, or leave out something step 0
   needs?

## What to send back

One plain-text reply, which the owner will paste back to the lead. For each finding:

- **Rule:** the rule it breaks, by its short name (such as `B7` or `H8`), or "code standard
  section N".
- **Where:** file and line.
- **What is wrong,** in one or two sentences.
- **A failing case:** the exact input, command or change that shows it, and what happens
  against what should happen (roster rule W3). A finding with no failing case is marked
  "unproven".
- **Size:** blocks step 0, should be fixed, or minor.

End with what you tried that found nothing, so a clean result says what it covered. If you
could not run something, say so and do not report what it would have shown (roster rule A4).

You change nothing in the repository. Every finding will be checked by a separate agent
that tries to disprove it before it reaches the owner.
