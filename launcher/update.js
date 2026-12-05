'use strict';
// A later launcher: whether there is one, and - where the program can put it in
// its own place - the way to it.
//
// Once a day, and only as long as it has not been turned off, the launcher asks
// the place its releases are published at for the latest of them. That is one
// question; it says nothing of the reader or of the notebooks - only what every
// question on a network says: where it comes from. What comes back is compared
// with the number of this program. A later one is shown on the overview.
//
// What happens then depends on how the program got onto the computer:
//
//   an AppImage           is fetched, checked, and put in the place of the file
//                         that is running; the next start is the new one
//   installed on Windows  the new installer is fetched, checked, and run without
//                         a word when the program is left (or at once: "restart")
//   on a Mac              the new program is fetched into the downloads and shown
//                         there (it is not signed, and cannot replace itself)
//   anything else         the page of the release is opened in the browser
//
// Nothing that was fetched is used before its SHA-256 is the one the release
// names for it; and nothing is fetched from anywhere but the release's own place.

const fs = require('fs');
const fsp = fs.promises;
const path = require('path');
const crypto = require('crypto');
const { spawn } = require('child_process');
const { later } = require('./library');

const REPO = 'Kubushka/Kubushka';
const FEED = 'https://api.github.com/repos/' + REPO + '/releases/latest';
/// How long an answer is good for: nobody is asked twice in this time.
const GOOD_FOR = 20 * 3600 * 1000;
const SUMS = 'SHA256SUMS';

/// Which file of a release is this program's, and what can be done with it.
function wanted({ platform, arch, appImage }) {
  if (platform === 'linux') return appImage && arch === 'x64' ? { how: 'replace', fits: (n) => /-linux-x86_64\.AppImage$/.test(n) } : null;
  if (platform === 'win32') return { how: 'install', fits: (n) => n.endsWith('-windows-' + arch + '-setup.exe') };
  if (platform === 'darwin') return { how: 'open', fits: (n) => n.endsWith('-mac-' + arch + '.zip') };
  return null;
}

/// May something of the release lie at this address? Only in the release's own place:
/// the repository's releases - or, where another feed was named, beside that feed.
function trusted(url, feed, kind) {
  let u;
  try { u = new URL(url); } catch (_) { return false; }
  if (feed === FEED) return u.protocol === 'https:' && u.hostname === 'github.com' && u.pathname.startsWith('/' + REPO + '/releases/' + (kind === 'file' ? 'download/' : ''));
  try { return u.origin === new URL(feed).origin; } catch (_) { return false; }
}

/// What a release says of itself, read with suspicion: its number, its page, and
/// the file in it that is this program's (with what is known to check it by).
function release(json, { feed, want }) {
  if (!json || typeof json !== 'object' || json.draft || json.prerelease) return null;
  const version = String(json.tag_name || '').replace(/^v/, '');
  if (!/^\d+\.\d+\.\d+$/.test(version)) return null;
  const out = { version, page: trusted(json.html_url, feed, 'page') ? String(json.html_url) : '', name: '', url: '', size: 0, digest: '', sums: '' };
  const assets = (Array.isArray(json.assets) ? json.assets : []).filter((a) => a && typeof a.name === 'string' && trusted(a.browser_download_url, feed, 'file'));
  const mine = want && assets.find((a) => want.fits(a.name) && path.basename(a.name) === a.name);
  if (mine) {
    const digest = /^sha256:([0-9a-f]{64})$/.exec(String(mine.digest || ''));
    const sums = assets.find((a) => a.name === SUMS);
    Object.assign(out, { name: mine.name, url: mine.browser_download_url, size: +mine.size || 0, digest: digest ? digest[1] : '', sums: sums ? sums.browser_download_url : '' });
  }
  return out;
}

/// The sum a list of sums (as `sha256sum` writes it) names for a file.
function sumIn(text, name) {
  for (const line of String(text).split('\n')) {
    const m = /^([0-9a-f]{64})\s+\*?(.+)$/.exec(line.trim());
    if (m && m[2] === name) return m[1];
  }
  return '';
}

async function sumOf(file) {
  const h = crypto.createHash('sha256');
  for await (const chunk of fs.createReadStream(file)) h.update(chunk);
  return h.digest('hex');
}

class Updater {
  /// version: this program's; feed: where to ask; env: { platform, arch, appImage };
  /// dirs: { data, downloads }; fetch(url, opts): a question on the network;
  /// kept: what is remembered between sittings (and `keep()` writes it down);
  /// on(): may the network be asked at all?; changed(): something to show anew;
  /// open(url), show(file), quit(): what the program around this does for it.
  constructor(o) {
    Object.assign(this, o);
    this.feed = o.feed || FEED;
    this.want = wanted(o.env);
    this.step = '';
    this.part = 0;
    this.file = '';
    this.after = false;
    this.asking = false;
  }

  /// Is a later program known - one the reader has not put off?
  found() {
    const k = this.kept;
    return !!(this.on() && k.version && later(k.version, this.version) && k.skip !== k.version);
  }

  how() {
    return this.want && this.kept.url ? this.how_ || this.want.how : 'page';
  }

  /// What the overview shows of all this.
  view() {
    const k = this.kept;
    return { on: this.on(), mine: this.version, version: this.found() ? k.version : '', step: this.found() ? this.step || 'found' : '', how: this.how(), part: this.part, page: !!k.page };
  }

