// Walkthrough "Lay out a comic page": draw, move the gutters, write, outline.
// Every step is a view of the same records in ctx.memo. Geometry is in millimetres
// and becomes pixels only where a page is drawn.
(function () {
  'use strict';

  // The medium, as data. The views read this and know nothing else about comics.
  var COMIC = {
    format: 'Standard comic',
    page: { w: 168, h: 260, inset: 12 },
    gutter: 4,
    frames: [
      { kind: 'Panel', holds: 'a picture and its words' },
      { kind: 'Balloon', holds: 'what someone says' },
      { kind: 'Caption', holds: 'the telling voice' },
      { kind: 'Sound', holds: 'a noise, lettered' }
    ],
    text: [
      { kind: 'Caption', speaker: false, then: 'Balloon' },
      { kind: 'Balloon', speaker: true, then: 'Balloon' },
      { kind: 'Sound', speaker: false, then: 'Balloon' }
    ],
    cast: ['MARA', 'TOBIN'],
    tidy: { snap: 9, close: 14, min: 18 },
    rules: [
      { id: 'snap', text: 'Stay in the live area. An edge within 9 mm of an edge or a gutter snaps to it.' },
      { id: 'close', text: 'A gap narrower than 14 mm is closed.' },
      { id: 'pull', text: 'A box over another panel pulls back to one gutter away.' },
      { id: 'refuse', text: 'Anything under 18 × 18 mm is refused.' }
    ]
  };

  var EPS = 0.001;
  var LIVE = liveArea(COMIC.page);

  function liveArea(page) {
    return { x: page.inset, y: page.inset, w: page.w - page.inset * 2, h: page.h - page.inset * 2 };
  }

  /* ---------- pure geometry ---------- */

  function edges(b) { return { l: b.x, t: b.y, r: b.x + b.w, b: b.y + b.h }; }

  function crosses(a0, a1, b0, b1) { return a0 < b1 - EPS && b0 < a1 - EPS; }

  function overlaps(a, o) { return crosses(a.l, a.r, o.l, o.r) && crosses(a.t, a.b, o.t, o.b); }

  function round(v) { return Math.round(v * 100) / 100; }

  function boxOf(e) { return { x: round(e.l), y: round(e.t), w: round(e.r - e.l), h: round(e.b - e.t) }; }

  // rough box + the other panels' boxes + live area + gutter in;
  // { box (null when refused), rule (the last that fired), fired (all of them) } out.
  function tidy(rough, others, live, gutter) {
    var T = COMIC.tidy;
    var L = edges(live);
    var os = others.map(edges);
    var fired = [];
    var e = edges(rough);

    function fire(name) { if (fired.indexOf(name) < 0) fired.push(name); }
    function set(key, value, name) {
      if (Math.abs(e[key] - value) > 0.05) fire(name);
      e[key] = value;
    }
    function refused() {
      fire('refuse');
      return { box: null, rule: 'refuse', fired: fired };
    }

    // 1. Clamp to the live area.
    set('l', Math.max(e.l, L.l), 'snap');
    set('t', Math.max(e.t, L.t), 'snap');
    set('r', Math.min(e.r, L.r), 'snap');
    set('b', Math.min(e.b, L.b), 'snap');
    if (e.r - e.l <= 0 || e.b - e.t <= 0) return refused();

    // 2. Snap each edge to the nearest candidate within reach.
    function snap(key, candidates) {
      var best = null;
      candidates.forEach(function (c) {
        var d = Math.abs(c - e[key]);
        if (c >= L[key === 'l' || key === 'r' ? 'l' : 't'] - EPS &&
            c <= L[key === 'l' || key === 'r' ? 'r' : 'b'] + EPS &&
            d <= T.snap + EPS && (best === null || d < Math.abs(best - e[key]) - EPS)) best = c;
      });
      if (best !== null) set(key, best, 'snap');
    }
    function each(fn) { return os.map(fn); }
    snap('l', [L.l].concat(each(function (o) { return o.l; }), each(function (o) { return o.r + gutter; })));
    snap('r', [L.r].concat(each(function (o) { return o.r; }), each(function (o) { return o.l - gutter; })));
    snap('t', [L.t].concat(each(function (o) { return o.t; }), each(function (o) { return o.b + gutter; })));
    snap('b', [L.b].concat(each(function (o) { return o.b; }), each(function (o) { return o.t - gutter; })));
    if (e.r - e.l <= 0 || e.b - e.t <= 0) return refused();

    // 3. Close narrow gaps. An edge already inside a panel is left for rule 4.
    function close(key, side, far, crossA, crossB, sign) {
      // sign is -1 for the left and top edges, +1 for the right and bottom ones.
      var nearest = null;
      os.forEach(function (o) {
        if (!crosses(e[crossA], e[crossB], o[crossA], o[crossB])) return;
        if ((o[side] - e[key]) * sign <= EPS) return;   // wholly behind this edge
        var face = o[far];
        if (nearest === null || (face - nearest) * sign < 0) nearest = face;
      });
      var limit = nearest === null ? L[key] : nearest;
      var gap = (limit - e[key]) * sign;
      if (gap < -EPS || gap >= T.close - EPS) return;
      set(key, nearest === null ? L[key] : nearest - sign * gutter, 'close');
    }
    close('l', 'l', 'r', 't', 'b', -1);
    close('r', 'r', 'l', 't', 'b', 1);
    close('t', 't', 'b', 'l', 'r', -1);
    close('b', 'b', 't', 'l', 'r', 1);

    // 4. Pull back from panels still overlapped, the cheapest edge first.
    for (var pass = 0; pass <= os.length * 4; pass++) {
      var hit = os.filter(function (o) { return overlaps(e, o); })[0];
      if (!hit) break;
      var moves = [
        { key: 'l', to: hit.r + gutter, cost: hit.r + gutter - e.l, left: e.r - (hit.r + gutter) },
        { key: 'r', to: hit.l - gutter, cost: e.r - (hit.l - gutter), left: hit.l - gutter - e.l },
        { key: 't', to: hit.b + gutter, cost: hit.b + gutter - e.t, left: e.b - (hit.b + gutter) },
        { key: 'b', to: hit.t - gutter, cost: e.b - (hit.t - gutter), left: hit.t - gutter - e.t }
      ].sort(function (a, b) { return a.cost - b.cost; });
      var move = moves.filter(function (m) { return m.left > 0; })[0];
      if (!move) return refused();
      set(move.key, move.to, 'pull');
    }

    // 5. Refuse what is too small (or could not be freed).
    if (e.r - e.l < T.min - EPS || e.b - e.t < T.min - EPS) return refused();
    if (os.some(function (o) { return overlaps(e, o); })) return refused();
    return { box: boxOf(e), rule: fired.length ? fired[fired.length - 1] : 'none', fired: fired };
  }

  // Rows from the top, then left to right; tops within 10 mm are one row.
  function readingSort(boxed) {
    var byTop = boxed.slice().sort(function (a, b) { return a.y - b.y || a.x - b.x; });
    var rows = [];
    byTop.forEach(function (p) {
      var row = rows[rows.length - 1];
      if (row && p.y - row[0].y <= 10 + EPS) row.push(p);
      else rows.push([p]);
    });
    return rows.reduce(function (all, row) {
      return all.concat(row.sort(function (a, b) { return a.x - b.x; }));
    }, []);
  }

  function layout(name, live, g) {
    var out = [];
    var x = live.x, y = live.y, W = live.w, H = live.h;
    function add(bx, by, bw, bh) { out.push({ x: round(bx), y: round(by), w: round(bw), h: round(bh) }); }
    var i, j;
    if (name === 'tiers') {
      var th = (H - 2 * g) / 3;
      for (i = 0; i < 3; i++) add(x, y + i * (th + g), W, th);
    } else if (name === 'splash') {
      var big = (H - g) * 2 / 3;
      var w3 = (W - 2 * g) / 3;
      add(x, y, W, big);
      for (i = 0; i < 3; i++) add(x + i * (w3 + g), y + big + g, w3, H - g - big);
    } else {
      var cw = (W - g) / 2;
      var rh = (H - 2 * g) / 3;
      for (j = 0; j < 3; j++) for (i = 0; i < 2; i++) add(x + i * (cw + g), y + j * (rh + g), cw, rh);
    }
    return out;
  }

  // The largest empty rectangle of the live area, one gutter clear of every panel.
  function freeSpace(others, live, g) {
    var L = edges(live);
    var blocked = others.map(edges).map(function (o) { return { l: o.l - g, t: o.t - g, r: o.r + g, b: o.b + g }; });
    function stops(a, b, lo, hi) {
      var list = [lo, hi];
      blocked.forEach(function (o) {
        [o[a], o[b]].forEach(function (v) { if (v > lo && v < hi) list.push(v); });
      });
      return list.sort(function (m, n) { return m - n; });
    }
    var xs = stops('l', 'r', L.l, L.r);
    var ys = stops('t', 'b', L.t, L.b);
    var best = null, area = 0;
    for (var a = 0; a < xs.length; a++) for (var b = a + 1; b < xs.length; b++) {
      for (var c = 0; c < ys.length; c++) for (var d = c + 1; d < ys.length; d++) {
        var e = { l: xs[a], r: xs[b], t: ys[c], b: ys[d] };
        var w = e.r - e.l, h_ = e.b - e.t;
        if (w < COMIC.tidy.min - 0.01 || h_ < COMIC.tidy.min - 0.01 || w * h_ <= area) continue;
        if (blocked.some(function (o) { return overlaps(e, o); })) continue;
        best = e; area = w * h_;
      }
    }
    return best ? boxOf(best) : null;
  }

  var AXES = {
    x: { pos: 'x', size: 'w', cross: 'y', crossSize: 'h' },
    y: { pos: 'y', size: 'h', cross: 'x', crossSize: 'w' }
  };

  // Do a's far edge and b's near edge face each other across a gap below `reach`?
  function faces(a, b, ax, reach) {
    var gap = b[ax.pos] - (a[ax.pos] + a[ax.size]);
    return a !== b && gap > -0.5 && gap < reach &&
      crosses(a[ax.cross], a[ax.cross] + a[ax.crossSize], b[ax.cross], b[ax.cross] + b[ax.crossSize]);
  }

  // Every edge lying on the same gutter as one edge of one panel.
  // side: 'end' (right or bottom) or 'start' (left or top).
  function gutterLine(panels, first, axis, side, reach) {
    var ax = AXES[axis];
    var line = { start: [], end: [] };
    line[side].push(first);
    var grew = true;
    while (grew) {
      grew = false;
      panels.forEach(function (p) {
        if (line.start.indexOf(p) < 0 && line.end.some(function (a) { return faces(a, p, ax, reach); })) {
          line.start.push(p); grew = true;
        }
        if (line.end.indexOf(p) < 0 && line.start.some(function (b) { return faces(p, b, ax, reach); })) {
          line.end.push(p); grew = true;
        }
      });
    }
    return line;
  }

  // New boxes with every gap between neighbours set to g. Outer edges do not move.
  // Returns null when a panel would end under the smallest size.
  function regutter(panels, g) {
    var out = panels.map(function (p) { return { x: p.x, y: p.y, w: p.w, h: p.h }; });
    ['x', 'y'].forEach(function (axis) {
      var ax = AXES[axis];
      var doneStart = [], doneEnd = [];
      panels.forEach(function (first) {
        if (doneEnd.indexOf(first) >= 0) return;
        var line = gutterLine(panels, first, axis, 'end', COMIC.tidy.close);
        line.end.forEach(function (p) { doneEnd.push(p); });
        if (!line.start.length) return;
        line.start.forEach(function (p) { doneStart.push(p); });
        function mean(list, fn) { return list.reduce(function (s, p) { return s + fn(p); }, 0) / list.length; }
        var mid = (mean(line.end, function (p) { return p[ax.pos] + p[ax.size]; }) +
          mean(line.start, function (p) { return p[ax.pos]; })) / 2;
        line.end.forEach(function (p) {
          var b = out[panels.indexOf(p)];
          b[ax.size] = mid - g / 2 - b[ax.pos];
        });
        line.start.forEach(function (p) {
          var b = out[panels.indexOf(p)];
          var far = b[ax.pos] + b[ax.size];
          b[ax.pos] = mid + g / 2;
          b[ax.size] = far - b[ax.pos];
        });
      });
    });
    var tooSmall = out.some(function (b, i) {
      return b.w < Math.min(COMIC.tidy.min, panels[i].w) - 0.01 || b.h < Math.min(COMIC.tidy.min, panels[i].h) - 0.01;
    });
    return tooSmall ? null : out;
  }

  // How far one edge (and the edges sharing its gutter) may be dragged.
  function dragPlan(panels, panel, edge, live, g) {
    var axis = edge === 'l' || edge === 'r' ? 'x' : 'y';
    var ax = AXES[axis];
    var side = edge === 'r' || edge === 'b' ? 'end' : 'start';
    var line = gutterLine(panels, panel, axis, side, g + 0.6);
    var lo = -1e6, hi = 1e6;
    var liveStart = live[ax.pos], liveEnd = live[ax.pos] + live[ax.size];
    function inLine(p) { return line.start.indexOf(p) >= 0 || line.end.indexOf(p) >= 0; }
    function beside(a, b) {
      return crosses(a[ax.cross], a[ax.cross] + a[ax.crossSize], b[ax.cross], b[ax.cross] + b[ax.crossSize]);
    }
    line.end.forEach(function (p) {
      var far = p[ax.pos] + p[ax.size];
      var stop = liveEnd;
      panels.forEach(function (o) {
        if (!inLine(o) && beside(p, o) && o[ax.pos] >= far - 0.5) stop = Math.min(stop, o[ax.pos] - g);
      });
      lo = Math.max(lo, COMIC.tidy.min - p[ax.size]);
      hi = Math.min(hi, stop - far);
    });
    line.start.forEach(function (p) {
      var near = p[ax.pos];
      var stop = liveStart;
      panels.forEach(function (o) {
        var far = o[ax.pos] + o[ax.size];
        if (!inLine(o) && beside(p, o) && far <= near + 0.5) stop = Math.max(stop, far + g);
      });
      hi = Math.min(hi, p[ax.size] - COMIC.tidy.min);
      lo = Math.max(lo, stop - near);
    });
    return { axis: axis, ax: ax, line: line, lo: Math.min(0, lo), hi: Math.max(0, hi) };
  }

  if (typeof module === 'object' && module.exports) {
    module.exports = {
      COMIC: COMIC, tidy: tidy, readingSort: readingSort, layout: layout,
      freeSpace: freeSpace, regutter: regutter, dragPlan: dragPlan
    };
  }
  if (typeof window === 'undefined' || !window.Shell) return;

  /* ---------- records ---------- */

  function copy(v) { return JSON.parse(JSON.stringify(v)); }

  function boxed(p) { return p.x !== null; }

  function said(kind, text, who) { return { kind: kind, who: who || '', text: text }; }

  function prepare(ctx) {
    var memo = ctx.memo;
    if (memo.panels) return memo;
    memo.panels = {};
    memo.gutter = COMIC.gutter;
    memo.history = [];
    memo.selected = null;
    memo.lastRule = null;
    memo.nextId = 1;
    memo.workId = 'p1';

    function page(id, boxes, contents) {
      return {
        id: id,
        panels: contents.map(function (c, i) {
          var pid = newPanel(memo, boxes[i]);
          var rec = memo.panels[pid];
          rec.desc = c[0];
          rec.lines = c[1];
          rec.art = c[2];
          rec.file = c[2] === 'placed' ? fileName(Number(id.slice(1)), i + 1) : '';
          return pid;
        })
      };
    }

    memo.pages = [
      page('p1', [
        { x: 12, y: 12, w: 144, h: 80 },
        { x: 12, y: 96, w: 70, h: 74 },
        { x: 86, y: 96, w: 70, h: 74 }
      ], [
        ['The harbour at night. The water has drawn right back and the boats lean in the mud.',
          [said('Caption', 'Low water. Lower than anyone had written down.')], 'sketch'],
        ['Mara on the slip with a lamp, looking past the breakwater.',
          [said('Balloon', 'The bar is showing.', 'MARA')], 'placed'],
        ['Tobin comes down the steps carrying two pairs of boots.',
          [said('Balloon', 'You said one hour.', 'TOBIN'), said('Balloon', 'I said bring the long rope.', 'MARA')], 'none']
      ]),
      page('p2', layout('six', LIVE, COMIC.gutter), [
        ['The two of them walking out over the flats.', [said('Sound', 'SUCK. SUCK.')], 'sketch'],
        ['A marker post, dry to its foot.', [said('Balloon', 'I have never seen its feet.', 'MARA')], 'sketch'],
        ['Tobin stops.', [said('Balloon', 'Is that a light?', 'TOBIN')], 'none'],
        ['A low light far out in the channel.', [], 'sketch'],
        ['Mara raises the lamp.', [said('Balloon', 'Stay behind me.', 'MARA')], 'none'],
        ['The light answers, twice.', [said('Caption', 'Someone out there knew the code.')], 'none']
      ]),
      page('p3', layout('splash', LIVE, COMIC.gutter), [
        ['A coaster sits upright on the sand, every porthole dark but one.',
          [said('Caption', 'She had been due on the morning tide.')], 'placed'],
        ['A rope ladder over the side.', [said('Sound', 'CLUNK')], 'sketch'],
        ['Tobin looks up.', [said('Balloon', 'Do we go up?', 'TOBIN')], 'sketch'],
        ['Mara checks her watch.', [said('Balloon', 'We have until it turns.', 'MARA')], 'none']
      ])
    ];
    return memo;
  }

  function newPanel(memo, box) {
    var id = 'k' + memo.nextId++;
    memo.panels[id] = {
      x: box ? box.x : null, y: box ? box.y : null, w: box ? box.w : null, h: box ? box.h : null,
      desc: '', lines: [], art: 'none', file: ''
    };
    return id;
  }

  function setBox(rec, box) {
    rec.x = box ? box.x : null; rec.y = box ? box.y : null;
    rec.w = box ? box.w : null; rec.h = box ? box.h : null;
  }

  function fileName(pageNo, panelNo) {
    function two(n) { return (n < 10 ? '0' : '') + n; }
    return 'lw01_p' + two(pageNo) + '_' + two(panelNo) + '.tif';
  }

  function workPage(memo) { return memo.pages.filter(function (p) { return p.id === memo.workId; })[0]; }

  function pageNumber(memo, page) { return memo.pages.indexOf(page) + 1; }

  // Ids of a page's panels in reading order; those with no box yet come last.
  function ordered(memo, page) {
    var recs = page.panels.map(function (id) { return memo.panels[id]; });
    var sorted = readingSort(recs.filter(boxed)).concat(recs.filter(function (p) { return !boxed(p); }));
    return sorted.map(function (rec) { return page.panels[recs.indexOf(rec)]; });
  }

  function otherBoxes(memo, page, exceptId) {
    return page.panels.filter(function (id) { return id !== exceptId && boxed(memo.panels[id]); })
      .map(function (id) { return memo.panels[id]; });
  }

  function snapshot(memo) {
    var lists = {};
    memo.pages.forEach(function (p) { lists[p.id] = p.panels.slice(); });
    return { gutter: memo.gutter, lists: lists, panels: copy(memo.panels) };
  }

  function remember(memo, snap) {
    memo.history.push(snap || snapshot(memo));
    if (memo.history.length > 40) memo.history.shift();
  }

  // Puts boxes, gutter and membership back. Words typed since stay with their panels.
  function undo(memo) {
    var snap = memo.history.pop();
    if (!snap) return false;
    var panels = {};
    Object.keys(snap.panels).forEach(function (id) {
      var now = memo.panels[id];
      var then = snap.panels[id];
      panels[id] = now || then;
      setBox(panels[id], then.x === null ? null : then);
    });
    memo.panels = panels;
    memo.gutter = snap.gutter;
    memo.pages.forEach(function (p) { p.panels = snap.lists[p.id].slice(); });
    if (memo.selected && !panels[memo.selected]) memo.selected = null;
    return true;
  }

  function removePanel(memo, id) {
    var page = workPage(memo);
    if (page.panels.indexOf(id) < 0) return;
    remember(memo);
    page.panels.splice(page.panels.indexOf(id), 1);
    delete memo.panels[id];
    memo.selected = null;
  }

  function giveSpace(memo, id) {
    var page = workPage(memo);
    var box = freeSpace(otherBoxes(memo, page, id), LIVE, memo.gutter);
    if (!box) {
      Shell.toast('There is no free space large enough on this page.');
      return false;
    }
    remember(memo);
    setBox(memo.panels[id], box);
    return true;
  }

  function mm(v) { return String(Math.round(v * 10) / 10); }

  function reducedMotion() {
    return window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }

  /* ---------- drawing a page ---------- */

  function scribble() {
    var ns = 'http://www.w3.org/2000/svg';
    var svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('class', 'fc-scribble');
    svg.setAttribute('viewBox', '0 0 100 100');
    svg.setAttribute('preserveAspectRatio', 'none');
    svg.setAttribute('aria-hidden', 'true');
    ['M2 72 C18 66 26 78 44 70 S76 62 98 69',
      'M14 70 L19 46 C24 40 31 41 34 48 L36 69 M20 44 C17 34 31 30 31 40 C31 47 22 49 20 44',
      'M55 66 C57 52 66 48 80 54 L92 52 L84 66 Z M68 52 L69 20 L86 44 L69 46',
      'M8 18 C14 10 26 12 25 19 C24 27 12 27 8 18 M40 86 C52 82 58 90 74 84'].forEach(function (d) {
      var path = document.createElementNS(ns, 'path');
      path.setAttribute('d', d);
      path.setAttribute('vector-effect', 'non-scaling-stroke');
      svg.appendChild(path);
    });
    return svg;
  }

  function place(el, box, k) {
    el.style.left = box.x * k + 'px';
    el.style.top = box.y * k + 'px';
    el.style.width = box.w * k + 'px';
    el.style.height = box.h * k + 'px';
  }

  // Fills `sheet` with the page's panels at k pixels to the millimetre.
  function paint(sheet, memo, page, k, opts) {
    var h = Shell.h;
    sheet.textContent = '';
    sheet.style.width = COMIC.page.w * k + 'px';
    sheet.style.height = COMIC.page.h * k + 'px';
    sheet.style.fontSize = Math.max(opts.thumb ? 4 : 8, 4.6 * k) + 'px';
    var live = h('div', { class: 'fc-live' });
    place(live, LIVE, k);
    sheet.appendChild(live);

    ordered(memo, page).forEach(function (id, i) {
      var rec = memo.panels[id];
      if (!boxed(rec)) return;
      var el = h('div', {
        class: 'fc-panel art-' + rec.art + (opts.selectable && memo.selected === id ? ' sel' : ''),
        'data-id': id
      });
      place(el, rec, k);
      if (rec.art === 'sketch') el.appendChild(scribble());
      var words = h('div', { class: 'fc-words' }, rec.lines.filter(function (l) { return l.text.trim(); }).map(function (l) {
        return h('div', { class: 'fc-' + l.kind.toLowerCase() }, l.text);
      }));
      el.appendChild(words);
      if (rec.art === 'placed') el.appendChild(h('div', { class: 'fc-file mono' }, rec.file));
      el.appendChild(h('span', { class: 'fc-num mono' }, i + 1));
      if (opts.grips) {
        ['l', 'r', 't', 'b'].forEach(function (edge) {
          el.appendChild(h('div', { class: 'fc-grip fc-grip-' + edge, 'data-edge': edge }));
        });
      }
      sheet.appendChild(el);
    });
  }

  /* ---------- parts shared by the steps ---------- */

  function viewTabs(ctx, current) {
    var h = Shell.h;
    return h('div', { class: 'tabs', role: 'group', 'aria-label': 'Views' },
      [['Write', 2], ['Arrange', 0], ['Outline', 3]].map(function (v) {
        var on = v[0] === current;
        return h('button', {
          type: 'button', class: on ? 'tab on' : 'tab', id: 'fc-tab-' + v[0].toLowerCase(),
          'aria-current': on ? 'true' : null,
          onclick: function () { if (!on) ctx.goto(v[1]); }
        }, v[0]);
      }));
  }

  function goButton(ctx, text) {
    return Shell.h('button', {
      type: 'button', class: 'btn primary go fc-end', id: 'fc-go', onclick: function () { ctx.next(); }
    }, text);
  }

  function table(head, rows, marked) {
    var h = Shell.h;
    return h('table', { class: 'fc-table' },
      h('thead', null, h('tr', null, head.map(function (t) { return h('th', null, t); }))),
      h('tbody', null, rows.map(function (cells) {
        return h('tr', { class: cells[0] === marked ? 'on' : null, 'data-kind': cells[0] },
          cells.map(function (c) { return h('td', null, c); }));
      })));
  }

  /* ---------- Arrange: steps 1 and 2 ---------- */

  function arrange(root, ctx, gutters) {
    var h = Shell.h;
    var memo = prepare(ctx);
    var page = workPage(memo);
    var k = 1;
    var drag = null;

    var sheet = h('div', { class: 'fc-sheet', id: 'fc-sheet', tabindex: '0', 'aria-label': 'Page. Drag on empty paper to draw a panel.' });
    var holder = h('div', { class: 'fc-holder' }, sheet);
    var loose = h('div', { class: 'fc-loose' });
    var pane = h('aside', { class: 'pane' });
    var ghosts = [];

    var undoButton = h('button', {
      type: 'button', class: 'btn small', id: 'fc-undo',
      onclick: function () { if (undo(memo)) { syncSlider(); refresh(); } }
    }, 'Undo');

    var slider, sliderValue, sliderOpen = false;
    function syncSlider() {
      if (!slider) return;
      slider.value = memo.gutter;
      sliderValue.textContent = mm(memo.gutter) + ' mm';
    }

    var controls = [];
    if (gutters) {
      sliderValue = h('span', { class: 'mono fc-value' }, mm(memo.gutter) + ' mm');
      slider = h('input', {
        type: 'range', id: 'fc-gutter', min: '1', max: '10', step: '0.5', value: memo.gutter,
        oninput: function () { setGutter(Number(slider.value)); },
        onchange: function () { sliderOpen = false; }
      });
      controls = [
        h('label', { class: 'fc-slider' }, h('span', null, 'Gutter'), slider, sliderValue),
        h('div', { class: 'row fc-layouts' },
          h('span', { class: 'muted small' }, 'Lay this page out as'),
          [['tiers', 'Three tiers'], ['splash', 'Splash and strip'], ['six', 'Grid of six']].map(function (l) {
            return h('button', {
              type: 'button', class: 'btn small', id: 'fc-layout-' + l[0],
              onclick: function () { relay(l[0]); }
            }, l[1]);
          }))
      ];
    }

    function setGutter(g) {
      var lists = memo.pages.map(function (p) { return otherBoxes(memo, p, null); });
      var next = lists.map(function (recs) { return regutter(recs, g); });
      if (next.some(function (n) { return n === null; })) {
        Shell.toast('A gutter that wide would leave a panel under 18 mm.');
        syncSlider();
        return;
      }
      if (!sliderOpen) { remember(memo); sliderOpen = true; }
      lists.forEach(function (recs, i) { recs.forEach(function (rec, j) { setBox(rec, next[i][j]); }); });
      memo.gutter = g;
      sliderValue.textContent = mm(g) + ' mm';
      refresh();
    }

    function relay(name) {
      var boxes = layout(name, LIVE, memo.gutter);
      var ids = ordered(memo, page);
      remember(memo);
      boxes.forEach(function (box, i) {
        if (ids[i]) setBox(memo.panels[ids[i]], box);
        else page.panels.push(newPanel(memo, box));
      });
      ids.slice(boxes.length).forEach(function (id) { setBox(memo.panels[id], null); });
      refresh();
    }

    function fit() {
      var w = holder.clientWidth, h_ = holder.clientHeight;
      if (!w || !h_) return;
      k = Math.max(0.8, Math.min((w - 4) / COMIC.page.w, (h_ - 4) / COMIC.page.h));
      drawSheet();
    }

    function drawSheet() {
      paint(sheet, memo, page, k, { selectable: true, grips: gutters });
      ghosts.forEach(function (g) { place(g.el, g.box, k); sheet.appendChild(g.el); });
    }

    function panelEl(id) { return sheet.querySelector('.fc-panel[data-id="' + id + '"]'); }

    function drawLoose() {
      loose.textContent = '';
      ordered(memo, page).forEach(function (id, i) {
        if (boxed(memo.panels[id])) return;
        loose.appendChild(h('div', { class: 'row fc-loose-item' },
          h('span', { class: 'small' }, 'Panel ' + (i + 1)),
          h('span', { class: 'badge ask' }, 'No box yet'),
          h('button', {
            type: 'button', class: 'btn small', id: 'fc-space-' + id,
            onclick: function () { if (giveSpace(memo, id)) { memo.selected = id; refresh(); } }
          }, 'Give it the free space')));
      });
    }

    function drawPane() {
      pane.textContent = '';
      var sel = memo.selected && memo.panels[memo.selected];
      var number = sel ? ordered(memo, page).indexOf(memo.selected) + 1 : 0;
      var record = null;
      if (sel) {
        record = h('div', null,
          h('dl', { class: 'kv small' },
            [['x', sel.x], ['y', sel.y], ['w', sel.w], ['h', sel.h]].map(function (p) {
              return [h('dt', null, p[0]), h('dd', { class: 'mono' }, p[1] === null ? 'none' : mm(p[1]) + ' mm')];
            }),
            h('dt', null, 'picture shows'), h('dd', null, sel.desc || 'not written'),
            h('dt', null, 'lines'), h('dd', { class: 'mono' }, sel.lines.length),
            h('dt', null, 'art'), h('dd', { class: 'mono' }, sel.art)),
          h('button', {
            type: 'button', class: 'btn small', id: 'fc-remove',
            onclick: function () { removePanel(memo, memo.selected); refresh(); }
          }, 'Remove panel'));
      }
      [h('div', { class: 'h2' }, 'What the medium says'),
        table(['Frame', 'Holds'], COMIC.frames.map(function (f) { return [f.kind, f.holds]; }), 'Panel'),
        h('div', { class: 'small fc-gridline' },
          'Page ', h('span', { class: 'mono' }, COMIC.page.w + ' × ' + COMIC.page.h + '\u00a0mm'),
          '. Live area ', h('span', { class: 'mono' }, LIVE.w + ' × ' + LIVE.h + '\u00a0mm'),
          '. Gutter ', h('span', { class: 'mono' }, mm(memo.gutter) + '\u00a0mm'), '.'),
        h('div', { class: 'fc-label small muted' }, 'How a drawn box is tidied'),
        h('ol', { class: 'fc-rules small' }, COMIC.rules.map(function (r) {
          return h('li', { class: r.id === memo.lastRule ? 'on' : null, 'data-rule': r.id }, r.text);
        })),
        h('div', { class: 'fc-label h2' }, sel ? 'Panel ' + number : 'No panel selected'),
        record || h('div', { class: 'small muted' }, 'Click a panel to see its record.')
      ].forEach(function (el) { pane.appendChild(el); });
    }

    function refresh() {
      drawSheet();
      drawLoose();
      drawPane();
      undoButton.disabled = !memo.history.length;
    }

    function select(id) {
      memo.selected = id;
      Array.prototype.forEach.call(sheet.querySelectorAll('.fc-panel'), function (el) {
        el.classList.toggle('sel', el.getAttribute('data-id') === id);
      });
      drawPane();
    }

    function ghost(box, refused) {
      var el = h('div', { class: 'fc-ghost' + (refused ? ' refused' : '') });
      var item = { el: el, box: box };
      ghosts.push(item);
      place(el, box, k);
      sheet.appendChild(el);
      setTimeout(function () {
        ghosts.splice(ghosts.indexOf(item), 1);
        if (el.parentNode) el.parentNode.removeChild(el);
      }, 1100);
    }

    function addDrawn(rough) {
      var result = tidy(rough, otherBoxes(memo, page, null), LIVE, memo.gutter);
      memo.lastRule = result.rule === 'none' ? null : result.rule;
      if (!result.box) {
        ghost(rough, true);
        Shell.toast('No room for a panel there');
        drawPane();
        return;
      }
      remember(memo);
      var id = newPanel(memo, result.box);
      page.panels.push(id);
      memo.selected = id;
      ghost(rough, false);
      refresh();
      var el = panelEl(id);
      if (el && !reducedMotion()) {
        place(el, rough, k);
        void el.offsetWidth;
        el.classList.add('settling');
        place(el, result.box, k);
      }
    }

    function point(e) {
      var r = sheet.getBoundingClientRect();
      return {
        x: Math.max(0, Math.min(COMIC.page.w, (e.clientX - r.left) / k)),
        y: Math.max(0, Math.min(COMIC.page.h, (e.clientY - r.top) / k))
      };
    }

    function between(a, b) {
      return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(b.x - a.x), h: Math.abs(b.y - a.y) };
    }

    sheet.addEventListener('pointerdown', function (e) {
      if (drag || e.button !== 0) return;
      e.preventDefault();
      sheet.classList.add('by-pointer');
      sheet.focus({ preventScroll: true });
      var grip = e.target.closest('.fc-grip');
      var panel = e.target.closest('.fc-panel');
      var at = point(e);
      if (grip) {
        var id = panel.getAttribute('data-id');
        select(id);
        var recs = otherBoxes(memo, page, null);
        var plan = dragPlan(recs, memo.panels[id], grip.getAttribute('data-edge'), LIVE, memo.gutter);
        var moving = plan.line.start.concat(plan.line.end);
        drag = {
          type: 'edge', pointer: e.pointerId, from: at, plan: plan, before: snapshot(memo), moved: false,
          orig: moving.map(function (rec) { return { rec: rec, box: { x: rec.x, y: rec.y, w: rec.w, h: rec.h } }; })
        };
      } else if (panel) {
        select(panel.getAttribute('data-id'));
        return;
      } else {
        select(null);
        var el = h('div', { class: 'fc-rough' });
        drag = { type: 'draw', pointer: e.pointerId, from: at, el: el };
        place(el, between(at, at), k);
        sheet.appendChild(el);
      }
      sheet.setPointerCapture(e.pointerId);
    });

    sheet.addEventListener('pointermove', function (e) {
      if (!drag || e.pointerId !== drag.pointer) return;
      var at = point(e);
      if (drag.type === 'draw') {
        place(drag.el, between(drag.from, at), k);
        return;
      }
      var plan = drag.plan, ax = plan.ax;
      var d = at[plan.axis] - drag.from[plan.axis];
      d = Math.round(Math.max(plan.lo, Math.min(plan.hi, d)) * 2) / 2;
      d = Math.max(plan.lo, Math.min(plan.hi, d));
      if (!drag.moved && !d) return;
      drag.moved = true;
      drag.orig.forEach(function (o) {
        var box = { x: o.box.x, y: o.box.y, w: o.box.w, h: o.box.h };
        if (plan.line.end.indexOf(o.rec) >= 0) box[ax.size] = o.box[ax.size] + d;
        if (plan.line.start.indexOf(o.rec) >= 0) {
          box[ax.pos] = o.box[ax.pos] + d;
          box[ax.size] = o.box[ax.size] - d;
        }
        setBox(o.rec, box);
      });
      drawSheet();
      drawPane();
    });

    function finish(e, cancelled) {
      if (!drag || e.pointerId !== drag.pointer) return;
      var done = drag;
      drag = null;
      if (done.type === 'edge') {
        if (done.moved) remember(memo, done.before);
        if (cancelled && done.moved) undo(memo);
        refresh();
        return;
      }
      if (done.el.parentNode) done.el.parentNode.removeChild(done.el);
      var rough = between(done.from, point(e));
      // A press that barely moves is a click on empty paper, not a box.
      if (!cancelled && (rough.w > 3 || rough.h > 3)) addDrawn(rough);
    }
    sheet.addEventListener('pointerup', function (e) { finish(e, false); });
    sheet.addEventListener('pointercancel', function (e) { finish(e, true); });

    sheet.addEventListener('blur', function () { sheet.classList.remove('by-pointer'); });

    var view = h('div', { class: 'f-comic' },
      h('div', { class: 'toolbar' }, viewTabs(ctx, 'Arrange'), controls, undoButton,
        goButton(ctx, gutters ? 'Write the page' : 'Change the gutters')),
      h('div', { class: 'split' },
        h('div', { class: 'fc-stage' },
          h('div', { class: 'small muted' },
            'Page ' + pageNumber(memo, page) + ' of ' + memo.pages.length + ', ' + COMIC.format + '. ' +
            (gutters ? 'Drag an edge, or draw on empty paper.' : 'Draw on the empty paper.')),
          holder, loose),
        pane));
    view.addEventListener('keydown', function (e) {
      if ((e.key === 'Delete' || e.key === 'Backspace') && memo.selected &&
          !/^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName)) {
        e.preventDefault();
        removePanel(memo, memo.selected);
        refresh();
        sheet.focus({ preventScroll: true });
      }
    });
    root.appendChild(view);

    refresh();
    fit();
    if (window.ResizeObserver) {
      new ResizeObserver(function () { if (holder.isConnected && !drag) fit(); }).observe(holder);
    }
  }

  /* ---------- Write: step 3 ---------- */

  // A text field that wraps and is as tall as what is in it. Enter never breaks the line.
  function grow(area) {
    area.style.height = 'auto';
    area.style.height = area.scrollHeight + area.offsetHeight - area.clientHeight + 'px';
  }

  function otherSpeaker(lines, index) {
    var last = '';
    for (var i = index; i >= 0; i--) {
      if (lines[i].kind === 'Balloon' && lines[i].who) { last = lines[i].who; break; }
    }
    return COMIC.cast.filter(function (n) { return n !== last.trim().toUpperCase(); })[0];
  }

  function textKind(name) { return COMIC.text.filter(function (t) { return t.kind === name; })[0]; }

  function renderWrite(root, ctx) {
    var h = Shell.h;
    var memo = prepare(ctx);
    var page = workPage(memo);
    var script = h('div', { class: 'fc-script' });
    var sheet = h('div', { class: 'fc-sheet fc-small', 'aria-label': 'The same page, live' });
    var k = 1.45;
    var marked = null;
    var kinds = table(['Kind', 'Speaker', 'Enter gives'], COMIC.text.map(function (t) {
      return [t.kind, t.speaker ? 'yes' : 'no', t.speaker ? t.then + ', other speaker' : t.then];
    }), null);

    function drawSheet() { paint(sheet, memo, page, k, {}); }

    function mark(kind) {
      marked = kind;
      Array.prototype.forEach.call(kinds.querySelectorAll('tbody tr'), function (tr) {
        tr.classList.toggle('on', tr.getAttribute('data-kind') === marked);
      });
    }

    function redraw(focusId) {
      drawScript();
      drawSheet();
      var el = focusId && script.querySelector('#' + focusId);
      if (el) el.focus();
    }

    function addPanel() {
      remember(memo);
      var id = newPanel(memo, null);
      page.panels.push(id);
      redraw('fc-desc-' + id);
    }

    function addLine(id, index, kind, who) {
      memo.panels[id].lines.splice(index, 0, said(kind, '', who));
      redraw('fc-words-' + id + '-' + index);
    }

    function onWordsKey(e, id, i) {
      var lines = memo.panels[id].lines;
      var line = lines[i];
      if (e.key === 'Enter') {
        e.preventDefault();
        if (e.isComposing) return;
        if (!line.text.trim() && i === lines.length - 1) {
          lines.pop();
          addPanel();
          return;
        }
        var next = textKind(textKind(line.kind).then);
        addLine(id, i + 1, next.kind, next.speaker ? otherSpeaker(lines, i) : '');
      } else if (e.key === 'Backspace' && !line.text) {
        e.preventDefault();
        lines.splice(i, 1);
        redraw(i > 0 ? 'fc-words-' + id + '-' + (i - 1) : 'fc-desc-' + id);
      }
    }

    function lineRow(id, line, i, number) {
      var key = id + '-' + i;
      var who = h('input', {
        type: 'text', class: 'fc-who', id: 'fc-who-' + key, value: line.who, placeholder: 'Who',
        'aria-label': 'Speaker, panel ' + number,
        oninput: function () { line.who = who.value; }
      });
      who.hidden = !textKind(line.kind).speaker;
      var kind = h('select', {
        class: 'fc-kind', id: 'fc-kind-' + key, value: line.kind, 'aria-label': 'Kind of text, panel ' + number,
        onchange: function () {
          line.kind = kind.value;
          var speaks = textKind(line.kind).speaker;
          if (speaks && !line.who) {
            line.who = otherSpeaker(memo.panels[id].lines, i - 1);
            who.value = line.who;
          }
          who.hidden = !speaks;
          mark(line.kind);
          drawSheet();
        }
      }, COMIC.text.map(function (t) { return h('option', { value: t.kind }, t.kind); }));
      var words = h('textarea', {
        rows: '1', class: 'fc-text', id: 'fc-words-' + key, value: line.text, placeholder: 'Words',
        'aria-label': line.kind + ' words, panel ' + number,
        oninput: function () { line.text = words.value; grow(words); drawSheet(); },
        onkeydown: function (e) { onWordsKey(e, id, i); }
      });
      return h('div', { class: 'fc-line', onfocusin: function () { mark(line.kind); } }, kind, who, words);
    }

    function drawScript() {
      script.textContent = '';
      ordered(memo, page).forEach(function (id, n) {
        var rec = memo.panels[id];
        var desc = h('textarea', {
          rows: '1', class: 'fc-desc', id: 'fc-desc-' + id, value: rec.desc,
          placeholder: 'What the picture shows', 'aria-label': 'What panel ' + (n + 1) + ' shows',
          oninput: function () { rec.desc = desc.value; grow(desc); },
          onkeydown: function (e) {
            if (e.key !== 'Enter') return;
            e.preventDefault();
            if (rec.lines.length) redraw('fc-words-' + id + '-0');
            else addLine(id, 0, 'Caption', '');
          }
        });
        script.appendChild(h('section', { class: 'fc-block', 'data-id': id },
          h('div', { class: 'row' },
            h('h3', { class: 'mono' }, 'PANEL ' + (n + 1)),
            boxed(rec) ? null : h('span', { class: 'badge ask' }, 'No box yet'),
            boxed(rec) ? null : h('button', {
              type: 'button', class: 'btn small', id: 'fc-space-' + id,
              onclick: function () { if (giveSpace(memo, id)) redraw('fc-desc-' + id); }
            }, 'Give it the free space')),
          desc,
          rec.lines.map(function (line, i) { return lineRow(id, line, i, n + 1); }),
          h('button', {
            type: 'button', class: 'btn quiet small', id: 'fc-addline-' + id,
            onclick: function () { addLine(id, rec.lines.length, 'Balloon', otherSpeaker(rec.lines, rec.lines.length - 1)); }
          }, 'Add a line')));
      });
      script.appendChild(h('button', { type: 'button', class: 'btn', id: 'fc-addpanel', onclick: addPanel }, 'Add a panel'));
      Array.prototype.forEach.call(script.querySelectorAll('textarea'), grow);
    }

    root.appendChild(h('div', { class: 'f-comic' },
      h('div', { class: 'toolbar' }, viewTabs(ctx, 'Write'),
        h('span', { class: 'muted small' }, 'Enter: next line. Enter on an empty last line: new panel.'),
        goButton(ctx, 'See the whole issue')),
      h('div', { class: 'split' },
        script,
        h('aside', { class: 'pane' },
          sheet,
          h('p', { class: 'small fc-same' }, 'The box and the words are one record. Draw it or write it.'),
          h('div', { class: 'h2' }, 'What the medium says'),
          kinds))));
    drawScript();
    drawSheet();
  }

  /* ---------- Outline: step 4 ---------- */

  var ART = [['none', 'None yet'], ['sketch', 'Sketched here'], ['placed', 'Placed from a file']];

  function renderOutline(root, ctx) {
    var h = Shell.h;
    var memo = prepare(ctx);
    var page = workPage(memo);
    var thumbs = h('div', { class: 'fc-thumbs' });
    var rows = h('tbody', null);
    var summary = h('p', { class: 'fc-summary' });
    var heading = h('div', { class: 'h2' });

    function move(index, step) {
      var to = index + step;
      var moved = memo.pages.splice(index, 1)[0];
      memo.pages.splice(to, 0, moved);
      drawThumbs();
      drawHeading();
      var again = thumbs.querySelector('#fc-' + (step < 0 ? 'left-' : 'right-') + moved.id);
      if (again && !again.disabled) again.focus();
    }

    function drawThumbs() {
      thumbs.textContent = '';
      memo.pages.forEach(function (p, i) {
        var sheet = h('div', { class: 'fc-sheet fc-thumb' });
        paint(sheet, memo, p, 0.82, { thumb: true });
        thumbs.appendChild(h('figure', { class: p === page ? 'fc-page on' : 'fc-page', 'data-page': p.id },
          sheet,
          h('figcaption', { class: 'small' }, 'Page ' + (i + 1) + (p === page ? ', the one you drew' : '')),
          h('div', { class: 'row' },
            h('button', {
              type: 'button', class: 'btn small', id: 'fc-left-' + p.id, disabled: i === 0,
              'aria-label': 'Move page ' + (i + 1) + ' left', onclick: function () { move(i, -1); }
            }, 'Left'),
            h('button', {
              type: 'button', class: 'btn small', id: 'fc-right-' + p.id, disabled: i === memo.pages.length - 1,
              'aria-label': 'Move page ' + (i + 1) + ' right', onclick: function () { move(i, 1); }
            }, 'Right'))));
      });
    }

    function drawHeading() { heading.textContent = 'Panels on page ' + pageNumber(memo, page); }

    function drawSummary() {
      var count = { none: 0, sketch: 0, placed: 0 };
      page.panels.forEach(function (id) { count[memo.panels[id].art]++; });
      function panels(n) { return n + (n === 1 ? ' panel' : ' panels'); }
      summary.textContent = 'Drafting here: ' + panels(count.sketch) + ' sketched in the program. ' +
        'Finishing here: ' + panels(count.placed) + ' placed from files. ' +
        panels(count.none) + (count.none === 1 ? ' has' : ' have') + ' no picture.';
    }

    function drawRows() {
      rows.textContent = '';
      ordered(memo, page).forEach(function (id, n) {
        var rec = memo.panels[id];
        var words = rec.lines.reduce(function (sum, l) {
          return sum + l.text.split(/\s+/).filter(Boolean).length;
        }, 0);
        var file = h('div', { class: 'small mono muted' }, rec.art === 'placed' ? rec.file : '');
        var art = h('select', {
          id: 'fc-art-' + id, value: rec.art, 'aria-label': 'Picture for panel ' + (n + 1),
          onchange: function () {
            rec.art = art.value;
            if (rec.art === 'placed' && !rec.file) rec.file = freshFile(n + 1);
            file.textContent = rec.art === 'placed' ? rec.file : '';
            drawThumbs();
            drawSummary();
          }
        }, ART.map(function (a) { return h('option', { value: a[0] }, a[1]); }));
        rows.appendChild(h('tr', null,
          h('td', { class: 'mono' }, n + 1),
          h('td', null, rec.desc || h('span', { class: 'muted' }, 'Not written'),
            boxed(rec) ? null : h('span', { class: 'badge ask' }, 'No box yet')),
          h('td', { class: 'mono' }, words),
          h('td', null, art, file)));
      });
    }

    function freshFile(n) {
      var used = Object.keys(memo.panels).map(function (id) { return memo.panels[id].file; });
      var name = fileName(1, n);
      while (used.indexOf(name) >= 0) name = fileName(1, ++n);
      return name;
    }

    root.appendChild(h('div', { class: 'f-comic' },
      h('div', { class: 'toolbar' }, viewTabs(ctx, 'Outline'),
        h('span', { class: 'muted small' }, 'Low Water, No. 1. ' + memo.pages.length + ' pages.')),
      h('div', { class: 'fc-outline' },
        thumbs,
        summary,
        h('p', { class: 'muted small' }, 'Either way it is the same record. The program can be where the page is drafted, where it is finished, or both.'),
        heading,
        h('table', { class: 'fc-table fc-panels' },
          h('thead', null, h('tr', null, ['No.', 'The picture shows', 'Words', 'Picture'].map(function (t) { return h('th', null, t); }))),
          rows))));
    drawThumbs();
    drawHeading();
    drawRows();
    drawSummary();
  }

  Shell.register({
    id: 'comic',
    title: 'Lay out a comic page',
    blurb: 'Draw boxes and let them settle',
    window: 'Low Water, No. 1',
    steps: [
      {
        title: 'Arrange',
        doing: 'Draw a rough box on the empty part of the page, then try one that is crooked, overlapping or tiny.',
        why: 'Drawing a box is the one move; the program makes the edges, gutters and reading order right.',
        render: function (root, ctx) { arrange(root, ctx, false); }
      },
      {
        title: 'Arrange: gutters',
        doing: 'Slide the gutter, drag the edge of a panel, try the three layouts, then press Undo.',
        why: 'The gaps belong to the page, so neighbouring panels move together.',
        render: function (root, ctx) { arrange(root, ctx, true); }
      },
      {
        title: 'Write',
        doing: 'Type into a panel, press Enter for the next line, and watch the words land on the page.',
        why: 'The script and the page are two views of the same panels.',
        render: renderWrite
      },
      {
        title: 'Outline',
        doing: 'Move the pages about and change where each picture comes from.',
        why: 'The program keeps count of what is drafted, what is finished and what is missing.',
        render: renderOutline
      }
    ]
  });
})();
