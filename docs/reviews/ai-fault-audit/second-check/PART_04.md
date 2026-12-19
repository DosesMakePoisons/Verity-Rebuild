# Second check, part 04: SWEEP_2D, DEEP_CORE_C, SEAMS_FABLE_SAVE_PATH

**Who asked and why (roster A9):** on 2026-12-18 the owner asked that every criticism in the AI-written fault audit be checked for soundness, with a fix recommended for each sound one, and that the code not be changed. This part covers 35 findings: SWEEP_2D-01 to -19, DEEP_CORE_C-01 to -09 and SEAMS_FABLE_SAVE_PATH-01 to -07.

**Checker model:** Opus 5.5 (`claude-opus-5-5`), as named in my system prompt.

**Method:** I only read the code. I ran no cargo, test or build, and used no git beyond `git diff HEAD` and `git status` on the live tree. Line numbers are from the live working tree. That tree has uncommitted changes in `crates/door` and `crates/document`, and I name them where they matter. I did not open VERIFIED_FINDINGS.md or SUMMARY.md. One repository-wide grep printed a few lines of the audit copy kept in `docs/reviews/ai-fault-audit/`. I did not use them, and every verdict below rests on the code.

**Files read.**
- **Rules:** `docs/CODE_STANDARD.md` in full; `docs/BUILD_GUIDE.md` §2 (the Project word), §3, §8, §9, §12, §19, §20 and §24; `docs/plans/FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md` (grep).
- **Door, in full:** `crates/door/src/` `lib.rs`, `lines.rs`, `query.rs`, `story.rs`, `story/{linked,measurement,editing,observed,selection}.rs`, `proposal.rs`, `group.rs`, `draft.rs`, `decision.rs`, `evidence.rs`, `confirmation.rs`, `trial.rs`, `discovery.rs`, `written.rs`; `crates/door/Cargo.toml`; `crates/door/examples/most_used/choose.rs`.
- **Door, in part:** `scope.rs`.
- **Door tests:** `crates/door/tests/cases.rs` (head), `cases/selected.rs` (full), `cases/proposal.rs`, `cases/discovery.rs`, `cases/confirmation.rs`, `cases/trial.rs`, `cases/decision.rs` (in part).
- **Record:** `crates/record/src/publication_session.rs` (full), `session.rs` (full), `append/trial.rs` (full); in part: `append.rs`, `append/grouped.rs`, `wire.rs`, `publication.rs`, `changes.rs`, `project.rs`, `types.rs` (Report), `inspect/state.rs`.
- **Document:** `crates/document/src/story/session.rs` (full); in part: `publication.rs` (`valid_paragraph`), `story/actions.rs` (`headings`), `validation.rs`; `git diff` of `change.rs`.
- **Text seam:** `crates/text-seam/src/cache.rs` (full).
- **Desktop:** `desktop/src/main.rs` (`capture`); `book/native.rs`, `book/native/linked.rs`, `book/native/linked/measurement.rs`, `editor/binding.rs`, `editor/publication.rs`, `editor.rs` (`check_cache`), `book.rs` (save path); all in part.
- **CLI:** `crates/cli/src/output.rs` (in part).

## Table

| ID | Filed | Verdict | My severity | Ruling first? |
|---|---|---|---|---|
| SWEEP_2D-01 | Low | sound | Low | no |
| SWEEP_2D-02 | Low | partly sound | Low | no |
| SWEEP_2D-03 | Low | partly sound | Low | no |
| SWEEP_2D-04 | Low | partly sound | Low | no |
| SWEEP_2D-05 | Low | sound | Low | no (internal part); yes for public `Facts` |
| SWEEP_2D-06 | Low | partly sound | Low | no |
| SWEEP_2D-07 | Low | partly sound | Low | no |
| SWEEP_2D-08 | Low | sound | Low | no |
| SWEEP_2D-09 | Low | partly sound | Low | no |
| SWEEP_2D-10 | Low | sound | Low | no |
| SWEEP_2D-11 | Low | sound | Low (comment only) | no |
| SWEEP_2D-12 | Medium | sound | Low (differs) | no |
| SWEEP_2D-13 | Low | partly sound | Low | no |
| SWEEP_2D-14 | Medium | partly sound | Low (differs) | no |
| SWEEP_2D-15 | Low | sound | Low | no |
| SWEEP_2D-16 | Low | sound | Low | no |
| SWEEP_2D-17 | Low | partly sound | Low | no |
| SWEEP_2D-18 | Low | sound (memory claim unresolved) | Low | no |
| SWEEP_2D-19 | Low | sound | Low | yes |
| DEEP_CORE_C-01 | Medium | partly sound | Low (differs) | yes |
| DEEP_CORE_C-02 | Medium | partly sound | Low (differs) | no |
| DEEP_CORE_C-03 | Low | sound | Low | no |
| DEEP_CORE_C-04 | Low | partly sound | Low | no |
| DEEP_CORE_C-05 | Low | sound | Low | no |
| DEEP_CORE_C-06 | Low | partly sound | Low | yes, for the byte cap only |
| DEEP_CORE_C-07 | Low | partly sound | not a fault | yes, if wanted |
| DEEP_CORE_C-08 | Medium | sound | Medium | no |
| DEEP_CORE_C-09 | Low | sound | Low | yes, for the larger fix |
| SEAMS_FABLE_SAVE_PATH-01 | Medium | sound | Medium | no |
| SEAMS_FABLE_SAVE_PATH-02 | Medium | sound | Medium | no (the "Published" label fails) |
| SEAMS_FABLE_SAVE_PATH-03 | Low | partly sound | Low | yes |
| SEAMS_FABLE_SAVE_PATH-04 | Medium | sound | Medium | yes |
| SEAMS_FABLE_SAVE_PATH-05 | Low | sound | Low | no (the "Published" label fails) |
| SEAMS_FABLE_SAVE_PATH-06 | Low | sound | Low | no |
| SEAMS_FABLE_SAVE_PATH-07 | Medium | sound (threshold unverified) | Medium | yes |

