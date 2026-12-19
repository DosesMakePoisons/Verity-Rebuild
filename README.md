# Verity rebuild

Verity is a desktop publishing program, being rebuilt part by part. This repository holds
only the new code. The old code is not here, on purpose.

Read these, in this order:

1. `docs/BUILD_GUIDE.md`: what is being built, the rules, and the build order.
2. `docs/CODE_STANDARD.md`: how the code is written.
3. `docs/AGENT_ROSTER.md`: who does what.

## Native editor on Windows

Use the [desktop workspace](desktop/README.md) in this checkout. Its lockfile keeps
the UI and existing typesetter separate from the core. See [D11 editing and limits](docs/plans/D11_NATIVE_DOCKET_2026-12-18.md).

The Full gate lints the desktop workspace and the Deep gate also runs its tests, both
in the release profile. No gate checks the desktop workspace's layout or its outside
code, or plants faults in it. Run `./desktop/Recheck.ps1` as well when changing the
Windows application: it runs the tests in the debug profile, where overflow checks and
debug assertions are on, and adds the release build and a two-process save and reopen
comparison.

## The gate

    cargo xtask maps          rebuild the maps after any change
    cargo xtask gate quick    layout, lints, spelling, hygiene, the parts table, the maps
    cargo xtask gate full     quick, the tests, the checks on outside code, and the desktop
                              lints; needed for a commit
    cargo xtask gate deep     full, known flaws (needs the network), the desktop tests, fault
                              planting in the code changed since main,
                              and the long proofs as each is built; needed for a merge

To plant faults in the whole repository by hand, run
`cargo mutants --workspace --output target --test-tool nextest`.

The gate needs `cargo-nextest`, `cargo-deny`, `cargo-machete`, `cargo-mutants` and `typos`
installed. A missing tool fails its step.

The guards in `.claude/settings.json` use the built gate program, so build it once first:

    cargo build -p xtask

## Where things are

- `xtask/`: the gate program. It is a tool, not a part of Verity.
- `maps/`: the living maps, made by the gate program. Never edit them by hand.
- `docs/briefs/`: one brief per part.
- [Technical debt](docs/TECH_DEBT.md) tracks open work and when to revisit it.
- `docs/lessons/`: lesson cards from the seers, and each role's lessons file.
- `docs/proofs/`: for each part, the list of planted faults and the test that caught each.
- `.claude/agents/`: one file per role.
