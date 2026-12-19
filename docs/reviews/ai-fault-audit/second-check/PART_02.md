# Second check, part 02: SWEEP_2A-01 to -20 and DEEP_CORE_A-01 to -13

**Who asked and why.** On 2026-12-18 the owner asked (roster A9) for a check that every criticism in the AI-written fault audit is sound, and for a recommended fix for each sound one. No code was to be changed. This part covers the 33 findings filed against `crates/document` and `crates/numbers/src`.

**Model.** Opus 5.5 (`claude-opus-5-5`), as my system prompt names it.

**Method.** I read the live working tree only, which carries uncommitted changes to `crates/document`. Nothing was compiled, run or tested. I used git only for read-only `diff`. I did not open VERIFIED_FINDINGS.md or SUMMARY.md. All line numbers below are for the live tree.

**Files read.**
- **Briefs and rules:** BRIEF.md; the two audit reports (SWEEP_2_DOCUMENT_RECORD_DOOR.md, part 2A only, and DEEP_CORE_A.md); `docs/CODE_STANDARD.md` in full; BUILD_GUIDE sections 3, 4, 7, 8, 17, 19 and 20; `docs/briefs/DOCUMENT_BRIEF.md` §4.15.
- **Document source, read in full:** `change.rs`, `publication.rs`, `document.rs`, `validation.rs`, `validation/local.rs`, `replay.rs`, `pagination.rs`, `attachment.rs`, `story.rs`, `story/actions.rs`, `story/session.rs` and `values.rs`.
- **Document source, read in part:** `rows.rs`, `formats.rs`, `refusal.rs`, `findings.rs`, `links.rs` and `model.rs`.
- **Document tests, read in part:** `replay_cost.rs`, `recovery.rs`, `links.rs`, `groups.rs`, `story_batch.rs`, `story_sequences.rs`, `stored.rs`, `story.rs`, `pages.rs`, `order.rs` and `cases.rs`.
- **Other crates:**
  - Studio: `pagination/allocation.rs`, `pages/roles.rs`, and the tests `flow.rs`, `reservations.rs` and `protection.rs`.
  - Door: `proposal.rs`, `draft.rs` and `story/editing.rs`.
  - Record: `project.rs`, `project/values.rs`, `snapshot.rs`, `changes.rs`, and the tests `roles.rs` and `folios.rs`.
  - Text Seam: `cursor.rs`.
  - Desktop: `editor/publication.rs`, `editor/editing.rs`, `editor/history.rs` and `book/native.rs`.
  - xtask: `gate.rs`, which runs `nextest --workspace`, so the tests of every crate under `crates/` are in the gate.

## Table

| ID | Filed | Verdict | Mine | Ruling first? |
|---|---|---|---|---|
| SWEEP_2A-01 | Low | sound | Low | yes (WorkingFault shape) |
| SWEEP_2A-02 | Low | sound | Low | no |
| SWEEP_2A-03 | Low | sound | Low | no |
| SWEEP_2A-04 | Medium | sound | Medium | no |
| SWEEP_2A-05 | Low | sound | Low | no |
| SWEEP_2A-06 | Low | sound | Low | no |
| SWEEP_2A-07 | Low | partly sound | Low | yes (published sentences) |
| SWEEP_2A-08 | Low | sound | Low (comment) | no |
| SWEEP_2A-09 | Low | sound | Low | yes (X6 is proposed) |
| SWEEP_2A-10 | Low | partly sound | Low | no |
| SWEEP_2A-11 | Low | unsound as a fault | not a fault | no |
| SWEEP_2A-12 | Medium | partly sound | Medium (narrowed) | no |
| SWEEP_2A-13 | Low | sound | Low | no |
| SWEEP_2A-14 | Low | partly sound | Low | yes (for refusing leading zeros) |
| SWEEP_2A-15 | Medium | sound | Medium | no |
| SWEEP_2A-16 | Low | sound | Low | yes (the macro rule) |
| SWEEP_2A-17 | Low | sound | Low | no |
| SWEEP_2A-18 | Low | sound | Low | no |
| SWEEP_2A-19 | Low | sound | Low (comment) | no |
| SWEEP_2A-20 | Low | sound | Low | no |
| DEEP_CORE_A-01 | Low | sound | Low | no |
| DEEP_CORE_A-02 | Medium | sound | Medium | no |
| DEEP_CORE_A-03 | Low | sound | Low | no |
| DEEP_CORE_A-04 | Low | sound | Low | no |
| DEEP_CORE_A-05 | Low | sound | **Medium** (raised) | yes (stored paragraph text) |
| DEEP_CORE_A-06 | Medium | sound | Medium | yes (undo depth) |
| DEEP_CORE_A-07 | Low | sound | Low | yes (reader) |
| DEEP_CORE_A-08 | Low | sound | Low | yes (reader) |
| DEEP_CORE_A-09 | Low | sound | Low | no |
| DEEP_CORE_A-10 | Medium | sound | Medium | no |
| DEEP_CORE_A-11 | Medium | sound | Medium | yes (saved style meaning) |
| DEEP_CORE_A-12 | Low | sound | Low | yes (reader) |
| DEEP_CORE_A-13 | Low | sound | Low | yes (new stored finding) |