Counts: 20 sound, 15 partly sound, 0 unsound and 0 unresolved. One sub-claim in SWEEP_2D-18 is unresolved.

---

### SWEEP_2D-01 Inspection turns a read refusal into a sink failure
- **Verdict:** sound. Both branches it describes are unreachable on a valid `Document`.
- **Evidence:**
  - `Capture::write_state` (`crates/door/src/lines.rs:98-100`) maps any `ReadError` to `fmt::Error`.
  - `if let Facts::Title` at `lines.rs:101` silently skips any other fact.
  - The only possible failure is `Refusal::WorkingFault` from `query::resolve` (`query.rs:75-78`). Document validation already requires a project row of kind `Own::Project` (`crates/document/src/validation.rs:48,95`).
  - The CLI passes the error straight through (`crates/cli/src/output.rs:80-83`).
- **Reach:** latent. It needs a validated `Document` without its project row.
- **Severity:** Low.
- **Fix:** In `write_state`, or before the header in `write_inspection`, resolve the title first. On `Err`, write `refused(out, state, &error)` so the fixed name `working_fault` is kept, which is the 2026-12-10 ruling's shape for unreachable branches. Drop the silent `if let` skip by matching `Facts::Title` and treating any other fact the same way. No test can reach this through `Capture::open`, so say so beside the change and rely on the fault-planting list (X6).
- **Duplicate of:** DEEP_CORE_C-05.

### SWEEP_2D-02 `PlaceError::Page` absorbs unrelated causes
- **Verdict:** partly sound.
- **What holds:** `Story::hosts` returns `Page` for "this story has no linked chain" (`crates/door/src/story/linked.rs:103`). That is API misuse, not a missing page.
- **What fails:**
  - `NoSuchThing` and `WrongKind` from `Locate` (`story.rs:294-295`) are exactly the cases the variant's comment names ("missing page, wrong kind", `story.rs:247`).
  - Only `WorkingFault` (`query.rs:252`) is absorbed, and only on a broken document.
  - The "Published" label also fails. `PlaceError` has no fixed names and no match outside `crates/door` and the desktop tests (grep).
- **Evidence:** `story.rs:289-305`; `linked.rs:101-110`.
- **Reach:** live for `hosts` on a non-linked story; latent for `WorkingFault`.
- **Severity:** Low.
- **Fix:** Add `PlaceError::NotLinked` and return it from `hosts` instead of `Page`. Map `Refusal::WorkingFault` to `PlaceError::Layout`, or to a new `Broken(Refusal)`, rather than `Page`. Test: a Door case calling `story.hosts(&stamp)` on a `Capture::story`. Today it returns `Some(PlaceError::Page)`; after the fix, `NotLinked`.

### SWEEP_2D-03 Rebuilding a new-project opening discards Document's refusal
- **Verdict:** partly sound.
- **What holds:** `restart_group` maps `Group::new`'s `Refusal` to `ReviewError::Inconsistent` (`crates/door/src/proposal.rs:173-174`).
- **What fails:** the reasoning "failure means a changed Document rule". The same `ProjectStart` already passed `Group::new` in this process (`group.rs:124-132`). A `Proposal` is never saved, and `Document::new` depends only on its input, so the branch cannot be reached.
- **Reach:** latent, effectively unreachable.
- **Severity:** Low (clarity only). `Inconsistent`'s comment (`proposal.rs:59`) does not describe this case.
- **Fix:** Extend the comment on `Inconsistent` to cover "the new-project opening could not be rebuilt". Optionally put a why-comment at line 174. No test is possible.

### SWEEP_2D-04 Self-comparisons and re-checks that cannot fail
- **Verdict:** partly sound.
- **What holds:**
  - `publication_story` compares the capture with itself (`story.rs:110-114`; `lib.rs:218`).
  - `reusable` checks `self.stamp` against itself (`story/observed.rs:91`).
  - `measure_linked` runs `self.check` twice (`story/measurement.rs:46-47`).
- **What fails:** "delete them" does not apply to the `rebuild` and `replay` guards (`proposal.rs:209,244`). The core's no-panic lints (`indexing_slicing`, `expect_used`, CODE_STANDARD §2) force some fallible access. Those guards can only be restructured.
- **Reach:** dead branches (clarity).
- **Severity:** Low.
- **Fix:**
  - In `publication_story`, keep `let expected = self.revision().ok_or(..)?;` and replace `check_read` with `if !self.replay_complete() { return Err(Error::Base(ReadError::IncompleteReplay)) }`.
  - In `reusable`, build `View { draft: self.session.current() }` directly.
  - In `measure_linked`, drop the second freshness check by splitting `validate_plan` into a stamp check and a page check.
  - In `replay`, have `Group::record` return the new member's creations so that `last()` disappears.
  - No behaviour change, so existing tests stay green.
