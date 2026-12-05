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

/// What a notebook's file says of it - or null, if the file is not a notebook.
/// The form of what is kept about the notebooks between two runs.
const KEPT = 2;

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

  /// What the overview shows of one notebook.
  async card(file) {
    const e = this.index[file];
    let thumb = 0;
    try { thumb = Math.round((await fsp.stat(this.thumbOf(e.id))).mtimeMs); } catch (_) { /* no picture yet */ }
    return {
      file, id: e.id, name: file.replace(/\.html?$/i, ''), color: e.color || 0, opened: e.opened || 0,
      mtime: e.mtime || 0, size: e.size || 0, info: e.info || {}, template: !!e.template, thumb: thumb && !(e.info && e.info.locked) ? pathToFileURL(this.thumbOf(e.id)).href + '?' + thumb : '',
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
    await fsp.copyFile(this.full(file), this.full(to), fs.constants.COPYFILE_EXCL);
    const e = this.entry(to);
    e.color = (this.index[file] || {}).color || 0;
    this.keep();
    return to;
  }

  async remove(file) {
    const e = this.index[file];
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

module.exports = { Library, inspect, cleanName, writeAtomic };
