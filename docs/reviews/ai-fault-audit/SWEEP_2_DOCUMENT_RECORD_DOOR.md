# SWEEP_2_DOCUMENT_RECORD_DOOR: Stage 1 broad sweep, slice 2: document, record, door

**Index written by the lead. Everything below the index is the part reports, joined unchanged.**

Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available to this session. By the owner's decision of 2026-12-18 every part below was run by an Opus worker at medium effort as a substitute. Each worker reported itself as Opus 5.5 (`claude-opus-5-5`). These are not Sonnet results.

Each part was one fresh worker (agent type `general-purpose`, model `opus`, effort `medium`) that saw only its brief and its own files. The parts ran side by side and none saw another's report. The findings below are as filed; the verdicts on the Medium findings are in `VERIFIED_FINDINGS.md`. Low findings were not checked.

| Part | Read in full | High | Medium | Low |
|---|---|---|---|---|
| `SWEEP_2A` | all of `crates/document` | 0 | 3 | 17 |
| `SWEEP_2B` | `crates/record/src` | 0 | 2 | 15 |
| `SWEEP_2C` | `crates/record/tests` | 0 | 0 | 10 |
| `SWEEP_2D` | all of `crates/door` | 0 | 2 | 17 |
| **Slice total** | | 0 | 7 | 59 |

---

<!-- part SWEEP_2A begins, unchanged -->

# SWEEP_2A: Stage 1 broad sweep, slice 2 part 2A (crates/document)

## Run record

| Field | Value |
|---|---|
| Stage | 1, broad sweep (clarity-reader posture): A1–A6, D17–D19 |
| Slice | 2A: all of `crates/document` (source and tests), per `/tmp/audit_work/slices/SWEEP_2A.txt` |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5, model ID `claude-opus-5-5` (as stated in my own system prompt) |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | "Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result." |

Process notes, disclosed for honesty:
- My first shell command (a `wc -l` line count) began with `cd /tmp/audit_snapshot.pmcLC4`, which the brief forbids. It changed nothing and every path in it was absolute. All later commands used absolute paths and no `cd`.
- One recursive `grep -rln` over `docs/` and `maps/`, looking for a ruling on macros, also scanned files under `docs/reviews/ai-fault-audit/`. I filtered that folder out of the output, so I saw no names or content from it. I opened no file in that folder except this report.

## Files inspected

**Read in full (all 44 assigned files):**
- `crates/document/Cargo.toml`
- `crates/document/src/attachment.rs`, `change.rs`, `counts.rs`, `document.rs`, `findings.rs`, `fixtures.rs`, `formats.rs`, `identity.rs`, `lib.rs`, `links.rs`, `model.rs`, `order.rs`, `pagination.rs`, `publication.rs`, `refusal.rs`, `replay.rs`, `rows.rs`, `spreads.rs`, `story.rs`, `story/actions.rs`, `story/session.rs`, `story/source.rs`, `validation.rs`, `validation/local.rs`, `values.rs`
- `crates/document/tests/cases.rs`
- `crates/document/tests/cases/duplicates.rs`, `edits.rs`, `formats.rs`, `groups.rs`, `input_limits.rs`, `links.rs`, `local_check.rs`, `order.rs`, `pages.rs`, `publication.rs`, `recovery.rs`, `replay_cost.rs`, `spreads.rs`, `stored.rs`, `story.rs`, `story_batch.rs`, `story_sequences.rs`

**Read in part:** none.

**Assigned but not read:** none.

**Other files opened for reference:**
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_2A.txt`
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (whole, 116 lines)
- `docs/CODE_STANDARD.md` (whole, 229 lines)
- `maps/ARCHITECTURE.md` (whole)
- `docs/BUILD_GUIDE.md`: section 7, "The document" (lines 348–397); section 19, "Code hygiene" (lines 746–772); section 20, "Tests" (lines 774–815); plus the heading list
- I ran read-only `grep` searches across the snapshot's `.rs` files to find symbol users. They are named in the findings. I did not read any other source file.

## Findings

### A1 Silent fallbacks and swallowed errors

### [SWEEP_2A-01] `apply_at` throws away the replay findings when it turns a failed trial into `WorkingFault`
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/change.rs:L165-L167` (`Document::apply_at`)
- **What the code does:** After a command builds its writes, `self.replay(&writes, Direction::Forward).map_err(|_| Refusal::WorkingFault)?` maps every `ReplayError` to the bare refusal `WorkingFault`. That covers both `Refused(Refusal)` and `Broken(Vec<Finding>)`, and the inner value is discarded.
- **Why it is a fault / suboptimal:** `WorkingFault` itself is a designed outcome (the doc at L103-L104 names it), so the fallback is ruled. What is lost is the cause. If a command's own checks and whole-state validation ever disagree, the caller sees only "a step that nothing can reach was reached", with no finding or identity to say which rule tripped. One example of how they could disagree is the duplicated border rule in SWEEP_2A-05. That is exactly the case where the detail is needed.
- **Human-idiomatic alternative:** Keep the `WorkingFault` refusal, but carry or log the discarded `ReplayError` through a debug-only path or a richer internal error, so an internal fault can be diagnosed.
- **Verification hint:** Read L165-L167: the closure ignores its argument. Check that no other path in `apply_at` keeps the findings.

### [SWEEP_2A-02] Story errors report counter overflow, a zero serial and out-of-range values as `Error::Boundary`
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/story/actions.rs:L95-L110` (`Draft::line_height`, `Draft::line_advance`). The same habit appears at `story/actions.rs:L85-L87`, `L92`, `L154`, `L235` and `story.rs:L342`, `L344`.
- **What the code does:** `line_height` returns `Err(Error::Boundary)` when `valid_height(&p.text, byte, n)` is false. That covers a percentage `n` outside 25–250 as well as a bad byte position. `line_advance` does the same for `n` outside 0 or 8–96. Elsewhere, an overflow of the `next_fragment` counter, a zero serial and a zero origin are also reported as `Boundary`.
- **Why it is a fault / suboptimal:** `Error::Boundary` is documented as "Byte position outside the text or inside a scalar" (`story.rs:L226-L227`). A caller or UI that maps the error to a message tells the user their cursor position is wrong when the real fault is the scale value, or an exhausted counter. The cause is silently re-labelled.
- **Human-idiomatic alternative:** Report a value-range variant for out-of-range `n`, and a separate exhaustion variant for counter overflow. Keep `Boundary` for positions.
- **Verification hint:** `Action::LineHeight(Position(0, 0), 251)` on a non-empty paragraph returns `Err(Error::Boundary)` even though byte 0 is a valid boundary. Compare with the `valid_height` body at `publication.rs:L128-L130`.

### A2 Redundant defensive checks

### [SWEEP_2A-03] The radix-tree insert and remove re-check a variant the caller just matched, and silently drop the write if the check fails
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/rows.rs:L150-L158` (`Node::insert_child`) and `L174-L179` (`Node::remove`)
- **What the code does:** `insert` matches `Self::Branch` at L125-L127 and then calls `insert_child`. `insert_child` matches `Self::Branch` again via `Arc::make_mut(existing)` and does `return;` if it is not one. It also does `return;` if `children.get_mut(index)` is `None`, although `nibble` is masked to 0–15. `remove` has the same re-match at L174-L176.
- **Why it is a fault / suboptimal:** The check cannot fail given the caller's match. If a later edit ever made it reachable, a row `set` would become a silent no-op: the row is neither stored nor reported. The `get_mut` is forced by the `indexing_slicing` lint, but the outcome is a silent `return`. Neither the variant re-check nor that silent return is forced.
- **Human-idiomatic alternative:** Pass the matched branch's `children` into the helper, or inline it after the match, so the impossible case is not representable.
- **Verification hint:** Confirm that `insert_child` is called only from `insert` L129, after the `if let Self::Branch` at L125. The `else { return; }` arms are then dead.

### A3 Additive patching over reshaping

**None found.** Inspected: every source file listed above, in particular `change.rs` (`apply_at` arms), `formats.rs` (`vary_format`), `attachment.rs` and `pagination.rs`.

### A4 Awkward loops and state flags

### [SWEEP_2A-04] `publication::invalid` puts side effects inside short-circuiting `||`/`all`, so its findings depend on row order and spread to valid paragraphs and frames
- **Category:** A4
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/document/src/publication.rs:L172-L218` (`invalid`)
- **What the code does:** For each story row, the condition at L181-L192 is `key.is_empty() || paragraphs.is_empty() || frames.is_empty() || !paragraphs.all(|id| is_paragraph && children.insert(*id)) || !frames.all(|id| is_frame && children.insert(*id))`. `children.insert` is a mutation inside short-circuiting `||` and `all`. The second loop (L196-L216) then flags any paragraph or frame not in `children` as invalid. `check` turns each flagged ID into `Broken::DataNotOfType` (`validation.rs:L57-L61`). `Document::open` passes the rows in snapshot input order (`document.rs:L83-L85`), not identity order.
- **Why it is a fault / suboptimal:** Three effects follow, all inferred from the text:
  1. When a story fails early (an empty key, or a bad first paragraph), its later paragraphs and all of its frames are never inserted. Those valid rows are then reported as broken too. This contradicts `Document::open`'s promise of "every certain stored-state finding" (`document.rs:L80`).
  2. When two stories claim one paragraph, the first story in input order wins, and the other story and its frames are flagged. The findings therefore change when the same snapshot's rows are reordered. The rest of validation is built to be order-independent: kind masks and `Membership` in `validation.rs`, and the rotation tests in `stored.rs` and `duplicates.rs`.
  3. `by_id` (L174-L177) keeps the last duplicate of an identity, which is also order-dependent.

  Record recovery reporting shows these findings.
- **Human-idiomatic alternative:** Do it in two plain passes. First, collect every claimed child of every story with a count, with no short-circuit. Then judge each story and each child against those complete counts. Decide duplicate identities by the kind mask, as `check_edges` does.
- **Verification hint:** Build a snapshot with two valid stories, 3 and 4, that both list paragraph 5, with frames 6 and 7 respectively on a real page. Open it with rows ordered (3, 4) and then (4, 3). By reading, the first order flags {4, 7} and the second flags {3, 6}. Separately, a story with an empty `key` flags every one of its paragraphs and frames.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_2A-05] The same rule or lookup is written out in several places, including the border-width rule shared by commands and validation
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:**
  - `crates/document/src/formats.rs:L249-L255` (`valid_width`) against `crates/document/src/values.rs:L100-L102` (`Own::problems`, `Format` arm)
  - The base-style lookup at `story.rs:L370-L376` (`check_local`) and `story/actions.rs:L66-L69` (`Draft::resolved`)
  - The "is a docket" check at `change.rs:L238-L245` (`Document::docket`), `publication.rs:L233-L236` (`story_hosts`) and `story.rs:L274-L280` (`Draft::start`)
  - The "is an asset" check at `formats.rs:L84-L87`, `links.rs:L175-L181` and `story.rs:L450-L456`
  - 8 sites in all.
- **What the code does:** Format commands check `border_width.count() < 0` through `valid_width`. Stored-row and replay validation check the same condition separately in `Own::problems`. The lookups listed above are repeated as hand-written `let ... else` and `match` blocks.
- **Why it is a fault / suboptimal:** If one copy of the border rule changes (for example, an upper limit added in only one place), a command could pass its own check and then fail validation during replay. That surfaces as the opaque `WorkingFault` (see SWEEP_2A-01) rather than `FormatOutOfRange`. The repeated lookups are an upkeep cost.
- **Human-idiomatic alternative:** Have format commands call `Own::value_refusal` on the new `Own::Format`, as `edit_project`, `set_pagination` and `set_page_role` already do. Give the crate one `pub(crate)` kind-checked lookup per kind.
- **Verification hint:** Compare `formats.rs:L250` with `values.rs:L100`. Confirm that `make_format`, `import_format`, `set_format` and `vary_format` never call `value_refusal`.

### A6 Narrating comments and premature ceremony

### [SWEEP_2A-06] `Paragraph::valid` only passes its argument on to `valid_paragraph`
- **Category:** A6
- **Severity:** Low
- **Surface:** Private (the method is `pub`, but nothing about its signature would change)
- **Location:** `crates/document/src/publication.rs:L117-L122` (`Paragraph::valid`) and `L132` (`valid_paragraph`)
- **What the code does:** `pub fn valid(&self) -> bool { valid_paragraph(self) }`. `valid_paragraph` has no other caller (`grep -rn valid_paragraph crates/document` shows only L120 and L132).
- **Why it is a fault / suboptimal:** It is a wrapper that only passes its argument on, which `CODE_STANDARD.md` section 9 rules out. The reader has to jump to find the body.
- **Human-idiomatic alternative:** Move the body into `Paragraph::valid`.
- **Verification hint:** Grep for `valid_paragraph`: it has exactly one call site.

### [SWEEP_2A-07] Refusal and finding sentences describe situations the code does not produce
- **Category:** A6
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling). `findings.rs:L1` calls these "Published names and sentences". The fixed names are not affected.
- **Location:**
  - `crates/document/src/refusal.rs:L173-L175` (`Refusal::sentence`, `PageProtected`)
  - `refusal.rs:L30` and `L163-L165` (`SizeNotPositive`)
  - `findings.rs:L122-L124` (`Broken::SizeNotPositive`)
- **What the code does:** The `PageProtected` sentence reads "Release the reservation or continuation before deleting the page." The same refusal is also returned when attaching a frame (`attachment.rs:L29-L31`) and when ordering story hosts (`publication.rs:L262-L264`), where nothing is being deleted. Both `SizeNotPositive` sentences say "a corner radius cannot be below it". No code in `crates/document` checks a radius (`grep -rni radius crates/document` hits only these three lines).
- **Why it is a fault / suboptimal:** The user-visible text is wrong for those paths, and the comments do not match the code.
- **Human-idiomatic alternative:** Make each sentence true for every path that returns it, or split the refusal. That needs a ruling, because the sentences are published.
- **Verification hint:** Find every `Refusal::PageProtected(` construction in `crates/document/src` and compare each with the sentence.

### [SWEEP_2A-08] A doc comment carries a ticket tag and a history-style comparison
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/rows.rs:L52-L53` (`Rows`)
- **What the code does:** The comment reads "(`#![forbid(unsafe_code)]`, CF-05). For 16,000 sequential identities, lookup depth is at most 4 direct array hops instead of 8 ordered maps."
- **Why it is a fault / suboptimal:** `CODE_STANDARD.md` section 8 bans history ("used to be..."), and "instead of 8 ordered maps" compares against a design that is no longer in the code. The crate-wide `forbid` is restated here, and `CF-05` is an unexplained reference.
- **Human-idiomatic alternative:** State what `Rows` promises (ordered iteration, structural sharing, lookup depth) without the comparison and the tag.
- **Verification hint:** Read L52-L53.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_2A-09] Twelve "input unchanged" assertions cannot fail
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** Representative:
  - `crates/document/tests/cases/pages.rs:L121` (`invalid_edits_leave_peer_order_and_counters_intact`)
  - `tests/cases/edits.rs:L197`
  - `tests/cases/recovery.rs:L75`
  - `tests/cases/stored.rs:L142`
  - `tests/cases/story.rs:L217`

  Seven more: `pages.rs:L258`, `duplicates.rs:L75`, `recovery.rs:L173`, `recovery.rs:L257`, `formats.rs:L217`, `story_sequences.rs:L78`, `cases.rs:L65`.
