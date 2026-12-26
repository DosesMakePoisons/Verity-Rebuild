"""Render the offline Book and Magazine tracker. No product or review actions."""
import argparse
from html import escape
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
PLANS = HERE.parent


def read(name):
    return (PLANS / f'BOOK_AND_MAGAZINE_{name}.md').read_text('utf8')


def require(condition, problem):
    if not condition:
        raise ValueError(problem)


def inventory(rows):
    groups = [re.findall(r'\]\(\.\./\.\./([^#)]+)', line.split('|')[1])
              for line in read('FILES').splitlines() if line.startswith('| [')]
    require(len(groups) == 87 and all(groups), 'Historical index changed')
    files = {r[0]: [] for r in rows}
    used = []
    for row in rows:
        if row[-1] != '—':
            for number in map(int, row[-1].split()):
                used.append(number)
                files[row[0]].extend(groups[number - 1])
    require(sorted(used) == list(range(1, 88)), 'Check historical group coverage')
    require(sum(map(len, files.values())) == 250, 'Check historical path coverage')
    for line in (HERE / 'supplement.txt').read_text('utf8').splitlines():
        key, path = line.split(maxsplit=1)
        files[key].append(path)
    paths = [p for batch in files.values() for p in batch]
    require(len(paths) == len(set(paths)), 'Duplicate inspection assignment')
    return files, len(paths)


def evidence(row):
    key, _, _, _, _, _, state, tests, verdict, link, _ = row
    require(state in ('Queued', 'Working', 'Review', 'Held', 'Done'), key)
    require(tests in ('Planned', 'Running', 'Failed', 'Passed'), key)
    require(verdict in ('Pending', 'Unavailable', 'Withheld', 'Approved'), key)
    if state == 'Queued':
        require((tests, verdict, link) == ('Planned', 'Pending', '—'), key)
    if verdict in ('Unavailable', 'Withheld'):
        require(state == 'Held', 'Stop for review at ' + key)
    if state == 'Done' or verdict == 'Approved':
        require((state, tests, verdict) == ('Done', 'Passed', 'Approved'), key)
    if link == '—':
        require(state not in ('Held', 'Done'), 'Missing evidence for ' + key)
        return ''
    match = re.fullmatch(r'\[([^\]]+)\]\((\.\./reviews/[\w.-]+\.md)\)', link)
    require(match, 'Check review link for ' + key)
    note = (PLANS / match[2]).read_text('utf8')
    if state == 'Done':
        for pattern in ('Slice: ' + key, 'Final inputs SHA-256: [a-fA-F0-9]{64}',
                        'Claude decision: Approved'):
            require(re.search('^' + pattern + '$', note, re.M), 'Check review for ' + key)
    return f'<a href="../{escape(match[2])}">{escape(match[1])}</a>'


def contract_names():
    debt = (PLANS.parent / 'TECH_DEBT.md').read_text('utf8')
    pairs = re.findall(r'^\| (C[1-9]) · ([^|]+?) \|', debt, re.M)
    require([key for key, _ in pairs] == [f'C{i}' for i in range(1, 10)],
            'Check provisional contract names')
    return dict(pairs)


def trace_case(key, text, names):
    codes, mark, exercise = text.partition(' · ')
    ids = codes.split()
    require(mark and exercise.strip() and ids and len(ids) == len(set(ids))
            and all(item in names for item in ids), 'Check contract references for ' + key)
    return ' '.join(ids), exercise


def render():
    source = read('TRACKER')
    status = re.search(r'^\*\*Programme status — (Paused|Running|Complete)\*\*$', source, re.M)[1]
    rows = [[c.strip() for c in line.strip('|').split('|')]
            for line in source.splitlines() if line.startswith('| BM')]
    require(all(len(r) == 11 and all(r) for r in rows), 'Check tracker columns')
    ids = [r[0] for r in rows]
    require(ids == [f'BM{i:02}' for i in range(1, 27)], 'Check serial order')
    cases = re.split(r'^### (BM\d+) · (.+)\n', read('TESTS'), flags=re.M)[1:]
    require(cases[::3] == ids, 'Test plan out of sequence')
    files, count = inventory(rows)
    contracts = contract_names()
    from decisions import render as decision_cards
    fragments, extra = decision_cards(HERE, files, contracts)
    count = sum(map(len, files.values()))
    options = ''.join(f'<option value="{key}">{key} · {escape(title)}</option>'
                      for key, title in contracts.items())
    cards = []
    done = 0
    for i, row in enumerate(rows):
        key, phase, title, owner, scope, after, state, tests, verdict, _, _ = row
        require(after == (ids[i - 1] if i else 'John'), 'Check predecessor for ' + key)
        require(i == done or state == 'Queued', 'No skipping ahead to ' + key)
        require(state != 'Held' or status == 'Paused', 'Pause at ' + key)
        require(state not in ('Working', 'Review') or status == 'Running',
                'A paused programme cannot run ' + key)
        review = evidence(row)
        done += int(state == 'Done')
        checks = re.findall(r'^- \*\*([ABCD])\*\* (.+)$', cases[3*i+2], re.M)
        require(cases[3*i+1] == title and [c[0] for c in checks] == list('ABCD'), key)
        codes, trace = trace_case(key, checks[-1][1], contracts)
        checks[-1] = ('D', 'Trace the cause. ' + trace)
        codes = ' '.join(sorted(set(codes.split()) | extra[key]))
        items = ''.join(f'<li>{escape(t)}</li>' for _, t in checks)
        paths = sorted(files[key])
        listing = ''.join(f'<li>{escape(p)}</li>' for p in paths)
        paths_html = (f'<details><summary>First inspection · {len(paths)} files</summary>'
                      f'<ul>{listing}</ul></details>' if paths else '')
        cards.append(f'''<details class="slice" id="{key}" data-phase="{escape(phase)}" data-contracts="{codes}">
<summary><b>{key}</b><strong>{escape(title)}</strong><span>{escape(phase)}</span><em>{state}</em></summary>
<section><p>{escape(scope)}</p><div class="meta">Owner · {escape(owner)} &nbsp; / &nbsp; After · {after}</div>
<p class="meta">Contracts to check · {codes}</p>
<h2>Tests · {tests}</h2><ol type="A">{items}</ol>
<p class="meta">Claude · {verdict} &nbsp; {review}</p>{fragments[key]}{paths_html}</section></details>''')
    require(count >= 395, 'Check supplement coverage')
    require((done == len(rows)) == (status == 'Complete'), 'Check programme status')
    next_up = 'Next · ' + ids[done] if done < len(rows) else 'All reviewed'
    print(f'{status} | {done}/{len(rows)} done | {4*len(rows)} planned cases | {count} paths')
    page = (HERE / 'template.html').read_text('utf8')
    values = dict(status=status, progress=f'{done} of {len(rows)} done', next=next_up,
                  count=str(count), options=options, cards='\n'.join(cards))
    for name, value in values.items():
        page = page.replace('{{' + name + '}}', value)
    return page


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    check = parser.parse_args().check
    output = HERE / 'index.html'
    result = render()
    if check:
        require(output.read_text('utf8') == result, 'Refresh the offline tracker')
    else:
        output.write_bytes(result.encode('utf8'))
