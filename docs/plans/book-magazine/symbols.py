"""Lexical source navigation. A name match alone does not resolve its receiver."""
import os
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[3]

TOKEN = re.compile(r'''
    (?P<c>//[^\n]*|/\*.*?\*/)
  | (?P<raw>b?r(?P<h>\#*)".*?"(?P=h))
  | (?P<s>b?"(?:\\.|[^"\\])*")
  | (?P<ch>b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])')
  | (?P<num>\d\w*)
  | (?P<id>[A-Za-z_]\w*)
  | (?P<p>[{}()\[\];])
''', re.S | re.X)
KEYWORDS = frozenset('''as async await break const continue crate dyn else enum extern false fn for if
impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe
use where while Some None Ok Err'''.split())
VIS = re.compile(r'\bpub\b\s*(?:\(([^)]*)\))?')
TEST = re.compile(r'#\[\s*(?:\w+::)*test\b')
SCRIPT = re.compile(r'[\w.-]+\.ps1\b', re.I)
PS_FN = re.compile(r'^\s*function\s+([A-Za-z_][\w-]*)', re.I)
PS_WORD = re.compile(r'[A-Za-z_][\w-]*')


class Index:
    """Function definitions and the names spelled inside each body, by file."""

    def __init__(self):
        self.defs = []     # (name, path, line, visibility, is_test)
        self.scopes = []   # (path, def id or None for file scope, {name: first line})
        self.bodies = {}   # def id -> {name: first line}
        self.by_name = {}  # name -> [def id]
        self.where = {}    # (path, name) -> [def id]
        self.named = {}    # path -> every item name defined there

    def define(self, name, path, line, visibility, test):
        i = len(self.defs)
        self.defs.append((name, path, line, visibility, test))
        self.by_name.setdefault(name, []).append(i)
        self.where.setdefault((path, name), []).append(i)
        self.named.setdefault(path, set()).add(name)
        return i

    def rust(self, path, text):
        self.named.setdefault(path, set())
        lines = text.split('\n')
        top, stack, pending = {}, [], None
        depth, line, last, want_name = 0, 1, 0, False
        for m in TOKEN.finditer(text):
            kind = m.lastgroup
            if kind in ('c', 'ch', 'num'):
                continue
            start, tok = m.start(), m.group()
            line += text.count('\n', last, start)
            last = start
            names = stack[-1][2] if stack else top
            if kind in ('raw', 's'):
                for script in SCRIPT.findall(tok):
                    names.setdefault(script.lower(), line)
                want_name = False
                continue
            if kind == 'id':
                if want_name and text[start - 1] != '$':
                    pending = [self.define(tok, path, line, *signature(lines, line, tok)), 0]
                    want_name = False
                    continue
                want_name = tok == 'fn' and pending is None
                if pending is None and not want_name and tok not in KEYWORDS:
                    names.setdefault(tok, line)
                continue
            want_name = False
            if pending is not None:
                if tok in ('(', '['):
                    pending[1] += 1
                elif tok in (')', ']'):
                    pending[1] -= 1
                elif pending[1] <= 0 and tok == ';':
                    pending = None
                elif pending[1] <= 0 and tok == '{':
                    depth += 1
                    body = self.bodies[pending[0]] = {}
                    stack.append((pending[0], depth, body))
                    self.scopes.append((path, pending[0], body))
                    pending = None
                continue
            if tok == '{':
                depth += 1
            elif tok == '}':
                if stack and stack[-1][1] == depth:
                    stack.pop()
                depth -= 1
        self.scopes.append((path, None, top))


    def script(self, path, text):
        self.named.setdefault(path, set())
        self.define(path.rsplit('/', 1)[-1].lower(), path, 1, 'script', False)
        names = {}
        for number, line in enumerate(text.split('\n'), 1):
            code = line.split('#', 1)[0]
            found = PS_FN.match(code)
            if found:
                self.define(found[1].lower(), path, number, 'script', False)
                continue
            for word in PS_WORD.findall(code):
                names.setdefault(word.lower(), number)
            for name in SCRIPT.findall(line):
                names.setdefault(name.lower(), number)
        self.scopes.append((path, None, names))

    def label(self, owner):
        return self.defs[owner][0] if owner is not None else '(file scope)'

    def is_test(self, owner):
        return owner is not None and self.defs[owner][4]

    def tests(self, name, path=None):
        return [i for i in self.by_name.get(name, ())
                if self.defs[i][4] and (path is None or self.defs[i][1] == path)]

    def mentions(self, name):
        for path, owner, names in self.scopes:
            if name in names:
                yield path, owner, names[name]

    def spelled(self, ref, symbol):
        path, _, scope = ref.partition('#')
        for i in self.where.get((path, scope), ()):
            line = self.bodies.get(i, {}).get(symbol)
            if line:
                return line
        return None

    def edges(self):
        return sum(1 for _, _, names in self.scopes for n in names if n in self.by_name)


def signature(lines, number, name):
    text = lines[number - 1]
    prefix = text[:text.find('fn ')]
    found = VIS.search(prefix)
    visibility = 'private' if not found else 'pub' + (f'({found[1].strip()})' if found[1] else '')
    test, k = bool(TEST.search(prefix)), number - 2
    while not test and k >= 0:
        line = lines[k].strip()
        if line.startswith('#['):
            test = bool(TEST.search(line))
        elif not line.startswith('//'):
            break
        k -= 1
    return visibility, test


def build():
    index = Index()
    for top in ('desktop', 'crates', 'xtask'):
        for folder, dirs, names in os.walk(ROOT / top):
            dirs[:] = sorted(d for d in dirs if d not in ('target', '.git'))
            for name in sorted(names):
                rel = (Path(folder) / name).relative_to(ROOT).as_posix()
                if name.endswith('.ps1'):
                    index.script(rel, (ROOT / rel).read_bytes().decode('utf8', 'replace'))
                elif name.endswith('.rs') and (top != 'desktop' or rel.startswith('desktop/src/')):
                    index.rust(rel, (ROOT / rel).read_bytes().decode('utf8', 'replace'))
    return index