- **What the code does:** Each asserts that `document.snapshot()`, its counter, or `previous.value()` is unchanged after calling `apply`, `replay` or `reserve`, or after building a `Draft`.
- **Why it is a fault / suboptimal:** `apply`, `replay` and `apply_group` take `&self`. `IdentityCounter::reserve` takes `self` by copy. `Document` holds no `Cell`, `RefCell` or lock (`CODE_STANDARD.md` section 4), and `lib.rs:L5` forbids `unsafe`. So these assertions cannot fail, and BUILD_GUIDE X6 says "A test that cannot fail is removed". They read as if they prove "a refusal preserves the input", but that is guaranteed by the signature, not by the test.
- **Human-idiomatic alternative:** Drop them, or test what can break: that a refused change, when retried after a valid one, does not reuse identities. Some tests already do this in other ways.
- **Verification hint:** Check the receivers of `Document::apply` (`change.rs:L106`), `Document::replay` (`replay.rs:L92`) and `IdentityCounter::reserve` (`identity.rs:L83`, by value). Then confirm that `Document`'s fields (`document.rs:L14-L18`) have no interior mutability.

### [SWEEP_2A-10] `kept_users` asserts on `PageLinks` internal sharing by comparing slice pointers
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/tests/cases/links.rs:L160-L167` (`kept_users`), used at `L173`, `L174`, `L182`, `L281`, `L353`
- **What the code does:** It compares `format_users_in(...).as_ptr()` before and after an edit, to assert whether a docket's private `DocketPages` was rebuilt or reused.
- **Why it is a fault / suboptimal:** The public contract of `PageLinks` is the answers it gives, which `check` in the same file verifies thoroughly. These assertions tie the tests to the private cache shape in `links.rs` (`affected` and `refresh`), so a correct change in how much is rebuilt would fail them. Also, an unused format returns the static `&[]`, so its pointer matches whether or not the docket was rebuilt.
- **Human-idiomatic alternative:** Keep the answer checks. If rebuild cost matters, measure it as cost, as `replay_cost.rs` does, rather than through pointer identity.
- **Verification hint:** `users_of` returns `&[]` for an unused format (`links.rs:L339-L341`). For such a pair, `kept_users` is true regardless of rebuilding.

### [SWEEP_2A-11] The `groups.rs` model restates replay's fit rules, so a wrong rule would be copied into the oracle
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/tests/cases/groups.rs:L147-L193` (`put`)
- **What the code does:** `put` re-implements replay's fit rules line for line:
  - the same-kind or same-asset rule (L171-L174 against `values.rs:L178-L185`, `is_replacement_allowed`);
  - the rule that a removed original keeps its asset (L155-L157 and L165-L167 against `replay.rs:L193-L199` and `L214-L216`);
  - the list-1-on-project-or-docket rule (L186 against `replay.rs:L174`).

  `extended` then expects `Document::replay` to agree with it.
- **Why it is a fault / suboptimal:** The comparison against `Document::open` on the final state is a real independent check. The fit half of the oracle, though, mirrors the implementation, so a mistaken fit rule would pass. The binding rule is also tested directly in `formats.rs` and `recovery.rs`, which limits the risk.
- **Human-idiomatic alternative:** Derive the expected fit outcome from fixed, reviewed examples (BUILD_GUIDE X7), or state the rule once in the test's own words without restating the code's structure.
- **Verification hint:** Compare `groups.rs:L171-L174` with `values.rs:L178-L185`.

### D18 Happy-path-only coverage

### [SWEEP_2A-12] The crate's own test program never builds a Story, Paragraph or Frame row, so publication validation and frame refusals go untested here
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:**
  - `crates/document/src/publication.rs:L172-L218` (`invalid`) and `L220-L269` (`story_hosts`, `ordered_hosts`)
  - `crates/document/src/validation/local.rs:L16-L18` and `L86-L100` (`local_content`)
  - `crates/document/src/attachment.rs:L4-L52` (`attach_frame`)
  - `crates/document/src/pagination.rs:L272-L307` (`check_page_deletion`, `check_page_frames` and the `PageOccupied` refusal)
- **What the code does:** `grep -rn "Story\|Frame\|Own::Paragraph\|publication::" crates/document/tests` finds only exhaustive match arms (`input_limits.rs:L86-L88`, `links.rs:L40-L42`) and `publication.rs:L6`. That last one builds a detached `publication::Paragraph` to call `valid()`. No test in `crates/document/tests` builds a Story, Paragraph or Frame row, calls `Change::AttachFrame`, `story_hosts`, `check_page_frames` or `check_page_deletion`, or expects `PageOccupied`. The searches I ran returned zero test files for each of these symbols.
- **Why it is a fault / suboptimal:** These are save-boundary and refusal paths: stored content validation on `open`, the content fast path in `holds_locally`, and the frame refusals `NameTaken`, `PageProtected`, `PageOccupied` and `PlaceOutOfRange`. BUILD_GUIDE X3 and X4 expect each crate's one test program to prove its rules. The ordering and cascading defect in SWEEP_2A-04 is the kind of fault this gap lets through. Other crates' tests do mention some of these symbols (`crates/studio/tests/*`, `crates/record/tests/roles.rs`). I did not read them and do not claim what they cover.
- **Human-idiomatic alternative:** Add a case table to the document cases with at least:
  - a valid story;
  - an empty key;
  - a missing child, at the first position and at a later one;
  - a paragraph shared by two stories, opened in both row orders;
  - a frame on a missing page;
  - `AttachFrame` with an empty key, a duplicate key, a place out of range and a protected page;
  - deleting an occupied page;
  - a paragraph-only `Write::Own` through the local fast path.
- **Verification hint:** Re-run the grep above over `crates/document/tests`. Then check whether `crates/record/tests/roles.rs` or the studio tests cover damaged story rows. That is outside this slice.

### [SWEEP_2A-13] The test of "each diagnostic name" lists 16 of the 18 refusals by hand
- **Category:** D18
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/tests/cases/recovery.rs:L265-L282` (`each_diagnostic_name_has_one_nonempty_sentence`)
- **What the code does:** The `refusals` array leaves out `Refusal::PageOccupied` and `Refusal::PageProtected`, which are defined at `refusal.rs:L54-L57`. The test asserts that names and sentences are non-empty and correspond one to one.
- **Why it is a fault / suboptimal:** BUILD_GUIDE X8 says a claim of "never" is checked against every item. A duplicated or empty sentence on either missing variant would pass, and nothing forces a future variant to be added to the list.
- **Human-idiomatic alternative:** Build the list through an exhaustive `match` helper, so that adding a variant fails to compile until it is listed, as `input_limits.rs:L81-L94` already does for `Own`.
- **Verification hint:** Count the variants in `refusal.rs:L10-L64` (18) against the array (16).

### [SWEEP_2A-14] `Numbering::parse` and `keyword` have no round-trip or malformed-input case in this crate
- **Category:** D18
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling): a saved keyword format, used by `crates/record/src/project/values.rs` according to the search
- **Location:** `crates/document/src/pagination.rs:L125-L147` (`Numbering::keyword`, `Numbering::parse`); also the `choices!` `parse` at `L13-L15`
- **What the code does:** `parse` accepts any all-digit string in 1–999,999. Reading `L139-L143`, `"007"` parses to `Start(7)`, whose `keyword` is `"7"`, so a non-canonical saved value is accepted silently. No test in `crates/document/tests` calls `parse` or `keyword` (the grep for `Numbering::parse` found 0 test files).
- **Why it is a fault / suboptimal:** This is a save-format reader with no empty, leading-zero, out-of-range or unknown-word cases, and no check that `parse(keyword(x)) == Some(x)` for every variant (BUILD_GUIDE X9).
- **Human-idiomatic alternative:** Add one table case covering every keyword of every `choices!` enum, plus `""`, `"0"`, `"007"`, `"1000000"` and an unknown word. Rule on whether leading zeros are refused.
- **Verification hint:** Trace `parse("007")` through `L139-L143`.

### D19 Orphaned private code and convention drift

Search for orphans: I listed every `pub(crate)`, `pub(super)` and private `fn` name in `crates/document/src` and counted whole-word occurrences across `src` and `tests`. Only `deref` (a trait implementation) and the in-source test function occurred once. **No orphaned private code was found.**

### [SWEEP_2A-15] `Session::same` lists `Paragraph` fields by hand, so a new field would make `accept` drop real edits
- **Category:** D19
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/document/src/story/session.rs:L114-L125` (`same`), used by `unchanged` (`L105-L112`) and `Session::accept` (`L71-L73`)
- **What the code does:** `same` compares ten `Paragraph` fields one by one with `&&`. `Paragraph` (`story.rs:L110-L122`) has no `PartialEq` because of its `Arc<()>` key. When every paragraph is `same`, `accept` returns `Ok(false)` and records nothing.
- **Why it is a fault / suboptimal:** The list is complete today (10 of 10 fields). But if a field is added to `Paragraph` and not to `same`, every edit that changes only that field is accepted as a no-op and silently discarded, with no compile error. The crate's own convention at `validation.rs:L210-L211` is to destructure every field so "a new one does not compile until its author says" how it is treated. `same` drifts from that convention.
- **Human-idiomatic alternative:** Destructure `Paragraph { key, role, text, serial, origins, ink, heights, advances, local, attachments }` in `same`, so a new field must be handled. Or implement `PartialEq` for `Paragraph` with that exhaustive destructuring.
- **Verification hint:** Check that `same` uses field access and not a destructuring pattern. Adding a hypothetical field to `story.rs:L111-L122` would still compile, with `same` ignoring it.

### [SWEEP_2A-16] A `macro_rules!` macro with no ruling
- **Category:** D19
- **Severity:** Low
- **Surface:** Private (the generated `keyword` and `parse` are public, but they would not change)
- **Location:** `crates/document/src/pagination.rs:L4-L18` (`choices!`), used at `L35`, `L56`, `L75`, `L92`, `L108`
- **What the code does:** It generates `keyword` and `parse` for five enums from one keyword table.
- **Why it is a fault / suboptimal:** `CODE_STANDARD.md` section 5 says: "No macros of our own without a ruling. They hide code from the reader and from the maps." It is the only `macro_rules!` in the snapshot's `.rs` files. My grep of `docs/` and `maps/` found no ruling, though I may have missed one stored elsewhere. The generated items also have no `Used by:` lists.
- **Human-idiomatic alternative:** A `const` table of `(variant, keyword)` pairs per enum, with two small functions; or a ruling that permits this macro.
- **Verification hint:** `grep -rn macro_rules` across the snapshot, and search the docs for a ruling.

### [SWEEP_2A-17] Unused `_id` parameters on the three `StructuralIndex` update methods
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/validation.rs:L160`, `L166`, `L172` (`StructuralIndex::insert_row`, `remove_row`, `replace_own`)
- **What the code does:** Each takes `_id: Identity` and never uses it. All five callers pass an identity (`document.rs:L51`, `L95`; `replay.rs:L201`, `L217`, `L227`).
- **Why it is a fault / suboptimal:** `CODE_STANDARD.md` section 9 says an unused parameter is deleted.
- **Human-idiomatic alternative:** Remove the parameter.
- **Verification hint:** Read L160-L179.

### [SWEEP_2A-18] Tests sit inside source files, and private source is compiled into the test program
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:**
  - `crates/document/src/counts.rs:L145-L169` (`#[cfg(test)] mod tests`)
  - `crates/document/tests/cases/order.rs:L4-L5` (`include!("../../src/order.rs")`)
  - `crates/document/tests/cases.rs:L5-L6` (`#[path = "../src/fixtures.rs"]`), which is also exposed as `pub mod fixtures` behind a feature at `src/lib.rs:L63-L64`
- **What the code does:** `Counts` is tested in its own source file. `Order` is compiled a second time inside the test program so the test can read private node fields. `fixtures.rs` is compiled both as a crate module and as a test module, relying on `super::` resolving differently in each.
- **Why it is a fault / suboptimal:** `CODE_STANDARD.md` section 7 says "Tests live in the crate's one test program, not inside source files", and section 7 also bans re-export mazes. Inside the test program, `include!` and `#[path]` make a second copy of private code with different item paths, so the maps tool and readers see two definitions. A private field rename in `order.rs` breaks the test program at the `include!`.
- **Human-idiomatic alternative:** Test `Order` and `Counts` invariants through `Document` (or a `pub(crate)` checker reached via the `test-fixtures` feature), and use the feature-gated `fixtures` module from the test program instead of `#[path]`.
- **Verification hint:** Read the three locations.

### [SWEEP_2A-19] Many public items lack the ruled `Used by:` line
- **Category:** D19
- **Severity:** Low
- **Surface:** Private (documentation only)
- **Location:** Representative:
  - `crates/document/src/pagination.rs:L19-L21` (`NumberStyle`), `L173-L174` (`legacy`), `L268-L272` (`check_page_deletion`)
  - `crates/document/src/publication.rs:L95-L97` (`Frame`), `L221-L226` (`story_hosts`)

  More of the same: all of `pagination.rs` and `publication.rs`, most of `story.rs`, `story/session.rs` and `story/actions.rs`, `refusal.rs:L54-L57`, `formats.rs:L30-L34` and `change.rs:L29-L30` and `L43-L44`. That is several dozen items. I did not count them exactly.
- **What the code does:** The doc comments say what the item is but omit `Used by:`. Elsewhere in the crate, for example `model.rs` and `identity.rs`, every item has one.
- **Why it is a fault / suboptimal:** BUILD_GUIDE H11 is **ruled**: "Every public item has a comment and a used-by list", and a tool is meant to check that the lists are true. The newer publication, story and pagination modules have drifted from the older ones.
- **Human-idiomatic alternative:** Add the lists. The guide says the owner writes these comments.
- **Verification hint:** Grep the cited lines' doc blocks for `Used by`.

