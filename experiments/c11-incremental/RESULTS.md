# C11-N incremental magazine editor · December 17, 2026

Open Verity/Verity.exe or the Verity C11 Magazine desktop shortcut. The previous shortcut is in proof/previous.lnk. The adjacent Editing-20261217-04 and Carbon-review-20261217-01 directories remain unchanged. This isolated copy uses the same v11 file format.

## Decision

Use Carbon21's paragraph reuse algorithm with C11-N's own line breaker, spacing, title handling and frame editing. The negative control in negative/check admitted a stale first line in six cases (straight and curved layouts at 40, 400 and 1,000 frames). It is deliberately separate from the repaired code. C11-N does not expose Carbon's constructor that accepts an arbitrary old placement.

Door checks the requested revision and plan before asking for layout. A session retains one immutable answer. Exact reuse requires the same document and owner, styles, ordered paragraph allocations, engine and font token, direction, rooms, title rule and geometry token. A proposed layout may replace the cached answer even when cancelled. It cannot become current without the same checks. Changed text restarts composition at the first differing paragraph. An unchanged tail is reused when its first line returns to the identical slot. Source positions are adjusted for split and join. Changed answers undergo structural replay. Different frame plans and font instances force full composition. Engines without a token use full composition.

## Evidence

- proof/stale-before.log records the unmodified Carbon probe. proof/optimized.log records 56 passing release tests including stale stamp and trial rejection, abandoned and rejected edits, no line calls on an unchanged read and full composition on font replacement.
- Real Windows Georgia and Segoe UI. 24 steps per composer compared all rows including stops, remainder, selection and serialized story data with caching disabled in a second editor. These included crossing the pages 3–4 boundary, accented typing, Backspace, Delete, Tab, Enter, Undo, Redo and font changes. Line calls were 93 versus 742 for Greedy and Balanced, 112 versus 757 for Knuth–Plass. The frame test also compares live resize, cancellation, commit, Undo and Redo with fresh composition.
- One optimized run of 30 accented insert/backspace pairs took 4.57 ms with reuse versus 28.77 ms without, with 240 versus 1,680 line calls. This measures the editor input path on one machine, excluding window presentation. It is not a general latency guarantee. Paragraph comparison and structural replay still scale with story length. Long real-font publications remain unmeasured.
- proof/core-final.log has 644 passing core tests. proof/clippy.log covers the app. Run 6d46d50c7751438b9838b7745ae73c28 under proof includes debug tests, native release executable, separate-process save/reopen/continued edits and pixel comparisons. proof/prior.txt compares all 19 PNGs with Editing-20261217-04 run a2500ce0b4434c3aada4a5dec9130d52. proof/roundtrip.txt compares the previous Tideline.v11 with compat/issue.v11. proof/smoke.log and launch.log record native presentation and the open magazine.
- Initial failures are preserved. build1.log caught a lifetime mismatch in serialization. core1.log caught corruption tests needing copy-on-write rows. differential1.log caught a test moving the caret to page 3 while leaving page 4 active. The corrected test focuses page 3 before direct positioning. port.py and finish.py are historical transformation scripts, not setup steps.

## Repeat from this directory in PowerShell

Use a fresh local build directory and keep the negative control separate. Installed Windows fonts and the existing offline Cargo cache are required.

~~~powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD ("build-" + [guid]::NewGuid())
Push-Location core
cargo test --workspace --locked --offline
Pop-Location
Push-Location app
cargo test --release --locked --offline -- --test-threads=1 --nocapture
cargo clippy --locked --offline --all-targets --no-deps -- -D warnings
Pop-Location
& ./Recheck.ps1
$env:CARGO_TARGET_DIR += "-negative"
Push-Location negative/check
cargo run --release --locked --offline
Pop-Location
~~~
