// The launcher, started for real and driven from outside: node launcher/test.mjs
//
// It runs on a display of its own that nobody sees (Xvfb), with a folder of
// notebooks, a place for its settings and a trash that are made for the test
// and thrown away after it - nothing of the reader's own is touched. It needs
// Xvfb, an Electron (ELECTRON=/path, or electron/electron43 … on the PATH), the
// built notebooks beside this folder (./build.sh), and ImageMagick if pictures
// of the whole window are wanted (SHOTS=dir).

import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, copyFileSync, existsSync, readFileSync, writeFileSync, readdirSync, renameSync, rmSync, statSync, chmodSync } from 'node:fs';
import { createServer } from 'node:net';
import { createServer as httpServer } from 'node:http';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';

const here = dirname(fileURLToPath(import.meta.url));
/// The number of the launcher that is tested.
const MINE = JSON.parse(readFileSync(join(here, 'package.json'), 'utf8')).version;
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
/// A notebook's name for links (the store's `id`), and the page without it.
const storeText = (html) => { const a = html.indexOf('id="store">'); return a < 0 ? '' : html.slice(a, html.indexOf('</script>', a)); };
const nameOf = (file) => (/"id":"([a-z0-9]{6,32})"/.exec(storeText(readFileSync(file, 'utf8'))) || [])[1] || '';
const unnamed = (file) => { const html = readFileSync(file, 'utf8'), st = storeText(html); return html.replace(st, st.replace(/\{"id":"[a-z0-9]{6,32}"\}/, '{}').replace(/"id":"[a-z0-9]{6,32}",?/, '')); };
/// Two notebooks alike but for their names for links - which they both have, and which differ.
const twins = (a, b) => unnamed(a) === unnamed(b) && !!nameOf(a) && !!nameOf(b) && nameOf(a) !== nameOf(b);

// ---------------------------------------------------------------- a display nobody sees
let display = null, xvfb = null;
for (let n = 90; n < 100 && !display; n++) {
  if (existsSync(`/tmp/.X11-unix/X${n}`)) continue;
  const p = spawn('Xvfb', [`:${n}`, '-screen', '0', '1280x860x24', '-nolisten', 'tcp'], { stdio: 'ignore' });
  await sleep(400);
  if (p.exitCode === null) { display = `:${n}`; xvfb = p; }
}
if (!display) { console.error('no Xvfb'); process.exit(2); }

