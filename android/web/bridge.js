'use strict';
// What the overview may ask of the app around it - these things, and no others.
// (On a computer launcher/preload.js is this; the overview itself is the same file.)
(() => {
  const host = window.KubushkaHost;
  const ASKS = ['boot', 'ready', 'books', 'open', 'search', 'select', 'close', 'answer', 'create', 'rename', 'duplicate', 'trash', 'reveal', 'color', 'template', 'takeIn', 'folder', 'set', 'update', 'upgrade', 'layout', 'leave', 'openElsewhere', 'forget', 'shareInto', 'shareDrop'];
  const TOLD = ['state', 'books', 'thumb', 'toast', 'new', 'update', 'back', 'folder'];
  const waiting = new Map(), heard = new Map();
  let n = 0;

  Object.defineProperty(window, 'launcher', { value: Object.freeze({
    ask: (what, ...args) => (ASKS.includes(what)
      ? new Promise((done) => { const id = ++n; waiting.set(id, done); host.ask(id, what, JSON.stringify(args)); })
      : Promise.reject(new Error('no such thing: ' + what))),
    on: (what, f) => { if (TOLD.includes(what)) heard.set(what, [...(heard.get(what) || []), f]); },
  }) });

  // what the app says: the answer to a question, or something nobody asked for
  Object.defineProperty(window, '__kubushka', { value: Object.freeze({
    answer(id, value) {
      const done = waiting.get(id);
      waiting.delete(id);
      if (done) done(value);
    },
    told(what, args) {
      for (const f of heard.get(what) || []) f(...args);
    },
  }) });
})();
