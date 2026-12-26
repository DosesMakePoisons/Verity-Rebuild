// A trial, not product code. Run: node format-trial/resolver_trial.js
//
// It answers one question on plain data: when several places state a setting,
// which one wins? It tries the two orders on offer in decision 8 and prints, for
// each case, every candidate and the winner under each order.
//
// Places, widest first: medium, format, project, docket, spot.
//   Order A ("the narrower place wins"):   medium, format, project, docket, spot
//   Order B ("your own choice wins"):      medium, format, docket,  project, spot
// A docket's place holds what a second format gives that one docket (a feature's
// own look) as well as anything the author sets for that docket.

const ORDER_A = ['medium', 'format', 'project', 'docket', 'spot'];
const ORDER_B = ['medium', 'format', 'docket', 'project', 'spot'];
//   Order C ("what you set beats what was supplied; among each, the narrower wins"):
//     supplied: medium, format, a docket's own format; then yours: project, docket, spot
const ORDER_C = 'C';
const rank = (order, s) => (order === ORDER_C
  ? (s.own ? 10 : 0) + ORDER_A.indexOf(s.place)
  : order.indexOf(s.place));

// Each statement: where it sits, which style, which setting, the value, and who said it.
function world() {
  return [
    { place: 'medium', style: 'Body', setting: 'size', value: 10, by: 'Magazine medium' },
    { place: 'medium', style: 'Caption', setting: 'size', value: 8, by: 'Magazine medium' },
    { place: 'medium', style: 'Headline', setting: 'size', value: 30, by: 'Magazine medium' },
    { place: 'format', style: 'Body', setting: 'size', value: 9, by: 'Feature magazine format' },
    { place: 'format', style: 'Headline', setting: 'size', value: 36, by: 'Feature magazine format' },
    // "The Last Ferry" takes the Long read format. It restates Body and Headline only.
    { place: 'docket', docket: 'The Last Ferry', style: 'Body', setting: 'size', value: 10, by: 'Long read format' },
    { place: 'docket', docket: 'The Last Ferry', style: 'Headline', setting: 'size', value: 64, by: 'Long read format' },
  ];
}

// The resolver: collect every statement that applies, rank by place, last one wins.
function resolve(statements, order, ask) {
  const applies = statements.filter((s) =>
    s.style === ask.style && s.setting === ask.setting &&
    (s.place !== 'docket' || s.docket === ask.docket) &&
    (s.place !== 'spot' || s.paragraph === ask.paragraph));
  const ranked = applies.slice().sort((x, y) => rank(order, x) - rank(order, y));
  const winner = ranked[ranked.length - 1];
  return { candidates: ranked, winner, hidden: ranked.slice(0, -1) };
}

const show = (r) => (r.winner ? `${r.winner.value} (${r.winner.place}: ${r.winner.by})` : 'nothing stated');
const rows = [];
function tryCase(name, statements, ask, note) {
  const a = resolve(statements, ORDER_A, ask);
  const b = resolve(statements, ORDER_B, ask);
  const c = resolve(statements, ORDER_C, ask);
  rows.push({ name, a: show(a), b: show(b), c: show(c), same: (a.winner === b.winner && b.winner === c.winner) ? 'same' : 'DIFFER', note: note || '' });
  return { a, b };
}

// ---------------------------------------------------------------- THE CASES
let w = world();
tryCase('1. Body in an ordinary feature, nothing changed', w,
  { style: 'Body', setting: 'size', docket: 'Harbour news' });
tryCase('2. Body in The Last Ferry, nothing changed', w,
  { style: 'Body', setting: 'size', docket: 'The Last Ferry' });

// The author sets Body to 11 for the whole project.
w.push({ place: 'project', style: 'Body', setting: 'size', value: 11, by: 'you, for the project', own: true });
tryCase('3. You set Body to 11 for the project: an ordinary feature', w,
  { style: 'Body', setting: 'size', docket: 'Harbour news' });
const ferry = tryCase('4. The same change, seen in The Last Ferry', w,
  { style: 'Body', setting: 'size', docket: 'The Last Ferry' },
  'the decision turns on this row');

// A change with no visible effect must say so and name what overrides it.
const noEffect = ferry.a.winner.place !== 'project'
  ? `Under order A your change does nothing here. Notice: "${ferry.a.winner.by} sets Body in this feature, and overrides the project."`
  : '';

