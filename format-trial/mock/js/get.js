// Walkthrough "Get a format". Example data only.
(function () {
  'use strict';

  var timer = null;
  function stopTimer() {
    if (timer !== null) { clearTimeout(timer); timer = null; }
  }
  window.addEventListener('hashchange', stopTimer);

  function h() { return window.Shell.h.apply(window.Shell, arguments); }

  // A format that arrives from a file in the last step. It is never added to DATA.
  var fieldGuide = {
    id: 'field-guide', name: 'Field guide', medium: 'field-guide',
    page: { w: 120, h: 190, label: '120 × 190 mm', margins: { top: 13, bottom: 15, inside: 14, outside: 10 }, cols: 2, facing: true },
    type: { styles: 12, body: 'Body 9 / 11.5', preset: 'Body', scheme: 'Exact', search: 'Whole paragraph' },
    output: ['Print PDF (PDF/X-4), 3 mm bleed']
  };
  var fieldGuideMedium = {
    id: 'field-guide', name: 'Field guide',
    madeOf: 'Cover, species entries, glossary',
    parts: [
      { kind: 'Cover', holds: ['Front cover'] },
      { kind: 'Species entry', holds: ['Entry opener', 'Entry pages'], repeats: true },
      { kind: 'Glossary', holds: ['Glossary pages'] }
    ],
    rules: [
      { id: 'recto', text: 'A species entry starts on a right-hand page', on: false },
      { id: 'oneStory', text: 'One story runs through each entry', on: true }
    ],
    asks: []
  };

  function mediumOf(data, format) {
    return format.id === fieldGuide.id ? fieldGuideMedium : data.medium(format.medium);
  }

  // A grid of format tiles beside an inspector; choosing a tile updates both in place.
  function picker(ctx) {
    var tiles = {};
    var side = h('div', { class: 'pane' });
    var onShow = null;
    function show(format) {
      Object.keys(tiles).forEach(function (id) {
        tiles[id].classList.toggle('sel', id === format.id);
        tiles[id].setAttribute('aria-pressed', id === format.id ? 'true' : 'false');
      });
      side.textContent = '';
      if (onShow) onShow(format, side);
      else side.appendChild(Shell.inspector(format, { medium: mediumOf(ctx.data, format) }));
    }
    function card(format, opts) {
      var medium = mediumOf(ctx.data, format);
      var el = Shell.formatCard(format, {
        mediumName: medium.name,
        badge: opts && opts.badge,
        onclick: function () { show(format); }
      });
      if (el.tagName !== 'BUTTON') {
        el.setAttribute('tabindex', '0');
        el.setAttribute('role', 'button');
        el.addEventListener('keydown', function (e) {
          if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); el.click(); }
        });
      }
      tiles[format.id] = el;
      return el;
    }
    return {
      side: side,
      card: card,
      show: show,
      setSide: function (fn) { onShow = fn; }
    };
  }

  function toolbar(tab, goOn, ctx) {
    function tabButton(label, index) {
      return h('button', {
        type: 'button',
        class: 'tab' + (tab === index ? ' on' : '') + (goOn === 'available' && index === 1 ? ' go' : ''),
        onclick: function () {
          if (goOn === 'available' && index === 1) ctx.next();
          else if (tab !== index) ctx.goto(index === 1 ? 1 : (ctx.memo.installed ? 3 : 0));
        }
      }, label);
    }
    return h('div', { class: 'toolbar spread' },
      h('div', { class: 'tabs' }, tabButton('On this computer', 0), tabButton('Available', 1)),
      h('button', {
        type: 'button',
        class: 'btn small' + (goOn === 'import' ? ' go' : ''),
        onclick: function () {
          if (goOn === 'import') ctx.next();
          else Shell.toast('Import is shown in the last step');
        }
      }, 'Import from a file'));
  }

  // "On this computer": installed formats under their medium names.
  function library(ctx, goOn, withImported) {
    var data = ctx.data;
    var pick = picker(ctx);
    var formats = data.formats.filter(function (f) {
      return f.installed || (f.id === 'journal-a4' && ctx.memo.installed);
    });
    if (withImported) formats = formats.concat([fieldGuide]);

    var order = [];
    var groups = {};
    formats.forEach(function (f) {
      if (!groups[f.medium]) { groups[f.medium] = []; order.push(f.medium); }
      groups[f.medium].push(f);
    });

    var main = h('div', { class: 'f-get-main stack' }, order.map(function (mediumId) {
      var list = groups[mediumId];
      return h('section', { class: 'f-get-group' },
        h('div', { class: 'row f-get-grouphead' },
          h('h2', { class: 'h2' }, mediumOf(data, list[0]).name),
          h('span', { class: 'muted small' }, list.length === 1 ? '1 format' : list.length + ' formats')),
        h('div', { class: 'grid' }, list.map(function (f) {
          var isNew = (f.id === 'journal-a4') || f.id === fieldGuide.id;
          return pick.card(f, { badge: isNew ? 'New' : null });
        })));
    }));

    var wanted = withImported ? fieldGuide.id : (ctx.memo.installed ? 'journal-a4' : 'trade-6x9');
    var first = formats.filter(function (f) { return f.id === wanted; })[0] || formats[0];
    pick.show(first);

    return [toolbar(0, goOn, ctx), h('div', { class: 'split' }, main, pick.side)];
  }

  // "Available": the formats that are not installed.
  function available(ctx, live) {
    var data = ctx.data;
    var pick = picker(ctx);
    var list = data.formats.filter(function (f) { return !f.installed; });

    pick.setSide(function (format, side) {
      var isJournal = format.id === 'journal-a4';
      var head = h('div', { class: 'stack f-get-sidehead' },
        h('div', { class: 'h2' }, format.name),
        h('div', { class: 'muted small' }, format.by + ' · version ' + format.version + ' · ' + format.size),
        format.bringsMedium ? h('div', null,
          h('span', { class: 'badge new' }, 'Brings a new medium: ' + data.medium(format.bringsMedium).name)) : null,
        h('div', { class: 'row' },
          h('button', {
            type: 'button',
            class: 'btn' + (isJournal ? ' primary' : '') + (isJournal && live ? ' go' : ''),
            onclick: function () {
              if (isJournal) ctx.next();
              else Shell.toast('This walkthrough follows Academic journal');
            }
          }, 'Look inside')),
        !isJournal && live ? h('button', {
          type: 'button', class: 'btn primary go', onclick: function () { ctx.next(); }
        }, 'Look inside Academic journal') : null);
      side.appendChild(head);
      side.appendChild(Shell.inspector(format, { medium: data.medium(format.medium), compact: true }));
    });

    var main = h('div', { class: 'f-get-main' },
      h('div', { class: 'f-get-avail' }, list.map(function (f) {
        return h('div', { class: 'f-get-offer' },
          pick.card(f),
          h('div', { class: 'small' }, f.about),
          h('div', { class: 'small muted' }, f.by + ' · ', h('span', { class: 'mono' }, f.size)));
      })));

    pick.show(data.format('journal-a4'));

    return [toolbar(1, null, ctx), h('div', { class: 'split' }, main, pick.side)];
  }

  function wrap(root, children, dialog) {
    var el = h('div', { class: 'f-get' + (dialog ? ' f-get-dialog' : '') }, children, dialog || null);
    root.appendChild(el);
    return el;
  }

  function sheet(title, sub, body, foot) {
    return h('div', { class: 'sheet-back' },
      h('div', { class: 'sheet f-get-sheet', role: 'dialog', 'aria-label': title },
        h('div', { class: 'f-get-sheethead' },
          h('div', { class: 'h1' }, title),
          sub ? h('div', { class: 'muted small' }, sub) : null),
        body,
        foot));
  }

  // Behind a dialog nothing should look like the thing to click.
  function behind(nodes) {
    nodes.forEach(function (node) { node.setAttribute('inert', ''); });
    return nodes;
  }

  function renderInstalledList(root, ctx) {
    stopTimer();
    ctx.memo.installed = false;
    wrap(root, library(ctx, 'available', false));
  }

  function renderAvailable(root, ctx) {
    stopTimer();
    ctx.memo.installed = false;
    wrap(root, available(ctx, true));
  }

  function renderLookInside(root, ctx) {
    stopTimer();
    ctx.memo.installed = false;
    var data = ctx.data;
    var format = data.format('journal-a4');
    var medium = data.medium(format.medium);
    var dialog = sheet(
      format.name,
      'Made by ' + format.by + ' · version ' + format.version + ' · ' + format.size + ' on disk',
      h('div', { class: 'stack' },
        h('div', null, h('span', { class: 'badge new' }, 'Brings a new medium: ' + medium.name)),
        h('div', null, format.about),
        Shell.inspector(format, { medium: medium }),
        h('div', { class: 'card f-get-note' },
          'A format is data only. Nothing in it runs. Installing it adds 1 format and 1 medium.')),
      h('div', { class: 'row f-get-foot' },
        h('button', { type: 'button', class: 'btn quiet', onclick: function () { ctx.back(); } }, 'Cancel'),
        h('button', { type: 'button', class: 'btn primary go', onclick: function () { ctx.next(); } }, 'Install')));
    wrap(root, behind(available(ctx, false)), dialog);
  }

  function renderInstalled(root, ctx) {
    stopTimer();
    ctx.memo.installed = true;
    wrap(root, library(ctx, 'import', false));
    Shell.toast('Academic journal installed');
  }

  function group(kind, label, title, rows) {
    return h('section', { class: 'f-get-state f-get-' + kind },
      h('div', { class: 'row' }, h('span', { class: 'badge ' + kind }, label), h('strong', null, title)),
      rows);
  }

  function fontRow(memo, key, style, wanted, choices) {
    var id = 'f-get-font-' + key;
    if (!memo[key]) memo[key] = choices[0];
    return h('div', { class: 'f-get-font' },
      h('div', null,
        h('label', { for: id }, h('strong', null, style)),
        h('div', { class: 'small muted' }, 'Asks for ' + wanted + ', which is not on this computer')),
      h('div', { class: 'field' },
        h('select', { id: id, onchange: function (e) { memo[key] = e.target.value; } },
          choices.map(function (name) {
            var option = h('option', { value: name }, name);
            if (name === memo[key]) option.selected = true;
            return option;
          }))));
  }

  function report(memo) {
    if (!memo.scheme) memo.scheme = 'exact';
    function radio(value, text) {
      var input = h('input', {
        type: 'radio', name: 'f-get-scheme', value: value,
        onchange: function () { memo.scheme = value; }
      });
      input.checked = memo.scheme === value;
      return h('label', { class: 'f-get-choice' }, input, h('span', null, text));
    }
    return h('div', { class: 'stack' },
      group('ok', 'Carries over', 'Comes in as written',
        h('ul', { class: 'f-get-list' },
          h('li', null, 'Medium: Field guide, 3 part kinds'),
          h('li', null, 'Page: 120 × 190 mm'),
          h('li', null, '12 styles'))),
      group('adapt', 'Adapted', '2 styles get a replacement font',
        h('div', { class: 'stack' },
          fontRow(memo, 'speciesFont', 'Species name', 'Alder Display',
            ['Newsreader', 'Georgia', 'Cambria']),
          fontRow(memo, 'keyFont', 'Key entry', 'Marsh Sans Narrow',
            ['IBM Plex Sans', 'Segoe UI', 'Arial Narrow']))),
      group('ask', 'Needs your decision', 'A line breaking scheme is missing',
        h('div', { class: 'stack' },
          h('div', null, 'The format names a line breaking scheme, "TeX", that is not installed.'),
          radio('exact', 'Use Exact instead'),
          radio('keep', 'Keep the name and warn me until TeX is installed'))));
  }

  function renderImport(root, ctx) {
    stopTimer();
    var memo = ctx.memo;
    memo.installed = true;

    var body = h('div', { class: 'stack' });
    var add = h('button', { type: 'button', class: 'btn primary' }, 'Add to my formats');
    add.disabled = true;
    var cancel = h('button', { type: 'button', class: 'btn quiet', onclick: function () { stopTimer(); ctx.back(); } }, 'Cancel');
    var dialog = sheet(
      'Import a format',
      null,
      h('div', { class: 'stack' },
        h('div', { class: 'card f-get-file' },
          h('div', { class: 'mono' }, 'field-guide.verityformat'),
          h('div', { class: 'small muted' }, '22 KB · A format is data only. Nothing in it runs.')),
        body),
      h('div', { class: 'row f-get-foot' }, cancel, add));
    var el = wrap(root, behind(library(ctx, null, false)), dialog);

    add.addEventListener('click', function () {
      el.textContent = '';
      el.classList.remove('f-get-dialog');
      library(ctx, null, true).forEach(function (node) { el.appendChild(node); });
      Shell.toast(memo.scheme === 'keep'
        ? 'Field guide added. You will be warned until TeX is installed'
        : 'Field guide added, using Exact line breaking');
    });

    function showReport() {
      timer = null;
      body.textContent = '';
      body.appendChild(report(memo));
      add.disabled = false;
    }

    var still = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (still) {
      showReport();
    } else {
      body.appendChild(h('div', { class: 'stack', role: 'status' },
        h('div', { class: 'small muted' }, 'Reading the file and checking it against this computer'),
        h('div', { class: 'f-get-progress' }, h('span', null))));
      timer = setTimeout(showReport, 800);
    }
  }

  window.Shell.register({
    id: 'get',
    title: 'Get a format',
    blurb: 'Browse, look inside, install or import',
    window: 'Formats',
    steps: [
      {
        title: 'The format library',
        doing: 'You open the format library and switch to Available.',
        why: 'The program shows what is on this computer, grouped by what each format makes.',
        render: renderInstalledList
      },
      {
        title: 'Browse what is available',
        doing: 'You pick a format and look inside it.',
        why: 'The program says who made it, how big it is and whether it brings a new medium.',
        render: renderAvailable
      },
      {
        title: 'Look inside before installing',
        doing: 'You read what the format holds, then install it.',
        why: 'The program shows every section before anything is added to this computer.',
        render: renderLookInside
      },
      {
        title: 'Installed',
        doing: 'You find the new format in your library, then import one from a file.',
        why: 'The program files it under its new medium, ready for a new publication.',
        render: renderInstalled
      },
      {
        title: 'Import one from a file',
        doing: 'You check the report on the file and add the format.',
        why: 'The program says what carries over, what it adapted and what you must decide.',
        render: renderImport
      }
    ]
  });
})();