- **Duplicate of:** overlaps DEEP_CORE_C-09 (the `publication_story` part).

### SWEEP_2D-05 `Facts` re-matched against `Question` at every consumer
- **Verdict:** sound. There is a sixth site the audit missed: `crates/cli/src/output.rs:187`.
- **Evidence:** `resolve` returns the paired `Facts` for every `Question` (`query.rs:72-108`). Consumers invent an outcome for impossible pairs at five places:
  - `decision.rs:125` (`WorkingFault`)
  - `lines.rs:141` (`fmt::Error`)
  - `lines.rs:101` (silent skip)
  - `story.rs:296-298` (`Page`)
  - `examples/most_used/choose.rs:32-34,48-50` (`Inconsistent`)
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** Inside Door, add private typed helpers in `query.rs`: `title(doc) -> Result<&str, Refusal>` and `places(pages, ids) -> Result<Vec<(Identity, PagePlace)>, Refusal>`. Use them in `resolve`'s arms and call them directly from `write_state` and `validate_plan`, so the impossible arms go away there. In `Decision::use_answer`, build the `Input` from `answer.question()` plus a result length, not a second match. Leave the public `Facts` enum (CLI, desktop and the example) for a later ruling. No new test is needed; the existing batch and decision cases cover it.

### SWEEP_2D-06 Size-specific indexed fast paths on each query
- **Verdict:** partly sound.
- **What holds:** the count-keyed branches exist (`query.rs:81-86, 99-104, 146-165, 182-192`).
- **What fails:** the predicted cost of growth is a guess. The indexed and walked answers are compared in `tests/cases/batch.rs` (`with_page_links` at lines 12, 111, 124, 160, 209, 240).
- **Reach:** clarity only.
- **Severity:** Low.
- **Fix:** No urgent change. If touched, move each "indexed or walk" decision into one `Pages` method per read (for example `Pages::users_of(owner, formats)`), with the count test inside the indexed arm. Existing batch cases are the regression net.

### SWEEP_2D-07 Clever constructs where a plain form reads directly
- **Verdict:** partly sound.
- **What holds:**
  - `!matches!(text.len(), 0..=MAX_BYTES)` (`written.rs:63`) plainly breaks §5's "positive conditions".
  - `overlap`'s one-line `matches!` (`selection.rs:78-80`) and `ends.get(..=member).and_then(last_chunk)` (`draft.rs:189-193`) are fair §9 readability calls.
- **What fails:**
  - The hazard "`paragraph_indices` silently depends on sorted ranges". `Selection`'s fields are `pub(super)` and only `select` builds one (`selection.rs:58`, grep), so the type already guarantees the order.
  - `while rows.next_if(..).is_some() {}` (`measurement.rs:82`) is a common idiom.
- **Reach:** clarity only.
- **Severity:** Low.
- **Fix:**
  - `if text.len() > MAX_BYTES`.
  - A named `fn touches(earlier: Span, later: Span) -> bool` with the rule in its comment.
  - In `made`, `let end_index = member; let start_index = member.checked_sub(1).ok_or(NotEarlier)?` with two `get`s.
  - Leave `paragraph_indices` as is, with a why-comment naming the sort invariant.
  - Existing cases cover all four.

### SWEEP_2D-08 "Identities made by these writes" written twice
- **Verdict:** sound.
- **Evidence:** `Evidence::creations` (`evidence.rs:157-160`) and `created_id` (`draft.rs:337-342`) have the same match body.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** Make `created_id` `pub(super)` (or move it to `evidence.rs`) and write `creations` as `writes.iter().filter_map(created_id)`. No new test; the proposal cases pair creations through it.

### SWEEP_2D-09 Heading observation captured one way, checked another
- **Verdict:** partly sound.
- **What holds:** there are two definitions. Capture filters `p.role()` (`story/observed.rs:42-48`), while the check uses `View::headings` → `Draft::headings` (`observed.rs:60-63`; `crates/document/src/story/actions.rs:52-57`).
- **What fails:** the proposed alternative. `headings()` yields `&Paragraph`, not `&Arc<Paragraph>`. The capture must hold the `Arc`s so that the later pointer comparison cannot be fooled by address reuse.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** Add one private helper in `observed.rs`, `fn heading_paragraphs(v: View<'_>) -> impl Iterator<Item = &Arc<Paragraph>>`, and use it in both arms, comparing `Arc::as_ptr`. Alternatively, have Document's `Draft::headings` expose the `Arc`s; that is a Document API change. Test: a story case where a body paragraph becomes a heading. A headings observation must be refused for reuse, and it already is, so the test guards the shared definition.

### SWEEP_2D-10 Test support helpers copied per file
- **Verdict:** sound.
- **Evidence:**
  - Four identical `ok` helpers (`tests/cases/{confirmation,draft,story,trial}.rs:7/23/7/7`) plus `read` (`decision.rs:7`).
  - The inline temp files (`proposal.rs:270-275`, `trial.rs:199-203`) leak if `write_all` fails. `CopyOfAtlas` (`confirmation.rs:56-74`) cleans up on drop.
- **Reach:** test upkeep. A leaked file makes the next same-process-id run fail at `create_new` (X5).
- **Severity:** Low.
- **Fix:** One `ok` in `tests/cases.rs`, `use`d by the sub-modules. Generalise `CopyOfAtlas` into `CopyOf(bytes, label)` and use it at both inline sites. No behaviour test is needed.

