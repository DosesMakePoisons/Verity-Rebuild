/* Walkthrough "Start a publication": Home, choose a format, answer it, open. */
(function () {
  'use strict';

  var DEFAULT_FORMAT = 'trade-6x9';

  // Fills anything missing, so any step can be entered directly.
  function prepare(ctx) {
    var memo = ctx.memo;
    if (!memo.formatId || !ctx.data.format(memo.formatId)) memo.formatId = DEFAULT_FORMAT;
    if (!memo.filter) memo.filter = 'all';
    if (!memo.answers) memo.answers = {};
    return memo;
  }

  function chosen(ctx) {
    var format = ctx.data.format(prepare(ctx).formatId);
    return { format: format, medium: ctx.data.medium(format.medium) };
  }

  function answersFor(ctx, medium) {
    var all = prepare(ctx).answers;
    if (!all[medium.id]) {
      all[medium.id] = {};
      medium.asks.forEach(function (ask) { all[medium.id][ask.id] = ask.example; });
    }
    return all[medium.id];
  }

  /* ---------- 1. Home ---------- */

  function renderHome(root, ctx) {
    var h = Shell.h;
    prepare(ctx);

    var books = ctx.data.publications.map(function (pub) {
      var format = ctx.data.format(pub.format);
      var medium = ctx.data.medium(format.medium);
      var edited = pub.edited === 'Today' ? 'today' : pub.edited;
      return h('div', { class: 'card book' },
        h('div', { class: 'cover' }, Shell.pageThumb(format.page, { height: 150, lines: true })),
        h('div', { class: 'title' }, pub.title),
        h('div', { class: 'small' }, format.name + ' · ' + medium.name),
        h('div', { class: 'small muted' },
          h('span', { class: 'mono' }, pub.pages + ' pages'), ' · Edited ' + edited));
    });

    root.appendChild(h('div', { class: 'f-start home' },
      h('div', { class: 'spread head' },
        h('div', null,
          h('div', { class: 'h1' }, 'Publications'),
          h('div', { class: 'small muted' }, books.length + ' on this computer')),
        h('div', { class: 'row' },
          h('button', {
            type: 'button', class: 'btn quiet',
            onclick: function () { Shell.toast('Opening a file is not part of this walkthrough.'); }
          }, 'Open a file'),
          h('button', { type: 'button', class: 'btn primary go', onclick: function () { ctx.next(); } },
            'New publication'))),
      h('div', { class: 'shelf' }, books)));
  }

  /* ---------- 2. Choose a format ---------- */

  // `behind` draws the same screen under the dialog, without a second .go.
  function chooser(ctx, behind) {
    var h = Shell.h;
    var memo = prepare(ctx);
    var installed = ctx.data.formats.filter(function (f) { return f.installed; });
    var filters = [['all', 'All'], ['book', 'Book'], ['magazine', 'Magazine'], ['handout', 'Handout']];
    var shown = installed.filter(function (f) {
      return memo.filter === 'all' || f.medium === memo.filter;
    });
    var pick = chosen(ctx);

    function setFilter(id) {
      memo.filter = id;
      var visible = installed.filter(function (f) { return id === 'all' || f.medium === id; });
      var stillShown = visible.some(function (f) { return f.id === memo.formatId; });
      if (!stillShown && visible.length) memo.formatId = visible[0].id;
      ctx.rerender();
    }

    function elsewhere(text) {
      return h('button', {
        type: 'button', class: 'btn quiet small',
        onclick: function () { Shell.toast(text); }
      }, text.split('.')[0]);
    }

    return h('div', { class: 'split chooser' },
      h('div', { class: 'main' },
        h('div', { class: 'h2' }, 'New publication: choose a format'),
        h('div', { class: 'row chips' }, filters.map(function (item) {
          var on = memo.filter === item[0];
          return h('button', {
            type: 'button', class: on ? 'chip on' : 'chip', 'aria-pressed': String(on),
            onclick: function () { setFilter(item[0]); }
          }, item[1]);
        })),
        h('div', { class: 'grid' }, shown.map(function (format) {
          return Shell.formatCard(format, {
            selected: format.id === memo.formatId,
            onclick: function () { memo.formatId = format.id; ctx.rerender(); }
          });
        })),
        h('div', { class: 'row links' },
          elsewhere('Get more formats. See the walkthrough "Get a format".'),
          elsewhere('Make your own. See the walkthrough "Make your own format".'))),
      h('aside', { class: 'pane' },
        h('div', { class: 'h2' }, pick.format.name),
        h('button', {
          type: 'button', class: behind ? 'btn primary' : 'btn primary go',
          onclick: function () { ctx.next(); }
        }, 'Use this format'),
        Shell.inspector(pick.format)));
  }

  function renderChoose(root, ctx) {
    root.appendChild(Shell.h('div', { class: 'f-start fill' }, chooser(ctx, false)));
  }

  /* ---------- 3. Answer what the format asks ---------- */

  function renderAsk(root, ctx) {
    var h = Shell.h;
    var pick = chosen(ctx);
    var answers = answersFor(ctx, pick.medium);

    var fields = pick.medium.asks.map(function (ask) {
      return h('label', { class: 'field' },
        h('span', null, ask.label),
        h('input', {
          type: ask.numeric ? 'number' : 'text',
          min: ask.numeric ? '1' : null,
          max: ask.numeric ? '60' : null,
          value: answers[ask.id],
          oninput: function (event) { answers[ask.id] = event.target.value; }
        }));
    });

    var under = h('div', { class: 'behind', 'aria-hidden': 'true' }, chooser(ctx, true));
    under.setAttribute('inert', '');

    root.appendChild(h('div', { class: 'f-start fill' },
      under,
      h('div', { class: 'sheet-back' },
        h('div', { class: 'sheet', role: 'dialog', 'aria-label': pick.format.name },
          h('div', { class: 'stack ask' },
            h('div', { class: 'h1' }, pick.format.name),
            h('div', { class: 'small muted' },
              'These questions come from the ' + pick.medium.name + ' medium.'),
            fields,
            h('div', { class: 'row actions' },
              h('button', { type: 'button', class: 'btn quiet', onclick: function () { ctx.back(); } },
                'Cancel'),
              h('button', { type: 'button', class: 'btn primary go', onclick: function () { ctx.next(); } },
                'Create')))))));
  }

  /* ---------- 4. The publication opens ---------- */

  // How many of a repeating part the answers asked for ("Chapter" reads "chapters").
  function countOf(part, medium, answers) {
    if (!part.repeats) return 1;
    var id = part.kind.toLowerCase() + 's';
    var ask = medium.asks.filter(function (a) { return a.id === id; })[0];
    if (!ask) return 1;
    var n = parseInt(answers[id], 10);
    if (isNaN(n)) n = parseInt(ask.example, 10);
    return Math.max(1, Math.min(60, n));
  }

  function partsTree(medium, answers) {
    var h = Shell.h;
    var items = [];
    medium.parts.forEach(function (part) {
      var count = countOf(part, medium, answers);
      if (part.repeats) {
        items.push(h('div', { class: 'tree-item' }, part.kind + 's',
          h('span', { class: 'mono muted count' }, count)));
        for (var i = 1; i <= count; i++) {
          items.push(h('div', { class: i === 1 ? 'tree-item sub on' : 'tree-item sub' },
            part.kind + ' ' + i));
        }
      } else {
        items.push(h('div', { class: 'tree-item' }, part.kind));
        part.holds.forEach(function (role) {
          items.push(h('div', { class: 'tree-item sub' }, role));
        });
      }
    });
    return h('div', { class: 'tree' }, items);
  }

  function thumbs(format, medium, answers) {
    var facing = format.page.facing;
    var list = [];

    function add(label, lines, single) {
      list.push(Shell.pageThumb(format.page, {
        height: 124, spread: facing && !single, lines: lines, label: label
      }));
    }

    medium.parts.forEach(function (part) {
      var count = Math.min(2, countOf(part, medium, answers));
      for (var i = 1; i <= count; i++) {
        var prefix = part.repeats ? part.kind + ' ' + i + ': ' : '';
        part.holds.forEach(function (role) {
          var display = /title|cover|sheet/i.test(role);
          add(prefix + role, !display, /cover/i.test(role));
        });
      }
    });

    // A one-run medium has few roles; show some more of its pages.
    if (medium.parts.length === 1) {
      add('Following pages', true);
      add('Following pages', true);
    }
    return list;
  }

  function renderOpen(root, ctx) {
    var h = Shell.h;
    var pick = chosen(ctx);
    var answers = answersFor(ctx, pick.medium);
    var title = String(answers.title || '').trim() || 'Untitled';
    var byline = pick.medium.asks
      .filter(function (a) { return a.id !== 'title' && !a.numeric; })
      .map(function (a) { return String(answers[a.id] || '').trim(); })
      .filter(Boolean)
      .join(' · ');

    root.appendChild(h('div', { class: 'f-start fill' },
      h('div', { class: 'split3' },
        h('nav', { class: 'pane', 'aria-label': 'Parts' },
          h('div', { class: 'h2' }, 'Parts'),
          partsTree(pick.medium, answers)),
        h('div', { class: 'main' },
          h('div', { class: 'title' }, title),
          byline ? h('div', { class: 'small muted' }, byline) : null,
          h('div', { class: 'pages' }, thumbs(pick.format, pick.medium, answers))),
        h('aside', { class: 'pane' },
          h('div', { class: 'h2' }, 'Format'),
          h('div', null, pick.format.name),
          h('div', { class: 'small muted' }, pick.medium.name + ' medium'),
          h('button', {
            type: 'button', class: 'btn small',
            onclick: function () {
              Shell.toast('See the walkthrough "Change a publication\'s format".');
            }
          }, 'Change format'),
          Shell.inspector(pick.format, { compact: true })))));
  }

  Shell.register({
    id: 'start',
    title: 'Start a publication',
    blurb: 'From the shelf to the first pages',
    window: 'Home',
    steps: [
      {
        title: 'Home',
        doing: 'You press New publication on the shelf of your work.',
        why: 'The program keeps each publication with its format, so you can see what every one is made of.',
        render: renderHome
      },
      {
        title: 'Choose a format',
        doing: 'You pick an installed format and read what it holds.',
        why: 'One choice settles the medium, page, type and output together.',
        render: renderChoose
      },
      {
        title: 'Answer what the format asks',
        doing: 'You answer the few questions this format asks, then press Create.',
        why: 'The medium knows what it needs to set up, so you are asked nothing else.',
        render: renderAsk
      },
      {
        title: 'The publication opens',
        doing: 'You look over the publication, ready to write in.',
        why: 'The program has laid out the parts and pages from the format and your answers.',
        render: renderOpen
      }
    ]
  });
})();
