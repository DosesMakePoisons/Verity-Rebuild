# Finding check: D2 (a docket row given twice reports a name clash with itself)

Verdict: DISPROVED as a wrong result. The behaviour is real and reproduced, but the brief does not
require the reviewer's expected output, and its own wording supports the candidate's output.

## Observed (run, reproduced)
cd .../scratchpad/review-repro/document
cargo test --offline --target-dir .../scratchpad/check-target/d2 --test reproduced d2 -- --nocapture --test-threads=1
-> findings: [("identity_twice", [1]), ("name_twice", [1, 1])]; test FAILED at tests/reproduced.rs:47
   (it asserts identity_twice [1] only). Cargo.lock hash unchanged before and after.
validation.rs sha256 matches the packet's SHA256SUMS.txt (cfd7e0b2...).

## Brief text relied on (requirements/DOCUMENT_BRIEF.md)
- 4.13 Brk 1: `identity_twice` = "Two things with one identity". The brief itself calls two rows
  sharing an identity two things.
- Str 2: "A docket has a name, unique among dockets".
- 4.13 Brk 7: `name_twice` = "Two names that must differ and do not"; a finding names "Both things".
- 4.13 Brk 7: `bytes_already_held` = "Two distinct asset identities have the same fingerprint";
  4.15 "If two distinct asset rows claim the same fingerprint ... Report each distinct pair".
- 4.13 lead: "Each finding with the same name and tuple occurs once."
- Decision 39(c): the check hands back "every broken state in it".

## Reasoning
With docket row [1] given twice, the brief's own vocabulary (Brk 1) says there are two things with
identity 1; both are dockets and both are named "Main", so Str 2's uniqueness is broken and Brk 7
asks for one finding naming both things. The only way to name them is by identity: [1, 1]. It is
reported once, so the "occurs once" rule is met. The reviewer's analogy to the asset check does not
hold: the asset row carries the word "distinct" (identities, rows, pairs), which is exactly why the
candidate dedups there; the name row has no such word. Nothing in the brief or the plans says that
`identity_twice` suppresses other findings drawn from the rows that share an identity, and the plan
(DOCUMENT_PLAN.md:34) keeps duplicate rows until validation. The reproducer's expectation is the
reviewer's preference, not a brief requirement.

## Residual for the owner (not a defect under the current text)
Whether a repeated identity should count as one thing or two for the other checks is not ruled.
The candidate is not consistent on it: names treat the duplicate as two things, while the edge
checks use a last-wins index and treat it as one (that is D1). If the owner wants identity_twice to
stand alone, that is a new ruling, and it bears on D1 too.

## Corrections to the reviewer
- Severity: not a wrong result against the brief; at most a question for Section 3.
- file:line: validation.rs:212-219 and :222 lie inside `Broken::name`/`Broken::sentence`. The code
  meant is validation.rs:80-82 (docket names grouped by name, row.id pushed), 84-87 (name check, no
  dedup) and 88-91 (asset check, `ids.dedup()` at line 90).