### SWEEP_2D-11 Used-by lists that are false or stale
- **Verdict:** sound.
- **Evidence:**
  - `lib.rs:5` names only "the Door integration cases". `verity-door` is also used by `crates/cli`, `crates/window` and `desktop` (Cargo.toml grep).
  - `check_read` (`lib.rs:216`) has nine callers: `lib.rs:238,254`; `lines.rs:42`; `scope.rs:69`; `decision.rs:70,98`; `draft.rs:134`; `story.rs:90,113`.
  - `query::resolve` (`query.rs:2,71`) is called from `Capture::answer` (`lib.rs:264`), `Draft::ask` (`draft.rs:236`) and `Story::validate_plan` (`story.rs:294`).
  - "future Record comparison" (`group.rs:21`) is stale. `matches_writes` is used by `trial_title` and `Comparison::observe` (`trial.rs:71,184`).
  - Also: `Capture::answer`'s list (`lib.rs:262`) omits `Capture::written_batch` (`lines.rs:45`).
- **Reach:** comment only.
- **Severity:** Low.
- **Fix (corrected lists; the owner writes the wording):**
  - **Crate:** `verity-cli`, `verity-window`, the desktop program, Door's cases.
  - **`check_read`:** `Capture::ask`, `ask_batch`, `written_batch`, `docket_view`, `decision`, `draft`, `story`, `publication_story`, and `Decision::check`.
  - **`resolve`:** `Capture::answer`, `Draft::ask`, `Story::validate_plan`.
  - **`Member`:** proposal reviewers; `Preview::trial_title` and `Preview::trial_group` comparison.
  - **`answer`:** add `written_batch`.

### SWEEP_2D-12 Saved-menu selection test derives its expected document from the commands under test
- **Verdict:** sound.
- **Evidence:** In `tests/cases/selected.rs:39-43`, `expected = apply_members(.., preview.members())` uses the rebuilt commands. Record's writes are computed from those same commands, so a wrong `rebind` on the saved path still passes. Refused masks are checked only with `is_err()` (lines 23-26). The independent `check_menu_links` (`proposal.rs:332-370`) runs only on the new-project path.
- **Reach:** test gap.
- **Severity:** Low, against a filing of Medium. No wrong behaviour is shown, and the code under test is the same `rebind` used on the new-project path.
- **Fix:** In the loop, before `finish()`, run a saved-path version of `check_menu_links` on `group.draft()`. Compute the expected identities from atlas's opening counter plus creation order, as the new-project check does, and assert `Locate`, `FormatUsers` and `CountFormatUsers`. Fault to plant: in `rebind`, bind `LinkFormat`'s format to the opening's format 3. Today the test passes; with the fix it fails.

### SWEEP_2D-13 Mirror and weakened assertions
- **Verdict:** partly sound.
- **What fails:** "the first adds no evidence". Together with the literal checks at `discovery.rs:19-20`, the assertion at lines 14-17 is the only test that `Capture::PROJECT_READ_NAMES` (`src/discovery.rs:54`) holds the published spellings in `operations()` order. The CLI validates syntax with that list before opening a file.
- **What holds:** the second half. `selected.rs:23-26` asserts only `is_err()`, while `proposal.rs:296-311` asserts the exact errors on the new-project path.
- **Reach:** test gap (second half only).
- **Severity:** Low.
- **Fix:** Keep the mirror assertion, or replace it with `assert_eq!(Capture::PROJECT_READ_NAMES, ["inspect", "read-format-users"])`. In `selected.rs`, assert `MissingCreator { member: 5, item }` and `MissingChoice { choice: 5, required: 2 }` per mask, with saved-path identities, as `proposal.rs:288-311` does.

### SWEEP_2D-14 Linked-story measurement has no test in Door's test program
- **Verdict:** partly sound.
- **What holds:** no Door case calls `measure_linked`, `linked_story`, `hosts` or `require_progress` (grep of `crates/door/tests`).
- **What fails:** "unexercised". Desktop's in-source tests exercise them, but xtask's gate does not run `desktop/`:
  - `desktop/src/book/native/linked.rs:117-249` (`#[cfg(test)]` module, mounted at `native.rs:143-144`) covers stale stamps, `Page` for wrong order, missing, foreign and repeated frames, `PlaceOutOfRange` and `PageProtected`.
  - `linked/measurement.rs:58-240` covers the page merge, empty middle frame, `NoProgress`, `require_progress`, and warm-against-cold equality.
  - Untested anywhere: `NoSuchThing` and `WrongKind` for the generator in `Chain::resolve` (`linked.rs:27-37`), and `Layout(Range)`.
- **Reach:** test gap (gated tests only).
- **Severity:** Low, against a filing of Medium.
- **Fix:** Add `tests/cases/story/linked.rs` using `StandIn` and frames attached with `Change::AttachFrame`. Cover a two-frame chain on one page (merge), an unused trailing frame, a short frame (`NoProgress`), a reordered plan (`Page`), a non-story generator (`WrongKind`) and `hosts` on a plain story. Port the desktop cases that need no fonts.