Counts: 28 sound, 4 partly sound, 1 unsound, 0 unresolved.

## Findings

### SWEEP_2A-01 `apply_at` discards the replay error
- **Verdict:** sound.
- **Evidence:** `change.rs:166-168` maps every `ReplayError` to `WorkingFault` with `map_err(|_| ...)`, which drops both a `Refused(Refusal)` and a `Broken(findings)`. I traced the checks of every command (including the new `SetParagraph`, `AttachFrame` and `MovePage` promotion) and found no path that reaches it today.
- **Reach:** latent. It matters only if a command's own checks and whole-state validation ever disagree.
- **Severity:** Low.
- **Fix:** The small step is to keep a `Refused(r)` as `r`: `map_err(|e| match e { ReplayError::Refused(r) => r, ReplayError::Broken(_) => Refusal::WorkingFault })`. Carrying the findings is a ruling. `Refusal` is `Copy` and its fixed names are published. The question is whether `WorkingFault` should carry the first finding, or whether a test-only path is enough. In the meantime, the case tables could reopen each result with `Document::open(after.snapshot())`, as `replay_cost.rs:85` already does, so that any disagreement shows up in tests.
- **Duplicate of:** none. It is linked to SWEEP_2A-05.

### SWEEP_2A-02 Story errors call range and exhaustion faults `Boundary`
- **Verdict:** sound.
- **Evidence:** `story/actions.rs:97-112` returns `Error::Boundary` when `valid_height` or `valid_advance` is false, and that includes an `n` that is out of range. `actions.rs:87-89` does the same for serial 0, and `story.rs:350,352` and `actions.rs:160,241` do it for counter overflow. `Boundary` is documented at `story.rs:233` as a byte position fault.
- **Reach:** live. `LineHeight(Position(0, 0), 251)` returns `Boundary`.
- **Severity:** Low.
- **Fix:** Add one variant, `Error::OutOfRange` ("a value outside its allowed range"). Use it in `line_height`, `line_advance` and the serial-0 check in `origins`, and test the byte check separately before the value check. Counter overflow at 2^64 is out of practical reach, so leave it. Test: add to `tests/cases/publication.rs` a case where `LineHeight(Pos(0, 0), 251)` returns `OutOfRange` and `LineHeight(Pos(0, 99), 100)` returns `Boundary`. Today the first returns `Boundary`. `story::Error` has no fixed names, so no ruling is needed.

### SWEEP_2A-03 Radix-tree helpers re-match a variant and silently return
- **Verdict:** sound.
- **Evidence:** `rows.rs:150-158` (`insert_child`) matches `Branch` again after `insert` matched it at `rows.rs:125-129`, and `rows.rs:174-179` (`remove`) does the same. The `else { return; }` arms cannot be reached. If one were ever reached, `Rows::set` would silently do nothing.
- **Reach:** latent.
- **Severity:** Low.
- **Fix:** Inline `insert_child` into the prefix-matched branch of `insert`, so that the code reads as one `let Self::Branch { children, .. } = Arc::make_mut(existing)` after the prefix test. Then state in one line why the other arm cannot happen. The `indexing_slicing` lint forces the `get_mut` that follows. In `remove`, test the child slot before calling `make_mut`, which also stops a needless copy of a shared branch when the target is absent. There is no change in behaviour, and `stored.rs` and `replay_cost.rs` already cover this code.

