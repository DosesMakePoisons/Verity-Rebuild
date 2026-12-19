# DEEP_CORE_C: Stage 2 deep system and correctness audit, crates/door/src and crates/door/examples

## Run record

| Item | Value |
|---|---|
| Stage | 2, deep system and correctness audit (B7 to B12, C13 to C16) |
| Slice | `crates/door/src` and `crates/door/examples` (list: `/tmp/audit_work/slices/DEEP_CORE_C.txt`, 21 files) |
| Model requested by the lead | opus |
| Effort requested | high |
| Model self-reported | Opus 5.5 (`claude-opus-5-5`), as stated in this worker's system prompt |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |
| Disclosure | Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number. |

## Files inspected

**Read in full (all 21 slice files):**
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

**Read in part:** none of the slice files.

**Assigned but not read:** none.

**Other files opened for reference:**
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md` (full), `docs/CODE_STANDARD.md` (full), `maps/ARCHITECTURE.md` (full)
- `docs/BUILD_GUIDE.md`: heading list, section 3 (L196-L216), sections 8 and 9 (L398-L459), section 12 (L541-L579)
- `crates/document/src/change.rs` (full)
- `crates/document/src/story/session.rs` (full)
- `crates/document/src/model.rs` (L110-L240)
- `crates/document/src/publication.rs` (L90-L115, L226-L269)
- `crates/document/src/document.rs` (L14-L34), `crates/document/src/counts.rs` (L1-L30), `crates/document/src/validation.rs` (L145-L160), `crates/document/src/rows.rs` (grep hits only), `crates/document/src/pagination.rs` (grep hits L151-L169), `crates/document/src/story/source.rs` (L15-L22), `crates/document/src/story/actions.rs` (L50-L62)
- `crates/record/src/append/trial.rs` (full)
- `crates/record/src/append.rs` (grep hits: L17, L56-L59, L130-L168, L208-L231)
- `crates/record/src/inspect.rs` (L216-L246, grep hits L27, L101-L115), `crates/record/src/types.rs` (L89-L104, L203-L229)
- `crates/text-seam/src/cache.rs` (full), `crates/text-seam/src/flow.rs` (L124-L126, L225-L227)
- `crates/placement/src/placed.rs` (L267-L296), `crates/placement/src/lib.rs` (L137-L139, L178)
- `crates/door/tests/cases/story/placement.rs` (L60-L130), directory listing of `crates/door/tests`
- `desktop/src/editor/publication.rs` (L15-L70), `desktop/src/editor/binding.rs` (L15-L45), `desktop/src/book/native.rs` (L85-L130), `desktop/src/editor/long.rs` (L210-L230), `desktop/src/main.rs` (L70-L100), `desktop/src/font/composition.rs` (grep hit L169-L173)

## Findings

### B7 Pass-through layer soup

**None found.** Inspected: `lib.rs`, `decision.rs`, `group.rs`, `evidence.rs`, `story.rs`, `story/*.rs`, `lines.rs`, `written.rs`. The forwarding methods (`Member::writes`/`visit_writes`/`matches_writes`, `View::measure`/`spacing`/`flow`) each sit on a privacy boundary (private `Evidence`, private story `Draft`), so they own an invariant.

### B8 Shadow state instead of derived state

Check of the 2026-12-15 `OnceLock` ruling (read): `ProjectWrite::expanded` (`evidence.rs:L92-L97`) is derived only from `earlier` and `new`; `PartialEq` ignores it (`evidence.rs:L101-L106`); admission comparison `Evidence::matches` ignores it (`evidence.rs:L141-L148`); replay (`proposal.rs` `rebind`) and saved bytes (`trial.rs:L163` sends only commands) never read it. The `OnceLock` itself meets the condition. The ruling's "no other use of interior mutability" clause is not met: see DEEP_CORE_C-01.

### [DEEP_CORE_C-01] Story holds a Mutex-backed composition cache that a trial run overwrites
- **Category:** B8
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/door/src/story.rs:L272-L281` (`Story::trial_place`), with the field at `crates/door/src/story.rs:L67` (`Story::cache`)
- **What the code does:** `Story` owns `cache: placement::Cache<'a>` (L67), created at L133; `placement::Cache` is `verity_text_seam::Cache` (`crates/placement/src/lib.rs:L178`), defined as `Mutex<Option<Arc<Snapshot<'doc>>>>` (`crates/text-seam/src/cache.rs:L30`). `trial_place(&self, edit, ..)` calls `plan.place_cached(edit.draft(), engine, &self.cache)` (L279), and `Cache::compose` replaces the single snapshot with a clone of whatever draft it was given when both tokens are present (`cache.rs:L98-L113`).
- **Why it is a fault / suboptimal:** Code standard section 4 forbids interior mutability in the core without a ruling, and the 2026-12-15 ruling covers only the per-member `OnceLock` and says "No other use of interior mutability is covered". Door mutates shared state through `&self` here. The effect is observable: a trial of a proposed edit (which the Plan's own doc says does not accept or change history) evicts the accepted draft's composition, keeps a clone of the proposed draft alive after the `Plan` is dropped, and makes the next `place` of the current draft take the incremental path from the proposal's snapshot instead of the exact-hit path (`cache.rs:L72-L80`). The door's other trial, `measure_linked`, deliberately avoids the cache ("No edits, cache updates", `story/measurement.rs:L1`, `plan.place(...)` at L48-L50), so the two trial paths disagree about whether a trial may touch story state.
- **Human-idiomatic alternative:** Either obtain an owner ruling for the text-seam cache inside Door, or keep trials cold like `measure_linked` (no cache argument) so only accepted versions enter the story's cache.
- **Verification hint:** With an engine whose `cache_token()` is `Some` (desktop's font engine, `desktop/src/font/composition.rs:L169`) and a `placement::Plan` (whose `geometry_token()` is `Some`, `crates/placement/src/lib.rs:L137-L139`): `story.place(&stamp, &plan, &engine)` stores the current draft; `story.trial_place(&edit, &plan, &engine)` reaches `cache.rs:L109-L112` and stores `edit.draft()`; a following `story.place(&stamp, ..)` no longer satisfies `same_text` at `cache.rs:L72` and recomposes. The existing door test (`crates/door/tests/cases/story/placement.rs:L64-L122`) uses `StandIn`, whose default `cache_token()` is `None` (`crates/text-seam/src/flow.rs:L124-L126`), so it never exercises this write.

### [DEEP_CORE_C-02] Door's story epoch is a hand-synchronised copy of the session's revision token
- **Category:** B8
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/door/src/story/editing.rs:L78-L83` (`Story::advance`), with the token at `crates/door/src/story.rs:L43-L47` (`Stamp::epoch`)
- **What the code does:** Door keeps `Stamp::epoch: Arc<()>` and replaces it in `advance(changed)` only when the caller passes `true`. Each mutator passes the boolean the session returned (`accept` L57-L61, `undo` L65-L69, `redo` L73-L77), or `true` (`install_history` L148). `reserve_fragments` (L125-L130) copies the session's own condition `floor > fragment_floor` before calling `session.reserve_fragments`, which returns nothing and bumps its private `revision` under the same condition (`crates/document/src/story/session.rs:L133-L137`).
- **Why it is a fault / suboptimal:** The session already holds the authoritative version token (`session.rs:L25`, replaced at L77, L89, L100, L136, L157). Door cannot read it, so it keeps a second token that must be advanced in lock-step by every Door mutator. The Door token is load-bearing: `Story::replace`, `role_selected` and `format_selected` build plans from `Selection` coordinates after checking only the Door epoch (`editing.rs:L34`, L44-L53, L90-L116); `Session::preview` takes no expected revision and binds the resulting `Review` to the session's current revision (`session.rs:L50-L62`), so the session's own `accept` check cannot detect stale selection coordinates. Today every path is in step (read), but any new session method that changes text without returning a change flag, or any condition copied wrongly as in `reserve_fragments`, would let stale byte positions be applied to new text.
- **Human-idiomatic alternative:** Have the session expose its revision token (or return it from each mutator) and let `Stamp` hold that token, so freshness is derived from one source instead of mirrored.
- **Verification hint:** Confirm that `Story::check` (`story.rs:L145-L151`) compares only `Stamp::epoch`, that `Session::preview` (`session.rs:L50-L62`) performs no revision check, and that `editing.rs:L126` duplicates `session.rs:L134`. Scenario for the hazard: a session mutator that changes `current` but whose Door wrapper does not call `advance(true)` leaves an old `Selection` passing `Story::replace`, and `Session::accept` then installs the edit because `review.expected` is the current revision.

### B9 Boolean soup instead of state machines or enums

### [DEEP_CORE_C-03] `Story::history` picks its mode with a bool parameter
- **Category:** B9
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/story/editing.rs:L131-L134` (`Story::history`)
- **What the code does:** `pub fn history(&self, redo: bool)` returns undone versions when `true` and earlier versions when `false`, forwarding the flag to `Session::history`.
- **Why it is a fault / suboptimal:** Code standard section 3: "A public parameter that picks a mode is a named enum, not a `bool`." A call site reads `history(true)` with no hint of which stack it gets.
- **Human-idiomatic alternative:** Two methods (`past()`, `undone()`) or a two-variant enum.
- **Verification hint:** Read the signature at L132 against `docs/CODE_STANDARD.md:L79-L80`.

### [DEEP_CORE_C-04] Proposal selection is a parallel `&[bool]` checked only by length
- **Category:** B9
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/proposal.rs:L106-L121` (`Proposal::select`)
- **What the code does:** `select` takes `selected: &[bool]` that must line up index by index with `self.choices`; agreement is enforced at run time by `selected.len() != self.choices.len()` returning `SelectionLength` (L112-L114), and `rebuild`/`check_required` index into the parallel slice (L201, L220).
- **Why it is a fault / suboptimal:** A parallel boolean array makes a mismatched length representable and turns a type fact into a refusal variant (`ReviewError::SelectionLength`). A set of chosen one-based choice numbers (validated against `choices.len()`) states the request directly.
- **Human-idiomatic alternative:** Accept the chosen choice numbers (for example a sorted list or `BTreeSet<usize>`), validated once.
- **Verification hint:** Call `select(None, &[], &[true])` on a two-choice proposal: `SelectionLength` (L113).

### B10 Inverted hourglass splitting

**None found.** Inspected all slice files; the longest functions (`proposal.rs` `rebind`, `story/measurement.rs` `measure_linked`, `lines.rs` `refused`) are flat and single-purpose.

### B11 Suboptimal primitives and hot-path waste

**None found.** Inspected: `query.rs`, `scope.rs`, `draft.rs`, `group.rs`, `proposal.rs`, `story.rs`, `story/*.rs`, `evidence.rs`. Lookups use `BTreeSet`/`BTreeMap`; `offered_item`'s linear search (`proposal.rs:L263-L265`) runs only on failure; `Document` clones in `publication_story` are cheap because rows and counts are persistent `Arc` trees (`crates/document/src/rows.rs`, `counts.rs:L1-L15`, read).

### B12 Boundary re-conversion and ambiguous returns

### [DEEP_CORE_C-05] Inspection output turns a Document refusal into a sink failure
- **Category:** B12
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/lines.rs:L98-L100` (`Capture::write_state`)
- **What the code does:** `self.ask(base, Replay::AllowPrefix, Question::Title).map_err(|_| fmt::Error)?` discards the `ReadError` and returns `fmt::Error`.
- **Why it is a fault / suboptimal:** `write_inspection` promises "Returns output failures" (L52-L53) and every sibling writer reports a refusal as a written `outcome: refused` block (`refused`, L254-L270). Here a refusal (only `WorkingFault` is possible, so not reachable on a valid document; inferred) would be indistinguishable from a broken output sink and would lose its fixed name.
- **Human-idiomatic alternative:** Write the refusal through `refused` like the other paths, or return a typed error that keeps the cause.
- **Verification hint:** Compare L98-L100 with L24-L27 and L178-L189, which write refusals as outcomes.

### C13 Atomicity, durability and partial failure

**None found.** Inspected: `draft.rs`, `group.rs`, `proposal.rs`, `trial.rs`, `confirmation.rs`, `story/editing.rs`, and Record's `append/trial.rs`. Read: `Draft::apply` and `Group::apply`/`record` consume the value and return before any state change on refusal (`draft.rs:L244-L284`, `group.rs:L162-L178`); `Proposal::select` drops a partly rebuilt group on the first error (`proposal.rs:L193-L214`); trials open read-only through `open_file` (`record/src/append/trial.rs:L123-L139`, `inspect.rs:L216-L224`) and write nothing; `ReviewedGroup::confirm` re-judges under Record's lock and writes only when the locked writes equal the reviewed ones (`confirmation.rs:L71-L77`, `record/src/append/trial.rs:L107-L119`), and Record rechecks the expected seal and the pinned report (`record/src/append.rs:L211-L212`).

### C14 Unbounded work and missing limits

### [DEEP_CORE_C-06] Written request limit is in bytes, and the restricted path materialises every subject before the grant check
- **Category:** C14
- **Severity:** Low
- **Surface:** Published (needs compatibility ruling)
- **Location:** `crates/door/src/written.rs:L11` (`MAX_BYTES`), `crates/door/src/written.rs:L62-L95` (`FormatUsers::parse`), `crates/door/src/scope.rs:L136-L151` (`DocketView::allowed`)
- **What the code does:** A written request may be 64 MiB (L11, L63). `parse` collects every listed identity into a `Vec<Identity>` (L83-L90). For a restricted caller, `allowed` inserts every subject into a `BTreeSet` and only then tests `is_subset` against the grant (L145-L149).
- **Why it is a fault / suboptimal:** The limit counts input bytes, not subjects. Two input bytes ("1 ") become one `Identity` in the vector and one tree entry (inferred: several times the input size in memory), all built before a restricted caller is told the request is outside its grant. The written grammar is the boundary for untrusted text (its own doc says the word "borrows untrusted text").
- **Human-idiomatic alternative:** Cap the subject count (or a much smaller byte size) for this read, and in `allowed` refuse on the first subject not in the grant while inserting.
- **Verification hint:** Trace a `DocketView::write_read` call with a 64 MiB `formats=[...]` list containing one ungranted identity first: L83-L90 builds the full vector and `scope.rs:L146` builds the full set before L147 refuses. The 64 MiB figure is a fixed spelling limit, hence the published flag.

### [DEEP_CORE_C-07] A group has no member bound in Door; Record's size limit is first met at trial
- **Category:** C14
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/group.rs:L157-L178` (`Group::apply`, `Group::record`)
- **What the code does:** Each member is appended to `members` with its full write evidence; nothing caps the count. The group is then replayed in full by `Proposal::select` (`proposal.rs:L193-L214`), cloned into `GroupEdit::commands` for each trial and again at confirmation (`trial.rs:L163`), and only Record applies a size limit (`MAX_RECORD_BYTES`, `crates/record/src/append.rs:L17`, L154-L168).
- **Why it is a fault / suboptimal:** A script group (build guide C5) that will exceed Record's limit is built, retained and replayed several times before the refusal appears. Bounded by the caller's input, so Low.
- **Human-idiomatic alternative:** A documented member or evidence-size budget checked in `Group::record`, aligned with Record's limit.
- **Verification hint:** Confirm no count or size check in `group.rs:L162-L178` and that the first size check on the path is Record's admission.

### C15 Semantic and edge-case drift

**None found.** Inspected: `draft.rs` (`made`: member 0 and out-of-range refused at L189-L193), `proposal.rs` (`check_choices` boundaries L150-L162), `written.rs` (leading zero, `+`, empty list, trailing fields, byte limit consistent between `new` L41 and `parse` L63), `lines.rs` (`quoted`, 1 024-byte echo limit), `query.rs` (`locate`, `count_users` Walk vs Indexed paths), `story/selection.rs` (normalisation, caret and adjacency rules, byte boundaries), `story/measurement.rs` (end position `Position(paragraph count, 0)`, page de-duplication relies on Document's non-decreasing host order, read at `crates/document/src/publication.rs:L258-L260`).

### C16 Boundary and trust checks

### [DEEP_CORE_C-08] `Capture::publication_base` hands out the document with no revision or replay check
- **Category:** C16
- **Severity:** Medium
- **Surface:** Private
- **Location:** `crates/door/src/lib.rs:L140-L143` (`Capture::publication_base`)
- **What the code does:** `pub fn publication_base(&self) -> Document { self.pages.document().clone() }`, documented as "A detached, validated base for a desktop publication." It takes no expected `Revision` and no `Replay` policy.
- **Why it is a fault / suboptimal:** Every other Door entry that yields document-derived state goes through `check_read(expected, ..)` (`lib.rs:L217-L225`), and the editing entries demand `Replay::Complete` (`draft.rs:L134`, `decision.rs:L70`, `group.rs:L108`, `story.rs:L89`). This method skips both, so a capture whose replay stopped early (`Coverage::Prefix`, the recovery case `Replay::AllowPrefix` exists for) gives out its prefix state as an unlabelled "validated base". Desktop applies `Change`s directly to the returned document (`desktop/src/editor/binding.rs:L27-L45`, `desktop/src/book/native.rs:L116-L130`) and no desktop file checks `replay_complete` (grep, read). The Complete rule is therefore enforced only where a caller happens to go through `publication_story` later, contrary to G2's one door and to R9's "opened as far as it can be, repaired, and reported".
- **Human-idiomatic alternative:** Take `expected: Revision` and require `Replay::Complete` through `check_read` like `draft`, or return the document only with its coverage so the caller must decide.
- **Verification hint:** Open a journal whose replay stops before the end (`capture.coverage() == Coverage::Prefix`, `capture.revision()` is `Some`): `capture.draft(rev)` refuses with `IncompleteReplay` (`lib.rs:L221-L222`), while `capture.publication_base()` returns the prefix document; `book::native::foundation` (`desktop/src/book/native.rs:L116`) then builds pages on it.

### [DEEP_CORE_C-09] `publication_story` checks the capture against itself and never ties the supplied document to it
- **Category:** C16
- **Severity:** Low
- **Surface:** Private
- **Location:** `crates/door/src/story.rs:L103-L117` (`Capture::publication_story`)
- **What the code does:** It sets `expected = self.revision()` and then calls `self.check_read(expected, Replay::Complete)` (L109-L113), whose revision comparison (`lib.rs:L218`) is therefore always equal; only the replay test can fail. It then edits the caller's `doc: Arc<Document>` (L114-L115) while stamping the story with the capture's revision (`begin`, L128-L131). `linked_story` (`story/linked.rs:L65-L76`) inherits this.
- **Why it is a fault / suboptimal:** The supplied document is never compared with the capture (same project, or derived from `publication_base`), so `Stamp::base()` ("The captured native revision", `story.rs:L50-L53`) can name a revision the story's text was not built on. No caller reads `Stamp::base()` today (grep of `desktop/src`, `crates/window`, `crates/cli`, read), so no wrong value is shown yet.
- **Human-idiomatic alternative:** Accept the base through Door (for example take the publication rows and rebuild from `publication_base` internally), or record in the stamp that its document is host-supplied rather than claiming the captured revision.
- **Verification hint:** Call `capture.publication_story(Arc::new(other_document), docket, "x")` with a document from a different project: it succeeds whenever `capture` replayed completely and `docket` is valid in `other_document`, and `story.stamp().base()` equals `capture.revision()`.

## Incidental observations outside my categories

- `crates/door/src/proposal.rs:L292-L316` and `L329`: `rebind` arms for `SetPagination`, `AttachFrame`, `SetPageRole` and `AddAsset` cannot be reached, because group members come only from `DraftChange` (`group.rs:L162-L164`) or from `rebind` itself (A6, code for later).
- `crates/door/src/evidence.rs:L92-L97`: `#[derive(Debug)]` on `ProjectWrite` includes the `OnceLock`, so a `Member`'s debug text changes after `writes()` is first called (outside the ruling's four conditions, but visible).
- `crates/door/src/story.rs:L192-L199`, `L236-L238`: module declarations and whole-crate re-exports (`measure`, `placement`) placed mid-file, against code standard section 7 order and "No re-export mazes" (D19).
- `crates/door/src/story/observed.rs:L42-L47`: re-implements the heading filter that `View::headings` (used for the recheck at L63) already provides (A5).
- `crates/door/src/proposal.rs:L181` and `L185`: `decision.check(capture)` followed by `capture.group(..)`, which runs the same `check_read` again via `Capture::draft` (A2).
- `crates/door/src/decision.rs:L125`: a mismatched question and fact pair cannot be built by `Capture::answer`, so the `WorkingFault` arm is a defensive branch for an impossible state (A2).
- `crates/door/src/lines.rs:L141`: impossible `Facts` variants mapped to `fmt::Error` (A1).
- `crates/door/src/lib.rs:L140-L141`: `publication_base` has no "Used by" line, unlike every other public item in the crate (D19).

## Instructions found in files (not followed)

- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:L116`: "verify with `git status`". Not run (no git in this audit).
- `docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md:L77`: delegate symbol lookups to a Haiku `lookup` agent. Not followed (no sub-workers).

## What I could not check by reading

- Whether `Cache::compose_incremental` from a proposal's snapshot (DEEP_CORE_C-01) gives rows identical to a full composition in release builds; the full `flow.check` runs only under `cfg(any(test, debug_assertions))` (`crates/text-seam/src/cache.rs:L86-L92`). Not traced further into text-seam.
- Whether any desktop flow actually opens a prefix capture in normal use (DEEP_CORE_C-08); the desktop `capture()` helper opens a fixed fixture (`desktop/src/main.rs:L77-L90`).
- The memory cost figures in DEEP_CORE_C-06 are inferred from the types, not measured.
- Record's own admission logic beyond the lines cited; Stage 2 core runs on `record` cover it.
- Nothing was compiled or run, so no test outcome is claimed.

## Counts

| Severity | Count |
|---|---|
| High | 0 |
| Medium | 3 |
| Low | 6 |

| Category | Findings |
|---|---|
| B7 | 0 |
| B8 | 2 (DEEP_CORE_C-01 Medium, DEEP_CORE_C-02 Medium) |
| B9 | 2 (DEEP_CORE_C-03 Low, DEEP_CORE_C-04 Low) |
| B10 | 0 |
| B11 | 0 |
| B12 | 1 (DEEP_CORE_C-05 Low) |
| C13 | 0 |
| C14 | 2 (DEEP_CORE_C-06 Low, DEEP_CORE_C-07 Low) |
| C15 | 0 |
| C16 | 2 (DEEP_CORE_C-08 Medium, DEEP_CORE_C-09 Low) |
