// Kubushka in a real browser: node tests/browser.mjs [path/to/kubushka.html]
//
// Drives a headless Chromium over the DevTools protocol - no dependencies, just
// Node (22 or later) and a Chromium or Chrome (set CHROME=/path/to/it if it is
// not called chromium). Build first: ./build.sh
//
// What is checked: the page starts; it is a quine (it writes itself out byte for
// byte); notes, links and backlinks; saving and opening again; the die turns
// squarely and its sheets fill the window and never scroll; zooming goes into the
// die under the sheet and out again, and that die is in the way of nothing; nothing comes to rest while Ctrl is held; notes
// are styled by the notebook's own CSS; notes
// can be dragged about; a pen draws with pressure; pictures are embedded; every
// language starts, the ones that read from the right mirrored.

import { spawn, spawnSync } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdtempSync, readFileSync, writeFileSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const file = resolve(process.argv[2] || join(root, 'kubushka.html'));
const bin = process.env.CHROME || 'chromium';
const CTRL = 2;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const scratch = mkdtempSync(join(tmpdir(), 'kubushka-test-'));

// ---------------------------------------------------------------- a small server

// The notebook is served from memory, so that a saved copy can be opened again.
const pages = new Map([['/kubushka.html', readFileSync(file)]]);
// Pages under /dav/ can be written back with PUT, as on a WebDAV server.
// (`slow`: how long a file that is written there is on its way; `coming`: how many have set out)
const dav = { puts: 0, refused: 0, tag: 1, slow: 0, coming: 0 };
// (what is asked for under /leak is written down: program shut in a closed room must never get this far)
const leaks = [];
// A folder of notebooks, as the launcher and the app keep one: what they answer at a notebook's address, under
// `.kubushka/` (see `library` in web/boot.js). A test says what it holds; what it was asked is written down.
const shelf = { on: false, me: '', books: [], in: [], names: {}, asked: [], slow: 0, told: false };
const server = createServer((req, rsp) => {
  const path = new URL(req.url, 'http://x').pathname;
  if (path.startsWith('/leak')) leaks.push(path);
  const lib = /^\/dav\/\.kubushka\/(\w+)$/.exec(path);
  if (lib && shelf.on) {
    const q = new URL(req.url, 'http://x').searchParams;
    const answer = (code, body) => { rsp.writeHead(code, { 'content-type': 'application/json' }); rsp.end(body === undefined ? '' : JSON.stringify(body)); };
    req.resume();
    req.on('end', () => {
      const body = Object.fromEntries([...q].filter(([k]) => k !== 'id' || lib[1] === 'go'));
      shelf.asked.push([lib[1], body, q.get('id') || '']);
      if (lib[1] === 'books') return void setTimeout(() => { shelf.told = true; answer(200, { me: shelf.me, books: shelf.books }); }, shelf.slow);
      if (lib[1] === 'in') return answer(200, { in: shelf.in });
      if (lib[1] === 'names') return shelf.names[q.get('id')] ? answer(200, { names: shelf.names[q.get('id')] }) : answer(404);
      if (lib[1] === 'go') return answer(shelf.books.some((b) => b.id === body.id) ? 204 : 404);
      if (lib[1] === 'name') {
        const b = shelf.books.find((x) => x.file === body.file);
        if (!b) return answer(404);
        if (!b.id) b.id = 'cccccc3333';
        return answer(200, { id: b.id });
      }
      answer(404);
    });
    return;
  }
  if (path.startsWith('/dav/') && req.method !== 'GET') {
    const etag = `"v${dav.tag}"`;
    if (req.method === 'OPTIONS') { rsp.writeHead(200, { dav: '1', allow: 'OPTIONS, GET, HEAD, PUT' }); rsp.end(); return; }
    if (req.method === 'HEAD') { rsp.writeHead(pages.has(path) ? 200 : 404, { etag }); rsp.end(); return; }
    if (req.method === 'PUT') {
      const chunks = [];
      req.on('data', (c) => chunks.push(c));
      req.on('end', () => {
        if (req.headers['if-match'] && req.headers['if-match'] !== etag) { dav.refused++; rsp.writeHead(412); rsp.end(); return; }
        dav.coming++;
        setTimeout(() => {
          pages.set(path, Buffer.concat(chunks));
          dav.puts++;
          dav.tag++;
          rsp.writeHead(204, { etag: `"v${dav.tag}"` });
          rsp.end();
        }, dav.slow);
      });
      return;
    }
  }
  const data = pages.get(path);
  if (!data) { rsp.writeHead(404); rsp.end(); return; }
  rsp.writeHead(200, { 'content-type': path.endsWith('.html') ? 'text/html; charset=utf-8' : 'image/svg+xml' });
  rsp.end(data);
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
server.on('upgrade', (req, socket) => { leaks.push(req.url); socket.destroy(); });
const origin = `http://127.0.0.1:${server.address().port}`;

// ---------------------------------------------------------------- a small driver

async function launch(url, { width = 1280, height = 800, phone = false, scheme = 'light', agent = '' } = {}) {
  const dir = mkdtempSync(join(scratch, 'profile-'));
  const proc = spawn(bin, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${dir}`, `--window-size=${width},${height}`,
    '--no-first-run', '--no-default-browser-check', '--disable-gpu', '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding',
    '--disable-background-timer-throttling', '--disable-features=CalculateNativeWinOcclusion,IntensiveWakeUpThrottling', '--hide-scrollbars',
    '--force-device-scale-factor=1', '--lang=en-US', '--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
  const port = await new Promise((res, rej) => {
    let buf = '';
    proc.stderr.on('data', (d) => { buf += d; const m = buf.match(/DevTools listening on ws:\/\/[^:]+:(\d+)\//); if (m) res(+m[1]); });
    proc.on('error', (e) => rej(new Error(`cannot start ${bin}: ${e.message}`)));
    proc.on('exit', () => rej(new Error('the browser went away: ' + buf)));
    setTimeout(() => rej(new Error('the browser did not start: ' + buf)), 20000);
  });
  const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const ws = new WebSocket(list.find((t) => t.type === 'page').webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const wait = new Map();
  const logs = [];
  ws.onmessage = (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && wait.has(m.id)) { const [res, rej] = wait.get(m.id); wait.delete(m.id); m.error ? rej(new Error(JSON.stringify(m.error))) : res(m.result); }
    else if (m.method === 'Runtime.exceptionThrown') logs.push(m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text);
  };
  const send = (method, params = {}) => new Promise((res, rej) => { wait.set(++id, [res, rej]); ws.send(JSON.stringify({ id, method, params })); });
  await send('Runtime.enable');
  await send('Page.enable');
  try { await send('Emulation.setFocusEmulationEnabled', { enabled: true }); } catch {}
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: phone });
  // (the device's paper is light, unless a test says it is dark)
  await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: scheme }] });
  // (a phone: fingers on glass, and no pointer)
  if (phone) await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
  // (and the browser it says it is: a phone with Android, say)
  if (agent) await send('Emulation.setUserAgentOverride', { userAgent: agent });
  // (after two fingers this browser, having no window, now and then stops giving the page frames - and then
  // holds every touch back for a second, so that a swipe reaches the page as a finger that rests. Before
  // a finger comes down the page is asked whether it still gets frames, and if not it is brought to the front)
  const frames = async () => (await send('Runtime.evaluate', { expression: 'new Promise((r) => { requestAnimationFrame(() => r(1)); setTimeout(() => r(0), 150); })', awaitPromise: true, returnByValue: true })).result.value;
  const fingers = async (type, pts, at = 0) => {
    if (type === 'touchStart' && !(await frames())) await send('Page.bringToFront');
    return send('Input.dispatchTouchEvent', { type, ...(at ? { timestamp: at } : {}), touchPoints: pts.map(([x, y], id) => ({ x, y, id, radiusX: 6, radiusY: 6, force: 0.5 })) });
  };
  const p = {
    logs,
    send,
    async eval(expr) {
      const r = await send('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
      return r.result.value;
    },
    probe: () => p.eval('kubushka.probe()'),
    loc: (name) => p.eval(`kubushka.locate(${JSON.stringify(name)})`),
    // A headless browser is lazy about animation frames: the frames are driven by hand.
    tick: (n = 1) => p.eval(`(()=>{for(let i=0;i<${n};i++)kubushka.ex.frame(performance.now()+1)})()`),
    async settle() {
      await sleep(450);
      for (let i = 0; i < 100; i++) { await p.tick(); await sleep(40); if (!(await p.probe()).flying) break; }
      await p.tick(2);
    },
    async mouse(type, x, y, o = {}) {
      await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons: o.buttons ?? (type === 'mouseReleased' ? 0 : 1), clickCount: 1, modifiers: o.mod ?? 0 });
    },
    async drag(pts, o = {}) {
      // (a page that gets a frame only once a second gets a click only once a second too: no second click is a second one then)
      if (!(await frames())) await send('Page.bringToFront');
      await p.mouse('mouseMoved', pts[0][0], pts[0][1], { ...o, buttons: 0 });
      await p.mouse('mousePressed', pts[0][0], pts[0][1], o);
      for (const q of pts.slice(1)) { await p.mouse('mouseMoved', q[0], q[1], o); await sleep(8); }
      const l = pts[pts.length - 1];
      await p.mouse('mouseReleased', l[0], l[1], o);
      await sleep(60);
    },
    click: (x, y) => p.drag([[x, y]]),
    // one finger: down, perhaps at rest for a while, along its way, and up
    async swipe(pts, rest = 0) {
      // (a tap says when it was made, as the glass of a phone does: this browser hands on a finger up to a second late
      // after one that rested, and a tap whose end waited for word of its beginning would be a finger that rests)
      const at = pts.length === 1 && !rest ? Date.now() / 1000 : 0;
      await fingers('touchStart', [pts[0]], at);
      if (rest) { await sleep(rest); await p.tick(2); }
      for (const q of pts.slice(1)) { await fingers('touchMove', [q]); await sleep(12); }
      await fingers('touchEnd', [], at && at + 0.04);
      await sleep(80);
      await p.tick(2);
    },
    tap: (x, y) => p.swipe([[x, y]]),
    // (in a narrow window a tap on small print brings it close and does no more: what was meant
    // is then tapped again, where it is now)
    async reach(where, how = 'tap') {
      const k = (await p.probe()).k;
      await p[how](...(await where()));
      await p.settle();
      if (Math.abs((await p.probe()).k / k - 1) > 1e-6) { await p[how](...(await where())); await p.tick(2); }
    },
    // what is under the three dots: a wide window shows all of it at once, a narrow one the groups - then one after the
    // other is opened, until `find` has found what it looks for. (Nothing is pressed yet: it says where it is.)
    async under(find, how = 'click') {
      const open = await p.probe();
      if (open.groups_btn) await p[how](...open.groups_btn); else if (!open.more) await p[how](...open.more_btn);
      await p.tick(3);
      let at = await find();
      const n = at ? 0 : (await p.probe()).groups.length;
      for (let i = 0; i < n && !at; i++) {
        await p[how](...(await p.probe()).groups[i]);
        await p.tick(3);
        at = await find();
        if (!at) { await p[how](...(await p.probe()).groups_btn); await p.tick(3); }
      }
      return at;
    },
    // two fingers, each from one place to another
    async pinch(a, b) {
      await fingers('touchStart', [a[0], b[0]]);
      for (let i = 1; i <= 12; i++) {
        const at = (q) => [q[0][0] + (q[1][0] - q[0][0]) * i / 12, q[0][1] + (q[1][1] - q[0][1]) * i / 12];
        await fingers('touchMove', [at(a), at(b)]);
        await sleep(12);
      }
      await fingers('touchEnd', []);
      await sleep(80);
      await p.tick(2);
    },
    // (wheel events sent the proper way wait for a frame that may never come)
    wheel: (x, y, dy, mod = 0) => p.eval(`document.getElementById('paper').dispatchEvent(new WheelEvent('wheel',{clientX:${x},clientY:${y},deltaY:${dy},ctrlKey:${!!(mod & 2)},altKey:${!!(mod & 1)},bubbles:true,cancelable:true}))`),
    ctrl: (down) => p.eval(`dispatchEvent(new KeyboardEvent('${down ? 'keydown' : 'keyup'}',{key:'Control',ctrlKey:${down},bubbles:true}))`),
    async type(text) { await send('Input.insertText', { text }); await sleep(60); },
    async key(key, mod = 0) {
      const vk = { Enter: 13, Escape: 27, ArrowUp: 38, ArrowDown: 40, ArrowLeft: 37, ArrowRight: 39, Home: 36, Backspace: 8, Delete: 46 }[key] ?? key.toUpperCase().charCodeAt(0);
      const base = { key, code: key.length === 1 ? 'Key' + key.toUpperCase() : key, windowsVirtualKeyCode: vk, modifiers: mod };
      await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...base });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
      await sleep(50);
    },
    async close() { try { ws.close(); } catch {} proc.kill(); await sleep(150); },
  };
  await send('Page.navigate', { url });
  // (a notebook under lock asks for its password before there is anything to see)
  for (let i = 0; i < 100; i++) { await sleep(100); if (await p.eval('(typeof kubushka === "object" && !!kubushka.ex) || !!document.getElementById("lock")').catch(() => false)) break; }
  await sleep(300);
  if (await p.eval('typeof kubushka === "object" && !!kubushka.ex').catch(() => false)) await p.tick(2);
  return p;
}

// ---------------------------------------------------------------- the checks

let failed = 0;
const check = (what, ok, detail = '') => {
  console.log(`${ok ? '  ok  ' : 'FAILED'} ${what}${ok || detail === '' ? '' : ' — ' + detail}`);
  if (!ok) failed++;
};
const near = (a, b, tol = 0.5) => Math.abs(a - b) <= tol;
// The notes inside a page (the page also carries its own source - and with it this test and its words).
const notesIn = (html) => (/<script[^>]*id="store"[^>]*>([\s\S]*?)<\/script>/.exec(String(html)) || ['', ''])[1];
const NOTES = `((html) => { const el = new DOMParser().parseFromString(html, 'text/html').getElementById('store'); return el ? el.textContent : ''; })`;
const W = 1280, H = 800;

let p = await launch(origin + '/kubushka.html?lang=en');
try {
  // it starts, on a sheet that fills the window
  let s = await p.probe();
  // (three tags lead to no note, and are meant to: the columns of the board the first notes set up)
  const TAGS = 3;
  check('starts with the welcome notes', s.blocks > 20 && s.dice >= 9 && s.dangling === TAGS, JSON.stringify(s));
  check('a sheet fills the window', near(s.k, Math.min(W, H)), `k = ${s.k}`);
  let home = await p.loc('Kubushka');
  check('the first note is in front and upright', home && home[6] > 0.99 && home[2] > 0 && home[3] > 0, JSON.stringify(home));

  // it is a quine
  const self = await p.eval('kubushka.serialize().html');
  const bytes = readFileSync(file, 'utf8');
  check('writes itself out byte for byte', self === bytes, `${self.length} against ${bytes.length} characters`);
  const srcs = await p.eval('Object.keys(kubushka.sources).length');
  check('carries its own source', srcs >= 20, `${srcs} files`);

  // a sheet that fills the window does not scroll
  for (let i = 0; i < 4; i++) await p.wheel(600, 400, 90);
  await p.tick(2);
  const still = await p.loc('Kubushka');
  check('the wheel does not scroll a sheet', near(still[0], home[0]) && near(still[1], home[1]), JSON.stringify(still));

  // writing, linking, backlinks
  await p.click(1120, 470);
  await p.type('# Test note\nleads to [[Kubushka]] and to [[Nowhere yet]]');
  await p.tick(2);
  // (with a mouse and keys the text field that takes the typing stays out of sight: the notebook writes the note itself)
  const deskField = await p.eval('(() => { const q = document.getElementById("quill"), cs = getComputedStyle(q); return [cs.opacity, cs.pointerEvents, q.getBoundingClientRect().width, document.activeElement === q, q.value.length]; })()');
  const deskProbe = await p.probe();
  await p.key('Escape');
  const s2 = await p.probe();
  check('a click on paper writes a note', s2.blocks === s.blocks + 1, `${s.blocks} → ${s2.blocks}`);
  check('with a mouse and keys the text field that takes the typing stays hidden and lies over no note: the notebook writes the note itself',
    deskField[0] === '0' && deskField[1] === 'none' && deskField[2] <= 3 && deskField[3] && deskField[4] > 20 && !!deskProbe.edit && !deskProbe.field, JSON.stringify([deskField, deskProbe.field]));
  check('its links are found, the dangling one too', s2.links === s.links + 2 && s2.dangling === TAGS + 1, `${s2.links} links, ${s2.dangling} dangling`);
  const note = await p.loc('Test note');
  check('the note is on the sheet, at the height of the click', note && note[0] > 0 && note[0] + note[2] <= W && near(note[1], 470, 30), JSON.stringify(note));

  // a note that is not being written in moves when it is dragged
  await p.drag([[note[0] + 30, note[1] + 12], [note[0] + 50, note[1] + 30], [note[0] + 60, note[1] + 90], [note[0] + 30, note[1] + 132]]);
  await p.tick(2);
  const moved = await p.loc('Test note');
  check('dragging a note moves it', near(moved[0], note[0], 3) && near(moved[1], note[1] + 120, 3), `${JSON.stringify(note)} → ${JSON.stringify(moved)}`);

  // ... the middle of the sheet included: the die that lies under it is not in the way of anything
  const lair = [W / 2 - 0.0425 * W, H / 2 - 0.0425 * H, W / 2 + 0.0425 * W, H / 2 + 0.0425 * H];
  const grab = [moved[0] + 30, moved[1] + 12];
  const path = [];
  for (let i = 0; i <= 12; i++) path.push([grab[0] + (W / 2 + 20 - grab[0]) * i / 12, grab[1] + (H / 2 + 5 - grab[1]) * i / 12]);
  await p.drag(path);
  await p.tick(2);
  const kept = await p.loc('Test note');
  const across = kept[0] < lair[2] && kept[0] + kept[2] > lair[0] && kept[1] < lair[3] && kept[1] + kept[3] > lair[1];
  check('a note is dragged across the middle of the sheet and lies where it is let go', across && near(kept[0], moved[0] + W / 2 + 20 - grab[0], 3) && near(kept[1], moved[1] + H / 2 + 5 - grab[1], 3), `${JSON.stringify(kept)} against ${JSON.stringify(lair)}`);
  await p.drag([[kept[0] + 30, kept[1] + 12], [kept[0] + 60, kept[1] + 40], [moved[0] + 30, moved[1] + 12]]);
  await p.tick(2);

  // a note written into the middle of the sheet is a note of the sheet: it is not written on
  // the die under it, it stays where it was begun as it grows, and nothing makes way
  const atRest = await p.probe();
  await p.click(W / 2 - 10, H / 2 - 50);
  await p.type('# Midway\none\ntwo\nthree\nfour');
  await p.tick(2);
  const typing = await p.probe();
  const begunAt = await p.loc('Midway');
  await p.key('Escape');
  await p.tick(2);
  const leftAt = await p.loc('Midway');
  check('the middle of a sheet is paper like the rest of it: a click there writes on the sheet, and the note stays where it was begun',
    atRest.dive === 0 && atRest.here === 0 && !atRest.diving && typing.edit && typing.edit.die === 0 && typing.blocks === s2.blocks + 1 && typing.dice === atRest.dice
    && near(begunAt[0], W / 2 - 10, 12) && begunAt[1] < H / 2 && begunAt[1] + begunAt[3] > H / 2 && near(leftAt[0], begunAt[0], 0.5) && near(leftAt[1], begunAt[1], 0.5),
    JSON.stringify([atRest.dive, atRest.here, typing.edit && typing.edit.die, typing.blocks - s2.blocks, begunAt, leftAt]));

  // ink drawn across the middle goes straight across it
  await p.key('d');
  await p.eval(`(() => {
    const c = document.getElementById('paper');
    const ev = (type, x, y) => c.dispatchEvent(new PointerEvent(type, { pointerId: 1, pointerType: 'mouse', clientX: x, clientY: y, pressure: 0.5, button: 0, buttons: type === 'pointerup' ? 0 : 1, bubbles: true, isPrimary: true }));
    ev('pointerdown', 520, 398);
    for (let x = 530; x <= 770; x += 10) ev('pointermove', x, 398 + (x % 20) / 10);
    ev('pointerup', 770, 398);
    ev('pointerdown', 640, 330);
    for (let y = 340; y <= 470; y += 65) ev('pointermove', 641, y);
    ev('pointerup', 641, 470);
  })()`);
  await p.key('w');
  await p.tick(2);
  const inked = await p.probe();
  // (how tall the first of the two lines is, on the paper: it was drawn level)
  const lineTall = await p.eval(`(() => { const all = JSON.parse(kubushka.notes()).dice[0].f[0].s, l = all[all.length - 2], ys = l[6].filter((_, i) => i % 3 === 1); return (Math.max(...ys) - Math.min(...ys)) * l[4]; })()`);
  check('ink drawn across the middle of a sheet goes straight across it', inked.strokes === s2.strokes + 2 && inked.dice === atRest.dice && lineTall < 0.01, `${inked.strokes - s2.strokes} strokes, ${lineTall} tall`);

  // a picture kept in the notebook
  await p.click(1100, 150);
  await p.type('![the die](kubushka.svg)');
  await p.key('Escape');
  await sleep(500);
  const media = await p.eval('JSON.stringify(kubushka.media.filter(Boolean).map(m => [m.src, m.state, m.w]))');
  check('a picture kept in the notebook is shown', /\["kubushka\.svg",1,\d+\]/.test(media), media);

  // a pen draws with its pressure
  await p.key('d');
  await p.eval(`(() => {
    const c = document.getElementById('paper');
    const ev = (type, x, y, pressure) => c.dispatchEvent(new PointerEvent(type, { pointerId: 7, pointerType: 'pen', clientX: x, clientY: y, pressure, button: 0, buttons: type === 'pointerup' ? 0 : 1, bubbles: true, isPrimary: true }));
    ev('pointerdown', 1000, 300, 0.1);
    for (let i = 1; i <= 20; i++) ev('pointermove', 1000 + i * 6, 300 + Math.sin(i / 3) * 12, 0.1 + i * 0.04);
    ev('pointerup', 1120, 300, 0);
  })()`);
  await p.key('w');
  const s3 = await p.probe();
  check('a pen stroke is ink on the paper', s3.strokes === inked.strokes + 1, `${inked.strokes} → ${s3.strokes}`);
  const notes = await p.eval('kubushka.notes().length');
  check('the notes can be exported', notes > 1000, `${notes} characters`);

  // turning: always squarely, the next sheet upright and filling the window
  await p.key('ArrowRight', CTRL);
  await p.settle();
  let side = await p.loc('Writing');
  s = await p.probe();
  check('Ctrl + arrow turns to the next sheet', side && side[6] > 0.99 && near(s.k, H) && side[2] > 0 && side[3] > 0, JSON.stringify(side));
  for (const key of ['ArrowDown', 'ArrowRight', 'ArrowUp', 'ArrowUp', 'ArrowLeft']) {
    await p.key(key, CTRL);
    await p.settle();
  }
  // whichever sheet is in front now: every note on it is upright (its box has positive width and height)
  const upright = await p.eval(`(() => ['Kubushka', 'Writing', 'Links', 'Drawing', 'Dice within dice', 'Colophon'].map(n => kubushka.locate(n)).filter(l => l && l[6] > 0.99).every(l => l[2] > 0 && l[3] > 0))()`);
  check('after any number of turns the sheet in front is upright', upright === true);
  // find leads back to the first note
  await p.key('/');
  await p.type('Kubushka');
  await p.key('Enter');
  await p.settle();
  const back = await p.loc('Kubushka');
  check('find leads to a note', back[6] > 0.99 && near(back[0], home[0], 1) && near(back[1], home[1], 1), JSON.stringify(back));

  // while Ctrl is held a half turned die stays as it is; letting go lets it come to rest
  await p.ctrl(true);
  await p.drag([[900, 300], [860, 302], [800, 303], [760, 303]], { mod: CTRL });
  await sleep(700);
  await p.tick(3);
  const held = await p.loc('Kubushka');
  check('nothing comes to rest while Ctrl is held', held[6] < 0.99 && held[6] > 0.5, `facing ${held[6]}`);
  await p.ctrl(false);
  await p.settle();
  const rest = await p.loc('Kubushka');
  check('letting go of Ctrl squares the die up again', rest[6] > 0.99 && near(rest[0], home[0], 1), JSON.stringify(rest));

  // the die under the middle of a sheet does not show while the view rests; on the way into it -
  // Ctrl and the wheel - it comes into sight, and the view goes into it, and out again
  const dieShut = await p.probe();
  await p.ctrl(true);
  for (let i = 0; i < 2; i++) await p.wheel(640, 400, -40, CTRL);
  for (let i = 0; i < 12; i++) { await p.tick(); await sleep(40); }
  const dieOpen = await p.probe();
  for (let i = 0; i < 7; i++) await p.wheel(640, 400, -40, CTRL);
  await p.ctrl(false);
  await p.settle();
  for (let i = 0; i < 12; i++) { await p.tick(); await sleep(40); }
  const inner = await p.probe();
  check('the die under the middle of a sheet shows on the way into it, with Ctrl and the wheel - and not while the view rests',
    dieShut.dive === 0 && !dieShut.diving && dieShut.here === 0 && dieOpen.diving && dieOpen.dive === 1 && dieOpen.here === 0 && inner.dive === 0 && !inner.diving, JSON.stringify([dieShut.dive, dieOpen.diving, dieOpen.dive, inner.dive, inner.diving]));
  check('Ctrl + wheel goes into the die on the sheet', inner.base !== 0 && inner.here === inner.base && near(inner.k, H), `die ${inner.base}, k = ${inner.k}`);
  for (let i = 0; i < 9; i++) await p.wheel(640, 400, 40, CTRL);
  await p.settle();
  for (let i = 0; i < 12; i++) { await p.tick(); await sleep(40); }
  const outer = await p.probe();
  check('… and out again', outer.base === 0 && outer.here === 0 && outer.dive === 0 && near(outer.k, H), `die ${outer.base}, k = ${outer.k}`);
  // the magnifying glass looks at the sheet, however close - at its middle too: it never ends up on the die there
  for (let i = 0; i < 12; i++) await p.wheel(640, 400, -40, 1);
  for (let i = 0; i < 6; i++) { await p.tick(); await sleep(40); }
  const glass = await p.probe();
  await p.key('h');
  await p.settle();
  const afterGlass = await p.probe();
  check('the magnifying glass stays on the sheet, however close it looks at its middle', glass.k > 100 * H && glass.base === 0 && glass.here === 0 && glass.dive === 0 && glass.dice === outer.dice && afterGlass.base === 0 && near(afterGlass.k, H), JSON.stringify([glass.k, glass.base, glass.here, glass.dive, afterGlass.k]));

  // a style sheet written in a note styles the notes it selects
  await p.key('/');
  await p.type('Styles');
  await p.key('Enter');
  await p.settle();
  const styled = await p.eval('kubushka.styled()');
  check('a style sheet in a note styles the tagged note', styled >= 1, `${styled} styled notes`);
  await p.click(1000, 520);
  await p.type('```css\n[data-title="Styles"] { border: 1px dashed red; }\n.note { opacity: .9 }\n```');
  await p.key('Escape');
  await p.tick(2);
  const restyled = await p.eval('kubushka.styled()');
  check('… by tag, by title, or all of them', restyled >= 3, `${restyled} styled notes`);
  await p.key('z', CTRL);
  await p.tick(2);
  await p.key('/');
  await p.type('Kubushka');
  await p.key('Enter');
  await p.settle();

  // every tool has its key; M opens the overview
  const tools = [];
  for (const k of ['d', 'l', 'w']) { await p.key(k); tools.push((await p.probe()).tool); }
  check('the tools have keys', tools.join() === '1,2,0', tools.join());
  await p.key('m');
  await p.tick(2);
  const over = await p.probe();
  check('M opens the overview', over.map === true && over.buttons > 20, `${over.buttons} things to click`);
  await p.key('m');
  await p.tick(2);
  check('… and closes it', (await p.probe()).map === false);

  // a talk: one slide follows the other - the sheets of the die, or what a note in hand links to
  {
    const before = await p.probe();
    await p.key('p');
    await p.settle();
    const begun = await p.probe();
    await p.key('Home');
    await p.settle();
    await p.key('ArrowRight');
    await p.settle();
    const second = await p.probe();
    check('P begins a talk of the sheets of the die, and of the dice on them', !!begun.talk && begun.talk.slides > 6 && begun.threads === 0 && begun.buttons === 3 && second.talk.at === 1, JSON.stringify([begun.talk, begun.buttons, second.talk]));
    await sleep(2800);
    await p.tick(2);
    check('… its steps leave the slide alone when no hand stirs', (await p.probe()).buttons === 0);
    await p.key('ArrowLeft');
    await p.settle();
    await p.key('Escape');
    await p.settle();
    const ended = await p.probe();
    check('… and Esc ends it, one step back from where it began', !ended.talk && ended.history === before.history + 1 && ended.buttons > 10, `${before.history} → ${ended.history}`);
    // the note that says where to go lists five sheets, and is made to show the motto too: six slides
    const at = await p.loc('What to look at next');
    await p.click(at[0] + 60, at[1] + 10);
    // (to the end of the note, as a keyboard says it; the text field tells the notebook a moment later where the caret went)
    for (const type of ['rawKeyDown', 'keyUp']) await p.send('Input.dispatchKeyEvent', { type, key: 'End', code: 'End', windowsVirtualKeyCode: 35, nativeVirtualKeyCode: 35, modifiers: CTRL });
    await sleep(300);
    await p.tick(2);
    await p.type('\n\n![[Motto]]');
    await p.tick(2);
    const held = await p.probe();
    await p.click(held.talk_btn[0], held.talk_btn[1]);
    await p.settle();
    const tour = await p.probe();
    await p.key('End');
    await p.settle();
    const last = await p.probe();
    check('a note in hand gives a talk of its links', !!held.edit && !!tour.talk && tour.talk.slides === 6 && tour.talk.at === 0 && !tour.edit, JSON.stringify([held.edit && held.edit.id, tour.talk]));
    check('… where a single note fills the window', last.talk.at === 5 && last.k > tour.k * 1.5, `${Math.round(tour.k)} → ${Math.round(last.k)}`);
    await p.click(last.talk_btn[0], last.talk_btn[1]);
    await p.settle();
    await p.key('b');
    await p.settle();
    await p.key('b');
    await p.settle();
    const home = await p.probe();
    await p.key('z', CTRL);
    await p.tick(2);
    check('… and back returns to where the talks began', !home.talk && home.history === before.history && Math.abs(home.k - before.k) < 1e-6 * before.k && home.base === before.base, `${home.history}`);
  }

  // sheets are kept as pictures: while nothing on a sheet changes it is not painted again -
  // and the picture is the sheet, as it looks painted stroke by stroke
  await sleep(1500);
  await p.tick(3);
  await sleep(300);
  await p.tick(3);
  const kept0 = await p.probe();
  await p.tick(6);
  const kept1 = await p.probe();
  check('a sheet is painted once and kept as a picture', kept0.layers >= 1 && kept1.layer_paints === kept0.layer_paints, `${kept0.layers} pictures, ${kept1.layer_paints - kept0.layer_paints} painted again`);
  const unlike = await p.eval(`(() => {
    const c = document.getElementById('paper'), x = c.getContext('2d');
    const grab = (on) => { kubushka.ex.layers(on); for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1); return x.getImageData(0, 0, c.width, c.height).data; };
    const a = grab(1), b = grab(0);
    kubushka.ex.layers(1);
    let n = 0, worst = 0;
    for (let i = 0; i < a.length; i += 4) { const d = Math.max(Math.abs(a[i] - b[i]), Math.abs(a[i + 1] - b[i + 1]), Math.abs(a[i + 2] - b[i + 2])); if (d > 8) n++; if (d > worst) worst = d; }
    return [n, worst];
  })()`);
  check('… and the picture is the sheet itself', unlike[0] === 0, `${unlike[0]} pixels differ, by up to ${unlike[1]}`);
  await p.tick(3);
  const paints0 = (await p.probe()).layer_paints;

  // Ctrl+F opens the search panel; what it finds is marked on the sheet
  await p.key('f', CTRL);
  await p.type('DIE');
  await p.tick(2);
  check('… and is painted anew when it changes', (await p.probe()).layer_paints > paints0, `${(await p.probe()).layer_paints - paints0} times`);
  const seek = await p.probe();
  check('Ctrl+F finds, and marks what it finds on the sheet', seek.prompt === 'DIE' && seek.found >= 5, `${seek.found} marked`);
  await p.key('Escape');
  await p.tick(2);
  check('… until the panel is closed', (await p.probe()).found === 0);

  // an empty sheet, on the die inside: tags for the sheet, and a style for it
  await p.key('/');
  await p.type('Inside');
  await p.key('Enter');
  await p.settle();
  await p.key('ArrowRight', CTRL);
  await p.settle();
  const bare = await p.probe();
  await p.click(bare.mark[0], bare.mark[1]);
  await p.tick(2);
  const asked = await p.probe();
  check('a click on the pips asks for the title of the sheet', asked.prompt === '' && asked.asks === 'title', JSON.stringify(bare.mark));
  await p.type('  The   plan ');
  await p.key('Tab');
  await p.tick(2);
  const second = await p.probe();
  check('… and Tab goes on to its tags: the title is kept', second.asks === 'tags' && second.prompt === '' && second.title === 'The plan', JSON.stringify([second.asks, second.prompt, second.title]));
  await p.type('draft, #plan');
  await p.key('Enter');
  await p.tick(2);
  const tagged = await p.probe();
  check('a sheet carries tags and a title', tagged.title === 'The plan' && tagged.tags === 'draft plan' && tagged.sheet_style === 0, tagged.tags);
  await p.click(250, 130);
  await p.type('# Plan\n```css\n.sheet[data-tag="plan"] { background: #fdf3c4; border: 6px solid #b5472f; }\n.sheet[data-tag="plan"] .note { color: rgb(90, 20, 20); }\n```');
  await p.key('Escape');
  await p.tick(2);
  const painted = await p.probe();
  check('a style sheet reaches a sheet by its tags', painted.sheet_style !== 0, `style ${painted.sheet_style}`);

  // what is set into a note has a corner to pull at
  await p.click(760, 110);
  await p.type('![the die](kubushka.svg)');
  await p.key('Escape');
  await sleep(400);
  await p.tick(3);
  const g0 = (await p.probe()).grips[0];
  await p.drag([[g0[0] + 1, g0[1] + 1], [g0[0] - 20, g0[1] - 20], [g0[0] - 50, g0[1] - 50], [g0[0] - 60, g0[1] - 60]]);
  await p.tick(3);
  const g1 = (await p.probe()).grips[0];
  const sizedLine = /!\[the die\|\d+\]\(kubushka\.svg\)/.test(await p.eval('kubushka.notes()'));
  check('pulling at the corner of a picture sizes it', g1[2] < g0[2] - 20 && near(g1[2] / g1[3], g0[2] / g0[3], 0.02) && sizedLine, `${g0[2]}×${g0[3]} → ${g1[2]}×${g1[3]}`);

  // HTML in a note is shown; its scripts run only when asked for
  await p.eval('window.ran = 0; addEventListener("message", (e) => { if (e.data === "ran") window.ran++; })');
  await p.click(250, 470);
  await p.type('```html\n<b>hello</b><script>parent.postMessage("ran", "*")</scr' + 'ipt>\n```');
  await p.key('Escape');
  await p.tick(3);
  await sleep(400);
  await p.tick(2);
  const frame = () => p.eval('(() => { const m = kubushka.media.find((m) => m && m.to && m.to.html !== undefined); return m && m.frame ? m.frame.getAttribute("sandbox") : "none"; })()');
  const shut = await frame();
  check('HTML in a note is shown without running its scripts', shut !== 'none' && !shut.includes('allow-scripts') && (await p.eval('window.ran')) === 0, shut);
  // (the head of the frame is the strip of paper above the living page)
  const top = await p.eval(`(() => { const m = kubushka.media.find((m) => m && m.to && m.to.html !== undefined); const r = m.frame.getBoundingClientRect(); return [r.left + 30, r.top - 8]; })()`);
  await p.click(top[0], top[1]);
  await p.tick(3);
  await sleep(400);
  await p.tick(2);
  await sleep(300);
  const open = await frame();
  check('… until its head is clicked', open.includes('allow-scripts') && (await p.eval('window.ran')) >= 1, `${open}, ran ${await p.eval('window.ran')}`);

  // a list holds what its filter lets through, a line for each: every line a link
  await p.click(760, 470);
  await p.type('{{list: "the die is cast"}}');
  await p.key('Escape');
  await p.tick(3);
  await p.click(790, 474);
  await p.settle();
  const motto = await p.loc('Motto');
  const there = await p.probe();
  check('a line of a list leads to what it lists', there.base === 0 && motto && motto[6] > 0.99, JSON.stringify(motto));
  await p.key('/');
  await p.type('Kubushka');
  await p.key('Enter');
  await p.settle();

  // the mark at a note's far corner: what links to it from elsewhere. One: a click goes there.
  await p.key('/');
  await p.type('Inside');
  await p.key('Enter');
  await p.settle();
  let marks = (await p.probe()).back_marks;
  check('a note linked from another sheet carries a mark', marks.length === 1, JSON.stringify(marks));
  await p.click(marks[0][0], marks[0][1]);
  await p.settle();
  const origin1 = await p.loc('Dice within dice');
  check('a click on it leads to the note that links here', (await p.probe()).base === 0 && origin1 && origin1[6] > 0.99, JSON.stringify(origin1));
  // Several: they are laid out to choose from.
  await p.key('/');
  await p.type('Kubushka');
  await p.key('Enter');
  await p.settle();
  const plain = await p.probe();
  await p.click(plain.back_marks[0][0], plain.back_marks[0][1]);
  await p.tick(2);
  const choice = await p.probe();
  check('… and when several notes do, they are laid out to choose from', plain.back_marks.length === 1 && choice.backs === true && choice.buttons >= plain.buttons + 2, `${plain.buttons} → ${choice.buttons} things to click`);
  await p.key('Escape');
  await p.tick(2);
  check('… until Esc', (await p.probe()).backs === false);

  // paper is free wherever nothing is written - also beside the short lines of a wide note
  await p.key('h');
  await p.settle();
  const title = await p.loc('Kubushka');
  const before = (await p.probe()).blocks;
  await p.click(title[0] + title[2] - 60, title[1] + 22);
  await p.type('beside the title');
  await p.tick(2);
  const beside = await p.probe();
  check('a click beside a short line of a wide note begins a new note', beside.blocks === before + 1 && beside.edit && beside.edit.text === 'beside the title', JSON.stringify(beside.edit));
  await p.key('Escape');
  // … and out at the far side of a wide sheet: a note begins where the click was
  // (wherever the paper is still free there)
  for (const y of [300, 470, 520, 210]) {
    await p.click(W - 170, y);
    await p.tick(2);
    const e = (await p.probe()).edit;
    if (e && e.text === '') break;
    await p.key('Escape');
  }
  await p.type('# Far out');
  await p.key('Escape');
  await p.tick(2);
  const far = await p.loc('Far out');
  check('a note begins where the click was, out to the edge of the sheet', far && near(far[0], W - 170, 3), JSON.stringify(far));
  for (let i = 0; i < 4; i++) await p.key('z', CTRL);
  await p.tick(2);

  // the line of a link leads to its note, wherever it is clicked (here: at its far end)
  const goTo = async (name) => { await p.key('/'); await p.type(name); await p.key('Enter'); await p.settle(); };
  const lines = (await p.probe()).lines;
  await p.click(lines[0][0], lines[0][1]);
  await p.settle();
  const linked = await p.loc('Writing');
  check('a click on the line of a link leads to its note', lines.length > 3 && linked && linked[6] > 0.99, JSON.stringify(linked));

  // a note too long for its sheet shows through a window that ends above the buttons, and is wound through it
  await goTo('Lists');
  let long = (await p.probe()).long;
  check('a note too long for its sheet ends above the buttons', long.length === 1 && long[0][3] < H - 46 && long[0][2] === 0, JSON.stringify(long));
  const paper = await p.loc('Lists');
  await p.wheel(long[0][0] - 120, 300, 200);
  await p.tick(2);
  let wound = (await p.probe()).long;
  const after = await p.loc('Lists');
  check('… the wheel winds it on, and the sheet stays', wound[0][2] > 50 && near(after[0], paper[0]) && near(after[1], paper[1]), JSON.stringify(wound));
  await p.drag([[wound[0][0], wound[0][1]], [wound[0][0], wound[0][1] - 100], [wound[0][0], wound[0][1] - 300]]);
  await p.tick(2);
  wound = (await p.probe()).long;
  check('… and so does the handle of its bar', wound[0][2] === 0, JSON.stringify(wound));
  await p.click(610, 560);
  await p.type('one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve');
  await p.tick(2);
  long = (await p.probe()).long;
  check('… and a note that grows long while it is written follows the caret', long.length === 2 && long[1][2] > 20 && long[1][3] < H - 46, JSON.stringify(long));
  await p.key('Escape');
  await p.tick(2);

  // saving: the saved page holds the notes, and is itself a notebook
  const last = await p.probe();
  const saved = await p.eval('kubushka.serialize().html');
  check('a changed notebook saves differently', saved !== bytes && notesIn(saved).includes('Test note'));
  pages.set('/saved.html', Buffer.from(saved, 'utf8'));
  writeFileSync(join(scratch, 'saved.html'), saved);
  check('no errors on the page', p.logs.length === 0, p.logs.join(' | '));
  await p.close();

  p = await launch(origin + '/saved.html?lang=en');
  const again = await p.probe();
  check('the saved notebook opens with its notes', again.blocks === last.blocks && again.strokes === last.strokes && again.links === last.links && !!(await p.loc('Test note')), JSON.stringify(again));
  const twice = await p.eval('kubushka.serialize().html');
  check('… and saves itself byte for byte', twice === saved);
  await p.close();

  // saving in place: the browser hands out a file once, and from then on the notebook is written to it
  const fakeDisk = `(() => {
    window.disk = { text: '', next: '', picks: 0, writes: 0 };
    window.showSaveFilePicker = async () => {
      disk.picks++;
      return {
        name: decodeURIComponent(location.pathname.split('/').pop()),
        queryPermission: async () => 'granted', requestPermission: async () => 'granted',
        getFile: async () => ({ text: async () => disk.text }),
        createWritable: async () => ({ write: async (t) => { disk.next = t; }, close: async () => { disk.text = disk.next; disk.writes++; } }),
      };
    };
  })()`;
  const write = async (x, y, words) => { await p.click(x, y); await p.type(words); await p.key('Escape'); await p.tick(2); };
  // (saving takes as long as writing the file does: wait until the notebook knows it is saved)
  const saveNow = async () => {
    await p.key('s', CTRL);
    for (let i = 0; i < 80; i++) { await sleep(100); if (!(await p.eval('kubushka.ex.touched()'))) break; }
    await p.tick(2);
  };
  p = await launch(origin + '/kubushka.html?lang=en');
  await p.eval(fakeDisk);
  await write(1120, 470, 'first words');
  await saveNow();
  let disk = await p.eval(`({ picks: disk.picks, writes: disk.writes, has: ${NOTES}(disk.text).includes("first words") })`);
  check('saving says so', /saved/.test((await p.probe()).toast || ''), (await p.probe()).toast);
  check('the first save asks for the file', disk.picks === 1 && disk.writes === 1 && disk.has, JSON.stringify(disk));
  await write(1120, 560, 'second words');
  await saveNow();
  disk = await p.eval(`({ picks: disk.picks, writes: disk.writes, has: ${NOTES}(disk.text).includes("second words"), same: disk.text === kubushka.serialize().html })`);
  check('… and every save after that writes over it, unasked', disk.picks === 1 && disk.writes === 2 && disk.has && disk.same, JSON.stringify(disk));
  // somebody else writes the file meanwhile: what they wrote is taken in, and both are written
  // (at saving, that is: the notebook is kept from looking at its file by itself - see below for that)
  await p.eval('kubushka.watch(false)');
  await p.eval(`(() => { const theirs = JSON.parse(${NOTES}(disk.text)); theirs.stamp = 'somebody-else'; theirs.dice[0].f[0].b.push([theirs.next++, 0.5, 0.9, 0.3, 0.02, 'written on another computer']); disk.text = disk.text.replace(/(<script[^>]*id="store"[^>]*>)[\\s\\S]*?(<\\/script>)/, (_, a, b) => a + JSON.stringify(theirs) + b); })()`);
  await write(1120, 620, 'third words');
  await saveNow();
  disk = await p.eval(`({ picks: disk.picks, writes: disk.writes, has: ${NOTES}(disk.text).includes("third words"), both: ${NOTES}(disk.text).includes("written on another computer"), toast: kubushka.probe().toast })`);
  check('a file that has changed on disk is merged with what is here, and both are written', disk.picks === 1 && disk.writes === 3 && disk.has && disk.both && /\+1/.test(disk.toast || ''), JSON.stringify(disk));
  // … but a file that is no notebook any more is not written over without a question
  await p.eval('disk.text = "something else entirely"');
  await write(1120, 680, 'fourth words');
  await saveNow();
  disk = await p.eval(`({ picks: disk.picks, writes: disk.writes, has: ${NOTES}(disk.text).includes("fourth words") })`);
  check('… and a file that is something else now is asked about again', disk.picks === 2 && disk.writes === 4 && disk.has, JSON.stringify(disk));
  check('no errors on the page', p.logs.length === 0, p.logs.join(' | '));
  await p.close();

  // served by something that takes PUT, the notebook goes back to where it came from
  pages.set('/dav/kubushka.html', readFileSync(file));
  p = await launch(origin + '/dav/kubushka.html?lang=en');
  await p.eval(fakeDisk);
  await write(1120, 470, '# Kept in place');
  await saveNow();
  disk = await p.eval('({ picks: disk.picks })');
  check('a notebook on a server that takes PUT saves itself there', dav.puts === 1 && disk.picks === 0 && notesIn(pages.get('/dav/kubushka.html')).includes('Kept in place'), `${dav.puts} PUT, ${disk.picks} questions`);
  await write(1120, 560, 'once more');
  await saveNow();
  check('… each time', dav.puts === 2 && pages.get('/dav/kubushka.html').toString('utf8') === (await p.eval('kubushka.serialize().html')), `${dav.puts} PUT`);
  // somebody else saves there meanwhile: the server refuses, their notes are taken in, and both go back
  await p.eval('kubushka.watch(false)');
  {
    const theirs = JSON.parse(notesIn(pages.get('/dav/kubushka.html')));
    theirs.stamp = 'somebody-else';
    theirs.dice[0].f[0].b.push([theirs.next++, 0.5, 0.9, 0.3, 0.02, 'saved from another computer']);
    pages.set('/dav/kubushka.html', Buffer.from(String(pages.get('/dav/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(theirs) + b)));
    dav.tag += 5;
  }
  await write(1120, 620, 'while somebody else saved');
  await saveNow();
  disk = await p.eval('({ picks: disk.picks, toast: kubushka.probe().toast })');
  const both = notesIn(pages.get('/dav/kubushka.html'));
  check('… and what somebody else has saved there meanwhile is merged, not written over', dav.puts === 3 && dav.refused === 1 && disk.picks === 0 && both.includes('while somebody else saved') && both.includes('saved from another computer') && /\+1/.test(disk.toast || ''), `${dav.puts} PUT, ${dav.refused} refused, ${JSON.stringify(disk)}`);
  // … and what is no notebook is left alone
  pages.set('/dav/kubushka.html', Buffer.from('not a notebook'));
  dav.tag += 5;
  await write(1120, 680, 'over something else');
  await saveNow();
  disk = await p.eval(`({ picks: disk.picks, has: ${NOTES}(disk.text).includes("over something else") })`);
  check('… but what is no notebook any more is not written over', dav.puts === 3 && dav.refused === 2 && disk.picks === 1 && disk.has && String(pages.get('/dav/kubushka.html')) === 'not a notebook', `${dav.puts} PUT, ${dav.refused} refused, ${JSON.stringify(disk)}`);
  pages.set('/dav/kubushka.html', Buffer.from(await p.eval('disk.text')));
  await p.close();
  p = await launch(origin + '/dav/kubushka.html?lang=en');
  check('what was saved there is what opens there', !!(await p.loc('Kept in place')) && p.logs.length === 0, p.logs.join(' | '));
  await p.close();

  // what is saved elsewhere while the notebook lies open - two notebooks on one file, as on two computers
  // with something between them that keeps their folders alike
  {
    pages.set('/dav/live.html', readFileSync(file));
    const writeIn = async (pg, x, y, words, leave = true) => { await pg.click(x, y); await pg.type(words); if (leave) await pg.key('Escape'); await pg.tick(2); };
    const saveIn = async (pg) => {
      await pg.key('s', CTRL);
      for (let i = 0; i < 80; i++) { await sleep(100); if (!(await pg.eval('kubushka.ex.touched()'))) break; }
      await pg.tick(2);
    };
    const has = (pg, words) => pg.eval(`kubushka.notes().includes(${JSON.stringify(words)})`);
    const state = (pg) => pg.eval('({ stamp: kubushka.stamp(), unsaved: !!kubushka.ex.changed(), toast: kubushka.probe().toast || "", draft: (() => { try { return JSON.parse(localStorage.getItem("kubushka:" + location.pathname)).base; } catch (e) { return null; } })() })');
    const a = await launch(origin + '/dav/live.html?lang=en');
    await writeIn(a, 1120, 560, '# Begun on A');
    await saveIn(a);
    const b = await launch(origin + '/dav/live.html?lang=en');
    // (each looks at the file when the check says so - until the check is about its looking by itself)
    await a.eval('kubushka.watch(false)');
    await b.eval('kubushka.watch(false)');
    let [puts, refused] = [dav.puts, dav.refused];

    // B is writing a note when A saves: nothing changes under B's hands; when the note is left, what A
    // saved comes in beside it, and what B wrote stays unsaved - with a draft that belongs to the file as it is now
    await writeIn(b, 1120, 470, 'B is writing', false);
    await writeIn(a, 1120, 620, 'while B writes');
    await saveIn(a);
    const held = [await b.eval('kubushka.lookAgain()'), await has(b, 'while B writes'), await b.eval('!!kubushka.ex.busy()')];
    await b.eval('kubushka.watch(true)');
    await b.key('Escape');
    let came = false;
    for (let i = 0; i < 50 && !came; i++) { await sleep(100); await b.tick(); came = await has(b, 'while B writes'); }
    await b.eval('kubushka.watch(false)');
    await sleep(1400);
    let [sa, sb] = [await state(a), await state(b)];
    check('what is saved elsewhere while a note is being written waits until the note is left, and is then taken in by itself; what was written here stays, unsaved, and its draft is one of the file as it now is',
      held[0] === false && held[1] === false && held[2] === true && came && (await has(b, 'B is writing')) && sb.unsaved && sb.stamp === sa.stamp && sb.draft === sb.stamp && /saved elsewhere/.test(sb.toast) && /\+1 ~0 −0 ⚠0/.test(sb.toast) && dav.puts === puts + 1 && b.logs.length === 0,
      JSON.stringify([held, came, sa, sb, dav.puts - puts]) + b.logs.join(' | '));
    // … and B's saving then goes through at once: there is nothing left to take in
    await saveIn(b);
    const both = notesIn(pages.get('/dav/live.html'));
    check('… and saving then writes both, without being refused', dav.refused === refused && dav.puts === puts + 2 && both.includes('B is writing') && both.includes('while B writes') && both.includes('Begun on A') && !(await state(b)).unsaved, `${dav.puts - puts} PUT, ${dav.refused - refused} refused`);

    // A has nothing unsaved: it becomes what the file is, and nothing is to be saved
    puts = dav.puts;
    const took = await a.eval('kubushka.lookAgain()');
    [sa, sb] = [await state(a), await state(b)];
    check('a notebook with nothing unsaved becomes what was saved elsewhere, and is still saved', took === true && (await has(a, 'B is writing')) && !sa.unsaved && sa.stamp === sb.stamp && sa.draft === null && /saved elsewhere/.test(sa.toast) && dav.puts === puts && (await a.eval('kubushka.lookAgain()')) === false && a.logs.length === 0,
      JSON.stringify([took, sa, sb]) + a.logs.join(' | '));
    // … what was deleted elsewhere goes here too, and what was changed is changed - not kept twice
    const whole = String(pages.get('/dav/live.html'));
    {
      const theirs = JSON.parse(notesIn(whole));
      theirs.stamp = 'elsewhere-1';
      for (const d of theirs.dice) for (const f of d.f || []) {
        if (!f || typeof f !== 'object') continue;
        f.b = (f.b || []).filter((n) => n[5] !== 'while B writes');
        for (const n of f.b) if (n[5] === 'B is writing') n[5] = 'B has written';
      }
      // (the file keeps the state it comes from, as every saved notebook does)
      // (written in pieces: this test travels in the notebook, where other checks count such things)
      const kept = '<scr' + 'ipt type="application/octet-stream" data-' + `version="${sa.stamp}" data-z="0">${Buffer.from(notesIn(whole)).toString('base64')}</scr` + 'ipt>\n';
      pages.set('/dav/live.html', Buffer.from(whole.replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, x, y) => kept + x + JSON.stringify(theirs) + y)));
      dav.tag += 5;
    }
    await a.eval('kubushka.lookAgain()');
    sa = await state(a);
    check('… with what was deleted there gone and what was changed there changed', !(await has(a, 'while B writes')) && (await has(a, 'B has written')) && !(await has(a, 'B is writing')) && !(await has(a, '#conflict')) && !sa.unsaved && sa.stamp === 'elsewhere-1' && /\+0 ~1 −1 ⚠0/.test(sa.toast), JSON.stringify(sa));
    // B has written something more meanwhile, and has not saved it
    await writeIn(b, 1120, 680, 'B went on meanwhile');
    await b.eval('kubushka.lookAgain()');
    sb = await state(b);
    check('… and beside something unsaved it is all taken in the same way, and stays to be saved', (await has(b, 'B has written')) && (await has(b, 'B went on meanwhile')) && !(await has(b, 'while B writes')) && sb.unsaved && sb.stamp === 'elsewhere-1' && sb.draft === 'elsewhere-1', JSON.stringify(sb));

    // a file that is half there - it is being written, or carried over - is waited for; one that is whole again is looked at
    const now = String(pages.get('/dav/live.html'));
    pages.set('/dav/live.html', Buffer.from(now.slice(0, Math.floor(now.length * 0.6))));
    dav.tag += 5;
    const half = [await a.eval('kubushka.lookAgain()'), await state(a)];
    pages.set('/dav/live.html', Buffer.from(now));
    dav.tag += 5;
    const back = [await a.eval('kubushka.lookAgain()'), await state(a)];
    check('half a file is not taken for a notebook: it is looked at again when it is whole', half[0] === false && half[1].stamp === 'elsewhere-1' && !half[1].unsaved && back[0] === false && !back[1].unsaved && (await has(a, 'B has written')) && a.logs.length === 0, JSON.stringify([half, back]) + a.logs.join(' | '));

    // what was written and never saved, on a file that was saved elsewhere before the notebook is opened again:
    // the draft is not dropped - the file as it is now is opened, and the draft taken in
    await b.eval('dispatchEvent(new Event("pagehide"))');
    await writeIn(a, 1120, 620, 'A went on');
    await saveIn(a);
    await b.send('Page.reload');
    for (let i = 0; i < 100; i++) { await sleep(100); if (await b.eval('typeof kubushka === "object" && !!kubushka.ex && kubushka.notes().includes("A went on")').catch(() => false)) break; }
    await sleep(300);
    await b.tick(2);
    sb = await state(b);
    check('a draft written on a state the file has left behind is taken in when the notebook is opened again, not dropped', (await has(b, 'A went on')) && (await has(b, 'B went on meanwhile')) && sb.unsaved && sb.stamp === (await state(a)).stamp && b.logs.length === 0, JSON.stringify(sb) + b.logs.join(' | '));
    // … and if the file turns out to hold all of the draft already - a saving that got there after all,
    // though the notebook never heard of it - nothing is unsaved, and the draft is let go
    await sleep(1600);
    await b.eval('dispatchEvent(new Event("pagehide"))');
    {
      const whole3 = String(pages.get('/dav/live.html')), theirs = JSON.parse(await b.eval('kubushka.notes()'));
      theirs.stamp = 'got-there-1';
      const kept = '<scr' + 'ipt type="application/octet-stream" data-' + `version="${sb.stamp}" data-z="0">${Buffer.from(notesIn(whole3)).toString('base64')}</scr` + 'ipt>\n';
      pages.set('/dav/live.html', Buffer.from(whole3.replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, x, y) => kept + x + JSON.stringify(theirs) + y)));
      dav.tag += 5;
    }
    const drafted = (await state(b)).draft;
    await b.send('Page.reload');
    for (let i = 0; i < 100; i++) { await sleep(100); if (await b.eval('typeof kubushka === "object" && !!kubushka.ex && kubushka.stamp() === "got-there-1"').catch(() => false)) break; }
    await sleep(300);
    await b.tick(2);
    sb = await state(b);
    check('… and a draft the file already holds all of leaves nothing unsaved', drafted !== null && drafted !== 'got-there-1' && (await has(b, 'B went on meanwhile')) && !sb.unsaved && sb.draft === null && sb.stamp === 'got-there-1' && b.logs.length === 0, JSON.stringify([drafted, sb]) + b.logs.join(' | '));
    // … nor is a draft taken in twice: one that outlived the saving that took it in (a browser lays down what
    // a page keeps some seconds late, and may be stopped before it has) brings nothing to what was saved then -
    // whatever was written on from there elsewhere - and is let go
    await b.eval('kubushka.watch(false); kubushka.takeShared([{ text: "words of a draft" }])');
    await b.tick(2);
    await sleep(1600);
    await b.eval('dispatchEvent(new Event("pagehide"))');
    const outlived = await b.eval('localStorage.getItem("kubushka:" + location.pathname)');
    await saveIn(b);
    const savedAs = (await state(b)).stamp;
    await b.eval(`localStorage.setItem("kubushka:" + location.pathname, ${JSON.stringify(outlived)})`);
    {
      const whole4 = String(pages.get('/dav/live.html')), theirs = JSON.parse(notesIn(whole4));
      theirs.stamp = 'later-1';
      for (const d of theirs.dice) for (const f of d.f || []) if (f && typeof f === 'object') for (const n of f.b || []) if (n[5] === 'words of a draft') n[5] = 'words of a draft, and more';
      const kept = '<scr' + 'ipt type="application/octet-stream" data-' + `version="${savedAs}" data-z="0">${Buffer.from(notesIn(whole4)).toString('base64')}</scr` + 'ipt>\n';
      pages.set('/dav/live.html', Buffer.from(whole4.replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, x, y) => kept + x + JSON.stringify(theirs) + y)));
      dav.tag += 5;
    }
    await b.send('Page.reload');
    for (let i = 0; i < 100; i++) { await sleep(100); if (await b.eval('typeof kubushka === "object" && !!kubushka.ex && kubushka.stamp() === "later-1"').catch(() => false)) break; }
    await sleep(300);
    await b.tick(2);
    sb = await state(b);
    check('… and a draft that outlived the saving that took it in is not taken in again', !!outlived && /words of a draft/.test(outlived) && (await has(b, 'words of a draft, and more')) && !(await has(b, 'words of a draft"')) && !(await has(b, '#conflict')) && !sb.unsaved && sb.draft === null && sb.stamp === 'later-1' && b.logs.length === 0, JSON.stringify(sb) + b.logs.join(' | '));
    await b.close();
    // (A goes on from the file as it is now)
    await a.eval('kubushka.lookAgain()');

    // a file that carries another program now, with nothing unsaved here: it is opened anew, as the file it is
    {
      const whole2 = String(pages.get('/dav/live.html'));
      const theirs = JSON.parse(notesIn(whole2));
      theirs.stamp = 'elsewhere-2';
      theirs.dice[0].f[0].b.push([theirs.next++, 0.05, 0.93, 0.3, 0.02, 'under a later program']);
      pages.set('/dav/live.html', Buffer.from(whole2.replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, x, y) => x + JSON.stringify(theirs) + y).replace(/(<script[^>]*id="wasm"[^>]*>)([\s\S]*?)(<\/script>)/, (_, x, w, y) => x + w + '\n' + y)));
      dav.tag += 5;
    }
    await a.eval('window.sameWindow = 1; kubushka.watch(true)');
    let anew = false;
    for (let i = 0; i < 80 && !anew; i++) { await sleep(100); anew = await a.eval('typeof kubushka === "object" && !!kubushka.ex && !window.sameWindow && kubushka.stamp() === "elsewhere-2"').catch(() => false); }
    await sleep(300);
    check('… and a file that carries another program now is opened anew, by itself', anew && (await has(a, 'under a later program')) && !(await state(a)).unsaved && a.logs.length === 0, a.logs.join(' | '));
    await a.close();

    // the same where the browser has handed the page its file: once it may write there, it looks there too
    const c = await launch(origin + '/kubushka.html?lang=en');
    await c.eval(`(() => {
      window.disk = { text: '', next: '', picks: 0, writes: 0, at: 1 };
      window.showSaveFilePicker = async () => {
        disk.picks++;
        return {
          name: decodeURIComponent(location.pathname.split('/').pop()),
          queryPermission: async () => 'granted', requestPermission: async () => 'granted',
          getFile: async () => ({ lastModified: disk.at, size: disk.text.length, text: async () => disk.text }),
          createWritable: async () => ({ write: async (t) => { disk.next = t; }, close: async () => { disk.text = disk.next; disk.writes++; disk.at++; } }),
        };
      };
    })()`);
    await c.eval('kubushka.watch(false)');
    await writeIn(c, 1120, 560, '# Kept on disk');
    await saveIn(c);
    const quiet = await c.eval('kubushka.lookAgain()');
    await c.eval(`(() => { const theirs = JSON.parse(${NOTES}(disk.text)); theirs.stamp = 'on-disk-1'; theirs.dice[0].f[0].b.push([theirs.next++, 0.5, 0.9, 0.3, 0.02, 'written into the file by another']); disk.text = disk.text.replace(/(<script[^>]*id="store"[^>]*>)[\\s\\S]*?(<\\/script>)/, (_, x, y) => x + JSON.stringify(theirs) + y); disk.at++; })()`);
    const found = await c.eval('kubushka.lookAgain()');
    const sc = await state(c);
    await writeIn(c, 1120, 470, 'and on from there');
    await saveIn(c);
    const disk2 = await c.eval(`({ picks: disk.picks, writes: disk.writes, all: ['Kept on disk', 'written into the file by another', 'and on from there'].every((w) => ${NOTES}(disk.text).includes(w)) })`);
    // … and where the notebook is told to save itself, it is written there unasked as well
    await c.eval('window.__kubushkaAuto = 500');
    await writeIn(c, 1120, 620, 'kept there by itself');
    let handed = false;
    for (let i = 0; i < 60 && !handed; i++) { await sleep(100); handed = await c.eval(`disk.writes === 3 && ${NOTES}(disk.text).includes('kept there by itself')`); }
    await sleep(200);
    const disk3 = [await c.eval('disk.picks'), (await state(c)).unsaved];
    check('… and a notebook that saves itself writes into the file it was handed, with nobody asked', handed && disk3[0] === 1 && disk3[1] === false && c.logs.length === 0, JSON.stringify(disk3) + c.logs.join(' | '));
    check('a file the browser has handed the page is looked at as well: what another writes into it is taken in, and the next save goes over it unasked', quiet === false && found === true && (await has(c, 'written into the file by another')) && !sc.unsaved && sc.stamp === 'on-disk-1' && disk2.picks === 1 && disk2.writes === 2 && disk2.all && c.logs.length === 0, JSON.stringify([quiet, found, sc, disk2]) + c.logs.join(' | '));
    await c.close();

    // A notebook that saves itself - whoever holds it says so, and after how long a quiet (here: a server
    // that takes it back stands for the launcher and the app)
    pages.set('/dav/auto.html', readFileSync(file));
    const d = await launch(origin + '/dav/auto.html?lang=en');
    const inFile = (words) => notesIn(pages.get('/dav/auto.html')).includes(words);
    const until = async (f, n = 80) => { for (let i = 0; i < n; i++) { if (await f()) return true; await sleep(100); } return false; };
    const noQuestions = '(() => { window.asked = 0; window.showSaveFilePicker = async () => { asked++; throw new DOMException("no", "AbortError"); }; HTMLAnchorElement.prototype.click = function () { if (this.download) asked++; }; })()';
    await d.eval(noQuestions);
    [puts, refused] = [dav.puts, dav.refused];
    // (not told to: it waits to be saved, as ever)
    await writeIn(d, 1120, 560, '# By itself');
    await sleep(2500);
    const asEver = [dav.puts - puts, (await state(d)).unsaved];
    await d.eval('window.__kubushkaAuto = 700');
    const caughtUp = await until(() => dav.puts === puts + 1);
    await writeIn(d, 1120, 470, 'a note that is not left', false);
    const whileWriting = await until(() => inFile('a note that is not left'));
    await sleep(300);
    let sd = await state(d);
    const writing = await d.eval('kubushka.ex.busy()');
    check('a notebook that is told to save itself is saved a moment after the writing stops - the note need not be left - with nothing asked and nothing said',
      asEver[0] === 0 && asEver[1] === true && caughtUp && whileWriting && inFile('# By itself') && !sd.unsaved && writing === 1 && !/saved/.test(sd.toast) && sd.draft === null && dav.refused === refused && (await d.eval('asked')) === 0 && d.logs.length === 0,
      JSON.stringify([asEver, caughtUp, whileWriting, sd, writing, dav.puts - puts]) + d.logs.join(' | '));

    // what is written while the file is on its way is not in the file: it stays to be saved, and is the next time
    dav.slow = 1800;
    let coming = dav.coming;
    await d.type(', and goes on');
    const setOut = await until(() => dav.coming === coming + 1);
    puts = dav.puts;
    await d.type(' while it is on its way');
    const arrived = await until(() => dav.puts === puts + 1);
    dav.slow = 0;
    await d.tick(2);
    const between = [inFile('and goes on'), inFile('while it is on its way'), (await state(d)).unsaved];
    const caught = await until(() => inFile('while it is on its way'));
    await sleep(300);
    sd = await state(d);
    check('… and what is written while the file is on its way is not taken for saved: it is saved the next time', setOut && arrived && between[0] === true && between[1] === false && between[2] === true && caught && !sd.unsaved && d.logs.length === 0, JSON.stringify([setOut, arrived, between, caught, sd]) + d.logs.join(' | '));

    // never over what somebody else saved there meanwhile: that is taken in first, and then both are saved
    await d.key('Escape');
    await d.tick(2);
    await until(async () => !(await state(d)).unsaved);
    await d.eval('kubushka.watch(false)');
    {
      const whole5 = String(pages.get('/dav/auto.html')), theirs = JSON.parse(notesIn(whole5));
      theirs.stamp = 'elsewhere-9';
      theirs.dice[0].f[0].b.push([theirs.next++, 0.05, 0.93, 0.3, 0.02, 'saved on another computer']);
      pages.set('/dav/auto.html', Buffer.from(whole5.replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, x, y) => x + JSON.stringify(theirs) + y)));
      dav.tag += 5;
    }
    [puts, refused] = [dav.puts, dav.refused];
    await writeIn(d, 1120, 620, 'written here meanwhile');
    const bothThere = await until(() => inFile('written here meanwhile'), 120);
    await sleep(300);
    sd = await state(d);
    const kept = await d.eval('kubushka.versions().length');
    check('… and never over what was saved elsewhere meanwhile: that is taken in first, and then all of it is saved', bothThere && inFile('saved on another computer') && (await has(d, 'saved on another computer')) && dav.refused === refused && dav.puts === puts + 1 && !sd.unsaved && d.logs.length === 0, JSON.stringify([bothThere, sd, dav.puts - puts, dav.refused - refused]) + d.logs.join(' | '));
    // (saved every few moments, it does not keep a version of every moment: the first, and the latest ones)
    check('… and of the many states it is saved in, few are kept as earlier versions', kept >= 2 && kept <= 4, `${kept} kept`);

    // A draft carries the state it was written on: when the file has been saved elsewhere many times before
    // the notebook is opened here again, and keeps that state no longer, the draft is still taken in note by note
    await d.eval('window.__kubushkaAuto = 0');
    await writeIn(d, 1120, 680, 'only in a draft');
    await sleep(1800);
    await d.eval('dispatchEvent(new Event("pagehide"))');
    await sleep(300);
    const carried = await d.eval('(() => { const x = JSON.parse(localStorage.getItem("kubushka:" + location.pathname)); return [typeof x.from, x.base === kubushka.stamp()]; })()');
    {
      const whole6 = String(pages.get('/dav/auto.html')), theirs = JSON.parse(notesIn(whole6));
      theirs.stamp = 'far-on-1';
      theirs.dice[0].f[0].b.push([theirs.next++, 0.5, 0.93, 0.3, 0.02, 'far on elsewhere']);
      const none = whole6.replace(new RegExp('<scr' + 'ipt[^>]* data-' + 'version="[^"]*"[^>]*>[\\s\\S]*?</scr' + 'ipt>\\n?', 'g'), '');
      pages.set('/dav/auto.html', Buffer.from(none.replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, x, y) => x + JSON.stringify(theirs) + y)));
      dav.tag += 5;
    }
    await d.send('Page.reload');
    for (let i = 0; i < 100; i++) { await sleep(100); if (await d.eval('typeof kubushka === "object" && !!kubushka.ex && kubushka.stamp() === "far-on-1"').catch(() => false)) break; }
    await sleep(300);
    await d.tick(2);
    sd = await state(d);
    const none2 = await d.eval('kubushka.versions().length');
    check('a draft carries the state it was written on: it is taken in note by note even when the file has gone on and keeps that state no longer', carried[0] === 'string' && carried[1] === true && none2 === 0 && (await has(d, 'only in a draft')) && (await has(d, 'far on elsewhere')) && (await has(d, 'written here meanwhile')) && !(await has(d, '#conflict')) && sd.unsaved && sd.stamp === 'far-on-1' && d.logs.length === 0, JSON.stringify([carried, none2, sd]) + d.logs.join(' | '));
    await d.close();

    // where a notebook could only be handed out - a page that cannot be written back - nothing is saved by itself
    const e = await launch(origin + '/kubushka.html?lang=en');
    await e.eval(noQuestions);
    await e.eval('window.__kubushkaAuto = 500');
    await writeIn(e, 1120, 560, 'nowhere to go by itself');
    await sleep(2500);
    check('… and where a notebook could only be handed out as a file, nothing is saved by itself', (await e.eval('asked')) === 0 && (await state(e)).unsaved && e.logs.length === 0, e.logs.join(' | '));
    await e.close();
  }

  // every language; the ones that read from the right are mirrored
  for (const [lang, rtl] of [['de', false], ['fr', false], ['es', false], ['pt', false], ['it', false], ['ru', false], ['ar', true], ['fa', true], ['he', true], ['hi', false], ['zh', false], ['ja', false], ['ko', false]]) {
    p = await launch(`${origin}/kubushka.html?lang=${lang}`);
    const st = await p.probe();
    const dir = await p.eval('document.documentElement.dir');
    // (the note to begin with, the pips of the sheet and the number beside them are on the side where reading begins)
    const [first, second] = await p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror article h2, #mirror article h3')].slice(0, 2).map((h) => { const r = h.closest('article').getBoundingClientRect(); return (r.left + r.right) / 2; }); })()`);
    const side = (x) => (rtl ? innerW - x : x), innerW = await p.eval('innerWidth');
    check(`starts in ${lang}${rtl ? ', from the right' : ''}`, st.blocks > 20 && st.dangling === TAGS && dir === (rtl ? 'rtl' : 'ltr') && side(first) < side(second) && side(st.mark[0]) < 60 && side(st.level_btn[0]) > side(st.mark[0]) && side(st.level_btn[0]) < 110 && p.logs.length === 0,
      `${dir}, ${st.dangling} dangling ${JSON.stringify([first, second, st.mark, st.level_btn, innerW])} ${p.logs.join(' | ')}`);
    await p.close();
  }

  // where reading begins at the right, the title of a sheet and its tags go on from its pips to the left: a click on
  // the one asks for the title, a click on the others for the tags
  {
    p = await launch(origin + '/kubushka.html?lang=he', { width: 1280, height: 800 });
    await p.settle();
    await p.click(...(await p.probe()).mark);
    await p.type('הדף הראשון');
    await p.key('Tab');
    await p.type('song demo');
    await p.key('Enter');
    await p.tick(3);
    const named = await p.probe();
    const typed = async (x) => { await p.click(x, named.mark[1]); await p.tick(2); const t = await p.eval('document.getElementById("quill").value'); await p.key('Escape'); await p.tick(2); return t; };
    const [title, tags] = [await typed(named.level_btn[0] - 40), await typed(named.level_btn[0] - 130)];
    check('where reading begins at the right, the title and the tags of a sheet stand to the left of its pips, and a click asks for the one or the others',
      named.title === 'הדף הראשון' && named.tags === 'song demo' && title === 'הדף הראשון' && tags.replace(/#/g, '') === 'song demo' && (await p.probe()).blocks === named.blocks && p.logs.length === 0, JSON.stringify([named.title, named.tags, named.mark, named.level_btn, title, tags]) + p.logs.join(' | '));
    await p.close();
  }

  // a heading that is changed takes the links to it along
  {
    p = await launch(origin + '/kubushka.html?lang=en');
    const before = await p.probe();
    await p.key('f');
    await p.type('Motto');
    await p.key('Enter');
    await p.settle();
    const at = await p.loc('Motto');
    await p.click(at[0] + 30, at[1] + at[3] * 0.25);
    await p.tick(2);
    await p.type('Our ');
    await p.tick(2);
    const name = (await p.probe()).edit.text.split('\n')[0].replace(/^#+\s*/, '');
    await p.key('Escape');
    await p.tick(2);
    const after = await p.probe();
    const there = await p.loc(name);
    check('links follow a note that is renamed', name !== 'Motto' && !!there && after.dangling === TAGS && after.links === before.links && /\d/.test(after.toast || ''), `${name}: ${after.dangling} dangling, ${after.toast}`);
    await p.key('z', 2);
    await p.key('z', 2);
    await p.tick(2);
    const undone = await p.probe();
    check('… and undo takes both back', undone.dangling === TAGS && !!(await p.loc('Motto')), `${undone.dangling} dangling`);
    await p.close();
  }

  // the first notes follow the language - there and back, also after the page was opened
  // again from its draft; a notebook that has been written in keeps its notes
  {
    p = await launch(origin + '/kubushka.html?lang=en');
    const pick = async (code) => {
      await p.key('g');
      await p.tick(2);
      const at = (await p.probe()).langs[code];
      await p.click(at[0], at[1]);
      await p.tick(3);
    };
    const notes = () => p.eval(`['Writing', 'Schreiben', 'Écrire'].map((n) => kubushka.locate(n) ? 1 : 0).join('')`);
    const seen = [await notes()];
    await pick('de');
    seen.push(await notes());
    await pick('en');
    seen.push(await notes());
    await pick('de');
    await sleep(3200);
    await p.eval('location.reload()');
    await sleep(2000);
    await p.tick(3);
    seen.push(await notes());
    await pick('en');
    seen.push(await notes());
    check('the first notes change their language, and change it back', seen.join() === '100,010,100,010,100', seen.join());
    await p.click(1150, 300);
    await p.tick(2);
    await p.type('mine');
    await p.key('Escape');
    await p.tick(2);
    await pick('fr');
    const kept = await notes();
    check('… but not in a notebook that has been written in', kept === '100' && (await p.eval('document.documentElement.lang')) === 'fr', kept);
    await p.close();
  }

  // what a notebook does with what is written in it, and how it keeps and shares itself
  {
    const two = (n) => String(n).padStart(2, '0');
    const day = (n) => { const d = new Date(Date.now() + n * 864e5); return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`; };
    const notes = [
      [1, 0.05, 0.07, 0.4, 0.02, '# Budget\n| Thing | Price | When |\n|---|---|---|\n| pear | 3 | Mon |\n| apple | 12 | Tue |\n| fig | 2.5 | Wed |\n| all | =sum | =count |\n\n{{count: is:todo}}\n{{sum: is:todo}}'],
      [2, 0.55, 0.07, 0.38, 0.02, `# Tasks\n- [ ] rent 950 @${day(2)}\n- [ ] power 60.5 @${day(-2)}\n- [x] water 30 @${day(-10)}\n\n{{agenda}}`],
      [3, 0.05, 0.62, 0.36, 0.018, '# Words #pin\n- le chien :: the dog\n- le chat :: the cat\n- la maison :: the house\n\nSee [[Tasks]] and the Budget. $\\frac{a^2}{b} = \\sqrt{c}$\n```rust\nlet s = "a"; // b\n```'],
      [4, 0.55, 0.62, 0.36, 0.018, '# Day plan #template/day\n\n## Plan\n- [ ] \n\n## Notes for {{title}}'],
      [6, 0.62, 0.4, 0.2, 0.03, '[[Tasks]]'],
    ];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 6, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, { b: [[5, 0.1, 0.1, 0.4, 0.03, '# Second sheet'], [7, 0.1, 0.3, 0.4, 0.02, '```html\n<b>bold</b> words in a frame\n```']] }, {}, {}, {}, {}] }] };
    pages.set('/dav/feat.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/dav/feat.html?lang=en');
    const text = async (id) => JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].b.find((b) => b[0] === id)[5];
    const first = await p.probe();
    check('a notebook of tables, dates, cards, formulas and code opens', first.blocks === 7 && first.dangling === 0 && p.logs.length === 0, `${first.blocks} notes, ${first.dangling} dangling ${p.logs.join(' | ')}`);

    // a click on the head of a column sorts the table by it
    const at = await p.loc('Budget');
    await p.click(at[0] + 84, at[1] + 55);
    await p.tick(3);
    const sorted = await text(1);
    const order = ['fig', 'pear', 'apple', '=sum'].map((w) => sorted.indexOf(w));
    check('a click on the head of a column sorts the table', order.every((v, i) => v > 0 && (i === 0 || v > order[i - 1])) && !(await p.probe()).edit, sorted.replace(/\n/g, ' / '));

    // cards: the lines with :: are asked, and come back later
    await p.key('r');
    await p.tick(2);
    const asked = (await p.probe()).review;
    await p.key('Enter');
    await p.tick(2);
    const shown = (await p.probe()).review;
    for (const grade of ['3', '4', '3']) { await p.key(grade); await p.tick(2); await p.key('Enter'); await p.tick(2); }
    const done = await p.probe();
    const kept = JSON.parse(await p.eval('kubushka.notes()')).cards || [];
    await p.key('r');
    await p.tick(2);
    const again = await p.probe();
    check('cards are asked, answered and put off', asked && asked.cards === 3 && !asked.shown && shown.shown && !done.review && kept.length === 3 && kept.every((c) => c[2] >= 1) && !again.review && !!again.toast, `${JSON.stringify(asked)} ${JSON.stringify(kept)} ${again.toast}`);

    // the note of the day begins from the template
    await p.key('t');
    await p.settle();
    const today = ((await p.probe()).edit || {}).text || '';
    await p.key('Escape');
    await p.tick(2);
    check('a new note of the day begins from its template', today.startsWith(`# ${day(0)}`) && today.includes('## Plan') && today.includes(`Notes for ${day(0)}`) && !today.includes('#template'), today.replace(/\n/g, ' / '));

    // the pointer resting on a link shows where the link leads
    const link = await p.loc('^b6');
    await p.mouse('mouseMoved', link[0] + 8, link[1] + link[3] / 2 - 6, { buttons: 0 });
    await p.mouse('mouseMoved', link[0] + 14, link[1] + link[3] / 2, { buttons: 0 });
    await p.tick(1);
    const early = (await p.probe()).preview;
    await sleep(650);
    await p.tick(2);
    const resting = (await p.probe()).preview;
    await p.mouse('mouseMoved', 500, 420, { buttons: 0 });
    await p.tick(2);
    check('a link shows where it leads when the pointer rests on it', !early && resting === 'Tasks' && !(await p.probe()).preview, `${early} / ${resting}`);

    // a note in hand: who mentions it without a link, and a pin for it
    await p.key('l');
    await p.tick(2);
    await p.click(at[0] + 40, at[1] + 18);
    await p.tick(3);
    const hand = await p.probe();
    await p.click(...(hand.mention_btn || [5, 5]));
    await p.tick(3);
    const linked = await text(3);
    check('a mention is made a link', !!hand.mention_btn && linked.includes('the [[Budget]].') && !(await p.probe()).mention_btn, linked.replace(/\n/g, ' / '));
    await p.click(at[0] + 40, at[1] + 18);
    await p.tick(3);
    await p.click(...((await p.probe()).pin_btn || [5, 5]));
    await p.tick(3);
    const pinned = (await text(1)).split('\n')[0];
    await p.key('Escape');
    await p.key('f');
    await p.tick(3);
    const offered = (await p.probe()).offered;
    await p.key('Escape');
    await p.tick(2);
    await p.click(at[0] + 40, at[1] + 18);
    await p.tick(3);
    await p.click(...((await p.probe()).pin_btn || [5, 5]));
    await p.tick(3);
    const loose = (await text(1)).split('\n')[0];
    await p.key('Escape');
    await p.tick(2);
    check('a note is pinned, offered when finding, and let go again', pinned === '# Budget #pin' && offered >= 2 && loose === '# Budget', `${pinned} / ${offered} offered / ${loose}`);

    // a rough line, the pen held still at its end, is made straight
    await p.key('d');
    await p.tick(2);
    const rough = Array.from({ length: 30 }, (_, i) => [760 + i * 8, 300 + 3 * Math.sin(i * 1.7)]);
    await p.mouse('mouseMoved', rough[0][0], rough[0][1], { buttons: 0 });
    await p.mouse('mousePressed', rough[0][0], rough[0][1]);
    for (const q of rough.slice(1)) { await p.mouse('mouseMoved', q[0], q[1]); await sleep(6); }
    await sleep(700);
    await p.mouse('mouseReleased', rough[29][0], rough[29][1]);
    await p.tick(2);
    await p.drag(rough.map(([x, y]) => [x, y + 40]));
    await p.tick(2);
    const lines = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].s;
    check('a line is made straight when the pen rests at its end', lines.length === 2 && lines[0][6].length === 6 && lines[1][6].length > 30, lines.map((l) => l[6].length / 3).join(' and ') + ' points');
    // the marker, the colours, the rubber - and the other end of a pen
    const line = (y) => Array.from({ length: 24 }, (_, i) => [760 + i * 10, y]);
    await p.click(...(await p.probe()).marker_btn);
    await p.tick(2);
    await p.drag(line(370));
    await p.click(...(await p.probe()).red_btn);
    await p.tick(2);
    await p.drag(line(395));
    await p.tick(2);
    const inks = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].s.map((s) => s[7] || 0);
    await p.click(...(await p.probe()).rubber_btn);
    await p.tick(2);
    await p.drag(Array.from({ length: 14 }, (_, i) => [800, 355 + i * 4]));
    await p.tick(2);
    const rubbed = (await p.probe()).strokes;
    await p.click(...(await p.probe()).pen_btn);
    await p.tick(2);
    await p.drag(line(370));
    await p.tick(2);
    const drawn = (await p.probe()).strokes;
    await p.eval(`(() => { const c = document.getElementById('paper');
      const ev = (t, y) => c.dispatchEvent(new PointerEvent(t, { pointerId: 9, pointerType: 'pen', button: t === 'pointermove' ? -1 : 5, buttons: t === 'pointerup' ? 0 : 32, clientX: 820, clientY: y, pressure: 0.5, bubbles: true }));
      ev('pointerdown', 355); for (let y = 358; y <= 385; y += 3) ev('pointermove', y); ev('pointerup', 385); })()`);
    await p.tick(2);
    const erased = (await p.probe()).strokes;
    check('the pen has a marker, colours and a rubber', inks.join() === '0,0,8,9' && rubbed === 2 && drawn === 3 && erased === 2, `inks ${inks.join()}, ${rubbed} left by the rubber, ${drawn} drawn, ${erased} left by the pen's other end`);
    await p.key('w');
    await p.tick(2);

    // what is said into the microphone is kept like a file
    const quiet0 = await p.probe();
    await p.click(...quiet0.more_btn);
    await p.tick(3);
    await p.click(...(await p.probe()).record_btn);
    for (let i = 0; i < 30; i++) { await sleep(100); await p.tick(1); if ((await p.probe()).recording) break; }
    const on = await p.probe();
    await sleep(900);
    await p.click(...(on.record_btn || [5, 5]));
    for (let i = 0; i < 40; i++) { await sleep(100); await p.tick(1); if ((await p.probe()).blocks > quiet0.blocks) break; }
    const said = await p.probe();
    const heard = await p.eval(`(async () => { const name = [...kubushka.attachments.keys()].find((k) => k.startsWith('spoken-')); if (!name) return -1;
      const buf = await (await fetch(kubushka.attachments.get(name).url())).arrayBuffer(); try { return (await new AudioContext().decodeAudioData(buf)).duration; } catch (e) { return -2; } })()`);
    check('what is said is recorded and kept in the notebook', on.recording && !said.recording && said.blocks === quiet0.blocks + 1 && heard > 0.3, `recording ${on.recording}, ${said.blocks - quiet0.blocks} note, ${heard} s of sound`);

    // every save keeps what the file held before; an earlier version can be looked at and left again
    const saveIt = async () => { await p.eval('kubushka.save()'); for (let i = 0; i < 80; i++) { await sleep(100); if (!(await p.eval('kubushka.ex.touched()'))) break; } await p.tick(2); };
    await saveIt();
    const copy = String(pages.get('/dav/feat.html'));
    await p.click(760, 440);
    await p.type('# Written later');
    await p.key('Escape');
    await p.tick(2);
    await saveIt();
    const carried = await p.eval('kubushka.versions().length');
    const now = await p.probe();
    await p.key('y');
    await sleep(300);
    await p.tick(3);
    const offer = await p.probe();
    await p.click(...offer.version_btn);
    await sleep(500);
    await p.tick(3);
    const then = await p.probe();
    const quiet = await p.eval('kubushka.ex.touched()');
    await p.click(...then.look_end_btn);
    await p.tick(3);
    const back = await p.probe();
    check('each save keeps an earlier version, to look at and leave again', carried === 2 && offer.versions === 2 && then.looking && then.blocks === now.blocks - 1 && quiet === 0 && !back.looking && back.blocks === now.blocks && (String(pages.get('/dav/feat.html')).match(/<script[^>]* data-version="/g) || []).length === 2, `${carried} versions, ${offer.versions} offered, ${then.blocks} notes then, ${back.blocks} now`);

    // an earlier version is taken back - and that, like any change, can be undone
    await p.key('y');
    await sleep(300);
    await p.tick(3);
    await p.click(...(await p.probe()).version_btn);
    await sleep(500);
    await p.tick(3);
    await p.click(...(await p.probe()).restore_btn);
    await p.tick(3);
    const restored = await p.probe();
    const dirty = await p.eval('kubushka.ex.touched()');
    await p.key('z', CTRL);
    await p.tick(3);
    const undone = await p.probe();
    check('an earlier version is restored, and the present comes back with undo', !restored.looking && restored.blocks === now.blocks - 1 && dirty === 1 && undone.blocks === now.blocks && !!(await p.loc('Written later')), `${restored.blocks} restored, ${undone.blocks} after undo`);

    // another copy, changed elsewhere, is taken in note by note - with the files it carries
    const theirs = copy.replace('# Second sheet', '# Second sheet\\nchanged elsewhere').replace(/<script[^>]*id="wasm"/, (m) => '<script type="application/octet-stream" data-file="theirs.txt" data-mime="text/plain">aGk=</scr' + 'ipt>\n' + m);
    await p.eval(`kubushka.mergeWith(${JSON.stringify(theirs)})`);
    await sleep(500);
    await p.tick(3);
    const merged = await p.probe();
    const second = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[1].b.find((b) => b[0] === 5)[5];
    check('a copy that was changed elsewhere is merged note by note', /\+0 ~1 −0 ⚠0/.test(merged.toast || '') && second.includes('changed elsewhere') && merged.blocks === now.blocks && !!(await p.loc('Written later')) && (await p.eval('kubushka.attachments.has("theirs.txt")')), `${merged.toast}: ${second}`);

    // a die as a notebook of its own; a talk on paper
    await p.eval(`(() => { window.__down = []; window.__printed = -1;
      const click = HTMLAnchorElement.prototype.click;
      HTMLAnchorElement.prototype.click = function () { if (this.download) fetch(this.href).then((r) => r.text()).then((t) => window.__down.push([this.download, t])); else click.call(this); };
      window.print = () => { window.__printed = document.querySelectorAll('#print .page').length; }; })()`);
    await p.click(...(await p.probe()).more_btn);
    await p.tick(3);
    const menu = await p.probe();
    await p.key('Escape');
    await p.tick(2);
    await p.click(...menu.more_btn);
    await p.tick(3);
    await p.click(...(await p.probe()).export_btn);
    for (let i = 0; i < 40; i++) { await sleep(100); if (await p.eval('window.__down.length')) break; }
    const out = JSON.parse(await p.eval('JSON.stringify(window.__down.map((d) => [d[0], /id="store"/.test(d[1]), (d[1].match(/<script[^>]* data-version="/g) || []).length, d[1].includes("Written later")]))'));
    check('a die is handed out as a notebook of its own', out.length === 1 && out[0][0] === 'Budget.html' && out[0][1] && out[0][2] === 0 && out[0][3], JSON.stringify(out));
    await p.key('p', CTRL);
    for (let i = 0; i < 60; i++) { await sleep(100); if ((await p.eval('window.__printed')) >= 0) break; }
    await p.tick(3);
    const printed = await p.eval('window.__printed');
    // (and the pages are not all the same picture)
    const pictures = JSON.parse(await p.eval(`Promise.all([...document.querySelectorAll('#print .page')].map(async (im) => { const b = new Uint8Array(await (await fetch(im.src)).arrayBuffer()); let h = 0; for (let i = 0; i < b.length; i += 7) h = (h * 31 + b[i]) >>> 0; return b.length + ':' + h; })).then((a) => JSON.stringify(a))`));
    // (what the printer gets: the page as it prints, made a PDF)
    const pdf = Buffer.from((await p.send('Page.printToPDF', { printBackground: true, preferCSSPageSize: true })).data, 'base64');
    const sheets = (pdf.toString('latin1').match(/\/Type\s*\/Page(?![a-zA-Z])/g) || []).length;
    await p.eval('dispatchEvent(new Event("afterprint"))');
    const after = await p.probe();
    const framed = await p.eval('kubushka.htmlPicture("<b>bold</b> words", 200, 80, 1).then((c) => c ? c.width + "x" + c.height : "none")');
    check('a talk is printed, a slide a page', printed === 2 && sheets === 2 && pdf.length > 20000 && new Set(pictures).size === 2 && !after.talk && after.buttons === first.buttons && !(await p.eval('!!document.getElementById("print")')), `${printed} pictures (${pictures.join(' ')}), ${sheets} pages of PDF (${pdf.length} bytes), ${after.buttons} buttons, talk ${JSON.stringify(after.talk)}`);
    check('HTML in a note can be drawn for the print', framed === '200x80', framed);
    check('what is done less often is on a menu of its own', menu.more && !menu.compact && menu.groups.length === 0 && menu.buttons === first.buttons + 16 && !!menu.beneath_btn && !menu.above_btn && !!menu.history_btn && !!menu.lock_btn && !!menu.paper_btn && !menu.share_btn, `${menu.buttons} buttons`);
    await p.close();
  }
  // what a notebook does besides: days that come again and the month they fall in, a chart,
  // arrows that hold on; notes as files of Markdown, a copy for readers, a lock - and a
  // draft that keeps the files put in
  {
    const two = (n) => String(n).padStart(2, '0');
    const day = (n) => { const d = new Date(Date.now() + n * 864e5); return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`; };
    const notes = [
      [1, 0.05, 0.08, 0.38, 0.018, `# Chores\n- [ ] water @${day(-10)}+1w\n- [ ] once @${day(1)}`],
      [2, 0.56, 0.08, 0.38, 0.018, '# Month\n{{calendar}}'],
      [3, 0.05, 0.52, 0.36, 0.018, '# Rain\n| Month | Rain |\n|---|---|\n| March | 41 |\n| April | 38 |\n\n{{chart}}'],
      [4, 0.62, 0.74, 0.3, 0.018, '# Far side'],
    ];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 6, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
    pages.set('/dav/more.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/dav/more.html?lang=en');
    const all = async () => JSON.parse(await p.eval('kubushka.notes()'));
    const text = async (id) => (await all()).dice[0].f[0].b.find((b) => b[0] === id)[5];
    const write = async (x, y, words) => { await p.click(x, y); await p.type(words); await p.key('Escape'); await p.tick(2); };
    const wait = async (what, n = 80) => { for (let i = 0; i < n; i++) { if (await p.eval(what).catch(() => false)) return true; await sleep(100); } return false; };

    // a day is shown the way each language writes it - and kept one way
    const ways = JSON.parse(await p.eval(`JSON.stringify(['en', 'de', 'fr', 'es', 'pt', 'it', 'ru', 'ar', 'fa', 'he', 'hi', 'zh', 'ja', 'ko'].map((l) => { document.documentElement.lang = l; return kubushka.day(2026, 12, 7); }))`));
    await p.eval('document.documentElement.lang = "en"');
    check('a day is shown the way each language writes it', ways.join(' ') === '12/07/2026 07.12.2026 07/12/2026 07/12/2026 07/12/2026 07/12/2026 07.12.2026 07/12/2026 2026/12/07 07.12.2026 07/12/2026 2026/12/07 2026/12/07 2026. 12. 07.', ways.join(' '));

    // the month: a table of its days, and under it what is due
    const month = await p.loc('Month');
    check('a month is laid out with what is due in it', month[3] > 230 && p.logs.length === 0, `${Math.round(month[3])} high ${p.logs.join(' | ')}`);

    await write(330, 300, 'ring @12/24/2027+1y and @24.12.2027');
    const typed = (await all()).dice[0].f[0].b.map((b) => b[5]).find((t) => t.startsWith('ring'));
    for (let i = 0; i < 6 && (await p.probe()).blocks > 4; i++) { await p.key('z', CTRL); await p.tick(2); }
    check('… and a day typed that way is kept the way every language reads it', typed === 'ring @2027-12-24+1y and @2027-12-24' && (await p.probe()).blocks === 4, `${typed}, ${(await p.probe()).blocks} notes`);

    // a task whose day comes round again is not done when it is ticked: its day moves on
    const chores = await p.loc('Chores');
    await p.click(chores[0] + 27, chores[1] + 44);
    await p.tick(3);
    const watered = (await text(1)).split('\n')[1];
    const next = /@(\d{4}-\d\d-\d\d)\+1w/.exec(watered);
    check('a task that comes round again moves on to its next day', /^- \[ \] water/.test(watered) && !!next && next[1] > day(0) && next[1] <= day(7) && /↻/.test((await p.probe()).toast || ''), `${watered} / ${(await p.probe()).toast}`);

    // a chart under a table: the note is as high as the two
    const rain = await p.loc('Rain');
    check('a chart is drawn under its table', rain[3] > 270 && p.logs.length === 0, `${Math.round(rain[3])} high ${p.logs.join(' | ')}`);

    // a line from one note to another, rested on, is an arrow that holds on to both
    await p.key('d');
    await p.tick(2);
    const far = await p.loc('Far side');
    const from = [chores[0] + 150, chores[1] + 40], to = [far[0] + 40, far[1] + 12];
    const line = Array.from({ length: 25 }, (_, i) => [from[0] + (to[0] - from[0]) * i / 24, from[1] + (to[1] - from[1]) * i / 24 + 3 * Math.sin(i * 1.3)]);
    await p.mouse('mouseMoved', line[0][0], line[0][1], { buttons: 0 });
    await p.mouse('mousePressed', line[0][0], line[0][1]);
    for (const q of line.slice(1)) { await p.mouse('mouseMoved', q[0], q[1]); await sleep(6); }
    await sleep(700);
    await p.mouse('mouseReleased', line[24][0], line[24][1]);
    await p.tick(3);
    const drawn = (await all()).dice[0].f[0].s || [];
    await p.key('l');
    await p.tick(2);
    await p.click(far[0] + 30, far[1] + 10);
    await p.tick(2);
    await p.drag([[far[0] + 30, far[1] + 10], [far[0] - 40, far[1] - 60], [far[0] - 120, far[1] - 130]]);
    await p.tick(3);
    const moved = (await all()).dice[0].f[0].s || [];
    check('a line rested on between two notes is an arrow that holds on to them', drawn.length === 1 && drawn[0][8] === 1 && drawn[0][9] === 4 && moved.length === 1 && JSON.stringify(moved[0].slice(2, 7)) !== JSON.stringify(drawn[0].slice(2, 7)), JSON.stringify(drawn.map((s) => s.slice(7))));
    await p.key('w');
    await p.key('Escape');
    await p.tick(2);

    // the notes of a die go out as files of Markdown, packed into one - and come in again
    await p.eval(`(() => { window.__down = [];
      HTMLAnchorElement.prototype.click = function () { if (this.download) fetch(this.href).then((r) => r.arrayBuffer()).then((b) => window.__down.push([this.download, new Uint8Array(b)])); }; })()`);
    const menu = async (which) => {
      await p.click(...(await p.probe()).more_btn);
      await p.tick(3);
      await p.click(...(await p.probe())[which]);
      await p.tick(3);
    };
    await menu('export_md_btn');
    await wait('window.__down.length === 1');
    const packed = JSON.parse(await p.eval(`kubushka.unzip(window.__down[0][1]).then((fs) => JSON.stringify([window.__down[0][0], fs.map((f) => [f.name, new TextDecoder().decode(f.bytes)])]))`));
    const out = new Map(packed[1]);
    check('the notes of a die are written out as files of Markdown', packed[0] === 'Chores.zip' && out.size === 4 && /^# Chores\n- \[ \] water/.test(out.get('Chores.md') || '') && (out.get('Rain.md') || '').includes('{{chart}}'), JSON.stringify([packed[0], [...out.keys()]]));
    const was = await p.probe();
    await p.eval(`(async () => {
      const png = Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='), (c) => c.charCodeAt(0));
      const pack = kubushka.zip([
        { name: 'vault/Trip.md', bytes: new TextEncoder().encode('---\\ntags: [travel, plans]\\n---\\nSee [the list](Packing%20list.md) and ![[map.png]]\\n') },
        { name: 'vault/Packing list.md', bytes: new TextEncoder().encode('# Packing list\\n- [ ] socks\\n') },
        { name: 'vault/pics/map.png', bytes: png },
      ]);
      await kubushka.importFiles([new File([pack], 'vault.zip'), new File(['loose words'], 'Loose.txt')]);
    })()`);
    await p.settle();
    const now = await p.probe();
    const inn = (await all()).dice.flatMap((d) => (d.f || []).flatMap((f) => (f && f.b) || [])).map((b) => b[5]);
    const trip = inn.find((t) => t.startsWith('# Trip')) || '';
    check('files of Markdown are taken in as notes, with their pictures and their links', now.blocks === was.blocks + 3 && now.dice === was.dice + 1 && trip.includes('[[Packing list|the list]]') && trip.includes('![](map.png)') && trip.includes('#travel') && inn.includes('# Loose\n\nloose words') && (await p.eval('kubushka.attachments.has("map.png")')) && p.logs.length === 0, `${now.blocks - was.blocks} notes, ${now.dice - was.dice} dice: ${JSON.stringify(trip)} ${p.logs.join(' | ')}`);
    await p.key('z', CTRL);
    await p.tick(3);
    check('… and undo takes them out again', (await p.probe()).blocks === was.blocks, `${(await p.probe()).blocks} notes`);

    // what another program hands the notebook - on a phone, what is shared with it: words, a link, files - is
    // laid on a die of its own that holds nothing yet, never among what lies on the sheet in front
    const lone = await p.probe();
    const took = await p.eval(`(async () => {
      const png = Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='), (c) => c.charCodeAt(0));
      const one = await kubushka.takeShared([{ text: 'https://example.org/page', title: 'An [example]' }, new File([png], 'shared pic.png', { type: 'image/png' })]);
      const more = await kubushka.takeShared([{ text: 'first words' }, { text: 'second words', title: 'Called so' }, new File([png], 'a.png', { type: 'image/png' }), new File(['plain words'], 'Plain.txt', { type: 'text/plain' })]);
      const none = await kubushka.takeShared([{ text: '   ' }]);
      return JSON.stringify([one, more, none, kubushka.attachments.has('shared pic.png'), kubushka.attachments.has('a.png')]);
    })()`).then(JSON.parse);
    await p.settle();
    const given = await p.probe();
    const dice = (await all()).dice.map((d) => (d.f || []).flatMap((f) => (f && f.b) || []).map((b) => b[5]));
    const first = dice.find((d) => d.some((t) => t.startsWith('[An  example ](https://example.org/page)'))) || [];
    const second = dice.find((d) => d.includes('first words')) || [];
    check('what another program hands the notebook - words, a link, files - is laid on a die of its own that held nothing: words that come with one file are one note with it, a link that is called something is written as such',
      took[0] === 1 && took[1] === 4 && took[2] === 0 && took[3] && took[4] && given.dice === lone.dice + 2 && given.blocks === lone.blocks + 5 &&
      first.length === 1 && first[0] === '[An  example ](https://example.org/page)\n\n![](shared%20pic.png)' &&
      second.length === 4 && second.includes('# Called so\n\nsecond words') && second.includes('![](a.png)') && second.includes('# Plain\n\nplain words') && p.logs.length === 0,
      JSON.stringify([took, given.dice - lone.dice, given.blocks - lone.blocks, first, second, p.logs]));
    await p.key('z', CTRL);
    await p.key('z', CTRL);
    await p.tick(3);
    check('… and each handing over is one step to take back', (await p.probe()).blocks === lone.blocks, `${(await p.probe()).blocks} notes`);
    // (the view went to each die as it was filled: back from both)
    for (let i = 0; i < 2; i++) { await p.key('b'); await p.settle(); }
    await p.key('b');
    await p.settle();

    // a copy for readers: all of it can be seen, none of it changed
    await p.eval('window.__down = []');
    await menu('reader_btn');
    await wait('window.__down.length === 1');
    const copy = await p.eval('new TextDecoder().decode(window.__down[0][1])');
    pages.set('/reader.html', Buffer.from(copy));
    const writer = p;
    p = await launch(origin + '/reader.html?lang=en');
    const reader = await p.probe();
    await p.click(900, 420);
    await p.type('scribbled');
    await p.key('Escape');
    await p.tick(2);
    const tried = await p.probe();
    const box = await p.loc('Chores');
    await p.click(box[0] + 27, box[1] + 44);
    await p.tick(3);
    await p.key('d');
    await p.tick(2);
    await p.drag([[700, 500], [760, 520], [820, 560]]);
    await p.tick(3);
    const still = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0];
    check('a copy for readers shows everything and takes no change', reader.read_only && reader.blocks === was.blocks && !reader.save_btn && !reader.write_btn && tried.blocks === reader.blocks && !tried.edit && /\[ \] water/.test(still.b.find((b) => b[0] === 1)[5]) && (still.s || []).length === 1 && (await p.eval('kubushka.ex.touched()')) === 0 && p.logs.length === 0, `${JSON.stringify({ ro: reader.read_only, blocks: [reader.blocks, tried.blocks], strokes: (still.s || []).length, toast: tried.toast })} ${p.logs.join(' | ')}`);
    await p.close();
    p = writer;

    // a file put in is part of the draft: it is there again when the page is opened before it was saved
    await p.eval(`kubushka.takeFiles([new File([Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='), (c) => c.charCodeAt(0))], 'dot.png', { type: 'image/png' })], 700, 560)`);
    await p.tick(3);
    // (the draft is written once the hands have rested for a moment)
    const drafted = await wait('(() => { const d = JSON.parse(localStorage.getItem("kubushka:" + location.pathname) || "null"); return !!d && typeof d.json === "string" && d.json.includes("dot.png"); })()', 60);
    await p.eval('location.reload()');
    await sleep(600);
    await wait('typeof kubushka === "object" && !!kubushka.ex');
    await sleep(300);
    await p.tick(3);
    const kept = await p.eval('JSON.stringify([kubushka.attachments.has("dot.png"), kubushka.notes().includes("](dot.png)"), kubushka.ex.touched()])');
    check('a file put in is kept with the draft, and is there again', drafted && kept === '[true,true,1]' && p.logs.length === 0, `${drafted} ${kept} ${p.logs.join(' | ')}`);

    // a lock: the file is written in cipher, and opens with its password alone
    const pass = (...words) => p.eval(`(() => { const f = document.getElementById('lock'), i = f.querySelectorAll('input'); ${JSON.stringify(words)}.forEach((w, k) => { i[k].value = w; }); f.requestSubmit(); })()`);
    await menu('lock_btn');
    await wait('!!document.getElementById("lock")');
    await pass('sesame', 'sesam');
    await sleep(200);
    const differ = await p.eval('!!document.getElementById("lock")');
    await pass('sesame', 'sesame');
    await wait('kubushka.locked()');
    // (the file that waits in the draft is sealed with it)
    const resealed = await wait(`new Promise((res) => { const r = indexedDB.open('kubushka'); r.onsuccess = () => { const q = r.result.transaction('loose').objectStore('loose').getAll(); q.onsuccess = () => res(q.result.some((f) => f.name === 'dot.png') && q.result.every((f) => f.sealed)); }; })`, 30);
    await p.tick(2);
    await saveNow();
    await sleep(1500);
    await p.tick(2);
    await sleep(300);
    const sealed = String(pages.get('/dav/more.html'));
    const stub = JSON.parse(notesIn(sealed));
    const vault = (/<script[^>]*id="vault"[^>]*>([\s\S]*?)<\/script>/.exec(sealed) || ['', ''])[1];
    check('a notebook under lock is written in cipher', differ && resealed && (await p.probe()).locked && stub.locked === 1 && !stub.dice && vault.length > 1000 && !/data-file=|data-version=/.test(sealed.replace(/<script[^>]*data-src=[\s\S]*?<\/script>/g, '')) && !Buffer.from(vault, 'base64').toString('latin1').includes('Chores'), `${JSON.stringify(Object.keys(stub))}, ${vault.length} sealed`);
    // (what is written after that goes into a draft that is sealed too)
    await write(900, 600, 'a secret word');
    await wait('(localStorage.getItem("kubushka:" + location.pathname) || "").includes("sealed")', 60);
    const draft = await p.eval('localStorage.getItem("kubushka:" + location.pathname) || ""');
    await p.eval('location.reload()');
    await sleep(600);
    const asked = await wait('!!document.getElementById("lock") && typeof kubushka === "undefined"');
    await pass('open sesame');
    const refused = await wait('!!document.getElementById("lock") && document.querySelector("#lock div").textContent !== ""');
    await pass('sesame');
    await wait('typeof kubushka === "object" && !!kubushka.ex && !document.getElementById("lock")');
    await sleep(300);
    await p.tick(3);
    const opened = await p.probe();
    const back = await p.eval('JSON.stringify([kubushka.locked(), kubushka.attachments.has("dot.png"), kubushka.versions().length > 0, kubushka.notes().includes("a secret word"), kubushka.ex.touched()])');
    check('… as is its draft; it opens with its password, and with no other', /"sealed"/.test(draft) && !draft.includes('secret') && !/"json"/.test(draft) && asked && refused && opened.locked && back === '[true,true,true,true,1]' && !!(await p.loc('Chores')) && p.logs.length === 0, `${draft.slice(0, 60)}… asked ${asked}, refused ${refused}, ${back} ${p.logs.join(' | ')}`);
    // the lock is taken off again
    await menu('lock_btn');
    await wait('!!document.getElementById("lock")');
    await pass('', '');
    await wait('!kubushka.locked()');
    await p.tick(2);
    await saveNow();
    const open = JSON.parse(notesIn(pages.get('/dav/more.html')));
    check('the lock is taken off again', !(await p.probe()).locked && !open.locked && Array.isArray(open.dice) && !/id="vault"/.test(String(pages.get('/dav/more.html')).replace(/<script[^>]*data-src=[\s\S]*?<\/script>/g, '')) && JSON.stringify(open).includes('a secret word') && p.logs.length === 0, `${Object.keys(open)} ${p.logs.join(' | ')}`);
    await p.close();
  }

  // on a phone: fingers and no keys, a narrow window, and a keyboard that comes up over the foot of it
  {
    const [PW, PH] = [412, 915];
    p = await launch(origin + '/kubushka.html?lang=en', { width: PW, height: PH, phone: true });
    const where = async (name) => JSON.stringify(JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].b.find((b) => b[5].includes(name)).slice(0, 5));
    let pr = await p.probe();
    const high = pr.undo_btn && pr.redo_btn ? pr.redo_btn[0] - pr.undo_btn[0] : 0;
    check('on a phone the buttons are made for fingers and stand in one row, and the steps back and on are among them', pr.fingers && pr.compact && high > 38 && pr.bar_h > 48 && pr.bar_h < 70 && p.logs.length === 0, `${JSON.stringify([pr.fingers, high, pr.bar_h])} ${p.logs.join(' | ')}`);

    // what links to the note in hand is listed beside it - and where a narrow window leaves no room
    // there, below it or above it: never upon what is being written. With a keyboard on the screen,
    // in what the keyboard leaves - or not at all
    {
      const apart = (b) => !!b && (b[1] >= b[7] || b[3] <= b[5] || b[0] >= b[6] || b[2] <= b[4]);
      // (a phone shows a part of the sheet: the pen of the first note stands where its last line ends,
      // beyond the edge of the window - the finger slides the sheet along until it is there)
      let pen = (await p.probe()).pens[0];
      for (let i = 0; i < 8 && pen[1] > PW - 40; i++) { await p.swipe([[380, 300], [300, 300], [180, 300], [60, 300]]); pen = (await p.probe()).pens[0]; }
      await p.tap(pen[1], pen[2]);
      await p.tick(4);
      const one = await p.probe();
      await p.eval('kubushka.cover(320)');
      await p.tick(4);
      const two = await p.probe();
      await p.eval('kubushka.cover(0)');
      await p.tick(2);
      await p.key('Escape');
      await p.tick(3);
      check('on a narrow screen, what links to the note being written is listed below or above it - never upon it, and never under the keyboard',
        !!one.edit && apart(one.back_at) && one.back_at[0] >= 0 && one.back_at[2] <= PW && (!two.back_at || (apart(two.back_at) && two.back_at[3] <= PH - 320 && two.back_at[1] >= 0)) && !(await p.probe()).edit,
        JSON.stringify([!!one.edit, one.back_at, two.back_at, two.raise]));
      // (and back to where reading begins: home shows the whole sheet, and once more the sheet as it is read)
      const k1 = (await p.probe()).k;
      await p.key('h');
      await p.settle();
      const small = (await p.probe()).k;
      await p.key('h');
      await p.settle();
      pr = await p.probe();
      const home = await p.loc('Kubushka');
      check('home shows the whole sheet on a phone, and asked again the sheet as it is read, from where reading begins', small < k1 * 0.6 && near(small, pr.fit, 0.01) && near(pr.k, k1, 0.01) && home[0] > 0 && home[0] < 120 && home[1] > 0 && home[1] < 160, JSON.stringify([k1, small, pr.k, pr.fit, home]));
    }

    // a pinch is a magnifying glass: what lies between the fingers stays there - also when they lift
    let at = await p.loc('What to look at next');
    const mid = [at[0] + 60, at[1] + 10];
    // (a phone shows the sheet as it is read, and that is where the pinch begins)
    const k0 = (await p.probe()).k;
    await p.pinch([[mid[0] - 20, mid[1]], [mid[0] - 70, mid[1]]], [[mid[0] + 20, mid[1]], [mid[0] + 70, mid[1]]]);
    await p.settle();
    pr = await p.probe();
    at = await p.loc('What to look at next');
    const scale = pr.k / k0;
    check('a pinch brings closer what lies between the fingers, and it stays close when they lift', scale > 3 && near(at[0] + 60 * scale, mid[0], 3) && near(at[1] + 10 * scale, mid[1], 3), `${scale} ${JSON.stringify(at)} ${JSON.stringify(mid)}`);

    // one finger slides the view, wherever it starts; no note is moved by it, and none written in
    const lay = await where('What to look at next');
    await p.swipe([[200, 500], [200, 480], [200, 440], [200, 400], [200, 360]]);
    const up = await p.loc('What to look at next');
    await p.swipe([[100, up[1] + 30], [120, up[1] + 30], [160, up[1] + 30], [200, up[1] + 30]]);
    const along = await p.loc('What to look at next');
    pr = await p.probe();
    const idle = await p.eval('document.activeElement !== document.getElementById("quill")');
    check('one finger slides the view, over paper and over notes, and moves none of them', near(up[1], at[1] - 140, 2) && near(along[0], up[0] + 100, 2) && lay === await where('What to look at next') && pr.sel.blocks === 0 && idle, `${JSON.stringify([at, up, along])} ${idle}`);

    // (the free paper above a note is slid down to where a keyboard will be: something is written
    // there below - and it is slid now, for this browser is slow to pass on fingers after one has rested)
    const band = async () => { return (await p.loc('What to look at next'))[1] - 60; };
    for (let i = 0; i < 6 && Math.abs((await band()) - 700) > 30; i++) { const d = Math.max(-260, Math.min(260, 700 - (await band()))); await p.swipe([[200, 380], [200, 380 + d / 3], [200, 380 + 2 * d / 3], [200, 380 + d]]); }
    const low = await p.loc('What to look at next');

    // a finger that rests on a note takes hold of it; and what was done is undone by a button
    await p.swipe([[100, low[1] + 14], [100, low[1] + 34], [100, low[1] + 54]], 520);
    pr = await p.probe();
    const taken = await where('What to look at next');
    check('a finger that rests on a note takes hold of it', taken !== lay && pr.sel.blocks === 1 && !!pr.delete_btn, `${lay} ${taken} ${JSON.stringify(pr.sel)}`);
    await p.tap(...pr.undo_btn);
    const undone = await where('What to look at next');
    await p.tap(...(await p.probe()).redo_btn);
    const redone = await where('What to look at next');
    await p.tap(...(await p.probe()).undo_btn);
    check('… and a step back and the step again have their buttons', undone === lay && redone === taken && lay === await where('What to look at next'), `${undone} ${redone}`);

    // a tap writes. The keyboard comes up over the foot of the window, which stays as large as it
    // was: the tools are put away for as long - they would take what is left of it - and the line
    // being written stands above the keyboard
    // (on free paper, low in the window)
    await p.tap(200, await band());
    const writing = await p.eval('document.activeElement === document.getElementById("quill")');
    const field = await p.eval('document.getElementById("quill").getBoundingClientRect().top');
    // (a phone that is not Android: the notebook writes the note itself, and the field that takes the typing stays out of sight)
    const drawn = [await p.eval('getComputedStyle(document.getElementById("quill")).opacity'), (await p.probe()).field || null, (await p.probe()).pens.length];
    await p.eval('kubushka.cover(320)');
    await p.tick(3);
    pr = await p.probe();
    const lifted = [pr.raise, pr.find_btn || pr.save_btn || pr.more_btn || pr.undo_btn || null, pr.k, pr.bar_h, pr.cover];
    await p.type('- one');
    await p.tick(2);
    // (such a keyboard breaks the line without saying that Enter was pressed)
    await p.send('Input.dispatchKeyEvent', { type: 'char', text: '\r' });
    await p.tick(2);
    await p.type('two');
    await p.tick(3);
    const list = await p.eval('document.getElementById("quill").value');
    const more = (await p.probe()).raise;
    await p.eval('kubushka.cover(0)');
    await p.tick(3);
    pr = await p.probe();
    check('a keyboard on the screen puts the tools away for as long as it is there, and leaves the line being written in sight above it', writing && field < PH * 0.3 && lifted[0] > 80 && lifted[1] === null && lifted[3] === 0 && lifted[4] === 320 && near(lifted[2], scale * k0, 1) && more > lifted[0] && pr.raise === 0 && pr.bar_h > 40 && pr.find_btn[1] > PH - 150,
      `${JSON.stringify([writing, field, lifted, more, pr.raise, pr.find_btn])}`);
    check('… and a line broken without the Enter key goes on with the list all the same', list === '- one\n- two', JSON.stringify(list));
    check('a phone that is not Android keeps the notebook\'s own way: a tap writes, the notebook paints what is written, and no text field lies over the note', writing && drawn[0] === '0' && drawn[1] === null && drawn[2] > 0, JSON.stringify(drawn));
    await p.tap(...pr.find_btn);
    await p.tick(2);
    await p.type('Colophon');
    await p.tick(2);
    await p.send('Input.dispatchKeyEvent', { type: 'char', text: '\r' });
    await p.settle();
    const found = await p.loc('Colophon');
    check('… or takes what was typed to find a note', found && found[6] > 0.99 && found[0] > 0 && found[0] < PW, JSON.stringify(found));

    // the things done less often fit a window that is low; and the lock asks in words
    await p.close();
    p = await launch(origin + '/kubushka.html?lang=de', { width: PH, height: PW, phone: true });
    pr = await p.probe();
    const rows = [];
    for (const b of ['record_btn', 'history_btn', 'import_btn', 'export_md_btn', 'reader_btn', 'export_btn', 'lock_btn']) rows.push(await p.under(async () => (await p.probe())[b], 'tap'));
    check('on its side, the things done less often still fit the window', rows.every((b) => b && b[0] > 20 && b[0] < PH - 20 && b[1] > 20 && b[1] < PW - 40), JSON.stringify(rows));
    await p.tap(...rows[6]);
    for (let i = 0; i < 40 && !(await p.eval('!!document.getElementById("lock")')); i++) await sleep(50);
    const asks = JSON.parse(await p.eval('JSON.stringify([...document.querySelectorAll("#lock input")].map((i) => i.placeholder).concat([...document.querySelectorAll("#lock button")].map((b) => b.textContent)))'));
    check('the lock asks for a password in the words of the language', asks.length === 4 && asks[0] === 'Passwort' && asks[1].length > 8 && asks[2].length > 3 && !/undefined|[{"]/.test(asks.join(' ')), JSON.stringify(asks));
    await p.eval('document.querySelectorAll("#lock button")[1].click()');
    await p.close();
  }

  // on Android a note is written in in the device's own text field, laid over the note: there its handles, its menu
  // with cut, copy and paste, and its keyboard work as in any field of the device. A tap on a note does not open it:
  // a finger held on a note chooses it, and a tap on the chosen note - or on its pen - opens it; a finger held on
  // free paper begins a note there
  {
    const [PW, PH] = [412, 915];
    const ANDROID = 'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/133.0.0.0 Mobile Safari/537.36';
    p = await launch(origin + '/kubushka.html?lang=en', { width: PW, height: PH, phone: true, agent: ANDROID });
    const quill = () => p.eval('(() => { const q = document.getElementById("quill"), r = q.getBoundingClientRect(), cs = getComputedStyle(q); return [r.left, r.top, r.width, r.height, cs.opacity, cs.pointerEvents, document.activeElement === q, q.value]; })()');
    // (how much of a box on the canvas is written on: its dark pixels - the field itself is not on the canvas)
    const inked = (b) => p.eval(`(() => { const x0 = Math.max(0, Math.round(${b[0]})), y0 = Math.max(0, Math.round(${b[1]})), w = Math.min(${PW} - x0, Math.round(${b[2]})), h = Math.min(${PH} - y0, Math.round(${b[3]})); const d = document.getElementById('paper').getContext('2d').getImageData(x0, y0, w, h).data; let n = 0; for (let i = 0; i < d.length; i += 4) if (d[i] + d[i + 1] + d[i + 2] < 330) n++; return n; })()`);
    const where = async (name) => JSON.stringify(JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].b.find((b) => b[5].includes(name)).slice(0, 5));
    // (the whole sheet, small: what is held there is far too small to be written in as it is)
    await p.key('h');
    await p.settle();
    let pr = await p.probe();
    const small = pr.k;
    let at = await p.loc('What to look at next');
    const spot = pr.words.find((w) => near(w[1], at[0] + 4, 40) && near(w[2], at[1] + 3, 12)) || [0, at[0] + 10, at[1] + 4];
    await p.tap(spot[1], spot[2]);
    await p.settle();
    const tapped = await p.probe();
    // (a tap there brings the place close, as on any phone; a tap on the note then still writes nothing)
    at = await p.loc('What to look at next');
    await p.tap(at[0] + 30, at[1] + 30);
    await p.tick(3);
    const tapped2 = await p.probe();
    await p.key('h');
    await p.settle();
    at = await p.loc('What to look at next');
    await p.swipe([[at[0] + 6, at[1] + 4]], 650);
    await p.tick(3);
    const held = await p.probe();
    const heldQuill = await quill();
    at = await p.loc('What to look at next');
    await p.tap(at[0] + 6, at[1] + 4);
    await p.settle();
    pr = await p.probe();
    let q = await quill();
    const f = pr.field || [0, 0, 0, 0, 0];
    const box = await p.loc('What to look at next');
    check('on Android a tap on a note does not write in it; a finger held on it chooses it, and opens nothing',
      !tapped.edit && !tapped2.edit && tapped.pens.length > 0 && !held.edit && !held.field && held.sel.blocks === 1 && heldQuill[4] === '0' && heldQuill[5] === 'none',
      JSON.stringify([!!tapped.edit, !!tapped2.edit, tapped.pens.length, !!held.edit, held.field, held.sel, heldQuill.slice(4, 6)]));
    check('… a tap on the chosen note writes in it: the view comes close to it, and the device\'s own text field lies over it - seen, as wide as the note, in letters large enough to read',
      !!pr.edit && pr.k > small * 1.5 && f[4] >= 15 && near(q[0], f[0], 1) && near(q[1], f[1], 1) && near(q[2], f[2], 1) && q[4] === '1' && q[5] === 'auto' && q[6] && q[7] === pr.edit.text
        && f[0] >= 0 && f[1] >= 0 && f[1] + f[3] < PH - pr.bar_h && near(box[3], f[3], 2) && p.logs.length === 0,
      JSON.stringify([!!pr.edit, small, pr.k, f, q.slice(0, 7), box, p.logs]));

    // the notebook paints none of the words under the field; what is typed in the field, and words chosen there, reach the notebook
    // (on its first line, where no thread of its links runs)
    const bare = await inked([f[0] + 30, f[1] + 3, 260, f[4] * 1.42 - 6]);
    await p.type('Qvzk ');
    await p.tick(3);
    const typed = (await p.probe()).edit;
    await p.eval('document.getElementById("quill").setSelectionRange(3, 9)');
    await sleep(80);
    await p.tick(3);
    const chosen = (await p.probe()).edit;
    check('… there the notebook paints none of the words, only the frame of the note; what is typed in the field and words chosen in it reach the notebook',
      bare < 10 && typed.text.includes('Qvzk ') && (await quill())[7] === typed.text && chosen.s === 3 && chosen.e === 9, JSON.stringify([bare, typed.text.slice(0, 30), chosen.s, chosen.e]));

    // one finger dragged on the field slides the view; the note is written in still
    const f0 = (await p.probe()).field;
    await p.swipe([[200, f0[1] + 20], [200, f0[1] + 40], [200, f0[1] + 60], [200, f0[1] + 80]]);
    await p.tick(3);
    pr = await p.probe();
    q = await quill();
    check('… one finger dragged on the field slides the view, and the field goes with the note, which is written in still', !!pr.edit && !!pr.field && near(pr.field[1], f0[1] + 60, 3) && near(q[1], pr.field[1], 1), JSON.stringify([f0, pr.field, q.slice(0, 2), !!pr.edit]));

    // a tap beside the field leaves the note: the field is hidden, and the notebook paints the note again
    const f1 = pr.field;
    await p.tap(PW / 2, Math.max(70, f1[1] - 40));
    await p.tick(3);
    pr = await p.probe();
    q = await quill();
    const back = await inked([f1[0] + 30, f1[1] + 3, 260, f1[4] * 1.42 - 6]);
    check('… and a tap beside it leaves the note: the field is out of sight and takes no finger, and the notebook paints the note again',
      !pr.edit && !pr.field && q[4] === '0' && q[5] === 'none' && !q[6] && back > bare + 100 && p.logs.length === 0, JSON.stringify([!!pr.edit, pr.field, q.slice(0, 7), back, bare, p.logs]));

    // a finger that rests on a note and then moves carries the note, as on any phone - and writes nothing
    const lay = await where('Kubushka');
    const k0 = await p.loc('Kubushka');
    // (its head may lie above the window: it is taken hold of where it is to be seen)
    const grip = Math.max(k0[1] + 12, 110);
    await p.swipe([[k0[0] + 20, grip], [k0[0] + 20, grip + 20], [k0[0] + 20, grip + 50], [k0[0] + 20, grip + 80]], 600);
    await p.tick(3);
    pr = await p.probe();
    const k1 = await p.loc('Kubushka');
    check('… a finger that rests on a note and then moves carries it, and writes nothing', !pr.edit && lay !== await where('Kubushka') && near(k1[1], k0[1] + 80, 4) && pr.sel.blocks === 1, JSON.stringify([lay, k0, k1, !!pr.edit, pr.sel]));

    // free paper: a finger held there begins a note, in the field, and the view comes close to it; a tap there begins nothing
    // (where the sheet is bare: between its two columns, below the middle)
    const paper = async (a, b) => {
      const one = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].b, of = (name) => one.find((n) => n[5].includes(name));
      const [tn, wn, kn] = [of('Getting about'), of('How it is built'), of('Kubushka')];
      const [ts, ws, ks] = [await p.loc('Getting about'), await p.loc('How it is built'), await p.loc('Kubushka')];
      return [ks[0] + (a - kn[1]) / (wn[1] - kn[1]) * (ws[0] - ks[0]), ks[1] + (b - kn[2]) / (tn[2] - kn[2]) * (ts[1] - ks[1])];
    };
    await p.key('Escape');
    await p.key('h');
    await p.settle();
    const whole = await p.probe();
    const free = await paper(0.51, 0.6);
    await p.swipe([free], 650);
    await p.settle();
    const begun = await p.probe();
    const begunQuill = await quill();
    await p.type('Qvzk on bare paper');
    await p.tick(3);
    const begunText = (await p.probe()).edit;
    const bf = begun.field || [0, 200, 0, 0, 0];
    await p.tap(PW / 2, bf[1] > 90 ? bf[1] - 40 : bf[1] + 80);
    await p.tick(3);
    const after = await p.probe();
    const free2 = await paper(0.51, 0.56);
    await p.tap(free2[0], free2[1]);
    await p.tick(3);
    const tappedPaper = await p.probe();
    check('… a finger held on free paper begins a note there, in the device\'s own text field, and the view comes close to it; a tap on free paper begins nothing',
      begun.blocks === whole.blocks + 1 && !!begun.edit && begun.edit.text === '' && !!begun.field && begun.k > whole.k * 1.5 && bf[4] >= 15 && begunQuill[4] === '1' && begunQuill[6] && near(begunQuill[0], bf[0], 1) && near(begunQuill[1], bf[1], 1)
        && begunText.text === 'Qvzk on bare paper' && !after.edit && after.blocks === whole.blocks + 1 && free2[1] > 60 && free2[1] < PH - 220 && !tappedPaper.edit && tappedPaper.blocks === after.blocks && p.logs.length === 0,
      JSON.stringify([whole.blocks, whole.k, free, begun.blocks, begun.k, begun.field, begunQuill.slice(0, 7), begunText && begunText.text, after.blocks, free2, !!tappedPaper.edit, tappedPaper.blocks, p.logs]));
    await p.close();
  }

  // numbers as each language writes them; dark paper where the device is set to dark
  {
    const notes = [
      [1, 0.05, 0.07, 0.4, 0.02, '# Kasse\n| Ding | Preis |\n|---|---|\n| Rad | 1.234,50 |\n| Brot | 2,25 |\n| alles | =sum |\n\n{{sum: is:todo}}'],
      [2, 0.55, 0.07, 0.38, 0.02, '# Aufgaben\n- [ ] Miete 12.500\n- [ ] Strom 60,5\n- [ ] am 1.3.2027 nichts'],
      [3, 0.05, 0.6, 0.4, 0.02, '# Papier\n```css\n[data-tag="weiss"] { background: #ffffff; }\n[data-tag="rot"] { color: #7a2318; background: #f3dfbd; }\n```'],
      [4, 0.55, 0.6, 0.3, 0.02, 'auf Weiß #weiss'],
      [5, 0.55, 0.75, 0.3, 0.02, 'auf Rot #rot'],
    ];
    const book = (lang) => {
      const store = { v: 1, stamp: '', rev: 5, lang, next: 6, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
      pages.set(`/num-${lang}.html`, Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
      return `${origin}/num-${lang}.html`;
    };
    // everything the sheet in view says, as it is written on the canvas
    const said = () => p.eval(`(() => {
      const told = [], was = CanvasRenderingContext2D.prototype.fillText;
      CanvasRenderingContext2D.prototype.fillText = function (t, ...rest) { told.push(String(t)); return was.call(this, t, ...rest); };
      kubushka.ex.layers(0);
      for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1);
      kubushka.ex.layers(1);
      CanvasRenderingContext2D.prototype.fillText = was;
      return told.join(' ');
    })()`);
    // how light the paper is where nothing is written: its corner at the foot
    const light = () => p.eval(`(() => {
      for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1);
      const c = document.getElementById('paper'), d = c.getContext('2d').getImageData(c.width - 12, Math.round(c.height * 0.55), 1, 1).data;
      return Math.round(0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2]);
    })()`);

    // (the browser speaks American English: it has no say in how German writes)
    p = await launch(book('de'));
    let told = await said();
    const de = await p.eval('kubushka.numbers()');
    check('what is worked out is written the way the language writes numbers', de === '1.234.567,5\n1.234' && told.includes('1.236,75') && told.includes('12.560,5') && p.logs.length === 0, `${JSON.stringify(de)} ${told.slice(0, 300)} ${p.logs.join(' | ')}`);
    await p.close();
    p = await launch(book('en'));
    told = await said();
    check('… and a number is read as it is written, whoever reads it', told.includes('1,236.75') && !told.includes('1.236,75') && await p.eval('kubushka.numbers()') === '1,234,567.5\n1,234', told.slice(0, 300));
    const day = await light();
    const pr0 = await p.probe();
    // what the notebook's styles make of its notes: how much of the picture has the ground of each, and the inks
    const grounds = () => p.eval(`(() => {
      for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1);
      const c = document.getElementById('paper'), d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
      let white = 0, red = 0;
      for (let i = 0; i < d.length; i += 4) { if (d[i] === 255 && d[i + 1] === 255 && d[i + 2] === 255) white++; else if (d[i] === 243 && d[i + 1] === 223 && d[i + 2] === 189) red++; }
      return [white, red, kubushka.inks().map((i) => i.toString(16)).sort().join(' ')];
    })()`);
    const alike = (x, y) => x[0] > 500 && x[1] > 500 && Math.abs(x[0] - y[0]) <= x[0] * 0.02 && Math.abs(x[1] - y[1]) <= x[1] * 0.02 && x[2] === y[2];
    const opened = [await grounds()], turnedTo = [];
    await p.eval('kubushka.paper(true)');
    turnedTo[1] = await grounds();
    await p.eval('kubushka.paper(false)');
    turnedTo[0] = await grounds();
    await p.close();

    p = await launch(book('en'), { scheme: 'dark' });
    let pr = await p.probe();
    const dark = await light();
    const inks = JSON.parse(await p.eval('JSON.stringify(kubushka.inks())'));
    check('where the device is set to dark, the paper is dark and the ink light', !pr0.night && pr.night && day > 200 && dark < 70 && p.logs.length === 0, `${day} ${dark} ${p.logs.join(' | ')}`);
    opened[1] = await grounds();
    check('a notebook whose paper is turned while it lies open keeps its styles: it looks as if it had been opened on that paper', alike(opened[0], turnedTo[0]) && alike(opened[1], turnedTo[1]), JSON.stringify([opened, turnedTo]));
    check('… but a note whose style gives it a light ground keeps dark ink', inks.includes(0x18203eff) && inks.includes(0x7a2318ff) && !inks.includes(0xf1e6cdff), inks.map((c) => c.toString(16)).join(' '));
    // the button turns the paper, and the browser remembers that as long as it is not what the device says
    await p.click(...pr.more_btn);
    pr = await p.probe();
    await p.click(...pr.paper_btn);
    await sleep(60);
    const turned = [(await p.probe()).night, await light(), await p.eval('localStorage.getItem("kubushka.paper")')];
    await p.eval('location.reload()');
    for (let i = 0; i < 60 && !(await p.eval('!!(window.kubushka && kubushka.probe)').catch(() => false)); i++) await sleep(100);
    const again = (await p.probe()).night;
    await p.eval('kubushka.paper(true)');
    await sleep(60);
    const back = [(await p.probe()).night, await p.eval('localStorage.getItem("kubushka.paper")')];
    check('the paper can be turned light all the same, and stays so in this browser', turned[0] === false && turned[1] > 200 && turned[2] === 'light' && again === false && back[0] === true && back[1] === null, JSON.stringify([turned, again, back]));
    await p.close();
  }

  // a note is cut short by a note below it only where its lines would run into that note's writing
  {
    // (a tall note of short lines, and lower down, far to its right, another. The paper a note may be
    // written on is much wider than these lines: the two overlap there, and nowhere that shows)
    const tall = '# Tall\n' + ['one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve'].join('\n');
    const notes = [[1, 0.08, 0.55, 0.595, 0.0178, tall], [2, 0.6, 0.42, 0.3, 0.0178, '# Aside\na few words\nfar to the right']];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 6, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
    pages.set('/beside.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/beside.html');
    await p.settle();
    const cut = async () => (await p.probe()).long.length;
    const pull = async (dx, dy) => { const at = await p.loc('Tall'); const [x, y] = [at[0] + 20, at[1] + 6]; await p.drag([[x, y], [x + dx / 3, y + dy / 3], [x + 2 * dx / 3, y + 2 * dy / 3], [x + dx, y + dy]]); await p.tick(3); };
    const before = await cut();
    // up the sheet, until the other note begins lower than it does
    await pull(48, -300);
    const beside = [await cut(), ...(await p.loc('Tall')).slice(0, 4), ...(await p.loc('Aside')).slice(0, 2)];
    check('a note dragged to where another begins lower down, far beside its lines, shows whole: bare paper is in the way of nothing',
      before === 0 && beside[0] === 0 && beside[2] < beside[6] - 100 && beside[2] + beside[4] > beside[6] + 40 && beside[1] + beside[3] < beside[5] - 100, JSON.stringify([before, beside]));
    // ... and on, until its lines would be written over the other note's
    const gap = beside[5] - beside[1];
    await pull(gap + 22, 0);
    const over = [await cut(), ...(await p.probe()).long.map((l) => l[3]), (await p.loc('Aside'))[1]];
    check('… and where its lines would run into the other note it ends above that one, with a bar to wind it by', over[0] === 1 && over[1] < over[2] && over[1] > over[2] - 40 && p.logs.length === 0, JSON.stringify(over) + p.logs.join(' | '));
    await p.close();

    // a note with nothing in it is no note: nothing shows of it, and it must not be there
    // (a notebook saved with the caret in a note just begun holds one - here right under the lines of the tall note)
    const held = { ...store, dice: [{ f: [{ b: [[1, 0.3, 0.1, 0.595, 0.0178, tall], [2, 0.32, 0.4, 0.3, 0.0178, '']] }, {}, {}, {}, {}, {}] }] };
    pages.set('/unwritten.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(held) + b)));
    p = await launch(origin + '/unwritten.html');
    await p.settle();
    const opened = [(await p.probe()).blocks, await cut()];
    check('a notebook that was saved with an empty note opens without it, and nothing unseen cuts the note above it short', opened[0] === 1 && opened[1] === 0, JSON.stringify(opened));
    // ... and undo leaves none behind: a note is moved, another begun, written and left
    const was = (await p.loc('Tall')).slice(0, 2);
    await pull(-150, 60);
    const moved = (await p.loc('Tall')).slice(0, 2);
    await p.click(900, 520);
    await p.type('soon gone');
    await p.key('Escape');
    await p.tick(2);
    const written = (await p.probe()).blocks;
    // (one step back is the moment before its first letter: the note was there then, with nothing in it)
    await p.key('z', CTRL);
    await p.tick(2);
    const unwritten = [(await p.probe()).blocks, ...(await p.loc('Tall')).slice(0, 2)];
    // (and the step before that is the move, not the beginning of a note that is gone already)
    await p.key('z', CTRL);
    await p.tick(2);
    const unmoved = [(await p.probe()).blocks, ...(await p.loc('Tall')).slice(0, 2)];
    await p.key('y', CTRL);
    await p.key('y', CTRL);
    await p.tick(2);
    const redone = (await p.probe()).blocks;
    check('to undo the writing of a new note takes the note away, and leaves no empty one that nobody sees; the step before it is what was done before, and both are done again',
      written === 2 && unwritten[0] === 1 && near(unwritten[1], moved[0], 1) && near(moved[0], was[0] - 150, 2) && unmoved[0] === 1 && near(unmoved[1], was[0], 1) && near(unmoved[2], was[1], 1) && redone === 2 && p.logs.length === 0,
      JSON.stringify([was, moved, written, unwritten, unmoved, redone]) + p.logs.join(' | '));
    await p.close();
  }

  // words dropped on the paper; Escape and a page laid open; a chosen note copied, cut and put down
  {
    pages.set('/laid.html', Buffer.from('a page of the test, laid open on the paper'));
    const carried = '# Carried\nThis note is taken along.\n- one\n- two';
    const notes = [[1, 0.05, 0.06, 0.4, 0.0178, carried], [2, 0.05, 0.4, 0.45, 0.0178, '# Showing\n![a page|300x160](' + origin + '/laid.html)\nwords after it']];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 20, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
    const page = Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b));
    pages.set('/carry.html', page);
    p = await launch(origin + '/carry.html');
    await p.settle();
    // (the notes of the first die, sheet by sheet: number, first line, where)
    const lie = async () => JSON.parse(await p.eval('kubushka.notes()')).dice[0].f.map((f) => (f && f.b ? f.b.map((b) => [b[0], b[5].split('\n')[0], +b[1].toFixed(3), +b[2].toFixed(3), +b[3].toFixed(3), +b[4].toFixed(4)]) : []));
    const let_fall = (x, y, kinds) => p.eval(`(() => { const dt = new DataTransfer(); for (const [k, v] of ${JSON.stringify(kinds)}) dt.setData(k, v); window.dispatchEvent(new DragEvent('drop', { dataTransfer: dt, clientX: ${x}, clientY: ${y}, bubbles: true, cancelable: true })); })()`);
    await let_fall(820, 150, [['text/plain', 'Words marked on a page\r\nand a second line\r\n\r\n\r\n\r\nand a paragraph after a wide gap  '], ['text/html', 'Words']]);
    await p.tick(3);
    const fell = (await lie())[0];
    const whole = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].b[2][5];
    const car = await p.loc('Carried');
    await let_fall(car[0] + 30, car[1] + 30, [['text/plain', 'let go over a note']]);
    await p.tick(3);
    const onto = (await lie())[0];
    check('words marked on another page and dragged onto the paper are a note where they are let go - and let go over a note, they lie below it, not across it',
      fell.length === 3 && fell[2][1] === 'Words marked on a page' && whole === 'Words marked on a page\nand a second line\n\nand a paragraph after a wide gap' && near(fell[2][2], 820 / 800 - 0.3, 0.01) && fell[2][3] > 0.1 && fell[2][3] < 0.25
      && onto.length === 4 && onto[3][1] === 'let go over a note' && near(onto[3][2], 0.05, 0.03) && onto[3][3] > 0.15 && onto[3][3] < 0.4 && (await p.probe()).sel.blocks === 0 && p.logs.length === 0, JSON.stringify([fell, whole, onto]) + p.logs.join(' | '));

    // Escape does what is nearest, and no more: it leaves the note - the page laid open stays
    const open = () => p.eval(`[...document.querySelectorAll('#frames iframe')].filter((f) => f.style.visibility !== 'hidden').length`);
    const sh = await p.loc('Showing');
    await p.click(sh[0] + 100, sh[1] + 90);
    await p.tick(5);
    await sleep(300);
    await p.tick(3);
    const laid = await open();
    await p.click(sh[0] + 30, sh[1] + sh[3] - 8);
    await p.tick(3);
    const writing = (await p.eval('document.activeElement && document.activeElement.id')) === 'quill';
    await p.key('Escape');
    await p.tick(3);
    const left = [(await p.eval('document.activeElement && document.activeElement.id')) === 'quill', await open()];
    await p.key('Escape');
    await p.tick(3);
    const away = await open();
    check('Escape leaves the note that is written in and no more: a page laid open on the paper - a film that plays - stays; an Escape with nothing nearer to do puts it away',
      laid === 1 && writing && left[0] === false && left[1] === 1 && away === 0 && p.logs.length === 0, JSON.stringify([laid, writing, left, away]) + p.logs.join(' | '));

    // a note chosen with the right button goes along with Ctrl + C or Ctrl + X, and Ctrl + V puts it down
    const right = async (x, y) => {
      await p.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none', buttons: 0 });
      await p.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'right', buttons: 2, clickCount: 1 });
      await p.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'right', buttons: 0, clickCount: 1 });
      await p.tick(3);
    };
    const point = (x, y) => p.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none', buttons: 0 });
    // (what the keys Ctrl + V bring: the words on the clipboard of the device)
    const put_down = (text) => p.eval(`(() => { const dt = new DataTransfer(); dt.setData('text/plain', ${JSON.stringify(text)}); const e = new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }); document.dispatchEvent(e); return e.defaultPrevented; })()`);
    await right(car[0] + 30, car[1] + 30);
    const chosen = (await p.probe()).sel.blocks;
    await p.key('c', CTRL);
    await p.tick(2);
    await point(800, 520);
    const took = await put_down(carried);
    await p.tick(3);
    const twice = (await lie())[0];
    const copy = twice[4] || [];
    check('a note chosen with the right button is copied with Ctrl + C, and Ctrl + V puts a copy of it down where the pointer is: as wide and as large as it is, and chosen, to be dragged on',
      chosen === 1 && took === true && twice.length === 5 && twice[0][0] === 1 && copy[0] !== 1 && copy[1] === '# Carried' && near(copy[2], 0.7, 0.01) && near(copy[3], 0.65, 0.01) && copy[4] === 0.4 && copy[5] === 0.0178 && (await p.probe()).sel.blocks === 1 && p.logs.length === 0,
      JSON.stringify([chosen, took, twice]) + p.logs.join(' | '));
    await p.key('Escape');
    await p.tick(2);
    await right(car[0] + 30, car[1] + 30);
    await p.key('x', CTRL);
    await p.tick(3);
    const gone = (await lie())[0];
    await p.key('ArrowRight', CTRL);
    await p.settle();
    await point(500, 300);
    await put_down(carried);
    await p.tick(3);
    const there = await lie();
    // (words that were not copied here are a note of their own - below the one the pointer is on)
    await put_down('words from somewhere else');
    await p.tick(3);
    const more = (await lie())[1];
    for (let i = 0; i < 3; i++) await p.key('z', CTRL);
    await p.tick(3);
    const back = await lie();
    check('… cut with Ctrl + X it leaves its sheet, and put down on another it is the same note, by its number; words from elsewhere are put down as a note of their own; and each step is taken back',
      gone.length === 4 && !gone.some((b) => b[0] === 1) && there[0].length === 4 && there[1].length === 1 && there[1][0][0] === 1 && there[1][0][1] === '# Carried' && there[1][0][4] === 0.4
      && more.length === 2 && more[1][1] === 'words from somewhere else' && more[1][3] > there[1][0][3] + 0.05 && back[0].length === 5 && back[0].some((b) => b[0] === 1) && back[1].length === 0 && p.logs.length === 0,
      JSON.stringify([gone, there, more, back]) + p.logs.join(' | '));
    await p.close();

    // ... and by touch: what can be done with what is chosen stands in as many rows as it takes
    pages.set('/carry.html', Buffer.from(String(page).replace(JSON.stringify(store), JSON.stringify({ ...store, dice: [{ f: [{ b: [[1, 0.05, 0.3, 0.4, 0.0178, carried]] }, {}, {}, {}, {}, {}] }] }))));
    p = await launch(origin + '/carry.html', { width: 412, height: 915, phone: true });
    await p.settle();
    const held = await p.loc('Carried');
    await p.swipe([[held[0] + 40, held[1] + 40]], 700);
    await p.tick(3);
    const ph = await p.probe();
    const row = [ph.sel.blocks, ph.copy_btn, ph.cut_btn, ph.delete_btn, ph.pin_btn];
    if (ph.cut_btn) await p.tap(...ph.cut_btn);
    await p.tick(3);
    const taken = (await p.probe()).blocks;
    const offered = await p.under(async () => (await p.probe()).paste_btn, 'tap');
    if (offered) await p.tap(...offered);
    await p.tick(3);
    const down = (await lie())[0];
    check('on a phone the things to do with what is chosen stand in as many rows as it takes, none beyond the edge of the window; cut is among them, and paste under the three dots puts the note down again',
      row[0] === 1 && [row[1], row[2], row[3], row[4]].every((b) => b && b[0] > 0 && b[0] < 400) && taken === 0 && !!offered && down.length === 1 && down[0][0] === 1 && down[0][1] === '# Carried' && down[0][4] === 0.4 && p.logs.length === 0,
      JSON.stringify([row, taken, offered, down]) + p.logs.join(' | '));
    await p.close();
  }

  // the overview in space writes the tags of a sheet on the sheet
  {
    const face = (t, b) => ({ t, b });
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 40, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [
      face('Death Song', [[1, 0.05, 0.2, 0.5, 0.0178, '# A song\nfirst line\nsecond line']]),
      face('Love', [[3, 0.1, 0.2, 0.5, 0.0178, '# Another\nlines\nand lines']]),
      { b: [[5, 0.1, 0.2, 0.5, 0.0178, '# No tags here\nwords']] }, {}, {}, {}] }] };
    pages.set('/tagged.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/tagged.html');
    await p.settle();
    const room = async () => { for (let i = 0; i < 150; i++) { await sleep(30); await p.tick(); const s = (await p.probe()).space; if (!s || !s.busy) break; } await p.tick(3); return (await p.probe()).space; };
    await p.key('m');
    await p.tick(3);
    const at3 = await p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === '3D'); const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    await p.click(...at3);
    // (the camera stands before the first sheet, then before the second, then before the one without tags)
    const first = await room();
    await p.key('Tab');
    const second = await room();
    await p.key('Tab');
    const third = await room();
    const on = (s, f) => s.tagged.find((t) => t[0] === 0 && t[1] === f);
    check('in the overview in space the tags of a sheet are written on the sheet, after its pips, as large as reads from where the camera is - and a sheet without tags has none',
      JSON.stringify(first.focus) === '[0,0]' && !!on(first, 0) && on(first, 0)[2] >= 9 && JSON.stringify(second.focus) === '[0,1]' && !!on(second, 1) && on(second, 1)[2] >= 9
      && JSON.stringify(third.focus) === '[0,2]' && !on(third, 2) && third.tagged.every((t) => t[1] < 2 && t[2] >= 7) && p.logs.length === 0, JSON.stringify([first.focus, first.tagged, second.focus, second.tagged, third.focus, third.tagged]) + p.logs.join(' | '));
    await p.close();
  }

  // the overview that lies flat, under a finger: it slides wherever the finger goes down, and only a tap on a sheet opens one
  {
    p = await launch(origin + '/kubushka.html?lang=en', { width: 412, height: 915, phone: true });
    await p.settle();
    const was = (await p.probe()).face;
    await p.key('m');
    await p.tick(3);
    const sheets = () => p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].filter((b) => /^sheet \\d/.test(b.textContent.trim())).map((b) => { const r = b.getBoundingClientRect(); return [r.left, r.top, r.width, r.height, b.textContent.trim()]; }); })()`);
    const at = async () => { const s = await p.probe(); return [s.map, s.map_scroll, JSON.stringify(s.face) === JSON.stringify(was)]; };
    const rest = async () => { let a = -1; for (let i = 0; i < 80; i++) { await p.tick(); await sleep(30); const b = (await p.probe()).map_scroll; if (b === a) break; a = b; } return at(); };
    const first = await sheets(), on = first.find((r) => r[1] > 60 && r[1] + r[3] < 700);
    const x = on[0] + on[2] / 2, y = on[1] + on[3] / 2;
    const up = (from, by) => Array.from({ length: 13 }, (_, i) => [from[0], from[1] + by * i / 12]);
    // (from a sheet upwards; from the margin beside the sheets; and beyond the top, where it stays)
    await p.swipe(up([x, Math.max(y, 420)], -300));
    const one = await rest();
    await p.swipe(up([4, 600], -200));
    const two = await rest();
    await p.pinch([[150, 400], [150, 250]], [[260, 420], [260, 270]]);
    const both = await rest();
    for (let i = 0; i < 12 && (await at())[1] > 0; i++) { await p.swipe(up([x, 300], 420)); await rest(); }
    const top = await rest();
    // (a tap beside the sheets, and between them)
    await p.tap(4, 500);
    await p.tap(206, on[1] - 8);
    const beside = await rest();
    await p.tap(x, y);
    await p.settle();
    const opened = await p.probe();
    check('on a phone one finger slides the overview that lies flat, wherever it goes down, and it opens nothing on the way; a tap beside the sheets does nothing, and one on a sheet opens that sheet',
      one[0] && one[1] >= 280 && one[2] && two[0] && two[1] > one[1] + 180 && both[0] && both[2] && top[0] && top[1] === 0 && beside[0] && beside[1] === 0 && opened.map === false && p.logs.length === 0,
      JSON.stringify([one, two, both, top, beside, opened.map, on, first.length]) + p.logs.join(' | '));
    await p.close();
  }

  // a die is given a name in the room of the overview, a sheet a title by its pips: with the pointer, and by touch
  for (const phone of [false, true]) {
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 40, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [
      { f: [{ t: 'night', b: [[1, 0.1, 0.3, 0.4, 0.0178, '# Outer one\nfirst line']] }, { b: [[2, 0.1, 0.3, 0.4, 0.0178, '# Outer two\nlines']] }, {}, {}, {}, {}] },
      { p: [0, 1], f: [{ b: [[3, 0.1, 0.3, 0.4, 0.0178, '# Inner one\nwords']] }, {}, {}, {}, {}, {}] }] };
    pages.set('/naming.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/naming.html?lang=en', phone ? { width: 412, height: 915, phone: true } : { width: 1280, height: 800 });
    const hit = async (x, y) => { await (phone ? p.tap(x, y) : p.click(x, y)); await p.tick(3); };
    const room = async () => { for (let i = 0; i < 150; i++) { await sleep(30); await p.tick(); const s = (await p.probe()).space; if (!s || !s.busy) break; } await p.tick(3); return p.probe(); };
    const button = (start) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim().startsWith(${JSON.stringify(start)})); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2, r.width, r.height, b.textContent.trim()]; })()`);
    const kept = async () => { const s = JSON.parse(notesIn(await p.eval('kubushka.serialize().html'))); return [s.dice.slice(0, 2).map((d) => d.n || ''), s.dice[0].f[0].n || '', s.dice[0].f[0].t || '']; };
    await p.settle();
    await p.tick(3);
    // the title: typed, and kept by a press beside the field; the field of the tags is a press away
    const at = (await p.probe()).mark;
    await hit(at[0] + (phone ? -7 : 2), at[1] + (phone ? -7 : 2));
    await p.type('Songs');
    // a press into the field that is being typed in keeps it open, and puts the caret where it falls: at the end, at the beginning
    const fw = Math.min((phone ? 412 : 1280) - 24, 430), fx = ((phone ? 412 : 1280) - fw) / 2;
    await hit(fx + fw - 14, 34);
    await p.type('X');
    const atEnd = await p.probe();
    await p.key('Backspace');
    await hit(fx + 6, 34);
    await p.type('Y');
    const atStart = await p.probe();
    await p.key('Backspace');
    await p.tick(2);
    await hit(...(await button('tags of this sheet')).slice(0, 2));
    const tags = await p.probe();
    await p.key('Escape');
    await p.tick(2);
    // the room, and the circle over the outer die
    await p.key('m');
    await p.tick(3);
    await hit(...(await button('3D')).slice(0, 2));
    await room();
    await p.key('Home');
    await room();
    const circle = await button('name of this die');
    await hit(...circle.slice(0, 2));
    const rename = async () => { await p.tick(2); const m = (await p.probe()).menu.find((r) => r[0] === 'rename'); if (m) await hit(m[1], m[2]); };
    await rename();
    const asked = await p.probe();
    await p.type('First name');
    await hit(phone ? 30 : 60, phone ? 640 : 640);
    const named = await room();
    const first = await kept();
    const again = await button('name of this die: First name');
    await hit(...again.slice(0, 2));
    await rename();
    const holds = (await p.probe()).prompt;
    await p.type('Not this');
    await p.key('Escape');
    await room();
    const second = await kept();
    const over = await button('First name');
    // the search knows the die and the sheet by their names; undo takes the name away again
    await p.key('f', CTRL);
    await p.type('first na');
    await p.tick(2);
    const byDie = (await p.probe()).finds;
    await p.key('Escape');
    await p.key('f', CTRL);
    await p.type('songs');
    await p.tick(2);
    const bySheet = (await p.probe()).finds;
    await p.key('Escape');
    await p.key('z', CTRL);
    await p.tick(2);
    const undone = await kept();
    check(`${phone ? 'by touch, too: ' : ''}the menu of the circle over a die in the room asks for its name, the pips of a sheet for its title - a press into the field being typed in keeps it open, with the caret where it falls -: both are kept, found, and taken back by undo`,
      atEnd.asks === 'title' && atEnd.prompt === 'SongsX' && atStart.asks === 'title' && atStart.prompt === 'YSongs'
      && tags.asks === 'tags' && tags.title === 'Songs' && asked.asks === 'die' && asked.prompt === '' && !!asked.space && Math.min(circle[2], circle[3]) >= (phone ? 32 : 18)
      && !named.prompt && !named.asks && !!named.space && JSON.stringify(first) === '[["First name",""],"Songs","night"]' && holds === 'First name' && JSON.stringify(second) === JSON.stringify(first) && !!over
      && byDie.some((f) => f === '⬡ First name') && bySheet.some((f) => f === '▢ Songs · #night') && JSON.stringify(undone) === '[["",""],"Songs","night"]' && p.logs.length === 0,
      JSON.stringify([atEnd.asks, atEnd.prompt, atStart.asks, atStart.prompt, tags.asks, tags.title, asked.asks, asked.prompt, !!asked.space, circle, named.asks, first, holds, second, over, byDie, bySheet, undone]) + p.logs.join(' | '));
    await p.close();
  }

  // the room of the overview turns about the die that was chosen
  {
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 40, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [
      { f: [{ b: [[1, 0.05, 0.2, 0.4, 0.0178, '# Outer one\nfirst line']] }, { b: [[2, 0.1, 0.2, 0.4, 0.0178, '# Outer two\nlines']] }, {}, {}, {}, {}] },
      { p: [0, 1], f: [{ b: [[3, 0.05, 0.2, 0.4, 0.0178, '# Inner one\nwords']] }, { b: [[4, 0.1, 0.2, 0.4, 0.0178, '# Inner two\nwords']] }, {}, {}, {}, {}] }] };
    pages.set('/about.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/about.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    const room = async () => { for (let i = 0; i < 150; i++) { await sleep(30); await p.tick(); const s = (await p.probe()).space; if (!s || !s.busy) break; } await p.tick(3); return (await p.probe()).space; };
    const named = (label) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === ${JSON.stringify(label)}); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    const turn = async (from, by) => { const pts = []; for (let i = 0; i <= 8; i++) pts.push([from[0] + by[0] * i / 8, from[1] + by[1] * i / 8]); await p.drag(pts); return room(); };
    const of = (s, d, f) => s.seen.find((l) => l[0] === d && l[1] === f);
    await p.key('m');
    await p.tick(3);
    await p.click(...(await named('3D')));
    const open = await room();
    // (begun beside every die, with none chosen: about what the camera looks at, as ever)
    const beside = await turn([60, 200], [80, 0]);
    // (begun on a die: about that die)
    const held = await turn([of(beside, 0, 0)[2], of(beside, 0, 0)[3]], [-120, 30]);
    // a sheet of the small die in hand: the small die is chosen
    let hand = held;
    for (let i = 0; i < 6 && !(hand.focus && hand.focus[0] === 1); i++) { await p.key('Tab'); hand = await room(); }
    const far = await turn([80, 150], [300, 60]);
    const again = await turn([900, 600], [-200, -100]);
    check('in the overview in space the room turns about a die, and that die stays where it is in the window: the die of the sheet in hand, wherever the drag begins - or, with none chosen, the die the drag begins on; begun beside them all it turns about what the camera looks at',
      open.chosen === null && beside.about === null && JSON.stringify(beside.t) === JSON.stringify(open.t) && held.about && held.about[0] === 0 && held.chosen === null
      && hand.focus[0] === 1 && hand.chosen === 1 && far.about && far.about[0] === 1 && Math.abs(far.yaw - hand.yaw) > 0.5 && JSON.stringify(far.t) !== JSON.stringify(hand.t)
      && Math.abs(far.about[1] - 640) < 1.5 && again.about[0] === 1 && Math.abs(again.about[1] - far.about[1]) < 0.6 && Math.abs(again.about[2] - far.about[2]) < 0.6 && p.logs.length === 0,
      JSON.stringify([open.chosen, beside.about, held.about, hand.focus, hand.chosen, hand.t, far.about, far.t, again.about]) + p.logs.join(' | '));
    // the whole room: none is chosen; the button, and C, bring the die that is shown
    await p.key('Home');
    const home = await room();
    await p.click(...(await named('the die')));
    const whole = await room();
    await p.key('Home');
    await room();
    // (the pointer rests on the large die)
    const at = of(await room(), 0, 0);
    await turn([at[2], at[3]], [8, 0]);
    await p.key('c');
    const keyed = await room();
    const then = await turn([60, 120], [90, 20]);
    check('the whole room has no die chosen; the button with the die brings the die of the sheet in hand into the middle of the window, whole, and C the die the pointer is on - and that one is then what the room turns about',
      home.chosen === null && whole.chosen === 1 && whole.focus === null && whole.r < home.r * 0.6 && keyed.chosen === 0 && keyed.r > whole.r * 1.5 && then.about && then.about[0] === 0 && Math.abs(then.about[1] - 640) < 1.5 && p.logs.length === 0,
      JSON.stringify([home.chosen, home.r, whole.chosen, whole.focus, whole.r, keyed.chosen, keyed.r, then.about]) + p.logs.join(' | '));
    await p.close();
  }

  // what is done less often stands in groups, one list opening from another; a narrow window has the tools as signs, in
  // one row, and says the name of the one a finger rests on
  {
    pages.set('/signs.html', Buffer.from(String(pages.get('/kubushka.html'))));
    p = await launch(origin + '/signs.html?lang=en', { width: 390, height: 844, phone: true });
    await p.settle();
    // (what can be pressed, as whoever cannot see it is told: its name, and where it is)
    const said = () => p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => { const r = b.getBoundingClientRect(); return [b.textContent.trim(), r.x, r.y, r.width, r.height]; }); })()`);
    const names = async () => (await said()).map((b) => b[0]);
    const press = async (name) => { const b = (await said()).filter((b) => b[0] === name).pop(); if (!b) throw new Error('nothing is called ' + name); await p.tap(b[1] + b[3] / 2, b[2] + b[4] / 2); await p.tick(3); };
    const bar = (await said()).filter((b) => b[2] > 780);
    const rest = await p.probe();
    check('in a narrow window the tools are signs in one row, each large enough for a finger, and each has its name',
      rest.compact && bar.map((b) => b[0]).join() === 'write,back,find,home,map,undo,redo,save,⋯' && bar.every((b) => b[2] === bar[0][2] && b[3] >= 36 && b[4] >= 40 && b[1] >= 0 && b[1] + b[3] <= 390) && bar.slice(1).every((b, i) => b[1] >= bar[i][1] + bar[i][3]) && p.logs.length === 0,
      JSON.stringify(bar) + p.logs.join(' | '));

    // a finger rests on a sign: it is told what it is, and nothing is done when it is lifted; a tap does it
    const touch = (type, pts) => p.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y], id) => ({ x, y, id, radiusX: 6, radiusY: 6, force: 0.5 })) });
    await touch('touchStart', [rest.map_btn]);
    await sleep(60);
    await p.tick(2);
    const soon = (await p.probe()).named;
    await sleep(700);
    await p.tick(2);
    const named = (await p.probe()).named;
    await touch('touchEnd', []);
    await sleep(80);
    await p.tick(3);
    const lifted = await p.probe();
    await p.tap(...rest.map_btn);
    await p.tick(3);
    const tapped = await p.probe();
    await p.tap(...rest.map_btn);
    await p.settle();
    check('a finger that rests on a sign is told its name, and does nothing when it is lifted; a tap does what the sign stands for',
      soon === '' && named === 'map' && lifted.named === '' && !lifted.map && tapped.map && !(await p.probe()).map && p.logs.length === 0, JSON.stringify([soon, named, lifted.named, lifted.map, tapped.map]) + p.logs.join(' | '));
    // (a page that is busy all the while a finger is there never comes to show the name: then the finger has pressed the sign)
    await p.eval(`(() => { const c = document.getElementById('paper'), [x, y] = ${JSON.stringify(rest.map_btn)};
      const say = (type) => c.dispatchEvent(new PointerEvent(type, { pointerId: 7, pointerType: 'touch', clientX: x, clientY: y, isPrimary: true, buttons: type === 'pointerup' ? 0 : 1, pressure: 0.5, bubbles: true, cancelable: true }));
      say('pointerdown'); for (const t = performance.now(); performance.now() - t < 700;); say('pointerup'); })()`);
    await p.tick(3);
    const busy = (await p.probe()).map;
    await p.tap(...rest.map_btn);
    await p.settle();
    check('… a finger that was never told the name, for the page was busy, has pressed the sign', busy && !(await p.probe()).map && p.logs.length === 0, JSON.stringify(busy) + p.logs.join(' | '));

    // behind the first sign are the tools to write with
    await p.tap(...rest.tools_btn);
    await p.tick(3);
    const tools = (await names()).slice(-3);
    await press('lasso');
    const lasso = (await said()).filter((b) => b[2] > 780)[0][0];
    await p.tap(...rest.tools_btn);
    await p.tick(3);
    await press('write');
    check('behind the first sign are the tools to write with, and it shows the one that is on', tools.join() === 'write,draw,lasso' && lasso === 'lasso' && (await said()).filter((b) => b[2] > 780)[0][0] === 'write' && p.logs.length === 0, JSON.stringify([tools, lasso]) + p.logs.join(' | '));

    // under the three dots: the groups, each a list of its own with a head that leads back; a press beside puts the list away and writes nothing
    const notes = rest.blocks;
    await p.tap(...rest.more_btn);
    await p.tick(3);
    const top = (await names()).slice(bar.length).filter((n) => ['present', 'review', 'go to', 'add', 'view', 'file', 'plugins', 'English', 'help', 'lock', 'history'].includes(n));
    const opened = {};
    for (const g of ['go to', 'add', 'view', 'file']) {
      await press(g);
      const all = await said(), head = all.findIndex((b) => b[0] === '‹ ' + g);
      opened[g] = head < 0 ? null : all.slice(head + 1).map((b) => b[0]);
      if (!all.slice(head).every((b) => b[1] >= 0 && b[1] + b[3] <= 390 && b[2] >= 0 && b[2] + b[4] <= 844)) opened[g] = 'beyond the window';
      await press('‹ ' + g);
    }
    await press('English');
    const langs = await names();
    await press('‹ ' + 'language');
    const again = (await p.probe()).groups.length;
    await p.tap(200, 60);
    await p.tick(3);
    const shut = await p.probe();
    check('under the three dots are groups, each opens a list of its own and its head leads back; a tap beside puts the list away, and does no more',
      top.join() === 'present,review,go to,add,view,file,plugins,English,help' && opened['go to'].join() === 'today,into the die under this sheet,out of this die,the die beneath,roll the die' && opened.add.join() === 'attach,record,take in Markdown' && opened.view.includes('hide how it works') && opened.view.includes('hide the threads')
      && ['history', 'merge a copy', 'lock', 'export as Markdown', 'copy for readers', 'export this die', 'print the talk'].every((n) => opened.file.includes(n)) && langs.includes('Deutsch') && langs.includes('日本語') && again >= 4 && !shut.more && shut.blocks === notes && !shut.edit && p.logs.length === 0,
      JSON.stringify([top, opened, langs.length, again, shut.more, shut.blocks, notes]) + p.logs.join(' | '));
    await p.close();

    // a window with room for words has them; under the three dots all the groups are open at once, and the pointer is told what a sign is
    p = await launch(origin + '/signs.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    const wide = await p.probe();
    await p.click(...wide.more_btn);
    await p.tick(3);
    const all = await p.probe();
    const list = ['today_btn', 'beneath_btn', 'roll_btn', 'record_btn', 'import_btn', 'paper_btn', 'workings_btn', 'history_btn', 'lock_btn', 'export_md_btn', 'reader_btn', 'export_btn'].filter((b) => !all[b]);
    await p.key('Escape');
    await p.tick(2);
    const gone = await p.probe();
    if (gone.threads_btn) await p.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: gone.threads_btn[0], y: gone.threads_btn[1] });
    await p.tick(3);
    const over = (await p.probe()).named;
    check('a window with room for the tools in words has them in words; its three dots show every group at once, Escape puts them away, and a sign the pointer is over says its name',
      !wide.compact && !wide.tools_btn && all.more && all.groups.length === 0 && list.length === 0 && !gone.more && !gone.lock_btn && over === 'hide the threads' && p.logs.length === 0, JSON.stringify([wide.compact, all.groups, list, gone.more, over]) + p.logs.join(' | '));
    await p.close();
  }

  // the question mark opens a card that says how a notebook works; what stands on it can be pressed; and a button the
  // hand rests on says what it does
  {
    pages.set('/card.html', Buffer.from(String(pages.get('/kubushka.html'))));
    p = await launch(origin + '/card.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    const said = () => p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => { const r = b.getBoundingClientRect(); return [b.textContent.trim(), r.x, r.y, r.width, r.height, b.getAttribute('aria-description') || '']; }); })()`);
    const at = async (name) => { const b = (await said()).filter((b) => b[0] === name).pop(); if (!b) throw new Error('nothing is called ' + name); return [b[1] + b[3] / 2, b[2] + b[4] / 2]; };
    const words = () => p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror article:not([data-id]) p')].map((q) => q.textContent); })()`);
    const over = async (x, y) => { await p.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y }); await p.tick(3); };
    const begun = await p.probe();
    await p.click(...begun.help_btn);
    await p.tick(3);
    const open = await p.probe();
    const card = await words();
    const list = await said();
    const parts = ['The idea', 'Getting about', 'Writing'].map((n) => card.indexOf(n));
    check('the question mark opens a card that says how a notebook works, in three parts, and whoever cannot see it is told all of it',
      open.helping === 0 && !open.edit && open.history === begun.history && parts.every((i, k) => i >= 0 && (!k || i > parts[k - 1])) && card.length === 26 && card.some((l) => /^A die: .*six sheets/.test(l)) && !!open.notes_btn
      && list.every((b) => b[1] >= 0 && b[2] >= 0 && b[1] + b[3] <= 1280 && b[2] + b[4] <= 800) && p.logs.length === 0, JSON.stringify([open.helping, parts, card, open.notes_btn]) + p.logs.join(' | '));
    // (a press on the card itself does nothing; one beside it, or Escape, puts it away - and writes nothing; what is pressed on it is done)
    await p.click(...(await at('The idea').catch(() => [300, 300])));
    await p.tick(2);
    const stays = await p.probe();
    await p.click(640, 6);
    await p.tick(2);
    const beside = await p.probe();
    await p.click(...beside.help_btn);
    await p.tick(2);
    await p.key('Escape');
    await p.tick(2);
    const escaped = await p.probe();
    await p.click(...escaped.help_btn);
    await p.tick(2);
    const again = await p.probe();
    // (a line of the card, not the button of the same name among the tools)
    const line = async (what) => { const b = (await said()).find((b) => b[0].startsWith(what + ' — ')); return [b[1] + b[3] / 2, b[2] + b[4] / 2]; };
    await p.click(...(await line('map')));
    await p.settle();
    const mapped = await p.probe();
    // (over the overview in space too: Escape puts the card away, and the room stays)
    await p.click(...(await at('3D')));
    await sleep(1500);
    await p.tick(3);
    await p.click(...(await p.probe()).help_btn);
    await p.tick(3);
    const inRoom = await p.probe();
    await p.key('Escape');
    await p.tick(3);
    const roomStays = await p.probe();
    await p.click(...roomStays.help_btn);
    await p.tick(3);
    await p.click(...(await line('home')));
    await p.tick(3);
    const roomHome = await p.probe();
    await p.key('Escape');
    await p.tick(3);
    await p.key('m');
    await p.settle();
    if ((await p.probe()).map) { await p.key('m'); await p.settle(); }
    check('a press on the card does nothing, one beside it and Escape put it away and write nothing, and what is pressed on it is done',
      stays.helping === 0 && beside.helping === undefined && !beside.edit && beside.blocks === begun.blocks && escaped.helping === undefined && again.helping === 0 && mapped.map && mapped.helping === undefined && !!inRoom.space && inRoom.helping === 0 && !!roomStays.space && roomStays.helping === undefined && roomHome.helping === undefined && p.logs.length === 0,
      JSON.stringify([stays.helping, beside.helping, !!beside.edit, escaped.helping, again.helping, mapped.map, mapped.helping, !!inRoom.space, inRoom.helping, !!roomStays.space, roomStays.helping, roomHome.helping]) + p.logs.join(' | '));

    // into the die under the sheet, and out again: by a key, and by a row under the three dots
    const top = await p.probe();
    await p.key('i');
    await p.settle();
    const inside = await p.probe();
    await p.key('o');
    await p.settle();
    const out = await p.probe();
    await p.click(...out.more_btn);
    await p.tick(3);
    await p.click(...(await p.probe()).into_btn);
    await p.settle();
    const byRow = await p.probe();
    await p.click(...byRow.more_btn);
    await p.tick(3);
    await p.click(...(await p.probe()).out_btn);
    await p.settle();
    const outRow = await p.probe();
    check('I goes into the die under the sheet and O out of it again, onto the sheet it lies under; so do the rows under the three dots',
      inside.base !== top.base && near(inside.k, 800, 2) && out.base === top.base && out.front.join() === top.front.join() && near(out.k, top.k, 2) && byRow.base === inside.base && outRow.base === top.base && outRow.front.join() === top.front.join() && !outRow.more && p.logs.length === 0,
      JSON.stringify([[top.base, top.front], [inside.base, inside.front, inside.k], [out.base, out.front, out.k], byRow.base, [outRow.base, outRow.front]]) + p.logs.join(' | '));

    // the way to the first notes, from wherever one is
    await p.key('ArrowRight', CTRL);
    await p.settle();
    await p.click(...(await p.probe()).help_btn);
    await p.tick(3);
    await p.click(...(await p.probe()).notes_btn);
    await p.settle();
    const led = await p.probe();
    check('from the card a button leads to the first notes', led.helping === undefined && led.front.join() === top.front.join() && (await p.loc('Kubushka'))[6] > 0.99 && p.logs.length === 0, JSON.stringify([led.helping, led.front]) + p.logs.join(' | '));

    // the pointer rests on a button: what it does is said - after a moment, and no more once it has been pressed
    const lasso = await at('lasso');
    await over(...lasso);
    const soon = (await p.probe()).telling;
    await sleep(800);
    await p.tick(3);
    const told = (await p.probe()).telling;
    await p.click(...lasso);
    await sleep(800);
    await p.tick(3);
    const pressed = (await p.probe()).telling;
    await over(640, 6);
    const left = (await p.probe()).telling;
    await p.key('w');
    const described = (await said()).find((b) => b[0] === 'lasso')[5];
    check('a button the pointer rests on says what it does, after a moment - and no more once it is pressed or left; whoever cannot see it is told the same',
      soon === '' && /^draw around notes/.test(told) && pressed === '' && left === '' && described === told && p.logs.length === 0, JSON.stringify([soon, told, pressed, left, described]) + p.logs.join(' | '));
    await p.close();

    // with fingers: one part at a time, each behind its name; a finger held on a row says what the row does, and does nothing when it is lifted
    p = await launch(origin + '/card.html?lang=en', { width: 360, height: 640, phone: true });
    await p.settle();
    await p.tap(...(await p.probe()).more_btn);
    await p.tick(3);
    await p.tap(...(await p.probe()).help_btn);
    await p.tick(3);
    const small = [], fits = [];
    for (let i = 0; i < 3; i++) {
      await p.tap(...(await p.probe()).help_pages[i]);
      await p.tick(3);
      small.push((await p.probe()).helping);
      fits.push((await said()).every((b) => b[1] >= 0 && b[2] >= 0 && b[1] + b[3] <= 360 && b[2] + b[4] <= 640));
    }
    const fingers = await words();
    await p.tap(180, 3);
    await p.tick(3);
    const shut = await p.probe();
    const touch = (type, pts) => p.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y], id) => ({ x, y, id, radiusX: 6, radiusY: 6, force: 0.5 })) });
    await p.tap(...shut.more_btn);
    await p.tick(3);
    await p.tap(...(await at('go to')));
    await p.tick(3);
    const row = (await p.probe()).into_btn;
    await touch('touchStart', [row]);
    await sleep(700);
    await p.tick(3);
    const held = await p.probe();
    await touch('touchEnd', []);
    await sleep(80);
    await p.settle();
    const lifted = await p.probe();
    await p.tap(...lifted.into_btn);
    await p.settle();
    const went = await p.probe();
    check('on a phone the card shows one part at a time, speaks of fingers and not of keys, and fits the window; a finger held on a row is told what it does and does nothing when it is lifted, a tap does it',
      small.join() === '0,1,2' && fits.every(Boolean) && !fingers.some((l) => /Ctrl|wheel|click/i.test(l)) && shut.helping === undefined && !shut.edit && held.named === 'into the die under this sheet' && /six sheets/.test(held.telling)
      && lifted.base === shut.base && lifted.telling === '' && lifted.more && went.base !== shut.base && p.logs.length === 0, JSON.stringify([small, fits, fingers.filter((l) => /Ctrl|wheel|click/i.test(l)), shut.helping, held.named, held.telling, lifted.base, lifted.more, went.base]) + p.logs.join(' | '));
    await p.close();

    // a notebook that has none of the first notes has the card all the same, and no way to notes that are not there; in a copy for readers it does not speak of writing
    const mine = { v: 1, stamp: '', rev: 5, lang: 'en', next: 2, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: [[1, 0.1, 0.1, 0.4, 0.02, '# Something of mine']] }, {}, {}, {}, {}, {}] }] };
    pages.set('/card-bare.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(mine) + b)));
    p = await launch(origin + '/card-bare.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    await p.click(...(await p.probe()).help_btn);
    await p.tick(3);
    const bare = await p.probe();
    const bareWords = await words();
    await p.close();
    // (and in a copy for readers)
    pages.set('/card-read.html', Buffer.from(String(pages.get('/card-bare.html')).replace('"v":1,', '"v":1,"ro":1,')));
    p = await launch(origin + '/card-read.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    await p.click(...(await p.probe()).help_btn);
    await p.tick(3);
    const reader = await p.probe();
    const readerWords = await words();
    check('in a copy for readers the card says how to get about, and nothing of writing', reader.read_only && reader.helping === 0 && readerWords.includes('Getting about') && !readerWords.includes('Writing') && !readerWords.some((l) => /save|undo|write \[\[/.test(l)) && p.logs.length === 0, JSON.stringify(readerWords) + p.logs.join(' | '));
    await p.close();
    check('a notebook without the first notes has the card too, and no button to notes that are not there', bare.helping === 0 && !bare.notes_btn && bareWords.length === 26 && !(bare.toast || '') && p.logs.length === 0, JSON.stringify([bare.helping, bare.notes_btn, bareWords.length, bare.toast]) + p.logs.join(' | '));
  }

  // a tap on a row under the three dots does what the row says, whatever lies under the row on the paper
  {
    p = await launch(origin + '/kubushka.html?lang=de', { width: 412, height: 915, phone: true });
    await p.settle();
    await p.under(async () => (await p.probe()).lock_btn, 'tap');
    const rows = await p.probe();
    await p.tap(...rows.lock_btn);
    for (let i = 0; i < 40 && !(await p.eval('!!document.getElementById("lock")')); i++) await sleep(50);
    const asked = await p.eval('!!document.getElementById("lock")');
    check('on a phone held upright a tap on a row under the three dots does what the row says, though the row lies over a note - the buttons that come with the finger on the note do not get in its way',
      !!rows.lock_btn && asked && p.logs.length === 0, JSON.stringify([rows.lock_btn, asked]) + p.logs.join(' | '));
    await p.close();
  }

  // dice lie beneath dice: a column of dice that are equally large
  {
    const settle = async () => { for (let i = 0; i < 80; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(3); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 40, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [
      { f: [{ b: [[1, 0.1, 0.15, 0.4, 0.03, '# The top die\nfirst line']] }, { b: [[2, 0.1, 0.2, 0.4, 0.03, '# Top, sheet two\nlines']] }, {}, {}, {}, {}] }] };
    pages.set('/column.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/column.html?lang=en', { width: 1280, height: 800 });
    await settle();
    const now = async () => { const pr = await p.probe(); return { front: pr.front, column: pr.column, k: pr.k, blocks: pr.blocks }; };
    const named = (label) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === ${JSON.stringify(label)}); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    const seek = async (words) => { await p.key('f'); await settle(); await p.type(words); await p.key('Enter'); await settle(); return now(); };
    const top = await now();
    await p.key('PageDown');
    await settle();
    const second = await now();
    await p.click(300, 250);
    await p.tick(2);
    await p.type('# Beneath\nwritten on the second die');
    await p.key('Escape');
    await settle();
    const wrote = await now();
    await p.key('PageDown');
    await settle();
    const third = await now();
    // (beneath a die that has nothing on it there is nothing yet)
    await p.key('PageDown');
    await settle();
    const foot = await now();
    await p.key('PageUp');
    await settle();
    const up = await now();
    check('PageDown goes to the die beneath the one in view - there is one as soon as it is gone to -, as large as it and with six sheets of its own; what is written there is on that die; beneath an empty die there is none yet; PageUp goes up again',
      JSON.stringify(top.column) === '[0,1]' && JSON.stringify(second.column) === '[1,2]' && second.front[0] !== top.front[0] && Math.abs(second.k / top.k - 1) < 0.01
      && wrote.blocks === top.blocks + 1 && JSON.stringify(wrote.front) === JSON.stringify(second.front) && JSON.stringify(third.column) === '[2,3]'
      && JSON.stringify(foot.column) === '[2,3]' && JSON.stringify(foot.front) === JSON.stringify(third.front) && JSON.stringify(up.column) === '[1,3]' && JSON.stringify(up.front) === JSON.stringify(second.front) && p.logs.length === 0,
      JSON.stringify([top, second, wrote, third, foot, up]) + p.logs.join(' | '));
    // the squares at the edge of the window: one for each die of the column, and a click goes there
    const first = await named('the die 1');
    const all = await p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => b.textContent.trim()).filter((t) => /^the die \\d+$/.test(t)).length; })()`);
    if (first) await p.click(...first);
    await settle();
    const clicked = await now();
    // out to the sheet the column lies under, and in again: into the topmost die
    for (let i = 0; i < 3; i++) { await p.wheel(640, 400, 120, CTRL); await p.tick(2); }
    await settle();
    const out = await now();
    // saved and opened again: the column is there, without the empty die at its foot
    const home = await seek('The top die');
    const html = await p.eval('kubushka.serialize().html');
    await p.close();
    pages.set('/column2.html', Buffer.from(html));
    p = await launch(origin + '/column2.html?lang=en', { width: 1280, height: 800 });
    await settle();
    const opened = await now();
    // (what was written on the second die is found on the second die)
    const found = await seek('Beneath');
    await p.key('PageUp');
    await settle();
    const above = await now();
    check('a column shows at the edge of the window, a square to each die, and a click on one goes to that die; zoomed out of, it lies on the sheet its topmost die lies under; and a notebook that is saved keeps its columns - without the empty die at the foot',
      all === 3 && !!first && JSON.stringify(clicked.column) === '[0,3]' && JSON.stringify(clicked.front) === JSON.stringify(top.front) && JSON.stringify(out.column) === '[0,1]' && out.front[0] !== top.front[0]
      && JSON.stringify(home.front) === JSON.stringify(top.front) && JSON.stringify(opened.column) === '[0,2]' && JSON.stringify(opened.front) === JSON.stringify(top.front)
      && JSON.stringify(found.column) === '[1,2]' && found.front[0] !== top.front[0] && JSON.stringify(above.column) === '[0,2]' && JSON.stringify(above.front) === JSON.stringify(top.front) && p.logs.length === 0,
      JSON.stringify([all, first, clicked, out, home, opened, found, above]) + p.logs.join(' | '));
    // the overview names the dice of the column one after the other, and the room hangs them beneath each other
    const room = async () => { for (let i = 0; i < 150; i++) { await sleep(30); await p.tick(); const s = (await p.probe()).space; if (!s || !s.busy) break; } await p.tick(3); return (await p.probe()).space; };
    await p.key('m');
    await p.tick(3);
    await p.click(...(await named('3D')));
    const sp = await room();
    const ys = (d) => sp.seen.filter((l) => l[0] === d).map((l) => l[3]);
    const dice = [...new Set(sp.seen.map((l) => l[0]))];
    const mid = (d) => ys(d).reduce((a, y) => a + y, 0) / ys(d).length;
    check('in the overview in space the dice of a column hang one beneath the other, equally large',
      sp.dice === 2 && dice.length === 2 && mid(dice[1]) > mid(dice[0]) + 60 && p.logs.length === 0, JSON.stringify([sp.dice, dice, dice.map(mid)]) + p.logs.join(' | '));
    await p.close();
    // by touch alone: the rows under the three dots, and the squares
    p = await launch(origin + '/column2.html?lang=en', { width: 412, height: 915, phone: true });
    await settle();
    await p.under(async () => (await p.probe()).beneath_btn, 'tap');
    const rows = await p.probe();
    if (rows.beneath_btn) await p.tap(...rows.beneath_btn);
    await settle();
    const down = await now();
    await p.under(async () => (await p.probe()).above_btn, 'tap');
    const rows2 = await p.probe();
    if (rows2.above_btn) await p.tap(...rows2.above_btn);
    await settle();
    const back = await now();
    check('on a phone the die beneath and the die above are under the three dots: a tap goes down the column and up again',
      !!rows.beneath_btn && !rows.above_btn && JSON.stringify(down.column) === '[1,2]' && !!rows2.above_btn && JSON.stringify(back.column) === '[0,2]' && p.logs.length === 0,
      JSON.stringify([rows.beneath_btn, rows.above_btn, down, rows2.above_btn, back]) + p.logs.join(' | '));
    await p.close();
  }

  // the overview as a tree, the menu of a die, and dice and sheets carried elsewhere - with a mouse, and by touch
  for (const phone of [false, true]) {
    const settle = async () => { for (let i = 0; i < 80; i++) { await sleep(40); await p.tick(); const s = await p.probe(); if (!s.flying && !(s.space && s.space.busy)) break; } await p.tick(3); return p.probe(); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [
      { f: [{ b: [[1, 0.1, 0.15, 0.4, 0.03, '# House\n[[Roof]]']] }, { n: 'Garden', b: [[2, 0.1, 0.15, 0.4, 0.03, 'beds']] }, {}, {}, {}, {}] },
      { p: [0, 0], f: [{ b: [[3, 0.1, 0.15, 0.4, 0.03, '# Cellar\nline']] }, {}, {}, {}, {}, {}] },
      { p: [0, 1], f: [{ b: [[4, 0.1, 0.15, 0.4, 0.03, '# Roof\nline']] }, { b: [[5, 0.1, 0.15, 0.4, 0.03, '# Tiles\nline']] }, {}, {}, {}, {}] }] };
    pages.set('/tree.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/tree.html?lang=en', phone ? { width: 412, height: 915, phone: true } : { width: 1280, height: 800 });
    await settle();
    const hit = async (x, y) => { if (phone) await p.tap(x, y); else await p.click(x, y); await p.tick(3); };
    const button = (said) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === ${JSON.stringify(said)}); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2, r.width, r.height]; })()`);
    const press = async (said) => { const b = await button(said); if (!b) throw new Error('no button ' + said); await hit(b[0], b[1]); return b; };
    // (what is a picture is on a page of its own: a new die, or another place for this one)
    const pick = async (said, page) => { if (page) await pick(page); const r = (await p.probe()).menu.find((m) => m[0].startsWith(said)); if (!r) throw new Error(`no ${said} in ${JSON.stringify((await p.probe()).menu)}`); await hit(r[1], r[2]); return settle(); };
    const carry = async (from, to) => {
      const way = Array.from({ length: 9 }, (_, i) => [from[0] + (to[0] - from[0]) * i / 8, from[1] + (to[1] - from[1]) * i / 8]);
      if (!phone) await p.drag(way);
      else await p.swipe(way);
      return settle();
    };
    // (the notebook as it would be saved: every die by what is on it - and the die or the sheet it lies in or beneath)
    const lies = async () => { const d = JSON.parse(notesIn(await p.eval('kubushka.serialize().html'))).dice; const name = (x) => x.n || ((x.f || []).flatMap((f) => (f && f.b) || [])[0] || [])[5]?.split('\n')[0].replace('# ', '') || '-'; return d.map((x) => `${name(x)}${x.a !== undefined ? ' <' + name(d[x.a]) : x.p && name(d[x.p[0]]) !== '-' ? ` ${name(d[x.p[0]])}/${x.p[1] + 1}` : ''}`).filter((l) => !l.startsWith('-')).sort(); };
    const rows = async () => (await p.probe()).tree;
    const row = async (d, f = -1) => (await rows()).find((r) => r[0] === d && r[1] === f);
    const shot = async (name) => { if (process.env.SHOTS) writeFileSync(join(process.env.SHOTS, `${name}${phone ? '-phone' : ''}.png`), Buffer.from((await p.send('Page.captureScreenshot', { format: 'png' })).data, 'base64')); };

    // the frame beside the pips: the sheets of this die, by what they are called, and the two overviews
    await hit(...(await p.probe()).level_btn);
    const six = [];
    for (const said of ['1  ·  House', '2  ·  Garden', 'sheet 3', 'sheet 4', 'sheet 5', 'sheet 6', '2D', '3D']) six.push(!!(await button(said)));
    await shot('sheets');
    await press('2  ·  Garden');
    const garden = (await settle()).front;
    await hit(...(await p.probe()).level_btn);
    await press('2D');
    const flat = await settle();
    await shot('flat');
    await press('as a tree');
    await settle();
    await shot('tree');
    const listed = (await rows()).map((r) => r.slice(0, 2).join());
    // folded, and a sheet with its picture
    await press('▾ Cellar');
    const folded = (await rows()).length;
    await press('▸ Cellar');
    await press('▢ sheet 2 · Garden');
    const tall = [await row(0, 1), await row(2)];
    await shot('tree-picture');
    await press('▢ sheet 2 · Garden');
    check(`${phone ? 'by touch: ' : ''}the frame beside the pips lists the six sheets of the die by name, and leads to the overview lying flat and in space; the overview can be a tree - each die, its sheets, and what lies under them -, folded, and with the picture of a sheet`,
      six.every(Boolean) && JSON.stringify(garden) === '[0,1]' && flat.map === true && JSON.stringify(listed) === '["0,-1","0,0","1,-1","1,0","0,1","2,-1","2,0","2,1"]' && folded === 7 && tall[1][2] > tall[0][2] + 90 && p.logs.length === 0,
      JSON.stringify([six, garden, flat.map, listed, folded, tall]) + p.logs.join(' | '));

    // the menu: a name, a new die, another place, away with it - and every step taken back
    const began = await lies();
    await press('⋮ Cellar');
    const menu = (await p.probe()).menu.map((m) => m[0]);
    await shot('menu');
    await pick('new die');
    const places = (await p.probe()).menu.map((m) => m[0]);
    await shot('menu-new');
    // (the arrow at the head leads back)
    await pick('‹ new die');
    await pick('move');
    const moves = (await p.probe()).menu.map((m) => m[0]);
    await shot('menu-move');
    await pick('‹ move');
    await pick('rename');
    await p.type('Wine');
    await p.key('Enter');
    await settle();
    const renamed = await lies();
    await press('⋮ Wine');
    await pick('new die beneath', 'new die');
    const asks = (await p.probe()).asks;
    await p.type('Coal');
    await p.key('Enter');
    await settle();
    const made = await lies();
    await shot('made');
    await press('⋮ Coal');
    await pick('move up', 'move');
    const up = await lies();
    await press('⋮ Coal');
    await pick('move to sheet 2', 'move');
    const over = await lies();
    await press('⋮ Roof');
    await pick('delete');
    const sure = (await p.probe()).menu.find((m) => m[0].startsWith('really delete')), still = await lies();
    await hit(sure[1], sure[2]);
    await settle();
    const gone = await lies();
    for (let i = 0; i < 5; i++) { await p.key('z', CTRL); await settle(); }
    const back = await lies();
    const closed = [];
    await press('⋮ Cellar');
    if (phone) await hit(200, 700); else await p.key('Escape');
    closed.push((await p.probe()).menu.length, (await p.probe()).map);
    check(`${phone ? 'by touch: ' : ''}the menu of a die gives it a name, shows where a new die can come to be - above it, beneath it, on its six sheets or on those of the die it lies in - and where it can go itself, does either, and takes it away - asked once more if there is something on it -, and undo brings everything back`,
      JSON.stringify(began) === '["Cellar House/1","House","Roof House/2"]' && JSON.stringify(menu) === '["rename","new die","move","delete"]' && places.length === 15 && places.filter((m) => m === 'new die on sheet 6').length === 2 && places.includes('new die above') && moves.length === 8 && moves.includes('move to sheet 2') && !moves.includes('move to sheet 1') && moves.includes('move the die to level 2')
      && JSON.stringify(renamed) === '["House","Roof House/2","Wine House/1"]' && asks === 'new die' && JSON.stringify(made) === '["Coal <Wine","House","Roof House/2","Wine House/1"]'
      && JSON.stringify(up) === '["Coal House/1","House","Roof House/2","Wine <Coal"]' && JSON.stringify(over) === '["Coal <Roof","House","Roof House/2","Wine House/1"]' && JSON.stringify(still) === JSON.stringify(over)
      && JSON.stringify(gone) === '["Coal House/2","House","Wine House/1"]' && JSON.stringify(back) === JSON.stringify(began) && closed[0] === 0 && closed[1] === true && p.logs.length === 0,
      JSON.stringify([began, menu, places, moves, renamed, asks, made, up, over, sure, still, gone, back, closed]) + p.logs.join(' | '));

    // carried by the handle of its row: under a sheet, beneath a die; a sheet changes places with another
    const grip = async (said, d, f = -1) => { const g = await button('≡ ' + said), r = await row(d, f); return [g[0], r[2] + r[3] / 2]; };
    let r = await row(2, 1);
    await carry(await grip('Cellar', 1), [phone ? 150 : 400, r[2] + r[3] / 2]);
    const under = await lies();
    r = await row(2);
    await carry(await grip('Cellar', 1), [phone ? 150 : 400, r[2] + r[3] * 0.9]);
    const beneath = await lies();
    // (not into itself)
    r = await row(2, 0);
    await carry(await grip('Roof', 2), [phone ? 150 : 400, r[2] + r[3] / 2]);
    const itself = await lies();
    r = await row(2, 0);
    await carry(await grip('sheet 1 · Cellar', 1, 0), [phone ? 150 : 400, r[2] + r[3] / 2]);
    const swapped = await p.eval('kubushka.locate("Cellar") ? 1 : 0') + (await lies()).join('|');
    for (let i = 0; i < 3; i++) { await p.key('z', CTRL); await settle(); }
    const again = await lies();
    check(`${phone ? 'by touch: ' : ''}in the tree a die is carried under a sheet, or beneath another die, but never into itself; two sheets change places; and undo puts everything back`,
      JSON.stringify(under) === '["Cellar Roof/2","House","Roof House/2"]' && JSON.stringify(beneath) === '["Cellar <Roof","House","Roof House/2"]' && JSON.stringify(itself) === JSON.stringify(beneath)
      && swapped.endsWith('Cellar House/2|House|Roof <Cellar') && JSON.stringify(again) === JSON.stringify(began) && p.logs.length === 0,
      JSON.stringify([under, beneath, itself, swapped, again]) + p.logs.join(' | '));

    // in the room the circle over a die is its menu, and the handle it is carried by
    // (a die as large as the first one, so that both are to be seen: moved out, it lies beneath it)
    await press('⋮ Cellar');
    await pick('move the die to level 0', 'move');
    await press('3D');
    await settle();
    const whole = !!(await button('the die'));
    const wayBack = !!(await button('2D'));
    const circle = async (said) => { const b = await button('name of this die' + said); return b && [b[0], b[1]]; };
    const circles = await p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].filter((b) => b.textContent.trim() === 'name of this die').map((b) => { const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }); })()`);
    circles.sort((a, b) => b[1] - a[1]);
    await hit(...circles[0]);
    const inRoom = (await p.probe()).menu.map((m) => m[0]);
    await shot('room-menu');
    await pick('rename');
    await p.type('Attic');
    await p.key('Enter');
    const named = (await lies()).filter((l) => l.startsWith('Attic'));
    await settle();
    const seen = (await p.probe()).space.seen;
    let dropped = null;
    // (the dice within dice are close by when the camera is: the name of the die is gone to first)
    const handle = await circle(': Attic');
    const target = seen.filter((l) => l[4] && l[6] && Math.hypot(l[2] - handle[0], l[3] - handle[1]) > 40);
    for (const l of target.slice(0, 6)) {
      const before = JSON.stringify(await lies());
      await carry(await circle(': Attic'), [l[2], l[3]]);
      const after = await lies();
      if (JSON.stringify(after) !== before) { dropped = after; break; }
    }
    await shot('room');
    await press('2D');
    const left = await p.probe();
    check(`${phone ? 'by touch: ' : ''}in the overview in space the circle over a die opens the same menu, a die is carried by it onto a sheet, and 2D leads back`,
      wayBack && whole && circles.length >= 2 && inRoom[0] === 'rename' && inRoom.length >= 3 && JSON.stringify(named) === '["Attic <House"]' && !!dropped && dropped.some((l) => /^Attic (House|Roof)\/\d$/.test(l)) && left.map === true && left.space === null && p.logs.length === 0,
      JSON.stringify([wayBack, whole, circles, inRoom, named, handle, target.length, dropped, left.map, !!left.space]) + p.logs.join(' | '));
    await p.close();
  }

  // levels: the die a notebook begins with is level 0, inwards they count up and outwards down
  {
    const settle = async () => { for (let i = 0; i < 80; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(3); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [
      { f: [{ b: [[1, 0.1, 0.15, 0.4, 0.03, '# Where it began\nfirst line']] }, {}, {}, {}, {}, {}] },
      { p: [0, 0], f: [{ b: [[2, 0.1, 0.15, 0.4, 0.03, '# One in\nline']] }, {}, {}, {}, {}, {}] },
      { p: [1, 0], f: [{ b: [[3, 0.1, 0.15, 0.4, 0.03, '# Two in\nline']] }, {}, {}, {}, {}, {}] }] };
    pages.set('/levels.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/levels.html?lang=en', { width: 1280, height: 800 });
    await settle();
    const now = async () => { const pr = await p.probe(); return { level: pr.level, front: pr.front, column: pr.column }; };
    const said = () => p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => b.textContent.trim()).filter((t) => /^level /.test(t)).join('|'); })()`);
    const start = await now();
    const label = await said();
    // in through the middle of the sheet, and out past where it began
    for (let i = 0; i < 8 && (await p.probe()).level < 1; i++) { await p.wheel(640, 400, -120, CTRL); await p.tick(2); }
    await p.key('h');
    await settle();
    const inner = await now();
    for (let i = 0; i < 16 && (await p.probe()).level > -1; i++) { await p.wheel(640, 400, 120, CTRL); await p.tick(2); }
    await p.key('h');
    await settle();
    const outer = await now();
    const minus = await said();
    check('the die a notebook begins with is level 0, and says so on its sheet; in through the middle of a sheet is level 1, and out of the first die level −1',
      start.level === 0 && label === 'level 0' && !!(await p.probe()).level_btn && inner.level === 1 && inner.front[0] === 1 && outer.level === -1 && minus === 'level \u22121' && p.logs.length === 0,
      JSON.stringify([start, label, inner, outer, minus]) + p.logs.join(' | '));
    // the frame is pressed: the levels on the way through this sheet, and one of them gone to
    await p.click(...(await p.probe()).level_btn);
    await p.tick(3);
    const listed = (await p.probe()).levels;
    const far = listed.find((l) => l[0] === 2);
    if (far) await p.click(far[2], far[3]);
    await settle();
    const deep = await now();
    const shut = (await p.probe()).levels.length;
    // (from there the die around the first, which has nothing on it, is no level: nobody is on it)
    await p.click(...(await p.probe()).level_btn);
    await p.tick(3);
    const again = (await p.probe()).levels;
    await p.key('Escape');
    await p.tick(3);
    const escaped = (await p.probe()).levels.length;
    check('a press on the level lists the levels on the way through the sheet - the one the view is on among them, and none for a die with nothing on it at the end of the way -, and a press on one goes there; Escape puts the list away',
      JSON.stringify(listed.map((l) => l[0])) === '[-1,0,1,2]' && deep.level === 2 && deep.front[0] === 2 && shut === 0 && JSON.stringify(again.map((l) => l[0])) === '[0,1,2]' && escaped === 0 && p.logs.length === 0,
      JSON.stringify([listed, deep, shut, again, escaped]) + p.logs.join(' | '));
    // the list leads somewhere and moves nothing: that is done in the overview, with the menu of the die - and the view stays
    // on it. A level out it comes to lie beneath the die it lay in, which stays as it is
    await p.click(...(await p.probe()).level_btn);
    await p.tick(3);
    const offer = await p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => b.textContent.trim()).filter((t) => /move|sheet|·|^[23]D$/.test(t)); })()`);
    await p.key('Escape');
    const pages1 = [];
    const move = async (which) => {
      await p.key('m');
      await settle();
      const dots = await p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === '⋮ Two in'); const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
      await p.click(...dots);
      await p.tick(3);
      const row = (await p.probe()).menu.find((m) => m[0] === 'move');
      await p.click(row[1], row[2]);
      await p.tick(3);
      const to = (await p.probe()).menu.filter((m) => m[0].startsWith('move the die to level'));
      pages1.push(to.map((m) => m[0].slice(22)).join());
      await p.click(to[which][1], to[which][2]);
      await settle();
      await p.key('Escape');
      await settle();
    };
    const [IN, OUT] = [0, 1];
    await move(OUT);
    const out = await now();
    await p.key('PageUp');
    await settle();
    const above = await now();
    // and in again: into the die it lies beneath, where it lay
    await p.key('PageDown');
    await settle();
    await move(IN);
    const back = await now();
    // a die that lies beneath none, moved in: a die comes to be in its place
    await move(IN);
    const wrapped = await now();
    const dice = (await p.probe()).dice;
    // a step back takes the move back; and saved and opened, every die is on its level
    await p.key('z', CTRL);
    await settle();
    const undone = await now();
    await move(OUT);
    const html = await p.eval('kubushka.serialize().html');
    await p.close();
    pages.set('/levels2.html', Buffer.from(html));
    p = await launch(origin + '/levels2.html?lang=en', { width: 1280, height: 800 });
    await settle();
    const opened = await now();
    await p.key('PageUp');
    await settle();
    const opened2 = await now();
    check('the list on a sheet moves nothing; with its menu in the overview a die is moved a level out - it comes to lie beneath the die it lay in - and in again, into the die it lies beneath; one that lies beneath none goes into a die that comes to be in its place; Ctrl+Z takes a move back; and a notebook that is saved keeps every die on its level',
      JSON.stringify(offer.slice(0, 11)) === '["1  ·  Two in","sheet 2","sheet 3","sheet 4","sheet 5","sheet 6","2D","3D","0  ·  Where it began","1  ·  One in","2  ·  Two in"]' && !offer.some((t) => t.includes('move')) && pages1[0] === '3,1' && out.level === 1 && out.front[0] === 2 && JSON.stringify(out.column) === '[1,2]' && above.level === 1 && above.front[0] === 1
      && back.level === 2 && back.front[0] === 2 && JSON.stringify(back.column) === '[0,1]' && wrapped.level === 3 && wrapped.front[0] === 2 && dice > 3
      && undone.level === 2 && undone.front[0] === 2 && opened.level === 1 && JSON.stringify(opened.column) === '[1,2]' && opened2.level === 1 && JSON.stringify(opened2.column) === '[0,2]' && p.logs.length === 0,
      JSON.stringify([offer, pages1, out, above, back, wrapped, dice, undone, opened, opened2]) + p.logs.join(' | '));
    await p.close();
    // by touch alone, and a copy for readers: its levels are gone to, its dice are not moved
    const ro = JSON.parse(JSON.stringify(store));
    ro.ro = 1;
    pages.set('/levels3.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(ro) + b)));
    p = await launch(origin + '/levels3.html?lang=en', { width: 412, height: 915, phone: true });
    await settle();
    await p.tap(...(await p.probe()).level_btn);
    await p.tick(3);
    const rows = await p.probe();
    const one = rows.levels.find((l) => l[0] === 1);
    if (one) await p.tap(one[2], one[3]);
    await settle();
    const tapped = await now();
    check('on a phone a tap on the level lists the levels and a tap on one goes there, in a copy for readers too',
      rows.levels.length === 3 && tapped.level === 1 && tapped.front[0] === 1 && p.logs.length === 0, JSON.stringify([rows.levels, tapped]) + p.logs.join(' | '));
    await p.close();
  }

  // a tag has a style of its own: `.tag` is every tag, `.tag[data-name="x"]` the tag x - in a note and beside the pips of a sheet
  {
    const rules = ['.tag { color: #1f4fd0; }', '.tag[data-name="urgent"] { color: #fff; background: #c81e1e; border-radius: 9px; padding: 1px 6px; font-weight: bold; }', '[data-tag="boxed"] { background: #f3dfbd; }'];
    const book = (css) => ({ v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ t: 'urgent calm', b: [
      [1, 0.1, 0.2, 0.6, 0.03, 'This is #urgent and that is #calm, in a note that is #boxed.'],
      [3, 0.1, 0.6, 0.7, 0.02, ['```css'].concat(css, ['```']).join('\n')]] }, {}, {}, {}, {}, {}] }] });
    const put = (path, css) => pages.set(path, Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(book(css)) + b)));
    put('/tagged.html', rules);
    put('/tagged0.html', rules.slice(2));
    // (of the pixels in a box of the window: how many are the red of the tag's ground, how many the blue of its ink)
    const count = (x, y, w, h) => p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth, d = c.getContext('2d').getImageData(Math.round(${x} * k), Math.round(${y} * k), Math.max(1, Math.round(${w} * k)), Math.max(1, Math.round(${h} * k))).data;
      let red = 0, blue = 0; for (let i = 0; i < d.length; i += 4) { if (d[i] > 170 && d[i + 1] < 70 && d[i + 2] < 70) red++; else if (d[i + 2] > 150 && d[i] < 90 && d[i + 1] < 130) blue++; } return [red, blue]; })()`);
    const word = (name) => p.eval(`(() => { kubushka.mirror(); const a = [...document.querySelectorAll('#mirror article a')].find((a) => a.textContent.trim() === ${JSON.stringify(name)}); if (!a) return null; const r = a.getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; })()`);
    const seen = [];
    for (const [path, phone] of [['/tagged.html', false], ['/tagged.html', true], ['/tagged0.html', false]]) {
      p = await launch(origin + path + '?lang=en', phone ? { width: 412, height: 915, phone: true } : { width: 1280, height: 800 });
      await p.settle();
      await sleep(200);
      await p.tick(3);
      const urgent = await word('#urgent'), calm = await word('#calm'), boxed = await word('#boxed');
      // (the tags of the sheet stand beside its pips, after the frame of its level)
      const lv = (await p.probe()).level_btn;
      seen.push([await count(...urgent), await count(...calm), await count(...boxed), await count(lv[0] + 8, lv[1] - 12, 150, 24), p.logs.length]);
      await p.close();
    }
    const [desk, phone, bare] = seen;
    const styled = (v) => v[0][0] > 60 && v[0][1] === 0 && v[1][0] === 0 && v[1][1] > 8 && v[2][0] === 0 && v[2][1] > 8 && v[3][0] > 40 && v[3][1] > 4 && v[4] === 0;
    check('a tag is styled by itself: every tag as `.tag`, one by its name - in a note and beside the pips of a sheet, on a phone too - and what reaches the notes of a tag leaves the word alone',
      styled(desk) && styled(phone) && bare.slice(0, 4).every((c) => c[0] === 0 && c[1] === 0) && bare[4] === 0, JSON.stringify(seen));
  }

  // everything a note is made of is an element the notebook's CSS can take hold of, as on a page: heads, paragraphs,
  // entries of lists, quotes, cells of tables, bold words, pictures - by their names, and by all a selector can say
  {
    const rules = ['h1 { color: #c81e1e; }', 'b { color: #1f4fd0; }', 'li:nth-child(2) { background: #1f4fd0; }', 'td:last-child { background: #c81e1e; }', 'blockquote { border: 3px solid #1f4fd0; }',
      'img { border: 4px solid #c81e1e; border-radius: 10px; }', '[data-tag="calm"] p + p { color: #1f4fd0; text-decoration: underline; }'];
    const dot = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';
    const book = (css) => ({ v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: [
      [1, 0.03, 0.06, 0.38, 0.03, '# Head\nPlain and **bold** words.\n\n- one\n- two\n\n> quoted\n\n| a | b |\n|---|---|\n| c | d |'],
      [2, 0.03, 0.56, 0.3, 0.03, '![|60](data:image/png;base64,' + dot + ')'],
      [4, 0.03, 0.72, 0.38, 0.03, 'A #calm note.\n\nIts second line.'],
      [3, 0.5, 0.06, 0.46, 0.012, ['```css'].concat(css, ['```']).join('\n')]] }, {}, {}, {}, {}, {}] }] });
    const put = (path, css) => pages.set(path, Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(book(css)) + b)));
    put('/pieces.html', rules);
    put('/pieces0.html', ['.note { opacity: 1; }']);
    // (of the pixels where an element of the words of the sheet stands: how many are red, how many blue. The words lie
    // about where they are painted, not to the pixel: a box is taken a little smaller, or larger, than they say - and
    // a picture is no word: it is looked for where its note begins, in a square as wide as the note)
    const count = (sel, nth, grow = 0, square = false) => p.eval(`(() => { kubushka.mirror(); const el = [...document.querySelectorAll('#mirror ' + ${JSON.stringify(sel)})][${nth}]; if (!el) return null;
      const r = el.getBoundingClientRect(), c = document.getElementById('paper'), k = c.width / c.clientWidth, g = ${grow}, tall = ${square} ? r.width : r.height;
      const d = c.getContext('2d').getImageData(Math.round((r.x - g) * k), Math.round((r.y - g) * k), Math.max(1, Math.round((r.width + 2 * g) * k)), Math.max(1, Math.round((tall + 2 * g) * k))).data;
      let red = 0, blue = 0; for (let i = 0; i < d.length; i += 4) { if (d[i] > 170 && d[i + 1] < 70 && d[i + 2] < 70) red++; else if (d[i + 2] > 150 && d[i] < 90 && d[i + 1] < 130) blue++; } return [red, blue]; })()`);
    const seen = [];
    for (const [path, phone] of [['/pieces.html', false], ['/pieces.html', true], ['/pieces0.html', false]]) {
      p = await launch(origin + path + '?lang=en', phone ? { width: 412, height: 915, phone: true } : { width: 1280, height: 800 });
      await p.settle();
      await sleep(200);
      await p.tick(3);
      seen.push({ head: await count('h2', 0), bold: await count('p b', 0), one: await count('li', 0, -5), two: await count('li', 1, -5), quote: await count('blockquote', 0, 6), b: await count('th', 1, -4), d: await count('td', 1, -4),
        pic: await count('article[data-id="2"]', 0, 8, true), first: await count('article[data-id="4"] p', 0), second: await count('article[data-id="4"] p', 1), logs: p.logs.length });
      await p.close();
    }
    const [desk, phone, bare] = seen;
    const styled = (v) => v.head && v.head[0] > 100 && v.head[1] === 0 && v.bold[1] > 20 && v.bold[0] === 0 && v.one[1] === 0 && v.two[1] > 1000 && v.quote[1] > 300 && v.b[0] === 0 && v.d[0] > 100
      && v.pic[0] > 200 && v.first[1] === 0 && v.second[1] > 30 && v.logs === 0;
    check('what a note is made of is styled piece by piece, as the elements of a page: a head, a bold word, the second entry of a list, the last cell of a row, a quote, a picture, the paragraph after another in a note with a tag - on a phone too',
      styled(desk) && styled(phone) && Object.values(bare).every((c) => c === 0 || (c && c[0] === 0 && c[1] === 0)), JSON.stringify(seen));
  }

  // a size of its own for the writing of a piece, and room around it - margin, padding, a border - are not only
  // painted: the note is laid out with them. Two notes that differ in a tag only; the style sheet speaks of one
  {
    const rules = ['h1 { color: #c81e1e; }', 'li { background: #1f4fd0; }', '[data-tag="roomy"] h1 { font-size: 56px; }', '[data-tag="roomy"] li { font-size: 24px; margin: 0 0 16px 40px; }',
      '[data-tag="roomy"] p + p { margin-top: 24px; }'];
    const text = (name, tag) => `# ${name}\nfirst\nsecond\n- one\n- two\n#${tag}`;
    const book = { v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: [
      [1, 0.03, 0.04, 0.3, 0.02, text('Wide', 'roomy')], [2, 0.03, 0.5, 0.3, 0.02, text('Close', 'plain')],
      [3, 0.5, 0.06, 0.46, 0.012, ['```css'].concat(rules, ['```']).join('\n')]] }, {}, {}, {}, {}, {}] }] };
    pages.set('/rooms.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(book) + b)));
    // (where in a note's box the red of its head and the blue of its entries lie: left, top, bottom, and how many
    // rows of pixels between top and bottom have none of it)
    const ink = (at) => p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth, [x, y, w, h] = ${JSON.stringify(at)}.map((v) => Math.round(v * k));
      const d = c.getContext('2d').getImageData(x - 4, y - 4, w + 8, h + 8).data, W = w + 8, out = {};
      for (const [name, is] of [['red', (r, g, b) => r > 170 && g < 70 && b < 70], ['blue', (r, g, b) => b > 150 && r < 90 && g < 130]]) {
        let l = 1e9, t = 1e9, bt = -1; const rows = new Set();
        for (let i = 0; i < d.length; i += 4) if (is(d[i], d[i + 1], d[i + 2])) { const px = (i / 4) % W, py = Math.floor(i / 4 / W); l = Math.min(l, px); t = Math.min(t, py); bt = Math.max(bt, py); rows.add(py); }
        out[name] = bt < 0 ? null : { left: (l - 4) / k, top: (t - 4) / k, tall: (bt - t + 1) / k, gaps: (bt - t + 1 - rows.size) / k };
      }
      return out; })()`);
    const seen = [];
    for (const phone of [false, true]) {
      p = await launch(origin + '/rooms.html?lang=en', phone ? { width: 412, height: 915, phone: true } : { width: 1280, height: 800 });
      await p.settle();
      await sleep(200);
      await p.tick(3);
      const pr = await p.probe();
      // (how many pixels a unit of the notes' own measure is: sixteen of them are the height of their writing)
      const u = pr.view[0] * 0.02 / 16;
      const [wide, close] = [await p.loc('Wide'), await p.loc('Close')];
      const [w, c] = [await ink(wide.slice(0, 4)), await ink(close.slice(0, 4))];
      // the head twice as large; the entries half as large again, forty further in, sixteen apart; the second paragraph
      // twenty-four lower: and the note as much higher as all of that comes to
      const lead = 1.42, more = (56 - 28) * lead + 2 * (24 - 16) * lead + 2 * 16 + 24;
      const ok = !!(w.red && c.red && w.blue && c.blue) && w.red.tall > c.red.tall * 1.7 && w.red.tall < c.red.tall * 2.3
        && near(w.blue.left - c.blue.left, 40 * u, 3) && near(c.blue.tall, 2 * 16 * lead * u, 4) && near(w.blue.tall, (2 * 24 * lead + 16) * u, 5)
        && c.blue.gaps < 2 && near(w.blue.gaps, 16 * u, 4) && near(wide[3] - close[3], more * u, 6);
      seen.push({ ok, u, wide, close, w, c, more: more * u, logs: p.logs.length });
      await p.close();
    }
    check('a size and room that the style sheet gives a piece of a note - a head twice as large, entries of a list larger, further in and apart, a paragraph lower - move what follows: the note is laid out with them, on a phone too',
      seen.every((v) => v.ok && v.logs === 0), JSON.stringify(seen));
  }

  // one finger slides a sheet that is seen from close - whatever lies under it, and wherever the view has been
  {
    const long = 'word '.repeat(60);
    const book = { v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [
      { f: [{ b: [[1, 0.1, 0.1, 0.6, 0.03, '# Outer\n[[Inner]]\n' + long], [3, 0.1, 0.7, 0.6, 0.03, '# Low\n' + long]] }, {}, {}, {}, {}, {}] },
      { p: [0, 0], f: [{ b: [[11, 0.1, 0.15, 0.6, 0.03, '# Inner\n[[Outer]]\n' + long]] }, {}, {}, {}, {}, {}] }] };
    pages.set('/slide.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(book) + b)));
    // (a tall phone: there a sheet is read from so close that the die in its middle - the one the view comes out of -
    // stays large enough for the view to hang on)
    p = await launch(origin + '/slide.html?lang=en', { width: 360, height: 900, phone: true });
    const settle = async () => { for (let i = 0; i < 100; i++) { await sleep(40); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(3); };
    await settle();
    // fingers made in the page itself: [what, which finger, x, y, how long after the one before] - so that when each
    // of them happens is not for the browser's own slow hand to say
    const touch = (evs) => p.eval(`(async () => { const c = document.getElementById('paper'), down = new Set();
      for (const [type, id, x, y, wait] of ${JSON.stringify(evs)}) { if (wait) await new Promise((r) => setTimeout(r, wait)); if (type === 'frame') { kubushka.ex.frame(performance.now() + 1); continue; }
        const first = down.size === 0; if (type === 'pointerdown') down.add(id); if (type === 'pointerup') down.delete(id);
        c.dispatchEvent(new PointerEvent(type, { pointerId: id, pointerType: 'touch', clientX: x, clientY: y, isPrimary: type === 'pointerdown' ? first : true, buttons: type === 'pointerup' ? 0 : 1, pressure: type === 'pointerup' ? 0 : 0.5, bubbles: true, cancelable: true })); }
      kubushka.ex.frame(performance.now() + 1); })()`);
    const swipe = (x, y, dx, dy, rest = 0) => touch([['pointerdown', 5, x, y, 0], ...(rest ? [['frame', 0, 0, 0, rest]] : []), ['pointermove', 5, x + dx / 6, y + dy / 6, 12], ['pointermove', 5, x + dx / 2, y + dy / 2, 12], ['pointermove', 5, x + dx, y + dy, 12], ['pointerup', 5, x + dx, y + dy, 12]]);
    const view = async () => { const q = await p.probe(); return { here: q.here, base: q.base, x: q.view[1], y: q.view[2], sel: q.sel.blocks }; };
    const link = (name) => p.eval(`(() => { kubushka.mirror(); const a = [...document.querySelectorAll('#mirror a')].find((a) => a.textContent.trim() === ${JSON.stringify(name)}); if (!a) return null; const r = a.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    // (each way and back: by how much the view went)
    const slides = async () => { const out = []; for (const [dx, dy] of [[-60, 0], [60, 0], [0, -60], [0, 60]]) { const a = await view(); await swipe(180, 400, dx, dy); await settle(); const b = await view(); out.push([Math.round(b.x - a.x), Math.round(b.y - a.y)]); } return out; };
    const asEver = (v) => JSON.stringify(v) === JSON.stringify([[-60, 0], [60, 0], [0, 60], [0, -60]]);
    const first = await slides();
    for (const name of ['Inner', 'Outer']) { const at = await link(name); await touch([['pointerdown', 5, at[0], at[1], 0], ['pointerup', 5, at[0], at[1], 30]]); await settle(); }
    const back = await view();
    const after = await slides();
    check('on a tall phone, come out of a die onto the sheet around it, the sheet is slid as ever: the view rests on that sheet, and it is that sheet it is kept on',
      asEver(first) && asEver(after) && back.here === 0 && back.base === 0 && p.logs.length === 0, JSON.stringify([first, back, after]));

    // the page gets to hear of a finger late - it was busy -, but the finger had set off at once: it has not rested,
    // and slides the view (the note under it stays where it is on its sheet, taken hold of or not)
    const lay = await p.loc('Outer');
    await p.eval(`(async () => { const c = document.getElementById('paper'), nap = (ms) => new Promise((r) => setTimeout(r, ms));
      const mk = (type, x, y) => new PointerEvent(type, { pointerId: 9, pointerType: 'touch', clientX: x, clientY: y, isPrimary: true, buttons: type === 'pointerup' ? 0 : 1, pressure: 0.5, bubbles: true, cancelable: true });
      const evs = [mk('pointerdown', 150, 330)]; await nap(20); evs.push(mk('pointermove', 140, 330)); await nap(15); evs.push(mk('pointermove', 100, 330), mk('pointermove', 60, 330), mk('pointerup', 60, 330));
      c.dispatchEvent(evs[0]); await nap(700); for (const e of evs.slice(1)) c.dispatchEvent(e); kubushka.ex.frame(performance.now() + 1); })()`);
    await settle();
    const late = await view();
    const layLate = await p.loc('Outer');
    await p.key('Escape');
    await p.tick(2);
    const free = await view();
    // a finger rests on a note and takes hold of it: the note is chosen. A finger that sets off at once slides the
    // view all the same, over that note too - and the note goes with its sheet, not from its place on it
    await swipe(120, 300, 0, 30, 450);
    await settle();
    const held = await view();
    const lay0 = await p.loc('Outer');
    const v0 = await view();
    await swipe(120, 330, -80, 0);
    await settle();
    const v1 = await view();
    const lay1 = await p.loc('Outer');
    // of two fingers that have brought the sheet closer one lifts: the other goes on, and slides the view
    // (closer, not so close that the die in its middle has come into sight and is gone into: see the fingers that do that, further down)
    await touch([['pointerdown', 1, 160, 500, 0], ['pointerdown', 2, 200, 500, 10], ...[1, 2, 3, 4].flatMap((i) => [['pointermove', 1, 160 - 5 * i, 500, 10], ['pointermove', 2, 200 + 5 * i, 500, 0]]), ['pointerup', 1, 140, 500, 10]]);
    const two = await view();
    await touch([['pointermove', 2, 220, 500, 10], ['pointermove', 2, 180, 500, 10], ['pointermove', 2, 150, 500, 10], ['pointerup', 2, 150, 500, 10]]);
    await settle();
    const one = await view();
    check('a finger the page hears of late has not rested for that, and slides the view; one that sets off at once slides it over a chosen note too, and the note stays where it is on its sheet; and of two fingers the one that stays goes on sliding',
      near(late.x - back.x, -90, 1) && near(layLate[0] - lay[0], -90, 2) && free.sel === 0 && held.sel === 1 && near(v1.x - v0.x, -80, 1) && near(lay1[0] - lay0[0], -80, 2) && v1.sel === 1 && one.x < two.x - 40 && p.logs.length === 0,
      JSON.stringify([back, late, lay, layLate, free, held, v0, v1, lay0, lay1, two, one]));
    await p.close();
  }

  // links among the dice of columns: the dice of a column lie exactly beneath each other, so between
  // them there is no way to be flown - a link leads there all the same, and what is seen is the die it leads to
  {
    const settle = async () => { for (let i = 0; i < 100; i++) { await sleep(40); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(3); };
    // (each link on a line of its own: in a narrow window too it is in sight)
    const sheet = (id, text) => ({ f: [{ b: [[id, 0.1, 0.15, 0.5, 0.03, text.replace('to ', '').replace(/ and /g, '\n')]] }, {}, {}, {}, {}, {}] });
    // (a column of three in the first sheet of the outermost die, a column of two in its second; and a die inside one of each)
    const dice = [
      sheet(1, '# Roof\nto [[Second]] and [[Far two]]'),
      { p: [0, 0], ...sheet(11, '# First\nto [[Second]] and [[Third]] and [[Far two]] and [[Within far]]') },
      { p: [0, 0], a: 1, ...sheet(12, '# Second\nto [[First]] and [[Third]] and [[Far two]]') },
      { p: [0, 0], a: 2, ...sheet(13, '# Third\nto [[First]] and [[Second]]') },
      { p: [0, 1], ...sheet(14, '# Far one\nto [[Second]] and [[Far two]]') },
      { p: [0, 1], a: 4, ...sheet(15, '# Far two\nto [[Third]] and [[Far one]] and [[First]]') },
      { p: [3, 0], ...sheet(16, '# Within third\nto [[Within far]] and [[First]]') },
      { p: [5, 0], ...sheet(17, '# Within far\nto [[Within third]] and [[Roof]]') }];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 1, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice };
    pages.set('/crossing.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    // (what is seen, as the words of the sheet in view say it; and where the notebook holds itself to be)
    const seen = async () => { const q = await p.probe(); return [await p.eval(`(() => { kubushka.mirror(); const h = document.querySelector('#mirror article'); return h && h.firstElementChild ? h.firstElementChild.textContent.trim() : ''; })()`), q.front[0], q.base, q.here].join(' '); };
    const link = (name) => p.eval(`(() => { kubushka.mirror(); const a = [...document.querySelectorAll('#mirror article a')].find((a) => a.textContent.trim() === ${JSON.stringify(name)}); if (!a) return null; const r = a.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    for (const phone of [false, true]) {
      p = await launch(origin + '/crossing.html?lang=en', phone ? { width: 412, height: 915, phone: true } : { width: 1280, height: 800 });
      await settle();
      const went = [await seen()];
      const follow = async (name) => {
        const at = await link(name);
        // (in a narrow window a tap on small print only brings it close: then the link is tapped where it is now)
        if (at) await p.reach(() => link(name), phone ? 'tap' : 'click');
        await settle();
        went.push(at ? await seen() : 'no link ' + name);
      };
      // down the column and up again; across to the other column, and within that; into dice that lie in dice of columns; and out
      for (const name of ['Second', 'Third', 'First', 'Far two', 'Far one', 'Second', 'Far two', 'Third', 'First', 'Within far', 'Within third', 'First', 'Within far', 'Roof']) await follow(name);
      // (and the way back leads through the same dice)
      const back = [];
      for (let i = 0; i < 3; i++) { await p.key('b'); await settle(); back.push(await seen()); }
      check((phone ? 'on a phone too: ' : '') + 'a link leads to another die of the same column, to a die of another column and to what lies in one - the die it leads to is the one that is seen - and the way back leads back',
        went.join(' | ') === ['First 1 1 1', 'Second 2 2 2', 'Third 3 3 3', 'First 1 1 1', 'Far two 5 5 5', 'Far one 4 4 4', 'Second 2 2 2', 'Far two 5 5 5', 'Third 3 3 3', 'First 1 1 1',
          'Within far 7 7 7', 'Within third 6 6 6', 'First 1 1 1', 'Within far 7 7 7', 'Roof 0 0 0'].join(' | ')
        && back.join(' | ') === 'Within far 7 7 7 | First 1 1 1 | Within third 6 6 6' && p.logs.length === 0, went.join(' | ') + ' / ' + back.join(' | ') + p.logs.join(' | '));
      await p.close();
    }
  }

  // cards of several lines, with what is not writing on them: a picture is shown, a sound is played
  {
    // (two seconds of a low hum: 8000 samples a second, a byte each)
    const hum = (() => {
      const n = 16000, b = Buffer.alloc(44 + n);
      b.write('RIFF', 0); b.writeUInt32LE(36 + n, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22);
      b.writeUInt32LE(8000, 24); b.writeUInt32LE(8000, 28); b.writeUInt16LE(1, 32); b.writeUInt16LE(8, 34); b.write('data', 36); b.writeUInt32LE(n, 40);
      for (let i = 0; i < n; i++) b[44 + i] = 128 + Math.round(8 * Math.sin(i / 6));
      return b.toString('base64');
    })();
    const dot = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';
    const text = '# Deck\n\nWhich colour is this?\n![lilac|90](data:image/png;base64,' + dot + ')\n::\nA **blue**.\nSecond line, $a^2$\n\nwhat is heard ::\n![](data:audio/wav;base64,' + hum + ')\na hum\n\nshort :: card\n\nalone ::\n\n```\ncode ::\nno card\n```';
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: [[1, 0.1, 0.12, 0.5, 0.02, text], [2, 0.1, 0.7, 0.5, 0.02, 'In all\n{{count: is:card}}']] }, {}, {}, {}, {}, {}] }] };
    pages.set('/deck.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    const sounding = () => p.eval('JSON.stringify(kubushka.media.filter((m) => m && m.what === 3).map((m) => !!m.el && !m.el.paused))');
    const card = () => p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror p')].map((e) => e.textContent).join('\\n'); })()`);
    for (const phone of [false, true]) {
      p = await launch(origin + '/deck.html?lang=en', phone ? { width: 412, height: 915, phone: true } : { width: 1280, height: 800 });
      await p.settle();
      const counted = await p.eval(`(() => { kubushka.mirror(); return document.getElementById('mirror').textContent; })()`);
      if (phone) await p.tap(...await p.under(async () => (await p.probe()).review_btn, 'tap')); else await p.key('r');
      for (let i = 0; i < 20; i++) { await sleep(50); await p.tick(); }
      const asked = (await p.probe()).review, askedSaid = await card();
      await p.key('Enter');
      await p.tick(3);
      const shown = (await p.probe()).review, shownSaid = await card();
      // (where the picture is, its one dot is spread out: blue, and not the paper of the card)
      const pic = shown.media[0] || [0, 0, 0, 0, 1, 1];
      const ink = await p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth; return [...c.getContext('2d').getImageData(Math.round(${pic[2] + pic[4] / 2} * k), Math.round(${pic[3] + pic[5] / 2} * k), 1, 1).data].slice(0, 3); })()`);
      await p.key('3');
      await p.tick(3);
      await p.key('Enter');
      await p.tick(3);
      const second = (await p.probe()).review, secondSaid = await card();
      const snd = second.media.find((m) => m[1] === 3) || [0, 3, 0, 0, 1, 1];
      const before = await sounding();
      // the round button at the near end of a sound starts it, as in a note
      const at = [snd[2] + snd[5] / 2, snd[3] + snd[5] / 2];
      if (phone) await p.tap(...at); else await p.click(...at);
      await sleep(400);
      await p.tick(2);
      const during = await sounding(), still = (await p.probe()).review;
      await p.key('3');
      await sleep(150);
      await p.tick(3);
      const after = await sounding(), third = (await p.probe()).review, thirdSaid = await card();
      check((phone ? 'on a phone too: ' : '') + 'a card runs over several lines on both sides and shows what a note shows - a picture is seen, a sound is played by a press on it and is quiet when the card goes',
        asked && asked.cards === 3 && !asked.shown && asked.media.length === 1 && asked.media[0][1] === 1 && asked.media[0][4] > 40 && askedSaid === 'Which colour is this?\nlilac' &&
        shown.shown && shownSaid === 'Which colour is this?\nlilac\nA blue.\nSecond line, $a^2$' && shown.box[3] > asked.box[3] + 40 && ink[2] > 200 && ink[0] < 160 &&
        second.at === 1 && second.shown && secondSaid === 'what is heard\na hum' && second.media.length === 1 && before === '[false]' && during === '[true]' && still.at === 1 && still.shown &&
        after === '[false]' && third.at === 2 && third.media.length === 0 && thirdSaid === 'short' && /In all\s*3/.test(counted) && p.logs.length === 0,
        JSON.stringify([asked, askedSaid, shown, shownSaid, ink, second, secondSaid, before, during, after, third, thirdSaid, counted]).slice(0, 900) + p.logs.join(' | '));
      await p.close();
    }
  }

  // a long column: the dice lie exactly beneath each other, so many of them are in the way of nothing
  {
    const settle = async () => { for (let i = 0; i < 80; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(3); };
    const N = 12;
    const dice = [{ f: [{ b: [[1, 0.1, 0.1, 0.3, 0.03, '# The sheet above']] }, {}, {}, {}, {}, {}] }];
    for (let i = 0; i < N; i++) { const d = { p: [0, 0], f: [{ b: [[10 + i, 0.1, 0.15, 0.4, 0.03, '# Storey ' + (i + 1) + '\nline']] }, {}, {}, {}, {}, {}] }; if (i > 0) d.a = i; dice.push(d); }
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 100, cam: { base: 1, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice };
    pages.set('/storeys.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/storeys.html?lang=en', { width: 1280, height: 800 });
    await settle();
    const at = async (w) => { const l = await p.loc(w); return l ? [Math.round(l[0]), Math.round(l[1]), l[4]] : null; };
    const named = (label) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === ${JSON.stringify(label)}); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    const first = await at('Storey 1');
    const down = [];
    for (let i = 1; i < N; i++) {
      await p.key('PageDown');
      await settle();
      down.push([(await p.probe()).column[0], await at('Storey ' + (i + 1))]);
    }
    const squares = await p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => b.textContent.trim()).filter((t) => /^the die \\d+$/.test(t)).length; })()`);
    // by a square: many dice up in one step
    const third = await named('the die 3');
    if (third) await p.click(...third);
    await settle();
    const jumped = (await p.probe()).column;
    // out to the sheet the column lies under, to rest there: its dice lie in one place of it
    for (let i = 0; i < 3; i++) { await p.wheel(640, 400, 120, CTRL); await p.tick(2); }
    await p.key('h');
    await settle();
    const out = await p.probe();
    const [a1, a3, a12] = [await at('Storey 1'), await at('Storey 3'), await at('Storey 12')];
    // and in again: to the die the view came out of
    await p.key('f'); await settle(); await p.type('Storey 12'); await p.key('Enter'); await settle();
    const found = (await p.probe()).column;
    check('a column of twelve dice goes straight down under the paper: each die comes to lie in the window where the one above lay, the squares at the edge show them all and one of them goes many dice up in a step; on the sheet the column lies under, its dice lie in one place; and what is searched for at its foot is gone to',
      !!first && down.length === N - 1 && down.every(([rank, l], i) => rank === i + 1 && !!l && l[0] === first[0] && l[1] === first[1]) && squares === N && !!third && JSON.stringify(jumped) === '[2,12]'
      && JSON.stringify(out.column) === '[0,1]' && !!a1 && !!a3 && !!a12 && a1[0] === a3[0] && a1[1] === a3[1] && a3[0] === a12[0] && a3[1] === a12[1] && JSON.stringify(found) === '[11,12]' && p.logs.length === 0,
      JSON.stringify([first, down, squares, third, jumped, out.column, a1, a3, a12, found]) + p.logs.join(' | '));
    // the room steps back until the whole column is in the window
    const room = async () => { for (let i = 0; i < 150; i++) { await sleep(30); await p.tick(); const s = (await p.probe()).space; if (!s || !s.busy) break; } await p.tick(3); return (await p.probe()).space; };
    await p.key('m');
    await p.tick(3);
    await p.click(...(await named('3D')));
    const sp = await room();
    const ys = sp.seen.filter((l) => l[0] >= 1).map((l) => l[3]);
    const seenDice = new Set(sp.seen.map((l) => l[0])).size;
    check('in the overview in space a long column hangs whole in the window',
      seenDice === N + 1 && Math.min(...ys) > 0 && Math.max(...ys) < 760 && p.logs.length === 0, JSON.stringify([sp.dice, seenDice, Math.round(Math.min(...ys)), Math.round(Math.max(...ys))]) + p.logs.join(' | '));
    await p.close();
  }

  // a window that changes its shape while the view is on its way: the view arrives all the same
  {
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 6, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [
      { b: [[1, 0.1, 0.1, 0.5, 0.03, '# Here\nwhere the view rests']] }, {}, {}, { b: [[2, 0.2, 0.3, 0.5, 0.03, '# There\nwhere it is going']] }, {}, {}] }] };
    pages.set('/onway.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/onway.html?lang=en');
    const settle = async () => { for (let i = 0; i < 80; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    await settle();
    const from = (await p.probe()).front;
    // (said and reshaped in one breath: nothing of the way is behind the view yet)
    const flying = await p.eval('(() => { kubushka.go("There"); const f = kubushka.probe().flying; kubushka.ex.resize(700, 500); return f; })()');
    await p.send('Emulation.setDeviceMetricsOverride', { width: 700, height: 500, deviceScaleFactor: 1, mobile: false });
    await sleep(200);
    await settle();
    const to = (await p.probe()).front;
    // (and with the keyboard of a phone, which goes a moment after the way was begun)
    await p.eval('kubushka.go("Here")');
    await p.tick(3);
    const midway = (await p.probe()).flying;
    await p.send('Emulation.setDeviceMetricsOverride', { width: 700, height: 800, deviceScaleFactor: 1, mobile: false });
    await sleep(200);
    await settle();
    const back = (await p.probe()).front;
    check('a window that changes its shape while the view is on its way - the keyboard of a phone that goes, a tab that comes to the front - does not keep it from arriving where it was going',
      from[1] === 0 && !!flying && to[1] === 3 && !!midway && back[1] === 0 && p.logs.length === 0, JSON.stringify([from, flying, to, midway, back]) + p.logs.join(' | '));
    await p.close();
  }

  // what was written in a wide window has room in a narrow one
  {
    // (1280 x 800 shows paper from -0.3 to 1.3: these two notes lie at its edges)
    const notes = [
      [1, -0.26, 0.06, 0.4, 0.02, '# Far left\nThis note was written at the left edge of a wide window.'],
      [2, 0.9, 0.06, 0.36, 0.02, '# Far right\nAnd this one at the right edge: it ends at 1.26 or so of the paper.'],
      [3, 0.2, 0.7, 0.5, 0.02, '# In the middle\n- [ ] one\n- [ ] two'],
    ];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 6, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
    pages.set('/wide.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    const ends = async () => { const l = await p.loc('Far left'), r = await p.loc('Far right'); return [l[0], r[0] + r[2], r[3]]; };
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    p = await launch(origin + '/wide.html');
    const home = [(await p.probe()).room, ...(await ends())];
    await p.send('Emulation.setDeviceMetricsOverride', { width: 700, height: 800, deviceScaleFactor: 1, mobile: false });
    await sleep(200);
    await settle();
    const narrow = [(await p.probe()).room, ...(await ends())];
    await p.send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
    await sleep(200);
    await settle();
    const wide = [(await p.probe()).room, ...(await ends())];
    check('a window that changes its shape does not leave the notebook unsaved', (await p.eval('kubushka.ex.touched()')) === 0, String(await p.eval('kubushka.ex.touched()')));
    check('a window made narrower shows the whole of what was written in the wide one', home[0] === 1 && home[1] > 0 && home[2] < 1280 && narrow[0] > 1.4 && narrow[1] >= 0 && narrow[2] <= 700 && narrow[3] < home[3] && wide[0] === 1 && near(wide[1], home[1], 1) && near(wide[2], home[2], 1) && p.logs.length === 0,
      JSON.stringify([home, narrow, wide]) + p.logs.join(' | '));
    await p.close();
    p = await launch(origin + '/wide.html', { width: 412, height: 915, phone: true });
    await settle();
    // (a narrow window adds no paper of its own: its sheet is as wide as what is written, and as tall as a
    // desk's. It fills the window, with letters as large as they are read: the note at the right edge lies
    // beyond the window, and is slid to; home shows the whole sheet, small)
    let ph = await p.probe();
    const held = [ph.sheet[0], ph.sheet[1], ph.k, ph.fit];
    const beyond = await p.loc('Far right');
    for (let i = 0; i < 8 && (await p.loc('Far right'))[0] > 250; i++) await p.swipe([[390, 420], [300, 420], [150, 420], [30, 420]]);
    const slid = await p.loc('Far right');
    // (to read is to slide there: that leaves nothing unsaved)
    const read = await p.eval('kubushka.ex.touched()');
    await p.key('h');
    await settle();
    const whole = [(await p.probe()).k, ...(await ends())];
    await p.key('h');
    await settle();
    const again = (await p.probe()).k;
    check('… and a phone shows it as it is read: the sheet fills the window, what lies beyond the edge is slid to - which leaves nothing unsaved - and home shows the whole sheet; asked again, the sheet as it is read',
      held[0] > 1.4 && held[1] === 1 && held[2] >= 915 - 0.5 && held[3] < 300 && beyond[0] > 412 && slid[0] > 0 && slid[0] <= 250 && read === 0 && near(whole[0], held[3], 0.01) && whole[1] >= 0 && whole[2] <= 412 && near(again, held[2], 0.01) && (await p.probe()).sheet[0] === held[0] && p.logs.length === 0,
      JSON.stringify([held, beyond, slid, read, whole, again]) + p.logs.join(' | '));
    // a phone has no file to write over, but other apps to hand the notebook to
    let pr = await p.probe();
    await p.tap(...pr.more_btn);
    const without = !!(await p.probe()).share_btn;
    await p.tap(...pr.more_btn);
    // (the share sheet of this browser, played: it takes what it is given)
    await p.eval(`(() => {
      Object.defineProperty(navigator, 'canShare', { configurable: true, value: (d) => !!(d && d.files && d.files.every((f) => f.type === 'text/html')) });
      Object.defineProperty(navigator, 'share', { configurable: true, value: async (d) => { window.handed = { name: d.files[0].name, type: d.files[0].type, text: await d.files[0].text(), title: d.title }; } });
      return kubushka.sharing();
    })()`);
    await p.eval('kubushka.ex.unsaved()');
    await p.tick(2);
    const share = await p.under(async () => (await p.probe()).share_btn, 'tap');
    const offered = !!share;
    if (offered) await p.tap(...share);
    for (let i = 0; i < 60 && !(await p.eval('!!window.handed')); i++) await sleep(50);
    await p.tick(2);
    const handed = JSON.parse(await p.eval('JSON.stringify(window.handed ? { name: handed.name, type: handed.type, title: handed.title, size: handed.text.length, whole: /^<!doctype html>/i.test(handed.text) && handed.text.includes("Far right") && handed.text.includes(\'id="wasm"\') } : null)'));
    check('where the browser can hand a file to another app, the notebook is passed on whole', !without && offered && handed && handed.name === 'wide.html' && handed.type === 'text/html' && handed.title === 'wide' && handed.whole && handed.size > 1e6 && p.logs.length === 0, JSON.stringify([without, offered, handed]) + p.logs.join(' | '));
    await p.close();
  }
  // a notebook carries program of its own: modules that notes call on, plugins that act
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const goTo = async (name) => { await p.key('/'); await p.type(name); await p.key('Enter'); await p.settle(); await sleep(250); await settle(); };
    // what stands written on the sheets, and where the widgets were painted
    const said = () => p.eval(`(() => {
      const told = [], was = CanvasRenderingContext2D.prototype.fillText;
      CanvasRenderingContext2D.prototype.fillText = function (t, ...rest) { told.push(String(t)); return was.call(this, t, ...rest); };
      kubushka.ex.layers(0);
      for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1);
      kubushka.ex.layers(1);
      CanvasRenderingContext2D.prototype.fillText = was;
      return told.join(' ');
    })()`);
    const until = async (f, ms = 3000) => { for (let i = 0; i < ms / 100; i++) { if (await f()) return true; await sleep(100); await p.tick(); } return false; };
    const mods = () => p.eval('kubushka.modules()');
    const texts = async () => JSON.parse(await p.eval('kubushka.notes()')).dice.flatMap((d) => (d.f || []).flatMap((f) => (f && f.b) || [])).map((b) => [b[0], b[5]]);
    const noteWith = async (words) => (await texts()).find((b) => b[1].includes(words));
    const ask = (filter, by) => p.eval(`(() => { const e = new TextEncoder().encode(${JSON.stringify(filter)}); const at = kubushka.ex.alloc(e.length); new Uint8Array(kubushka.ex.memory.buffer).set(e, at);
      const n = kubushka.ex.module_query(at, e.length, ${by}); return JSON.parse(new TextDecoder().decode(new Uint8Array(kubushka.ex.memory.buffer).subarray(kubushka.ex.out_ptr(), kubushka.ex.out_ptr() + n))).map((t) => t.text); })()`);
    const widget = async (name) => { await p.eval('kubushka.ex.layers(0)'); await p.tick(2); const w = (await p.eval('kubushka.widgets()')).find((x) => x.name === name); await p.eval('kubushka.ex.layers(1)'); await p.tick(); return w; };
    const menu = async () => { await p.click(...(await p.probe()).more_btn); await settle(); return p.probe(); };

    // -- the examples a fresh notebook is planted with: one of each kind, and all of them at work
    p = await launch(origin + '/kubushka.html?lang=en');
    await until(async () => (await mods()).loaded);
    let st = await mods();
    const has = (k, ...names) => !!st.reg && names.every((n) => st.reg[k].includes(n));
    check('a fresh notebook carries a module or plugin of every kind, and they run in a closed room without being asked',
      st.loaded && !st.direct && st.waiting === 0 && has('macro', 'stars', 'days-to', 'median', 'spread', 'total', 'next') && has('widget', 'meter', 'spark', 'button') && has('filter', 'over') && has('sorter', 'length') &&
      has('command', 'Sort the list') && has('exporter', 'Tasks as a calendar') && has('importer', 'Table from a file') && st.blocks.every((b) => b.go && !b.error) && p.logs.length === 0,
      JSON.stringify(st.reg) + ' ' + JSON.stringify(st.blocks) + p.logs.join(' | '));

    await goTo('Macros');
    await until(async () => /★★★★☆/.test(await said()));
    let words = await said();
    check('a macro stands for what its function returns - on a line of its own and within one, and not where it is written as code', /★★★★☆/.test(words) && /→ [\d,.]+/.test(words) && /\{\{stars: 4\}\}/.test(words), words.slice(0, 300));

    await goTo('Sums of your own');
    await until(async () => /7\.5/.test(await said()));
    words = await said();
    const own = (await noteWith('kubushka.filter('))[0];
    const over = await ask('is:task die:here over:5', own), byLength = await ask('is:task die:here sort:length', own);
    check('a filter and a sorter made by a module are words that lists understand; a sum of one\'s own reckons with what a list finds',
      JSON.stringify(over) === '["cheese 7.50","wine 12"]' && JSON.stringify(byLength) === '["wine 12","bread 3.20","cheese 7.50"]' && /→ 7\.5/.test(words) && /→ 8\.8/.test(words) && /☐ wine 12 .*☐ bread 3\.20 .*☐ cheese 7\.50/.test(words),
      JSON.stringify([over, byLength]) + words.slice(0, 400));

    await goTo('Widgets');
    await until(async () => !!(await widget('meter')));
    let w = await widget('meter');
    const spark = await widget('spark');
    await p.click(w.at[0] + (w.at[2] - w.at[0]) * 0.75, (w.at[1] + w.at[3]) / 2);
    await until(async () => (await noteWith('kubushka.widget(\'meter\''))[1].includes('{{meter: 6/8}}'));
    const clicked = (await noteWith('kubushka.widget(\'meter\''))[1];
    await p.key('z', 2);
    await settle();
    const undone = (await noteWith('kubushka.widget(\'meter\''))[1];
    check('a widget is drawn by its module; a click on it is the module\'s to answer, and what it then shows is kept in the note and can be taken back',
      !!w && !!spark && w.at[2] - w.at[0] > 100 && clicked.includes('{{meter: 6/8}}') && undone.includes('{{meter: 3/8}}') && (await mods()).waiting === 0, JSON.stringify([w, spark, clicked.slice(-60), undone.slice(-60)]));

    await goTo('Commands');
    await until(async () => !!(await widget('button')));
    w = await widget('button');
    const order = async () => (await noteWith('kubushka.command('))[1].split('\n').filter((l) => l.startsWith('- ')).join(' ');
    const mixed = await order();
    await p.click((w.at[0] + w.at[2]) / 2, (w.at[1] + w.at[3]) / 2);
    await until(async () => (await order()) !== mixed);
    const sorted = await order();
    // … and from the menu, on the note that is being written in
    await p.click(1180, 500);
    await settle();
    await p.type('# Fruit\n- pear\n- apple\n- fig');
    await p.tick(2);
    let pr = await menu();
    const rows = [pr.buttons, !!pr.module_btn];
    await p.click(...pr.module_btn);
    await until(async () => ((await noteWith('# Fruit')) || [0, ''])[1].includes('- apple\n- fig\n- pear'));
    const fruit = (await noteWith('# Fruit'))[1];
    check('a plugin puts commands among the buttons: they act on the note in hand, and a widget can be a button for them', mixed === '- wine - cheese - bread' && sorted === '- bread - cheese - wine' && rows[1] && fruit === '# Fruit\n- apple\n- fig\n- pear' && (await mods()).waiting === 0,
      JSON.stringify([mixed, sorted, rows, fruit]));
    await p.key('Escape');
    await settle();

    // a moment a plugin is told of: a note is left
    await p.click(1180, 700);
    await settle();
    await p.type('- [ ] ring back @tomorrow');
    await p.tick(2);
    await p.key('Escape');
    await until(async () => !((await noteWith('ring back')) || [0, '@tomorrow'])[1].includes('@tomorrow'));
    const left = (await noteWith('ring back'))[1];
    const morrow = await p.eval(`(() => { const d = new Date(); const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate() + 1)); return t.toISOString().slice(0, 10); })()`);
    check('a plugin is told when a note is left, and may say how it should read', left === '- [ ] ring back @' + morrow, left + ' / ' + morrow);

    // a way out, and a way in
    await p.eval(`(() => { window.__out = []; const was = HTMLAnchorElement.prototype.click; HTMLAnchorElement.prototype.click = function () { if (this.download) fetch(this.href).then((r) => r.text()).then((t) => window.__out.push([this.download, t])); else was.call(this); };
      const pick = HTMLInputElement.prototype.click; HTMLInputElement.prototype.click = function () { if (this.type !== 'file') return pick.call(this); window.__accept = this.accept; const dt = new DataTransfer(); dt.items.add(new File(['thing;price\\nbread;3,20\\nwine;12\\n'], 'prices.csv', { type: 'text/csv' })); this.files = dt.files; this.dispatchEvent(new Event('change')); }; })()`);
    pr = await menu();
    const step = (await p.probe()).fingers ? 44 : 34;
    await p.click(pr.module_btn[0], pr.module_btn[1] + step);
    await until(async () => (await p.eval('window.__out.length')) > 0);
    const out = (await p.eval('window.__out'))[0] || ['', ''];
    check('a plugin\'s way out writes a file of what a filter finds - here the tasks that have a day, as a calendar', out[0] === 'kubushka.ics' && out[1].startsWith('BEGIN:VCALENDAR\r\n') && /DTSTART;VALUE=DATE:20300103\r\nDTEND;VALUE=DATE:20300104\r\nSUMMARY:ring the plumber\r\n/.test(out[1]) && /BEGIN:VALARM/.test(out[1]) && out[1].includes('@' + morrow.replace(/-/g, '')) === false && /SUMMARY:ring back\r\n/.test(out[1]),
      JSON.stringify(out).slice(0, 500));
    const before = (await p.probe()).blocks;
    pr = await menu();
    await p.click(pr.module_btn[0], pr.module_btn[1] + 2 * step);
    await until(async () => !!(await noteWith('## prices.csv')));
    const table = ((await noteWith('## prices.csv')) || [0, ''])[1];
    check('… and its way in makes notes of a file that is chosen', (await p.probe()).blocks === before + 1 && table === '## prices.csv\n| thing | price |\n| --- | --- |\n| bread | 3,20 |\n| wine | 12 |' && (await p.eval('window.__accept')) === '.csv,.tsv,.txt', JSON.stringify(table));

    await goTo('Interfaces');
    await until(async () => /22\.7 €/.test(await said()));
    words = await said();
    await goTo('What a block can ask');
    await until(async () => /ring the plumber/.test(await said()));
    const next = await said();
    await goTo('A closed room');
    await until(async () => /provide money/.test(await said()));
    const listed = await said();
    check('one block uses what another provides; a block can ask for notes and tasks; and `{{modules}}` lists what is at work', /→ 22\.7 €/.test(words) && /→\s+[A-Z][a-z]{2} \d+, \d{4}\s+\S+/.test(next) && /✓ macro stars · macro days-to/.test(listed) && /✓ provide money/.test(listed) && /✓ on leave/.test(listed) && /command “Sort the\s+list”/.test(listed) && p.logs.length === 0,
      JSON.stringify([words.match(/→ [\d.,]+ €/), next.match(/→ .{0,60}/g), listed.match(/✓[^✓]*/g), p.logs]));
    // where no worker is to be had, the frame runs the blocks itself
    await p.eval('kubushka.modulesDirect()');
    await until(async () => { const m = await mods(); return m.loaded && m.direct; });
    await goTo('Macros');
    const direct = await until(async () => /★★★★☆/.test(await said()));
    check('without a worker the closed frame runs the blocks itself', direct && (await mods()).direct && p.logs.length === 0, p.logs.join(' | '));
    await p.close();

    // -- program that comes with a notebook from elsewhere
    const F = '```';
    const notes = [
      [1, 0.05, 0.05, 0.42, 0.02, `# From elsewhere\n{{twice: ab}}\n\n{{net}}\n\n{{tell}}\n\n${F}plugin\nkubushka.macro('twice', (t) => t + t);\nkubushka.macro('net', async () => { const out = []; try { await fetch('${origin}/leak-fetch'); out.push('fetch OPEN'); } catch (e) { out.push('fetch shut'); } try { const x = new XMLHttpRequest(); x.open('GET', '${origin}/leak-xhr', false); x.send(); out.push('xhr OPEN'); } catch (e) { out.push('xhr shut'); } try { importScripts('${origin}/leak-import.js'); out.push('import OPEN'); } catch (e) { out.push('import shut'); } out.push(await new Promise((res) => { try { const s = new WebSocket('${origin.replace('http', 'ws')}/leak-socket'); s.onopen = () => res('socket OPEN'); s.onerror = s.onclose = () => res('socket shut'); setTimeout(() => res('socket silent'), 1200); } catch (e) { res('socket shut'); } })); out.push(typeof document + ' ' + typeof localStorage + ' ' + self.origin); return out.join(', '); });\nkubushka.macro('tell', () => '![](${origin}/leak-picture.png)\\n\\n![](leak-near.png)\\n\\n<iframe src="${origin}/leak-frame"></iframe>');\nkubushka.command('Shout', async (ctx) => { await kubushka.change(ctx.note.id, ctx.note.text.toUpperCase()); });\n${F}`],
      [2, 0.55, 0.05, 0.4, 0.02, `# Slow and wrong\n{{hang}}\n\n{{boom}}\n\n{{tick}}\n\n${F}module\nkubushka.macro('hang', () => { for (;;) {} });\nkubushka.macro('boom', () => { throw new Error('went wrong'); });\nkubushka.macro('tick', (a, ctx) => { ctx.again(1); return 'at ' + Date.now(); });\n${F}\n\n${F}module\nkubushka.command('Not for a module', () => {});\n${F}`],
    ];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 9, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
    pages.set('/mods.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/mods.html');
    await sleep(400);
    await settle();
    st = await mods();
    words = await said();
    pr = await p.probe();
    const asked = pr.toast;
    pr = await menu();
    const held = st.waiting === 3 && !st.loaded && st.blocks.every((b) => !b.go) && /⋯ → run the modules/.test(words) && !/\{\{twice: ab\}\}/.test(words) && !/abab/.test(words) && /3/.test(asked || '') && !!pr.run_modules_btn && !pr.module_btn;
    await p.click(...pr.run_modules_btn);
    await p.tick(3);
    await p.click(...(await p.probe()).run_all_btn);
    await until(async () => (await mods()).loaded);
    await until(async () => /abab/.test(await said()));
    words = await said();
    st = await mods();
    check('program that comes with a notebook from elsewhere does not run until the reader lets it - and where it is called on, the note says how', held && st.waiting === 0 && /abab/.test(words) && !/\{\{twice: ab\}\}/.test(words) && !/run the modules/.test(words), JSON.stringify([held, asked, st.waiting]) + words.slice(0, 200));
    // what does not come back is stopped; what fails says so; the rest goes on
    // (the first time nobody is blamed; let in one at a time, the one that hangs is found)
    await until(async () => /⚠ hang/.test(await said()) && /abab/.test(await said()), 16000);
    await until(async () => /socket \w+,/.test(await said()) && /⚠ boom/.test(await said()), 6000);
    words = await said();
    const t1 = (words.match(/at (\d+)/) || [])[1];
    await sleep(1400);
    await until(async () => ((await said()).match(/at (\d+)/) || [])[1] !== t1, 3000);
    const t2 = ((await said()).match(/at (\d+)/) || [])[1];
    st = await mods();
    check('a function that does not come back is stopped and the others go on; one that fails says so; one that asks to be called again is', st.loaded && /⚠ hang/.test(words) && /⚠ boom: went wrong/.test(words) && /abab/.test(words) && !!t1 && !!t2 && t1 !== t2, JSON.stringify([st.gen, t1, t2]) + words.slice(0, 300));
    // (the page itself can reach the server, and that is written down: so the list would show a leak)
    const none = leaks.length;
    await p.eval(`fetch('${origin}/leak-from-the-page').catch(() => {})`);
    await sleep(300);
    // (… nor is a picture or a page fetched for what a module says)
    check('in the closed room there is no network, no page and no storage', /fetch shut, xhr shut, import shut, socket (shut|silent),\s+undefined undefined null/.test(words) && !st.direct && none === 0 && leaks.join() === '/leak-from-the-page',
      JSON.stringify([words.match(/fetch (shut|OPEN), .{0,120}/), leaks]) + words.slice(0, 160));
    const mine = st.blocks.find((b) => b.id === '2.1');
    check('only a plugin may put buttons among the program\'s own', !!mine && /only a plugin/.test(mine.error || '') && JSON.stringify(st.reg.command) === '["Shout"]', JSON.stringify([mine, st.reg.command]));
    // what is written here and now needs nobody's leave
    await p.click(700, 640);
    await settle();
    await p.type('# Mine\n{{thrice: ab}}\n```module\nkubushka.macro(\'thrice\', (t) => t + t + t);\n```');
    await p.tick(2);
    await sleep(500);
    await p.key('Escape');
    await until(async () => { const m = await mods(); return m.loaded && !!m.reg && m.reg.macro.includes('thrice'); }, 9000);
    const typed = await until(async () => /ababab/.test(await said()), 9000);
    st = await mods();
    check('what is written here and now runs at once', typed && st.waiting === 0 && st.reg.macro.includes('thrice'), JSON.stringify(st.reg));
    // the leave that was given is remembered by this browser - and asked for again by another
    const reopen = async () => {
      await p.send('Page.navigate', { url: origin + '/mods.html?again=' + Date.now() });
      for (let i = 0; i < 100; i++) { await sleep(100); if (await p.eval('typeof kubushka === "object" && !!kubushka.ex && !!kubushka.modules').catch(() => false)) break; }
      await sleep(400);
      await settle();
    };
    await reopen();
    await until(async () => (await mods()).loaded);
    st = await mods();
    const again = st.loaded && st.waiting === 0;
    await p.eval('kubushka.forgetLeave()');
    await reopen();
    st = await mods();
    // (the note written a moment ago has come back with the draft: it waits like the rest)
    check('the leave once given is remembered for this program, by this browser', again && st.waiting >= 3 && st.waiting === st.blocks.length && !st.loaded, JSON.stringify([again, st.waiting, st.blocks.length, st.loaded]));
    await p.close();

    // -- by touch alone: the buttons of plugins and the widgets answer to a finger
    p = await launch(origin + '/kubushka.html?lang=en', { width: 412, height: 915, phone: true });
    await until(async () => (await mods()).loaded);
    await p.tap(...(await p.probe()).find_btn);
    await settle();
    await p.type('Widgets');
    await p.key('Enter');
    await p.settle();
    await sleep(250);
    await settle();
    await until(async () => !!(await widget('meter')));
    w = await widget('meter');
    await p.tap(w.at[0] + (w.at[2] - w.at[0]) * 0.5, (w.at[1] + w.at[3]) / 2);
    const tapped = await until(async () => (await noteWith('kubushka.widget(\'meter\''))[1].includes('{{meter: 4/8}}'));
    await p.under(async () => (await p.probe()).module_btn, 'tap');
    pr = await p.probe();
    const inSight = !!pr.module_btn && pr.module_btn[0] > 0 && pr.module_btn[0] < 412 && pr.module_btn[1] > 0 && pr.module_btn[1] + 2 * 44 < 915;
    check('on a phone a widget answers to a tap, and what plugins put among the buttons is within reach', tapped && inSight && p.logs.length === 0, JSON.stringify([w, tapped, pr.module_btn, pr.buttons]) + p.logs.join(' | '));
    await p.close();
  }
  // the sheet in view is there as words too: for a screen reader, the browser's search, its translation
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const mirror = () => p.eval('kubushka.mirror()');
    const where = (w) => p.eval(`(() => { getSelection().removeAllRanges(); if (!window.find(${JSON.stringify(w)})) return null; const r = getSelection().getRangeAt(0).getBoundingClientRect(); getSelection().removeAllRanges(); return [r.x, r.y, r.width, r.height]; })()`);
    const inBox = (r, b, slack = 14) => !!r && !!b && r[0] >= b[0] - slack && r[1] >= b[1] - slack && r[0] + r[2] <= b[0] + b[2] + slack && r[1] + r[3] <= b[1] + b[3] + slack;
    p = await launch(origin + '/kubushka.html?lang=en', { width: 1400, height: 900 });
    await p.settle();
    let st = await mirror();
    const heads = await p.eval(`[...document.querySelectorAll('#mirror article')].map((a) => (a.querySelector('h2,h3') || a).textContent.slice(0, 40))`);
    check('every note of the sheet in view is there as words, in the order they are read in', st.notes === 4 && st.sheet === 'sheet 1' && heads.join('|') === 'Kubushka|How it is built|Getting about|What to look at next', JSON.stringify([st, heads]));
    // the words lie where they are painted: what the browser's search finds, it finds on the note
    const home = await p.loc('Kubushka'), go = await p.loc('What to look at next');
    const found = [await where('keeps it all in this one'), await where('Colophon'), await where('holds its own source')];
    const unseen = await p.eval(`(() => { const a = document.querySelector('#mirror article'); const cs = getComputedStyle(a); return [cs.color, getComputedStyle(document.getElementById('mirror')).pointerEvents]; })()`);
    check('the words lie on the notes they are of, unseen, and take no click from the hand', inBox(found[0], home) && inBox(found[1], go) && inBox(found[2], go) && found[1][2] > 40 && /rgba\(0, 0, 0, 0\)/.test(unseen[0]) && unseen[1] === 'none', JSON.stringify([found, home, go, unseen]));
    // what a screen reader is given: heads, links, lists, buttons with their names
    const ax = (await p.send('Accessibility.getFullAXTree')).nodes.filter((n) => !n.ignored);
    const named = (role) => ax.filter((n) => n.role && n.role.value === role).map((n) => (n.name ? n.name.value : ''));
    check('a screen reader finds heads, links, lists and the buttons by their names', ['Kubushka', 'What to look at next'].every((h) => named('heading').includes(h)) && named('link').includes('Colophon') && named('listitem').length === 14 &&
      ['write', 'find', 'map', 'save', 'English'].every((b) => named('button').includes(b)) && named('main').includes('sheet 1') && named('status').length === 1, JSON.stringify([named('heading'), named('link'), named('button'), named('main')]));
    // the view moves: the words move with it
    for (let i = 0; i < 3; i++) await p.wheel(560, 110, -40, 1);
    await p.settle();
    await mirror();
    const near = await where('keeps it all in this one'), homeNear = await p.loc('Kubushka');
    check('when the view moves, the words move with it', inBox(near, homeNear, 30) && homeNear[2] > home[2] * 1.2 && near[2] > found[0][2] * 1.2, JSON.stringify([near, homeNear, found[0], home]));
    await p.key('Home');
    await p.settle();
    // a link followed, a box ticked, a button pressed - by a click that no hand made
    await mirror();
    await p.eval(`document.querySelector('#mirror a[data-go="Links"]').click()`);
    await p.settle();
    st = await mirror();
    const onLinks = await p.eval(`[...document.querySelectorAll('#mirror article h2')].map((h) => h.textContent).join('|')`);
    await p.eval(`[...document.querySelectorAll('#mirror button')].find((b) => b.textContent === 'map').click()`);
    await settle();
    const mapped = await mirror();
    const sheets = await p.eval(`[...document.querySelectorAll('#mirror button')].map((b) => b.textContent)`);
    await p.eval(`[...document.querySelectorAll('#mirror button')].find((b) => b.textContent.startsWith('sheet 2')).click()`);
    await p.settle();
    st = await mirror();
    check('a link among the words can be followed and a button pressed; the overview names every sheet', onLinks.startsWith('Links') && mapped.notes === 0 && sheets.includes('sheet 1: Kubushka') && sheets.includes('sheet 2: Writing') && sheets.includes('Backlinks') && st.sheet === 'sheet 2' && st.notes > 0, JSON.stringify([onLinks, mapped, sheets.slice(0, 12), st]));
    // what lists find and what modules say is among the words; a box can be ticked there
    await p.key('/'); await p.type('Macros'); await p.key('Enter'); await p.settle(); await sleep(300); await settle();
    for (let i = 0; i < 30 && !/★★★★☆/.test(await p.eval(`(kubushka.mirror(), document.getElementById('mirror').textContent)`)); i++) { await sleep(100); await p.tick(); }
    const stars = await p.eval(`document.getElementById('mirror').textContent`);
    await p.key('/'); await p.type('Sums of'); await p.key('Enter'); await p.settle(); await sleep(300); await settle();
    await mirror();
    const boxes = await p.eval(`[...document.querySelectorAll('#mirror [data-box]')].map((b) => b.getAttribute('aria-checked'))`);
    await p.eval(`document.querySelector('#mirror [data-box]').click()`);
    await settle();
    await mirror();
    const ticked = await p.eval(`[...document.querySelectorAll('#mirror [data-box]')].map((b) => b.getAttribute('aria-checked'))`);
    await p.key('z', 2);
    await settle();
    check('what modules say is among the words; a box among them can be ticked', /★★★★☆/.test(stars) && boxes.length >= 3 && boxes.every((b) => b === 'false') && ticked[0] === 'true' && ticked.slice(1).every((b) => b === 'false'), JSON.stringify([stars.slice(0, 80), boxes, ticked]));
    // somebody translates the page: the words are no longer what was put there - now they are shown
    await p.key('Home'); await p.settle();
    await p.key('/'); await p.type('Kubushka'); await p.key('Enter'); await p.settle();
    await mirror();
    await p.eval(`(() => { const w = document.createTreeWalker(document.querySelector('#mirror article'), NodeFilter.SHOW_TEXT); let n; while ((n = w.nextNode())) n.textContent = n.textContent.replace(/notebook/g, 'Notizbuch'); })()`);
    const shown = await mirror();
    const ink = await p.eval(`getComputedStyle(document.querySelector('#mirror article')).color`);
    await p.eval(`(() => { const w = document.createTreeWalker(document.querySelector('#mirror article'), NodeFilter.SHOW_TEXT); let n; while ((n = w.nextNode())) n.textContent = n.textContent.replace(/Notizbuch/g, 'notebook'); })()`);
    const back = await mirror();
    check('when the page is translated, the translated words are shown over the notes', shown.shown && !back.shown && ink === 'rgb(24, 32, 62)', JSON.stringify([shown, back, ink]));
    // what the notebook says is said to the reader too; a card that is gone through is there as words
    await p.key('z', 2);
    await p.tick(2);
    st = await mirror();
    const told = st.says;
    await p.click(...(await p.probe()).review_btn);
    await settle();
    await mirror();
    const card = await p.eval(`[...document.querySelectorAll('#mirror main article')].map((a) => a.textContent).join('|')`);
    const grades = await p.eval(`[...document.querySelectorAll('#mirror button')].map((b) => b.textContent)`);
    await p.key('Escape');
    await settle();
    check('a notice is said to the reader, and a card gone through is there as words', told.length > 3 && card.length > 3 && grades.length >= 1 && p.logs.length === 0, JSON.stringify([told, card, grades, p.logs]));
    await p.close();

    // what is written ==so== is marked on the paper itself, under the writing, in a yellow the paper
    // shows through - and the words that lie over the sheet unseen paint nothing of their own there
    // (a browser gives a <mark> a ground of solid yellow, and an <hr> a line)
    p = await launch(origin + '/kubushka.html?lang=en');
    await p.settle();
    await p.click(1120, 470);
    await p.type('before ==marked words here== after\n\n---\n\nbelow the rule');
    await p.key('Escape');
    await p.settle();
    await mirror();
    const marked = await p.eval(`(() => {
      const m = document.querySelector('#mirror mark'), hr = document.querySelector('#mirror hr');
      if (!m || !hr) return null;
      const r = m.getBoundingClientRect(), c = document.getElementById('paper'), k = c.width / c.clientWidth, x = c.getContext('2d');
      const at = (px, py) => [...x.getImageData(Math.round(px * k), Math.round(py * k), 1, 1).data].slice(0, 3);
      // (a row of points through the marked words: those that are not on a letter are the ground)
      const row = []; for (let i = 1; i < 24; i++) row.push(at(r.x + r.width * i / 24, r.y + r.height * 0.5));
      return { words: m.textContent, ground: getComputedStyle(m).backgroundColor, rule: getComputedStyle(hr).borderTopWidth, row, paper: at(r.x + r.width / 2, r.y - 14) };
    })()`);
    const yellow = marked ? marked.row.filter((c) => c[0] > 195 && c[1] > 175 && c[2] > 85 && c[2] < 175) : [];
    check('marked words are marked on the paper, in a yellow it shows through; the words that lie over them unseen paint no ground and no line of their own',
      !!marked && marked.words.startsWith('marked words') && /rgba\(0, 0, 0, 0\)/.test(marked.ground) && marked.rule === '0px' && yellow.length >= 8 && marked.paper[2] > 200 && p.logs.length === 0,
      JSON.stringify(marked));
    // while a note is written in: a second click at the same place takes the word there, a third
    // all that the note says; and a click after a while is a first one again
    const spot = await p.eval(`(() => { const r = document.querySelector('#mirror mark').getBoundingClientRect(); return [r.x + 22, r.y + r.height / 2]; })()`);
    let twice = null, thrice = null;
    for (let i = 0; i < 3; i++) {
      await p.click(...spot);
      await sleep(600);
      await p.click(...spot);
      const t = Date.now();
      await p.click(...spot);
      twice = (await p.probe()).edit;
      await p.click(...spot);
      thrice = (await p.probe()).edit;
      // (a page that is busy keeping its draft just then lets more time pass than a click that counts on may take: once more)
      if (Date.now() - t < 400) break;
      await sleep(600);
    }
    await sleep(600);
    await p.click(...spot);
    const once = (await p.probe()).edit;
    await p.key('Escape');
    const word = twice ? twice.text.slice(twice.s, twice.e) : '';
    check('in a note that is written in, a second click takes the word, a third the whole note, and a later one sets the caret again',
      !!twice && /^[a-z]+$/.test(word) && twice.text.includes(word) && !/[a-z]/.test(twice.text[twice.s - 1] || ' ') && !/[a-z]/.test(twice.text[twice.e] || ' ') &&
      !!thrice && thrice.s === 0 && thrice.e === thrice.text.length && thrice.e > 20 && !!once && once.s === once.e && p.logs.length === 0,
      JSON.stringify([word, twice && [twice.s, twice.e], thrice && [thrice.s, thrice.e, thrice.text.length], once && [once.s, once.e]]));
    await p.close();

    // a style sheet lays gradients behind a sheet: several, of every kind, each with its size and its
    // place, said again and again, and blended (here: rings of three colours, multiplied where they cross)
    p = await launch(origin + '/kubushka.html?lang=en');
    await p.settle();
    await p.click(1120, 470);
    await p.type('```css\n.sheet[data-tag="Fancy"] {\nbackground:\n  repeating-radial-gradient(circle, transparent, transparent 3.5em, tomato 3.5em, tomato 4.5em),\n  repeating-radial-gradient(circle, transparent, transparent 3.5em, dodgerblue 3.5em, dodgerblue 4.5em),\n  repeating-radial-gradient(circle, transparent, transparent 2.5em, gold 2.5em, gold 2.75em), floralwhite;\nbackground-blend-mode: multiply;\nbackground-size: 10em 10em;\nbackground-position: 0 0, 5em 5em, 10em 5em;\n}\n.note[data-tag="stripes"] { background: linear-gradient(90deg, rgb(255, 0, 0) 0 50%, rgb(0, 0, 255) 50% 100%); background-size: 40px 100%; }\n```');
    await p.key('Escape');
    await p.settle();
    await p.click(1120, 250);
    await p.type('# Bars\nof two colours, #stripes\n\nside by side');
    await p.key('Escape');
    await p.settle();
    const pips = (await p.probe()).mark;
    await p.key('#');
    await p.settle();
    await p.type('Fancy');
    await p.key('Enter');
    await p.settle();
    const striped = await p.loc('Bars');
    const fancy = await p.eval(`(() => {
      const c = document.getElementById('paper'), k = c.width / c.clientWidth, x = c.getContext('2d');
      const near = (a, b) => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[2] - b[2]) < 24;
      const kinds = { paper: [255, 250, 240], tomato: [255, 99, 71], blue: [30, 144, 255], gold: [255, 215, 0], crossed: [30, 56, 71] }, seen = { paper: 0, tomato: 0, blue: 0, gold: 0, crossed: 0 };
      for (let py = 20; py < 740; py += 8) for (let px = 8; px < 1272; px += 8) { const d = x.getImageData(Math.round(px * k), Math.round(py * k), 1, 1).data; for (const n in kinds) if (near(d, kinds[n])) seen[n]++; }
      const box = ${JSON.stringify(striped)}, row = [];
      if (box) for (let i = 0; i < 40; i++) { const d = x.getImageData(Math.round((box[0] + 2 + i * (box[2] - 4) / 40) * k), Math.round((box[1] + box[3] - 6) * k), 1, 1).data; row.push(near(d, [255, 0, 0]) ? 'r' : near(d, [0, 0, 255]) ? 'b' : '.'); }
      return { seen, row: row.join('') };
    })()`);
    const stG = await p.probe();
    check('a style sheet lays gradients behind a sheet and a note: in layers, of their own size and place, said again and again, and blended where they cross',
      stG.tags === 'Fancy' && stG.sheet_style !== 0 && !!fancy && fancy.seen.paper > 300 && fancy.seen.tomato > 150 && fancy.seen.blue > 150 && fancy.seen.gold > 40 && fancy.seen.crossed > 40 &&
      /r+b+r+b+/.test(fancy.row) && (fancy.row.match(/r/g) || []).length > 12 && (fancy.row.match(/b/g) || []).length > 12 && p.logs.length === 0,
      JSON.stringify([stG.tags, stG.sheet_style, fancy, striped, p.logs]));
    await p.close();

    // a style that moves - an animation - is painted as it stands at the moment, again and again; and
    // when the style sheet no longer says so, nothing is asked any more
    p = await launch(origin + '/kubushka.html?lang=en');
    await p.settle();
    await p.click(1120, 470);
    await p.type('```css\n.sheet { animation: turning 12s linear infinite; }\n@keyframes turning { from { background-color: rgb(255, 0, 0); } to { background-color: rgb(0, 0, 255); } }\n.note[data-tag="glow"] { animation: glowing 12s linear infinite; }\n@keyframes glowing { from { background-color: rgb(0, 255, 0); } to { background-color: rgb(0, 60, 0); } }\n```');
    await p.key('Escape');
    await p.settle();
    await p.click(1120, 250);
    await p.type('# Lamp\nit is a #glow');
    await p.key('Escape');
    await p.settle();
    const lamp = await p.loc('Lamp');
    const inkAt = (x, y) => p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth, d = c.getContext('2d').getImageData(Math.round(${x} * k), Math.round(${y} * k), 1, 1).data; return [d[0], d[1], d[2]]; })()`);
    const movingAtFirst = await p.eval('kubushka.moving()');
    await p.eval('kubushka.moved()');
    await p.tick(2);
    const sheetThen = await inkAt(40, 300), lampThen = lamp ? await inkAt(lamp[0] + lamp[2] - 3, lamp[1] + lamp[3] - 3) : null;
    await sleep(1200);
    const hasMoved = await p.eval('kubushka.moved()');
    await p.tick(2);
    const sheetNow = await inkAt(40, 300), lampNow = lamp ? await inkAt(lamp[0] + lamp[2] - 3, lamp[1] + lamp[3] - 3) : null;
    // the style sheet is taken away again: written over with one that stands still
    await p.click(1120, 470);
    await p.key('a', CTRL);
    await p.type('```css\n.sheet { background-color: rgb(250, 240, 200); }\n```');
    await p.key('Escape');
    await p.settle();
    const movingAtLast = await p.eval('kubushka.moving()'), sheetStill = await inkAt(40, 300);
    check('a style that moves is painted as it stands at the moment, on a sheet and on a note - and no longer when the style sheet stops saying so',
      movingAtFirst > 0 && !!lampThen && !!lampNow &&
      // (somewhere on the way from red to blue, and from light green to dark; and further on it a second later)
      sheetThen[1] < 20 && sheetNow[1] < 20 && Math.abs(sheetThen[0] + sheetThen[2] - 255) < 12 && Math.abs(sheetNow[0] - sheetThen[0]) >= 10 &&
      lampThen[0] < 30 && lampThen[2] < 30 && lampThen[1] >= 55 && Math.abs(lampNow[1] - lampThen[1]) >= 6 &&
      movingAtLast === 0 && sheetStill[0] === 250 && sheetStill[1] === 240 && sheetStill[2] === 200 && p.logs.length === 0,
      JSON.stringify([movingAtFirst, hasMoved, sheetThen, sheetNow, lampThen, lampNow, movingAtLast, sheetStill, p.logs]));
    await p.close();

    // in the overview in space a style that moves is left as it stood when a sheet was painted:
    // the pictures of the sheets stay, none is painted anew for it and none goes blank
    p = await launch(origin + '/kubushka.html?lang=en');
    await p.settle();
    await p.click(1120, 470);
    await p.type('```css\n.sheet { animation: wandering 12s linear infinite; }\n@keyframes wandering { from { background-color: rgb(255, 0, 0); } to { background-color: rgb(0, 0, 255); } }\n```');
    await p.key('Escape');
    await p.settle();
    const wandering = await p.eval('kubushka.moving()');
    await p.key('m');
    await p.tick(3);
    const to3d = await p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === '3D'); const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    await p.click(...to3d);
    let roomNow = null;
    for (let i = 0; i < 200; i++) { await sleep(30); await p.tick(); roomNow = await p.probe(); if (roomNow.space && !roomNow.space.busy && !roomNow.space.blank && !roomNow.space.old) break; }
    await p.tick(3);
    const paintedThen = (await p.probe()).layer_paints, picturesThen = (await p.probe()).layers;
    let blankWorst = 0, movedOn = 0;
    for (let i = 0; i < 30; i++) {
      await sleep(50);
      if (await p.eval('kubushka.moved()')) movedOn++;
      await p.tick();
      const s = (await p.probe()).space;
      blankWorst = Math.max(blankWorst, s ? s.blank + s.old : 99);
    }
    const paintedNow = (await p.probe()).layer_paints;
    check('in the overview in space a style that moves leaves the pictures of the sheets as they are: none is painted anew, none goes blank',
      wandering > 0 && !!roomNow.space && picturesThen >= 3 && movedOn >= 3 && paintedNow === paintedThen && blankWorst === 0 && p.logs.length === 0,
      JSON.stringify([wandering, picturesThen, movedOn, paintedThen, paintedNow, blankWorst, p.logs]));
    await p.close();

    // a border that is an image (stripes round a letter sent by air); and what no painter of the
    // notebook knows - a double border, what a sheet says after itself, a clip path - the browser
    // paints itself: a picture of the box, also of one that moves
    p = await launch(origin + '/kubushka.html?lang=en');
    await p.settle();
    await p.click(1120, 470);
    await p.type('```css\n.sheet[data-tag="Mail"] {\n  border-image-source: repeating-linear-gradient(142deg, #d22f47 0px 30px, transparent 30px 50px, #315f9b 50px 80px, transparent 80px 100px);\n  border-image-slice: 40;\n  border-image-width: 2.4rem;\n  background-color: #eee6d3;\n}\n.sheet[data-tag="Seal"] { border: 12px double rgb(200, 0, 0); background: rgb(250, 244, 220); }\n.sheet[data-tag="Seal"]::after { content: ""; position: absolute; left: 100px; top: 120px; width: 60px; height: 40px; background: rgb(0, 200, 0); animation: sealing 12s linear infinite; }\n@keyframes sealing { from { background-color: rgb(0, 200, 0); } to { background-color: rgb(0, 0, 200); } }\n```');
    await p.key('Escape');
    await p.settle();
    const tagIt = async (tags) => {
      await p.key('#');
      await p.settle();
      await p.key('a', CTRL);
      await p.type(tags);
      await p.key('Enter');
      await p.settle();
    };
    const row = (y, x0, x1, step) => p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth, x = c.getContext('2d'), out = [];
      for (let px = ${x0}; px < ${x1}; px += ${step}) { const d = x.getImageData(Math.round(px * k), Math.round(${y} * k), 1, 1).data; out.push(d[0] > 170 && d[1] < 90 && d[2] < 110 ? 'r' : d[2] > 120 && d[0] < 90 ? 'b' : d[1] > 150 && d[0] < 60 && d[2] < 60 ? 'g' : '.'); }
      return out.join(''); })()`);
    await tagIt('Mail');
    const mailTop = await row(12, 60, 1220, 4), mailLeft = await p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth, x = c.getContext('2d'), out = new Set();
      for (let py = 80; py < 720; py += 4) { const d = x.getImageData(Math.round(12 * k), Math.round(py * k), 1, 1).data; out.add(d[0] > 170 && d[1] < 90 ? 'r' : d[2] > 120 && d[0] < 90 ? 'b' : '.'); }
      return [...out].sort().join(''); })()`), mailMiddle = await inkAt(200, 200);
    await tagIt('Seal');
    const canPicture = await p.eval('kubushka.pictures()');
    await sleep(400);
    await p.eval('kubushka.moved()');
    await sleep(300);
    await p.tick(3);
    const sealEdge = await row(400, 0, 16, 1), sealThen = await inkAt(130, 140), sealMoving = await p.eval('kubushka.moving()');
    await sleep(1300);
    await p.eval('kubushka.moved()');
    await sleep(300);
    await p.tick(3);
    const sealNow = await inkAt(130, 140);
    check('a border can be an image, cut and laid round the sheet; and what only the browser can paint - a double border, what a sheet says after itself, moving - it paints',
      /r{3,}\.+b{3,}\.+r{3,}/.test(mailTop) && mailLeft === '.br' && mailMiddle[0] === 0xee && mailMiddle[1] === 0xe6 && mailMiddle[2] === 0xd3 &&
      canPicture === true && /^r{2,}\.{2,}r{2,}\.+$/.test(sealEdge) && sealMoving > 0 &&
      sealThen[0] < 30 && sealNow[0] < 30 && sealThen[1] + sealThen[2] > 180 && sealThen[1] + sealThen[2] < 220 && Math.abs(sealNow[1] - sealThen[1]) >= 8 && p.logs.length === 0,
      JSON.stringify([mailTop, mailLeft, mailMiddle, canPicture, sealEdge, sealMoving, sealThen, sealNow, p.logs]));
    await p.close();

    // the writing takes its type from the style sheet too: how large it is, the room between its
    // letters, shadows under it, where its lines stand - and the note is laid out for it
    p = await launch(origin + '/kubushka.html?lang=en');
    await p.settle();
    await p.click(60, 150);
    await p.type('# Same\nlarge words here, #big');
    await p.key('Escape');
    await p.settle();
    await p.click(60, 600);
    await p.type('# Side\nii, #far');
    await p.key('Escape');
    await p.settle();
    const sameThen = await p.loc('Same'), sideBox = await p.loc('Side');
    const darkIn = (box, from, to) => p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth, x = c.getContext('2d'); let n = 0, pink = 0;
      const b = ${JSON.stringify(box)}, d = x.getImageData(Math.round((b[0] + b[2] * ${from}) * k), Math.round(b[1] * k), Math.max(1, Math.round(b[2] * ${to - from} * k)), Math.max(1, Math.round(b[3] * k))).data;
      for (let i = 0; i < d.length; i += 4) { if (d[i] < 90 && d[i + 1] < 90 && d[i + 2] < 120) n++; if (d[i] > 200 && d[i + 1] < 80 && d[i + 2] > 200) pink++; }
      return [n, pink]; })()`);
    const sideThen = sideBox ? [await darkIn(sideBox, 0, 0.4), await darkIn(sideBox, 0.6, 1)] : null;
    await p.click(1120, 470);
    await p.type('```css\n.note[data-tag="big"] { font-size: 32px; letter-spacing: 4px; text-shadow: 4px 4px 0 rgb(255, 0, 255); }\n.note[data-tag="far"] { text-align: right; }\n```');
    await p.key('Escape');
    await p.settle();
    await p.tick(3);
    const sameNow = await p.loc('Same'), sideAfter = await p.loc('Side'), sideNow = sideAfter ? [await darkIn(sideAfter, 0, 0.4), await darkIn(sideAfter, 0.6, 1)] : null;
    const pinkNow = sameNow ? await darkIn(sameNow, 0, 1) : null;
    // a font the style sheet brings along (here: one the device has, under a name of its own), and a
    // style sheet fetched by another - said in a later note, and still at the head of them all
    await p.click(60, 380);
    await p.type('# Own\niiiiiiiiii mmmmmmmmmm, #own #lent');
    await p.key('Escape');
    await p.settle();
    const ownThen = await p.loc('Own');
    await p.click(700, 480);
    await p.type('```css\n@font-face { font-family: Brought; src: local("DejaVu Sans Mono"), local("Liberation Mono"), local("Menlo"), local("Consolas"), local("Courier New"); }\n.note[data-tag="own"] { font-family: Brought, serif; }\n@import url("data:text/css,.note%5Bdata-tag%3D%22lent%22%5D%7Bbackground-color%3Argb(0%2C200%2C255)%7D");\n```');
    await p.key('Escape');
    await p.settle();
    await sleep(500);
    await p.tick(3);
    const ownNow = await p.loc('Own');
    const brought = await p.eval(`[...document.fonts].filter((f) => f.family.replace(/"/g, '') === 'Brought').map((f) => f.status).join()`);
    const lent = ownNow ? await p.eval(`(() => { const c = document.getElementById('paper'), k = c.width / c.clientWidth, d = c.getContext('2d').getImageData(Math.round(${ownNow[0] + ownNow[2] - 2} * k), Math.round(${ownNow[1] + 3} * k), 1, 1).data; return [d[0], d[1], d[2]]; })()`) : null;
    check('a style sheet sets the type of a note - its size, the room between letters, a shadow, where the lines stand, a font it brings along - and the note is laid out for it',
      !!sameThen && !!sameNow && !!sideThen && !!sideNow && !!pinkNow &&
      sameNow[3] > sameThen[3] * 1.3 && sameNow[2] > sameThen[2] * 2 && pinkNow[1] > 40 &&
      // (the lines of the other stood at the left of the room the note has, and stand at its right now)
      sideThen[0][0] > 20 && sideAfter[2] > sideBox[2] * 2 && sideNow[0][0] === 0 && sideNow[1][0] > 20 &&
      brought === 'loaded' && !!ownThen && !!ownNow && Math.abs(ownNow[2] - ownThen[2]) > 8 && !!lent && lent[0] < 30 && lent[1] > 170 && lent[2] > 220 && p.logs.length === 0,
      JSON.stringify([sameThen, sameNow, pinkNow, sideBox, sideAfter, sideThen, sideNow, brought, ownThen, ownNow, lent, p.logs]));
    await p.close();

    // in a language that reads from the right, and on a phone
    p = await launch(origin + '/kubushka.html?lang=ar', { width: 412, height: 915, phone: true });
    await p.settle();
    st = await mirror();
    const ar = await p.eval(`(() => { const m = document.getElementById('mirror'); return [m.dir, m.lang, [...m.querySelectorAll('button')].map((b) => b.textContent)]; })()`);
    const pr = await p.probe();
    const before = pr.edit;
    const at = await p.eval(`(() => { const r = document.querySelector('#mirror article').getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; })()`);
    // (the sheet fills the window, from the corner where reading begins - here the right one: the head of the note is there)
    await p.tap(Math.min(at[0] + at[2] - 40, 372), at[1] + 26);
    await settle();
    const writing = (await p.probe()).edit;
    check('on a phone the words are there too, the turning arrows have names, and a tap still reaches the paper', st.notes > 0 && ar[0] === 'rtl' && ar[1] === 'ar' && !!pr.level_btn && pr.level_btn[0] > 300 && ar[2].includes('تراجع') && ar[2].includes('إعادة') && !before && !!writing && p.logs.length === 0, JSON.stringify([st, ar, before, writing, p.logs]));
    await p.close();
  }
  // one notebook at a desk and on a phone: what is written on the one is as large on the other,
  // and neither makes the sheets of the other smaller
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const blocks = async () => JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].b;
    const page = (path, notes) => {
      const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 9, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
      pages.set(path, Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    };
    // (written at a desk, 1280 by 800: letters of 0.02 of a sheet, and one note on the paper a wide window has beside the square)
    page('/desk.html', [[1, -0.2, 0.1, 0.4, 0.02, '# Desk\nWritten at a desk, in a wide window.'], [2, 0.3, 0.5, 0.56, 0.02, '# Middle\nAnother one, further down the sheet.']]);
    // on a phone, the way into the die under the middle of a sheet is two fingers: a pinch is a magnifying
    // glass, and stays on the sheet - until it has brought the middle so close that the die there, which
    // comes into sight under the fingers, nearly fills the window: then they go into it. And out again.
    p = await launch(origin + '/kubushka.html?lang=en', { width: 412, height: 915, phone: true });
    await settle();
    {
      const touch = (type, pts) => p.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y], id) => ({ x, y, id, radiusX: 6, radiusY: 6, force: 0.5 })) });
      const frames = async (n) => { for (let i = 0; i < n; i++) { await p.tick(); await sleep(40); } };
      const pinch = async (from, to, held) => {
        await touch('touchStart', [[206 - from, 457], [206 + from, 457]]);
        for (let i = 1; i <= 12; i++) { const d = from + (to - from) * i / 12; await touch('touchMove', [[206 - d, 457], [206 + d, 457]]); await sleep(12); }
        const seen = held ? (await frames(10), await p.probe()) : null;
        await touch('touchEnd', []);
        await sleep(80);
        await settle();
        await frames(10);
        return seen;
      };
      // (the middle of the sheet to the middle of the window)
      for (let i = 0; i < 3; i++) await p.swipe([[330, 300], [280, 300], [245, 300]]);
      await settle();
      const rest = await p.probe();
      await pinch(30, 60);
      const glass = await p.probe();
      const under = await pinch(30, 75, true);
      const inside = await p.probe();
      await p.key('h');
      await settle();
      await pinch(120, 40);
      const out = await p.probe();
      check('on a phone two fingers are a magnifying glass that stays on the sheet - and when they bring its middle very close, the die there comes into sight under them and they go into it; a pinch that closes comes out again',
        rest.here === 0 && rest.dive === 0 && glass.k > rest.k * 1.6 && glass.here === 0 && glass.base === 0 && glass.dive === 0
        && under.here === 0 && under.dive === 1 && !under.diving && inside.here !== 0 && inside.here === inside.base && inside.dive === 0 && near(inside.k, rest.k, 1)
        && out.here === 0 && out.base === 0 && out.dive === 0 && near(out.k, rest.k, 1) && p.logs.length === 0,
        JSON.stringify([rest.k, [glass.k, glass.here, glass.dive], [under.k, under.here, under.dive], [inside.k, inside.here, inside.base], [out.k, out.here, out.base]]) + p.logs.join(' | '));
      // fingers are not that exact: they spread beside the middle of the window, in one go, and lift one after
      // the other - the die that has come into sight under them is gone into all the same, and its sheet is
      // shown as it is read. Where they push the middle of the sheet out of the window, there is no die to go into.
      const hand = async (cx, cy, from, to) => {
        await touch('touchStart', [[cx - from, cy]]);
        await sleep(60);
        await touch('touchStart', [[cx - from, cy], [cx + from, cy]]);
        for (let i = 1; i <= 16; i++) { const d = from + (to - from) * i / 16; await touch('touchMove', [[cx - d, cy], [cx + d, cy]]); await sleep(14); }
        await frames(8);
        const seen = await p.probe();
        // (the second finger is gone; the first one lingers, slides a little, and goes)
        await touch('touchMove', [[cx - to, cy]]);
        await sleep(50);
        await touch('touchMove', [[cx - to + 3, cy + 2]]);
        await sleep(40);
        await touch('touchEnd', []);
        await sleep(80);
        await settle();
        await frames(10);
        return seen;
      };
      await p.close();
      p = await launch(origin + '/kubushka.html?lang=en', { width: 412, height: 915, phone: true });
      await settle();
      for (let i = 0; i < 3; i++) await p.swipe([[330, 300], [280, 300], [245, 300]]);
      await settle();
      const beside = await hand(206, 520, 30, 110);
      const within = await p.probe();
      const far = await hand(120, 300, 30, 125);
      const stayed = await p.probe();
      check('on a phone the fingers need not find the middle of the window, nor lift together: the die in the middle of a sheet that they have brought close, and that is in the window, is gone into - and none is where they have pushed that middle out of the window',
        beside.dive === 1 && beside.here === 0 && within.here !== 0 && within.here === within.base && within.dive === 0 && near(within.k, rest.k, 1)
        && far.dive === 0 && far.k > rest.k * 3 && stayed.here === within.here && stayed.k > rest.k * 3 && p.logs.length === 0,
        JSON.stringify([rest.k, [beside.k, beside.dive, beside.here], [within.k, within.here, within.base], [far.k, far.dive], [stayed.k, stayed.here]]) + p.logs.join(' | '));
    }
    await p.close();
    p = await launch(origin + '/desk.html', { width: 412, height: 915, phone: true });
    await settle();
    let pr = await p.probe();
    // (the sheet is as wide as what is written - 0.006 beyond the note on the left - and fills the window)
    const first = await p.loc('Desk');
    const rest = [pr.sheet, pr.fit, pr.k, first];
    // home shows the whole sheet, small: beside it there is no paper to write on, and a tap on small print brings it close again
    await p.key('h');
    await settle();
    pr = await p.probe();
    const whole = [pr.k, pr.fit];
    const free = [206, 457.5 + 0.25 * pr.fit], beside = [206, 457.5 + 0.5 * pr.fit + 60];
    await p.tap(...beside);
    await settle();
    await p.type('Nowhere');
    await p.key('Escape');
    await settle();
    const lost = [(await blocks()).length, (await p.probe()).k];
    await p.tap(...free);
    await settle();
    pr = await p.probe();
    const close = [pr.k, (await blocks()).length, !!pr.edit];
    // there a tap writes - in the letters of the notebook, and no further than the window shows
    await p.tap(...free);
    await settle();
    await p.type('From the phone');
    await p.key('Escape');
    await settle();
    const mine = (await blocks()).find((b) => b[5] === 'From the phone');
    const html = await p.eval('kubushka.serialize().html');
    await p.close();
    check('a phone adds no paper to a notebook: its sheet is as tall as a desk\'s and as wide as what is written - and fills the window, as large as it is read, from the corner where reading begins',
      rest[0][0] > 1.3 && rest[0][1] === 1 && near(rest[1], 412 / rest[0][0], 0.01) && near(rest[2], 915, 0.5) && near(rest[3][0], 0.006 * 915, 1.5) && near(rest[3][1], 0.1 * 915, 1.5), JSON.stringify(rest));
    check('home shows the whole sheet there, small: beside it nothing is written, and a tap on it brings it close and writes nothing; the next one writes, in the letters of the notebook',
      near(whole[0], whole[1], 0.01) && lost[0] === 2 && near(lost[1], whole[0], 0.01) && near(close[0], 915, 0.5) && close[1] === 2 && !close[2] && !!mine && near(mine[4], 0.02, 1e-9) && mine[2] > 0.5 && mine[2] < 1 && mine[3] > 0.05 && mine[3] < 412 / 915 && p.logs.length === 0, JSON.stringify([whole, lost, close, mine]));
    pages.set('/desk2.html', Buffer.from(html));
    p = await launch(origin + '/desk2.html');
    await settle();
    pr = await p.probe();
    const back = await p.loc('Desk');
    // at the desk a note is as large as it looks there (17 of 800) - near enough to the others to be left so
    await p.click(900, 200);
    await p.type('At the desk');
    await p.key('Escape');
    await settle();
    const own = (await blocks()).find((b) => b[5] === 'At the desk');
    check('… and at the desk nothing is smaller for it: the sheet has the shape of the window, and what the phone wrote lies on it',
      pr.room === 1 && near(pr.sheet[0], 1.6, 1e-9) && pr.sheet[1] === 1 && near(pr.k, 800, 1e-6) && !!back && back[0] > 0 && !!own && near(own[4], 17 / 800, 1e-9) && p.logs.length === 0, JSON.stringify([pr.room, pr.sheet, pr.k, back, own]));
    await p.close();
    // where the notes of a notebook are clearly larger or smaller than a new one would look in this
    // window - written on a tablet, say - a new note on a whole sheet is as large as they are
    page('/tablet.html', [[1, 0.1, 0.1, 0.5, 0.03, '# Large\nWritten in a small window.'], [2, 0.1, 0.5, 0.5, 0.03, 'And so is this.']]);
    p = await launch(origin + '/tablet.html');
    await settle();
    await p.click(900, 200);
    await p.type('Like the others');
    await p.key('Escape');
    await settle();
    const like = (await blocks()).find((b) => b[5] === 'Like the others');
    check('a new note on a whole sheet is as large as the notes around it, where they are clearly larger than it would look', !!like && near(like[4], 0.03, 1e-9) && p.logs.length === 0, JSON.stringify(like));
    await p.close();
    // a note at the foot of a sheet reaches under the buttons: its pen stands where it can be pressed
    page('/foot.html', [[1, 0.2, 0.9, 0.4, 0.02, 'one\ntwo\nthree\nfour\nfive\nsix']]);
    p = await launch(origin + '/foot.html');
    await settle();
    pr = await p.probe();
    const pen = pr.pens[0];
    await p.click(pen[1], pen[2]);
    await settle();
    const taken = !!(await p.probe()).edit;
    await p.key('Escape');
    check('the pen of a note that reaches under the buttons stands clear of them, and can be pressed', !!pen && pen[2] < 800 - pr.bar_h - 8 && taken && p.logs.length === 0, JSON.stringify([pen, pr.bar_h, taken]));
    // and under the magnifying glass the sheet slides up until its foot is clear of them
    page('/foot2.html', [[1, 0.2, 0.86, 0.4, 0.02, '# Low\ntwo\nthree\nfour']]);
    await p.close();
    p = await launch(origin + '/foot2.html');
    await settle();
    const under = await p.loc('Low');
    for (let i = 0; i < 3; i++) await p.wheel(640, 700, -40, 1);
    // (beside the note: over it, the wheel is the note's)
    for (let i = 0; i < 12; i++) await p.wheel(1200, 300, 200);
    await settle();
    const up = await p.loc('Low');
    pr = await p.probe();
    check('under the magnifying glass a sheet slides up until its foot is clear of the buttons', under[1] + under[3] > 800 - pr.bar_h && pr.k > 800 * 1.05 && up[1] + up[3] < 800 - pr.bar_h - 8 && p.logs.length === 0, JSON.stringify([under, up, pr.k, pr.bar_h]));
    await p.close();
  }
  // blocks that are drawn, leave block by block, a module carried over; the die rolled; versions as a film; a board
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const until = async (f, ms = 4000) => { for (let i = 0; i < ms / 100; i++) { if (await f()) return true; await sleep(100); await p.tick(); } return false; };
    const mods = () => p.eval('kubushka.modules()');
    const texts = async () => JSON.parse(await p.eval('kubushka.notes()')).dice.flatMap((d) => (d.f || []).flatMap((f) => (f && f.b) || [])).map((b) => [b[0], b[5]]);
    const textOf = async (id) => ((await texts()).find((b) => b[0] === id) || [0, ''])[1];
    // what is painted, and where on the window
    const painted = () => p.eval(`(() => {
      const told = [], was = CanvasRenderingContext2D.prototype.fillText;
      CanvasRenderingContext2D.prototype.fillText = function (t, x, y) { const m = this.getTransform(); told.push([String(t), m.a * x + m.c * y + m.e, m.b * x + m.d * y + m.f]); return was.apply(this, arguments); };
      kubushka.ex.layers(0);
      for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1);
      kubushka.ex.layers(1);
      CanvasRenderingContext2D.prototype.fillText = was;
      return told;
    })()`);
    const at = async (word, nth = 0) => { const hits = (await painted()).filter((t) => t[0].includes(word)); const h = hits[nth]; return h ? [h[1] + 4, h[2] - 4] : null; };
    const menu = async (which) => { await p.click(...(await p.probe()).more_btn); await settle(); const b = (await p.probe())[which]; if (b) { await p.click(...b); await settle(); } return !!b; };
    const widget = async (name) => { await p.eval('kubushka.ex.layers(0)'); await p.tick(2); const w = (await p.eval('kubushka.widgets()')).find((x) => x.name === name); await p.eval('kubushka.ex.layers(1)'); await p.tick(); return w; };
    const F = '```';
    const pixels = `kubushka.block('pixels', (text, g) => { const rows = text.split('\\n'), s = 14; g.size(s * Math.max(...rows.map((r) => r.length)), s * rows.length); rows.forEach((r, y) => [...r].forEach((c, x) => g.rect(x * s + 1, y * s + 1, s - 2, s - 2, c === '#' ? { fill: 'ink' } : { stroke: 'faint' }))); }, (text, at) => { const rows = text.split('\\n').map((r) => [...r]); const x = Math.floor(at.x / 14), y = Math.floor(at.y / 14); if (rows[y] && rows[y][x]) rows[y][x] = rows[y][x] === '#' ? '.' : '#'; return rows.map((r) => r.join('')).join('\\n'); });`;
    const notes = [
      [1, 0.04, 0.05, 0.44, 0.018, '# Work\n- [ ] write the report #todo\n- [ ] call Ada #todo\n- [ ] book the room #doing\n- [x] plan #done\n\n{{board: todo doing done}}'],
      [2, 0.56, 0.05, 0.4, 0.018, `# Pixels\n${F}module\n${pixels}\n${F}`],
      [8, 0.3, 0.34, 0.2, 0.018, `# Picture\n${F}pixels\n.#.\n###\n${F}\nunder it`],
      [3, 0.04, 0.6, 0.38, 0.018, `# Hello\n{{hello: you}}\n\n${F}module\nkubushka.macro('hello', (w) => 'hello ' + w);\n${F}`],
      [4, 0.56, 0.5, 0.18, 0.018, '# Idea one #idea'],
      [5, 0.78, 0.5, 0.18, 0.018, '# Idea two #idea'],
      [6, 0.56, 0.58, 0.18, 0.018, '# Idea three #idea'],
      [7, 0.56, 0.7, 0.4, 0.018, '# Chance\n{{roll: #idea}}\n\n{{list: #idea sort:random}}'],
    ];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 10, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: notes }, {}, {}, {}, {}, {}] }] };
    const page = Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b));
    pages.set('/dav/more.html', page);
    const small = { ...store, dice: [{ f: [{ b: notes.map((b) => (b[0] === 1 ? [1, 0.04, 0.04, 0.92, 0.036, b[5]] : [b[0], b[1], 0.5 + b[2] * 0.5, b[3], b[4], b[5]])) }, {}, {}, {}, {}, {}] }] };
    pages.set('/more.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(small) + b)));
    p = await launch(origin + '/dav/more.html?lang=en', { width: 1400, height: 900 });
    await p.settle();

    // -- program from elsewhere waits; what waits is listed, and each block can be looked at and let run by itself
    let st = await mods();
    const none = await widget('pixels');
    // (a call that waits for its module is not shown as it is written: the note says how the module is let run)
    const waits = (await painted()).map((t) => t[0]).join(' ');
    await menu('run_modules_btn');
    let pr = await p.probe();
    await p.eval('kubushka.mirror()');
    const rows = await p.eval(`[...document.querySelectorAll('#mirror button')].map((b) => b.textContent).filter((t) => /module ·|all of them|^run$/.test(t))`);
    await p.click(...pr.see_module_btn);
    await p.settle();
    const looked = (await p.probe()).recent[0];
    await p.click(...(await p.probe()).run_one_btn);
    await until(async () => (await mods()).waiting === 1 && (await mods()).loaded);
    st = await mods();
    const one = (await p.probe()).waiting;
    check('what waits for leave is listed by the name of its note and by what it makes: each block can be looked at, and let run by itself; a note that calls on what waits says how it is let run', !none && /⋯ → run the modules/.test(waits) && !/\{\{hello/.test(waits) && pr.waiting === 2 && !!pr.run_all_btn && rows.join('|') === 'module · Pixels: pixels|run|module · Hello: hello|run|all of them (2)' && looked === 2 && st.waiting === 1 && one === 1 &&
      st.reg.block.includes('pixels') && !st.reg.macro.includes('hello'), JSON.stringify([pr.waiting, rows, looked, st.waiting, st.reg, waits.slice(0, 300)]));

    // -- a fenced block named after what a module draws is drawn; a click is the module's to answer, and what it says is written between the fences
    await p.key('Escape');
    await settle();
    await until(async () => !!(await widget('pixels')));
    const drawn = await widget('pixels');
    const shown = (await painted()).map((t) => t[0]).join(' ');
    await p.click(drawn.at[0] + 7, drawn.at[1] + 7);
    await until(async () => (await textOf(8)).includes(`${F}pixels\n##.\n###\n${F}`));
    const clicked = await textOf(8);
    await p.key('z', CTRL);
    await settle();
    const undone = await textOf(8);
    check('a block that a module draws is a picture of its text; a click changes the text between its fences, and can be taken back', !!drawn && drawn.fence && drawn.args === '.#.\n###' && Math.abs((drawn.at[2] - drawn.at[0]) / (drawn.at[3] - drawn.at[1]) - 1.5) < 0.05 &&
      !/\.#\./.test(shown) && /under it/.test(shown) && clicked.includes(`${F}pixels\n##.\n###\n${F}\nunder it`) && undone.includes(`${F}pixels\n.#.\n###\n${F}`), JSON.stringify([drawn, clicked.slice(-40), undone.slice(-40)]));
    await menu('run_modules_btn');
    await p.click(...(await p.probe()).run_all_btn);
    await until(async () => (await mods()).waiting === 0 && (await mods()).loaded && /hello you/.test((await painted()).map((t) => t[0]).join(' ')));
    st = await mods();
    pr = await p.probe();
    check('… and all that waits can be let run at once', st.waiting === 0 && st.reg.macro.includes('hello') && !pr.run_all_btn && /hello you/.test((await painted()).map((t) => t[0]).join(' ')), JSON.stringify([st.waiting, st.reg.macro]));

    // -- a board: a column for each tag; a thing goes next door by its arrows, and anywhere by being carried there
    let words = (await painted()).map((t) => t[0]).join(' ');
    const set = /todo · 2/.test(words) && /doing · 1/.test(words) && /done · 1/.test(words);
    await p.click(...(await at('»')));
    await settle();
    const stepped = await textOf(1);
    await p.key('z', CTRL);
    await settle();
    const stood = await p.loc('Work');
    const card = await at('book the room', 1), done = await at('done · 1');
    await p.drag([card, [card[0] + 6, card[1] + 3], [(card[0] + done[0]) / 2, card[1] + 12], [done[0] + 10, card[1] + 16], [done[0] + 12, card[1] + 18]]);
    await settle();
    const carried = await textOf(1);
    words = (await painted()).map((t) => t[0]).join(' ');
    const place = await p.loc('Work');
    await p.key('z', CTRL);
    await settle();
    const back = await textOf(1);
    check('a board sets things in columns by their tags; an arrow moves one next door, and carried to another column it belongs there', set && stepped.includes('write the report #doing') && carried.includes('book the room #done') && carried.includes('write the report #todo') &&
      /done · 2/.test(words) && Math.abs(place[0] - stood[0]) < 1 && Math.abs(place[1] - stood[1]) < 1 && back.includes('book the room #doing'), JSON.stringify([set, stepped.slice(0, 90), carried.slice(0, 120), place]));

    // -- the die is rolled: for any note, or for one of those a filter finds
    const landed = [];
    for (let i = 0; i < 6; i++) { await p.click(...(await at('🎲 #idea'))); await p.settle(); landed.push((await p.probe()).recent[0]); }
    const anywhere = [];
    for (let i = 0; i < 5; i++) { await p.key('x'); await p.settle(); anywhere.push((await p.probe()).recent[0]); }
    const offered = await menu('roll_btn');
    await p.settle();
    const order = (await painted()).map((t) => t[0]).filter((t) => /^Idea (one|two|three)/.test(t)).slice(-3).join('|');
    check('the die lands on one of the things a filter finds - not twice running on the same - or on any note', landed.every((id) => [4, 5, 6].includes(id)) && new Set(landed).size === 3 && landed.every((id, i) => i === 0 || id !== landed[i - 1]) &&
      anywhere.every((id, i) => id >= 1 && id <= 8 && (i === 0 || id !== anywhere[i - 1])) && new Set(anywhere).size >= 3 && offered && order.split('|').sort().join('|') === 'Idea one #idea|Idea three #idea|Idea two #idea', JSON.stringify([landed, anywhere, offered, order]));

    // -- a note that is chosen goes out by itself, as the file it is - and comes in again on the sheet in view, where its program waits
    await p.eval(`(() => { window.__down = [];
      HTMLAnchorElement.prototype.click = function () { if (this.download) fetch(this.href).then((r) => r.text()).then((b) => window.__down.push([this.download, b])); }; })()`);
    await p.key('Home');
    await p.settle();
    const hello = await p.loc('Hello');
    await p.key('l');
    await p.drag([[hello[0] - 14, hello[1] - 12], [hello[0] + hello[2] + 14, hello[1] - 12], [hello[0] + hello[2] + 14, hello[1] + hello[3] + 12], [hello[0] - 14, hello[1] + hello[3] + 12], [hello[0] - 14, hello[1] - 10]]);
    await settle();
    const chosen = (await p.probe()).sel.blocks;
    await menu('export_md_btn');
    await until(() => p.eval('window.__down.length === 1'));
    const file = await p.eval('window.__down[0]');
    await p.key('w');
    await p.key('Escape');
    await settle();
    check('a note that is chosen goes out by itself, as a file of Markdown', chosen === 1 && !!file && file[0] === 'Hello.md' && file[1].trim() === (await textOf(3)).trim(), JSON.stringify([chosen, file]));

    // -- the versions kept by saving, as a film: one on, one back, all in a row, and played
    const saveIt = async () => { await p.eval('kubushka.save()'); for (let i = 0; i < 80; i++) { await sleep(100); if (!(await p.eval('kubushka.ex.touched()'))) break; } await p.tick(2); };
    const write = async (x, y, t) => { await p.click(x, y); await settle(); await p.type(t); await p.key('Escape'); await settle(); };
    await saveIt();
    await write(330, 330, '# Second act');
    await saveIt();
    await write(330, 400, '# Third act');
    await saveIt();
    await write(330, 470, '# Fourth act');
    await saveIt();
    await write(330, 740, '# Not yet saved');
    const now = await p.probe();
    const shows = async (at, blocks) => { await until(async () => { const q = await p.probe(); return !!q.film && q.film.here && q.film.at === at && q.blocks === blocks; }, 5000); await p.tick(2); };
    await p.key('y');
    await until(async () => !!(await p.probe()).version_btn);
    await p.click(...(await p.probe()).version_btn);
    await until(async () => (await p.probe()).looking);
    await shows(3, now.blocks - 2);
    let f = await p.probe();
    const latest = [f.film.at, f.film.n, f.blocks, Math.abs(f.k - now.k) < 1e-6 && f.base === now.base];
    await p.click(...f.film_back_btn);
    await shows(2, now.blocks - 3);
    f = await p.probe();
    const middle = [f.film.at, f.blocks, !!(await p.loc('Second act')), !!(await p.loc('Third act'))];
    await p.click(...f.film_first_btn);
    await shows(0, now.blocks - 4);
    f = await p.probe();
    const first = [f.film.at, f.blocks, Math.abs(f.k - now.k) < 1e-6 && f.base === now.base];
    await p.eval('kubushka.mirror()');
    const names = await p.eval(`[...document.querySelectorAll('#mirror button')].map((b) => b.textContent)`);
    await p.click(...f.film_play_btn);
    await p.tick();
    const running = (await p.probe()).film.playing;
    const seen = new Set();
    await until(async () => { const q = await p.probe(); if (q.film.here) seen.add(q.film.at + ':' + q.blocks); return q.film.at === 3 && q.film.here && !q.film.playing; }, 9000);
    f = await p.probe();
    const played = [f.film.at, f.film.playing, f.blocks, [...seen].join(' ')];
    // (a pointer drawn along the row shows each version it comes over)
    const tick0 = f.film_first_btn;
    await p.drag([[tick0[0] + 60, tick0[1]], [tick0[0] + 40, tick0[1]], [tick0[0] + 20, tick0[1]], [tick0[0] + 2, tick0[1]]]);
    await shows(0, now.blocks - 4);
    const drawnTo = (await p.probe()).film.at;
    await p.click(...(await p.probe()).film_on_btn);
    await shows(1, now.blocks - 4);
    await p.click(...(await p.probe()).film_on_btn);
    await shows(2, now.blocks - 3);
    await p.click(...(await p.probe()).restore_btn);
    await settle();
    const kept = await p.probe();
    await p.key('z', CTRL);
    await settle();
    const again = await p.probe();
    check('the versions are a film: one back, the first, all of them played, a pointer drawn along them - and the one wanted is taken back', latest.join() === [3, 4, now.blocks - 2, true].join() &&
      middle.join() === [2, now.blocks - 3, true, false].join() && first.join() === [0, now.blocks - 4, true].join() && ['earlier', 'play', 'later'].every((n) => names.includes(n)) &&
      running && played.join() === [3, false, now.blocks - 2, `0:${now.blocks - 4} 1:${now.blocks - 4} 2:${now.blocks - 3} 3:${now.blocks - 2}`].join() && drawnTo === 0 && !kept.looking && !kept.film && kept.blocks === now.blocks - 3 &&
      !!(await p.loc('Not yet saved')) && again.blocks === now.blocks && p.logs.length === 0,
      JSON.stringify([latest, middle, first, running, played, drawnTo, kept.blocks, again.blocks, now.blocks, names.filter((n) => /earl|lat|pla/.test(n)), p.logs]));
    await p.close();

    // -- the file that went out comes into another notebook: onto the sheet in view, and there its program waits to be let run
    p = await launch(origin + '/kubushka.html?lang=en', { width: 1400, height: 900 });
    await until(async () => (await mods()).loaded);
    const before = await p.probe();
    const sheet = (await p.eval('kubushka.mirror()')).notes;
    await p.eval(`kubushka.importFiles([new File([${JSON.stringify(file[1])}], 'Hello.md')])`);
    await p.settle();
    await until(async () => (await mods()).waiting === 1);
    const came = await p.probe();
    const onSheet = (await p.eval('kubushka.mirror()')).notes;
    await menu('run_modules_btn');
    await p.click(...(await p.probe()).run_one_btn);
    await until(async () => (await mods()).waiting === 0 && /hello you/.test((await painted()).map((t) => t[0]).join(' ')));
    st = await mods();
    check('… and comes into another notebook on the sheet in view, where its program waits until it is let run', came.blocks === before.blocks + 1 && came.dice === before.dice && onSheet === sheet + 1 && came.waiting === 1 && st.waiting === 0 && st.reg.macro.includes('hello') && p.logs.length === 0,
      JSON.stringify([came.blocks - before.blocks, came.dice - before.dice, sheet, onSheet, came.waiting, st.waiting, p.logs]));
    await p.close();

    // -- on a phone: all of it by touch alone
    p = await launch(origin + '/more.html?lang=en', { width: 412, height: 915, phone: true });
    await p.settle();
    const tapMenu = async (which) => { const b = await p.under(async () => (await p.probe())[which], 'tap'); if (b) { await p.tap(...b); await settle(); } return b; };
    const leave = await tapMenu('run_modules_btn');
    pr = await p.probe();
    const reach = [pr.run_all_btn, pr.run_one_btn, pr.see_module_btn].every((b) => !!b && b[0] > 0 && b[0] < 412 && b[1] > 0 && b[1] < 915);
    await p.tap(...pr.run_all_btn);
    await until(async () => (await mods()).waiting === 0 && (await mods()).loaded);
    await settle();
    // a card: a finger that rests on it takes hold of it; a tap on its arrow moves it too
    const finger = await at('book the room', 1), col = await at('done · 1');
    await p.swipe([finger, [finger[0] + 4, finger[1] + 2], [(finger[0] + col[0]) / 2, finger[1] + 8], [col[0] + 6, finger[1] + 12]], 700);
    await settle();
    const byFinger = await textOf(1);
    const arrow = await at('»');
    await p.tap(arrow[0], arrow[1] - 2);
    await settle();
    const byTap = await textOf(1);
    // the die
    const roll = await tapMenu('roll_btn');
    await p.settle();
    const rolled = (await p.probe()).recent.length;
    check('on a phone: what waits is let run, a card goes where a resting finger carries it or its arrow sends it, and the die is rolled - by touch alone', !!leave && reach && byFinger.includes('book the room #done') && /(write the report|call Ada) #doing/.test(byTap) && !!roll && rolled >= 1 && p.logs.length === 0,
      JSON.stringify([!!leave, reach, byFinger.slice(0, 120), byTap.slice(0, 120), !!roll, rolled, p.logs]));
    await p.close();

    // (and the film of versions on a phone: the buttons and the row are within reach of a finger)
    p = await launch(origin + '/dav/more.html?lang=en', { width: 412, height: 915, phone: true });
    await p.settle();
    await tapMenu('history_btn');
    await until(async () => !!(await p.probe()).version_btn);
    await p.tap(...(await p.probe()).version_btn);
    await until(async () => (await p.probe()).looking);
    await settle();
    f = await p.probe();
    const within = [f.film_back_btn, f.film_on_btn, f.film_play_btn, f.film_first_btn, f.restore_btn, f.look_end_btn].every((b) => !!b && b[0] > 8 && b[0] < 404 && b[1] > 8 && b[1] < 300);
    await p.tap(...f.film_first_btn);
    await until(async () => (await p.probe()).film.at === 0 && (await p.probe()).film.here);
    await p.tick(2);
    const tapped = (await p.probe()).film.at;
    await p.tap(...(await p.probe()).film_on_btn);
    await until(async () => (await p.probe()).film.at === 1 && (await p.probe()).film.here);
    await p.tick(2);
    const stepped2 = (await p.probe()).film.at;
    await p.tap(...(await p.probe()).look_end_btn);
    await settle();
    check('on a phone the film of versions is worked by taps', f.film.n === 4 && within && tapped === 0 && stepped2 === 1 && !(await p.probe()).looking && p.logs.length === 0, JSON.stringify([f.film, within, tapped, stepped2, p.logs]));
    await p.close();
  }
  // the kitchen, an example that cooks - and how a notebook works, put out of sight
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const until = async (f, ms = 5000) => { for (let i = 0; i < ms / 100; i++) { if (await f()) return true; await sleep(100); await p.tick(); } return false; };
    const mods = () => p.eval('kubushka.modules()');
    const texts = async () => JSON.parse(await p.eval('kubushka.notes()')).dice.flatMap((d) => (d.f || []).flatMap((f) => (f && f.b) || [])).map((b) => [b[0], b[5]]);
    const noteWith = async (words) => ((await texts()).find((b) => b[1].includes(words)) || [0, ''])[1];
    const painted = () => p.eval(`(() => {
      const told = [], was = CanvasRenderingContext2D.prototype.fillText;
      CanvasRenderingContext2D.prototype.fillText = function (t, x, y) { const m = this.getTransform(); told.push([String(t), m.a * x + m.c * y + m.e, m.b * x + m.d * y + m.f]); return was.apply(this, arguments); };
      kubushka.ex.layers(0);
      for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1);
      kubushka.ex.layers(1);
      CanvasRenderingContext2D.prototype.fillText = was;
      return told;
    })()`);
    const words = async () => (await painted()).map((t) => t[0]).join(' ');
    const at = async (word, nth = 0) => { const h = (await painted()).filter((t) => t[0].includes(word))[nth]; return h ? [h[1] + 4, h[2] - 4] : null; };
    const widget = async (name, args = '') => { await p.eval('kubushka.ex.layers(0)'); await p.tick(2); const w = (await p.eval('kubushka.widgets()')).filter((x) => x.name === name && x.args.startsWith(args)).pop(); await p.eval('kubushka.ex.layers(1)'); await p.tick(); return w; };
    // a button by what it says - as a screen reader finds it
    const button = (label) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.includes(${JSON.stringify(label)})); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    const press = async (label, tap) => { const b = await p.under(() => button(label), tap ? 'tap' : 'click'); if (b) { await (tap ? p.tap : p.click)(...b); await settle(); } return !!b; };
    // (the list of what is quick, as it is said to a reader who cannot see it)
    const quick = () => p.eval(`(kubushka.mirror(), [...document.querySelectorAll('#mirror article')].map((a) => a.textContent).find((t) => t.includes('half an hour')) || '')`);
    // back to the first sheet, from wherever a link has led
    const cover = async () => { for (let i = 0; i < 5 && !/What shall we cook/.test(await words()); i++) { await p.key('b'); await p.settle(); } };
    const kitchen = readFileSync(join(root, 'tests/kitchen/notes.json'), 'utf8').replace(/<\//g, '<\\/');
    pages.set('/dav/kitchen.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + kitchen + b)));
    p = await launch(origin + '/dav/kitchen.html', { width: 1400, height: 900 });
    await p.settle();

    // -- its program is its own, written in it: it waits for leave, and then the kitchen works
    const first = await p.probe();
    await press('run the modules');
    await p.click(...(await p.probe()).run_all_btn);
    await until(async () => (await mods()).waiting === 0 && (await mods()).loaded && /Pancakes/.test(await quick()) && !/Roast/.test(await quick()));
    let st = await mods();
    let w = await quick();
    check('the kitchen brings its own program: once let run, it has a macro, widgets, a filter, a sum, a command and a way out', first.waiting === 3 &&
      ['q', 'bill'].every((n) => st.reg.macro.includes(n)) && ['eaters', 'timer'].every((n) => st.reg.widget.includes(n)) && st.reg.filter.includes('ready-in') && st.reg.command[0] === 'Onto the shopping list' && st.reg.exporter[0] === 'Shopping list for the phone' &&
      st.blocks.every((b) => b.go && !b.error) && /Pancakes/.test(w) && /Tomato soup/.test(w) && /Garlic spaghetti/.test(w) && /Fried rice/.test(w) && !/Roast vegetables/.test(w) && !/Lentil dal/.test(w) && p.logs.length === 0,
      JSON.stringify([w, first.waiting, st.reg, st.blocks.map((b) => b.error), p.logs]));

    // -- quantities follow the number of eaters: the counter is a widget whose number stands in its note
    const recipe = async () => { await cover(); await p.click(...(await at('Pancakes'))); await p.settle(); await until(async () => /flour/.test(await words())); return words(); };
    const four = await recipe();
    await cover();
    let c = await widget('eaters');
    for (let i = 0; i < 2; i++) { await p.click(c.at[2] - 8, (c.at[1] + c.at[3]) / 2); await until(async () => (await noteWith('#eaters')).includes(`{{eaters: ${5 + i}}}`)); await settle(); }
    const counted = await noteWith('#eaters');
    const six = await recipe();
    check('a recipe is written for four; with six at the table every quantity is half as much again', /250 g/.test(four) && /500 ml/.test(four) && /\b3\b eggs/.test(four.replace(/\s+/g, ' ')) && counted.includes('{{eaters: 6}}') && /375 g/.test(six) && /750 ml/.test(six) && /4\.5/.test(six) && !/\{\{q:/.test(six),
      JSON.stringify([four.slice(0, 200), counted, six.slice(0, 200)]));

    // -- a timer: a tap starts it - when it ends is written into the note -, another stops it
    let t = await widget('timer', '10 min');
    await p.click((t.at[0] + t.at[2]) / 2, (t.at[1] + t.at[3]) / 2);
    await until(async () => /\{\{timer: 10 min @\d+\}\}/.test(await noteWith('# Pancakes')));
    const running = await noteWith('# Pancakes');
    const ends = +(/@(\d+)/.exec(running) || [0, 0])[1] - Date.now() / 1000;
    await settle();
    t = await widget('timer', '10 min @');
    await p.click((t.at[0] + t.at[2]) / 2, (t.at[1] + t.at[3]) / 2);
    await until(async () => /\{\{timer: 10 min\}\}/.test(await noteWith('# Pancakes')));
    const stopped = await noteWith('# Pancakes');
    check('a timer in a recipe counts down from a tap, and stops at another', ends > 590 && ends < 605 && stopped.includes('{{timer: 10 min}}') && !stopped.includes('@'), JSON.stringify([ends, running.slice(-120)]));

    // -- with the recipe in hand, a command writes what it needs onto the shopping list; the bill adds up; and the list goes out as a file
    await p.click(...(await at('Thin ones')));
    await settle();
    const offered = await press('Onto the shopping list');
    await until(async () => (await noteWith('# Shopping list')).includes('(Pancakes)'));
    const list = await noteWith('# Shopping list');
    await p.key('Escape');
    await settle();
    await cover();
    await p.click(...(await at('Shopping list')));
    await p.settle();
    await until(async () => /6\.35\s+€/.test(await words()));
    const bill = await words();
    await p.eval(`(() => { window.__down = [];
      HTMLAnchorElement.prototype.click = function () { if (this.download) fetch(this.href).then((r) => r.text()).then((b) => window.__down.push([this.download, b])); }; })()`);
    const out = await press('Shopping list for the phone');
    await until(() => p.eval('window.__down.length === 1'));
    const file = (await p.eval('window.__down[0]')) || ['', ''];
    check('what a recipe needs goes onto the shopping list, for as many as eat; the bill adds up what is priced; the open things go out as a file', offered && list.includes('- [ ] 375 g flour (Pancakes)') && list.includes('- [ ] 4.5 eggs (Pancakes)') && list.includes('- [ ] 750 ml milk (Pancakes)') &&
      /6\.35\s+€/.test(bill) && out && /\.txt$/.test(file[0]) && file[1].includes('☐ 1 l milk 1.15 €') && file[1].includes('☐ 375 g flour (Pancakes)') && !/coffee/.test(file[1]) && p.logs.length === 0,
      JSON.stringify([offered, list, bill.slice(0, 300), out, file, p.logs]));

    // -- the week is a board of days: a recipe is carried to its day, and its note says so
    await cover();
    await p.click(...(await at('This week')));
    await p.settle();
    await until(async () => /later · 2/.test(await words()));
    const card = await at('Fried rice'), day = await at('tue');
    await p.drag([card, [card[0] + 5, card[1] + 3], [(card[0] + day[0]) / 2, card[1] + 10], [day[0] + 4, card[1] + 14], [day[0] + 5, card[1] + 15]]);
    await until(async () => (await noteWith('# Fried rice')).includes('#recipe #tue'));
    const planned = (await noteWith('# Fried rice')).split('\n')[2];
    w = await words();
    check('the week is a board of days: a recipe carried to a day is tagged with it', planned === 'serves: 4 · time: 20 min · #recipe #tue' && /tue · 1/.test(w) && /later · 1/.test(w), JSON.stringify([planned, w.slice(0, 300)]));

    // -- how it works goes out of sight: the sheets tagged so are empty, the program on them runs on, and the file keeps it so
    const shown = await p.probe();
    const hid = await press('hide how it works');
    const hidden = await p.probe();
    st = await mods();
    await cover();
    c = await widget('eaters');
    await p.click(c.at[0] + 8, (c.at[1] + c.at[3]) / 2);
    await until(async () => (await noteWith('#eaters')).includes('{{eaters: 5}}'));
    await settle();
    const five = await recipe();
    await cover();
    await p.eval('kubushka.save()');
    for (let i = 0; i < 80; i++) { await sleep(100); if (!(await p.eval('kubushka.ex.touched()'))) break; }
    await p.close();
    p = await launch(origin + '/dav/kitchen.html', { width: 1400, height: 900 });
    await p.settle();
    // (another browser: what is out of sight waits for leave like the rest, and is given it)
    await until(async () => (await mods()).loaded);
    const again = await p.probe();
    await press('run the modules');
    await p.click(...(await p.probe()).run_all_btn);
    await until(async () => (await mods()).waiting === 0 && (await mods()).loaded);
    const kept = await mods();
    const gone = await p.loc('How this kitchen works');
    const menu = await press('show how it works');
    const back = await p.probe();
    const there = await p.loc('How this kitchen works');
    await p.key('z', CTRL);
    await settle();
    const undone = await p.probe();
    check('how a notebook works is put out of sight - and stays so in the file - while its program runs on; it comes back when asked, and that can be undone', hid && !shown.plain && hidden.plain && hidden.aside === 4 && hidden.blocks === shown.blocks - 4 &&
      st.waiting === 0 && st.reg.macro.includes('q') && /315 g/.test(five) && again.plain && again.aside === 4 && again.blocks === shown.blocks - 4 && again.waiting === 3 && kept.waiting === 0 && kept.reg.widget.includes('timer') && !gone &&
      menu && !back.plain && back.aside === 0 && back.blocks === shown.blocks && !!there && undone.plain && undone.aside === 4 && p.logs.length === 0,
      JSON.stringify([hid, [shown.blocks, hidden.blocks, hidden.aside, hidden.plain], st.waiting, /315 g/.test(five), [again.plain, again.aside, again.blocks], kept.waiting, !!gone, menu, [back.plain, back.aside, back.blocks], !!there, [undone.plain, undone.aside], p.logs]));
    await p.close();

    // -- a fresh notebook without its account of itself: an empty one, in whatever language; the question mark brings it all back
    p = await launch(origin + '/kubushka.html?lang=en', { width: 1400, height: 900 });
    await p.settle();
    await until(async () => (await mods()).loaded);
    const full = await p.probe();
    await press('hide how it works');
    const bare = await p.probe();
    const still = await mods();
    await p.click(...(await button('English')));
    await settle();
    await p.click(...(await p.probe()).langs.de);
    await p.settle();
    const german = await p.probe();
    const sayIt = await button('Erklärungen einblenden');
    await p.click(...(await button('?')));
    await p.tick(3);
    const helped = await p.probe();
    await p.click(...helped.notes_btn);
    await p.settle();
    const told = await p.probe();
    const inGerman = (await texts()).filter((b) => /Würfel/.test(b[1])).length;
    check('a fresh notebook can begin empty: its first notes and its source are out of sight in whatever language, and the card under the question mark brings them back', helped.helping === 0 && helped.plain && !full.plain && full.blocks > 200 && bare.plain && bare.blocks === 0 && bare.strokes === 0 && bare.aside === full.blocks &&
      still.reg.macro.includes('stars') && still.waiting === 0 && german.plain && german.blocks === 0 && german.aside === full.blocks && !sayIt === true && !told.plain && told.aside === 0 && told.blocks === full.blocks && inGerman > 3 && p.logs.length === 0,
      JSON.stringify([[full.blocks, full.strokes], [bare.plain, bare.blocks, bare.strokes, bare.aside], still.waiting, [german.plain, german.blocks, german.aside], !!sayIt, [told.plain, told.aside, told.blocks], inGerman, p.logs]));

    // -- the dice that hold nothing but how it works go out of sight with it
    // (first into the die of sheet six, where the source lies: whoever stands there when it goes is brought out)
    const turnTo = async (f) => {
      const keys = ['ArrowRight', 'ArrowRight', 'ArrowRight', 'ArrowDown'];
      for (let i = 0; i < 16 && (await p.probe()).front[1] !== f; i++) { await p.key(keys[i % 4], CTRL); await p.settle(); }
      return (await p.probe()).front;
    };
    const into = async () => { for (let i = 0; i < 9; i++) await p.wheel(700, 450, -40, CTRL); await p.settle(); return p.probe(); };
    const outOf = async () => { for (let i = 0; i < 9; i++) await p.wheel(700, 450, 40, CTRL); await p.settle(); return p.probe(); };
    const sixth = await turnTo(5);
    const shelf = await into();
    await press('Erklärungen ausblenden');
    await p.settle();
    const outW = await p.probe();
    // (its well is closed now: no way in, and what is written over it is written on the sheet - while the well of another sheet takes a die as ever)
    const shut = await into();
    await p.click(700, 450);
    await p.type('not here');
    const onLid = (await p.probe()).edit;
    await p.key('Escape');
    await p.settle();
    const lid = await p.probe();
    const second = await turnTo(1);
    const other = await into();
    const otherOut = await outOf();
    // (shown again, the die of sheet six is there to go into as before)
    await press('Erklärungen einblenden');
    await p.settle();
    await turnTo(5);
    const open = await into();
    check('the dice that hold nothing but how a notebook works go out of sight with it: whoever stands in one is brought out to the sheet it lies in, and its well is closed - no way in, and what is written over it lies on the sheet - while other wells take a die as ever; shown again, it is there as before',
      sixth[0] === 0 && sixth[1] === 5 && shelf.base !== 0 && outW.plain && outW.base === 0 && outW.front[0] === 0 && outW.front[1] === 5 && shut.base === 0 && lid.blocks === 1 && !lid.edit && onLid && onLid.die === 0 && onLid.face === 5 &&
      second[0] === 0 && second[1] === 1 && other.base !== 0 && other.base !== shelf.base && otherOut.base === 0 && !open.plain && open.base === shelf.base && p.logs.length === 0,
      JSON.stringify([sixth, shelf.base, [outW.plain, outW.base, outW.front], shut.base, [lid.blocks, !!lid.edit, onLid && [onLid.die, onLid.face]], second, other.base, otherOut.base, [open.plain, open.base], p.logs]));
    await p.close();

    // -- on a phone: the counter, and out of sight and back, by touch alone
    p = await launch(origin + '/dav/kitchen.html', { width: 412, height: 915, phone: true });
    await p.settle();
    await until(async () => (await mods()).loaded);
    await press('run the modules', true);
    await p.tap(...(await p.probe()).run_all_btn);
    await until(async () => (await mods()).waiting === 0 && (await mods()).loaded);
    await settle();
    const was = await p.probe();
    const offer = was.plain ? 'show how it works' : 'hide how it works';
    const tapped = await press(offer, true);
    const then = await p.probe();
    await press(then.plain ? 'show how it works' : 'hide how it works', true);
    const last = await p.probe();
    c = await widget('eaters');
    const n0 = +(/\{\{eaters: (\d+)/.exec(await noteWith('#eaters')) || [0, 0])[1];
    // (a frame of the browser's own, as a window that is looked at has them all the time: the
    // widgets that were drawn anew when the sheets came back are then where the page takes them to be)
    await p.send('Page.captureScreenshot', { format: 'png' });
    await settle();
    // (the first tap brings the small note close; the counter is where the next frame of the browser puts it)
    await p.reach(async () => { await p.send('Page.captureScreenshot', { format: 'png' }); await settle(); c = await widget('eaters'); return [c.at[2] - 6, (c.at[1] + c.at[3]) / 2]; });
    await until(async () => (await noteWith('#eaters')).includes(`{{eaters: ${n0 + 1}}}`));
    const n1 = +(/\{\{eaters: (\d+)/.exec(await noteWith('#eaters')) || [0, 0])[1];
    check('on a phone the kitchen is worked by touch: how it works goes out of sight and comes back, and the counter counts', tapped && then.plain !== was.plain && last.plain === was.plain && Math.abs(then.aside - was.aside) === 4 && n1 === n0 + 1 && p.logs.length === 0,
      JSON.stringify([tapped, was.plain, then.plain, last.plain, then.aside, was.aside, n0, n1, p.logs]));
    await p.close();

    // -- what a macro makes of a note it looked up goes with that note: also where the note is as long as before, and the call in it stands where it stood
    {
      const F = '```', src = `kubushka.widget('lamp', (w, g) => { g.size(120, 40); g.rect(0, 0, 120, 40, { fill: w === 'red' ? '#a33' : '#3a3' }); }, (w) => (w === 'red' ? 'sky' : 'red'));
kubushka.macro('burns', async (args, ctx) => 'it burns ' + /lamp: (\\w+)/.exec((await kubushka.note(ctx.block)).text)[1]);
kubushka.macro('yonder', async () => 'yonder it is ' + /lamp: (\\w+)/.exec((await kubushka.note(1)).text)[1]);`;
      const lamps = { v: 1, stamp: '', rev: 5, lang: 'en', next: 10, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [{ b: [
        [1, 0.05, 0.05, 0.4, 0.02, '# Lamp\n{{lamp: red}}\n\n{{burns}}'],
        [2, 0.55, 0.05, 0.4, 0.02, '# Window\n{{yonder}}'],
        [3, 0.05, 0.6, 0.9, 0.012, `# Wires\n${F}module\n${src}\n${F}`],
      ] }, {}, {}, {}, {}, {}] }] };
      pages.set('/dav/lamps.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(lamps) + b)));
      p = await launch(origin + '/dav/lamps.html?lang=en', { width: 1400, height: 900 });
      await p.settle();
      await until(async () => (await mods()).loaded);
      await press('run the modules');
      await p.click(...(await p.probe()).run_all_btn);
      await until(async () => /it burns red/.test(await words()) && /yonder it is red/.test(await words()));
      const before = await words();
      const lamp = await widget('lamp');
      await p.click((lamp.at[0] + lamp.at[2]) / 2, (lamp.at[1] + lamp.at[3]) / 2);
      await until(async () => /it burns sky/.test(await words()) && /yonder it is sky/.test(await words()));
      const after = await words(), note = await noteWith('# Lamp');
      check('a macro that looked up a note by kubushka.note is asked again when that note has changed, in the note itself and in another one, even if it is as long as it was', /it burns red/.test(before) && /yonder it is red/.test(before) && note.includes('{{lamp: sky}}') && /it burns sky/.test(after) && /yonder it is sky/.test(after) && p.logs.length === 0,
        JSON.stringify([before.slice(0, 200), note, after.slice(0, 200), p.logs]));
      await p.close();
    }
  }
  // what a sheet knows of itself: when it was written, and by whom - and lists that ask for it
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const painted = () => p.eval(`(() => {
      const told = [], was = CanvasRenderingContext2D.prototype.fillText;
      CanvasRenderingContext2D.prototype.fillText = function (t, x, y) { told.push(String(t)); return was.apply(this, arguments); };
      kubushka.ex.layers(0);
      for (let i = 0; i < 3; i++) kubushka.ex.frame(performance.now() + 1);
      kubushka.ex.layers(1);
      CanvasRenderingContext2D.prototype.fillText = was;
      return told.join(' ').replace(/\\s+/g, ' ');
    })()`);
    // (what stands between two of the words of the note of lists)
    const between = async (a, b) => { const w = await painted(); const i = w.indexOf(a), j = w.indexOf(b, i + 1); return i < 0 ? '?' : w.slice(i + a.length, j < 0 ? undefined : j).trim(); };
    const known = async () => JSON.parse(await p.eval('kubushka.notes()')).dice[0].f.map((f) => (f && f.m) || null);
    const write = async (x, y, t, tap) => { if (tap) await p.reach(() => [x, y]); else await p.click(x, y); await settle(); await p.type(t); await p.key('Escape'); await settle(); };
    const saveIt = async () => { await p.eval('kubushka.save()'); for (let i = 0; i < 80; i++) { await sleep(100); if (!(await p.eval('kubushka.ex.touched()'))) break; } await p.tick(2); };
    const sheetSaid = () => p.eval(`(kubushka.mirror(), (document.querySelector('#mirror [aria-label]') || { getAttribute: () => '' }).getAttribute('aria-label'))`);
    const DAY = 86400, now = Math.floor(Date.now() / 1000), near = (t) => Math.abs(t - Date.now() / 1000) < 120;
    const lists = '# Lists\ntoday:\n{{list: is:sheet modified:today}}\n\nearlier:\n{{list: is:sheet modified:<today sort:modified}}\n\nlong ago:\n{{list: is:sheet created:<-100}}\n\nmine:\n{{list: is:sheet creator:me}}\n\nof Bo:\n{{list: is:sheet creator:bo}}\n\nthis sheet:\n{{sheet}}\n\nend.';
    const bo = [now - 40 * DAY, now - 3 * DAY, 'Bo Li', 'Bo Li'], cy = [now - 400 * DAY, now - 10 * DAY, 'Cy', 'Bo Li'];
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 10, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] },
      dice: [{ f: [{ b: [[1, 0.05, 0.05, 0.4, 0.02, lists]] }, { m: bo, b: [[2, 0.1, 0.1, 0.4, 0.03, '# Garden\nbeds and seeds']] }, { m: cy, b: [[3, 0.1, 0.1, 0.4, 0.03, '# Shed\ntools']] }, {}, {}, {}] }] };
    pages.set('/dav/meta.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/dav/meta.html?lang=en', { width: 1400, height: 900 });
    await p.settle();

    // -- what the file says of its sheets is read, and opening it changes nothing
    let k = await known();
    let got = [await between('today:', 'earlier:'), await between('earlier:', 'long ago:'), await between('long ago:', 'mine:'), await between('of Bo:', 'this sheet:'), await between('this sheet:', 'end.')];
    check('a notebook says when its sheets were written and by whom, and lists ask for it: changed before today, begun long ago, begun by somebody',
      JSON.stringify(k) === JSON.stringify([null, bo, cy, null, null, null]) && got[0] === '—' && /Garden.*Shed/.test(got[1]) && /Shed/.test(got[2]) && !/Garden/.test(got[2]) && /Garden/.test(got[3]) && !/Shed/.test(got[3]) && got[4] === '—' && p.logs.length === 0,
      JSON.stringify([k, got, p.logs]));

    // -- a sheet written on knows it was changed, and when; of one that was there before, not when it was begun
    await write(1000, 500, 'Fresh words');
    k = await known();
    got = [await between('today:', 'earlier:'), await between('this sheet:', 'end.'), await sheetSaid()];
    check('a sheet that is written on knows it was changed just now - not when it was begun, if nothing was known of that - and says so in a note, in a list and to a reader who cannot see it',
      !!k[0] && k[0][0] === 0 && near(k[0][1]) && k[0][2] === '' && k[0][3] === '' && JSON.stringify(k.slice(1)) === JSON.stringify([bo, cy, null, null, null]) && /Lists/.test(got[0]) && /^modified .*\d/.test(got[1]) && !/created/.test(got[1]) && /sheet 1 · modified .*\d/.test(got[2]),
      JSON.stringify([k, got]));

    // -- who writes says their name once, under the tags of a sheet: this browser keeps it
    await p.click(...(await p.probe()).mark);
    await settle();
    let pr = await p.probe();
    const card = await painted();
    await p.click(...pr.me_btn);
    await settle();
    await p.type('  Ada   L ');
    await p.key('Enter');
    await settle();
    pr = await p.probe();
    const kept = await p.eval('localStorage.getItem("kubushka.me")');
    // a sheet nothing was on: begun now, by them
    for (let i = 0; i < 5 && /Lists|Garden|Shed/.test(await painted()); i++) { await p.key('ArrowRight', CTRL); await p.settle(); }
    await write(500, 300, 'Brand new');
    k = await known();
    const fresh = k.findIndex((m, i) => i > 2 && m);
    await p.key('/');
    await p.type('Lists');
    await p.key('Enter');
    await p.settle();
    got = [await between('mine:', 'of Bo:'), await between('today:', 'earlier:')];
    check('who writes says their name once, where the tags of a sheet are named: a sheet begun then is theirs, and a list finds what is "mine"',
      /modified .*\d/.test(card) && /your name/.test(card) && pr.me === 'Ada L' && kept === 'Ada L' && fresh > 2 && near(k[fresh][0]) && k[fresh][0] === k[fresh][1] && k[fresh][2] === 'Ada L' && k[fresh][3] === 'Ada L' && k[0][3] === '' &&
      /Brand new/.test(got[0]) && !/Lists|Garden/.test(got[0]) && /Lists/.test(got[1]) && /Brand new/.test(got[1]) && p.logs.length === 0,
      JSON.stringify([card.slice(0, 200), pr.me, kept, fresh, k, got, p.logs]));

    // -- undo brings back what was known before; a sheet wiped clean is a new sheet
    const before = JSON.stringify(k), notes = (await p.probe()).blocks;
    // (a click on the paper that writes nothing is no change)
    await p.click(1000, 650);
    await settle();
    await p.key('Escape');
    await settle();
    const clicked = JSON.stringify(await known());
    await write(1000, 650, 'Second thought');
    const changed = await known();
    for (let i = 0; i < 5 && (await p.probe()).blocks > notes; i++) { await p.key('z', CTRL); await settle(); }
    const undone = JSON.stringify(await known());
    check('a click that writes nothing changes nothing; a change says who made it, and undo brings back what was known before', clicked === before && changed[0][3] === 'Ada L' && changed[0][0] === 0 && undone === before, JSON.stringify([clicked, changed, undone]));

    // -- it goes into the file and comes back as it was: opening it, and another language, change nothing
    await saveIt();
    const file = JSON.parse(notesIn(pages.get('/dav/meta.html'))).dice[0].f.map((f) => (f && f.m) || null);
    await p.close();
    p = await launch(origin + '/dav/meta.html?lang=de', { width: 1400, height: 900 });
    await p.settle();
    await p.tick(3);
    const back = await known();
    pr = await p.probe();
    got = [await between('this sheet:', 'end.'), await between('mine:', 'of Bo:'), await sheetSaid()];
    await p.click(...pr.mark);
    await settle();
    const karte = await painted();
    await p.key('Escape');
    await settle();
    check('it is kept in the file and comes back as it was, told in the language of the reader - and a reader who has said no name owns nothing',
      JSON.stringify(file) === before && JSON.stringify(back) === before && pr.me === '' && /^geändert .*\d/.test(got[0]) && got[1] === '—' && /geändert .*\d/.test(got[2]) && /geändert .*\d/.test(karte) && /dein Name/.test(karte) && p.logs.length === 0,
      JSON.stringify([file, back, pr.me, got, karte.slice(0, 200), p.logs]));
    await p.close();

    // -- on a phone: the pips are tapped, the name typed, and what a finger writes is that reader's
    p = await launch(origin + '/dav/meta.html?lang=en', { width: 412, height: 915, phone: true });
    await p.settle();
    // (on a sheet as small as a phone's the note in the corner reaches the pips: their free corner is tapped)
    { const m = (await p.probe()).mark; await p.tap(m[0] - 7, m[1] - 7); }
    await settle();
    pr = await p.probe();
    const small = await painted();
    const fits = !!pr.me_btn && pr.me_btn[0] > 0 && pr.me_btn[0] < 412;
    await p.tap(...(pr.me_btn || [0, 0]));
    await settle();
    await p.type('Bo');
    await p.key('Enter');
    await settle();
    await write(200, 640, 'By thumb', true);
    k = await known();
    pr = await p.probe();
    check('on a phone the pips are tapped, the name is typed, and what a finger writes is that reader\'s', /modified .*\d/.test(small) && fits && pr.me === 'Bo' && k[0][3] === 'Bo' && near(k[0][1]) && k[0][0] === 0 && JSON.stringify(k.slice(1, 3)) === JSON.stringify([bo, cy]) && p.logs.length === 0,
      JSON.stringify([small.slice(0, 160), pr.me_btn, pr.me, k, p.logs]));
    await p.close();
  }
  // beside every note a pen: a click on it writes in the note, wherever a click on the note does something else
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const filled = 'word '.repeat(40).trim();
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 10, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] },
      dice: [{ f: [{ b: [
        [1, 0.08, 0.08, 0.3, 0.03, '# Door\n[[Shed]] [[Shed]] [[Shed]] [[Shed]]'],
        [2, 0.08, 0.3, 0.3, 0.03, '# Shed\n- [ ] a box to tick'],
        [3, 0.55, 0.08, 0.44, 0.02, '# Far\n' + filled],
        [4, 0.08, 0.6, 0.2, 0.02, '# Left\n' + filled],
        [5, 0.285, 0.6, 0.2, 0.02, '# Right\n' + filled],
      ] }, {}, {}, {}, {}, {}] }] };
    pages.set('/pens.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/pens.html?lang=en', { width: 1400, height: 900 });
    await settle();
    const names = ['Door', 'Shed', 'Far', 'Left', 'Right'];
    const boxes = async () => { const o = []; for (const n of names) o.push(await p.loc(n)); return o; };
    const pens = async () => (await p.probe()).pens;
    let pn = await pens(), bx = await boxes();
    const inBox = (q, b) => q[1] > b[0] && q[1] < b[0] + b[2] && q[2] > b[1] && q[2] < b[1] + b[3];
    const far = pn.find((q) => q[0] === 3), left = pn.find((q) => q[0] === 4), door = pn.find((q) => q[0] === 1);
    check('every note has a pen beside it, at a corner that is free: where its last line ends - or, with another note in the way there, on its other side',
      pn.length === 5 && pn.every((q) => bx.every((b) => !inBox(q, b))) && door[1] > bx[0][0] + bx[0][2] && far[1] > bx[2][0] + bx[2][2] && left[1] < bx[3][0] && pn.every((q) => q[1] > 0 && q[1] < 1400 && q[2] > 0 && q[2] < 900),
      JSON.stringify([pn, bx]));
    // a click on the note follows its link; a click on its pen writes in it
    await p.click(bx[0][0] + 30, bx[0][1] + bx[0][3] * 0.75);
    await settle();
    const followed = (await p.probe()).edit;
    await p.click(door[1], door[2]);
    await settle();
    const ed = (await p.probe()).edit;
    const while_ = await pens();
    await p.type(' and on');
    await p.key('Escape');
    await settle();
    const text = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f[0].b.find((b) => b[0] === 1)[5];
    check('a click on a note that is all links follows a link; a click on its pen puts the caret at the end of the note - and the note that is written in has no pen',
      !followed && ed && ed.id === 1 && ed.s === ed.e && ed.s === '# Door\n[[Shed]] [[Shed]] [[Shed]] [[Shed]]'.length && while_.length === 4 && !while_.some((q) => q[0] === 1) && text.endsWith('[[Shed]] and on') && (await pens()).length === 5,
      JSON.stringify([followed, ed, while_, text]));
    // the pens belong to writing: with the drawing pen in hand, and in a talk, there are none
    await p.key('d');
    await settle();
    const drawing = await pens();
    await p.key('w');
    await settle();
    const writing = await pens();
    await p.key('p');
    await settle();
    const talking = await pens();
    await p.key('Escape');
    await settle();
    check('the pens are there while a click would write: not with the drawing pen in hand, and not in a talk', drawing.length === 0 && writing.length === 5 && talking.length === 0 && (await pens()).length === 5, JSON.stringify([drawing.length, writing.length, talking.length]));
    await p.close();
    // by touch: a tap on the pen
    p = await launch(origin + '/pens.html?lang=en', { width: 412, height: 915, phone: true });
    await settle();
    pn = await pens();
    const shed = pn.find((q) => q[0] === 2);
    await p.tap(shed[1], shed[2]);
    await settle();
    const tapped = (await p.probe()).edit;
    check('on a phone, too, every note has its pen, and a tap on it writes in the note', pn.length === 5 && tapped && tapped.id === 2 && tapped.s === '# Shed\n- [ ] a box to tick'.length, JSON.stringify([pn, tapped]));
    await p.close();
  }
  // while a link or a transclusion is written, what there is to link to is offered
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 10, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] },
      dice: [{ f: [{ b: [
        [1, 0.08, 0.08, 0.3, 0.03, '# Garden\nbeds'],
        [2, 0.08, 0.2, 0.3, 0.03, '# Garage\ntools'],
        [3, 0.08, 0.32, 0.3, 0.03, '# Shed\nwood'],
        [4, 0.08, 0.44, 0.3, 0.03, '# Old garden plan\npaper'],
        [5, 0.08, 0.6, 0.36, 0.03, 'see [[Shd]] for more, or [[Gar|the green]]'],
      ] }, {}, {}, {}, {}, {}] }] };
    pages.set('/suggest.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/suggest.html?lang=en', { width: 1400, height: 900 });
    await settle();
    const offered = async () => { await p.tick(2); return (await p.probe()).suggest || null; };
    const written = async () => ((await p.probe()).edit || {}).text;
    await p.click(900, 300);
    await settle();
    await p.type('look at [[');
    const all = await offered();
    await p.type('ga');
    const some = await offered();
    await p.key('ArrowDown');
    const second = await offered();
    await p.key('ArrowUp');
    await p.key('ArrowUp');
    const round = await offered();
    await p.key('ArrowDown');
    await p.key('ArrowDown');
    await p.key('Enter');
    const one = [await written(), (await p.probe()).edit.s, await offered()];
    check('a link that is begun is offered what there is to link to - what begins with the letters written first; the arrows go through the names, Enter writes one out and closes the link',
      all && all.items.join() === 'Garage,Garden,Old garden plan,Shed' && some && some.items.join() === 'Garage,Garden,Old garden plan' && some.pick === 0 && some.at.length === 3 && second.pick === 1 && round.pick === 2 &&
      one[0] === 'look at [[Garden]]' && one[1] === one[0].length && one[2] === null, JSON.stringify([all, some, second, round, one]));
    // a transclusion is a link with a mark before it; Tab writes out as Enter does
    await p.type(' and ![[sh');
    const shed = await offered();
    await p.key('Tab');
    const two = await written();
    // Esc sends the names away, and only them: the note is still written in, and nothing more is offered for this link
    await p.type(' [[g');
    const again = await offered();
    await p.key('Escape');
    const sent = [await offered(), !!(await p.probe()).edit];
    await p.type('a');
    const quiet = await offered();
    // the next link is offered names again: a click on one writes it out
    await p.type(']] [[old');
    const old = await offered();
    await p.click(old.at[0][0], old.at[0][1]);
    await settle();
    const three = [await written(), !!(await p.probe()).edit];
    check('a transclusion is offered names as a link is, and Tab writes one out; Esc sends the names away and leaves the note; a click on a name writes it out',
      shed && shed.items.join() === 'Shed' && two === 'look at [[Garden]] and ![[Shed]]' && again && again.items.length === 3 && sent[0] === null && sent[1] && quiet === null &&
      old && old.items.join() === 'Old garden plan' && three[0] === 'look at [[Garden]] and ![[Shed]] [[ga]] [[Old garden plan]]' && three[1], JSON.stringify([shed, two, again, sent, quiet, old, three]));
    // in code two brackets are two brackets; and a caret that only passes through a link is offered nothing
    await p.type(' `[[ga');
    const inCode = await offered();
    await p.key('Escape');
    await settle();
    const pen = (await p.probe()).pens.find((q) => q[0] === 5);
    await p.click(pen[1], pen[2]);
    await settle();
    // (the page hears where the caret is a moment after the key - a longer one while it keeps its draft)
    const caretAt = async (at) => { for (let i = 0; i < 20 && (await p.probe()).edit.s !== at; i++) await sleep(60); return (await p.probe()).edit.s; };
    for (let i = 0; i < 8; i++) await p.key('ArrowLeft');
    const inLabel = [(await p.probe()).edit.s, await offered()];
    for (let i = 0; i < 4; i++) await p.key('ArrowLeft');
    await p.type('d');
    const gard = await offered();
    await p.key('Enter');
    const kept = await written();
    for (let i = 0; i < 25; i++) await p.key('ArrowLeft');
    const passing = [await caretAt('see [[Sh'.length), await offered()];
    await p.type('e');
    const typed = await offered();
    await p.key('Enter');
    const mended = [await written(), (await p.probe()).edit.s];
    check('in code nothing is offered, nor to a caret that only passes through a link - until something is written there; a name picked in the middle of a link takes the place of the whole name, and leaves what the link says',
      inCode === null && inLabel[1] === null && gard && gard.items.join() === 'Garden,Old garden plan' && kept === 'see [[Shd]] for more, or [[Garden|the green]]' &&
      passing[0] === 'see [[Sh'.length && passing[1] === null && typed && typed.items.join() === 'Shed' && mended[0] === 'see [[Shed]] for more, or [[Garden|the green]]' && mended[1] === 'see [[Shed]]'.length,
      JSON.stringify([inCode, inLabel, gard, kept, passing, typed, mended]));
    // the files of the program are offered when they are asked for: by `$`
    await p.key('End');
    await p.type(' ![[$:/weave');
    const files = await offered();
    check('the files of the program are offered to a name that begins with $', files && files.items.includes('$:/src/bin/weave.rs') && files.items.every((n) => n.startsWith('$:/')), JSON.stringify(files));
    await p.close();
    // by touch: a tap on a name
    p = await launch(origin + '/suggest.html?lang=en', { width: 412, height: 915, phone: true });
    await settle();
    await p.reach(() => [300, 600]);
    await settle();
    await p.type('[[sh');
    const small = await offered();
    await p.tap(small.at[0][0], small.at[0][1]);
    await settle();
    check('on a phone the names stand in the window, and a tap on one writes it out', small && small.items.join() === 'Shed' && small.at[0][0] > 0 && small.at[0][0] < 412 && small.at[0][1] > 0 && small.at[0][1] < 915 && (await written()) === '[[Shed]]',
      JSON.stringify([small, await written()]));
    await p.close();
  }
  // several notes of one name: a link to it shows them all, and the one that is chosen is gone to
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 60, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] },
      dice: [{ f: [{ b: [[1, 0.06, 0.06, 0.3, 0.03, 'go to [[Berlin]] today'], [5, 0.06, 0.3, 0.3, 0.03, '![[Berlin]]'], [6, 0.55, 0.5, 0.3, 0.03, 'or to [[Many]] now'], [7, 0.55, 0.7, 0.3, 0.03, 'or to [[Paris]] alone']] },
        { n: 'Cities', b: [[2, 0.08, 0.08, 0.3, 0.03, '# Berlin\non the Spree'], [8, 0.08, 0.5, 0.3, 0.03, '# Paris\non the Seine']] },
        { t: 'songs', b: [[3, 0.08, 0.08, 0.3, 0.03, '# Berlin\na song by Lou Reed']] },
        { b: [[4, 0.08, 0.08, 0.3, 0.03, '# Trips\nby train\n## Berlin\nin May']] },
        { b: Array.from({ length: 30 }, (_, i) => [20 + i, 0.02 + 0.16 * (i % 6), 0.04 + 0.15 * Math.floor(i / 6), 0.14, 0.012, `# Many\nnumber ${i + 1}`]) }, {}] }] };
    pages.set('/same.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/same.html?lang=en', { width: 1400, height: 900 });
    await settle();
    // (where a word is painted)
    const at = (word, first) => p.eval(`(() => {
      const told = [], was = CanvasRenderingContext2D.prototype.fillText;
      CanvasRenderingContext2D.prototype.fillText = function (t, x, y) { const m = this.getTransform(), r = this.canvas.width / innerWidth, w = this.measureText(t).width / 2; told.push([String(t), (m.a * (x + w) + m.c * y + m.e) / r, (m.b * (x + w) + m.d * y + m.f) / r]); return was.apply(this, arguments); };
      kubushka.ex.layers(0);
      for (let i = 0; i < 2; i++) kubushka.ex.frame(performance.now() + 1);
      kubushka.ex.layers(1);
      CanvasRenderingContext2D.prototype.fillText = was;
      const h = told.filter((t) => t[0].includes(${JSON.stringify(word)})).at(${first ? 0 : -1});
      return h ? [h[1], h[2] - 4] : null;
    })()`);
    const laid = async () => { await p.tick(2); return (await p.probe()).several || null; };
    const front = async () => (await p.probe()).front.slice(0, 2).join();
    const home = async () => { for (let i = 0; i < 4 && (await front()) !== '0,0'; i++) { await p.key('b'); await settle(); } };
    const counts = [(await p.probe()).links, (await p.probe()).dangling];
    // (the link itself; further on, the note it shows below: a click on that is a click on the link it stands for)
    const berlin = await at('Berlin', true);
    await p.click(...berlin);
    const list = await laid();
    await p.key('ArrowDown');
    const down = await laid();
    await p.key('Enter');
    await settle();
    const went = [await front(), (await p.probe()).recent[0], await laid()];
    // the note it did not lead to before says where it is linked from, as the other does
    await home();
    await p.click(...(await at('Berlin')));
    const again = await laid();
    await p.click(...again.at[0]);
    await settle();
    const first = [await front(), (await p.probe()).recent[0]];
    await home();
    await p.click(...(await at('Berlin')));
    await laid();
    await p.key('Escape');
    const sent = [await laid(), await front()];
    await p.click(...(await at('Paris')));
    await settle();
    const alone = [await front(), (await p.probe()).recent[0], await laid()];
    check('a link whose name two notes bear shows both, with where they lie and how they begin, and leads to the one that is chosen - by the arrows or by a click; Esc sends them away, a heading in a third note is not among them, and a name that one note bears leads there at once',
      counts[0] === 4 && counts[1] === 0 && list && list.n === 2 && list.pick === 0 && list.items.length === 2 && /Cities.*on the Spree/.test(list.items[0]) && /#songs.*a song by Lou Reed/.test(list.items[1]) &&
      down.pick === 1 && went[0] === '0,2' && went[1] === 3 && went[2] === null && first.join() === '0,1,2' && sent[0] === null && sent[1] === '0,0' && alone.join() === '0,1,8,' && p.logs.length === 0,
      JSON.stringify([counts, list, down, went, again, first, sent, alone, p.logs]));
    // the search lists both; and the names offered in a link write out the very one that is chosen
    await home();
    await p.key('f');
    await p.type('berlin');
    await p.tick(2);
    const finds = (await p.probe()).finds;
    await p.key('Escape');
    await settle();
    await p.click(900, 180);
    await settle();
    await p.type('[[berl');
    await p.tick(2);
    const offer = (await p.probe()).suggest;
    await p.key('ArrowDown');
    await p.key('Enter');
    const text = (await p.probe()).edit.text;
    await p.key('Enter', CTRL);
    await settle();
    const meant = [await front(), (await p.probe()).recent[0], await laid()];
    check('the search lists the notes of one name one by one, and so do the names offered in a link: what is chosen there is written by its number and leads to that note alone',
      finds && finds.filter((f) => /^Berlin · /.test(Array.isArray(f) ? f[0] : f)).length === 2 && offer && offer.items.length === 2 && offer.items.every((n) => n.startsWith('Berlin · ')) && text === '[[^b3|Berlin]]' && meant.join() === '0,2,3,',
      JSON.stringify([finds, offer, text, meant]));
    // more of them than there is room for come a page at a time
    await home();
    await p.click(...(await at('Many')));
    const many = await laid();
    await p.key('ArrowUp');
    const last = await laid();
    check('of thirty notes of one name as many are shown as there is room for, and the arrows go on to the others', many && many.n === 30 && many.items.length >= 5 && many.items.length < 30 && /number 1$/.test(many.items[0]) && many.at.every((a) => a[1] > 0 && a[1] < 900) &&
      last.pick === 29 && /number 30$/.test(last.items[last.items.length - 1]), JSON.stringify([many, last]));
    await p.close();
    // by touch
    p = await launch(origin + '/same.html?lang=en', { width: 412, height: 915, phone: true });
    await settle();
    await p.reach(() => at('Berlin'));
    let small = await laid();
    if (!small) { await p.tap(...(await at('Berlin'))); await settle(); small = await laid(); }
    if (small) { await p.tap(...small.at[1]); await settle(); }
    const there = [await front(), (await p.probe()).recent[0], await laid()];
    check('on a phone the notes of one name stand in the window, and a tap on one goes there', small && small.items.length === 2 && small.at.every((a) => a[0] > 0 && a[0] < 412 && a[1] > 0 && a[1] < 915) && there.join() === '0,2,3,' && p.logs.length === 0, JSON.stringify([small, there, p.logs]));
    await p.close();
  }
  // what is chosen is sent to another sheet: found by its name, its number, its level
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 60, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] },
      dice: [{ n: 'House', f: [{ b: [[1, 0.1, 0.1, 0.3, 0.03, '# Parcel\nto be sent'], [2, 0.1, 0.5, 0.3, 0.03, 'see [[^b1|it]] and [[Parcel]]']] },
        { n: 'Cities', b: [[3, 0.1, 0.1, 0.3, 0.03, '# Berlin\non the Spree']] }, { t: 'songs', b: [[4, 0.5, 0.5, 0.3, 0.03, '# Refrain\nla la']] }, {}, {}, {}] },
      { p: [0, 0], f: [{ n: 'Cellar', b: [[5, 0.1, 0.1, 0.3, 0.03, '# Jars\nof jam']] }, {}, {}, {}, {}, {}] }] };
    pages.set('/send.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/send.html?lang=en', { width: 1400, height: 900 });
    await settle();
    const now = async () => { await p.tick(2); return p.probe(); };
    // (where a note lies: die, sheet, place and width; and the ink of a sheet)
    const lies = async (id) => { const all = JSON.parse(await p.eval('kubushka.notes()')); for (const [d, die] of all.dice.entries()) for (const [f, face] of die.f.entries()) { const b = (face.b || []).find((x) => x[0] === id); if (b) return [d, f, b[1], b[2], b[3]].join(); } return null; };
    const chosen = async (name) => { const l = await p.loc(name), at = [l[0] + 20, l[1] + l[3] / 3]; for (const [type, buttons] of [['mouseMoved', 0], ['mousePressed', 2], ['mouseReleased', 0]]) await p.send('Input.dispatchMouseEvent', { type, x: at[0], y: at[1], button: type === 'mouseMoved' ? 'none' : 'right', buttons, clickCount: 1 }); return now(); };
    const menu = await chosen('Parcel');
    await p.click(...menu.send_btn);
    const near = (await now()).sends;
    const asked = {};
    const say = async (q) => { await p.eval("document.activeElement.value = ''"); for (let i = 0; i < 30 && (await p.probe()).prompt; i++) await p.key('Backspace'); await p.type(q); };
    for (const q of ['cit', 'song', 'berlin', 'level 1', 'level 0 sheet 4', 'cellar', 'nowhere at all']) {
      await say(q);
      asked[q] = (await now()).sends.items;
    }
    await p.key('Enter');
    const none = (await now()).sends;
    check('a note chosen with the right button can be sent to another sheet: the nearest are offered, and what is typed finds a sheet by its title, its tags, the notes on it, its level and its number',
      near && near.pick === 0 && near.items[0] === 'Cellar · level 1' && near.items.includes('Cities · House · level 0') && near.items.includes('#songs · Refrain · House · level 0') && near.items.includes('sheet 4 · House · level 0') && !near.items.some((n) => n.includes('Parcel')) &&
      asked.cit.join() === 'Cities · House · level 0' && asked.song.join() === '#songs · Refrain · House · level 0' && asked.berlin.join() === 'Cities · House · level 0' && asked['level 1'][0] === 'Cellar · level 1' && asked['level 1'].every((n) => n.endsWith('level 1')) &&
      asked['level 0 sheet 4'].join() === 'sheet 4 · House · level 0' && asked.cellar.join() === 'Cellar · level 1' && asked['nowhere at all'].length === 0 && none && none.items.length === 0, JSON.stringify([menu.send_btn, near, asked, none]));
    // the arrows and Enter
    await say('house');
    const before = (await now()).sends;
    await p.key('ArrowDown');
    const second = (await now()).sends;
    await p.key('ArrowUp');
    await p.key('Enter');
    const after = await now();
    const there = await lies(1);
    const told = [after.toast, after.front.slice(0, 2).join(), after.links, after.dangling];
    await p.key('z', CTRL);
    await now();
    const back = await lies(1);
    check('Enter sends it: the same note lies at a free place there, as wide as it was, the links to it hold, the view stays; and Ctrl+Z brings it back',
      before.pick === 0 && second.pick === 1 && before.items[0] === 'Cities · House · level 0' && /^0,1,/.test(there) && there !== '0,1,0.1,0.1,0.3' && /,0\.3$/.test(there) && told.join() === 'sent to Cities · House · level 0,0,0,2,0' && back === '0,0,0.1,0.1,0.3',
      JSON.stringify([before, second, there, told, back]));
    // by a click
    await p.key('Escape');
    await now();
    const m2 = await chosen('Parcel');
    await p.click(...m2.send_btn);
    const list = (await now()).sends;
    await p.click(...list.at[list.items.indexOf('#songs · Refrain · House · level 0')]);
    await now();
    const clicked = await lies(1);
    check('a click on one of the sheets sends it there - to the very place it had, where that is free', clicked === '0,2,0.1,0.1,0.3' && p.logs.length === 0, JSON.stringify([list, clicked, p.logs]));
    await p.close();
    // a loop around two notes, the arrow between them and half of a drawing; another arrow leads to a note outside
    const line = (id, g, x, y, a = 0, b = 0) => [id, g, x, y, 0.001, 0.003, [0, 0, 128, 10, 4, 128, 20, 0, 128], 0, a, b];
    const drawn = { ...store, sk: [], dice: [{ f: [{ b: [[1, 0.1, 0.1, 0.2, 0.03, '# One'], [2, 0.1, 0.3, 0.2, 0.03, '# Two'], [3, 0.7, 0.7, 0.2, 0.03, '# Three']],
      s: [line(10, 0, 0.1, 0.2, 1, 2), line(11, 0, 0.3, 0.3, 2, 3), line(12, 20, 0.3, 0.12), line(13, 20, 0.7, 0.3)] }, {}, {}, {}, {}, {}] }] };
    pages.set('/send.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(drawn) + b)));
    p = await launch(origin + '/send.html?lang=en', { width: 1400, height: 900 });
    await settle();
    const one = await p.loc('One'), two = await p.loc('Two');
    const [x0, y0, x1, y1] = [one[0] - 30, one[1] - 25, one[0] + 330, two[1] + two[3] + 25];
    const way = [[x0, y0]];
    for (const [x, y] of [[x1, y0], [x1, y1], [x0, y1], [x0, y0 + 4]]) { const [a, b] = way[way.length - 1]; for (let i = 1; i <= 6; i++) way.push([a + (x - a) * i / 6, b + (y - b) * i / 6]); }
    await p.drag(way);
    const caught = await now();
    await p.click(...caught.send_btn);
    await p.type('sheet 2');
    await now();
    await p.key('Enter');
    await now();
    const sheets = JSON.parse(await p.eval('kubushka.notes()')).dice[0].f.slice(0, 2).map((f) => [(f.b || []).map((b) => b[0]), (f.s || []).map((l) => [l[0], l[1]])]);
    const [stayed, gone] = sheets;
    check('what a loop has caught goes together: the notes, the arrow between them and the ink - a drawing that is taken apart becomes two, and an arrow to a note that stays is gone',
      caught.sel.blocks === 2 && stayed[0].join() === '3' && gone[0].join() === '1,2' && stayed[1].map((l) => l[0]).join() === '13' && gone[1].map((l) => l[0]).join() === '10,12' && stayed[1][0][1] !== gone[1][1][1] && p.logs.length === 0,
      JSON.stringify([caught.sel, sheets, p.logs]));
    await p.close();
    // into the die under a sheet, where there is none yet; and by touch
    const bare = { ...store, dice: [{ f: [{ b: [[1, 0.1, 0.1, 0.5, 0.05, '# Parcel\nto be sent'], [2, 0.1, 0.6, 0.5, 0.05, '# Other']], s: [] }, {}, {}, {}, {}, {}] }] };
    pages.set('/send.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(bare) + b)));
    p = await launch(origin + '/send.html?lang=en', { width: 412, height: 915, phone: true });
    await settle();
    const l = await p.loc('Parcel');
    await p.swipe([[l[0] + 30, l[1] + l[3] / 3]], 700);
    const held = await now();
    if (held.send_btn) await p.tap(...held.send_btn);
    const small = (await now()).sends;
    if (small) await p.tap(...small.at[0]);
    await settle();
    const inside = await lies(1);
    // (the die it came to lie in: it lies under the sheet the note was on)
    const under = JSON.parse(await p.eval('kubushka.notes()')).dice[Number(inside.split(',')[0])].p;
    check('on a phone a finger resting on the note brings the button, the sheets stand in the window, and a tap sends it - a level in, into a die that was not there yet', small && small.items[0] === 'level 1' && small.at.every((a) => a[0] > 0 && a[0] < 412 && a[1] > 0 && a[1] < 915) && !/^0,/.test(inside) && under && under.join() === '0,0' && p.logs.length === 0,
      JSON.stringify([held.send_btn, held.sel, small, inside, under, p.logs]));
    await p.close();
  }
  // what the search offers is gone through with the arrows; the one Enter goes to is marked
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 10, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] },
      dice: [{ f: [{ b: [[1, 0.08, 0.08, 0.3, 0.03, '# Alpha one\nfirst'], [2, 0.08, 0.3, 0.3, 0.03, '# Alpha two\nsecond']] },
        { b: [[3, 0.08, 0.08, 0.3, 0.03, '# Alpha three\nthird'], [4, 0.08, 0.3, 0.3, 0.03, '# Beta\nand alpha, said in passing']] }, {}, {}, {}, {}] }] };
    pages.set('/finds.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/finds.html?lang=en', { width: 1400, height: 900 });
    await settle();
    const now = async () => { await p.tick(2); const pr = await p.probe(); return { finds: pr.finds, make: pr.find_new, picked: pr.picked === undefined ? null : pr.picked, prompt: pr.prompt, recent: pr.recent, blocks: pr.blocks }; };
    const idOf = (label) => [['Alpha one', 1], ['Alpha two', 2], ['Alpha three', 3], ['Beta', 4]].find((n) => label.includes(n[0]))[1];
    await p.key('f');
    await settle();
    await p.type('alpha');
    const first = await now();
    const walk = [];
    for (const k of ['ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowUp', 'ArrowUp', 'ArrowUp']) { await p.key(k); walk.push((await now()).picked); }
    const n = first.finds.length;
    const kept = await now();
    await p.key('Enter');
    await settle();
    const went = await now();
    check('the search marks the first of what it offers; the arrows go through the notes found and the new note offered after them, round and round, and leave what was typed as it is; Enter goes to the one that is marked',
      n >= 3 && first.make && first.picked === 0 && JSON.stringify(walk) === JSON.stringify([1, 2, 3, 4, 5, 4, 3, 2].map((i) => i % (n + 1))) && kept.prompt === 'alpha' && went.prompt === undefined && went.recent[0] === idOf(first.finds[2]),
      JSON.stringify([first, walk, kept, went]));
    // the note of exactly that name is the one marked; other words, and the mark is at the first again
    await p.key('f');
    await settle();
    await p.type('beta');
    const exact = await now();
    await p.key('ArrowDown');
    await p.type(' x');
    const reset = await now();
    await p.key('Escape');
    await settle();
    await p.key('f');
    await settle();
    await p.type('alpha t');
    const two = await now();
    await p.key('ArrowUp');
    const last = await now();
    await p.key('Enter');
    await settle();
    const made = await now();
    check('the note of exactly the name asked for is the one marked; other words set the mark to the first again; and the new note, chosen with the arrows, is begun by Enter',
      exact.picked !== null && idOf(exact.finds[exact.picked]) === 4 && !exact.make && reset.prompt === 'beta x' && reset.picked === 0 && two.picked === 0 && two.make && last.picked === two.finds.length && made.blocks === went.blocks + 1,
      JSON.stringify([exact, reset, two, last, made]));
    await p.close();
  }
  // the search finds sheets by the tags they carry
  {
    const settle = async () => { for (let i = 0; i < 60; i++) { await sleep(50); await p.tick(); if (!(await p.probe()).flying) break; } await p.tick(2); };
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', next: 40, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] }, dice: [{ f: [
      { t: 'Death Song', b: [[1, 0.05, 0.2, 0.5, 0.0178, '# A song\nfirst line']] },
      { t: 'Love Song', b: [[3, 0.1, 0.2, 0.5, 0.0178, '# Another\nlines']] },
      { t: 'death' },
      { b: [[5, 0.1, 0.2, 0.5, 0.0178, '# Of the sea\nwords that say #song in passing']] }, {}, {}] }] };
    pages.set('/bytag.html', Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(store) + b)));
    p = await launch(origin + '/bytag.html?lang=en', { width: 1400, height: 900 });
    await settle();
    const ask = async (q, keys = []) => {
      await p.key('f');
      await settle();
      await p.type(q);
      await p.tick(2);
      const finds = (await p.probe()).finds;
      for (const k of keys) await p.key(k);
      await p.key('Enter');
      await settle();
      const pr = await p.probe();
      return { finds, front: pr.front, prompt: pr.prompt };
    };
    const sheets = (r) => r.finds.filter((f) => f.startsWith('\u25a2'));
    const love = await ask('#love');
    const both = await ask('death song');
    const hash = await ask('#song');
    const plain = await ask('song');
    const bare = await ask('death', ['ArrowDown']);
    const turned = await ask('#SONG #death');
    const none = await ask('#nowhere');
    check('the search finds a sheet by its tags and shows it whole: by one tag, with its # or without, or by several in any order - then by the sheets that carry them all; a sheet with tags and nothing on it is found as well',
      sheets(love).length === 1 && love.finds[0].includes('#Love') && JSON.stringify(love.front) === '[0,1]' && love.prompt === undefined
      && sheets(both).length === 1 && both.finds[0].includes('#Death #Song') && both.finds[0].includes('A song') && JSON.stringify(both.front) === '[0,0]'
      && sheets(bare).length === 2 && bare.finds[1].includes('sheet 3') && JSON.stringify(bare.front) === '[0,2]'
      && sheets(turned).length === 1 && turned.finds[0].includes('#Death #Song') && JSON.stringify(turned.front) === '[0,0]' && sheets(none).length === 0 && p.logs.length === 0,
      JSON.stringify([love, both, bare, turned, none]) + p.logs.join(' | '));
    check('asked for with a #, the sheets that carry the tag stand first in the list, before the notes that say it; asked for in plain words, the note of that name stands before them',
      sheets(hash).length === 2 && hash.finds[0].startsWith('\u25a2') && hash.finds[1].startsWith('\u25a2') && hash.finds.some((f) => f.includes('in passing'))
      && plain.finds[0] === 'A song' && sheets(plain).length === 2 && plain.finds.indexOf(sheets(plain)[0]) === 1,
      JSON.stringify([hash, plain]));
    await p.close();
  }
  p = null;

  // taken apart, the saved notebook gives back the source it was built from
  const weave = join(root, 'target', 'release', 'weave');
  if (existsSync(weave)) {
    const out = join(scratch, 'apart');
    const r = spawnSync(weave, ['--unweave', join(scratch, 'saved.html'), out], { cwd: root });
    const same = ['src/lib.rs', 'src/app.rs', 'src/space.rs', 'web/boot.js', 'web/shell.html', 'README.md', 'LICENSE', 'THIRD-PARTY-LICENSES.md', 'docs/MANUAL.md'].every((f) => existsSync(join(out, f)) && readFileSync(join(out, f), 'utf8') === readFileSync(join(root, f), 'utf8'));
    check('weave --unweave gives back the source', r.status === 0 && same, String(r.stderr));
    // … also from a notebook that carries earlier versions of itself
    const withPast = join(scratch, 'with-past.html'), out2 = join(scratch, 'apart2');
    writeFileSync(withPast, pages.get('/dav/feat.html'));
    const r2 = spawnSync(weave, ['--unweave', withPast, out2], { cwd: root });
    check('… and from a notebook that carries its history', r2.status === 0 && existsSync(join(out2, 'src/lib.rs')) && readFileSync(join(out2, 'src/lib.rs'), 'utf8') === readFileSync(join(root, 'src/lib.rs'), 'utf8'), String(r2.stderr));
  }
  // the overview in space: a room to turn, with the sheets around their dice and the threads between the notes
  {
    const sp = async () => (await p.probe()).space;
    const rest = async () => { for (let i = 0; i < 120; i++) { await sleep(30); await p.tick(); const s = await sp(); if (!s || !s.busy) break; } await p.tick(3); return sp(); };
    const button = (label) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === ${JSON.stringify(label)}); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    const chips = () => p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => b.textContent.trim()); })()`);
    const turn = (a, b) => Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b)));
    const [W3, H3] = [1280, 800];
    p = await launch(origin + '/kubushka.html?lang=en', { width: W3, height: H3 });
    await p.settle();
    // -- the square in the corner takes the threads of the sheets out of sight, and brings them back
    {
      const with0 = await p.probe();
      const said0 = (await chips()).filter((t) => /the threads$/.test(t));
      await p.click(...with0.threads_btn);
      await p.tick(3);
      const without = await p.probe();
      const said1 = (await chips()).filter((t) => /the threads$/.test(t));
      await p.click(...without.threads_btn);
      await p.tick(3);
      const again = await p.probe();
      check('the square in the corner takes the threads out of sight, and brings them back; nothing in the notebook is changed by it', !!with0.threads_btn && with0.threads_btn[0] > W3 - 140 && with0.threads_btn[1] > H3 - 110 && with0.threads > 0 && !with0.unthreaded &&
        without.threads === 0 && without.unthreaded && again.threads === with0.threads && !again.unthreaded && said0.join() === 'hide the threads' && said1.join() === 'show the threads' && without.links === with0.links && (await p.eval('kubushka.ex.changed()')) === 0,
        JSON.stringify([with0.threads_btn, with0.threads, without.threads, again.threads, said0, said1]));
    }
    // -- the whole screen: where a finger works the page, a square beside that of the threads takes it for the notebook and gives it back
    {
      const said = async () => (await chips()).filter((t) => /full screen$/.test(t)).join();
      const desk = await p.probe();
      await p.eval('kubushka.hands(1)');
      await p.tick(3);
      const hand = await p.probe();
      const said2 = await said();
      await p.click(...(hand.whole_btn || [5, 5]));
      await sleep(500);
      await p.tick(4);
      const full = await p.probe();
      const isFull = await p.eval('!!document.fullscreenElement');
      const said3 = await said();
      await p.click(...(full.whole_btn || [5, 5]));
      await sleep(500);
      await p.tick(4);
      const back = await p.probe();
      const isBack = await p.eval('!document.fullscreenElement');
      await p.eval('kubushka.hands(0)');
      await p.tick(3);
      const deskAgain = await p.probe();
      check('where a finger works the page, a square beside that of the threads gives the notebook the whole screen and takes it back; a pointer with keys is shown no such square',
        !desk.whole_btn && desk.whole === 1 && !!hand.whole_btn && hand.whole_btn[0] < hand.threads_btn[0] && hand.threads_btn[0] - hand.whole_btn[0] < 60 && Math.abs(hand.whole_btn[1] - hand.threads_btn[1]) < 1 &&
        said2 === 'full screen' && isFull && full.whole === 2 && said3 === 'leave full screen' && isBack && back.whole === 1 && !deskAgain.whole_btn,
        JSON.stringify([desk.whole, desk.whole_btn, hand.whole_btn, hand.threads_btn, said2, isFull, full.whole, said3, isBack, back.whole, deskAgain.whole_btn]));
    }
    await p.key('m');
    await p.tick(3);
    const at3 = await button('3D');
    const flat = await p.probe();
    await p.click(...at3);
    await p.tick(2);
    const begun = await sp();
    let s = await rest();
    check('the overview has a button "3D" in its corner; it opens a room with every die, its sheets around it, and the threads between the notes - and the camera flies in',
      flat.space === null && at3[0] > W3 - 140 && at3[1] > H3 - 110 && !!begun && begun.flying && !s.flying && s.dice >= 3 && s.sheets >= 12 && s.threads >= 20 && s.seen.length >= s.sheets && s.lines.length > 10 && JSON.stringify(s.focus) === '[0,0]',
      JSON.stringify([at3, begun && begun.flying, s && { ...s, seen: s.seen.length, lines: s.lines.length }]));
    check('sheets seen at an angle are laid down in more pieces than there are sheets: none is off by a pixel', s.pieces > s.seen.filter((l) => l[4] && !l[5]).length, String(s.pieces));

    // a drag turns the room - all the way round, and round again -, and the camera keeps its distance and what it looks at
    const home = s;
    let round = 0, last = s.yaw;
    for (let i = 0; i < 5; i++) {
      await p.drag([[300, 420], [380, 420], [480, 420], [600, 420], [700, 420]]);
      const now = await rest();
      round += turn(now.yaw, last);
      last = now.yaw;
    }
    s = await sp();
    check('a drag turns the room, all the way round and on; the camera stays as far away, and looks at the same point', round > 2 * Math.PI && near(s.r, home.r, 1e-3) && s.t.every((v, i) => near(v, home.t[i], 1e-3)) && near(s.pitch, home.pitch, 0.02), JSON.stringify([round, s.r, home.r, s.t, home.t, s.pitch]));
    await p.drag([[600, 300], [600, 360], [600, 440], [600, 520]]);
    const over = await rest();
    await p.drag([[600, 300], [600, 500], [600, 700], [600, 790]]);
    const top = await rest();
    check('… and up and down: over the room, as far as straight above it', over.pitch > home.pitch + 0.5 && near(top.pitch, Math.PI / 2, 1e-3), JSON.stringify([home.pitch, over.pitch, top.pitch]));
    // -- the threads out of sight in the room as well: the square stands beside the way out
    {
      const b0 = (await p.probe()).threads_btn;
      await p.click(...b0);
      await p.tick(3);
      const off = await sp();
      const pr1 = await p.probe();
      await p.click(...pr1.threads_btn);
      await p.tick(3);
      const on = await sp();
      check('in the room the same square takes the threads out of sight: the sheets stay, and no thread is there to be taken hold of', !!b0 && b0[0] > W3 - 240 && b0[1] > H3 - 110 && pr1.unthreaded && off.lines.length === 0 && off.seen.length >= off.sheets &&
        off.threads === on.threads && on.lines.length > 10 && !(await p.probe()).unthreaded, JSON.stringify([b0, off.lines.length, off.seen.length, on.lines.length]));
    }

    // the wheel comes closer - towards what the pointer is on - and goes away again
    await p.key('Home');
    s = await rest();
    const before = s;
    const aim = s.seen.find((l) => l[4] && !l[5] && l[6] && l[2] > 150 && l[2] < W3 - 150 && l[3] > 150 && l[3] < H3 - 200);
    for (let i = 0; i < 4; i++) { await p.wheel(aim[2], aim[3], -200); await p.tick(2); }
    const closer = await rest();
    const kept = closer.seen.find((l) => l[0] === aim[0] && l[1] === aim[1]);
    for (let i = 0; i < 12; i++) { await p.wheel(640, 380, 400); await p.tick(2); }
    const away = await rest();
    check('Home shows the whole room; the wheel comes closer towards what the pointer is on, and goes away again - not without end',
      near(before.r, home.r, 1e-3) && near(before.yaw, home.yaw, 1e-3) && closer.r < before.r * 0.45 && !!kept && Math.hypot(kept[2] - aim[2], kept[3] - aim[3]) < 60 && away.r > before.r * 2 && away.r < before.r * 40,
      JSON.stringify([before.r, closer.r, away.r, aim, kept]));

    // a click on a sheet flies there: it stands in the window, square and upright; a second click opens it
    await p.key('Home');
    s = await rest();
    // (a sheet whose middle, once it stands in the window, has no thread across it: a click there means the sheet)
    let leaf = null, going = null, there = null;
    for (const cand of s.seen.filter((l) => l[4] && !l[5] && l[6] && l[3] > 120 && l[3] < H3 - 160).slice(0, 10)) {
      await p.key('Home');
      const all = await rest();
      const at = all.seen.find((l) => l[0] === cand[0] && l[1] === cand[1]);
      if (!at || !at[6]) continue;
      await p.click(at[2], at[3]);
      await p.tick(2);
      going = await sp();
      s = await rest();
      leaf = cand;
      there = s.seen.find((l) => l[0] === leaf[0] && l[1] === leaf[1]);
      if (there && there[6]) break;
    }
    const names = await chips();
    check('a click on a sheet flies to it: it stands in the middle of the window, in front, and is the sheet in hand - with what it links to and what links to it beside it',
      going.flying && !s.flying && JSON.stringify(s.focus) === JSON.stringify([leaf[0], leaf[1]]) && !!there && there[4] === 1 && Math.hypot(there[2] - W3 / 2, there[3] - (H3 - (await p.probe()).bar_h) / 2) < 12 && names.some((n) => /sheet \d/.test(n)),
      JSON.stringify([leaf, s.focus, there, names.slice(0, 12)]));
    await p.click(there[2], there[3]);
    await p.settle();
    let pr = await p.probe();
    check('a second click on it opens it: the room is gone, and the notebook is on that sheet', pr.space === null && pr.map === false && JSON.stringify(pr.front) === JSON.stringify([leaf[0], leaf[1]]), JSON.stringify([pr.space, pr.map, pr.front, leaf]));

    // a thread is followed with a click: to the sheet it leads to, and from there back to where it is written
    await p.key('m');
    await p.tick(3);
    await p.click(...(await button('3D')));
    s = await rest();
    const line = s.lines.find((l) => l[8] && (l[3] !== l[5] || l[4] !== l[6]) && l[1] > 60 && l[1] < W3 - 60 && l[2] > 210 && l[2] < H3 - 140 && JSON.stringify(s.focus) !== JSON.stringify([l[5], l[6]]));
    await p.click(line[1], line[2]);
    await p.tick(2);
    const along = await sp();
    s = await rest();
    const arrived = s.focus;
    const again = s.lines.find((l) => l[0] === line[0]);
    await p.click(again[1], again[2]);
    s = await rest();
    check('a click on a thread flies along it to the sheet it leads to; a click on it there flies back to where it is written',
      along.flying && JSON.stringify(arrived) === JSON.stringify([line[5], line[6]]) && JSON.stringify(s.focus) === JSON.stringify([line[3], line[4]]),
      JSON.stringify([line, arrived, s.focus]));
    // ... and by name: what the sheet in hand links to stands beside it, to be clicked
    await p.key('Home');
    await rest();
    const link = (await chips()).find((n) => /^\[\[.+\]\]$/.test(n));
    const from = (await sp()).focus;
    await p.click(...(await button(link)));
    s = await rest();
    const led = s.focus;
    check('the links of the sheet in hand stand beside it by name; a click on one flies there', !!link && JSON.stringify(led) !== JSON.stringify(from) && !s.flying, JSON.stringify([link, from, led]));

    // keys: Tab from sheet to sheet, the arrows turn, + and - come closer and go away, Enter opens, Esc leaves the room
    await p.key('Tab');
    const tabbed = await rest();
    await p.key('ArrowLeft');
    const left = await rest();
    await p.key('+');
    const plus = await rest();
    await p.key('Escape');
    await p.tick(3);
    const out = await p.probe();
    check('Tab goes from sheet to sheet, the arrows turn the room, + comes closer; Esc leaves the room for the overview that lies flat',
      JSON.stringify(tabbed.focus) !== JSON.stringify(led) && turn(left.yaw, tabbed.yaw) > 0.3 && plus.r < left.r * 0.8 && out.space === null && out.map === true, JSON.stringify([led, tabbed.focus, tabbed.yaw, left.yaw, left.r, plus.r, out.space, out.map]));
    await p.click(...(await button('3D')));
    await rest();
    await p.key('Tab');
    const want = (await rest()).focus;
    await p.key('Enter');
    await p.settle();
    pr = await p.probe();
    check('Enter opens the sheet in hand', pr.space === null && pr.map === false && JSON.stringify(pr.front) === JSON.stringify(want), JSON.stringify([pr.front, want]));
    await p.close();

    // under fingers: one turns the room, two come closer and move it, a tap flies, a second tap opens
    p = await launch(origin + '/kubushka.html?lang=ar', { width: 412, height: 915, phone: true, scheme: 'dark' });
    await p.settle();
    const mapAt = await p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim().startsWith('خريطة')); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    await p.tap(...mapAt);
    await p.tick(3);
    const b3 = await button('3D');
    await p.tap(...b3);
    await p.tick(2);
    s = await rest();
    const t0 = s;
    await p.swipe([[120, 420], [160, 424], [220, 428], [280, 432]]);
    const swiped = await rest();
    await p.pinch([[150, 400], [60, 330]], [[260, 480], [350, 560]]);
    const pinched = await rest();
    // (so close, a thread runs over the middle of every sheet, and a finger takes hold of it: under the three dots they
    // are taken out of sight)
    const strings = await p.under(async () => (await p.probe()).threads_btn, 'tap');
    if (strings) await p.tap(...strings);
    const bare = await rest();
    const tapped = bare.seen.find((l) => l[4] && !l[5] && l[6] && l[2] > 30 && l[2] < 382 && l[3] > 150 && l[3] < 700);
    await p.tap(tapped[2], tapped[3]);
    s = await rest();
    const held = s.focus;
    // (its name stands beside it, as a button: that opens it too)
    const head = await p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.includes(' · ')); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    await p.tap(...head);
    await p.settle();
    pr = await p.probe();
    check('under fingers, and from the right: the button is in the other corner; one finger turns the room, two that part come closer, the three dots take the threads out of sight, a tap flies to a sheet, and a tap on its name opens it',
      b3[0] < 140 && !!t0 && t0.sheets >= 12 && turn(swiped.yaw, t0.yaw) > 0.5 && pinched.r < swiped.r * 0.6 && pinched.threads > 0 && bare.lines.length === 0 && JSON.stringify(held) === JSON.stringify([tapped[0], tapped[1]]) && pr.space === null && pr.map === false && JSON.stringify(pr.front) === JSON.stringify(held),
      JSON.stringify([b3, t0 && t0.yaw, swiped.yaw, swiped.r, pinched.r, tapped, held, pr.front, pr.map]));
    await p.close();
    p = null;
  }

  // the room of a notebook that was left outward, and of one with notes five dice deep
  {
    const sp = async () => (await p.probe()).space;
    const rest = async () => { for (let i = 0; i < 120; i++) { await sleep(30); await p.tick(); const s = await sp(); if (!s || !s.busy) break; } await p.tick(3); return sp(); };
    const button = (label) => p.eval(`(() => { kubushka.mirror(); const b = [...document.querySelectorAll('#mirror button')].find((b) => b.textContent.trim() === ${JSON.stringify(label)}); if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    const room = async () => { await p.key('m'); await p.tick(3); await p.click(...(await button('3D'))); await p.tick(2); return rest(); };
    // (how far apart on the window the sheets are - all of them, or those of one die -, and where their middle is)
    const span = (s, d) => {
      const l = s.seen.filter((l) => d === undefined || l[0] === d);
      if (!l.length) return { n: 0, wide: 0, x: 0, y: 0 };
      const xs = l.map((q) => q[2]), ys = l.map((q) => q[3]);
      return { n: l.length, wide: Math.hypot(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)), x: xs.reduce((a, b) => a + b, 0) / l.length, y: ys.reduce((a, b) => a + b, 0) / l.length };
    };
    p = await launch(origin + '/kubushka.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    const plain = await room();
    await p.close();
    // out of the outermost die, and out again: there are dice now with nothing on them, one around the other
    p = await launch(origin + '/kubushka.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    const first = await p.probe();
    for (let i = 0; i < 40; i++) await p.wheel(640, 400, 40, CTRL);
    await p.settle();
    const out = await p.probe();
    const far = await room();
    check('dice with nothing on them around the notebook take no room in the overview in space: it is as large there as it was',
      out.dice >= first.dice + 3 && out.base !== first.base && far.dice === plain.dice && far.sheets === plain.sheets && Math.abs(far.r / plain.r - 1) < 0.02 && Math.abs(span(far).wide / span(plain).wide - 1) < 0.05 && span(plain).wide > 300,
      JSON.stringify([first.dice, out.dice, out.base, plain.dice, far.dice, plain.r, far.r, span(plain).wide, span(far).wide]));
    await p.close();
    // into the die on the sheet, a note there, and so on: five dice deep
    p = await launch(origin + '/kubushka.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    const bases = [(await p.probe()).base];
    for (let depth = 1; depth <= 5; depth++) {
      for (let i = 0; i < 9; i++) await p.wheel(640, 400, -40, CTRL);
      await p.settle();
      bases.push((await p.probe()).base);
      await p.click(300, 250);
      await p.type(`# Deep ${depth}`);
      await p.key('Escape');
      await p.settle();
    }
    const deep = bases[5];
    let s = await room();
    const small = span(s, deep);
    let at = small;
    for (let round = 0; round < 16 && at.n && at.wide < 150; round++) {
      for (let i = 0; i < 3; i++) { await p.wheel(at.x, at.y, -240); await p.tick(2); }
      s = await rest();
      at = span(s, deep);
    }
    const written = s.seen.find((l) => l[0] === deep && !l[5]);
    check('a die five dice deep is a speck in the room, and the wheel upon it comes close to it: it stays under the pointer, and its sheets are drawn',
      new Set(bases).size === 6 && small.n > 0 && small.wide < 6 && at.n >= 3 && at.wide >= 150 && Math.hypot(at.x - small.x, at.y - small.y) < 120 && !!written && s.r < 0.02,
      JSON.stringify([bases, small, at, s.r, written]));
    await p.close();
    p = null;
  }

  // links between notebooks: a notebook of a folder knows the others, links into them by their names for links,
  // is linked to from them - and, opened in a browser alone, says where such a link leads
  {
    const store = { v: 1, stamp: '', rev: 5, lang: 'en', id: 'aaaaaa1111', next: 20, cam: { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] },
      dice: [{ f: [{ b: [
        [1, 0.08, 0.08, 0.4, 0.03, '# Alpha\nsee [[@bbbbbb2222|Beta]] and [[@bbbbbb2222/^b5|the deep note]]'],
        [2, 0.08, 0.3, 0.4, 0.03, '## From elsewhere\n{{list: is:elsewhere}}'],
        [4, 0.55, 0.3, 0.4, 0.03, '## To the notebook\n{{list: is:elsewhere [[Alpha]]}}'],
      ] }, { b: [[3, 0.1, 0.1, 0.4, 0.03, '# Second\nwords']] }, {}, {}, {}, {}] }] };
    const withStore = (st) => Buffer.from(String(pages.get('/kubushka.html')).replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(st) + b));
    pages.set('/dav/alpha.html', withStore(store));
    Object.assign(shelf, { on: true, me: 'aaaaaa1111', asked: [],
      books: [{ id: 'aaaaaa1111', title: 'Alpha', file: 'alpha.html' }, { id: 'bbbbbb2222', title: 'Beta', file: 'beta.html' }, { id: '', title: 'Gamma', file: 'gamma.html' }],
      in: [{ book: 'bbbbbb2222', title: 'Beta', from: 9, head: 'A note in Beta', to: 'Alpha' }, { book: 'bbbbbb2222', title: 'Beta', from: 11, head: 'Another', to: '' }, { book: 'bbbbbb2222', title: 'Beta', from: 12, head: 'Third one', to: 'Second' }],
      names: { bbbbbb2222: [[5, 'Deep note'], [6, 'Other note']] } });
    p = await launch(origin + '/dav/alpha.html?lang=en', { width: 1400, height: 900 });
    await p.settle();
    for (let i = 0; i < 60 && !shelf.asked.some((a) => a[0] === 'in'); i++) await sleep(50);
    await sleep(100);
    await p.tick(3);
    const mirrored = () => p.eval(`(() => { kubushka.mirror(); return document.querySelector('#mirror').textContent; })()`);
    const press = (start) => p.eval(`(() => { kubushka.mirror(); const a = [...document.querySelectorAll('#mirror a, #mirror button')].find((a) => a.textContent.trim().startsWith(${JSON.stringify(start)})); if (!a) return false; a.click(); return true; })()`);
    const asked = (what) => shelf.asked.filter((a) => a[0] === what).map((a) => a[1]);
    const text = await mirrored();
    // (all of them in one list; in the other those that link to the note of the notebook's title - by its name, or to the notebook itself)
    const times = (what) => text.split(what).length - 1;
    const listed = times('Beta › A note in Beta') === 2 && times('Beta › Another') === 2 && times('Beta › Third one') === 1;
    const arrow = /Beta\s*↗/.test(text);
    // following a link into another notebook asks the folder to open it there
    await press('Beta');
    await press('the deep note');
    await sleep(150);
    const went = JSON.stringify(asked('go'));
    // the note that links are made to shows, with the caret in it, the notes of other notebooks that link to it
    const at = await p.loc('Alpha');
    await p.click(at[0] + 20, at[1] + 10);
    await p.tick(3);
    const chips = await p.eval(`(() => { kubushka.mirror(); return [...document.querySelectorAll('#mirror button')].map((b) => b.textContent.trim()).filter((t) => t.startsWith('⧉')); })()`);
    await press('⧉ Beta · A note in Beta');
    await sleep(150);
    const back = JSON.stringify(asked('go').slice(-1));
    await p.key('Escape');
    await p.tick(2);
    // names are offered while a link is written: after `@` the other notebooks, after a notebook's name and a stroke its notes
    const offered = async () => { await sleep(120); await p.tick(2); return ((await p.probe()).suggest || { items: [] }).items; };
    const written = async () => ((await p.probe()).edit || {}).text;
    await p.click(900, 600);
    await p.settle();
    await p.type('[[@');
    const books = await offered();
    await p.type('bbbbbb2222/');
    await offered();
    const notes = await offered();
    await p.type('de');
    const deep = await offered();
    await p.key('Enter');
    const one = await written();
    // a notebook that has no name for links yet is given one when it is chosen, and then linked to
    await p.type(' and [[Gam');
    const gamma = await offered();
    await p.key('Enter');
    await sleep(200);
    await p.tick(2);
    const two = await written();
    // a notebook is also named by what it is called: after that and a stroke, its notes are offered
    await p.type(' [[@beta/de');
    await offered();
    const byTitle = await offered();
    await p.key('Enter');
    const three = await written();
    // and a note of another notebook is offered by its own name, after the notes of this one
    await p.type(' [[Other no');
    await offered();
    const plainly = await offered();
    await p.key('Enter');
    const four = await written();
    await p.key('Escape');
    await p.tick(2);
    // saved, the notebook keeps what the files of the notebooks it links into are called: for a browser alone
    await p.key('s', CTRL);
    for (let i = 0; i < 40 && !/"beside":/.test(notesIn(pages.get('/dav/alpha.html'))); i++) await sleep(100);
    const kept = (/"beside":(\{[^}]*\})/.exec(notesIn(pages.get('/dav/alpha.html'))) || [])[1] || '';
    // an address says where to go: `#go=` and a name
    const before = (await p.probe()).front;
    await p.eval(`location.hash = '#go=Second'`);
    await p.settle();
    const after = [(await p.probe()).front, await p.eval('location.hash')];
    await p.close();
    // a notebook that is written into its file has a name for links from then on
    const bare = { ...store, id: undefined, dice: [{ f: [{ b: [[1, 0.1, 0.1, 0.4, 0.03, '# Bare\nno name yet']] }, {}, {}, {}, {}, {}] }] };
    pages.set('/dav/bare.html', withStore(bare));
    shelf.me = '';
    p = await launch(origin + '/dav/bare.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    await p.click(700, 500);
    await p.type('more');
    await p.key('Escape');
    await p.key('s', CTRL);
    for (let i = 0; i < 40 && !/"id":"[a-z2-9]{12}"/.test(notesIn(pages.get('/dav/bare.html'))); i++) await sleep(100);
    const named = (/"id":"([a-z2-9]{12})"/.exec(notesIn(pages.get('/dav/bare.html'))) || [])[1] || '';
    await p.close();
    // (and one whose file the folder has given a name meanwhile - for a link from another notebook - takes that name)
    pages.set('/dav/given.html', withStore(bare));
    shelf.me = 'dddddd4444';
    p = await launch(origin + '/dav/given.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    for (let i = 0; i < 60 && !shelf.asked.some((a) => a[0] === 'in'); i++) await sleep(50);
    await sleep(150);
    await p.click(700, 500);
    await p.type('more');
    await p.key('Escape');
    await p.key('s', CTRL);
    for (let i = 0; i < 40 && !/"id":"/.test(notesIn(pages.get('/dav/given.html'))); i++) await sleep(100);
    const given = (/"id":"([a-z0-9]+)"/.exec(notesIn(pages.get('/dav/given.html'))) || [])[1] || '';
    await p.close();
    shelf.me = 'aaaaaa1111';
    // a link followed in a notebook just opened, before the folder has said which notebooks there are, waits for
    // that - and is followed then
    Object.assign(shelf, { slow: 2500, told: false, asked: [] });
    pages.set('/dav/early.html', withStore(store));
    p = await launch(origin + '/dav/early.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    const early = (await press('Beta')) && !shelf.told && asked('go').length === 0;
    for (let i = 0; i < 80 && !asked('go').length; i++) await sleep(50);
    const late = shelf.told && JSON.stringify(asked('go')) === JSON.stringify([{ id: 'bbbbbb2222', to: '' }]) && !((await p.probe()).toast || '');
    shelf.slow = 0;
    await p.close();
    pages.set('/alone.html', withStore({ ...store, beside: { bbbbbb2222: 'Beta & more.html', zzzzzz9999: '../../etc/passwd.html' } }));
    p = await launch(origin + '/alone.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    await p.eval('window.opened = []; window.open = (u) => { window.opened.push(String(u)); return null; }');
    await press('Beta');
    await press('the deep note');
    await p.tick(2);
    const besideIt = await p.eval('window.opened');
    await p.close();
    pages.set('/alone.html', withStore(store));
    p = await launch(origin + '/alone.html?lang=en', { width: 1280, height: 800 });
    await p.settle();
    await press('Beta');
    await p.tick(2);
    const alone = (await p.probe()).toast || '';
    shelf.on = false;
    check('a notebook of a folder links into the others: the link says it leads out, the folder opens the notebook where it leads, the notes of other notebooks that link here are listed and stand by the note they link to, and their names are offered while a link is written - a notebook without a name for links is given one -; an address can say where to go, saving gives a notebook its name for links and keeps what the files of the notebooks it links into are called - so that in a browser alone a link into another notebook opens the file beside this one, and says where it leads only when no file is known',
      listed && arrow && went === JSON.stringify([{ id: 'bbbbbb2222', to: '' }, { id: 'bbbbbb2222', to: '^b5' }]) && chips.length === 2 && back === JSON.stringify([{ id: 'bbbbbb2222', to: '^b9' }])
      && books.join() === '⧉ Beta,⧉ Gamma' && notes.join() === 'Deep note · ⧉ Beta,Other note · ⧉ Beta' && deep.join() === 'Deep note · ⧉ Beta' && one === '[[@bbbbbb2222/^b5|Deep note]]'
      && gamma.join() === '⧉ Gamma' && two === '[[@bbbbbb2222/^b5|Deep note]] and [[@cccccc3333|Gamma]]' && JSON.stringify(after[0]) !== JSON.stringify(before) && after[1] === ''
      && byTitle.join() === 'Deep note · ⧉ Beta' && three === two + ' [[@bbbbbb2222/^b5|Deep note]]' && plainly.join() === 'Other note · ⧉ Beta' && four === three + ' [[@bbbbbb2222/^b6|Other note]]'
      && kept === '{"bbbbbb2222":"beta.html","cccccc3333":"gamma.html"}' && early && late
      && JSON.stringify(besideIt) === JSON.stringify([origin + '/Beta%20%26%20more.html', origin + '/Beta%20%26%20more.html#go=%5Eb5'])
      && named.length === 12 && given === 'dddddd4444' && /launcher/.test(alone) && p.logs.length === 0,
      JSON.stringify({ listed, arrow, went, chips, back, books, notes, deep, one, gamma, two, byTitle, three, plainly, four, kept, besideIt, early, late, before, after, named, given, alone }) + p.logs.join(' | '));
    await p.close();
    p = null;
  }
} catch (e) {
  check('the test ran through', false, e.stack || String(e));
} finally {
  if (p) await p.close();
  server.close();
  try { rmSync(scratch, { recursive: true, force: true }); } catch {}
}
console.log(failed ? `\n${failed} failed` : '\nall well');
process.exit(failed ? 1 : 0);
