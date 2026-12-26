/* The Home screen: a tab for what is open and one tab for each medium in window.HOME.
   Every medium tab is drawn from its entry alone. */
(function () {
  'use strict';

  var h = Shell.h;
  var OPEN = 'open';
  var STORE = 'f-home-tab';
  var VIEWS = ['Write', 'Arrange', 'Outline'];
  var RESUME = { tide: 'switch' };   // open projects that have a walkthrough of their own

  var chosenTab = remembered();
  var picked = {};                   // tab id -> the name of the format selected there
  var bar = null;
  var panel = null;

  function remembered() {
    try { return window.sessionStorage.getItem(STORE) || OPEN; } catch (e) { return OPEN; }
  }

  function remember(id) {
    chosenTab = id;
    try { window.sessionStorage.setItem(STORE, id); } catch (e) { /* kept in script only */ }
  }

  function data() { return window.HOME; }

  function tabById(id) {
    return data().tabs.filter(function (t) { return t.id === id; })[0] || null;
  }

  function entries() {
    return [{ id: OPEN, label: 'Open projects' }].concat(data().tabs);
  }

  function capital(text) { return text.charAt(0).toUpperCase() + text.slice(1); }

  function article(word) { return (/^[aeiou]/i.test(word) ? 'an ' : 'a ') + word; }

  function button(cls, text, onclick) {
    return h('button', { type: 'button', class: cls, onclick: onclick }, text);
  }

  function heading(text, count) {
    return h('div', { class: 'f-home-head' },
      h('h2', { class: 'h2' }, text),
      count === undefined ? null : h('span', { class: 'small muted' }, count));
  }

  /* ---------- project cards ---------- */

  function resume(project, tab) {
    if (RESUME[project.id]) return Shell.open(RESUME[project.id]);
    Shell.toast(project.title + ' would open in its ' + tab.work.opensOn + ' view');
  }

  // withChip: name the medium's tab on the card and go there on a click.
  function card(project, withChip) {
    var tab = tabById(project.tab);
    var edited = project.edited === 'Today' ? 'today' : project.edited;
    // On a medium's tab the card is one short row, so the panels below stay in view.
    if (!withChip) {
      return h('article', { class: 'card f-home-book f-home-row', 'aria-label': project.title },
        h('div', { class: 'f-home-cover' }, Shell.pageThumb(project.page, { height: 58, lines: true })),
        h('div', { class: 'f-home-rowtext' },
          h('h3', { class: 'f-home-title' }, project.title),
          h('div', { class: 'small muted' },
            project.format + ' · ', h('span', { class: 'mono' }, project.pages + ' pages'), ' · Edited ' + edited)),
        button('btn small', 'Resume', function () { resume(project, tab); }));
    }
    return h('article', { class: 'card f-home-book', 'aria-label': project.title },
      h('div', { class: 'f-home-cover' }, Shell.pageThumb(project.page, { height: 150, lines: true })),
      h('h3', { class: 'f-home-title' }, project.title),
      h('div', { class: 'small' }, project.format + ' · ' + capital(tab.one)),
      h('div', { class: 'small muted' },
        h('span', { class: 'mono' }, project.pages + ' pages'), ' · Edited ' + edited),
      h('div', { class: 'f-home-acts' },
        withChip ? h('button', {
          type: 'button', class: 'chip', title: 'Go to the ' + tab.label + ' tab',
          onclick: function () { select(tab.id, true); }
        }, tab.label) : null,
        button('btn small', 'Resume', function () { resume(project, tab); })));
  }

  function shelf(projects, withChip) {
    return h('div', { class: 'f-home-shelf' }, projects.map(function (p) { return card(p, withChip); }));
  }

  /* ---------- the first tab ---------- */

  function openView() {
    var projects = data().projects;
    return [
      h('section', null,
        heading('Open projects', projects.length + ' on this computer'),
        shelf(projects, true)),
      h('section', { class: 'f-home-new' },
        heading('Start something new'),
        h('input', {
          type: 'text', class: 'f-home-say', id: 'f-home-say',
          placeholder: 'Say what you are making', 'aria-label': 'Say what you are making',
          onkeydown: function (e) {
            if (e.key === 'Enter') { e.preventDefault(); Shell.toast('Not built yet'); }
          }
        }),
        h('div', { class: 'row' },
          button('btn', 'Make your own from scratch', function () { Shell.open('make'); }),
          button('btn', 'Make your own from the general medium', function () { Shell.open('make'); }),
          button('btn quiet', 'Get more formats', function () { Shell.open('get'); })))
    ];
  }

  /* ---------- a medium tab ---------- */

  function formats(tab) {
    var line = h('div', { class: 'f-home-startline', 'aria-live': 'polite' });
    var tiles = tab.formats.map(function (format) {
      // The sheet keeps its proportion and fits a box 120 wide by 96 high.
      var height = Math.min(96, Math.round(120 * format.page.h / format.page.w));
      return h('button', {
        type: 'button', class: 'tile f-home-format',
        onclick: function () { picked[tab.id] = format.name; mark(); }
      },
        h('span', { class: 'f-home-sheet' }, Shell.pageThumb(format.page, { height: height })),
        h('span', { class: 'tile-name' }, format.name),
        h('span', { class: 'tile-meta mono' }, format.size));
    });

    function mark() {
      var name = picked[tab.id];
      tiles.forEach(function (tile, i) {
        var on = tab.formats[i].name === name;
        tile.classList.toggle('sel', on);
        tile.setAttribute('aria-pressed', String(on));
      });
      line.textContent = '';
      if (!name) return;
      line.appendChild(h('span', null, name + ': start a new ' + tab.one + ' in this format'));
      line.appendChild(button('btn small primary', 'Start', function () {
        Shell.toast('A new ' + tab.one + ' in ' + name + ' would open in its ' + tab.work.opensOn + ' view');
      }));
    }
    mark();

    return h('section', null,
      heading('Formats', tab.formats.length),
      h('div', { class: 'f-home-formats' }, tiles),
      line,
      tab.later ? h('p', { class: 'small muted f-home-later' }, tab.later) : null);
  }

  function openHere(tab) {
    var projects = data().projects.filter(function (p) { return p.tab === tab.id; });
    return h('section', null,
      heading('Open projects', projects.length || undefined),
      projects.length
        ? shelf(projects, false)
        : h('p', { class: 'muted f-home-none' }, 'No open ' + tab.label.toLowerCase() + ' yet.'));
  }

  function makeOwn(tab) {
    var ways = [
      ['From ' + article(tab.one) + ' format you have', 'You start with a copy of a format in this medium.'],
      ['From the general medium', 'You start with what every medium shares and nothing more.'],
      ['From scratch', 'You start with nothing. You name the parts, the kinds of text and the frames yourself.']
    ];
    return h('section', { class: 'card f-home-panel' },
      h('h2', { class: 'h2' }, 'Make your own'),
      ways.map(function (way) {
        return h('button', { type: 'button', class: 'f-home-way', onclick: function () { Shell.open('make'); } },
          h('span', { class: 'f-home-way-name' }, way[0]),
          h('span', { class: 'small muted' }, way[1]));
      }));
  }

  function tags(items) {
    return h('ul', { class: 'f-home-tags' }, items.map(function (t) { return h('li', null, t); }));
  }

  function fact(title, body) {
    return h('div', { class: 'f-home-fact' }, h('h3', null, title), body);
  }

  function howWorked(tab) {
    var work = tab.work;
    return h('section', { class: 'card f-home-panel' },
      h('h2', { class: 'h2' }, 'How ' + article(tab.one) + ' is worked'),
      h('p', { class: 'f-home-move' }, work.move),
      h('p', null, work.moveSays),
      fact('Opens on', h('ul', { class: 'f-home-views' }, VIEWS.map(function (view) {
        var on = view === work.opensOn;
        return h('li', { class: on ? 'on' : null, 'aria-current': on ? 'true' : null }, view);
      }))),
      fact('Tools it brings', tags(work.tools)),
      fact('Kinds of text', tags(work.text)),
      fact('Frames', h('p', null, work.frames)),
      fact('What people usually choose', h('ul', { class: 'f-home-choices' }, work.choices.map(function (c) {
        return h('li', null, h('span', null, c),
          h('span', { class: 'f-home-choose', 'aria-hidden': 'true' }, 'Choose'));
      }))),
      tab.go ? button('btn primary f-home-go', tab.go.label, function () { Shell.open(tab.go.flow); }) : null);
  }

  function mediumView(tab) {
    return [formats(tab), openHere(tab), h('div', { class: 'f-home-panels' }, makeOwn(tab), howWorked(tab))];
  }

  /* ---------- the tab row ---------- */

  function tabs() { return Array.prototype.slice.call(bar.children); }

  // Scrolls the row only, never the page.
  function reveal(el) {
    var row = bar.getBoundingClientRect();
    var box = el.getBoundingClientRect();
    if (box.left < row.left) bar.scrollLeft -= row.left - box.left + 8;
    else if (box.right > row.right) bar.scrollLeft += box.right - row.right + 8;
  }

  function select(id, focus) {
    if (id !== OPEN && !tabById(id)) id = OPEN;
    remember(id);
    var active = null;
    tabs().forEach(function (el) {
      var on = el.getAttribute('data-tab') === id;
      el.classList.toggle('on', on);
      el.setAttribute('aria-selected', String(on));
      el.tabIndex = on ? 0 : -1;
      if (on) active = el;
    });
    panel.textContent = '';
    panel.scrollTop = 0;
    panel.setAttribute('aria-labelledby', active.id);
    (id === OPEN ? openView() : mediumView(tabById(id))).forEach(function (el) { panel.appendChild(el); });
    if (focus) active.focus({ preventScroll: true });
    reveal(active);
  }

  function onTabKey(e) {
    var all = tabs();
    var at = all.indexOf(e.target);
    var to = e.key === 'ArrowRight' ? (at + 1) % all.length
      : e.key === 'ArrowLeft' ? (at - 1 + all.length) % all.length
      : e.key === 'Home' ? 0
      : e.key === 'End' ? all.length - 1
      : -1;
    if (at < 0 || to < 0 || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    select(all[to].getAttribute('data-tab'), true);
  }

  function render(root) {
    bar = h('div', { class: 'tabs f-home-tabs', role: 'tablist', 'aria-label': 'Open projects and mediums', onkeydown: onTabKey },
      entries().map(function (entry) {
        return h('button', {
          type: 'button', class: 'tab', role: 'tab', id: 'f-home-tab-' + entry.id,
          'data-tab': entry.id, 'aria-controls': 'f-home-panel',
          onclick: function () { select(entry.id, true); }
        }, entry.label);
      }));
    panel = h('div', { class: 'f-home-body', role: 'tabpanel', id: 'f-home-panel' });
    root.appendChild(h('div', { class: 'f-home' }, bar, panel));
    select(chosenTab, false);
    // The row's width changes once the web fonts arrive.
    if (document.fonts) document.fonts.ready.then(function () {
      var active = bar.querySelector('[aria-selected="true"]');
      if (active && active.isConnected) reveal(active);
    });
  }

  Shell.setHome({
    title: 'Home',
    render: render,
    focus: function () {
      var active = bar && bar.querySelector('[aria-selected="true"]');
      if (active) active.focus({ preventScroll: true });
    }
  });
})();