// One paragraph changed by hand.
w.push({ place: 'spot', paragraph: 'p7', style: 'Body', setting: 'size', value: 9, by: 'you, on one paragraph', own: true });
tryCase('5. One paragraph in The Last Ferry set to 9 by hand', w,
  { style: 'Body', setting: 'size', docket: 'The Last Ferry', paragraph: 'p7' });

// The author now gives The Last Ferry its own Body, on purpose.
const w7 = w.filter((s) => s.place !== 'spot');
w7.push({ place: 'docket', docket: 'The Last Ferry', style: 'Body', setting: 'size', value: 10.5, by: 'you, for this feature', own: true });
tryCase('7. You then set Body to 10.5 for The Last Ferry itself', w7,
  { style: 'Body', setting: 'size', docket: 'The Last Ferry' },
  'your narrower choice against your wider one');

// Caption: Long read does not restate it. Merge by setting keeps the one underneath.
tryCase('6. Caption in The Last Ferry (Long read does not mention captions)', w,
  { style: 'Caption', setting: 'size', docket: 'The Last Ferry' },
  'merge by setting: falls through to the medium');

// Stated-and-equal against not-stated.
let e = world();
e.push({ place: 'spot', paragraph: 'p1', style: 'Body', setting: 'size', value: 9, by: 'you, on one paragraph (equal to the format)' });
const before = [
  resolve(e, ORDER_A, { style: 'Body', setting: 'size', docket: 'Harbour news', paragraph: 'p1' }).winner.value,
  resolve(e, ORDER_A, { style: 'Body', setting: 'size', docket: 'Harbour news', paragraph: 'p2' }).winner.value,
];
e.find((s) => s.place === 'format' && s.style === 'Body').value = 12;       // the format changes
const after = [
  resolve(e, ORDER_A, { style: 'Body', setting: 'size', docket: 'Harbour news', paragraph: 'p1' }).winner.value,
  resolve(e, ORDER_A, { style: 'Body', setting: 'size', docket: 'Harbour news', paragraph: 'p2' }).winner.value,
];

// Reset: remove the statement at one place; the value falls to the next place.
const afterReset = (() => {
  const r = e.filter((s) => !(s.place === 'spot' && s.paragraph === 'p1'));
  return resolve(r, ORDER_A, { style: 'Body', setting: 'size', docket: 'Harbour news', paragraph: 'p1' }).winner;
})();

// Removing a source: The Last Ferry stops using Long read.
const removed = (() => {
  const r = w.filter((s) => s.by !== 'Long read format');
  return [
    show(resolve(r, ORDER_A, { style: 'Body', setting: 'size', docket: 'The Last Ferry' })),
    show(resolve(r, ORDER_A, { style: 'Headline', setting: 'size', docket: 'The Last Ferry' })),
  ];
})();

// Two sources, one name, at one place: refused.
function addSource(statements, s) {
  const clash = statements.find((x) => x.place === s.place && x.docket === s.docket &&
    x.style === s.style && x.setting === s.setting && x.by !== s.by);
  return clash ? `refused: "${s.by}" and "${clash.by}" both set ${s.style} ${s.setting} for ${s.docket}` : 'accepted';
}
const clash = addSource(w, { place: 'docket', docket: 'The Last Ferry', style: 'Body', setting: 'size', value: 10.5, by: 'House style format' });

// ---------------------------------------------------------------- THE OUTPUT
console.log('\n| Case | Order A: narrower place wins | Order B: project beats docket | Order C: yours beats supplied | |');
console.log('|---|---|---|---|---|');
for (const r of rows) console.log(`| ${r.name} | ${r.a} | ${r.b} | ${r.c} | ${r.same}${r.note ? '; ' + r.note : ''} |`);
console.log('\nCandidates for case 4, widest first:');
for (const c of ferry.a.candidates) console.log(`  ${c.place.padEnd(8)} ${String(c.value).padEnd(4)} ${c.by}`);
console.log('\n' + noEffect);
console.log(`\nStated-and-equal: paragraph p1 states 9, paragraph p2 inherits 9. Before the format changes: p1=${before[0]}, p2=${before[1]}. After the format goes to 12: p1=${after[0]}, p2=${after[1]}.`);
console.log(`Reset on p1 removes its statement: it becomes ${afterReset.value}, from ${afterReset.by}.`);
console.log(`Removing Long read from The Last Ferry (order A): Body falls to ${removed[0]}; Headline falls to ${removed[1]}.`);
console.log(`A second format setting the same thing for the same docket: ${clash}.`);
