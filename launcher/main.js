'use strict';
// Kubushka's launcher: one window, a slim strip of tabs, and nothing else of a
// browser. The first tab is an overview of the notebooks in a folder; every
// other tab is a notebook.
//
// A notebook is a page that saves itself by sending itself back to where it
// came from (see "Saving" in web/boot.js). So each notebook is given an address
// of its own - http://<id>.kubushka.localhost/<its file's name> - that leads to no
// network at all: whatever is asked of such an address is answered here, from
// the file on the disk, and what a notebook sends back is written to that file.
// Notebooks need not know they are in a launcher, and old ones work as new ones do.

const { app, BrowserWindow, WebContentsView, ipcMain, shell, dialog, nativeTheme, session, net, Menu } = require('electron');
const path = require('path');
const { pathToFileURL } = require('node:url');
const fs = require('fs');
const fsp = fs.promises;
const crypto = require('crypto');
const { Library, inspect, writeAtomic } = require('./library');
const { CODES, langFor } = require('./words');
const { Updater } = require('./update');

app.setName('Kubushka');
if (process.env.KUBUSHKA_USER_DATA) app.setPath('userData', process.env.KUBUSHKA_USER_DATA);
if (!app.requestSingleInstanceLock()) app.quit();
// (no menus: they are of no use here, and without them the program starts sooner)
Menu.setApplicationMenu(null);

const HOST = '.kubushka.localhost';
const HTML = 'text/html; charset=utf-8';
const STRIP = 38, BAR = 48;
const PAPER = { light: '#ebe5d3', dark: '#24272f' };
const dataDir = app.getPath('userData');
const settingsFile = path.join(dataDir, 'settings.json');

// ---------------------------------------------------------------- what is kept between sittings

let settings = { lang: '', paper: 'device', me: '', dir: '', sort: 'recent', bounds: null, updates: true, update: {}, auto: false };
try { Object.assign(settings, JSON.parse(fs.readFileSync(settingsFile, 'utf8'))); } catch (_) { /* the first sitting */ }
if (!['device', 'light', 'dark'].includes(settings.paper)) settings.paper = 'device';
if (!CODES.includes(settings.lang)) settings.lang = '';
if (!settings.update || typeof settings.update !== 'object') settings.update = {};
const keepSettings = () => {
  try {
    fs.mkdirSync(dataDir, { recursive: true });
    fs.writeFileSync(settingsFile, JSON.stringify(settings));
  } catch (_) { /* then they hold for this sitting */ }
};
// (the language that was chosen; before any was, the one the computer speaks - or KUBUSHKA_LANG)
const lang = () => settings.lang || langFor(process.env.KUBUSHKA_LANG || app.getLocale());
const libraryDir = () => {
  if (settings.dir || process.env.KUBUSHKA_LIBRARY) return settings.dir || process.env.KUBUSHKA_LIBRARY;
  // (the folder from the time when the program was called Alea stays the folder, as long as there is no new one)
  const docs = app.getPath('documents'), now = path.join(docs, 'Kubushka'), once = path.join(docs, 'Alea');
  return !fs.existsSync(now) && fs.existsSync(once) ? once : now;
};
nativeTheme.themeSource = settings.paper === 'device' ? 'system' : settings.paper;
const paper = () => (nativeTheme.shouldUseDarkColors ? PAPER.dark : PAPER.light);

function templates() {
  // (given by name; beside the program, where an installed one has them; in this folder; or where they are built)
  const roots = [process.env.KUBUSHKA_TEMPLATES, process.resourcesPath && path.join(process.resourcesPath, 'templates'), path.join(__dirname, 'templates'), path.join(__dirname, '..')].filter(Boolean);
  const find = (name) => roots.map((r) => path.join(r, name)).find((f) => fs.existsSync(f));
  const guide = find('kubushka.html');
  return guide ? { guide } : {};
}

async function toTrash(file) {
  // (a test puts what it deletes where it can look for it)
  if (process.env.KUBUSHKA_TRASH) {
    await fsp.mkdir(process.env.KUBUSHKA_TRASH, { recursive: true });
    await fsp.rename(file, path.join(process.env.KUBUSHKA_TRASH, path.basename(file)));
  } else await shell.trashItem(file);
}

