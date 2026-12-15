# Hand-off: the review of the Record repairs

**For a ChatGPT reviewer in Codex, the strongest model available, at high effort. Written
2026-12-12 by a Claude session, on the owner's word ("Leave them for a second reviewer
first").**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in the
repository `verity-rebuild`. Step 3 is Record: what is saved, and how a save is opened. A
first slice of it was merged at `4776dfe` before its review. The owner then asked a Claude
session to review it, run the gates and repair what needed repairing. Four blinded
reviewers read the slice, a finding checker ran their failing cases, and the same session
that checked the findings wrote seven repairs.

The roster's rule A2 says nobody reviews what they wrote, and rule A3 says the reviewer
comes from the other model family. A Claude model wrote these repairs, so you are that
review. Your job is to break the repairs. One of them changes what a damaged file opens
to and rewrites what two existing tests expect; another changes the gate program. Those
two matter most.

You are not shown the author's reasoning, and you should not ask for it. Use a
conversation that has seen neither this review nor the building of Record.

## What you are given

The repairs, uncommitted, in the main checkout
`C:\Users\John\Desktop\Projects\verity-rebuild`, which is on `main` at `4776dfe`. Read
them there. **Change nothing in that checkout and run no gate in it:** it also holds the
owner's own uncommitted documents, which are not part of this review.

The repairs are the difference from `4776dfe` in these seventeen files and no others:

- `crates/record/src/`: `digest.rs`, `write.rs`, `wire.rs`, `inspect/recovery.rs`, `lib.rs`,
  `append_probe.rs`, `types.rs`, `append_io/tests.rs`
- `crates/record/tests/`: `cases.rs`, `cases/open_scan.rs`, `cases/review_cases.rs` (new),
  `deep_cases/mod.rs`
- `xtask/src/gate.rs`
- `docs/TECH_DEBT.md`, `docs/reviews/RECORD_REVIEW_4776dfe.md` (new), this file (new)
- `maps/FILES.md`

To see them: `git diff 4776dfe -- crates xtask maps docs/TECH_DEBT.md`, and the three new
files, which git does not track yet.

One more file was added afterwards and is not under review:
`docs/handoffs/RECORD_SLIMMING_PROPOSAL.md`, a proposal for later work, with its line in
`maps/FILES.md`. Copy it with the others so the maps agree, and do not review it.

To run anything, work in a worktree of your own (roster A8):

1. `git worktree add --detach <your worktree> 4776dfe`
2. Copy the seventeen files from the main checkout over it, and `git add` the three new ones
   (guide B8).
3. `cargo build -p xtask`, then `cargo xtask gate full` and `cargo xtask gate deep`. Deep
   compares with `main`, which is `4776dfe`, so it plants faults only in the repairs.

Read these first, as your rules:

- `docs/BUILD_GUIDE.md`: sections 8 (the record, R1 to R12), 19 (hygiene), 20 (tests) and 21
  (the gate). Labels say what is ruled.
- `docs/CODE_STANDARD.md`.
- `docs/briefs/RECORD_BRIEF.md`, as it stands in the main checkout: draft 4, not yet
  committed. Its statements Fil 1 to Fil 5, Opn 1 to Opn 8, Wri 3 to Wri 7 and the table of
  Dmg 5 are the ones these repairs touch. `docs/briefs/RECORD_RULING_SHEET.md`, section
  "Native alpha saves", says what the alpha covers.

Do not read `docs/reviews/RECORD_REVIEW_4776dfe.md` until your findings are written: it
holds the author's account of each repair. Read it afterwards and say where you differ. Do
not read the old Verity repositories or look for them.

## What is already known, so you need not find it again

- With the repairs, Full passed in 11 s and Deep in 45 s on a private clone. Deep planted 31
  faults in the repairs: 17 caught, 14 would not build, none missed. That is few faults for
  this much change, so do not lean on it.
- Record has 124 tests with every feature on; four are new, in `cases/review_cases.rs`.
- `docs/proofs/RECORD_FAULTS.md` is the first builder's fault record for the slice as
  merged. You may read it: it is evidence, not reasoning. It does not cover the repairs.
- The rest of Record is not under review here. Other confirmed findings wait for the
  owner's ruling and were deliberately left alone.

## What to look for

Order your effort as the list is ordered.

1. **`inspect/recovery.rs`: an unsound run that begins at place 0 no longer stops replay.**
   Find a file that now opens to a state it should not, or that reports more than is true.
   Try: a run from place 0 that swallows record 1, or records 1 and 2; garbage followed by
   another project's whole save; a second header later in the file; a newer layout or form
   at place 0 (Opn 4 is judged before soundness). For a file whose only fault is its
   header, say whether `verified_end`, `last_joined` and the coverage it reports are honest,
   and whether `append_title` still refuses to write to it.
2. **`tests/cases/open_scan.rs`: two tests now expect an opening where they expected
   `no_snapshot_readable`.** Decide from the brief alone which expectation is right for
   each row. If the old one was right, that is your most valuable finding.
3. **`write.rs`: a link that fails.** Find a way for `create_new` to answer `disk_refused`
   when the target does hold the save, or to remove a file that is not this attempt's own.
   Consider Windows and Unix, a target that appears between the link and the check, and a
   name the system rejects.
4. **`wire.rs`: `next_marker` now looks for the whole marker.** Find a file for which the
   scan reports a different run, misses a sound part, or reads past the captured extent.
   Try a marker lying across the end of a read, a tail shorter than eight bytes, and a run
   that ends exactly at the end of the file. Say whether the injected read faults of
   `faults.rs` still land where the fault cases expect.
5. **`digest.rs`: the message schedule worked sixteen words at a time.** Check the sixteen
   lines of `next_sixteen` against FIPS 180-4, and the fingerprint against the standard's
   published cases at every padding edge and for more than one block.
6. **`xtask/src/gate.rs`: Full and Deep run the tests a second time with every feature
   on.** Say whether this can hide a failure, pass for the wrong reason, or break the
   budgets, and whether it stays right when another crate gains a feature. The owner has
   not ruled on this change.
7. **Cases that cannot fail.** For each of the four new cases, and for the two changed
   helpers that name temporary folders, name a wrong build that would still pass.
8. **Breaks of the code standard** that the lints would not catch, in the changed lines
   only, and any comment in them that is not true.

## What to give back

A written reply the owner will paste to the lead. For each finding:

- the rule or brief statement it breaks, and whether that rule is ruled or only proposed;
- the file, the line and the function;
- **a failing case** (roster rule W3): the exact bytes or steps, what the code does, what
  it should do, and your working. A finding without one is marked "no case" and says what
  evidence is missing;
- how much harm it would do if it reached a saved document.

Order findings by harm. Then say what you tried that found nothing, by item of the list
above: a review that confirms nothing says what it tried. If you ran the gates, give the
times and the count of planted faults caught, missed and timed out. Write in plain words.

A finding checker will try to disprove each finding before it reaches the owner. Your
findings are advice: the owner rules, and nothing you recommend is ruled until he says so.
