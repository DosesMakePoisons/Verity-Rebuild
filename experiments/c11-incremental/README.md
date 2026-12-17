# Historical C11-N incremental magazine trial

Use [desktop](../../desktop) for all development. This archive reconstructs the trial at 635e3fb with the subsequent editing and resize changes in editor.diff.

This package preserves the December 17 desktop trial outside the production workspace. The app includes the eight-page Tideline template. Both core patches apply to the same pinned Git commit. The negative control contains the old Carbon21 composition path for comparison. Only the build inputs are reconstructed. Original proof logs, failed attempts and binaries stay in the local Incremental-20261217-05 folder.

From the repository root on Windows with Python 3.11+, Git, Rust, installed Windows fonts and the offline Cargo dependencies, select an unused scratch path outside any Git checkout.

~~~powershell
$trial = Join-Path $env:TEMP ("Verity-" + [guid]::NewGuid())
python -B experiments/c11-incremental/prepare.py $trial
Set-Location $trial
& ./Recheck.ps1
~~~

Open bin/Verity.exe in the printed proof directory. See RESULTS.md for the core tests, release measurements and separate negative control. The six stale-line observations in that control intentionally reproduce the former bug. The app tests require fresh layouts and reject stale revisions.

## Development source and linked-frame regression

Keep these historical inputs separate from current desktop development. Treat materialized directories as disposable build outputs. RESULTS.md records the earlier text-only reuse checkpoint. The reconstructed editor outdents one tab step per Backspace at the paragraph start. Removing a break between matching roles adopts the preceding paragraph settings and preserves inline runs. The native document still checks roles and attachments. The format adjustment and join share one undo step.

For an unchanged story in rectangular frames, the cache compares room dimensions, retains the prefix before the first changed room and resumes at its exact source byte. Reuse beyond the last changed room requires the same source and slot. Page coordinates come from the current plan. Changed exclusions, simultaneous content and dimension changes, and incompatible inputs use full layout. Every changed answer still goes through structural validation.

For long publication checks, run these commands from the repository root in a new PowerShell session. The test adapter adds synthetic pages only to the scratch build. Run the standard preparation above for the desktop app.

~~~powershell
$trial = Join-Path $env:TEMP ("Verity-long-" + [guid]::NewGuid())
python -B experiments/c11-incremental/checks/long.py $trial
Set-Location "$trial/app"
$env:CARGO_TARGET_DIR = "$trial/build"
$env:PARAS = "900"
cargo test --release --locked --offline long_ -- --ignored --test-threads=1 --nocapture
~~~

The measure rows record zero-based frame index, operation, incremental and full microseconds, incremental and full line calls, and changed frame starts. The test compares text, formatting, placement, caret, overset and rendered pages. It also verifies the identity of shared earlier line runs.
