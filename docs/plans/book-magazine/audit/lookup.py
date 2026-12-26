"""Look up code responsibilities using the live inventory and CL23 review notes."""
import argparse
import re
import csv
from collections import defaultdict
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import symbols


def rows(name):
    with (HERE / name).open(encoding='utf8', newline='') as source:
        return list(csv.DictReader(source, delimiter='\t'))


def assignments(index, groups, register):
    """Keep a registered decision distinct from a file-family association."""
    refs = defaultdict(list)
    tests = defaultdict(list)
    ids = set()
    owners = set()
    for item in register:
        key = item['id']
        pair = item['owner'], item['symbol']
        if key in ids or item['decision'] in owners:
            raise ValueError('Duplicate decision ' + key)
        ids.add(key)
        owners.add(item['decision'])
        refs[pair].append(key + ' owner')
        for entry in item['callers'].split(';'):
            path, name = entry.split('#')
            refs[path, name].append(key + ' caller')
        for test in item['test'].split():
            tests[test].append(key + ' test')
    prefixes = [g['prefix'] for g in groups]
    if len(prefixes) != len(set(prefixes)) or '' in prefixes:
        raise ValueError('Overlapping keys or empty prefix')
    for group in groups:
        if not group['responsibility'] or not group['reason']:
            raise ValueError(group['prefix'])
        if set(group['evidence'].split()) - ids - {'-'}:
            raise ValueError('Unknown decision for ' + group['prefix'])
    ordered = sorted(groups, key=lambda g: -len(g['prefix']))
    families = {}
    for path in index.named:
        matched = next((g for g in ordered if path.startswith(g['prefix'])), None)
        if matched is None:
            raise ValueError('Unassigned source ' + path)
        families[path] = matched
    for name, path, line, visibility, test in index.defs:
        group = families[path]
        related = refs[path, name] + (tests[name] if test else [])
        category = 'test' if test else 'script' if visibility == 'script' else 'function'
        yield (path, str(line), name, category, visibility, ' '.join(related) or '-',
               group['responsibility'], group['reason'], group['evidence'])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('term', nargs='?', default='')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    index = symbols.build()
    register = rows('../decisions.tsv')
    groups = rows('groups.tsv')
    records = list(assignments(index, groups, register))
    if args.check:
        fields = rows('state.tsv')
        if len({f['field'] for f in fields}) != len(fields):
            raise ValueError('Duplicate state entry')
        book = (symbols.ROOT / 'desktop/src/book.rs').read_text(encoding='utf8')
        block = book.split("pub struct Book<'a> {")[1].split('\n}')[0]
        names = re.findall(r'^    (?:pub(?:\(crate\))? )?(\w+): ', block, re.M)
        if names != [r['field'] for r in fields]:
            raise ValueError('Book state changed. Review the field table.')
        for item in rows('writers.tsv'):
            if item['field'] not in names or (item['path'], item['function']) not in index.where:
                raise ValueError('Check writer ' + str(item))
        print(len(index.named), 'sources,', len(records), 'definitions,',
              len(register), 'decisions,', len(fields), 'Book fields')
        return
    print('path\tline\tname\tkind\tvisibility\tregistered roles\tfamily\tstay rationale\tfamily references')
    for row in records:
        if args.term.casefold() in '\t'.join(row).casefold():
            print('\t'.join(row))


if __name__ == '__main__':
    main()
