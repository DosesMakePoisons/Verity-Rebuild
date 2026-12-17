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
        ["git", "archive", "--format=zip", BASE, ".cargo", "Cargo.toml",
         "Cargo.lock", "crates", "xtask"], cwd=REPO
    )
    for root in (Path("."), Path("negative")):
        core = dest / root / "core"
        with zipfile.ZipFile(io.BytesIO(archive)) as files:
            files.extractall(core)
        subprocess.run(["git", "apply", "--whitespace=nowarn",
                        SOURCE / root / "core.diff"], cwd=core, check=True)
    for folder in ("app", "negative/check"):
        shutil.copytree(SOURCE / folder, dest / folder)
    for name in ("Recheck.ps1", "RESULTS.md"):
        shutil.copy2(SOURCE / name, dest / name)
    print(dest)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Supply one new scratch directory.")
    prepare(Path(sys.argv[1]).resolve())
