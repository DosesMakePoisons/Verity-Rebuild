from html import escape
from pathlib import Path
from urllib.parse import quote
import re

COLUMNS = 'id slice contracts decision owner symbol callers target test failure'.split()


def render(here, files, contracts):
    here = Path(here)
    added = [line.split(maxsplit=1) for line in
             (here / 'additions.txt').read_text('utf8').splitlines() if line.strip()]
    if len(added) != 94 or any(len(a) != 2 or a[0] not in files for a in added):
        raise ValueError('Check additions.txt: expected 94 lines of BMnn path')
    for key, path in added:
        files[key].append(path.strip())
    paths = [p for batch in files.values() for p in batch]
    if len(paths) != len(set(paths)):
        raise ValueError('Duplicate inspection assignment after additions')

    def link(spec):
        path, _, name = spec.partition('#')
        if not re.fullmatch(r'[\w.@+-]+(/[\w.@+-]+)*', path) or '..' in path:
            raise ValueError('Unsafe or non-relative path in decisions.tsv: ' + spec)
        code = f'<a href="../../../{quote(path)}"><code>{escape(path)}</code></a>'
        return code + (f' <code>#{escape(name)}</code>' if name else '')

    lines = (here / 'decisions.tsv').read_text('utf8').splitlines()
    if lines[0].split('\t') != COLUMNS:
        raise ValueError('decisions.tsv header must be: ' + ' '.join(COLUMNS))
    rows = []
    for line in lines[1:]:
        cells = line.split('\t')
        if line.strip() and (len(cells) != len(COLUMNS) or not all(c.strip() for c in cells)):
            raise ValueError('Decision row needs ten filled columns: ' + line[:40])
        if line.strip():
            rows.append(dict(zip(COLUMNS, cells)))
    for field in ('id', 'decision'):
        values = [r[field] for r in rows]
        if len(values) != len(set(values)):
            raise ValueError(f'Duplicate decision {field} in decisions.tsv')
    fragments = {key: '' for key in files}
    extra = {key: set() for key in files}
    for key in files:
        mine = [r for r in rows if r['slice'] == key]
        items = []
        for r in mine:
            ids = r['contracts'].split()
            if not ids or any(c not in contracts for c in ids):
                raise ValueError('Unknown contract for ' + r['id'])
            extra[key].update(ids)
            names = '; '.join(f'{c} · {contracts[c]}' for c in ids)
            callers = '<br>'.join(link(c.strip()) for c in r['callers'].split(';') if c.strip())
            items.append(
                f'<details><summary><b>{escape(r["id"])}</b> {escape(r["decision"])} '
                f'<em>{" ".join(ids)}</em></summary><ul>'
                f'<li><b>Now</b> · {link(r["owner"])} <code>{escape(r["symbol"])}</code></li>'
                f'<li><b>Called from</b> · {callers}</li>'
                f'<li><b>Proposed</b> · <code>{escape(r["target"])}</code></li>'
                f'<li><b>Test</b> · <code>{escape(r["test"])}</code></li>'
                f'<li><b>If it fails, inspect</b> · {escape(r["failure"])}</li>'
                f'<li><b>Contracts</b> · {escape(names)}</li></ul></details>')
        if items:
            fragments[key] = f'<h2>Decisions · {len(items)}</h2>' + ''.join(items)
    unknown = {r['slice'] for r in rows} - set(files)
    if unknown:
        raise ValueError('Unknown slice in decisions.tsv: ' + ' '.join(sorted(unknown)))
    return fragments, extra
