"""Verify the Book and Magazine inventory or inspect the callers of a decision."""
import argparse
from collections import Counter
import hashlib
import os
from pathlib import Path
import re
import sys
from types import SimpleNamespace

import refresh
from comparison import (REF, TEST_REF, DECISIONS, PATHS, REVIEWED, compare_paths, compare_review,
                        diff_paths, diff_review, parse_tsv, read_tsv, snapshot, write_tsv)
from symbols import ROOT, build
from trace import LIMITS, export, show_decision, show_definition

HERE = Path(__file__).resolve().parent
ID = re.compile(r'[A-Za-z0-9][A-Za-z0-9._:+-]*')


class Digests(dict):
    def __call__(self, path):
        if path not in self:
            self[path] = hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
        return self[path]


def tracker():
    rows = [[c.strip() for c in line.strip('|').split('|')]
            for line in refresh.read('TRACKER').splitlines() if line.startswith('| BM')]
    refresh.require(rows and all(len(r) >= 2 for r in rows), 'Check tracker rows')
    return rows


AREAS = ('desktop/src/', 'crates/record/src/publication_session/')


def assigned_area_files():
    """Find source files that require an explicit first inspection assignment."""
    found = set()
    for area in AREAS:
        for folder, _, names in os.walk(ROOT / area):
            found.update((Path(folder) / n).relative_to(ROOT).as_posix() for n in names)
    return found


def reconcile(rows, refreshing):
    """Historical assignments plus additions, checked against the files present now."""
    files, _ = refresh.inventory(rows)
    supplement = {line.split(maxsplit=1)[1]
                  for line in (HERE / 'supplement.txt').read_text('utf8').splitlines() if line.strip()}
    table = {p: (key, 'supplement' if p in supplement else 'index')
             for key, batch in files.items() for p in batch}
    problems, slices = [], {r[0] for r in rows}
    additions = HERE / 'additions.txt'
    if not additions.is_file():
        problems.append('additions.txt is missing')
    else:
        for n, line in enumerate(additions.read_text('utf8').splitlines(), 1):
            if not line.strip():
                continue
            parts = line.split(maxsplit=1)
            if len(parts) != 2 or parts[0] not in slices or not parts[1].startswith(AREAS):
                problems.append(f'additions.txt line {n}: expected a tracker slice and a desktop/src path '
                                'or a crates/record/src/publication_session path')
            elif '..' in parts[1].split('/') or '\\' in parts[1]:
                problems.append(f'Invalid path on additions.txt line {n}')
            elif parts[1] in table:
                key, origin = table[parts[1]]
                problems.append(f'additions.txt line {n}: {parts[1]} already belongs to {key} ({origin})')
            else:
                table[parts[1]] = (parts[0], 'addition')
    for p in sorted(table):
        if not (ROOT / p).is_file():
            problems.append(f'Missing path: {p} ({table[p][0]}, {table[p][1]})')
    for p in sorted(assigned_area_files() - table.keys()):
        table[p] = ('unassigned', 'new')
        if refreshing:
            print(f'Assign {p} in additions.txt before the next check.')
            continue
        area = next(a for a in AREAS if p.startswith(a)).rstrip('/')
        problems.append(f'Unknown path: {p} is in {area} but has no assignment. '
                        'Add it to additions.txt with its first inspection slice.')
    return table, problems


def resolve(index, path, symbol, label, bad):
    parts = path.split('/')
    if path.startswith('/') or '\\' in path or ':' in path or any(p in ('', '.', '..') for p in parts):
        bad(f'{label}: {path} must be a repository-relative path')
    elif not (ROOT / path).is_file():
        bad(f'{label}: {path} does not exist')
    elif path not in index.named:
        bad(f'{label}: {path} is not an indexed source file')
    elif (symbol.lower() if path.endswith('.ps1') else symbol) not in index.named[path]:
        bad(f'{label}: {symbol} is not defined in {path}')