### SWEEP_2D-15 Agreement and binding refusals on the trial and confirmation path never asserted
- **Verdict:** sound.
- **Evidence:** A grep of door, cli, window, desktop and record tests finds no assertion of `DifferentEffects` (`confirmation.rs:76`), `DifferentWrites` (`trial.rs:75-77`), `Destination` (`confirmation.rs:46`) or `Inconsistent` (`proposal.rs:117-119`). `Destination` is reachable today: `std::path::absolute` refuses an empty path. The others need a planted disagreement.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:**
  - **`Destination`:** a confirmation case calling `preview.review_group(Path::new(""), 1, None)` and asserting `Err(Destination(_))`.
  - **`DifferentWrites`:** move the agreement test at `trial.rs:70-74` into a private `fn agrees(member, &TrialOutcome) -> bool` and unit-test it in `comparison.rs`, which is already in scope, with mismatched writes.
  - **`DifferentEffects`:** see SEAMS_FABLE_SAVE_PATH-05.
- **Duplicate of:** related to SEAMS_FABLE_SAVE_PATH-05.

### SWEEP_2D-16 Rebind arms for commands no Door path can record
- **Verdict:** sound. It has grown since the snapshot.
- **Evidence:** `Group::record` is `pub(super)`. Its only callers are `Group::apply` (`group.rs:164`) and proposal replay (`proposal.rs:239`). `DraftChange::translate` (`draft.rs:300-332`) never yields the variants these arms handle:
  - `SetPagination` (`proposal.rs:292`)
  - `SetPageRole` (`proposal.rs:307-317`)
  - **Uncommitted:** `SetParagraph` (line 301) and `AttachFrame` (lines 302-305), added when `Change` gained those variants (`git diff HEAD -- crates/document/src/change.rs`).
- **Reach:** dead code (§9 "no code for later").
- **Severity:** Low.
- **Fix:** Fold all four into the `AddAsset` arm: `Change::AddAsset(..) | Change::SetPagination(..) | … => return Err(ReviewError::Inconsistent)`. Write the binding logic when a `DraftChange` variant first produces them. Keep `AddDocket`'s pagination binding, which is reachable. No test is possible.

### SWEEP_2D-17 Story module drops the ruled used-by lists and file order
- **Verdict:** partly sound.
- **What holds:** an awk pass over `crates/door/src` finds about 60 public items in `story.rs` and `story/*.rs` without a used-by line, plus `Capture::publication_base` (`lib.rs:141`). `linked.rs` and `measurement.rs` file comments have none. `mod` and `pub use` lines sit mid-file (`story.rs:193-196, 200, 239`).
- **What fails:** "every other Door file has a used-by line on every public item". Public fields elsewhere lack one: `discovery.rs:15-21`, `draft.rs:110-112`, `proposal.rs:13-17`, `written.rs:18-20`. So do enum variants such as `ReviewError`, `GroupTrialError` and `DraftError`.
- **Reach:** comment and order only.
- **Severity:** Low.
- **Fix:** The owner adds the lists (H11). Main callers to cite: `desktop/src/editor*`, `desktop/src/book/native*`, `crates/window/src/input/edit.rs`, `crates/window/examples/page.rs`. Move the `mod` and `pub use` lines to the top of `story.rs`. The owner should rule whether H11 covers fields and variants.

### SWEEP_2D-18 Two patterns for building the subject set
- **Verdict:** sound that the two patterns differ: `extend` at `scope.rs:145-147` against `collect` at `query.rs:214`. **Unresolved:** whether the comment's memory reason holds. That needs a reading of std's `BTreeSet` `FromIterator`, and the pinned toolchain has no `rust-src` installed.
- **Reach:** clarity. Memory is bounded by the 64 MiB request cap.
- **Severity:** Low.
- **Fix:** One private `fn distinct(ids: &[Identity]) -> BTreeSet<Identity>` in `query.rs`, used by `selected` and `allowed`. Keep or drop the comment once std's behaviour is confirmed. Combine with the early refusal in DEEP_CORE_C-06.
- **Duplicate of:** related to DEEP_CORE_C-06.

### SWEEP_2D-19 "Public boundary" cases compiled inside the crate
- **Verdict:** sound as a shape.
- **Evidence:** `lib.rs:301-306` (`extern crate self`; `#[path = "../tests/cases.rs"] mod cases`); `Cargo.toml` `autotests = false`, with a comment saying the choice is deliberate. Today no public case names a private `crate::` path (grep). Only the in-source mounts `comparison.rs` (`trial.rs:211-213`) and `memory.rs` (`evidence.rs:189-191`) use private items.
- **Reach:** latent, through the slow loss of public-boundary proof.
- **Severity:** Low.
- **Fix:** Ruling first: X3 (one test program per crate, proposed) and §7 (tests not in source files) pull against "cases only through the public boundary". If the boundary wins, move `tests/cases.rs` to an integration target and keep the two private checks as `#[cfg(test)]` modules. That gives two test programs, so the owner must accept that.

### DEEP_CORE_C-01 Story holds a Mutex-backed cache that a trial overwrites
- **Verdict:** partly sound.
- **What holds:** there is interior mutability in Door beyond the 2026-12-15 `OnceLock` ruling. `Story::cache` (`story.rs:68`) is `text_seam::Cache`, a `Mutex<Option<Arc<Snapshot>>>` (`crates/text-seam/src/cache.rs:30`), written through `&self` by `trial_place` (`story.rs:280`; `cache.rs:100-115`).
- **What fails:** the harm.
  - After an *abandoned* trial, the next `place` takes the incremental path. That costs time and is still checked by `check_delta` (`cache.rs:88-94`).
  - After an *accepted* trial, `Session::accept` installs the same `Arc`s (`document/src/story/session.rs:74-75`), so the trial *pre-warms* the exact hit.
  - Desktop's `check_cache` asserts that no abandoned preview leaks (`desktop/src/editor.rs:600-606`; not gated).
