# Record alpha at `4776dfe`: review, gates and repairs

**Written 2026-12-12 by a Claude session, on the owner's word ("review it, run the open gates
and fix anything that needs fixing, and sharpen it up").** The Record alpha was merged at
`4776dfe` with its review outstanding. This file is that review, the gate runs, what was
repaired and what waits for the owner.

## How it was done

- **Four reviewers, each blinded and each on one thing** (roster W3): correctness, save safety,
  the code standard, and the guide's rules with the tests. Each was a fresh Claude session
  that read the guide, the standard, draft 4 of the brief with its alpha ruling, and the code.
  None read the fault proof, the commit message, the lessons or any old code. None ran or
  changed anything.
- **A finding checker** then ran the failing cases. That was the session writing this file.
  It is not blind: it had read the builder's fault proof and commit message, and earlier, at
  the owner's request, parts of the old repository. It wrote the repairs below, so by roster
  rule A2 the repairs still want a reviewer of their own.
- **Gates** were run on private clones, never in the owner's checkout.

## The gates at `4776dfe`

| Gate | Result |
|---|---|
| Quick | Passed in 2 s |
| Full | Passed in 9 s |
| Deep | Every check passed. 776 faults planted: 436 caught, 340 would not build, none missed, none timed out. **Failed on time alone: 721 s against a budget of 180 s** |

Where Deep's time goes: 4.4 s to rebuild after each fault and 2.4 s to test it. One eighth of
the faults (97) was timed under four settings:

| Jobs | Debug information | Time |
|---:|---|---:|
| 6 | Yes (as now) | 129 s |
| 6 | No | 144 s |
| 12 | No | 140 s |
| 20 | No | 103 s |

No setting comes near the fourfold gain the budget needs. So this is a ruling, not a repair
(B3): either a larger Deep budget for the first merge of a whole part, or a part merged in
slices of at most about 190 planted faults each. A fifth run failed before it began, which
is finding S9 below.

## Confirmed and repaired

Each was shown by a failing case before the repair and is held by a case after it.

| # | Rule | What was wrong | Repair | Case |
|---|---|---|---|---|
| C1a | R9, Opn 5 | One wrong bit anywhere in the header gave `no_snapshot_readable`: the file would not open at all, though a file with no header opens. An existing test asserted this as right. | A run that begins at place 0 is reported and no longer stops the records that join. Two rows of `late_project_…` and the test `rescanning_foreign_version_…` now expect the opening. | `review_cases::one_wrong_bit_anywhere_in_the_header_…`, all 1,056 bits |
| C5 | Opn 2 | The scan of an unsound run read 8,192 bytes for every byte equal to the marker's first. 256 KiB of such bytes took 1.24 s, against 2 ms for zeros. | `wire::next_marker` looks for the whole marker. | `a_megabyte_of_marker_first_bytes_…`; `a_sound_part_is_found_where_its_marker_lies_across_two_reads` |
| S1 | Wri 4, Wri 6 | A first save whose link failed left its whole temporary file and answered `write_outcome_unknown`. On a disk with no hard links every first save would do so. | The temporary file is removed and the answer is `disk_refused`, unless the target is there all the same. | `a_first_save_whose_link_fails_leaves_nothing_and_is_disk_refused` |
| S9 | X5 | Two test helpers named their temporary folder by process number alone. A leftover from a killed run failed a later run: it happened during this review, at `deep_cases/mod.rs:52`. | Both helpers pass over a name that is taken. | The whole suite |
| S5 | B2, X6 | Nineteen cases, every crash and rollback case among them, are built only with the feature `io-fault-tests`. Full ran without it, so Full never ran them. | The gate runs the tests a second time with every feature on. **This changes the gate program and wants the owner's word.** | `cargo xtask gate full` prints the step |
| D1 | P5 | Record's SHA-256 ran at 143 MB/s. | The message schedule is worked sixteen words at a time, with no index. About 340 MB/s, the same answers. `docs/TECH_DEBT.md` has the rest. | Every seal in the suite |
| K1 | H11, standard 2 | Two wrong used-by lists; one `allow` with no reason; `lib.rs` did not say the crate appends or replays; the written form was described nowhere in the code. | Corrected; `wire.rs` now opens with the written form (Fil 1, Sea 1). | None: comments |