  /// Ask for the latest release - not more often than once in a while, unless told to.
  async check(force) {
    if (!this.on() || this.asking || this.step === 'fetching') return false;
    if (!force && Date.now() - (this.kept.at || 0) < GOOD_FOR) return false;
    this.asking = true;
    try {
      const r = await this.fetch(this.feed, { headers: { Accept: 'application/vnd.github+json' }, signal: AbortSignal.timeout(12000) });
      this.kept.at = Date.now();
      const rel = r.ok ? release(await r.json(), this) : null;
      if (rel && rel.version !== this.kept.version) {
        // (another one than the one that was known: what was fetched of that one is of no use now)
        this.step = '';
        this.file = '';
      }
      if (rel) Object.assign(this.kept, rel);
      this.keep();
    } catch (_) {
      // (no network, or no answer: asked again the next time)
    } finally {
      this.asking = false;
    }
    this.changed();
    return true;
  }

  /// Put this release off: nothing more is said of it. The next one is shown again.
  skip() {
    this.kept.skip = this.kept.version;
    this.keep();
    this.changed();
  }

  page() {
    if (this.kept.page) this.open(this.kept.page);
  }

  async sum() {
    const k = this.kept;
    if (k.digest) return k.digest;
    if (!k.sums) return '';
    const r = await this.fetch(k.sums, { signal: AbortSignal.timeout(20000) });
    return r.ok ? sumIn(await r.text(), k.name) : '';
  }

  /// Fetch the new program, check it, and put it where it can begin from.
  async get() {
    const k = this.kept, want = this.want;
    if (!this.found() || this.step === 'fetching' || this.step === 'ready') return;
    if (!want || !k.url) return this.page();
    this.step = 'fetching';
    this.part = 0;
    this.changed();
    let part = '';
    try {
      const sum = await this.sum();
      if (!sum) throw new Error('nothing to check it by');
      // where it is fetched to: beside the file it is to replace; among the launcher's own things; into the downloads
      let how = want.how, dir = this.dirs.downloads;
      if (how === 'replace') {
        dir = path.dirname(this.env.appImage);
        try { await fsp.access(dir, fs.constants.W_OK); await fsp.access(this.env.appImage, fs.constants.W_OK); } catch (_) { how = 'open'; dir = this.dirs.downloads; }
      } else if (how === 'install') {
        dir = path.join(this.dirs.data, 'update');
      }
      await fsp.mkdir(dir, { recursive: true });
      const file = path.join(dir, how === 'replace' ? '.' + path.basename(this.env.appImage) + '.new' : k.name);
      let have = false;
      try { have = (await sumOf(file)) === sum; } catch (_) { have = false; }
      if (!have) {
        part = file + '.part';
        const r = await this.fetch(k.url, {});
        if (!r.ok || !r.body) throw new Error('not there: ' + r.status);
        const total = k.size || +r.headers.get('content-length') || 0;
        const h = crypto.createHash('sha256'), out = fs.createWriteStream(part);
        let got = 0, told = 0;
        try {
          for await (const chunk of r.body) {
            const b = Buffer.from(chunk);
            got += b.length;
            // (more than it was said to be is not what was asked for)
            if (total && got > total) throw new Error('longer than it should be');
            h.update(b);
            if (!out.write(b)) await new Promise((go) => out.once('drain', go));
            if (total && Date.now() - told > 150) { told = Date.now(); this.part = Math.min(0.99, got / total); this.changed(); }
          }
        } finally {
          await new Promise((done) => out.end(done));
        }
        if (h.digest('hex') !== sum) throw new Error('not what the release names');
        await fsp.rename(part, file);
        part = '';
      }
      if (how === 'replace') {
        // (the program that is running keeps the file it began from; whoever starts it next gets this one)
        await fsp.chmod(file, 0o755);
        await fsp.rename(file, this.env.appImage);
        this.file = this.env.appImage;
        // (older installers that lie around are of no use any more)
      } else {
        this.file = file;
        if (how === 'install') for (const n of await fsp.readdir(dir)) if (n !== k.name) await fsp.rm(path.join(dir, n), { force: true, recursive: true });
      }
      this.how_ = how;
      this.part = 1;
      this.step = 'ready';
    } catch (e) {
      if (part) await fsp.rm(part, { force: true }).catch(() => {});
      this.why = String((e && e.message) || e);
      this.step = 'failed';
    }
    this.changed();
  }

  /// Begin with the new program: now, if that can be done from here.
  apply() {
    if (this.step !== 'ready') return;
    if (this.how() === 'open') return this.show(this.file);
    this.after = true;
    this.quit();
  }

  /// The program is being left for good: what is still to be done is done now.
  leaving() {
    if (this.step !== 'ready' || this.left) return;
    this.left = true;
    const env = { ...process.env };
    for (const k of ['APPIMAGE', 'APPDIR', 'ARGV0', 'OWD']) delete env[k];
    try {
      if (this.how() === 'replace' && this.after) {
        // (begun when this one is gone, and not before: two of them would not both stay)
        spawn('/bin/sh', ['-c', 'while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; exec "$2"', 'sh', String(process.pid), this.file], { detached: true, stdio: 'ignore', env }).unref();
      } else if (this.how() === 'install') {
        spawn(this.file, ['--updated', '/S'].concat(this.after ? ['--force-run'] : []), { detached: true, stdio: 'ignore' }).unref();
      }
    } catch (_) { /* then it stays as it is, and is offered again */ }
  }
}

module.exports = { Updater, wanted, release, trusted, sumIn, FEED };
