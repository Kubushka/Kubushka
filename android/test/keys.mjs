// Does the keyboard still come after a notebook has had the whole screen? Asked of the app on an emulator:
//   node android/test/keys.mjs [the app] - by itself android/out/kubushka-debug.apk; ANDROID_SERIAL names the emulator
//
// On Android 10 it did not: the focus came back to the notebook, the keyboard was served to nobody (issue 5).
// The browser in an Android 10 image is too old for the notebook itself, so the page of an open notebook is given
// a plain field and a button here - what is asked about is the app around it, and the fingers are the system's own.
// It forgets whatever the app kept on that emulator, and runs on an emulator only.

import { spawnSync } from 'node:child_process';
import { homedir } from 'node:os';
import { existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const apk = resolve(process.argv[2] || join(root, 'android/out/kubushka-debug.apk'));
const sdk = process.env.ANDROID_HOME || process.env.ANDROID_SDK_ROOT || join(homedir(), 'Android/Sdk');
const ADB = process.env.ADB || (existsSync(join(sdk, 'platform-tools/adb')) ? join(sdk, 'platform-tools/adb') : 'adb');
const PKG = 'io.github.kubushka.kubushka', PORT = 9900 + Math.floor(Math.random() * 90);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const serial = process.env.ANDROID_SERIAL || (/^(emulator-\d+)\s+device/m.exec(spawnSync(ADB, ['devices'], { encoding: 'utf8' }).stdout || '') || [])[1];
if (!serial) { console.error('no emulator is running'); process.exit(2); }
// (the line to an emulator drops now and then: what was lost with it is said once more)
const adb = (...a) => {
  for (let i = 0; ; i++) {
    const r = spawnSync(ADB, ['-s', serial, ...a], { encoding: 'utf8', timeout: 90000, maxBuffer: 1 << 28 });
    if (i > 3 || !/^(error|adb): .*(closed|offline|not found|reset|fault)/m.test(r.stderr || '')) return (r.stdout || '').trim();
    spawnSync(ADB, ['-s', serial, 'wait-for-device'], { timeout: 30000 });
  }
};
const sh = (c) => adb('shell', c);
if (sh('getprop ro.kernel.qemu') !== '1' && sh('getprop ro.boot.qemu') !== '1') { console.error(`${serial} is no emulator: this test clears what the app has kept`); process.exit(2); }
const keyboard = () => /mInputShown=true/.test(sh('dumpsys input_method'));
const until = async (f, ms = 5000) => { for (let i = 0; i < ms / 200; i++) { if (await f()) return true; await sleep(200); } return false; };

const pages = async () => {
  adb('forward', `tcp:${PORT}`, `localabstract:webview_devtools_remote_${sh(`pidof ${PKG}`)}`);
  try { return await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json(); } catch { return []; }
};
let host = '';
/// Asked of the page of the notebook, over a line laid for each question: none stays open that could go silent.
const page = async (expression) => {
  for (let i = 0; i < 12; i++) {
    try {
      const t = (await pages()).find((x) => x.type === 'page' && x.url.includes(host));
      const w = new WebSocket(t.webSocketDebuggerUrl);
      await new Promise((res, rej) => { w.onopen = res; w.onerror = rej; });
      const said = await new Promise((res, rej) => {
        setTimeout(() => rej(new Error('silent')), 8000);
        w.onmessage = (e) => { const m = JSON.parse(e.data); if (m.id === 1) res(m.result.result.value); };
        w.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
      });
      w.close();
      return said;
    } catch { await sleep(500); }
  }
  throw new Error('the page of the notebook does not answer');
};
const whole = () => page('!!document.fullscreenElement');
/// A finger on a thing of the page, where it lies on the screen.
const tap = async (id) => {
  const [x, y, dpr, ih, full] = await page(`(() => { const r = document.getElementById('${id}').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2, devicePixelRatio, innerHeight, !!document.fullscreenElement]; })()`);
  let at = [0, 0];
  if (!full) {
    sh('uiautomator dump /sdcard/kubushka-keys.xml');
    const all = [...sh('cat /sdcard/kubushka-keys.xml').matchAll(/class="android\.webkit\.WebView"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/g)].map((m) => m.slice(1).map(Number));
    at = all.find((b) => Math.abs(b[3] - b[1] - ih * dpr) < 6) || all[all.length - 1] || at;
  }
  sh(`input tap ${Math.round(at[0] + x * dpr)} ${Math.round(at[1] + y * dpr)}`);
  await sleep(700);
};

let failed = 0;
const check = (what, ok, detail) => { console.log(`${ok ? '  ok  ' : 'FAILED'} ${what}${ok ? '' : ' — ' + JSON.stringify(detail)}`); if (!ok) failed++; };
try {
  adb('install', '-r', apk);
  sh(`am force-stop ${PKG}`);
  sh(`pm clear ${PKG}`);
  // (the first time something takes the whole screen the system says so, over everything)
  sh('settings put secure immersive_mode_confirmations confirmed');
  adb('push', join(root, 'kubushka.html'), '/data/local/tmp/kubushka-keys.html');
  sh('chmod 644 /data/local/tmp/kubushka-keys.html');
  sh(`run-as ${PKG} sh -c 'mkdir -p files && cp /data/local/tmp/kubushka-keys.html files/keys.html'`);
  sh(`am start -W -n ${PKG}/.Main -a android.intent.action.VIEW -d file:///data/data/${PKG}/files/keys.html -t text/html --es updates off --es lang en`);
  await until(async () => { const b = (await pages()).find((t) => /^http:\/\/x[0-9a-f]+\.kubushka/.test(t.url)); if (b) host = new URL(b.url).host; return !!b; }, 20000);
  if (!host) throw new Error('the notebook was not opened');
  await sleep(1500);
  await page(`(() => {
    document.documentElement.innerHTML = '<body style="margin:0;background:#fff"><textarea id="field" style="position:fixed;left:20px;top:20px;width:260px;height:60px;font-size:20px"></textarea><button id="whole" style="position:fixed;left:20px;top:140px;width:120px;height:60px">whole</button></body>';
    document.getElementById('whole').onclick = () => { document.activeElement.blur(); if (document.fullscreenElement) document.exitFullscreen(); else document.documentElement.requestFullscreen(); };
  })()`);
  const down = async () => { sh('input keyevent 4'); await until(() => !keyboard()); await page('document.activeElement.blur(), 0'); };

  await tap('field');
  const before = await until(keyboard);
  await down();
  await tap('whole');
  const had = await until(whole);
  await tap('field');
  const there = await until(keyboard);
  // (a later Android gives the screen back together with the keyboard)
  await down();
  if (!(await whole())) { await tap('whole'); await until(whole); }
  await tap('whole');
  const given = await until(async () => !(await whole()));
  await tap('field');
  const after = await until(keyboard);
  sh('input text hello');
  await sleep(500);
  const typed = await page('document.getElementById("field").value');
  check(`Android ${sh('getprop ro.build.version.release')}: the keyboard comes in a notebook, while it has the whole screen, and after its own button gave the screen back`,
    before && had && there && given && after && typed === 'hello', [before, had, there, given, after, typed]);
  await down();
  await tap('whole');
  const again = await until(whole);
  sh('input keyevent 4');
  const left = await until(async () => !(await whole()));
  await tap('field');
  check('... and after the way back of the phone did', again && left && (await until(keyboard)), [again, left]);
} catch (e) {
  failed++;
  console.log('FAILED the test itself: ' + (e && e.stack || e));
} finally {
  sh(`am force-stop ${PKG}`);
  sh(`pm clear ${PKG}`);
  sh('rm -f /data/local/tmp/kubushka-keys.html /sdcard/kubushka-keys.xml');
  adb('forward', '--remove', `tcp:${PORT}`);
}
process.exit(failed ? 1 : 0);
