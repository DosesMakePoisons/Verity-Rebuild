// Walkthrough: change a publication's format. Example data only.
(function () {
  'use strict';

  var CURRENT = 'trade-6x9';
  var TARGET = 'feature-mag';

  var CHAPTERS = [
    'Reading a table', 'The moon and the sea', 'Springs and neaps', 'Harbour heights',
    'Secondary ports', 'The rule of twelfths', 'Wind and pressure', 'Tidal streams',
    'Estuaries', 'Crossing a bar', 'Drying out', 'Keeping a log'
  ];

  // Each decision has two options. The first is the default.
  var DECISIONS = [
    {
      id: 'runningHeads',
      title: 'Running heads',
      text: 'Every page of this book has a running head naming the chapter, but the Magazine medium has no place for running heads.',
      options: [
        { value: 'drop', label: 'Drop them', taken: 'Running heads dropped' },
        { value: 'rule', label: 'Keep them as a publication rule', taken: 'Running heads kept as a publication rule' }
      ]
    },
    {
      id: 'footnotes',
      title: 'Footnotes',
      text: 'There are 3 footnotes, but the Magazine medium has no place for footnotes.',
      options: [
        { value: 'end', label: 'Turn them into notes at the end of each feature', taken: '3 footnotes turned into notes at the end of their features' },
        { value: 'rule', label: 'Keep them at the foot of the page as a publication rule', taken: 'Footnotes kept at the foot of the page as a publication rule' }
      ]
    },
    {
      id: 'recto',
      title: 'Right-hand starts',
      text: 'Each chapter starts on a right-hand page, but a feature in this magazine need not.',
      options: [
        { value: 'follow', label: 'Follow the magazine', taken: 'Features may start on either page' },
        { value: 'rule', label: 'Keep right-hand starts as a publication rule', taken: 'Right-hand starts kept as a publication rule' }
      ]
    },
    {
      id: 'index',
      title: 'Index',
      text: 'The book has an Index part, but the Magazine medium has no part kind called Index for it to go to.',
      options: [
        { value: 'department', label: 'Keep it as a department named Index', taken: 'Index kept as a department' },
        { value: 'omit', label: 'Leave it out of the publication (it stays in the saved copy)', taken: 'Index left out; it stays in the saved copy' }
      ]
    }
  ];

  var CARRIES = [
    ['All the text', 'All text of 12 stories, one for each chapter.'],
    ['Matching styles', '9 of 14 styles match a magazine style by name.'],
    ['Pictures', 'All 41 pictures.'],
    ['Contents list', 'The contents list, with its entries.']
  ];

  var ADAPTED = [
    ['Page size', '6 × 9 in becomes 8⅜ × 10⅞ in, so every page is laid out again.'],
    ['Columns', '1 column becomes 3.'],
    ['Parts', '12 chapters become 12 features.'],
    ['Styles with no match', '5 styles are kept as the publication’s own styles.']
  ];

  function h() {
    return window.Shell.h.apply(window.Shell, arguments);
  }

  function choices(memo) {
    memo.choices = memo.choices || {};
    DECISIONS.forEach(function (d) {
      if (!memo.choices[d.id]) memo.choices[d.id] = d.options[0].value;
    });
    return memo.choices;
  }

  function ownRuleCount(picked) {
    return DECISIONS.filter(function (d) { return picked[d.id] === 'rule'; }).length;
  }

  // ---------- workspace (steps 1, 2 and 4) ----------

  function treeItem(text, sub, on) {
    return h('div', { class: 'tree-item' + (sub ? ' sub' : '') + (on ? ' on' : '') }, text);
  }

  function bookTree() {
    return h('div', { class: 'pane' },
      h('div', { class: 'h2' }, 'Tide Tables'),
      h('div', { class: 'tree' },
        treeItem('Front matter'),
        ['Half title', 'Title page', 'Contents'].map(function (t) { return treeItem(t, true); }),
        CHAPTERS.map(function (name, i) { return treeItem('Chapter ' + (i + 1) + ': ' + name, false, i === 0); }),
        treeItem('Back matter'),
        treeItem('Notes', true),
        treeItem('Index', true)));
  }

  function magazineTree(picked) {
    return h('div', { class: 'pane' },
      h('div', { class: 'h2' }, 'Tide Tables'),
      h('div', { class: 'tree' },
        treeItem('Cover'),
        treeItem('Contents'),
        treeItem('Departments'),
        picked.index === 'department'
          ? treeItem('Index', true)
          : h('div', { class: 'tree-item sub muted' }, 'None'),
        CHAPTERS.map(function (name, i) { return treeItem('Feature ' + (i + 1) + ': ' + name, false, i === 0); })));
  }

  function thumbs(page, list) {
    return h('div', { class: 'f-pages' }, list.map(function (item) {
      return window.Shell.pageThumb(page, {
        height: 124, spread: item[1], lines: item[2], label: item[0]
      });
    }));
  }

  function bookView(data, changeButton) {
    var format = data.format(CURRENT);
    return [
      bookTree(),
      thumbs(format.page, [
        ['Title page', false, false],
        ['Contents', true, true],
        ['Chapter opener, chapter 1', true, true],
        ['Body pages', true, true],
        ['Chapter opener, chapter 2', true, true],
        ['Index', true, true]
      ]),
      h('div', { class: 'pane stack' },
        h('div', { class: 'h2' }, 'Format'),
        window.Shell.inspector(format, { compact: true }),
        h('div', { class: 'small muted' }, '212 pages'),
        changeButton)
    ];
  }

  // ---------- step 1 ----------

  function renderBook(root, ctx) {
    var button = h('button', {
      type: 'button', id: 'sw-change', class: 'btn primary go',
      onclick: function () { ctx.next(); }
    }, 'Change format');
    root.appendChild(h('div', { class: 'f-switch split3' }, bookView(ctx.data, button)));
  }

  // ---------- step 2 ----------

  function sectionsOf(data, format) {
    var medium = data.medium(format.medium);
    var page = format.page;
    var m = page.margins;
    var type = format.type;
    return [
      ['Medium', [
        ['Name', medium.name],
        ['Made of', medium.madeOf],
        ['Part kinds', medium.parts.map(function (p) { return p.kind; }).join(', ')],
        ['Rules', medium.rules.filter(function (r) { return r.on; }).map(function (r) { return r.text; }).join('. ')]
      ]],
      ['Page', [
        ['Size', page.label],
        ['Margins (mm)', 'Top ' + m.top + ', bottom ' + m.bottom + ', inside ' + m.inside + ', outside ' + m.outside],
        ['Columns', String(page.cols)],
        ['Facing pages', page.facing ? 'Yes' : 'No']
      ]],
      ['Type', [
        ['Styles', String(type.styles)],
        ['Body', type.body],
        ['Line breaking', type.preset],
        ['Scheme', type.scheme],
        ['Search', type.search]
      ]],
      ['Output', [
        ['Exports', format.output.join('; ')]
      ]]
    ];
  }

  function comparison(data, chosenId) {
    var current = data.format(CURRENT);
    var chosen = data.format(chosenId);
    var left = sectionsOf(data, current);
    var right = sectionsOf(data, chosen);
    return h('div', { class: 'f-compare' },
      h('div', { class: 'f-line f-head' },
        h('span', { class: 'f-label' }),
        h('span', null, 'Now: ' + current.name),
        h('span', null, 'Chosen: ' + chosen.name)),
      left.map(function (section, s) {
        return h('div', { class: 'f-section' },
          h('div', { class: 'h2' }, section[0]),
          section[1].map(function (line, i) {
            var other = right[s][1][i][1];
            var differs = line[1] !== other;
            return h('div', { class: 'f-line' + (differs ? ' f-diff' : '') },
              h('span', { class: 'f-label small' }, line[0],
                differs ? h('span', { class: 'f-mark' }, 'differs') : null),
              h('span', null, line[1]),
              h('span', null, other));
          }));
      }));
  }

  function selectableCard(format, opts, onPick) {
    opts.onclick = onPick;
    var card = window.Shell.formatCard(format, opts);
    card.id = 'sw-card-' + format.id;
    card.setAttribute('aria-pressed', opts.selected ? 'true' : 'false');
    if (card.tagName !== 'BUTTON') {
      card.setAttribute('tabindex', '0');
      card.setAttribute('role', 'button');
      card.addEventListener('keydown', function (e) {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          onPick();
        }
      });
    }
    return card;
  }

  function renderPick(root, ctx) {
    var data = ctx.data;
    var memo = ctx.memo;
    if (!memo.chosen || !data.format(memo.chosen)) memo.chosen = TARGET;

    var cards = h('div', { class: 'grid' });
    var detail = h('div', { class: 'stack' });
    var foot = h('div', { class: 'spread f-foot' });

    function pick(id) {
      memo.chosen = id;
      draw();
      var card = cards.querySelector('#sw-card-' + id);
      if (card) card.focus();
    }

    function draw() {
      cards.textContent = '';
      data.formats.filter(function (f) { return f.installed; }).forEach(function (f) {
        cards.appendChild(selectableCard(f, {
          selected: f.id === memo.chosen,
          badge: f.id === CURRENT ? 'Current' : undefined
        }, function () { pick(f.id); }));
      });

      detail.textContent = '';
      detail.appendChild(comparison(data, memo.chosen));
      if (memo.chosen !== TARGET) {
        detail.appendChild(h('div', { class: 'small muted' },
          'This walkthrough works out the report for Feature magazine only.'));
      }

      foot.textContent = '';
      foot.appendChild(h('span', { class: 'muted' }, 'Nothing changes yet.'));
      foot.appendChild(h('button', {
        type: 'button', id: 'sw-see', class: 'btn primary go',
        onclick: function () { memo.chosen = TARGET; ctx.next(); }
      }, memo.chosen === TARGET ? 'See what would change' : 'See what would change for Feature magazine'));
    }

    draw();

    var behind = h('div', { class: 'split3', inert: '', 'aria-hidden': 'true' },
      bookView(data, h('button', { type: 'button', id: 'sw-change-behind', class: 'btn', tabindex: '-1' }, 'Change format')));

    root.appendChild(h('div', { class: 'f-switch f-dialog' },
      behind,
      h('div', { class: 'sheet-back' },
        h('div', { class: 'sheet stack', role: 'dialog', 'aria-label': 'Change format' },
          h('div', { class: 'h1' }, 'Change format'),
          cards,
          detail,
          foot))));
  }

  // ---------- step 3 ----------

  function group(kind, label, count, children) {
    return h('section', { class: 'card f-group f-' + kind },
      h('div', { class: 'spread f-group-head' },
        h('span', { class: 'badge ' + kind }, label),
        h('span', { class: 'f-count mono' }, count + (count === 1 ? ' item' : ' items'))),
      children);
  }

  function plainList(items) {
    return h('ul', { class: 'f-list' }, items.map(function (item) {
      return h('li', null, h('strong', null, item[0]), h('span', null, item[1]));
    }));
  }

  function decision(d, picked) {
    return h('fieldset', { class: 'f-decision' },
      h('legend', null, d.title),
      h('p', null, d.text),
      d.options.map(function (option) {
        var id = 'sw-' + d.id + '-' + option.value;
        var input = h('input', {
          type: 'radio', id: id, name: 'sw-' + d.id, value: option.value,
          onchange: function () { picked[d.id] = option.value; }
        });
        input.checked = picked[d.id] === option.value;
        return h('label', { class: 'f-option', for: id }, input, h('span', null, option.label));
      }));
  }

  function renderReport(root, ctx) {
    var picked = choices(ctx.memo);
    var total = function (kind, label, count) {
      return h('span', { class: 'f-total' },
        h('span', { class: 'badge ' + kind }, label),
        h('span', { class: 'mono' }, String(count)));
    };

    root.appendChild(h('div', { class: 'f-switch f-report stack' },
      h('div', { class: 'h1' }, 'What changing to Feature magazine would do'),
      h('div', { class: 'row f-totals' },
        total('ok', 'Carries over', CARRIES.length),
        total('adapt', 'Adapted', ADAPTED.length),
        total('ask', 'Needs your decision', DECISIONS.length)),
      group('ok', 'Carries over', CARRIES.length, plainList(CARRIES)),
      group('adapt', 'Adapted', ADAPTED.length, plainList(ADAPTED)),
      group('ask', 'Needs your decision', DECISIONS.length,
        DECISIONS.map(function (d) { return decision(d, picked); })),
      h('div', { class: 'card spread f-foot' },
        h('span', null, 'A copy of the publication as it is now is kept. One Undo brings it back.'),
        h('button', {
          type: 'button', id: 'sw-apply', class: 'btn primary go',
          onclick: function () { ctx.next(); }
        }, 'Change format'))));
  }

  // ---------- step 4 ----------

  function renderResult(root, ctx) {
    var picked = choices(ctx.memo);
    var format = ctx.data.format(TARGET);
    var rules = ownRuleCount(picked);

    var pages = [
      ['Front cover', false, false],
      ['Contents spread', true, true],
      ['Feature opener, feature 1', true, true],
      ['Feature pages', true, true],
      ['Feature opener, feature 2', true, true]
    ];
    if (picked.index === 'department') pages.push(['Department pages, Index', true, true]);

    var undo = h('button', {
      type: 'button', id: 'sw-undo', class: 'btn',
      onclick: function () {
        ctx.goto(0);
        window.Shell.toast('Change of format undone. Tide Tables is a Trade paperback again.');
      }
    }, 'Undo change of format');

    root.appendChild(h('div', { class: 'f-switch split3' },
      magazineTree(picked),
      thumbs(format.page, pages),
      h('div', { class: 'pane stack' },
        h('div', { class: 'h2' }, 'Format'),
        window.Shell.inspector(format, { compact: true }),
        h('div', { class: 'f-note' },
          h('span', { class: 'badge adapt' }, 'Adapted'),
          h('span', null, 'Laid out again: 212 pages became 148')),
        h('div', { class: 'h2' }, 'Your decisions'),
        h('ul', { class: 'f-taken' }, DECISIONS.map(function (d) {
          var option = d.options.filter(function (o) { return o.value === picked[d.id]; })[0] || d.options[0];
          return h('li', null, option.taken);
        })),
        rules > 0
          ? h('div', { class: 'card f-own' },
            'This publication has ' + rules + (rules === 1 ? ' rule' : ' rules') + ' of its own on top of its format')
          : null,
        undo)));
  }

  window.Shell.register({
    id: 'switch',
    title: 'Change a publication’s format',
    blurb: 'Turn a book into a magazine serial and see what would change first.',
    window: 'Tide Tables',
    steps: [
      {
        title: 'A book to become a serial',
        doing: 'You open Tide Tables, a paperback that should now run as a magazine serial, and press Change format.',
        why: 'The program keeps the format beside the publication, so you can always see what it is made from.',
        render: renderBook
      },
      {
        title: 'Pick the new format',
        doing: 'You pick the format to change to and compare it with the one you have.',
        why: 'The program sets the two side by side, section by section, and marks every line that differs.',
        render: renderPick
      },
      {
        title: 'Read the report',
        doing: 'You read what would carry over, what would be adapted and what needs your decision, then confirm.',
        why: 'The program works out everything that does not fit before it touches your publication.',
        render: renderReport
      },
      {
        title: 'In its new format',
        doing: 'You check Tide Tables as a magazine, with the choice to undo the whole change.',
        why: 'The program lays every page out again and records the decisions you took.',
        render: renderResult
      }
    ]
  });
})();
