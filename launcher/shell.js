'use strict';
// The overview of the notebooks and the strip of tabs. Everything that touches
// a file is asked of the program around this page (`launcher.ask`); this page
// only shows, and asks.

(async () => {
  const $ = (id) => document.getElementById(id);
  const el = (tag, props, ...kids) => {
    const e = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (k === 'class') e.className = v;
      else if (k === 'text') e.textContent = v;
      else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
      else if (v === true) e.setAttribute(k, '');
      else if (v !== false && v != null) e.setAttribute(k, v);
    }
    for (const kid of kids.flat()) if (kid != null && kid !== false) e.append(kid);
    return e;
  };
  // the die Kubushka is named after, drawn in the ink and on the paper of the page
  const DIE = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320" class="die"><g fill="none" stroke="currentColor" stroke-width="7" stroke-linejoin="round" stroke-linecap="round"><path d="M160 34 272 92 272 222 160 286 48 222 48 92Z" fill="var(--sheet)"/><path d="M48 92 160 152 272 92M160 152V286"/></g><g fill="currentColor"><ellipse cx="160" cy="92" rx="24" ry="12.5"/><ellipse cx="104" cy="189" rx="10.5" ry="20" transform="rotate(-3 104 189)"/><ellipse cx="216" cy="189" rx="10.5" ry="20" transform="rotate(3 216 189)"/></g></svg>`;
  // two windows, one beneath the other
  const APART = `<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 4V2.5h7.5V10H12M2.5 6H10v7.5H2.5z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/></svg>`;
  const sign = (svg) => document.createRange().createContextualFragment(svg).firstChild;
  const die = () => document.createRange().createContextualFragment(DIE).firstChild;

  const boot = await launcher.ask('boot');
  let settings = boot.settings, books = boot.books, st = boot.state, up = boot.update;
  let kinds = boot.kinds;
  // (on a phone the same overview is shown by the app: there everything is done by touch,
  // and the folder of the notebooks is one the reader gives the app)
  const phone = boot.platform === 'android';
  document.documentElement.classList.toggle('phone', phone);
  let W = WORDS[settings.lang] || WORDS.en;
  const ui = { inside: false, found: null, asked: '', query: '', creating: false, draft: null, bad: '', renaming: null, confirming: null, menu: null, panel: false, first: true, updating: new Set() };
  const t = (key, arg) => (W[key] || WORDS.en[key] || key).replace('{}', arg === undefined ? '' : arg);
  const nameOf = (file) => file.replace(/\.html?$/i, '');

  // days and numbers, the way the language writes them
  let fmtWhen, fmtNum;
  const speak = () => {
    W = WORDS[settings.lang] || WORDS.en;
    document.documentElement.lang = settings.lang;
    document.documentElement.dir = W.rtl ? 'rtl' : 'ltr';
    try {
      fmtWhen = new Intl.DateTimeFormat(settings.lang, { dateStyle: 'medium', timeStyle: 'short', calendar: 'gregory', numberingSystem: 'latn' });
      fmtNum = new Intl.NumberFormat(settings.lang, { numberingSystem: 'latn' });
    } catch (_) {
      fmtWhen = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });
      fmtNum = new Intl.NumberFormat('en');
    }
  };

  // ---------------------------------------------------------------- paper has fibres

  function fibres() {
    const c = $('fibres'), k = Math.min(2, devicePixelRatio || 1), w = innerWidth, h = innerHeight;
    c.width = Math.round(w * k);
    c.height = Math.round(h * k);
    const g = c.getContext('2d');
    g.scale(k, k);
    const ink = getComputedStyle(document.documentElement).getPropertyValue('--ink').trim();
    // (the same fibres every time: the paper does not change when it is looked at again)
    let s = 20261205;
    const r = () => { s = (s + 0x6d2b79f5) | 0; let x = Math.imul(s ^ (s >>> 15), 1 | s); x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x; return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
    g.lineCap = 'round';
    for (let i = 0, n = Math.round((w * h) / 9000); i < n; i++) {
      const x = r() * w, y = r() * h, a = r() * Math.PI * 2, len = 14 + r() * r() * 110, bend = (r() - 0.5) * len * 0.5;
      g.strokeStyle = `rgba(${ink}, ${0.014 + r() * 0.022})`;
      g.lineWidth = 0.5 + r() * 0.6;
      g.beginPath();
      g.moveTo(x, y);
      g.quadraticCurveTo(x + (Math.cos(a) * len) / 2 - Math.sin(a) * bend, y + (Math.sin(a) * len) / 2 + Math.cos(a) * bend, x + Math.cos(a) * len, y + Math.sin(a) * len);
      g.stroke();
    }
  }
  let again = 0;
  addEventListener('resize', () => { clearTimeout(again); again = setTimeout(fibres, 120); });
  // (on a phone the keyboard takes the foot of the window: a notebook being made is kept in sight above it, down to
  // its last button)
  addEventListener('resize', () => { if (phone && ui.creating) setTimeout(() => { const n = document.querySelector('.new'); if (n) n.scrollIntoView({ block: 'nearest' }); }, 60); });
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => setTimeout(fibres, 0));

  // ---------------------------------------------------------------- a word at the foot of the window

  let toastTimer = 0;
  function toast(text) {
    const box = $('toast');
    box.textContent = text;
    box.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { box.hidden = true; }, 4200);
  }
  const failed = (r, name) => {
    if (!r || !r.error) return false;
    ui.bad = r.error === 'exists' ? t('exists') : r.error === 'bad_name' ? t('bad_name') : r.error === 'unsaved' ? t('unsaved', name) : r.detail || r.error;
    return true;
  };

  // ---------------------------------------------------------------- the tabs

  /// A tab that is pulled down out of the strip becomes a window of its own, where it is let go of.
  /// (The strip is written anew now and then, so the window is listened to, and not the tab.)
  function pull(e, key) {
    if (phone || e.button !== 0 || e.target.closest('button')) return;
    const strip = $('strip'), out = (m) => m.clientY > strip.offsetHeight + 14 || m.clientY < -14;
    const move = (m) => document.documentElement.classList.toggle('pulling', out(m));
    const end = (m) => {
      removeEventListener('pointermove', move);
      removeEventListener('pointerup', end);
      removeEventListener('pointercancel', end);
      document.documentElement.classList.remove('pulling');
      if (m.type === 'pointerup' && out(m)) launcher.ask('undock', key, { x: m.screenX, y: m.screenY });
    };
    addEventListener('pointermove', move);
    addEventListener('pointerup', end);
    addEventListener('pointercancel', end);
  }

  function renderTabs() {
    const strip = $('strip'), tabs = $('tabs');
    strip.className = [boot.frameless ? 'frameless' : '', boot.platform === 'darwin' ? 'mac' : '', boot.platform === 'win32' ? 'windows' : '', st.full ? 'full' : ''].join(' ').trim();
    const go = (key) => () => launcher.ask('select', key);
    const onKey = (key) => (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); launcher.ask('select', key); } };
    const home = el('div', { class: 'tab home', role: 'tab', tabindex: '0', 'aria-selected': String(st.active === 'start'), 'aria-label': t('start'), title: t('start'), onclick: go('start'), onkeydown: onKey('start') }, die());
    tabs.replaceChildren(home, ...st.tabs.map((tab) =>
      el('div', {
        class: 'tab' + (tab.loading ? ' loading' : ''), role: 'tab', tabindex: '0', 'aria-selected': String(st.active === tab.key), title: tab.name,
        onclick: go(tab.key), onkeydown: onKey(tab.key),
        onauxclick: (e) => { if (e.button === 1) launcher.ask('close', tab.key); },
        onpointerdown: (e) => pull(e, tab.key),
      },
      tab.color ? el('span', { class: 'dot c' + tab.color }) : null,
      el('span', { class: 'name', text: tab.name }),
      tab.touched ? el('span', { class: 'unsaved', title: t('unsaved', tab.name) }) : null,
      phone ? null : el('button', { class: 'apart', 'aria-label': t('undock') + ': ' + tab.name, title: t('undock'), onclick: (e) => { e.stopPropagation(); launcher.ask('undock', tab.key); } }, sign(APART)),
      el('button', { class: 'x', 'aria-label': t('close') + ': ' + tab.name, title: t('close'), text: '×', onclick: (e) => { e.stopPropagation(); launcher.ask('close', tab.key); } }))));
    // (the coloured dot of a tab takes its colour from the same five inks)
    for (const d of tabs.querySelectorAll('.dot')) d.style.background = 'rgb(var(--c))';
    const start = $('start'), under = st.active !== 'start';
    start.classList.toggle('under', under);
    start.inert = under;
    if (under) { ui.panel = false; renderPanel(); }
    document.title = under ? (st.tabs.find((x) => x.key === st.active) || { name: 'Kubushka' }).name + ' — Kubushka' : 'Kubushka';

    const bar = $('bar');
    bar.hidden = !st.ask;
    if (st.ask) {
      const many = st.ask.names.length > 1;
      bar.replaceChildren(
        el('b', { text: many ? t('unsaved_many', st.ask.names.join(', ')) : t('unsaved', st.ask.names[0]) }),
        el('i', { text: t('draft_hint') }),
        el('button', { class: 'chip on', text: t('save'), onclick: () => launcher.ask('answer', 'save') }),
        el('button', { class: 'chip', text: t('close_anyway'), onclick: () => launcher.ask('answer', 'discard') }),
        el('button', { class: 'chip', text: t('stay'), onclick: () => launcher.ask('answer', 'stay') }));
      bar.querySelector('button').focus();
    }
    // (the app lays a notebook under the strip, and under what is asked there: it is told how high they are)
    if (phone) launcher.ask('layout', { strip: strip.offsetHeight, bar: st.ask ? bar.offsetHeight : 0 });
  }

  // ---------------------------------------------------------------- the head of the overview

  function renderHead() {
    $('emblem').replaceChildren(die());
    $('motto').textContent = t('motto');
    $('tools').replaceChildren(el('button', { class: 'chip' + (ui.panel ? ' on' : ''), id: 'more', 'aria-expanded': String(ui.panel), 'aria-label': t('settings'), title: t('settings'), text: '···', onclick: () => { ui.panel = !ui.panel; renderHead(); renderPanel(); } }));
    const hint = ui.inside ? t('find_inside') : t('find');
    const find = el('input', { id: 'find', type: 'search', placeholder: hint, 'aria-label': hint, spellcheck: 'false', autocomplete: 'off',
      oninput: (e) => { ui.query = e.target.value; if (ui.inside) seek(); else renderGrid(); },
      // (Enter opens what was found first)
      onkeydown: (e) => { if (e.key === 'Enter' && ui.inside) { const first = document.querySelector('.hit'); if (first) { e.preventDefault(); first.click(); } } } });
    find.value = ui.query;
    $('row').replaceChildren(
      find,
      el('button', { class: 'chip' + (ui.inside ? ' on' : ''), id: 'inside', text: t('in_books'), 'aria-pressed': String(ui.inside), onclick: () => { ui.inside = !ui.inside; ui.found = null; ui.asked = ''; renderHead(); $('find').focus(); if (ui.inside) seek(); else renderGrid(); } }),
      el('button', { class: 'chip' + (settings.sort !== 'name' ? ' on' : ''), text: t('recent'), 'aria-pressed': String(settings.sort !== 'name'), onclick: () => sortBy('recent') }),
      el('button', { class: 'chip' + (settings.sort === 'name' ? ' on' : ''), text: t('by_name'), 'aria-pressed': String(settings.sort === 'name'), onclick: () => sortBy('name') }),
      el('span', { class: 'gap' }),
      el('span', { id: 'stale' }),
      el('button', { class: 'chip on', id: 'new', text: '+ ' + t('new'), disabled: !canNew(), onclick: () => beginNew() }));
    // (nothing to find, to sort or to make before there is a folder)
    $('row').hidden = phone && !settings.dir && !books.length && !ui.creating;
    renderStale();
    renderNews();
  }
  /// On a phone, something was shared with the app: the reader says into which notebook it goes, by pressing one -
  /// or makes a new one for it.
  function renderShare() {
    const n = $('share'), s = st && st.share;
    document.documentElement.classList.toggle('sharing', !!s);
    n.hidden = !s;
    if (!s) return n.replaceChildren();
    const first = s.words ? '“' + s.words + '”' : '', rest = s.files || [];
    const what = [first, rest.length ? rest[0] + (rest.length > 1 ? ' ' + t('share_more', fmtNum.format(rest.length - 1)) : '') : ''].filter(Boolean).join(' · ');
    n.replaceChildren(el('b', { text: t('share_into') }), el('span', { class: 'gap' }), el('button', { class: 'chip', id: 'share-drop', text: t('cancel'), onclick: () => launcher.ask('shareDrop') }), el('i', { dir: 'auto', text: what }));
  }
  /// The notebook pressed is handed what was shared.
  async function shareInto(file) {
    const r = await launcher.ask('shareInto', file);
    if (r && r.error) toast(t('not_reached', nameOf(String(file).split('/').pop())));
  }
  /// Several notebooks carry an earlier Kubushka: one press for all of them.
  function renderStale() {
    const n = stale().length;
    $('stale').replaceChildren(...(n > 1 ? [el('button', { class: 'chip', id: 'update-all', title: t('update_hint'), text: t('update_all', fmtNum.format(n)), disabled: ui.updating.size > 0, onclick: () => update(stale()) })] : []));
  }

  // ---------------------------------------------------------------- a later launcher, and notebooks that carry an earlier Kubushka

  /// What is known of a later launcher, in a line over the notebooks.
  function renderNews() {
    const n = $('news');
    n.hidden = !(up && up.version);
    if (n.hidden) return n.replaceChildren();
    // (what is not there is left out: handed over as it is, nothing would be written out as a word)
    const put = (...kids) => n.replaceChildren(...kids.filter(Boolean));
    const ask = (what) => async () => { const v = await launcher.ask('upgrade', what); if (v && !v.error) { up = v; renderNews(); } };
    const chip = (word, what, on) => el('button', { class: 'chip' + (on ? ' on' : ''), 'data-act': what, text: t(word), onclick: ask(what) });
    // (where the program cannot fetch the new one itself, the page of the release is the way to it)
    const whats = up.page ? chip('whats_new', 'page', up.how === 'page' && up.step === 'found') : null;
    const v = el('bdi', { text: up.version }).outerHTML;
    const say = (word) => { const b = el('b'); b.innerHTML = t(word, '\u0000').replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]).replace('\u0000', v); return b; };
    n.dataset.step = up.step;
    if (up.step === 'fetching') put(say('fetching'), el('progress', { max: '1', value: String(up.part || 0), 'aria-label': t('fetching', up.version) }), el('i', { text: fmtNum.format(Math.round((up.part || 0) * 100)) + ' %' }));
    else if (up.step === 'ready') put(say(up.how === 'open' ? 'ready_file' : 'ready_restart'), el('span', { class: 'gap' }), up.how === 'open' ? chip('reveal', 'apply', true) : chip('restart', 'apply', true), whats);
    else if (up.step === 'failed') put(say('update_failed'), el('span', { class: 'gap' }), chip('again', 'get', true), whats);
    else put(say('new_version'), el('i', { text: t('version_is', up.mine) }), el('span', { class: 'gap' }), up.how === 'page' ? null : chip('update', 'get', true), whats, chip('later', 'skip'));
  }

  const stale = () => books.filter((b) => b.stale);
  /// Notebooks are given the launcher's Kubushka, one after the other.
  async function update(list) {
    const done = [];
    for (const b of list) ui.updating.add(b.file);
    renderStale();
    renderGrid();
    for (const b of list) {
      const r = await launcher.ask('update', b.file);
      ui.updating.delete(b.file);
      if (failed(r, b.name)) { toast(ui.bad); if (list.length === 1) break; } else done.push(b.name);
    }
    ui.updating.clear();
    if (done.length) toast(done.length === 1 ? t('updated', done[0]) : t('updated_many', done.join(', ')));
    renderStale();
    renderGrid();
  }
  async function sortBy(how) {
    settings = await launcher.ask('set', { sort: how });
    renderHead();
    renderGrid();
  }

  // ---------------------------------------------------------------- the notebooks

  const freeName = (wish) => {
    const taken = new Set(books.map((b) => b.name.toLowerCase()));
    if (!taken.has(wish.toLowerCase())) return wish;
    for (let i = 2; ; i++) if (!taken.has((wish + ' ' + i).toLowerCase())) return wish + ' ' + i;
  };
  // the notebooks marked as templates: a new notebook can be a copy of one of them
  const models = () => books.filter((b) => b.template && !b.elsewhere).sort((a, b) => a.name.localeCompare(b.name, settings.lang, { numeric: true }));
  const canNew = () => kinds.length > 0 || models().length > 0;
  /// Another folder for the notebooks - or, on a phone that was never given one, the first.
  async function chooseFolder() {
    const r = await launcher.ask('folder');
    if (!r || !r.dir) return;
    settings.dir = r.dir;
    if (r.kinds) kinds = r.kinds;
    renderAll();
  }
  /// On a phone: a notebook that lies elsewhere - in a drive that is kept the same on other devices, for one - is
  /// opened where it lies, with the chooser of the phone, and shown here from then on.
  async function openElsewhere() {
    ui.panel = false;
    renderPanel();
    await launcher.ask('openElsewhere');
  }
  function beginNew() {
    if (!canNew()) return;
    const first = kinds.length ? { kind: kinds[0], name: freeName(t('default_name')) } : { kind: 'template', from: models()[0].file, name: freeName(models()[0].name) };
    Object.assign(ui, { creating: true, bad: '', menu: null, renaming: null, confirming: null, draft: { ...first, color: 0, auto: true, elsewhere: phone && !settings.dir } });
    renderGrid();
    const input = document.querySelector('.new input');
    if (input) { input.focus(); input.select(); }
    $('start').scrollTo({ top: 0, behavior: 'smooth' });
  }
  async function create() {
    const d = ui.draft;
    const r = await launcher.ask('create', { name: d.name, kind: d.kind, from: d.from, color: d.color, elsewhere: !!d.elsewhere });
    // (the chooser of the phone was left without a place for it: the notebook is still to be made)
    if (r && r.cancelled) return;
    if (failed(r)) return renderGrid(), document.querySelector('.new input').focus();
    Object.assign(ui, { creating: false, draft: null, bad: '' });
    renderGrid();
    // (made for what was shared with the app: that is laid into it)
    if (st && st.share && r && r.file) shareInto(r.file);
  }
  const pips = (now, pick) => el('div', { class: 'pips', role: 'group', 'aria-label': t('colour') },
    [0, 1, 2, 3, 4, 5].map((c) => el('button', { class: `pip c${c}` + (c === now ? ' on' : ''), 'aria-label': t('colour') + ' ' + (c + 1), 'aria-pressed': String(c === now), onclick: (e) => { e.stopPropagation(); pick(c); } })));

  function newCard() {
    const d = ui.draft, own = models();
    // (the template it was to be a copy of is none any more)
    if (d.kind === 'template' && !own.some((b) => b.file === d.from)) Object.assign(d, kinds.length ? { kind: kinds[0], from: undefined } : { from: own[0].file });
    const said = () => (d.kind === 'guide' ? t('guide_hint') : d.kind === 'blank' ? t('blank_hint') : t('copy_of', nameOf(d.from)));
    const hint = ui.bad || said();
    // (a name nobody has typed follows what the notebook is made from)
    const pick = (kind, b) => () => {
      Object.assign(d, { kind, from: b && b.file });
      if (d.auto) d.name = freeName(b ? b.name : t('default_name'));
      ui.bad = '';
      renderGrid();
      const input = document.querySelector('.new input');
      input.focus();
      if (d.auto) input.select();
    };
    const name = el('input', { type: 'text', 'aria-label': t('name'), placeholder: t('name'), maxlength: '80', spellcheck: 'false', autocomplete: 'off',
      oninput: (e) => { d.name = e.target.value; d.auto = false; if (ui.bad) { ui.bad = ''; const h = document.querySelector('.new .hint'); h.className = 'hint'; h.textContent = said(); } },
      onkeydown: (e) => { if (e.key === 'Enter') { e.preventDefault(); create(); } } });
    name.value = d.name;
    return el('div', { class: 'book new' },
      el('div', { class: 'cover' },
        name,
        el('div', { class: 'kinds', role: 'group' },
          kinds.map((k) => el('button', { class: 'chip' + (k === d.kind ? ' on' : ''), 'aria-pressed': String(k === d.kind), text: t(k), onclick: pick(k) })),
          own.map((b) => { const on = d.kind === 'template' && d.from === b.file; return el('button', { class: 'chip tpl' + (on ? ' on' : ''), 'aria-pressed': String(on), 'data-from': b.file, title: t('copy_of', b.name), text: b.name, onclick: pick('template', b) }); })),
        el('p', { class: 'hint' + (ui.bad ? ' bad' : ''), text: hint }),
        // (on a phone: in the folder - or elsewhere, where the chooser of the phone leads)
        phone ? el('div', { class: 'kinds where', role: 'group' },
          settings.dir ? el('button', { class: 'chip' + (d.elsewhere ? '' : ' on'), 'aria-pressed': String(!d.elsewhere), text: t('in_folder'), onclick: () => { d.elsewhere = false; renderGrid(); } }) : null,
          el('button', { class: 'chip' + (d.elsewhere ? ' on' : ''), 'aria-pressed': String(!!d.elsewhere), 'data-where': 'elsewhere', text: t('elsewhere') + '…', onclick: () => { d.elsewhere = true; renderGrid(); } })) : null,
        pips(d.color, (c) => { d.color = c; renderGrid(); }),
        el('div', { class: 'foot' },
          el('button', { class: 'chip', text: t('cancel'), onclick: () => { ui.creating = false; renderGrid(); } }),
          el('button', { class: 'chip on', text: t('create'), onclick: create }))));
  }

  function card(b, n) {
    const open = () => (st && st.share ? shareInto(b.file) : launcher.ask('open', b.file));
    const info = b.info || {};
    // (nothing to be seen in it: never written in, or all that is in it is how it works, out of sight)
    const bare = info.fresh || (!info.locked && !info.sheets && !info.notes);
    const cover = el('div', { class: 'cover' });
    if (b.thumb) cover.append(el('img', { src: b.thumb, alt: '', draggable: 'false' }));
    else cover.append(el('div', { class: 'face' }, el('b', { text: b.name }), bare ? el('i', { text: t('unwritten') }) : info.title && info.title !== b.name ? el('i', { text: info.title }) : null));
    if (b.color) cover.append(el('span', { class: 'ribbon c' + b.color }));
    if (info.locked) cover.append(el('span', { class: 'badge', text: t('locked') }));
    if (b.template) cover.append(el('span', { class: 'badge tpl', text: t('template') }));
    // (it lies elsewhere: with whom, if that is known)
    if (b.elsewhere) cover.append(el('span', { class: 'badge away', text: b.where || t('elsewhere') }));
    // (it carries an earlier Kubushka than this program's: one press gives it this one)
    if (b.stale && ui.confirming !== b.file) cover.append(el('button', { class: 'chip update' + (ui.updating.has(b.file) ? ' busy' : ''), 'data-act': 'update', title: t('update_hint'), 'aria-label': t('update') + ': ' + b.name, text: t('update'), disabled: ui.updating.has(b.file), onclick: (e) => { e.stopPropagation(); update([b]); }, onkeydown: (e) => e.stopPropagation() }));
    // (to the trash? Asked upon the cover - or, on a phone, where a cover is too small for a question and two
    // buttons, below it, in the place of the name)
    const sure = ui.confirming !== b.file ? null : el('div', { class: 'confirm', onclick: (e) => e.stopPropagation() },
      el('p', { text: t('ask_trash', b.name) }),
      el('div', null,
        el('button', { class: 'chip red on', text: t('to_trash'), onclick: async () => { ui.confirming = null; const r = await launcher.ask('trash', b.file); if (failed(r)) toast(ui.bad); else toast(t('trashed', b.name)); } }),
        el('button', { class: 'chip', text: t('keep'), onclick: () => { ui.confirming = null; renderGrid(); focusCard(b.file); } })));
    if (sure && !phone) cover.append(sure);
    const cap = el('div', { class: 'cap' });
    if (ui.renaming === b.file) {
      const done = async (keep) => {
        if (ui.renaming !== b.file) return;
        ui.renaming = null;
        if (keep && input.value.trim() && input.value.trim() !== b.name) {
          const r = await launcher.ask('rename', b.file, input.value);
          if (failed(r, b.name)) toast(ui.bad);
          else return void setTimeout(() => focusCard(r.file), 60);
        }
        renderGrid();
        focusCard(b.file);
      };
      const input = el('input', { type: 'text', 'aria-label': t('rename'), maxlength: '80', spellcheck: 'false', autocomplete: 'off', onclick: (e) => e.stopPropagation(),
        onkeydown: (e) => { e.stopPropagation(); if (e.key === 'Enter') done(true); else if (e.key === 'Escape') done(false); }, onblur: () => done(true) });
      input.value = b.name;
      cap.append(input);
    } else {
      cap.append(el('h3', { text: b.name, title: b.name }));
      cap.append(el('button', { class: 'chip more', 'aria-label': t('more') + ': ' + b.name, 'aria-expanded': String(ui.menu === b.file), text: '···', onclick: (e) => { e.stopPropagation(); ui.menu = ui.menu === b.file ? null : b.file; renderGrid(); const m = document.querySelector('.menu .chip'); if (m) m.focus(); } }));
    }
    if (ui.menu === b.file) {
      const act = (f) => (e) => { e.stopPropagation(); ui.menu = null; f(); };
      // (a notebook that lies elsewhere is its keeper's to rename, to copy and to throw away: here it is opened, given a
      // colour - or no longer shown)
      if (b.elsewhere) cap.append(el('div', { class: 'menu', role: 'menu', onclick: (e) => e.stopPropagation() },
        el('button', { class: 'chip', role: 'menuitem', text: t('open'), onclick: act(() => { renderGrid(); open(); }) }),
        pips(b.color, (c) => launcher.ask('color', b.file, c)),
        el('button', { class: 'chip', role: 'menuitem', 'data-act': 'forget', text: t('forget'), onclick: act(() => launcher.ask('forget', b.file)) })));
      else cap.append(el('div', { class: 'menu', role: 'menu', onclick: (e) => e.stopPropagation() },
        el('button', { class: 'chip', role: 'menuitem', text: t('open'), onclick: act(() => { renderGrid(); open(); }) }),
        el('button', { class: 'chip', role: 'menuitem', text: t('rename'), onclick: act(() => rename(b.file)) }),
        el('button', { class: 'chip', role: 'menuitem', text: t('duplicate'), onclick: act(async () => { const r = await launcher.ask('duplicate', b.file); if (failed(r)) toast(ui.bad); else setTimeout(() => focusCard(r.file), 60); }) }),
        el('button', { class: 'chip' + (b.template ? ' on' : ''), role: 'menuitemcheckbox', 'aria-checked': String(!!b.template), 'data-act': 'template', text: t(b.template ? 'no_template' : 'as_template'), onclick: act(() => { launcher.ask('template', b.file, !b.template); }) }),
        pips(b.color, (c) => launcher.ask('color', b.file, c)),
        phone ? null : el('button', { class: 'chip', role: 'menuitem', text: t('undock'), onclick: act(() => { renderGrid(); launcher.ask('undock', b.file); }) }),
        el('button', { class: 'chip', role: 'menuitem', text: t('reveal'), onclick: act(() => { renderGrid(); launcher.ask('reveal', b.file); }) }),
        el('button', { class: 'chip red', role: 'menuitem', text: t('del'), onclick: act(() => { ui.confirming = b.file; renderGrid(); const y = document.querySelector('.confirm .chip'); if (y) y.focus(); }) })));
    }
    const facts = [];
    if (!info.locked && !bare) {
      facts.push([t('sheets'), info.sheets], [t('notes'), info.notes]);
      if (info.todo) facts.push([t('todo'), info.todo]);
    }
    const meta = el('p', { class: 'meta' });
    facts.forEach(([word, n], i) => meta.append(i ? ' · ' : '', word + ' ', el('b', { text: fmtNum.format(n || 0) })));
    const e = el('div', { class: 'book', tabindex: '0', role: 'link', 'data-file': b.file, 'aria-label': b.name, onclick: open,
      onkeydown: (ev) => {
        if (ev.target !== e) return;
        if (ev.key === 'Enter') { ev.preventDefault(); open(); }
        else if (b.elsewhere) return;
        else if (ev.key === 'F2') rename(b.file);
        else if (ev.key === 'Delete') { ui.confirming = b.file; ui.menu = null; renderGrid(); const y = document.querySelector('.confirm .chip'); if (y) y.focus(); }
      } },
      cover, sure && phone ? sure : cap, el('p', { class: 'when', text: fmtWhen.format(b.mtime) }), facts.length ? meta : null);
    // (only what is there when the overview is opened comes in softly)
    if (ui.first) { e.classList.add('rise'); e.style.setProperty('--n', Math.min(n, 14)); }
    return e;
  }
  function rename(file) {
    Object.assign(ui, { renaming: file, menu: null, confirming: null });
    renderGrid();
    const input = document.querySelector('.cap input');
    if (input) { input.focus(); input.select(); }
  }
  const focusCard = (file) => { const c = [...document.querySelectorAll('.book[data-file]')].find((x) => x.dataset.file === file); if (c) c.focus(); };

  function shown() {
    const q = ui.query.trim().toLocaleLowerCase();
    const list = books.filter((b) => !q || b.name.toLocaleLowerCase().includes(q) || ((b.info && b.info.title) || '').toLocaleLowerCase().includes(q));
    let order;
    try { order = new Intl.Collator(settings.lang, { numeric: true, sensitivity: 'base' }).compare; } catch (_) { order = (a, b) => a.localeCompare(b); }
    return list.sort((a, b) => (settings.sort === 'name' ? 0 : b.mtime - a.mtime) || order(a.name, b.name));
  }
  // (a card is not taken from under a finger: while something is being pressed, what is
  // shown stays, and is drawn anew when the press is over)
  let held = false, owed = false;
  addEventListener('pointerdown', () => { held = true; }, true);
  for (const kind of ['pointerup', 'pointercancel', 'blur']) addEventListener(kind, () => { held = false; if (owed) { owed = false; setTimeout(renderGrid, 0); } }, true);
  // ---- what is found inside the notebooks: their sheets, dice and notes, notebook by notebook
  let seeking = null;
  function seek() {
    clearTimeout(seeking);
    const q = ui.query.trim();
    if (!q) { ui.found = null; ui.asked = ''; renderGrid(); return; }
    seeking = setTimeout(async () => {
      const found = await launcher.ask('search', q).catch(() => []);
      // (an answer to what is no longer asked is let go)
      if (!ui.inside || ui.query.trim() !== q) return;
      ui.found = Array.isArray(found) ? found : [];
      ui.asked = q;
      renderGrid();
    }, 180);
  }
  const KIND = { sheet: '▢', die: '⬡', note: '¶' };
  function foundList() {
    const kids = [];
    for (const nb of ui.found) {
      const b = books.find((x) => x.file === nb.file) || { color: 0 };
      const rows = nb.found.map((f) => el('button', { class: 'hit', 'data-file': nb.file, 'data-go': f.go, 'aria-label': t('a_' + f.kind) + ': ' + (f.title || f.text) + ' · ' + nb.name,
        onclick: () => launcher.ask('open', nb.file, f.go) },
        el('span', { class: 'kind', 'aria-hidden': 'true', title: t('a_' + f.kind), text: KIND[f.kind] || '·' }),
        el('span', { class: 'what' }, el('b', { text: f.title || f.text || '—' }), f.text && f.title ? el('i', { text: f.text }) : null),
        f.tags ? el('span', { class: 'where', text: f.tags }) : null));
      if (nb.more) rows.push(el('p', { class: 'more', text: t('share_more', fmtNum.format(nb.more)) }));
      kids.push(el('section', { class: 'found' }, el('h3', null, b.color ? el('span', { class: 'ribbon c' + b.color }) : null, el('button', { class: 'nb', text: nb.name, onclick: () => launcher.ask('open', nb.file) })), ...rows));
    }
    return kids;
  }

  function renderGrid() {
    if (held) { owed = true; return; }
    const grid = $('grid');
    grid.classList.toggle('inside', !!(ui.inside && ui.found && ui.query.trim()));
    if (ui.inside && ui.found && ui.query.trim()) {
      const kids = foundList();
      grid.replaceChildren(...(kids.length ? kids : [el('div', { class: 'nothing' }, el('p', { text: t('none_found', ui.asked) }))]));
      return;
    }
    const list = shown();
    const kids = [];
    if (phone) $('row').hidden = !settings.dir && !books.length && !ui.creating;
    if (ui.creating) kids.push(newCard());
    list.forEach((b, i) => kids.push(card(b, i)));
    // (a phone gives a program no folder by itself: the reader chooses one, before anything else)
    // (or opens a notebook that lies elsewhere: then there is something to show without a folder)
    if (phone && !settings.dir && !books.length && !ui.creating) kids.splice(0, kids.length, el('div', { class: 'nothing first' }, die(), el('h2', { text: t('first_folder') }), el('p', { text: t('first_folder_hint') }),
      el('div', { class: 'chips' }, el('button', { class: 'chip on', id: 'first-folder', text: t('choose_folder'), onclick: chooseFolder }), el('button', { class: 'chip', id: 'first-open', text: t('open_elsewhere'), onclick: openElsewhere }))));
    if (!kids.length) {
      kids.push(books.length
        ? el('div', { class: 'nothing' }, el('p', { text: t('none_found', ui.query.trim()) }))
        : el('div', { class: 'nothing' }, die(), el('h2', { text: t('empty') }), el('p', { text: t('empty_hint') }), canNew() ? el('button', { class: 'chip on', text: '+ ' + t('new'), onclick: () => beginNew() }) : null));
    }
    grid.replaceChildren(...kids);
    ui.first = false;
    // (a menu hangs from the end of its card, under its button, and can be wider than the card: where it would leave
    // the window it hangs from the card's start instead - and is moved as far as it still takes to stay inside)
    const menu = grid.querySelector('.menu');
    if (menu) {
      const wide = document.documentElement.clientWidth, edge = 8;
      const out = () => { const r = menu.getBoundingClientRect(); return r.left < edge ? edge - r.left : r.right > wide - edge ? wide - edge - r.right : 0; };
      if (out()) menu.classList.add('start');
      const dx = out();
      if (dx) menu.style.transform = `translateX(${Math.round(dx)}px)`;
    }
  }

  // ---------------------------------------------------------------- settings

  function renderPanel() {
    const p = $('panel');
    p.hidden = !ui.panel;
    if (!ui.panel) return;
    const set = async (wish) => {
      settings = await launcher.ask('set', wish);
      speak();
      renderAll();
    };
    const me = el('input', { id: 'me', type: 'text', maxlength: '60', spellcheck: 'false', autocomplete: 'off', onchange: (e) => set({ me: e.target.value }) });
    me.value = settings.me || '';
    p.replaceChildren(
      el('label', { for: 'me', text: t('your_name') }), me, el('p', { class: 'hint', text: t('name_hint') }),
      el('div', { class: 'label', text: t('paper') }),
      el('div', { class: 'chips' }, [['device', 'as_device'], ['light', 'light'], ['dark', 'dark']].map(([v, word]) => el('button', { class: 'chip' + (settings.paper === v ? ' on' : ''), 'aria-pressed': String(settings.paper === v), text: t(word), onclick: () => set({ paper: v }) }))),
      el('div', { class: 'label', text: t('language') }),
      el('div', { class: 'chips' }, CODES.map((c) => el('button', { class: 'chip' + (settings.lang === c ? ' on' : ''), lang: c, 'aria-pressed': String(settings.lang === c), text: WORDS[c].name_of, onclick: () => set({ lang: c }) }))),
      el('div', { class: 'label', text: t('folder') }),
      settings.dir ? el('code', { dir: 'ltr', text: settings.dir }) : null,
      el('div', { class: 'chips' },
        el('button', { class: 'chip', text: t(settings.dir ? 'choose' : 'choose_folder'), onclick: chooseFolder }),
        el('button', { class: 'chip', text: t('take_in'), disabled: !settings.dir, onclick: async () => {
          const r = await launcher.ask('takeIn');
          if (!r || r.error) return;
          if (r.taken.length) toast(t('taken_in', r.taken.join(', ')));
          else if (r.refused.length) toast(t('not_notebook', r.refused.join(', ')));
        } }),
        phone ? el('button', { class: 'chip', id: 'open-elsewhere', text: t('open_elsewhere'), onclick: openElsewhere }) : null),
      el('div', { class: 'label', text: t('saving') }),
      el('div', { class: 'chips' }, [[false, 'save_asked'], [true, 'save_itself']].map(([v, word]) => el('button', { class: 'chip' + ((settings.auto === true) === v ? ' on' : ''), 'aria-pressed': String((settings.auto === true) === v), 'data-auto': String(v), text: t(word), onclick: () => set({ auto: v }) }))),
      el('p', { class: 'hint', text: t('save_hint') }),
      ...(up ? [
        el('div', { class: 'label', text: t('new_versions') }),
        el('p', { class: 'hint', id: 'version', text: t('version_is', up.mine) }),
        el('div', { class: 'chips' },
          [[true, 'look_on'], [false, 'look_off']].map(([v, word]) => el('button', { class: 'chip' + (up.on === v ? ' on' : ''), 'aria-pressed': String(up.on === v), 'data-look': String(v), text: t(word), onclick: async () => { await set({ updates: v }); up = await launcher.ask('upgrade', 'view'); renderAll(); } })),
          el('button', { class: 'chip', 'data-look': 'now', text: t('look_now'), disabled: !up.on, onclick: async () => { up = await launcher.ask('upgrade', 'look'); renderAll(); if (!up.version) toast(t('latest')); } })),
        el('p', { class: 'hint', text: t('look_hint') }),
      ] : []));
  }

  function renderAll() {
    renderTabs();
    renderShare();
    renderHead();
    renderGrid();
    renderPanel();
  }

  // ---------------------------------------------------------------- keys, and clicks beside things

  addEventListener('keydown', (e) => {
    if (st.active !== 'start') return;
    const typing = e.target instanceof HTMLInputElement;
    if (e.key === 'Escape') {
      if (typing && e.target.id !== 'find' && e.target.id !== 'me') return;
      if (ui.menu || ui.confirming || ui.creating || ui.panel) {
        Object.assign(ui, { menu: null, confirming: null, creating: false, panel: false });
        renderHead();
        renderGrid();
        renderPanel();
      } else if (ui.query) {
        ui.query = '';
        ui.found = null;
        $('find').value = '';
        renderGrid();
      }
      return;
    }
    if (typing) return;
    if (e.key === '/' || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f')) {
      e.preventDefault();
      $('find').focus();
      $('find').select();
      return;
    }
    const cards = [...document.querySelectorAll('.book[data-file]')];
    const at = cards.indexOf(document.activeElement);
    if (/^Arrow/.test(e.key) && cards.length) {
      e.preventDefault();
      if (at < 0) return cards[0].focus();
      const box = (c) => c.getBoundingClientRect();
      const here = box(cards[at]);
      const side = (e.key === 'ArrowRight') !== !!W.rtl ? 1 : -1;
      let to = at;
      if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') to = Math.max(0, Math.min(cards.length - 1, at + side));
      else {
        const down = e.key === 'ArrowDown';
        const rows = cards.map((c, i) => [i, box(c)]).filter(([, r]) => (down ? r.top > here.top + 4 : r.top < here.top - 4));
        if (rows.length) {
          const row = down ? Math.min(...rows.map(([, r]) => r.top)) : Math.max(...rows.map(([, r]) => r.top));
          to = rows.filter(([, r]) => Math.abs(r.top - row) < 4).sort((a, b) => Math.abs(a[1].left - here.left) - Math.abs(b[1].left - here.left))[0][0];
        }
      }
      cards[to].focus();
      cards[to].scrollIntoView({ block: 'nearest' });
    } else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey && e.key !== ' ' && document.activeElement === document.body) {
      // (letters typed at nothing are a search)
      $('find').focus();
    }
  });
  addEventListener('click', (e) => {
    let again = false;
    if (ui.menu && !e.target.closest('.menu, .more')) { ui.menu = null; again = true; }
    if (ui.panel && !e.target.closest('#panel, #more')) { ui.panel = false; renderHead(); renderPanel(); }
    if (again) renderGrid();
  });

  // ---------------------------------------------------------------- what the program around this page says

  launcher.on('state', (s) => {
    const was = !!(st && st.share);
    st = s;
    renderTabs();
    renderShare();
    // (something was shared with the app: whatever was open on the overview makes way for the question)
    if (!was && s.share) {
      Object.assign(ui, { menu: null, confirming: null, panel: false, renaming: null });
      renderAll();
      $('start').scrollTo({ top: 0 });
    }
  });
  launcher.on('books', (list) => {
    if (JSON.stringify(list) === JSON.stringify(books)) return;
    books = list;
    renderStale();
    // (what was found inside them may have changed with them)
    if (ui.inside && ui.query.trim()) seek();
    // (what is being typed stays where it is)
    if (!ui.renaming && !(ui.creating && document.activeElement && document.activeElement.closest('.new'))) renderGrid();
    else if (ui.creating) {
      const at = document.activeElement, sel = at && at.tagName === 'INPUT' ? [at.selectionStart, at.selectionEnd] : null;
      renderGrid();
      const input = document.querySelector('.new input');
      if (sel && input) { input.focus(); input.setSelectionRange(sel[0], sel[1]); }
    }
  });
  launcher.on('thumb', (file, thumb) => {
    const b = books.find((x) => x.file === file);
    if (!b) return;
    if (b.thumb === thumb) return;
    b.thumb = thumb;
    if (!ui.renaming && !ui.creating) renderGrid();
  });
  launcher.on('toast', (key, arg) => toast(t(key, arg)));
  launcher.on('update', (v) => { up = v; renderNews(); });
  launcher.on('new', () => beginNew());
  // (on a phone the folder can be taken from the app, in the settings of the phone: then it is asked for anew)
  launcher.on('folder', (dir, k) => { settings.dir = dir; kinds = k; renderAll(); });
  // (the way back, on a phone: what is open on the overview is closed; with nothing open, the app is left)
  launcher.on('back', () => {
    if (ui.menu || ui.confirming || ui.creating || ui.panel || ui.renaming) {
      Object.assign(ui, { menu: null, confirming: null, creating: false, panel: false, renaming: null });
      renderAll();
    } else if (st && st.share) launcher.ask('shareDrop');
    else launcher.ask('leave');
  });

  speak();
  fibres();
  renderAll();
  requestAnimationFrame(() => launcher.ask('ready'));
})();
