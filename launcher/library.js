'use strict';
// The notebooks the launcher knows: every Kubushka notebook that lies in one folder.
// A notebook is a single HTML file; nothing about it is kept anywhere else but
// what the launcher adds for its own overview - a colour, a small picture, and
// what it read off the file the last time it looked (so that it need not read
// every file again each time it starts).

const fs = require('fs');
const fsp = fs.promises;
const path = require('path');
const { pathToFileURL } = require('node:url');
const crypto = require('crypto');

const STORE = '<script type="application/json" id="store">';
const MOST = 80;

// ---- the parts of a notebook's page
//
// A notebook is a page whose parts lie in script elements, one after the other
// (see src/bin/weave.rs): the notes (id="store"), what a lock has sealed
// (id="vault"), the source files (data-src), the files kept in it (data-file),
// the program (id="wasm") and what starts it (id="boot") - and, before the
// notes, the earlier versions a notebook keeps of itself (data-version). The
// notes, the vault, the kept files and the versions are the reader's;
// everything else is the program.

const OPEN = '<script', CLOSE = '</script>';
/// The script elements of a page: their attributes, their text, and where they stand.
function parts(html) {
  const out = [];
  let at = 0;
  for (;;) {
    const i = html.indexOf('\n' + OPEN + ' ', at);
    if (i < 0) break;
    const a = i + 1 + OPEN.length, gt = html.indexOf('>', a), end = html.indexOf(CLOSE, a);
    if (gt < 0 || end < 0 || gt > end) break;
    out.push({ attrs: html.slice(a, gt), text: html.slice(gt + 1, end), from: i + 1, to: end + CLOSE.length });
    at = end + CLOSE.length;
  }
  return out;
}
const attr = (attrs, name) => {
  const key = ' ' + name + '="', i = attrs.indexOf(key);
  if (i < 0) return null;
  const j = attrs.indexOf('"', i + key.length);
  return j < 0 ? null : attrs.slice(i + key.length, j);
};
const plainName = (n) => !!n && !n.startsWith('.') && !/[\/\\"<>&\u0000-\u001f\u007f]/.test(n);
const isReaders = (p) => attr(p.attrs, 'id') === 'store' || attr(p.attrs, 'id') === 'vault' || attr(p.attrs, 'data-file') !== null || attr(p.attrs, 'data-version') !== null;

/// Which program a page carries: its number (from the Cargo.toml it holds), and a
/// mark that is the same for two pages exactly when everything but the reader's
/// own - notes, vault, kept files - is the same in both.
function program(html) {
  const list = parts(html);
  if (!list.some((p) => attr(p.attrs, 'id') === 'wasm')) return null;
  const h = crypto.createHash('sha256');
  let at = 0, version = '';
  for (const p of list) {
    if (attr(p.attrs, 'data-src') === 'Cargo.toml') version = (/^version\s*=\s*"([^"]+)"/m.exec(p.text) || ['', ''])[1];
    if (!isReaders(p)) continue;
    // (with the line it stands on: how many of them there are says nothing of the program)
    h.update(html.slice(at, p.from - 1));
    at = p.to;
  }
  h.update(html.slice(at));
  return { version, mark: h.digest('hex').slice(0, 24) };
}

/// Is version `a` later than version `b`? (1.10.0 is later than 1.9.3; a page without a number is the earliest.)
function later(a, b) {
  const n = (v) => String(v || '').split(/[.+-]/).slice(0, 3).map((x) => parseInt(x, 10) || 0);
  const [x, y] = [n(a), n(b)];
  for (let i = 0; i < 3; i++) if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
  return false;
}