### SWEEP_2A-04 `publication::invalid`'s short-circuit gives findings that depend on row order and spread to valid rows
- **Verdict:** sound.
- **Evidence:** `publication.rs:183-194` calls `children.insert` inside a short-circuiting `||`/`all`. When a story fails early (empty key, empty lists, or a bad first child), its later children are never claimed. Lines `198-217` then flag those valid children. When two stories share a paragraph, the story listed second, and all of its frames, are flagged.
- **Row order is reachable:** `document.rs:82-85` validates the rows in the order they are passed in. Record passes the file's row order straight to `Document::open` (`record/src/project.rs:379-386`). Its check that rows come in identity order (`changes.rs:147-160`) runs only after `open` (`snapshot.rs:156-163`).
- **Reach:** live, for damaged or hand-made files. The result is the findings in Record's refusal report.
- **Severity:** Medium.
- **Fix:** Use two passes in `invalid`. First, count the claims on every child across all stories with no short-circuit, in a `BTreeMap<Identity, usize>`. Second, judge each story (key, empty lists, missing or wrong-kind child, a child claimed more than once) and each child (claim count is exactly 1, `valid()`, and its page exists). Settle duplicate identities by the kind mask, as `check` does, not by a last-wins `BTreeMap`. Test: in `stored.rs`, build two stories that share a paragraph and one story with an empty key. Open them in every rotation of the rows, as `pages.rs` `check_row_orders` does, and expect the same findings each time.

### SWEEP_2A-05 The border-width rule and kind lookups are written in several places
- **Verdict:** sound.
- **Evidence:** `formats.rs:249-255` (`valid_width`) repeats `values.rs:100-102`. The docket check appears at `change.rs:239-246`, `publication.rs:235-238` and `story.rs:281-287`. The asset check appears at `formats.rs:84-87` and `story.rs:462-468`. `make_format`, `import_format`, `set_format` and `vary_format` never call `value_refusal`.
- **Reach:** upkeep. There is no disagreement today.
- **Severity:** Low.
- **Fix:** Replace `valid_width` with `Own::Format { original, definition }.value_refusal(id)`, built at the same point so the order of refusals is unchanged. Optionally, add `pub(crate) fn docket(&self, id)` (it already exists in `change.rs`, so make it reachable) and a matching `asset(&self, id)`, and use them at the other sites. There is no change in behaviour. The existing border cases in `tests/cases/formats.rs` must still pass.

### SWEEP_2A-06 `Paragraph::valid` is a pass-through to `valid_paragraph`
- **Verdict:** sound.
- **Evidence:** `publication.rs:121-123` calls `valid_paragraph` (`publication.rs:134`). The search found no other caller.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** Move the body of `valid_paragraph` into `Paragraph::valid`. There is no change in behaviour. If DEEP_CORE_A-05 is fixed, the shared paragraph-text check belongs in this one body.

### SWEEP_2A-07 Published sentences do not match the paths that use them
- **Verdict:** partly sound.
- **What holds:** The `page_protected` sentence (`refusal.rs:172-174`, "…before deleting the page") is also returned by `AttachFrame` (`attachment.rs:46-47`) and `story_hosts` (`publication.rs:263-265`), where nothing is being deleted.
- **What fails:** The radius clause of `size_not_positive` (`refusal.rs:163-165`, `findings.rs:122-124`) is the proposed first wording in `DOCUMENT_BRIEF.md` §4.15:2393. It looks ahead to shapes with corner radii (SHAPE_WORK_BRIEF:258). It is ruled wording, not a stray mismatch.
- **Reach:** live for the page-protected text. It is user-visible.
- **Severity:** Low.
- **Fix:** Ruling first. The owner writes the words (§4.15, ruled 2026-12-10). Proposed wording: "Release the reservation or continuation first." While on it, `name_not_allowed` says "a space … or a control character", but the code (`values.rs:49-53`) also refuses U+2028 and U+2029, and `AttachFrame` uses it for an empty key (`attachment.rs:34-35`). See NEW-02-1.

### SWEEP_2A-08 The `Rows` comment carries a tag and a comparison with a former design
- **Verdict:** sound.
- **Evidence:** `rows.rs:52-53` reads "(`#![forbid(unsafe_code)]`, CF-05)" and "instead of 8 ordered maps". The standard (§8) forbids history in comments.
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:** The owner rewrites the comment to state what `Rows` promises: canonical shape, shared untouched nodes, and at most 4 hops for 16,000 sequential identities.

