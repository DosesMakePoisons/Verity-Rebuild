"""Compare assignment, authority, caller and source snapshots."""
import re

PATHS = ('path', 'slice', 'origin', 'sha256')
DECISIONS = ('id', 'slice', 'contracts', 'decision', 'owner', 'symbol', 'callers', 'target', 'test',
             'failure')
REVIEWED = ('id', 'field', 'value')
FIELDS = ('slice', 'contracts', 'decision', 'owner', 'symbol', 'target', 'test', 'failure')
SEGMENTS = r'[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*'
REF = re.compile(rf'({SEGMENTS})#([A-Za-z_][\w-]*)')
TEST_REF = re.compile(rf'(?:({SEGMENTS})#)?([A-Za-z_]\w*)')


def parse_tsv(text, head, name):
    lines = text.split('\n')
    if lines and lines[-1] == '':
        lines.pop()
    lines = [line[:-1] if line.endswith('\r') else line for line in lines]
    if not lines or lines[0].split('\t') != list(head):
        return [], [f'{name}: the header must be {" <tab> ".join(head)}']
    rows, problems = [], []
    for n, line in enumerate(lines[1:], 2):
        cells = line.split('\t')
        if len(cells) != len(head) or any(not c or c != c.strip() or (len(c) > 1 and c[0] == c[-1] == '"')
                                          for c in cells):
            problems.append(f'{name} line {n}: expected {len(head)} non-empty tab-separated cells, '
                            'unquoted and without outer spaces')
        else:
            rows.append((n, cells))
    return rows, problems


def read_tsv(path, head):
    if not path.is_file():
        return None, [f'{path.name} is missing. Run --refresh.']
    try:
        return parse_tsv(path.read_bytes().decode('utf8'), head, path.name)
    except UnicodeDecodeError:
        return None, [f'{path.name} is not UTF-8']


def write_tsv(path, head, rows):
    if any('\t' in c or '\n' in c or '\r' in c for row in rows for c in row):
        raise ValueError(f'{path.name}: a cell contains a tab or line break')
    path.write_bytes(('\n'.join('\t'.join(r) for r in (head, *rows)) + '\n').encode('utf8'))


def test_files(d, index):
    files = set()
    for t in d['test'].split(' '):
        m = TEST_REF.fullmatch(t)
        if m:
            files.update(index.defs[i][1] for i in index.tests(m[2], m[1]))
    return files


def snapshot(decisions, index, digest):
    rows = []
    for d in sorted(decisions, key=lambda d: d['id']):
        rows += [(d['id'], field, d[field]) for field in FIELDS]
        rows += [(d['id'], 'caller', ref) for ref in d['callers'].split(';')]
        files = {d['owner']} | {ref.partition('#')[0] for ref in d['callers'].split(';')}
        for p in sorted(p for p in files | test_files(d, index) if p in index.named):
            rows.append((d['id'], 'source', f'{p} {digest(p)}'))
    return rows


def diff_paths(old, new):
    for p in sorted(old.keys() | new.keys()):
        if p not in new:
            yield f'{p}: listed in paths.tsv but no longer inventoried', p
        elif p not in old:
            yield f'{p}: missing from paths.tsv ({new[p][0]}, {new[p][1]})', p
        else:
            for label, was, now in zip(('slice', 'origin'), old[p][:2], new[p][:2]):
                if was != now:
                    yield f'{p}: {label} is {was} in paths.tsv but {now} now', p
            if old[p][2] != new[p][2]:
                yield f'{p}: content changed since paths.tsv was generated ({new[p][0]})', p


def diff_review(old_rows, new_rows):
    def group(rows):
        out = {}
        for key, field, value in rows:
            out.setdefault(key, {}).setdefault(field, []).append(value)
        return out
    old, new = group(old_rows), group(new_rows)
    found = [f'{k}: reviewed decision is missing from decisions.tsv' for k in sorted(old.keys() - new.keys())]
    found += [f'{k}: decision added since review' for k in sorted(new.keys() - old.keys())]
    for k in sorted(old.keys() & new.keys()):
        a, b = old[k], new[k]
        for field in FIELDS:
            if a.get(field) != b.get(field):
                found.append(f'{k}: {field} changed from "{" ".join(a.get(field, []))}" '
                             f'to "{" ".join(b.get(field, []))}"')
        was, now = a.get('caller', []), b.get('caller', [])
        found += [f'{k}: caller {c} omitted (present at review)' for c in was if c not in now]
        found += [f'{k}: caller {c} added since review' for c in now if c not in was]
        was = dict(v.rpartition(' ')[::2] for v in a.get('source', []))
        now = dict(v.rpartition(' ')[::2] for v in b.get('source', []))
        found += [f'{k}: {p} changed since review. Names are checked separately; reread the rule '
                  'before --refresh' for p in sorted(was.keys() & now.keys()) if was[p] != now[p]]
    return found


def compare_paths(base, paths, decisions, index):
    rows, problems = read_tsv(base / 'paths.tsv', PATHS)
    if rows is None:
        return problems
    old = {}
    for n, cells in rows:
        if cells[0] in old:
            problems.append(f'paths.tsv line {n}: {cells[0]} is listed twice')
        if not re.fullmatch('[0-9a-f]{64}', cells[3]):
            problems.append(f'paths.tsv line {n}: sha256 must be 64 lowercase hexadecimal digits')
        old[cells[0]] = cells[1:]
    users = {}
    for d in decisions:
        users.setdefault(d['owner'], []).append(f'{d["id"]} owner')
        for ref in d['callers'].split(';'):
            users.setdefault(ref.partition('#')[0], []).append(f'{d["id"]} caller {ref}')
        for p in test_files(d, index):
            users.setdefault(p, []).append(f'{d["id"]} test')
    for message, p in diff_paths(old, {r[0]: list(r[1:]) for r in paths}):
        problems.append(message + (f'. Affects {"; ".join(users[p])}' if p in users else ''))
    return problems


def compare_review(base, review):
    rows, problems = read_tsv(base / 'reviewed.tsv', REVIEWED)
    if rows is not None:
        old = [tuple(c) for _, c in rows]
        if old != review:
            problems += diff_review(old, review) or ['reviewed.tsv differs from the generated record']
    return problems
