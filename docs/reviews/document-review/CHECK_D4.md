# Finding check: D4

Verdict: CONFIRMED.

Case: review-repro/document/tests/reproduced.rs, d4_second_style_without_basis_is_named_data_not_of_type.
A snapshot of the started project plus Own::Style row [3] ("Heading"), counter 3.
Observed from Document::open: findings [("data_not_of_type", [3])] only. Expected: basis_not_allowed [3].
Control (check-repro/d4/tests/control.rs): the same Heading formats put on [2] as the base style open
with no finding, so the [3] finding comes only from validation.rs:133 (style not at identity 2).

Brief relied on:
- 4.13, Brk 11: `basis_not_allowed` | "A style with no basis, or a base style with one" | names "The style".
- 4.13, Brk 12: `data_not_of_type` | "A value whose data is not of its type" | names "The value".
- 4.13 intro: "One check walks a stored state, every kind of thing in it, and hands back ... every
  broken state it finds"; "Each row below is one state with one fixed name (decision 35)".
- Fmt 2: "Every style but the base style has exactly one basis ... The base style has none".
- Decision 17: "Every style but one is based on exactly one other style".

Disproval attempts, all failed:
- Scope: task T2 lists Fmt 2 among its clauses; the field table gives kind 3 "2 basis Style id or
  Nothing"; the plan says the typed snapshot "represents all seven foundation row forms". The typed
  interface accepts Own::Style at any identity, and Own::Style (model.rs:146-147, "Complete base
  style, without a basis") has no basis field, so every second style reaching open() is exactly the
  Brk 11 state. The plan does not rule second styles out of the foundation.
- Plan sentence "The foundation reader must explicitly reject unsupported populated forms until their
  rules are implemented" (DOCUMENT_FIELDS.md) requires rejection but names no finding; it cannot
  override the brief's one fixed name for this state. A basis of Nothing is of its type per the field
  table, so data_not_of_type does not describe it. The candidate's own doc for DataNotOfType
  (validation.rs:39, "A row contains unsupported fields for its kind") departs from the brief's 4.15
  sentence.
- Decision 35(b) says every name but working_fault is "proposed"; the candidate uses the brief's
  proposed names everywhere else, so this does not excuse the mismatch, but it softens "published".
- No candidate or independent test covers a second style.

Corrections to the reviewer:
- File:line: validation.rs has 270 lines (digest matches SHA256SUMS). The second-style mapping is
  validation.rs:133-137; the catch-all refusal-to-DataNotOfType map is validation.rs:144-153. The
  cited 265-269 and 276-285 are wrong. Add model.rs:146-147 (Own::Style cannot carry a basis).
- Severity: wrong result (wrong finding name, and wrong place in the order, Brk 12 instead of Brk 11)
  stands. Note the names are proposed under decision 35(b), not yet published.

Commands:
1. cargo test --locked --offline --target-dir .../check-target/d4 --test reproduced d4 -- --nocapture --test-threads=1
   (in review-repro/document): FAILED as the finding says; findings: [("data_not_of_type", [3])].
2. cargo test --locked --offline --target-dir .../check-target/d4 --test control -- --nocapture --test-threads=1
   (in check-repro/d4): ok; as base: None.
