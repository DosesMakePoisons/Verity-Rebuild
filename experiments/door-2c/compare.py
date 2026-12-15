"""Windows test driver for trusted, frozen fixtures. Run from the repository root."""
import csv
import hashlib
from pathlib import Path
import statistics
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns, process_time_ns
import ctypes as c
from ctypes import wintypes as w
import subprocess

class Memory(c.Structure):
    _fields_ = [("size", w.DWORD), ("faults", w.DWORD),
                ("peak", c.c_size_t), ("other", c.c_size_t * 7)]

memory = c.WinDLL("psapi", use_last_error=True).GetProcessMemoryInfo
memory.argtypes = (w.HANDLE, c.POINTER(Memory), w.DWORD)
times = c.WinDLL("kernel32", use_last_error=True).GetProcessTimes
times.argtypes = (w.HANDLE,) + (c.POINTER(c.c_ulonglong),) * 4

def execute(command):
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        out, err = child.communicate()
        mem = Memory()
        mem.size = c.sizeof(mem)
        clock = [c.c_ulonglong() for _ in range(4)]
        handle = int(child._handle)
        if not memory(handle, c.byref(mem), mem.size) or not times(handle, *map(c.byref, clock)):
            raise c.WinError(c.get_last_error())
        if err or child.returncode not in (0, 1, 3) or not mem.peak:
            raise RuntimeError((command, child.returncode, err, mem.peak))
        return out, child.returncode, (clock[2].value + clock[3].value)/10000, mem.peak

BIN = Path("target/release")
CLI = BIN / "verity.exe"
LOCAL = BIN / "examples/most_used.exe"
BOOKS = Path("crates/door/tests/fixtures")
MODES = ["separate", "batch", "combined", "counts", "local"]


def request(ids):
    return "read-format-users scope=project formats=[" + " ".join(map(str, ids)) + "]"


class Refused(Exception):
    pass


class Changed(Exception):
    pass


class Run:
    def __init__(self, book):
        self.book = book
        self.opens = self.size = self.peak = self.cpu = self.questions = 0
        self.evidence = None

    def call(self, command, questions):
        data, code, cpu, peak = execute(command)
        self.opens += 1
        self.questions += questions
        self.cpu += cpu
        self.peak = max(self.peak, peak)
        self.size += len(data)
        fields = {}
        for line in data.decode("utf8").splitlines():
            key, value = line.split(": ", 1)
            fields.setdefault(key, []).append(value)
        if code != 3:
            states = fields["state"]
            assert len(set(states)) == 1 and len(fields["word-owed"]) == 1
            evidence = (states[0], fields["word-owed"], fields.get("recovery-warning"),
                        fields.get("finding"))
            if self.evidence is not None and self.evidence != evidence:
                raise Changed("cannot combine answers from different openings")
            self.evidence = evidence
        if code:
            assert fields["outcome"] == ["refused"]
            assert not fields.keys() & {"winner", "user", "count"}
            raise Refused(code, fields["part"], fields["name"], fields.get("in-the-way"),
                          fields.get("sentence"))
        assert fields["outcome"] == ["done"] * questions
        assert fields["replay"] == ["complete"] * questions
        assert fields["complete-in"] == ["project"] * questions
        return fields

    def cli(self, groups, count=False):
        command = "batch" if len(groups) > 1 else "read"
        args = [CLI, command, self.book, *map(request, groups), "--lines"]
        return self.call(args + (["--count"] if count else []), len(groups))

    def solve(self, mode, ids):
        # Keep first occurrence. An empty selection still checks the file.
        ids = list(dict.fromkeys(ids))
        groups = [[key] for key in ids] or [[]]
        if mode == "local":
            answer = self.call([LOCAL, self.book, *map(str, ids)], 1)["winner"]
            assert len(answer) == 1
            self.questions = len(groups) + int(answer != ["none"])
            return None if answer == ["none"] else tuple(map(int, answer[0].split()))
        if mode == "counts":
            counts = list(map(int, self.cli(groups, True)["count"]))
            assert len(counts) == len(groups)
            if not max(counts):
                return None
            key = ids[counts.index(max(counts))]
            rows = self.cli([[key]])["user"]
            assert len(rows) == max(counts) and all(x.endswith(" " + str(key)) for x in rows)
            return key, max(counts), int(rows[0].split()[0])
        calls = {"separate": [[group] for group in groups], "batch": [groups],
                 "combined": [[ids]]}[mode]
        counts = dict.fromkeys(ids, 0)
        first = {}
        for group in calls:
            for row in self.cli(group).get("user", []):
                page, key = map(int, row.split())
                counts[key] += 1
                first.setdefault(key, page)
        if not first:
            return None
        key = max(ids, key=counts.get)
        return key, counts[key], first[key]


def measure(book, mode, ids):
    before = perf_counter_ns()
    cpu = process_time_ns()
    run = Run(book)
    try:
        result = run.solve(mode, ids)
    except Refused as error:
        result = error.args
    wall = (perf_counter_ns() - before) / 1e6
    parent = (process_time_ns() - cpu) / 1e6
    return (result, run.evidence), (run.opens, run.questions, run.size, wall, run.cpu, parent, run.peak)


