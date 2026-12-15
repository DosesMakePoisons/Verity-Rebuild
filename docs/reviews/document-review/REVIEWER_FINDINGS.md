# Blinded review of the Document foundation (decisions 1, 2, 8, 9a; parts of 38 and 39)

Reviewer: Claude (Opus), ordinary W3 review under roster rule A3. Packet:
`C:/Users/John/AppData/Local/Temp/claude/s/243095104908/scratchpad/document-review`.
I read CLAUDE_REVIEW.md, the brief's decisions 1, 2, 8, 9, 23, 35, 38 and 39 and sections 4.1 to
4.3, 4.11 and 4.13 to 4.15, the roster's A1 to A6 and W3, the code standard, the three plan files,
every file of `crates/document`, its tests and the independent cases. I did not look for the
builder's reasoning.

All reproducers use only the public interface. They live in
`C:/Users/John/AppData/Local/Temp/claude/s/243095104908/scratchpad/review-repro/document`.
Each test asserts what the brief asks, so a failing test is the finding. Run them from that folder
in Git Bash:

```
cargo test --offline --no-fail-fast --target-dir C:/Users/John/AppData/Local/Temp/claude/s/243095104908/scratchpad/review-target/repro --test reproduced --test storage --test questions --test exercised -- --nocapture --test-threads=1
cargo build --offline --target-dir C:/Users/John/AppData/Local/Temp/claude/s/243095104908/scratchpad/review-target/repro --example finding_part
```

In the rest of this file, `RUN reproduced dN` means the first command with `--test reproduced dN`
in place of the four `--test` options.

## Section 1. Reproduced failures

### D1. The findings for one stored state depend on the order of two rows that share an identity

- **Brief rule:** decision 39(c): one check hands back every broken state. 4.13 says to report
  distinct findings in table order and then by identity, so the report depends only on the stored
  state. The plan says to validate raw rows before indexing them, and to keep duplicates until
  validation.
- **Where:** `crates/document/src/validation.rs:205`. `index.insert` keeps the last row given for an
  identity. The edge checks then look targets up only in that index (`validation.rs:311` in
  `check_owner`, `validation.rs:390` in `check_format_link`).
- **Smallest case:** `tests/reproduced.rs`, `d1_duplicate_identity_findings_depend_on_row_order`.
  Make the project and add page [3] to docket [1]. Then add a second row numbered 3, an asset.
  Open the same set of rows twice: once with the page row first, once with the asset row first.
  Command: `RUN reproduced d1`.
- **Expected:** the same findings both times.
- **Observed:** page row first gives `identity_twice [3]`, `in_no_list [3]` and
  `points_to_wrong_kind [1, 3]`. Asset row first gives only `identity_twice [3]`.
- **Severity:** wrong result. Record cannot treat the diagnostic report for a rejected candidate as
  a fixed answer. The independent case `decision39_reopen_checks_facts_on_both_rows_with_a_duplicate_id`
  tries both orders, but only for two rows of the same kind, so it passes.

### D2. A docket row given twice reports a name clash with itself

- **Brief rule:** 4.13 Brk 7: `name_twice` is "two names that must differ and do not" and names
  both things. Each finding with the same name and tuple occurs once.
- **Where:** `validation.rs:212-219`. Docket names are grouped by name without removing repeated
  identities. The asset check removes them (`validation.rs:222`); the name check does not.
- **Smallest case:** `d2_repeated_docket_row_reports_a_name_clash_with_itself`. Take the new
  project's snapshot and push a copy of docket row [1]. Command: `RUN reproduced d2`.
- **Expected:** `identity_twice [1]` only, as the asset check already does for a repeated asset row.
- **Observed:** `identity_twice [1]` and `name_twice [1, 1]`.
- **Severity:** wrong result (an extra finding that names one thing as two).

### D3. A variation with an empty selection is "nothing to do" even with an invalid value

- **Brief rule:** Gen 1: a change is checked whole. Gen 2: the checks that refuse come first, and
  "nothing to do" applies only to a change that is otherwise valid. In this crate SetFormat,
  RenameDocket and MoveDocket all check their values before they decide there is nothing to do.
- **Where:** `crates/document/src/formats.rs:162-166`. The function returns early on
  `pages.is_empty()` before `valid_width` runs.
- **Smallest case:** `d3_empty_variation_skips_the_value_check`. MakeFormat [3] with width 2.
  `SetFormat(3, -1)` is refused as `format_out_of_range`, but `VaryFormat(3, [], -1)` is not.
  Command: `RUN reproduced d3`.
