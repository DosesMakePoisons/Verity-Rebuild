# D11 · Native Docket editing

**18 December 2026 · Native editor integration on D10 `7b42086`**

John grouped the first three [language plan](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md) tasks in D11. Start in Stage 0 and steps 1–2. Before Apply, follow steps 2–4 for authority, revision checks and history. The native host consumes the same Rust operations as the editor. The desktop workspace includes the D10 native host changes.

## First working path

| Part | Source and responsibility |
|---|---|
| Reader and diagnostics | [Studio](../../crates/studio/src/code/bindings/read.rs) reads a numeric fragment. Keep original byte ranges, scalar columns, comments and spelling. [Decimal reading](../../crates/studio/src/code/units.rs) also serves physical dimensions. Only dimensions trim redundant trailing places. |
| Named values and references | [Studio](../../crates/studio/src/code/bindings.rs) collects the names before resolving uses, so forward references work. Reserve trial identities against a copy of Document's counter. Use the resolved identity during edits. Appending a new input leaves earlier assignments intact. A complete read creates a fresh scope. Never carry a handle or an ID from one independent read into another. |
| Exact calculation and dependencies | [Document](../../crates/document/src/calculation.rs) schedules each formula after its inputs, detects cycles and records reverse links. Use [Numbers](../../crates/document/src/calculation/number.rs) for checked decimals and ratios. Preserve authored places. Recalculate dependents only while results change. The trial still copies the plan and scans its order on each change. Measure larger graphs before scaling this approach. |

```text
value @density = 1000 [kg/m³]
value @speed = 3 [m/s]
formula @pressure [Pa] = ratio(@density * @speed^2) / 2
```

Increase speed to 4 m/s. Pressure goes from 4500 to 8000 Pa. The explicit `ratio` also permits fractional speeds without implicit decimal division. The numeric reader accepts named values, formulas, parentheses, signs, four arithmetic operators, squares and `ratio`. Its unit vocabulary is kg, m, s and Pa. The trial bounds are 65,536 bytes, 256 entries, 32 expression recursion levels, unit term powers up to 16 in magnitude and 128 bytes for a replacement. The native editor accepts up to 12 declarations of 96 characters each, one per line. The token reader handles alphabetic names, ASCII digits, underscore, common combining marks and hyphenated handles. Full Unicode classes, bare IDs and other grammar entry points still need work.

## Editing an asset on Windows

Build the [native host](../../desktop/README.md) and core from the same revision of `main`. From `desktop` run `cargo build --release --locked --offline`. Start `target/release/verity-c11.exe` with an optional publication path. Select one object on the page. F6 or the footer opens Docket. Previous and next select objects on the active page. The code is a projection of that selection. The light block follows changes and the active number appears in gray. Hiding the pane skips painting the projection.

- Drag or resize the object, rotate it, change a ribbon field, or edit a number in its declaration. Use the step buttons for a single increment. F7 enters the first field. Tab advances, Enter applies and Escape discards a draft. Ctrl+S applies a valid pending edit before saving. Use Apply or Cancel before clicking other controls or using history. Incomplete entries stay private and block saving or closing. The page preview outlines the proposed geometry.
- The first five fields are `@left`, `@top`, `@width`, `@height` and `@angle`. Positions and sizes use whole page units. Angles use tenths of a degree in the interval from −180 inclusive to 180 exclusive. Refuse inexact source placements. For ordinary literal geometry the page is the sole stored authority. Each accepted change uses one existing artwork history entry including anchored frames.
- On a standalone shape or photo choose Add, accept `value @gap = 5`, then edit the first line to `formula @left = @gap * 3`. Changing gap to 7 moves the object to 21. A visual change cannot silently replace a calculated target. Edit its inputs or change its declaration back to a value. Flow adds the pressure example as a group. An empty extra line edit removes that definition if no references break.
- Custom source is scoped to one object in `org.verity.docket.v1`. The host evaluates all five fields and checks the resulting placement on load, including history. It saves the source and the corresponding page snapshot together in the existing magazine journal. Numeric identities belong to that read. Page identity, selected object and its starting state must still match before applying a draft. Other package payloads and native insert content keep their own editors.
- Save, reopen and use the Docket's artwork Undo and Redo buttons, including after reopening with no selection. Text editing keeps its own history. The Docket does not restore transient selections or uncommitted text from disk.

## Verification and limits

Run the [Stage 0 cases](../../crates/studio/tests/cases/shared_language.rs) and [numeric comparisons](../../crates/studio/tests/cases/bindings.rs) with the workspace gates. In the desktop workspace run `cargo test --release --locked --offline`. Native checks use the magazine editor, its event routes and its actual file reader. The earlier overlay and browser timings do not measure this editor.

This increment covers selected artwork and its local numeric calculations. Whole publication scripts, references across objects, arbitrary editing of insert bodies, the full [grammar](DOCKET_GRAMMAR_2026-12-18.md), accessible author trials, X13–X15 and replacement of Typst remain later build work. Measure visible input latency on representative hardware before setting performance targets.