- **Reach:** live, but it affects speed only.
- **Severity:** Low, against a filing of Medium.
- **Fix:** Ruling first: is the text-seam cache allowed in the core, and is Door's holding of it part of that? The same question applies to the text-seam cache findings DEEP_UI_A-01 and SWEEP_1A-16 in other parts. Do not "keep trials cold" without measuring: a cold trial makes every keystroke compose twice.

### DEEP_CORE_C-02 Story epoch is a hand-synchronised copy of the session revision
- **Verdict:** partly sound.
- **What holds:** each Door mutator advances `Stamp::epoch` only when the session reports a change (`story/editing.rs:57-83,148`). `reserve_fragments` copies the session's own condition (`editing.rs:125-130` against `session.rs:134-139`).
- **What fails:**
  - "Copy". The Door epoch also changes on `adopt_hosts` (`linked.rs:94`), where only the pages change, so it is not a mirror of the session revision.
  - If the copied condition drifted, an old stamp would pass Door and then fail at `Session::accept` with `Stale` (`session.rs:68-70`) on unchanged text, so it fails closed.
  - The real hazard is narrower: a future session method that changes text without a Door bump.
- **Reach:** latent.
- **Severity:** Low, against a filing of Medium.
- **Fix:** Make `Session::reserve_fragments` return `bool` (changed), as `undo` and `redo` do. In Door write `let changed = self.session.reserve_fragments(floor); self.advance(changed);` and delete the copied test. Behaviour is unchanged, so the existing story drift cases suffice.

### DEEP_CORE_C-03 `Story::history` picks its mode with a bool
- **Verdict:** sound.
- **Evidence:** `pub fn history(&self, redo: bool)` (`story/editing.rs:132`) against CODE_STANDARD §3. Callers: `desktop/src/editor/history.rs:104` and `desktop/src/book/native/linked/measurement.rs:102-103`.
- **Reach:** clarity.
- **Severity:** Low.
- **Fix:** Replace it with `past()` and `undone()` on `Story`, and optionally on Document's `Session::history`. Update the three desktop call sites. Compile-checked; no new test.

### DEEP_CORE_C-04 Proposal selection is a parallel `&[bool]`
- **Verdict:** partly sound.
- **What holds:** a mismatched length can be written and is refused at run time (`proposal.rs:110-114`).
- **What fails:** the alternative's benefit. A list of chosen numbers still needs a run-time refusal for an unknown number, so the type does not make the wrong thing impossible.
- **Reach:** clarity.
- **Severity:** Low.
- **Fix:** Optional. If changed, take `&BTreeSet<usize>` of one-based choices and replace `SelectionLength` with `UnknownChoice(usize)`. The proposal cases at `proposal.rs:105-113` are rewritten to the new spelling. I would leave it.

### DEEP_CORE_C-05 Inspection output turns a Document refusal into a sink failure
- **Verdict:** sound. Unreachable on a valid `Document`.
- **Evidence:** `lines.rs:98-100`. Siblings write refusals as outcomes (`lines.rs:24-27, 178-189`).
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** As in SWEEP_2D-01.
- **Duplicate of:** SWEEP_2D-01.

### DEEP_CORE_C-06 Written request limit is in bytes; the restricted path materialises every subject before the grant check
- **Verdict:** partly sound.
- **What holds:** `parse` builds the whole `Vec` (`written.rs:83-90`), and `allowed` builds the whole set before `is_subset` (`scope.rs:145-149`).
- **What fails:** "unbounded". The 64 MiB cap (`written.rs:11,63`) bounds the work to a small multiple of the input.
- **Reach:** live, bounded.
- **Severity:** Low.
- **Fix:** In `DocketView::allowed`, insert one subject at a time and return `OutsideGrant` at the first subject not in `self.formats`, with no subset pass. This needs no ruling. Test: a docket case whose first subject is outside the grant still refuses `OutsideGrant`, so the behaviour is unchanged; measure peak memory by hand if wanted. Changing the 64 MiB cap needs a ruling first, because it is a reader limit.
- **Duplicate of:** related to SWEEP_2D-18.