- **Expected:** `Err(FormatOutOfRange(None))`.
- **Observed:** `Ok(NothingToDo)`.
- **Severity:** wrong result (low; the change gets the wrong outcome).

### D4. A second style without a basis is named `data_not_of_type`, not `basis_not_allowed`

- **Brief rule:** 4.13 Brk 11: `basis_not_allowed` is "a style with no basis, or a base style with
  one", and it names the style. `data_not_of_type` is Brk 12, "a value whose data is not of its
  type". The field table gives kind 3 a basis slot (Style id or Nothing), so this stored state can
  occur.
- **Where:** `validation.rs:265-269`. Any style not at [2], and any non-empty list on a row whose
  kind has no list, becomes `DataNotOfType`. `validation.rs:276-285` also maps every refusal with no
  match to `DataNotOfType`.
- **Smallest case:** `d4_second_style_without_basis_is_named_data_not_of_type`. Add an
  `Own::Style` row [3] and set the counter to 3. Command: `RUN reproduced d4`.
- **Expected:** `basis_not_allowed [3]`.
- **Observed:** `data_not_of_type [3]` only.
- **Severity:** wrong result (wrong published name). The broader pattern is that this crate uses
  the values' name `data_not_of_type` for any "unsupported populated form". If the owner wants a
  catch-all name for forms the foundation does not yet support, that needs a ruling, and Q3 is
  related.

### D5. Keeping the earlier document costs a second copy of every untouched page in the docket's run

- **Brief rule:** Gen 13: a caller may keep the document from before a change beside the changed
  one, "and the cost of keeping it may not grow with what the change left alone". The brief expects
  lists of 1,000,000 items. Plan T4 asks to "measure storage shared for unaffected rows".
- **Where:** `model.rs:175-182` stores a list as a plain `Vec<Identity>` inside the row. `rows.rs`
  shares whole rows through `Arc<Row>`. Any write to a docket row therefore copies its whole page
  run, even a rename, which writes only own values (`change.rs:261-273`, applied by
  `replay.rs:104-111`, which clones the row).
- **Smallest case:** `tests/storage.rs`, `d5_rename_keeps_a_second_copy_of_the_whole_page_run`. It
  counts live heap bytes with a global allocator. It opens a docket of N empty pages, renames the
  docket, and measures the bytes held only by the renamed revision while the earlier one is kept.
  Command: the first command with `--test storage` only.
- **Expected:** roughly the same cost for N = 1,000 and N = 100,000.
- **Observed:** 14,639 bytes at 1,000 pages and 811,807 bytes at 100,000 pages, about 8 bytes for
  each untouched page.
- **Severity:** wrong result against Gen 13 (storage). The candidate has no Gen 13 measurement of
  its own. The independent case `gen13_retained_versions_share_unaffected_rows` renames a docket of
  96 pages but counts only shared row pointers, so it passes while this holds. Whether list items
  count as "what the change left alone" may need the planner's or the owner's word. Read with the
  1,000,000-item paragraph, I take it that they do.

### D6. A finding does not carry its part

- **Brief rule:** decision 35(a): the four things, part, name, what is in the way and sentence,
  "go with a broken state and a refused answer too". 4.13 says a finding carries the part, its name,
  the things and the sentence.
- **Where:** `validation.rs:176-182` (`Finding` has `kind` and `things`) and `validation.rs:328-378`
  (`Broken` has `name()` and `sentence()`, but no `part()`). `Refusal` has `part()`
  (`refusal.rs:178-181`).
- **Smallest case:** `examples/finding_part.rs` asks a finding for its part. Command: the second
  command above.
- **Expected:** it compiles and gives `"document"`.
- **Observed:** `error[E0599]: no method named 'part' found for enum 'verity_document::Broken'`.
- **Severity:** wrong result (missing field in a published shape). The plan's own contract leaves
  the part out ("fixed name, offending identities and message"), so the plan and the brief disagree.

### D7. `does_not_fit` names no thing

- **Brief rule:** 4.14, "What a refusal carries": what is in the way is one thing, named by its
  identity. Only `limit_passed` (it gives a limit) and `identities_used_up`, `working_fault` and a
  Numbers refusal (they give nothing) are exempt. `does_not_fit` is not exempt, and decision 39(d)
  asks replay to "stop at that write", which Record can locate only from the thing it names.
- **Where:** `refusal.rs:154` (unit variant) and `refusal.rs:216-219` (`thing()` gives `None`).
  It is raised at `replay.rs:75, 89, 98, 105, 107, 123, 127` and `formats.rs:168`.
- **Smallest case:** `d7_does_not_fit_names_no_thing`. Replay
  `List(1, 1, 0, [9], [])` on a new project. Command: `RUN reproduced d7`.
