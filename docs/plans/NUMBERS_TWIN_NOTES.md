# Numbers twin builder notes

Quick and Full both exited 0 in the `numbers-twin` worktree. Full reported 4 seconds. The work is
uncommitted.

## Build and checks

I implemented T1 through T21 and ran the T22 maps and gates. T4 landed with its first callers, as
directed. The C16 amendment was built into the relevant tasks. All 78 function and method
signatures matched plan section 2, including parameters, return types and owning types. The crate
exposes 12 public modules, 17 public types, nine public constants and eleven refusals.

The one private module, `fraction`, holds common-factor cancellation, checked division and exact
rounding. It compares the remainder with the rest of the divisor so a half can be recognized even
at the working limit. The unrounded-position and binary-exponent helpers stay in the modules that
use them.

I found no signature that required a change. I followed the amended plan for
`ChildSteps::to_length`, `Decimal::to_ratio` and `Decimal::to_angle`. Their return types admit
`working_fault`, which no input causes. Cargo added the new workspace package to `Cargo.lock`. The
maps command regenerated the three tracked maps.

At T1 the prescribed empty test frame made nextest exit 1 with `no tests to run`. Clippy
identified unchecked divisor operations and a documentation issue at T5, and excessive nesting at
T18. I corrected those and reran the checks. The final crate build, all-target Clippy, formatting
and nextest each exited 0. Six builder tests exercise refusal names, very large binary angles,
tiny signed products, the exact-loss boundary, unrounded positions and decimal and ratio
arithmetic.

## Maps and gate output

```text
$ cargo xtask maps
wrote maps/ARCHITECTURE.md
wrote maps/FILES.md
wrote maps/ITEMS.md
exit code 0

$ cargo xtask gate quick
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
exit code 0

$ cargo xtask gate full
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
tests: passed (3 s)
unused outside code: passed (0 s)
outside code: passed (0 s)
full gate: passed in 4 s
exit code 0
```

Cargo also reported Windows access-denied notes while finalizing incremental compilation caches.
The compiler said a subsequent build could lose cache reuse.

## Remaining checks

The independent cases, comparison with the other build, Deep gate, fault planting and blinded
review remain outstanding. Used-by lists and the bounds beside unreachable branches still need
human review. The builder checks cover selected inputs.
