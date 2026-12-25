// Kubushka for Android, started for real on an emulator and driven from outside:
//   node android/test.mjs
//
// It installs android/out/kubushka-debug.apk (./android/build.sh), forgets whatever that
// app kept on the emulator, and gives it a folder of its own - Documents/KubushkaTest -
// through the system's own chooser, as a reader would. Fingers are sent to the pages of
// the app over the DevTools protocol (a build to try out allows that); what the system
// itself shows - the chooser, its questions - is pressed the way a finger presses it.
//
// Needs: adb (ADB=/path, or the SDK in $ANDROID_HOME, $ANDROID_SDK_ROOT, ~/Android/Sdk),
// one emulator that is running (ANDROID_SERIAL names it, if there are several), and the
// built notebook (./build.sh). It runs on an emulator only - on a phone it would clear
// what the app has kept; KUBUSHKA_ANY_DEVICE=1 says that this is meant.

import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url)), root = resolve(here, '..');
const { inspect, program } = createRequire(import.meta.url)(join(root, 'launcher/library.js'));
const { WORDS } = createRequire(import.meta.url)(join(root, 'launcher/words.js'));
const PKG = 'io.github.kubushka.kubushka', FOLDER = 'KubushkaTest', DIR = '/sdcard/Documents/' + FOLDER, DOWN = '/sdcard/Download';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const apk = join(here, 'out/kubushka-debug.apk');
for (const f of [apk, join(root, 'kubushka.html')]) if (!existsSync(f)) { console.error(`${f} is missing: run ./build.sh and ./android/build.sh first`); process.exit(2); }
const built = readFileSync(join(root, 'kubushka.html'), 'utf8');
// (a notebook the app makes is the notebook as it was built - and its name for links, which the app gives it)
const storeText = (html) => { const a = html.indexOf('id="store">'); return a < 0 ? '' : html.slice(a, html.indexOf('</script>', a)); };
const nameOf = (html) => (/"id":"([a-z0-9]{6,32})"/.exec(storeText(html)) || [])[1] || '';
const unnamed = (html) => { const st = storeText(html); return html.replace(st, st.replace(/\{"id":"[a-z0-9]{6,32}"\}/, '{}').replace(/"id":"[a-z0-9]{6,32}",?/, '')); };
const asBuiltAndNamed = (html) => unnamed(html) === built && nameOf(html).length === 12;
const shots = process.env.SHOTS ? resolve(process.env.SHOTS) : null;
if (shots) mkdirSync(shots, { recursive: true });
const tmp = mkdtempSync(join(tmpdir(), 'kubushka-android-'));

// ---------------------------------------------------------------- the emulator
const sdk = process.env.ANDROID_HOME || process.env.ANDROID_SDK_ROOT || join(homedir(), 'Android/Sdk');
const adbBin = process.env.ADB || (existsSync(join(sdk, 'platform-tools/adb')) ? join(sdk, 'platform-tools/adb') : 'adb');
const devices = (spawnSync(adbBin, ['devices'], { encoding: 'utf8' }).stdout || '').split('\n').slice(1).map((l) => l.split('\t')).filter((l) => l[1] && l[1].trim() === 'device').map((l) => l[0]);
const serial = process.env.ANDROID_SERIAL || devices.find((d) => d.startsWith('emulator-')) || devices[0];
if (!serial) { console.error('no emulator is running'); process.exit(2); }
// The line to an emulator drops now and then - adb says "connection terminated" and has it again within a second.
// A word that was lost with it is said once more; a line to a page is laid anew (see `attach`).
const LOST = /^(error: (closed|device offline|device '[^']*' not found|no devices\/emulators found|protocol fault.*|device still (authorizing|connecting))|adb: (device offline|error: .*|.*[Cc]onnection reset.*))\s*$/m;
const raw = (...a) => {
  let r;
  for (let i = 0; i < 4; i++) {
    r = spawnSync(adbBin, ['-s', serial, ...a], { maxBuffer: 1 << 28, timeout: 90000 });
    if (!r.error && !LOST.test((r.stderr || '').toString())) break;
    spawnSync(adbBin, ['-s', serial, 'wait-for-device'], { timeout: 30000 });
  }
  return { stdout: r.stdout || Buffer.alloc(0) };
};
/// Which line to the emulator this is: another one after it dropped.
const line = () => (new RegExp('^' + serial + '\\s.*transport_id:(\\d+)', 'm').exec(spawnSync(adbBin, ['devices', '-l'], { encoding: 'utf8', timeout: 20000 }).stdout || '') || [])[1] || '';
const adb = (...a) => raw(...a).stdout.toString('utf8').trim();
const sh = (cmd) => adb('shell', cmd);
const own = (cmd) => sh(`run-as ${PKG} sh -c '${cmd}'`);
if (sh('getprop ro.kernel.qemu') !== '1' && sh('getprop ro.boot.qemu') !== '1' && !process.env.KUBUSHKA_ANY_DEVICE) { console.error(`${serial} is no emulator: this test clears what the app has kept`); process.exit(2); }
/// A file of the emulator - all of it: what came is as long as what lies there.
const pull = (path) => {
  let got = Buffer.alloc(0);
  for (let i = 0; i < 4; i++) {
    const size = sh(`stat -c %s '${path}' 2>/dev/null`);
    got = raw('exec-out', `cat '${path}'`).stdout;
    if (size === '' || String(got.length) === size) break;
  }
  return got;
};
const push = (text, path) => { const f = join(tmp, 'push'); writeFileSync(f, text); raw('push', f, path); };
const files = (dir = DIR) => sh(`ls -1 ${dir} 2>/dev/null`).split('\n').map((s) => s.trim()).filter(Boolean).sort();
const front = () => (/topResumedActivity=.*? ([\w.]+)\/[\w.$]+/.exec(sh('dumpsys activity activities')) || [])[1] || '';
const screen = (name) => { if (!shots) return; for (let i = 0; i < 3; i++) { const png = raw('exec-out', 'screencap', '-p').stdout; if (png.length > 1000 && png.subarray(-8, -4).toString('latin1') === 'IEND') { writeFileSync(join(shots, name), png); return; } } };

/// What the system itself shows, and a finger on what says a word there.
const shown = () => {
  for (let i = 0; i < 5; i++) {
    sh('uiautomator dump /sdcard/kubushka-ui.xml');
    const x = sh('cat /sdcard/kubushka-ui.xml');
    const out = [];
    for (const m of x.matchAll(/<node[^>]*?text="([^"]*)"[^>]*?content-desc="([^"]*)"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/g)) out.push({ text: m[1] || m[2], x: (+m[3] + +m[5]) >> 1, y: (+m[4] + +m[6]) >> 1 });
    if (out.length) return out;
  }
  return [];
};
const finger = async (word, ms = 8000) => {
  for (let i = 0; i < ms / 700; i++) {
    const hit = shown().find((n) => n.text.toLowerCase() === word.toLowerCase());
    if (hit) { sh(`input tap ${hit.x} ${hit.y}`); await sleep(1300); return true; }
    await sleep(700);
  }
  return false;
};
const backKey = async () => { sh('input keyevent 4'); await sleep(900); };
/// Out of whatever of the system lies over the app.
const backToApp = async () => {
  // (what is in front is asked once the phone has come to rest: asked in the middle of a window going, it names the
  // window that goes - and the way back, taken once more for that, leaves the app)
  for (let i = 0; i < 5 && front() !== PKG; i++) { await backKey(); await sleep(500); }
  if (front() !== PKG) { sh(`am start -W -n ${PKG}/.Main`); await sleep(1000); }
  return front() === PKG;
};

// ---------------------------------------------------------------- the DevTools protocol, as much of it as is needed
const PORT = 9300 + Math.floor(Math.random() * 600);
let pid = '';
const targets = async () => {
  const now = sh(`pidof ${PKG}`);
  if (!now) return [];
  // (the way to the pages goes over the line to the emulator: it is laid anew for another app - and when it leads nowhere)
  for (let i = 0; i < 2; i++) {
    if (now !== pid || i) { pid = now; adb('forward', `tcp:${PORT}`, `localabstract:webview_devtools_remote_${pid}`); }
    try { return await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json(); } catch { /* once more, over a new way */ }
  }
  return [];
};
/// A page that says nothing: what the app is doing is written down (where the emulator lets that be asked), for whoever
/// has to find out why.
function stuck(target) {
  if (!shots) return;
  try {
    const out = [`no answer from ${target.url}`, sh('ps -A -o PID,NAME | grep -E "kubushka|sandboxed"')];
    for (const l of out[1].split('\n')) {
      const p = l.trim().split(/\s+/)[0];
      if (/^\d+$/.test(p)) out.push(`\n==== ${l.trim()}`, sh(`debuggerd -b ${p} 2>&1`));
    }
    writeFileSync(join(shots, 'stuck.txt'), out.join('\n'));
  } catch { /* then it is not known */ }
}
async function attach(target) {
  let ws = null, born = '', id = 0, mending = null;
  const waits = new Map();
  const lay = async () => {
    for (let i = 0; i < 24; i++) {
      try {
        born = line();
        pid = '';
        const all = await targets();
        const now = all.find((x) => x.id === target.id) || all.find((x) => x.type === target.type && x.url === target.url);
        if (now) {
          const w = new WebSocket(now.webSocketDebuggerUrl);
          await new Promise((res, rej) => { w.onopen = res; w.onerror = rej; });
          w.onmessage = (e) => { const m = JSON.parse(e.data); const h = waits.get(m.id); if (h) { waits.delete(m.id); m.error ? h.rej(new Error(m.error.message)) : h.res(m.result); } };
          ws = w;
          return;
        }
      } catch { /* not yet */ }
      await sleep(500);
    }
    throw new Error('the page is gone: ' + target.url);
  };
  // (after the line to the emulator dropped: a new one to the same page, and what was asked and not answered is asked again)
  const mend = () => mending || (mending = (async () => {
    try { ws.close(); } catch { /* gone */ }
    await lay();
    for (const h of waits.values()) ws.send(h.text);
  })().catch(() => {}).finally(() => { mending = null; }));
  await lay();
  const send = (method, params = {}) => new Promise((res, rej) => {
    const i = ++id, since = Date.now(), text = JSON.stringify({ id: i, method, params });
    const watch = setInterval(() => {
      if (Date.now() - since > 30000) { clearInterval(watch); waits.delete(i); stuck(target); rej(new Error('no answer to ' + method + ' ' + JSON.stringify(params).slice(0, 160))); return; }
      if (!mending && (ws.readyState !== 1 || line() !== born)) mend();
    }, 2000);
    waits.set(i, { text, res: (v) => { clearInterval(watch); res(v); }, rej: (e) => { clearInterval(watch); rej(e); } });
    if (ws.readyState === 1) ws.send(text);
  });
  const page = {
    target, send,
    async ev(expression) {
      const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true, userGesture: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
      return r.result.value;
    },
    /// A finger, down and up.
    async tap(x, y) {
      await send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y, id: 0, radiusX: 6, radiusY: 6, force: 0.5 }] });
      await sleep(40);
      await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
      // (what a tap does, it does a moment after the finger is lifted)
      await sleep(380);
    },
    /// Fingers on the glass, as they are now (none: all are lifted; fewer than before: the others are).
    async fingers(pts) {
      await send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: pts.map(([x, y], id) => ({ x, y, id, radiusX: 6, radiusY: 6, force: 0.5 })) });
    },
    async fingersDown(pts) {
      await send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: pts.map(([x, y], id) => ({ x, y, id, radiusX: 6, radiusY: 6, force: 0.5 })) });
    },
    async fingersUp() {
      await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    },
    /// A finger that slides from one place to another.
    async slide(x0, y0, x1, y1) {
      await send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: x0, y: y0, id: 0, radiusX: 6, radiusY: 6, force: 0.5 }] });
      for (let i = 1; i <= 8; i++) { await sleep(16); await send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: x0 + (x1 - x0) * i / 8, y: y0 + (y1 - y0) * i / 8, id: 0, radiusX: 6, radiusY: 6, force: 0.5 }] }); }
      await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
      await sleep(380);
    },
    /// A finger on the middle of the first thing a selector finds (or of the one that says `words`).
    async press(selector, words) {
      const where = () => page.ev(`(() => { const all = [...document.querySelectorAll(${JSON.stringify(selector)})]; const e = ${words === undefined ? 'all[0]' : `all.find((x) => x.textContent.trim() === ${JSON.stringify(words)})`}; if (!e) return null; e.scrollIntoView({ block: 'nearest', inline: 'nearest' }); const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2, r.width, r.height, innerHeight, visualViewport ? visualViewport.height : 0, visualViewport ? visualViewport.offsetTop : 0]; })()`);
      // (a finger waits until what it is after stands still, and the window with it: the keyboard coming up moves a form -
      // a moment after it was asked for, so that standing still once is not enough)
      let at = await where();
      for (let i = 0, still = 0; at && i < 30 && still < 3; i++) { await sleep(110); const now = await where(); still = now && now.every((v, k) => Math.abs(v - at[k]) < 1) ? still + 1 : 0; at = now; }
      if (!at) throw new Error(`nothing to press: ${selector} ${words || ''}`);
      await page.tap(at[0], at[1]);
      return at;
    },
    async type(text) { await send('Input.insertText', { text }); await sleep(80); },
    async key(key) {
      const vk = { Enter: 13, Escape: 27 }[key];
      const base = { key, code: key, windowsVirtualKeyCode: vk };
      await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...base });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
      await sleep(100);
    },
    close() { try { ws.close(); } catch { /* gone */ } },
  };
  return page;
}
const until = async (f, ms = 10000) => { for (let i = 0; i < ms / 150; i++) { try { const v = await f(); if (v) return v; } catch { /* not yet */ } await sleep(150); } return null; };
const pageAt = async (part, ms = 15000) => { const t = await until(async () => (await targets()).find((x) => x.type === 'page' && x.url.includes(part)), ms); return t ? attach(t) : null; };
/// The page of an open notebook, by the name of its file.
const book = (name) => pageAt('.kubushka.localhost/' + encodeURIComponent(name));

