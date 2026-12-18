# Hand-off: Codebase Audit for AI-Written Code Faults

**Who asked and why (roster rule A9):** Asked by the owner on 2026-12-18 to audit `verity-rebuild` for the recurring structural, algorithmic, operational, and test-integrity faults that AI-generated code introduces even when the model knows better—and that slip past `clippy`, `rustfmt`, and green tests.

**Run through:** Claude Duet (orchestrating the **Fable**, **Opus**, and **Sonnet** agents inside it, following `docs/AGENT_ROSTER.md` and `docs/CODE_STANDARD.md`).

---

## 1. Scope, Permissions & Rules

- **Repository:** `c:\Users\John\Desktop\Projects\verity-rebuild`
- **May read:**
  - `docs/CODE_STANDARD.md` (especially section 9, *Against the habits of machine-written code*), `docs/AGENT_ROSTER.md`, `docs/BUILD_GUIDE.md`, `maps/ARCHITECTURE.md`, `maps/FILES.md`
  - Workspace crates (`Cargo.toml`): `crates/numbers`, `crates/document`, `crates/record`, `crates/door`, `crates/cli`, `crates/shapes`, `crates/text-seam`, `crates/stand-in`, `crates/placement`, `crates/window`, `crates/studio`, `xtask`
  - Standalone app: `desktop/`
- **May NOT read:** Any old repository (`docs/AGENT_ROSTER.md` rule A10).
- **May change:** **Report files only** under `docs/reviews/ai-fault-audit/` (read-only audit of code; no source edits, no commits, no merges, no pushes — rules A1, A6, A7).
- **Honesty rule (A4):** If a check or command is not run, say so explicitly and stop; never report what an unrun check "would" show.
- **Compatibility guard (`CODE_STANDARD.md` §9):** Never recommend deleting or altering a *published* surface (save-file format, package interface, CLI flag, fixed refusal name) without flagging it as requiring a compatibility ruling. Free deletion applies to private code only.