- **Expected:** `does_not_fit` with thing [1].
- **Observed:** `does_not_fit` with thing `None`.
- **Severity:** wrong result (refusal contents).

## Section 2. Code-standard findings (by reading)

### S1. The published write shapes are positional, with same-typed earlier and new values side by side

- **Rule:** standard section 5: "Two parameters of the same plain type are a swap waiting to happen"
  and "More than four parameters become one struct with named fields". Section 9: published save
  shapes need a compatibility ruling to change later.
- **Where:** `replay.rs:24` (`Own(Identity, Own, Own)`) and `replay.rs:26`
  (`List(Identity, u8, usize, Vec<Identity>, Vec<Identity>)`, five positional fields).
  `replay.rs:71-74` matches on them as `a`/`b`, swapped for direction.
- **Severity:** standard. This is worth settling before Record publishes E1 from it.

### S2. Single-letter names outside a three-line loop

- **Rule:** standard section 3.
- **Where:** `model.rs:234` (`p`), `model.rs:267` (`f`), `model.rs:292-294` (`a`, `b`),
  `replay.rs:71-74` (`n`, `p`, `a`, `b`), `validation.rs:231` (`r`), and closure parameters
  `e`, `c`, `x` in `model.rs` and `formats.rs`.
- **Severity:** standard (minor).

### S3. Item comments on public functions lack the used-by list, and some lack failure behaviour

- **Rule:** standard section 8: an item comment states its effects, what it returns, how it can
  fail and its used-by list.
- **Where:** `document.rs:17-21, 54-55, 64-68, 87-100`; `change.rs:165-169`;
  `formats.rs:8-20`; `refusal.rs:178-231`; `validation.rs:329-351`.
- **Severity:** standard (minor).

## Section 3. Questions that need evidence or a ruling

### Q1. A change refused as `does_not_fit`

- **Brief rule:** 4.14: "`does_not_fit` is the refusal of a write and not of a change", and it has
  no place in the order of naming.
- **Where:** `formats.rs:167-169`. VaryFormat over a page that does not use the named working
  format is refused as `DoesNotFit`, which the plan chose.
- **Evidence:** `tests/questions.rs` `q1_change_refused_as_does_not_fit` gives
  `Err(DoesNotFit)`.
- **Question:** which published name should a change use here? None of the 36 names fits exactly.
  Using `does_not_fit` also makes a script unable to tell a stale journal write from an author's
  wrong selection.

### Q2. Replay checks more than fit, and the result depends on how writes are grouped

- **Brief rule:** Gen 5: a write fits when what it says was there is there, and "Nothing else is
  checked when a write is put in". Decision 39(d): if every write fits but the final state fails,
  return the findings. Gen 11 gives the job of refusing an identity reused for another thing to
  Record.
