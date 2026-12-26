// The shell: layout, routing, Home mode and the helpers the walkthroughs share.
(function () {
  'use strict';

  var flows = [];
  var memos = {};
  var current = null;   // the flow on screen
  var stepIndex = 0;
  var toastTimer = null;
  var booted = false;
  var homeView = null;  // { title, render(root), focus() }, given by js/home.js
  var atHome = false;

  var BOOLEANS = { checked: true, disabled: true, selected: true };

  function byId(id) { return document.getElementById(id); }

  function append(el, child) {
    if (child === null || child === undefined || child === false || child === true) return;
    if (Array.isArray(child)) {
      child.forEach(function (c) { append(el, c); });
      return;
    }
    el.appendChild(child instanceof Node ? child : document.createTextNode(String(child)));
  }

  function h(tag, attrs) {
    var el = document.createElement(tag);
    var late = [];   // set after the children exist, so that select values stick
    Object.keys(attrs || {}).forEach(function (key) {
      var val = attrs[key];
      if (key.slice(0, 2) === 'on') {
        if (typeof val === 'function') el.addEventListener(key.slice(2).toLowerCase(), val);
      } else if (key === 'value' || BOOLEANS[key]) {
        late.push(key);
      } else if (val === null || val === undefined || val === false) {
        return;
      } else {
        el.setAttribute(key, val === true ? '' : val);
      }
    });
    for (var i = 2; i < arguments.length; i++) append(el, arguments[i]);
    late.forEach(function (key) {
      var val = attrs[key];
      if (key === 'value') {
        if (val === null || val === undefined) return;
        if ('value' in el) el.value = val;
        else el.setAttribute('value', val);
      } else if (val) {
        el[key] = true;
        el.setAttribute(key, '');
      }
    });
    return el;
  }

  /* ---------- drawn pages ---------- */

  function svg(tag, attrs) {
    var el = document.createElementNS('http://www.w3.org/2000/svg', tag);
    Object.keys(attrs).forEach(function (k) { el.setAttribute(k, attrs[k]); });
    return el;
  }

  function num(v, fallback) {
    var n = Number(v);
    return isFinite(n) && n >= 0 ? n : fallback;
  }

  function drawPage(root, page, x, w, h_, leftHand, opts, height) {
    var m = page.margins || {};
    var inside = num(m.inside, 0);
    var outside = num(m.outside, 0);
    var left = leftHand ? outside : inside;
    var right = leftHand ? inside : outside;
    var top = num(m.top, 0);
    var boxW = w - left - right;
    var boxH = h_ - top - num(m.bottom, 0);

    root.appendChild(svg('rect', { 'class': 'thumb-paper', x: x, y: 0, width: w, height: h_, 'vector-effect': 'non-scaling-stroke' }));
    if (boxW <= 0 || boxH <= 0) return;

    var cols = Math.min(12, Math.max(1, Math.round(num(page.cols, 1)) || 1));
    var gutter = cols > 1 ? Math.min(w * 0.028, boxW / (cols * 3)) : 0;
    var colW = (boxW - gutter * (cols - 1)) / cols;
    var pxPerMm = height / h_;
    var pitch = Math.max(3.2, height * 0.028) / pxPerMm;

    for (var c = 0; c < cols; c++) {
      var cx = x + left + c * (colW + gutter);
      if (opts.lines) {
        var count = Math.floor(boxH / pitch);
        for (var i = 0; i < count; i++) {
          var paragraphEnd = (i + c * 3 + (leftHand ? 2 : 0)) % 7 === 6;
          root.appendChild(svg('rect', {
            'class': 'thumb-line', x: cx, y: top + i * pitch + pitch * 0.3,
            width: paragraphEnd ? colW * 0.55 : colW, height: pitch * 0.4
          }));
        }
      }
      root.appendChild(svg('rect', { 'class': 'thumb-guide', x: cx, y: top, width: colW, height: boxH, 'vector-effect': 'non-scaling-stroke' }));
    }
  }

  function pageThumb(page, opts) {
    opts = opts || {};
    page = page || {};
    var w = num(page.w, 0) || 210;
    var h_ = num(page.h, 0) || 297;
    var height = num(opts.height, 0) || 120;
    var total = opts.spread ? w * 2 : w;
    var pxW = height * total / h_;
    // Half a pixel of room all round so the sheet's edge is not clipped.
    var pad = 0.75 * h_ / height;
    var root = svg('svg', {
      viewBox: [-pad, -pad, total + pad * 2, h_ + pad * 2].join(' '),
      width: Math.round((pxW + 1.5) * 100) / 100,
      height: height + 1.5,
      role: 'img',
      'aria-label': (opts.spread ? 'Two facing pages, ' : 'Page, ') + w + ' by ' + h_ + ' mm'
    });
    if (opts.spread) {
      drawPage(root, page, 0, w, h_, true, opts, height);
      drawPage(root, page, w, w, h_, false, opts, height);
    } else {
      drawPage(root, page, 0, w, h_, false, opts, height);
    }
    return h('div', { 'class': 'thumb' }, root,
      opts.label ? h('div', { 'class': 'thumb-label' }, opts.label) : null);
  }

  /* ---------- tiles and inspector ---------- */

  function mediumOf(format, opts) {
    if (opts.medium) return opts.medium;
    if (format.medium && typeof format.medium === 'object') return format.medium;
    return (window.DATA && window.DATA.medium(format.medium)) || { name: 'Unknown medium', parts: [], rules: [] };
  }

  function sizeLabel(page) {
    return page.label || (page.w + ' × ' + page.h + ' mm');
  }

  function formatCard(format, opts) {
    opts = opts || {};
    var mediumName = opts.mediumName || mediumOf(format, opts).name;
    var clickable = typeof opts.onclick === 'function';
    var isNew = String(opts.badge || '').toLowerCase() === 'new';
    return h(clickable ? 'button' : 'div', {
      'class': 'tile' + (opts.selected ? ' sel' : ''),
      type: clickable ? 'button' : null,
      'aria-pressed': clickable ? String(!!opts.selected) : null,
      onclick: opts.onclick
    },
      pageThumb(format.page, { height: opts.height || 100 }),
      h('span', { 'class': 'tile-name' }, format.name),
      h('span', { 'class': 'tile-meta' }, mediumName + ' · ' + sizeLabel(format.page || {})),
      opts.badge ? h('span', { 'class': 'badge' + (isNew ? ' new' : '') }, opts.badge) : null);
  }

  function kv(pairs) {
    return h('dl', { 'class': 'kv' }, pairs.map(function (p) {
      var val = p[1];
      if (val === null || val === undefined || val === '') return null;
      return [h('dt', null, p[0]), h('dd', p[2] ? { 'class': p[2] } : null, val)];
    }));
  }

  function list(items) {
    return items.length ? h('ul', null, items.map(function (t) { return h('li', null, t); })) : 'None';
  }

  function inspector(format, opts) {
    opts = opts || {};
    var medium = mediumOf(format, opts);
    var page = format.page || {};
    var type = format.type || {};
    var m = page.margins || {};
    var output = format.output || [];
    var styles = Array.isArray(type.styles) ? type.styles.length : type.styles;

    var parts = (medium.parts || []).map(function (p) {
      var holds = Array.isArray(p.holds) ? p.holds.join(', ') : (p.holds || '');
      return p.kind + (p.repeats ? ' (repeats)' : '') + (holds ? ': ' + holds : '');
    });
    var rules = (medium.rules || []).filter(function (r) { return r.on; }).map(function (r) { return r.text; });
    var margins = 'top ' + m.top + ', bottom ' + m.bottom + ', ' +
      (page.facing ? 'inside ' + m.inside + ', outside ' + m.outside : 'left ' + m.inside + ', right ' + m.outside) + ' mm';
    var size = page.label && page.label.indexOf('mm') < 0
      ? page.label + ' (' + page.w + ' × ' + page.h + ' mm)'
      : sizeLabel(page);

    function section(title, body) { return h('section', null, h('h3', null, title), body); }

    return h('div', { 'class': 'inspector' },
      section('Medium', kv([
        ['Name', medium.name],
        ['Made of', medium.madeOf],
        ['Parts', opts.compact ? null : list(parts)],
        ['Rules', opts.compact ? null : list(rules)]
      ])),
      section('Page', kv([
        ['Size', size, 'mono'],
        ['Margins', margins, 'mono'],
        ['Columns', page.cols, 'mono'],
        ['Facing pages', page.facing ? 'Yes' : 'No']
      ])),
      section('Type', kv([
        ['Styles', styles, 'mono'],
        ['Body', type.body, 'mono'],
        ['Line breaking', type.preset],
        ['Scheme', type.scheme],
        ['Search', type.search],
        ['Last line', type.lastLine]
      ])),
      section('Output', output.length ? list(output) : h('div', { 'class': 'muted small' }, 'Nothing chosen')));
  }

  function toast(text) {
    var el = byId('toast');
    if (!el) return;
    el.textContent = text;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () {
      el.classList.remove('show');
      el.textContent = '';
    }, 3000);
  }

  /* ---------- routing and drawing ---------- */

  function findFlow(id) {
    return flows.filter(function (f) { return f.id === id; })[0] || null;
  }

  function hashId() { return window.location.hash.replace(/^#/, ''); }

  function isHomeHash() { return !!homeView && (hashId() === '' || hashId() === 'home'); }

  function show(flow, index) {
    atHome = false;
    current = flow;
    stepIndex = Math.max(0, Math.min(flow.steps.length - 1, index || 0));
    if (hashId() !== flow.id) window.location.hash = flow.id;
    draw(false);
  }

  function open(flowId) {
    var flow = findFlow(flowId);
    if (flow) show(flow, 0);
  }

  function enterHome() {
    atHome = true;
    current = null;
    stepIndex = 0;
    draw(false);
    homeView.focus();
  }

  function home() {
    if (!homeView) return;
    if (hashId() !== 'home') window.location.hash = 'home';
    enterHome();
  }

  function neighbour() {
    return flows[(flows.indexOf(current) + 1) % flows.length];
  }

  function atVeryEnd() {
    return flows.indexOf(current) === flows.length - 1;
  }

  function next() {
    if (!current) return;
    if (stepIndex < current.steps.length - 1) return show(current, stepIndex + 1);
    if (atVeryEnd()) memos = {};   // start over with nothing remembered
    show(neighbour(), 0);
  }

  function back() {
    if (current && stepIndex > 0) show(current, stepIndex - 1);
  }

  // A ctx belongs to one flow; a late timer from a flow no longer shown does nothing.
  function contextFor(flow) {
    if (!memos[flow.id]) memos[flow.id] = {};
    function live(fn) { return function (arg) { if (current === flow) fn(arg); }; }
    return {
      next: live(next),
      back: live(back),
      goto: live(function (i) { show(flow, i); }),
      rerender: live(function () { draw(true); }),
      memo: memos[flow.id],
      data: window.DATA
    };
  }

  var FOCUSABLE = 'button, input, select, textarea, a[href], [tabindex]';
  var SCROLLERS = '.split > *, .split3 > *, .pane, .sheet';

  function all(root, selector) { return Array.prototype.slice.call(root.querySelectorAll(selector)); }

  function draw(again) {
    var old = byId('win-body');
    var scrollTop = 0;
    var scrolls = [];
    var focusAt = -1;
    if (again) {
      scrollTop = old.scrollTop;
      scrolls = all(old, SCROLLERS).map(function (e) { return e.scrollTop; });
      focusAt = all(old, FOCUSABLE).indexOf(document.activeElement);
    }
    // A message belongs to the step that raised it.
    if (!again) byId('toast').classList.remove('show');
    // A fresh element each time, so nothing left over from an earlier step can write into it.
    var root = h('div', { 'class': 'win-body', id: 'win-body' });
    old.parentNode.replaceChild(root, old);

    drawChrome();
    if (!current && !atHome) {
      root.appendChild(h('p', { 'class': 'shell-empty' }, 'No walkthroughs have loaded.'));
      return;
    }
    try {
      if (atHome) homeView.render(root);
      else current.steps[stepIndex].render(root, contextFor(current));
    } catch (err) {
      root.appendChild(h('div', { 'class': 'shell-error', role: 'alert' },
        'This step could not be drawn.\n' + (err && err.message ? err.message : String(err))));
      if (window.console) console.error(err);
    }
    if (again) {
      root.scrollTop = scrollTop;
      all(root, SCROLLERS).forEach(function (e, i) { if (scrolls[i]) e.scrollTop = scrolls[i]; });
      var target = focusAt >= 0 ? all(root, FOCUSABLE)[focusAt] : null;
      if (target) target.focus({ preventScroll: true });
    }
    if (root.querySelector('.sheet-back')) root.scrollTop = 0;
  }

  function drawChrome() {
    // Home has no rail, narration strip or foot: the stylesheet hides them.
    document.body.classList.toggle('home', atHome);
    if (atHome) {
      byId('win-title').textContent = homeView.title;
      return;
    }
    var railList = byId('rail-flows');
    var hadFocus = railList.contains(document.activeElement);
    railList.textContent = '';
    flows.forEach(function (flow) {
      var open = flow === current;
      append(railList, h('li', { 'class': 'rail-flow' },
        h('div', { style: 'width:100%' },
          h('button', {
            type: 'button', 'aria-current': open ? 'true' : null,
            onclick: function () { show(flow, 0); }
          },
            h('span', { 'class': 'rail-title' }, flow.title),
            h('span', { 'class': 'rail-blurb' }, flow.blurb)),
          open ? h('ol', { 'class': 'rail-steps' }, flow.steps.map(function (step, i) {
            return h('li', null, h('button', {
              type: 'button', 'aria-current': i === stepIndex ? 'step' : null,
              onclick: function () { show(flow, i); }
            }, h('span', null, step.title)));
          })) : null)));
    });
    if (hadFocus) {
      var marked = railList.querySelector('[aria-current="step"]');
      if (marked) marked.focus({ preventScroll: true });
    }

    var step = current ? current.steps[stepIndex] : null;
    byId('strip-count').textContent = step ? 'Step ' + (stepIndex + 1) + ' of ' + current.steps.length : '';
    byId('strip-doing').textContent = step ? step.doing : 'Nothing to walk through yet';
    byId('strip-why').textContent = step ? step.why : '';
    byId('win-title').textContent = current ? current.window : '';

    var last = !!current && stepIndex === current.steps.length - 1;
    byId('foot-back').disabled = !current || stepIndex === 0;
    byId('foot-next').disabled = !current;
    byId('foot-next').textContent = !last ? 'Next' : (atVeryEnd() ? 'Start over' : 'Next walkthrough');
  }

  function onHashChange() {
    if (isHomeHash()) {
      if (!atHome) enterHome();
      return;
    }
    var flow = findFlow(hashId()) || flows[0];
    if (flow && flow !== current) {
      atHome = false;
      current = flow;
      stepIndex = 0;
      draw(false);
    }
  }

  function onKey(e) {
    if (atHome || e.defaultPrevented || e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
    if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
    var el = document.activeElement;
    if (el && (/^(INPUT|SELECT|TEXTAREA)$/.test(el.tagName) || el.isContentEditable)) return;
    e.preventDefault();
    if (e.key === 'ArrowLeft') back();
    else next();
  }

  function register(flow) {
    if (!flow || !flow.id || !flow.steps || !flow.steps.length || findFlow(flow.id)) return;
    flows.push(flow);
    if (booted) draw(true);
  }

  function setHome(view) { homeView = view; }

  function boot() {
    if (booted) return;
    booted = true;
    byId('foot-back').addEventListener('click', back);
    byId('foot-next').addEventListener('click', next);
    window.addEventListener('hashchange', onHashChange);
    document.addEventListener('keydown', onKey);
    byId('rail-home').addEventListener('click', home);
    atHome = isHomeHash();
    current = atHome ? null : findFlow(hashId()) || flows[0] || null;
    stepIndex = 0;
    draw(false);
  }

  window.Shell = {
    register: register,
    boot: boot,
    setHome: setHome,
    open: open,
    home: home,
    h: h,
    pageThumb: pageThumb,
    formatCard: formatCard,
    inspector: inspector,
    toast: toast
  };
})();
