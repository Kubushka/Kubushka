// The launcher, started for real and driven from outside: node launcher/test.mjs
//
// It runs on a display of its own that nobody sees (Xvfb), with a folder of
// notebooks, a place for its settings and a trash that are made for the test
// and thrown away after it - nothing of the reader's own is touched. It needs
// Xvfb, an Electron (ELECTRON=/path, or electron/electron43 … on the PATH), the
// built notebooks beside this folder (./build.sh), and ImageMagick if pictures
// of the whole window are wanted (SHOTS=dir).

import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, copyFileSync, existsSync, readFileSync, writeFileSync, readdirSync, rmSync, statSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const electron = [process.env.ELECTRON, join(here, 'node_modules/.bin/electron'), 'electron', 'electron43', 'electron42', 'electron41', 'electron40']
  .find((e) => e && spawnSync('sh', ['-c', `command -v "${e}"`]).status === 0);
// (KUBUSHKA_APP=/path/to/the/program tests one that was packaged - dist/linux-unpacked/kubushka - instead of this folder)
const packaged = process.env.KUBUSHKA_APP ? resolve(process.env.KUBUSHKA_APP) : null;
if (!electron && !packaged) { console.error('no Electron found'); process.exit(2); }
for (const f of ['kubushka.html']) if (!existsSync(join(root, f))) { console.error(`${f} is missing: run ./build.sh first`); process.exit(2); }

const tmp = mkdtempSync(join(tmpdir(), 'kubushka-'));
const dirs = { data: join(tmp, 'data'), lib: join(tmp, 'notebooks'), trash: join(tmp, 'trash'), else: join(tmp, 'elsewhere') };
for (const d of Object.values(dirs)) mkdirSync(d, { recursive: true });
const shots = process.env.SHOTS ? resolve(process.env.SHOTS) : null;
if (shots) mkdirSync(shots, { recursive: true });

const freePort = () => new Promise((res) => { const s = createServer(); s.listen(0, '127.0.0.1', () => { const p = s.address().port; s.close(() => res(p)); }); });
const sha = (file) => createHash('sha1').update(readFileSync(file)).digest('hex');

// ---------------------------------------------------------------- a display nobody sees
let display = null, xvfb = null;
for (let n = 90; n < 100 && !display; n++) {
  if (existsSync(`/tmp/.X11-unix/X${n}`)) continue;
  const p = spawn('Xvfb', [`:${n}`, '-screen', '0', '1280x860x24', '-nolisten', 'tcp'], { stdio: 'ignore' });
  await sleep(400);
  if (p.exitCode === null) { display = `:${n}`; xvfb = p; }
}
if (!display) { console.error('no Xvfb'); process.exit(2); }

const env = { ...process.env, TMPDIR: tmp, DISPLAY: display, XDG_SESSION_TYPE: 'x11', XDG_CURRENT_DESKTOP: 'Hyprland', KUBUSHKA_USER_DATA: dirs.data, KUBUSHKA_LIBRARY: dirs.lib, KUBUSHKA_TRASH: dirs.trash, KUBUSHKA_LANG: 'en', KUBUSHKA_TIMING: '1', KUBUSHKA_TRACE: '1' };
delete env.WAYLAND_DISPLAY;
delete env.ELECTRON_OZONE_PLATFORM_HINT;
const port = await freePort(), mainPort = await freePort();
let out = '';
const children = [];
function start(args = []) {
  const p = spawn(packaged || electron, [...(packaged ? [] : [here]), '--ozone-platform=x11', '--force-device-scale-factor=1', '--remote-debugging-port=' + port, ...(children.length ? [] : ['--inspect=127.0.0.1:' + mainPort]), '--kubushka-launcher-test', ...args], { env, stdio: ['ignore', 'pipe', 'pipe'] });
  p.stdout.on('data', (d) => { out += d; });
  p.stderr.on('data', (d) => { out += d; });
  children.push(p);
  return p;
}