### SWEEP_2A-09 "Input unchanged" assertions cannot fail
- **Verdict:** sound.
- **Evidence:** `apply`, `replay` and `apply_group` take `&self` (`change.rs:106,117,223`; `replay.rs:92`). `Document` holds `IdentityCounter`, `Rows` (`Arc` nodes) and `StructuralIndex` (`document.rs:14-18`), with no interior mutability, and the crate forbids `unsafe` (`lib.rs:5`). So the checks at `pages.rs:121` and `:258`, `edits.rs:197`, `recovery.rs:75` and `:173`, `stored.rs:142`, `story.rs:217`, `story_sequences.rs:78` and the others cannot fail. `cases.rs:65` (`previous.value()` after a by-copy `reserve`) is the same.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** Ruling first, because X6 is marked proposed. Either delete these assertions, or keep them on purpose as guards against a future cache in `Document`. Door already has an `OnceLock` exception (CODE_STANDARD §4), so such a cache is not far-fetched. If the owner keeps them, a one-line comment should say so.

### SWEEP_2A-10 `kept_users` compares slice pointers
- **Verdict:** partly sound.
- **What holds:** An unused format returns the static `&[]` (`links.rs:339-341`), so `kept_users` (`tests/cases/links.rs:160-167`) would be true whether or not the docket's lists were rebuilt.
- **What fails:** I traced the fixture (`formats.rs:15-27`). Dockets 1 and 3 each keep two pages on format 10, so no current call compares an empty slice. Checking pointers is also a deterministic way to prove the lists were reused. That suits the purpose of `PageLinks`'s incremental refresh better than timing would.
- **Reach:** test gap (latent).
- **Severity:** Low.
- **Fix:** In `kept_users`, return `Err` when either slice is empty, so the check cannot be passed vacuously. Keep the pointer comparison.

### SWEEP_2A-11 The `groups.rs` model restates the fit rules
- **Verdict:** unsound as a fault.
- **Evidence:** `groups.rs` `put` (about line 147) does restate the fit rules (same kind, same asset for an original, list 1 on a project or docket). But it is a separate model over a flat `Snapshot`, labelled "where Gen 5 says", and it compares against `Document::open`. BUILD_GUIDE X7 (this reading ruled 2026-12-14) allows an expected result computed in the test. Its safeguard is a review of worked examples, and direct binding cases exist in `formats.rs` and `recovery.rs`.
- **Reach:** none.
- **Severity:** not a fault.
- **Fix:** None needed. Confirm only that the X7 review of this model is on record.

### SWEEP_2A-12 Publication validation and frame refusals are untested
- **Verdict:** partly sound.
- **What fails:** The frame refusals are tested, in Studio's test program, which the gate runs (`xtask/src/gate.rs:117`):
  - `AttachFrame`'s `PlaceOutOfRange`, `WrongKind`, `NameTaken`, `FormatOutOfRange` and `PageProtected` (`studio/tests/flow.rs:235-312`);
  - `PageOccupied` through `check_page_deletion` and `check_page_frames` (`studio/tests/reservations.rs:49-60`, `protection.rs:119`);
  - `PageProtected` on delete (`document/tests/cases/pages.rs:318`).
- The paragraph fast path is exercised by `record/tests/roles.rs:244-261` (`SetParagraph`).
- **What holds:** No test anywhere builds a damaged stored story: an empty key, a shared child, a missing child, or a frame on a missing page. So `publication::invalid` and the SWEEP_2A-04 defect are unguarded.
- **Reach:** test gap.
- **Severity:** Medium, narrowed to that one gap.
- **Fix:** Add a case table to `tests/cases/stored.rs` (the SWEEP_2A-04 test), with rows built as `record/tests/roles.rs` `graph()` builds them. Optionally, move one `AttachFrame` refusal case into the document cases so the crate proves its own rule (X3, proposed).

### SWEEP_2A-13 The sentence test lists 16 of the 18 refusals
- **Verdict:** sound.
- **Evidence:** `recovery.rs:265-282` leaves out `PageOccupied` and `PageProtected` (`refusal.rs:54-57`). DOCUMENT_BRIEF §4.15 asks for a case covering every name.
- **Reach:** test gap.
- **Severity:** Low.
- **Fix:** Add a helper `fn every_refusal() -> [Refusal; 18]`, paired with a `match` that names each variant with no wildcard, as `input_limits.rs:81-94` does for `Own`. A new variant then fails to compile until it is listed. Test: with the two variants added, the test runs over all 18. Today a duplicate sentence on either missing variant would pass.