let failures = 0, done = 0;
const check = (name, ok, detail = '') => { done++; if (!ok) failures++; console.log(`${ok ? '  ok  ' : 'FAILED'} ${name}${ok || !detail ? '' : ' — ' + detail}`); };

let shell = null;
const start = async (...more) => {
  sh(`am start -W -n ${PKG}/.Main --es updates off --es lang en ${more.join(' ')}`);
  shell = await pageAt('shell.kubushka.localhost/shell.html');
  if (!shell) throw new Error('the overview did not come');
  await until(() => shell.ev('!!document.querySelector("#tabs .home")'));
  await sleep(500);
};
const stop = async () => { if (shell) shell.close(); shell = null; sh(`am force-stop ${PKG}`); pid = ''; await sleep(500); };

try {
  // ---------------------------------------------------------------- a clean slate: nothing kept, no folder, nothing lying about
  await stop();
  adb('install', '-r', apk);
  sh(`pm clear ${PKG}`);
  // (the chooser of the system begins where it was left: it is made to begin at the beginning)
  for (const p of sh('pm list packages documentsui').split('\n').map((l) => l.replace('package:', '').trim()).filter(Boolean)) sh(`pm clear ${p}`);
  sh(`rm -rf ${DIR}`);
  sh(`mkdir -p ${DIR}`);
  sh(`rm -f ${DOWN}/kubushka-test-* ${DOWN}/Journal*.zip`);
  sh('logcat -c');

  const cards = () => shell.ev('JSON.stringify([...document.querySelectorAll(".book[data-file]")].map((b) => [b.dataset.file, (b.querySelector(".meta") || { textContent: "" }).textContent, !!b.querySelector(".cover img"), [...b.querySelectorAll(".badge")].map((x) => x.textContent).join(), !!b.querySelector(".ribbon")]))').then(JSON.parse);
  const card = async (file) => (await cards()).find((c) => c[0] === file);
  const tabsNow = () => shell.ev('JSON.stringify([...document.querySelectorAll("#tabs .tab:not(.home)")].map((t) => [t.title, t.getAttribute("aria-selected") === "true", !!t.querySelector(".unsaved")]))').then(JSON.parse);
  const onStart = () => shell.ev('!document.querySelector("#start").classList.contains("under")');
  const toastNow = () => shell.ev('document.querySelector("#toast").hidden ? "" : document.querySelector("#toast").textContent');
  const barNow = () => shell.ev('document.querySelector("#bar").hidden ? null : [document.querySelector("#bar b").textContent, [...document.querySelectorAll("#bar .chip")].map((c) => c.textContent)]');
  const probe = async (pg) => { const v = await pg.ev('(window.kubushka || window.alea).probe()'); return typeof v === 'string' ? JSON.parse(v) : v; };
  /// What is under the three dots of a notebook: the groups are opened one after the other, until this button is there.
  const underDots = async (pg, which) => {
    const seen = async (what) => until(async () => { const q = await probe(pg); return what(q) ? q : null; }, 4000);
    if (!(await probe(pg)).more) await pg.tap(...(await probe(pg)).more_btn);
    let p = await seen((q) => q.more);
    for (let i = 0; p && !p[which] && i < p.groups.length; i++) {
      await pg.tap(...p.groups[i]);
      const q = await seen((q) => q[which] || q.groups_btn);
      if (!q || q[which]) return q && q[which];
      await pg.tap(...q.groups_btn);
      p = await seen((q) => q.groups.length);
    }
    return p && p[which];
  };
  const texts = (pg) => pg.ev('(window.kubushka || window.alea).notes()');
  const touched = (pg) => pg.ev('!!(window.kubushka || window.alea).ex.touched()');
  const ready = (pg) => until(async () => (await probe(pg)).blocks > 0, 25000);
  /// A finger on the pen of the first note. (Where the note is small print, the first tap only brings
  /// it close: the pen is then tapped again, where it stands now.)
  const penTap = async (pg) => {
    const [wide, tall] = await pg.ev('[innerWidth, innerHeight]');
    await until(async () => ((await probe(pg)).pens || []).length > 0);
    // (a phone shows a part of a sheet: a pen that is in the window, above the buttons - and where none is, the
    // finger slides the sheet along until one is)
    const inside = async () => { const p = await probe(pg); return (p.pens || []).find((q) => q[1] > 16 && q[1] < wide - 16 && q[2] > 16 && q[2] < tall - (p.bar_h || 0) - 16) || null; };
    for (let i = 0; i < 10; i++) {
      const pen = await until(inside, 1200);
      if (!pen) { await pg.slide(wide * 0.8, tall * 0.4, wide * 0.35, tall * 0.4); continue; }
      await pg.tap(pen[1], pen[2]);
      if (await until(async () => !!(await probe(pg)).edit, 1500)) return;
      await until(async () => !(await probe(pg)).flying, 3000);
    }
  };
  /// A finger on a note's pen, and words from the keyboard.
  const writeIn = async (pg, words) => {
    await penTap(pg);
    await until(async () => !!(await probe(pg)).edit);
    await pg.type(words);
    await pg.key('Escape');
    await sleep(400);
  };
  const menu = async (file, words) => {
    await shell.press(`.book[data-file=${JSON.stringify(file)}] .more`);
    await until(() => shell.ev('!!document.querySelector(".menu")'));
    if (words) await shell.press('.menu .chip', words);
    await sleep(300);
  };
  const home = async () => { await shell.press('#tabs .home'); await until(onStart); await sleep(300); };
  const tabX = (name) => shell.press(`#tabs .tab[title=${JSON.stringify(name)}] .x`);
  /// A finger on the notebook's own "save" - once nothing is being written and the button lies still (the keyboard
  /// of the phone takes a moment to go, and the foot of the window with it).
  const pressSave = async (pg) => {
    let last = '';
    const at = await until(async () => { const p = await probe(pg); const now = p.edit || !p.save_btn ? '' : JSON.stringify(p.save_btn); const still = now && now === last; last = now; if (!still) await sleep(250); return still ? p.save_btn : null; }, 12000);
    if (!at) throw new Error('no save to press');
    await pg.tap(...at);
  };
  const onDevice = (name) => pull(`${DIR}/${name}`).toString('utf8');
  const thumbs = () => own('ls files/thumbs 2>/dev/null').split('\n').map((s) => s.trim()).filter(Boolean);

  // ---------------------------------------------------------------- the first start: a folder is asked for, and given
  await start();
  const first = await shell.ev('JSON.stringify([document.documentElement.className, (document.querySelector(".nothing.first h2") || {}).textContent, document.querySelector("#row").hidden, document.querySelectorAll(".book").length, document.querySelector("#first-folder").getBoundingClientRect().height, isSecureContext])').then(JSON.parse);
  check('started for the first time it has no folder, and asks for one - in a window made for fingers',
    first[0] === 'phone' && first[1] === WORDS.en.first_folder && first[2] === true && first[3] === 0 && first[4] >= 36 && first[5] === true, JSON.stringify(first));
  screen('first.png');

  await shell.press('#first-folder');
  await until(async () => /documentsui/.test(front()), 8000);
  const chooser = front();
  // (from where the chooser begins, down into the folder that was made for this)
  const led = (await finger('Documents')) && (await finger(FOLDER)) && (await finger('USE THIS FOLDER')) && (await finger('ALLOW'));
  await until(async () => front() === PKG);
  const given = await until(() => shell.ev(`(() => { const h = document.querySelector(".nothing h2"); return h && h.textContent === ${JSON.stringify(WORDS.en.empty)} && !document.querySelector("#row").hidden && !document.querySelector("#new").disabled; })()`));
  await shell.press('#more');
  const says = await until(() => shell.ev('(document.querySelector("#panel code") || {}).textContent'));
  // (the button that opened the sheet of the settings closes it: it is not under it)
  await shell.press('#more');
  const shut = await until(() => shell.ev('document.querySelector("#panel").hidden'), 3000);
  check('the folder is chosen with the chooser of the system - and from then on the overview is that of this folder',
    /documentsui/.test(chooser) && led && given && says === 'Documents/' + FOLDER && shut, JSON.stringify([chooser, led, given, says, shut]));

  // ---------------------------------------------------------------- a new notebook: a file in the folder, open in a tab
  const noKeys = await shell.ev('innerHeight');
  await shell.press('#new');
  await until(() => shell.ev('!!document.querySelector(".new input")'));
  await shell.ev('document.querySelector(".new input").select()');
  await shell.type('Diary');
  // (the first keyboard of a phone that has just been started is slow to come: it would push the form away under the finger)
  await until(() => shell.ev(`innerHeight < ${noKeys - 100}`), 6000);
  await shell.press('.new .pip.c2');
  await shell.press('.new .foot .chip.on');
  let diary = await book('Diary.html');
  await ready(diary);
  let tabs = await tabsNow();
  const where = await diary.ev('JSON.stringify([location.href, isSecureContext, !!(window.crypto && crypto.subtle), !!window.__kubushkaHost, innerWidth])').then(JSON.parse);
  const asBuilt = asBuiltAndNamed(pull(`${DIR}/Diary.html`).toString('utf8'));
  check('a new notebook is given a name, a kind and a colour by touch: it is a file in the folder - the notebook as it was built, nothing added but its name for links - and opens in a tab, at an address of its own that counts as safe, in the language of the app',
    files().join() === 'Diary.html' && asBuilt && tabs.length === 1 && tabs[0][0] === 'Diary' && tabs[0][1] && /^http:\/\/[0-9a-f]{12}\.kubushka\.localhost\/Diary\.html\?lang=en$/.test(where[0]) && where[1] && where[2] && where[3] && where[4] > 300,
    JSON.stringify([files(), asBuilt, tabs, where]));
  screen('notebook.png');

  // ---------------------------------------------------------------- saving: into the file, in place
  await writeIn(diary, ' written on a phone');
  const dirty = await until(async () => (await tabsNow())[0][2]);
  const before = onDevice('Diary.html');
  await pressSave(diary);
  await until(async () => !(await touched(diary)));
  const clean = await until(async () => !(await tabsNow())[0][2]);
  let saved = onDevice('Diary.html');
  const info = inspect(saved);
  const pending = own('ls files/pending-* 2>/dev/null');
  check('what is written in a notebook is saved into its file, in place, by the notebook\'s own button - the tab says while it is not - and nothing is laid into the downloads instead',
    dirty && clean && asBuiltAndNamed(before) && saved.includes(' written on a phone') && !!info && info.notes > 0 && saved.trimEnd().endsWith('</html>') && program(saved).mark === program(built).mark && files().join() === 'Diary.html' && files(DOWN).every((f) => !/Diary/.test(f)) && pending === '',
    JSON.stringify([dirty, clean, asBuiltAndNamed(before), saved.includes(' written on a phone'), info, files(), files(DOWN), pending]));
  await writeIn(diary, ' - twice');
  await diary.ev('kubushka.save(), 0');
  await until(async () => !(await touched(diary)));
  saved = onDevice('Diary.html');
  check('saved a second time it is written again, over what the first saving left', saved.includes(' written on a phone - twice') && !!inspect(saved) && files().join() === 'Diary.html', JSON.stringify([saved.includes(' - twice'), files()]));

  // ---------------------------------------------------------------- the keyboard of the phone
  const tall = await diary.ev('innerHeight');
  await penTap(diary);
  const keysUp = await until(async () => { const p = await probe(diary); return p.edit && p.cover > 100 && p.bar_h === 0 && !p.save_btn ? p.cover : null; }, 10000);
  const sameShape = (await diary.ev('innerHeight')) === tall;
  screen('keyboard.png');
  await backKey();
  const keysDown = !!(await until(async () => { const p = await probe(diary); return p.cover === 0 && p.bar_h > 40 && !!p.save_btn; }, 10000));
  const stillThere = front() === PKG && (await tabsNow())[0][1] && !!(await probe(diary)).edit;
  await diary.key('Escape');
  await until(async () => !(await probe(diary)).edit);
  check('the keyboard of the phone lies over the foot of a notebook, which keeps its shape and puts its tools away for as long; the way back puts the keyboard away - not the notebook - and the tools are there again',
    !!keysUp && sameShape && keysDown && stillThere && !(await touched(diary)), JSON.stringify([keysUp, tall, sameShape, keysDown, stillThere]));

  // ---------------------------------------------------------------- the phone's own text field
  // A finger held on a note chooses it, and opens nothing; a tap on the chosen note opens it in the phone's own text field,
  // laid over the note, with the keyboard; a tap beside the field leaves the note, and the keyboard goes.
  const field = () => diary.ev('(() => { const q = document.getElementById("quill"), r = q.getBoundingClientRect(), cs = getComputedStyle(q); return [r.left, r.top, r.width, r.height, cs.opacity, cs.pointerEvents, document.activeElement === q, q.value.length]; })()');
  const [fw, fh] = await diary.ev('[innerWidth, innerHeight]');
  // (the fingers are the system's own here: put down on the screen, where the page shows that place)
  const onScreen = async (x, y) => {
    const [ih, dpr] = await diary.ev('[innerHeight, devicePixelRatio]');
    sh('uiautomator dump /sdcard/kubushka-ui.xml');
    const views = [...sh('cat /sdcard/kubushka-ui.xml').matchAll(/class="android\.webkit\.WebView"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/g)].map((m) => [+m[1], +m[2], +m[3], +m[4]]);
    const v = views.find((b) => Math.abs(b[3] - b[1] - ih * dpr) < 4) || views[views.length - 1] || [0, 0];
    return [Math.round(v[0] + x * dpr), Math.round(v[1] + y * dpr)];
  };
  const press = async (x, y, ms = 0) => { const [sx, sy] = await onScreen(x, y); sh(ms ? `input swipe ${sx} ${sy} ${sx} ${sy} ${ms}` : `input tap ${sx} ${sy}`); await sleep(900); };
  const fHeld = await until(async () => { const p = await probe(diary); return (p.words || []).find((q) => q[1] > 16 && q[1] < fw - 16 && q[2] > 60 && q[2] < fh - (p.bar_h || 0) - 16) || null; }, 4000);
  let fChose = null, fOpened = null, fOpen = null, fLeft = null, fShut = null;
  if (fHeld) {
    await press(fHeld[1], fHeld[2], 700);
    fChose = await probe(diary);
    // (where the note is now - the view stays where it is when a note is chosen)
    const again = (fChose.words || []).find((q) => q[0] === fHeld[0]) || fHeld;
    await press(again[1], again[2]);
    fOpened = await until(async () => { const p = await probe(diary); return p.edit && p.field && p.cover > 100 && !p.flying ? p : null; }, 10000);
    fOpen = await field();
    screen('field.png');
    const f = fOpened ? fOpened.field : [0, 200, 0, 0, 0];
    await press(fw / 2, f[1] > 90 ? f[1] - 30 : Math.min(f[1] + f[3] + 30, fh - (fOpened ? fOpened.cover : 0) - 30));
    fLeft = await until(async () => { const p = await probe(diary); return !p.edit && p.cover === 0 ? p : null; }, 10000);
    fShut = await field();
  }
  // the tools are signs in one row: the system's own finger rests on one, is told its name, and does nothing when it is lifted
  await until(async () => !(await probe(diary)).flying && (await probe(diary)).map_btn, 5000);
  const sBar = await probe(diary), [mx, my] = await onScreen(...sBar.map_btn);
  sh(`input swipe ${mx} ${my} ${mx} ${my} 2600 > /dev/null 2>&1 &`);
  const sNamed = await until(async () => (await probe(diary)).named, 2400);
  screen('named.png');
  await sleep(3000);
  const sLifted = await probe(diary);
  await press(...sLifted.map_btn);
  const sTapped = !!(await until(async () => (await probe(diary)).map, 4000));
  if (sTapped) { await press(...(await probe(diary)).map_btn); await until(async () => { const p = await probe(diary); return !p.map && !p.flying; }, 5000); }
  check('the tools of a notebook are signs in one row; a finger that rests on one is told its name and does nothing when it is lifted, a tap does what it stands for',
    sBar.compact && sBar.bar_h < 70 && !!sNamed && !sLifted.map && sLifted.named === '' && sTapped, JSON.stringify([sBar.compact, sBar.bar_h, sNamed, sLifted.map, sLifted.named, sTapped]));
  check('a finger held on a note chooses it and opens no text field; a tap on the chosen note opens it in the phone\'s own text field, which lies over it, with the keyboard; a tap beside it leaves the note, and the keyboard goes',
    !!fHeld && fChose.sel.blocks === 1 && !fChose.edit && !fChose.field && !!fOpened && fOpened.edit.id === fHeld[0] && fOpen[4] === '1' && fOpen[5] === 'auto' && fOpen[6] && Math.abs(fOpen[0] - fOpened.field[0]) < 2 && Math.abs(fOpen[1] - fOpened.field[1]) < 2
      && !!fLeft && fShut[4] === '0' && fShut[5] === 'none' && !fShut[6] && !(await touched(diary)),
    JSON.stringify([fHeld, fChose && [fChose.sel, !!fChose.edit, fChose.field], fOpened && [fOpened.edit.id, fOpened.field, fOpened.cover], fOpen, !!fLeft, fShut]));

  // ---------------------------------------------------------------- whose file it is
  push(built, `${DIR}/Other.html`);
  await home();
  await shell.ev('launcher.ask("books")');
  const otherId = await until(async () => shell.ev('(async () => { const b = (await launcher.ask("books")).find((x) => x.file === "Other.html"); return b ? b.id : ""; })()'));
  await shell.press('#tabs .tab[title="Diary"]');
  await sleep(400);
  const asked = await diary.ev(`(async () => {
    const here = location.href.split('?')[0], status = (p) => p.then((r) => r.status, () => 'refused');
    const etag = (await fetch(here, { method: 'HEAD', cache: 'no-store' })).headers.get('etag');
    const allow = (await fetch(here, { method: 'OPTIONS' })).headers.get('allow');
    const html = await (await fetch(here, { cache: 'no-store' })).text();
    const out = { etag, allow, whole: html.length };
    out.stale = await status(fetch(here, { method: 'PUT', headers: { 'If-Match': '"0-0"' }, body: html.replace('written on a phone', 'WRITTEN OVER') }));
    out.junk = await status(fetch(here, { method: 'PUT', headers: { 'If-Match': etag }, body: '<!DOCTYPE html><p>not a notebook' }));
    out.unnamed = await new Promise((res) => { const x = new XMLHttpRequest(); x.open('PUT', here); x.onloadend = () => res(x.status); x.send(html.replace('written on a phone', 'WRITTEN OVER')); });
    out.sibling = await status(fetch(location.origin + '/Other.html'));
    out.other = await status(fetch('http://${otherId}.kubushka.localhost/Other.html'));
    out.otherPut = await status(fetch('http://${otherId}.kubushka.localhost/Other.html', { method: 'PUT', body: html }));
    out.overview = await status(fetch('http://shell.kubushka.localhost/shell.html'));
    // a page shut into a frame of the notebook: it sees the app's door, and it is not opened to it
    const framed = (attrs, code) => new Promise((res) => {
      const f = document.createElement('iframe');
      for (const k in attrs) f.setAttribute(k, attrs[k]);
      const hear = (e) => { if (e.source === f.contentWindow) { removeEventListener('message', hear); f.remove(); res(e.data); } };
      addEventListener('message', hear);
      f.srcdoc = '<script>(async () => { const status = (p) => p.then((r) => r.status, () => "refused"); parent.postMessage(await (' + code + ')(), "*"); })()</' + 'script>';
      document.body.append(f);
      setTimeout(() => { removeEventListener('message', hear); f.remove(); res('silent'); }, 5000);
    });
    out.frame = await framed({ sandbox: 'allow-scripts' }, 'async () => { const door = window.KubushkaBook; let knock = "no door"; if (door) { try { door.begin("x", "frame-body"); door.part("x", "frame-body", ' + JSON.stringify(html.slice(0, 200)) + '); door.fileBegin("x", "f", "kubushka-test-frame.txt", "text/plain"); door.filePart("x", "f", "aGVsbG8="); door.fileEnd("x", "f"); knock = "knocked"; } catch (e) { knock = "threw"; } } return [await status(fetch(' + JSON.stringify(here) + ')), await status(fetch(' + JSON.stringify(here) + ', { method: "PUT", headers: { "X-Kubushka-Body": "frame-body" }, body: "" })), knock]; }');
    // the notebook's own address, led into a frame of it
    out.inFrame = await new Promise((res) => {
      const f = document.createElement('iframe');
      f.onload = () => { let v; try { v = [!!f.contentWindow.kubushka, f.contentDocument.body.textContent.length]; } catch (e) { v = 'shut'; } f.remove(); res(v); };
      f.src = here;
      document.body.append(f);
      setTimeout(() => res('silent'), 8000);
    });
    return JSON.stringify(out);
  })()`).then(JSON.parse);
  await sleep(800);
  const untouched = onDevice('Diary.html');
  check('a notebook reads and writes its own file and no other: not another notebook\'s, not the overview; not over what was written there meanwhile, and nothing that is no notebook - and a page in a frame of it neither reads nor writes it, nor hands a file to the app',
    /^"[0-9a-z]+-[0-9a-z]+"$/.test(asked.etag) && /PUT/.test(asked.allow) && asked.whole === saved.length && asked.stale === 412 && asked.junk === 422 && asked.unnamed === 400 && asked.sibling === 404 && asked.other === 'refused' && asked.otherPut === 'refused' && asked.overview === 'refused'
      && Array.isArray(asked.frame) && asked.frame[0] === 'refused' && asked.frame[1] === 'refused' && asked.frame[2] !== 'silent' && (asked.inFrame === 'shut' || (Array.isArray(asked.inFrame) && asked.inFrame[0] === false && asked.inFrame[1] === 0))
      && untouched === saved && !untouched.includes('WRITTEN OVER') && files(DOWN).every((f) => !/kubushka-test-frame/.test(f)),
    JSON.stringify(asked) + ' ' + (untouched === saved) + ' ' + files(DOWN));

  // ---------------------------------------------------------------- back to the overview; the name of the reader
  await backKey();
  const backHome = await until(onStart);
  const pictured = await until(async () => { const c = await card('Diary.html'); return c && c[2] && /\d/.test(c[1]) && c[4] ? c : null; }, 12000);
  await shell.press('#more');
  await until(() => shell.ev('!!document.querySelector("#me")'));
  await shell.press('#me');
  await until(() => shell.ev('document.activeElement.id === "me"'));
  await shell.type('Ada');
  await shell.ev('document.querySelector("#me").blur()');
  await until(() => shell.ev('(async () => (await launcher.ask("set", {})).me === "Ada")()'));
  await shell.ev('document.body.click()');
  await until(() => shell.ev('document.querySelector("#panel").hidden'));
  await shell.press('.book[data-file="Other.html"] .cover');
  let other = await book('Other.html');
  await ready(other);
  const names = [await other.ev('localStorage.getItem("kubushka.me")'), await diary.ev('localStorage.getItem("kubushka.me")'), await other.ev('location.search')];
  check('the way back of the phone leads to the overview, where the notebook that was left has its picture, its ribbon and its numbers; a name told to the app is known to notebooks opened after that - each keeps its own',
    backHome && !!pictured && thumbs().length === 1 && names[0] === 'Ada' && names[1] === null && names[2] === '?lang=en', JSON.stringify([backHome, pictured, thumbs(), names]));
  screen('overview.png');

  // ---------------------------------------------------------------- closing what is not saved
  await writeIn(other, ' a second thought');
  await until(async () => (await tabsNow()).find((t) => t[0] === 'Other')[2]);
  await tabX('Other');
  const asks = await until(barNow);
  const laid = await until(async () => { const r = JSON.parse(await other.ev('JSON.stringify([innerHeight])')); const b = await shell.ev('document.querySelector("#bar").offsetHeight + document.querySelector("#strip").offsetHeight'); const d = JSON.parse((await targets()).find((x) => x.url.includes('/Other.html')).description); return Math.abs(d.screenY - JSON.parse((await targets()).find((x) => x.url.includes('shell.html')).description).screenY - b * (await shell.ev('devicePixelRatio'))) < 3 ? [r, b, d.screenY] : null; }, 4000);
  screen('unsaved.png');
  await shell.press('#bar .chip', WORDS.en.stay);
  const stays = !!(await until(async () => (await barNow()) === null)) && (await tabsNow()).some((t) => t[0] === 'Other' && t[2]);
  await tabX('Other');
  await until(barNow);
  await shell.press('#bar .chip', WORDS.en.close_anyway);
  const closed = await until(async () => !(await tabsNow()).some((t) => t[0] === 'Other'));
  const notInFile = !onDevice('Other.html').includes('a second thought');
  await home();
  await shell.press('.book[data-file="Other.html"] .cover');
  other = await book('Other.html');
  await ready(other);
  const draft = await until(async () => (await texts(other)).includes('a second thought') && (await touched(other)), 8000);
  await tabX('Other');
  await until(barNow);
  await shell.press('#bar .chip', WORDS.en.save);
  const gone = await until(async () => !(await tabsNow()).some((t) => t[0] === 'Other'), 15000);
  const inFile = onDevice('Other.html').includes('a second thought');
  check('closing a notebook that is not saved asks first, under the strip, where the notebook makes room for it: stay, close anyway - then it is kept as a draft and is there when the notebook is opened again - or save, and it is in the file',
    !!asks && asks[1].length === 3 && !!laid && stays && closed && notInFile && draft && gone && inFile, JSON.stringify([asks, laid, stays, closed, notInFile, draft, gone, inFile]));

  // ---------------------------------------------------------------- another name, a copy, a colour, the trash
  await home();
  await menu('Other.html', WORDS.en.rename);
  await until(() => shell.ev('!!document.querySelector(".cap input")'));
  await shell.ev('document.querySelector(".cap input").select()');
  await shell.type('Diary');
  await shell.key('Enter');
  const refused = await until(async () => (await toastNow()) === WORDS.en.exists);
  await menu('Other.html', WORDS.en.rename);
  await until(() => shell.ev('!!document.querySelector(".cap input")'));
  await shell.ev('document.querySelector(".cap input").select()');
  await shell.type('Größe 2: Ωmega');
  await shell.key('Enter');
  const renamed = await until(async () => files().includes('Größe 2 Ωmega.html'));
  await until(() => card('Größe 2 Ωmega.html'));
  await menu('Größe 2 Ωmega.html', WORDS.en.duplicate);
  const copied = await until(async () => files().includes('Größe 2 Ωmega 2.html'));
  await until(() => card('Größe 2 Ωmega 2.html'));
  // the three dots stand in the middle of their button, and the menu they open stays in the window - whichever card it hangs from
  const dots = await shell.ev(`(() => { const b = document.querySelector('.cap .more'), r = document.createRange(); r.selectNodeContents(b); const t = r.getBoundingClientRect(), o = b.getBoundingClientRect(); return (t.left + t.right) / 2 - (o.left + o.right) / 2; })()`);
  const hangs = [];
  for (const f of await shell.ev(`[...document.querySelectorAll('.book[data-file]')].map((b) => b.dataset.file)`)) {
    await menu(f);
    hangs.push(await shell.ev(`(() => { const r = document.querySelector('.menu').getBoundingClientRect(); return [Math.round(r.left), Math.round(innerWidth - r.right)]; })()`));
    if (hangs.length === 1) screen('menu.png');
    await shell.ev('document.body.click()');
    await sleep(200);
  }
  check('in the overview the three dots stand in the middle of their button, and the menu of a card stays in the window', Math.abs(dots) < 2.5 && hangs.length >= 2 && hangs.every((h) => h[0] >= 0 && h[1] >= 0), JSON.stringify([dots, hangs]));
  await menu('Größe 2 Ωmega 2.html');
  await shell.press('.menu .pip.c4');
  const coloured = await until(async () => (await card('Größe 2 Ωmega 2.html'))[4]);
  await shell.ev('document.body.click()');
  await menu('Größe 2 Ωmega 2.html', WORDS.en.del);
  const asksTrash = await until(() => shell.ev('(document.querySelector(".confirm p") || {}).textContent'));
  // (a cover is small on a phone: the question stands below it, with its buttons, and in the window)
  const below = await shell.ev(`(() => { const c = document.querySelector('.confirm'), r = c.getBoundingClientRect(), cover = c.closest('.book').querySelector('.cover').getBoundingClientRect(); return [!c.closest('.cover'), r.top >= cover.bottom - 1, [...c.querySelectorAll('.chip')].every((b) => { const q = b.getBoundingClientRect(); return q.left >= 0 && q.right <= innerWidth; })]; })()`);
  screen('trash.png');
  check('whether a notebook is to go to the trash is asked below its cover, not upon it', below.every(Boolean), JSON.stringify(below));
  await shell.press('.confirm .chip.red');
  const thrown = await until(async () => !files().includes('Größe 2 Ωmega 2.html'));
  const bin = files(`${DIR}/.trash`);
  check('a notebook is given another name, copied, given a colour and thrown away - after a question, into a trash that lies in the folder, where it can be taken back from; a name that is taken is refused',
    refused && renamed && !files().includes('Other.html') && copied && coloured && /Größe 2 Ωmega 2/.test(asksTrash) && thrown && bin.length === 1 && /^Größe 2 Ωmega 2 \d{4}-\d\d-\d\d \d\d\.\d\d\.\d\d\.html$/.test(bin[0]) && !!inspect(pull(`${DIR}/.trash/${bin[0]}`).toString('utf8')),
    JSON.stringify([refused, renamed, files(), copied, coloured, asksTrash, thrown, bin]));

  // an open notebook that is renamed stays open under its new name
  await shell.press('#tabs .tab[title="Diary"]');
  await sleep(300);
  await home();
  await menu('Diary.html', WORDS.en.rename);
  await until(() => shell.ev('!!document.querySelector(".cap input")'));
  await shell.ev('document.querySelector(".cap input").select()');
  await shell.type('Journal');
  await shell.key('Enter');
  await until(async () => files().includes('Journal.html'));
  const journal = await book('Journal.html');
  await ready(journal);
  tabs = await tabsNow();
  check('an open notebook that is renamed stays open under its new name, with what is in it', tabs.length === 1 && tabs[0][0] === 'Journal' && (await texts(journal)).includes('written on a phone - twice') && !files().includes('Diary.html'), JSON.stringify([tabs, files()]));
  diary = journal;

  // ---------------------------------------------------------------- an empty one, and one made from a template
  await home();
  await shell.press('#new');
  await until(() => shell.ev('!!document.querySelector(".new input")'));
  await shell.press('.new .kinds .chip', WORDS.en.blank);
  await shell.ev('document.querySelector(".new input").select()');
  await shell.type('Plain');
  await shell.press('.new .foot .chip.on');
  const plain = await book('Plain.html');
  await until(async () => { try { return (await probe(plain)).blocks >= 0; } catch { return false; } }, 25000);
  const plainInfo = inspect(onDevice('Plain.html'));
  await home();
  await menu('Journal.html', WORDS.en.as_template);
  await until(async () => /template/.test((await card('Journal.html'))[3]));
  await shell.press('#new');
  await until(() => shell.ev('!!document.querySelector(".new .kinds .tpl")'));
  await shell.press('.new .kinds .tpl');
  const named = await until(async () => { const v = await shell.ev('document.querySelector(".new input").value'); return v !== WORDS.en.default_name ? v : null; }, 4000);
  await shell.press('.new .foot .chip.on');
  const fromTpl = await book('Journal 2.html');
  await ready(fromTpl);
  // (alike but for their names for links - which they both have, and which differ)
  const [tplA, tplB] = [onDevice('Journal.html'), onDevice('Journal 2.html')];
  const same = unnamed(tplA) === unnamed(tplB) && !!nameOf(tplA) && !!nameOf(tplB) && nameOf(tplA) !== nameOf(tplB);
  await home();
  const marks = [(await card('Journal.html'))[3], (await card('Journal 2.html'))[3]];
  await menu('Journal.html', WORDS.en.no_template);
  check('an empty notebook keeps how it works out of sight; a notebook marked as a template can be copied into a new one, named after it: a file of its own with the same notes and a name for links of its own, and no template itself',
    !!plainInfo && plainInfo.plain && plainInfo.fresh && named === 'Journal 2' && same && /template/.test(marks[0]) && marks[1] === '', JSON.stringify([plainInfo, named, same, marks]));
  for (const name of ['Plain', 'Journal 2']) { await tabX(name); await until(async () => !(await tabsNow()).some((t) => t[0] === name)); }

  // ---------------------------------------------------------------- a notebook that carries an earlier Kubushka
  const earlier = onDevice('Journal.html').replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b);
  push(earlier, `${DIR}/Earlier.html`);
  // (another program of the same number, and a later one: neither is offered anything)
  const numbered = (v) => onDevice('Journal.html').replace(/^(version\s*=\s*")([^"]+)(")/m, (_, a, n, b) => a + (v || n) + b + '\n# another one');
  push(numbered(''), `${DIR}/Beside.html`);
  push(numbered('99.0.0'), `${DIR}/Ahead.html`);
  await shell.ev('launcher.ask("books")');
  const offered = await until(() => shell.ev('!!document.querySelector(".book[data-file=\\"Earlier.html\\"] .chip.update")'));
  const left = await until(() => shell.ev('["Beside.html", "Ahead.html"].every((f) => document.querySelector(`.book[data-file="${f}"]`)) && [...document.querySelectorAll(".chip.update")].map((c) => c.closest(".book").dataset.file).join()'));
  const othersDiffer = [numbered(''), numbered('99.0.0')].every((h) => program(h).mark !== program(built).mark) && program(numbered('')).version === program(built).version;
  sh(`rm -f ${DIR}/Beside.html ${DIR}/Ahead.html`);
  await shell.ev('launcher.ask("books")');
  await until(() => shell.ev('!document.querySelector(".book[data-file=\\"Beside.html\\"], .book[data-file=\\"Ahead.html\\"]")'));
  await shell.press('.book[data-file="Earlier.html"] .chip.update');
  const told = await until(async () => (await toastNow()) === WORDS.en.updated.replace('{}', 'Earlier'), 20000);
  const renewed = onDevice('Earlier.html');
  const kept = own('ls files/library-*/before-update 2>/dev/null');
  check('a notebook that carries an earlier Kubushka has "update" on its card: it is given the app\'s own program, its notes stay as they are, and what it was before is kept by the app; one of the same number or a later one is offered nothing',
    offered && left === 'Earlier.html' && othersDiffer && told && program(renewed).mark === program(built).mark && renewed.includes('written on a phone - twice') && /Earlier\.html$/.test(kept) && !(await shell.ev('!!document.querySelector(".chip.update")')),
    JSON.stringify([offered, left, othersDiffer, told, program(renewed), kept]));

  // ---------------------------------------------------------------- under lock: no picture
  await shell.press('.book[data-file="Earlier.html"] .cover');
  let locked = await book('Earlier.html');
  await ready(locked);
  // (a picture is taken of a notebook that has had a moment to draw itself)
  await sleep(2600);
  await home();
  const hadPicture = await until(async () => (await card('Earlier.html'))[2], 12000);
  const pictures = thumbs().length;
  await shell.press('#tabs .tab[title="Earlier"]');
  await sleep(600);
  await locked.tap(...await underDots(locked, 'lock_btn'));
  await until(() => locked.ev('!!document.getElementById("lock")'));
  await locked.ev(`(() => { const f = document.getElementById('lock'), i = f.querySelectorAll('input'); ['sesame', 'sesame'].forEach((w, k) => { i[k].value = w; }); f.requestSubmit(); })()`);
  const sealed = await until(() => locked.ev('kubushka.locked()'), 20000);
  await locked.ev('kubushka.save(), 0');
  await until(async () => !(await touched(locked)), 20000);
  await tabX('Earlier');
  await until(async () => !(await tabsNow()).some((t) => t[0] === 'Earlier'));
  await home();
  const under = await until(async () => { const c = await card('Earlier.html'); return c && /locked/.test(c[3]) && !c[2] ? c : null; }, 10000);
  const fewer = await until(() => thumbs().length === pictures - 1, 5000);
  const sealedFile = onDevice('Earlier.html');
  check('a notebook under lock has no picture in the overview, and its file tells nothing of what is in it', !!hadPicture && sealed && !!under && fewer && !sealedFile.includes('written on a phone') && inspect(sealedFile).locked, JSON.stringify([hadPicture, sealed, under, thumbs().length, pictures]));

  // ---------------------------------------------------------------- languages, and paper by day and by night
  const scheme = (pg) => pg.ev('matchMedia("(prefers-color-scheme: dark)").matches');
  const panel = async () => { if (await shell.ev('document.querySelector("#panel").hidden')) await shell.press('#more'); await until(() => shell.ev('!document.querySelector("#panel").hidden')); };
  await panel();
  await shell.press('#panel .chip', WORDS.en.dark);
  const darkShell = await until(() => scheme(shell), 6000);
  const darkBook = await until(() => scheme(diary), 6000);
  screen('dark.png');
  await panel();
  await shell.press('#panel .chip', WORDS.en.light);
  const lightAgain = await until(async () => !(await scheme(shell)) && !(await scheme(diary)), 6000);
  await panel();
  await shell.press('#panel .chip', WORDS.ar.name_of);
  const rtl = await until(() => shell.ev('document.documentElement.dir === "rtl" && document.documentElement.lang === "ar"'));
  const motto = await shell.ev('document.querySelector("#motto").textContent');
  screen('arabic.png');
  await stop();
  await start();
  const keptLang = await shell.ev('JSON.stringify([document.documentElement.lang, document.documentElement.dir, matchMedia("(prefers-color-scheme: dark)").matches])');
  await panel();
  await shell.press('#panel .chip', WORDS.en.name_of);
  await until(() => shell.ev('document.documentElement.lang === "en"'));
  await panel();
  await shell.press('#panel .chip', WORDS.en.as_device);
  await sleep(500);
  await shell.ev('document.body.click()');
  check('the app speaks the fourteen languages - those written from the right, from the right - and paper is light or dark for it and its notebooks alike; both are kept',
    darkShell && darkBook && lightAgain && rtl && motto === WORDS.ar.motto && keptLang === '["ar","rtl",false]' && (await shell.ev('document.documentElement.lang')) === 'en', JSON.stringify([darkShell, darkBook, lightAgain, rtl, motto, keptLang]));

  // ---------------------------------------------------------------- put away by the phone, and there again
  await shell.press('.book[data-file="Journal.html"] .cover');
  diary = await book('Journal.html');
  await ready(diary);
  await writeIn(diary, ' and a draft');
  sh('input keyevent 3');
  // (the draft is written the moment the notebook goes out of sight - and the browser in the app takes up to five
  // seconds to lay it down for good: an app that is put away sooner than that after it was left has lost it)
  await sleep(6500);
  sh(`am kill ${PKG}`);
  const killed = await until(() => sh(`pidof ${PKG}`) === '', 8000);
  pid = '';
  await start();
  diary = await book('Journal.html');
  const back = !!diary && await ready(diary);
  tabs = await tabsNow();
  const draftKept = back && await until(async () => (await texts(diary)).includes(' and a draft'), 8000);
  check('put away by the phone while it was out of sight, the app has the notebook open again when it is come back to - with what was written and not yet saved',
    killed && back && tabs.length === 1 && tabs[0][0] === 'Journal' && tabs[0][1] && draftKept, JSON.stringify([killed, back, tabs, draftKept]));
  await diary.ev('kubushka.save(), 0');

  // ---------------------------------------------------------------- the whole screen
  {
    // (the bars of the phone - the clock above, the keys below - as the system says they stand)
    const barsShown = () => /mSource=InsetsSource[^\n]*type=statusBars[^\n]*visible=true/.test(sh('dumpsys window displays'));
    // (a note that is still being written is closed first: a tap beside it would do no more than that)
    const writing = !!(await probe(diary)).edit;
    if (writing) { await diary.key('Escape'); await sleep(500); }
    const before = await probe(diary);
    const size0 = JSON.parse(await diary.ev('JSON.stringify([innerWidth, innerHeight])'));
    const bars0 = barsShown();
    const square = await underDots(diary, 'whole_btn');
    if (square) await diary.tap(...square);
    const took = await until(async () => (await probe(diary)).whole === 2, 6000);
    await sleep(600);
    const size1 = JSON.parse(await diary.ev('JSON.stringify([innerWidth, innerHeight])'));
    const bars1 = barsShown();
    screen('whole.png');
    const give = await underDots(diary, 'whole_btn');
    if (give) await diary.tap(...give);
    const gave = await until(async () => (await probe(diary)).whole === 1, 6000);
    await sleep(600);
    const size2 = JSON.parse(await diary.ev('JSON.stringify([innerWidth, innerHeight])'));
    const bars2 = barsShown();
    // (and the phone's own way back gives the screen back as well, and leaves the notebook open)
    await diary.tap(...await underDots(diary, 'whole_btn'));
    const tookAgain = await until(async () => (await probe(diary)).whole === 2, 6000);
    sh('input keyevent 4');
    const backGave = await until(async () => (await probe(diary)).whole === 1, 6000);
    check('a row under the three dots of a notebook gives it the whole screen - the bars of the phone go - and gives the screen back; so does the phone\'s own way back, and the notebook stays open',
      !!square && before.whole === 1 && took && bars0 && !bars1 && size1[1] > size0[1] && gave && bars2 && size2[1] === size0[1] && tookAgain && backGave && front() === PKG,
      JSON.stringify([writing, before.bar_h, before.cover, before.whole, square, took, bars0, bars1, size0, size1, gave, bars2, size2, tookAgain, backGave]));
  }
  await until(async () => !(await touched(diary)));
  // (saved, the draft is let go - and that, too, the browser in the app lays down some seconds late. What follows
  // puts other words into the file than were ever saved from here: beside those a draft that was never let go
  // would rightly be kept, as something the file does not hold)
  await sleep(6500);

  // ---------------------------------------------------------------- a saving that was cut short
  const mark = /^"([0-9a-z]+)-([0-9a-z]+)"$/.exec(await diary.ev('fetch(location.href.split("?")[0], { method: "HEAD", cache: "no-store" }).then((r) => r.headers.get("etag"))'));
  const nowFile = onDevice('Journal.html');
  await stop();
  const journalDir = own('ls -d files/pending-*').split('\n')[0].trim();
  const lay = (name, said, text) => {
    const h = createHash('sha1').update(name).digest('hex');
    push(text, '/data/local/tmp/kubushka-test-part');
    push(said + '\n' + name, '/data/local/tmp/kubushka-test-name');
    own(`cp /data/local/tmp/kubushka-test-part ${journalDir}/${h}.part && cp /data/local/tmp/kubushka-test-name ${journalDir}/${h}.name`);
  };
  // (stopped before the file was reached: what lay there lies there still - and half written: what lies there is no notebook)
  lay('Journal.html', parseInt(mark[1], 36) + ' ' + parseInt(mark[2], 36), nowFile.replace(' and a draft', ' and what was meant'));
  const whole = onDevice('Größe 2 Ωmega.html');
  push(whole.slice(0, whole.length >> 1), `${DIR}/Größe 2 Ωmega.html`);
  lay('Größe 2 Ωmega.html', '1 1', whole.replace('a second thought', 'a thought made whole'));
  // (and a file that somebody else has written whole since: that is not written over)
  lay('Plain.html', '1 1', nowFile.replace(' and a draft', ' beside it'));
  const plainWas = onDevice('Plain.html');
  await start();
  const made = await until(() => onDevice('Journal.html').includes(' and what was meant') && onDevice('Größe 2 Ωmega.html').includes('a thought made whole') && files().some((f) => /^Plain \d{4}-/.test(f)), 10000);
  const beside = files().find((f) => /^Plain \d{4}-/.test(f));
  check('a saving that was cut short - before the file was reached, or in the middle of it - is made whole when the app starts again; and a notebook somebody else has written since is not written over: what was meant for it is laid beside it',
    !!made && !!inspect(onDevice('Journal.html')) && !!inspect(onDevice('Größe 2 Ωmega.html')) && onDevice('Plain.html') === plainWas && !!beside && onDevice(beside).includes(' beside it') && own(`ls ${journalDir}`) === '',
    JSON.stringify([made, beside, own(`ls ${journalDir}`), files()]));

  // ---------------------------------------------------------------- what a notebook asks of the phone
  await until(async () => (await tabsNow()).length === 1 || (await cards()).length > 0);
  await shell.press('.book[data-file="Journal.html"] .cover');
  diary = await book('Journal.html');
  await ready(diary);
  await diary.ev(`(() => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob(['handed out'], { type: 'text/plain' })); a.download = 'kubushka-test-out.txt'; a.click(); })()`);
  const out = await until(() => files(DOWN).find((f) => /^kubushka-test-out/.test(f)), 8000);
  const outSays = await until(async () => (await toastNow()) === WORDS.en.in_downloads.replace('{}', out), 4000);
  const outText = out ? pull(`${DOWN}/${out}`).toString('utf8') : '';
  await diary.ev('window.print(), 0');
  const printing = await until(() => /print/.test(front()), 8000);
  await backToApp();
  await diary.ev(`(() => { const i = document.createElement('input'); i.type = 'file'; i.id = 'kubushka-test-file'; i.style.display = 'none'; document.body.append(i); i.click(); })()`);
  const choosing = await until(() => /documentsui|photopicker|providers\.media/.test(front()), 8000);
  await backToApp();
  await sleep(500);
  // a file the notebook carries, opened in a window of its own: shown over the notebook - and what cannot be shown is handed out
  const over = async () => (await targets()).find((x) => x.type === 'page' && x.url.startsWith('blob:'));
  await diary.ev(`window.open(URL.createObjectURL(new Blob(['<!DOCTYPE html><title>kept in the notebook</title><h1>a file the notebook carries</h1><script>document.title = "it runs"</' + 'script>'], { type: 'text/html' })), '_blank', 'noopener'), 0`);
  const shownOver = await until(async () => { const t = await over(); return t && t.title ? t.title : null; }, 8000);
  screen('file.png');
  await backKey();
  const shutAgain = await until(async () => !(await over()), 5000) && front() === PKG && (await tabsNow()).some((t) => t[0] === 'Journal' && t[1]);
  await diary.ev(`window.open(URL.createObjectURL(new Blob(['PK-not-really'], { type: 'application/zip' })), '_blank', 'noopener'), 0`);
  const zipped = await until(() => files(DOWN).find((f) => /^Journal.*\.zip$/.test(f)), 8000);
  await until(async () => !(await over()), 5000);
  await diary.ev(`window.open(location.origin + '/' + encodeURIComponent('Plain.html'), '_blank', 'noopener'), 0`);
  const led2 = await until(async () => (await tabsNow()).some((t) => t[0] === 'Plain' && t[1]), 10000);
  check('a file a notebook hands out is laid into the downloads of the phone; printing is the phone\'s own; a file for a note is chosen with the phone\'s chooser; a file the notebook carries is shown over it - shown, not run - until the way back is taken, and one that cannot be shown is handed out; and a link to another notebook of the folder opens it in a tab',
    !!out && outSays && outText === 'handed out' && printing && choosing && shownOver === 'kept in the notebook' && shutAgain && !!zipped && led2, JSON.stringify([out, outSays, outText, printing, choosing, shownOver, shutAgain, zipped, led2, front()]));

  // ---------------------------------------------------------------- taken in; the folder, in the files of the phone
  sh(`mkdir -p ${DIR}/deeper`);
  push(built, `${DIR}/deeper/Taken.html`);
  push('<!DOCTYPE html><title>a page</title><p>no notebook', `${DIR}/deeper/Page.html`);
  await home();
  const takeIn = async (name) => {
    await panel();
    await shell.press('#panel .chip', WORDS.en.take_in);
    await until(() => /documentsui/.test(front()), 8000);
    // (the chooser begins where it was the last time: in the folder of the notebooks)
    const found = (await finger('deeper', 5000)) && (await finger(name, 5000));
    if (!found) await backToApp();
    await until(() => front() === PKG, 8000);
    const said = await until(toastNow, 6000);
    await shell.ev('document.body.click()');
    return said;
  };
  const tookSays = await takeIn('Taken.html');
  const tookFile = files().includes('Taken.html') && onDevice('Taken.html') === built && !!(await until(() => card('Taken.html')));
  const noSays = await takeIn('Page.html');
  const noFile = !files().includes('Page.html');
  await menu('Taken.html', WORDS.en.reveal);
  const revealed = await until(() => /documentsui/.test(front()), 8000) && !!(await until(() => { const there = shown().map((n) => n.text), mine = files(); return there.includes(FOLDER) && there.some((x) => mine.includes(x)); }, 8000));
  await backToApp();
  check('a notebook that lies elsewhere is taken into the folder, with the chooser of the phone - a file that is no notebook is not; and "show in folder" opens the folder in the files of the phone',
    tookSays === WORDS.en.taken_in.replace('{}', 'Taken') && tookFile && noSays === WORDS.en.not_notebook.replace('{}', 'Page.html') && noFile && revealed, JSON.stringify([tookSays, tookFile, noSays, noFile, revealed, files(), front()]));

  // ---------------------------------------------------------------- a page that is no notebook
  const pageText = '<!DOCTYPE html><title>a page</title><p>no notebook';
  push(pageText, `${DIR}/Loose page.html`);
  await shell.ev('launcher.ask("books").then(() => 0)');
  const unlisted = !(await card('Loose page.html')) && files().includes('Loose page.html');
  const notMine = JSON.parse(await shell.ev(`(async () => JSON.stringify([await launcher.ask('rename', 'Loose page.html', 'Mine'), await launcher.ask('duplicate', 'Loose page.html'), await launcher.ask('trash', 'Loose page.html'), await launcher.ask('update', 'Loose page.html'), (await launcher.ask('open', 'Loose page.html')) || null]))()`));
  const before2 = (await tabsNow()).length;
  sh(`am start -W -a android.intent.action.VIEW -t text/html -d 'content://com.android.externalstorage.documents/tree/primary%3ADocuments%2F${FOLDER}/document/primary%3ADocuments%2F${FOLDER}%2FLoose%20page.html' -n ${PKG}/.Main`);
  const turnedAway = await until(async () => (await toastNow()) === WORDS.en.not_notebook.replace('{}', 'Loose page.html'), 8000);
  check('a page that is no notebook is nobody\'s business here: it is not among the notebooks, not renamed, copied, thrown away or given the app\'s program - whoever asks - and "open with Kubushka" turns it away',
    unlisted && notMine.slice(0, 4).every((r) => r && r.error === 'not_a_notebook') && notMine[4] === null && !!turnedAway && (await tabsNow()).length === before2 && onDevice('Loose page.html') === pageText && !files().some((f) => /^Mine|Loose page \d/.test(f)),
    JSON.stringify([unlisted, notMine, turnedAway, await tabsNow(), files()]));
  sh(`rm -f '${DIR}/Loose page.html'`);

  // ---------------------------------------------------------------- what another app shares with this one
  // (words and a link as any app would send them; a file as only a test can: by a path swInto the app's own keeping,
  // which the app takes from nobody else)
  const inBook = (pg) => pg.ev('JSON.stringify(JSON.parse((window.kubushka || window.alea).notes()).dice.map((d) => (d.f || []).flatMap((f) => (f && f.b) || []).map((b) => b[5])))').then(JSON.parse);
  const asking = () => shell.ev('JSON.stringify([!document.querySelector("#share").hidden, document.querySelector("#share").textContent, document.documentElement.classList.contains("sharing")])').then(JSON.parse);
  // (nothing written that is not saved - where the view stands is another matter)
  const unsaved = (pg) => pg.ev('!!kubushka.ex.changed()');
  await home();
  sh(`am start -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT 'https://example.org/shared' --es android.intent.extra.SUBJECT 'A shared page' -n ${PKG}/.Main`);
  const swAsked = await until(async () => { const q = await asking(); return q[0] && q[2] && q[1].includes('A shared page') ? q : null; }, 10000);
  await shell.press('.book[data-file="Journal.html"] .cover');
  let swInto = await book('Journal.html');
  await ready(swInto);
  const swLinkNote = '[A shared page](https://example.org/shared)';
  const swLaid = await until(async () => (await inBook(swInto)).find((d) => d.includes(swLinkNote)), 15000);
  await until(async () => !(await unsaved(swInto)), 15000);
  const swLaidSaved = onDevice('Journal.html').includes('[A shared page](https:');
  const swAnswered = !(await asking())[0];
  // a picture, with what is said about it - swInto the notebook that is open already
  push(Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==', 'base64'), '/data/local/tmp/kubushka-pic.png');
  sh(`run-as ${PKG} sh -c 'mkdir -p cache/t && cat > cache/t/pic.png' < /data/local/tmp/kubushka-pic.png`);
  sh(`am start -a android.intent.action.SEND -t image/png --es android.intent.extra.TEXT 'seen on the way' --eu android.intent.extra.STREAM file:///data/user/0/${PKG}/cache/t/pic.png -n ${PKG}/.Main`);
  const swAsked2 = await until(async () => { const q = await asking(); return q[0] && q[1].includes('seen on the way') && q[1].includes('pic.png') ? q : null; }, 10000);
  const swOnStart2 = await onStart();
  await shell.press('.book[data-file="Journal.html"] .cover');
  const swPictured = await until(async () => (await inBook(swInto)).find((d) => d.includes('seen on the way\n\n![](pic.png)')), 15000);
  await until(async () => !(await unsaved(swInto)), 15000);
  const swPicSaved = onDevice('Journal.html').includes('data-file="pic.png"');
  // not after all: the question goes, and a notebook pressed is just opened
  sh(`am start -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT 'never mind' -n ${PKG}/.Main`);
  await until(async () => (await asking())[0], 10000);
  await shell.press('#share-drop');
  const swDropped = !!(await until(async () => !(await asking())[0], 8000));
  await shell.press('.book[data-file="Journal.html"] .cover');
  await sleep(1500);
  const swUntouched = !(await inBook(swInto)).some((d) => d.some((t) => t.includes('never mind'))) && !(await unsaved(swInto));
  await home();
  check('what another app shares with this one - words, a link, a picture - is laid into the notebook the reader presses on the overview: on a die of its own that held nothing, and saved with it; said "cancel", nothing is laid anywhere',
    !!swAsked && !!swLaid && swLaid.length === 1 && swLaidSaved && swAnswered && !!swAsked2 && swOnStart2 && !!swPictured && swPictured.length === 1 && swPicSaved && swDropped && swUntouched,
    JSON.stringify([swAsked, swLaid, swLaidSaved, swAnswered, swAsked2, swOnStart2, swPictured, swPicSaved, swDropped, swUntouched]));

  // ---------------------------------------------------------------- what somebody else writes into the folder meanwhile
  // (an app that keeps the folder the same on other devices, say. Here: the notebook as it lies open, with one
  // note more, written over its file from outside the app)
  const outsideWrite = async (pg, path, stamp, words) => {
    const st = JSON.parse(await texts(pg));
    st.stamp = stamp;
    st.dice.flatMap((d) => d.f || []).find((f) => f && typeof f === 'object' && Array.isArray(f.b)).b.push([st.next++, 0.5, 0.9, 0.3, 0.02, words]);
    push(pull(path).toString('utf8').replace(/(<script[^>]*id="store"[^>]*>)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(st) + b), path);
  };
  await shell.press('.book[data-file="Journal.html"] .cover');
  await sleep(1200);
  // (the notebook is kept from looking by itself, as it also does now and then: it is the app's telling that is checked)
  await swInto.ev('window.sameWindow = 1; kubushka.watch(false)');
  await outsideWrite(swInto, `${DIR}/Journal.html`, 'outside-1', 'carried here from another device');
  const lvTold = !!(await until(() => swInto.ev('kubushka.stamp() === "outside-1"'), 6000));
  const lvThen = await swInto.ev('JSON.stringify([kubushka.notes().includes("carried here from another device"), !!kubushka.ex.changed(), window.sameWindow, kubushka.probe().toast || ""])').then(JSON.parse);
  await swInto.ev('kubushka.watch(true)');
  // … and beside something that is written here and not saved: both are there, and saving writes both
  await writeIn(swInto, ' - written here meanwhile');
  await outsideWrite(swInto, `${DIR}/Journal.html`, 'outside-2', 'and once more');
  const lvBoth = !!(await until(() => swInto.ev('kubushka.stamp() === "outside-2"'), 10000)) && (await swInto.ev('kubushka.notes().includes("and once more") && kubushka.notes().includes(" - written here meanwhile")')) && (await unsaved(swInto));
  await pressSave(swInto);
  await until(async () => !(await touched(swInto)), 15000);
  const lvFile = onDevice('Journal.html'), lvSaved = lvFile.includes('carried here from another device') && lvFile.includes('and once more') && lvFile.includes(' - written here meanwhile');
  await home();
  check('what somebody else writes into the file of a notebook that lies open is taken in at once - the app is told by the folder, and tells the notebook -, which stays saved; beside something unsaved it is taken in as well, and saving writes both',
    lvTold && lvThen[0] && !lvThen[1] && lvThen[2] === 1 && /\+1 ~0 −0 ⚠0/.test(lvThen[3]) && lvBoth && lvSaved, JSON.stringify([lvTold, lvThen, lvBoth, lvSaved]));

  // ---------------------------------------------------------------- two fingers go into the die in the middle of a sheet
  {
    const cam = { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] };
    push(built.replace(/(<script type="application\/json" id="store">)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify({ v: 1, stamp: '', rev: 3, lang: 'en', next: 10, cam,
      dice: [{ f: [{ b: [[1, 0.08, 0.08, 0.5, 0.03, '# Outer\nthe sheet around the die'], [2, 0.5, 0.5, 0.2, 0.02, 'mid']] }, {}, {}, {}, {}, {}] }] }) + b), `${DIR}/Pinch.html`);
    await shell.ev('launcher.ask("books").then(() => 1)');
    await until(() => card('Pinch.html'), 15000);
    await shell.press('.book[data-file="Pinch.html"] .cover');
    const pg = await book('Pinch.html');
    await ready(pg);
    await until(async () => !(await probe(pg)).flying, 5000);
    const [w, h] = await pg.ev('JSON.stringify([innerWidth, innerHeight])').then(JSON.parse);
    // (the middle of the sheet - the second note begins there - is slid into the window, a little beside its middle)
    const middle = async () => JSON.parse(await pg.ev('JSON.stringify((window.kubushka || window.alea).locate("^b2"))'));
    for (let i = 0; i < 8; i++) {
      const m = await middle();
      const [dx, dy] = [w / 2 - 20 - m[0], h * 0.4 - m[1]];
      if (Math.abs(dx) < 40 && Math.abs(dy) < 60) break;
      const step = (v) => Math.max(-w * 0.45, Math.min(w * 0.45, v));
      await pg.slide(w / 2, h / 2, w / 2 + step(dx), h / 2 + step(dy));
      await until(async () => !(await probe(pg)).flying, 3000);
    }
    const at = await middle();
    const rest = await probe(pg);
    // (two fingers spread beside the middle of the sheet, in one go, and lift one after the other)
    const [cx, cy] = [w / 2 + 25, h * 0.4 + 70];
    await pg.fingersDown([[cx - 30, cy]]);
    await sleep(60);
    await pg.fingersDown([[cx - 30, cy], [cx + 30, cy]]);
    for (let i = 1; i <= 16; i++) { const d = 30 + 85 * i / 16; await pg.fingers([[cx - d, cy], [cx + d, cy]]); await sleep(16); }
    await sleep(350);
    const under = await probe(pg);
    await pg.fingers([[cx - 115, cy]]);
    await sleep(50);
    await pg.fingers([[cx - 112, cy + 2]]);
    await sleep(40);
    await pg.fingersUp();
    await sleep(300);
    const inside = await until(async () => { const q = await probe(pg); return !q.flying && !q.diving && q.here !== 0 ? q : null; }, 8000);
    const unsavedBy = await touched(pg);
    pg.close();
    await tabX('Pinch');
    await sleep(600);
    if (await barNow().catch(() => null)) await shell.press('#bar .chip', 'close anyway').catch(() => {});
    await home();
    check('two fingers that spread on a sheet - beside the middle of the window, lifted one after the other - go into the die in the middle of that sheet once it has come into sight under them, and its sheet is shown as it is read',
      rest.here === 0 && at[0] > 0 && at[0] < w && at[1] > 0 && at[1] < h && under.here === 0 && under.dive === 1 && under.k > rest.k * 3 && !!inside && inside.here === inside.base && Math.abs(inside.k / rest.k - 1) < 0.02,
      JSON.stringify([[w, h], at, rest.k, [under.k, under.dive, under.here], inside && [inside.k, inside.here, inside.base], unsavedBy]));
  }

  // ---------------------------------------------------------------- notebooks that link into each other, and what is found inside them
  {
    const withStore = (st) => built.replace(/(<script type="application\/json" id="store">)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify(st) + b);
    const cam = { base: 0, q: [1, 0, 0, 0], k: 1, t: [0, 0] };
    push(withStore({ v: 1, stamp: '', rev: 3, lang: 'en', id: 'aaaaaa1111', next: 10, cam,
      dice: [{ f: [{ b: [[1, 0.08, 0.08, 0.6, 0.05, '# Alpha\nsee [[@bbbbbb2222/^b5|the deep note]] and [[@bbbbbb2222|Linked B]]']] }, {}, {}, {}, {}, {}] }] }), `${DIR}/Linked A.html`);
    push(withStore({ v: 1, stamp: '', rev: 3, lang: 'en', id: 'bbbbbb2222', next: 10, cam,
      dice: [{ n: 'Quarry die', f: [{ b: [[4, 0.08, 0.08, 0.5, 0.03, '# Beta\nfront words']] }, { n: 'Granite sheet', t: '#stone', b: [[5, 0.1, 0.1, 0.5, 0.03, '# Deep note\nabout granite and marble']] }, {}, {}, {}, {}] }] }), `${DIR}/Linked B.html`);
    push(withStore({ v: 1, stamp: '', rev: 3, lang: 'en', next: 10, cam, dice: [{ f: [{ b: [[1, 0.1, 0.1, 0.5, 0.03, '# Unnamed\nno name for links yet']] }, {}, {}, {}, {}, {}] }] }), `${DIR}/Unnamed.html`);
    // (and a notebook that carries an earlier Kubushka, which cannot be told where to go: KUBUSHKA_EARLIER names a real one,
    // else it is this one without the word for that)
    const older = (process.env.KUBUSHKA_EARLIER ? readFileSync(process.env.KUBUSHKA_EARLIER, 'utf8') : built.replace('go: (what) =>', 'gone: (what) =>')).replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b);
    push(older.replace(/(<script type="application\/json" id="store">)[\s\S]*?(<\/script>)/, (_, a, b) => a + JSON.stringify({ v: 1, stamp: '', rev: 3, lang: 'en', next: 30, cam,
      dice: [{ f: [{ b: [[20, 0.08, 0.08, 0.5, 0.03, '# Old front\nwords']] }, {}, { n: 'Basalt sheet', b: [[21, 0.1, 0.1, 0.5, 0.03, '# Basalt note\nabout basalt']] }, { b: [[22, 0.1, 0.1, 0.5, 0.03, '# Pumice note\nlight']] }, {}, {}] }] }) + b), `${DIR}/Older stone.html`);
    await shell.ev('launcher.ask("books").then(() => 1)');
    await until(async () => (await card('Linked A.html')) && (await card('Linked B.html')) && (await card('Unnamed.html')) && (await card('Older stone.html')), 15000);
    const hitsNow = () => shell.ev('document.querySelectorAll(".hit").length ? JSON.stringify([...document.querySelectorAll(".found")].map((f) => [f.querySelector("h3").textContent, [...f.querySelectorAll(".hit")].map((h) => h.dataset.go + " " + h.querySelector(".kind").textContent + " " + h.querySelector(".what b").textContent)])) : ""').then((v) => (v ? JSON.parse(v) : null));
    const clear = () => shell.ev('(() => { const f = document.querySelector("#find"); f.value = ""; f.dispatchEvent(new Event("input")); document.querySelector("#grid").replaceChildren(); return 1; })()');
    const seekFor = async (words) => { await clear(); await shell.press('#find'); await shell.type(words); return until(hitsNow); };
    await shell.press('#inside');
    // (the overview has just taken four notebooks in, and is busy with their pictures: what the finger did shows a moment later)
    const chipNow = () => shell.ev('JSON.stringify([document.querySelector("#inside").getAttribute("aria-pressed"), document.querySelector("#find").placeholder, Math.round(document.querySelector("#inside").getBoundingClientRect().height)])').then(JSON.parse);
    const toggled = (await until(async () => { const c = await chipNow(); return c[0] === 'true' && c; }, 5000)) || await chipNow();
    const granite = await seekFor('granite');
    const quarry = await seekFor('quarry');
    await seekFor('granite');
    screen('inside.png');
    await shell.press('.hit[data-go="^b5"]');
    const b = await book('Linked B.html');
    await ready(b);
    const opened = await until(async () => { const q = await probe(b); return q.front && q.front[1] === 1 && q.front; }, 10000);
    const ask = (pg, path, said) => pg.ev(`fetch('.kubushka/${path}${said ? '?' + new URLSearchParams(said) : ''}').then(async (r) => JSON.stringify([r.status, r.status === 200 ? await r.json() : null]))`).then(JSON.parse);
    const told = await ask(b, 'books');
    const into = await ask(b, 'in');
    await home();
    // (what is found in a notebook that carries an earlier Kubushka is gone to as well)
    const basalt = await seekFor('basalt');
    await shell.press('.hit[data-go="§0.2"]');
    const old = await book('Older stone.html');
    await ready(old);
    const oldSheet = await until(async () => { const q = await probe(old); return q.front && q.front[1] === 2 && !(await old.ev('!!kubushka.go')); }, 12000);
    await home();
    await seekFor('pumice');
    await shell.press('.hit[data-go="^b22"]');
    const oldNote = await until(async () => { const q = await probe(old); return q.front && q.front[1] === 3; }, 12000);
    if (!oldNote) { screen('old-note.png'); console.log('  (the note of the older notebook was not gone to: ' + JSON.stringify([(await probe(old)).front, await shell.ev('JSON.stringify([...document.querySelectorAll(".hit")].map((h) => h.dataset.go))')]) + ')'); }
    // (given a name for links, it keeps it - though its own program knows of none and saves without it)
    const stoneName = ((await ask(old, 'name', { file: 'Older stone.html' }))[1] || {}).id || '';
    await sleep(800);
    await writeIn(old, ' kept by the old program');
    let stoneKept = false;
    for (let i = 0; i < 10 && !stoneKept; i++) {
      await old.ev('kubushka.save(), 0');
      await sleep(1200);
      const now = onDevice('Older stone.html');
      stoneKept = !!stoneName && now.includes('kept by the old program') && nameOf(now) === stoneName && !(await touched(old));
    }
    old.close();
    await tabX('Older stone');
    await home();
    // (the chip pressed again: what was found is taken away at once, and the notebooks are laid out as before)
    await seekFor('granite');
    await shell.press('#inside');
    const backOut = !!(await until(() => shell.ev('!document.querySelector(".hit") && !document.querySelector("#grid.inside") && document.querySelector("#inside").getAttribute("aria-pressed") === "false"'), 3000));
    await shell.ev('(() => { const f = document.querySelector("#find"); f.value = ""; f.dispatchEvent(new Event("input")); return 1; })()');
    await until(() => shell.ev(`!!document.querySelector('.book[data-file="Linked A.html"] .cover')`), 10000);
    await sleep(300);
    await shell.press('.book[data-file="Linked A.html"] .cover');
    const a = await book('Linked A.html');
    await ready(a);
    const names = await ask(a, 'names', { id: 'bbbbbb2222' });
    await b.ev('kubushka.go("§0.0")');
    await until(async () => (await probe(b)).front[1] === 0);
    await until(() => a.ev('(() => { kubushka.mirror(); return [...document.querySelectorAll("#mirror a")].some((x) => x.textContent.trim().startsWith("the deep note")); })()'), 10000);
    await a.ev('(() => { kubushka.mirror(); [...document.querySelectorAll("#mirror a")].find((x) => x.textContent.trim().startsWith("the deep note")).click(); return 1; })()');
    const followed = await until(async () => { const t = await tabsNow(); const q = await probe(b); return t.find((x) => x[0] === 'Linked B')?.[1] && q.front[1] === 1 && [t.map((x) => x[0] + (x[1] ? '*' : '')).join(), q.front]; }, 10000);
    const named = await ask(a, 'name', { file: 'Unnamed.html' });
    const nowNamed = (/"id":"([a-z0-9]{6,32})"/.exec(onDevice('Unnamed.html')) || [])[1] || '';
    const noSuch = await ask(a, 'go', { id: 'zzzzzz9999', to: '' });
    const made = /"id":"[a-z2-9]{12}"/.test(onDevice('Journal.html'));
    a.close();
    b.close();
    // (both were looked at from elsewhere since they were opened: the app asks before it closes them)
    for (const n of ['Linked A', 'Linked B']) {
      await tabX(n);
      await until(async () => (await barNow()) || !(await tabsNow()).some((x) => x[0] === n), 6000);
      if (await barNow().catch(() => null)) await shell.press('#bar .chip', 'close anyway').catch(() => {});
      await until(async () => !(await barNow()) && !(await tabsNow()).some((x) => x[0] === n), 6000);
    }
    await home();
    check('notebooks of the folder link into each other on a phone too: a link is followed into the other notebook, to the note it points to; a notebook learns from the folder which notebooks there are, what their notes are called and what links into it, and one without a name for links is given one - as a notebook made here has one; the overview finds inside them sheets, dice and single notes, and opens a notebook where something was found - all of it by touch',
      toggled[0] === 'true' && toggled[1] === 'find inside the notebooks' && toggled[2] >= 30 && JSON.stringify(granite) === JSON.stringify([['Linked B', ['§0.1 ▢ Granite sheet', '^b5 ¶ Deep note']]]) && JSON.stringify(quarry) === JSON.stringify([['Linked B', ['⬡0 ⬡ Quarry die']]])
      && JSON.stringify(basalt) === JSON.stringify([['Older stone', ['§0.2 ▢ Basalt sheet', '^b21 ¶ Basalt note']]]) && !!oldSheet && !!oldNote && stoneKept && backOut
      && !!opened && told[0] === 200 && told[1].me === 'bbbbbb2222' && told[1].books.some((x) => x.id === 'aaaaaa1111' && x.title === 'Linked A') && told[1].books.some((x) => x.file === 'Unnamed.html' && x.id === '')
      && into[0] === 200 && JSON.stringify(into[1].in.map((x) => [x.book, x.title, x.from, x.to])) === JSON.stringify([['aaaaaa1111', 'Linked A', 1, '^b5'], ['aaaaaa1111', 'Linked A', 1, '']])
      && JSON.stringify(names) === JSON.stringify([200, { names: [[4, 'Beta'], [5, 'Deep note']] }]) && !!followed && named[0] === 200 && named[1].id === nowNamed && /^[a-z2-9]{12}$/.test(nowNamed) && noSuch[0] === 404 && made,
      JSON.stringify({ toggled, granite, quarry, basalt, oldSheet, oldNote, stoneName, stoneKept, backOut, opened, told, into, names, followed, named, nowNamed, noSuch, made }));
  }

  // ---------------------------------------------------------------- saving by itself
  // (set in the app: a notebook is then saved a moment after the writing stops, and when the app is left)
  {
    const setSaid = [];
    // (what happens on the overview meanwhile is written down, to be said if the setting is not taken)
    await shell.ev(`(() => { if (window.__log) return 1; window.__log = []; const p = document.querySelector('#panel'), t0 = performance.now(), say = (w) => window.__log.push(Math.round(performance.now() - t0) + ' ' + w);
      new MutationObserver(() => say('panel hidden=' + p.hidden)).observe(p, { attributes: true, attributeFilter: ['hidden'] });
      new MutationObserver(() => say('start=' + document.querySelector('#start').className)).observe(document.querySelector('#start'), { attributes: true, attributeFilter: ['class'] });
      for (const k of ['click', 'keydown']) document.addEventListener(k, (e) => say(k + ' ' + (e.target.id || e.target.className || e.target.tagName) + (e.key ? ' ' + e.key : '')), true);
      return 1; })()`);
    const setting = async (on) => {
      if (await shell.ev('document.querySelector("#panel").hidden')) await shell.press('#more');
      if (!(await until(() => shell.ev('!document.querySelector("#panel").hidden'), 5000))) setSaid.push('the settings did not open');
      const was = await shell.ev('JSON.stringify([...document.querySelectorAll("#panel [data-auto]")].map((c) => [c.textContent, c.getAttribute("aria-pressed")]))').then(JSON.parse);
      await shell.ev(`document.querySelector('#panel [data-auto="${on}"]').scrollIntoView({ block: 'center' })`);
      await sleep(300);
      const at = await shell.press(`#panel [data-auto="${on}"]`);
      const took = await until(() => shell.ev(`document.querySelector('#panel [data-auto="${on}"]').getAttribute('aria-pressed') === 'true'`), 6000);
      if (!took) { screen(`setting-${on}.png`); setSaid.push(await shell.ev('JSON.stringify(window.__log)')); setSaid.push([on, at, await shell.ev(`(() => { const e = document.elementFromPoint(${at[0]}, ${at[1]}), p = document.querySelector('#panel'); return JSON.stringify([e && (e.id || e.className || e.tagName), p.hidden, p.getBoundingClientRect().top, p.getBoundingClientRect().height, scrollY, innerHeight]); })()`)]); }
      if (on) screen('saving-by-itself.png');
      await shell.press('#more');
      await until(() => shell.ev('document.querySelector("#panel").hidden'));
      return was;
    };
    const inFile = async (words, ms = 20000) => { for (let i = 0; i < ms / 800; i++) { if (onDevice('Journal.html').includes(words)) return true; await sleep(800); } return false; };
    const auOffered = await setting(true);
    const auTold = !!(await until(() => swInto.ev('window.__kubushkaAuto === 2000'), 6000));
    await shell.press('.book[data-file="Journal.html"] .cover');
    await sleep(1200);
    await writeIn(swInto, ' - qvx kept without a word');
    const auSaved = await inFile('qvx kept without a word');
    const auClean = !!(await until(async () => !(await touched(swInto)), 8000));
    // (written, and the app left at once - for the home screen of the phone: it is saved all the same)
    await writeIn(swInto, ' - qvx and on leaving');
    sh('input keyevent KEYCODE_HOME');
    const auLeft = await inFile('qvx and on leaving');
    sh(`am start -W -n ${PKG}/.Main`);
    await sleep(1500);
    const auBack = !!(await until(async () => !(await touched(swInto)), 8000));
    await home();
    await setting(false);
    const auOff = !!(await until(() => swInto.ev('window.__kubushkaAuto === 0'), 6000));
    check('set to, the app has a notebook save itself a moment after the writing stops, and when the app is left - it is off until then, and can be turned off again',
      auOffered.length === 2 && auOffered[0][1] === 'true' && auOffered[1][1] === 'false' && auTold && auSaved && auClean && auLeft && auBack && auOff,
      JSON.stringify([auOffered, auTold, auSaved, auClean, auLeft, auBack, auOff, setSaid]));
  }

  // ---------------------------------------------------------------- notebooks that lie elsewhere, kept where they lie
  // (as a drive would have them that is kept the same on other devices: single files, reached with the chooser of
  // the phone. Here they lie deeper in the folder, which is elsewhere all the same: the app is given each by itself)
  const awayCards = () => shell.ev('JSON.stringify([...document.querySelectorAll(".book[data-file^=\\"content:\\"]")].map((b) => [b.querySelector(".cap h3") ? b.querySelector(".cap h3").textContent : "", (b.querySelector(".badge.away") || { textContent: "" }).textContent, !!b.querySelector(".cover img"), (b.querySelector(".meta") || { textContent: "" }).textContent]))').then(JSON.parse);
  const awayCard = async (name) => (await awayCards()).find((c) => c[0] === name);
  sh(`mkdir -p ${DIR}/deeper`);
  // (it carries an earlier Kubushka, too)
  push(built.replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b), `${DIR}/deeper/Away.html`);
  await home();
  await panel();
  await shell.press('#open-elsewhere');
  await until(() => /documentsui/.test(front()), 8000);
  const chosenAway = (await finger('deeper', 5000)) && (await finger('Away.html', 5000));
  await until(() => front() === PKG, 8000);
  let far = await pageAt('.kubushka.localhost/Away.html');
  const farPlace = !!far && /^http:\/\/x[0-9a-f]{11}\./.test(far.target.url) && !files().includes('Away.html');
  await ready(far);
  await writeIn(far, ' kept in step');
  await pressSave(far);
  await until(async () => !(await touched(far)), 15000);
  // (and again at once: its own saving is not taken for somebody else's)
  await writeIn(far, ' - and again');
  await pressSave(far);
  await until(async () => !(await touched(far)), 15000);
  const farSaved = onDevice('deeper/Away.html').includes(' kept in step - and again');
  await sleep(2600);
  await home();
  const farCard = await until(async () => { const c = await awayCard('Away'); return c && c[2] && /\d/.test(c[3]) ? c : null; }, 12000);
  // (the leave for it lasts: the app is stopped, and has the notebook still - to open, and to write)
  await stop();
  await start();
  const farKept = !!(await until(() => awayCard('Away'), 8000));
  await shell.press('.book[data-file^="content:"] .cover');
  far = await pageAt('.kubushka.localhost/Away.html');
  await ready(far);
  const farAgain = (await texts(far)).includes(' kept in step - and again');
  await writeIn(far, ' - after a night');
  await pressSave(far);
  await until(async () => !(await touched(far)), 15000);
  const farLater = onDevice('deeper/Away.html').includes(' - and again - after a night');
  // (and what somebody else writes there meanwhile is taken in, as in the folder)
  await outsideWrite(far, `${DIR}/deeper/Away.html`, 'outside-far', 'written where it lies');
  const farTaken = !!(await until(() => far.ev('kubushka.stamp() === "outside-far"'), 12000)) && !(await unsaved(far)) && (await texts(far)).includes('written where it lies');
  await home();
  // it carries an earlier Kubushka: "update" gives it the app's, where it lies
  const farStale = !!(await until(() => shell.ev('!!document.querySelector(".book[data-file^=\\"content:\\"] .chip.update")'), 8000));
  if (farStale) await shell.press('.book[data-file^="content:"] .chip.update');
  await until(async () => (await toastNow()) === WORDS.en.updated.replace('{}', 'Away'), 20000);
  const farRenewed = onDevice('deeper/Away.html');
  const farUpdated = farStale && program(farRenewed).mark === program(built).mark && farRenewed.includes(' - after a night') && /Away\.html$/.test(own('ls files/before-update-elsewhere 2>/dev/null'));
  await until(async () => !(await shell.ev('!!document.querySelector(".chip.update")')), 8000);
  // no longer shown: the tab goes, the card goes, the file stays
  await shell.press('.book[data-file^="content:"] .more');
  await until(() => shell.ev('!!document.querySelector(".menu")'));
  const offers = await shell.ev('JSON.stringify([...document.querySelectorAll(".menu .chip")].map((c) => c.textContent))').then(JSON.parse);
  await shell.press('.menu .chip[data-act="forget"]');
  const forgotten = !!(await until(async () => !(await awayCard('Away')) && !(await tabsNow()).some((t) => t[0] === 'Away'), 8000)) && files(`${DIR}/deeper`).includes('Away.html');
  // a new notebook, made elsewhere: the chooser of the phone says where
  await shell.press('#new');
  await until(() => shell.ev('!!document.querySelector(".new input")'));
  await shell.ev('document.querySelector(".new input").select()');
  await shell.type('Far away');
  await shell.press('.new .chip[data-where="elsewhere"]');
  await shell.press('.new .foot .chip.on');
  await until(() => /documentsui/.test(front()), 8000);
  const placed = await finger('Save', 6000);
  await until(() => front() === PKG, 8000);
  const farNew = await pageAt('.kubushka.localhost/Far%20away.html');
  const madePlace = !!farNew && /^http:\/\/x[0-9a-f]{11}\./.test(farNew.target.url);
  const madeAt = [`${DIR}/deeper`, DIR, DOWN, '/sdcard/Documents'].find((d) => files(d).includes('Far away.html')) || '';
  // (as built: with nothing in it - named for links or not, which a notebook outside the folder need not be)
  const madeWhole = !!madeAt && madeAt !== DIR && unnamed(pull(`${madeAt}/Far away.html`).toString('utf8')) === built;
  if (farNew) {
    await ready(farNew);
    await writeIn(farNew, ' made far away');
    await pressSave(farNew);
    await until(async () => !(await touched(farNew)), 15000);
  }
  const madeSaved = !!madeAt && pull(`${madeAt}/Far away.html`).toString('utf8').includes(' made far away');
  await home();
  const madeCard = !!(await until(() => awayCard('Far away'), 8000));
  await shell.ev(`(async () => { for (const b of await launcher.ask('books')) if (b.elsewhere) await launcher.ask('forget', b.file); return 0; })()`);
  await until(async () => !(await awayCards()).length, 8000);
  if (madeAt) sh(`rm -f '${madeAt}/Far away.html'`);
  check('a notebook that lies elsewhere is opened with the chooser of the phone, where it lies: it is saved there - time and again, and after the app was stopped -, takes in what somebody else writes there meanwhile, and stands on the overview, with whose it is and with "update" if it carries an earlier Kubushka, until it is no longer to be shown; the file stays. A new notebook can be made elsewhere just so',
    chosenAway && farPlace && farSaved && !!farCard && farCard[1].length > 0 && farKept && farAgain && farLater && farTaken && farUpdated && offers.length === 2 && forgotten && placed && madePlace && madeWhole && madeSaved && madeCard,
    JSON.stringify([chosenAway, farPlace, farSaved, farCard, farKept, farAgain, farLater, farTaken, farUpdated, offers, forgotten, placed, madePlace, madeAt, madeWhole, madeSaved, madeCard]));

  // ---------------------------------------------------------------- opened with a notebook that lies elsewhere
  // (one that may only be read: it lies deeper in the folder, where the app can read it without being handed it)
  sh(`mkdir -p ${DIR}/deeper`);
  push(built, `${DIR}/deeper/kubushka-test-copied.html`);
  const deep = `content://com.android.externalstorage.documents/tree/primary%3ADocuments%2F${FOLDER}/document/primary%3ADocuments%2F${FOLDER}%2Fdeeper%2Fkubushka-test-copied.html`;
  const view = (uri) => sh(`am start -W -a android.intent.action.VIEW -t text/html -d '${uri}' --ez readonly true -n ${PKG}/.Main`);
  view(deep);
  const takenIn = await until(async () => (await tabsNow()).some((t) => t[0] === 'kubushka-test-copied' && t[1]), 10000);
  const copyThere = files().includes('kubushka-test-copied.html');
  const copyUrl = ((await targets()).find((x) => x.url.includes('/kubushka-test-copied.html')) || { url: '' }).url;
  view(deep);
  await sleep(2500);
  const once = files().filter((f) => /^kubushka-test-copied/.test(f)).length === 1 && (await tabsNow()).filter((t) => t[0] === 'kubushka-test-copied').length === 1;
  await tabX('kubushka-test-copied');
  await until(async () => !(await tabsNow()).some((t) => t[0] === 'kubushka-test-copied'));
  // (and one that may be written: opened from the files of the phone, with the phone's own program for them)
  push(built, `${DOWN}/kubushka-test-elsewhere.html`);
  sh(`am start -a android.intent.action.VIEW -t vnd.android.document/root -d 'content://com.android.externalstorage.documents/root/primary'`);
  await until(() => /documentsui/.test(front()), 8000);
  // (asked what to open it with, the phone names the app - alone, if it was chosen the last time)
  const offered2 = (await finger('Download')) && (await finger('kubushka-test-elsewhere.html')) && !!(await until(() => shown().some((n) => /^(Open with )?Kubushka$/.test(n.text)), 8000));
  await finger('Kubushka', 1500);
  await finger('Just once', 4000);
  await until(() => front() === PKG, 8000);
  const loose = await pageAt('.kubushka.localhost/kubushka-test-elsewhere.html');
  const inPlace = !!loose && /^http:\/\/x[0-9a-f]{11}\./.test(loose.target.url) && !files().some((f) => /^kubushka-test-elsewhere/.test(f));
  let savedThere = false;
  if (inPlace) {
    await ready(loose);
    await writeIn(loose, ' written where it lies');
    await pressSave(loose);
    await until(async () => !(await touched(loose)), 15000);
    savedThere = pull(`${DOWN}/kubushka-test-elsewhere.html`).toString('utf8').includes(' written where it lies') && files(DOWN).filter((f) => /^kubushka-test-elsewhere/.test(f)).length === 1 && !files().some((f) => /^kubushka-test-elsewhere/.test(f));
  }
  check('a notebook that lies elsewhere is opened with the app from the files of the phone - where it lies, and saved there; one that may only be read is taken into the folder as a copy - once - and that copy is opened',
    takenIn && copyThere && /^http:\/\/[0-9a-f]{12}\./.test(copyUrl) && once && offered2 && inPlace && savedThere, JSON.stringify([takenIn, copyThere, copyUrl, once, offered2, inPlace, savedThere, await tabsNow(), front()]));

  // ---------------------------------------------------------------- nothing fell over
  const crashed = sh('logcat -d -s AndroidRuntime:E').split('\n').filter((l) => /FATAL|io\.github\.kubushka/.test(l));
  check('nothing was said that should not be', crashed.length === 0, crashed.slice(0, 6).join(' | '));
} catch (e) {
  failures++;
  console.log('FAILED the test itself: ' + (e && e.stack || e));
  screen('failed.png');
} finally {
  if (shell) shell.close();
  adb('forward', '--remove', `tcp:${PORT}`);
  if (!process.env.KEEP) {
    sh(`am force-stop ${PKG}`);
    sh(`rm -rf ${DIR}`);
    sh(`rm -f ${DOWN}/kubushka-test-* ${DOWN}/Journal*.zip /data/local/tmp/kubushka-test-* /sdcard/kubushka-ui.xml`);
  }
  rmSync(tmp, { recursive: true, force: true });
}
console.log(failures ? `\n${failures} of ${done} failed` : `\nall well: ${done} checks`);
process.exit(failures ? 1 : 0);