def verify_refusal_order():
    # A set is a useful speed control for successful inputs. It answers
    # a different question when several candidates would be refused.
    book = BOOKS / "shared.bin"
    wrong, missing = "wrong_kind", "no_such_thing"
    cases = [
        ([4, 99], (wrong, 4), (missing, 99)),
        ([99, 98], (missing, 99), (missing, 98)),
        ([8, 19, 4], (wrong, 19), (wrong, 4)),
        ([8, 99, 4], (missing, 99), (missing, 99)),
        ([8, 98, 99], (missing, 98), (missing, 98)),
        ([8, 4, 19], (wrong, 4), (wrong, 4)),
    ]
    for ids, ordered, grouped in cases:
        replies = {m: measure(book, m, ids)[0] for m in MODES}
        combined, evidence = replies.pop("combined")
        first, opening = replies["separate"]
        assert all(reply == (first, opening) for reply in replies.values()), (ids, replies)
        assert evidence == opening, ids
        for value, (name, subject) in [(first, ordered), (combined, grouped)]:
            assert value[:4] == (1, ["document"], [name], [f"thing {subject}"]), (ids, value)
    print(len(cases), "multiple-error cases passed for ordered requests and set validation.")


def verify():
    cases = [
        ("shared", [23, 8, 24, 23], (8, 3, 18)), ("shared", [23], (23, 2, 19)),
        ("shared", [], None), ("shared", [24], None), ("no-users", [8], None),
        ("two-users", [8], (8, 2, 4)), ("reordered", [8], (8, 2, 12)),
        ("three-users", [8], (8, 3, 4)), ("shared", [8, 99], "no_such_thing"),
        ("shared", [8, 4], "wrong_kind"), ("damaged", [], "incomplete_replay"),
        ("after-edit", [8], "incomplete_replay"), ("absent", [8], "file_not_read"),
    ]
    for name, ids, expected in cases:
        book = BOOKS / (name + ".bin")
        answers = [measure(book, m, ids)[0] for m in MODES]
        assert all(a == answers[0] for a in answers), (name, ids, answers)
        value = answers[0][0]
        if isinstance(expected, str):
            assert value[2] == [expected], value
        else:
            assert value == expected, value
    run = Run(BOOKS / "two-users.bin")
    run.cli([[8]])
    run.book = BOOKS / "reordered.bin"
    try:
        run.cli([[8]])
    except Changed:
        pass
    else:
        raise AssertionError("mixed seals")
    with TemporaryDirectory() as tmp:
        healthy = BOOKS / "shared.bin"
        damaged = Path(tmp) / "bad-header.bin"
        data = bytearray(healthy.read_bytes())
        data[0] = 0
        damaged.write_bytes(data)
        answers = [measure(damaged, m, [23, 8])[0] for m in MODES]
        assert all(a == answers[0] for a in answers) and answers[0][0] == (8, 3, 18)
        assert answers[0][1][1] == ["yes"] and answers[0][1][2]
        run = Run(healthy)
        run.cli([[8]])
        assert run.evidence[0] == answers[0][1][0]
        run.book = damaged
        try:
            run.cli([[23]])
        except Changed:
            pass
        else:
            raise AssertionError("same seal, different opening evidence")
    print(len(cases) + 1, "cases agree across five routes. Changed seal or evidence rejected.")


def check_books(folder):
    for size in (1024, 32768):
        book = folder / f"pages-{size}.bin"
        n = size // 8
        for ids, expected in [([28, 27], (28, n, 31)), ([27, 28], (27, n, 30)),
                              ([8, 23, 24, 25, 26, 27, 28, 29], (8, n + 2, 18))]:
            answers = [measure(book, m, ids)[0] for m in MODES]
            assert all(a == answers[0] for a in answers) and answers[0][0] == expected
        print(size, "pages: ties in both orders and all eight formats agree")


def benchmark(folder, output, rounds):
    columns = "book round mode calls questions bytes wall_ms child_cpu_ms driver_cpu_ms peak_bytes"
    with output.open("x", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(columns.split())
        for book in [BOOKS / "shared.bin", folder / "pages-1024.bin", folder / "pages-32768.bin"]:
            ids = [8, 23, 24] if book.stem == "shared" else [8, 23, 24, 25, 26, 27, 28, 29]
            fingerprint = hashlib.sha256(book.read_bytes()).digest()
            samples = {m: [] for m in MODES}
            reference = None
            for turn in range(rounds + 1):
                start = turn % len(MODES)
                for mode in MODES[start:] + MODES[:start]:
                    answer, row = measure(book, mode, ids)
                    if reference is None:
                        reference = answer
                    assert answer == reference and len(answer[0]) == 3 and answer[0][0] == 8, (book, mode, answer)
                    if turn:
                        samples[mode].append(row)
                        writer.writerow([book.name, turn, mode, *row])
            assert hashlib.sha256(book.read_bytes()).digest() == fingerprint
            print(book.name, reference[0])
            for mode, rows in samples.items():
                a, q, b, wall, cpu, parent, peak = zip(*rows)
                print(mode, a[0], q[0], b[0], round(statistics.median(wall), 2),
                      round(statistics.mean(cpu), 2), round(statistics.mean(parent), 2),
                      round(statistics.median(peak) / 2**20, 2), flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("run without Python optimization")
    verify()
    verify_refusal_order()
    if len(sys.argv) not in (1, 2, 4):
        raise SystemExit("expected [books-directory [new.csv rounds]]")
    if len(sys.argv) >= 2:
        check_books(Path(sys.argv[1]))
    if len(sys.argv) == 4:
        benchmark(Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]))