### What NOT to waste time on (already enforced by workspace lints)
`Cargo.toml` already denies `unsafe_code`, `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `let_underscore_must_use`, `as_conversions`, `arithmetic_side_effects`, `excessive_nesting`, `wildcard_enum_match_arm`, `wildcard_imports`, `unused`, and `unreachable_pub`. Focus exclusively on faults that **pass the compiler, clippy, and existing tests**.

---

## 2. Fault Taxonomy to Audit For

### Category A — Local Control Flow, Fallbacks & Machine Habits
1. **Silent fallbacks & swallowed errors:** `match`/`if let`/`unwrap_or_default()`/`ok()` patterns that quietly return empty values, defaults, or `None` instead of propagating an error or failing fast.
2. **Redundant defensive checks:** Branching on conditions the type system or caller invariant already guarantees.
3. **Additive patching over reshaping:** Extra `if` branches, mode booleans, or special-case arms bolted onto existing functions instead of simplifying the underlying control flow or data shape.
4. **Awkward loops & state flags:** Manual `let mut found = false` flags, deeply tangled branch logic, or overly clever iterator chains where a plain loop (or vice versa) is clearer.
5. **Re-invented helpers & copy-pasted blocks:** Inline re-implementations of existing crate/std utilities, or duplicated 10–25 line blocks across adjacent branches.
6. **Narrating comments & premature ceremony:** Comments restating *what* the next line does instead of *why*; YAGNI wrappers, unused options, single-impl traits, or pass-through layers (`CODE_STANDARD.md` §8–9).

### Category B — System Shapes & Function Choices
7. **Pass-through layer soup:** Modules, structs, or wrappers that only forward calls without owning an invariant, boundary, or state.
8. **Shadow state instead of derived state:** Duplicate caches, mirrored fields, or manual sync steps that can drift out of sync with the single source of truth.
9. **Boolean soup instead of state machines / enums:** Parallel `bool` fields or mode-flag parameters (`bool` traps) that make impossible states representable.
10. **Inverted hourglass splitting:** Either monolithic functions mixing I/O, parsing, and pure rules, or scattered 3-line single-use helpers that obscure linear flow.
11. **Suboptimal primitives & hot-path waste:**
    - Quadratic lookups (`.iter().find()` / `.contains()` inside loops) where a `HashSet`/`BTreeSet`/`HashMap` or index belongs.
    - Multi-pass temporary `Vec` allocations (`.filter().collect()` → `.map().collect()`) on hot paths.
    - Re-instantiating expensive objects (formatters, buffers, parsers, clients, compiled patterns) inside loops or per-event handlers.
    - Serialization/clone shortcuts or regex parsing where a typed/structured parser belongs.
12. **Boundary re-conversion & ambiguous returns:** Re-validating or re-converting the same data inside internal helpers instead of once at the edge ("parse, don't validate"); inconsistent return shapes across sibling functions.

### Category C — Correctness, Failure Modes & Trust Boundaries
13. **Atomicity, durability & partial failure:** Non-atomic read–modify–write sequences, multi-step file/save mutations without rollback/idempotency, or missing crash/short-write handling (especially in `record`, `door`, `document`, `desktop`).
14. **Unbounded work & missing limits:** Unbounded memory/file reads, unbounded queues/caches, missing timeouts or cancellation on I/O, or unbatched serial I/O / unbounded fan-out.
15. **Semantic & edge-case drift:** Off-by-one slicing/pagination, locale/encoding/newline assumptions, time/precision edge cases, or leftover stubs/hardcoded fallbacks.
16. **Boundary & trust checks:** Unvalidated external/file/CLI inputs, leaky error messages, or security/invariant checks enforced only in UI/caller layers (`desktop`, `cli`, `window`) rather than core crates.

### Category D — Test Illusions & Repo Hygiene
17. **Implementation-mirroring & tautological tests:** Tests that mock away the real behavior, assert internal call sequences instead of public contracts, or weaken assertions to stay green.
18. **Happy-path-only coverage:** Missing boundary, empty-input, malformed-input, refusal, or partial-failure cases.
19. **Orphaned private code & convention drift:** Dead private helpers, stale modules/flags left behind by additive edits, or parallel patterns/dependencies introduced alongside existing repo conventions.

---

## 3. Agent Assignment inside Claude Duet

Follow roster rules A5 (one subject per run), A6 (written files), and A11 (spend the strongest model where judgment matters most).

| Stage | Agent / Model | Role & Focus | Input | Output File |
|---|---|---|---|---|
| **0. Orchestrate & Partition** | **Claude Duet Lead (Fable 5.2, High)** | Read `maps/ARCHITECTURE.md` and `maps/FILES.md`. Partition the audit into bounded crate groups so no subagent overflows context. Dispatch Stages 1–3, then run Stage 4 synthesis. | Workspace maps + this hand-off | `docs/reviews/ai-fault-audit/PLAN.md` |
| **1. Broad Sweep (Parallel by crate group)** | **Sonnet 5.5 (Medium)** (`clarity-reader` posture) | Sweep for **Category A** (local habits, silent fallbacks, loop/flag awkwardness, duplicated blocks, narrating comments, YAGNI wrappers) and **Category D** (test illusions, orphaned private code, convention drift). Group crates into 3–4 clean slices: (1) `numbers` + `text-seam` + `shapes`, (2) `document` + `record` + `door`, (3) `stand-in` + `placement` + `window` + `studio`, (4) `cli` + `desktop` + `xtask`. | One crate slice per worker | `docs/reviews/ai-fault-audit/SWEEP_<slice>.md` |
| **2. Deep System & Correctness Audit** | **Opus 5.5 (High)** | Audit **Category B** (system shapes, shadow state, boolean soup, hot-path/algorithmic primitives, boundary re-conversion) and **Category C** (atomicity, partial failure, unbounded work, edge-case drift, trust boundaries). Split across 2–3 focused runs: (1) Core data & save path (`numbers`, `record`, `document`, `door`), (2) UI/layout/app (`text-seam`, `shapes`, `placement`, `window`, `studio`, `desktop`), (3) Tooling & CLI (`cli`, `xtask`). | Targeted crates + Stage 1 notes (optional, or blind for independence) | `docs/reviews/ai-fault-audit/DEEP_<slice>.md` |
| **3. Critical-Seam & Architecture Pass** | **Fable 5.2 (High)** | Focused, selective pass (per roster §10) on the save-defining and cross-crate seams (`record` ↔ `door` ↔ `document`, `numbers`, `text-seam`, and `desktop` ↔ core boundary): look for systemic design drift, mismatched invariants between crates, and subtle "looks right locally, breaks systemically" shapes. | Cross-crate seam files + `maps/ARCHITECTURE.md` | `docs/reviews/ai-fault-audit/SEAMS_FABLE.md` |
| **4. Finding Verification** | **Opus 5.5 (High)** (`finding-checker` role) | Independently inspect every Medium/High finding from Stages 1–3 against the actual code and tests. Classify each as **Confirmed**, **Disproved** (with reason), or **Unresolved** (naming missing evidence). Reject lint-false-positives and purely stylistic nitpicks. | All Stage 1–3 reports + cited files | `docs/reviews/ai-fault-audit/VERIFIED_FINDINGS.md` |
| **5. Final Triage & Report** | **Claude Duet Lead (Fable 5.2, High)** | Deduplicate confirmed findings, separate **private fixes** from **published-surface items needing an owner ruling**, rank by impact vs. effort, and produce an actionable summary for the owner (including counts of disproved findings per W3). | `VERIFIED_FINDINGS.md` | `docs/reviews/ai-fault-audit/SUMMARY.md` |

> **Cost & independence notes:**
> - Keep **Fable** strictly on Stage 0 (coordination), Stage 3 (critical cross-crate seams), and Stage 5 (final triage).
> - Do not use **Opus** for routine comment/naming sweeps—leave those to **Sonnet**.
> - If a Stage 1 or Stage 2 worker needs symbol-usage lookups across crates, delegate quick lookups to **Haiku (`lookup`)** rather than burning Opus/Fable turns.
> - Remember roster rule A3: any *fixes* that later come out of this audit still follow the normal builder + other-family review + gate workflow.

---

## 4. Required Finding Format

Every worker in Stages 1–3 must emit findings in this exact structure so Stage 4 (`finding-checker`) can verify them mechanically:

```markdown
### [ID] Short title
- **Category:** A1–D19 (from Section 2)
- **Severity:** High | Medium | Low
- **Surface:** Private | Published (needs compatibility ruling)
- **Location:** `path/to/file.rs:L10-L42` (exact symbol name)
- **What the code does:** 1–3 factual sentences citing the exact code.
- **Why it is a fault / suboptimal:** Concrete failure mode, drift hazard, or cost (not vague taste).
- **Human-idiomatic alternative:** Brief description of the cleaner shape (no patches written to source).
- **Verification hint:** Exact invariant, test, or scenario for `finding-checker` to check.
```

If a slice has no findings in a category, state **"None found"** and list the files actually inspected (never leave silent gaps).

---

## 5. Stop Conditions & Deliverable

The hand-off is **complete** when:
1. All workspace crates and `desktop/` have been covered by Stage 1 (Sonnet) and Stage 2 (Opus), and cross-crate seams by Stage 3 (Fable).
2. Every High and Medium finding has passed through Stage 4 (`finding-checker` on Opus) with a verdict (`Confirmed` / `Disproved` / `Unresolved`).
3. `docs/reviews/ai-fault-audit/SUMMARY.md` is written with:
   - Executive counts (inspected files, raw findings, confirmed, disproved, unresolved).
   - **Actionable Confirmed Findings** grouped by priority:
     1. *Correctness, save-safety & trust boundaries*
     2. *System shapes, state hazards & performance*
     3. *Test illusions & missing guards*
     4. *Local machine habits & dead private code*
   - **Items requiring an owner ruling** (anything touching published surfaces or `CODE_STANDARD.md` / `BUILD_GUIDE.md`).
   - Recommended next-step order if the owner chooses to fix them (batched into small, single-purpose follow-up tasks per `CODE_STANDARD.md` §10).
4. **Zero source files modified** and **no commits made** (verify with `git status`).