def parse_decisions(text, index, slices, contracts):
    if text is None:
        return [], []
    rows, problems = parse_tsv(text, DECISIONS, 'decisions.tsv')
    decisions, ids, texts = [], {}, {}
    for n, cells in rows:
        d = dict(zip(DECISIONS, cells))

        def bad(message, n=n, d=d):
            problems.append(f'decisions.tsv line {n} ({d["id"]}): {message}')
        if not ID.fullmatch(d['id']):
            bad('an ID uses letters, digits and . _ : + -')
        first = ids.setdefault(d['id'].casefold(), n)
        if first != n:
            bad(f'ID already used on line {first}')
        if d['slice'] not in slices:
            bad(f'{d["slice"]} is not a tracker slice')
        codes = d['contracts'].split(' ')
        if len(set(codes)) != len(codes) or not set(codes) <= set(contracts):
            bad(f'check contracts {d["contracts"]}, expected distinct codes C1 to C9')
        resolve(index, d['owner'], d['symbol'], 'owner', bad)
        callers = d['callers'].split(';')
        if len(set(callers)) != len(callers):
            bad('a caller is listed twice')
        for ref in callers:
            m = REF.fullmatch(ref)
            if not m:
                bad(f'caller {ref} is not path#symbol')
            elif (m[1], m[2]) == (d['owner'], d['symbol']):
                bad(f'caller {ref} is the owner itself')
            else:
                resolve(index, m[1], m[2], f'caller {ref}', bad)
        tests = d['test'].split(' ')
        if len(set(tests)) != len(tests):
            bad('a test is listed twice')
        for t in tests:
            m = TEST_REF.fullmatch(t)
            if not m or not index.tests(m[2], m[1]):
                bad(f'test {t} is not a #[test] function in the indexed sources')
        key = ' '.join(re.findall(r'[a-z0-9]+', d['decision'].casefold()))
        first = texts.setdefault(key, (n, d['id']))
        if first[0] != n:
            bad(f'repeats the decision of {first[1]} (line {first[0]})')
        decisions.append(d)
    return decisions, problems


def verify(base, index, refreshing=False):
    rows = tracker()
    table, problems = reconcile(rows, refreshing)
    digest = Digests()
    paths = [(p, *table[p], digest(p)) for p in sorted(table) if (ROOT / p).is_file()]
    source, text = base / 'decisions.tsv', None
    if source.is_file():
        try:
            text = source.read_bytes().decode('utf8')
        except UnicodeDecodeError:
            problems.append('decisions.tsv is not UTF-8')
    else:
        problems.append('decisions.tsv is missing.')
    decisions, found = parse_decisions(text, index, {r[0] for r in rows}, refresh.contract_names())
    problems += found
    review = snapshot(decisions, index, digest)
    if not refreshing:
        problems += compare_paths(base, paths, decisions, index)
        problems += compare_review(base, review)
    return SimpleNamespace(paths=paths, decisions=decisions, review=review, problems=problems)


def report(index, state):
    origins = Counter(row[2] for row in state.paths)
    kinds = Counter(p.rsplit('.', 1)[-1] for p in index.named)
    code = [d for d in index.defs if d[3] != 'script']
    script_items = sum(1 for d in index.defs if d[3] == 'script') - kinds['ps1']
    script_refs = sum(1 for p, _, names in index.scopes if p.endswith('.rs') for n in names if n.endswith('.ps1'))
    print(f'Inventory: {len(state.paths)} paths ({origins["index"]} index, {origins["supplement"]} '
          f'supplement, {origins["addition"]} addition).')
    print(f'Index: {kinds["rs"]} Rust files, {len(code)} functions ({sum(d[3] == "private" for d in code)} '
          f'private, {sum(d[4] for d in code)} tests), {index.edges()} lexical uses; {kinds["ps1"]} '
          f'PowerShell scripts with {script_items} functions and {script_refs} references from Rust.')
    listed = [(d, ref) for d in state.decisions for ref in d['callers'].split(';')]
    spelled = sum(1 for d, ref in listed if index.spelled(ref, d['symbol']))
    codes = sorted({c for d in state.decisions for c in d['contracts'].split()})
    print(f'Decisions: {len(state.decisions)} rows, {len(listed)} listed callers ({spelled} spell the '
          f'symbol, {len(listed) - spelled} indirect), contracts {" ".join(codes) or "none"}.')
    for d in state.decisions:
        known = set(d['callers'].split(';')) | {f'{d["owner"]}#{d["symbol"]}'}
        other = [o for p, o, _ in index.mentions(d['symbol']) if f'{p}#{index.label(o)}' not in known]
        print(f'  {d["id"]} {d["symbol"]}: {len(other)} further scopes spell the name, '
              f'{sum(index.is_test(o) for o in other)} of them tests (--trace {d["symbol"]})')
    print(LIMITS)