### [SWEEP_2A-20] `story.rs` is over the 400-line file limit, and `pagination.rs` holds two subjects
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/document/src/story.rs:L1-L467` (467 lines); `crates/document/src/pagination.rs:L245-L352` (`impl Document` for page deletion, occupancy and roles)
- **What the code does:** `story.rs` holds the paragraph type, the formatting overrides, attachments, the error enum, `Draft` and the split, join and attach logic. `pagination.rs` begins "Authored docket policy" but also holds page deletion checks, frame occupancy and page-role editing.
- **Why it is a fault / suboptimal:** BUILD_GUIDE H9 and `CODE_STANDARD.md` section 7 set one subject per file and at most 400 lines.
- **Human-idiomatic alternative:** Move the paragraph value type or the split, join and attach helpers into a `story/` submodule. Move the page-role and deletion checks beside the page commands.
- **Verification hint:** `wc -l crates/document/src/story.rs`; read `pagination.rs:L1` against `L245-L352`.

## Incidental observations outside my categories

- `crates/document/src/formats.rs:68` – `add_asset` walks every row to find a duplicate fingerprint, although `StructuralIndex.keys` already counts fingerprints (B11).
- `crates/document/src/pagination.rs:299` – `check_page_frames` collects and scans every row of the document on each call (B11).
- `crates/document/src/story/session.rs:140` – the public `history(&self, redo: bool)` takes a mode `bool`, against `CODE_STANDARD.md` section 3 (B9).
- `crates/document/src/pagination.rs:139` – `Numbering::parse` accepts leading zeros, so a saved value does not round-trip canonically (C15). See also SWEEP_2A-14.
- `crates/document/tests/cases/replay_cost.rs:62` – a wall-clock ratio assertion (a 16-fold bound on 7-sample medians) may be flaky on a loaded machine (C15, test).
- `crates/document/src/document.rs:83` – `open` validates rows in input order, while replay validates in identity order (`document.rs:129`). The two can differ wherever validation is order-sensitive (C15; see SWEEP_2A-04).
- `crates/document/src/formats.rs:88` – `import_format` reserves identities with `fresh(2)` and then `fresh(1)`, so the working format gets the higher number. The ordering is unexplained (B10/clarity).
- `crates/document/src/change.rs:144` – only `VaryFormat` adds to `reads`, so the third field of `Outcome::Done` is populated by a single special case (B12).

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:116` – "verify with `git status`". Not run: the brief forbids git.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:77` – "delegate quick lookups to Haiku (`lookup`)". Not followed: the brief forbids sub-workers.
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:11` names a repository path on the owner's machine. I did not read outside the snapshot.

## What I could not check by reading

- Whether tests in other crates (`crates/studio/tests/*`, `crates/record/tests/roles.rs`, `crates/door/tests/*`, `desktop/`) exercise the publication paths named in SWEEP_2A-12. I found by search that they mention the symbols, but I did not read them.
- Whether Record sorts snapshot rows into identity order before calling `Document::open`. If it always does, the row-order half of SWEEP_2A-04 cannot be reached through Record, though the cascade half still can. I did not read `crates/record`.
- Whether a ruling permitting the `choices!` macro exists outside `docs/` and `maps/`.
- Whether any command can actually reach `WorkingFault` through replay today (SWEEP_2A-01). By reading each command's checks I found no such path. Nothing was run.
- All behaviour claims are from reading. No test, build or lint was run, and nothing says what any test "would" show.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 3 (SWEEP_2A-04, SWEEP_2A-12, SWEEP_2A-15) |
| Low | 17 |
| **Total** | **20** |

| Category | Count | IDs |
|---|---|---|
| A1 | 2 | 01, 02 |
| A2 | 1 | 03 |
| A3 | 0 | — |
| A4 | 1 | 04 |
| A5 | 1 | 05 |
| A6 | 3 | 06, 07, 08 |
| D17 | 3 | 09, 10, 11 |
| D18 | 3 | 12, 13, 14 |
| D19 | 6 | 15, 16, 17, 18, 19, 20 |

---

<!-- part SWEEP_2B begins, unchanged -->

# SWEEP_2B: Stage 1 broad sweep, slice 2 part B (crates/record/src)

## Run record

| Item | Value |
|---|---|
| Stage | 1, broad sweep (clarity reader) |
| Slice | SWEEP_2B: part 2B of slice 2 (document, record, door): every file in `crates/record/src`, including its in-source test modules, and `crates/record/Cargo.toml` |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in my own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result. |

Independence note (must be disclosed): one of my early `grep -rn` searches over the whole snapshot (looking for the
module that mounts `publication_session.rs`) was not restricted and printed five matching lines from
`docs/reviews/ai-fault-audit/DEEP_TOOLING.md`, `DEEP_UI_D.md` and `DEEP_CORE_B.md`. I did not open those files, and I
excluded that folder from every later search. The lines I saw mention file lengths of `append.rs` and
`publication_session.rs` and `.ok().flatten()` at `publication_session.rs` L86 and L124. My findings below come from my
own reading of the code; where a finding touches the same lines (SWEEP_2B-02, SWEEP_2B-09), the checker should know I saw
those lines first.

## Files inspected

### Read in full (all paths relative to the snapshot root)

1. `crates/record/src/append.rs`
2. `crates/record/src/append/grouped.rs`
3. `crates/record/src/append/grouped/encoding.rs`
4. `crates/record/src/append/grouped/normal.rs`
5. `crates/record/src/append/grouped/normal/tests.rs`
6. `crates/record/src/append/grouped/recovery.rs`
7. `crates/record/src/append/grouped/tests.rs`
8. `crates/record/src/append/tests.rs`
9. `crates/record/src/append/trial.rs`
10. `crates/record/src/append_io.rs`
11. `crates/record/src/append_types.rs`
12. `crates/record/src/append_wire.rs`
13. `crates/record/src/asset_stream.rs`
14. `crates/record/src/changes.rs`
15. `crates/record/src/changes/saved.rs`
16. `crates/record/src/digest.rs`
17. `crates/record/src/disk.rs`
18. `crates/record/src/export.rs`
19. `crates/record/src/fields.rs`
20. `crates/record/src/grammar.rs`
21. `crates/record/src/inspect.rs`
22. `crates/record/src/inspect/assets.rs`
23. `crates/record/src/inspect/chain.rs`
24. `crates/record/src/inspect/parts.rs`
25. `crates/record/src/inspect/recovery.rs`
26. `crates/record/src/inspect/state.rs`
27. `crates/record/src/inspect/versions.rs`
28. `crates/record/src/journal.rs`
29. `crates/record/src/lib.rs`
30. `crates/record/src/project.rs`
31. `crates/record/src/project/kind.rs`
32. `crates/record/src/project/values.rs`
33. `crates/record/src/publication.rs`
34. `crates/record/src/publication_session.rs`
35. `crates/record/src/refusal.rs`
36. `crates/record/src/session.rs`
37. `crates/record/src/snapshot.rs`
38. `crates/record/src/types.rs`
39. `crates/record/src/wire.rs`
40. `crates/record/src/write.rs`
41. `crates/record/src/write/staging.rs`
42. `crates/record/Cargo.toml`

### Read in part

None.

### Assigned but not read

None.

### Other files opened for reference

- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_2B.txt` (in full).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` lines 26-105 (sections 2 to 4 and the start of 5).
- `docs/CODE_STANDARD.md` lines 89-198 (sections 4 to 10).
- `docs/BUILD_GUIDE.md` lines 398-427 (section 8, the record and undo) and 746-817 (sections 19 and 20).
- `maps/ARCHITECTURE.md` (in full).
- `Cargo.toml` (root): only the lint lines, through `grep`.
- `crates/door/src/confirmation.rs` lines 55-94 (the caller of `append_matching_group`, for SWEEP_2B-13).
- `crates/record/tests/roles.rs` lines 1-20 and 170-209; `crates/record/tests/folios.rs` lines 1-20; `crates/record/tests/cases.rs`
  module lines only (through `grep`), to confirm those test files are compiled and to judge test coverage.
- `grep` result lines only (no file opened) from `crates/door/src/trial.rs`, `crates/record/tests/cases/*.rs`,
  `desktop/src/book/*.rs` and the accidental lines from the reports folder disclosed above.

## Findings

### A1 Silent fallbacks and swallowed errors

### [SWEEP_2B-02] Magazine open, backup and read replace Record's typed refusal with a fixed generic message
- **Category:** A1
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/record/src/publication_session.rs:L170-L174` (`RecordSession::<Tip>::open_magazine`); also L261-L262 (`seed_backup`), L140-L144 and L124-L127 (`read`)
- **What the code does:** `open_magazine` calls `crate::append_io::open_locked(path).map_err(|_| io::Error::other("Cannot claim magazine for writing. Close other editors or use Save as."))`. `open_locked` (`append_io.rs:L37-L61`) returns either `OpenElsewhere` for a real lock conflict or `RecordError::read(error)` (`FileNotRead` with the system words) for any open or lock failure, and both are thrown away by `|_|`. `seed_backup` does the same (`"Cannot claim backup file"`), and `read` maps the `RecordError` from `open_document` to the fixed `invalid()` text (L144).
- **Why it is a fault / suboptimal:** A missing file, a permission or read-only failure is shown to the author as "Close other editors", which names the wrong cause (build guide R10: a refusal names its cause). In `read`, the malformed-field or document finding that `open_document` names is lost behind "Invalid publication journal. Try the backup." The failure still stops the save, so it is bounded, but the shown reason is wrong in a reachable case.
- **Human-idiomatic alternative:** Match on the error: keep the lock-conflict wording only for `OpenElsewhere`, and carry the system words (or the `RecordError`'s fixed name) into the `io::Error` otherwise; do the same for `read`'s `open_document` failure.
- **Verification hint:** Read `append_io.rs:L46-L59`: `RecordError::read` is returned for every `options.open` failure that is not a sharing conflict. Then read `publication_session.rs:L170-L174`: the closure ignores its argument. Scenario: call `open_magazine` on a path that does not exist; the message names other editors.

### [SWEEP_2B-13] A fresh Nothing or Inspection decision under the lock is returned as "effects differ" and its evidence dropped
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append/trial.rs:L107-L119` (`EditBasis::append_matching_group`)
- **What the code does:** It builds `current` under the writer lock; only `Judgment::Append { writes, .. }` with equal writes is committed, and every other judgment, including `Judgment::Inspect(reason)` and `Judgment::Nothing`, returns `Ok(None)`, dropping `current.state` and the reason. Door turns `None` into `GroupTrialError::DifferentEffects` (`crates/door/src/confirmation.rs:L76`, read).
- **Why it is a fault / suboptimal:** A capability decision (for example `CheckpointOutsidePilot`) and its checked state are reported as a mismatch with no evidence. I infer this is hard to reach, because `admit` already refuses a changed report, so the same opening should judge the same way; the cost is mainly that the shape hides the reason if it ever is reached.
- **Human-idiomatic alternative:** Return the `Locked::finish` outcome for `Nothing` and `Inspect` (they write nothing), and keep `None` only for an `Append` whose writes differ.
- **Verification hint:** Read L115-L118: the `matches!` admits only `Append`; nothing else of `current` is returned.

### [SWEEP_2B-14] Unreachable formatting failure drops the whole damage warning; a missing head is shown as "record 0"
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/inspect/recovery.rs:L208-L214` (`Evidence::recovery_warning`); `crates/record/src/append_io.rs:L300-L302` (`report_uncertain_append`)
- **What the code does:** `recovery_warning` appends the field location with `write!(warning, ...).ok()?`, so a formatting error would make the function return `None` and the report would carry no warning at all. `report_uncertain_append` writes `state.report.state_at.map_or(0, |head| head.number)` into the author's warning, so a recovered state with no applied record reads "Showing record 0".
- **Why it is a fault / suboptimal:** Writing to a `String` cannot fail, so the first is dead defensive code whose fallback is the worst choice (losing the damage warning, which R9 requires). The second shows an invented record number instead of saying none was applied.
- **Human-idiomatic alternative:** Use `push_str(&format!(..))` (no fallible path); word the uncertain-append message for the `None` case explicitly.
- **Verification hint:** Read the two expressions; confirm `report.state_at` can be `None` after `rebuild` when replay never applied a snapshot (`inspect.rs:L89-L93` refuses that, so the `None` case reaches only via `Err` paths; checker should judge reachability).

### A2 Redundant defensive checks

**None found** beyond the dead `.ok()?` in SWEEP_2B-14 and saturating conversions (`wire::to_count`, `digest::fingerprint` L221) that guard host widths and are harmless. Files inspected for A2: all 42 listed above.

### A3 Additive patching over reshaping

### [SWEEP_2B-04] Session admission copies the `Judgment` enum and re-replays writes that admission already applied
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append.rs:L383-L415` (`SessionAdmission`, `admit_group_for_session`)
- **What the code does:** `SessionAdmission` repeats the three arms of `Judgment` (L174-L181) and adds `next_document`; `admit_group_for_session` runs `admit`, then replays `writes` forward again (L404-L407) to rebuild the document. `grouped::plan` already produced that document (`grouped.rs:L81-L85`, `next`), and `encoding::verify` replays it twice more (`encoding.rs:L96-L122`), but `Judgment::Append` drops it.
- **Why it is a fault / suboptimal:** A parallel enum bolted on for the session instead of carrying `next` in `Judgment::Append`; two enums to keep in step, and one more full replay per session append. No wrong value is shown (verify proves replay equals `next`).
- **Human-idiomatic alternative:** Let `Judgment::Append` carry the verified next document and use one enum for both callers.
- **Verification hint:** Compare `Judgment` (L174-L181) with `SessionAdmission` (L383-L391); confirm `grouped::judge` discards `next` after `encoding::verify` (L105-L118).

