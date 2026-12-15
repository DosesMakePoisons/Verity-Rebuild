# Document foundation: the review's findings, checked

**Ordinary W3 review (roster A3: ChatGPT built the foundation, Claude reviewed it), run on
2026-12-11 from the blinded packet `DOCUMENT_CLAUDE_REVIEW.zip` (all 126 digests verified before
and after). Reviewer: a fresh Opus 5.5 session at high effort, since Fable is out until
2026-12-12 1:00 EST. Then each finding went to its own finding checker (Opus 5.5), which tried
to disprove it. Written by the lead from their replies. Nothing has been fixed yet.**

The reviewer's own file and each checker's file are in `document-review/`. The reproducers are
outside the repository, in the session's scratch folder, and may be cleared.

The foundation passes everything it was given: its own 25 tests, the 24 independent cases, the
two-process reopen trial, clippy and fmt. The reviewer added six round-trip and ordering tests
of its own, and they pass too. The findings are about what the brief asks beyond those checks.

**The reviewer's line numbers were wrong throughout** (it cited lines past the end of
`validation.rs` and `refusal.rs`). The checkers checked every file against the packet's digests
and pinned the real lines. The lines below are theirs.

| # | What | Verdict | Size | Who fixes |
|---|---|---|---|---|
| D1 | With two rows sharing an identity, which findings come back depends on which row is first | Confirmed, narrower | Wrong result in the report; the open is refused either way | Builder |
| D2 | A docket row given twice also reports `name_twice [1, 1]` | **Disproved** | The brief calls the two rows two things, so the clash is real | (question below) |
| D3 | `VaryFormat(f, [], -1)` gives nothing to do instead of a refusal | Confirmed | Wrong result, low | Builder |
| D4 | A second style with no basis is named `data_not_of_type`, not `basis_not_allowed` | Confirmed | Wrong name and wrong place in the order | Builder |
| D5 | Keeping the earlier document after a rename costs 8 bytes per untouched page; AddPage about 16 | Confirmed, wider | Fails Gen 13 | Builder |
| D6 | A finding does not carry its part | Confirmed | Missing field in a published shape; the plan left it out too | Planner, then builder |
| D7 | `does_not_fit` names no thing | Confirmed | Missing field; independent cases expect the bare form | Builder and case writer |
| S1 | `Write::Own` and `Write::List` are positional, with earlier and new values of one type side by side | Confirmed, narrower | Standard, minor; settle before Record publishes E1 | Builder |
| S2 | Single-letter names | Confirmed; one citation wrong, more found | Standard, minor | Builder |
| S3 | Public item comments lack used-by lists | Confirmed; "lacks failure behaviour" disproved | Standard, minor (guide H11) | Builder |

Disproved: 1 of 10 (D2), plus the failure-behaviour half of S3.

## What each checker found beyond the review

- **D1.** Both row orders are in identity order, so both are well-formed stored states under
  39(a); one of the two outputs must be wrong. The second path (`check_format_link`) fails the
  same way. Lines: `validation.rs:73` (last row wins), `:179`, `:258`; the same index feeds
  `:93`, `:98`, `:106`. `identity_twice` comes back in every order, so no broken state is
  accepted; only the list of findings varies.
- **D2.** 4.13 Brk 1 calls two rows with one identity "two things", and Brk 7 asks for one
  finding naming both. The asset check removes repeats because its rule says "distinct"; the
  name rule does not. Real lines `validation.rs:80-91`. This leaves the question below.
- **D3.** The existence checks do run before the early return; only the value check is skipped.
  Lines `formats.rs:162-164` (return) before `:166` (width check).
- **D4.** `Own::Style` has no basis field (`model.rs:146-147`), so every second style that
  reaches `open()` is in exactly this state. A control with the same formats at [2] opens clean.
  Lines `validation.rs:133-137`, `:144-153` (every unmatched refusal also becomes
  `data_not_of_type`). Softened only by decision 35(b): the names other than `working_fault`
  are still proposed.