def check(index):
    state = verify(HERE, index)
    report(index, state)
    if state.problems:
        print(f'\nDrift or invalid input ({len(state.problems)}):')
        for problem in state.problems:
            print('  - ' + problem)
        return 1
    print('\nCheck passed: paths.tsv, decisions.tsv and reviewed.tsv match the current files.')
    return 0


def refresh_files(index):
    state = verify(HERE, index, refreshing=True)
    if state.problems:
        print(f'Refresh refused; nothing was written ({len(state.problems)} problems):')
        for problem in state.problems:
            print('  - ' + problem)
        return 1
    old, _ = read_tsv(HERE / 'paths.tsv', PATHS)
    changes = [] if old is None else [m for m, _ in diff_paths(
        {c[0]: c[1:] for _, c in old}, {r[0]: list(r[1:]) for r in state.paths})]
    old, _ = read_tsv(HERE / 'reviewed.tsv', REVIEWED)
    changes += [] if old is None else diff_review([tuple(c) for _, c in old], state.review)
    write_tsv(HERE / 'paths.tsv', PATHS, state.paths)
    write_tsv(HERE / 'reviewed.tsv', REVIEWED, state.review)
    print(f'Refreshed paths.tsv and reviewed.tsv. Updated {len(changes)} entries for review:')
    for change in changes:
        print('  - ' + change)
    report(index, state)
    return 0


def trace(term, index):
    state = verify(HERE, index)
    if state.problems:
        print(f'Note: --check reports {len(state.problems)} problems; this trace reads the current files.')
    slices = {row[0]: row[1] for row in state.paths}
    low, found = term.casefold(), False
    print(f'Trace: {term}')
    for d in state.decisions:
        if low in '\t'.join(d.values()).casefold():
            show_decision(d, index, slices)
            found = True
            if d['id'].casefold() == low:
                term = f'{d["owner"]}#{d["symbol"]}'
    where, _, name = term.rpartition('#')
    name = name.lower() if name.lower().endswith('.ps1') else name
    ids = [i for i in index.by_name.get(name, ()) if not where or index.defs[i][1] == where]
    for i in ids:
        show_definition(i, index, slices)
    if not ids and not where:
        near = sorted({n for n in index.by_name if low in n.casefold()})
        if near:
            print(f'\nNo function named {term}. Names containing it: {", ".join(near[:30])}'
                  + (f' ... and {len(near) - 30} more' if len(near) > 30 else ''))
            found = True
    paths = [row for row in state.paths if low in row[0].casefold()]
    if paths and ('/' in term or '.' in term or not ids):
        print('\nInventoried paths:')
        for row in paths[:40]:
            print(f'  {row[0]}  {row[1]}  {row[2]}')
        if len(paths) > 40:
            print(f'  ... {len(paths) - 40} more')
    found = found or bool(ids) or bool(paths)
    print('\n' + (LIMITS if found else f'Nothing matched {term}.'))
    return 0 if found else 1


def main(argv=None):
    sys.stdout.reconfigure(errors='replace')
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--check', action='store_true', help='verify; write nothing; exit 1 on drift')
    mode.add_argument('--refresh', action='store_true', help='regenerate paths.tsv and reviewed.tsv')
    mode.add_argument('--trace', metavar='TERM', help='function, path#function, decision ID or path')
    mode.add_argument('--index', metavar='OUT', help="write the full index outside the repo, or '-'")
    args = parser.parse_args(argv)
    try:
        index = build()
        if args.index:
            return export(index, args.index)
        if args.trace:
            return trace(args.trace, index)
        return refresh_files(index) if args.refresh else check(index)
    except (ValueError, KeyError, OSError) as error:
        print(f'Inventory stopped: {error}')
        return 2


if __name__ == '__main__':
    sys.exit(main())
