/* Walkthrough "Write a screenplay": Write, Arrange, Outline, then another medium.
   Everything the views know about a screenplay or a stage play is in its medium object. */
(function () {
  'use strict';

  var h = Shell.h;

  /* ---------- the two mediums ---------- */

  var SCREENPLAY = {
    id: 'screenplay',
    name: 'Screenplay',
    store: 'lines',
    lineChars: 60,
    linesPerPage: 54,
    places: { prefixes: ['INT.', 'EXT.'], timeMark: ' - ' },
    more: '(MORE)',
    contd: "(CONT'D)",
    kinds: [
      { name: 'Scene heading', caps: true, col: 0, width: 60, gap: 2, next: 'Action', offers: ['Character'], scene: true, suggest: 'places' },
      { name: 'Action', col: 0, width: 60, gap: 1, next: 'Action', offers: ['Character', 'Scene heading', 'Transition'], splits: true },
      { name: 'Character', caps: true, col: 22, width: 36, gap: 1, next: 'Dialogue', offers: ['Parenthetical'], speaker: true, suggest: 'speakers' },
      { name: 'Parenthetical', col: 16, width: 25, gap: 0, next: 'Dialogue', offers: [], brackets: ['(', ')'], speech: true },
      { name: 'Dialogue', col: 10, width: 35, gap: 0, next: 'Character', offers: ['Action', 'Parenthetical', 'Scene heading'], speech: true },
      { name: 'Transition', caps: true, col: 0, width: 60, gap: 1, next: 'Scene heading', offers: ['Action'], right: true }
    ],
    // Letter paper, 12-point fixed width: 10 characters to the inch, 6 lines to the inch.
    formats: [
      {
        id: 'feature', name: 'Feature screenplay', size: 'Letter, 8½ × 11 in', type: '12 pt fixed width',
        sheetChars: 85, sheetLines: 66, left: 15, lineChars: 60, top: 6, linesPerPage: 54, columns: {}
      },
      {
        id: 'shooting', name: 'Shooting script (scene numbers, wider margins)', size: 'Letter, 8½ × 11 in', type: '12 pt fixed width',
        sheetChars: 85, sheetLines: 66, left: 20, lineChars: 52, top: 8, linesPerPage: 50,
        columns: {
          'Scene heading': { width: 52 }, 'Action': { width: 52 }, 'Character': { col: 19, width: 32 },
          'Parenthetical': { col: 14, width: 22 }, 'Dialogue': { col: 9, width: 31 }, 'Transition': { width: 52 }
        }
      }
    ],
    sample: [
      ['Scene heading', 'INT. Pilot station - night'],
      ['Action', 'A narrow room above the quay. One lamp. The tide clock on the wall has stopped short of its lowest mark.'],
      ['Action', 'MARA, a harbour pilot of about fifty, reads the gauge and writes the figure in a ledger. TOBIN, her nephew, sits on the radiator in his coat.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Is that low?'],
      ['Character', 'Mara'],
      ['Dialogue', 'Lower than I have written down before.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Since when?'],
      ['Character', 'Mara'],
      ['Parenthetical', 'turning back the pages'],
      ['Dialogue', 'Since this book. It starts the spring your mother left for the city.'],
      ['Action', 'Tobin crosses to the window. Below, the boats sit tilted in the mud, their lines hanging straight down.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'You can see the old chain. All the way out to the second post.'],
      ['Character', 'Mara'],
      ['Dialogue', 'Then nothing comes in tonight and nothing goes out.'],
      ['Action', 'The radio clicks. A long hiss, then a man asking for the pilot.'],
      ['Character', 'Mara'],
      ['Parenthetical', 'into the radio'],
      ['Dialogue', 'Station. Go ahead.'],
      ['Action', 'Nothing more. She waits with her thumb on the key. Tobin does not move.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Who was that?'],
      ['Character', 'Mara'],
      ['Dialogue', 'Someone who thinks there is water where there is not. If he holds his course he will be on the bar inside the hour, and he will sit there until morning with the swell working under him. Get your boots.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Me?'],
      ['Character', 'Mara'],
      ['Dialogue', 'You wanted to know how low it was. Come and stand in it.'],
      ['Transition', 'Cut to:'],
      ['Scene heading', 'EXT. Harbour steps - night'],
      ['Action', 'Stone steps, green to the last tread. Under them, where there is always water, there is sand and a bicycle wheel.'],
      ['Action', 'Mara goes down first with the lamp. Tobin follows, one hand on the wall.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'I have never been below this step.'],
      ['Character', 'Mara'],
      ['Dialogue', 'Nobody has, much. Stay where I put my feet. The mud by the outfall will take you to the knee.'],
      ['Action', 'He looks back up at the lit window of the station.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Should somebody stay by the radio?'],
      ['Character', 'Mara'],
      ['Dialogue', 'Somebody should. Tonight there is you and me.'],
      ['Action', 'Far out, a single white light. It is moving, and it is moving the wrong way.'],
      ['Character', 'Mara'],
      ['Dialogue', 'There he is.']
    ]
  };

  var STAGE_PLAY = {
    id: 'stage',
    name: 'Stage play',
    store: 'stageLines',
    lineChars: 60,
    linesPerPage: 54,
    more: '(MORE)',
    contd: "(CONT'D)",
    kinds: [
      { name: 'Act and scene heading', caps: true, col: 0, width: 60, gap: 2, next: 'Stage direction', offers: ['Character'], scene: true },
      { name: 'Stage direction', col: 8, width: 46, gap: 1, next: 'Character', offers: ['Stage direction', 'Act and scene heading'], brackets: ['(', ')'], italic: true, splits: true },
      { name: 'Character', caps: true, col: 0, width: 40, gap: 1, next: 'Dialogue', offers: ['Stage direction'], speaker: true, suggest: 'speakers' },
      { name: 'Dialogue', col: 4, width: 52, gap: 0, next: 'Character', offers: ['Stage direction', 'Act and scene heading'], speech: true }
    ],
    formats: [
      {
        id: 'acting', name: 'Acting edition', size: 'Letter, 8½ × 11 in', type: '12 pt fixed width',
        sheetChars: 85, sheetLines: 66, left: 15, lineChars: 60, top: 6, linesPerPage: 54, columns: {}
      }
    ],
    sample: [
      ['Act and scene heading', 'Act one, scene one. The pilot station.'],
      ['Stage direction', 'A table, a radio, a tide clock. A window faces the audience. It is late. MARA writes in a ledger. TOBIN sits on the floor by the stove.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'You have written the same number twice.'],
      ['Character', 'Mara'],
      ['Dialogue', 'I read it twice.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Did you not believe it?'],
      ['Character', 'Mara'],
      ['Dialogue', 'I believed it. I did not care for it.'],
      ['Stage direction', 'She closes the ledger. TOBIN gets up and looks out over the audience.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'There is no harbour. There is only the floor of it.'],
      ['Character', 'Mara'],
      ['Dialogue', 'It has been there the whole time.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'What is the long dark thing by the wall?'],
      ['Character', 'Mara'],
      ['Dialogue', 'A boat that was there before me. Your grandfather said it carried slate. He also said it carried brandy, so choose.'],
      ['Stage direction', 'The radio hisses. Both turn to it. It says nothing.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Is it broken?'],
      ['Character', 'Mara'],
      ['Dialogue', 'It is listening. So are we.'],
      ['Stage direction', 'A long wait. MARA takes her coat from the chair.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'You said nothing moves tonight.'],
      ['Character', 'Mara'],
      ['Dialogue', 'I said nothing should.'],
      ['Act and scene heading', 'Act one, scene two. The foot of the steps.'],
      ['Stage direction', 'Bare stage. One lamp on the floor, lighting them from below. Water drips somewhere and stops.'],
      ['Character', 'Mara'],
      ['Dialogue', 'Walk where I walk.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'I cannot see where you walk.'],
      ['Character', 'Mara'],
      ['Dialogue', 'Then listen for it. Hard sand knocks. Soft mud says nothing at all.'],
      ['Stage direction', 'TOBIN tries a step, then another. The second makes no sound. He stops.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'Mara.'],
      ['Character', 'Mara'],
      ['Dialogue', 'Do not pull. Lean back and give it time. It lets go of people who are not in a hurry.'],
      ['Stage direction', 'She holds out her hand and waits.'],
      ['Character', 'Tobin'],
      ['Dialogue', 'How long have we got?'],
      ['Character', 'Mara'],
      ['Dialogue', 'Until it turns.']
    ]
  };

  var MEDIUMS = [SCREENPLAY, STAGE_PLAY];

  /* ---------- reading the lines ---------- */

  function kindOf(medium, name) {
    return medium.kinds.filter(function (k) { return k.name === name; })[0] || medium.kinds[0];
  }

  function shown(kind, text) { return kind.caps ? text.toUpperCase() : text; }

  // The records of one medium, made from its sample the first time, with a fresh line at the end.
  function docOf(memo, medium) {
    var lines = memo[medium.store];
    if (!lines) {
      lines = memo[medium.store] = medium.sample.map(function (row) { return { kind: row[0], text: row[1] }; });
      lines.push({ kind: kindOf(medium, lines[lines.length - 1].kind).next, text: '' });
    }
    if (!memo.cur) memo.cur = {};
    if (lines.indexOf(memo.cur[medium.id]) < 0) memo.cur[medium.id] = lines[lines.length - 1];
    return {
      lines: lines,
      get cur() { return memo.cur[medium.id]; },
      set cur(line) { memo.cur[medium.id] = line; }
    };
  }

  // What Tab goes round on line i: what the line above would give on Enter, then what it offers instead.
  function cycleFor(medium, lines, i) {
    if (i === 0) return medium.kinds.map(function (k) { return k.name; });
    var above = kindOf(medium, lines[i - 1].kind);
    return [above.next].concat(above.offers).filter(function (name, n, all) { return all.indexOf(name) === n; });
  }

  function speakerName(text) { return text.replace(/\s*\(.*\)\s*$/, '').trim().toUpperCase(); }

  // Names for line i, the likeliest first: the speaker before the last one.
  function speakers(medium, lines, i) {
    var names = [];
    function add(line) {
      if (!kindOf(medium, line.kind).speaker) return;
      var name = speakerName(line.text);
      if (name && names.indexOf(name) < 0) names.push(name);
    }
    for (var up = i - 1; up >= 0; up--) add(lines[up]);
    if (names.length > 1) names.splice(0, 2, names[1], names[0]);
    lines.slice(i + 1).forEach(add);
    return names;
  }

  function placesUsed(medium, lines, i) {
    var found = [];
    lines.forEach(function (line, n) {
      if (n === i || !kindOf(medium, line.kind).scene) return;
      var text = line.text.toUpperCase().trim();
      medium.places.prefixes.forEach(function (prefix) {
        if (text.indexOf(prefix) !== 0) return;
        var name = text.slice(prefix.length).split(medium.places.timeMark)[0].replace(/\s*-\s*$/, '').trim();
        if (name && !found.some(function (p) { return p.name === name; })) found.push({ prefix: prefix, name: name });
      });
    });
    return found;
  }

  function suggestions(medium, lines, i) {
    var kind = kindOf(medium, lines[i].kind);
    var typed = lines[i].text.toUpperCase();
    if (kind.suggest === 'speakers') {
      var start = typed.trim();
      return speakers(medium, lines, i)
        .filter(function (name) { return name.indexOf(start) === 0 && name !== start; })
        .slice(0, 4)
        .map(function (name) { return { label: name, value: name }; });
    }
    if (kind.suggest !== 'places') return [];
    var places = placesUsed(medium, lines, i);
    var prefix = medium.places.prefixes.filter(function (p) { return typed.indexOf(p) === 0; })[0];
    if (prefix) {
      var rest = typed.slice(prefix.length).replace(/^\s+/, '');
      if (rest.indexOf(medium.places.timeMark) >= 0) return [];
      return places
        .filter(function (p) { return p.name.indexOf(rest) === 0 && p.name !== rest.trim(); })
        .slice(0, 4)
        .map(function (p) { return { label: p.name, value: prefix + ' ' + p.name }; });
    }
    var openings = medium.places.prefixes
      .filter(function (p) { return p.indexOf(typed) === 0; })
      .map(function (p) { return { label: p, value: p + ' ' }; });
    var whole = places
      .map(function (p) { return { label: p.prefix + ' ' + p.name, value: p.prefix + ' ' + p.name, name: p.name }; })
      .filter(function (s) { return s.value.indexOf(typed) === 0 || s.name.indexOf(typed) === 0; });
    return openings.concat(whole).slice(0, 5);
  }

  /* ---------- making pages ---------- */

  function wrap(text, width) {
    var rows = [];
    var row = '';
    text.split(/\s+/).filter(Boolean).forEach(function (word) {
      while (word.length > width) {
        if (row) { rows.push(row); row = ''; }
        rows.push(word.slice(0, width));
        word = word.slice(width);
      }
      if (!word) return;
      if (!row) row = word;
      else if (row.length + 1 + word.length <= width) row += ' ' + word;
      else { rows.push(row); row = word; }
    });
    if (row) rows.push(row);
    return rows;
  }

  function lookOf(medium, format, name) {
    return Object.assign({}, kindOf(medium, name), format.columns[name]);
  }

  function rowsFor(medium, format, line) {
    var look = lookOf(medium, format, line.kind);
    var text = shown(look, line.text.trim());
    if (look.brackets) text = look.brackets[0] + text.replace(/^[(\[]+|[)\]]+$/g, '') + look.brackets[1];
    return wrap(text, look.width).map(function (t) { return { text: t, look: look, line: line }; });
  }

  // A block is what is placed on a page in one go: one line, or a name with all that is said under it.
  function blocksFor(medium, format, lines) {
    var blocks = [];
    var speech = null;
    var scene = -1;
    var scenes = [];
    lines.forEach(function (line) {
      if (!line.text.trim()) return;
      var kind = kindOf(medium, line.kind);
      var rows = rowsFor(medium, format, line);
      if (kind.speech && speech) {
        speech.rows = speech.rows.concat(rows);
        return;
      }
      if (kind.scene) {
        scenes.push({ line: line, heading: shown(kind, line.text.trim()), number: scenes.length + 1, units: 0, speakers: [] });
        scene = scenes.length - 1;
      }
      var block = { kind: kind, rows: rows, gap: kind.gap, scene: scene };
      blocks.push(block);
      speech = kind.speaker ? block : null;
      if (kind.speaker && scene >= 0) {
        var name = speakerName(line.text);
        if (name && scenes[scene].speakers.indexOf(name) < 0) scenes[scene].speakers.push(name);
      }
    });
    return { blocks: blocks, scenes: scenes };
  }

  function layout(medium, format, lines) {
    var built = blocksFor(medium, format, lines);
    var max = format.linesPerPage;
    var pages = [[]];

    function page() { return pages[pages.length - 1]; }
    function put(block, rows) {
      rows.forEach(function (r) { page().push(r); });
      if (block.scene >= 0) built.scenes[block.scene].units += rows.length;
    }
    function blank(n) {
      var rows = [];
      for (var i = 0; i < n; i++) rows.push({ text: '' });
      return rows;
    }

    built.blocks.forEach(function (block) {
      var rows = block.rows;
      var talk = block.kind.speaker && rows.length > 1;
      for (;;) {
        var gap = page().length ? block.gap : 0;
        var room = max - page().length - gap;
        // A heading is not left alone at the foot of a page.
        if (rows.length + (block.kind.scene ? 3 : 0) <= room) {
          put(block, blank(gap).concat(rows));
          return;
        }
        if (talk && room >= 4) {
          var take = Math.min(room - 1, rows.length - 1);
          while (take > 1 && rows[take - 1].look.brackets) take--;
          if (take >= 3) {
            var name = rows[0];
            put(block, blank(gap).concat(rows.slice(0, take), [{ text: medium.more, look: name.look, line: name.line }]));
            pages.push([]);
            rows = [{ text: name.text + ' ' + medium.contd, look: name.look, line: name.line }].concat(rows.slice(take));
            continue;
          }
        }
        if (block.kind.splits && room >= 2 && rows.length - room >= 2) {
          put(block, blank(gap).concat(rows.slice(0, room)));
          pages.push([]);
          rows = rows.slice(room);
          continue;
        }
        if (page().length) { pages.push([]); continue; }
        put(block, rows.slice(0, max));
        pages.push([]);
        rows = rows.slice(max);
        if (!rows.length) return;
      }
    });
    return { pages: pages, scenes: built.scenes };
  }

  function plural(n, word) { return n + ' ' + word + (n === 1 ? '' : 's'); }

  function counts(medium, lines) {
    var made = layout(medium, medium.formats[0], lines);
    var names = speakers(medium, lines, lines.length);
    return plural(made.scenes.length, 'scene') + ', ' + plural(names.length, 'speaker') +
      ', about ' + plural(made.pages.length, 'page');
  }

  /* ---------- shared pieces ---------- */

  var VIEWS = [['write', 'Write'], ['arrange', 'Arrange'], ['outline', 'Outline']];

  function toolbar(ctx, on, extra, goText) {
    return h('div', { class: 'toolbar' },
      h('div', { class: 'tabs', role: 'tablist' }, VIEWS.map(function (view, step) {
        var here = view[0] === on;
        return h('button', {
          type: 'button', role: 'tab', id: 'script-tab-' + view[0], class: here ? 'tab on' : 'tab',
          'aria-selected': String(here),
          onclick: function () { if (!here) ctx.goto(step); }
        }, view[1]);
      })),
      h('div', { class: 'tools' }, extra || null,
        goText ? h('button', { type: 'button', id: 'script-go', class: 'btn primary go', onclick: function () { ctx.next(); } }, goText) : null));
  }

  function paneHead(sub) {
    return [h('div', { class: 'h2' }, 'What the medium says'), sub ? h('div', { class: 'small muted sub' }, sub) : null];
  }

  /* ---------- the Write view: one editor for every medium ---------- */

  function editor(ctx, medium) {
    var doc = docOf(ctx.memo, medium);
    var lines = doc.lines;
    var stream = h('div', { class: 'stream' });
    var main = h('div', { class: 'work' }, stream);
    var side = h('aside', { class: 'pane' });
    var field = null;
    var hint = null;
    var chips = null;
    var offered = [];

    function at() { return lines.indexOf(doc.cur); }

    function column(kind) {
      return {
        class: 'col' + (kind.caps ? ' caps' : '') + (kind.italic ? ' italic' : '') + (kind.right ? ' right' : ''),
        style: 'margin-left:' + kind.col + 'ch;width:' + Math.min(kind.width, medium.lineChars - kind.col) + 'ch'
      };
    }

    function plain(line) {
      var kind = kindOf(medium, line.kind);
      var text = line.text;
      if (text && kind.brackets) text = kind.brackets[0] + text + kind.brackets[1];
      var attrs = column(kind);
      attrs.class += text ? '' : ' empty';
      return h('div', {
        class: 'line', 'data-kind': kind.name, style: 'margin-top:' + (kind.gap ? 1 : 0) + 'lh',
        onclick: function () { doc.cur = line; paint(); }
      }, h('div', attrs, text || ' '));
    }

    function current(line) {
      var kind = kindOf(medium, line.kind);
      var open = kind.brackets ? h('span', null, kind.brackets[0]) : null;
      var close = kind.brackets ? h('span', null, kind.brackets[1]) : null;
      field = h('textarea', {
        id: 'script-line', rows: '1', spellcheck: 'false', autocomplete: 'off',
        'aria-label': kind.name, value: line.text,
        oninput: typed, onkeydown: keys
      });
      var attrs = column(kind);
      attrs.class += ' editing';
      hint = h('div', { class: 'hint', id: 'script-hint' });
      chips = h('div', { class: 'chips', style: 'padding-left:' + Math.min(kind.col, 22) + 'ch' });
      return h('div', { class: 'line now', 'data-kind': kind.name }, hint, h('div', attrs, open, field, close), chips);
    }

    function drawHint() {
      var i = at();
      var kind = kindOf(medium, lines[i].kind);
      var cycle = cycleFor(medium, lines, i);
      var other = cycle[(cycle.indexOf(kind.name) + 1) % cycle.length];
      hint.textContent = '';
      hint.appendChild(h('strong', null, kind.name));
      hint.appendChild(document.createTextNode(' · Enter: ' + kind.next + '. Tab: ' +
        (other === kind.name ? 'no other kind here' : other) + '.'));
    }

    function drawChips() {
      offered = suggestions(medium, lines, at());
      chips.textContent = '';
      offered.forEach(function (s, n) {
        chips.appendChild(h('button', {
          type: 'button', class: 'chip', id: 'script-sug-' + n, tabindex: '-1',
          onmousedown: function (e) { e.preventDefault(); },
          onclick: function () { take(s); }
        }, s.label, n === 0 ? h('span', { class: 'key', 'aria-hidden': 'true' }, ' →') : null));
      });
    }

    function drawSide() {
      var i = at();
      var now = lines[i].kind;
      var above = i > 0 ? lines[i - 1].kind : null;
      side.textContent = '';
      var cycle = cycleFor(medium, lines, i);
      [
        paneHead(medium.name + ': what follows what'),
        h('p', { class: 'count mono small', id: 'script-count' }, counts(medium, lines)),
        h('p', { class: 'small' }, 'Nothing here is about pages. The format makes the pages.'),
        h('table', { class: 'says' },
          h('thead', null, h('tr', null, h('th', null, 'Kind'), h('th', null, 'Enter gives'), h('th', null, 'Tab offers'))),
          h('tbody', null, medium.kinds.map(function (k) {
            return h('tr', { class: (k.name === now ? 'on' : '') + (k.name === above ? ' above' : '') },
              h('th', { scope: 'row' }, k.name), h('td', null, k.next), h('td', null, k.offers.join(', ') || 'none'));
          }))),
        h('p', { class: 'small muted' }, above
          ? 'This line follows ' + above + ' (dashed row), so Tab goes round: ' + cycle.join(', ') + '.'
          : 'This is the first line, so Tab goes round every kind.')
      ].forEach(function (node) {
        [].concat(node).forEach(function (n) { if (n) side.appendChild(n); });
      });
    }

    function size() {
      field.style.height = 'auto';
      field.style.height = field.scrollHeight + 'px';
    }

    // Scrolls only the pane that holds the text, never the page around it.
    function reveal() {
      var box = main;
      while (box && !(box.scrollHeight > box.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(box).overflowY))) {
        box = box.parentElement;
      }
      if (!box) return;
      var view = box.getBoundingClientRect();
      var row = field.closest('.line').getBoundingClientRect();
      if (row.bottom > view.bottom - 12) box.scrollTop += row.bottom - view.bottom + 12;
      else if (row.top < view.top + 8) box.scrollTop -= view.top + 8 - row.top;
    }

    function focus(caret) {
      size();
      field.focus({ preventScroll: true });
      var end = caret === undefined ? field.value.length : caret;
      field.setSelectionRange(end, end);
      reveal();
    }

    function paint(caret) {
      stream.textContent = '';
      lines.forEach(function (line) {
        stream.appendChild(line === doc.cur ? current(line) : plain(line));
      });
      drawHint();
      drawChips();
      drawSide();
      focus(caret);
    }

    function typed() {
      var clean = field.value.replace(/[\r\n]+/g, ' ');
      if (clean !== field.value) field.value = clean;
      doc.cur.text = clean;
      size();
      drawChips();
      var count = side.querySelector('#script-count');
      if (count) count.textContent = counts(medium, lines);
      reveal();
    }

    function take(s) {
      doc.cur.text = s.value;
      field.value = s.value;
      typed();
      focus();
    }

    function keys(e) {
      if (e.isComposing || e.ctrlKey || e.metaKey || e.altKey) return;
      var i = at();
      var line = lines[i];
      if (e.key === 'Enter') {
        e.preventDefault();
        if (!line.text.trim()) return;
        var fresh = { kind: kindOf(medium, line.kind).next, text: '' };
        lines.splice(i + 1, 0, fresh);
        doc.cur = fresh;
        paint();
      } else if (e.key === 'Tab' && !e.shiftKey) {
        e.preventDefault();
        var cycle = cycleFor(medium, lines, i);
        var caret = field.selectionStart;
        line.kind = cycle[(cycle.indexOf(line.kind) + 1) % cycle.length];
        paint(caret);
      } else if (e.key === 'Backspace' && field.value === '') {
        e.preventDefault();
        if (lines.length < 2) return;
        lines.splice(i, 1);
        doc.cur = lines[Math.max(0, i - 1)];
        paint();
      } else if ((e.key === 'ArrowUp' || e.key === 'ArrowDown') && !e.shiftKey) {
        e.preventDefault();
        var to = lines[i + (e.key === 'ArrowUp' ? -1 : 1)];
        if (!to) return;
        doc.cur = to;
        paint();
      } else if (e.key === 'ArrowRight' && !e.shiftKey && offered.length &&
          field.selectionStart === field.value.length && field.selectionEnd === field.value.length) {
        e.preventDefault();
        take(offered[0]);
      }
    }

    return {
      el: h('div', { class: 'split' }, main, side),
      start: function () { paint(); }
    };
  }

  /* ---------- 1. Write ---------- */

  function renderWrite(root, ctx) {
    var write = editor(ctx, SCREENPLAY);
    root.appendChild(h('div', { class: 'f-script' },
      toolbar(ctx, 'write', null, 'See the pages'),
      write.el));
    write.start();
  }

  /* ---------- 2. Arrange: the program makes the pages ---------- */

  function formatOf(memo) {
    var found = SCREENPLAY.formats.filter(function (f) { return f.id === memo.formatId; })[0];
    return found || SCREENPLAY.formats[0];
  }

  function renderPages(root, ctx) {
    var medium = SCREENPLAY;
    var doc = docOf(ctx.memo, medium);
    var strip = h('p', { class: 'note' });
    var sheets = h('div', { class: 'sheets' });
    var side = h('aside', { class: 'pane' });
    var marks = {};

    function mark(name) {
      Object.keys(marks).forEach(function (k) { marks[k].className = k === name ? 'on' : ''; });
    }

    function sheet(rows, number, format, sceneNumbers) {
      var body = rows.map(function (row) {
        if (!row.look) return h('div', { class: 'row-line' }, ' ');
        var look = row.look;
        var scene = look.scene ? sceneNumbers.get(row.line) : null;
        var first = scene && !scene.done;
        if (first) scene.done = true;
        var width = Math.min(look.width, format.lineChars - look.col);
        return h('div', {
          class: 'row-line' + (row.line === doc.cur ? ' cur' : ''), 'data-kind': look.name,
          onmouseenter: function () { mark(look.name); }, onclick: function () { mark(look.name); }
        },
          first ? h('span', { class: 'sn left' }, scene.number) : null,
          h('span', {
            class: 'text' + (look.italic ? ' italic' : '') + (look.right ? ' right' : ''),
            style: 'margin-left:' + look.col + 'ch;width:' + width + 'ch'
          }, row.text),
          first ? h('span', { class: 'sn after', style: 'left:' + (format.lineChars + 2) + 'ch' }, scene.number) : null);
      });
      return h('div', { class: 'paper', style: 'width:' + format.sheetChars + 'ch;height:' + format.sheetLines + 'em' },
        h('div', { class: 'folio', style: 'right:' + (format.sheetChars - format.left - format.lineChars) + 'ch' }, number + '.'),
        h('div', { class: 'area', style: 'left:' + format.left + 'ch;top:' + format.top + 'em;width:' + format.lineChars + 'ch' }, body));
    }

    function draw() {
      var format = formatOf(ctx.memo);
      var made = layout(medium, format, doc.lines);
      var sceneNumbers = new Map(made.scenes.map(function (s) { return [s.line, { number: s.number }]; }));
      var n = made.pages.length;
      strip.textContent = plural(n, 'page') + ', about ' + plural(n, 'minute') +
        ' on screen. The program made every page. You can change nothing here by hand, and you never need to.';
      sheets.textContent = '';
      made.pages.forEach(function (rows, p) { sheets.appendChild(sheet(rows, p + 1, format, sceneNumbers)); });

      var table = side.querySelector('.says-host');
      table.textContent = '';
      marks = {};
      table.appendChild(h('dl', { class: 'kv small' },
        h('dt', null, 'Page'), h('dd', null, format.size),
        h('dt', null, 'Type'), h('dd', null, format.type),
        h('dt', null, 'Lines to a page'), h('dd', { class: 'mono' }, format.linesPerPage),
        h('dt', null, 'Line'), h('dd', { class: 'mono' }, format.lineChars + ' characters')));
      table.appendChild(h('table', { class: 'says' },
        h('thead', null, h('tr', null, h('th', null, 'Kind'), h('th', null, 'Column'), h('th', null, 'Wraps at'))),
        h('tbody', null, medium.kinds.map(function (k) {
          var look = lookOf(medium, format, k.name);
          marks[k.name] = h('tr', null,
            h('th', { scope: 'row' }, k.name),
            h('td', { class: 'mono' }, look.right ? 'set right' : look.col),
            h('td', { class: 'mono' }, Math.min(look.width, format.lineChars - look.col)));
          return marks[k.name];
        }))));
      mark(doc.cur.kind);
    }

    paneHead('The format’s part: ' + medium.name).forEach(function (n) { side.appendChild(n); });
    side.appendChild(h('label', { class: 'field' },
      h('span', null, 'Format'),
      h('select', {
        id: 'script-format', value: formatOf(ctx.memo).id,
        onchange: function (e) { ctx.memo.formatId = e.target.value; draw(); }
      }, medium.formats.map(function (f) { return h('option', { value: f.id }, f.name); }))));
    side.appendChild(h('div', { class: 'says-host' }));
    draw();

    root.appendChild(h('div', { class: 'f-script' },
      toolbar(ctx, 'arrange', null, 'See the outline'),
      h('div', { class: 'split' },
        h('div', { class: 'work' }, strip, sheets),
        side)));
  }

  /* ---------- 3. Outline ---------- */

  function eighths(units, perPage) {
    var total = Math.max(1, Math.round(units / perPage * 8));
    var whole = Math.floor(total / 8);
    var rest = total % 8;
    return [whole || '', rest ? rest + '/8' : ''].join(' ').trim();
  }

  // Moves a scene, heading and all its lines, past its neighbour.
  function moveScene(medium, lines, scenes, i, by) {
    var j = i + by;
    if (j < 0 || j >= scenes.length) return;
    var first = Math.min(i, j);
    var a = lines.indexOf(scenes[first].line);
    var b = lines.indexOf(scenes[first + 1].line);
    var end = scenes[first + 2] ? lines.indexOf(scenes[first + 2].line) : lines.length;
    var swapped = lines.slice(b, end).concat(lines.slice(a, b));
    Array.prototype.splice.apply(lines, [a, end - a].concat(swapped));
  }

  function renderOutline(root, ctx) {
    var medium = SCREENPLAY;
    var doc = docOf(ctx.memo, medium);
    var main = h('div', { class: 'work' });
    var side = h('aside', { class: 'pane' });

    function draw(focusId) {
      var format = formatOf(ctx.memo);
      var made = layout(medium, format, doc.lines);
      var scenes = made.scenes;

      main.textContent = '';
      main.appendChild(h('table', { class: 'scenes' },
        h('thead', null, h('tr', null,
          h('th', null, 'No.'), h('th', null, 'Scene'), h('th', null, 'Pages'), h('th', null, 'Speaking'), h('th', null, 'Move'))),
        h('tbody', null, scenes.map(function (s, i) {
          function button(by, label, word) {
            var id = 'script-' + word + '-' + s.number;
            var off = i + by < 0 || i + by >= scenes.length;
            return h('button', {
              type: 'button', class: 'btn small', id: id, disabled: off,
              'aria-label': label + ' scene ' + s.number,
              onclick: function () {
                moveScene(medium, doc.lines, scenes, i, by);
                draw('script-' + word + '-' + (s.number + by));
              }
            }, label);
          }
          return h('tr', null,
            h('td', { class: 'mono' }, s.number),
            h('td', { class: 'mono heading' }, s.heading),
            h('td', { class: 'mono length' }, eighths(s.units, format.linesPerPage)),
            h('td', null, s.speakers.join(', ') || 'Nobody'),
            h('td', null, h('div', { class: 'moves' }, button(-1, 'Up', 'up'), button(1, 'Down', 'down'))));
        }))));
      if (!scenes.length) main.appendChild(h('p', { class: 'muted' }, 'No scene headings yet. Write one and it appears here.'));

      var tally = {};
      doc.lines.forEach(function (line) {
        if (!kindOf(medium, line.kind).speaker) return;
        var name = speakerName(line.text);
        if (name) tally[name] = (tally[name] || 0) + 1;
      });
      main.appendChild(h('div', { class: 'h2 cast-head' }, 'Cast'));
      main.appendChild(h('table', { class: 'cast' },
        h('tbody', null, Object.keys(tally).sort(function (a, b) { return tally[b] - tally[a]; }).map(function (name) {
          return h('tr', null, h('th', { scope: 'row' }, name), h('td', { class: 'mono' }, plural(tally[name], 'speech').replace('speechs', 'speeches')));
        }))));
      main.appendChild(h('p', { class: 'small muted' }, 'This list is not typed. It is read from the kinds of line.'));

      if (focusId) {
        var target = main.querySelector('#' + focusId);
        if (target && target.disabled) target = target.parentNode.querySelector('button:not([disabled])');
        if (target) target.focus({ preventScroll: true });
      }
    }

    paneHead(medium.name + ': what the outline reads').forEach(function (n) { side.appendChild(n); });
    side.appendChild(h('table', { class: 'says' },
      h('thead', null, h('tr', null, h('th', null, 'Kind'), h('th', null, 'In the outline'))),
      h('tbody', null, medium.kinds.map(function (k) {
        var use = k.scene ? 'Starts a row' : k.speaker ? 'Names who speaks' : 'Counts towards length';
        return h('tr', { class: k.scene || k.speaker ? 'on' : '' }, h('th', { scope: 'row' }, k.name), h('td', null, use));
      }))));
    side.appendChild(h('p', { class: 'small muted' }, 'Lengths are in eighths of a page, the way film people count.'));
    draw();

    root.appendChild(h('div', { class: 'f-script' },
      toolbar(ctx, 'outline', null, 'Try another medium'),
      h('div', { class: 'split' }, main, side)));
  }

  /* ---------- 4. Another medium, the same view ---------- */

  function renderOther(root, ctx) {
    var host = h('div', { class: 'f-script' });

    function medium() {
      return MEDIUMS.filter(function (m) { return m.id === ctx.memo.mediumId; })[0] || MEDIUMS[0];
    }

    function draw() {
      var write = editor(ctx, medium());
      var select = h('label', { class: 'pick' }, 'Medium ',
        h('select', {
          id: 'script-medium', value: medium().id,
          onchange: function (e) { ctx.memo.mediumId = e.target.value; draw(); }
        }, MEDIUMS.map(function (m) { return h('option', { value: m.id }, m.name); })));
      host.textContent = '';
      host.appendChild(toolbar(ctx, 'write', select, null));
      host.appendChild(h('p', { class: 'banner small' }, 'The Write view is the same program. Only the medium’s table changed.'));
      host.appendChild(write.el);
      write.start();
    }

    root.appendChild(host);
    draw();
  }

  Shell.register({
    id: 'script',
    title: 'Write a screenplay',
    blurb: 'Type by kind of line; the pages make themselves',
    window: 'Low Water',
    steps: [
      {
        title: 'Write',
        doing: 'Type a line, press Enter, and press Tab to change what kind of line it is.',
        why: 'The medium says what usually comes next, so you write and the program keeps the shape.',
        render: renderWrite
      },
      {
        title: 'Arrange',
        doing: 'Read the pages, then change the format and watch them set themselves again.',
        why: 'In this medium the program does the arranging, from the same lines you typed.',
        render: renderPages
      },
      {
        title: 'Outline',
        doing: 'Move a scene up or down, then go back to the pages and see that it moved.',
        why: 'Scenes, lengths and speakers are read from the lines, so there is no second list to keep.',
        render: renderOutline
      },
      {
        title: 'Change the medium',
        doing: 'Choose Stage play at the top, then type a few lines and press Tab.',
        why: 'The editor knows nothing about films or theatres; it reads the medium’s table.',
        render: renderOther
      }
    ]
  });
})();
