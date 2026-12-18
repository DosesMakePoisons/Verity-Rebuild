"""Materialize both isolated trials from the pinned local Git tree."""
import io
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

SOURCE = Path(__file__).resolve().parent
REPO = SOURCE.parents[1]
BASE = "4e8661feab276b7052d45e9dd9a520ade7b3e0c3"


def prepare(dest):
    if dest.is_relative_to(REPO):
        raise SystemExit("Choose a new directory outside the repository.")
    dest.mkdir(parents=True, exist_ok=False)
    archive = subprocess.check_output(
        ["git", "-c", "core.autocrlf=false", "archive", "--format=zip", BASE, ".cargo", "Cargo.toml",
         "Cargo.lock", "crates", "xtask"], cwd=REPO
    )
    for root in (Path("."), Path("negative")):
        core = dest / root / "core"
        with zipfile.ZipFile(io.BytesIO(archive)) as files:
            files.extractall(core)
        subprocess.run(["git", "-c", "core.autocrlf=false", "apply", "--whitespace=nowarn",
                        SOURCE / root / "core.diff"], cwd=core, check=True)
    # Historical reproduction only. Never build the current desktop here.
    legacy = subprocess.check_output(
        ["git", "-c", "core.autocrlf=false", "archive", "--format=zip", "635e3fb300e707d377d1034a08e95186794b7040:experiments/c11-incremental", "app"], cwd=REPO
    )
    with zipfile.ZipFile(io.BytesIO(legacy)) as files:
        files.extractall(dest)
    subprocess.run(["git", "-c", "core.autocrlf=false", "apply", "-p3",
                    SOURCE / "editor.diff"], cwd=dest, check=True)
    shutil.copytree(SOURCE / "negative/check", dest / "negative/check")
    for name in ("Recheck.ps1", "RESULTS.md"):
        shutil.copy2(SOURCE / name, dest / name)
    print(dest)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Supply one new scratch directory.")
    prepare(Path(sys.argv[1]).resolve())