let lib = null;
let listing = null;
function openLibrary() {
  const dir = libraryDir();
  lib = new Library({ dir, dataDir: path.join(dataDir, 'library-' + crypto.createHash('sha1').update(dir).digest('hex').slice(0, 10)), templates: templates(), trash: toTrash });
  // (the thumbnails of every folder lie together: a notebook is known by its number)
  lib.thumbs = path.join(dataDir, 'thumbs');
  fs.mkdirSync(lib.thumbs, { recursive: true });
  listing = lib.list().catch(() => []);
  watch();
}

let watcher = null, rescan = null;
function watch() {
  if (watcher) watcher.close();
  watcher = null;
  try {
    fs.mkdirSync(lib.dir, { recursive: true });
    watcher = fs.watch(lib.dir, () => {
      clearTimeout(rescan);
      rescan = setTimeout(refresh, 250);
    });
  } catch (_) { /* a folder that cannot be watched is read when asked */ }
}

/// A notebook that lies open is told at once when its file is written by somebody
/// else - a program that keeps two folders alike, another window, an editor: the
/// folder it lies in is watched, whatever folder that is. The notebook then looks at
/// its file and takes in what it finds (it also looks by itself now and then: on a
/// folder that lies on another machine nothing may tell of a change). Files are
/// written in more than one way - over themselves, or beside themselves and then
/// renamed - so anything that happens to that name counts.
const seeing = new Map();   // folder -> what watches it
const telling = new Map();  // tab -> the moment it is told
function watchTabs() {
  const dirs = new Set(tabs.map((t) => path.dirname(t.book.path)));
  for (const [dir, w] of seeing) if (!dirs.has(dir)) { w.close(); seeing.delete(dir); }
  for (const dir of dirs) {
    if (seeing.has(dir)) continue;
    try {
      const w = fs.watch(dir, (_, name) => {
        for (const t of tabs) {
          if (path.dirname(t.book.path) !== dir || (name && String(name) !== path.basename(t.book.path))) continue;
          clearTimeout(telling.get(t.key));
          telling.set(t.key, setTimeout(() => { telling.delete(t.key); if (tabs.includes(t) && !t.loading) ask_page(t, LOOK); }, 60));
        }
      });
      w.on('error', () => { w.close(); seeing.delete(dir); });
      seeing.set(dir, w);
    } catch (_) { /* a folder that cannot be watched: the notebook looks by itself */ }
  }
}
async function refresh() {
  listing = lib.list().catch(() => []);
  const books = await listing;
  // (a notebook that is open may have another colour now)
  for (const t of tabs) {
    const b = t.book.lib && books.find((x) => x.file === t.book.file);
    if (b) t.color = b.color;
  }
  tell('books', books);
  tellState();
  return books;
}

// ---------------------------------------------------------------- a later launcher

/// Asks whether there is a later launcher, and fetches it (see update.js). KUBUSHKA_UPDATES
/// names another place to ask - or, as `off`, that nobody is to be asked.
let updater = null;
function startUpdater() {
  // (a way onto the network of its own: it shares nothing with the notebooks, and keeps nothing)
  const ses = session.fromPartition('kubushka-updates');
  ses.setUserAgent('Kubushka-launcher/' + app.getVersion());
  const feed = process.env.KUBUSHKA_UPDATES;
  updater = new Updater({
    version: app.getVersion(), feed: feed && feed !== 'off' ? feed : '',
    env: { platform: process.platform, arch: process.arch, appImage: process.env.APPIMAGE || '' },
    dirs: { data: dataDir, downloads: app.getPath('downloads') },
    fetch: (url, opt) => ses.fetch(url, opt),
    kept: settings.update, keep: keepSettings,
    on: () => settings.updates !== false && feed !== 'off',
    changed: () => tell('update', updater.view()),
    open: (url) => shell.openExternal(url), show: (file) => shell.showItemInFolder(file),
    quit: () => { if (win) win.close(); },
  });
  setTimeout(() => updater.check(), 3000);
  setInterval(() => updater.check(), 3600 * 1000);
}

// ---------------------------------------------------------------- the window and its tabs

let win = null;
/// The notebooks that have an address: by the first part of it.
const books = new Map();
/// The open notebooks, in the order of their tabs.
const tabs = [];
let active = 'start', nextKey = 1, quitting = false, full = false;
/// Notebooks that are not saved, and somebody wants to close them: what is asked, and what comes after.
let ask = null;