### SWEEP_2A-14 `Numbering::parse` and the keywords lack round-trip and malformed-input cases
- **Verdict:** partly sound.
- **What holds:** No case in `crates/document/tests` covers them, no malformed-input case exists anywhere, and `"007"` parses to `Start(7)` (`pagination.rs:139-143`).
- **What fails:** "No round trip" is too strong for the repository. `record/tests/folios.rs:15-33` saves and reopens one value of each enum.
- **Reach:** test gap. The leading-zero behaviour is live.
- **Severity:** Low.
- **Fix:** One table case in `tests/cases/spreads.rs` or a new `pagination` case: `parse(keyword(x)) == Some(x)` for every variant of every enum, plus `""`, `"0"`, `"1000000"` and `"nope"`, all `None`. No ruling is needed to add these tests. Refusing `"007"` is a ruling, because it changes the reader. See DEEP_CORE_A-07.

### SWEEP_2A-15 `same` lists `Paragraph` fields by hand
- **Verdict:** sound.
- **Evidence:** `session.rs:114-126` compares fields with `&&`. `Paragraph` (`story.rs:113-125`) has 11 fields. The working tree has just added `rules` and remembered to add it to `same` (git diff). That is the hazard in action, caught by hand this time. A forgotten field would make `accept` (`session.rs:71-73`) return `Ok(false)` and silently drop the edit.
- **Reach:** latent, and likely at the next field.
- **Severity:** Medium.
- **Fix:** Destructure `let Paragraph { key, role, text, serial, origins, ink, heights, advances, rules, local, attachments } = a;` in `same`, following `validation.rs:210-211`. A new field then fails to compile until it is handled. There is no change in behaviour today. The proof is that the build breaks when a field is added.

### SWEEP_2A-16 `choices!` is a macro with no ruling
- **Verdict:** sound.
- **Evidence:** `pagination.rs:5-18` is the only `macro_rules!` in `crates`, `desktop` and `xtask`. I found no ruling in `docs/` or the rulings memory. CODE_STANDARD §5 forbids macros of our own without one.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** Ruling first. Either permit this one keyword-table macro, or replace it. The replacement: a `const` table `&[(Self, &str)]` per enum, and two small generic helpers `keyword_in` and `parse_in`. That generic is allowed because five callers need it (§5). Either way, give the generated `keyword` and `parse` accurate Used-by lines (Record `project/values.rs`, Studio, export).

### SWEEP_2A-17 Unused `_id` parameters
- **Verdict:** sound.
- **Evidence:** The `_id` parameters at `validation.rs:160`, `166` and `172` are never used. They have five callers: `document.rs:51` and `95`, and `replay.rs:201`, `217` and `227`.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** Delete the parameter and the argument at all five callers. There is no change in behaviour.

### SWEEP_2A-18 Tests inside source, and private source compiled into the test program
- **Verdict:** sound.
- **Evidence:** The tests are at:
  - `counts.rs:145-169` (`#[cfg(test)] mod tests`);
  - `tests/cases/order.rs:5` (`include!("../../src/order.rs")`);
  - `tests/cases.rs:5-6` (`#[path = "../src/fixtures.rs"]`), while `lib.rs:63-64` also exposes `fixtures` behind `test-fixtures`.
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:**
  - In `Cargo.toml`, add the dev-dependency `verity-document = { path = ".", features = ["test-fixtures"] }`, and use `verity_document::fixtures` instead of `#[path]`.
  - Move the `Counts` cases into the test program, reaching `Counts` through a `test-fixtures` `pub` re-export or through `Document`'s index.
  - Replace the `include!` with a `test-fixtures` function that checks the AVL tree's heights and sizes and returns a `bool`.