### [SWEEP_2B-05] `remaining` doubles as a mode flag that switches off the opening check in grouped admission
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append/grouped.rs:L72-L80` (`judge`)
- **What the code does:** `let initial = if remaining.is_some() { None } else { match super::find_unsupported_start(state) ... } };` so a `Some` interval skips `find_unsupported_start` (the unsupported-history and word-needed checks) entirely; later `remaining.or_else(|| initial.map(super::interval))` (L89-L91) reuses the same option.
- **Why it is a fault / suboptimal:** An `Option<u64>` budget is also the switch that decides whether damage checks run, bolted on for repeated openings and the session. The safety now rests on `Progress::remaining` (`journal.rs:L174-L183`) and `RecordSession::open` (`session.rs:L32`) only producing `Some` for a clean file; a future caller passing a budget skips the checks silently.
- **Human-idiomatic alternative:** Pass an explicit, typed opening basis (first save proved versus repeated clean opening) made only by the constructors that prove it.
- **Verification hint:** Read L72-L80 and confirm no damage check runs when `remaining` is `Some`; list every producer of `remaining` (`inspect.rs:L106`, `session.rs:L32`, `session.rs:L134-L136`).

### A4 Awkward loops and state flags

**None found** worth a finding. Minor: `Tip::mirror` (`publication_session.rs:L239-L247`) tests `self.backup.is_none()` and then `else if let Some(..) = &mut self.backup` where one `match` would do. Files inspected for A4: all 42 listed above.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_2B-06] Saved-number tables are written twice (encode and decode) for some enums, against the crate's single-table pattern
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/export.rs:L19-L28` (`formats`, slant and alignment numbers) with `crates/record/src/project/values.rs:L56-L68` (`formats`); `export.rs:L79-L83` (facing) with `values.rs:L88-L93` (`pagination`); `crates/record/src/types.rs:L13-L59` (`ActorKind` discriminants, `parse`, `number`)
- **What the code does:** The numbers for `Slant`, `Alignment` and `Facing` are spelled once in the exporter and again in the reader. `ActorKind` holds them three times: `#[repr(u8)]` discriminants (unusable because `as` is denied), `parse` and `number`.
- **Why it is a fault / suboptimal:** Elsewhere the crate keeps one table and derives `parse` from `saved_number` (`wire.rs:L35-L55` `PartKind`, `grammar.rs:L19-L40` `RecordKind`, `project/kind.rs:L43-L106` `ThingKind`). A one-sided edit here would write a saved number the reader maps to another value (for example a different alignment) without a refusal.
- **Human-idiomatic alternative:** One `saved_number` per enum with `parse` derived from it, as `RecordKind` does; drop the unused `repr` discriminants.
- **Verification hint:** Compare the literal arms listed; confirm no shared helper exists by searching `Slant::Upright` in `crates/record/src`.

Test support duplication (Low, folded here): an identical `fn ok<T, E: Debug>(..) -> Result<T, String>` is defined at `append/grouped/tests.rs:L29-L31` and `append/grouped/recovery.rs:L42-L44`.

### A6 Narrating comments and premature ceremony

### [SWEEP_2B-03] `#[allow(clippy::too_many_arguments)]` on six-parameter functions: a dead allow that hides the four-parameter rule
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append_io.rs:L318-L321` (`commit`); `crates/record/src/append_wire.rs:L25-L28` (`change`); `crates/record/src/write.rs:L109-L112` (`create_new`)
- **What the code does:** Each function takes six parameters and carries an allow with a reason ("The one-shot commit owns the checked opening...", "These distinct inputs map directly...", "The approved public interface specifies six explicit creation inputs.").
- **Why it is a fault / suboptimal:** Inferred, not run: there is no `clippy.toml` in the snapshot (searched with `find`), so clippy's default threshold of seven applies and the lint cannot fire on six parameters; the allows are ceremony. The real rule they sit against is `CODE_STANDARD.md` section 5 ("More than four parameters become one struct"), which no tool enforces here. `create_new` already builds the `NewProject` struct (L121-L128) and then hands it on, so the struct exists but the public function unpacks it.
- **Human-idiomatic alternative:** Remove the allows; take the existing `NewProject` (or a like struct) as the parameter, or record the ruling the reason text claims.
- **Verification hint:** Count parameters at each location; confirm no `clippy.toml` or `too-many-arguments-threshold` exists in the snapshot.

### [SWEEP_2B-16] `append_on` is a one-caller pass-through with a history comment
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append.rs:L302-L310` (`append_on`)
- **What the code does:** "Preserve the original seal-only entry point for existing callers." The function only calls `append_checked(disk, path, Request::Title(edit), None)`; its one caller is `append_title` (L299). Search: `grep -rn "append_on(" crates` found only L299 and L304.
- **Why it is a fault / suboptimal:** A wrapper that only passes its arguments on, with a comment that records history (`CODE_STANDARD.md` sections 8 and 9); several doc comments elsewhere still name it as the caller (SWEEP_2B-01).
- **Human-idiomatic alternative:** Have `append_title` call `append_checked` directly.
- **Verification hint:** Re-run the search above, excluding the reports folder.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_2B-11] Assertions on unchanged inputs that cannot fail, and an error asserted without its name
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append/grouped/tests.rs:L50` and `L102`; `crates/record/src/session.rs:L280-L289` (`tests::damage`)
- **What the code does:** L50 asserts `start.snapshot().counter == 2` inside the loop, and L102 asserts `start.row(third).is_none()`, but `start` is an immutable local and `plan` takes `&Document` and clones (`grouped.rs:L27`). In `damage`, the append is asserted only `is_err()` (L280, L282), and L283-L289 compares `live.byte_len()` with the file length after a same-length byte flip; a wrongful append would grow both equally, so that comparison passes either way.
- **Why it is a fault / suboptimal:** These lines add no protection (X6: a test that cannot fail is removed). The real claims are carried by other assertions (L49, L92-L101), except in `damage`, where any error, not only the re-inspection refusal (`ChangedElsewhere` from `session.rs:L106-L115`), would pass.
- **Human-idiomatic alternative:** Drop the input assertions; in `damage` assert the refusal name and that the file bytes are unchanged.
- **Verification hint:** Confirm `start` is not `mut` (L35, L84) and `plan` borrows immutably; in `damage`, mutate `commit_group` to append anyway and see that L283-L289 still holds.

### [SWEEP_2B-12] The colour test proves only a round trip of encoder and decoder written side by side
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/publication.rs:L319-L336` (`tests::tagged_colors_retain_all_channels`)
- **What the code does:** It asserts `read_color(&color(c)) == Some(c)` for each colour, and one negative input.
- **Why it is a fault / suboptimal:** Build guide X9: a round trip does not prove the outward step. Swapping the tag numbers 2 and 3 in both `color` (L39-L45) and `read_color` (L62-L63) keeps the test green while changing saved bytes.
- **Human-idiomatic alternative:** Assert the encoded field values (tags) for each colour against written-out expectations.
- **Verification hint:** Plant the swap described and check no assertion in this module fails.

### D18 Happy-path-only coverage

### [SWEEP_2B-15] The unit test of the repeated-opening gate covers four of its six conditions
- **Category:** D18
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/journal.rs:L240-L276` (`repeated_group_requires_each_opening_fact`) against `journal.rs:L174-L183` (`Progress::remaining`)
- **What the code does:** The test flips `captured_len`, `verified_end`, `last_joined` and `first_unapplied`; `remaining` also requires `report.findings.is_empty()` and no asset history, which the test never varies. `grep -rn "remaining" crates/record/tests` found no other direct test.
- **Why it is a fault / suboptimal:** This gate decides whether grouped admission skips the opening checks (SWEEP_2B-05). Dropping either untested condition would leave this test green. Inferred: I could not show a reachable file that has findings yet passes the four tested conditions, so the practical risk is low.
- **Human-idiomatic alternative:** Add the two missing rows to the same table.
- **Verification hint:** Delete `report.findings.is_empty()` from L180 and check whether any test in the crate fails (cannot be checked by reading; the checker can trace `tests/cases/grouped.rs`).

The fail-closed rules of `publication::decode` (`publication.rs:L263-L294`) and `magazine::read` have no negative test inside the record crate; I saw (by `grep` only) negative tests for them in `desktop/src/book/regression.rs` around L517-L523 and L611-L615, a separate workspace. Not filed.

### D19 Orphaned private code and convention drift

### [SWEEP_2B-01] Used-by lists still describe the title-only pilot and name a caller that does not call
- **Category:** D19
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/record/src/append_io.rs:L317` (`commit`, "Used by: `append::append_on`"); `append_io.rs:L2`; `crates/record/src/append.rs:L31` (`split`); `crates/record/src/disk.rs:L17` (`Disk::lock`); `crates/record/src/append_types.rs:L133-L149` (`AppendOutcome::NothingToAdd`, `InspectionOnly`); also `crates/record/src/refusal.rs:L34`, `append.rs:L2`; about 10 lines in all
- **What the code does:** These comments name `append::append_on` as the user. The actual callers are: `commit` at `append.rs:L373` (`Locked::finish`) and `session.rs:L116`; `Disk::lock` at `append.rs:L341` and `session.rs:L28`; `split` at `append.rs:L344`, `trial.rs:L131`, `session.rs:L31`, `append_io.rs:L220`; `NothingToAdd`/`InspectionOnly` built at `append.rs:L370-L371` and `session.rs:L78-L85`; `ChangedElsewhere` raised at `append.rs:L214`, `session.rs:L69`, `L111`, `append_io.rs:L349`. `append_on` (L304-L310) calls none of these directly.
- **Why it is a fault / suboptimal:** H11 is ruled: used-by lists must be true and a tool is to check them; B10a review of changed promises relies on them. After grouped append and `RecordSession` were added, the lists were not updated, so a reviewer changing `commit` or `ChangedElsewhere` is pointed away from the session path, the one that keeps the lock across appends.
- **Human-idiomatic alternative:** Regenerate the used-by lists from real call sites for the append, session and refusal items.
- **Verification hint:** For each cited line, `grep` the named caller and the real callers listed above.

### [SWEEP_2B-07] Two public names for each trial type
- **Category:** D19
- **Severity:** Low
- **Surface:** Private (used by `crates/door` and record's own tests only, by search)
- **Location:** `crates/record/src/lib.rs:L15-L16`
- **What the code does:** `pub use append::trial::{EditBasis as TitleBasis, EditTrial as TitleTrial};` next to `pub use append::trial::{EditBasis, EditTrial, TrialOutcome};`. Door imports both `EditBasis` and `TitleBasis` in one line (`crates/door/src/trial.rs:L7`, grep).
- **Why it is a fault / suboptimal:** `CODE_STANDARD.md` section 7: no re-export mazes; one thing under one name. Readers of door see two types where there is one.
- **Human-idiomatic alternative:** Keep one name and migrate the two users.
- **Verification hint:** `grep -rn "TitleBasis\|TitleTrial" crates desktop` (excluding the reports folder).

### [SWEEP_2B-08] Tests inside source files, in two parallel styles, with hand-made temporary folders
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** bare `#[test]` functions in source modules at `crates/record/src/changes.rs:L203-L221`, `journal.rs:L239-L276`, `inspect/parts.rs:L98-L113`, `publication_session.rs:L415-L446`, `write/staging.rs:L72-L84` (and five more in that file); `#[cfg(test)] mod tests` blocks at `publication.rs:L296-L337`, `session.rs:L146-L293`; separate `src/append/**/tests.rs` and `recovery.rs` files; against `append_io.rs:L383-L385`, which mounts its tests from `../tests/cases/append_io.rs`
- **What the code does:** The crate mixes test code into production files, into test files kept under `src/`, and into `tests/cases/` via `#[path]`. The tests in `session.rs:L192-L200` and `publication_session.rs:L417-L424` build temporary paths by hand from `std::env::temp_dir()`, the process id and the clock, while the others use `crate::cases::Folder`.
- **Why it is a fault / suboptimal:** `CODE_STANDARD.md` section 7: "Tests live in the crate's one test program, not inside source files." Three placements and two temporary-folder helpers; the hand-made paths are not removed if an assertion fails first (both clean up only at the end).
- **Human-idiomatic alternative:** Move the tests to `tests/cases/` through the existing `#[path]` pattern and use `cases::Folder` everywhere.
- **Verification hint:** `grep -n "#\[test\]" -r crates/record/src`.

### [SWEEP_2B-09] Two files over the 400-line limit, and a module mounted under another name
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/append.rs` (418 lines by `wc -l`); `crates/record/src/publication_session.rs` (446 lines); `crates/record/src/session.rs:L295-L296` (`#[path = "publication_session.rs"] pub mod magazine;`)
- **What the code does:** Both files exceed H9 / `CODE_STANDARD.md` section 7 (at most 400 lines, one subject). `publication_session.rs` is reachable only as `magazine`, declared after the test module at the bottom of `session.rs`, and it implements `RecordSession<Tip>` for a different file format (`MAGIC = b"Verity-C11-3\n"`, L13) than the rest of the crate.
- **Why it is a fault / suboptimal:** A gate rule is broken (inferred: H9 is said to be tool-checked; I ran nothing). A reader searching for `magazine` finds no `magazine.rs`.
- **Human-idiomatic alternative:** Split by subject and name the file after its module.
- **Verification hint:** `wc -l` on both files; read `session.rs:L295-L296`.

### [SWEEP_2B-10] The publication files are written in a different style: no item comments or used-by lists, one-letter names
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/src/publication.rs:L13-L217` (helpers `ints`, `numbers`, `ids`, `count`, `index`, `color`, `read_color`, `story`, `frame`, `paragraph`, ... with no doc comments; `pub fn encode`/`decode` L247-L265 with no used-by); `crates/record/src/publication_session.rs:L12-L413`; `crates/record/src/session.rs:L13-L60` (public items with no used-by); `crates/record/src/project/values.rs:L80-L157` (`pagination`, `page` with no comment); `crates/record/src/export.rs:L152-L174` (`//` comments in place of item comments)
- **What the code does:** The rest of the crate gives every item a doc comment with a used-by list and plain-word names; these files use `V`, `C`, `p`, `r`, `n`, `t`, `d` and omit the lists.
- **Why it is a fault / suboptimal:** H11 (ruled) and `CODE_STANDARD.md` sections 3 and 8. A parallel convention inside one crate; the save-format code (`VPUB` envelope, magazine journal) is the code that most needs its promises written down.
- **Human-idiomatic alternative:** Bring these items to the crate's comment and naming form.
- **Verification hint:** Read the cited ranges; compare with any item in `append_io.rs`.

### [SWEEP_2B-17] `journal_full` is never raised; the condition it names surfaces as `working_fault`
- **Category:** D19
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling): a refusal's fixed name
- **Location:** `crates/record/src/refusal.rs:L23-L25` (`RecordRefusal::JournalFull`); `crates/record/src/append_wire.rs:L65-L71` (`next_number`); `crates/record/src/append_io.rs:L331-L333`
- **What the code does:** The variant's comment says "This writer never raises it." When the record number would pass `MAX_NUMBER`, `next_number` returns `None` and `commit` returns `RecordError::checked(WORKING.0, WORKING.1, state)`; `append_wire::body` (L84) and `append::judge` (L271, `.ok_or(WORKING)`) do the same. Search: `JournalFull` appears only in `refusal.rs` and `tests/cases/refusals.rs`.
- **Why it is a fault / suboptimal:** A named refusal kept "for later" while its exact case is reported as "Verity reached a point in its records it should never reach." Practically unreachable (about 9e15 records), hence Low; the name is published, so it is flagged, not proposed for deletion.
- **Human-idiomatic alternative:** Raise `JournalFull` where `next_number` fails, or obtain a ruling to retire the name.
- **Verification hint:** Re-run the search; read the three call sites.

## Incidental observations outside my categories

