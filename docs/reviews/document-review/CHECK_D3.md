# Finding check: D3 (empty-selection VaryFormat skips the value check)

Verdict: CONFIRMED.

Brief text relied on (requirements/DOCUMENT_BRIEF.md):
- 4.1 Gen 1: "A change is checked whole before anything is altered."
- 4.1 Gen 2: "*Nothing to do*, when every stored value would stay as it is ... The checks that refuse
  come first: a change that would do nothing but names a missing thing is refused."
- 4.14 "Which is named": "that the things named exist and are of the right kind; then the counter;
  then each value the caller gave, taken alone; then how the change fits the document".
- 4.14 "What a refusal carries": "Where the thing that failed is one the change would have made, it
  has no identity yet, and nothing is given." (supports FormatOutOfRange(None)).
Plan (candidate/docs/plans/DOCUMENT_PLAN.md:48): "An empty selection changes nothing." It does not
say the value check is skipped. DOCUMENT_FIELDS.md:15 fixes border width as nonnegative.
Candidate's own promise (crates/document/src/change.rs:47-48): NothingToDo is "A valid request
changes no stored value."

Code: crates/document/src/formats.rs:162-164 returns Ok(Vec::new()) on an empty selection;
valid_width runs only at formats.rs:166. apply turns empty writes into NothingToDo (change.rs:94-95).

Commands and results:
1. Reviewer's case, unchanged:
   cd scratchpad/review-repro/document && cargo test --offline --no-fail-fast
     --target-dir scratchpad/check-target/d3 --test reproduced d3 -- --nocapture --test-threads=1
   -> FAILED: left Ok(NothingToDo), right Err(FormatOutOfRange(None)). The SetFormat(3, -1)
      assertion before it passed (FormatOutOfRange(Some(3))).
2. Checker's cases, scratchpad/check-repro/d3/tests/d3_check.rs:
   cd scratchpad/check-repro/d3 && cargo test --offline --no-fail-fast
     --target-dir scratchpad/check-target/d3 --test d3_check -- --nocapture --test-threads=1
   -> 4 passed, 1 failed:
   - nonempty_selection_refuses_negative_width: ok, VaryFormat(3, [4], -1) -> Err(FormatOutOfRange(None))
   - empty_selection_with_negative_width_is_refused_somehow (asserts only is_err): FAILED, Ok(NothingToDo)
   - empty_selection_with_valid_width_is_nothing_to_do: ok
   - empty_selection_naming_missing_working_is_refused: ok, Err(NoSuchThing(99))
   - set_format_same_value_is_nothing_to_do: ok (same value NothingToDo, -1 refused)

Disproof attempts that failed: the plan's "changes nothing" sets the outcome, not the check order;
Gen 2's missing-thing clause is an instance of "the checks that refuse come first", and 4.14 puts
value checks before fit; the candidate itself runs the existence checks before the empty return,
so only the value check is skipped. format_out_of_range is the brief's name for Fmt 1 values, and
border width is a plan property, so the exact variant is the plan's choice; the looser is_err case
fails as well, so the finding does not depend on the variant.

Severity: agree, wrong result, low. File:line: the early return is formats.rs:162-164; the skipped
check is formats.rs:166.
