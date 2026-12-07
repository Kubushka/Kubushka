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

  Object.defineProperty(window, '__kubushkaHost', { value: Object.freeze({ out, cover }) });
})();