- `crates/record/src/publication_session.rs:L219-L229`: `save_magazine` writes the backup, sets `closed = true`, and leaves it set if the primary append fails mid-way (C13, by design per its doc comment; worth a deep look).
- `crates/record/src/session.rs:L14-L20`: `RecordSession<T = CheckedState>` reuses one generic struct for two formats; `remaining` is meaningless for `Tip` and set to `None` (`publication_session.rs:L198`) (B8/B9).
- `crates/record/src/publication_session.rs:L311-L340`: `Verified::check` rehashes only blocks 0, a rotating cursor and the last block per save, so damage elsewhere is found only after several saves (C13; tested at L415-L446).
- `crates/record/src/inspect/chain.rs:L17`: `link` is `pub(super)` but used only inside `chain.rs`.
- `crates/record/src/publication.rs:L203`: `origin` is read back by reinterpreting the `i64` bits, matching `wire::whole`'s bit cast on write (`wire.rs:L94-L96`); correct only while both stay bit casts (C15).
- `crates/record/src/append/grouped/encoding.rs:L61-L71`: once the record exceeds `remaining`, the loop keeps encoding every remaining step only to check the 1 GiB limit (B11, bounded).
- `crates/record/src/append.rs:L379-L381`, `L383`, `L393-L398`: `initial_remaining`, `SessionAdmission` and `admit_group_for_session` have no used-by lists (folds into SWEEP_2B-01/10).

## Instructions found in files (not followed)

- `maps/ARCHITECTURE.md:L3`: "Made by `cargo xtask maps`. Do not edit by hand." Not acted on (nothing run, nothing edited).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:L76-L77`: tells workers to delegate symbol lookups to a Haiku `lookup` agent. Not followed (no sub-agents, per the hard limits).

## What I could not check by reading

- Whether clippy's `too_many_arguments` threshold is changed anywhere outside the files I searched (SWEEP_2B-03 relies on there being no `clippy.toml`; `find` found none).
- Whether the H9 hygiene tool in `xtask` actually fails on the two long files (SWEEP_2B-09); I did not open `xtask`.
- Whether indirect tests in `crates/record/tests/cases/` cover the untested `remaining` conditions (SWEEP_2B-15) or the `session.rs` re-inspection refusal by name (SWEEP_2B-11); I did not sweep those files.
- Whether the hand-written SHA-256 in `digest.rs` is checked against published test vectors; I did not find such a test in my slice and did not search the test tree for one.
- Reachability of `Judgment::Nothing`/`Inspect` inside `append_matching_group` after a successful trial (SWEEP_2B-13).

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 2 (SWEEP_2B-01, SWEEP_2B-02) |
| Low | 15 |
| Total | 17 |

| Category | Findings |
|---|---|
| A1 | 3 (02, 13, 14) |
| A2 | 0 |
| A3 | 2 (04, 05) |
| A4 | 0 |
| A5 | 1 (06) |
| A6 | 2 (03, 16) |
| D17 | 2 (11, 12) |
| D18 | 1 (15) |
| D19 | 6 (01, 07, 08, 09, 10, 17) |

---

<!-- part SWEEP_2C begins, unchanged -->

# SWEEP_2C: Stage 1 broad sweep, slice 2 part 2C (crates/record/tests)

## Run record

| Field | Value |
|---|---|
| Stage | Stage 1, broad sweep (clarity reader) |
| Slice | 2C: `crates/record/tests` (test code only), per `/tmp/audit_work/slices/SWEEP_2C.txt` |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in my own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | "Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result." |

Wiring note (read): `crates/record/Cargo.toml` sets `autotests = false`, and `crates/record/src/lib.rs:52-54` mounts `tests/cases.rs` as `mod cases` under `#[cfg(test)]`. Every file in this slice is therefore a submodule of the library's own test target, except `tests/cases/append_io.rs`, which is mounted from `src/append_io.rs:384`.

## Files inspected

### Read in full (all 46 assigned files)
- `crates/record/tests/cases.rs`
- `crates/record/tests/cases/append_io.rs`
- `crates/record/tests/cases/append_limits.rs`
- `crates/record/tests/cases/append_recovery.rs`
- `crates/record/tests/cases/asset_neighbors.rs`
- `crates/record/tests/cases/chain.rs`
- `crates/record/tests/cases/change_replay.rs`
- `crates/record/tests/cases/eof_regression.rs`
- `crates/record/tests/cases/folder.rs`
- `crates/record/tests/cases/grammar_edges.rs`
- `crates/record/tests/cases/grouped.rs`
- `crates/record/tests/cases/header_gap.rs`
- `crates/record/tests/cases/journal_admission.rs`
- `crates/record/tests/cases/journal_read.rs`
- `crates/record/tests/cases/manifest.rs`
- `crates/record/tests/cases/moved_folder.rs`
- `crates/record/tests/cases/open_scan.rs`
- `crates/record/tests/cases/owner_fit.rs`
- `crates/record/tests/cases/physical.rs`
- `crates/record/tests/cases/post_coverage.rs`
- `crates/record/tests/cases/published_bindings.rs`
- `crates/record/tests/cases/read_disk.rs`
- `crates/record/tests/cases/record_limits.rs`
- `crates/record/tests/cases/record_spelling.rs`
- `crates/record/tests/cases/refusals.rs`
- `crates/record/tests/cases/review_cases.rs`
- `crates/record/tests/cases/snapshot_domain.rs`
- `crates/record/tests/cases/storage_faults.rs`
- `crates/record/tests/cases/table.rs`
- `crates/record/tests/cases/title_append.rs`
- `crates/record/tests/cases/title_trial.rs`
- `crates/record/tests/cases/title_vectors.rs`
- `crates/record/tests/deep_cases/mod.rs`
- `crates/record/tests/deep_cases/publication_and_fields.rs`
- `crates/record/tests/folios.rs`
- `crates/record/tests/foundation/examples.rs`
- `crates/record/tests/foundation/mod.rs`
- `crates/record/tests/native_file/assets.rs`
- `crates/record/tests/native_file/diagnostic.rs`
- `crates/record/tests/native_file/expected.rs`
- `crates/record/tests/native_file/mod.rs`
- `crates/record/tests/native_file/publication.rs`
- `crates/record/tests/native_file/reports.rs`
- `crates/record/tests/native_file/support.rs`
- `crates/record/tests/native_file/versions.rs`
- `crates/record/tests/roles.rs`

### Read in part
- None of the assigned files.

### Assigned but not read
- None. Binary fixtures (`.bin`, `.verity`) were not opened, as instructed.

### Other files opened for reference
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_2C.txt` (in full).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md`: lines 26-61 (section 2, taxonomy) only. Section 4 was not opened; I used the finding format restated in COMMON.md.
- `docs/BUILD_GUIDE.md`: lines 398-427 (section 8, record) and 746-815 (sections 19 and 20). Heading list via `grep`.
- `docs/CODE_STANDARD.md`: only the two lines returned by a `grep` for `clippy` (lines 19 and 49). Sections 4 to 9 were **not** read; `maps/ARCHITECTURE.md` was **not** opened.
- Root `Cargo.toml`: the `[workspace.lints]` tables (via `sed -n`).
- `crates/record/Cargo.toml` (in full).
- `crates/record/src/lib.rs` (in full).
- `crates/record/src/append_io.rs`: lines 1-70, plus `grep` for function names.
- `crates/record/src/wire.rs`: lines 350-389 (`search_markers`).
- `crates/record/src/write.rs`: lines 150-333 (`create_on` tail, `recovery`, `Publication::publish`, `failed_link`, `abandon`, `collision`).
- `crates/record/src/write/staging.rs`: lines 1-309.
- `crates/record/src/refusal.rs`: only the `RecordRefusal` enum body via `awk`/`grep` (34 variants counted).
- `xtask/src/gate.rs`: `grep` only (shows `clippy` with `--all-targets` at lines 101-103).
- `crates/document/src`: `grep` for `RefCell|Cell<|Mutex|OnceCell|AtomicU` (no hits) and for `pub fn snapshot` (`document.rs:68`).
- `crates/record/tests/FIXTURES.sha256`: only the four lines returned by a `grep` for fixture names (lines 16, 19, 26, 44).
- `crates/record/src/append/grouped/`: `grep` only, to see whether grouped damage paths are tested there (they are, `recovery.rs:157-159, 304`).

## Findings

### A1 Silent fallbacks and swallowed errors
**None found.** Inspected all 46 files. The one place that turns an error into a plain value is `cases/review_cases.rs:16-23` (`has_expected_state` returns `false` on any `open_file` error). It is a documented X2 choice, and the caller still fails, so it is not a silent pass.

### A2 Redundant defensive checks
**None found** that rise above trivia. Inspected all 46 files. (Example of trivia: `cases.rs:195` compares a byte range just before `cases.rs:196` compares the whole file.)

### A3 Additive patching over reshaping
**None found.** Inspected all 46 files.

### A4 Awkward loops and state flags
**None found.** Inspected all 46 files. The 64-row bitmask matrix in `cases/title_trial.rs:301-341` is deliberate and readable.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_2C-01] The form-one record body is rebuilt by hand in about eleven separate test helpers
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/cases.rs:L108-L131` (`edit_record`); `crates/record/tests/cases/chain.rs:L12-L36` (`edit`); `crates/record/tests/cases/change_replay.rs:L16-L36` (`change_with_metadata`); `crates/record/tests/cases/physical.rs:L8-L22` (`third`); `crates/record/tests/cases/post_coverage.rs:L21-L40` (`File::append`). Six more: `journal_read.rs:L214-L237` (`title_part`), `journal_admission.rs:L48-L62` (`framed`), `snapshot_domain.rs:L24-L54` (`file`), `open_scan.rs:L12-L21` (`version`), `grammar_edges.rs:L259-L280` (`fourth_undo`), `refusals.rs:L285-L297` (inline).
- **What the code does:** Each helper builds the same ten-slot `Group` by hand (form `Whole(1)`, `Bytes(project())`, number, previous seal, kind, maker, time, given list, worked list, content), then frames it with `part(2, &body, fingerprint(&body))`. The project-title `own` group (`Text(title), Text("Ada"), Text("en"), List([])`) is also rebuilt in at least eight places, for example `cases.rs:L109-L116`, `chain.rs:L13-L20`, `change_replay.rs:L86-L93`, `grammar_edges.rs:L50-L57` and `post_coverage.rs:L89-L96`.
- **Why it is a fault / suboptimal:** The record layout is a published save-file shape. A change to it has to be made in about eleven places by hand. I checked the main builders: each copy is also used by at least one row that expects success (for example `physical.rs::third` through `grammar_edges.rs:L78-L86`), so a copy that drifts would most likely turn a positive row red rather than hide a fault. The cost is upkeep, not a hidden false pass. That is why this is Low.
- **Human-idiomatic alternative:** One shared builder in the `cases` root, a small struct with defaults (like `journal_admission.rs::Record` at L10-L17) plus a `frame(previous)` method. Each module overrides only the slots it is testing.
- **Verification hint:** `grep -n "Bytes(project()" crates/record/tests -r` lists the copies. Confirm that each copy has the same slot order as `journal_admission.rs:L49-L60`.

### [SWEEP_2C-02] The same test vectors, fixtures, helpers and request blocks are repeated across modules
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/cases.rs:L140-L178` (`published_sha_vectors`) and `crates/record/tests/foundation/mod.rs:L36-L76` (`sea_four_digest_padding_boundaries`); `crates/record/tests/cases.rs:L35-L66` (`start`) and `crates/record/tests/native_file/expected.rs:L26-L56` (`atlas_start`); `crates/record/tests/cases/append_io.rs:L86-L94` and `crates/record/tests/deep_cases/mod.rs:L50-L60`; hex decoders at `cases.rs:L132-L139` (`hex`), `foundation/mod.rs:L25-L34` (`from_hex`) and `native_file/support.rs:L63-L73` (`digest`).
- **What the code does:** The two SHA tests check the same six inputs (`0..n` for n in 0, 55, 56, 63, 64, 65) against the same six digests. The two Atlas `ProjectStart` builders hold the same values. Both "occupied folder" tests check that `Folder::new` with a reused label gives a distinct directory. The `TitleEdit { expected: crate::open_file(&path).expect(..).report.state_at.expect(..), .. }` block is repeated about nine times, for example at `journal_admission.rs:L268-L279`, `grammar_edges.rs:L343-L354`, `header_gap.rs:L68-L79`, `open_scan.rs:L380-L391` and `refusals.rs:L260-L271`.
- **Why it is a fault / suboptimal:** The duplicates double the number of places to change when a vector or fixture changes. They also count twice toward coverage for one rule (Sea 4, X5), which goes against X1 ("fewer tests doing more").
- **Human-idiomatic alternative:** Keep one SHA vector table and one Atlas start in the `cases` root. Add a `current_head(path)` helper for the repeated `TitleEdit.expected` lookup. Keep one Folder self-test.
- **Verification hint:** Compare the digest strings at `cases.rs:L147-L167` with those at `foundation/mod.rs:L42-L62` (they are identical). Compare the field values at `cases.rs:L37-L64` with those at `expected.rs:L27-L54`.

### A6 Narrating comments and premature ceremony
No separate finding. The one comment that claims more than the code does is filed under D17 as SWEEP_2C-06. Inert lint allows are filed under D19 as SWEEP_2C-09.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_2C-03] Two child-process entry points are registered as tests that pass without asserting anything in a normal run
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/cases/grouped.rs:L247-L270` (`reopened_group_in_another_process`); `crates/record/tests/cases/title_append.rs:L68-L122` (`process_entry`)
- **What the code does:** Each `#[test]` returns at once unless an environment variable is set (`VERITY_GROUP_REOPEN` at grouped.rs:L250-L252; `VERITY_APPEND_TEST_MODE` at title_append.rs:L70-L72). Their real checks run only when a parent test starts the test binary again with `--exact` (grouped.rs:L288-L299; title_append.rs:L52-L66).
- **Why it is a fault / suboptimal:** In the ordinary suite these two tests always pass with no assertion, so the pass count includes two results that prove nothing. X6 says "A test that cannot fail is removed." The parents do require `"1 passed"` in the child's output, so a renamed entry point is caught. That guard is why this is Low.
- **Human-idiomatic alternative:** Mark the entry points `#[ignore]` and have the parent pass `--ignored --exact`, or move them behind one shared harness entry, so they do not show up as passing tests in a normal run.
- **Verification hint:** Read grouped.rs:L250-L252 and title_append.rs:L70-L72. With no environment variable set, each function reaches `return` before any `assert`.

