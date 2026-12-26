'''Build the offline repair queue from the planning tables. Requires only Python 3.9+.'''
import argparse
import json
import re
from graphlib import TopologicalSorter
from pathlib import Path

here = Path(__file__).resolve().parent
plans = here.parent
root = plans.parents[1]
source = (plans / 'REPAIR_TRACKER.md').read_text('utf8')


def table(doc, name, width):
    lines = [line for line in doc.splitlines() if line.startswith('| ' + name + ' |')]
    if len(lines) != 1:
        raise ValueError('Expected one table headed ' + name)
    body = doc.partition(lines[0])[2].strip().split('\n\n')[0].splitlines()[1:]
    rows = [[c.strip() for c in line.strip('|').split('|')] for line in body]
    if not rows or any(len(r) != width or not all(r) for r in rows):
        raise ValueError('Check table columns in ' + name)
    return rows


def cases(text):
    return {f'{prefix}.{n:02d}' for prefix, lo, hi in
            re.findall(r'\b(R[1-4]|S)\.(\d+)(?:–(\d+))?', text)
            for n in range(int(lo), int(hi or lo) + 1)}


def build():
    queue = table(source, 'ID', 9)
    past = table(source, 'Checkpoint', 4)
    groups = table(source, 'Original group', 5)
    states = {row[0]: row[4] for row in queue}
    if len(states) != len(queue):
        raise ValueError('Duplicate slice ID')
    graph = {}
    for row in queue:
        key, _, _, _, state, after, _, files, evidence = row
        deps = [] if after == '—' else after.split()
        graph[key] = deps
        if set(deps) - states.keys():
            raise ValueError('Unknown prerequisite for ' + key)
        blocked = any(states[d] != 'Done' for d in deps)
        if state != 'Held' and state not in (['Waiting'] if blocked else ['Ready', 'Active', 'Review', 'Done']):
            raise ValueError('Inconsistent readiness for ' + key)
        if state == 'Done' and '](' not in evidence:
            raise ValueError('Missing evidence for ' + key)
        row[5] = deps
        row[7] = re.findall(r'`([^`]+)`', files)
        if not row[7]:
            raise ValueError('No paths for ' + key)
        for path in row[7]:
            base = root if path.startswith('crates/') else root / 'desktop/src'
            if not (base / path).is_file():
                raise ValueError('Missing source file ' + path)
    TopologicalSorter(graph).prepare()
    for ref in re.findall(r'\]\(([^)#]+)', source):
        if not (plans / ref).is_file():
            raise ValueError('Missing link ' + ref)
    for row in past:
        title, ref = re.fullmatch(r'\[(.+)\]\((.+)\)', row[2]).groups()
        row[2] = title
        row.append('../' + ref)
    previous = table((plans / 'REPAIR_GROUPS.md').read_text('utf8'), 'Group', 4)
    atlas = (plans / 'atlas/index.html').read_text('utf8').split('id="map-data">')[1]
    names = {k: v[0] for k, v in json.loads(atlas.split('</script>')[0])['proposals'].items()}
    ids = [k for row in groups for k in row[1].split()]
    if [r[:2] for r in previous] != [r[:2] for r in groups] or sorted(ids) != sorted(names):
        raise ValueError('Check proposal ownership against the group map and atlas')
    specs = {'R1': 'REPAIR_1_PAGE_COMMANDS', 'R2': 'REPAIR_2_TECHNICAL_INSERTS',
             'R3': 'REPAIR_3_RESIZE_CANCELLATION', 'R4': 'REPAIR_4_SAVING_AND_RECOVERY',
             'S': 'REPAIRS_1_TO_3_SHARED_CONTRACT'}
    expected = set()
    for spec in specs.values():
        text = (plans / (spec + '.md')).read_text('utf8')
        expected.update(re.findall(r'^\| ((?:R[1-4]|S)\.\d+) \|', text, re.M))
    listed = cases(' '.join(row[6] for row in queue))
    if expected != listed:
        raise ValueError('Check case references ' + str(expected ^ listed))
    print(f'{len(queue)} slices, {len(past)} checkpoints, {len(ids)} proposals, {len(listed)} case references')
    return dict(queue=queue, past=past, groups=groups, names=names, specs=specs)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='Fail if the embedded data is out of date')
    args = parser.parse_args()
    data = json.dumps(build(), ensure_ascii=False, separators=(',', ':')).replace('<', r'\u003c')
    page = here / 'index.html'
    before, marker, tail = page.read_text('utf8').partition('<script type="application/json" id="data">')
    old, end, after = tail.partition('</script>')
    if not marker or not end:
        raise ValueError('Missing data container')
    if args.check and old != data:
        raise SystemExit('Refresh index.html from REPAIR_TRACKER.md')
    if old != data:
        page.write_bytes((before + marker + data + end + after).encode('utf8'))
