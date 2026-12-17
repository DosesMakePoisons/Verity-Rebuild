# C11-N incremental magazine editor

This package preserves the December 17 desktop trial outside the production workspace. The app includes the eight-page Tideline template. Both core patches apply to the same pinned Git commit. The negative control contains the old Carbon21 composition path for comparison. Only the build inputs are reconstructed. Original proof logs, failed attempts and binaries stay in the local Incremental-20261217-05 folder.

From the repository root on Windows with Python 3.11+, Git, Rust, installed Windows fonts and the offline Cargo dependencies, select an unused scratch path outside any Git checkout.

~~~powershell
$trial = Join-Path $env:TEMP ("Verity-" + [guid]::NewGuid())
python -B experiments/c11-incremental/prepare.py $trial
Set-Location $trial
& ./Recheck.ps1
~~~

Open bin/Verity.exe in the printed proof directory. See RESULTS.md for the core tests, release measurements and separate negative control. The six stale-line observations in that control intentionally reproduce the former bug. The app tests require fresh layouts and reject stale revisions.