### SWEEP_2A-19 Public items lack Used-by lines
- **Verdict:** sound.
- **Evidence:** `pagination.rs` and `publication.rs` have no "Used by" line at all (search count 0), and neither does `attachment.rs`. `refusal.rs:54-57` (`PageOccupied`, `PageProtected`) has none.
- **Reach:** comment only.
- **Severity:** Low.
- **Fix:** Add the lines; the owner writes them. Corrected callers for the cited items:
  - `NumberStyle`: `DocketPagination` and Record `project/values.rs`.
  - `legacy`: `resolved`, the fixtures, Record (`project/values.rs`, `export.rs`, `publication.rs`, `session.rs`), Studio `pages.rs` and the desktop book.
  - `check_page_deletion`: `Change::DeletePage` and Studio `code/plan.rs`.
  - `check_page_frames`: `check_page_deletion` and Studio `pages/roles.rs`.
  - `story_hosts`: Door `story/linked.rs`, Studio `pagination/allocation.rs` and `allocation/linked.rs`, and desktop `book/native/linked.rs`.
  - `Frame`: `Own::Frame`, `Change::AttachFrame`, Record `publication.rs` and Studio `allocation/linked.rs`.

### SWEEP_2A-20 `story.rs` over 400 lines; `pagination.rs` holds two subjects
- **Verdict:** sound.
- **Evidence:** `story.rs` is now 479 lines. `pagination.rs:267-352` holds page deletion, occupancy and roles under a file comment that says "Authored docket policy".
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** Move `split`, `join`, `attach` and `attachment_cut` into `story/edits.rs`; `story.rs` then drops below 400. Move the second `impl Document` of `pagination.rs` into a new `page_roles.rs`, or beside `attachment.rs`.

### DEEP_CORE_A-01 Four per-byte vectors are kept in step by hand
- **Verdict:** sound.
- **Evidence:** `story.rs:118-121` holds `origins`, `ink`, `heights` and `advances` at 23 bytes per text byte. Each is resized by hand in `start` (`story.rs:297-302`), `split` (`:404-407`), `join` (`:447-450`) and `replace` (`actions.rs:217-238`). All sites agree today.
- **Reach:** latent; there is also a memory cost (see DEEP_CORE_A-06).
- **Severity:** Low.
- **Fix:** As a first step, put the four into one private `struct Marks` with `split_off`, `extend` and `splice_default(range, len, ink)`, so that no edit site can resize only some of them. Moving to runs is a larger change for later. The existing story cases cover it, with no change in behaviour.

### DEEP_CORE_A-02 With any text row, every structural edit re-validates the whole document
- **Verdict:** sound.
- **Evidence:** `local.rs:16-18` sends every write to `local_content`, which accepts only a paragraph or frame `Own` (`:86-100`). Everything else falls through to `trial.findings()` (`replay.rs:102-110`).
- **Cost:** `group` repeats this per change (`change.rs:388-393`). Studio's `insert` runs an `apply` plus an `apply_group` of 1 or 2 per continuation page (`allocation.rs:106, 128`). `replay_cost.rs` measures only documents with no text.
- **Reach:** live: O(k × document size) per flow of k pages.
- **Severity:** Medium.
- **Fix:** Make the content check additive. Run the structural conservation proof for non-content writes, and `local_content` only for content `Own` writes. **Before that:** add each frame's link to its page to `facts` (`validation.rs:212-256`, `Own::Frame` gives `(frame.page, PAGE)`), so that `links_hold` refuses removing an occupied page during Record replay. Content rows made or removed keep the full check (`account` already returns false for them). Test: a copy of `replaying_one_page_edit_stays_cheap…` with one story present. It fails the 16-fold bound today.

### DEEP_CORE_A-03 `add_asset` scans every row
- **Verdict:** sound.
- **Evidence:** `formats.rs:68-75` collects every row and scans it, while `StructuralIndex.keys` already counts `Bytes` (`validation.rs:151-159`).
- **Reach:** live, at O(rows) per import.
- **Severity:** Low.
- **Fix:** Add `pub(crate) fn holds_bytes(&self, f) -> bool` on `StructuralIndex`, and scan only when it returns true, to name the holder. There is no change in behaviour. The existing `BytesAlreadyHeld` cases cover it.

### DEEP_CORE_A-04 `check_page_frames` scans every row
- **Verdict:** sound.
- **Evidence:** `pagination.rs:299-303` collects every row, and `frames.contains` is linear. The check now runs on every `DeletePage` (`change.rs:159`) once text exists.
- **Reach:** live, at O(rows × frames) per delete or role check.
- **Severity:** Low.
- **Fix:** Use the page-to-frame link proposed in DEEP_CORE_A-02 (`incoming_links` counts frames pointing at a page): a zero count proves the page is free without a scan. When the count is not zero, walk only the frames of the allowed story's list, held in a `BTreeSet`.