Not repaired on a disk with no hard links: the first save is now refused cleanly, but it still
cannot succeed there. Wri 3 allows "a move that does not replace", which the language's own
library does not offer without unsafe or outside code. That is a ruling under H6 or H14.

## Confirmed, and waiting for the owner

These are true of the code and were left alone, because each changes what a damaged file
opens to or what a refusal is called, and existing tests and frozen cases pin the present
behaviour. The first four are the substance of the two "disputed expectations".

| # | Rule | What the case showed |
|---|---|---|
| C1b | Opn 5, Opn 6 | A damaged asset part between record 2 and a record 3 that joins: the state stays at 2. With the asset sound it reaches 3. Opn 6 does not list an unsound run among the stops. |
| C2 | Opn 5 | Record 3 written twice, then a record 4 that joins: the state stays at 3. Opn 5 leaves an out-of-turn record out "as if its bytes were no record". |
| C3 | Fil 4, Rec 4 | A sound, sealed record whose write does not suit the thing's kind: the first-file and title readers call it a joined record 3; the changes reader calls its 406 bytes an `unsound_run`. The brief makes this `does_not_fit`. |
| C7 | Opn 6, Gen 3 | One record with two faults: the title reader says `not_by_the_rules`, the changes reader `does_not_fit`. |
| C6 | Dmg 5, Opn 3 | A file cut inside record 1 gives `no_snapshot_readable`; Dmg 5 says `not_a_save`. |
| C8 | Rec 4 | A write to a thing that never existed gives no finding, only "unsupported". A test pins it. |
| S3 | Wri 3 | On Windows nothing is flushed after the target is given its name. |
| S4 | Wri 4, Opn 8 | `leftover_beside` is said on one path only, and no opening mentions a leftover. |
| G3 | R10 | `record_too_large` and `state_too_large` can be swapped in the source and no case fails. |
| G4 | Wri 3 | Nothing checks that the temporary name is gone after a save that succeeds. |
| G5 | X9 | Actor kinds 2 to 5, a create with no time and justified text are proved by round trip only. The twin check of the alpha ruling has no case. |
| K2 | H7 | Refusal names are strings in a `match` on text with a catch-all, not one error type as Numbers and Document have. A misspelt name goes out as `working_fault`. |
| K3 | H12 | Test probes are fields of the working path. `journal_full` can fire only when a probe is set. |
| K4 | Standard 8 | 15 of 195 functions carry a comment, against 120 of 122 in Numbers. |

## Not run, so unresolved

- **C4.** Reading a record builds about 32 bytes of memory for each byte of a list of
  "nothing" items, with no cap below the file's size. Reasoned from `wire.rs`; not measured.
- **S2.** On Unix an append can be answered `Accepted` after the path was renamed away. It
  needs a Unix machine.
- **C9, C10, C11, S6, S7, S8** and the reviewers' remaining points on names, numbers and
  tests. Their reports are kept with the owner.

## What the reviewers found sound

No path in the alpha that corrupts or loses bytes already saved on Windows. No panic path, no
unsafe code, no outside code, no file over 400 lines. The SHA-256, the reading of items, the
ranges of Sea 9, the joining of records, the identity ceiling and the all-or-nothing append
were each traced and held.

## For the owner to rule

1. Deep's budget for the first merge of a part, or merging in slices.
2. Whether Full runs the tests twice (S5).
3. Whether an unsound run or an out-of-turn record stops the replay of later records that
   join (C1b, C2), and which reader is right where they differ (C3, C7).
4. The move that does not replace, for disks with no hard links.
5. Whether a second reviewer reads the repairs above before they are committed (A2).
