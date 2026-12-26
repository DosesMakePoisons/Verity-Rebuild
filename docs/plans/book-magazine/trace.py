"""Display registered decisions alongside possible source uses."""
from pathlib import Path
import sys
from symbols import ROOT

LIMITS = ('Limits: lexical navigation only. A use means the name is spelled inside a function body or at '
          'file scope. It is not resolved by type, module or trait, so same-named functions merge. Macros '
          'and generated code are not expanded. Calls made through tables, dispatch enums or stored '
          'closures show only where a name is spelled. An indirect caller rests on the register alone. '
          'A clean check shows the register still matches the reviewed text and code. It does not prove '
          'behaviour.')

def show_decision(d, index, slices):
    print(f'\nDecision {d["id"]}  slice {d["slice"]}  contracts {d["contracts"]}\n  {d["decision"]}')
    at = ', '.join(f'line {index.defs[i][2]}, {index.defs[i][3]}'
                   for i in index.where.get((d['owner'], d['symbol']), ())) or 'not found'
    print(f'  owner    {d["owner"]}#{d["symbol"]}  ({at}; file slice {slices.get(d["owner"], "-")})')
    for ref in d['callers'].split(';'):
        line = index.spelled(ref, d['symbol'])
        how = f'spells {d["symbol"]} at line {line}' if line else 'indirect: no spelling, rests on the register'
        print(f'  caller   {ref}  [{slices.get(ref.partition("#")[0], "-")}] {how}')
    for t in d['test'].split(' '):
        where, _, name = t.rpartition('#')
        hits = index.tests(name, where or None)
        print(f'  test     {name}  ' + (', '.join(f'{index.defs[i][1]}:{index.defs[i][2]}' for i in hits)
                                        or 'not found'))
    print(f'  target   {d["target"]}\n  failure  {d["failure"]}')


def show_definition(i, index, slices):
    name, path, line, visibility, test = index.defs[i]
    kind = 'Test' if test else 'Script item' if visibility == 'script' else 'Function'
    print(f'\n{kind} {name}  {path}:{line}  {visibility}  slice {slices.get(path, "-")}')
    others, tests = [], []
    for p, owner, at in index.mentions(name):
        if owner != i:
            (tests if index.is_test(owner) else others).append(f'{p}#{index.label(owner)}:{at}  '
                                                               f'[{slices.get(p, "-")}]')
    print(f'  Spelled by {len(others)} other scopes and {len(tests)} tests '
          '(includes uses of other functions with this name):')
    for entry in others[:60]:
        print('    ' + entry)
    if len(others) > 60:
        print(f'    ... {len(others) - 60} more; use --index for the full list')
    for entry in tests[:12]:
        print('    test ' + entry)
    if len(tests) > 12:
        print(f'    ... {len(tests) - 12} more tests')
    calls = [(n, at) for n, at in sorted(index.bodies.get(i, {}).items(), key=lambda kv: kv[1])
             if n in index.by_name]
    if calls:
        print('  Spells, in body order:')
    for n, at in calls[:60]:
        homes = sorted(index.by_name[n], key=lambda j: (index.defs[j][1] != path,
                       index.defs[j][1].split('/')[:2] != path.split('/')[:2], index.defs[j][1]))
        first = index.defs[homes[0]]
        more = f' (+{len(homes) - 1} more definitions)' if len(homes) > 1 else ''
        print(f'    line {at}: {n} -> {first[1]}:{first[2]}{more}')


def export(index, out):
    lines = ['kind\tname\tpath\tline\tscope\tdetail']
    lines += [f'definition\t{n}\t{p}\t{ln}\t-\t{v}{" test" if t else ""}' for n, p, ln, v, t in index.defs]
    for path, owner, names in index.scopes:
        lines += [f'use\t{n}\t{path}\t{ln}\t{index.label(owner)}\t-'
                  for n, ln in sorted(names.items(), key=lambda kv: kv[1]) if n in index.by_name]
    text = '\n'.join(lines) + '\n'
    if out == '-':
        sys.stdout.write(text)
        return 0
    target = Path(out).resolve()
    if target == ROOT or ROOT in target.parents:
        raise ValueError('Write the index outside the repository, for example in the slice evidence folder')
    with target.open('xb') as f:
        f.write(text.encode('utf8'))
    print(f'Wrote {len(lines) - 1} index rows to {target}. {LIMITS}')
    return 0