### DEEP_CORE_A-05 Draft text and stored paragraph text follow different character rules
- **Verdict:** sound.
- **Evidence:**
  - `plain` (`story.rs:243-251`) refuses U+FFFC, U+2028 and U+2029, but `valid_paragraph` (`publication.rs:172`) refuses only control characters. U+2028 and U+FFFC are not control characters (`is_control`).
  - `SetParagraph` accepts any paragraph with `valid()` (`attachment.rs:14`), and Door passes it on (`proposal.rs:301`).
  - The desktop rebuilds stored paragraphs through `publication_story` and then a `Draft`, which calls `plain` (`editor/publication.rs:40-48`, `book/native.rs:483-509`).
- **Reach:** live through Door and through saved files.
- **Severity:** Medium (raised). A document the core accepts cannot be opened for editing.
- **Fix:** Ruling first: which characters stored paragraph text may hold. Then name one predicate, `paragraph_text_allowed`, and use it in both `plain` and `Paragraph::valid`. Test: `SetParagraph` with `"a\u{2028}b"` is refused. Today it is accepted.

### DEEP_CORE_A-06 The story session keeps every accepted draft
- **Verdict:** sound.
- **Evidence:** `session.rs:74-76` pushes onto `past`, and only `undo` or `install_history` shrinks it. Door forwards every commit (`door/src/story/editing.rs:57-59`), and the desktop commits per edit (`editor/editing.rs:191`). The desktop's own `Step` stack (`editor/history.rs:21-26`) is unbounded too.
- **Reach:** live, as memory growth per edit.
- **Severity:** Medium.
- **Fix:** Ruling first: the undo depth, or a byte budget (R3 and R5 bear on it). Then add a limit to `Session`, dropping the oldest entry of `past` in `accept` and `redo`. Whether the desktop's own stack is capped too is the owner's call, since the guide does not name `desktop/`. Test: accept limit + 1 reviews and check that `history(false).count()` equals the limit. Today it is limit + 1.

### DEEP_CORE_A-07 Saved first page numbers accept leading zeros
- **Verdict:** sound.
- **Evidence:** `pagination.rs:139-143` accepts any all-digit text. `parse("0007")` gives `Start(7)`, whose `keyword` is `"7"`. Record uses it at `record/src/project/values.rs:113`.
- **Reach:** live for files that contain such text.
- **Severity:** Low.
- **Fix:** Ruling first, because this is a saved-format reader. If refused, add `&& !text.starts_with('0')` to the digit arm, and add the SWEEP_2A-14 table case.
- **Duplicate of:** the leading-zero half of SWEEP_2A-14.

### DEEP_CORE_A-08 `is_tag` accepts an empty tag and a tag of only hyphens
- **Verdict:** sound.
- **Evidence:** `values.rs:74-79`: `all` is vacuously true for `""`, and `"---"` passes. It is used for the project language (`:116`) and the style language (`:161`), so `SetLanguage(String::new())` is accepted.
- **Reach:** live.
- **Severity:** Low.
- **Fix:** Ruling first: does an empty tag mean "unspecified"? Older files may hold one. Then require 1–8 alphanumeric characters per subtag, joined by single hyphens. Test: `SetLanguage("")` and `SetLanguage("-")` give `FormatOutOfRange`.

### DEEP_CORE_A-09 `guide_height` uses an unnamed rounding and clamps
- **Verdict:** sound.
- **Evidence:** `story.rs:166-170` is `saturating_mul(...)+250)/500`. That is half-up for positive sizes only, it silently clamps on overflow, and it reports no loss, against N3 (ruled). Text Seam takes the difference of two rounded values (`cursor.rs:52-54`), which is a double rounding.
- **Reach:** live in layout. It is not stored.
- **Severity:** Low.
- **Fix:** Replace it with `extra_height(size: Length, percent: u8) -> Result<Rounded<Length>, Refusal>`, using `size.scale(Ratio::new(percent - 100, 125), Rounding::nearest(cause))`. That is one named rounding of the difference. Test: a case where today's two roundings differ from one rounding by one unit.