### DEEP_CORE_C-07 A group has no member bound in Door
- **Verdict:** partly sound. The facts hold (`group.rs:162-178`; the first size check is Record's admission). That this is a fault does not. Work grows with the caller's own input, Door runs in-process, and no guide rule asks for an earlier bound.
- **Reach:** none shown.
- **Severity:** not a fault.
- **Fix:** None needed. Ruling first, only if the owner wants an early budget aligned with Record's size limit.

### DEEP_CORE_C-08 `Capture::publication_base` hands out the document with no revision or replay check
- **Verdict:** sound.
- **Evidence:**
  - `lib.rs:140-143` clones the document with no `check_read`; every sibling requires `Replay::Complete` (`draft.rs:134`, `decision.rs:70`, `story.rs:90`).
  - Desktop never checks coverage (grep for `replay_complete`, `coverage()` and `Coverage::` in `desktop/src`: no hits).
  - Desktop opens `shared.bin` beside the program if one exists (`desktop/src/main.rs:77-90`).
  - Desktop builds saved bytes on that base with no later story check: `native::encode` → `build` → `foundation` → `publication_base` (`desktop/src/book/native.rs:103,121-122,154`).
- **Reach:** live when the `shared.bin` beside the program opens only as a prefix; latent with the bundled fixture.
- **Severity:** Medium (R9, ruled).
- **Fix:** `pub fn publication_base(&self) -> Result<Document, ReadError>` returning `IncompleteReplay` unless `replay_complete()`. Also take `expected: Revision` if the owner prefers symmetry with `draft`. Add a used-by line. Update the desktop callers at `book/native.rs:122`, `editor/binding.rs:29`, `linked/spill.rs:16` and the test sites. Test: a Door case where `open(&fixture("damaged"))` gives `publication_base()` = `Err(IncompleteReplay)` (today `Ok`), and `fixture("shared")` gives `Ok`.
- **Duplicate of:** SEAMS_FABLE_SAVE_PATH-02.

### DEEP_CORE_C-09 `publication_story` checks the capture against itself and never ties the supplied document to it
- **Verdict:** sound.
- **Evidence:**
  - `story.rs:110-117`: the revision test compares the capture with itself, and the caller's `doc` is never compared with the capture.
  - `Stamp::base` says "The captured native revision" (`story.rs:51`).
  - `adopt_hosts` (`linked.rs:88`) treats `stamp.base` equality as "same source", yet every publication story from one capture has the same base whatever its document.
- **Reach:** latent. `Stamp::base()` is read only in Door tests (grep).
- **Severity:** Low.
- **Fix:** Small step: drop the self-comparison (SWEEP_2D-04) and correct the `Stamp::base` comment for publication stories ("the capture the host says the document derives from; Door does not check"). Ruling first for the larger fix (G2 is proposed): should Door build the publication document itself from `publication_base`, so the tie is real?
- **Duplicate of:** overlaps SWEEP_2D-04.

### SEAMS_FABLE_SAVE_PATH-01 `save_magazine` appends a block no reader has replayed
- **Verdict:** sound. The witness holds by reading.
- **Evidence:**
  - `save_magazine` (`crates/record/src/publication_session.rs:209-231`) trusts `patch`, whose only self-check is that the wire value survives a round trip (lines 86-88). `base` replays its own bytes (lines 150-158).
  - The witness: `valid_paragraph` accepts any provenance `offset` that does not overflow `usize` (`crates/document/src/publication.rs:150-158`). Record writes the offset with `wire::whole`, a bit reinterpretation (`record/src/publication.rs:128`; `wire.rs:94-96`). It reads it with `index` (`publication.rs:33-35,215`), which refuses a negative, so an offset ≥ 2^63 makes `read` fail at line 144.
  - The next save in the same session copies that block into `.bak` (`mirror`, lines 219, 243-246).
- **Unresolved:** whether desktop can produce such an offset.
- **Reach:** latent, but a shape that makes a fault likely: any future asymmetric field would silently write an unreadable file.
- **Severity:** Medium.
- **Fix:** In `save_magazine`, before `mirror`, decode `delta`'s body, `apply` it to the prior row map (`rows(document_fields(&self.state.document))` and `self.state.parts`), call `open_document`, and require equality with `doc` and `parts`. Refuse otherwise. This shares a helper with `read`'s loop and costs one document projection per save, like `patch`. Test, in `crates/record/tests/folios.rs`: open a magazine from a valid `base`, then `save_magazine` a document with one paragraph at `offset = 1 << 63`. Today it returns `Ok` and `magazine::read` of the file fails; after the fix it returns `Err` and the file is unchanged.

### SEAMS_FABLE_SAVE_PATH-02 `Capture::publication_base` without the revision and coverage check
- **Verdict:** sound.
- **Evidence:** as DEEP_CORE_C-08. The "Published (needs compatibility ruling)" label fails. This is a Rust API inside the repository whose only outside caller is `desktop/`; it is not a saved format or a fixed name.
- **Reach:** as DEEP_CORE_C-08.
- **Severity:** Medium.
- **Fix:** As DEEP_CORE_C-08.
- **Duplicate of:** DEEP_CORE_C-08.

### SEAMS_FABLE_SAVE_PATH-03 Reuse of a removed identity checked on the journal path only
- **Verdict:** partly sound.
- **What holds:** the journal reader refuses new identities at or below the spent ceiling (`crates/record/src/changes.rs:140-146`). The magazine's `apply` inserts by key with no history (`publication_session.rs:377-389`).
- **What fails:** the fix as framed. Desktop itself writes new rows *below* the counter, using fixed identity namespaces per story (`desktop/src/book/native.rs:32-34,604-616`, `local(base, n)`). A journal-style ceiling would therefore break desktop saves, and only a "same kind" check fits. The magazine and package format are open choices (`docs/plans/FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md:36`).
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** Ruling first: must the magazine uphold the Project word's stable numbers (guide §2, ruled 2026-12-11)? If yes, `read` keeps a `removed: BTreeMap<i64, kind>` and refuses an insert of a different kind at a removed key. Test: a hand-built three-block magazine (page at N, remove, format at N) that `read` refuses.

### SEAMS_FABLE_SAVE_PATH-04 Magazine reader replaces every cause with one fixed sentence
- **Verdict:** sound.
- **Evidence:**
  - `read` maps `open_document`'s `RecordError` (`publication_session.rs:140-144`) to `invalid()`, the text "Invalid publication journal. Try the backup." (lines 27-32).
  - Broken chain, bad seal, wire limit and row findings all give the same text (lines 99-133).
  - `patch` throws away `reader_limit` (line 86).
  - The backup advice holds only until the next save copies the bad block (see -01).
- **Reach:** live for every refusal on the magazine path.
- **Severity:** Medium (R10, ruled; no fixed name, §6).
- **Fix:** Ruling first, because the message is user-visible and the error type crosses into desktop. Return `RecordError` (or `io::Error` wrapping it) from `read`, `base` and `save_magazine`, keeping `refusal.name`. Desktop shows the name and the original sentence. Test: a well-sealed block with bad rows, and a flipped seal byte, give different `refusal.name`s; today both give the same `io::Error` text.

### SEAMS_FABLE_SAVE_PATH-05 Three locked judgments cross to Door as `DifferentEffects`
- **Verdict:** sound.
- **Evidence:** `append_matching_group` returns `Ok(None)` for `Nothing`, `Inspect` and `Append` with other writes (`crates/record/src/append/trial.rs:114-118`). Door maps `None` to `DifferentEffects` (`confirmation.rs:76`). The fresh `state` is dropped too. With an equal basis, admission depends only on file, report and commands (`append.rs:205-220`), so this is unreachable today. The "Published" label fails: `GroupTrialError` has no fixed names.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** Return `Result<Matched, RecordError>` with `Matched::{Appended(AppendOutcome), Nothing(Box<CheckedState>), Inspect(NotYetBuilt), Different(Vec<Write>)}`. Door maps these to `GroupTrialError` one to one. Test, in record: call `append_matching_group` with `expected = &[]` on a Ready group. Today it returns `Ok(None)`; after the fix, `Different(actual)`, and the file is unchanged.
- **Duplicate of:** related to SWEEP_2D-15.

### SEAMS_FABLE_SAVE_PATH-06 `RecordSession` keeps a hand-updated copy of the report, remaining interval and Document tip
- **Verdict:** sound.
- **Evidence:**
  - `commit_group` sets `state_at`, `last_joined`, `verified_end`, `captured_len` and `remaining` by hand (`crates/record/src/session.rs:132-141`). The next append compares the whole report with a fresh inspection (lines 105-115), so drift fails closed.
  - `remaining` is *not* compared there. The reader computes it differently (`inspect/state.rs:77-87`), and `open` invents it when the reader gives `None` (`session.rs:32`).
  - The in-source test appends five groups in one session (lines 225-240) but never compares the session's state with a fresh open.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** Put the post-append report update in one function beside the reader (`Report::after_append(head, end)`) and use it in `commit_group`. Add a test assertion after the five appends: `session.state().report == open_file(&path)?.report` and session `remaining` == fresh `remaining`. The test belongs in `crates/record/tests` per §7.

### SEAMS_FABLE_SAVE_PATH-07 Reader's one-million-item limit bounds a block, not the document; Save As has a lower ceiling
- **Verdict:** sound in mechanism. **Unresolved:** the audit's threshold (about 24,000 paragraphs) is a hand count I did not redo.
- **Evidence:** `wire::decode` limits a body to 1,000,000 items (`crates/record/src/wire.rs:236-246`). `read` decodes per block (`publication_session.rs:124-127`), so many small saves can hold more live items than one block. Save As calls `base` (`desktop/src/book.rs:335`), which emits one block and fails `patch`'s check (line 86) with the "corrupt journal" text.
- **Reach:** live for large documents.
- **Severity:** Medium.
- **Fix:** Ruling first, because a reader limit is involved. The recommended fix needs no reader change: make `base` emit the rows as several chained blocks, each under the limit; `read` already accepts any number of blocks. If refusing is preferred, return the existing `reader_limit` / `decoded_items` refusal. Test: a document just over the limit (for example many one-span paragraphs) must round-trip through `base` → `read`; today it fails.

---

## New faults noticed in passing

### NEW-04-1 Door's refusal enums other than `ReadError` have no fixed names
- **Verdict:** sound.
- **Evidence:** `ReadError` has `name()` and `part()` (`crates/door/src/lib.rs:107-127`). These have neither:
  - `ReviewError` (`proposal.rs:23-61`)
  - `GroupTrialError` and `TitleTrialError` (`trial.rs:14-25, 100-113`)
  - `DraftError` (`draft.rs:92-103`)
  - story `Error` and `PlaceError` (`story.rs:28-39, 244-253`)

  CODE_STANDARD §6 says "Every refusal also has a short fixed name", and the 2026-12-10 ruling gives `working_fault` per part.
- **Reach:** live (diagnostics). Desktop flattens these with `{:?}`.
- **Severity:** Low.
- **Fix:** Ruling first, because adding fixed names creates a published surface. Then add `name()` per enum, written once as a table, and one test that lists every variant's name.

### NEW-04-2 Session `remaining` can switch off the opening check
- **Verdict:** sound as a related observation; it is the core of SWEEP_2B-05 in another part.
- **Evidence:** In `grouped::judge`, `remaining.is_some()` skips `find_unsupported_start` (`crates/record/src/append/grouped.rs:73-80`). `RecordSession::open` fills a `None` from `initial_remaining` (`session.rs:32`).
- **Reach:** unresolved: needs a session opened on a file whose reader `remaining` is `None` and whose start is unsupported.
- **Severity:** Low (pending).
- **Fix:** See SWEEP_2B-05's checker. Recorded here only because it bears on SEAMS_FABLE_SAVE_PATH-06.