// ---------------------------------------------------------------- the DevTools protocol, as much of it as is needed
const targets = async () => { try { return await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); } catch { return []; } };
async function attach(target) {
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
  let id = 0;
  const waits = new Map();
  ws.onmessage = (e) => { const m = JSON.parse(e.data); const w = waits.get(m.id); if (w) { waits.delete(m.id); m.error ? w.rej(new Error(m.error.message)) : w.res(m.result); } };
  const send = (method, params = {}) => new Promise((res, rej) => { const i = ++id; const late = setTimeout(() => { waits.delete(i); rej(new Error('no answer to ' + method + ' ' + JSON.stringify(params).slice(0, 160))); }, 20000); waits.set(i, { res: (v) => { clearTimeout(late); res(v); }, rej: (e) => { clearTimeout(late); rej(e); } }); ws.send(JSON.stringify({ id: i, method, params })); });
  const page = {
    target, send,
    async ev(expression) {
      const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true, userGesture: true, includeCommandLineAPI: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
      return r.result.value;
    },
    async click(x, y) {
      for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', buttons: type === 'mousePressed' ? 1 : 0, clickCount: 1 });
      await sleep(60);
    },
    /// Click the middle of the first thing a selector finds (or of the one that says `words`).
    async press(selector, words) {
      const at = await page.ev(`(() => { const all = [...document.querySelectorAll(${JSON.stringify(selector)})]; const e = ${words === undefined ? 'all[0]' : `all.find((x) => x.textContent.trim() === ${JSON.stringify(words)})`}; if (!e) return null; e.scrollIntoView({ block: 'nearest' }); const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
      if (!at) throw new Error(`nothing to press: ${selector} ${words || ''}`);
      await page.click(at[0], at[1]);
    },
    async type(text) { await send('Input.insertText', { text }); await sleep(60); },
    async key(key, mod = 0) {
      const vk = { Enter: 13, Escape: 27, Tab: 9, Delete: 46, F2: 113, ArrowUp: 38, ArrowDown: 40, ArrowLeft: 37, ArrowRight: 39 }[key] ?? key.toUpperCase().charCodeAt(0);
      const base = { key, code: key.length === 1 ? 'Key' + key.toUpperCase() : key, windowsVirtualKeyCode: vk, modifiers: mod };
      await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...base });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
      await sleep(80);
    },
    async shot(name) { if (shots) writeFileSync(join(shots, name), Buffer.from((await send('Page.captureScreenshot', { format: 'png' })).data, 'base64')); },
    close() { try { ws.close(); } catch { /* gone */ } },
  };
  return page;
}
const until = async (f, ms = 8000) => { for (let i = 0; i < ms / 100; i++) { try { const v = await f(); if (v) return v; } catch { /* not yet */ } await sleep(100); } return null; };
/// The whole window as the display shows it: the strip of tabs and the notebook under it.
const windowShot = (name) => { if (shots) spawnSync('magick', ['import', '-display', display, '-window', 'root', join(shots, name)], { env }); };
/// The page of an open notebook, by the name of its file.
const book = async (name) => {
  const t = await until(async () => (await targets()).find((x) => x.type === 'page' && x.url.includes('.kubushka.localhost/' + encodeURIComponent(name))));
  return t ? attach(t) : null;
};
const CTRL = 2;
/// A key of the launcher's own (Ctrl+T, Ctrl+W …), pressed while a page has the keyboard. Keys that the
/// protocol above makes up never pass the place where the launcher listens for them; these are sent
/// by the program itself, the way the keyboard's are.
let main = null;
const hot = async (pg, keyCode, ...modifiers) => {
  const r = await main.ev(`(() => { const { webContents } = require('electron'); const wc = webContents.getAllWebContents().find((w) => w.getURL().split('?')[0] === ${JSON.stringify(pg.target.url.split('?')[0])}); if (!wc) return 'no such page'; for (const type of ['keyDown', 'keyUp']) wc.sendInputEvent({ type, keyCode: ${JSON.stringify(keyCode)}, modifiers: ${JSON.stringify(modifiers.length ? modifiers : ['control'])} }); return 'sent'; })()`);
  if (r !== 'sent') throw new Error('key not sent: ' + r);
  await sleep(120);
};

let failures = 0, done = 0;
const check = (name, ok, detail = '') => { done++; if (!ok) failures++; console.log(`${ok ? '  ok  ' : 'FAILED'} ${name}${ok || !detail ? '' : ' — ' + detail}`); };

let shell = null;
try {
  // -- what reads the files, without a window: what is a notebook, and what a name may be
  const { createRequire } = await import('node:module');
  const { inspect, cleanName, Library } = createRequire(import.meta.url)('./library.js');
  const { WORDS } = createRequire(import.meta.url)('./words.js');
  const fresh = inspect(readFileSync(join(root, 'kubushka.html'), 'utf8'));
  const store = (json) => `<script type="application/json" id="store">${json}</script><script id="wasm"></script>`;
  const some = inspect(store(JSON.stringify({ dice: [{ f: [{ b: [[1, 0, 0, 1, 1, '# The *Garden* #plan\n- [ ] sow\n- [x] dig\n1. [ ] water']] }, 0, { s: [[1]] }], h: [{ b: [[2, 0, 0, 1, 1, '# How it works\n- [ ] not counted']] }, { b: [[3, 0, 0, 1, 1, 'on a sheet nobody sees']] }] }] })));
  const unseen = inspect(store(JSON.stringify({ plain: 1, dice: [{ f: [{}, {}], h: [{ b: [[1, 0, 0, 1, 1, '# Kubushka\n- [ ] try it']] }] }] })));
  check('a file is read for what it is: a notebook nobody has written in, one with sheets, notes and things to do - counted as far as they are shown, not what is out of sight -, one under lock - and a page that is none',
    fresh && fresh.fresh && !fresh.locked && some && !some.fresh && some.sheets === 2 && some.notes === 1 && some.todo === 2 && some.aside === 2 && some.title === 'The Garden' &&
    unseen.plain && unseen.sheets === 0 && unseen.notes === 0 && unseen.todo === 0 && unseen.aside === 1 && unseen.title === '' &&
    inspect(store('{"locked":1}')).locked && !inspect(store('{"locked":1}')).fresh && inspect('<!doctype html><p>a page</p>') === null && inspect(store('not json')).fresh,
    JSON.stringify([fresh, some, unseen]));
  check('a name is made fit for a file', cleanName('  a/b\\c:  d.html ') === 'a b c d' && cleanName('..hidden') === 'hidden' && cleanName('Küche & Keller') === 'Küche & Keller' && cleanName(' . ') === '' && [...cleanName('x'.repeat(200))].length === 80, cleanName('  a/b\\c:  d.html '));

  // -- notebooks that lie elsewhere are taken in as copies; what is no notebook is not
  writeFileSync(join(dirs.else, 'a page.html'), '<!doctype html><p>a page</p>');
  const side = new Library({ dir: join(tmp, 'side'), dataDir: join(tmp, 'side-data'), templates: { guide: join(root, 'kubushka.html') }, trash: async () => {} });
  const got = [await side.takeIn([join(root, 'kubushka.html'), join(dirs.else, 'a page.html')]), await side.takeIn([join(root, 'kubushka.html')])];
  let out2 = '';
  try { side.full('../x.html'); } catch (e) { out2 = e.message; }
  check('notebooks that lie elsewhere are taken in as copies - under a name that is free - and what is no notebook is refused; no name leads out of the folder',
    got[0].taken.join() === 'kubushka' && got[0].refused.join() === 'a page.html' && got[1].taken.join() === 'kubushka 2' && sha(join(tmp, 'side', 'kubushka 2.html')) === sha(join(root, 'kubushka.html')) && (await side.list()).length === 2 && out2 === 'bad_name', JSON.stringify([got, out2]));

  // -- before it starts: a folder with a notebook in it, and a page that is none
  copyFileSync(join(root, 'kubushka.html'), join(dirs.lib, 'Kitchen.html'));
  writeFileSync(join(dirs.lib, 'some page.html'), '<!doctype html><title>not a notebook</title>');
  writeFileSync(join(dirs.data, 'settings.json'), JSON.stringify({ paper: 'light' }));
  const t0 = Date.now();
  const first = start();
  shell = await attach(await until(async () => (await targets()).find((x) => x.url.endsWith('shell.html'))));
  await until(() => shell.ev('document.querySelectorAll("#grid .book, #grid .nothing").length > 0'));
  const up = Date.now() - t0;
  main = await attach(await until(async () => { try { return (await (await fetch(`http://127.0.0.1:${mainPort}/json/list`)).json())[0]; } catch { return null; } }));
  await until(() => /overview shown/.test(out), 3000);
  const said = (/overview shown (\d+) ms/.exec(out) || [])[1];
  const cards = () => shell.ev('[...document.querySelectorAll(".book[data-file]")].map((b) => [b.dataset.file, b.innerText.replace(/\\s+/g, " ").trim(), !!b.querySelector(".cover img"), (/c\\d/.exec((b.querySelector(".ribbon") || {}).className || "") || [""])[0]])');
  const card = async (file) => (await cards()).find((c) => c[0] === file);
  const tabsNow = () => shell.ev('[...document.querySelectorAll("#tabs .tab:not(.home)")].map((t) => [t.querySelector(".name").textContent, t.getAttribute("aria-selected") === "true", !!t.querySelector(".unsaved"), !!t.querySelector(".dot")])');
  const onStart = () => shell.ev('document.querySelector("#tabs .home").getAttribute("aria-selected") === "true"');
  const atStart = async () => { if (!(await until(onStart))) throw new Error('not at the overview: ' + JSON.stringify([await tabsNow(), await barNow()])); };
  const toastNow = () => shell.ev('document.querySelector("#toast").hidden ? "" : document.querySelector("#toast").textContent');
  const menu = async (file, words) => {
    await shell.press(`.book[data-file=${JSON.stringify(file)}] .more`);
    await until(() => shell.ev('!!document.querySelector(".menu")'));
    if (words) await shell.press('.menu .chip', words);
    await sleep(150);
  };
  const probe = async (pg) => { const v = await pg.ev('kubushka.probe()'); return typeof v === 'string' ? JSON.parse(v) : v; };
  const texts = (pg) => pg.ev('kubushka.notes()');
  const touched = (pg) => pg.ev('kubushka.ex.touched()');
  const writeIn = async (pg, x, y, words) => { await pg.click(x, y); await sleep(250); await pg.type(words); await pg.key('Escape'); await sleep(250); };
  const tabX = (name) => shell.press(`#tabs .tab[title=${JSON.stringify(name)}] .x`);
  const barNow = () => shell.ev('document.querySelector("#bar").hidden ? null : [document.querySelector("#bar b").textContent, [...document.querySelectorAll("#bar .chip")].map((c) => c.textContent)]');

  let list = await cards();
  check('it starts, and its first page shows the notebooks of the folder - and no page that is none', list.length === 1 && list[0][0] === 'Kitchen.html' && /\d{4}/.test(list[0][1]) && await onStart(), JSON.stringify(list));
  console.log(`       (the overview stood ${said} ms after the program was started, by its own clock; ${up} ms by this test's - on a display without a graphics card)`);
  await shell.shot('start-one.png');

  // -- a new notebook: named, of a kind, with a colour - a file in the folder, open in a tab
  await shell.press('#new');
  await until(() => shell.ev('!!document.querySelector(".new input")'));
  const offered = await shell.ev('[document.querySelector(".new input").value, [...document.querySelectorAll(".new .kinds .chip")].map((c) => c.textContent), document.activeElement === document.querySelector(".new input")]');
  await shell.shot('new.png');
  await shell.type('Diary');
  await shell.press('.new .pip.c2');
  await shell.press('.new .foot .chip.on');
  const diary = await book('Diary.html');
  await until(async () => (await probe(diary)).blocks > 20, 15000);
  let tabs = await tabsNow();
  check('a new notebook is given a name, a kind and a colour: it is a file in the folder - the notebook as it was built, nothing added - and opens in a tab, in the language of the launcher',
    offered[0] === 'Notebook' && offered[2] && offered[1].join('|') === 'with the first notes|empty' && existsSync(join(dirs.lib, 'Diary.html')) && sha(join(dirs.lib, 'Diary.html')) === sha(join(root, 'kubushka.html')) &&
    tabs.length === 1 && tabs[0][0] === 'Diary' && tabs[0][1] && tabs[0][3] && /\?lang=en$/.test(diary.target.url) && /^http:\/\/[0-9a-f]{12}\.kubushka\.localhost\/Diary\.html/.test(diary.target.url) && !(await onStart()),
    JSON.stringify([offered, tabs, diary.target.url]));
  windowShot('window-notebook.png');

  // -- what is written is saved where the file lies: no dialog, no download
  await writeIn(diary, 1180, 520, 'written in the launcher');
  const dirty = await until(() => touched(diary));
  const dot = await until(async () => (await tabsNow())[0][2], 4000);
  const before = statSync(join(dirs.lib, 'Diary.html')).mtimeMs;
  await diary.ev('kubushka.save()');
  const clean = await until(async () => !(await touched(diary)));
  const onDisk = readFileSync(join(dirs.lib, 'Diary.html'), 'utf8');
  const noDot = await until(async () => !(await tabsNow())[0][2], 4000);
  check('what is written in a notebook is saved into its file, in place - and the tab says while it is not', dirty && dot && clean && noDot && onDisk.includes('written in the launcher') && statSync(join(dirs.lib, 'Diary.html')).mtimeMs > before && readdirSync(dirs.lib).filter((n) => !n.startsWith('.')).length === 3 && !readdirSync(dirs.lib).some((n) => n.endsWith('.part')),
    JSON.stringify([dirty, dot, clean, noDot, onDisk.includes('written in the launcher'), readdirSync(dirs.lib)]));

  // -- who writes: said once, to the launcher, and every notebook opened from then on knows
  await hot(diary, 'T');
  const home = await until(onStart);
  await shell.press('#more');
  await until(() => shell.ev('!document.querySelector("#panel").hidden'));
  await shell.ev('document.querySelector("#me").focus()');
  await shell.type('  Ada   L ');
  await shell.key('Tab');
  await until(() => shell.ev('document.querySelector("#me").value === "Ada L"'));
  await shell.shot('settings.png');
  await shell.key('Escape');
  // (and by now the notebook that was left has a picture of itself in the overview)
  const pictured = await until(async () => (await card('Diary.html'))[2], 6000);
  const told = await card('Diary.html');
  await shell.press('.book[data-file="Kitchen.html"] .cover');
  const kitchen = await book('Kitchen.html');
  await until(() => kitchen.ev('!!(window.kubushka && kubushka.probe)'), 15000);
  const names = [await kitchen.ev('localStorage.getItem("kubushka.me")'), await diary.ev('localStorage.getItem("kubushka.me")'), (await probe(kitchen)).me];
  check('Ctrl+T leads back to the overview, where the notebook that was left now has its picture and its numbers; a name told to the launcher is known to notebooks opened after that - each keeps its own',
    home && pictured && /notes \d+/.test(told[1]) && told[3] === 'c2' && names[0] === 'Ada L' && names[1] === null && names[2] === 'Ada L', JSON.stringify([home, told, names]));

  // -- every notebook has an address of its own, and may write to no other
  const kurl = kitchen.target.url.split('?')[0], own = diary.target.url.split('?')[0];
  const kept = sha(join(dirs.lib, 'Kitchen.html')), mine = sha(join(dirs.lib, 'Diary.html'));
  const tries = [
    await diary.ev(`fetch(${JSON.stringify(kurl)}, { method: 'PUT', body: document.documentElement.outerHTML }).then((r) => r.status, () => 'refused')`),
    await diary.ev(`fetch(${JSON.stringify(kurl)}).then((r) => r.status, () => 'refused')`),
    await diary.ev(`fetch(${JSON.stringify(kurl)}, { mode: 'no-cors' }).then((r) => r.type + ' ' + r.status, () => 'refused')`),
    await diary.ev(`fetch(${JSON.stringify(own)}, { method: 'PUT', headers: { 'If-Match': '"stale"' }, body: 'x' }).then((r) => r.status, () => 'refused')`),
    await diary.ev(`fetch(${JSON.stringify(own)}, { method: 'PUT', body: '<p>not a notebook</p>' }).then((r) => r.status, () => 'refused')`),
    await diary.ev(`fetch(${JSON.stringify(own.replace('Diary', 'Kitchen'))}).then((r) => r.status, () => 'refused')`),
    await diary.ev(`fetch('http://nobody.kubushka.localhost/x.html', { mode: 'no-cors' }).then((r) => r.type + ' ' + r.status, () => 'refused')`),
    await diary.ev(`fetch(${JSON.stringify(own)}, { method: 'OPTIONS' }).then((r) => r.status + ' ' + r.headers.get('allow'))`),
  ];
  check('a notebook reads and writes its own file and no other: not another notebook\'s, not over what has changed meanwhile, and nothing that is no notebook',
    tries[0] === 'refused' && tries[1] === 'refused' && /^(refused|opaque 0)$/.test(tries[2]) && tries[3] === 412 && tries[4] === 422 && tries[5] === 404 && /^(refused|opaque 0)$/.test(tries[6]) && /^204 .*PUT/.test(tries[7]) &&
    sha(join(dirs.lib, 'Kitchen.html')) === kept && sha(join(dirs.lib, 'Diary.html')) === mine, JSON.stringify(tries));

  // -- a notebook that is not saved is not closed without a question; what is not saved stays as a draft
  await shell.press('#tabs .tab[title="Diary"]');
  await until(async () => (await tabsNow())[0][1]);
  await writeIn(diary, 1180, 600, 'a second thought');
  await until(() => touched(diary));
  await tabX('Diary');
  const asked = await until(barNow);
  windowShot('window-unsaved.png');
  await shell.press('#bar .chip', 'stay');
  const stayed = [await barNow(), (await tabsNow()).length];
  await tabX('Diary');
  await until(barNow);
  await shell.press('#bar .chip', 'close anyway');
  await until(async () => (await tabsNow()).length === 1);
  const closed = [(await tabsNow()).map((t) => t[0]), readFileSync(join(dirs.lib, 'Diary.html'), 'utf8').includes('a second thought')];
  await shell.press('#tabs .home');
  await atStart();
  await shell.press('.book[data-file="Diary.html"] .cover');
  const again = await book('Diary.html');
  const draft = await until(async () => (await touched(again)) && (await texts(again)).includes('a second thought'), 15000);
  await tabX('Diary');
  await until(barNow);
  await shell.press('#bar .chip', 'save');
  const gone = await until(async () => (await tabsNow()).length === 1);
  check('closing a notebook that is not saved asks first: stay, close anyway - then it is kept as a draft and is there when the notebook is opened again - or save, and it is in the file',
    asked && /Diary/.test(asked[0]) && asked[1].join('|') === 'save|close anyway|stay' && stayed[0] === null && stayed[1] === 2 && closed[0].join() === 'Kitchen' && !closed[1] && !!draft && gone && readFileSync(join(dirs.lib, 'Diary.html'), 'utf8').includes('a second thought'),
    JSON.stringify([asked, stayed, closed, !!draft, gone]));
  again.close();
  diary.close();

  // -- managing: another name, a copy, a colour, the trash
  await shell.press('#tabs .home');
  await atStart();
  await menu('Diary.html', 'rename');
  await until(() => shell.ev('!!document.querySelector(".cap input")'));
  await shell.type('Journal');
  await shell.key('Enter');
  await until(() => card('Journal.html'));
  const renamed = [existsSync(join(dirs.lib, 'Journal.html')), existsSync(join(dirs.lib, 'Diary.html')), (await card('Journal.html'))[3]];
  await menu('Journal.html', 'duplicate');
  await until(() => card('Journal 2.html'));
  const copied = existsSync(join(dirs.lib, 'Journal 2.html')) && sha(join(dirs.lib, 'Journal 2.html')) === sha(join(dirs.lib, 'Journal.html'));
  await menu('Journal 2.html');
  await shell.shot('menu.png');
  await shell.press('.menu .pip.c1');
  const coloured = await until(async () => ((await card('Journal 2.html')) || [])[3] === 'c1');
  await shell.key('Escape');
  // (a name that is taken - whatever its capitals - is refused, and nothing is written over)
  await menu('Journal 2.html', 'rename');
  await until(() => shell.ev('!!document.querySelector(".cap input")'));
  await shell.type('JOURNAL');
  await shell.key('Enter');
  const refused = [await until(toastNow), existsSync(join(dirs.lib, 'Journal 2.html')), sha(join(dirs.lib, 'Journal.html')) === sha(join(dirs.lib, 'Journal 2.html'))];
  await menu('Journal 2.html', 'delete');
  const sure = await until(() => shell.ev('(document.querySelector(".confirm p") || {}).textContent'));
  await shell.shot('delete.png');
  await shell.press('.confirm .chip', 'to the trash');
  await until(async () => !(await card('Journal 2.html')));
  const trashed = [existsSync(join(dirs.lib, 'Journal 2.html')), existsSync(join(dirs.trash, 'Journal 2.html')), await toastNow()];
  check('a notebook is given another name, copied, given a colour and thrown away - into the trash, after a question; a name that is taken is refused',
    renamed.join() === 'true,false,c2' && copied && coloured && /already/.test(refused[0]) && refused[1] && refused[2] && /Journal 2/.test(sure) && trashed[0] === false && trashed[1] === true && /trash/.test(trashed[2]),
    JSON.stringify([renamed, copied, coloured, refused, sure, trashed]));

  // -- a notebook that is open keeps its tab when it is given another name - letters of any kind
  await menu('Kitchen.html', 'rename');
  await until(() => shell.ev('!!document.querySelector(".cap input")'));
  await shell.type('Küche & Keller #1');
  await shell.key('Enter');
  const kk = await book('Küche & Keller #1.html');
  const works = kk && await until(async () => (await probe(kk)).blocks >= 0, 15000);
  tabs = await tabsNow();
  check('an open notebook that is renamed stays open under its new name, whatever letters that has', !!works && existsSync(join(dirs.lib, 'Küche & Keller #1.html')) && !existsSync(join(dirs.lib, 'Kitchen.html')) && tabs.length === 1 && tabs[0][0] === 'Küche & Keller #1' && await onStart(), JSON.stringify([!!works, tabs, readdirSync(dirs.lib)]));
  kitchen.close();

  // -- the keys: to the next tab, to the overview, a new notebook, close
  await hot(shell, 'Tab');
  const next = await until(async () => (await tabsNow())[0][1]);
  await hot(kk, 'Tab');
  const round = await until(onStart);
  await hot(shell, '2');
  const second = await until(async () => (await tabsNow())[0][1]);
  await hot(kk, 'N');
  const fresh2 = await until(() => shell.ev('!!document.querySelector(".new input") && document.activeElement === document.querySelector(".new input")'));
  await shell.type('Blank one');
  await shell.press('.new .kinds .chip', 'empty');
  await shell.key('Enter');
  const blank = await book('Blank one.html');
  const empty = await until(async () => { const p = await probe(blank); return p.plain && p.blocks === 0 && p.aside > 20; }, 15000);
  const plainFile = /"plain":1/.test(readFileSync(join(dirs.lib, 'Blank one.html'), 'utf8'));
  await writeIn(blank, 640, 300, '- [ ] buy ink');
  await until(() => touched(blank));
  await blank.ev('kubushka.save()');
  await until(async () => !(await touched(blank)));
  await hot(blank, 'W');
  const shut = await until(async () => (await tabsNow()).length === 1);
  check('Ctrl+Tab goes round the tabs, Ctrl+2 to a tab, Ctrl+N begins a notebook - an empty one keeps how it works out of sight - and Ctrl+W closes a tab', next && round && second && fresh2 && !!empty && shut && plainFile,
    JSON.stringify([next, round, second, fresh2, !!empty, shut]));
  blank.close();

  // -- what the overview counts is what is shown: not the sheets that explain the notebook, when they are out of sight
  await shell.press('#tabs .home');
  await atStart();
  const counted = await until(async () => { const c = await card('Blank one.html'); return c && /sheets 1 · notes 1 · to do 1$/.test(c[1]) ? c : null; });
  const inFile = inspect(readFileSync(join(dirs.lib, 'Blank one.html'), 'utf8'));
  check('of a notebook that keeps how it works out of sight the overview counts what is shown - the sheet and the note that were written - and not what explains it',
    !!counted && inFile.plain && inFile.aside > 20 && inFile.sheets === 1 && inFile.notes === 1 && inFile.todo === 1, JSON.stringify([await card('Blank one.html'), inFile]));

  // -- a notebook is marked as a template: a new notebook can be a copy of it
  const badge = (file) => shell.ev(`(document.querySelector('.book[data-file=${JSON.stringify(file)}] .badge.tpl') || {}).textContent || ''`);
  const kindsNow = () => shell.ev('[...document.querySelectorAll(".new .kinds .chip")].map((c) => c.textContent)');
  await menu('Blank one.html', 'use as a template');
  const marked = await until(() => badge('Blank one.html'));
  await menu('Blank one.html');
  const unmark = await shell.ev('(document.querySelector(".menu [data-act=template]") || {}).textContent');
  await shell.key('Escape');
  await shell.press('#new');
  await until(() => shell.ev('!!document.querySelector(".new input")'));
  const withModel = await kindsNow();
  await shell.press('.new .kinds .chip.tpl');
  const chosen = await until(() => shell.ev('document.querySelector(".new .kinds .chip.tpl.on") && [document.querySelector(".new input").value, document.querySelector(".new .hint").textContent]'));
  await shell.shot('template.png');
  await shell.press('.new .foot .chip.on');
  const copy = await book('Blank one 2.html');
  await until(() => copy.ev('!!(window.kubushka && kubushka.probe)'), 15000);
  const inCopy = JSON.parse(await copy.ev('kubushka.notes()')).dice[0].f.filter((f) => f && f.b && f.b.length).length;
  copy.close();
  await tabX('Blank one 2');
  await shell.press('#tabs .home');
  await atStart();
  const twin = [sha(join(dirs.lib, 'Blank one 2.html')) === sha(join(dirs.lib, 'Blank one.html')), await badge('Blank one 2.html'), await badge('Blank one.html')];
  await menu('Blank one.html', 'no longer a template');
  await until(async () => !(await badge('Blank one.html')));
  await shell.press('#new');
  await until(() => shell.ev('!!document.querySelector(".new input")'));
  const without = await kindsNow();
  await shell.press('.new .foot .chip', 'cancel');
  check('a notebook is marked as a template - and no longer - from its menu; while it is one, a new notebook can be a copy of it, named after it: a file of its own with the same notes, and no template itself',
    marked === 'template' && unmark === 'no longer a template' && withModel.join('|') === 'with the first notes|empty|Blank one' && chosen && chosen[0] === 'Blank one 2' && /a copy of “Blank one”/.test(chosen[1]) &&
    inCopy >= 1 && twin[0] && twin[1] === '' && twin[2] === 'template' && without.join('|') === 'with the first notes|empty', JSON.stringify([marked, unmark, withModel, chosen, inCopy, twin, without]));

  // -- a notebook carries the program it was saved with: one from the time when that was called Alea
  // (KUBUSHKA_OLD=/path/to/such/a/notebook) is still asked whether it is saved, saved, and pictured
  if (process.env.KUBUSHKA_OLD) {
    copyFileSync(resolve(process.env.KUBUSHKA_OLD), join(dirs.lib, 'Old one.html'));
    await until(() => card('Old one.html'));
    await shell.press('.book[data-file="Old one.html"] .cover');
    const old = await book('Old one.html');
    await until(() => old.ev('!!(window.alea && alea.probe && JSON.parse(alea.probe()).blocks > 20)'), 15000);
    await sleep(1700);
    const oldName = await old.ev('[typeof window.kubushka, localStorage.getItem("alea.me")]');
    await old.click(1180, 520);
    await sleep(250);
    await old.type('written with the old program');
    await old.key('Escape');
    const oldDot = await until(async () => ((await tabsNow()).find((t) => t[0] === 'Old one') || [])[2], 5000);
    await tabX('Old one');
    const oldAsk = await until(barNow);
    await shell.press('#bar .chip', 'save');
    const oldGone = await until(async () => !(await tabsNow()).some((t) => t[0] === 'Old one'));
    await shell.press('#tabs .home');
    await atStart();
    const oldCard = await until(async () => { const c = await card('Old one.html'); return c && c[2] ? c : null; }, 6000);
    check('a notebook from the time when the program was called Alea is told the name of its reader, shows that it is not saved, is saved on closing and has its picture',
      oldName[0] === 'undefined' && oldName[1] === 'Ada L' && !!oldDot && !!oldAsk && oldGone && !!oldCard && readFileSync(join(dirs.lib, 'Old one.html'), 'utf8').includes('written with the old program'),
      JSON.stringify([oldName, oldDot, oldAsk, oldGone, oldCard]));
    old.close();
  }

  // -- a notebook under lock: no picture of it lies in the open, and nothing is told of what is in it
  await shell.press('#tabs .home');
  await atStart();
  const hadPicture = (await card('Journal.html'))[2];
  const pictures = readdirSync(join(dirs.data, 'thumbs')).length;
  await shell.press('.book[data-file="Journal.html"] .cover');
  const journal = await book('Journal.html');
  await until(async () => (await probe(journal)).blocks > 20, 15000);
  await sleep(1800);
  await journal.click(...(await probe(journal)).more_btn);
  await until(async () => !!(await probe(journal)).lock_btn);
  await journal.click(...(await probe(journal)).lock_btn);
  await until(() => journal.ev('!!document.getElementById("lock")'));
  await journal.ev(`(() => { const f = document.getElementById('lock'), i = f.querySelectorAll('input'); ['sesame', 'sesame'].forEach((w, k) => { i[k].value = w; }); f.requestSubmit(); })()`);
  const sealed = await until(() => journal.ev('kubushka.locked()'), 15000);
  await journal.ev('kubushka.save()');
  await until(async () => !(await touched(journal)));
  await hot(journal, 'W');
  await until(async () => !(await tabsNow()).some((t) => t[0] === 'Journal'));
  await shell.press('#tabs .home');
  await atStart();
  const under = await until(async () => { const c = await card('Journal.html'); return c && /locked/.test(c[1]) && !c[2] ? c : null; }, 8000);
  // (opened again, it asks for its password - in its tab, as it would in a browser)
  await shell.press('.book[data-file="Journal.html"] .cover');
  const asksFor = await book('Journal.html');
  const wants = await until(() => asksFor.ev('!!document.getElementById("lock")'), 15000);
  await asksFor.ev(`(() => { const f = document.getElementById('lock'), i = f.querySelectorAll('input'); i[0].value = 'sesame'; f.requestSubmit(); })()`);
  const opens = await until(async () => (await texts(asksFor)).includes('a second thought'), 15000);
  await sleep(2500);
  await hot(asksFor, 'W');
  await until(async () => !(await tabsNow()).some((t) => t[0] === 'Journal'));
  await shell.press('#tabs .home');
  await atStart();
  await sleep(600);
  const still = await card('Journal.html');
  check('a notebook under lock has no picture in the overview and nothing is told of what is in it; opened again it asks for its password, in its tab',
    hadPicture && sealed && !!under && !/notes \d/.test(under[1]) && !readFileSync(join(dirs.lib, 'Journal.html'), 'utf8').includes('a second thought') && wants && opens && !still[2] && readdirSync(join(dirs.data, 'thumbs')).length === pictures - 1,
    JSON.stringify([hadPicture, sealed, under, wants, opens, still, existsSync(join(dirs.data, 'thumbs')) && readdirSync(join(dirs.data, 'thumbs'))]));
  journal.close();
  asksFor.close();

  // -- another language, from the right; dark paper
  await shell.press('#tabs .home');
  await atStart();
  await shell.press('#more');
  await until(() => shell.ev('!document.querySelector("#panel").hidden'));
  await shell.press('#panel .chip', WORDS.ar.name_of);
  await until(() => shell.ev('document.documentElement.dir === "rtl"'));
  await shell.press('#panel .chip', WORDS.ar.dark);
  const dark = await until(() => shell.ev('matchMedia("(prefers-color-scheme: dark)").matches'));
  const arabic = await shell.ev('[document.documentElement.lang, document.querySelector("#motto").textContent, document.querySelector("#new").textContent, document.querySelector(".when").textContent]');
  const darkToo = await kk.ev('matchMedia("(prefers-color-scheme: dark)").matches');
  await shell.shot('arabic-dark.png');
  await shell.press('#panel .chip', 'English');
  await until(() => shell.ev('document.documentElement.dir === "ltr"'));
  await shell.press('#panel .chip', 'light');
  await until(() => shell.ev('!matchMedia("(prefers-color-scheme: dark)").matches'));
  await shell.key('Escape');
  const kept2 = JSON.parse(readFileSync(join(dirs.data, 'settings.json'), 'utf8'));
  check('the launcher speaks the fourteen languages - those written from the right, from the right - and paper is light or dark for it and its notebooks alike; both are kept',
    dark && darkToo && arabic[0] === 'ar' && arabic[1] === WORDS.ar.motto && arabic[2].includes(WORDS.ar.new) && /\d/.test(arabic[3]) && kept2.lang === 'en' && kept2.paper === 'light' && kept2.me === 'Ada L', JSON.stringify([dark, darkToo, arabic, kept2]));
  await shell.shot('start.png');
  windowShot('window-start.png');

  // -- a notebook that lies elsewhere: started with its file, it opens in a tab of the launcher that runs - and is saved where it lies
  copyFileSync(join(root, 'kubushka.html'), join(dirs.else, 'Loose leaf.html'));
  const second2 = start([join(dirs.else, 'Loose leaf.html')]);
  const loose = await book('Loose leaf.html');
  await until(async () => (await probe(loose)).blocks > 20, 15000);
  await until(() => second2.exitCode !== null, 5000);
  await writeIn(loose, 1180, 520, 'written elsewhere');
  await until(() => touched(loose));
  await loose.ev('kubushka.save()');
  await until(async () => !(await touched(loose)));
  tabs = await tabsNow();
  check('started once more with a file, it opens that notebook in a tab of the launcher that is running - where the file lies, not as a copy',
    second2.exitCode !== null && first.exitCode === null && tabs.some((t) => t[0] === 'Loose leaf' && t[1]) && readFileSync(join(dirs.else, 'Loose leaf.html'), 'utf8').includes('written elsewhere') && !existsSync(join(dirs.lib, 'Loose leaf.html')),
    JSON.stringify([second2.exitCode, first.exitCode, tabs]));

  // -- quitting asks for every notebook that is not saved
  await writeIn(loose, 1180, 600, 'not yet saved');
  await until(() => touched(loose));
  await hot(loose, 'Q');
  const quitAsk = await until(barNow);
  const alive = first.exitCode === null;
  await shell.press('#bar .chip', 'save');
  // (a program that is being watched from inside waits for the watcher to go before it does)
  await until(() => readFileSync(join(dirs.else, 'Loose leaf.html'), 'utf8').includes('not yet saved'));
  main.close();
  main = null;
  const quit = await until(() => first.exitCode !== null, 15000);
  check('quitting asks about what is not saved - and saves it, if that is wished, before it goes', !!quitAsk && /Loose leaf/.test(quitAsk[0]) && alive && quit && readFileSync(join(dirs.else, 'Loose leaf.html'), 'utf8').includes('not yet saved'), JSON.stringify([quitAsk, alive, quit]));
  check('nothing was said that should not be', !/Uncaught|UnhandledPromiseRejection|TypeError|ReferenceError/.test(out), out.split('\n').filter((l) => /Uncaught|Unhandled|TypeError|ReferenceError/.test(l)).slice(0, 5).join(' | '));
} catch (e) {
  failures++;
  console.log('FAILED the test ran through — ' + (e && e.stack || e));
  windowShot('window-failed.png');
} finally {
  if (shell) shell.close();
  if (main) main.close();
  for (const p of children) { try { p.kill(); } catch { /* gone */ } }
  await sleep(400);
  for (const p of children) { try { p.kill('SIGKILL'); } catch { /* gone */ } }
  try { xvfb.kill(); } catch { /* gone */ }
  if (failures) console.log(out.split('\n').filter((l) => l && !/dbus|GLib|Gtk|vaapi|gpu|GPU|libva|viz|DevTools listening|SharedImage/i.test(l)).slice(-25).join('\n'));
  rmSync(tmp, { recursive: true, force: true });
}
console.log(failures ? `\n${failures} of ${done} failed` : `\nall well: ${done} checks`);
process.exit(failures ? 1 : 0);