- **Where:** `model.rs:289-297` (`can_replace`), `replay.rs:84-89` (a made row is compared with the
  basis document's row of that identity) and `replay.rs:104-108`.
- **Evidence:** `q2_fitting_write_refused_but_same_rebinding_in_two_groups_accepted`. An own write
  that changes asset [3]'s fingerprint, with a matching earlier value, is refused
  `does_not_fit`. Removing [3] and making it again with the new fingerprint in one group is also
  refused. The same two writes in two separate groups are accepted and give a valid document with
  [3] rebound.
- **Question:** is "a change to its asset binding under the same identity is invalid" (plan field
  table) a fit rule of Document, a broken state, or Record's journal check under Gen 11? As built,
  it is partial and contradicts Gen 5's wording.

### Q3. Fixed empty fields live outside the checked stored state

- **Where:** `model.rs:139-182`. A row cannot hold an anchor, a description, extension data, a
  docket's reading order, a page's parent, hidden list or objects, or a style's basis. The plan
  leaves it to the Record adapter to reject those fields when they are populated.
- **Question:** decision 39(c) says one check walks a stored state and names every broken state.
  With this split, states such as a bad anchor name or `label_twice` on extension data are not
  named by Document's check, and the field table's "Preserve every byte" of extensions cannot be
  shown on Document's side. Does the ruled scope accept that, and which name does the adapter
  publish for a populated field it refuses?

### Q4. Which thing `place_out_of_range` names

- **Where:** `change.rs:281` names the owner (the project, or the docket) for an insertion.
  `change.rs:315` names the moved thing for a move.
- **Evidence:** `tests/exercised.rs` `gen8_moves_name_the_final_place` passes with these values.
- **Question:** 4.14 says "the thing the change asked for that failed the check". Both readings
  are defensible, but this is a published field, so one reading should be ruled.

### Q5. No change sets the project's three facts

- **Brief rule:** Str 1, cited by T2: "Afterwards each of the three facts is set by a change of its
  own, which is a write of entry 0's own values."
- **Where:** `change.rs:124-153` has no such variant.
- **Question:** is this deferred on purpose? The plan's change table does not mention it.

## Section 4. Checks run and their results

| Check | Result |
|---|---|
| `cargo test --locked --offline -p verity-document` in `candidate`, target dir under `review-target/t1` | 25 passed, 0 failed |
| `python -B independent/run.py candidate` | 24 passed, 0 failed |
| `python -B reopen/check_peer_docket_file.py candidate` | passed: 1917-byte sealed checkpoint, reopened dockets [4,3] and pages [6,8,7,5], 186-byte hidden original identical, duplicate-asset and corrupt-original cases as printed |
| `cargo clippy --locked --offline -p verity-document --all-targets` (workspace lints) | clean |
| `cargo fmt --check -p verity-document` | clean |
| Reviewer reproducers: `reproduced` (D1 to D4, D7) | 5 failed, as findings |
| `storage` (D5) | 1 failed, as a finding |
| `questions` (Q1, Q2) | 2 failed, as evidence |
| `exercised` | 6 passed |
| `examples/finding_part.rs` (D6) | compile error E0599, as a finding |
| `sha256sum -c SHA256SUMS.txt`, rerun at the end | 126 of 126 OK |

## Section 5. Exercised with no finding

- **Round trips for every change kind** (`exercised.rs`, `every_change_round_trips_both_ways`):
  AddDocket, RenameDocket, MoveDocket, AddPage, MovePage, AddAsset, ImportFormat, MakeFormat,
  LinkFormat (link, relink and detach), SetFormat, VaryFormat, HideOriginal, DeletePage and
  DeleteDocket. For each, I checked four things:
  - writes put in forwards from the start equal the result;
  - snapshot and open give an equal document;
  - writes put in backwards on the reopened document restore every row, and the counter stays
    raised;
  - forwards again gives the result.
- **Gen 8 moves.** The place is counted with the thing taken out (A to 1 gives B, A, C; A to 2
  gives B, C, A; A to 0 is nothing to do). An insertion place runs to n and a move place to n - 1.
- **Gen 9 order.** A missing holder at a bad place is `no_such_thing`. Missing is named before
  wrong kind, and the lowest identity first, across a selection. A full counter outranks a bad
  name, a taken name, a duplicate fingerprint and a negative width. Then limit, then
  `name_not_allowed`, then `place_out_of_range`, then `name_taken`. A duplicate fingerprint names
  the asset held.
- **Obj 6 white space.** The edge and anywhere sets match the 25 listed characters; I tried
  U+0085, U+200B and U+180E.
- **Decision 39(d) with pages.** A move written as two list writes is accepted. Its first half
  alone gives exactly `in_no_list [3]`. A stale write after a fitting one gives `does_not_fit`
  and leaves the document unchanged.
- **Gen 11 and decision 2.** Make, undo by writes, reopen, make again: the undone identity is not
  handed out again.
- **Open.** Rows given in reverse order reopen to the same sorted snapshot. A counter below a live
  identity names that identity.
- **By reading:**
  - the base style is created with all thirteen formats and range checks;
  - deleting the starting docket keeps [1] spent;
  - import allocates the original before the working copy, and a two-identity import is refused
    when one identity is left;
  - Gen 4 write order: survivors in ascending identity, then removed, then made;
  - VaryFormat reports its read of the working definition;
  - a hidden original keeps its asset binding;
  - finding order follows the 4.13 table and then the identities;
  - no `HashMap` or `HashSet`, no `unsafe`, no `unwrap` in `src`.

## Section 6. Limits of this review

- **Scope.** I reviewed only `crates/document` and its plan against the scoped decisions. I did
  not review `crates/numbers` or `xtask`, and I did not judge the reopen trial's Record prototype
  beyond running it.
- **Not run.** The Full or Deep gate, `cargo-nextest`, `cargo-mutants`, `cargo-deny`,
  `cargo-machete` and `typos`. The order did not ask for them, so I claim nothing about them.
- **Prescribed command wrote into `candidate/`.** `reopen/check_peer_docket_file.py:188-190` runs
  `cargo build` in the candidate with no `--target-dir`, so it created `candidate/target/`. I left
  the directory in place. No digested file changed: the final `sha256sum -c` gives 126 of 126 OK.
- **D5 measurement.** It measures heap bytes in a debug build with one allocator. It shows growth
  with the run's length, not an exact cost.
- **Finding checker.** Under W3, the finding checker has not yet tried to disprove these findings.
