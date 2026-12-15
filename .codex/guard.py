"""Adapt Codex pre-tool requests to the three Verity guards on Windows."""

import json
from pathlib import Path
import subprocess
import sys


GUARD = Path(__file__).resolve().parents[1] / "target/debug/xtask.exe"


def check(name, fields):
    result = subprocess.run(
        [str(GUARD), "hook", name],
        input=json.dumps(fields, ensure_ascii=False).encode("utf-8"),
        capture_output=True,
    )
    if result.returncode == 2:
        sys.stderr.buffer.write(result.stderr)
        raise SystemExit(2)
    if result.returncode:
        raise RuntimeError(f"{name} exited with status {result.returncode}")


def main():
    event = json.load(sys.stdin)
    tool = event["tool_name"]
    args = event["tool_input"]
    cwd = Path(event["cwd"])
    if not cwd.is_absolute():
        raise ValueError("expected an absolute working directory")
    check("old-code", {"cwd": str(cwd), "input": args})
    if tool == "Bash":
        folder = (cwd / args.get("workdir", ".")).resolve()
        fields = {"tool_name": "Bash", "cwd": str(folder), "command": args["command"],
                  "agent_type": "codex"}
        check("gate-lock", fields)
        check("lead-only", fields)
    elif tool == "apply_patch":
        headers = ("*** Add File: ", "*** Update File: ", "*** Delete File: ", "*** Move to: ")
        paths = [line[len(prefix):] for line in args["command"].splitlines()
                 for prefix in headers if line.startswith(prefix)]
        if not paths:
            raise ValueError("no patch paths supplied")
        for path in paths:
            check("gate-lock", {"cwd": str(cwd), "file_path": str((cwd / path).resolve())})


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        print(f"Verity check failed. Verify the project hook and rebuild xtask. {error}",
              file=sys.stderr)
        sys.exit(2)
