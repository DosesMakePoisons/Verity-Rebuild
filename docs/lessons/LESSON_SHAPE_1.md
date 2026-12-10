# Lesson card Shape 1: doubles in geometry, and the rules they ran under

Date: 2026-12-05

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed.

## What I read

- Rules notes: `docs/adr/0006-geometry-precision-contract.md` (the concise record) and the full
  record it points to, `archive/ADR_0006_GEOMETRY_PRECISION_FULL_2026-09-11.md`;
  `archive/PUBAPP_PLATFORM_CONTRACT.md`; `archive/PUBAPP_PARALLEL_COMPOSE_FEASIBILITY.md`;
  `docs/SYSTEM_ARCHITECTURE.md` (the exact-domains paragraph); `docs/IMPLEMENTATION_STATUS.md`
  (the named-ink note); `archive/PUBAPP_LEDGERS_FULL_2026-08-31.md` (the release-gate story).
- Build settings: the root `Cargo.toml` (members and the three profiles), `.cargo/config.toml`,
  `VERIFY.bat` (the per-crate gate and the release block). Searched every tracked file for
  fast-math, fused multiply-add (`fma`, `mul_add`), target-cpu, target-feature and
  fp-contract; searched for `clippy.toml`, `rust-toolchain` and lint tables.
- Older system: `pubapp-doc/src/transform_table.rs`, `pubapp-doc/tests/transform.rs`,
  `pubapp-validation/tests/determinism.rs`, `pubapp-validation/src/typst_adapter.rs` (the
  concurrent tests), `pubapp-vocabulary/src/frame.rs` and `request.rs` (signed-zero tests).
