// A trial, not product code. Run: node format-trial/resolver_trial_editions.js
//
// Decision 9: a project has several editions (Print, Large print). A statement may be
// shared by all editions or belong to one. Where does an edition's statement rank?
//
// Places, widest first (ruled, decision 8): medium, format, project, docket, spot.
//   Order 1: shared styles, then the edition's styles, then shared spot changes,
//            then spot changes made in one edition.
//   Order 2: anything the edition says beats anything shared.
//   Order 3: at each place the edition's statement beats the shared one, and a
//            narrower place still wins.

const PLACES = ['medium', 'format', 'project', 'docket', 'spot'];
const pi = (s) => PLACES.indexOf(s.place);
const ORDERS = {
  1: (s) => (s.place === 'spot' ? 100 : 0) + (s.edition ? 50 : 0) + pi(s),
  2: (s) => (s.edition ? 1000 : 0) + pi(s),
  3: (s) => pi(s) * 10 + (s.edition ? 5 : 0),
};

const statements = [
  { place: 'format', style: 'Body', value: 9, by: 'Feature magazine format' },
  { place: 'format', style: 'Caption', value: 8, by: 'Feature magazine format' },
  { place: 'project', style: 'Body', value: 11, by: 'you, for the project' },
  { place: 'docket', docket: 'The Last Ferry', style: 'Body', value: 10, by: 'Long read format' },
  { place: 'spot', paragraph: 'c3', style: 'Caption', value: 7, by: 'you, on one caption' },
  // The Large print edition.
  { edition: 'Large print', place: 'format', style: 'Body', value: 16, by: 'Large print edition' },
  { edition: 'Large print', place: 'format', style: 'Caption', value: 14, by: 'Large print edition' },
  { edition: 'Large print', place: 'spot', paragraph: 'p9', style: 'Body', value: 18, by: 'you, in Large print only' },
];

function resolve(list, order, ask) {
  const applies = list.filter((s) =>
    s.style === ask.style &&
    (!s.edition || s.edition === ask.edition) &&
    (s.place !== 'docket' || s.docket === ask.docket) &&
    (s.place !== 'spot' || s.paragraph === ask.paragraph));
  applies.sort((x, y) => ORDERS[order](x) - ORDERS[order](y));
  const w = applies[applies.length - 1];
  return w ? `${w.value} (${w.by})` : 'nothing stated';
}

const cases = [
  ['1. Print: Body in an ordinary feature', { edition: 'Print', style: 'Body', docket: 'Harbour news' }],
  ['2. Large print: Body in an ordinary feature', { edition: 'Large print', style: 'Body', docket: 'Harbour news' }],
  ['3. Large print: Body in The Last Ferry (it has its own Body, 10)', { edition: 'Large print', style: 'Body', docket: 'The Last Ferry' }],
  ['4. Large print: the caption you set to 7 by hand', { edition: 'Large print', style: 'Caption', docket: 'Harbour news', paragraph: 'c3' }],
  ['5. Large print: an ordinary caption', { edition: 'Large print', style: 'Caption', docket: 'Harbour news', paragraph: 'c1' }],
  ['6. Large print: the paragraph you set to 18 in Large print only', { edition: 'Large print', style: 'Body', docket: 'Harbour news', paragraph: 'p9' }],
  ['7. Print: that same paragraph', { edition: 'Print', style: 'Body', docket: 'Harbour news', paragraph: 'p9' }],
];

console.log('\n| Case | Order 1: styles, then hand changes | Order 2: the edition beats everything shared | Order 3: edition beside each place | |');
console.log('|---|---|---|---|---|');
for (const [name, ask] of cases) {
  const r = [1, 2, 3].map((o) => resolve(statements, o, ask));
  const same = r[0] === r[1] && r[1] === r[2] ? 'same' : 'DIFFER';
  console.log(`| ${name} | ${r[0]} | ${r[1]} | ${r[2]} | ${same} |`);
}

// Deleting an edition removes only what was stated for it.
const without = statements.filter((s) => s.edition !== 'Large print');
const gone = statements.length - without.length;
console.log(`\nDeleting the Large print edition removes ${gone} statements, all of them its own.`);
console.log(`Print afterwards, Body in an ordinary feature: ${resolve(without, 1, { edition: 'Print', style: 'Body', docket: 'Harbour news' })} (unchanged).`);
console.log(`Print afterwards, the hand-set caption: ${resolve(without, 1, { edition: 'Print', style: 'Caption', docket: 'Harbour news', paragraph: 'c3' })} (unchanged).`);