const tell = (channel, ...args) => { if (win && !win.isDestroyed()) win.webContents.send(channel, ...args); };
const tabOf = (key) => tabs.find((t) => t.key === key);
const state = () => ({
  tabs: tabs.map((t) => ({ key: t.key, file: t.book.file, name: t.book.file.replace(/\.html?$/i, ''), color: t.color, touched: t.touched, loading: t.loading })),
  active, full,
  ask: ask && { names: ask.keys.map((k) => tabOf(k)).filter(Boolean).map((t) => t.book.file.replace(/\.html?$/i, '')) },
});
const tellState = () => tell('state', state());

function layout() {
  if (!win || win.isDestroyed()) return;
  const [w, h] = win.getContentSize();
  const top = full ? 0 : STRIP + (ask ? BAR : 0);
  for (const t of tabs) t.view.setBounds({ x: 0, y: top, width: w, height: Math.max(0, h - top) });
}

// (a notebook carries the program it was saved with: one from the time when that was called Alea answers to that name)
const BOOK = '(window.kubushka || window.alea)';
const TOUCHED = `(() => { const n = ${BOOK}; return !!(n && n.ex && n.ex.touched && n.ex.touched()); })()`;
const LOCKED = '(() => { try { const p = ' + BOOK + '.probe(); return !!(typeof p === "string" ? JSON.parse(p) : p).locked; } catch (e) { return true; } })()';
const LOOK = `(() => { const n = ${BOOK}; if (n && n.lookAgain) n.lookAgain(); })()`;
// A notebook is told whether it is to save itself, and how long after the last thing written
// (it asks nobody: it reads this where it lies, whenever it gets there)
const AUTO = () => `window.__kubushkaAuto = ${settings.auto === true ? 2000 : 0}, 0`;
const ask_page = (t, code) => (t.view.webContents.isDestroyed() ? Promise.resolve(null) : t.view.webContents.executeJavaScript(code, true).catch(() => null));
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

/// A small picture of a notebook as it is right now, for the overview. Never of one
/// that is under lock: its picture would lie in the open.
async function snap(t) {
  if (!t.book.lib || t.loading || !t.ready) return;
  try {
    // (asked every time, and before anything else: a notebook that was locked a moment ago
    // must lose the picture it has, however lately that was taken)
    const sealed = async () => t.locked || (await ask_page(t, LOCKED)) !== false;
    const file = lib.thumbOf(t.book.id);
    if (await sealed()) {
      t.locked = true;
      await fsp.rm(file, { force: true });
      return;
    }
    if (active !== t.key || Date.now() - t.snapped < 4000 || !win || win.isMinimized()) return;
    t.snapped = Date.now();
    const img = await t.view.webContents.capturePage();
    if (img.isEmpty()) return;
    await writeAtomic(file, img.resize({ width: 720, quality: 'good' }).toJPEG(84));
    // (locked while the picture was being taken: then it is not kept)
    if (await sealed()) {
      t.locked = true;
      await fsp.rm(file, { force: true });
      return;
    }
    tell('thumb', t.book.file, pathToFileURL(file).href + '?' + Date.now());
  } catch (_) { /* no picture, then */ }
}

function select(key) {
  if (key !== 'start' && !tabOf(key)) return;
  const was = tabOf(active);
  if (was && was.key !== key) {
    // (looked at once more, for its picture, before it goes out of sight)
    const leave = was;
    Promise.race([snap(leave), pause(160)]).then(() => { if (active !== leave.key && !leave.view.webContents.isDestroyed()) leave.view.setVisible(false); });
  }
  active = key;
  const t = tabOf(key);
  if (t) {
    win.contentView.addChildView(t.view);
    t.view.setVisible(true);
    t.view.webContents.focus();
  } else win.webContents.focus();
  layout();
  tellState();
}

function addressOf(book, fresh) {
  return 'http://' + book.id + HOST + '/' + encodeURIComponent(book.file) + (fresh ? '?lang=' + lang() : '');
}

