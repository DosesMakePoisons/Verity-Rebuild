# Findings: blinded review of commit af98824

**Review by ChatGPT, pasted back by the owner on 2026-12-04. Each finding was then given to
its own finding checker (Opus 5.5), which tried to disprove it in a throwaway copy of the
repository.** The order is `REVIEW_af98824_HANDOFF.md`.

All four were confirmed, at af98824 and still on `main` at 7f7611d. All four were fixed on
2026-12-04, on the owner's word: a builder changed the code and a case writer added cases from
the interface alone. Every fault planted in the changed code was then caught.

| # | Rule | Where | What is wrong | The checker's case | Size |
|---|---|---|---|---|---|
| 1 | H8 | `xtask/src/manifest.rs`, `read_header` | A dependency under a table such as `[target.'cfg(windows)'.dependencies]` is dropped without a word, because the header is cut at its first dot. | A part using `verity-door` and an outside crate there gave no use and no violation; the same two under `[dependencies]` gave both. In a scratch workspace the forbidden use between parts passed `cargo-deny`, `cargo-machete` and the maps too. | Fix before a core part relies on H8 |
| 2 | B3 | `xtask/src/gate.rs`, `budget` | A budget that is unreadable, missing from the file, or a missing file turns the time check off without a word. | `full invalid`, no `full` line and no file each gave "full gate: passed"; `full 0` failed as it should. | Should be fixed |
| 3 | M1 | `xtask/src/maps.rs`, `public_items` | The map misses public items whose declaration does not start with one of seven fixed prefixes. | `pub async fn`, `pub extern "C" fn`, `pub static`, `pub use`, `pub union`, `pub unsafe fn` and `pub unsafe trait` each gave nothing. Whether `pub(crate)` items count as public is not defined anywhere. | Should be fixed |
| 4 | X6 | `xtask/tests/cases.rs`, the case "M6 the same inputs give the same maps" | The case cites M6, but checks that two runs give the same maps, which serves M2. It likely cannot fail: no fault planted so far made it fail, and the map code holds nothing that could differ between runs. `XTASK_FAULTS.md` has no M6 row. | Read from the code and the untracked fault-planting logs; nothing run. | Should be fixed |

**Found by the checkers beyond the review**

- The 47 cases named "A7 ..." check roster rule A7 (no agent commits), but the guide also has
  a rule A7 (a brief walks through one editing session). The names did not say which they
  meant. Fixed: they now cite "roster A7".
- Two cases named "B2 ..." check how failures are reported, which is closer to X2 than to B2.
  Fixed: they now cite X2.
- `XTASK_FAULTS.md` named no catching case for A7, B2, B3, B7 or M2. Fixed: it now names them.
- In a copy that is not a git repository, the spelling step scans `target/` and fails.

**How each was fixed**

1. H8: the reader now reads dependency tables under `target.<platform>`, the dotted
   single-dependency form and the old underscore spellings. Any line it cannot follow is a
   gate failure naming the manifest and the line, never dropped.
2. B3: a missing file, a missing line, two lines for one level, or a value that is not a
   whole number each fail the gate with a line saying which. The reader moved to
   `xtask/src/budget.rs` to keep `gate.rs` under 400 lines.
3. M1: the map lists every item whose visibility is exactly `pub`, with any of `async`,
   `unsafe`, `safe`, `extern "ABI"`, and `static`, `use`, `union` and `extern crate` items.
   Whether `pub(crate)` items count is left for the owner's ruling.
4. X6: the case now cites M2 and runs on a tree of 7 crates and 18 files, so a map that
   depended on anything but its inputs would almost surely differ between the two builds.
   Every fault planted afterwards was caught; whether this one case catches one alone has not
   been shown.

**Left open by the fixes**

- The root `Cargo.toml` is never read by the parts check. It holds no `[package]` today.
- `#[macro_export] macro_rules!` items are public but not listed in the item map.
- A budget file with Windows line endings, or a line such as `fullish 60`, is not covered by
  a case.