/// The program of `fresh` around what is the reader's in `old`: its notes, what its
/// lock has sealed, the files kept in it, and the earlier versions it keeps of itself. Byte for byte what
/// `./build.sh --notes old.html` makes of the same two.
function renew(fresh, old) {
  const mine = parts(old), theirs = parts(fresh);
  const store = mine.find((p) => attr(p.attrs, 'id') === 'store');
  const slot = theirs.find((p) => attr(p.attrs, 'id') === 'store'), wasm = theirs.find((p) => attr(p.attrs, 'id') === 'wasm');
  if (!store || !slot || !wasm || slot.from > wasm.from) throw new Error('not_a_notebook');
  const el = (attrs, text) => OPEN + attrs + '>' + text + CLOSE;
  const vault = mine.find((p) => attr(p.attrs, 'id') === 'vault');
  const kept = mine.filter((p) => plainName(attr(p.attrs, 'data-file')));
  const names = new Set(kept.map((p) => attr(p.attrs, 'data-file')));
  let out = '', at = 0;
  for (const p of theirs) {
    const id = attr(p.attrs, 'id'), file = attr(p.attrs, 'data-file');
    if (id === 'store') {
      out += fresh.slice(at, p.from);
      for (const v of mine) if (attr(v.attrs, 'data-version') !== null) out += el(v.attrs, v.text) + '\n';
      out += el(' type="application/json" id="store"', store.text);
      if (vault) out += '\n' + el(' type="application/octet-stream" id="vault"', vault.text);
    } else if (id === 'vault' || attr(p.attrs, 'data-version') !== null || (file !== null && names.has(file))) {
      // (the new page's own is put aside for the reader's: with the line it stood on)
      out += fresh.slice(at, p.from - 1);
      at = p.to;
      continue;
    } else if (id === 'wasm') {
      out += fresh.slice(at, p.from);
      for (const k of kept) out += el(` type="application/octet-stream" data-file="${attr(k.attrs, 'data-file')}" data-mime="${attr(k.attrs, 'data-mime') || ''}"`, k.text) + '\n';
      out += fresh.slice(p.from, p.to);
    } else {
      continue;
    }
    at = p.to;
  }
  return out + fresh.slice(at);
}

/// What a notebook's file says of it - or null, if the file is not a notebook.
/// The form of what is kept about the notebooks between two runs.
const KEPT = 3;

function inspect(html) {
  const at = html.indexOf(STORE);
  if (at < 0 || !html.includes('id="wasm"')) return null;
  const a = at + STORE.length, b = html.indexOf('</script>', a);
  // (what is counted is what is shown: of a notebook that keeps how it works out of
  // sight, the sheets and notes that explain it are not its contents)
  const info = { fresh: true, locked: false, plain: false, sheets: 0, notes: 0, todo: 0, aside: 0, title: '' };
  let s = null;
  try { s = JSON.parse(html.slice(a, b < 0 ? a : b)); } catch (_) { return info; }
  if (!s || typeof s !== 'object') return info;
  info.locked = !!s.locked;
  info.plain = !!s.plain;
  const prog = program(html);
  if (prog) Object.assign(info, { version: prog.version, mark: prog.mark });
  const dice = Array.isArray(s.dice) ? s.dice : [];
  info.fresh = !info.locked && dice.length === 0;
  const head = (text) => text.split('\n')[0].replace(/^#+\s*/, '').replace(/(^|\s)#[^\s#]+/g, ' ').replace(/[*_~=`\[\]]/g, '').trim();
  for (const d of dice) {
    if (!d || typeof d !== 'object') continue;
    for (const [group, seen] of [[d.f, true], [d.h, false]]) {
      for (const f of Array.isArray(group) ? group : []) {
        if (!f || typeof f !== 'object') continue;
        const notes = Array.isArray(f.b) ? f.b : [];
        if (!seen) { info.aside += notes.length; continue; }
        if (notes.length || (Array.isArray(f.s) && f.s.length)) info.sheets++;
        info.notes += notes.length;
        for (const n of notes) {
          const text = Array.isArray(n) && typeof n[5] === 'string' ? n[5] : '';
          const open = text.match(/^\s*(?:[-*+]|\d+[.)])\s+\[ \]/gm);
          if (open) info.todo += open.length;
          if (!info.title && text.startsWith('#')) info.title = head(text).slice(0, 120);
        }
      }
    }
  }
  return info;
}