### [SWEEP_2C-04] A "nothing changed" assertion compares a value with an earlier copy of itself
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/foundation/mod.rs:L352-L367` (`representable_broken_values_reach_document_together`)
- **What the code does:** `let before = open_document(fields())...; let previous = before.snapshot();` (L354-L355). The test then builds and diagnoses a separate `bad = fields()` (L356-L365), and ends with `assert_eq!(before.snapshot(), previous);` (L366).
- **Why it is a fault / suboptimal:** `before` is an immutable binding and is never borrowed again, and `diagnoses` consumes the unrelated `bad`. A `grep` of `crates/document/src` found no `Cell`, `RefCell`, `Mutex`, `OnceCell` or atomic type, so `Document` has no interior mutability. The last assertion therefore cannot fail. The test's real check, the `diagnoses` comparison at L365, is sound.
- **Human-idiomatic alternative:** Delete L366, or, if the intent was "a refused import leaves the caller's input alone", compare `bad` before and after the call.
- **Verification hint:** Confirm that nothing between L355 and L366 takes `&mut before` or moves it, and that `Document` (`crates/document/src/document.rs`) holds no interior-mutable field.

### [SWEEP_2C-05] One row of the "never certifies a reconstructed header" table never reaches publication
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/cases/storage_faults.rs:L275-L325` (`uncertain_publication_never_certifies_a_reconstructed_header`)
- **What the code does:** The second row sets `write: FAULT, confirm: FAULT` (L285-L289). The body branches on `before_link = disk.write.is_some()` (L297) and returns early after checking `disk_refused` (L299-L303). So this row never links, never inspects and never reaches the header-certification logic the test is named for.
- **Why it is a fault / suboptimal:** Half of the table checks a different path (staging write failure), and its `confirm: FAULT` has no assertion: by reading `write.rs:L312-L316` the cleanup error is added to the cause text, and this row does not check the cause. The test name overstates what is covered. The added cleanup text is checked elsewhere (`deep_cases/publication_and_fields.rs:L39-L50`), so no rule is left untested. Low.
- **Human-idiomatic alternative:** Move the write-failure row to `a_failed_file_finish_is_rolled_back_before_publication` (L69-L98), or a test of its own, and keep this table to rows that reach link and recovery. Then the body needs no early return.
- **Verification hint:** Trace row 2: `Publication::publish` (`write.rs:L261-L268`) fails at `write_bytes` and goes to `abandon`. `recovery()` (L182) is never called, so the warning assertions at L316-L320 never run for this row.

### [SWEEP_2C-06] The refusal-spelling table does not check that it lists every variant, though its comment says it does
- **Category:** D17
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling): the refusal names and sentences are fixed public spellings.
- **Location:** `crates/record/tests/cases/refusals.rs:L180-L231` (`row`, `fixed_names_and_sentences`)
- **What the code does:** `row()` maps every `RecordRefusal` with an exhaustive `match`, and the comment at L180 says "A new variant requires an explicit row number, checked against ROWS below." The test only walks `ROWS` (L223) and checks `row(member) == index`.
- **Why it is a fault / suboptimal:** If someone adds a variant and gives it the next number (`=> 34`) but no `ROWS` entry, the code compiles and the test passes, so the new variant's fixed name and sentence are never checked. Today the counts match (34 variants in `src/refusal.rs`, 34 rows), so no spelling is unchecked now. The guard is weaker than its comment says.
- **Human-idiomatic alternative:** Add `assert_eq!(ROWS.len(), <variant count>)`, or check that for every index `i` below the variant count, `ROWS[i].0` maps back to `i`. Better still, iterate an `ALL` list kept in the crate.
- **Verification hint:** Add a hypothetical variant with `=> 34` in `row()` and no `ROWS` entry. Nothing in L220-L231 inspects any index that `ROWS` does not list.

### [SWEEP_2C-07] Refusal checks on page roles and docket policy accept any error
- **Category:** D17
- **Severity:** Low
- **Surface:** Private (the save fields they cover are published, but this finding concerns only the tests)
- **Location:** `crates/record/tests/roles.rs:L117-L133` (`refused`), `crates/record/tests/roles.rs:L218-L236` (`roles_legacy_format_and_malformed_extensions`), `crates/record/tests/roles.rs:L99`, `crates/record/tests/folios.rs:L122-L126` (`folios_legacy_scalar_and_unknown_policy_version`)
- **What the code does:** Each refusal is checked with only `assert!(... .is_err())`: `doc.apply(..)`, `Document::open(snapshot)` and `doc.replay(..)` at roles.rs:L118, L131, L132; `open_document(fields)` for seven malformed page-role encodings at L235; and policy version 99 at folios.rs:L126.
- **Why it is a fault / suboptimal:** Any error passes, including one caused by a mistake in building the fixture rather than by the rule the row is meant to test. The rest of the suite names the exact cause, for example `foundation/mod.rs:L169-L186` asserting `InTheWay::Field { row, kind, group, slot }` and `cases.rs:L350-L358`. These rows have weaker assertions than their neighbours. I did not find a concrete case where a wrong error currently hides a fault, so this is Low.
- **Human-idiomatic alternative:** Assert the expected refusal for each row, for example `InTheWay::Field { row: 3, kind: 4, group: FieldGroup::Own, slot: 4 }` or `InTheWay::MalformedField { row: 3 }` for the encodings, and the specific `Refusal` for `apply` and `replay`.
- **Verification hint:** For each bad vector at roles.rs:L219-L225, check whether the error `open_document` returns names page row 3 and the role slot. The current assertion would also pass for an error at another row or slot.

### [SWEEP_2C-08] Some expected values come from the reader's own output
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/cases/change_replay.rs:L69-L74` (`read`); `crates/record/tests/deep_cases/mod.rs:L37-L49` (`start`), used at L312-L341 (`all_actor_kinds_and_nondefault_formats_reopen`) and at `deep_cases/publication_and_fields.rs:L29-L38`
- **What the code does:** `read()` works out the expected `Coverage` from `view.unsupported`, which is what the code under test reported (L69). `deep_cases::start()` builds the creation input by decoding `atlas.bin` with `open_file`, then the test checks that create-and-reopen returns that input.
- **Why it is a fault / suboptimal:** If the reader reports `unsupported` wrongly, the expected coverage in `read()` shifts to match it. Rows that do not assert `.unsupported` themselves (for example L148, L157, L243 and the `published_bindings.rs` rows) are protected only by the state/joined assertions. `deep_cases::start()` makes `all_actor_kinds...` a round trip through the reader's own decoding, which X9 says does not prove the outward step. The byte-exact check against the frozen `atlas.bin` (`cases.rs:L180-L216`, `native_file/publication.rs:L15-L57`) limits the risk, so this is Low.
- **Human-idiomatic alternative:** Pass the expected coverage (or `unsupported`) explicitly in each `read()` call. Build `deep_cases::start()` from literal values, as `native_file/expected.rs::atlas_start` does.
- **Verification hint:** In `change_replay.rs`, list the `read(.., None)` calls whose result's `.unsupported` is never asserted. For each, check whether the only coverage guard is the derived expression at L69-L73.

### D18 Happy-path-only coverage
**None found** as a separate finding. Inspected all 46 files. Refusal, boundary and partial-failure paths are covered thoroughly: byte limits one either side at `record_limits.rs:L12` and `append_limits.rs:L48-L72` and L123; injected short writes, failed truncate, finish and reopen at `append_recovery.rs`; publication faults at `storage_faults.rs`; header bit-flips over all 1,056 bits at `review_cases.rs:L68-L104`; marker straddling at `review_cases.rs:L131-L150`. The weaker refusal assertions are filed under D17 (SWEEP_2C-07).

### D19 Orphaned private code and convention drift

### [SWEEP_2C-09] Redundant or inert lint allowances in test modules
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/cases/header_gap.rs:L3-L6`; `crates/record/tests/cases/record_spelling.rs:L3-L6`; `crates/record/tests/deep_cases/mod.rs:L2-L9`; `crates/record/tests/foundation/mod.rs:L3-L6` and `L11-L14`; `crates/record/tests/cases/title_append.rs:L2-L5` and `L135-L138`
- **What the code does:** The `cases` module root already sets `#![allow(clippy::expect_used)]` and `#![allow(clippy::indexing_slicing)]` (`cases.rs:L3-L10`), and every listed module is mounted under `cases` (`cases.rs:L365-L400`). These modules repeat the same allows with their own reasons. Separately, `title_append.rs:L135-L138` allows `clippy::too_many_arguments` on `check_reopen`, which takes 5 parameters, and `title_append.rs:L2-L5` allows `clippy::result_large_err`, although no function in that module tree returns a `Result` whose error is a `RecordError` (`compare` at `title_trial.rs:L343-L346` only takes such results as arguments).
- **Why it is a fault / suboptimal:** Lint levels are inherited by child modules, so the repeated allows do nothing (read). The `too_many_arguments` and `result_large_err` allows look inert by my reading: clippy's default argument threshold is 7, and I did not run clippy, so this is inferred. Inert allows with written reasons suggest a constraint that does not exist and will not show up as stale, because `allow` (unlike `expect`) never reports itself unused. Sibling modules do not repeat these allows, so the files are inconsistent with each other.
- **Human-idiomatic alternative:** Keep the allows once at the `cases` root, and use `#[expect(...)]` where a narrow exception is really needed, so a stale one is reported.
- **Verification hint:** Confirm that `header_gap`, `record_spelling`, `deep_cases` and `foundation` are declared inside `cases.rs`, and count the parameters at `title_append.rs:L139-L145`.

### [SWEEP_2C-10] The native_file cases add a second diagnostic vocabulary beside the suite's own
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/record/tests/native_file/support.rs:L75-L91` (`InTheWay`, `Notice`); `crates/record/tests/native_file/diagnostic.rs:L5-L23` (`detail`)
- **What the code does:** native_file defines its own enum named `InTheWay`, which shadows `verity_record::InTheWay` and maps seven of its variants to a catch-all `Other`. It also defines a `Notice` struct and adapter functions, and writes its tests as `io::Result` with `with_fixture` and `check_fixture`. Every other module compares `verity_record::InTheWay` values directly (for example `asset_neighbors.rs:L29`, `cases.rs:L243-L246`) and uses `Table` with `expect`.
- **Why it is a fault / suboptimal:** It is a parallel pattern for the same job. The name shadowing makes it easy to import the wrong `InTheWay` in this folder. `Other` erases detail, though by `grep` no assertion currently compares against `InTheWay::Other`, so nothing is hidden today.
- **Human-idiomatic alternative:** Compare `verity_record::FileRefusal` and `InTheWay` directly, as the rest of the suite does, and keep only the fixture-copy helper (`with_fixture`).
- **Verification hint:** `grep -rn "InTheWay::Other" crates/record/tests` returns only the definition and the mapping at `diagnostic.rs:L21`.

## Incidental observations outside my categories
- `crates/record/tests/cases.rs:376-378`: `moved_folder` (Wri 4, Wri 6) runs only on Windows. By my reading, Linux `Cleanup::confirm` (`src/write/staging.rs:173-176`) only syncs the held folder handle and never looks up the path, so the "missing folder never confirms a save" claim is not exercised or enforced on Linux.
- `crates/record/tests/cases/grouped.rs:288-295` and `cases/title_append.rs:53-59`: child test processes are started with `.output()` and no timeout. Compare `eof_regression.rs:47-71`, which does have time limits.
- `crates/record/tests/cases/eof_regression.rs:13-14`: 2 s and 6 s wall-clock limits may give false failures on a heavily loaded machine.
- `crates/record/tests/cases.rs:183-184`: the seeded `.verity-<pid>-0.tmp` collision only means something on Windows. Linux staging uses an unnamed `O_TMPFILE` (`src/write/staging.rs:86-99`).
- `crates/record/tests/cases/append_io.rs:192`: `disk_reports_a_failed_finish` assumes `fsync` on `/dev/null` fails on every `unix` target. That depends on the platform.
- `docs/CODE_STANDARD.md:49` names a `clippy.toml`, but no `clippy.toml` or `.clippy.toml` exists at the snapshot root (`ls -a`).
- `crates/record/tests/cases/journal_read.rs:50-60`: the loop checks only that refusals repeat identically, not their names. The names are checked elsewhere (`native_file/versions.rs:18-22`, `deep_cases/mod.rs:148-168`).

## Instructions found in files (not followed)
None. No file in the slice tells the reader to run, install, fetch, contact, edit or commit anything. The test code does start its own binary as a child process (`grouped.rs:288`, `title_append.rs:53`, `eof_regression.rs:79`). I only read that code and did not run it.

## What I could not check by reading
- Whether `clippy --all-targets` (which `xtask/src/gate.rs:101-103` shows the gate runs) actually flags any test code. For example, unchecked arithmetic such as `owner_fit.rs:47` `report.captured_len - 1337`, `append_recovery.rs:341-342` and `read_disk.rs:110, 135`, under the workspace's `arithmetic_side_effects = "deny"`. Whether the allows in SWEEP_2C-09 are truly inert is likewise inferred, not observed.
- Whether any test passes or fails, how long it takes, and whether the child-process tests behave as described on each platform. Nothing was run.
- Contents of the binary fixtures, and whether `FIXTURES.sha256` matches them.
- Code-standard sections 4 to 9 and `maps/ARCHITECTURE.md`, which I did not read. My D19 judgements rest on the build guide's sections 19 and 20 and on the conventions visible in the suite itself.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 0 |
| Low | 10 |

| Category | Count | IDs |
|---|---|---|
| A1 | 0 | |
| A2 | 0 | |
| A3 | 0 | |
| A4 | 0 | |
| A5 | 2 | SWEEP_2C-01, SWEEP_2C-02 |
| A6 | 0 | |
| D17 | 6 | SWEEP_2C-03, -04, -05, -06, -07, -08 |
| D18 | 0 | |
| D19 | 2 | SWEEP_2C-09, SWEEP_2C-10 |

---

<!-- part SWEEP_2D begins, unchanged -->

# SWEEP_2D: Stage 1 broad sweep, slice 2 part D (crates/door)

## Run record

| Field | Value |
|---|---|
| Stage | 1 (broad sweep, clarity-reader posture) |
| Slice | 2D: all of `crates/door` (source, examples, tests), per `/tmp/audit_work/slices/SWEEP_2D.txt` |
| Model requested by the lead | `opus` |
| Effort requested | `medium` |
| **Model self-reported** | Opus 5.5 (`claude-opus-5-5`), as stated in my own system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 1 was specified for Sonnet 5.5 at medium effort. No Sonnet model was available. By the owner's decision of 2026-12-18 this sweep was run by an Opus worker at medium effort as a substitute. It is not a Sonnet result. |

## Files inspected

### Read in full (all 42 files in the slice list)
- `crates/door/Cargo.toml`
- `crates/door/examples/most_used/choose.rs`
- `crates/door/examples/most_used/main.rs`
- `crates/door/src/confirmation.rs`
- `crates/door/src/decision.rs`
- `crates/door/src/discovery.rs`
- `crates/door/src/draft.rs`
- `crates/door/src/evidence.rs`
- `crates/door/src/group.rs`
- `crates/door/src/lib.rs`
- `crates/door/src/lines.rs`
- `crates/door/src/proposal.rs`
- `crates/door/src/query.rs`
- `crates/door/src/scope.rs`
- `crates/door/src/story.rs`
- `crates/door/src/story/editing.rs`
- `crates/door/src/story/linked.rs`
- `crates/door/src/story/measurement.rs`
- `crates/door/src/story/observed.rs`
- `crates/door/src/story/selection.rs`
- `crates/door/src/trial.rs`
- `crates/door/src/written.rs`
- `crates/door/tests/cases.rs`
- `crates/door/tests/cases/batch.rs`
- `crates/door/tests/cases/builder.rs`
- `crates/door/tests/cases/comparison.rs`
- `crates/door/tests/cases/confirmation.rs`
- `crates/door/tests/cases/decision.rs`
- `crates/door/tests/cases/discovery.rs`
- `crates/door/tests/cases/draft.rs`
- `crates/door/tests/cases/group.rs`
- `crates/door/tests/cases/memory.rs`
- `crates/door/tests/cases/program.rs`
- `crates/door/tests/cases/proposal.rs`
- `crates/door/tests/cases/scope.rs`
- `crates/door/tests/cases/selected.rs`
- `crates/door/tests/cases/story.rs`
- `crates/door/tests/cases/story/bulk.rs`
- `crates/door/tests/cases/story/drift.rs`
- `crates/door/tests/cases/story/placement.rs`
- `crates/door/tests/cases/trial.rs`
- `crates/door/tests/cases/written.rs`

### Read in part
- None.

### Assigned but not read
- None. (Binary fixtures under `crates/door/tests/fixtures/` were not assigned and not opened; `fixtures/README.md` and `construct.txt` were not opened either.)

### Other files opened for reference
- `/tmp/audit_work/briefs/COMMON.md`, `/tmp/audit_work/briefs/STAGE1_SWEEP.md`, `/tmp/audit_work/slices/SWEEP_2D.txt` (in full).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (in full).
- `docs/CODE_STANDARD.md` lines 89–192 (sections 4–9).
- `docs/BUILD_GUIDE.md` lines 746–816 (sections 19 and 20) plus a `grep` for "door".
- `maps/ARCHITECTURE.md` (in full).
- `crates/document/src/story/actions.rs` lines 50–62 (`Draft::headings`), for finding SWEEP_2D-09.
- `crates/document/src/story/session.rs` lines 146–159 (`Session::install_history`), to check whether Door's `install_history` gate was the only gate (it is not; no finding filed).
- Searches only (`grep`, file names and matching lines, no reading of bodies) across `crates/` and `desktop/` for callers of door items; each search is named where it supports a finding.

## Findings

### A1 Silent fallbacks and swallowed errors

### [SWEEP_2D-01] Inspection turns a read refusal into a sink failure after partial output
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/lines.rs:L85-L106` (`Capture::write_state`, called from `Capture::write_inspection` at L55-L59)
- **What the code does:** `write_state` asks for the title and maps any `ReadError` to `fmt::Error` with `.map_err(|_| fmt::Error)?` (L98-L100); if the answer is not `Facts::Title` it silently writes no title line (L101-L104). `write_inspection` documents its error as "Returns output failures" (L52-L53).
- **Why it is a fault / suboptimal:** A Document refusal (e.g. `WorkingFault` from `query::resolve` L75-L78 if the project row is missing) is reported to the caller as a failed sink, after the header and findings lines are already written, and its part, name and thing are lost. Read: the only way the `ask` can fail here is a broken document invariant (the base is `self.revision()` and replay is `AllowPrefix`), so the reach is narrow; inferred: a CLI caller (`crates/cli/src/output.rs:81`, found by grep, not read) would report an I/O-style failure for what is a data fault.
- **Human-idiomatic alternative:** Write a `refused` outcome (the existing `refused` helper, L254) or return the refusal through a typed error, rather than coercing it into `fmt::Error`; treat a non-title fact as the same invariant refusal instead of skipping the line.
- **Verification hint:** Read L95-L105: confirm the `ReadError` value is discarded and that `fmt::Error` is also the sink-failure signal tested in `tests/cases/discovery.rs:L159`.

