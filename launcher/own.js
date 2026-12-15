'use strict';
// The strip over a notebook that has a window of its own: what it is called, whether
// it is saved, the way back among the tabs of the launcher - and the question that is
// asked when it is closed unsaved. Nothing else: the notebook lies beneath.

(async () => {
  const $ = (id) => document.getElementById(id);
  const el = (tag, props, ...kids) => {
    const e = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (k === 'class') e.className = v;
      else if (k === 'text') e.textContent = v;
      else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
      else e.setAttribute(k, v);
    }
    for (const kid of kids) if (kid) e.append(kid);
    return e;
  };
  const sign = (d) => document.createRange().createContextualFragment(`<svg viewBox="0 0 16 16" aria-hidden="true"><path d="${d}" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" stroke-linecap="round"/></svg>`).firstChild;
  const boot = await launcher.ask('own-boot');
  const W = WORDS[boot.lang] || WORDS.en;
  const t = (k, v) => (W[k] ?? WORDS.en[k]).replace('{}', v ?? '');
  document.documentElement.lang = boot.lang;
  document.documentElement.dir = W.rtl ? 'rtl' : 'ltr';

  function render({ tab, full, ask }) {
    document.title = tab.name + ' — Kubushka';
    $('strip').className = [boot.frameless ? 'frameless' : '', boot.platform === 'darwin' ? 'mac' : '', boot.platform === 'win32' ? 'windows' : '', full ? 'full' : ''].join(' ').trim();
    $('tabs').replaceChildren(el('div', { class: 'tab' + (tab.loading ? ' loading' : ''), 'aria-selected': 'true', title: tab.name },
      tab.color ? el('span', { class: 'dot c' + tab.color }) : null,
      el('span', { class: 'name', text: tab.name }),
      tab.touched ? el('span', { class: 'unsaved', title: t('unsaved', tab.name) }) : null,
      // (an arrow back up into the strip it came from)
      el('button', { class: 'apart', 'aria-label': t('dock') + ': ' + tab.name, title: t('dock'), onclick: () => launcher.ask('own-dock') }, sign('M2.5 2.5h11M8 13.5V6M4.8 9 8 5.8 11.2 9')),
      el('button', { class: 'x', 'aria-label': t('close') + ': ' + tab.name, title: t('close'), text: '×', onclick: () => launcher.ask('own-close') })));
    for (const d of document.querySelectorAll('.dot')) d.style.background = 'rgb(var(--c))';
    const bar = $('bar'), was = bar.hidden;
    bar.hidden = !ask;
    if (!ask) return;
    const say = (key, what, on) => el('button', { class: 'chip' + (on ? ' on' : ''), text: t(key), onclick: () => launcher.ask('own-answer', what) });
    if (was) bar.replaceChildren(el('b', { text: t('unsaved', tab.name) }), el('i', { text: t('draft_hint') }), say('save', 'save', true), say('close_anyway', 'discard'), say('stay', 'stay'));
    if (was) bar.querySelector('button').focus();
  }
  launcher.on('state', render);
  let timer = 0;
  launcher.on('toast', (key, arg) => {
    const box = $('toast');
    box.textContent = t(key, arg);
    box.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { box.hidden = true; }, 4200);
  });
  render(boot.state);
})();