/// A name a file can have, here and on other computers: no strokes, no dots in front.
function cleanName(name) {
  let n = String(name || '').normalize('NFC').replace(/[\u0000-\u001f\u007f<>:"/\\|?*]/g, ' ').replace(/\s+/g, ' ').trim();
  n = n.replace(/\.html?$/i, '').replace(/^\.+/, '').replace(/[. ]+$/, '').trim();
  // (names that Windows keeps for itself are no names for a file)
  if (/^(con|prn|aux|nul|com[1-9]|lpt[1-9])(\.|$)/i.test(n)) return '';
  return [...n].slice(0, MOST).join('').trim();
}

async function writeAtomic(file, data) {
  // (first beside it, whole and on the disk; then in its place: a crash leaves the old file or the new one)
  const part = path.join(path.dirname(file), '.' + path.basename(file) + '.' + crypto.randomBytes(4).toString('hex') + '.part');
  const h = await fsp.open(part, 'wx');
  try {
    await h.writeFile(data);
    await h.sync();
  } finally {
    await h.close();
  }
  try {
    await fsp.rename(part, file);
  } catch (e) {
    await fsp.rm(part, { force: true });
    throw e;
  }
}

class Library {
  /// dir: where the notebooks lie; dataDir: where the launcher keeps what is its own;
  /// templates: { guide }, the notebook new ones begin as; trash(file): takes a file away.
  constructor({ dir, dataDir, templates, trash }) {
    this.dir = dir;
    this.dataDir = dataDir;
    this.templates = templates;
    this.trash = trash;
    this.indexFile = path.join(dataDir, 'library.json');
    this.thumbs = path.join(dataDir, 'thumbs');
    this.index = {};
    try {
      const j = JSON.parse(fs.readFileSync(this.indexFile, 'utf8'));
      if (j && j.dir === dir && j.books && typeof j.books === 'object') this.index = j.books;
      // (what an earlier launcher read off the files is read again; who they are, and their colours, stay)
      if (j.v !== KEPT) for (const e of Object.values(this.index)) if (e && typeof e === 'object') delete e.mtime;
    } catch (_) { /* nothing kept yet */ }
    this.writing = null;
  }

  keep() {
    // (written a moment later, and once for many changes)
    if (this.writing) return;
    this.writing = setTimeout(() => {
      this.writing = null;
      fs.mkdirSync(this.dataDir, { recursive: true });
      writeAtomic(this.indexFile, JSON.stringify({ v: KEPT, dir: this.dir, books: this.index })).catch(() => {});
    }, 200);
  }

  keepNow() {
    if (this.writing) clearTimeout(this.writing);
    this.writing = null;
    try {
      fs.mkdirSync(this.dataDir, { recursive: true });
      fs.writeFileSync(this.indexFile, JSON.stringify({ v: KEPT, dir: this.dir, books: this.index }));
    } catch (_) { /* then it is read off the files again next time */ }
  }

  entry(file) {
    let e = this.index[file];
    if (!e) e = this.index[file] = { id: crypto.randomBytes(6).toString('hex'), color: 0, opened: 0 };
    return e;
  }

  full(file) {
    // (a name, and nothing that leads out of the folder)
    if (typeof file !== 'string' || !file || file === '.' || file === '..' || path.basename(file) !== file) throw new Error('bad_name');
    return path.join(this.dir, file);
  }

  thumbOf(id) {
    return path.join(this.thumbs, id + '.jpg');
  }

  /// The program new notebooks begin with - the launcher's own: its number and its mark (see `program`).
  latest() {
    const file = this.templates && this.templates.guide;
    if (!file) return null;
    try {
      const st = fs.statSync(file);
      const key = file + ':' + Math.round(st.mtimeMs) + ':' + st.size;
      if (!this.newest || this.newest.key !== key) this.newest = { key, ...(program(fs.readFileSync(file, 'utf8')) || {}) };
    } catch (_) { return null; }
    return this.newest.mark ? this.newest : null;
  }

  /// Does a notebook carry an earlier Kubushka than the launcher's? Its number says so, and nothing else: one of the
  /// same number may have been built a little later than the launcher's own, and is left as it is.
  stale(info) {
    const now = this.latest();
    return !!(now && info && info.mark && info.mark !== now.mark && later(now.version, info.version));
  }

  /// The launcher's program around the notes of a notebook. What the file was before
  /// is kept beside the launcher's own things, one copy for each notebook.
  async update(file) {
    const now = this.latest(), e = this.index[file];
    if (!now || !e || !e.info) throw new Error('not_a_notebook');
    const full = this.full(file);
    const old = await fsp.readFile(full, 'utf8');
    const made = renew(await fsp.readFile(this.templates.guide, 'utf8'), old);
    // (never without having looked: the notes must be in it as they were, and the program must be the new one)
    const a = parts(old).find((p) => attr(p.attrs, 'id') === 'store'), b = parts(made).find((p) => attr(p.attrs, 'id') === 'store');
    const prog = program(made);
    if (!a || !b || a.text !== b.text || !prog || prog.mark !== now.mark) throw new Error('not_a_notebook');
    // (and nothing of the reader's may be missing: what a lock has sealed, the files, the earlier versions)
    const has = new Set(parts(made).map((p) => p.attrs + '>' + p.text));
    const had = parts(old).filter((p) => attr(p.attrs, 'id') === 'vault' || attr(p.attrs, 'data-version') !== null || plainName(attr(p.attrs, 'data-file')));
    if (!had.every((p) => has.has(p.attrs + '>' + p.text))) throw new Error('not_a_notebook');
    const before = path.join(this.dataDir, 'before-update');
    await fsp.mkdir(before, { recursive: true });
    const copy = path.join(before, e.id + ' ' + file);
    for (const n of await fsp.readdir(before)) if (n.startsWith(e.id + ' ') && n !== path.basename(copy)) await fsp.rm(path.join(before, n), { force: true });
    await fsp.copyFile(full, copy);
    await writeAtomic(full, made);
    return { copy };
  }

  /// What the overview shows of one notebook.
  async card(file) {
    const e = this.index[file];
    let thumb = 0;
    try { thumb = Math.round((await fsp.stat(this.thumbOf(e.id))).mtimeMs); } catch (_) { /* no picture yet */ }
    return {
      file, id: e.id, name: file.replace(/\.html?$/i, ''), color: e.color || 0, opened: e.opened || 0,
      mtime: e.mtime || 0, size: e.size || 0, info: e.info || {}, template: !!e.template, stale: this.stale(e.info), thumb: thumb && !(e.info && e.info.locked) ? pathToFileURL(this.thumbOf(e.id)).href + '?' + thumb : '',
    };
  }

  /// Every notebook in the folder. Files that have not changed since they were last
  /// read are not read again.
  async list() {
    await fsp.mkdir(this.dir, { recursive: true });
    const names = (await fsp.readdir(this.dir)).filter((n) => /\.html?$/i.test(n) && !n.startsWith('.'));
    const found = new Set();
    let changed = false;
    const read = async (file) => {
      let st;
      try { st = await fsp.stat(this.full(file)); } catch (_) { return; }
      if (!st.isFile()) return;
      const known = this.index[file];
      const mtime = Math.round(st.mtimeMs);
      if (known && known.mtime === mtime && known.size === st.size) {
        if (known.info) found.add(file);
        return;
      }
      let info = null;
      try { info = inspect(await fsp.readFile(this.full(file), 'utf8')); } catch (_) { info = null; }
      changed = true;
      if (!info) {
        // (some other page: remembered as such, so that it is not read again)
        if (known && known.info) delete this.index[file];
        this.index[file] = { ...(this.index[file] || { id: '', color: 0, opened: 0 }), mtime, size: st.size, info: null };
        return;
      }
      const e = this.entry(file);
      if (!e.id) e.id = crypto.randomBytes(6).toString('hex');
      Object.assign(e, { mtime, size: st.size, info });
      // (a notebook that is under lock now: the picture taken of it before does not stay in the open)
      if (info.locked) await fsp.rm(this.thumbOf(e.id), { force: true }).catch(() => {});
      found.add(file);
    };
    // (a few at a time: the files are large)
    for (let i = 0; i < names.length; i += 6) await Promise.all(names.slice(i, i + 6).map(read));
    for (const file of Object.keys(this.index)) {
      if (!names.includes(file)) {
        const id = this.index[file].id;
        delete this.index[file];
        changed = true;
        if (id) fsp.rm(this.thumbOf(id), { force: true }).catch(() => {});
      }
    }
    if (changed) this.keep();
    return Promise.all([...found].map((f) => this.card(f)));
  }

  has(file) {
    return fs.existsSync(this.full(file));
  }

  /// Is this file of the folder a notebook - now, as it lies there? Nothing that is not is renamed, copied,
  /// thrown away or written by the launcher: a folder may hold other pages, and they are not its business.
  async mine(file) {
    let ok = false;
    try { ok = !!inspect(await fsp.readFile(this.full(file), 'utf8')); } catch (_) { ok = false; }
    if (!ok) throw new Error('not_a_notebook');
  }

  /// A name nothing in the folder has yet: the one asked for, or that with a number.
  freeName(wish) {
    const base = cleanName(wish);
    if (!base) return '';
    const taken = new Set();
    try { for (const n of fs.readdirSync(this.dir)) taken.add(n.toLowerCase()); } catch (_) { /* no folder yet */ }
    if (!taken.has((base + '.html').toLowerCase())) return base;
    for (let i = 2; i < 10000; i++) if (!taken.has((base + ' ' + i + '.html').toLowerCase())) return base + ' ' + i;
    return '';
  }

  /// A new notebook of a kind: 'guide' (it begins with its first notes), 'blank' (how it
  /// works is out of sight), or 'template': a copy of the notebook `from` of this folder,
  /// one that is marked as a template. Nothing is ever written over.
  async create({ name, kind, color, from: model }) {
    const n = cleanName(name);
    if (!n) throw new Error('bad_name');
    const file = n + '.html';
    if ([...await fsp.readdir(this.dir).catch(() => [])].some((x) => x.toLowerCase() === file.toLowerCase())) throw new Error('exists');
    if (kind === 'template') {
      const e = this.index[String(model)];
      if (!e || !e.template || !e.info) throw new Error('bad_kind');
      await fsp.copyFile(this.full(String(model)), this.full(file), fs.constants.COPYFILE_EXCL);
      // (the copy is a notebook like any other: it is no template itself)
      this.entry(file).color = color | 0;
      this.keep();
      return file;
    }
    const from = kind === 'guide' || kind === 'blank' ? this.templates.guide : null;
    if (!from) throw new Error('bad_kind');
    let html = await fsp.readFile(from, 'utf8');
    if (kind === 'blank') {
      const at = html.indexOf(STORE), a = at + STORE.length, b = html.indexOf('</script>', a);
      if (at < 0 || html.slice(a, b).trim() !== '{}') throw new Error('bad_kind');
      html = html.slice(0, a) + '{"plain":1}' + html.slice(b);
    }
    await fsp.mkdir(this.dir, { recursive: true });
    await fsp.writeFile(this.full(file), html, { flag: 'wx' });
    const e = this.entry(file);
    e.color = color | 0;
    this.keep();
    return file;
  }

  async rename(file, wish) {
    const n = cleanName(wish);
    if (!n) throw new Error('bad_name');
    const to = n + '.html';
    if (to === file) return file;
    await this.mine(file);
    // (another notebook of that name - but not this one, written with other capitals)
    if (to.toLowerCase() !== file.toLowerCase() && (await fsp.readdir(this.dir)).some((x) => x.toLowerCase() === to.toLowerCase())) throw new Error('exists');
    await fsp.rename(this.full(file), this.full(to));
    if (this.index[file]) {
      this.index[to] = this.index[file];
      delete this.index[file];
    }
    this.keep();
    return to;
  }

  async duplicate(file) {
    const n = this.freeName(file.replace(/\.html?$/i, ''));
    if (!n) throw new Error('bad_name');
    const to = n + '.html';
    await this.mine(file);
    await fsp.copyFile(this.full(file), this.full(to), fs.constants.COPYFILE_EXCL);
    const e = this.entry(to);
    e.color = (this.index[file] || {}).color || 0;
    this.keep();
    return to;
  }

  async remove(file) {
    const e = this.index[file];
    await this.mine(file);
    await this.trash(this.full(file));
    if (e && e.id) await fsp.rm(this.thumbOf(e.id), { force: true }).catch(() => {});
    delete this.index[file];
    this.keep();
  }

  /// Copies of notebooks that lie elsewhere. Says which were taken in, and which are no notebooks.
  async takeIn(files) {
    const taken = [], refused = [];
    await fsp.mkdir(this.dir, { recursive: true });
    for (const from of files) {
      let ok = false;
      try { ok = !!inspect(await fsp.readFile(from, 'utf8')); } catch (_) { ok = false; }
      const n = ok ? this.freeName(path.basename(from)) : '';
      if (!n) { refused.push(path.basename(from)); continue; }
      await fsp.copyFile(from, this.full(n + '.html'), fs.constants.COPYFILE_EXCL);
      this.entry(n + '.html');
      taken.push(n);
    }
    this.keep();
    return { taken, refused };
  }

  setColor(file, color) {
    if (!this.index[file]) return;
    this.index[file].color = Math.max(0, Math.min(5, color | 0));
    this.keep();
  }

  /// A notebook is marked as one that new notebooks can be made from - or no longer.
  setTemplate(file, on) {
    if (!this.index[file] || !this.index[file].info) return;
    if (on) this.index[file].template = true;
    else delete this.index[file].template;
    this.keep();
  }

  touchOpened(file) {
    if (!this.index[file]) return;
    this.index[file].opened = Date.now();
    this.keep();
  }
}

module.exports = { Library, inspect, cleanName, writeAtomic, parts, program, renew, later };