- **D5.** Measured from 0 to 1,000,000 pages, three times, debug and release, to the byte:
  rename costs 8,012,124 bytes at 1,000,000 pages; a control renaming an empty docket stays at
  1.5 to 7.4 KB, so whole rows are shared and the growth is the cloned list. AddPage, not
  reported by the reviewer, costs about 16 bytes per untouched page (clone, then grow). Lines
  `replay.rs:105`, `:115-131`, `model.rs:181`; the rename is `change.rs:150-162`. The independent
  Gen 13 case passes because it counts only shared row pointers.
- **D6.** No public route reaches the part from a finding: no field, method, `Display`, wrapper
  or `ReplayError` method. Lines `validation.rs:43-51`, `:196-246`; `Refusal::part` at
  `refusal.rs:61-64`. The plan (`DOCUMENT_PLAN.md:34`) leaves the part out, against 4.13.
- **D7.** 4.14's list of names that give no thing is closed and `does_not_fit` is not on it.
  The reviewer's 39(d) reason went too far: several writes in one group can name one thing, so
  the thing alone does not find the write. Today three groups that misfit at different writes
  give identical refusals. Lines `refusal.rs:37`, `:99-102`; also `replay.rs:125`, which the
  reviewer missed. The independent cases at `independent/replay.rs:66`, `:88` and
  `independent/formats.rs:98` expect the bare form and will change with the fix.
- **S1.** A tuple variant is a five-argument constructor that clippy's argument limit does not
  catch. A swapped write fails safe (replay refuses it). Section 9 does not bind yet: the field
  table says Record owns E1. The shape came from the plan (`DOCUMENT_PLAN.md:36`).
- **S2.** `validation.rs:231` has no `r`; the real ones are at `:99`, `:103`, `:108`. Uncited:
  `change.rs:141`, `:166`, `document.rs:45`.
- **S3.** Used-by lists missing at `document.rs:17-21, 54-55, 64-68, 87-100`, `formats.rs:8-20`,
  `change.rs:54-58`, `refusal.rs:61-114`, `validation.rs:197-219`, `replay.rs:39-43`. Every
  function that can fail has an `# Errors` section. No tool checks used-by lists yet
  (`xtask/src/maps.rs:5-6`).

## Questions for the owner

From the reviewer, not put to a checker (they need a ruling, not a disproof):

- **Q1.** VaryFormat over a page that does not use the named format is refused as
  `does_not_fit`, but 4.14 says that name is for writes, not changes. Which name?
- **Q2.** Replay refuses a fitting own write that changes an asset's fingerprint, but accepts
  the same rebinding split over two groups. Is "an asset keeps its binding" a fit rule, a broken
  state, or Record's journal check (Gen 11)?
- **Q3.** Anchors, descriptions, extension data and the other fixed-empty fields cannot be held
  in a row, so populated ones are left for the Record adapter to refuse. Does the ruled scope
  accept that, and under which name?
- **Q4.** `place_out_of_range` names the holder for an insertion but the moved thing for a
  move. Which?
- **Q5.** No change sets the project's three facts (Str 1). Deferred on purpose?

From the checkers:

- **From D2 and D1.** Does a repeated identity count as one thing or two for the other checks?
  The build treats it as two for names and as one (last row wins) for edges.
- **From D7.** Which identity should a misfitting write name? The checker proposes the write's
  own thing: the thing whose list or own values it changes, or the thing it makes or removes.
- **From D5.** May a change that does write a list (AddPage) cost the length of the whole list?
  Gen 13's 1,000,000-item paragraph suggests not.

## Limits

No gate was run on the packet (Quick, Full, Deep), nor nextest, cargo-mutants, cargo-deny,
cargo-machete or typos. `crates/numbers`, `xtask` and the reopen trial's Record prototype were
not reviewed. The prescribed reopen command builds without `--target-dir`, so it wrote
`candidate/target/` inside the packet; no digested file changed.