- Older system's browser window: `pubapp-harness/web/geometry.js`, `pubapp-harness/web/pen.js`
  (its use of the browser's own math functions).
- Newer engine: `verity-engine/src/picture_rotation.rs`, `length.rs`, `distributor.rs`;
  `verity-engine/tests/spacing.rs`; `verity-witness/src/page_diary.rs`;
  `verity-package/src/diary.rs`; `verity-shell/src/native/new_engine.rs` (the reopen notice);
  `verity-shell/src/native/view.rs` (the zoom scale); `verity-layout/Cargo.toml`;
  `verity-corpus/tests/corpus.rs`. Searched all `verity-*` sources for doubles, sine, cosine,
  square root, power, threads and hash-ordered collections.
- History on main: `git log -S` and `git log -G` for the outer-box version number and for the
  placer's rules number; commits 249e60501 and b11fe7812 read in full.
- Faults: `PUBAPP_OPEN_FINDINGS.md` at HEAD, searched for determinism, bit, platform, libm, fma,
  parallel, rayon, hash order, ulp, Linux, signed zero; status from the saved sweep output.
- Earlier cards leaned on: LESSON_NUMBERS_C (L27 to L30) and LESSON_DOCUMENT_H (L49 to L52).
- Not read: the owner's memory notes outside the repository (the rules allow only the repo).

This card holds no old code.

Sources: [code] read from source or build files; [test] read from a test; [note] read from a
comment, document, ledger row or commit message. A unit is one quarter-EMU, 1/50,800 point, the
newer engine's length unit. "Ulp" means one unit in the last place of a double.

## L106. The precision note and the five rules: fast-math, fused multiply-add, sum order,
## machine math functions, parallel work

What the note says, both systems' shared record (ADR 0006):

- The concise record and the full archived record name none of the five by name: no word on
  fast-math, fused multiply-add, the order of sums, the platform's math library, or threads
  [note: both files searched]. Its rules are about exact domains: page lengths as whole
  numbers of 1/65,536 point (`LayoutUnit`), ratios and turns in their own exact types,
  admission checked on the source value, one canonical owner for each float that stays in
  identity (it folds minus zero), and each tolerance justified one by one [note].
- On machines it says: Windows x64, Linux x64 and Linux ARM64 are the named evidence targets;
  "no cross-platform determinism claim is made" until the hosted Linux records exist [note].
  The full record adds that the determinism suite ran on one machine only, that Typst claims
  its own scalar is cross-platform deterministic, and that "nothing here has tested that
  claim" [note]. It holds the build profile and feature set constant across the planned
  comparison [note].
- It says one version owner per boundary and "There is no GeometryKernelVersion" (decision 7)
  [note].

Fast-math:
- Not written down and not set. No profile, config file or flag in the tree turns it on or
  off; the only hit for the word is an archived design transcript about a graphics shading
  language [code: grep of all tracked files]. The profiles set only debug information, link-
  time optimisation, code-generation units and symbol stripping [code: `Cargo.toml`]. The
  cargo config sets the build folder, job count, test thread count and network flags [code].
- Held by nothing that names it. Both systems.

Fused multiply-add:
- Not written down. No call to a fused multiply-add appears in any crate, older or newer
  [code: grep]. No target-cpu or target-feature setting exists anywhere [code: grep]. No test
  checks for it. Both systems.
- The older sine table's comment states the assumption the older system leaned on: IEEE-754
  gives bit-identical results for add, subtract, multiply, divide and compare, so every other
  operation in the older matrix type "is reproducible on any machine" [note:
  `transform_table.rs`]. No test built the code two ways to check that.

Lints:
- The gate runs clippy on every crate with all targets and features and warnings as errors
  [code: `VERIFY.bat`]. There is no `clippy.toml` and no lint table; no float lint is turned on
  beyond clippy's default set [code: grep]. One lint is turned off, module-wide, in the older
  sine table, so a 45-degree entry is not replaced by the library's named constant and the
  table stays what its generator wrote [code, note: `transform_table.rs`].

The machine's own math functions:
- Older system: written down and held by data. The older matrix type takes sine and cosine
  from a frozen table of 901 doubles because the platform's sine "may differ by an ulp between
  operating systems, libm versions and target features", and a stored matrix puts the result
  inside the document's identity [note: `transform_table.rs`]. The table was made once from a
  60-digit Taylor series and rounded once; it is never regenerated by a build [note]. Test:
  `the_frozen_table_agrees_with_the_platform_libm_to_within_one_ulp` (pubapp-doc
  `tests/transform.rs`) holds the table within 1.51 times 10^-15 of this Windows machine's
  library (card C, L29) [test]. Only the platform's sine was ever compared, on one machine.
- Older system, paint time: where a turn is only painted, the last bit is called "invisible"
  and the platform's functions are used [note: `transform_table.rs`]. A named ink with a Lab
  alternate is read on screen through the platform's power function; the note says this is not
  bit-identical across platforms, never enters the state hash, could move a media-neutral
  export digest on a host with another math library, and that no such host was measured
  [note: `docs/IMPLEMENTATION_STATUS.md`].
- Older system's browser window: its pen tools compute subdivide and bevel with the browser's
  own square root of a sum of squares and its own sine and cosine, and post "the points it
  produced"; the document stores those points, not the operation [code: `pen.js`; note:
  DEBT-8, an accepted debt in the ledger's section 4; open per the sweep, which lists it with
  a code signal (corrected 2026-12-05 by cross-check; agrees with shape card 4, L117)].
  No note or test compares those results across browsers: **not found** (searched `pen.js`,
  `geometry.js`, the ledger and the browser tests' names).
- Newer engine: no geometry calls a math library function. No `verity-*` source calls sine,
  cosine, tangent, arc tangent, square root, hypotenuse, power or exponent [code: grep]. Turns
  use a fixed 59-step shift-and-add method on whole numbers scaled by 2^60 (card C, L29)
  [code]. A length is a whole count of units; a double is admitted only if it is finite, in
  range and exactly on a unit, and otherwise refused [code: `Length::from_points`]. Doubles
  appear for drawing only [code: `drawing_coefficients`, `drawing_corners`, `to_points`].

The order of sums:
- Older system, the browser against the server: written down and held by a test. The
  browser's millimetre-to-point and point-to-millimetre conversions were rewritten to do the
  same operations in the same order as the Rust they mirror, "in operand order, not merely in
  value", so each direction is bit-identical [code, note: `geometry.js`]. That was found
  insufficient (see L107, P8-140) and untouched fields now cross in points.
- Older system, unordered collections: held by a test. `no_hash_ordered_collection_is_walked_
  in_composition` (pubapp-validation `tests/determinism.rs`) counts every spelling of a
  hash-ordered map or set in the composition sources exactly (27 at HEAD) and checks 11 named
  bindings are never walked [test]. Its first form could not fail, because its count only grew
  truer when a binding was added: P8-141, closed 2026-08-08, by audit; repaired by making the
  count exact [note]. The platform contract credits "every hashed collection is ordered
  canonically and censused for it" [note: `PUBAPP_PLATFORM_CONTRACT.md`].
- Newer engine, summing along a line: written as a rule and held by tests. Before commit
  b11fe7812 (2026-11-21, owner ruling "Exact sums"), each letter's width and spacing were
  rounded to whole units on their own and the roundings added up along the line [note: commit
  message]. Since then the placer adds every advance exactly as parts of a unit, rounds each
  left edge once, and starts again from nothing at each line and at each tab stop; the placer's
  rules number moved to 5 [code, note: `distributor.rs`]. "The placer" in this card is the
  distributor, `verity-engine/src/distributor.rs`. The separate crate `verity-placer` has no rules
  number, and no other crate depends on it at this commit (corrected 2026-12-10 by cross-check)
  [code: every manifest]. Measured on one imported magazine page against its source PDF: largest
  distance of a left edge from the source fell from 23 units to 8; lines matching the source to
  the unit went from 2 to 9 of 98 [note: commit message]. The 9 held at that commit only. Later
  commits on main the same day give 98 of 98 (e19e4c9ec), 111 of 111 (57b934a97) and 113 of 113
  (45485c3e6); each says no gate and no review had passed over it (corrected 2026-12-10 by
  cross-check) [note: commit messages]. Tests:
  `the_parts_of_a_unit_are_added_up_along_a_line_and_each_edge_rounded_once`,
  `spacing_that_falls_between_units_is_added_up_along_a_line`, `each_line_adds_up_from_nothing`
  (verity-engine `tests/spacing.rs`): letters 400 and a third wide land at 0, 400 and 801
  [test]. Ledger row: none found (searched "exact sums", "rounded once", the rules number).
- Newer engine, unordered collections: no census test exists in the `verity-*` crates [code:
  grep]. The hash maps and sets read in its placement, view and project code are used for
  lookups and duplicate checks, not walked to add numbers [code: `distributor.rs`
  `compare_labels`, `verity-placer` contexts, `project.rs` id checks, on the uses read].

Work done in parallel:
- Older system: Typst 0.15.1, which both systems compose text with, lays out runs of pages on
  several threads under rayon whenever page geometry changes mid-document, and collects the
  results in order "so parallelism cannot reorder output" [note:
  `PUBAPP_PARALLEL_COMPOSE_FEASIBILITY.md`, `typst_adapter.rs`]. Held by tests:
  `a_two_run_chain_composes_identically_warm_cold_and_concurrent` and
  `two_composers_on_two_threads_agree_with_a_serial_baseline` (pubapp-validation
  `src/typst_adapter.rs`) [test]. The perturbed-environment test sets the thread-count
  variables to 1; its note says nothing in the crate reads them yet [test, note:
  `the_digest_is_the_same_under_a_perturbed_environment`].
- The gate's test threads are capped at 8 because 16 turned two tests red through shared
  process state; that cap is about test isolation, not geometry [note: `.cargo/config.toml`].
- Newer engine: no geometry code starts a thread [code: grep of `verity-engine`, `-witness`,
  `-journal`, `-placer`, `-view` sources]. `verity-layout` depends on the same Typst 0.15.1
  [code: `Cargo.toml`]. A test that composes in the newer layout crate on several threads and
  compares: **not found** (searched test names in all `verity-*` crates).

Faults that followed from an order that could vary:
- In geometry sums: **none found**, in either system (ledger searched for parallel, rayon,
  concurrent, order, accumulate, hash order). The one hash-order fault is the census that
  could not fail (P8-141, above), not a wrong answer.

Summary of what held what:
- Build setting: none of the five, in either system. The planned cross-platform job pins the
  compiler version, Rust 1.97.1 [note: full ADR record; `.github/workflows/`].
- Lint: none of the five.
- Test: the platform's sine (older, one machine); browser operand order (older window);
  hash-order census (older); exact line sums (newer); the parallel page-run lane (older).
- Only written: fast-math and fused multiply-add are not even written; the IEEE assumption is
  written in one comment (older).

## L107. Did two machines, compilers, builds or runs give different bits?

Two machines (operating systems or processors):
- Never measured, in either system. Every recorded run was Windows x86-64 [note: P8-292]. The
  hosted Windows x64, Linux x64 and Linux ARM64 job exists as an instrument; a local Windows
  record exists; no Linux record and no verdict exist in the tree [note: ADR 0006 decision 9;
  `PUBAPP_PLATFORM_CONTRACT.md` section 4]. P8-292 ("have never run off Windows"), open per the
  sweep. The determinism pins "are same-process" [note: `docs/IMPLEMENTATION_STATUS.md`].
- Newer engine: no cross-machine record or note found (searched `verity-*` sources and tests,
  docs, ledger). Its gate runs only on this Windows machine [code: `VERIFY.bat`].

Two compilers or targets:
- Older system, native x86-64 against wasm32 (first run 2026-08-24, commit 086c13bac, from a
  scratch folder; rebuilt in the tree 2026-08-25, commit 3132857b7; dates corrected 2026-12-10 by
  cross-check): the layout digest
  of the default fixture was identical, 0 bits different, under the same engine identity
  [note: `PUBAPP_PLATFORM_CONTRACT.md`; `spikes/wasm-twin`]. Found by a spike run by hand, not
  by the gate [code: `VERIFY.bat` names no wasm step]. The note says this rules out a
  dependence on x86-64 code generation but is not a second operating system [note].
- Newer engine: **not found**; no test or spike built it for a second target.

Two build settings (debug against release):
- Older system, the gate: every crate is tested in the debug profile; the determinism file
  alone is also run in the release profile, three fresh release processes must print the same
  digest, and `the_emitted_source_hash_is_pinned` checks one fixed BLAKE3 of the emitted
  source, so debug and release must agree on it [code: `VERIFY.bat`; test]. This release step
  was lost when the gate was rebuilt and restored: P8-200, closed at cdb94cc [note]; held by
  `the_repository_gate_runs_this_file_against_the_release_binary` [test].
- Older system, a result that differed by build: the first full release gate found a page-
  index insertion written inside a debug-only assertion, so the release build dropped the
  insertion; a "direct example of build profile becoming an unauthorized input to truth"
  [note: `PUBAPP_LEDGERS_FULL_2026-08-31.md`]. No ledger row; the record says a release-gated
  shared-page proof and two export tests pin it, without names [note].
- Older system, P8-618 (open per the sweep): a debug build panics composing a German grid
  table at one line position, inside Typst's debug-only check; a release build takes the
  other branch and composes. Read, not run in release for this case. Found by an audit sweep;
  none caught it as a product test [note].
- Newer engine: the gate tests the `verity-*` crates in the debug profile only; the release
  block covers only `pubapp-validation` [code: `VERIFY.bat`]. No test built the newer engine
  two ways.

Two runs on one machine:
- Older system: warm, cold, edit-away-and-back, three separate processes and six perturbed
  environments must give equal digests, on both emission paths [test: `determinism.rs`]. The
  two-pass path had no such cover until P8-236 (closed 2026-08-16, 2984d9b) [note]. No
  disagreement between runs was recorded (ledger searched).
- Newer engine: `runs_the_same_twice` (verity-corpus `tests/corpus.rs`) runs each corpus
  script twice in one process and requires the same view, labels and records [test].

Two implementations of one conversion (the older browser window against the older server):
- P8-140, closed 2026-08-08, found by the second sources-of-truth and determinism audit and
  reproduced in node [note]. The browser converted with a pre-divided constant; Rust did a
  multiply then a divide. Over 601 whole-millimetre page edges the browser's point-to-
  millimetre answer differed from Rust's on 116; the round trip back to points changed the
  value on 54; Rust's own round trip changed 0 [note]. Example: a stored width of exactly 360.0
  pt became 126.99999999999999 mm (one ulp below 127) and came back as 359.99999999999994 pt,
  one ulp below 360 [note].
- What it changed further on: the state hash reads the bits, so a gesture that changed only
  the column count advanced the revision, wrote a journal record, used an undo step and moved
  the state hash; the accepted envelope was retired as behind. The page printed the same.
  Each value drifted once or twice, then settled [note]. A re-imported template library could
  match on paper and differ in the hash [note].
- Matching the operand order was measured insufficient: 22% of 200,000 point-born values
  still drifted through points to millimetres and back [note]. Repair: untouched fields cross
  in points verbatim. Held now by `a_variant_geometry_round_trip_is_a_canonical_no_op`
  (pubapp-harness `src/tests.rs`) [test].

Same value, two bit patterns (older system, one machine):
- Minus zero against zero (sign bit only). P8-199 (closed at 98e1594): a move to minus zero
  spent a revision, a record and an undo step while the hash did not move (card H, Faults).
  P8-226 (closed, work at c2c55b3): one slot comparison read raw bits and another folded minus
  zero, so a gutter could split one run into two compositions under one state hash; held by
  `the_signed_zero_fold_covers_gutter_width_and_height` (pubapp-vocabulary `src/frame.rs`).
  P8-237 (closed at 993094f): the composition-input hash read eleven floats raw while the state
  hash folded them, giving one document two input identities; held by
  `a_negative_zero_is_the_same_composition_input_as_a_positive_one` and
  `every_float_in_the_composition_identity_goes_through_one_door` (pubapp-vocabulary
  `src/request.rs`) [note, test]. All three were found by audit or review, not by a test.

Newer engine, a display value compared across two threads:
- The window's zoom is a whole count of steps of 1/1,024 pixel per point, exact as both a
  32-bit and a 64-bit float, "so a scale is the same number on both threads"; held by
  `a_scale_is_a_whole_count_of_steps_exact_on_both_threads` (verity-shell
  `src/native/view.rs`) [code, test]. No fault row found.

## L108. The newer engine's outer-box version number

What it was for:
- The newer engine's turned-picture outer box carries an unsigned 8-bit method number, 1. Its
  comment says the journalled method uses the fixed-point coefficients, that the bounds and the
  hit test refer to the map it gives, and "Keep replay stable" [code: `picture_rotation.rs`,
  the constant `ROTATION_EVALUATOR`].
- Where it goes: into the page diary (the witness copy saved beside the package), with the
  angle, written as microdegrees when exact and nanodegrees otherwise, and the four outer-box
  edges in units [code: `page_diary.rs`]. It is not written into the journal: no
  `verity-journal` source names it [code: grep]. The outer box itself is not journalled; it is
  worked afresh from the stored angle and rectangle each time (card H, L52) [code].
- No code reads the number to choose a method; there is only one method [code: grep for the
  constant's uses, three, all in `page_diary.rs` and its source file].

Was it ever raised:
- No. `git log -S` and `git log -G` on main find one commit, 249e60501 (2026-11-20, "Add
  native picture rotation with nanodegree precision"), which added it at 1; it has not moved
  since [note: git history].

An answer saved under an earlier number, and what the author saw:
- None has existed, since the number never moved. What the code would do: on reopen the
  diary's saved picture evidence is compared with a fresh capture for equality, the number
  included [code: `PageDiary::compare`, `differences`]. A different number or different edges
  give the sentence "Page N, picture M settled rotation changed." [code]. The reopen check
  gathers such sentences and the window reports "The saved page diary differs from the reopened
  result." with the list [code: `verity-package/src/diary.rs` `compare_diary_pages`;
  `verity-shell/src/native/new_engine.rs`]. The saved edges are evidence compared, not read
  back as the document; the fresh box under the current method is what is shown (card H) [code].
- Test of that path: **not found**. No test names the method number or the "settled rotation
  changed" sentence (searched all `verity-*` tests and test modules). The commit that added it
  added no diary test [note: 249e60501 file list].

Other geometry numbered this way:
- Newer engine, text placement: the placer's rules (the distributor's, not those of the crate
  `verity-placer`; see L106) carry a name and a number, now 8, put into the label of every
  placement it makes. Text set through Typst carries another rules name, "Typst positions and
  authored line box version 2" (corrected 2026-12-10 by cross-check) [code: `saved_pour.rs`].
  `compare_labels` names an ingredient whose version changed [code:
  `distributor.rs`]. Raised from 1 to 8 between 2026-11-17 and 2026-11-21: 3 for quarter-EMU
  widths and heights (2629da342), 5 for exact sums along a line (b11fe7812), 6 for a line start
  between units (e19e4c9ec), and others for spacing, hanging and joined letters [note: the
  constant's comment; git history]. A label difference is recorded by the witness's recovery
  inputs [code: `verity-witness/src/recovery_inputs.rs`].
- Newer engine, other version constants are file formats, not geometry methods: the package
  format, its picture section (2) and its source-import section (3) [code:
  `verity-package/src/lib.rs`].
- Older system: no outer-box number; its shape box ignored the turn (card H, L52). Emitted
  layout carries an emitter version, now 15, raised many times; it enters the state hash only
  inside a sizing capture, which is a record [code: `pubapp-validation/src/emit.rs`; note:
  ledger update of 2026-08-10]. The layout digest, state hash and composition input carry
  labels with versions (layout v4, state v18, input v5) [note: platform contract]. ADR 0006
  forbids a separate geometry-kernel version (decision 7) [note].
- Older system's browser window: no version number on its own geometry: **not found**
  (searched `pubapp-harness/web` for version constants beside geometry).
