# Numbers: the lead's answers to the plan's open points

**Written 2026-12-10 by the lead. The plan and the task list are the planner's; this file
answers the fifteen points the planner listed for the lead (C1 to C15 in section 3 of
`NUMBERS_TASKS.md`), so the case writer and both builders start from one answer. Where a
point is the owner's, it says so and gives the answer the builds use until he rules.**

| Point | Answer | Whose |
|---|---|---|
| C1 | Taken as the plan has it: the check that mixing the grids does not build is one case in the one test program, and it runs `cargo check` on a throwaway workspace. This departs from the brief's words, which said it could not be a case and that a second program needed the owner's word. No second program is made. Told to the owner. | Lead; the owner may turn it |
| C2 | The lint `let_underscore_must_use` joins the workspace list in the top `Cargo.toml` (done 2026-12-10), so no part can drop a rounding with `let _ =`. It enforces standard section 6. The crate's own `#![deny]` of it stays, as the plan has it. | Lead |
| C3 | Until the map tool checks used-by lists, the reviewers check them. | Lead |
| C4 | Taken: the case reads the crate's source to show no public item names a double. | Lead |
| C5 | `Ratio::new(top, bottom)` keeps two `i64`s, an exception to standard section 5, because a ratio is written top over bottom everywhere. | Lead; the standard is the owner's |
| C6 | `ChildSteps::to_length` is kept beside `scale_to_length`: it cannot be refused, so it has no `Result`. | Lead |
| C7 | Taken: where an operation is never refused, the bound that shows a step cannot wrap is written beside it. | Lead |
| C8 | Taken: the builder's own checks live in `tests/cases/build_cases.rs`; every other file under `tests/` is the case writer's. The lead joins the two `tests/cases.rs` files when the worktrees meet. | Lead |
| C9 | The Full and Deep gates are timed on the first build. A budget is raised only by the owner's ruling (B3). | Owner, when measured |
| C10 | Taken: a used-by list names the items of the part that call the item. | Lead |
| C11 | The new terms are in guide section 2 as of 2026-12-10: loss and exact loss, rounding, negate, quarter turn, bits, origin. | Lead |
| C12 | The two guide rows wait on the owner (`NUMBERS_GUIDE_CHANGES.md`, changes 10 and 11). The builds follow the brief. | Owner |
| C13 | The plan's wording of each refusal stands until the owner rewrites it; he writes what users read. Both builds use the plan's words exactly, so they do not differ. | Owner |
| C14 | The throwaway workspace is made under the system's temporary folder, named for the process and the case, as the gate program's own fixtures are (X5), not under `target`. Rule B7 is then not in question. | Lead |
| C15 | Taken: the four card cases are not owed as such; Chi 13 "at the limit" and Dbl 3 carry their point. | Lead |
| C16 | **Ruled by the owner on 2026-12-10 ("Yes, a refusal").** A branch that no input can reach returns a refusal under one fixed name of its own, never a made-up value and never another cause's name. The lead proposed the name `working_fault`; the owner writes the words users read. It replaces the made-up values in `Decimal::to_ratio`, `Decimal::to_angle` and `ChildSteps::to_length`, which therefore return a `Result`, and the unreachable `angle_range` in `angle_from_bits`. It also replaces every other range refusal that only an unreachable branch returns (clarity read, A1 to A7). This changes C6: `to_length` now has a `Result`. The planner amends the plan and the task list; the builds and the cases follow. | Owner |
