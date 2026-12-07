// Put into every notebook the app opens, beside the notebook's own program. A notebook
// saves itself by sending itself back to where it came from; on a phone the system's
// browser shows the app that such a thing is being sent, but not what. So what is sent
// is handed over here, piece by piece, and the sending names it.
//
// The same goes for a file a notebook hands out (an export, a file it carries): the
// browser in the app has no downloads of its own, so the file is handed to the app,
// which lays it in the downloads of the phone. And for printing.
//
// `KEY` is a word only this notebook's own page is told: a page shut into a frame of
// the notebook sees the app's door, but cannot open it.
(() => {
  const host = window.KubushkaBook, key = 'KEY';
  if (!host || window.__kubushkaHost || location.origin !== 'ORIGIN') return;
  const plain = window.fetch.bind(window);
  const PIECE = 262144;

  // text, as it would be written out: what is no letter at all becomes the sign for that
  const whole = (s) => (s.toWellFormed ? s.toWellFormed() : s.replace(/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/g, '�'));
  const hand = (text) => {
    const id = crypto.randomUUID();
    text = whole(text);
    host.begin(key, id);
    for (let i = 0; i < text.length;) {
      let j = Math.min(text.length, i + PIECE);
      // (never between the two halves of one letter)
      const c = text.charCodeAt(j - 1);
      if (j < text.length && c >= 0xd800 && c <= 0xdbff) j--;
      host.part(key, id, text.slice(i, j));
      i = j;
    }
    return id;
  };

  window.fetch = async function (input, init) {
    let sent = null;
    try {
      const asked = input instanceof Request;
      const method = String((init && init.method) || (asked && input.method) || 'GET').toUpperCase();
      const url = new URL(asked ? input.url : String(input), location.href);
      if (method === 'PUT' && url.origin === location.origin) {
        let body = init && init.body !== undefined ? init.body : asked ? await input.clone().text() : '';
        if (typeof body !== 'string') body = await new Response(body).text();
        const headers = new Headers((init && init.headers) || (asked ? input.headers : undefined));
        headers.set('X-Kubushka-Body', hand(body));
        sent = [url.href, { method: 'PUT', headers, body: '', cache: 'no-store' }];
      }
    } catch (_) { sent = null; }
    return sent ? plain(sent[0], sent[1]) : plain(input, init);
  };

  // a file that is handed out
  const out = async (href, name) => {
    try {
      const blob = await (await plain(href)).blob();
      const bytes = new Uint8Array(await blob.arrayBuffer());
      const id = crypto.randomUUID();
      host.fileBegin(key, id, String(name || ''), blob.type || '');
      for (let i = 0; i < bytes.length; i += 196608) {
        let s = '';
        for (let j = i, end = Math.min(bytes.length, i + 196608); j < end; j += 32768) s += String.fromCharCode.apply(null, bytes.subarray(j, Math.min(end, j + 32768)));
        host.filePart(key, id, btoa(s));
      }
      host.fileEnd(key, id);
    } catch (_) { host.fileFailed(key, String(name || '')); }
  };
  const handedOut = (a) => !!a && a instanceof HTMLAnchorElement && a.hasAttribute('download') && /^(blob|data):/.test(a.href);
  const click = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    if (handedOut(this)) return void out(this.href, this.download);
    return click.call(this);
  };
  addEventListener('click', (e) => {
    const a = e.target && e.target.closest ? e.target.closest('a[download]') : null;
    if (handedOut(a)) { e.preventDefault(); out(a.href, a.download); }
  }, true);

  window.print = () => host.print(key);

  // What was shared with the app, for this notebook: the app says what there is - words as they are, files
  // by their number - and the files are fetched from the notebook's own address. The notebook lays it all
  // on a die that holds nothing yet; one of an earlier make, which knows nothing of that, takes it as it
  // takes files chosen and notes brought in: on the sheet in front. A notebook that had nothing unsaved is
  // saved with it at once - what was sent to it from elsewhere is not to be lost with the app.
  const take = async (m) => {
    let notes = 0;
    try {
      let book = null;
      // (a notebook under a password is there when it has been opened)
      for (let i = 0; i < 2400 && !book; i++) {
        const b = window.kubushka || window.alea;
        if (b && b.ex && (b.takeShared || b.takeFiles)) book = b; else await new Promise((r) => setTimeout(r, 250));
      }
      if (!book) throw new Error('no notebook');
      // (nothing unsaved: nothing written, that is - a view that was moved is nobody's loss)
      const unsaved = () => !!(book.ex.changed ? book.ex.changed() : book.ex.touched && book.ex.touched());
      const clean = !unsaved();
      const things = [];
      for (const th of m.things) {
        if (th.file === undefined) { things.push({ text: String(th.text || ''), title: String(th.title || '') }); continue; }
        try {
          const r = await plain('/.kubushka/shared/' + m.token + '/' + th.file, { cache: 'no-store' });
          if (r.ok) things.push(new File([await r.blob()], th.name || 'file', { type: th.type || '' }));
        } catch (_) { /* then without it */ }
      }
      if (typeof book.takeShared === 'function') notes = await book.takeShared(things);
      else {
        const files = things.filter((x) => x instanceof Blob), words = things.filter((x) => !(x instanceof Blob) && x.text.trim());
        if (words.length && book.importFiles) {
          const said = (w) => { const text = w.text.trim(), title = w.title.replace(/\s+/g, ' ').trim(); return !title || title === text ? text : /^https?:\/\/\S+$/.test(text) ? '[' + title.replace(/[\[\]]/g, ' ') + '](' + text + ')' : '# ' + title + '\n\n' + text; };
          await book.importFiles(words.map((w, i) => new File([said(w)], 'note-' + (i + 1) + '.md', { type: 'text/markdown' })));
          notes += words.length;
        }
        if (files.length && book.takeFiles) { await book.takeFiles(files, -1, -1); notes += files.length; }
      }
      if (notes && clean && m.save && book.save && unsaved()) await book.save();
    } catch (_) { /* said below: nothing came of it */ }
    host.shared(key, String(m.token), notes | 0);
  };

  // (the app can ask for a file by its address: one the notebook opened in a window of
  // its own, and that the browser in the app has no way to show)
  // The keyboard of the phone lies over the foot of the notebook. The browser in the app does not say
  // so; the app does, and the notebook is told as a browser on a phone would tell it: it puts its tools
  // away and keeps the line being written above the keyboard. (Told again whenever the browser says
  // something of the window: a notebook of an earlier make takes that for "no keyboard".) The app
  // learns whether the notebook can be told at all - one that cannot is made smaller instead.
  let keys = 0;
  const tell = () => {
    const book = window.kubushka || window.alea;
    if (!book || typeof book.cover !== 'function') return false;
    try { book.cover(keys); } catch (e) { return false; }
    return true;
  };
  const cover = (px) => { keys = Math.max(0, +px || 0); return tell(); };
  if (window.visualViewport) for (const what of ['resize', 'scroll']) window.visualViewport.addEventListener(what, () => { if (keys) setTimeout(tell, 0); });

  // (whether the notebook is to save itself, and how long after the last thing written: the app says,
  // as its reader has it set - and says again when that is changed)
  window.__kubushkaAuto = +'AUTO' || 0;

  // (`pace`: how often the notebook looks whether its file was written by somebody else - the app
  // says: often for a file on the phone, less often for one that a keeper far away has to be asked for)
  Object.defineProperty(window, '__kubushkaHost', { value: Object.freeze({ out, cover, take, pace: +'PACE' || 0 }) });
})();