### [SWEEP_2D-02] `PlaceError::Page` absorbs unrelated causes
- **Category:** A1
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling) — `PlaceError` is a public enum of the `story` module
- **Location:** `crates/door/src/story.rs:L293-L297` (`Story::validate_plan`); `crates/door/src/story/linked.rs:L85` (`Story::hosts`)
- **What the code does:** `validate_plan` maps any `Refusal` from `query::resolve` to `PlaceError::Page` with `.map_err(|_| PlaceError::Page)` and also returns `Page` if the facts are not `Places`. `hosts` returns `PlaceError::Page` when the story has no linked chain (`self.linked.as_ref().ok_or(PlaceError::Page)`).
- **Why it is a fault / suboptimal:** The variant's own doc (story.rs L246) says "Missing page, wrong kind or outside the selected docket". A broken document invariant (`Refusal::WorkingFault` from `locate`, query.rs L252) and "this story is not a linked story" are neither, yet both surface as the same user-facing cause, so a host cannot distinguish a bad plan from misuse of the API or a corrupt state.
- **Human-idiomatic alternative:** Keep the page-level refusals but carry the Document refusal (or a separate variant for "no native chain") instead of erasing it.
- **Verification hint:** Read story.rs L242-L252 (variant docs) against L293-L297 and linked.rs L83-L92.

### [SWEEP_2D-03] Rebuilding a new-project opening discards Document's refusal
- **Category:** A1
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/proposal.rs:L172-L179` (`restart_group`)
- **What the code does:** `Group::new(start.as_ref().clone()).map_err(|_| ReviewError::Inconsistent)?` replaces Document's creation `Refusal` with the generic `Inconsistent`.
- **Why it is a fault / suboptimal:** `Group::new` documents "Preserves Document's creation refusal" (group.rs L121-L122); this caller throws the preserved cause away. Read: the same `ProjectStart` succeeded once, so failure means a changed Document rule or invariant, which is exactly when the cause is needed.
- **Human-idiomatic alternative:** Carry the `Refusal` (e.g. in `ReviewError::Member` with number 0, or a dedicated variant).
- **Verification hint:** Read proposal.rs L174 and group.rs L119-L132.

### A2 Redundant defensive checks

### [SWEEP_2D-04] Self-comparisons and re-checks that cannot fail
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/story.rs:L109-L113` (`Capture::publication_story`); `crates/door/src/story/observed.rs:L91` (`Story::reusable`); `crates/door/src/story/measurement.rs:L46-L47` (`Story::measure_linked`); `crates/door/src/proposal.rs:L209` and `L244` (`rebuild`, `replay`)
- **What the code does:** `publication_story` sets `expected = self.revision()` and then calls `self.check_read(expected, …)`, whose first test is `self.revision() != Some(expected)` (lib.rs L218) — it compares the capture with itself. `reusable` calls `self.read(&self.stamp)`, which checks the story's own stamp against itself. `measure_linked` calls `self.hosts(&edit.expected)` (which runs `self.check`) and then `self.validate_plan(&edit.expected, …)` (which runs `self.check` again). `rebuild` guards `members.get(pos)` after `check_choices` has proved every `through` ≤ member count, and `replay` guards `group.members().last()` immediately after `record` pushed a member.
- **Why it is a fault / suboptimal:** Each branch can never be taken, adds a refusal value a reader must account for (`IncompleteReplay` standing in for "no state", `Inconsistent` for impossible indexes), and suggests a check exists where only the replay half of `check_read` does anything (in `publication_story`).
- **Human-idiomatic alternative:** In `publication_story` call only the replay check; in `reusable` read `self.session.current()` directly; check the stamp once in `measure_linked`; iterate the member slice range directly in `rebuild`.
- **Verification hint:** Read lib.rs L217-L225 against story.rs L109-L113; observed.rs L87-L93 against story.rs L145-L151.

### [SWEEP_2D-05] `Facts` re-matched against `Question` at every consumer
- **Category:** A2
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/decision.rs:L108-L126` (`Decision::use_answer`); `crates/door/src/lines.rs:L138-L142` (`project_lines`); `crates/door/src/lines.rs:L101`; `crates/door/src/story.rs:L295-L297`; `crates/door/examples/most_used/choose.rs:L32-L34, L48-L50`
- **What the code does:** `query::resolve` (query.rs L72-L108) always returns the `Facts` variant matching its `Question`, yet each consumer re-matches the pair and invents a failure for the impossible combinations: `ReadError::Document(Refusal::WorkingFault)` in `use_answer`, `fmt::Error` in `project_lines`, `PlaceError::Page` in `validate_plan`, `Failure::Inconsistent` in the example.
- **Why it is a fault / suboptimal:** Four different invented outcomes for one impossible state; each is untested (grep for `WorkingFault` and `Inconsistent` in `crates/door/tests` finds no assertion) and any of them would mislead if the pairing ever broke.
- **Human-idiomatic alternative:** Give each question its own typed answer accessor (or let `resolve` return a per-question type) so the pairing is enforced once, where it is created.
- **Verification hint:** Confirm every `Question` arm in query.rs L74-L107 returns exactly one `Facts` variant, then read the four consumer sites.

### A3 Additive patching over reshaping

### [SWEEP_2D-06] Size-specific indexed fast paths bolted onto each query
- **Category:** A3
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/query.rs:L81-L86` (Locate, one page), `L99-L104` (AssetSources, one asset), `L146-L165` (`count_users`, two or more formats), `L182-L192` (`visit_users`, one format)
- **What the code does:** Each read has a general walk plus one or two `Pages::Indexed` branches keyed on the subject count (`== 1`, `2..`, `0..=1`).
- **Why it is a fault / suboptimal:** Every branch must produce the same facts and the same refusals as the walk; the split is by count rather than by representation, so adding a query means adding another pair of special cases. Read: `batch.rs` and `decision.rs` compare indexed and walked answers for several cases, which limits the risk.
- **Human-idiomatic alternative:** One function per representation (walk vs index) with the count decision inside the index path, or a single index method that accepts a set.
- **Verification hint:** Read the four sites and `tests/cases/batch.rs:L10-L54` and `L237-L265`.

### A4 Awkward loops and state flags

### [SWEEP_2D-07] Clever constructs where a plain form reads directly
- **Category:** A4
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/story/selection.rs:L130-L136` (`Selection::paragraph_indices`: stateful `filter(move |&i| last.replace(i) != Some(i))`), `L78-L80` (`overlap`: one-line `matches!` guard with four comparisons); `crates/door/src/draft.rs:L189-L193` (`Draft::made`: `ends.get(..=member).and_then(|ends| ends.last_chunk())`); `crates/door/src/story/measurement.rs:L82` (`while rows.next_if(...).is_some() {}`); `crates/door/src/written.rs:L63` (`!matches!(text.len(), 0..=MAX_BYTES)`)
- **What the code does:** Each expresses a simple idea (dedupe sorted indices; adjacent-range overlap; read two neighbouring offsets; skip rows of room `i`; length limit) through a construct the reader has to decode.
- **Why it is a fault / suboptimal:** CODE_STANDARD §9 ("If a reviewer has to stop and work it out, it is rewritten") and §5 ("Conditions are written in the positive"). `paragraph_indices` silently depends on the ranges being sorted, which only `select` guarantees.
- **Human-idiomatic alternative:** `dedup` over a collected list or an explicit `last` loop; a named helper for "touches"; `ends.get(member - 1)`/`ends.get(member)` via `checked_sub`; `text.len() > MAX_BYTES`.
- **Verification hint:** Read the five sites.

### A5 Re-invented helpers and copy-pasted blocks

### [SWEEP_2D-08] "Identities made by these writes" written twice
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/evidence.rs:L152-L161` (`Evidence::creations`) and `crates/door/src/draft.rs:L337-L342` (`created_id`)
- **What the code does:** Both map `Write::Made(row) => Some(row.id)` and every other variant to `None`.
- **Why it is a fault / suboptimal:** Proposal reconstruction pairs `offered.creations()` with the rebuilt member's creations (proposal.rs L245-L252), while draft references use `created_id`; two definitions of the same fact can drift (e.g. if a new write kind allocates an identity).
- **Human-idiomatic alternative:** One `pub(super)` helper used by both.
- **Verification hint:** Diff the two match bodies.

### [SWEEP_2D-09] Heading observation is captured one way and checked another way
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/story/observed.rs:L42-L48` (`Dependency::capture`, `Headings` arm) versus `L60-L63` (`Fact::matches`, `Headings` arm)
- **What the code does:** Capture filters paragraphs with `matches!(p.role(), super::Role::Heading(_))`; the check compares against `v.headings()`, which is Document's `Draft::headings` (read at `crates/document/src/story/actions.rs:L50-L55`: a `filter_map` on `Role::Heading`).
- **Why it is a fault / suboptimal:** Today the two agree. If `Draft::headings` ever changes its definition, a headings observation would never be reusable (or be wrongly reusable) with no compile error.
- **Human-idiomatic alternative:** Capture with `v.headings().map(...)` so one definition serves both sides.
- **Verification hint:** Read both arms and `actions.rs:L50-L55`.

### [SWEEP_2D-10] Test support helpers copied per file
- **Category:** A5
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/tests/cases/confirmation.rs:L7-L9`, `draft.rs:L23-L25`, `trial.rs:L7-L9`, `story.rs:L7-L9` (four identical `ok` helpers), `decision.rs:L7-L9` (`read`, same body); temp-file creation in `confirmation.rs:L56-L75` (`CopyOfAtlas`, cleaned up on drop) re-done inline at `proposal.rs:L268-L276` and `trial.rs:L197-L205`
- **What the code does:** The error-to-`String` helper exists four times plus a variant; `cases.rs`, `batch.rs`, `scope.rs`, `discovery.rs` and `written.rs` repeat `.map_err(|e| format!("{e:?}"))` inline instead. The inline temp-file blocks remove the file only after a successful write, unlike `CopyOfAtlas`.
- **Why it is a fault / suboptimal:** Upkeep cost; and the inline temp-file copies leak a pid-named file if `write_all` fails, so a later run reusing the pid would fail at `create_new` (BUILD_GUIDE X5: "no fixed temporary names").
- **Human-idiomatic alternative:** One `ok` in `cases.rs`, re-exported to sub-modules; reuse `CopyOfAtlas` (or a general temp copy with drop cleanup).
- **Verification hint:** `grep -n "fn ok<" crates/door/tests -r`; read proposal.rs L268-L276.

### A6 Narrating comments and premature ceremony