const env = { ...process.env, TMPDIR: tmp, DISPLAY: display, XDG_SESSION_TYPE: 'x11', XDG_CURRENT_DESKTOP: 'Hyprland', KUBUSHKA_USER_DATA: dirs.data, KUBUSHKA_LIBRARY: dirs.lib, KUBUSHKA_TRASH: dirs.trash, KUBUSHKA_LANG: 'en', KUBUSHKA_TIMING: '1', KUBUSHKA_TRACE: '1', KUBUSHKA_UPDATES: 'off' };
delete env.APPIMAGE;
delete env.WAYLAND_DISPLAY;
delete env.ELECTRON_OZONE_PLATFORM_HINT;
const port = await freePort(), mainPort = await freePort();
let out = '';
const children = [];
function start(args = [], more = {}) {
  const p = spawn(packaged || electron, [...(packaged ? [] : [here]), '--ozone-platform=x11', '--force-device-scale-factor=1', '--remote-debugging-port=' + port, ...(children.length ? [] : ['--inspect=127.0.0.1:' + mainPort]), '--kubushka-launcher-test', ...args], { env: { ...env, ...more }, stdio: ['ignore', 'pipe', 'pipe'] });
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

  // -- a notebook that carries an earlier Kubushka is given the launcher's: its program, around what is the reader's
  const { renew, program, later, parts } = createRequire(import.meta.url)('./library.js');
  const latest = readFileSync(join(root, 'kubushka.html'), 'utf8');
  const README = ' type="text/plain" data-src="README.md">', STORE = '<script type="application/json" id="store">';
  const cut = (html, open) => { const a = html.indexOf(open) + open.length; return [a, html.indexOf('</scr' + 'ipt>', a)]; };
  /// The same notebook with an earlier program (its README says so), and with notes, a vault and a file of its own.
  const earlier = (notes, extra = '') => {
    let h = latest.replace(README, README + 'An earlier one.\n').replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b);
    const [a, b] = cut(h, STORE);
    h = h.slice(0, a) + notes + h.slice(b, b + 9) + extra + h.slice(b + 9);
    // (and, where there is more of the reader's, an earlier version it keeps of itself: that stands before the notes)
    return extra ? h.replace('\n' + STORE, el(' type="application/octet-stream" data-version="mxafk7el-nhs9ys" data-z="1"', 'ZWFybGllcg==') + '\n' + STORE) : h;
  };
  const el = (attrs, text) => '\n<scr' + 'ipt' + attrs + '>' + text + '</scr' + 'ipt>';
  const notesOf = (words) => JSON.stringify({ dice: [{ f: [{ b: [[1, 60, 60, 420, 200, '# ' + words + '\n- [ ] carried over']] }] }] });
  const old1 = earlier(notesOf('Older'), el(' type="application/octet-stream" id="vault"', 'c2VhbGVk') + el(' type="application/octet-stream" data-file="mine.txt" data-mime="text/plain"', 'bWluZQ==') + el(' type="application/octet-stream" data-file="mark.svg" data-mime="image/svg+xml"', 'bXkgb3du'));
  const new1 = renew(latest, old1);
  const [pl, po, pn] = [program(latest), program(old1), program(new1)];
  const partOf = (html, key, value) => (parts(html).find((p) => p.attrs.includes(` ${key}="${value}"`)) || {}).text;
  let asWeave = 'no weave';
  if (existsSync(join(root, 'target/release/weave'))) {
    writeFileSync(join(tmp, 'old1.html'), old1);
    const r = spawnSync(join(root, 'target/release/weave'), ['--notes', join(tmp, 'old1.html'), '--out', join(tmp, 'woven.html')], { cwd: root });
    asWeave = r.status === 0 && readFileSync(join(tmp, 'woven.html'), 'utf8') === new1 ? 'same' : 'differs';
  }
  const lib2 = new Library({ dir: join(tmp, 'side'), dataDir: join(tmp, 'side-data'), templates: { guide: join(root, 'kubushka.html') }, trash: async () => {} });
  const ahead = { ...inspect(old1), version: '99.0.0' }, beside = { ...inspect(old1), version: pl.version };
  check('the program of a notebook is told from what is the reader\'s: an earlier one is known as such by its number - one with a later number is not, nor another program of the same number -, and renewed it has the launcher\'s program around its own notes, vault and files, byte for byte as ./build.sh --notes makes it',
    po.version === '0.0.9' && /^\d+\.\d+\.\d+$/.test(pl.version) && pl.mark !== po.mark && pn.mark === pl.mark && program(earlier(notesOf('Other'))).mark === po.mark &&
    partOf(new1, 'id', 'store') === notesOf('Older') && partOf(new1, 'id', 'vault') === 'c2VhbGVk' && partOf(new1, 'data-version', 'mxafk7el-nhs9ys') === 'ZWFybGllcg==' && new1.indexOf('data-version=') < new1.indexOf(STORE) && partOf(new1, 'data-file', 'mine.txt') === 'bWluZQ==' && partOf(new1, 'data-file', 'mark.svg') === 'bXkgb3du' &&
    parts(new1).filter((p) => p.attrs.includes('data-file=')).length === new Set(parts(new1).filter((p) => p.attrs.includes('data-file=')).map((p) => p.attrs)).size &&
    partOf(new1, 'data-src', 'README.md') === partOf(latest, 'data-src', 'README.md') && lib2.stale(inspect(old1)) && !lib2.stale(inspect(latest)) && !lib2.stale(ahead) && !lib2.stale(beside) && asWeave !== 'differs' &&
    later('1.10.0', '1.9.3') && later('0.2.0', '0.1.9') && !later('0.1.0', '0.1.0') && !later('', '0.1.0') && later('0.1.0', ''),
    JSON.stringify([pl, po, pn, asWeave, parts(new1).filter((p) => p.attrs.includes('data-file')).map((p) => p.attrs)]));

  // -- a later launcher: what a release says is read with suspicion, and nothing fetched is used unless its sum is the one named
  const { Updater, release, wanted, trusted, sumIn, FEED } = createRequire(import.meta.url)('./update.js');
  const gh = 'https://github.com/Kubushka/Kubushka/releases/';
  const rel = (assets, more = {}) => ({ tag_name: 'v0.2.0', html_url: gh + 'tag/v0.2.0', assets, ...more });
  const file = (name, more = {}) => ({ name, browser_download_url: gh + 'download/v0.2.0/' + name, size: 5, ...more });
  const lin = wanted({ platform: 'linux', arch: 'x64', appImage: '/x/K.AppImage' }), win = wanted({ platform: 'win32', arch: 'arm64', appImage: '' }), mac = wanted({ platform: 'darwin', arch: 'arm64', appImage: '' });
  const all = [file('Kubushka-0.2.0-linux-x86_64.AppImage', { digest: 'sha256:' + 'ab'.repeat(32) }), file('Kubushka-0.2.0-windows-x64-setup.exe'), file('Kubushka-0.2.0-windows-arm64-setup.exe'), file('Kubushka-0.2.0-mac-arm64.zip'), file('SHA256SUMS')];
  const read = [release(rel(all), { feed: FEED, want: lin }), release(rel(all), { feed: FEED, want: win }), release(rel(all), { feed: FEED, want: mac }), release(rel(all), { feed: FEED, want: null })];
  const wrong = [
    release(rel(all, { draft: true }), { feed: FEED, want: lin }), release(rel(all, { prerelease: true }), { feed: FEED, want: lin }), release(rel(all, { tag_name: 'nightly' }), { feed: FEED, want: lin }),
    release(rel([{ ...all[0], browser_download_url: 'https://example.org/Kubushka-0.2.0-linux-x86_64.AppImage' }]), { feed: FEED, want: lin }).url,
    release(rel([{ ...all[0], browser_download_url: 'http://github.com/Kubushka/Kubushka/releases/download/v0.2.0/x.AppImage' }]), { feed: FEED, want: lin }).url,
    release(rel(all, { html_url: 'https://github.com/someone/else/releases/tag/v0.2.0' }), { feed: FEED, want: lin }).page,
  ];
  check('a release is read for what this program can use of it: the AppImage where it runs as one, the installer of its kind on Windows, the zip on a Mac, only the page otherwise - and nothing that lies elsewhere than the release itself, no draft, no number that is none',
    read[0].version === '0.2.0' && read[0].name === 'Kubushka-0.2.0-linux-x86_64.AppImage' && read[0].digest === 'ab'.repeat(32) && lin.how === 'replace' && read[1].name === 'Kubushka-0.2.0-windows-arm64-setup.exe' && read[1].digest === '' && read[1].sums === gh + 'download/v0.2.0/SHA256SUMS' && win.how === 'install' &&
    read[2].name === 'Kubushka-0.2.0-mac-arm64.zip' && mac.how === 'open' && read[3].name === '' && read[3].page === gh + 'tag/v0.2.0' && wanted({ platform: 'linux', arch: 'x64', appImage: '' }) === null &&
    wrong.slice(0, 3).every((x) => x === null) && wrong.slice(3).every((x) => x === '') && trusted('http://127.0.0.1:9/x', 'http://127.0.0.1:9/latest', 'file') && !trusted('http://127.0.0.1:8/x', 'http://127.0.0.1:9/latest', 'file') &&
    sumIn('aa  x\n' + 'cd'.repeat(32) + '  Kubushka-0.2.0-mac-arm64.zip\n' + 'ef'.repeat(32) + ' *other.zip\n', 'Kubushka-0.2.0-mac-arm64.zip') === 'cd'.repeat(32) && sumIn('', 'x') === '',
    JSON.stringify([read, wrong]));

  // (a place that publishes releases, made for the test: what it is asked, it remembers)
  const feedAsked = [];
  const NEWER = '#!/bin/sh\n# a later Kubushka, as far as the test is concerned\necho "begun $*" >> "' + join(tmp, 'begun') + '"\n';
  const sumOfNewer = createHash('sha256').update(NEWER).digest('hex');
  let served = { digest: 'sha256:' + sumOfNewer, sums: sumOfNewer, body: NEWER };
  const feedPort = await freePort(), origin = 'http://127.0.0.1:' + feedPort;
  const assetNames = ['Kubushka-9.9.9-linux-x86_64.AppImage', 'Kubushka-9.9.9-windows-x64-setup.exe', 'Kubushka-9.9.9-windows-arm64-setup.exe', 'Kubushka-9.9.9-mac-x64.zip', 'Kubushka-9.9.9-mac-arm64.zip'];
  const feedServer = httpServer((q, a) => {
    feedAsked.push([q.url, q.headers['user-agent'] || '', Object.keys(q.headers).filter((h) => /cookie|authorization|referer/i.test(h)).join()]);
    if (q.url === '/latest') {
      a.setHeader('Content-Type', 'application/json');
      return a.end(JSON.stringify({ tag_name: 'v9.9.9', html_url: origin + '/page', assets: [...assetNames.map((n, i) => ({ name: n, browser_download_url: origin + '/dl/' + n, size: served.body.length, ...(i === 0 && served.digest ? { digest: served.digest } : {}) })), { name: 'SHA256SUMS', browser_download_url: origin + '/dl/SHA256SUMS', size: 1 }] }));
    }
    if (q.url === '/dl/SHA256SUMS') return a.end(assetNames.map((n) => served.sums + '  ' + n + '\n').join(''));
    if (q.url.startsWith('/dl/')) { a.setHeader('Content-Length', served.body.length); a.write(served.body.slice(0, 20)); return setTimeout(() => a.end(served.body.slice(20)), 150); }
    a.statusCode = 404;
    a.end();
  });
  await new Promise((go) => feedServer.listen(feedPort, '127.0.0.1', go));
  const updaterFor = (platform, arch, name, more = {}) => {
    const d = join(tmp, 'up-' + name);
    mkdirSync(join(d, 'downloads'), { recursive: true });
    writeFileSync(join(d, 'K.AppImage'), 'the one that runs');
    const seen = { changed: 0, opened: [], shown: [], quit: 0, kept: 0 };
    const u = new Updater({ version: '0.1.0', feed: origin + '/latest', env: { platform, arch, appImage: platform === 'linux' ? join(d, 'K.AppImage') : '' }, dirs: { data: join(d, 'data'), downloads: join(d, 'downloads') },
      fetch: (url, opt) => fetch(url, opt), kept: {}, keep: () => { seen.kept++; }, on: () => true, changed: () => { seen.changed++; }, open: (x) => seen.opened.push(x), show: (x) => seen.shown.push(x), quit: () => { seen.quit++; }, ...more });
    return [u, seen, d];
  };
  const [uOff] = updaterFor('linux', 'x64', 'off', { on: () => false });
  const askedBefore = feedAsked.length;
  const offAsked = [await uOff.check(true), feedAsked.length - askedBefore, uOff.view().version];
  const [uLin, sLin, dLin] = updaterFor('linux', 'x64', 'lin');
  const found = [await uLin.check(), uLin.view(), await uLin.check(), feedAsked.filter((x) => x[0] === '/latest').length];
  await uLin.get();
  const linDone = [uLin.view().step, uLin.view().how, readFileSync(join(dLin, 'K.AppImage'), 'utf8') === NEWER, (statSync(join(dLin, 'K.AppImage')).mode & 0o111) !== 0, readdirSync(dLin).sort().join()];
  // (one whose sum is not the one named - by the release itself, or by its list of sums - is thrown away, and what runs stays)
  served = { digest: 'sha256:' + '00'.repeat(32), sums: sumOfNewer, body: NEWER };
  const [uBad, , dBad] = updaterFor('linux', 'x64', 'bad');
  await uBad.check();
  await uBad.get();
  const badDone = [uBad.view().step, readFileSync(join(dBad, 'K.AppImage'), 'utf8'), readdirSync(dBad).sort().join()];
  served = { digest: '', sums: '11'.repeat(32), body: NEWER };
  const [uBad2, , dBad2] = updaterFor('win32', 'x64', 'bad2');
  await uBad2.check();
  await uBad2.get();
  const bad2Done = [uBad2.view().step, existsSync(join(dBad2, 'data', 'update')) ? readdirSync(join(dBad2, 'data', 'update')).join() : ''];
  // (on Windows the installer is fetched - checked against the list of sums - and run without a word when the program is left)
  served = { digest: '', sums: sumOfNewer, body: NEWER };
  const [uWin, sWin, dWin] = updaterFor('win32', 'x64', 'win');
  await uWin.check();
  await uWin.get();
  const winFile = join(dWin, 'data', 'update', 'Kubushka-9.9.9-windows-x64-setup.exe');
  const winReady = [uWin.view().step, uWin.view().how, existsSync(winFile) && readFileSync(winFile, 'utf8') === NEWER];
  chmodSync(winFile, 0o755);
  rmSync(join(tmp, 'begun'), { force: true });
  uWin.apply();
  uWin.leaving();
  const ran = await until(() => existsSync(join(tmp, 'begun')) && readFileSync(join(tmp, 'begun'), 'utf8'), 4000);
  // (on a Mac it is fetched into the downloads and shown there; put off, a release is not spoken of again)
  const [uMac, sMac, dMac] = updaterFor('darwin', 'arm64', 'mac');
  await uMac.check();
  await uMac.get();
  uMac.apply();
  const macDone = [uMac.view().step, uMac.view().how, sMac.shown.join() === join(dMac, 'downloads', 'Kubushka-9.9.9-mac-arm64.zip'), sMac.quit];
  const [uElse, sElse] = updaterFor('linux', 'arm64', 'else');
  await uElse.check();
  await uElse.get();
  uElse.skip();
  const elseDone = [sElse.opened.join(), uElse.view().version, uElse.kept.skip];
  check('a launcher asks for a later one - once in a while, and not at all when told not to -, fetches it, and uses it only if its sum is the one the release names: an AppImage takes the place of the one that runs, an installer waits to be run when the program is left, a Mac\'s is shown in the downloads, and where nothing can be done the page is opened',
    offAsked[0] === false && offAsked[1] === 0 && offAsked[2] === '' && found[0] === true && found[1].version === '9.9.9' && found[1].step === 'found' && found[1].how === 'replace' && found[1].mine === '0.1.0' && found[2] === false && found[3] === 1 &&
    linDone.join() === 'ready,replace,true,true,K.AppImage,downloads' && sLin.changed > 2 && badDone[0] === 'failed' && badDone[1] === 'the one that runs' && badDone[2] === 'K.AppImage,downloads' && bad2Done.join() === 'failed,' &&
    winReady.join() === 'ready,install,true' && sWin.quit === 1 && /^begun --updated \/S --force-run/.test(ran || '') && macDone.join() === 'ready,open,true,0' && elseDone.join() === origin + '/page,,9.9.9' &&
    feedAsked.every((x) => x[2] === ''),
    JSON.stringify([offAsked, found, linDone, badDone, bad2Done, winReady, ran, macDone, elseDone, uBad.why, uBad2.why]));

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

  // -- a page that is no notebook is nobody's business here: whoever asks, it stays as it lies
  const pageWas = readFileSync(join(dirs.lib, 'some page.html'), 'utf8');
  const notMine = JSON.parse(await shell.ev(`(async () => JSON.stringify([await launcher.ask('rename', 'some page.html', 'Mine'), await launcher.ask('duplicate', 'some page.html'), await launcher.ask('trash', 'some page.html'), await launcher.ask('update', 'some page.html'), (await launcher.ask('open', 'some page.html')) || null]))()`));
  check('a page of the folder that is no notebook is not renamed, copied, thrown away, given the launcher\'s program or opened - whoever asks',
    notMine.slice(0, 4).every((r) => r && r.error === 'not_a_notebook') && notMine[4] === null && readFileSync(join(dirs.lib, 'some page.html'), 'utf8') === pageWas && readdirSync(dirs.lib).filter((f) => /\.html$/.test(f)).sort().join() === 'Kitchen.html,some page.html' && (await tabsNow()).length === 0,
    JSON.stringify([notMine, readdirSync(dirs.lib), await tabsNow()]));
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
  check('a new notebook is given a name, a kind and a colour: it is a file in the folder - the notebook as it was built, with nothing added but its name for links - and opens in a tab, in the language of the launcher',
    offered[0] === 'Notebook' && offered[2] && offered[1].join('|') === 'with the first notes|empty' && existsSync(join(dirs.lib, 'Diary.html')) && unnamed(join(dirs.lib, 'Diary.html')) === readFileSync(join(root, 'kubushka.html'), 'utf8') && /^[a-z2-9]{12}$/.test(nameOf(join(dirs.lib, 'Diary.html'))) &&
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

  // -- a file that somebody else writes while its notebook lies open - a program that keeps two folders alike,
  // say - is taken in at once: the launcher watches the folder and tells the notebook. (The notebook is kept
  // from looking by itself, as it also does now and then: here it is the telling that is checked.)
  {
    // (the other computer has the notebook as it lies open here, and writes one note more)
    const outside = async (pg, name, stamp, words, beside) => {
      const at = join(dirs.lib, name), json = await pg.ev('kubushka.notes()');
      const out = readFileSync(at, 'utf8').replace(/(<script[^>]*id="store"[^>]*>)([\s\S]*?)(<\/script>)/, (_, a, old, b) => {
        const st = JSON.parse(json);
        st.stamp = stamp;
        st.dice.flatMap((d) => d.f || []).find((f) => f && typeof f === 'object' && Array.isArray(f.b)).b.push([st.next++, 0.5, 0.9, 0.3, 0.02, words]);
        return a + JSON.stringify(st) + b;
      });
      // (written beside the file and given its name - or written over it, as some do)
      if (beside) { writeFileSync(at + '.part-of-sync', out); renameSync(at + '.part-of-sync', at); } else writeFileSync(at, out);
    };
    const holds = (pg, words) => pg.ev(`kubushka.notes().includes(${JSON.stringify(words)})`);
    await kitchen.ev('window.sameWindow = 1; kubushka.watch(false)');
    await diary.ev('window.sameWindow = 1; kubushka.watch(false)');
    await outside(kitchen, 'Kitchen.html', 'outside-1', 'carried here from another computer', true);
    let began = Date.now();
    const first = await until(() => holds(kitchen, 'carried here from another computer'), 2500), tookFirst = Date.now() - began;
    await outside(kitchen, 'Kitchen.html', 'outside-2', 'and written over the file', false);
    began = Date.now();
    const second = await until(() => holds(kitchen, 'and written over the file'), 2500), tookSecond = Date.now() - began;
    // (a notebook whose tab is not in front is told as well)
    await outside(diary, 'Diary.html', 'outside-3', 'while its tab was not in front', true);
    const behind = await until(() => holds(diary, 'while its tab was not in front'), 2500);
    await until(() => diary.ev('kubushka.stamp() === "outside-3"'), 2500);
    // (taken in, not opened anew: the window is the one it was)
    const after = [await kitchen.ev('kubushka.stamp()'), await kitchen.ev('!!kubushka.ex.changed()'), await diary.ev('!!kubushka.ex.changed()'), (await tabsNow()).map((t) => t[2]), await kitchen.ev('window.sameWindow'), await diary.ev('kubushka.stamp()')];
    // … and what the notebook then saves goes into the file without more ado
    await writeIn(kitchen, 1180, 520, 'written after that');
    await kitchen.ev('kubushka.save()');
    await until(async () => !(await touched(kitchen)));
    const merged = readFileSync(join(dirs.lib, 'Kitchen.html'), 'utf8');
    check('what somebody else writes into the file of an open notebook - beside it and renamed, or over it - is taken in at once, in a tab that is not in front too; the notebook stays saved, and saves over it afterwards',
      !!first && !!second && !!behind && after[0] === 'outside-2' && !after[1] && !after[2] && after[3].every((u) => !u) && after[4] === 1 && after[5] === 'outside-3' && merged.includes('written after that') && merged.includes('carried here from another computer') && merged.includes('and written over the file'),
      JSON.stringify([first, tookFirst, second, tookSecond, behind, after]));
    await kitchen.ev('kubushka.watch(true)');
    await diary.ev('kubushka.watch(true)');
  }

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

  // -- saving by itself: told so, the launcher has every notebook save itself a moment after the writing stops,
  // and closes one without a question; it is off until it is turned on, and can be turned off again
  {
    const inFile = (name, words) => readFileSync(join(dirs.lib, name), 'utf8').includes(words);
    const panel = async () => {
      await shell.press('#tabs .home');
      await atStart();
      await shell.press('#more');
      await until(() => shell.ev('!document.querySelector("#panel").hidden'));
    };
    await panel();
    const offered = await shell.ev('[...document.querySelectorAll("#panel [data-auto]")].map((c) => [c.textContent, c.getAttribute("aria-pressed")])');
    const untold = await kitchen.ev('window.__kubushkaAuto');
    await shell.press('#panel [data-auto="true"]');
    const told = await until(() => kitchen.ev('window.__kubushkaAuto === 2000'));
    await until(() => shell.ev('document.querySelector("#panel [data-auto=true]").getAttribute("aria-pressed") === "true"'));
    const keptOn = JSON.parse(readFileSync(join(dirs.data, 'settings.json'), 'utf8')).auto;
    await shell.shot('settings-saving.png');
    await shell.key('Escape');
    // a notebook that lies open: written, and in its file a moment later, with its dot gone
    await shell.press('#tabs .tab[title="Kitchen"]');
    await until(async () => (await tabsNow())[0][1]);
    await writeIn(kitchen, 1180, 640, 'qvx kept without a word');
    const began = Date.now();
    const byItself = await until(() => inFile('Kitchen.html', 'qvx kept without a word'), 8000), took = Date.now() - began;
    const dotGone = await until(async () => !(await touched(kitchen)) && !(await tabsNow())[0][2]);
    // one that is opened afterwards is told as well; closed with something unsaved, it is saved, and nobody is asked
    await shell.press('#tabs .home');
    await atStart();
    await shell.press('.book[data-file="Diary.html"] .cover');
    const later = await book('Diary.html');
    const toldToo = await until(() => later.ev('window.__kubushkaAuto === 2000 && typeof kubushka === "object" && !!kubushka.ex'), 15000);
    await writeIn(later, 1180, 660, 'qvx at the closing of it');
    await tabX('Diary');
    const closedIt = await until(async () => (await tabsNow()).length === 1);
    const unasked = await barNow();
    const atClosing = inFile('Diary.html', 'qvx at the closing of it');
    later.close();
    // turned off again, a notebook waits to be saved, as before
    await panel();
    await shell.press('#panel [data-auto="false"]');
    const off = await until(() => kitchen.ev('window.__kubushkaAuto === 0'));
    const keptOff = JSON.parse(readFileSync(join(dirs.data, 'settings.json'), 'utf8')).auto;
    await shell.key('Escape');
    await shell.press('#tabs .tab[title="Kitchen"]');
    await until(async () => (await tabsNow())[0][1]);
    await writeIn(kitchen, 1180, 700, 'qvx left for a hand');
    await sleep(3500);
    const waits = [await touched(kitchen), inFile('Kitchen.html', 'qvx left for a hand')];
    await kitchen.ev('kubushka.save()');
    await until(async () => !(await touched(kitchen)));
    check('told to, the launcher has its notebooks save themselves a moment after the writing stops - those that lie open and those opened later - and closes one without a question; it is off until then, and can be turned off again',
      offered.length === 2 && offered[0].join() === 'when I say so,true' && offered[1].join() === 'by itself,false' && !untold && !!told && keptOn === true && !!byItself && !!dotGone && !!toldToo && !!closedIt && unasked === null && atClosing && !!off && keptOff === false && !!waits[0] && waits[1] === false,
      JSON.stringify([offered, untold, told, keptOn, !!byItself, took, dotGone, toldToo, closedIt, unasked, atClosing, off, keptOff, waits]));
  }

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
  const copied = existsSync(join(dirs.lib, 'Journal 2.html')) && twins(join(dirs.lib, 'Journal 2.html'), join(dirs.lib, 'Journal.html'));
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
  const refused = [await until(toastNow), existsSync(join(dirs.lib, 'Journal 2.html')), twins(join(dirs.lib, 'Journal.html'), join(dirs.lib, 'Journal 2.html'))];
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
  const twin = [twins(join(dirs.lib, 'Blank one 2.html'), join(dirs.lib, 'Blank one.html')), await badge('Blank one 2.html'), await badge('Blank one.html')];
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

  // -- notebooks that carry an earlier Kubushka: the way to the launcher's own is on their cards
  await shell.press('#tabs .home');
  await atStart();
  // (a notebook from the time of Alea, if the test was given one, carries an earlier program as well - and is brought up with the others)
  const olden = process.env.KUBUSHKA_OLD ? 1 : 0;
  const thumbsBefore = readdirSync(join(dirs.data, 'thumbs')).length;
  const noneStale = await shell.ev('[document.querySelectorAll(".chip.update").length, !!document.querySelector("#update-all")].join()');
  writeFileSync(join(dirs.lib, 'Earlier.html'), earlier(notesOf('Earlier')));
  writeFileSync(join(dirs.lib, 'Earlier too.html'), earlier(notesOf('Earlier too')));
  await until(() => shell.ev('document.querySelectorAll(".chip.update").length === ' + (2 + olden) + ' && !!document.querySelector("#update-all")'));
  const offeredU = await shell.ev('[[...document.querySelectorAll(".chip.update")].map((c) => c.closest(".book").dataset.file).sort().join(), document.querySelector("#update-all").textContent, document.querySelector(".chip.update").title]');
  // (one of them is open and holds what is not saved: that one is left as it is)
  await shell.press('.book[data-file="Earlier.html"] .cover');
  const ea = await book('Earlier.html');
  await until(async () => (await probe(ea)).blocks >= 1, 15000);
  await sleep(600);
  await writeIn(ea, 1180, 520, 'written before the update');
  await until(() => touched(ea));
  await shell.press('#tabs .home');
  await atStart();
  await shell.press('#update-all');
  await until(() => shell.ev('document.querySelectorAll(".chip.update:not(:disabled)").length === 1 && !document.querySelector("#update-all")'), 12000);
  const copies = () => readdirSync(dirs.data).filter((n) => n.startsWith('library-')).flatMap((d) => { try { return readdirSync(join(dirs.data, d, 'before-update')).map((n) => [n.replace(/^\S+ /, ''), readFileSync(join(dirs.data, d, 'before-update', n), 'utf8')]); } catch { return []; } });
  const afterAll = [await toastNow(), readFileSync(join(dirs.lib, 'Earlier too.html'), 'utf8') === renew(latest, earlier(notesOf('Earlier too'))), readFileSync(join(dirs.lib, 'Earlier.html'), 'utf8') === earlier(notesOf('Earlier')),
    copies().length === 1 + olden && copies().some((c) => c[0] === 'Earlier too.html' && c[1] === earlier(notesOf('Earlier too')))];
  // (saved, it still carries the earlier program - it saves itself with what it has -, and is then given the new one where it is open)
  await ea.ev('kubushka.save()');
  await until(async () => !(await touched(ea)));
  const savedOld = readFileSync(join(dirs.lib, 'Earlier.html'), 'utf8');
  await until(() => shell.ev('!!document.querySelector(\'.book[data-file="Earlier.html"] .chip.update:not(:disabled)\')'));
  await shell.press('.book[data-file="Earlier.html"] .chip.update');
  await until(() => shell.ev('document.querySelectorAll(".chip.update").length === 0'), 12000);
  const toast2 = await toastNow();
  await shell.press('#tabs .tab[title="Earlier"]');
  const renewed = await until(async () => { try { return (await ea.ev('document.querySelector(\'script[data-src="README.md"]\').textContent.startsWith("An earlier one.")')) === false && (await probe(ea)).blocks >= 1 && JSON.stringify(await texts(ea)).includes('written before the update'); } catch { return false; } }, 15000);
  const afterOne = [savedOld.includes('written before the update') && program(savedOld).mark === po.mark, readFileSync(join(dirs.lib, 'Earlier.html'), 'utf8') === renew(latest, savedOld), JSON.stringify(await texts(ea)).includes('written before the update'), await touched(ea),
    copies().length === 2 + olden && copies().some((c) => c[0] === 'Earlier.html' && c[1] === savedOld)];
  check('a notebook that carries an earlier Kubushka has "update" on its card, and several of them "update all": each is given the launcher\'s program around its own notes, and what it was before is kept; one that is open and not saved is left alone until it is saved, and is then read anew where it is open',
    noneStale === olden + ',false' && offeredU[0] === 'Earlier too.html,Earlier.html' + (olden ? ',Old one.html' : '') && offeredU[1] === `update all (${2 + olden})` && offeredU[2] === WORDS.en.update_hint && /Earlier too/.test(afterAll[0]) && afterAll.slice(1).every(Boolean) &&
    /“Earlier” carries the latest/.test(toast2) && renewed && afterOne[0] && afterOne[1] && afterOne[2] && !afterOne[3] && afterOne[4],
    JSON.stringify([noneStale, offeredU, afterAll, toast2, renewed, afterOne, copies().map((c) => c[0])]));
  await shell.shot('updated.png');
  ea.close();
  await tabX('Earlier');
  await shell.press('#tabs .home');
  await atStart();
  for (const n of ['Earlier.html', 'Earlier too.html']) rmSync(join(dirs.lib, n));
  await until(async () => !(await card('Earlier.html')) && !(await card('Earlier too.html')));
  // (and the picture of the one that was open goes with it)
  await until(() => readdirSync(join(dirs.data, 'thumbs')).length <= thumbsBefore, 5000);
  await sleep(400);

  // -- a notebook under lock: no picture of it lies in the open, and nothing is told of what is in it
  await shell.press('#tabs .home');
  await atStart();
  const hadPicture = (await card('Journal.html'))[2];
  // (a picture that is still being taken would be counted too late: wait until none comes or goes any more)
  const thumbs = () => readdirSync(join(dirs.data, 'thumbs')).length;
  for (let was = -1, calm = 0; calm < 4; ) { const n = thumbs(); calm = n === was ? calm + 1 : 0; was = n; await sleep(400); }
  const pictures = thumbs();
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
  await until(() => thumbs() === pictures - 1, 4000);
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

  // -- a notebook is taken out of the strip into a window of its own, with another one beneath - and put back
  {
    const windows = () => main.ev(`(() => { const { BrowserWindow } = require('electron'); return BrowserWindow.getAllWindows().map((w) => ({ page: w.webContents.getURL().split('/').pop(), title: w.getTitle(), at: w.getBounds(), shown: w.contentView.children.filter((v) => v.webContents && v.getVisible()).map((v) => ({ page: decodeURIComponent(v.webContents.getURL().split('/').pop().split('?')[0]), at: v.getBounds() })) })); })()`);
    const ownPage = async () => { const t = await until(async () => (await targets()).find((x) => x.url.endsWith('own.html'))); return t ? attach(t) : null; };
    const noOwn = () => until(async () => !(await targets()).some((x) => x.url.endsWith('own.html')));
    await loose.ev('window.theSame = 1');
    const other = (await tabsNow()).map((t) => t[0]).find((n) => n !== 'Loose leaf');
    await shell.press('#tabs .tab[title="Loose leaf"] .apart');
    let own = await ownPage();
    await until(() => own.ev('!!document.querySelector(".tab .name")'));
    // (the launcher shows the notebook that lay beside it, its own window shows the notebook - both at once)
    const both = await until(async () => { const w = await windows(), l = w.find((x) => x.page === 'shell.html'), o = w.find((x) => x.page === 'own.html'); return l && o && l.shown.length === 1 && l.shown[0].page === other + '.html' && o.shown.length === 1 && o.shown[0].page === 'Loose leaf.html' && o.shown[0].at.y === 38 && o.shown[0].at.width === o.at.width && o.at.width < l.at.width && [l, o]; });
    const strip = await tabsNow();
    const said = await own.ev('[document.title, document.querySelector(".tab .name").textContent, [...document.querySelectorAll("button")].map((b) => b.title)]');
    const same = await loose.ev('window.theSame');
    await sleep(400);
    await own.shot('own-strip.png');
    windowShot('window-undocked.png');
    const refused = await own.ev(`launcher.ask("trash", ${JSON.stringify(other + '.html')}).then(() => "done", () => "refused")`);
    check('a notebook can be taken out of the strip into a window of its own - the very page that was open - while the launcher shows another one beneath; that window may ask for nothing but what is its own',
      !!both && strip.length === 1 && strip[0][0] === other && strip[0][1] && said[0] === 'Loose leaf — Kubushka' && said[1] === 'Loose leaf' && said[2].join('|') === 'back among the tabs|close' && same === 1 && refused === 'refused' && existsSync(join(dirs.lib, other + '.html')), JSON.stringify([await windows(), strip, said, same, refused]));

    // (what is written there is saved into its file; closed unsaved it asks, in its own window)
    await writeIn(loose, 300, 420, 'written apart');
    const dot = await until(() => own.ev('!!document.querySelector(".tab .unsaved")'));
    await own.press('.tab .x');
    const barOwn = () => own.ev('document.querySelector("#bar").hidden ? null : [document.querySelector("#bar b").textContent, [...document.querySelectorAll("#bar .chip")].map((b) => b.textContent)]');
    const asks = await until(barOwn), notThere = await barNow();
    await own.shot('own-unsaved.png');
    await own.press('#bar .chip', 'stay');
    const stays = await until(async () => (await barOwn()) === null);
    await loose.ev('kubushka.save()');
    const kept = await until(() => readFileSync(join(dirs.else, 'Loose leaf.html'), 'utf8').includes('written apart'));
    await until(async () => !(await touched(loose)));
    check('… it shows there whether it is saved, is saved into its file, and asks in its own window before it is closed unsaved', dot && asks && /Loose leaf/.test(asks[0]) && asks[1].join('|') === 'save|close anyway|stay' && notThere === null && stays && kept, JSON.stringify([dot, asks, notThere, stays, kept]));

    // (opened once more while it lies apart: its window, not a second copy of it)
    const third = start([join(dirs.else, 'Loose leaf.html')]);
    await until(() => third.exitCode !== null, 5000);
    await sleep(300);
    const once = (await targets()).filter((t) => t.url.includes('Loose%20leaf.html')).length;
    // (back by the button; out again by pulling its tab down; back and out with the key)
    await own.press('.tab .apart');
    const back = await until(async () => (await tabsNow()).some((t) => t[0] === 'Loose leaf' && t[1])) && await noOwn();
    own.close();
    const tab = await shell.ev('(() => { const r = document.querySelector(\'#tabs .tab[title="Loose leaf"] .name\').getBoundingClientRect(); return [r.left + 10, r.top + r.height / 2]; })()');
    await shell.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: tab[0], y: tab[1], button: 'left', buttons: 1, clickCount: 1 });
    for (const dy of [10, 40, 120]) await shell.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: tab[0], y: tab[1] + dy, button: 'left', buttons: 1 });
    const pulling = await shell.ev('document.documentElement.classList.contains("pulling")');
    await shell.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: tab[0], y: tab[1] + 120, button: 'left', buttons: 0, clickCount: 1 });
    const pulled = !!(await ownPage()) && (await tabsNow()).length === 1;
    await hot(loose, 'D', 'control', 'shift');
    const docked = await until(async () => (await tabsNow()).some((t) => t[0] === 'Loose leaf' && t[1])) && await noOwn();
    await hot(loose, 'D', 'control', 'shift');
    own = await ownPage();
    const again2 = !!own && await until(async () => (await tabsNow()).length === 1), still = await loose.ev('window.theSame');
    check('… it goes back among the tabs by its button, comes out again when its tab is pulled down, and goes both ways with Ctrl+Shift+D; opened once more it is not opened twice', once === 1 && back && pulling && pulled && docked && again2 && still === 1, JSON.stringify([once, back, pulling, pulled, docked, again2, still]));
    if (own) own.close();
  }

  // -- notebooks of the folder link into each other - a link leads into the other one, where it points; what links
  // into a notebook is known in it; one without a name for links is given one when it is linked to -, and the
  // overview finds what is inside them: sheets by their titles and tags, dice by their names, single notes
  {
    const html = readFileSync(join(root, 'kubushka.html'), 'utf8');
    const withStore = (st) => html.replace(/(<script type="application\/json" id="store">)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(st) + b);
    const cam = { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] };
    writeFileSync(join(dirs.lib, 'Linked A.html'), withStore({ v: 1, stamp: '', rev: 3, lang: 'en', id: 'aaaaaa1111', next: 10, cam,
      dice: [{ f: [{ b: [[1, 0.08, 0.08, 0.5, 0.03, '# Alpha\nsee [[@bbbbbb2222/^b5|the deep note]] and [[@bbbbbb2222|Linked B]]']] }, {}, {}, {}, {}, {}] }] }));
    writeFileSync(join(dirs.lib, 'Linked B.html'), withStore({ v: 1, stamp: '', rev: 3, lang: 'en', id: 'bbbbbb2222', next: 10, cam,
      dice: [{ n: 'Quarry die', f: [{ b: [[4, 0.08, 0.08, 0.5, 0.03, '# Beta\nfront words']] }, { n: 'Granite sheet', t: '#stone', b: [[5, 0.1, 0.1, 0.5, 0.03, '# Deep note\nabout granite and marble']] }, {}, {}, {}, {}] }] }));
    writeFileSync(join(dirs.lib, 'Unnamed.html'), withStore({ v: 1, stamp: '', rev: 3, lang: 'en', next: 10, cam, dice: [{ f: [{ b: [[1, 0.1, 0.1, 0.5, 0.03, '# Unnamed\nno name for links yet']] }, {}, {}, {}, {}, {}] }] }));
    // (and a notebook that carries an earlier Kubushka, which cannot be told where to go: KUBUSHKA_EARLIER names a real one,
    // else it is this one without the word for that)
    const older = (process.env.KUBUSHKA_EARLIER ? readFileSync(process.env.KUBUSHKA_EARLIER, 'utf8') : html.replace('go: (what) =>', 'gone: (what) =>')).replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b);
    writeFileSync(join(dirs.lib, 'Older stone.html'), older.replace(/(<script type="application\/json" id="store">)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify({ v: 1, stamp: '', rev: 3, lang: 'en', next: 30, cam,
      dice: [{ f: [{ b: [[20, 0.08, 0.08, 0.5, 0.03, '# Old front\nwords']] }, {}, { n: 'Basalt sheet', b: [[21, 0.1, 0.1, 0.5, 0.03, '# Basalt note\nabout basalt']] }, { b: [[22, 0.1, 0.1, 0.5, 0.03, '# Pumice note\nlight']] }, {}, {}] }] }) + b));
    await shell.press('#tabs .home');
    await atStart();
    await until(async () => (await card('Linked A.html')) && (await card('Linked B.html')) && (await card('Unnamed.html')) && (await card('Older stone.html')));
    const hitsNow = () => shell.ev('document.querySelectorAll(".hit").length ? [...document.querySelectorAll(".found")].map((f) => [f.querySelector("h3").textContent, [...f.querySelectorAll(".hit")].map((h) => h.dataset.go + " " + h.querySelector(".kind").textContent + " " + h.querySelector(".what b").textContent)]) : null');
    const seekFor = async (words) => { await shell.ev('(() => { const f = document.querySelector("#find"); f.value = ""; f.dispatchEvent(new Event("input")); document.querySelector("#grid").replaceChildren(); })()'); await shell.press('#find'); await shell.type(words); return until(hitsNow); };
    await shell.press('#inside');
    const toggled = await shell.ev('[document.querySelector("#inside").getAttribute("aria-pressed"), document.querySelector("#find").placeholder]');
    const granite = await seekFor('granite');
    const quarry = await seekFor('quarry');
    const nothing = await (async () => { await shell.ev('(() => { const f = document.querySelector("#find"); f.value = ""; f.dispatchEvent(new Event("input")); })()'); await shell.press('#find'); await shell.type('zzqqxx'); return until(() => shell.ev('(document.querySelector("#grid .nothing") || {}).textContent')); })();
    await seekFor('granite');
    await shell.shot('inside.png');
    // (what is found opens its notebook there)
    await shell.press('.hit[data-go="^b5"]');
    const b = await book('Linked B.html');
    await until(() => b.ev('!!(window.kubushka && kubushka.probe)'), 15000);
    const opened = await until(async () => { const q = await probe(b); return q.front && q.front[1] === 1 && q.front; }, 8000);
    // (the notebook asks the folder about the others, at its own address)
    const askB = (path, body) => b.ev(`fetch('.kubushka/${path}${body ? '?' + new URLSearchParams(body) : ''}').then(async (r) => [r.status, r.status === 200 ? await r.json() : null])`);
    const told = await askB('books');
    const into = await askB('in');
    // (what is found in a notebook that carries an earlier Kubushka is gone to as well: the first note of the sheet
    // that was found, the note that was found - in a notebook that is opened for it, and in one that lies open)
    await shell.press('#tabs .home');
    await atStart();
    const basalt = await seekFor('basalt');
    await shell.press('.hit[data-go="§0.2"]');
    const old = await book('Older stone.html');
    await until(() => old.ev('!!(window.kubushka && kubushka.probe)'), 15000);
    const oldSheet = await until(async () => { const q = await probe(old); return q.front && q.front[1] === 2 && !(await old.ev('!!kubushka.go')); }, 12000);
    await shell.press('#tabs .home');
    await atStart();
    await seekFor('pumice');
    await shell.press('.hit[data-go="^b22"]');
    const oldNote = await until(async () => { const q = await probe(old); return q.front && q.front[1] === 3 && (await tabsNow()).find((x) => x[0] === 'Older stone')?.[1]; }, 12000);
    const oldCard = ((await card('Older stone.html')) || []).join(' ');
    // (given a name for links, it keeps it - though its own program knows of none and saves without it)
    const stoneName = ((await askB('name', { file: 'Older stone.html' }))[1] || {}).id || '';
    await sleep(800);
    await old.click(900, 600);
    await sleep(250);
    await old.type('kept by the old program');
    await old.key('Escape');
    let stoneKept = false;
    for (let i = 0; i < 10 && !stoneKept; i++) {
      await old.ev('kubushka.save()');
      await sleep(900);
      stoneKept = !!stoneName && readFileSync(join(dirs.lib, 'Older stone.html'), 'utf8').includes('kept by the old program') && nameOf(join(dirs.lib, 'Older stone.html')) === stoneName && !(await old.ev('!!kubushka.ex.touched()'));
    }
    old.close();
    await tabX('Older stone');
    // (a link from another notebook: it is followed there, into the note it points to)
    await shell.press('#tabs .home');
    await atStart();
    // (the chip pressed again: what was found is taken away at once, and the notebooks are laid out as before)
    await seekFor('granite');
    await shell.press('#inside');
    const backOut = !!(await until(() => shell.ev('!document.querySelector(".hit") && !document.querySelector("#grid.inside") && document.querySelector("#inside").getAttribute("aria-pressed") === "false"'), 3000));
    await shell.ev('(() => { const f = document.querySelector("#find"); f.value = ""; f.dispatchEvent(new Event("input")); return 1; })()');
    await until(() => shell.ev('!!document.querySelector(\'.book[data-file="Linked A.html"]\')'));
    await shell.ev('document.querySelector(\'.book[data-file="Linked A.html"]\').click()');
    const a = await book('Linked A.html');
    await until(() => a.ev('!!(window.kubushka && kubushka.probe)'), 15000);
    const askA = (path, body) => a.ev(`fetch('.kubushka/${path}${body ? '?' + new URLSearchParams(body) : ''}').then(async (r) => [r.status, r.status === 200 ? await r.json() : null])`);
    const names = await askA('names', { id: 'bbbbbb2222' });
    // (B is shown at its first sheet again, so that following the link has somewhere to go)
    await b.ev('kubushka.go("§0.0")');
    await until(async () => (await probe(b)).front[1] === 0);
    await until(() => a.ev('(() => { kubushka.mirror(); return [...document.querySelectorAll("#mirror a")].some((x) => x.textContent.trim().startsWith("the deep note")); })()'), 8000);
    await a.ev('(() => { kubushka.mirror(); [...document.querySelectorAll("#mirror a")].find((x) => x.textContent.trim().startsWith("the deep note")).click(); })()');
    const followed = await until(async () => { const t = await tabsNow(); const q = await probe(b); return t.find((x) => x[0] === 'Linked B')?.[1] && q.front[1] === 1 && [t.map((x) => x[0] + (x[1] ? '*' : '')).join(), q.front]; }, 8000);
    // (a notebook without a name for links is given one when a link to it is written)
    const named = await askA('name', { file: 'Unnamed.html' });
    const nowNamed = nameOf(join(dirs.lib, 'Unnamed.html'));
    const refusedName = await askA('name', { file: '../x.html' });
    const noSuch = await askA('go', { id: 'zzzzzz9999', to: '' });
    a.close();
    b.close();
    await tabX('Linked A');
    await tabX('Linked B');
    await shell.press('#tabs .home');
    await atStart();
    check('notebooks of the folder link into each other: a link is followed into the other notebook, to the note it points to; a notebook learns from the folder which notebooks there are, what their notes are called and what links into it, and one without a name for links is given one; the overview finds inside them sheets by title and tags, dice by name, and single notes, notebook by notebook - and opens a notebook where something was found, one that carries an earlier Kubushka too, which also keeps the name for links it is given',
      toggled[0] === 'true' && toggled[1] === 'find inside the notebooks' && JSON.stringify(granite) === JSON.stringify([['Linked B', ['§0.1 ▢ Granite sheet', '^b5 ¶ Deep note']]]) && JSON.stringify(quarry) === JSON.stringify([['Linked B', ['⬡0 ⬡ Quarry die']]]) && /zzqqxx/.test(nothing || '')
      && JSON.stringify(basalt) === JSON.stringify([['Older stone', ['§0.2 ▢ Basalt sheet', '^b21 ¶ Basalt note']]]) && !!oldSheet && !!oldNote && stoneKept && backOut
      && !!opened && told[0] === 200 && told[1].me === 'bbbbbb2222' && told[1].books.some((x) => x.id === 'aaaaaa1111' && x.title === 'Linked A') && told[1].books.some((x) => x.file === 'Unnamed.html' && x.id === '')
      && into[0] === 200 && JSON.stringify(into[1].in.map((x) => [x.book, x.title, x.from, x.to])) === JSON.stringify([['aaaaaa1111', 'Linked A', 1, '^b5'], ['aaaaaa1111', 'Linked A', 1, '']])
      && JSON.stringify(names) === JSON.stringify([200, { names: [[4, 'Beta'], [5, 'Deep note']] }]) && !!followed && named[0] === 200 && named[1].id === nowNamed && /^[a-z2-9]{12}$/.test(nowNamed) && refusedName[0] === 404 && noSuch[0] === 404,
      JSON.stringify({ toggled, granite, quarry, nothing, basalt, oldSheet, oldNote, oldCard, stoneName, stoneKept, backOut, opened, told, into, names, followed, named, nowNamed, refusedName, noSuch }));
  }

  // -- quitting asks for every notebook that is not saved
  // (it lies in a window of its own by now, a smaller one; the question is asked in the launcher's)
  await writeIn(loose, 385, 300, 'not yet saved');
  if (!(await until(() => touched(loose)))) throw new Error('nothing was written in the window of its own');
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
  // -- a later launcher is told of on the overview, fetched from there, put in the place of the one that runs, and begun when that one is gone
  served = { digest: 'sha256:' + sumOfNewer, sums: sumOfNewer, body: NEWER };
  const appImage = join(tmp, 'Kubushka.AppImage');
  writeFileSync(appImage, 'the one that runs');
  chmodSync(appImage, 0o755);
  rmSync(join(tmp, 'begun'), { force: true });
  feedAsked.length = 0;
  shell.close();
  shell = null;
  await sleep(500);
  const third = start([], { KUBUSHKA_UPDATES: origin + '/latest', APPIMAGE: appImage });
  shell = await attach(await until(async () => (await targets()).find((x) => x.url.endsWith('shell.html'))));
  const news = () => shell.ev('document.querySelector("#news").hidden ? null : [document.querySelector("#news").dataset.step, document.querySelector("#news b").textContent, [...document.querySelectorAll("#news .chip")].map((c) => c.textContent).join("|"), (document.querySelector("#news i") || {}).textContent]');
  const offer = await until(news, 12000);
  await shell.shot('news.png');
  // (told not to look, it says nothing more; told to look again, it knows what it knew, and asks nobody twice in a day)
  await shell.press('#more');
  await until(() => shell.ev('!document.querySelector("#panel").hidden'));
  const mineShown = await shell.ev('document.querySelector("#version").textContent');
  await shell.press('#panel [data-look="false"]');
  const quiet = await until(async () => (await news()) === null);
  const keptOff = JSON.parse(readFileSync(join(dirs.data, 'settings.json'), 'utf8')).updates;
  await shell.press('#panel [data-look="true"]');
  const againU = await until(news);
  await shell.key('Escape');
  const askedOnce = feedAsked.filter((x) => x[0] === '/latest');
  await shell.press('#news .chip', 'update');
  const ready = await until(async () => { const n = await news(); return n && n[0] === 'ready' ? n : null; }, 12000);
  await shell.shot('news-ready.png');
  const replaced = readFileSync(appImage, 'utf8') === NEWER && (statSync(appImage).mode & 0o111) !== 0;
  const notYet = !existsSync(join(tmp, 'begun')) && third.exitCode === null;
  await shell.press('#news .chip', 'restart now');
  const left = await until(() => third.exitCode !== null, 15000);
  const begun = await until(() => existsSync(join(tmp, 'begun')) && readFileSync(join(tmp, 'begun'), 'utf8'), 8000);
  check('a later launcher is told of on the overview - with what is new, and a way to put it off -, fetched from there and put in the place of the one that runs; "restart now" leaves, and begins the new one when the old one is gone. Whoever is asked learns the program\'s name and number, nothing else',
    !!offer && offer[0] === 'found' && offer[1] === 'Kubushka 9.9.9 is out.' && offer[2] === 'update|what is new|later' && offer[3].includes(MINE) && mineShown.includes('Kubushka ' + MINE) && quiet && keptOff === false && !!againU &&
    askedOnce.length === 1 && /^Kubushka-launcher\/\d+\.\d+\.\d+$/.test(askedOnce[0][1]) && feedAsked.every((x) => x[2] === '') && !!ready && /Kubushka 9\.9\.9 is here/.test(ready[1]) && /^restart now/.test(ready[2]) && replaced && notYet && left && /^begun/.test(begun || ''),
    JSON.stringify([offer, mineShown, quiet, keptOff, againU, feedAsked, ready, replaced, notYet, left, begun]));
  // -- a launcher that cannot put a later one in its own place (it is no AppImage: begun from its folder,
  // say) tells of it all the same, and leads to the page of the release - with no button it has no use for
  shell.close();
  shell = null;
  await sleep(500);
  const fourth = start([], { KUBUSHKA_UPDATES: origin + '/latest' });
  shell = await attach(await until(async () => (await targets()).find((x) => x.url.endsWith('shell.html'))));
  const plainOffer = await until(news, 12000);
  const newsSaid = await shell.ev('document.querySelector("#news").textContent');
  check('a launcher that cannot fetch a later one itself tells of it and leads to the page of the release, and offers nothing else',
    !!plainOffer && plainOffer[0] === 'found' && plainOffer[1] === 'Kubushka 9.9.9 is out.' && plainOffer[2] === 'what is new|later' && !/null|undefined/.test(newsSaid) && fourth.exitCode === null,
    JSON.stringify([plainOffer, newsSaid]));
  feedServer.close();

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
  // (KEEP=dir: the notebooks of the test are left there, to be looked at)
  if (process.env.KEEP) { mkdirSync(process.env.KEEP, { recursive: true }); for (const n of readdirSync(dirs.lib)) copyFileSync(join(dirs.lib, n), join(process.env.KEEP, n)); }
  rmSync(tmp, { recursive: true, force: true });
}
console.log(failures ? `\n${failures} of ${done} failed` : `\nall well: ${done} checks`);
process.exit(failures ? 1 : 0);
