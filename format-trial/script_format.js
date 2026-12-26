// A trial, not product code. Run: node format-trial/script_format.js
//
// It maps out one format, the screenplay, end to end:
//   1. the FORMAT as data (kinds of line, what follows what, the look of each, the page)
//   2. the COMMANDS an author gives (type, Enter, Tab, Backspace)
//   3. the CALLS each command makes on the program (the questions asked of the format)
//   4. the WRITING that results (lines stored by kind, never by look)
//   5. the USES of that writing (pages, scene list, cast list), all worked out, none typed
//
// Nothing below the line marked ENGINE names a screenplay. Swap FORMAT for another table
// (a stage play, a comic script) and the same engine runs it.

const FORMAT = {
  name: 'Feature screenplay',
  medium: 'Screenplay',
  opensOn: 'Write',
  mainMove: 'Next',
  page: { size: 'Letter', linesPerPage: 54, charsPerLine: 60 },
  first: 'Scene heading',
  kinds: {
    'Scene heading': { then: 'Action', or: ['Character'], caps: true, col: 0, wrap: 60, numbered: true },
    'Action': { then: 'Action', or: ['Character', 'Scene heading', 'Transition'], col: 0, wrap: 60 },
    'Character': { then: 'Dialogue', or: ['Parenthetical'], caps: true, col: 22, wrap: 30, speaker: true },
    'Parenthetical': { then: 'Dialogue', or: [], col: 16, wrap: 25, wrapIn: ['(', ')'] },
    'Dialogue': { then: 'Character', or: ['Action', 'Parenthetical', 'Scene heading'], col: 10, wrap: 35 },
    'Transition': { then: 'Scene heading', or: ['Action'], caps: true, col: 48, wrap: 12 },
  },
};

// ---------------------------------------------------------------- ENGINE
const calls = [];                       // every question asked of the format, in order
const ask = (question, answer) => { calls.push(`${question} -> ${answer}`); return answer; };

// The three questions the Write view asks.
const nextKind = (f, after) => ask(`next kind after "${after ?? 'nothing'}"`, after ? f.kinds[after].then : f.first);
const offers = (f, above) => ask(`what Tab offers after "${above ?? 'nothing'}"`,
  above ? [f.kinds[above].then, ...f.kinds[above].or] : Object.keys(f.kinds));
const lookOf = (f, kind) => f.kinds[kind];

// The commands. Each changes the stored lines and nothing else.
function run(f, commands) {
  const lines = [{ kind: nextKind(f, null), text: '' }];
  let at = 0;
  const log = [];
  for (const [cmd, arg] of commands) {
    const above = at > 0 ? lines[at - 1].kind : null;
    if (cmd === 'type') {
      lines[at].text += arg;
    } else if (cmd === 'enter') {
      lines.splice(at + 1, 0, { kind: nextKind(f, lines[at].kind), text: '' });
      at += 1;
    } else if (cmd === 'tab') {
      const ring = offers(f, above);
      lines[at].kind = ring[(ring.indexOf(lines[at].kind) + 1) % ring.length];
    } else if (cmd === 'backspace' && lines[at].text === '' && at > 0) {
      lines.splice(at, 1);
      at -= 1;
    }
    log.push(`${cmd}${arg ? ` "${arg}"` : ''}`.padEnd(46) + `line ${at + 1} is ${lines[at].kind}`);
  }
  return { lines: lines.filter((l) => l.text !== ''), log };
}

// The uses. Everything here is read from the kinds; none of it was typed.
const shown = (f, l) => {
  const k = lookOf(f, l.kind);
  let t = k.caps ? l.text.toUpperCase() : l.text;
  if (k.wrapIn) t = k.wrapIn[0] + t + k.wrapIn[1];
  return t;
};

function wrap(text, width) {
  const out = [];
  let line = '';
  for (const word of text.split(' ')) {
    if (line && (line + ' ' + word).length > width) { out.push(line); line = word; } else line = line ? line + ' ' + word : word;
  }
  if (line) out.push(line);
  return out;
}

function pages(f, lines) {
  const rows = [];
  let scene = 0;
  for (const l of lines) {
    const k = lookOf(f, l.kind);
    if (k.numbered) scene += 1;
    if (rows.length) rows.push('');
    wrap(shown(f, l), k.wrap).forEach((t, i) =>
      rows.push((k.numbered && i === 0 ? String(scene).padEnd(4) : '    ') + ' '.repeat(k.col) + t));
  }
  const out = [];
  for (let i = 0; i < rows.length; i += f.page.linesPerPage) out.push(rows.slice(i, i + f.page.linesPerPage));
  return out;
}

function outline(f, lines) {
  const scenes = [];
  const cast = new Map();
  for (const l of lines) {
    const k = lookOf(f, l.kind);
    if (k.numbered) scenes.push({ heading: shown(f, l), speakers: new Set() });
    if (k.speaker) {
      const who = shown(f, l);
      cast.set(who, (cast.get(who) ?? 0) + 1);
      if (scenes.length) scenes[scenes.length - 1].speakers.add(who);
    }
  }
  return { scenes, cast };
}

// ---------------------------------------------------------------- THE WALK
const session = [
  ['type', 'int. harbour office - night'], ['enter'],
  ['type', 'Rain on the glass. MARA watches the tide gauge fall.'], ['enter'],
  ['tab'], ['type', 'mara'], ['enter'],
  ['type', 'It has never gone this low.'], ['enter'],
  ['type', 'tobin'], ['enter'],
  ['tab'], ['type', 'from the doorway'], ['enter'],
  ['type', 'Then the wreck is showing.'], ['enter'],
  ['tab'], ['tab'], ['tab'], ['type', 'ext. harbour wall - night'], ['enter'],
  ['type', 'They walk out along the wall. The sea is a long way off.'], ['enter'],
  ['enter'], ['backspace'],
];

const { lines, log } = run(FORMAT, session);
const say = (title, rows) => console.log(`\n== ${title} ==\n${rows.join('\n')}`);

say(`FORMAT: ${FORMAT.name} (medium ${FORMAT.medium}; opens on ${FORMAT.opensOn}; main move ${FORMAT.mainMove})`,
  Object.entries(FORMAT.kinds).map(([name, k]) =>
    `${name.padEnd(14)} Enter: ${k.then.padEnd(14)} Tab: ${k.or.join(', ') || 'nothing'}`));
say('COMMANDS the author gave, and where each left them', log);
say(`CALLS the commands made on the format (${calls.length})`, calls);
say('WRITING as stored: a kind and the words as typed', lines.map((l) => `${l.kind.padEnd(14)} ${l.text}`));
pages(FORMAT, lines).forEach((p, i) => say(`USE 1: page ${i + 1}, made by the program`, p));
const o = outline(FORMAT, lines);
say('USE 2: scenes, read from the kinds', o.scenes.map((s, i) => `${i + 1}. ${s.heading}   speakers: ${[...s.speakers].join(', ') || 'none'}`));
say('USE 3: cast, read from the kinds', [...o.cast].map(([who, n]) => `${who.padEnd(10)} ${n} speech${n === 1 ? '' : 'es'}`));