### DEEP_CORE_A-10 `SetPageRole` can reserve an occupied page
- **Verdict:** sound.
- **Evidence:** `set_page_role` (`pagination.rs:329-351`) never calls `check_page_frames`. Studio calls it, but for `Reserved` roles only (`studio/src/pages/roles.rs:107-110`). Door passes the change on (`proposal.rs:307-316`, `draft.rs:265-268`). After that, `story_hosts` refuses with `PageProtected` (`publication.rs:263-265`).
- **Reach:** live through Door. It is recoverable by setting the role back.
- **Severity:** Medium.
- **Fix:** In `set_page_role`, when `role != Authored`, call `self.check_page_frames(id, role.generator())?`. This covers `Continuation` as well. Do it together with the index fix in DEEP_CORE_A-04, or the scan runs on every allocated page. Test in `tests/cases/pages.rs`: build a story and a frame on page P with `replay` of `Write::Made` rows (as `record/tests/roles.rs` `graph()` does). Then apply `SetPageRole(P, Reserved { allowed_owner: None })`; today it is `Done`, and after the fix it is `Err(PageOccupied(P))`.

### DEEP_CORE_A-11 Stored paragraph style lengths are unchecked
- **Verdict:** sound.
- **Evidence:** `valid_paragraph` checks only the composer and the alignment (`publication.rs:135-138`). The desktop treats `i64::MIN` as "inherit" and turns any other value into a `Length` (`editor/publication.rs:236-255`). A value of -1 then fails `check_style`, and 2^60 fails `Length::new`.
- **Reach:** live, through Door's `SetParagraph` or saved files.
- **Severity:** Medium.
- **Fix:** Ruling first: is `i64::MIN` meaning "inherit" part of the saved format, and which sign rules apply to each slot? Then, in `Paragraph::valid`, require each of the 7 values to be either `i64::MIN` or a `Length` meeting the `style_problems` sign rules (size and leading above zero, indents and spaces not below zero, except the first-line indent). Test: `SetParagraph` with a size of -1 gives `FormatOutOfRange`.

### DEEP_CORE_A-12 Frame rectangles are not checked against the length range
- **Verdict:** sound.
- **Evidence:** `publication.rs:110-117` checks only for positive size and `i64` overflow, against N1 (ruled).
- **Reach:** latent, through saved files or Door.
- **Severity:** Low.
- **Fix:** Ruling first, because this is a reader limit. Then check each of `x`, `y`, `x+w` and `y+h` with `Length::new(..).is_ok()` in `Frame::valid`. Test: `rect: [1 << 60, 0, 1, 1]` is refused.

### DEEP_CORE_A-13 Frame keys are unique only when attached by command
- **Verdict:** sound.
- **Evidence:** `attachment.rs:49-53` refuses a duplicate key, but `publication::invalid` (`:181-197`) never compares keys.
- **Reach:** latent, through crafted journals or files.
- **Severity:** Low.
- **Fix:** Ruling first, because this adds a stored-state finding. Then, inside the two-pass rewrite from SWEEP_2A-04, collect each story's frame keys in a `BTreeSet` and flag the story on a repeat. Test: a stored story with two frames keyed `"A"` is refused.

## New faults noticed in passing

### NEW-02-1 The `name_not_allowed` sentence is narrower than its rule
- **Verdict:** sound.
- **Evidence:** The sentence at `refusal.rs:160-162` names "a space … or a control character". The rule (`values.rs:49-53`) and the doc comment (`refusal.rs:26-27`) also refuse U+2028 and U+2029, and `AttachFrame` uses the refusal for an empty key (`attachment.rs:34-35`).
- **Reach:** live, as user-visible text.
- **Severity:** Low.
- **Fix:** Ruling first: the owner rewords it, or `AttachFrame` uses `LimitPassed("name")` for an empty key, as `name_problems` does.

### NEW-02-2 `attach_frame` checks positive size twice
- **Verdict:** sound.
- **Evidence:** `attachment.rs:37-41` refuses a width or height of zero or less, and then `frame.valid()` (`publication.rs:110-117`) checks `w > 0`, `h > 0` and the key again (CODE_STANDARD §9).
- **Reach:** upkeep.
- **Severity:** Low.
- **Fix:** Let `valid()` check only the overflow and the key, or keep the explicit refusals and call a narrower helper. Studio's `flow.rs` cases keep the refusal order.