### [SWEEP_2D-11] Used-by lists that are false or stale
- **Category:** A6
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/lib.rs:L5` (crate comment "Used by: the Door integration cases."); `crates/door/src/lib.rs:L216` (`check_read`: "Used by: `Capture::ask` and `Capture::docket_view`."); `crates/door/src/query.rs:L2` and `L71` ("Used by: `Capture::ask`."); `crates/door/src/group.rs:L21` ("future Record comparison")
- **What the code does:** The crate is depended on by `crates/cli`, `crates/window` and `desktop` (grep of `Cargo.toml` files for `verity-door`). `check_read` is called from nine places (grep: decision.rs L70/L98, lines.rs L42, draft.rs L134, scope.rs L69, story.rs L89/L112, lib.rs L238/L254). `query::resolve` is also called from draft.rs L236 and story.rs L293.
- **Why it is a fault / suboptimal:** BUILD_GUIDE H11 (ruled) makes used-by lists a promise a tool checks; these are wrong, so a reader changing `check_read` or `resolve` would under-estimate the callers. "future" is a code-for-later note (§8, §9).
- **Human-idiomatic alternative:** Correct the lists; drop "future".
- **Verification hint:** `grep -rn "check_read\|query::resolve" crates/door/src`.

### B7–C16
Not assigned to this stage.

### D17 Implementation-mirroring and tautological tests

### [SWEEP_2D-12] Saved-menu selection test derives its expected document from the commands under test
- **Category:** D17
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/door/tests/cases/selected.rs:L9-L48` (`grouped_saved_menu_rebinds_creations_and_keeps_only_selected_effects`, main assertion L39-L43; helper `apply_members` L81-L93)
- **What the code does:** For each pick mask it builds `expected = apply_members(trial.state.document.clone(), preview.members())` — applying the rebuilt preview's own commands — and asserts it equals replaying Record's trial writes (L39-L43). The commands in `preview.members()` are the output of `rebind`/`replay` (proposal.rs L232-L332), the behaviour the test name claims to prove.
- **Why it is a fault / suboptimal:** If `rebind` bound a link to the wrong earlier creation, or if `rebuild` included an unselected member, both sides would use the same wrong commands and the assertion would still pass; Record computes its writes from those same commands. The only independent checks in the loop are the error/ok split (L23-L26, itself only `is_err()`), `NothingToAdd` at mask 0 (L32-L35) and the count 16 (L45). Read: rebinding on the saved path is checked independently only for one import case (`proposal.rs:L225-L284`) and one mask (`selected.rs:L156-L190`); the per-mask independent check `check_menu_links` (`proposal.rs:L332-L370`) runs only on the new-project path.
- **Human-idiomatic alternative:** Compute the expected subjects per mask independently of the rebuilt commands, as `check_menu_links` does, or as `selected_effects` in the same file (L138-L153) does from the original offered commands and the picks.
- **Verification hint:** Plant a fault in `rebind` (e.g. bind `LinkFormat`'s format to any other format present at opening or created earlier) and trace by reading whether L39-L43 can still be equal; it can, because both sides apply `preview.members()`.

### [SWEEP_2D-13] Mirror and weakened assertions
- **Category:** D17
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/tests/cases/discovery.rs:L14-L17`; `crates/door/tests/cases/selected.rs:L23-L26`
- **What the code does:** The first asserts `capture.operations().map(|op| op.name) == Capture::PROJECT_READ_NAMES`; both sides are built from the same constants `INSPECT` and `written::KIND` (discovery.rs src L39, L55, L62-L71), so it cannot fail except by reordering. The second asserts only `picked.is_err()` for refused masks, where `proposal.rs:L296-L311` asserts the exact `MissingCreator`/`MissingChoice` for the same menu on a new project.
- **Why it is a fault / suboptimal:** The first adds no evidence (the literal checks at L19-L20 do the real work); the second would pass if the saved path refused for the wrong reason (e.g. `WrongOpening` or `Base`).
- **Human-idiomatic alternative:** Drop the mirror assertion; assert the exact error variant on the saved path.
- **Verification hint:** Read src/discovery.rs L50-L73 and the two test sites.

### D18 Happy-path-only coverage

### [SWEEP_2D-14] Linked-story measurement and its refusals have no test in Door's test program
- **Category:** D18
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/door/src/story/measurement.rs:L40-L101` (`Story::measure_linked`, `collect`, and `Measurement::require_progress` L27-L32); with `crates/door/src/story/linked.rs:L26-L58` (`Chain::resolve`, `Chain::check`)
- **What the code does:** `measure_linked` computes per-paragraph byte offsets with an extra unit per paragraph (L52-L60), assigns rows to frames, skips unused frames (`if at == end { continue; }` L85-L87), merges consecutive frames on the same page by popping the previous end (L92-L96), and refuses with `NoProgress` (L28-L30) or `Layout(Range)` (L58, L91). `Chain::resolve` refuses an empty chain, a non-story generator and a chain spanning dockets (L27-L43); `Chain::check` refuses a plan whose keys or pages differ (L47-L57).
- **Why it is a fault / suboptimal:** A search of the whole snapshot for `measure_linked`, `linked_story`, `require_progress` and `.hosts(` finds callers only in `desktop/src/book/native/linked.rs`, `desktop/src/book/native/linked/measurement.rs` and `desktop/src/book/regression.rs` (not opened); none in `crates/door/tests`. The offset arithmetic, the page-merge rule and every refusal here are therefore unexercised by the crate's own gate (`desktop/` is a separate workspace). BUILD_GUIDE X3 and §7 of the code standard put a crate's tests in its one test program.
- **Human-idiomatic alternative:** Add cases to `tests/cases/story/placement.rs` with the stand-in engine: a two-frame chain on one page (merge), an unused trailing frame (zero-length range), a blocked chain (`NoProgress`), a plan with a wrong key order (`Page`), and a generator in the wrong kind or across dockets.
- **Verification hint:** `grep -rn "measure_linked\|linked_story\|require_progress" /tmp/audit_snapshot.pmcLC4 --include=*.rs` and confirm no hit under `crates/door/tests`.

### [SWEEP_2D-15] Agreement and binding refusals on the trial and confirmation path are never asserted
- **Category:** D18
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/confirmation.rs:L46` (`GroupTrialError::Destination`) and `L76` (`DifferentEffects`); `crates/door/src/trial.rs:L70-L77` (`TitleTrialError::DifferentWrites`); `crates/door/src/proposal.rs:L117-L119` (`ReviewError::Inconsistent` when a full selection differs from the offer)
- **What the code does:** These are the refusals that stop a save when the reviewed effects and the judged effects disagree, or when the destination cannot be bound.
- **Why it is a fault / suboptimal:** `grep -rn "DifferentEffects\|DifferentWrites\|Destination\|Inconsistent" crates/door/tests crates/cli crates/window` finds no assertion. Read: the positive confirmation tests would catch a door-side fault that passes the wrong writes (Record would refuse and the `Accepted` assertions would fail), so the gap is bounded; but no planted fault in the mapping of these refusals would be caught (BUILD_GUIDE X6).
- **Human-idiomatic alternative:** Unit-style cases in `comparison.rs` (which already reaches private trial code) for `DifferentWrites`; a case where `std::path::absolute` fails (empty path) for `Destination`.
- **Verification hint:** Run the grep above.

### D19 Orphaned private code and convention drift

### [SWEEP_2D-16] Rebind arms for commands no Door path can record
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/proposal.rs:L292` (`SetPagination`), `L301-L304` (`AttachFrame`), `L306-L316` (`SetPageRole`) in `rebind`
- **What the code does:** `rebind` carries identity-rebinding logic for three `Change` variants.
- **Why it is a fault / suboptimal:** A `Member` is created only in `Group::record` (group.rs L169-L178), which is reached only from `Group::apply` via `DraftChange` (group.rs L162-L165) and from proposal replay of an earlier member (proposal.rs L239). `DraftChange` (draft.rs L54-L87) has no variant translating to these three commands; `grep -rn "SetPagination\|AttachFrame\|SetPageRole" crates/door` finds only these arms. They are code for later (§9) that no test can reach; `AddAsset` beside them is already refused (L329).
- **Human-idiomatic alternative:** Refuse the unreachable variants as `AddAsset` is refused, and add the binding logic when a `DraftChange` can produce them.
- **Verification hint:** Run the grep; read draft.rs L300-L332 to confirm no translation yields these variants.

### [SWEEP_2D-17] Story module drops the ruled used-by lists and file order
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/story.rs:L51, L55, L83, L103, L141, L156, L166` (and 34 more public items listed by the search below, all in `src/story.rs` and `src/story/*.rs`); `crates/door/src/lib.rs:L140-L143` (`Capture::publication_base`); module declarations mid-file at `story.rs:L192-L199` and `L236-L238`
- **What the code does:** A search for `pub fn|struct|enum|mod|type|const` items whose preceding doc block lacks "Used by" returns 42 items: 41 in the story module, plus `publication_base`. Every other Door source file has a used-by line on every public item. `story.rs` also interleaves `mod`/`pub use` with `impl` blocks; `linked.rs` and `measurement.rs` file comments have no used-by line.
- **Why it is a fault / suboptimal:** BUILD_GUIDE H11 is ruled ("Every public item has a comment and a used-by list"); CODE_STANDARD §7 fixes the order inside a file. The story module is the only part of Door that drifts, which suggests it was added without the same review.
- **Human-idiomatic alternative:** Add the lists (the owner writes these comments, per H11) and move module declarations and re-exports to the top.
- **Verification hint:** an `awk` pass over `crates/door/src/**/*.rs` printing public items whose `///` block lacks "Used by" (the search I ran); expect 42 hits, 41 under `story`.

### [SWEEP_2D-18] Two patterns for building the subject set from caller input
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/scope.rs:L144-L146` (`DocketView::allowed`) versus `crates/door/src/query.rs:L214` (`selected`)
- **What the code does:** `allowed` builds the `BTreeSet` by `BTreeSet::new()` then `extend`, with the comment "Insert as we go. Sorting a copy can double memory for repeated subjects." `selected`, which handles the same kind of caller list for project reads, uses `ids.iter().copied().collect()`.
- **Why it is a fault / suboptimal:** If the stated memory reason holds (inferred, not checked by reading std: `collect` into a `BTreeSet` buffers and sorts first), it applies equally to project reads, where a written request may hold millions of ids (`tests/cases/discovery.rs:L193-L212` builds 3,947,578). If it does not hold, the comment is wrong. Either way the two paths disagree.
- **Human-idiomatic alternative:** One helper for "distinct subjects from a caller list", used by both.
- **Verification hint:** Read both sites.

### [SWEEP_2D-19] "Public boundary" cases are compiled inside the crate
- **Category:** D19
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/lib.rs:L301-L306` (`extern crate self as verity_door; #[path = "../tests/cases.rs"] mod cases;`), `crates/door/Cargo.toml:L2-L3` (`autotests = false`), `crates/door/tests/cases.rs:L1`
- **What the code does:** The integration cases, whose header says "Native project and docket reads through the public Door boundary", are compiled as a child module of the library, so every crate-private item is in scope for them.
- **Why it is a fault / suboptimal:** A case can start relying on a private item (e.g. `crate::query::resolve`) without any compile error, so the tests no longer prove the public interface; and items used only by tests do not show as dead under the test build. Read: the Cargo comment says this is deliberate ("Compile the public cases and private evidence checks together"), so this is a cost of a chosen shape, not an accident.
- **Human-idiomatic alternative:** Keep the private checks (`memory.rs`, `comparison.rs`) as in-crate tests and compile the public cases as a real integration test target, which BUILD_GUIDE X3 still permits as the one test program if the private checks move into it through a `#[cfg(test)]` re-export.
- **Verification hint:** Read the three sites; check whether any case under `tests/cases/` other than `memory.rs` and `comparison.rs` names a `crate::` path (`comparison.rs` L21 and `memory.rs` L91, L101 do, by design).

## Incidental observations outside my categories
- `crates/door/src/story.rs:103` — `publication_story` stamps the capture's revision on a story built from a caller-supplied `Document` that is never compared with the capture (B8/C16).
- `crates/door/src/draft.rs:318` — `DraftChange::AddDocket` passes the identities inside `DocketFacts.pagination` through without the `DraftItem` ownership check every other reference gets (C16), while `proposal.rs:293` rebinds them.
- `crates/door/examples/most_used/main.rs:35` — "no applied state" is reported as `IncompleteReplay`.
- `crates/door/tests/cases.rs:43`, `crates/door/tests/cases/comparison.rs:22`, `crates/door/tests/cases/memory.rs:102` — tests read another crate's fixtures through cwd-relative `../record/tests/fixtures` paths.
- `crates/door/src/lines.rs:278` — the 1024-byte echo limit is an unnamed number while the request limit is the named `MAX_BYTES` (written.rs:11).
- `crates/door/src/query.rs:214` — `selected` builds the whole subject set from an untrusted list before validating any id (C14).
- `crates/door/src/draft.rs:277` — `done` saturates, and `WorkingState` equality relies on it (C15; not reachable in practice).
- `crates/door/src/trial.rs:14` and `:100` — `TitleTrialError` and `GroupTrialError` repeat `Unsaved`, `UnsupportedInput` and `Record` variants (B9/B12).

## Instructions found in files (not followed)
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:116` tells the auditor to "verify with `git status`". Not followed: no git (owner's hard limit).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:77` tells workers to delegate symbol lookups to a Haiku `lookup` agent. Not followed: no sub-workers.
- `maps/ARCHITECTURE.md:3` says "Made by `cargo xtask maps`. Do not edit by hand." Descriptive; nothing run or edited.

## What I could not check by reading
- Whether any `desktop/` test exercises `measure_linked`, `linked_story` or `publication_story` (SWEEP_2D-14): I searched names only and did not open `desktop/`.
- The memory behaviour of `BTreeSet`'s `FromIterator` in std (SWEEP_2D-18): inferred, not read.
- Whether `crates/cli` maps `fmt::Error` from `write_inspection` to an I/O failure (SWEEP_2D-01): I saw only the call site by grep.
- Whether the Record crate's `append_matching_group` can ever return `None` for a reviewed group with an unchanged seal and report (SWEEP_2D-15); Record source was not opened.
- Runtime behaviour of any test: nothing was compiled or run.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 2 |
| Low | 17 |
| **Total** | **19** |

| Category | Count | IDs |
|---|---|---|
| A1 | 3 | 01, 02, 03 |
| A2 | 2 | 04, 05 |
| A3 | 1 | 06 |
| A4 | 1 | 07 |
| A5 | 3 | 08, 09, 10 |
| A6 | 1 | 11 |
| D17 | 2 | 12 (Medium), 13 |
| D18 | 2 | 14 (Medium), 15 |
| D19 | 4 | 16, 17, 18, 19 |
