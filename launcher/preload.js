'use strict';
// What the overview may ask of the program around it - these things, and no others.
const { contextBridge, ipcRenderer } = require('electron');

const ASKS = ['boot', 'ready', 'books', 'open', 'search', 'select', 'close', 'answer', 'create', 'rename', 'duplicate', 'trash', 'reveal', 'color', 'template', 'takeIn', 'folder', 'set', 'update', 'upgrade', 'undock',
  // (asked by the strip over a notebook in a window of its own: own.js)
  'own-boot', 'own-dock', 'own-close', 'own-answer'];
const TOLD = ['state', 'books', 'thumb', 'toast', 'new', 'update'];

contextBridge.exposeInMainWorld('launcher', {
  ask: (what, ...args) => (ASKS.includes(what) ? ipcRenderer.invoke(what, ...args) : Promise.reject(new Error('no such thing: ' + what))),
  on: (what, f) => { if (TOLD.includes(what)) ipcRenderer.on(what, (_e, ...args) => f(...args)); },
});
