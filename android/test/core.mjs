// The Android app reads a notebook's file with its own words (android/src/…/Core.java).
// They must say what the launcher's say (launcher/library.js): node android/test/core.mjs [more notebooks …]
//
// Needs a JDK (javac, java) and the built notebook (./build.sh). Every notebook named
// on the command line is looked at as well - your own, for one.

import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url)), root = resolve(here, '../..');
const lib = createRequire(import.meta.url)(join(root, 'launcher/library.js'));
const tmp = mkdtempSync(join(tmpdir(), 'kubushka-core-'));
let failed = 0, n = 0;
const check = (what, ok, detail) => { n++; if (!ok) failed++; console.log((ok ? '  ok   ' : 'FAILED ') + what + (ok || !detail ? '' : ' — ' + detail)); };

// ---- notebooks to look at: the built one, and what can be made of it
const built = readFileSync(join(root, 'kubushka.html'), 'utf8');
const withStore = (html, store) => html.replace(/(<script type="application\/json" id="store">)[\s\S]*?(<\/script>)/, (_, a, b) => a + store + b);
const note = (id, text) => [id, 0.1, 0.1, 0.4, 0.03, text];
const full = JSON.stringify({ v: 1, stamp: 'x', rev: 7, next: 40, dice: [
  { f: [{ b: [note(1, '# A *first* note #tag and ==more==\n- [ ] one\n  2) [ ] two\n- [x] done\n\r\n* [ ] three'), note(2, 'no heading\n+ [ ] four')] }, { s: [[1, 2, 3]] }, {}, { b: [] }, {}, { b: [note(3, '#tag only')] }],
    h: [{ b: [note(9, '# hidden'), note(10, '- [ ] hidden task')] }] },
  { p: [0, 2], q: [1, 0, 0, 0], f: [{ b: [note(4, '## Zweite   Überschrift  #a #b\ttext - [ ] after a line separator')] }, {}, {}, {}, {}, {}] },
  null, 5, 'x', [],
] });
const versions = '<script type="application/octet-stream" data-version="2026-01-01T00:00:00Z" data-stamp="a">QUJD</script>\n';
const kept = '<script type="application/octet-stream" data-file="pic one.png" data-mime="image/png">iVBORw0KGgo=</script>\n<script type="application/octet-stream" data-file=".hidden" data-mime="">eA==</script>\n';
const rich = withStore(built, full).replace('\n<script type="application/json" id="store">', '\n' + versions + '<script type="application/json" id="store">')
  .replace(/\n(<script[^>]*id="wasm")/, (_, a) => '\n' + kept + a);
const sealed = withStore(built, '{"locked":1}').replace(/(<script type="application\/json" id="store">[\s\S]*?<\/script>)/, (_, a) => a + '\n<script type="application/octet-stream" id="vault">c2VhbGVk</script>');
const earlier = built.replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b);
const files = {
  'built.html': built, 'rich.html': rich, 'sealed.html': sealed, 'plain.html': withStore(built, '{"plain":1}'), 'broken-store.html': withStore(built, '{"dice": [1, 2'),
  'list-store.html': withStore(built, '[1, 2]'), 'word-store.html': withStore(built, '"x"'), 'earlier.html': withStore(earlier, full), 'earlier-rich.html': rich.replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b),
  'no-notebook.html': '<!DOCTYPE html><title>x</title><p>some page', 'half.html': built.slice(0, built.indexOf('id="wasm"') - 40), 'empty.html': '',
};
const paths = {};
for (const [name, text] of Object.entries(files)) { paths[name] = join(tmp, name); writeFileSync(paths[name], text); }
for (const extra of process.argv.slice(2)) paths[extra] = resolve(extra);

// ---- names, and numbers of versions
const names = ['Notebook', '  My   Notes .html ', 'a/b\\c:d*e?f"g<h>i|j', '.hidden', '...', 'CON', 'con.txt', 'Com1', 'COM0', 'lpt9.x', 'aux', 'nul.', 'Über̈ den Tag', 'x'.repeat(200), '😀'.repeat(90), 'name.HTM', 'name.htmlx', 'tab\there and　there', '', 'a.', ' . a . ', 'İstanbul.html', 'K.html', 'ends with dot. ', '‮right', 'é'];
const pairs = [['0.1.4', '0.1.3'], ['0.1.3', '0.1.4'], ['1.10.0', '1.9.3'], ['', '0.0.1'], ['0.1', '0.1.0'], ['1.2.3-beta', '1.2.3'], ['v2', '1'], ['2.0.0+7', '2.0.0'], [' 3.1.0', '3.0.9'], ['1.2.x', '1.2.0'], ['10', '9.99.99']];

