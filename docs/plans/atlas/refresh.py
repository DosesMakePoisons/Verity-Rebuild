"""Refresh the embedded file and proposal data. Run with Python 3.11+ from any folder."""
from pathlib import Path
import csv
import json
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PLANS = HERE.parent
REVIEW = (Path(sys.argv[1]) if len(sys.argv) > 1 else
          ROOT.parent / "verity-rebuild-worktrees" / "Verity-responsibility-review")
BASE = "48e827182e92e74628a7e1024b5d2003d90b4eee"
PAGE = HERE / "index.html"


def read(p):
    return p.read_text(encoding="utf-8-sig")


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).splitlines()


def rows(directory, name):
    with (directory / (name + ".csv")).open(encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(f))


def require(ok, note):
    if not ok:
        raise ValueError(note)


def inventory():
    groups, paths = [], set()
    for line in read(PLANS / "BOOK_AND_MAGAZINE_FILES.md").splitlines():
        if not line.startswith("| ["):
            continue
        links, owner, limit = (s.strip() for s in line.split("|")[1:4])
        names = re.findall(r"\]\(../../([^)]+)\)", links)
        require(names and not paths.intersection(names), links)
        paths.update(names)
        action, dest = owner.split(" → ")
        groups.append([action, dest, limit, names])
    require((len(paths), len(groups)) == (250, 87), "Check the reviewed inventory before updating")
    extras = [
        ["Retain", "Door", "Keep the stamp used to confirm the original draft.",
         ["crates/door/src/story.rs"]],
        ["Retain", "Editor tools", "Expose a spacing drag to the private input check.",
         ["desktop/src/editor/tools.rs"]],
        ["Retain", "Docket investigation", "Compare both edit orders, the blocked keys and the working Cancel button.",
         ["desktop/src/book/regression/page_baseline/pending/docket.rs"]]]
    paths.update(g[3][0] for g in extras)
    book = {p.relative_to(ROOT).as_posix() for p in (ROOT / "desktop/src/book").rglob("*") if p.is_file()}
    require(book <= paths, f"Classify new Book files: {book-paths}")
    require(len(book) == 172, "Update the Book count and the diagrams before rebuilding")
    return groups + extras


def proposals():
    proposals, primary, refs, blocks = {}, {}, {}, set()
    for folder in ("map-06-rulings", "map-07-coordination"):
        directory = REVIEW / folder
        for r in rows(directory, "rulings"):
            key = r["id"]
            proposals[key] = [r[x] for x in ("concern", "owner", "ruling", "adverse")]
            for ref in r["support"].split():
                refs.setdefault(ref.rsplit(":", 1)[0], set()).add(key)
        for b in rows(directory, "blocks"):
            require(b["revision"] == BASE and b["ruling"] in proposals, b["block"])
            blocks.add(b["block"])
            primary.setdefault(b["file"], set()).add(b["ruling"])
    groups = []
    for line in read(PLANS / "REPAIR_GROUPS.md").split("## Where to share")[0].splitlines():
        if not line.startswith("| "):
            continue
        cols = line.split("|")
        if re.fullmatch(r"(?:[AC]\d\d\s*)+", cols[2].strip()):
            groups.append([cols[1].strip(), cols[2].split()])
    codes = [code for _, group in groups for code in group]
    require(sorted(codes) == sorted(proposals), "Check proposal groups")
    require((len(proposals), len(blocks), len(primary), len(primary.keys() | refs.keys())) ==
            (40, 99, 28, 57), "Review inputs have changed")
    return proposals, primary, refs, groups


def build():
    inventory_rows = inventory()
    proposal, primary, extra, families = proposals()
    files = {p: i for i, g in enumerate(inventory_rows) for p in g[3]}
    universe = files.keys() | primary.keys() | extra.keys()
    changed = set(git("diff", "--name-only", BASE, "--", "desktop", "crates"))
    new = set(git("ls-files", "--others", "--exclude-standard", "--", "desktop", "crates"))
    records = []
    for name in sorted(universe):
        path = ROOT / name
        require(path.is_file(), f"Missing or moved: {name}")
        main = primary.get(name, set())
        supporting = extra.get(name, set()) - main
        state = "Added" if name in new else "Changed" if name in changed else "Same"
        records.append([name, files.get(name, -1), len(read(path).splitlines()),
                        state, sorted(main), sorted(supporting)])
    counts = {state: sum(r[3] == state for r in records) for state in ("Added", "Changed", "Same")}
    print(len(records), counts, "review references outside index", sorted(universe-files.keys()))
    print("Changed primary files", sorted((changed | new) & primary.keys()))
    print("Multiple proposals", sum(len(r[4])+len(r[5])>1 for r in records))
    return dict(files=records, groups=[g[:3] for g in inventory_rows],
                proposals=proposal, families=families)


if __name__ == "__main__":
    data = json.dumps(build(), ensure_ascii=False, indent=None, separators=(",", ":")).replace("<", "\\u003c")
    start = '<script type="application/json" id="map-data">'
    before, sep, tail = read(PAGE).partition(start)
    _, end, after = tail.partition("</script>")
    require(sep and end, "Missing data marker")
    PAGE.write_text(before + sep + data + end + after, encoding="utf-8", newline="\n")
