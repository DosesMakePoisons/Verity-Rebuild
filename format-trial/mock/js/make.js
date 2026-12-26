// Walkthrough "Make your own format". All choices live in ctx.memo.draft.
(function () {
  'use strict';

  var STEP_NAMES = ['Start', 'Medium', 'Page', 'Type', 'Output', 'Save'];
  var STORY_SOURCE = 'feature-mag';

  var SIZES = [
    { id: 'a5', name: 'A5', w: 148, h: 210 },
    { id: 'pocket', name: '120 × 190 mm', w: 120, h: 190 },
    { id: '6x9', name: '6 × 9 in', w: 152.4, h: 228.6 },
    { id: 'letter', name: 'Letter', w: 215.9, h: 279.4 },
    { id: 'a4', name: 'A4', w: 210, h: 297 }
  ];

  var MARGINS = [['top', 'Top'], ['bottom', 'Bottom'], ['inside', 'Inside'], ['outside', 'Outside']];

  var CHOICES = [
    {
      id: 'preset', label: 'Line breaking preset',
      options: ['Body', 'Headline'],
      means: {
        'Body': 'Evens out the spacing of running text, and hyphenates where that helps.',
        'Headline': 'Balances short lines so a heading has no stray last word.'
      }
    },
    {
      id: 'scheme', label: 'Scheme',
      options: ['Exact', 'TeX'],
      off: { 'TeX': 'TeX, not installed' },
      means: { 'Exact': 'Exact is the way of scoring line breaks that comes with the program.' }
    },
    {
      id: 'search', label: 'Search',
      options: ['Whole paragraph', 'First fit'],
      means: {
        'Whole paragraph': 'Weighs all the breaks in a paragraph together before choosing any.',
        'First fit': 'Fills each line in turn and never goes back.'
      }
    },
    {
      id: 'lastLine', label: 'Last line',
      options: ['Free to be short', 'Judged like the others'],
      means: {
        'Free to be short': 'The last line of a paragraph may end wherever the words run out.',
        'Judged like the others': 'A very short last line counts against a set of breaks.'
      }
    }
  ];

  function h() {
    return Shell.h.apply(Shell, arguments);
  }

  function copy(value) {
    return JSON.parse(JSON.stringify(value));
  }

  // ---------- The draft ----------

  function storyParts() {
    return [
      { id: 1, kind: 'Cover', holds: '', repeats: false },
      { id: 2, kind: 'Key', holds: 'Key spread', repeats: false },
      { id: 3, kind: 'Species entry', holds: 'Entry opener, Entry pages', repeats: true },
      { id: 4, kind: 'Glossary', holds: '', repeats: false }
    ];
  }

  function storyPage() {
    return { w: 120, h: 190, margins: { top: 12, bottom: 15, inside: 15, outside: 11 }, cols: 2, facing: true };
  }

  // The format the chosen starting point stands for, or null for a blank one.
  function sourceFormat(data, draft) {
    if (draft.source === 'blank') return null;
    if (draft.source === 'open') {
      var pub = data.publications.filter(function (p) { return p.id === draft.openId; })[0];
      return data.format(pub ? pub.format : 'trade-6x9');
    }
    return data.format(draft.copyOf);
  }

  // Takes page, rules, line breaking and output from the starting point.
  // The part kinds and the name belong to the person and are left alone.
  function seed(data, draft) {
    var from = sourceFormat(data, draft);
    var story = draft.source === 'copy' && draft.copyOf === STORY_SOURCE;
    var medium = data.medium(from ? from.medium : 'book');

    draft.ruleList = medium.rules.map(function (r) {
      return { id: r.id, text: r.text, on: from ? r.on : false };
    });

    if (story) draft.page = storyPage();
    else if (from) {
      draft.page = {
        w: from.page.w, h: from.page.h, margins: copy(from.page.margins),
        cols: from.page.cols, facing: from.page.facing
      };
    } else {
      draft.page = { w: 210, h: 297, margins: { top: 20, bottom: 20, inside: 20, outside: 20 }, cols: 1, facing: false };
    }

    draft.type.preset = from ? from.type.preset : 'Body';
    draft.type.scheme = from ? from.type.scheme : 'Exact';
    draft.type.search = from ? from.type.search : 'Whole paragraph';

    draft.output = { print: !!from, bleed: 3, reading: true };
    if (from) {
      var printLine = from.output.filter(function (o) { return o.indexOf('Print') === 0; })[0];
      var bleed = printLine && printLine.match(/([\d.]+) mm bleed/);
      draft.output.print = !!printLine;
      draft.output.bleed = bleed ? Number(bleed[1]) : (story ? 3 : 0);
      draft.output.reading = story || from.output.some(function (o) { return o.indexOf('Reading') === 0; });
    }
  }

  // Creates the draft with every default. Called at the top of every step's render.
  function ensureDraft(ctx) {
    if (ctx.memo.draft) return ctx.memo.draft;
    var draft = {
      source: 'copy', copyOf: STORY_SOURCE, openId: 'tide',
      mediumMode: 'new', haveId: 'book', mediumName: 'Field guide',
      parts: storyParts(), nextPartId: 5,
      ruleList: [],
      page: null,
      type: {
        styles: [
          { id: 'body', name: 'Body', value: '9 / 12' },
          { id: 'heading', name: 'Heading', value: '14 / 16' },
          { id: 'species', name: 'Species name', value: '11 / 13' },
          { id: 'caption', name: 'Caption', value: '7.5 / 9.5' },
          { id: 'key', name: 'Key entry', value: '8.5 / 11' }
        ],
        preset: 'Body', scheme: 'Exact', search: 'Whole paragraph', lastLine: 'Free to be short'
      },
      output: null,
      name: 'Field guide, pocket',
      saved: false, shared: false
    };
    seed(ctx.data, draft);
    ctx.memo.draft = draft;
    return draft;
  }

  // ---------- What the draft amounts to ----------

  function clamp(n, low, high) {
    n = Number(n);
    if (!isFinite(n)) n = low;
    return Math.min(high, Math.max(low, n));
  }

  function matchingSize(w, h_) {
    return SIZES.filter(function (s) { return s.w === w && s.h === h_; })[0] || null;
  }

  // A page that can always be drawn, whatever is half typed in the inputs.
  function safePage(draft) {
    var p = draft.page;
    var w = clamp(p.w, 50, 1200);
    var ht = clamp(p.h, 50, 1600);
    var size = matchingSize(w, ht);
    return {
      w: w, h: ht,
      label: size ? size.name : w + ' × ' + ht + ' mm',
      margins: {
        top: clamp(p.margins.top, 0, ht * 0.4),
        bottom: clamp(p.margins.bottom, 0, ht * 0.4),
        inside: clamp(p.margins.inside, 0, w * 0.4),
        outside: clamp(p.margins.outside, 0, w * 0.4)
      },
      cols: clamp(p.cols, 1, 4),
      facing: !!p.facing
    };
  }

  function splitHolds(text) {
    return String(text).split(',').map(function (s) { return s.trim(); }).filter(Boolean);
  }

  function buildMedium(data, draft) {
    if (draft.mediumMode === 'have') {
      var have = copy(data.medium(draft.haveId));
      return have;
    }
    var parts = draft.parts
      .filter(function (p) { return p.kind.trim(); })
      .map(function (p) {
        var holds = splitHolds(p.holds);
        return { kind: p.kind.trim(), holds: holds.length ? holds : [p.kind.trim()], repeats: p.repeats };
      });
    return {
      id: 'draft-medium',
      name: draft.mediumName.trim() || 'Unnamed medium',
      madeOf: parts.map(function (p) { return p.kind; }).join(', ') || 'No parts yet',
      parts: parts,
      rules: copy(draft.ruleList),
      asks: []
    };
  }

  function outputList(draft) {
    var out = draft.output;
    var list = [];
    if (out.print) {
      var bleed = clamp(out.bleed, 0, 50);
      list.push('Print PDF (PDF/X-4)' + (bleed > 0 ? ', ' + bleed + ' mm bleed' : ', no bleed'));
    }
    if (out.reading) list.push('Reading PDF (PDF/UA-2)');
    return list;
  }

  function buildFormat(data, draft) {
    var medium = buildMedium(data, draft);
    var body = draft.type.styles[0].value.trim();
    return {
      id: 'my-format',
      name: draft.name.trim() || 'Unnamed format',
      medium: medium.id,
      installed: true, by: 'You', version: '1.0',
      page: safePage(draft),
      type: {
        styles: draft.type.styles.length,
        body: 'Body ' + (body || 'not set'),
        preset: draft.type.preset,
        scheme: draft.type.scheme,
        search: draft.type.search
      },
      output: outputList(draft)
    };
  }

  function fileName(name) {
    var slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
    return (slug || 'format') + '.verityformat';
  }

  // ---------- Small builders ----------

  function input(id, type, value, onInput, extra) {
    var attrs = { id: id, type: type };
    Object.keys(extra || {}).forEach(function (k) { attrs[k] = extra[k]; });
    var el = h('input', attrs);
    el.value = value;
    el.addEventListener('input', function () { onInput(el.value, el); });
    return el;
  }

  function check(id, checked, onChange, disabled) {
    var el = h('input', { id: id, type: 'checkbox' });
    el.checked = !!checked;
    el.disabled = !!disabled;
    el.addEventListener('change', function () { onChange(el.checked); });
    return el;
  }

  // options: [{ value, label, disabled }]
  function select(id, options, value, onChange) {
    var el = h('select', { id: id }, options.map(function (o) {
      var opt = h('option', { value: o.value }, o.label);
      opt.disabled = !!o.disabled;
      return opt;
    }));
    el.value = value;
    el.addEventListener('change', function () { onChange(el.value); });
    return el;
  }

  function field(label, control) {
    return h('div', { class: 'field' }, h('label', { for: control.id }, label), control);
  }

  function replace(box) {
    box.textContent = '';
    for (var i = 1; i < arguments.length; i++) {
      if (arguments[i]) box.appendChild(arguments[i]);
    }
  }

  function stepBar(ctx, at) {
    return h('div', { class: 'toolbar f-make-steps' }, STEP_NAMES.map(function (name, i) {
      var btn = h('button', {
        type: 'button',
        id: 'f-make-step-' + i,
        class: 'f-make-step' + (i === at ? ' on' : '') + (i < at ? ' done' : ''),
        onclick: function () { ctx.goto(i); }
      }, h('span', { class: 'mono' }, String(i + 1)), ' ' + name);
      if (i === at) btn.setAttribute('aria-current', 'step');
      return btn;
    }));
  }

  function foot(ctx) {
    return h('div', { class: 'f-make-foot' },
      h('button', { type: 'button', id: 'f-make-continue', class: 'btn primary go', onclick: function () { ctx.next(); } }, 'Continue'));
  }

  function thumb(page, height) {
    // Keep each sheet narrow enough for two to sit side by side in the side pane.
    var fitted = Math.round(Math.min(height, 120 * page.h / page.w));
    return Shell.pageThumb(page, { height: fitted, spread: page.facing, lines: true });
  }

  function summary(draft) {
    var page = safePage(draft);
    return page.label + ', ' + page.cols + (page.cols === 1 ? ' column' : ' columns') +
      (page.facing ? ', facing pages' : ', single pages');
  }

  function partsTree(medium) {
    var items = [h('div', { class: 'tree-item on' }, medium.name)];
    medium.parts.forEach(function (p) {
      items.push(h('div', { class: 'tree-item sub' }, p.kind,
        p.repeats ? h('span', { class: 'muted small' }, ' repeats') : null));
      p.holds.forEach(function (held) {
        items.push(h('div', { class: 'tree-item sub f-make-held muted small' }, held));
      });
    });
    if (!medium.parts.length) items.push(h('div', { class: 'tree-item sub muted' }, 'No parts yet'));
    return h('div', { class: 'tree' }, items);
  }

  function specimen(draft) {
    return h('div', { class: 'f-make-specimen' }, draft.type.styles.map(function (s) {
      var size = clamp(parseFloat(s.value), 6, 24);
      var line = h('div', { class: 'f-make-sample' }, s.name);
      line.style.fontSize = Math.round(size * 1.33) + 'px';
      return line;
    }));
  }

  // The form on the left, the live preview on the right. Returns the redraw.
  function twoColumns(ctx, root, at, formChildren, extraPreview) {
    var draft = ctx.memo.draft;
    var box = h('div', { class: 'f-make-preview-box stack' });
    function redraw() {
      var medium = buildMedium(ctx.data, draft);
      replace(box,
        h('div', { class: 'h2' }, 'Preview'),
        h('div', { class: 'f-make-thumb' }, thumb(safePage(draft), 180)),
        h('div', { class: 'small mono', id: 'f-make-summary' }, summary(draft)),
        h('div', { class: 'small muted' }, medium.name + ': ' + medium.parts.length +
          (medium.parts.length === 1 ? ' part kind' : ' part kinds')),
        extraPreview ? extraPreview(medium) : null);
    }
    redraw();
    root.appendChild(h('div', { class: 'f-make' },
      stepBar(ctx, at),
      h('div', { class: 'split' },
        h('div', { class: 'f-make-form stack' }, formChildren(redraw), foot(ctx)),
        h('div', { class: 'pane f-make-preview' }, box))));
  }

  // ---------- Step 1: Start ----------

  function renderStart(root, ctx) {
    var draft = ensureDraft(ctx);
    var data = ctx.data;
    var cards = {};

    function mark() {
      Object.keys(cards).forEach(function (key) {
        cards[key].card.classList.toggle('on', key === draft.source);
        cards[key].radio.checked = key === draft.source;
      });
    }

    function choose(source) {
      if (draft.source !== source) {
        draft.source = source;
        seed(data, draft);
      }
      mark();
    }

    function choice(id, title, text, control) {
      var radio = h('input', { type: 'radio', name: 'f-make-source', id: 'f-make-source-' + id });
      radio.addEventListener('change', function () { choose(id); });
      var card = h('div', { class: 'card f-make-choice' },
        h('label', { class: 'f-make-choice-head', for: radio.id }, radio, h('span', { class: 'h2' }, title)),
        h('div', { class: 'muted small' }, text),
        control || null);
      card.addEventListener('click', function (e) {
        if (!/^(SELECT|OPTION|INPUT|LABEL)$/.test(e.target.tagName)) choose(id);
      });
      cards[id] = { card: card, radio: radio };
      return card;
    }

    var copySelect = select('f-make-copyof',
      data.formats.filter(function (f) { return f.installed; })
        .map(function (f) { return { value: f.id, label: f.name }; }),
      draft.copyOf,
      function (v) {
        draft.copyOf = v;
        draft.source = 'copy';
        seed(data, draft);
        mark();
      });

    var openSelect = select('f-make-open',
      data.publications.map(function (p) { return { value: p.id, label: p.title }; }),
      draft.openId,
      function (v) {
        draft.openId = v;
        draft.source = 'open';
        seed(data, draft);
        mark();
      });

    root.appendChild(h('div', { class: 'f-make' },
      stepBar(ctx, 0),
      h('div', { class: 'f-make-single stack' },
        h('div', { class: 'h1' }, 'What do you want to start from?'),
        h('div', { class: 'f-make-choices' },
          choice('copy', 'A copy of a format', 'Keeps its rules, line breaking and output. The original is not changed.', field('Format to copy', copySelect)),
          choice('blank', 'Blank', 'An A4 page, one column, no rules switched on.'),
          choice('open', 'From a publication you have open', 'Takes the format that publication is using.', field('Publication', openSelect))),
        foot(ctx))));
    mark();
  }

  // ---------- Step 2: Medium ----------

  function renderMedium(root, ctx) {
    var draft = ensureDraft(ctx);
    var data = ctx.data;

    twoColumns(ctx, root, 1, function (redraw) {
      var body = h('div', { class: 'stack' });

      function partRow(part) {
        var n = 'f-make-part-' + part.id;
        return h('div', { class: 'card f-make-part' },
          field('Part kind', input(n + '-name', 'text', part.kind, function (v) { part.kind = v; redraw(); })),
          field('Holds (separate with commas)', input(n + '-holds', 'text', part.holds, function (v) { part.holds = v; redraw(); })),
          h('label', { class: 'f-make-check', for: n + '-repeats' },
            check(n + '-repeats', part.repeats, function (on) { part.repeats = on; redraw(); }), 'repeats'),
          h('button', {
            type: 'button', id: n + '-remove', class: 'btn quiet small',
            'aria-label': 'Remove ' + (part.kind || 'this part kind'),
            onclick: function () {
              draft.parts = draft.parts.filter(function (p) { return p !== part; });
              drawBody();
              redraw();
            }
          }, 'Remove'));
      }

      function rules(list, locked) {
        return h('div', { class: 'stack f-make-rules' }, list.map(function (rule) {
          var id = 'f-make-rule-' + rule.id;
          return h('label', { class: 'f-make-check', for: id },
            check(id, rule.on, function (on) { rule.on = on; redraw(); }, locked),
            h('span', null, rule.text));
        }));
      }

      function drawBody() {
        if (draft.mediumMode === 'have') {
          var medium = data.medium(draft.haveId);
          replace(body,
            field('Medium', select('f-make-have',
              ['book', 'magazine', 'handout', 'poster'].map(function (id) {
                return { value: id, label: data.medium(id).name };
              }),
              draft.haveId,
              function (v) { draft.haveId = v; drawBody(); redraw(); })),
            h('div', { class: 'muted small' }, 'Made of: ' + medium.madeOf + '. Its parts and rules stay as they are.'),
            h('div', { class: 'h2' }, 'Rules'),
            rules(medium.rules, true));
          return;
        }
        replace(body,
          field('Name of the new medium', input('f-make-medium-name', 'text', draft.mediumName,
            function (v) { draft.mediumName = v; redraw(); })),
          h('div', { class: 'h2' }, 'Part kinds'),
          h('div', { class: 'stack' }, draft.parts.map(partRow)),
          h('div', { class: 'row f-make-left' }, h('button', {
            type: 'button', id: 'f-make-add-part', class: 'btn small',
            onclick: function () {
              var id = draft.nextPartId++;
              draft.parts.push({ id: id, kind: '', holds: '', repeats: false });
              drawBody();
              redraw();
              var el = document.getElementById('f-make-part-' + id + '-name');
              if (el) el.focus();
            }
          }, 'Add a part kind')),
          h('div', { class: 'h2' }, 'Rules'),
          rules(draft.ruleList, false));
      }

      drawBody();
      return [
        field('Medium for this format', select('f-make-medium-mode',
          [{ value: 'have', label: 'Use a medium you have' }, { value: 'new', label: 'Make a new medium' }],
          draft.mediumMode,
          function (v) { draft.mediumMode = v; drawBody(); redraw(); })),
        body
      ];
    }, partsTree);
  }

  // ---------- Step 3: Page ----------

  function renderPage(root, ctx) {
    var draft = ensureDraft(ctx);

    twoColumns(ctx, root, 2, function (redraw) {
      var page = draft.page;

      function sizeId() {
        var s = matchingSize(Number(page.w), Number(page.h));
        return s ? s.id : 'custom';
      }

      // Half typed or empty text leaves the draft alone; leaving the field tidies it.
      function number(id, get, set, after) {
        var el = input(id, 'number', get(), function (v) {
          var n = parseFloat(v);
          if (!isFinite(n) || n < 0) return;
          set(n);
          if (after) after();
          redraw();
        }, { min: '0', step: 'any', inputmode: 'decimal' });
        el.addEventListener('change', function () { el.value = get(); });
        return el;
      }

      function syncSize() {
        sizes.value = sizeId();
      }

      var width = number('f-make-width', function () { return page.w; }, function (n) { page.w = n; }, syncSize);
      var height = number('f-make-height', function () { return page.h; }, function (n) { page.h = n; }, syncSize);

      var sizes = select('f-make-size',
        SIZES.map(function (s) { return { value: s.id, label: s.name }; })
          .concat([{ value: 'custom', label: 'Custom size' }]),
        sizeId(),
        function (v) {
          var s = SIZES.filter(function (x) { return x.id === v; })[0];
          if (!s) return;
          page.w = s.w;
          page.h = s.h;
          width.value = s.w;
          height.value = s.h;
          redraw();
        });

      return [
        h('div', { class: 'h2' }, 'Size'),
        h('div', { class: 'f-make-fields' },
          field('Common sizes', sizes),
          field('Width, mm', width),
          field('Height, mm', height)),
        h('div', { class: 'h2' }, 'Margins, mm'),
        h('div', { class: 'f-make-fields f-make-margins' }, MARGINS.map(function (m) {
          return field(m[1], number('f-make-margin-' + m[0],
            function () { return page.margins[m[0]]; },
            function (n) { page.margins[m[0]] = n; }));
        })),
        h('div', { class: 'h2' }, 'Columns'),
        h('div', { class: 'f-make-fields' },
          field('Columns', select('f-make-cols',
            [1, 2, 3, 4].map(function (n) { return { value: String(n), label: String(n) }; }),
            String(page.cols),
            function (v) { page.cols = Number(v); redraw(); }))),
        h('label', { class: 'f-make-check', for: 'f-make-facing' },
          check('f-make-facing', page.facing, function (on) { page.facing = on; redraw(); }), 'Facing pages')
      ];
    });
  }

  // ---------- Step 4: Type ----------

  function renderType(root, ctx) {
    var draft = ensureDraft(ctx);
    var type = draft.type;

    twoColumns(ctx, root, 3, function (redraw) {
      return [
        h('div', { class: 'h2' }, 'Styles'),
        h('div', { class: 'card f-make-styles' }, type.styles.map(function (s) {
          var id = 'f-make-style-' + s.id;
          return h('div', { class: 'f-make-style' },
            h('label', { for: id }, s.name),
            input(id, 'text', s.value, function (v) { s.value = v; redraw(); }, { class: 'mono' }));
        })),
        h('div', { class: 'muted small' }, 'Size and leading in points.'),
        h('div', { class: 'h2' }, 'Line breaking'),
        CHOICES.map(function (c) {
          var means = h('div', { class: 'muted small' }, c.means[type[c.id]] || '');
          var control = select('f-make-' + c.id.toLowerCase(),
            c.options.map(function (o) {
              var off = c.off && c.off[o];
              return { value: o, label: off || o, disabled: !!off };
            }),
            type[c.id],
            function (v) {
              type[c.id] = v;
              means.textContent = c.means[v] || '';
              redraw();
            });
          return h('div', { class: 'f-make-choice-line' }, field(c.label, control), means);
        })
      ];
    }, function () { return specimen(draft); });
  }

  // ---------- Step 5: Output ----------

  function renderOutput(root, ctx) {
    var draft = ensureDraft(ctx);
    var out = draft.output;

    twoColumns(ctx, root, 4, function (redraw) {
      var note = h('div', { class: 'stack', 'aria-live': 'polite' });
      var bleed = input('f-make-bleed', 'number', out.bleed, function (v) {
        var n = parseFloat(v);
        if (!isFinite(n) || n < 0) return;
        out.bleed = n;
        changed();
      }, { min: '0', step: 'any', inputmode: 'decimal' });
      bleed.addEventListener('change', function () { bleed.value = out.bleed; });

      function drawNote() {
        bleed.disabled = !out.print;
        var adapt = out.print && !(out.bleed > 0);
        replace(note,
          adapt ? h('div', { class: 'f-make-note adapt' },
            h('span', { class: 'badge adapt' }, 'adapted'),
            h('span', null, 'With no bleed, pictures will stop at the trim edge.')) : null,
          !out.print && !out.reading ? h('div', { class: 'muted small' }, 'Nothing is ticked, so this format exports nothing yet.') : null);
      }

      function changed() {
        drawNote();
        redraw();
      }

      function option(id, label, text, checked, onChange, later) {
        return h('label', { class: 'f-make-check' + (later ? ' muted' : ''), for: id },
          check(id, checked, onChange, later),
          h('span', null, label, later ? [' ', h('span', { class: 'badge' }, 'later')] : null,
            h('span', { class: 'muted small f-make-sub' }, text)));
      }

      drawNote();
      return [
        h('div', { class: 'h2' }, 'Export as'),
        option('f-make-print', 'Print PDF (PDF/X-4)', 'For the printer.', out.print,
          function (on) { out.print = on; changed(); }),
        h('div', { class: 'f-make-fields f-make-indent' }, field('Bleed, mm', bleed)),
        note,
        option('f-make-reading', 'Reading PDF (PDF/UA-2)', 'For screens and screen readers.', out.reading,
          function (on) { out.reading = on; changed(); }),
        option('f-make-epub', 'EPUB', 'Not yet available.', false, function () {}, true),
        option('f-make-web', 'Web page', 'Not yet available.', false, function () {}, true)
      ];
    }, function () {
      return h('div', { class: 'small' }, outputList(draft).join('; ') || 'No output chosen');
    });
  }

  // ---------- Step 6: Save ----------

  function renderSave(root, ctx) {
    var draft = ensureDraft(ctx);
    var shown = h('div', null);
    var saved = h('div', { class: 'stack' });
    var shared = h('div', { class: 'stack' });

    function draw() {
      var format = buildFormat(ctx.data, draft);
      var medium = buildMedium(ctx.data, draft);
      replace(shown, Shell.inspector(format, { medium: medium }));
      replace(saved,
        draft.saved ? h('div', { class: 'h2' }, 'In your formats') : null,
        draft.saved ? h('div', { class: 'grid' }, Shell.formatCard(format, { mediumName: medium.name, badge: 'new' })) : null);
      replace(shared,
        draft.shared ? h('div', { class: 'card f-make-file' },
          h('div', null, 'The file is ', h('span', { class: 'mono' }, fileName(draft.name)), '.'),
          h('div', { class: 'muted small' }, 'A format file is data only. Nothing in it runs.')) : null);
    }

    draw();
    root.appendChild(h('div', { class: 'f-make' },
      stepBar(ctx, 5),
      h('div', { class: 'f-make-single stack' },
        field('Name of the format', input('f-make-name', 'text', draft.name, function (v) { draft.name = v; draw(); })),
        shown,
        h('div', { class: 'row f-make-left' },
          h('button', {
            type: 'button', id: 'f-make-save', class: 'btn primary',
            onclick: function () {
              draft.saved = true;
              draw();
              Shell.toast((draft.name.trim() || 'Unnamed format') + ' saved to your formats');
            }
          }, 'Save to my formats'),
          h('button', {
            type: 'button', id: 'f-make-share', class: 'btn',
            onclick: function () { draft.shared = true; draw(); }
          }, 'Copy as a file to share')),
        shared,
        saved)));
  }

  Shell.register({
    id: 'make',
    title: 'Make your own format',
    blurb: 'Say what it is made of, then set page, type and output.',
    window: 'New format',
    steps: [
      {
        title: 'Start from something',
        doing: 'You choose what your new format starts from.',
        why: 'A copy brings working settings with it, so you only change what differs.',
        render: renderStart
      },
      {
        title: 'Medium',
        doing: 'You say what the publication is made of.',
        why: 'The program uses these part kinds and rules to build each new publication.',
        render: renderMedium
      },
      {
        title: 'Page',
        doing: 'You set the page size, margins and columns.',
        why: 'The spread is redrawn as you type, so you see the shape before you keep it.',
        render: renderPage
      },
      {
        title: 'Type',
        doing: 'You set the styles and how lines are broken.',
        why: 'Every publication made from this format starts with the same type.',
        render: renderType
      },
      {
        title: 'Output',
        doing: 'You tick what the publication can be exported as.',
        why: 'The program warns you now about choices that would change the printed page.',
        render: renderOutput
      },
      {
        title: 'Save and share',
        doing: 'You name the format, then save it or copy it as a file.',
        why: 'A saved format sits beside the others, and its file can be given to someone else.',
        render: renderSave
      }
    ]
  });
})();