// ---- the foot of the window: the phone's bar, and its keyboard (pixels; a phone with three pixels to a dp)
// An Android before 11 says how much is taken, and how much its bar takes for good: [taken, stable] -> [bar, keyboard with the bar, keyboard told of]
const feet = [
  ['a bar that takes its room for good is a bar', [144, 144], [144, 0, 0]],
  ['a bar the phone says takes no room for good is a bar all the same, and no keyboard', [144, 0], [144, 0, 0]],
  ['a bar a little higher than the phone says is a bar', [168, 144], [168, 0, 0]],
  ['nothing at the foot is nothing', [0, 0], [0, 0, 0]],
  ['bars put away leave nothing, whatever they take for good', [0, 144], [0, 0, 0]],
  ['a keyboard above the bar is told of, as much as lies above the bar', [900, 144], [144, 900, 756]],
  ['a keyboard on a phone that says its bar takes no room is told of whole', [900, 0], [0, 900, 900]],
  ['a low keyboard of a phone on its side is a keyboard', [560, 144], [144, 560, 416]],
];
// A later Android tells the two apart itself: [bar, keyboard with the bar] -> keyboard told of
const above = [
  ['no keyboard is none', [144, 0], 0], ['a keyboard is told of above the bar', [144, 900], 756], ['a keyboard with no bar beneath is told of whole', [0, 820], 820],
  ['a strip of suggestions beside real keys is no keyboard', [144, 290], 0], ['a keyboard that ends where the bar ends is none', [144, 144], 0],
];

// ---- the Java side: built here, asked everything at once
const out = join(tmp, 'classes');
const jc = spawnSync('javac', ['-Xlint:-options', '-d', out, join(here, '../src/io/github/kubushka/kubushka/Core.java'), join(here, 'CoreCheck.java')], { encoding: 'utf8' });
if (jc.status !== 0) { console.error(jc.stderr); process.exit(2); }
const asks = [];
for (const name of Object.keys(paths)) asks.push(['inspect', paths[name]]);
const renews = [['built.html', 'rich.html'], ['built.html', 'sealed.html'], ['built.html', 'earlier-rich.html'], ['rich.html', 'earlier.html'], ['built.html', 'plain.html'], ['built.html', 'no-notebook.html'], ['no-notebook.html', 'built.html'], ['half.html', 'built.html']];
for (const extra of process.argv.slice(2)) renews.push(['built.html', extra]);
renews.forEach(([fresh, old], i) => asks.push(['renew', paths[fresh], paths[old], join(tmp, 'renewed-' + i)]));
for (const name of names) asks.push(['name', JSON.stringify(name)]);
for (const [a, b] of pairs) asks.push(['later', a, b]);
for (const [, f] of feet) asks.push(['foot', ...f, 3]);
for (const [, f] of above) asks.push(['keys', ...f, 3]);
const run = spawnSync('java', ['-cp', out, 'io.github.kubushka.kubushka.CoreCheck'], { input: asks.map((a) => a.join('\t')).join('\n') + '\n', encoding: 'utf8', maxBuffer: 1 << 28 });
if (run.status !== 0) { console.error(run.stderr); process.exit(2); }
const said = run.stdout.split('\n').filter((l) => l !== '').map((l) => JSON.parse(l));
let at = 0;

for (const name of Object.keys(paths)) {
  const theirs = said[at++];
  let mine = null;
  try { mine = lib.inspect(readFileSync(paths[name], 'utf8')); } catch (e) { mine = { error: String(e) }; }
  check(`what ${name} says of itself is read alike`, JSON.stringify(mine, Object.keys(mine || {}).sort()) === JSON.stringify(theirs, Object.keys(theirs || {}).sort()), JSON.stringify([mine, theirs]));
}
renews.forEach(([fresh, old], i) => {
  const theirs = said[at++];
  let mine = null, err = null;
  try { mine = lib.renew(readFileSync(paths[fresh], 'utf8'), readFileSync(paths[old], 'utf8')); } catch (e) { err = e.message; }
  if (err !== null) return check(`the program of ${fresh} around the notes of ${old}: refused alike`, theirs.error === err, JSON.stringify([err, theirs]));
  const made = readFileSync(join(tmp, 'renewed-' + i));
  check(`the program of ${fresh} around the notes of ${old} is the same page, byte for byte`, !theirs.error && Buffer.compare(Buffer.from(mine, 'utf8'), made) === 0 && theirs.well === true, JSON.stringify([theirs, mine.length, made.length]));
});
for (const name of names) { const theirs = said[at++], mine = lib.cleanName(name); check(`the name ${JSON.stringify(name.slice(0, 24))} becomes the same name`, mine === theirs, JSON.stringify([mine, theirs])); }
for (const [a, b] of pairs) { const theirs = said[at++], mine = lib.later(a, b); check(`is ${JSON.stringify(a)} later than ${JSON.stringify(b)}: answered alike`, mine === theirs, JSON.stringify([mine, theirs])); }
for (const [what, , want] of feet) { const theirs = said[at++]; check(`at the foot of the window, on an earlier Android: ${what}`, JSON.stringify(theirs) === JSON.stringify(want), JSON.stringify([theirs, want])); }
for (const [what, , want] of above) { const theirs = said[at++]; check(`at the foot of the window: ${what}`, theirs === want, JSON.stringify([theirs, want])); }

rmSync(tmp, { recursive: true, force: true });
console.log(failed ? `\n${failed} of ${n} failed` : `\nall well: ${n} checks`);
process.exit(failed ? 1 : 0);