function openTab(book, opt = {}) {
  const view = new WebContentsView({
    webPreferences: {
      preload: path.join(__dirname, 'notebook-preload.js'), sandbox: true, contextIsolation: true, nodeIntegration: false, spellcheck: false,
      additionalArguments: ['--kubushka-me=' + encodeURIComponent(settings.me || '')],
    },
  });
  view.setBackgroundColor(paper());
  const t = { key: nextKey++, book, view, color: opt.color || 0, touched: false, loading: true, ready: false, locked: !!opt.locked, snapped: 0 };
  tabs.push(t);
  watchTabs();
  const wc = view.webContents;
  shortcuts(wc);
  wc.setWindowOpenHandler(({ url }) => elsewhere(url, book));
  wc.on('will-navigate', (e, url) => {
    // (a notebook stays what it is: whatever leads away from it opens elsewhere)
    if (url.split(/[?#]/)[0] !== addressOf(book).split('?')[0]) {
      e.preventDefault();
      elsewhere(url, book);
    }
  });
  wc.on('did-finish-load', () => {
    t.loading = false;
    ask_page(t, AUTO());
    tellState();
    setTimeout(() => { t.ready = true; snap(t); }, 1500);
  });
  wc.on('did-fail-load', (_e, code, _d, _u, main) => { if (main && code !== -3) { t.loading = false; tellState(); } });
  wc.on('enter-html-full-screen', () => { full = true; layout(); tellState(); });
  wc.on('leave-html-full-screen', () => { full = false; layout(); tellState(); });
  wc.on('render-process-gone', () => closeTab(t.key, true));
  wc.loadURL(addressOf(book, opt.fresh));
  select(t.key);
  return t;
}

/// Open a notebook of the folder - or go to the tab it is open in.
async function openBook(file) {
  const there = tabs.find((t) => t.book.lib && t.book.file === file);
  if (there) return select(there.key);
  const card = (await listing).find((b) => b.file === file);
  if (!card) return;
  const book = { id: card.id, file, path: lib.full(file), lib: true };
  books.set(book.id, book);
  lib.touchOpened(file);
  openTab(book, { color: card.color, fresh: card.info.fresh, locked: card.info.locked });
}

/// Open a notebook that lies anywhere: one of the folder as such, any other where it lies.
async function openPath(file) {
  const p = path.resolve(file);
  if (path.dirname(p) === lib.dir && (await listing).some((b) => b.file === path.basename(p))) return openBook(path.basename(p));
  let ok = false;
  try { ok = !!inspect(await fsp.readFile(p, 'utf8')); } catch (_) { ok = false; }
  if (!ok) return tell('toast', 'not_notebook', path.basename(p));
  const there = tabs.find((t) => t.book.path === p);
  if (there) return select(there.key);
  const book = { id: 'x' + crypto.createHash('sha1').update(p).digest('hex').slice(0, 11), file: path.basename(p), path: p, lib: false };
  books.set(book.id, book);
  openTab(book);
}

/// Where a link in a notebook leads: another notebook of the folder opens in a tab, a file
/// the notebook carries in a bare window of its own, the web in the reader's browser.
function elsewhere(url, book) {
  let u;
  try { u = new URL(url); } catch (_) { return { action: 'deny' }; }
  if (u.protocol === 'blob:') return { action: 'allow', overrideBrowserWindowOptions: { autoHideMenuBar: true, backgroundColor: paper(), webPreferences: { sandbox: true, contextIsolation: true } } };
  if (u.hostname === book.id + HOST) {
    let name = '';
    try { name = decodeURIComponent(u.pathname.slice(1)); } catch (_) { /* no name */ }
    if (book.lib && name !== book.file && /\.html?$/i.test(name) && !name.includes('/')) openBook(name);
  } else if (['http:', 'https:', 'mailto:'].includes(u.protocol) && !u.hostname.endsWith(HOST)) shell.openExternal(u.href);
  return { action: 'deny' };
}

// Is nothing unsaved in it? (A notebook that saves itself is saved for that: nobody is asked.)
async function settled(t) {
  if ((await ask_page(t, TOUCHED)) !== true) return true;
  return settings.auto === true && (await saveTab(t));
}

async function saveTab(t) {
  await ask_page(t, BOOK + '.save()');
  for (let i = 0; i < 100; i++) {
    if ((await ask_page(t, TOUCHED)) === false) { t.touched = false; return true; }
    await pause(100);
  }
  return false;
}

function dropTab(t) {
  const i = tabs.indexOf(t);
  if (i < 0) return;
  tabs.splice(i, 1);
  watchTabs();
  if (ask) ask.keys = ask.keys.filter((k) => k !== t.key);
  try { win.contentView.removeChildView(t.view); } catch (_) { /* the window is gone already */ }
  if (!t.view.webContents.isDestroyed()) t.view.webContents.close({ waitForBeforeUnload: false });
  if (!tabs.some((x) => x.book.id === t.book.id)) books.delete(t.book.id);
  if (active === t.key) {
    active = 'start';
    const next = tabs[i] || tabs[i - 1];
    if (next) select(next.key);
    else win.webContents.focus();
  }
  if (full && !tabs.length) full = false;
  layout();
  tellState();
}

async function closeTab(key, sure) {
  const t = tabOf(key);
  if (!t) return;
  if (!sure && !(await settled(t))) {
    t.touched = true;
    ask = { keys: [t.key], then: null };
    select(t.key);
    return;
  }
  if (active === t.key) await Promise.race([snap(t), pause(160)]);
  dropTab(t);
}

async function answer(what) {
  if (!ask) return;
  const { keys, then } = ask;
  if (what === 'stay') {
    // (whoever stays is not begun anew when they leave later on)
    if (updater) updater.after = false;
    ask = null;
    layout();
    return tellState();
  }
  for (const k of keys) {
    const t = tabOf(k);
    if (!t) continue;
    if (what === 'save' && !(await saveTab(t))) {
      tell('toast', 'not_saved', t.book.file.replace(/\.html?$/i, ''));
      ask = null;
      layout();
      select(t.key);
      return;
    }
    // (closed without saving, a notebook keeps what was written as a draft, as it does in a browser:
    // it is told that it is being left, and given a moment for it)
    if (what !== 'save') await Promise.race([ask_page(t, 'dispatchEvent(new Event("pagehide")), 0').then(() => pause(t.locked ? 250 : 0)), pause(2000)]);
    dropTab(t);
  }
  ask = null;
  layout();
  tellState();
  if (then === 'quit') {
    quitting = true;
    win.close();
  }
}

function shortcuts(wc) {
  wc.on('before-input-event', (e, k) => {
    if (k.type !== 'keyDown') return;
    const mod = (k.control || k.meta) && !k.alt;
    const order = ['start', ...tabs.map((t) => t.key)];
    const step = (by) => select(order[(order.indexOf(active) + by + order.length) % order.length]);
    let done = true;
    if (k.key === 'F11') win.setFullScreen(!win.isFullScreen());
    else if (!mod) done = false;
    else if (k.key === 'Tab' || k.key === 'PageDown' || k.key === 'PageUp') step(k.shift || k.key === 'PageUp' ? -1 : 1);
    else if (k.shift) done = process.env.KUBUSHKA_DEV && k.key.toLowerCase() === 'i' ? (wc.openDevTools({ mode: 'detach' }), true) : false;
    else if (k.key.toLowerCase() === 'w') { if (active !== 'start') closeTab(active); }
    else if (k.key.toLowerCase() === 't') select('start');
    else if (k.key.toLowerCase() === 'n') { select('start'); tell('new'); }
    else if (k.key.toLowerCase() === 'q') win.close();
    else if (/^[1-9]$/.test(k.key)) { if (order[+k.key - 1] !== undefined) select(order[+k.key - 1]); }
    else done = false;
    if (done) e.preventDefault();
  });
}

function tiling() {
  const desk = [process.env.XDG_CURRENT_DESKTOP, process.env.XDG_SESSION_DESKTOP, process.env.DESKTOP_SESSION].join(' ').toLowerCase();
  return /hyprland|sway|i3|niri|river|bspwm|awesome|qtile|dwm|xmonad/.test(desk);
}

function createWindow() {
  const b = settings.bounds || {};
  const mac = process.platform === 'darwin', windows = process.platform === 'win32';
  win = new BrowserWindow({
    width: b.width || 1280, height: b.height || 860, minWidth: 420, minHeight: 320,
    title: 'Kubushka', backgroundColor: paper(), show: true, autoHideMenuBar: true,
    icon: path.join(__dirname, 'icon.png'),
    // (where windows are laid out as tiles there is nothing to drag a frame for)
    frame: mac || windows ? true : !tiling(),
    ...(mac ? { titleBarStyle: 'hiddenInset' } : {}),
    ...(windows ? { titleBarStyle: 'hidden', titleBarOverlay: { color: paper(), symbolColor: nativeTheme.shouldUseDarkColors ? '#f1e6cd' : '#18203e', height: STRIP } } : {}),
    webPreferences: { preload: path.join(__dirname, 'preload.js'), sandbox: true, contextIsolation: true, nodeIntegration: false, spellcheck: false },
  });
  if (b.maximized) win.maximize();
  shortcuts(win.webContents);
  win.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  win.webContents.on('will-navigate', (e) => e.preventDefault());
  win.loadFile(path.join(__dirname, 'shell.html'));
  win.on('resize', layout);
  win.on('enter-full-screen', layout);
  win.on('leave-full-screen', layout);
  win.on('close', (e) => {
    if (quitting) return;
    e.preventDefault();
    // (asked of the notebooks themselves, now: what was last heard of them may be a moment old)
    Promise.all(tabs.map(async (t) => ((await settled(t)) ? null : t))).then((dirty) => {
      dirty = dirty.filter(Boolean);
      if (dirty.length) {
        for (const t of dirty) t.touched = true;
        ask = { keys: dirty.map((t) => t.key), then: 'quit' };
        if (!dirty.some((t) => t.key === active)) select(dirty[0].key);
        layout();
        tellState();
        return;
      }
      if (!win.isFullScreen()) settings.bounds = { ...win.getNormalBounds(), maximized: win.isMaximized() };
      keepSettings();
      quitting = true;
      win.close();
    });
  });
  win.on('closed', () => { win = null; });
  nativeTheme.on('updated', () => {
    if (!win || win.isDestroyed()) return;
    win.setBackgroundColor(paper());
    for (const t of tabs) t.view.setBackgroundColor(paper());
    // (on Windows the buttons of the window are drawn into the strip, in its colours)
    if (process.platform === 'win32') try { win.setTitleBarOverlay({ color: paper(), symbolColor: nativeTheme.shouldUseDarkColors ? '#f1e6cd' : '#18203e' }); } catch (_) { /* a window without them */ }
  });
}

// ---------------------------------------------------------------- the addresses of the notebooks

/// Who may ask for a notebook's file, to read it or to write it: the tab it is
/// open in, and in that tab the notebook itself - not another notebook, not a
/// page somebody put into a frame, not anything else that runs in this program.
/// (The browser's own rule about addresses says the same; this does not rely on it.)
function guard(d) {
  try {
    const u = new URL(d.url);
    const t = tabs.find((x) => !x.view.webContents.isDestroyed() && x.view.webContents.id === d.webContentsId);
    if (!t || u.hostname !== t.book.id + HOST) return false;
    if (d.resourceType === 'mainFrame') return d.method === 'GET';
    return !!d.frame && d.frame === t.view.webContents.mainFrame && d.frame.origin === 'http://' + u.hostname;
  } catch (_) {
    return false;
  }
}

async function serve(request) {
  const u = new URL(request.url);
  if (!u.hostname.endsWith(HOST)) return net.fetch(request, { bypassCustomProtocolHandlers: true });
  const no = (status) => new Response(null, { status });
  const book = books.get(u.hostname.slice(0, -HOST.length));
  let name = null;
  try { name = decodeURIComponent(u.pathname.slice(1)); } catch (_) { /* not a name */ }
  if (!book || name !== book.file) return no(404);
  // (who is asking was looked at before the question came this far: see `guard`)
  const mark = (st) => '"' + Math.round(st.mtimeMs).toString(36) + '-' + st.size.toString(36) + '"';
  try {
    switch (request.method) {
      case 'OPTIONS':
        return new Response(null, { status: 204, headers: { Allow: 'GET, HEAD, PUT, OPTIONS' } });
      case 'HEAD':
        return new Response(null, { status: 200, headers: { ETag: mark(await fsp.stat(book.path)), 'Content-Type': HTML, 'Cache-Control': 'no-store' } });
      case 'GET': {
        // (the mark is that of the file that is read - or of an earlier one, if it is
        // written meanwhile: never of a later one than what the notebook is given)
        const fh = await fsp.open(book.path, 'r');
        try {
          const tag = mark(await fh.stat());
          return new Response(await fh.readFile(), { status: 200, headers: { ETag: tag, 'Content-Type': HTML, 'Cache-Control': 'no-store' } });
        } finally { await fh.close(); }
      }
      case 'PUT': {
        // (not over what somebody else has written there meanwhile: the notebook reads that, and takes it in)
        const wish = request.headers.get('if-match');
        let now = null;
        try { now = mark(await fsp.stat(book.path)); } catch (_) { /* the file is gone: it is written anew */ }
        if (wish && now && wish !== now) return no(412);
        const body = Buffer.from(await request.arrayBuffer());
        if (!inspect(body.toString('utf8'))) return no(422);
        await writeAtomic(book.path, body);
        return new Response(null, { status: 204, headers: { ETag: mark(await fsp.stat(book.path)) } });
      }
      default:
        return no(405);
    }
  } catch (e) {
    return no(e && e.code === 'ENOENT' ? 404 : 500);
  }
}

// ---------------------------------------------------------------- what the overview asks for

const fromShell = (e) => win && e.sender === win.webContents;
const handle = (name, f) => ipcMain.handle(name, async (e, ...args) => {
  if (!fromShell(e)) throw new Error('not from here');
  try {
    return await f(...args);
  } catch (err) {
    return { error: /^(exists|bad_name|bad_kind|not_a_notebook)$/.test(err && err.message) ? err.message : err && err.code === 'EEXIST' ? 'exists' : 'failed', detail: String((err && err.message) || err) };
  }
});

handle('boot', async () => ({
  settings: { ...settings, lang: lang(), dir: lib.dir }, books: await listing, state: state(), kinds: lib.templates.guide ? ['guide', 'blank'] : [],
  frameless: process.platform === 'linux' && tiling(), platform: process.platform, update: updater ? updater.view() : null,
}));
handle('ready', () => {
  if (process.env.KUBUSHKA_TIMING) console.log('kubushka: overview shown ' + Math.round(process.uptime() * 1000) + ' ms after the program was started');
});
handle('books', () => refresh());
handle('open', (file) => openBook(String(file)));
handle('select', (key) => select(key === 'start' ? 'start' : +key));
handle('close', (key) => closeTab(+key));
handle('answer', (what) => answer(String(what)));
handle('create', async (wish) => {
  const file = await lib.create({ name: wish.name, kind: String(wish.kind), color: wish.color | 0, from: wish.from });
  await refresh();
  await openBook(file);
  return { file };
});
handle('rename', async (file, name) => {
  const open = tabs.filter((t) => t.book.lib && t.book.file === file);
  for (const t of open) if (!(await settled(t))) return { error: 'unsaved' };
  const to = await lib.rename(String(file), name);
  // (its address has its name in it: it is opened again under the new one)
  const at = open.length ? tabs.indexOf(open[0]) : -1, front = open.some((t) => t.key === active);
  for (const t of open) dropTab(t);
  await refresh();
  if (at >= 0) {
    const was = active;
    await openBook(to);
    const t = tabs.pop();
    tabs.splice(Math.min(at, tabs.length), 0, t);
    if (!front) select(was);
    else tellState();
  }
  return { file: to };
});
handle('duplicate', async (file) => {
  const to = await lib.duplicate(String(file));
  await refresh();
  return { file: to };
});
handle('trash', async (file) => {
  for (const t of tabs.filter((x) => x.book.lib && x.book.file === file)) dropTab(t);
  await lib.remove(String(file));
  await refresh();
  return {};
});
/// The launcher's own program around the notes of a notebook that has an older one.
handle('update', async (file) => {
  file = String(file);
  const open = tabs.filter((t) => t.book.lib && t.book.file === file);
  for (const t of open) if (!(await settled(t))) return { error: 'unsaved' };
  await lib.update(file);
  // (where it is open, it is read again: it is another program now)
  for (const t of open) if (!t.view.webContents.isDestroyed()) { t.loading = true; t.ready = false; t.view.webContents.reload(); }
  await refresh();
  return { file };
});
/// What the overview asks about a later launcher.
handle('upgrade', async (what) => {
  if (!updater) return null;
  if (what === 'look') await updater.check(true);
  else if (what === 'get') updater.get();
  else if (what === 'apply') updater.apply();
  else if (what === 'page') updater.page();
  else if (what === 'skip') updater.skip();
  return updater.view();
});
handle('reveal', (file) => shell.showItemInFolder(lib.full(String(file))));
handle('template', async (file, on) => {
  lib.setTemplate(String(file), !!on);
  await refresh();
});
handle('color', async (file, c) => {
  lib.setColor(String(file), c | 0);
  await refresh();
});
handle('takeIn', async () => {
  const r = await dialog.showOpenDialog(win, { properties: ['openFile', 'multiSelections'], filters: [{ name: 'Kubushka', extensions: ['html', 'htm'] }] });
  if (r.canceled || !r.filePaths.length) return { taken: [], refused: [] };
  const got = await lib.takeIn(r.filePaths);
  await refresh();
  return got;
});
handle('folder', async () => {
  const r = await dialog.showOpenDialog(win, { defaultPath: lib.dir, properties: ['openDirectory', 'createDirectory'] });
  if (r.canceled || !r.filePaths.length) return { dir: lib.dir };
  settings.dir = r.filePaths[0];
  keepSettings();
  lib.keepNow();
  // (notebooks that are open stay open, as what they now are: notebooks that lie elsewhere)
  for (const t of tabs) t.book.lib = false;
  openLibrary();
  await refresh();
  return { dir: lib.dir };
});
handle('set', (wish) => {
  if (typeof wish.lang === 'string' && CODES.includes(wish.lang)) settings.lang = wish.lang;
  if (['device', 'light', 'dark'].includes(wish.paper)) {
    settings.paper = wish.paper;
    nativeTheme.themeSource = wish.paper === 'device' ? 'system' : wish.paper;
  }
  if (typeof wish.me === 'string') settings.me = wish.me.split(/\s+/).filter(Boolean).join(' ').slice(0, 60);
  if (['recent', 'name'].includes(wish.sort)) settings.sort = wish.sort;
  if (typeof wish.auto === 'boolean') {
    settings.auto = wish.auto;
    for (const t of tabs) if (!t.loading) ask_page(t, AUTO());
  }
  if (typeof wish.updates === 'boolean') {
    settings.updates = wish.updates;
    if (updater) { tell('update', updater.view()); if (wish.updates) updater.check(); }
  }
  keepSettings();
  return { ...settings, lang: lang(), dir: lib.dir };
});

// ---------------------------------------------------------------- beginning and end

const filesIn = (argv) => argv.slice(1).filter((a) => !a.startsWith('-') && /\.html?$/i.test(a) && fs.existsSync(a));

openLibrary();
app.whenReady().then(() => {
  const ses = session.defaultSession;
  ses.protocol.handle('http', serve);
  ses.webRequest.onBeforeRequest({ urls: ['http://*' + HOST + '/*'] }, (d, done) => {
    const ok = guard(d);
    if (process.env.KUBUSHKA_TRACE) console.log('kubushka: ' + (ok ? 'answered' : 'refused') + ' ' + d.method + ' ' + d.url + ' (' + d.resourceType + ', from ' + (d.frame ? d.frame.origin : 'nowhere') + ')');
    done({ cancel: !ok });
  });
  // What a notebook may ask of the computer: to hear (for recordings), the clipboard, the whole screen.
  const mine = (wc) => !!wc && tabs.some((t) => t.view.webContents === wc);
  const may = (wc, permission, details) => mine(wc) && (['clipboard-read', 'clipboard-sanitized-write', 'fullscreen'].includes(permission) || (permission === 'media' && !((details && details.mediaTypes) || []).includes('video')));
  ses.setPermissionRequestHandler((wc, permission, done, details) => done(may(wc, permission, details)));
  ses.setPermissionCheckHandler((wc, permission, _origin, details) => may(wc, permission, details && details.mediaType ? { mediaTypes: [details.mediaType] } : details));
  createWindow();
  startUpdater();
  for (const f of [...filesIn(process.argv), ...announced.splice(0)]) openPath(f);
  // every second or so, each open notebook is asked whether it holds what is not saved
  setInterval(async () => {
    let changed = false;
    for (const t of [...tabs]) {
      if (t.loading) continue;
      const v = (await ask_page(t, TOUCHED)) === true;
      if (v !== t.touched) { t.touched = v; changed = true; }
    }
    if (changed) tellState();
  }, 1200);
});
// (on a Mac a file that is opened with the program is not named on its command line: it is announced)
const announced = [];
app.on('open-file', (e, file) => {
  e.preventDefault();
  if (win) openPath(file);
  else announced.push(file);
});
app.on('second-instance', (_e, argv, cwd) => {
  if (!win) return;
  if (win.isMinimized()) win.restore();
  win.focus();
  for (const f of filesIn(argv)) openPath(path.resolve(cwd, f));
});
app.on('window-all-closed', () => {
  if (lib) lib.keepNow();
  if (updater) updater.leaving();
  app.quit();
});
