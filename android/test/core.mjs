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
// (notebooks that link into each other: names for links, sheets with titles and tags, named dice, headings, links in code that are none)
const linking = JSON.stringify({ v: 1, rev: 2, id: 'k3f9m2q8xw4t', dice: [
  { n: ' Quarry die ', f: [{ n: 'Granite  sheet', t: '#stone #a', b: [note(5, '# Deep **note** ==x== `c`\nsee [[@bbbbbb2222/^b5|the deep note]] and [[@bbbbbb2222]] and [[@cccccc3333/ Some name |x]]'), note(6, '```\n[[@dddddd4444]]\n```\n[[@eeeeee5555/x]] and `[[@gggggg7777]]` as code')] }, { n: 'only a title' }, { t: '#only' }, {}, {}, {}] },
  { f: [{ b: [note(7, '  ## Second\n- [[@bad]] [[@ffffff6666/^b2.3]]'), note(8, '#nospace\n')] }] },
] });
const files = {
  'built.html': built, 'rich.html': rich, 'sealed.html': sealed, 'plain.html': withStore(built, '{"plain":1}'), 'broken-store.html': withStore(built, '{"dice": [1, 2'),
  'list-store.html': withStore(built, '[1, 2]'), 'word-store.html': withStore(built, '"x"'), 'earlier.html': withStore(earlier, full), 'earlier-rich.html': rich.replace(/^(version\s*=\s*")[^"]+(")/m, (_, a, b) => a + '0.0.9' + b),
  'linking.html': withStore(built, linking), 'linking-spaced.html': withStore(built, ' {"rev":1, "id":"abcdef1234", "dice":[]} '), 'linking-other-id.html': withStore(built, '{"id":"Not Valid","dice":[]}'),
  'linking-sealed.html': withStore(built, '{"locked":1,"id":"abcdef1234"}'),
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
const holding = Object.keys(files);
for (const name of holding) asks.push(['contents', paths[name]]);
const naming = [['built.html', 'qqqqqq1111'], ['plain.html', 'qqqqqq1111'], ['linking.html', 'zzzzzz9999'], ['linking-spaced.html', 'zzzzzz9999'], ['linking-other-id.html', 'zzzzzz9999'], ['sealed.html', 'zzzzzz9999'], ['linking-sealed.html', 'zzzzzz9999'], ['list-store.html', 'zzzzzz9999'], ['broken-store.html', 'zzzzzz9999'], ['built.html', 'No Good'], ['no-notebook.html', 'zzzzzz9999']];
naming.forEach(([name, id], i) => asks.push(['named', paths[name], id, join(tmp, 'named-' + i)]));
const heads = ['# A **heading** with [[a link]] and [[x|shown]]', '\n\n   \n```\ncode\n```', '---\n- [ ] a task that is long enough to be cut off somewhere along the way, as it is', '  3) numbered', '> quoted *words*', 'plain', ''];
for (const h of heads) asks.push(['head', JSON.stringify(h), 40]);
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

for (const name of holding) {
  const theirs = said[at++], mine = lib.contents(files[name]);
  check(`what ${name} holds, to be searched and linked to, is read alike`, JSON.stringify(mine) === JSON.stringify(theirs), JSON.stringify([mine, theirs]).slice(0, 1500));
}
naming.forEach(([name, id], i) => {
  const theirs = said[at++], mine = lib.withBookId(files[name], id);
  const made = theirs === true ? readFileSync(join(tmp, 'named-' + i), 'utf8') : null;
  check(`${name} given the name for links ${id}: the same page, or refused alike`, mine === made && (mine === null) === (theirs === null), JSON.stringify([mine === null, theirs, mine && made && mine.length - made.length]));
});
for (const h of heads) { const theirs = said[at++]; check(`how ${JSON.stringify(h.slice(0, 20))} begins is said alike`, theirs === lib.headOf(h, 40), JSON.stringify([theirs, lib.headOf(h, 40)])); }
{
  const c = lib.contents(files['linking.html']);
  check('what a notebook holds: its name for links, its sheets by title and tags, its named dice, its notes by their headings - and its links into other notebooks, not those in code',
    c.book === 'k3f9m2q8xw4t' && JSON.stringify(c.sheets.map((x) => [x.die, x.face, x.title, x.tags])) === JSON.stringify([[0, 0, 'Granite  sheet', '#stone #a'], [0, 1, 'only a title', ''], [0, 2, '', '#only'], [1, 0, '', '']]) &&
    JSON.stringify(c.dice) === JSON.stringify([{ die: 0, name: 'Quarry die' }]) && JSON.stringify(c.notes.map((n) => n.name)) === JSON.stringify(['Deep note x c', '', 'Second', '']) &&
    JSON.stringify(c.links.map((l) => [l.from, l.book, l.to])) === JSON.stringify([[5, 'bbbbbb2222', '^b5'], [5, 'bbbbbb2222', ''], [5, 'cccccc3333', 'Some name'], [6, 'eeeeee5555', 'x'], [7, 'ffffff6666', '^b2.3']]),
    JSON.stringify(c));
  const named = lib.withBookId(files['built.html'], 'qqqqqq1111'), renamed = lib.withBookId(files['linking.html'], 'zzzzzz9999');
  check('a notebook is given a name for links in its notes and nowhere else - a new one, or in place of the one it has -, and one under lock is not',
    named.replace('{"id":"qqqqqq1111"}', '{}') === files['built.html'] && renamed.replace('"id":"zzzzzz9999"', '"id":"k3f9m2q8xw4t"') === files['linking.html'] && lib.withBookId(files['sealed.html'], 'zzzzzz9999') === null && lib.withBookId(files['built.html'], 'No Good') === null,
    String(named && named.length));
}

rmSync(tmp, { recursive: true, force: true });
console.log(failed ? `\n${failed} of ${n} failed` : `\nall well: ${n} checks`);
process.exit(failed ? 1 : 0);
