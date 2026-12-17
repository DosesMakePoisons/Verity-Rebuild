"""Build and exercise only a new disposable copy of the trial baseline."""
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
root = Path(sys.argv[1]).resolve()
if not __debug__ or sys.platform != "win32" or root.is_relative_to(here.parents[1]):
    raise SystemExit("Use Windows, assertions and a new directory outside the checkout.")
root.mkdir()
base = "b29318593e2ec289e09d7d9d6ccc6608b778105c"

def run(*args, cwd=root):
    subprocess.run(args, cwd=cwd, check=True)

run("git", "archive", "--format=tar", "-o", root/"base.tar", base, cwd=here.parents[1])
run("tar", "-xf", "base.tar")
run("git", "apply", here/"experiment.diff")
examples = root/"crates/door/examples"
examples.mkdir(exist_ok=True)
shutil.copyfile(here/"revision.rs", examples/"bound20.rs")
run("cargo", "build", "--locked", "--offline", "-p", "verity-door", "--example", "bound20")
run(sys.executable, "-B", here/"revised.py", root, "Revised")
run(sys.executable, "-B", here/"interrupt.py", root)
