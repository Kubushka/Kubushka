// Kubushka, the host side.
//
// The notebook itself is a Rust program compiled to WebAssembly; it sits in
// this page as base64, next to its own source. This script is all the
// JavaScript there is: it starts the program, lends it a canvas and a hidden
// text field, passes on what the hands do - and writes the page out again
// when asked to save, which makes the page a quine.
(async () => {
  'use strict';
  const $ = (id) => document.getElementById(id);
  const canvas = $('paper'), quill = $('quill'), storeEl = $('store'), framesEl = $('frames');
  const main = canvas.getContext('2d');
  // what is painted on just now: the canvas, or the picture of a sheet (see `layers`)
  let ctx = main;
  const mctx = document.createElement('canvas').getContext('2d');
  const enc = new TextEncoder(), dec = new TextDecoder();
  // The language spoken, for the names and the order of days and months - and, where the
  // browser speaks that language too, as it is spoken where the browser is at home
  // (the 7th of December is 07/12 in Britain and 12/07 in America).
  const speech = () => {
    const lang = document.documentElement.lang || 'en', base = (l) => String(l).toLowerCase().split('-')[0];
    const own = (navigator.languages || [navigator.language || '']).find((l) => l && base(l) === base(lang));
    return own || lang;
  };
  const dates = new Map();
  const TAU = Math.PI * 2;
  let ex = null, dpr = 1, font = null, dir = null, mfont = null, raf = 0, timer = 0, timerAt = 0;
  let fileKind = 'Kubushka';

  // ---------------------------------------------------------------- memory

  const mem = () => new Uint8Array(ex.memory.buffer);
  const str = (p, n) => dec.decode(mem().subarray(p, p + n));
  // (the name of whoever writes, for a browser that keeps nothing)
  let meNow = '';
  // Copy a string into the program's memory. The program frees it.
  const put = (s) => {
    const b = enc.encode(s);
    if (!b.length) return [0, 0];
    const p = ex.alloc(b.length);
    mem().set(b, p);
    return [p, b.length];
  };
  const now = () => performance.now() + 1;
  // The hand that works this page: a finger on glass (a phone, a tablet) or a pointer with keys beside it.
  // (In the app for Android - it puts its door into the page - always a finger.)
  const fingers = !!(window.matchMedia && matchMedia('(pointer: coarse)').matches) || !!window.KubushkaBook;
  // On Android - in the app, or in a browser there - a tap writes only in a note that is chosen, a finger
  // held on free paper begins a note, and the note being written in is the device's own text field, laid
  // over the note (see `h_field`).
  const android = !!window.KubushkaBook || /\bAndroid\b/i.test(navigator.userAgent || '');
  // Whether the text field lies over the note being written in just now (see `h_field`), where the
  // program said it last, and what was measured of it last (see `reshape`).
  let fieldOn = false, fieldKey = '', shapeKey = '';
  // (a block as wide as the field, with the same words in the same type: where its lines break is where the field's do)
  const ruler = document.createElement('div');
  ruler.setAttribute('aria-hidden', 'true');
  ruler.style.cssText = 'position:fixed;left:0;top:0;visibility:hidden;pointer-events:none;z-index:-2;margin:0;padding:0;border:0;box-sizing:content-box;white-space:pre-wrap;overflow-wrap:break-word;word-break:normal;unicode-bidi:plaintext;text-align:start;tab-size:8;-webkit-text-size-adjust:none;text-size-adjust:none';
  // The field is measured where it lies: how high its writing is, where its caret is, and where its selection
  // begins and ends - in letters of the field. The program is told when that has changed: the note is as
  // high as the field's writing, the caret is kept in sight, and what goes beside it goes beside the field's.
  // (Its lines are all as high as each other: a line is found by where in it a mark lies.)
  function reshape() {
    if (!fieldOn || !ex) return;
    const v = quill.value, s = quill.selectionStart, e = quill.selectionEnd, back = quill.selectionDirection === 'backward', cs = quill.style;
    const key = [v, s, e, back, cs.width, cs.fontSize, cs.lineHeight, cs.fontFamily, cs.fontWeight, cs.fontStyle, cs.letterSpacing, quill.dir].join('\u0001');
    if (key === shapeKey) return;
    shapeKey = key;
    const r = ruler.style;
    if (!ruler.isConnected) document.body.append(ruler);
    for (const k of ['width', 'fontSize', 'lineHeight', 'fontFamily', 'fontWeight', 'fontStyle', 'letterSpacing']) r[k] = cs[k];
    ruler.dir = quill.dir;
    const a = document.createElement('span'), b = document.createElement('span');
    // (an empty line at the end is a line too, as it is in the field)
    ruler.replaceChildren(v.slice(0, s), a, v.slice(s, e), b, v.slice(e) + (v === '' || v.endsWith('\n') ? '​' : ''));
    const font = parseFloat(cs.fontSize) || 16, lh = parseFloat(cs.lineHeight) || font * 1.42;
    const high = Math.max(lh, ruler.offsetHeight);
    const line = (m) => Math.max(0, Math.floor((m.offsetTop + m.offsetHeight / 2) / lh)) * lh;
    const head = back ? a : b, ct = line(head), cx = head.offsetLeft, st = line(a), sb = line(b) + lh;
    ruler.replaceChildren();
    // (with a line to spare: the one Enter begins is there before the program has heard of it)
    cs.height = high + lh + 'px';
    quill.scrollTop = 0;
    ex.field_shape(high / font, cx / font, ct / font, (ct + lh) / font, st / font, sb / font, now());
  }
  function fieldOff() {
    fieldOn = false;
    fieldKey = shapeKey = '';
    quill.classList.remove('note');
    for (const k of ['left', 'top', 'width', 'height', 'fontSize', 'lineHeight', 'fontFamily', 'fontWeight', 'fontStyle', 'letterSpacing', 'color', 'caretColor', 'clipPath']) quill.style[k] = '';
    quill.dir = 'auto';
  }

  // ---------------------------------------------------------------- paint

  const colors = new Map();
  const col = (c) => {
    c >>>= 0;
    let s = colors.get(c);
    if (!s) colors.set(c, (s = '#' + c.toString(16).padStart(8, '0')));
    return s;
  };
  const SERIF = '"Iowan Old Style", "Palatino Linotype", Palatino, P052, "URW Palladio L", "Book Antiqua", C059, "Liberation Serif", Georgia, serif';
  const MONO = '"iA Writer Mono S", "JetBrains Mono", "JetBrainsMono Nerd Font", "DejaVu Sans Mono", "Liberation Mono", Menlo, Consolas, monospace';
  const fonts = new Map();
  // The type a style sheet gives a note (see `typeOf`): `curFace` is what tells how wide its
  // words are - family, weight, spacing and the like -, `curType` all of it, with what is only
  // painted (shadows, lines, an outline of the letters). Both are null for the notebook's own type.
  const faces = [null], faceIds = new Map();
  let curFace = null, curType = null, fontPx = 16, fontBits = 0;
  // The room a style sheet puts between words: so much for every blank in these words, set so large.
  const gaps = (s, bits, px) => {
    if (!curFace || !curFace.ws || bits & 4) return 0;
    let n = 0;
    for (let i = 0; i < s.length; i++) { const c = s.charCodeAt(i); if (c === 32 || c === 160) n++; }
    return n * curFace.ws * px / 16;
  };
  const fontOf = (bits, px) => {
    const F = curFace && !(bits & 4) ? curFace : null;
    const key = (F ? F.id * 1e7 : 0) + (bits & 7) * 100000 + px;
    let f = fonts.get(key);
    if (!f) {
      // (bold in a note that is bold already is bolder still)
      f = F ? (F.italic || bits & 2 ? 'italic ' : '') + (bits & 1 ? (F.weight >= 600 ? 900 : 700) : F.weight) + ' ' + (F.stretch ? F.stretch + ' ' : '') + px + 'px ' + F.family
        : (bits & 2 ? 'italic ' : '') + (bits & 1 ? '700 ' : '400 ') + px + 'px ' + (bits & 4 ? MONO : SERIF);
      if (fonts.size > 4000) fonts.clear();
      fonts.set(key, f);
    }
    return f;
  };
  // … set on a canvas, with what a font alone does not say. (`was`: what was set last, to set it only when it changes.)
  const setType = (c, bits, px, was) => {
    const key = (curFace ? curFace.id : 0) + '/' + bits + '/' + px;
    if (key === was) return key;
    c.font = fontOf(bits, px);
    if (faces.length > 1 && 'letterSpacing' in c) {
      const F = curFace && !(bits & 4) ? curFace : null, k = px / 16;
      // (the room between words is not left to the canvas, which is not to be relied on there: see `gaps`)
      c.letterSpacing = (F ? F.ls * k : 0) + 'px';
      c.fontKerning = F ? F.kerning : 'auto';
      c.fontVariantCaps = F ? F.caps : 'normal';
      c.textRendering = F ? F.rendering : 'auto';
    }
    return key;
  };
  // (capitals, small letters, or a capital at the head of every word)
  const cased = (s, how) => (how === 'uppercase' ? s.toUpperCase() : how === 'lowercase' ? s.toLowerCase()
    : how === 'capitalize' ? s.replace(/(^|[^\p{L}\p{N}\p{M}'’])(\p{L})/gu, (_, a, l) => a + l.toUpperCase()) : s);
  // Words painted in the type a style sheet gives: their shadows, the outline of their letters, and the lines under, over and through them.
  function typed(s, x, y, fill) {
    const T = curType;
    if (T.transform !== 'none') s = cased(s, T.transform);
    // word by word where there is room between words to add; `whole` is how wide it all is
    let parts = [[s, 0]], whole = 0;
    const extra = gaps(s, fontBits, fontPx);
    if (extra) {
      const each = extra / (s.split(/[ \u00a0]/).length - 1), wide = (t) => ctx.measureText(t).width + (t.split(/[ \u00a0]/).length - 1) * each;
      whole = wide(s);
      parts = [];
      for (const m of s.matchAll(/[^ \u00a0]+/g)) {
        const before = wide(s.slice(0, m.index));
        // (what reads from the right begins at the right)
        parts.push([m[0], dir === 'rtl' ? whole - before - ctx.measureText(m[0]).width : before]);
      }
    }
    const each = (put) => { for (const [t, dx] of parts) put(t, x + dx); };
    if (T.shadows.length) {
      const m = ctx.getTransform(), scale = Math.sqrt(Math.abs(m.a * m.d - m.b * m.c));
      for (let i = T.shadows.length - 1; i >= 0; i--) {
        const sh = T.shadows[i];
        ctx.save();
        ctx.shadowColor = sh.color;
        ctx.shadowBlur = sh.blur * scale;
        ctx.shadowOffsetX = sh.x * scale;
        ctx.shadowOffsetY = sh.y * scale;
        ctx.fillStyle = fill;
        each((t, at) => ctx.fillText(t, at, y));
        ctx.restore();
      }
    }
    if (T.stroke) {
      ctx.save();
      ctx.lineWidth = T.stroke.w * 2;
      ctx.lineJoin = 'round';
      ctx.strokeStyle = T.stroke.color;
      each((t, at) => ctx.strokeText(t, at, y));
      ctx.restore();
    }
    ctx.fillStyle = fill;
    each((t, at) => ctx.fillText(t, at, y));
    if (T.lines.length) {
      const w = whole || ctx.measureText(s).width, px = fontPx, thick = T.thick || Math.max(0.6, px / 15);
      ctx.save();
      ctx.strokeStyle = T.lineColor || fill;
      ctx.lineWidth = thick;
      if (T.lineStyle === 'dashed') ctx.setLineDash([thick * 3, thick * 2]); else if (T.lineStyle === 'dotted') ctx.setLineDash([thick, thick]); else ctx.setLineDash([]);
      const line = (at) => {
        ctx.beginPath();
        if (T.lineStyle === 'wavy') {
          const step = thick * 2.2;
          ctx.moveTo(x, at);
          for (let i = 0, cx = x; cx < x + w; i++, cx += step) ctx.quadraticCurveTo(cx + step / 2, at + (i % 2 ? step : -step) * 0.7, Math.min(x + w, cx + step), at);
        } else {
          ctx.moveTo(x, at); ctx.lineTo(x + w, at);
          if (T.lineStyle === 'double') { ctx.moveTo(x, at + thick * 2); ctx.lineTo(x + w, at + thick * 2); }
        }
        ctx.stroke();
      };
      for (const l of T.lines) line(l === 'underline' ? y + px * 0.13 : l === 'overline' ? y - px * 0.84 : y - px * 0.27);
      ctx.restore();
    }
  }

  const layers = new Map();
  const env = {
    c_clear(c) {
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.setLineDash([]);
      ctx.fillStyle = col(c);
      ctx.fillRect(0, 0, canvas.width, canvas.height);
    },
    // Sheets as pictures. A sheet is painted into a canvas of its own (which the
    // browser keeps on the graphics card), and that is laid onto the paper, turned
    // and scaled, for every frame in which the sheet has not changed.
    h_dpr() { return dpr; },
    h_layer_begin(id, w, h) {
      let l = layers.get(id);
      if (!l) {
        const cv = document.createElement('canvas');
        l = { cv, cx: cv.getContext('2d') };
        layers.set(id, l);
      }
      if (l.cv.width !== w || l.cv.height !== h) { l.cv.width = w; l.cv.height = h; }
      else if (l.cx.reset) l.cx.reset();
      else l.cv.width = w;
      ctx = l.cx;
      ctx.lineCap = 'round';
      ctx.lineJoin = 'round';
      ctx.textAlign = 'left';
      font = null;
      dir = null;
    },
    h_layer_end() { ctx = main; font = null; dir = null; },
    h_layer_draw(id, a, b, c, d, e, f) {
      const l = layers.get(id);
      if (!l || !l.cv.width) return;
      let x = e * dpr, y = f * dpr;
      // laid down as it is, it goes onto whole pixels: nothing is blurred
      if (Math.abs(a - 1) < 1e-9 && Math.abs(d - 1) < 1e-9 && Math.abs(b) < 1e-9 && Math.abs(c) < 1e-9) {
        if (Math.abs(x - Math.round(x)) < 1e-3) x = Math.round(x);
        if (Math.abs(y - Math.round(y)) < 1e-3) y = Math.round(y);
        ctx.setTransform(1, 0, 0, 1, x, y);
        ctx.drawImage(l.cv, 0, 0);
      } else {
        ctx.setTransform(a * dpr, b * dpr, c * dpr, d * dpr, x, y);
        ctx.drawImage(l.cv, 0, 0, l.cv.width / dpr, l.cv.height / dpr);
      }
    },
    h_layer_drop(id) {
      const l = layers.get(id);
      if (l) { l.cv.width = l.cv.height = 0; layers.delete(id); }
    },
    c_save() { ctx.save(); },
    c_restore() { ctx.restore(); font = null; dir = null; },
    c_xf(a, b, c, d, e, f) { ctx.setTransform(a * dpr, b * dpr, c * dpr, d * dpr, e * dpr, f * dpr); },
    c_begin() { ctx.beginPath(); },
    c_move(x, y) { ctx.moveTo(x, y); },
    c_line(x, y) { ctx.lineTo(x, y); },
    c_quad(cx, cy, x, y) { ctx.quadraticCurveTo(cx, cy, x, y); },
    c_cubic(ax, ay, bx, by, x, y) { ctx.bezierCurveTo(ax, ay, bx, by, x, y); },
    c_close() { ctx.closePath(); },
    c_circle(x, y, r) { ctx.moveTo(x + r, y); ctx.arc(x, y, r, 0, TAU); },
    c_rect(x, y, w, h) { ctx.rect(x, y, w, h); },
    c_fill(c) { ctx.fillStyle = col(c); ctx.fill(); },
    c_stroke(c, w) { ctx.strokeStyle = col(c); ctx.lineWidth = w; ctx.stroke(); },
    c_clip() { ctx.clip(); },
    c_alpha(a) { ctx.globalAlpha = a; },
    c_dash(a, b) { ctx.setLineDash(a > 0 ? [a, b] : []); },
    c_font(bits, px) {
      font = setType(ctx, bits, px, font);
      fontPx = px;
      fontBits = bits;
      // bit 8: the text reads from right to left. It is still placed by its left edge.
      const d = bits & 8 ? 'rtl' : 'ltr';
      if (d !== dir) ctx.direction = dir = d;
    },
    c_text(p, n, x, y, c) { if (curType) typed(str(p, n), x, y, col(c)); else { ctx.fillStyle = col(c); ctx.fillText(str(p, n), x, y); } },
    c_measure(bits, px, p, n) {
      mfont = setType(mctx, bits, px, mfont);
      let s = str(p, n);
      if (curFace && curFace.transform !== 'none') s = cased(s, curFace.transform);
      return mctx.measureText(s).width + gaps(s, bits, px);
    },

    h_log(p, n) { console.log(str(p, n)); },
    h_frame() { schedule(); },
    h_pending() {
      try { return navigator.scheduling && navigator.scheduling.isInputPending && navigator.scheduling.isInputPending({ includeContinuous: true }) ? 1 : 0; } catch (_) { return 0; }
    },
    h_wake(ms) {
      const at = performance.now() + ms;
      if (timer && timerAt <= at) return;
      clearTimeout(timer);
      timerAt = at;
      timer = setTimeout(() => { timer = 0; schedule(); }, ms);
    },
    h_edit(p, n, s, e) {
      const bytes = mem().slice(p, p + n);
      quill.value = dec.decode(bytes);
      quill.focus({ preventScroll: true });
      quill.setSelectionRange(dec.decode(bytes.subarray(0, s)).length, dec.decode(bytes.subarray(0, e)).length);
      if (fieldOn) Promise.resolve().then(reshape);
    },
    h_edit_sel(s, e, back) {
      const bytes = enc.encode(quill.value);
      quill.setSelectionRange(dec.decode(bytes.subarray(0, s)).length, dec.decode(bytes.subarray(0, e)).length, back ? 'backward' : 'forward');
    },
    h_edit_at(x, y) {
      // (the field follows the caret so that an input method opens beside it. Under a finger the
      // keyboard is on the screen, and a field low down would have the browser push the page up
      // to show it: there it stays in the upper part, and the program keeps the caret in sight -
      // unless it lies over the note itself, where the program has put it: see `h_field`)
      if (fieldOn) return;
      if (fingers) y = Math.min(y, window.innerHeight * 0.3);
      quill.style.transform = 'translate(' + Math.round(x) + 'px,' + Math.round(y - 20) + 'px)';
    },
    // Under fingers the text field is the note being written in: it lies over the note, as wide as it,
    // in letters as large and lines as far apart, in its ink and its type - and the device's own ways
    // with words work there: its handles, its magnifier, its menu with cut, copy and paste. The program
    // says where every frame (and paints the note's frame, not its words); off, the field is hidden again.
    // What lies over it of the program's own - buttons, the names offered for a link - is cut out of it
    // (`p`, `n`: "x,y,w,h;" for each), and so is what of a long note is wound out of sight.
    h_field(on, x, y, w, font, lh, ink, rtl, face, top, bot, p, n) {
      if (!on) { if (fieldOn) fieldOff(); return; }
      const cuts = n ? str(p, n) : '';
      const key = [x, y, w, font, lh, ink, rtl, face, top, bot, cuts].join('|');
      if (key === fieldKey) return;
      fieldKey = key;
      const s = quill.style, F = face ? faces[face] : null;
      if (!fieldOn) { fieldOn = true; quill.classList.add('note'); s.transform = 'none'; }
      s.left = x + 'px';
      s.top = y + 'px';
      s.width = w + 'px';
      s.fontSize = font + 'px';
      s.lineHeight = lh + 'px';
      s.fontFamily = F ? F.family : SERIF;
      s.fontWeight = F ? String(F.weight) : '400';
      s.fontStyle = F && F.italic ? 'italic' : 'normal';
      s.letterSpacing = F && F.ls ? F.ls * font / 16 + 'px' : 'normal';
      s.color = s.caretColor = col(ink);
      quill.dir = rtl ? 'rtl' : 'ltr';
      // (what shows: the band of it the program says, a hair wider than the writing for a caret at its edge - and no button of the program's)
      let path = 'M-3 ' + top + 'H' + (w + 3) + 'V' + bot + 'H-3Z';
      for (const c of cuts.split(';')) {
        const [cx, cy, cw, ch] = c.split(',').map(Number);
        if (cw > 0 && ch > 0) path += 'M' + (cx - x) + ' ' + (cy - y) + 'h' + cw + 'v' + ch + 'h' + -cw + 'Z';
      }
      s.clipPath = 'path(evenodd, "' + path + '")';
      Promise.resolve().then(reshape);
    },
    h_blur() { quill.blur(); },
    h_open(p, n) {
      // (a file the notebook carries is opened from where it is kept)
      const to = str(p, n);
      let plain = to;
      try { plain = decodeURIComponent(to); } catch (_) { /* not an encoded address */ }
      const own = attachments.get(plain) || attachments.get(to);
      window.open(own ? own.url() : to, '_blank', 'noopener');
    },
    // (the other notebooks of the folder: see `library`)
    // (a file opened beside this one is opened at once: a browser lets a page open a tab while a hand is still on it)
    h_library(kind, p, n) { const what = str(p, n); if (kind === 4) library.ask(kind, what); else Promise.resolve().then(() => library.ask(kind, what)); },
    // (not from inside the program: saving asks it what there is to save, and it
    // answers nothing while it is still busy with the key that asked for this)
    h_save() { Promise.resolve().then(save); },
    h_copy(p, n) {
      const s = str(p, n);
      if (navigator.clipboard) navigator.clipboard.writeText(s).catch(() => {});
    },
    h_cursor(i) { canvas.style.cursor = ['default', 'text', 'crosshair', 'pointer', 'grab', 'move', 'ew-resize'][i] || 'default'; },
    h_rand() { return Math.random(); },
    // What language to speak: a wish in the address (kubushka.html?lang=ar) on the first
    // line, the browser's own preferences on the second.
    h_lang(out, cap) {
      const wish = new URLSearchParams(location.search).get('lang') || '';
      const b = enc.encode(wish + '\n' + (navigator.languages || [navigator.language || '']).join(',')).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    h_locale(p, n, rtl, ap, an, kp, kn) {
      document.documentElement.lang = str(p, n);
      document.documentElement.dir = rtl ? 'rtl' : 'ltr';
      canvas.setAttribute('aria-label', str(ap, an));
      fileKind = str(kp, kn);
    },
    h_attach() { chooser.click(); },
    h_record(on) { record(on); },
    // The earlier versions the page carries, the latest first: what each is called, and when it was saved.
    h_versions() {
      const lang = speech();
      const lines = versions().reverse().map((el) => {
        const t = whenOf(el.dataset.version);
        let label = '';
        try { if (t) label = new Date(t).toLocaleString(lang, { dateStyle: 'medium', timeStyle: 'short', calendar: 'gregory', numberingSystem: 'latn' }); } catch (_) { label = new Date(t).toISOString().slice(0, 16).replace('T', ' '); }
        return el.dataset.version + '\t' + label;
      });
      Promise.resolve().then(() => ex.versions(...put(lines.join('\n')), now()));
    },
    h_version(p, n) {
      const id = str(p, n), el = versions().find((e) => e.dataset.version === id);
      if (el) versionText(el).then((text) => ex.look_back(...put(text), now())).catch(() => {});
    },
    h_merge() { merger.click(); },
    h_lock() { Promise.resolve().then(setLock); },
    h_paper() { Promise.resolve().then(() => choosePaper(!night)); },
    h_share() { Promise.resolve().then(handOver); },
    // (the pieces of program a notebook carries: see `rooms`)
    h_code(p, n) { rooms.code(str(p, n)); },
    h_module(np, nn, ap, an, block, at, epoch, out, cap) { return rooms.module(str(np, nn), str(ap, an), block >>> 0, at >>> 0, epoch >>> 0, out, cap); },
    h_module_test(np, nn, ap, an, kind, due, tp, tn, lp, ln) { return rooms.test(str(np, nn), str(ap, an), kind, due, str(tp, tn), str(lp, ln)); },
    h_module_key(np, nn, kind, due, tp, tn, lp, ln, out, cap) {
      const b = enc.encode(rooms.key(str(np, nn), kind, due, str(tp, tn), str(lp, ln))).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    h_module_command(i) { rooms.command(i >>> 0); },
    h_module_event(kind, id) { if (kind === 1) rooms.event('leave', id >>> 0); },
    h_widget_draw(id, x, y, w, h, c) { const m = media[id]; if (m && m.what === 5) rooms.draw(m, x, y, w, h, c); },
    h_import() { importer.click(); },
    // Notes as files of Markdown, packed into one: a name for the pack on the first
    // line, then of each note its name and its text. The files the notes show go along.
    h_export_md(p, n) {
      const text = str(p, n), cut = text.indexOf('\n');
      const title = text.slice(0, cut).replace(/[\u0000-\u001f"<>&()\[\]|#^\\/:*?]+/g, ' ').trim() || 'notes';
      const notes = text.slice(cut + 1).split('\u001e').filter((r) => r.includes('\u001f')).map((r) => r.split('\u001f'));
      const all = notes.map((r) => r[1]).join('\n');
      const files = notes.map((r) => ({ name: r[0] + '.md', bytes: enc.encode(r[1] + '\n') }));
      for (const [name, a] of attachments) {
        if (all.includes('](' + name.replace(/ /g, '%20') + ')') || all.includes('](' + name + ')') || all.includes('](' + encodeURI(name) + ')')) files.push({ name, bytes: unbase64(a.el.textContent) });
      }
      // (one note and nothing with it: the file it is, not a pack of one)
      Promise.resolve().then(() => (files.length === 1 ? download(new Blob([files[0].bytes], { type: 'text/markdown' }), files[0].name) : download(zip(files), title + '.zip')));
    },
    // A part of the notebook as a notebook of its own: a name, and under it the notes.
    h_export(p, n) {
      const text = str(p, n), cut = text.indexOf('\n');
      const name = (text.slice(0, cut).replace(/[\u0000-\u001f"<>&()\[\]|#^\\/:*?]+/g, ' ').trim() || 'die') + '.html';
      Promise.resolve().then(async () => download(lock ? await lockedPage(text.slice(cut + 1), false) : page(text.slice(cut + 1), false), name));
    },
    h_print(n) { Promise.resolve().then(() => printTalk(n)); },
    // A talk takes the whole screen, where the browser lets it.
    h_fullscreen(on) {
      const d = document, el = d.documentElement;
      try {
        if (on) { if (!d.fullscreenElement && el.requestFullscreen) { const p = el.requestFullscreen(); if (p && p.catch) p.catch(() => {}); } }
        else if (d.fullscreenElement && d.exitFullscreen) { const p = d.exitFullscreen(); if (p && p.catch) p.catch(() => {}); }
      } catch (_) { /* then it stays in its window */ }
    },

    // Things that are not ink: pictures, films, sounds, pages.
    h_media(p, n, what) { return mediaFor(str(p, n), what); },
    h_media_info(id, out) {
      const m = media[id], v = new Float64Array(ex.memory.buffer, out, 8);
      v.fill(0);
      if (!m) { v[0] = 2; return; }
      v[0] = m.state; v[1] = m.w; v[2] = m.h;
      if (m.what === 5) { v[4] = m.version; return; }
      const el = m.el;
      if (el && m.what !== 1) {
        v[3] = isFinite(el.duration) ? el.duration : 0;
        v[4] = el.currentTime || 0;
        v[5] = !el.paused && !el.ended ? 1 : 0;
      }
      v[6] = m.open ? 1 : outside(m) ? 2 : 0;
      v[7] = m.to && m.to.html !== undefined && scripted(m.to.html) ? (m.scripts ? 2 : 1) : 0;
    },
    h_media_draw(id, x, y, w, h) {
      const m = media[id];
      if (!m || !m.el || (m.what === 2 && m.el.readyState < 2)) return;
      try { ctx.drawImage(m.el, x, y, w, h); } catch (_) { /* a picture that broke after all */ }
    },
    h_media_cmd(id, cmd, v) {
      // (what a note itself says in HTML is part of the note: it is not put away)
      if (cmd === 4) { for (const m of media) if (m && m.open && m.to && m.to.html === undefined) shut(m); return; }
      const m = media[id];
      if (!m) return;
      if (cmd === 5) { if (m.what === 5) rooms.click(m, v); return; }
      if (cmd === 3) {
        const tab = outside(m);
        if (m.to && m.to.html !== undefined) {
          // an HTML note stays open; a click on its head turns its scripts on, or off again
          if (scripted(m.to.html)) { m.scripts = !m.scripts; if (m.frame) m.frame.remove(); m.frame = null; schedule(); }
        } else if (tab) window.open(tab, '_blank', 'noopener');
        else if (m.open) shut(m);
        else m.open = true;
        return;
      }
      const el = m.el;
      if (!el || m.what === 1) return;
      if (cmd === 1) { if (el.paused || el.ended) el.play().catch(() => {}); else el.pause(); }
      if (cmd === 2 && isFinite(el.duration)) el.currentTime = v * el.duration;
    },
    h_frame_place(id, a, b, c, d, e, f, w, h, top, bottom) {
      const m = media[id];
      if (!m || !m.open) return;
      if (!m.frame) m.frame = makeFrame(m);
      const st = m.frame.style;
      st.width = Math.round(w) + 'px';
      st.height = Math.round(h) + 'px';
      st.transform = 'matrix(' + [a, b, c, d, e, f].map((n) => +n.toFixed(5)).join(',') + ')';
      // (in a long note that is wound on, part of the page is out of sight)
      st.clipPath = top > 0 || bottom > 0 ? 'inset(' + top.toFixed(1) + 'px 0 ' + bottom.toFixed(1) + 'px 0)' : '';
      st.visibility = 'visible';
      m.placed = true;
    },
    h_css(p, n) { setCss(str(p, n)); },
    h_style(p, n) { return styleFor(str(p, n)); },
    // The type of a styled note is in force from here on, for measuring and for painting, until this is
    // called with 0. Returns the number of its face: what is laid out in one face fits no other.
    h_face(h) {
      const st = styleList[h];
      curType = st && st.type ? st.type : null;
      curFace = curType && curType.id ? faces[curType.id] : null;
      return curFace ? curFace.id : 0;
    },
    // (of the type in force: how many times larger its writing is, how far apart its lines, and whether there is anything to it at all)
    h_face_num(which) { return !curType ? 0 : which === 0 ? curType.k : which === 1 ? curType.leading : which === 3 ? curType.align : 1; },
    h_style_color(h) { const st = styleList[h]; used(h); return st ? st.color : ink(); },
    // (of the style of a tag: how it is written - see `tagMade`)
    h_style_tag(h) { const st = styleList[h]; return st && st.tag ? st.tag : 0; },
    // What the style sheet makes of the pieces of a note (see `noteDom`): four numbers for each, as
    // many as there is room for. Returns how many numbers there are: with too little room it is asked again.
    h_note_dom(kp, kn, hp, hn, out, cap) {
      if (!styleRoot) return 0;
      let list = [];
      try { list = noteDom(str(kp, kn), str(hp, hn)); } catch (e) { console.error(e); }
      const n = Math.min(list.length, cap - cap % 4);
      new Uint32Array(ex.memory.buffer, out, n).set(list.slice(0, n));
      return list.length;
    },
    // ... and of the room and the sizes it gives them (see `noteRooms`): thirteen numbers for each.
    h_note_rooms(kp, kn, hp, hn, out, cap) {
      if (!styleRoot) return 0;
      let list = [];
      try { list = noteRooms(str(kp, kn), str(hp, hn)); } catch (e) { console.error(e); }
      const n = Math.min(list.length, cap - cap % 13);
      new Float64Array(ex.memory.buffer, out, n).set(list.slice(0, n));
      return list.length;
    },
    // (of the style of what lies in a note: 0 to 3 the room its box takes at the top, right, bottom and left, 4 how round its corners are)
    h_style_num(h, which) { const st = styleList[h]; return !st ? 0 : which < 4 ? (st.room ? st.room[which] : 0) : st.radius || 0; },
    h_style_box(h, x, y, w, hh) { const st = styleList[h]; used(h); if (st) styleBox(st, x, y, w, hh); },
    h_style_sheet(h, x, y, w, hh) {
      // (the box of a sheet is the sheet: its border and padding lie inside)
      const st = styleList[h];
      used(h);
      if (!st) return;
      const l = st.pad[3] + st.border[3].w, t = st.pad[0] + st.border[0].w, r = st.pad[1] + st.border[1].w, b = st.pad[2] + st.border[2].w;
      styleBox(st, x + l, y + t, w - l - r, hh - t - b);
    },
    h_style_on(h) {
      const st = styleList[h];
      used(h);
      ctx.save();
      if (!st) return;
      ctx.globalAlpha *= st.opacity;
      if (st.filter) ctx.filter = st.filter;
      if (st.blend) ctx.globalCompositeOperation = st.blend;
    },
    // (what is restored is also the font that was set before: it has to be set anew)
    h_style_off() { ctx.restore(); font = null; dir = null; },
    h_frames_sweep() {
      for (const m of media) {
        if (!m || !m.frame) continue;
        if (!m.placed) m.frame.style.visibility = 'hidden';
        m.placed = false;
      }
    },
    // The days of the week as the language spoken names them - Monday's first, after
    // the day a week begins with there - and a month with its year. (Counted the way
    // the dates of the notebook are written: no other calendar, no other figures.)
    // A day the way the language spoken writes it: 07.12.2026, 12/07/2026, 2026/12/07.
    // (The days of a notebook are those of one calendar, in the digits its dates are written in.)
    h_date(y, m, d, out, cap) {
      const lang = speech(), key = lang + ' ' + y + '-' + m + '-' + d;
      let s = dates.get(key);
      if (s === undefined) {
        try {
          s = new Intl.DateTimeFormat(lang, { year: 'numeric', month: '2-digit', day: '2-digit', calendar: 'gregory', numberingSystem: 'latn', timeZone: 'UTC' })
            .format(new Date(Date.UTC(y, m - 1, d))).replace(/[\u200e\u200f\u061c]/g, '');
        } catch (e) { s = ''; }
        if (dates.size > 4000) dates.clear();
        dates.set(key, s);
      }
      const b = enc.encode(s).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    // Two numbers as the language spoken writes them: where the decimals begin, what
    // sets the thousands apart, and from how many digits on.
    h_numbers(out, cap) {
      let s = '';
      try {
        const f = new Intl.NumberFormat(speech(), { numberingSystem: 'latn', maximumFractionDigits: 2 });
        s = (f.format(1234567.5) + '\n' + f.format(1234)).replace(/[\u200e\u200f\u061c]/g, '');
      } catch (e) {}
      const b = enc.encode(s).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    h_weekdays(out, cap) {
      const lang = speech();
      let first = 0, names = [];
      try {
        const loc = new Intl.Locale(lang);
        const info = loc.getWeekInfo ? loc.getWeekInfo() : loc.weekInfo;
        if (info && info.firstDay) first = (info.firstDay + 6) % 7;
        const f = new Intl.DateTimeFormat(lang, { weekday: 'short', calendar: 'gregory', timeZone: 'UTC' });
        for (let i = 0; i < 7; i++) names.push(f.format(new Date(Date.UTC(1970, 0, 5 + i))));
      } catch (e) { names = []; }
      const b = enc.encode(first + '\n' + names.join('\n')).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    h_month(y, m, out, cap) {
      let s = '';
      try {
        s = new Intl.DateTimeFormat(speech(), { month: 'long', year: 'numeric', calendar: 'gregory', numberingSystem: 'latn', timeZone: 'UTC' }).format(new Date(Date.UTC(y, m - 1, 15)));
      } catch (e) {}
      const b = enc.encode(s).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    h_now: () => Date.now() / 1000,
    // (the day it was then, here: by the clock on the wall, not by Greenwich)
    h_local_day(secs) {
      const d = new Date(secs * 1000);
      return Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86400000);
    },
    h_when(secs, out, cap) {
      let s = '';
      try {
        s = new Date(secs * 1000).toLocaleString(speech(), { dateStyle: 'medium', timeStyle: 'short', calendar: 'gregory', numberingSystem: 'latn' }).replace(/[\u200e\u200f\u061c]/g, '');
      } catch (e) { try { s = new Date(secs * 1000).toISOString().slice(0, 16).replace('T', ' '); } catch (_) { /* no such moment */ } }
      const b = enc.encode(s).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    // whoever writes here: a name this browser keeps, and gives to no one but the sheets written on
    h_me(out, cap) {
      let s = '';
      try { s = localStorage.getItem('kubushka.me') || ''; } catch (_) { s = meNow; }
      const b = enc.encode(s || meNow).subarray(0, cap);
      mem().set(b, out);
      return b.length;
    },
    h_set_me(p, n) {
      meNow = str(p, n);
      try { if (meNow) localStorage.setItem('kubushka.me', meNow); else localStorage.removeItem('kubushka.me'); } catch (_) { /* then for this sitting */ }
    },
    h_today(out) {
      const d = new Date(), two = (v) => String(v).padStart(2, '0');
      const b = enc.encode(d.getFullYear() + '-' + two(d.getMonth() + 1) + '-' + two(d.getDate()));
      mem().set(b, out);
      return b.length;
    },
  };

  // ---------------------------------------------------------------- pictures, films, sounds, pages

  // Files kept inside the notebook: script elements like the others, in base64.
  const attachments = new Map();
  let loose = false;   // files that have been put in but are not saved yet
  // (large files: the browser's own decoder where there is one, and no call for every byte)
  function unbase64(text) {
    if (Uint8Array.fromBase64) { try { return Uint8Array.fromBase64(text); } catch (_) { /* the long way, then */ } }
    const s = atob(text), out = new Uint8Array(s.length);
    for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i);
    return out;
  }

  function keep(el) {
    attachments.set(el.dataset.file, {
      el, mime: el.dataset.mime || '', link: '',
      url() {
        if (!this.link) this.link = URL.createObjectURL(new Blob([unbase64(el.textContent)], { type: this.mime }));
        return this.link;
      },
    });
  }

  // Where an address leads: a file kept in the notebook, somewhere on the web,
  // or a file next to the notebook.
  function resolve(src) {
    // (asked for by what a module has said: only what the notebook itself keeps is shown)
    if (src.startsWith('kept:')) {
      const name = src.slice(5);
      let plain = name;
      try { plain = decodeURIComponent(name); } catch (_) { /* not an encoded name */ }
      const kept = attachments.get(plain) || attachments.get(name);
      return kept ? { url: kept.url(), mime: kept.mime, kept: true, web: false } : null;
    }
    // a piece of HTML written into a note
    if (src.startsWith('html:')) return { url: '', html: src.slice(5), mime: 'text/html', kept: false, web: false };
    let plain = src;
    try { plain = decodeURIComponent(src); } catch (_) { /* not an encoded address */ }
    const kept = attachments.get(plain) || attachments.get(src);
    if (kept) return { url: kept.url(), mime: kept.mime, kept: true, web: false };
    if (/^[a-z][a-z0-9+.-]*:/i.test(src)) {
      if (!/^(https?|data|blob|file):/i.test(src)) return null;
      return { url: src, mime: '', kept: false, web: /^https?:/i.test(src) };
    }
    try { return { url: new URL(src, location.href).href, mime: '', kept: false, web: false }; } catch (_) { return null; }
  }

  const media = [null], mediaIds = new Map();
  const changed = (relayout) => { if (ex) ex.media_changed(relayout ? 1 : 0); };
  function mediaFor(src, what) {
    const key = what + ' ' + src;
    let id = mediaIds.get(key);
    if (id) return id;
    if (what === 5) {
      // what a module of the notebook draws: it is the module's to say what is there
      id = media.push(rooms.media(src)) - 1;
      mediaIds.set(key, id);
      return id;
    }
    const to = resolve(src);
    const m = { what, src, to, state: 0, w: 0, h: 0, el: null, frame: null, open: false, placed: false };
    id = media.push(m) - 1;
    mediaIds.set(key, id);
    if (!to) { m.state = 2; return id; }
    const fail = () => { m.state = 2; changed(true); };
    if (what === 1) {
      const el = m.el = new Image();
      el.referrerPolicy = 'no-referrer';
      el.decoding = 'async';
      el.onload = () => { m.state = 1; m.w = el.naturalWidth || 300; m.h = el.naturalHeight || 200; changed(true); };
      el.onerror = fail;
      el.src = to.url;
    } else if (what === 2 || what === 3) {
      const el = m.el = document.createElement(what === 2 ? 'video' : 'audio');
      el.preload = 'metadata';
      el.playsInline = true;
      el.addEventListener('loadedmetadata', () => { m.state = 1; m.w = el.videoWidth || 0; m.h = el.videoHeight || 0; changed(true); });
      el.addEventListener('error', fail);
      for (const ev of ['loadeddata', 'play', 'pause', 'seeked', 'ended', 'timeupdate']) el.addEventListener(ev, () => changed(false));
      el.src = to.url;
    } else {
      m.state = 1;
      // what the note itself says in HTML is shown at once; the web waits to be asked
      if (to.html !== undefined) m.open = true;
    }
    return id;
  }

  // The well-known film sites have addresses made for being shown inside a page.
  function youtubeId(url) {
    const m = /^https?:\/\/(?:www\.|m\.)?youtube\.com\/watch\?(?:.*&)?v=([\w-]{6,})/.exec(url) || /^https?:\/\/youtu\.be\/([\w-]{6,})/.exec(url) ||
      /^https?:\/\/(?:www\.|m\.)?youtube(?:-nocookie)?\.com\/(?:shorts|live|embed|v)\/([\w-]{6,})/.exec(url);
    return m ? m[1] : null;
  }
  function embeddable(url) {
    const y = youtubeId(url);
    if (y) return 'https://www.youtube-nocookie.com/embed/' + y;
    const m = /^https?:\/\/(?:www\.)?vimeo\.com\/(\d+)/.exec(url);
    if (m) return 'https://player.vimeo.com/video/' + m[1];
    return url;
  }
  // Does a piece of HTML want to run something?
  const scripted = (html) => /<script[\s>\/]|\son[a-z]+\s*=|javascript:/i.test(html);
  // YouTube plays in a frame only for a page that says where it comes from (it
  // answers "error 153" otherwise), and a notebook opened straight from a disk
  // comes from nowhere: there its films open in a tab of their own.
  const nowhere = location.protocol === 'file:' || location.origin === 'null';
  function outside(m) {
    if (!nowhere || !m.to || !m.to.web) return null;
    const y = youtubeId(m.to.url);
    return y ? 'https://www.youtube.com/watch?v=' + y : null;
  }

  // A page gets a frame of its own, with no more rights than it needs: pages from
  // the web keep their own origin, files from the notebook or from next to it get
  // none at all. Only PDFs go without a sandbox - the browser's reader needs that.
  function makeFrame(m) {
    const f = document.createElement('iframe');
    if (m.to.html !== undefined) {
      // What a note says in HTML is shown, not run: its scripts stay off until the
      // reader asks for them (a click on the head of the frame), and that is not
      // remembered - a notebook may come from somebody else. Even then the frame
      // has no origin: it cannot reach the notebook, its notes or its files.
      f.setAttribute('sandbox', (m.scripts ? 'allow-scripts allow-forms allow-presentation ' : '') + 'allow-popups allow-popups-to-escape-sandbox');
      f.setAttribute('allow', 'fullscreen; picture-in-picture');
      f.srcdoc = '<!doctype html><meta charset="utf-8"><base target="_blank"><style>body{margin:12px;font:16px/1.5 Georgia,serif;color:#1d2545;background:#f1e9d6}</style>' + m.to.html;
      framesEl.appendChild(f);
      return f;
    }
    const url = embeddable(m.to.url);
    const pdf = m.to.mime === 'application/pdf' || /\.pdf([?#]|$)/i.test(m.src);
    if (!pdf) {
      let same = false;
      try { same = new URL(url).origin === location.origin && location.origin !== 'null'; } catch (_) { /* opaque */ }
      f.setAttribute('sandbox', m.to.web && !same ? 'allow-scripts allow-same-origin allow-popups allow-forms allow-presentation' : m.to.web ? 'allow-scripts allow-popups allow-forms' : 'allow-scripts');
    }
    f.setAttribute('allow', 'fullscreen; picture-in-picture; encrypted-media; autoplay; clipboard-write; web-share');
    f.referrerPolicy = 'strict-origin-when-cross-origin';
    f.loading = 'eager';
    f.src = url;
    framesEl.appendChild(f);
    return f;
  }
  function shut(m) {
    m.open = false;
    if (m.frame) m.frame.remove();
    m.frame = null;
    schedule();
  }

  // ---------------------------------------------------------------- styles
  //
  // A note may hold a fenced block of CSS, and that CSS styles the notebook's
  // notes. The notebook is painted on a canvas, so there is nothing for a style
  // sheet to take hold of - except here: for every note an element nobody sees,
  //
  //   <div class="note" data-tag="one-of-its-tags" data-tags="all of them"
  //        data-title="its heading" data-die="3" data-face="1" id="n1f">
  //
  // inside a shadow root that holds the notebook's style sheet and nothing
  // else. The browser works out selectors, cascade, variables and the rest; the
  // program asks what came of it and paints accordingly. A note with several
  // tags is asked about once for each, so that [data-tag="a"] matches whichever
  // of its tags is a. What can be painted: color, background (a colour, and
  // over it gradients of every kind in layers - with their size, position,
  // repeat and blend mode), border, border-image, border-radius, padding, box-shadow,
  // opacity, filter, mix-blend-mode - and all of it as an animation makes it at the
  // moment. What else CSS says about a box, the browser paints itself (see `pictured`).
  // And the writing takes its type from the style: font, size, spacing, capitals,
  // shadows, lines, where its lines stand (see `typeOf`). Lengths are in the note's own measure: 16px is the
  // height of its writing.
  // The ink where no style names one: dark on light paper, light on dark.
  const DAY_INK = 0x18203eff, NIGHT_INK = 0xf1e6cdff;
  let night = false;
  const ink = () => (night ? NIGHT_INK : DAY_INK);
  const bases = [];
  const baseCss = () => ':host{all:initial}:where(.sheet){all:initial;display:block;box-sizing:border-box;color:' + (night ? 'rgb(241,230,205)' : 'rgb(24,32,62)') + ';font:16px Georgia,serif}'
    + ':where(.note){all:initial;display:block;box-sizing:border-box;color:inherit;font:inherit}'
    // (the pieces of a note as the notebook itself paints them: a link and a marked word in the ink
    // of the note, a quote and a caption slanted, a ruled line a line and no box - said here so that the
    // notebook's style sheet can say otherwise)
    + ':where(.note a,.note mark,.note hr){color:inherit}:where(.note mark){background:none}:where(.note hr){border:none}:where(.note blockquote,.note figcaption){font-style:italic}'
    // (... and with the room the notebook gives them by itself, which is none that a style sheet would
    // know of, and the sizes it writes them in: what a style sheet says of room is room added, and a
    // size it says is the size - see `noteRooms`)
    + ':where(.note *){margin:0;padding:0}:where(.note h1){font-size:1.75em}:where(.note h2){font-size:1.4375em}:where(.note h3){font-size:1.21875em}:where(.note h4){font-size:1.0625em}'
    + ':where(.note h5,.note h6){font-size:1em}:where(.note code,.note pre){font-size:.88em}:where(.note pre code){font-size:1em}:where(.note figcaption){font-size:.8em}';
  let styleRoot = null, plainRoot = null, userStyle = null, plainStyle, plainSheet = null;
  const styleIds = new Map(), styleList = [null];
  const WATCH = ['color', 'backgroundColor', 'backgroundImage', 'backgroundSize', 'backgroundPosition', 'backgroundRepeat', 'backgroundBlendMode',
    'borderImageSource', 'borderImageSlice', 'borderImageWidth', 'borderImageOutset', 'borderImageRepeat', 'opacity', 'boxShadow', 'filter', 'mixBlendMode', 'borderTopLeftRadius',
    'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft',
    'borderTopWidth', 'borderRightWidth', 'borderBottomWidth', 'borderLeftWidth',
    'borderTopStyle', 'borderRightStyle', 'borderBottomStyle', 'borderLeftStyle',
    'borderTopColor', 'borderRightColor', 'borderBottomColor', 'borderLeftColor',
    // (what only the browser itself can paint: see `beyond`)
    'borderTopRightRadius', 'borderBottomRightRadius', 'borderBottomLeftRadius', 'outlineStyle', 'outlineWidth', 'outlineColor', 'outlineOffset',
    'clipPath', 'maskImage', 'webkitMaskImage', 'backgroundClip', 'backgroundOrigin', 'backgroundAttachment', 'backdropFilter', 'webkitBackdropFilter', 'pseudoBefore', 'pseudoAfter',
    // (the writing: see `typeOf`)
    'fontFamily', 'fontStyle', 'fontWeight', 'fontStretch', 'fontVariantCaps', 'fontKerning', 'fontSize', 'lineHeight', 'letterSpacing', 'wordSpacing', 'textTransform', 'textRendering', 'textAlign',
    'textShadow', 'textDecorationLine', 'textDecorationColor', 'textDecorationStyle', 'textDecorationThickness', 'webkitTextStrokeWidth', 'webkitTextStrokeColor'];
  const TYPE = WATCH.slice(WATCH.indexOf('fontFamily'));
  // The type a style sheet gives a note's writing, or null if it leaves it as it is: family,
  // slant, weight, width, small capitals, size, the room between letters, words and lines,
  // capitals - which decide how the note is laid out -, and shadows, lines and outlines.
  function typeOf(cs, plain) {
    // (the colour of a line is the colour of the writing unless it is said: so it does not count by itself)
    if (!TYPE.some((k) => k !== 'textDecorationColor' && k !== 'webkitTextStrokeColor' && cs[k] !== plain[k])) return null;
    const px = (v) => parseFloat(v) || 0, size = px(cs.fontSize) || 16;
    const wide = { 50: 'ultra-condensed', 62.5: 'extra-condensed', 75: 'condensed', 87.5: 'semi-condensed', 112.5: 'semi-expanded', 125: 'expanded', 150: 'extra-expanded', 200: 'ultra-expanded' };
    const F = {
      family: cs.fontFamily === plain.fontFamily ? SERIF : cs.fontFamily + ', ' + SERIF,
      italic: !!cs.fontStyle && cs.fontStyle !== 'normal',
      weight: Math.max(1, Math.min(1000, Math.round(parseFloat(cs.fontWeight)) || 400)),
      stretch: wide[parseFloat(cs.fontStretch)] || (/^[a-z-]+$/.test(cs.fontStretch || '') && cs.fontStretch !== 'normal' ? cs.fontStretch : ''),
      caps: cs.fontVariantCaps || 'normal',
      kerning: cs.fontKerning || 'auto',
      rendering: cs.textRendering || 'auto',
      k: Math.max(0.05, Math.min(40, size / 16)),
      leading: cs.lineHeight && cs.lineHeight !== 'normal' ? Math.max(0.3, Math.min(10, px(cs.lineHeight) / size)) : 0,
      ls: px(cs.letterSpacing) / size * 16,
      ws: px(cs.wordSpacing) / size * 16,
      transform: /^(uppercase|lowercase|capitalize)$/.test(cs.textTransform) ? cs.textTransform : 'none',
      // (1 to the left, 2 in the middle, 3 to the right; 0: where the writing begins)
      align: /center/.test(cs.textAlign) ? 2 : /^(right|end|-webkit-right)$/.test(cs.textAlign) ? 3 : /^(left|-webkit-left)$/.test(cs.textAlign) ? 1 : 0,
    };
    const same = F.family === SERIF && !F.italic && F.weight === 400 && !F.stretch && F.caps === 'normal' && F.kerning === 'auto' && F.rendering === 'auto' && F.k === 1 && !F.leading && !F.ls && !F.ws && F.transform === 'none' && !F.align;
    let id = 0;
    if (!same) {
      // (a face keeps its number for as long as the page is open: what was laid out in it stays right)
      const key = JSON.stringify(F);
      id = faceIds.get(key);
      if (!id) { id = faces.length; faceIds.set(key, id); faces.push({ ...F, id }); }
    }
    const lines = words(cs.textDecorationLine || 'none').filter((l) => l === 'underline' || l === 'overline' || l === 'line-through');
    const strokeW = px(cs.webkitTextStrokeWidth);
    const T = {
      ...F,
      id,
      shadows: shadows(cs.textShadow),
      lines,
      lineColor: cs.textDecorationColor && cs.textDecorationColor !== cs.color ? cs.textDecorationColor : null,
      lineStyle: cs.textDecorationStyle || 'solid',
      thick: px(cs.textDecorationThickness),
      stroke: strokeW > 0 ? { w: strokeW, color: cs.webkitTextStrokeColor || cs.color } : null,
    };
    return id || T.shadows.length || T.lines.length || T.stroke ? T : null;
  }
  function shadow() {
    const el = document.createElement('div');
    el.setAttribute('aria-hidden', 'true');
    el.style.cssText = 'position:fixed;left:-99999px;top:0;width:400px;height:0;overflow:hidden;visibility:hidden;pointer-events:none';
    document.body.appendChild(el);
    const root = el.attachShadow({ mode: 'closed' });
    const base = document.createElement('style');
    // (:where weighs nothing: whatever the notebook's own sheet says wins)
    base.textContent = baseCss();
    bases.push(base);
    root.appendChild(base);
    return root;
  }
  // A note lies on a sheet: `.sheet[data-tag="x"] .note` is a note on a sheet tagged x,
  // and what a sheet says about colour and type, its notes inherit.
  function read(root, sheetAttrs, noteAttrs, keep) {
    const sheet = document.createElement('div');
    sheet.className = 'sheet';
    for (const k in sheetAttrs) if (sheetAttrs[k] !== '') sheet.setAttribute(k, sheetAttrs[k]);
    let el = sheet;
    if (noteAttrs) {
      el = document.createElement('div');
      el.className = 'note';
      for (const k in noteAttrs) if (noteAttrs[k] !== '') el.setAttribute(k, noteAttrs[k]);
      sheet.appendChild(el);
    }
    root.appendChild(sheet);
    const out = look(el, sheet);
    // (what moves is asked again as time goes by: its elements stay where they are)
    if (keep) keep.push({ sheet, el }); else sheet.remove();
    return out;
  }
  function look(el, sheet) {
    const cs = getComputedStyle(el), out = {};
    for (const k of WATCH) out[k] = cs[k];
    // (what it says before and after itself: ::before and ::after)
    const said = (c) => !!c && c !== 'none' && c !== 'normal' && c !== '-moz-alt-content';
    const before = getComputedStyle(el, '::before'), after = getComputedStyle(el, '::after');
    out.pseudoBefore = said(before.content) ? before.content : 'none';
    out.pseudoAfter = said(after.content) ? after.content : 'none';
    // (does it move? An animation that has a name and takes time - its own, or its sheet's, whose ink it inherits)
    const runs = (c) => !!c.animationName && c.animationName !== 'none' && commas(c.animationDuration || '0s').some((d) => parseFloat(d) > 0);
    // (when each of its animations begins, in seconds: a picture of it is taken at a moment)
    const sec = (v) => (/ms$/.test(v) ? parseFloat(v) / 1000 : parseFloat(v)) || 0;
    const begins = (c) => { if (!runs(c)) return null; const d = commas(c.animationDelay || '0s').map(sec); return commas(c.animationName).map((_, i) => d[i % d.length]); };
    const whole = sheet !== el ? getComputedStyle(sheet) : null;
    out.anim = { el: begins(cs), sheet: whole && begins(whole), before: out.pseudoBefore !== 'none' ? begins(before) : null, after: out.pseudoAfter !== 'none' ? begins(after) : null };
    out.moves = !!(out.anim.el || out.anim.sheet || out.anim.before || out.anim.after);
    return out;
  }
  // The styles that move: for each its key, the elements it is asked of, its number, and what it last was.
  // Their animations do not run by themselves: they are held, and set to the time that has gone
  // by whenever they are asked. (A browser moves a running one on only when it shows a frame -
  // and it need not show any for the sake of something nobody sees.)
  const live = new Map(), liveByNumber = new Map();
  function hold(L) {
    L.anims = [];
    L.t0 = performance.now();
    L.end = 0;
    for (const p of L.kept) for (const e of p.el === p.sheet ? [p.sheet] : [p.sheet, p.el]) {
      if (!e.getAnimations) { L.end = Infinity; continue; }
      let its = [];
      // (its own, and those of what it says before and after itself)
      try { its = e === p.el ? e.getAnimations({ subtree: true }) : e.getAnimations(); } catch (_) { its = e.getAnimations(); }
      for (const a of its) {
        // (one the style sheet itself holds still stays where it is)
        if (a.playState === 'paused') continue;
        const from = Number(a.currentTime) || 0, rate = a.playbackRate || 1;
        let end = Infinity;
        try { end = a.effect.getComputedTiming().endTime; } catch (_) { /* then it never ends */ }
        try { a.pause(); } catch (_) { continue; }
        L.anims.push({ a, from, rate });
        L.end = Math.max(L.end, typeof end === 'number' ? (end - from) / rate : Infinity);
      }
    }
  }
  // (true: it has come to its end, and will say nothing new)
  function clock(L) {
    const t = performance.now() - L.t0;
    for (const x of L.anims) { try { x.a.currentTime = x.from + t * x.rate; } catch (_) { /* gone */ } }
    return t > L.end;
  }
  let liveFrame = 0, liveTick = 0;
  const signature = (st) => JSON.stringify(st, (k, v) => (k === 'made' || k === 'hold' ? undefined : v));
  function still() {
    for (const L of live.values()) for (const p of L.kept) p.sheet.remove();
    live.clear();
    liveByNumber.clear();
  }
  // (painted with: so it is in sight, and worth asking about again)
  function used(h) {
    if (!liveByNumber.size) return;
    const L = liveByNumber.get(h);
    if (L && !L.used) { L.used = true; watch(); }
  }
  function watch() { if (!liveFrame && live.size) liveFrame = requestAnimationFrame(() => { liveFrame = 0; moved(false); }); }
  // Time has gone by: what do the styles that move say now? Where one says something else
  // than it did, the sheets are painted anew. (Every other frame: often enough for the eye.)
  function moved(now_) {
    if (!live.size || !ex) return false;
    let any = false, watched = false;
    if (now_ || ++liveTick % 2 === 0) {
      for (const [key, L] of live) {
        // (one that was not painted with since it last changed is out of sight - unless somebody asks outright)
        if (!L.used && !now_) continue;
        watched = true;
        const over = clock(L);
        const made = styleMade(key, (i) => look(L.kept[i].el, L.kept[i].sheet), performance.now() - L.t0);
        const sig = signature(made.st);
        if (sig !== L.sig) {
          // (the picture that was shown stays until the next one is there)
          const was = styleList[L.h];
          if (made.st && made.st.hold && was && was.hold) made.st.hold.shown = was.hold.shown;
          L.sig = sig;
          styleList[L.h] = made.st;
          any = true;
        }
        if (over) { for (const p of L.kept) p.sheet.remove(); live.delete(key); liveByNumber.delete(L.h); }
      }
      // (what is painted next says which of them are still in sight)
      if (any) { for (const L of live.values()) L.used = false; ex.restyle(1, now()); }
      else if (!watched) return false;
    }
    watch();
    return any;
  }
  // What the style sheet names. A notebook may hold thousands of notes, and a style sheet is asked
  // about each of them - what it makes of the note, and of every piece of it. Most style sheets
  // know notes by their tags alone: then notes with the same tags look alike, and one answer
  // serves them all (`styleFor`); a tag the style sheet never names changes nothing, and is not
  // asked about by itself (`tagList`); and a note none of whose pieces any rule gives a size or
  // room to is not measured at all (`untouched`).
  //   own: it names a note by what only that note has - its title, its die, its sheet's number, its id;
  //   tags: the tags it names as [data-tag="x"], or null where any tag may matter;
  //   rooms: undefined until asked (`roomRules`).
  let names = { own: true, tags: null, rooms: undefined };
  function namesOf(text, fetched) {
    const out = { own: true, tags: null, rooms: undefined };
    // (what is fetched from elsewhere is not known here)
    if (fetched) { out.rooms = null; return out; }
    const t = text.replace(/\/\*[\s\S]*?\*\//g, ' ');
    out.own = /data-title|data-die|data-face|#n\d|\[\s*id\b|\\/.test(t);
    const tags = new Set();
    let any = /\\/.test(t);
    for (const m of t.matchAll(/data-tag(?![\w-])\s*([~|^$*]?=)?\s*(?:"([^"]*)"|'([^']*)'|([^\]\s]*))\s*([a-zA-Z])?/g)) {
      // (only `=` and `~=` mean a tag, word for word)
      if ((m[1] === '=' || m[1] === '~=') && !m[5]) tags.add(m[2] ?? m[3] ?? m[4]); else any = true;
    }
    out.tags = any ? null : tags;
    return out;
  }
  const tagList = (tags) => (tags ? tags.split(' ').filter((t) => !names.tags || names.tags.has(t)) : []);
  // The rules that give a piece of a note a size of its own or room around it, as two lists of
  // selectors: `room` - whatever says something of a margin, padding, a border or what kind of
  // box it is; `size` - whatever says how large the writing is, which a piece has from what it
  // lies in. Null where that cannot be told: rules within rules, rules fetched from elsewhere,
  // keyframes that move such a thing, a selector this browser does not read.
  function roomRules() {
    if (names.rooms !== undefined) return names.rooms;
    names.rooms = null;
    try {
      const room = [], size = [], probe = document.createElement('div');
      const gives = (style) => {
        let g = 0;
        for (let i = 0; i < style.length; i++) {
          const k = style[i];
          if (/^(font-size|zoom|all)$/.test(k)) g |= 3;
          else if (/^(margin|padding)|^border-.*(width|style)$|^display$/.test(k)) g |= 1;
        }
        return g;
      };
      const walk = (list) => {
        for (const r of list) {
          if (r instanceof CSSStyleRule) {
            if (r.cssRules && r.cssRules.length) return false;
            const g = gives(r.style);
            if (!g) continue;
            probe.matches(r.selectorText);
            room.push(r.selectorText);
            if (g & 2) size.push(r.selectorText);
          } else if (r instanceof CSSImportRule || /Scope|StartingStyle/.test(r.constructor.name)) {
            return false;
          } else if (r instanceof CSSKeyframesRule) {
            for (const k of r.cssRules) if (gives(k.style)) return false;
          } else if (r.cssRules) {
            if (!walk(r.cssRules)) return false;
          }
        }
        return true;
      };
      if (userStyle.sheet && walk(userStyle.sheet.cssRules)) names.rooms = { room: room.join(','), size: size.join(',') };
    } catch (e) { names.rooms = null; }
    return names.rooms;
  }
  // Does no such rule mean this note, written out on its sheet - whichever of their tags is asked about?
  function untouched(sheet, note, sheetTagList, noteTagList) {
    const rr = roomRules();
    if (!rr) return false;
    if (!rr.room) return true;
    let hit = false;
    for (const st of [''].concat(sheetTagList)) for (const nt of [''].concat(noteTagList)) {
      if (hit) break;
      if (st) sheet.setAttribute('data-tag', st); else sheet.removeAttribute('data-tag');
      if (nt) note.setAttribute('data-tag', nt); else note.removeAttribute('data-tag');
      hit = (!!rr.size && (sheet.matches(rr.size) || note.matches(rr.size))) || !!note.querySelector(rr.room);
    }
    sheet.removeAttribute('data-tag');
    note.removeAttribute('data-tag');
    return !hit;
  }
  // Which of the pieces of a note such a rule means, whichever tag is asked about: those alone
  // have to be measured - a piece no rule means is as the notebook makes it by itself. (How
  // large the writing is, a piece has from what it lies in: whatever lies in a piece that is
  // given a size is measured with it. And a cell of a table is asked what kind of box it is.)
  // Null: all of them.
  function meant(sheet, note, els, sheetTagList, noteTagList) {
    const rr = roomRules();
    if (!rr) return null;
    const need = new Array(els.length).fill(false), at = new Map();
    els.forEach((el, i) => { at.set(el, i); if (el.tagName === 'TD' || el.tagName === 'TH') need[i] = true; });
    need[0] = true;
    let all = false;
    for (const st of [''].concat(sheetTagList)) for (const nt of [''].concat(noteTagList)) {
      if (all) break;
      if (st) sheet.setAttribute('data-tag', st); else sheet.removeAttribute('data-tag');
      if (nt) note.setAttribute('data-tag', nt); else note.removeAttribute('data-tag');
      if (rr.size && (sheet.matches(rr.size) || note.matches(rr.size))) { all = true; break; }
      if (rr.room) for (const el of note.querySelectorAll(rr.room)) need[at.get(el)] = true;
      if (rr.size) for (const el of note.querySelectorAll(rr.size)) { need[at.get(el)] = true; for (const d of el.querySelectorAll('*')) need[at.get(d)] = true; }
    }
    sheet.removeAttribute('data-tag');
    note.removeAttribute('data-tag');
    return all ? null : need;
  }
  function setCss(text) {
    if (!styleRoot) {
      styleRoot = shadow();
      userStyle = document.createElement('style');
      styleRoot.appendChild(userStyle);
      plainRoot = shadow();
      plainStyle = read(plainRoot, {}, {});
      plainSheet = read(plainRoot, {}, null);
    }
    // (@import has to come first: what the notes say is one style sheet, in whatever note it is said)
    const imports = [];
    text = text.replace(/@import\s+(?:url\([^)]*\)|"[^"]*"|'[^']*')[^;]*;/g, (rule) => { imports.push(rule); return ''; });
    userStyle.textContent = imports.join('\n') + (imports.length ? '\n' : '') + text;
    // (what is fetched arrives later: then everything is asked anew)
    userStyle.onload = imports.length ? () => { still(); styleIds.clear(); styleList.length = 1; pictureCss = null; adoptFonts(); if (ex) ex.styles_changed(1, now()); } : null;
    names = namesOf(text, imports.length > 0);
    pictureCss = null;
    adoptFonts();
    still();
    styleIds.clear();
    styleList.length = 1;
  }
  // Dark paper, or light: the ink that no style names changes with it, so every style is asked about anew.
  function setNight(on) {
    night = !!on;
    for (const b of bases) b.textContent = baseCss();
    if (plainRoot) {
      plainStyle = read(plainRoot, {}, {});
      plainSheet = read(plainRoot, {}, null);
    }
    still();
    styleIds.clear();
    styleList.length = 1;
    ex.night(night ? 1 : 0, now());
  }
  // Is this a ground that light ink cannot be read on?
  function lightGround(css) {
    const c = packed(css, 0);
    if ((c & 255) < 128) return false;
    return (0.2126 * (c >>> 24) + 0.7152 * ((c >> 16) & 255) + 0.0722 * ((c >> 8) & 255)) > 140;
  }
  // Any colour CSS knows, as the program packs colours: 0xRRGGBBAA.
  const probe = document.createElement('canvas').getContext('2d');
  function packed(css, otherwise) {
    probe.fillStyle = '#000001';
    probe.fillStyle = css;
    const v = probe.fillStyle;
    if (v === '#000001' && !/^\s*(#000001|rgb\(0,\s*0,\s*1\))\s*$/.test(css)) return otherwise;
    if (v[0] === '#') return ((parseInt(v.slice(1), 16) << 8) | 255) >>> 0;
    const m = /^rgba?\(([\d.]+),\s*([\d.]+),\s*([\d.]+)(?:,\s*([\d.]+))?\)/.exec(v);
    if (!m) return otherwise;
    return ((Math.round(+m[1]) << 24) | (Math.round(+m[2]) << 16) | (Math.round(+m[3]) << 8) | Math.round((m[4] === undefined ? 1 : +m[4]) * 255)) >>> 0;
  }
  // "a, b(c, d), e" → ["a", "b(c, d)", "e"]
  function commas(text) {
    const out = [];
    let depth = 0, from = 0;
    for (let i = 0; i < text.length; i++) {
      const c = text[i];
      if (c === '(') depth++;
      else if (c === ')') depth--;
      else if (c === ',' && depth === 0) { out.push(text.slice(from, i).trim()); from = i + 1; }
    }
    out.push(text.slice(from).trim());
    return out;
  }
  // ---- What a style sheet lays behind a sheet or a note: `background-image`, layer by layer.
  // Every kind of gradient CSS knows - linear, radial and conic, repeating or not -, laid out by
  // `background-size`, `background-position` and `background-repeat` and blended by
  // `background-blend-mode`. They are painted as what they are, not as pictures of themselves:
  // however close one comes, their edges stay edges. (A picture - url(…) - is not painted.)
  const POS = /^(-?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)(px|%|deg|grad|rad|turn)$/;
  const TURN = { deg: Math.PI / 180, rad: 1, turn: Math.PI * 2, grad: Math.PI / 200 };
  // "a b(c d) e" → ["a", "b(c d)", "e"]
  function words(text) {
    const out = [];
    let depth = 0, from = 0;
    for (let i = 0; i <= text.length; i++) {
      const c = text[i];
      if (c === '(') depth++;
      else if (c === ')') depth--;
      else if ((c === ' ' || c === undefined) && depth === 0) { if (i > from) out.push(text.slice(from, i)); from = i + 1; }
    }
    return out;
  }
  // A length as CSS computes it - 12px, 30%, calc(100% - 12px) - of a whole that is so long.
  function measure(word, whole) {
    const m = POS.exec(word);
    if (m) return m[2] === 'px' ? +m[1] : m[2] === '%' ? +m[1] / 100 * whole : NaN;
    const c = /^calc\((-?[\d.]+)% ([+-]) (-?[\d.]+)px\)$/.exec(word);
    return c ? +c[1] / 100 * whole + (c[2] === '-' ? -1 : 1) * +c[3] : NaN;
  }
  const rgbaOf = (css) => { const v = packed(css, null); return v === null ? null : [v >>> 24, (v >>> 16) & 255, (v >>> 8) & 255, (v & 255) / 255]; };
  // One gradient, read: its kind, what stands before its colours, and the colours with their places.
  function imageOf(text) {
    const m = /^(repeating-)?(linear|radial|conic)-gradient\((.*)\)$/s.exec(text.trim());
    if (!m) return null;
    const parts = commas(m[3]), g = { kind: m[2], repeating: !!m[1], head: '', stops: [] };
    const head = g.kind === 'linear' ? /^(to\s|-?[\d.]+(deg|grad|rad|turn)$)/ : g.kind === 'radial' ? /^(circle|ellipse|closest-|farthest-|at\s|-?[\d.]+(px|%))/ : /^(from\s|at\s)/;
    if (head.test(parts[0])) g.head = parts.shift();
    for (const part of parts) {
      const ws = words(part), at = [];
      while (ws.length > 1 && at.length < 2 && POS.test(ws[ws.length - 1])) at.unshift(ws.pop());
      // (a place with no colour says where the middle between two colours lies: left out)
      if (ws.length === 1 && POS.test(ws[0])) continue;
      const color = rgbaOf(ws.join(' '));
      if (!color) return null;
      if (!at.length) g.stops.push({ color, at: null });
      for (const a of at) g.stops.push({ color, at: a });
    }
    return g.stops.length ? g : null;
  }
  // Its colours along its own length (0 where it begins, 1 where it ends; `whole` is that length).
  function stopsAlong(g, whole) {
    const place = (a) => { const m = POS.exec(a), n = +m[1]; return m[2] === 'px' ? (whole > 0 ? n / whole : 0) : m[2] === '%' ? n / 100 : n * TURN[m[2]] / (Math.PI * 2); };
    const s = g.stops.map((x) => ({ color: x.color, t: x.at === null ? null : place(x.at) }));
    if (s[0].t === null) s[0].t = 0;
    let most = s[0].t;
    for (const x of s) { if (x.t !== null) { x.t = Math.max(x.t, most); most = x.t; } }
    if (s[s.length - 1].t === null) s[s.length - 1].t = Math.max(1, most);
    for (let i = 1; i < s.length - 1; i++) {
      if (s[i].t !== null) continue;
      let j = i;
      while (s[j].t === null) j++;
      for (let k = i; k < j; k++) s[k].t = s[i - 1].t + (s[j].t - s[i - 1].t) * (k - i + 1) / (j - i + 1);
    }
    return s;
  }
  // … said again and again, if it repeats, until `upTo` is covered.
  function spread(s, repeating, upTo) {
    if (!repeating) return s;
    const first = s[0].t, period = s[s.length - 1].t - first;
    if (!(period > 1e-7)) return [{ t: 0, color: s[s.length - 1].color }];
    const out = [];
    for (let k = Math.floor(-first / period); first + k * period < upTo && out.length < 4000; k++) for (const x of s) out.push({ t: x.t + k * period, color: x.color });
    return out;
  }
  // A colour with nothing in it takes its hue from its neighbours (CSS fades towards
  // "nothing of this colour"; a canvas would fade towards black).
  function clear(s) {
    const out = [];
    s.forEach((x, i) => {
      if (x.color[3] > 0) { out.push(x); return; }
      const hue = (o) => (o && o.color[3] > 0 ? { t: x.t, color: [o.color[0], o.color[1], o.color[2], 0] } : null);
      const a = hue(s[i - 1]), b = hue(s[i + 1]);
      if (a) out.push(a);
      if (b) out.push(b);
      if (!a && !b) out.push(x);
    });
    return out;
  }
  // … and cut to what a canvas can be given: nothing before `lo`, nothing after `hi`.
  function within(s, lo, hi) {
    const mix = (a, b, f) => a.map((v, i) => v + (b[i] - v) * f), out = [];
    s.forEach((x, i) => {
      const p = s[i - 1];
      for (const edge of [lo, hi]) if (p && p.t < edge && x.t > edge) out.push({ t: edge, color: mix(p.color, x.color, (edge - p.t) / (x.t - p.t)) });
      if (x.t >= lo && x.t <= hi) out.push(x);
    });
    if (!out.length) out.push({ t: lo, color: (s[0].t > hi ? s[0] : s[s.length - 1]).color });
    return out;
  }
  // Where "at …" says: left, 30%, 12px - one word or two - in a box so wide and so high.
  function spot(ws, W, H) {
    const kx = { left: 0, right: 1 }, ky = { top: 0, bottom: 1 }, rest = [];
    let x = null, y = null;
    for (const w of ws) { if (w in kx && x === null) x = kx[w] * W; else if (w in ky && y === null) y = ky[w] * H; else rest.push(w); }
    for (const w of rest) {
      const v = (whole) => { const n = w === 'center' ? whole / 2 : measure(w, whole); return Number.isFinite(n) ? n : whole / 2; };
      if (x === null) x = v(W); else if (y === null) y = v(H);
    }
    return [x === null ? W / 2 : x, y === null ? H / 2 : y];
  }
  // What paints one gradient into a box that begins at the origin: a function of the canvas.
  function painter(g, W, H) {
    const css = (c) => 'rgba(' + Math.round(c[0]) + ',' + Math.round(c[1]) + ',' + Math.round(c[2]) + ',' + c[3] + ')';
    const feed = (paint, s, lo, hi) => { for (const x of s) paint.addColorStop(hi > lo ? Math.max(0, Math.min(1, (x.t - lo) / (hi - lo))) : 0, css(x.color)); return paint; };
    const solid = (c) => (to) => { to.fillStyle = css(c); to.fillRect(0, 0, W, H); };
    const last = g.stops[g.stops.length - 1].color;
    const [shape, at] = g.kind === 'linear' ? [g.head, ''] : (() => { const i = g.head.search(/(^|\s)at\s/); return i < 0 ? [g.head, ''] : [g.head.slice(0, i), g.head.slice(i).replace(/^\s*at\s+/, '')]; })();
    const [cx, cy] = spot(words(at), W, H);
    if (g.kind === 'linear') {
      // (0 is upwards, and on clockwise; "to a corner" is the way on which the middle runs through the two other corners)
      let a = Math.PI;
      const turn = POS.exec(shape);
      if (turn && TURN[turn[2]]) a = +turn[1] * TURN[turn[2]];
      else if (shape) {
        const sx = /\bright\b/.test(shape) ? 1 : /\bleft\b/.test(shape) ? -1 : 0, sy = /\bbottom\b/.test(shape) ? 1 : /\btop\b/.test(shape) ? -1 : 0;
        a = sx && sy ? Math.atan2(sx * H, -sy * W) : Math.atan2(sx, -sy);
      }
      const sin = Math.sin(a), cos = Math.cos(a), len = Math.abs(W * sin) + Math.abs(H * cos);
      if (!(len > 0)) return solid(last);
      const s = clear(spread(stopsAlong(g, len), g.repeating, 1));
      const lo = Math.min(0, s[0].t), hi = Math.max(1, s[s.length - 1].t);
      const paint = feed(ctx.createLinearGradient(W / 2 + sin * (lo - 0.5) * len, H / 2 - cos * (lo - 0.5) * len, W / 2 + sin * (hi - 0.5) * len, H / 2 - cos * (hi - 0.5) * len), s, lo, hi);
      return (to) => { to.fillStyle = paint; to.fillRect(0, 0, W, H); };
    }
    if (g.kind === 'conic') {
      if (!ctx.createConicGradient) return null;
      const from = /(^|\s)from\s+(-?[\d.]+)(deg|grad|rad|turn)/.exec(g.head);
      const s = within(clear(spread(stopsAlong(g, 0), g.repeating, 1)), 0, 1);
      const paint = feed(ctx.createConicGradient((from ? +from[2] * TURN[from[3]] : 0) - Math.PI / 2, cx, cy), s, 0, 1);
      return (to) => { to.fillStyle = paint; to.fillRect(0, 0, W, H); };
    }
    // a circle or an ellipse about a point: how far it reaches
    const ws = words(shape), given = ws.filter((w) => POS.test(w));
    const circle = ws.includes('circle') || (given.length === 1 && !ws.includes('ellipse'));
    const reach = ws.find((w) => /^(closest|farthest)-(side|corner)$/.test(w)) || 'farthest-corner';
    const near = [Math.min(Math.abs(cx), Math.abs(W - cx)), Math.min(Math.abs(cy), Math.abs(H - cy))], far = [Math.max(Math.abs(cx), Math.abs(W - cx)), Math.max(Math.abs(cy), Math.abs(H - cy))];
    let rx, ry;
    if (given.length) {
      rx = measure(given[0], W);
      ry = circle ? rx : measure(given[1] || given[0], H);
    } else if (circle) {
      rx = ry = reach === 'closest-side' ? Math.min(near[0], near[1]) : reach === 'farthest-side' ? Math.max(far[0], far[1]) : reach === 'closest-corner' ? Math.hypot(near[0], near[1]) : Math.hypot(far[0], far[1]);
    } else {
      const side = reach.startsWith('closest') ? near : far, k = reach.endsWith('corner') ? Math.SQRT2 : 1;
      rx = side[0] * k;
      ry = side[1] * k;
    }
    if (!(rx > 0 && ry > 0)) return solid(last);
    const flat = ry / rx;
    // (how far the farthest corner is, measured as the gradient measures: so far it has to be said)
    const upTo = Math.max(...[[0, 0], [W, 0], [0, H], [W, H]].map(([x, y]) => Math.hypot(x - cx, (y - cy) / flat))) / rx;
    const all = clear(spread(stopsAlong(g, rx), g.repeating, upTo));
    const hi = Math.max(upTo, all[all.length - 1].t, 1e-6), s = within(all, 0, hi);
    const paint = feed(ctx.createRadialGradient(0, 0, 0, 0, 0, rx * hi), s, 0, hi);
    return (to) => { to.beginPath(); to.rect(0, 0, W, H); to.save(); to.translate(cx, cy); to.scale(1, flat); to.fillStyle = paint; to.fill(); to.restore(); };
  }
  // The layers of a background, as the browser has worked them out (a list each; a short one is gone through again).
  function groundsOf(cs) {
    const images = commas(cs.backgroundImage || 'none');
    if (images.every((t) => t === 'none')) return [];
    const list = (k, d) => { const v = commas(cs[k] || d); return (i) => v[i % v.length] || d; };
    const size = list('backgroundSize', 'auto'), pos = list('backgroundPosition', '0% 0%'), rep = list('backgroundRepeat', 'repeat'), blend = list('backgroundBlendMode', 'normal');
    return images.map((text, i) => {
      const r = words(rep(i)), p = words(pos(i));
      return {
        image: imageOf(text),
        size: words(size(i)),
        pos: p.length === 2 ? p : ['0%', '0%'],
        rep: r.length === 2 ? [r[0] !== 'no-repeat', r[1] !== 'no-repeat'] : [r[0] !== 'no-repeat' && r[0] !== 'repeat-y', r[0] !== 'no-repeat' && r[0] !== 'repeat-x'],
        blend: blend(i) !== 'normal' ? blend(i) : null,
        made: null,
      };
    }).filter((l) => l.image);
  }
  // … painted: behind the box whose outline `box` draws (l t r b: its outer edges), laid out in
  // the area inside its border (al at aw ah).
  const TILES = 3000;
  function grounds(st, box, l, t, r, b, al, at, aw, ah) {
    for (let n = st.grounds.length - 1; n >= 0; n--) {
      const L = st.grounds[n];
      // (a gradient has no size of its own: where none is said, it is as large as the area)
      const want = (w, whole) => (w === undefined || w === 'auto' || w === 'cover' || w === 'contain' ? whole : measure(w, whole));
      const tw = want(L.size[0], aw), th = want(L.size.length > 1 ? L.size[1] : 'auto', ah);
      if (!(tw > 0 && th > 0)) continue;
      const off = (w, free) => { const k = { left: 0, top: 0, center: 0.5, right: 1, bottom: 1 }[w]; const v = k !== undefined ? k * free : measure(w, free); return Number.isFinite(v) ? v : 0; };
      const ox = al + off(L.pos[0], aw - tw), oy = at + off(L.pos[1], ah - th);
      if (!L.made || L.made.w !== tw || L.made.h !== th) L.made = { w: tw, h: th, fill: painter(L.image, tw, th) };
      const fill = L.made.fill;
      if (!fill) continue;
      const i0 = L.rep[0] ? Math.floor((l - ox) / tw) : 0, i1 = L.rep[0] ? Math.ceil((r - ox) / tw) : 1;
      const j0 = L.rep[1] ? Math.floor((t - oy) / th) : 0, j1 = L.rep[1] ? Math.ceil((b - oy) / th) : 1;
      ctx.save();
      box(0);
      ctx.clip();
      if (L.blend) ctx.globalCompositeOperation = L.blend;
      const m = ctx.getTransform(), scale = Math.sqrt(Math.abs(m.a * m.d - m.b * m.c));
      try {
        if ((i1 - i0) * (j1 - j0) > TILES || tw * scale < 1.5 || th * scale < 1.5) {
          // very many of them, or very small ones: one is painted, and laid like tiles
          const pw = Math.max(1, Math.min(1024, Math.round(tw * scale))), ph = Math.max(1, Math.min(1024, Math.round(th * scale)));
          const tile = document.createElement('canvas');
          tile.width = pw;
          tile.height = ph;
          const tc = tile.getContext('2d');
          tc.scale(pw / tw, ph / th);
          fill(tc);
          const laid = ctx.createPattern(tile, L.rep[0] ? (L.rep[1] ? 'repeat' : 'repeat-x') : L.rep[1] ? 'repeat-y' : 'no-repeat');
          laid.setTransform(new DOMMatrix().translate(ox, oy).scale(tw / pw, th / ph));
          box(0);
          ctx.fillStyle = laid;
          ctx.fill();
        } else if (Math.abs(m.b) < 1e-9 && Math.abs(m.c) < 1e-9) {
          // (seen squarely, every tile begins and ends on a whole pixel: no seam shows between two of them)
          const X = (i) => Math.round(m.a * (ox + i * tw) + m.e), Y = (j) => Math.round(m.d * (oy + j * th) + m.f);
          for (let j = j0; j < j1; j++) for (let i = i0; i < i1; i++) {
            const x0 = X(i), y0 = Y(j), sx = (X(i + 1) - x0) / tw, sy = (Y(j + 1) - y0) / th;
            if (!sx || !sy) continue;
            ctx.setTransform(sx, 0, 0, sy, x0, y0);
            fill(ctx);
          }
        } else {
          for (let j = j0; j < j1; j++) for (let i = i0; i < i1; i++) {
            ctx.setTransform(m);
            ctx.translate(ox + i * tw, oy + j * th);
            fill(ctx);
          }
        }
      } catch (_) { /* something a canvas will not paint: then this layer is not there */ }
      ctx.restore();
    }
  }
  // ---- What the painters above do not know, the browser paints itself: a picture of the box,
  // from the same style sheet, taken as an image (SVG can hold a piece of a page) and laid on the
  // paper. So whatever CSS says about a box is painted: borders of every kind, outlines, shadows
  // within, corners each of its own, clip paths and masks, pictures, ::before and ::after. The
  // picture is drawn, not a grid of pixels: it stays sharp however close one comes. It arrives a
  // moment after it is asked for; until then the painters above do what they can.
  // (Not every browser lets a paper that holds such a picture be read back: that is tried first.)
  let pictures = false, picturesDue = 0;
  const XHTML = 'http://www.w3.org/1999/xhtml';
  const xml = (s) => String(s).replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g, '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  const svgUrl = (w, h, inner) => 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="' + w + '" height="' + h + '"><foreignObject x="0" y="0" width="' + w + '" height="' + h + '"><div xmlns="' + XHTML + '" style="position:relative;width:' + w + 'px;height:' + h + 'px;overflow:hidden">' + inner + '</div></foreignObject></svg>');
  function repaintSoon() {
    if (!picturesDue) picturesDue = requestAnimationFrame(() => { picturesDue = 0; if (ex) ex.restyle(0, now()); });
  }
  {
    const img = new Image();
    img.onload = () => {
      try {
        const c = document.createElement('canvas');
        c.width = c.height = 4;
        const x = c.getContext('2d');
        x.drawImage(img, 0, 0);
        const d = x.getImageData(1, 1, 1, 1).data;
        pictures = d[0] < 40 && d[1] > 200 && d[2] < 40 && d[3] > 200;
      } catch (_) { pictures = false; }
      if (pictures) repaintSoon();
    };
    img.src = svgUrl(4, 4, '<div style="width:4px;height:4px;background:rgb(0,255,0)"></div>');
  }
  // ---- Addresses in a style sheet: url(…). A picture of a box is a world of its own, into
  // which nothing is fetched: what an address leads to is written into the style sheet the
  // picture is made from. A file the notebook keeps is there already; one on the web is
  // fetched - where its keeper lets it be read from elsewhere (the paper must stay readable).
  const urlData = new Map();
  const URLS = /url\(\s*(?:"([^"]*)"|'([^']*)'|([^)"'\s]+))\s*\)/g;
  let pictureCss = null;
  function fetched(src) {
    if (urlData.has(src)) return urlData.get(src);
    urlData.set(src, '');
    const done = (data) => {
      urlData.set(src, data || '');
      if (!data) return;
      pictureCss = null;
      for (const st of styleList) if (st && st.hold) st.hold.pics.clear();
      repaintSoon();
    };
    const to = resolve(src);
    if (!to || !to.url) return '';
    fetch(to.url).then((r) => (r.ok ? r.blob() : Promise.reject(new Error('none'))))
      .then((blob) => new Promise((ok, no) => { const fr = new FileReader(); fr.onload = () => ok(fr.result); fr.onerror = no; fr.readAsDataURL(blob); }))
      .then(done, () => done(''));
    return '';
  }
  // The style sheet as a picture of a box is made from it. (A note with several tags answers to each of them.)
  function cssForPictures() {
    if (pictureCss === null) {
      pictureCss = (userStyle ? userStyle.textContent : '').replace(/\[\s*data-tag\s*=\s*/g, '[data-tag~=').replace(URLS, (all, a, b, c) => {
        const src = (a !== undefined ? a : b !== undefined ? b : c || '').trim();
        if (!src || /^(data:|#)/i.test(src)) return all;
        return 'url("' + (fetched(src) || 'data:,') + '")';
      });
    }
    return pictureCss;
  }
  // The fonts a style sheet brings along - @font-face, also in a style sheet it fetches with
  // @import - are made known to the page, for the paper is written on with the page's fonts.
  let ownFonts = [], fontsDue = 0;
  function adoptFonts() {
    for (const f of ownFonts) { try { document.fonts.delete(f); } catch (_) { /* gone already */ } }
    ownFonts = [];
    if (!userStyle || !userStyle.sheet || typeof FontFace !== 'function' || !document.fonts) return;
    const arrived = () => { if (!fontsDue) fontsDue = requestAnimationFrame(() => { fontsDue = 0; if (ex) ex.styles_changed(0, now()); }); };
    const walk = (sheet) => {
      let rules;
      try { rules = sheet.cssRules; } catch (_) { return; }
      for (const r of rules) {
        if (r.type === 5) {
          const family = r.style.getPropertyValue('font-family').trim().replace(/^["']|["']$/g, ''), src = r.style.getPropertyValue('src');
          if (!family || !src) continue;
          const from = src.replace(URLS, (all, a, b, c) => { const to = resolve((a !== undefined ? a : b !== undefined ? b : c || '').trim()); return to && to.url ? 'url("' + to.url + '")' : all; });
          const says = {};
          for (const [k, name] of [['style', 'font-style'], ['weight', 'font-weight'], ['stretch', 'font-stretch'], ['unicodeRange', 'unicode-range'], ['featureSettings', 'font-feature-settings']]) { const v = r.style.getPropertyValue(name); if (v) says[k] = v; }
          try { const ff = new FontFace(family, from, says); document.fonts.add(ff); ownFonts.push(ff); ff.load().then(arrived, () => {}); } catch (_) { /* not a font the browser takes */ }
        } else if (r.type === 3) { if (r.styleSheet) walk(r.styleSheet); }
        else if (r.cssRules && r.type !== 1) walk(r);
      }
    };
    walk(userStyle.sheet);
  }
  // Does the style say something the painters do not know?
  const CORNERS = ['borderTopLeftRadius', 'borderTopRightRadius', 'borderBottomRightRadius', 'borderBottomLeftRadius'];
  function beyond(cs) {
    const sides = ['Top', 'Right', 'Bottom', 'Left'], none = (v) => !v || v === 'none';
    if (sides.some((s) => !/^(none|hidden|solid|dashed|dotted)$/.test(cs['border' + s + 'Style']) && parseFloat(cs['border' + s + 'Width']) > 0)) return true;
    // (corners of different roundness a canvas draws by itself; not those that are no part of a circle, or a share of the box)
    if (CORNERS.some((k) => /[\s%(]/.test(cs[k] || '0px'))) return true;
    if (/\binset\b/.test(cs.boxShadow || '')) return true;
    if (!none(cs.outlineStyle) && parseFloat(cs.outlineWidth) > 0) return true;
    if (!none(cs.clipPath) || !none(cs.maskImage) || !none(cs.webkitMaskImage)) return true;
    if (commas(cs.backgroundClip || 'border-box').some((v) => v !== 'border-box') || commas(cs.backgroundOrigin || 'padding-box').some((v) => v !== 'padding-box') || commas(cs.backgroundAttachment || 'scroll').some((v) => v !== 'scroll')) return true;
    if (commas(cs.backgroundImage || 'none').some((t) => t !== 'none' && !imageOf(t))) return true;
    if (!none(cs.borderImageSource) && !imageOf(cs.borderImageSource)) return true;
    return cs.pseudoBefore !== 'none' || cs.pseudoAfter !== 'none';
  }
  // The picture of a box so wide and so high (its border included), or null while there is none
  // yet: { img, w, h, margin } - the box lies `margin` inside the picture, which has room around
  // it for what reaches out (a shadow, an outline, a ribbon).
  function pictured(st, w, h) {
    if (!pictures || !st.pic || !(w > 0 && h > 0)) return null;
    const P = st.pic, H = st.hold, key = Math.round(w * 100) + 'x' + Math.round(h * 100);
    let e = H.pics.get(key);
    if (!e) {
      const M = P.margin, W = Math.ceil(w + 2 * M), HH = Math.ceil(h + 2 * M);
      const attrs = (o) => Object.keys(o).map((k) => (o[k] !== '' ? ' ' + k + '="' + xml(o[k]) + '"' : '')).join('');
      // (where it lies and how large it is, the notebook says; and what it does to its writing - opacity, filter, blending - the paper does)
      const own = 'margin:0!important;display:block!important;box-sizing:border-box!important;transform:none!important;translate:none!important;rotate:none!important;scale:none!important;opacity:1!important;filter:none!important;mix-blend-mode:normal!important;visibility:visible!important;min-width:0!important;min-height:0!important;max-width:none!important;max-height:none!important;float:none!important;position:absolute!important;right:auto!important;bottom:auto!important;';
      const box = own + 'left:' + M + 'px!important;top:' + M + 'px!important;width:' + w + 'px!important;height:' + h + 'px!important;';
      // (of a note's sheet only what the note inherits is wanted: the sheet itself has its own picture)
      const bare = own + 'left:0!important;top:0!important;width:' + W + 'px!important;height:' + HH + 'px!important;background:none!important;border:0 none!important;border-image:none!important;padding:0!important;box-shadow:none!important;outline:none!important;clip-path:none!important;mask:none!important;-webkit-mask:none!important;overflow:visible!important;';
      // (an animation stands where it is at this moment)
      const held = (b) => (b ? 'animation-play-state:paused!important;animation-delay:' + b.map((d) => (d - P.at).toFixed(3) + 's').join(',') + '!important;' : '');
      const A = P.anim || {};
      let rules = P.note ? '[data-k="s"]::before,[data-k="s"]::after{content:none!important}' : '';
      if (A.before) rules += '[data-k="e"]::before{' + held(A.before) + '}';
      if (A.after) rules += '[data-k="e"]::after{' + held(A.after) + '}';
      // (a note with several tags answers to each of them)
      const css = baseCss() + '\n' + cssForPictures() + '\n' + rules;
      const inner = '<style>' + xml(css) + '</style>' + (P.note
        ? '<div class="sheet" data-k="s"' + attrs(P.sheet) + ' style="' + bare + held(A.sheet) + '"><div class="note" data-k="e"' + attrs(P.note) + ' style="' + box + held(A.el) + '"></div></div>'
        : '<div class="sheet" data-k="e"' + attrs(P.sheet) + ' style="' + box + held(A.el) + '"></div>');
      e = { img: new Image(), ready: false, w, h, margin: M, W, H: HH };
      // (a few sizes are kept: a note that is written in grows line by line)
      if (H.pics.size >= 6) H.pics.delete(H.pics.keys().next().value);
      H.pics.set(key, e);
      e.img.onload = () => { e.ready = true; H.shown = e; repaintSoon(); };
      e.img.onerror = () => { H.pics.delete(key); };
      e.img.src = svgUrl(W, HH, inner);
    }
    return e.ready ? e : H.shown;
  }
  // ---- A border that is an image: `border-image`. The image - a gradient - is cut by four
  // lines into nine parts: the corners go to the corners, the edges are stretched or said again
  // along the sides, and the middle is left out unless the slice says `fill`. It takes the place
  // of the border's own lines.
  function frameOf(cs) {
    const image = imageOf(cs.borderImageSource || 'none');
    if (!image) return null;
    const four = (text, d) => { const w = words(text || d).filter((x) => x !== 'fill'); const a = w[0] || d, b = w[1] || a; return [a, b, w[2] || a, w[3] || b]; };
    const rep = words(cs.borderImageRepeat || 'stretch');
    return {
      image,
      slice: four(cs.borderImageSlice, '100%'),
      fill: /\bfill\b/.test(cs.borderImageSlice || ''),
      width: four(cs.borderImageWidth, '1'),
      outset: four(cs.borderImageOutset, '0'),
      rep: [rep[0] || 'stretch', rep[1] || rep[0] || 'stretch'],
      made: null,
    };
  }
  // … painted: l t r b are the outer edges of the box, `own` the widths of its border (top right bottom left).
  function frame(F, l, t, r, b, own) {
    const plain = (w) => /^-?(\d+\.?\d*|\.\d+)$/.test(w);
    // (the image may reach out of the box)
    const out = F.outset.map((w, i) => Math.max(0, plain(w) ? +w * own[i] : measure(w, 0) || 0));
    const x0 = l - out[3], y0 = t - out[0], W = r + out[1] - x0, H = b + out[2] - y0;
    if (!(W > 0 && H > 0)) return;
    // where the image is cut (a number counts its pixels; a gradient is as large as the area it frames)
    const cut = F.slice.map((w, i) => { const whole = i % 2 ? W : H, v = plain(w) ? +w : measure(w, whole); return Math.max(0, Math.min(whole, Number.isFinite(v) ? v : whole)); });
    // how wide the frame is, side by side: a length, a part of the area, so many border widths, or as the cut is
    let wide = F.width.map((w, i) => { const v = w === 'auto' ? cut[i] : plain(w) ? +w * own[i] : measure(w, i % 2 ? W : H); return Math.max(0, Number.isFinite(v) ? v : 0); });
    const f = Math.min(1, wide[1] + wide[3] > 0 ? W / (wide[1] + wide[3]) : 1, wide[0] + wide[2] > 0 ? H / (wide[0] + wide[2]) : 1);
    wide = wide.map((v) => v * f);
    const [ct, cr, cb, cl] = cut, [wt, wr, wb, wl] = wide;
    if (!(wt + wr + wb + wl > 0)) return;
    if (!F.made || F.made.w !== W || F.made.h !== H) F.made = { w: W, h: H, fill: painter(F.image, W, H) };
    const fill = F.made.fill;
    if (!fill) return;
    const m = ctx.getTransform(), square = Math.abs(m.b) < 1e-9 && Math.abs(m.c) < 1e-9;
    // one part of the image (sx sy sw sh), laid into one part of the area (dx dy dw dh), seen through (kx ky kw kh)
    const part = (sx, sy, sw, sh, dx, dy, dw, dh, kx = dx, ky = dy, kw = dw, kh = dh) => {
      if (!(sw > 0 && sh > 0 && dw > 0 && dh > 0 && kw > 0 && kh > 0)) return;
      ctx.save();
      ctx.beginPath();
      if (square) {
        // (seen squarely, every part ends on a whole pixel, where its neighbour begins: no seam shows)
        const X = (v) => Math.round(m.a * v + m.e), Y = (v) => Math.round(m.d * v + m.f);
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.rect(X(x0 + kx), Y(y0 + ky), X(x0 + kx + kw) - X(x0 + kx), Y(y0 + ky + kh) - Y(y0 + ky));
        ctx.setTransform(m);
      } else {
        ctx.rect(x0 + kx, y0 + ky, kw, kh);
      }
      ctx.clip();
      ctx.translate(x0 + dx, y0 + dy);
      ctx.scale(dw / sw, dh / sh);
      ctx.translate(-sx, -sy);
      fill(ctx);
      ctx.restore();
    };
    // an edge: along a side, between two corners. `along`: is it a horizontal one? (s: in the image, d: in the area)
    const edge = (along, how, sx, sy, sw, sh, dx, dy, dw, dh) => {
      if (!(sw > 0 && sh > 0 && dw > 0 && dh > 0)) return;
      if (how === 'stretch') { part(sx, sy, sw, sh, dx, dy, dw, dh); return; }
      // (one piece is as thick as the frame, and as long as that makes it)
      const room = along ? dw : dh;
      let one = along ? sw * dh / sh : sh * dw / sw, n, first, step;
      if (!(one > 0)) return;
      if (how === 'round') { n = Math.max(1, Math.round(room / one)); one = room / n; first = 0; step = one; }
      else if (how === 'space') { n = Math.floor(room / one); if (n < 1) return; step = one + (room - n * one) / (n + 1); first = step - one; }
      else { n = Math.ceil(room / one) + 1; first = (room - n * one) / 2; step = one; }
      if (n > 2000) { part(sx, sy, sw, sh, dx, dy, dw, dh); return; }
      for (let i = 0; i < n; i++) {
        const at = first + i * step;
        if (along) part(sx, sy, sw, sh, dx + at, dy, one, dh, dx, dy, dw, dh); else part(sx, sy, sw, sh, dx, dy + at, dw, one, dx, dy, dw, dh);
      }
    };
    const sw = W - cl - cr, sh = H - ct - cb, dw = W - wl - wr, dh = H - wt - wb;
    part(0, 0, cl, ct, 0, 0, wl, wt);
    part(W - cr, 0, cr, ct, W - wr, 0, wr, wt);
    part(0, H - cb, cl, cb, 0, H - wb, wl, wb);
    part(W - cr, H - cb, cr, cb, W - wr, H - wb, wr, wb);
    edge(true, F.rep[0], cl, 0, sw, ct, wl, 0, dw, wt);
    edge(true, F.rep[0], cl, H - cb, sw, cb, wl, H - wb, dw, wb);
    edge(false, F.rep[1], 0, ct, cl, sh, 0, wt, wl, dh);
    edge(false, F.rep[1], W - cr, ct, cr, sh, W - wr, wt, wr, dh);
    if (F.fill) part(cl, ct, sw, sh, wl, wt, dw, dh);
  }
  function shadows(text) {
    if (!text || text === 'none') return [];
    return commas(text).map((one) => {
      const inset = /\binset\b/.test(one);
      const nums = [];
      const rest = one.replace(/\binset\b/, '').replace(/(-?[\d.]+)px/g, (_, n) => { nums.push(+n); return ''; }).trim();
      return { inset, color: rest || 'rgba(0,0,0,0.5)', x: nums[0] || 0, y: nums[1] || 0, blur: nums[2] || 0, spread: nums[3] || 0 };
    }).filter((sh) => !sh.inset);
  }
  // What the style sheet makes of the thing a key names (null: it leaves it alone), and whether
  // that moves. `ask(i, sheet, note)` says what the i-th of the elements it is asked of says.
  function styleMade(key, ask, at = 0) {
    let n = 0;
    const [tags, title, die, face, id, sheetTags = '', kind = ''] = key.split('\u0001');
    const isSheet = kind === 'sheet';
    const sheetAttrs = { 'data-tags': sheetTags, 'data-die': die, 'data-face': face };
    const noteAttrs = isSheet ? null : { 'data-tags': tags, 'data-title': title, 'data-die': die, 'data-face': face, id: 'n' + id };
    // without a tag of its own first; then what each tag (of the sheet, of the note) adds to that
    const cs = ask(n++, sheetAttrs, noteAttrs), bare = { ...cs };
    // (a tag the style sheet never names adds nothing)
    const sheetTagList = [''].concat(tagList(sheetTags));
    const noteTagList = [''].concat(isSheet ? [] : tagList(tags));
    for (const st of sheetTagList) for (const nt of noteTagList) {
      if (!st && !nt) continue;
      const tagged = ask(n++, st ? { ...sheetAttrs, 'data-tag': st } : sheetAttrs, noteAttrs && (nt ? { ...noteAttrs, 'data-tag': nt } : noteAttrs));
      // (what a tag changes, it changes; what it leaves alone stays as another tag has made it)
      for (const k of WATCH) if (tagged[k] !== bare[k]) cs[k] = tagged[k];
      if (tagged.moves) cs.anim = tagged.anim;
      cs.moves = cs.moves || tagged.moves;
    }
    // On dark paper the ink is light. A style that gives a note, or its sheet, a light
    // ground of its own and names no ink was written for dark ink: it gets that.
    let own = packed(cs.color, ink());
    if (night && own === NIGHT_INK) {
      const solid = (g) => (packed(g, 0) & 255) >= 128;
      let ground = solid(cs.backgroundColor) ? cs.backgroundColor : null;
      if (!ground && !isSheet) {
        for (const st of sheetTagList) {
          const g = read(styleRoot, st ? { ...sheetAttrs, 'data-tag': st } : sheetAttrs, null).backgroundColor;
          if (solid(g)) ground = g;
        }
      }
      if (ground && lightGround(ground)) own = DAY_INK;
    }
    let made = null;
    const plain = isSheet ? plainSheet : plainStyle;
    if (cs.moves || own !== ink() || WATCH.some((k) => cs[k] !== plain[k])) {
      const px = (k) => parseFloat(cs[k]) || 0;
      const side = (s) => ({ w: cs['border' + s + 'Style'] === 'none' || cs['border' + s + 'Style'] === 'hidden' ? 0 : px('border' + s + 'Width'), style: cs['border' + s + 'Style'], color: cs['border' + s + 'Color'] });
      made = {
        color: own,
        background: packed(cs.backgroundColor, 0) & 255 ? cs.backgroundColor : null,
        grounds: groundsOf(cs),
        frame: frameOf(cs),
        opacity: Math.max(0, Math.min(1, parseFloat(cs.opacity))),
        filter: cs.filter && cs.filter !== 'none' ? cs.filter : null,
        blend: cs.mixBlendMode && cs.mixBlendMode !== 'normal' ? cs.mixBlendMode : null,
        backdrop: [cs.backdropFilter, cs.webkitBackdropFilter].find((v) => v && v !== 'none') || null,
        radius: px('borderTopLeftRadius'),
        radii: CORNERS.map(px),
        pad: [px('paddingTop'), px('paddingRight'), px('paddingBottom'), px('paddingLeft')],
        border: ['Top', 'Right', 'Bottom', 'Left'].map(side),
        shadows: shadows(cs.boxShadow),
        pic: null,
        hold: null,
        type: isSheet ? null : typeOf(cs, plain),
      };
      if (beyond(cs)) {
        // something only the browser can paint: it paints a picture of the whole box (see `pictured`)
        const all = (list) => list.filter(Boolean).join(' ');
        const reach = Math.max(0, ...made.shadows.map((sh) => Math.max(Math.abs(sh.x), Math.abs(sh.y)) + sh.blur * 1.5 + Math.max(0, sh.spread)), cs.outlineStyle !== 'none' ? px('outlineWidth') + Math.max(0, px('outlineOffset')) : 0);
        made.pic = {
          sheet: { ...sheetAttrs, 'data-tag': all(sheetTagList) },
          note: noteAttrs && { ...noteAttrs, 'data-tag': all(noteTagList) },
          margin: Math.ceil(Math.min(400, Math.max(48, reach + 8))),
          anim: cs.moves ? cs.anim : null,
          at: cs.moves ? Math.round(at) / 1000 : 0,
        };
        made.hold = { shown: null, pics: new Map() };
      }
    }
    return { st: made, moves: !!cs.moves };
  }
  // A tag a sheet carries beside its pips can be styled by itself. It is
  //
  //   <span class="tag" data-name="its-name">
  //
  // inside its sheet. `.tag` is every tag, `.tag[data-name="x"]` the tag x, `.sheet[data-tag="y"] .tag` a
  // tag on a sheet tagged y. (Its name is not in `data-tag`: a bare `[data-tag="x"]`, which is how a
  // notebook reaches the notes tagged x, would take hold of the word too.) What the style sheet gives it
  // beyond the writing around it is painted: its ink, a ground, a border with its corners, room inside,
  // a shadow - and it is written bold or slanted if that is said. (A tag written in a note is one of
  // the pieces of that note, an `<a class="tag" data-name>`: see `noteDom`.)
  //
  // The key says what it is - its name, the die and the sheet, and the tags of the sheet.
  function innerMade(key) {
    const [name, , tags, die, face, id, sheetTags] = key.split('\u0001');
    const set = (el, attrs) => { for (const k in attrs) if (attrs[k] !== '') el.setAttribute(k, attrs[k]); };
    const sheet = document.createElement('div');
    sheet.className = 'sheet';
    set(sheet, { 'data-tags': sheetTags, 'data-die': die, 'data-face': face });
    let note = null;
    if (id !== '') {
      note = document.createElement('div');
      note.className = 'note';
      set(note, { 'data-tags': tags, 'data-die': die, 'data-face': face, id: 'n' + id });
      sheet.appendChild(note);
    }
    // (beside it a word that is nothing in particular: what the two differ in is what it was given)
    const el = document.createElement('span'), other = document.createElement('span');
    el.className = 'tag';
    el.setAttribute('data-name', name);
    (note || sheet).append(el, other);
    styleRoot.appendChild(sheet);
    const ask = (st, nt) => {
      if (st) sheet.setAttribute('data-tag', st); else sheet.removeAttribute('data-tag');
      if (note) { if (nt) note.setAttribute('data-tag', nt); else note.removeAttribute('data-tag'); }
      const a = getComputedStyle(el), b = getComputedStyle(other), out = [{}, {}];
      for (const k of WATCH) { out[0][k] = a[k]; out[1][k] = b[k]; }
      return out;
    };
    // (without a tag of its sheet or its note first; then what each of those tags adds - see `styleMade`)
    const [cs, plain] = ask('', ''), [bare, bareOther] = [{ ...cs }, { ...plain }];
    for (const st of [''].concat(sheetTags ? sheetTags.split(' ') : [])) for (const nt of [''].concat(tags ? tags.split(' ') : [])) {
      if (!st && !nt) continue;
      const [a, b] = ask(st, nt);
      for (const k of WATCH) { if (a[k] !== bare[k]) cs[k] = a[k]; if (b[k] !== bareOther[k]) plain[k] = b[k]; }
    }
    sheet.remove();
    if (!WATCH.some((k) => cs[k] !== plain[k])) return null;
    const px = (k) => parseFloat(cs[k]) || 0;
    const side = (s) => ({ w: cs['border' + s + 'Style'] === 'none' || cs['border' + s + 'Style'] === 'hidden' ? 0 : px('border' + s + 'Width'), style: cs['border' + s + 'Style'], color: cs['border' + s + 'Color'] });
    const st = {
      color: packed(cs.color, ink()),
      background: packed(cs.backgroundColor, 0) & 255 ? cs.backgroundColor : null,
      grounds: groundsOf(cs),
      frame: frameOf(cs),
      opacity: 1,
      filter: null,
      blend: null,
      backdrop: null,
      radius: px('borderTopLeftRadius'),
      pad: [px('paddingTop'), px('paddingRight'), px('paddingBottom'), px('paddingLeft')],
      border: ['Top', 'Right', 'Bottom', 'Left'].map(side),
      shadows: shadows(cs.boxShadow),
      pic: null,
      hold: null,
      type: null,
    };
    const boxed = !!st.background || st.grounds.length > 0 || !!st.frame || st.border.some((b) => b.w > 0) || st.shadows.length > 0;
    // (the room its box takes at each side: top, right, bottom, left)
    st.room = [0, 1, 2, 3].map((i) => (boxed ? st.pad[i] + st.border[i].w : 0));
    {
      const lined = words(cs.textDecorationLine || 'none').includes('underline');
      // 1 bold, 2 slanted, 4 an ink of its own, 8 no line under it (it stands in a box, and no line was asked for), 16 in a box
      st.tag = ((Math.round(parseFloat(cs.fontWeight)) || 400) >= 600 ? 1 : 0) | (cs.fontStyle && cs.fontStyle !== 'normal' ? 2 : 0)
        | (cs.color !== plain.color ? 4 : 0) | (boxed && !lined ? 8 : 0) | (boxed ? 16 : 0);
      // (and above those: how much room its box takes beside the word, left and right together, in tenths)
      st.tag |= Math.max(0, Math.min(4000, Math.round((st.room[1] + st.room[3]) * 10))) << 8;
    }
    return st;
  }
  // Everything a note is made of can be styled by itself. The note is laid before the style sheet as
  // the page it would be (`as_dom` in mark.rs: heads, paragraphs, lists, tables, links, marks, tags,
  // pictures) - once under the notebook's style sheet and once under none. Where the two differ, the
  // style sheet has said something of that element, and that is handed back: which items of the
  // note's layout the element is made of, the style made of it (for `styleBox` and the like), and
  // how its writing is to be: 1 bold, 2 slanted, 4 an ink of its own, 8 no line under it, 16 in a box,
  // 32 a block (its box is as wide as the note), 64 a line under it, 128 struck through, 256 not bold,
  // 512 not slanted, 1024 a picture or a film, 2048 a cell of a table, 4096 veiled (opacity, a filter),
  // 8192 not struck through, 16384 an entry of a list, 32768 not shown (display: none, visibility: hidden).
  // Selectors, cascade, variables, :nth-child, :not, :has - all of it is the browser's own doing.
  function noteDom(key, html) {
    const [tags, title, die, face, id, sheetTags = ''] = key.split('\u0001');
    const set = (el, attrs) => { for (const k in attrs) if (attrs[k] !== '') el.setAttribute(k, attrs[k]); };
    const build = (root) => {
      const sheet = document.createElement('div'), note = document.createElement('div');
      sheet.className = 'sheet';
      note.className = 'note';
      set(sheet, { 'data-tags': sheetTags, 'data-die': die, 'data-face': face });
      set(note, { 'data-tags': tags, 'data-title': title, 'data-die': die, 'data-face': face, id: 'n' + id });
      note.innerHTML = html;
      sheet.appendChild(note);
      root.appendChild(sheet);
      return [sheet, note];
    };
    const [sheet, note] = build(styleRoot), [psheet, pnote] = build(plainRoot);
    const els = [note, ...note.querySelectorAll('*')], twins = [pnote, ...pnote.querySelectorAll('*')];
    const snap = (list) => list.map((el) => { const c = getComputedStyle(el), o = {}; for (const k of WATCH) o[k] = c[k]; o.display = c.display; o.visibility = c.visibility; return o; });
    const plain = snap(twins), cs = snap(els), bare = cs.map((o) => ({ ...o }));
    // (and what each tag of the sheet and of the note adds: see `styleMade`)
    const sheetTagList = tagList(sheetTags), noteTagList = tagList(tags);
    for (const st of [''].concat(sheetTagList)) for (const nt of [''].concat(noteTagList)) {
      if (!st && !nt) continue;
      if (st) sheet.setAttribute('data-tag', st); else sheet.removeAttribute('data-tag');
      if (nt) note.setAttribute('data-tag', nt); else note.removeAttribute('data-tag');
      const t = snap(els);
      for (let i = 0; i < t.length; i++) for (const k in t[i]) if (t[i][k] !== bare[i][k]) cs[i][k] = t[i][k];
    }
    sheet.remove();
    psheet.remove();
    const index = new Map();
    els.forEach((el, i) => index.set(el, i));
    const out = [];
    const px = (v) => parseFloat(v) || 0;
    for (let i = 1; i < els.length; i++) {
      const el = els[i], c = cs[i], t = plain[i], p = index.get(el.parentElement);
      // (what it has from the element it lies in is said of that element, once)
      const own = (k) => c[k] !== t[k] && !(p !== undefined && cs[p][k] === c[k] && plain[p][k] === t[k]);
      // the items it is made of: its own, or those of what lies in it
      const said = el.hasAttribute('data-i') ? [el] : [...el.querySelectorAll('[data-i]')];
      const at = [];
      for (const e of said) for (const part of e.getAttribute('data-i').split(' ')) { const [a, b = a] = part.split('-').map(Number); if (a >= 0 && b >= a) at.push([a, b]); }
      if (!at.length) continue;
      at.sort((x, y) => x[0] - y[0]);
      const runs = [];
      for (const r of at) { const l = runs[runs.length - 1]; if (l && r[0] <= l[1] + 1) l[1] = Math.max(l[1], r[1]); else runs.push([r[0], r[1]]); }
      const replaced = /^(IMG|VIDEO|AUDIO)$/.test(el.tagName) || el.matches('.frame,.widget');
      const side = (s) => ({ w: c['border' + s + 'Style'] === 'none' || c['border' + s + 'Style'] === 'hidden' ? 0 : px(c['border' + s + 'Width']), style: c['border' + s + 'Style'], color: c['border' + s + 'Color'] });
      const st = {
        color: packed(c.color, ink()),
        background: packed(c.backgroundColor, 0) & 255 ? c.backgroundColor : null,
        grounds: groundsOf(c),
        frame: frameOf(c),
        opacity: Math.max(0, Math.min(1, parseFloat(c.opacity))),
        filter: c.filter && c.filter !== 'none' ? c.filter : null,
        blend: c.mixBlendMode && c.mixBlendMode !== 'normal' ? c.mixBlendMode : null,
        backdrop: null,
        radius: px(c.borderTopLeftRadius),
        pad: [px(c.paddingTop), px(c.paddingRight), px(c.paddingBottom), px(c.paddingLeft)],
        border: ['Top', 'Right', 'Bottom', 'Left'].map(side),
        shadows: shadows(c.boxShadow),
        pic: null,
        hold: null,
        type: null,
      };
      const boxed = !!st.background || st.grounds.length > 0 || !!st.frame || st.border.some((b) => b.w > 0) || st.shadows.length > 0;
      st.room = [0, 1, 2, 3].map((n) => (boxed || replaced ? st.pad[n] + st.border[n].w : 0));
      const heavy = (v) => (Math.round(parseFloat(v)) || 400) >= 600, slant = (v) => !!v && v !== 'normal';
      const lines = (v) => words(v || 'none'), had = lines(t.textDecorationLine), has = lines(c.textDecorationLine);
      const block = !/^(inline|contents|none|ruby)/.test(c.display);
      const weight = own('fontWeight'), style = own('fontStyle'), gone = (o) => o.display === 'none' || o.visibility === 'hidden' || o.visibility === 'collapse';
      const how = (weight && heavy(c.fontWeight) && !heavy(t.fontWeight) ? 1 : 0) | (style && slant(c.fontStyle) && !slant(t.fontStyle) ? 2 : 0)
        | (own('color') ? 4 : 0) | (had.includes('underline') && !has.includes('underline') ? 8 : 0) | (boxed ? 16 : 0)
        | (block ? 32 : 0) | (has.includes('underline') && !had.includes('underline') ? 64 : 0) | (has.includes('line-through') && !had.includes('line-through') ? 128 : 0)
        | (weight && !heavy(c.fontWeight) && heavy(t.fontWeight) ? 256 : 0) | (style && !slant(c.fontStyle) && slant(t.fontStyle) ? 512 : 0)
        | (replaced ? 1024 : 0) | (c.display === 'table-cell' ? 2048 : 0) | (st.opacity < 1 || st.filter || st.blend ? 4096 : 0)
        | (had.includes('line-through') && !has.includes('line-through') ? 8192 : 0) | (el.tagName === 'LI' ? 16384 : 0)
        | (gone(c) && !gone(t) ? 32768 : 0);
      // (a picture is cut to its corners and keeps room around it, box or none)
      if (!(how & ~(32 | 2048 | 1024 | 16384)) && !(replaced && (st.radius > 0 || st.room.some((r) => r > 0)))) continue;
      // (one style for all that look alike: the list of them does not grow with every word that is written)
      const sig = 'dom\u0001' + [st.color, c.backgroundColor, c.backgroundImage, c.backgroundSize, c.backgroundPosition, c.backgroundRepeat, c.borderImageSource, st.opacity, st.filter, st.blend, st.radius, st.pad, c.boxShadow,
        st.border.map((b) => [b.w, b.style, b.color])].join('\u0002');
      let h = styleIds.get(sig);
      if (h === undefined) { h = styleList.push(st) - 1; styleIds.set(sig, h); }
      for (const [a, b] of runs) out.push(a, b, h, how);
    }
    return out;
  }
  // What the style sheet makes of the pieces of a note as far as they take room: the note, written
  // out as for `noteDom`, is laid before it, and of every piece that has a size of its own for its
  // writing, or room around it - margin, padding, the width of a border -, thirteen numbers are said
  // for each run of its items: which piece it is; the first and the last item of the run; what it is
  // (1 a line of the note - a head, a paragraph, an entry of a list, a line of code, a cell -, 2 a
  // picture, a film, a page, 4 a cell of a table); how many times as large its writing is as the
  // note's own would be there; the room above it, to its right, beneath it and to its left; and the
  // same four of what it lies in - a list, a quote, a table, a piece of code -, above its first line
  // only and beneath its last. Room is what the style sheet adds to what the notebook gives by
  // itself; a size is the size: `h2 { font-size: 30px }` is thirty of the note's sixteen.
  // (Words in a line have room beside them only, as on a page. A picture's padding and its border
  // are painted into the room the picture has - see `paint_pieces` in view.rs -: of it, only the
  // margin is said. A note is laid out with what is said here: see `rooms_of` in mark.rs.)
  // (Asked about where nothing is laid out: what a style sheet says of a size and of room is known
  // without it, and a note of many words is not set in lines for nothing - twice, and once more for
  // every tag. So a length that is a share of something, or left to the browser, stays what it is
  // called, and counts as none.)
  const asides = new Map();
  function aside(root) {
    let el = asides.get(root);
    if (!el) {
      el = document.createElement('div');
      el.style.cssText = 'display:none!important';
      root.appendChild(el);
      asides.set(root, el);
    }
    return el;
  }
  function noteRooms(key, html) {
    const [tags, title, die, face, id, sheetTags = ''] = key.split('\u0001');
    const set = (el, attrs) => { for (const k in attrs) if (attrs[k] !== '') el.setAttribute(k, attrs[k]); };
    const build = (root) => {
      const sheet = document.createElement('div'), note = document.createElement('div');
      sheet.className = 'sheet';
      note.className = 'note';
      set(sheet, { 'data-tags': sheetTags, 'data-die': die, 'data-face': face });
      set(note, { 'data-tags': tags, 'data-title': title, 'data-die': die, 'data-face': face, id: 'n' + id });
      note.innerHTML = html;
      sheet.appendChild(note);
      aside(root).appendChild(sheet);
      return [sheet, note];
    };
    const [sheet, note] = build(styleRoot);
    // (no rule gives a piece of it a size or room: there is nothing to measure)
    if (untouched(sheet, note, tagList(sheetTags), tagList(tags))) { sheet.remove(); return []; }
    const [psheet, pnote] = build(plainRoot);
    const els = [note, ...note.querySelectorAll('*')], twins = [pnote, ...pnote.querySelectorAll('*')];
    const SIDES = ['Top', 'Right', 'Bottom', 'Left'];
    // (a share of what it lies in is no length to go by here)
    const px = (v) => (/%\s*$/.test(v) ? 0 : parseFloat(v) || 0);
    const read = (el) => {
      const c = getComputedStyle(el), o = { size: px(c.fontSize) || 16, cell: c.display === 'table-cell' ? 1 : 0 };
      for (let n = 0; n < 4; n++) {
        const s = SIDES[n], line = c['border' + s + 'Style'];
        o['m' + n] = px(c['margin' + s]);
        o['p' + n] = px(c['padding' + s]) + (line === 'none' || line === 'hidden' ? 0 : px(c['border' + s + 'Width']));
      }
      return o;
    };
    const sheetTagList = tagList(sheetTags), noteTagList = tagList(tags);
    // (only the pieces a rule means are measured: the others are as their twins are - see `meant`)
    const need = meant(sheet, note, els, sheetTagList, noteTagList);
    const SAME = { size: 16, cell: 0, m0: 0, m1: 0, m2: 0, m3: 0, p0: 0, p1: 0, p2: 0, p3: 0 };
    const snap = (list) => list.map((el, i) => (!need || need[i] ? read(el) : SAME));
    const plain = snap(twins), cs = snap(els), bare = cs.map((o) => ({ ...o }));
    // (and what each tag of the sheet and of the note adds: see `styleMade`)
    for (const st of [''].concat(sheetTagList)) for (const nt of [''].concat(noteTagList)) {
      if (!st && !nt) continue;
      if (st) sheet.setAttribute('data-tag', st); else sheet.removeAttribute('data-tag');
      if (nt) note.setAttribute('data-tag', nt); else note.removeAttribute('data-tag');
      const t = snap(els);
      for (let i = 0; i < t.length; i++) for (const k in t[i]) if (t[i][k] !== bare[i][k]) cs[i][k] = t[i][k];
    }
    sheet.remove();
    psheet.remove();
    const index = new Map();
    els.forEach((el, i) => index.set(el, i));
    // (the size of the whole note is the note's own affair: see `face_of` in app.rs)
    const whole = cs[0].size / plain[0].size || 1;
    const size = (i) => cs[i].size / plain[i].size / whole;
    const more = (i, n, what) => cs[i][what + n] - plain[i][what + n];
    const out = [];
    let no = 0;
    for (let i = 1; i < els.length; i++) {
      const el = els[i];
      if (!el.hasAttribute('data-i')) continue;
      // a line of the note lies in nothing that is itself made of items
      let line = true;
      for (let a = el.parentElement; a && a !== note; a = a.parentElement) if (a.hasAttribute('data-i')) { line = false; break; }
      const replaced = /^(IMG|VIDEO|AUDIO)$/.test(el.tagName) || el.matches('.frame,.widget');
      const own = [0, 0, 0, 0], around = [0, 0, 0, 0];
      let sz = size(i);
      if (replaced) {
        for (let n = 0; n < 4; n++) own[n] = more(i, n, 'm');
        sz = 1;
      } else if (line) {
        for (let n = 0; n < 4; n++) own[n] = more(i, n, 'm') + more(i, n, 'p');
        let first = true, last = true;
        for (let a = el.parentElement, child = el; a && a !== note; child = a, a = a.parentElement) {
          const j = index.get(a);
          first = first && a.firstElementChild === child;
          last = last && a.lastElementChild === child;
          for (let n = 0; n < 4; n++) if (n === 1 || n === 3 || (n === 0 ? first : last)) around[n] += more(j, n, 'm') + more(j, n, 'p');
        }
      } else {
        own[1] = more(i, 1, 'm') + more(i, 1, 'p');
        own[3] = more(i, 3, 'm') + more(i, 3, 'p');
        // (words as large as those around them have no size of their own)
        const p = index.get(el.parentElement);
        if (p !== undefined && Math.abs(size(p) - sz) < 0.002 && !own[1] && !own[3]) continue;
      }
      if (Math.abs(sz - 1) < 0.002 && !own.some((v) => Math.abs(v) > 0.01) && !around.some((v) => Math.abs(v) > 0.01)) {
        // (but words that are as large as the note, in a line that is not, are to be told so)
        const p = index.get(el.parentElement);
        if (line || replaced || p === undefined || Math.abs(size(p) - 1) < 0.002) continue;
      }
      no++;
      const what = (replaced ? 2 : line ? 1 : 0) | (cs[i].cell ? 4 : 0);
      for (const part of el.getAttribute('data-i').split(' ')) {
        const [a, b = a] = part.split('-').map(Number);
        if (a >= 0 && b >= a) out.push(no, a, b, what, sz, own[0], own[1], own[2], own[3], around[0], around[1], around[2], around[3]);
      }
    }
    return out;
  }
  function styleFor(key) {
    let h = styleIds.get(key);
    if (h !== undefined) return h;
    if (/\u0001(tag|img|video)$/.test(key)) {
      const st = innerMade(key);
      h = st ? styleList.push(st) - 1 : 0;
      styleIds.set(key, h);
      return h;
    }
    // (a style sheet that names no note by what only that note has makes notes with the same tags,
    // on sheets with the same tags, alike: it is asked once for all of them. Not where the look
    // moves, or is a picture the browser paints: those are kept for each note by itself.)
    let alike = null;
    if (!names.own) {
      const k = key.split('\u0001');
      k[1] = k[2] = k[3] = k[4] = '';
      alike = 'alike\u0001' + k.join('\u0001');
      h = styleIds.get(alike);
      if (h !== undefined) { styleIds.set(key, h); return h; }
      // (a look the browser paints a picture of: the look is the same, the pictures are each note's own)
      const twin = styleIds.get('twin' + alike);
      if (twin !== undefined) {
        h = styleList.push({ ...styleList[twin], hold: { shown: null, pics: new Map() } }) - 1;
        styleIds.set(key, h);
        return h;
      }
    }
    const kept = [];
    const made = styleMade(key, (i, sheetAttrs, noteAttrs) => read(styleRoot, sheetAttrs, noteAttrs, kept));
    h = made.st ? styleList.push(made.st) - 1 : 0;
    if (alike && !made.moves) styleIds.set((made.st && made.st.pic ? 'twin' : '') + alike, h);
    if (made.moves && h) {
      const L = { kept, h, sig: signature(made.st), used: true };
      hold(L);
      live.set(key, L);
      liveByNumber.set(h, L);
      watch();
    } else {
      for (const p of kept) p.sheet.remove();
    }
    styleIds.set(key, h);
    return h;
  }
  // What lies behind and around a note, in the transform the note is painted in.
  function styleBox(st, x, y, w, h) {
    const [bt, br, bb, bl] = st.border;
    const l = x - st.pad[3] - bl.w, t = y - st.pad[0] - bt.w, r = x + w + st.pad[1] + br.w, b = y + h + st.pad[2] + bb.w;
    // (each corner as round as it is said to be, and no rounder than the box allows)
    const most = Math.min((r - l) / 2, (b - t) / 2);
    const radii = (st.radii || [st.radius, st.radius, st.radius, st.radius]).map((v) => Math.min(v, most));
    const radius = Math.max(...radii);
    const round = (grow) => radii.map((v) => (v > 0 ? Math.max(0, v + grow) : 0));
    const box = (grow) => {
      ctx.beginPath();
      if (ctx.roundRect && radius > 0) ctx.roundRect(l - grow, t - grow, r - l + 2 * grow, b - t + 2 * grow, round(grow));
      else ctx.rect(l - grow, t - grow, r - l + 2 * grow, b - t + 2 * grow);
    };
    if (st.backdrop) {
      // what lies behind the box, seen through a filter: that part of the paper, painted onto itself
      const m = ctx.getTransform(), k = Math.sqrt(Math.abs(m.a * m.d - m.b * m.c));
      const xs = [l, r, l, r].map((x, i) => m.a * x + m.c * (i < 2 ? t : b) + m.e), ys = [l, r, l, r].map((x, i) => m.b * x + m.d * (i < 2 ? t : b) + m.f);
      const room = 3 * Math.max(0, ...(st.backdrop.match(/blur\((-?[\d.]+)px\)/g) || []).map((v) => parseFloat(v.slice(5)) * k)) + 2;
      const x0 = Math.max(0, Math.floor(Math.min(...xs) - room)), y0 = Math.max(0, Math.floor(Math.min(...ys) - room));
      const x1 = Math.min(ctx.canvas.width, Math.ceil(Math.max(...xs) + room)), y1 = Math.min(ctx.canvas.height, Math.ceil(Math.max(...ys) + room));
      if (x1 > x0 && y1 > y0) {
        ctx.save();
        box(0);
        ctx.clip();
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        // (its lengths are the note's: as large as the note is seen)
        ctx.filter = st.backdrop.replace(/(-?(?:\d+\.?\d*|\.\d+))px/g, (_, n) => (+n * k) + 'px');
        try { ctx.drawImage(ctx.canvas, x0, y0, x1 - x0, y1 - y0, x0, y0, x1 - x0, y1 - y0); } catch (_) { /* then it is seen as it is */ }
        ctx.restore();
      }
    }
    ctx.save();
    ctx.globalAlpha *= st.opacity;
    if (st.filter) ctx.filter = st.filter;
    if (st.blend) ctx.globalCompositeOperation = st.blend;
    // shadows fall outside the box only; a canvas measures them in its own pixels
    const pic = st.pic ? pictured(st, r - l, b - t) : null;
    if (pic) {
      // the browser's own picture of the box: everything at once
      const kx = (r - l) / pic.w, ky = (b - t) / pic.h;
      try { ctx.drawImage(pic.img, l - pic.margin * kx, t - pic.margin * ky, pic.W * kx, pic.H * ky); } catch (_) { /* then it is not there */ }
      ctx.restore();
      return;
    }
    const m = ctx.getTransform(), scale = Math.sqrt(Math.abs(m.a * m.d - m.b * m.c));
    for (const sh of st.shadows.slice().reverse()) {
      ctx.save();
      ctx.beginPath();
      ctx.rect(l - 1e5, t - 1e5, 2e5, 2e5);
      if (ctx.roundRect && radius > 0) ctx.roundRect(l, t, r - l, b - t, round(0)); else ctx.rect(l, t, r - l, b - t);
      ctx.clip('evenodd');
      ctx.shadowColor = sh.color;
      ctx.shadowBlur = sh.blur * scale;
      ctx.shadowOffsetX = sh.x * scale;
      ctx.shadowOffsetY = sh.y * scale;
      box(sh.spread);
      ctx.fillStyle = '#000';
      ctx.fill();
      ctx.restore();
    }
    if (st.background) { box(0); ctx.fillStyle = st.background; ctx.fill(); }
    if (st.grounds.length) grounds(st, box, l, t, r, b, l + bl.w, t + bt.w, r - br.w - l - bl.w, b - bb.w - t - bt.w);
    const dash = (b0) => ctx.setLineDash(b0.style === 'dashed' ? [b0.w * 3, b0.w * 2] : b0.style === 'dotted' ? [b0.w, b0.w] : []);
    if (st.frame) {
      // an image for a border: it stands where the lines would
      try { frame(st.frame, l, t, r, b, [bt.w, br.w, bb.w, bl.w]); } catch (_) { /* something a canvas will not paint */ }
    } else if (bt.w > 0 && [br, bb, bl].every((o) => o.w === bt.w && o.color === bt.color && o.style === bt.style)) {
      // the same all round: one line, round corners and all
      const k = bt.w / 2;
      ctx.beginPath();
      if (ctx.roundRect && radius > 0) ctx.roundRect(l + k, t + k, r - l - bt.w, b - t - bt.w, round(-k));
      else ctx.rect(l + k, t + k, r - l - bt.w, b - t - bt.w);
      ctx.lineWidth = bt.w;
      ctx.strokeStyle = bt.color;
      dash(bt);
      ctx.stroke();
    } else {
      const line = (b0, x0, y0, x1, y1) => {
        if (!(b0.w > 0)) return;
        ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x1, y1);
        ctx.lineWidth = b0.w; ctx.strokeStyle = b0.color; dash(b0); ctx.stroke();
      };
      line(bt, l, t + bt.w / 2, r, t + bt.w / 2);
      line(bb, l, b - bb.w / 2, r, b - bb.w / 2);
      line(bl, l + bl.w / 2, t, l + bl.w / 2, b);
      line(br, r - br.w / 2, t, r - br.w / 2, b);
    }
    ctx.restore();
  }

  // A file comes into the notebook: dropped, pasted or chosen.
  const LIMIT = 64 * 1024 * 1024;
  const chooser = document.createElement('input');
  chooser.type = 'file';
  chooser.multiple = true;
  chooser.addEventListener('change', () => { takeFiles([...chooser.files], -1, -1); chooser.value = ''; });
  const safeName = (name) => {
    const base = (name || 'file').replace(/[\u0000-\u001f"<>&()\[\]|#^\\/]+/g, '_').replace(/^\.+/, '').trim() || 'file';
    if (!attachments.has(base)) return base;
    const dot = base.lastIndexOf('.'), stem = dot > 0 ? base.slice(0, dot) : base, ext = dot > 0 ? base.slice(dot) : '';
    for (let i = 2; ; i++) if (!attachments.has(stem + '-' + i + ext)) return stem + '-' + i + ext;
  };
  const base64 = (bytes) => {
    let out = '';
    // 75 bytes make a line of 100 letters, as weave writes them
    for (let i = 0; i < bytes.length; i += 7500) {
      let bin = '';
      const chunk = bytes.subarray(i, i + 7500);
      for (let j = 0; j < chunk.length; j++) bin += String.fromCharCode(chunk[j]);
      out += (i ? '\n' : '') + btoa(bin).replace(/.{100}(?=.)/g, '$&\n');
    }
    return out;
  };
  // A note that is spoken: the microphone is recorded, and what was said is kept
  // in the page like any other file.
  let rec = null;
  async function record(on) {
    if (!on) { if (rec) rec.stop(); return; }
    if (rec) return;
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const r = rec = new MediaRecorder(stream);
      const said = [];
      r.ondataavailable = (e) => { if (e.data.size) said.push(e.data); };
      r.onstop = () => {
        rec = null;
        for (const t of stream.getTracks()) t.stop();
        ex.recording(0, now());
        const mime = (r.mimeType || 'audio/webm').split(';')[0];
        const ext = /ogg/.test(mime) ? 'ogg' : /mp4|aac/.test(mime) ? 'm4a' : 'weba';
        const d = new Date(), two = (n) => String(n).padStart(2, '0');
        const name = `spoken-${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}-${two(d.getHours())}${two(d.getMinutes())}${two(d.getSeconds())}.${ext}`;
        if (said.length) takeFiles([new File(said, name, { type: mime })], -1, -1);
      };
      r.start();
      ex.recording(1, now());
    } catch (_) { rec = null; ex.recording(2, now()); }
  }

  // A file becomes part of the page - and, until the page is saved, of the draft
  // the browser keeps. `text` is what it holds, in base64 (worked out if not given).
  function putFile(wish, mime, bytes, text) {
    const name = safeName(wish);
    const el = document.createElement('script');
    el.type = 'application/octet-stream';
    el.dataset.file = name;
    el.dataset.mime = (mime || '').replace(/[^\w.+\/-]/g, '');
    el.textContent = text || base64(bytes);
    $('wasm').before(el, '\n');
    keep(el);
    keepLoose(name, el.dataset.mime, bytes || unbase64(text)).then((kept) => { if (!kept) loose = true; });
    return name;
  }
  async function takeFiles(files, x, y) {
    let i = 0;
    for (const file of files) {
      const at = x < 0 ? [-1, -1] : [x + 14 * i, y + 22 * i];
      i++;
      if (file.size > LIMIT) { ex.attached(...put(file.name), ...at, 0, now()); continue; }
      let bytes;
      try { bytes = new Uint8Array(await file.arrayBuffer()); } catch (_) { continue; }
      ex.attached(...put(putFile(file.name, file.type, bytes)), ...at, 1, now());
    }
  }

  // What another program hands the notebook - on a phone, what is shared with it: words (with what
  // they are called, if they are called something), a link, files. Each becomes a note - a file one
  // that shows it, and the file travels inside the notebook; a file of plain words is its words - and
  // the notes are laid on a die of their own that holds nothing yet. Says how many notes it made.
  async function takeShared(things) {
    const words = [], shown = [], whole = [];
    const clean = (text) => text.replace(/[\u001e\u001f]/g, ' ');
    for (const th of [].concat(things || [])) {
      if (th instanceof Blob) {
        const name = String(th.name || 'file').split(/[\\/]/).pop() || 'file';
        if (th.size > LIMIT) { ex.attached(...put(name), -1, -1, 0, now()); continue; }
        let bytes;
        try { bytes = new Uint8Array(await th.arrayBuffer()); } catch (_) { continue; }
        if (/\.(md|markdown|txt)$/i.test(name) && bytes.length <= 1 << 20) whole.push(name + '\u001f' + clean(dec.decode(bytes)));
        else shown.push('![](' + putFile(name, th.type, bytes).replace(/ /g, '%20') + ')');
      } else if (th && typeof th.text === 'string' && th.text.trim()) {
        const text = th.text.trim(), title = String(th.title || '').replace(/\s+/g, ' ').trim();
        // (a link that is called something is written as such a link; other words get what they are called as a heading)
        if (!title || title === text) words.push(text);
        else if (/^https?:\/\/\S+$/.test(text)) words.push('[' + title.replace(/[\[\]]/g, ' ') + '](' + text + ')');
        else words.push('# ' + title + '\n\n' + text);
      }
    }
    // (words that come with one file are what is said about it: one note, the file under the words)
    const said = words.length === 1 && shown.length === 1 ? [words[0] + '\n\n' + shown[0]] : [...words, ...shown];
    const notes = [...said.map((text, i) => 'note-' + (i + 1) + '\u001f' + clean(text)), ...whole];
    if (notes.length) ex.shared(...put(notes.join('\u001e')), now());
    return notes.length;
  }

  // ---------------------------------------------------------------- Markdown, in and out

  // Files of Markdown become notes; the pictures and other files chosen with them
  // travel inside the notebook, and the notes are told what they are called there.
  // A packed folder (.zip) counts like the files in it.
  const importer = document.createElement('input');
  importer.type = 'file';
  importer.multiple = true;
  importer.addEventListener('change', () => { const files = [...importer.files]; importer.value = ''; if (files.length) importFiles(files); });
  const KINDS = { png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', webp: 'image/webp', svg: 'image/svg+xml', avif: 'image/avif', mp3: 'audio/mpeg', m4a: 'audio/mp4', ogg: 'audio/ogg', wav: 'audio/wav', weba: 'audio/webm', mp4: 'video/mp4', webm: 'video/webm', mov: 'video/quicktime', pdf: 'application/pdf', html: 'text/html', csv: 'text/csv' };
  async function importFiles(files) {
    const all = [];
    for (const f of files) {
      let bytes;
      try { bytes = new Uint8Array(await f.arrayBuffer()); } catch (_) { continue; }
      if (/\.zip$/i.test(f.name)) { try { all.push(...await unzip(bytes)); } catch (_) { /* not a pack that can be read */ } } else all.push({ name: f.webkitRelativePath || f.name, bytes });
    }
    const isNote = (n) => /\.(md|markdown|txt)$/i.test(n);
    const last = (p) => p.split(/[\\/]/).pop();
    const stemOf = (n) => last(n).replace(/\.(md|markdown|txt)$/i, '');
    const notes = all.filter((f) => isNote(f.name)).sort((a, b) => a.name.localeCompare(b.name));
    const names = new Map(), stems = new Set(notes.map((f) => stemOf(f.name).toLowerCase()));
    for (const f of all) {
      // (what a system keeps for itself in a folder is no part of the notes)
      if (isNote(f.name) || f.bytes.length > LIMIT || /(^|[\\/])[._]/.test(f.name)) continue;
      const dot = last(f.name).lastIndexOf('.');
      names.set(last(f.name).toLowerCase(), putFile(last(f.name), KINDS[last(f.name).slice(dot + 1).toLowerCase()] || '', f.bytes));
    }
    const kept = (k) => k.replace(/ /g, '%20');
    const texts = notes.map((f) => {
      let t = dec.decode(f.bytes);
      // a file shown the way other notebooks write it: ![[picture.png]]
      t = t.replace(/!\[\[([^\]|\n]+)(?:\|([^\]\n]*))?\]\]/g, (m, file, alt) => {
        const k = names.get(last(file.trim()).toLowerCase());
        return k ? '![' + (alt || '') + '](' + kept(k) + ')' : m;
      });
      // a link to a file that came along, or to another of the notes
      t = t.replace(/(!?)\[([^\]\n]*)\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g, (m, bang, label, href) => {
        if (/^[a-z][a-z0-9+.-]*:/i.test(href) || href[0] === '#') return m;
        let path = href;
        try { path = decodeURIComponent(href); } catch (_) { /* as it is written */ }
        const file = last(path.split('#')[0]), k = names.get(file.toLowerCase());
        if (k) return bang + '[' + label + '](' + kept(k) + ')';
        if (!bang && isNote(file) && stems.has(stemOf(file).toLowerCase())) return '[[' + stemOf(file) + (label && label !== stemOf(file) ? '|' + label : '') + ']]';
        return m;
      });
      return f.name + '\u001f' + t.replace(/[\u001e\u001f]/g, ' ');
    });
    ex.import_notes(...put(texts.join('\u001e')), now());
  }

  // Many files as one: packed the plain way (nothing is pressed, so that anything
  // can read it), and read back - pressed or not.
  const crcTable = (() => {
    const t = new Uint32Array(256);
    for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; }
    return t;
  })();
  const crc32 = (b) => { let c = ~0; for (let i = 0; i < b.length; i++) c = crcTable[(c ^ b[i]) & 255] ^ (c >>> 8); return ~c >>> 0; };
  function zip(files) {
    const local = [], central = [];
    const d = new Date(), time = (d.getHours() << 11) | (d.getMinutes() << 5) | (d.getSeconds() >> 1), date = ((d.getFullYear() - 1980) << 9) | ((d.getMonth() + 1) << 5) | d.getDate();
    let at = 0;
    for (const f of files) {
      const name = enc.encode(f.name), crc = crc32(f.bytes), n = f.bytes.length;
      const h = new DataView(new ArrayBuffer(30));
      [[0, 0x04034b50, 4], [4, 20, 2], [6, 0x800, 2], [10, time, 2], [12, date, 2], [14, crc, 4], [18, n, 4], [22, n, 4], [26, name.length, 2]].forEach(([o, v, s]) => (s === 4 ? h.setUint32(o, v, true) : h.setUint16(o, v, true)));
      local.push(new Uint8Array(h.buffer), name, f.bytes);
      const c = new DataView(new ArrayBuffer(46));
      [[0, 0x02014b50, 4], [4, 20, 2], [6, 20, 2], [8, 0x800, 2], [12, time, 2], [14, date, 2], [16, crc, 4], [20, n, 4], [24, n, 4], [28, name.length, 2], [42, at, 4]].forEach(([o, v, s]) => (s === 4 ? c.setUint32(o, v, true) : c.setUint16(o, v, true)));
      central.push(new Uint8Array(c.buffer), name);
      at += 30 + name.length + n;
    }
    const e = new DataView(new ArrayBuffer(22));
    [[0, 0x06054b50, 4], [8, files.length, 2], [10, files.length, 2], [12, central.reduce((s, p) => s + p.length, 0), 4], [16, at, 4]].forEach(([o, v, s]) => (s === 4 ? e.setUint32(o, v, true) : e.setUint16(o, v, true)));
    return new Blob([...local, ...central, new Uint8Array(e.buffer)], { type: 'application/zip' });
  }
  async function unzip(b) {
    const v = new DataView(b.buffer, b.byteOffset, b.byteLength);
    let e = b.length - 22;
    while (e >= 0 && v.getUint32(e, true) !== 0x06054b50) e--;
    if (e < 0) throw new Error('no pack');
    const out = [];
    let at = v.getUint32(e + 16, true);
    for (let i = v.getUint16(e + 10, true); i > 0 && v.getUint32(at, true) === 0x02014b50; i--) {
      const how = v.getUint16(at + 10, true), size = v.getUint32(at + 20, true), nameLen = v.getUint16(at + 28, true), from = v.getUint32(at + 42, true);
      const name = dec.decode(b.subarray(at + 46, at + 46 + nameLen));
      at += 46 + nameLen + v.getUint16(at + 30, true) + v.getUint16(at + 32, true);
      if (name.endsWith('/')) continue;
      const start = from + 30 + v.getUint16(from + 26, true) + v.getUint16(from + 28, true);
      const raw = b.subarray(start, start + size);
      const bytes = how === 0 ? raw : how === 8 ? new Uint8Array(await through(raw, new DecompressionStream('deflate-raw'))) : null;
      if (bytes) out.push({ name, bytes });
    }
    return out;
  }

  // ---------------------------------------------------------------- the words beside the picture

  // Everything is painted: to a screen reader, to the browser's own search, its translation
  // and its voice, a canvas is one picture without a word. So the sheet in view is kept as
  // words as well - every note an article that lies where the note is painted, its letters
  // unseen; the buttons as buttons; what the notebook says as a notice. Nothing of it takes
  // a click from the hand (the paper below does), but what reads the page finds it all, and
  // may follow a link, tick a box and press a button there.
  const mirror = (() => {
    const root = $('mirror');
    if (!root) return { due() {}, now() {}, state: () => null };
    const sheet = document.createElement('main'), bar = document.createElement('nav'), says = document.createElement('div');
    says.setAttribute('role', 'status');
    says.setAttribute('aria-live', 'polite');
    root.append(sheet, bar, says);
    const card = document.createElement('article');
    const notes = new Map();
    let timer = 0, first = 0, lastFrame = 0, last = '', buttons = [], labels = '';
    // (words that are no longer what was put there: somebody has translated the page)
    const translated = () => /\btranslated-(ltr|rtl)\b/.test(document.documentElement.className)
      || [...notes.values()].some((el) => el.textContent !== el.said);
    function refresh() {
      if (!ex) return;
      const n = ex.mirror(), json = str(ex.out_ptr(), n);
      // (translated words are shown, over the note they are of: unseen they would help nobody)
      root.classList.toggle('shown', translated());
      root.classList.toggle('night', night);
      if (json === last) return;
      last = json;
      const m = JSON.parse(json);
      root.lang = m.lang;
      root.dir = m.rtl ? 'rtl' : 'ltr';
      sheet.setAttribute('aria-label', m.sheet || '');
      const seen = new Set();
      let prev = null;
      for (const note of m.notes) {
        let el = notes.get(note.id);
        if (!el) {
          el = document.createElement('article');
          el.dataset.id = note.id;
          notes.set(note.id, el);
        }
        if (el.html !== note.html) {
          el.innerHTML = note.html;
          el.html = note.html;
          el.said = el.textContent;
        }
        el.style.width = note.w + 'px';
        el.style.transform = 'matrix(' + note.m.join(',') + ')';
        if (note.edit) el.setAttribute('aria-current', 'true'); else el.removeAttribute('aria-current');
        // (in the order they are read in)
        const at = prev ? prev.nextSibling : sheet.firstChild;
        if (at !== el) sheet.insertBefore(el, at);
        prev = el;
        seen.add(note.id);
      }
      for (const [id, el] of notes) if (!seen.has(id)) { el.remove(); notes.delete(id); }
      // (a card that is gone through: what it asks and, once shown, what it answers)
      if (m.card) {
        card.textContent = '';
        for (const line of m.card.split('\n')) { const q = document.createElement('p'); q.dir = 'auto'; q.textContent = line; card.append(q); }
        if (!card.parentNode) sheet.append(card);
      } else card.remove();
      // the buttons: made anew only when they say something else
      const said = m.buttons.map((b) => b.label).join('\n');
      if (said !== labels) {
        labels = said;
        bar.textContent = '';
        buttons = m.buttons.map((b) => {
          const el = document.createElement('button');
          el.type = 'button';
          el.tabIndex = -1;
          el.textContent = b.label;
          bar.append(el);
          return el;
        });
      }
      m.buttons.forEach((b, i) => {
        const el = buttons[i];
        el.style.cssText = 'left:' + b.x + 'px;top:' + b.y + 'px;width:' + b.w + 'px;height:' + b.h + 'px';
        el.setAttribute('aria-pressed', b.on ? 'true' : 'false');
        // (and what it does, where the notebook has a word for that)
        if (b.tell) el.setAttribute('aria-description', b.tell); else el.removeAttribute('aria-description');
        el.at = [b.x + b.w / 2, b.y + b.h / 2];
      });
      if (says.textContent !== m.toast) says.textContent = m.toast;
    }
    function tick() {
      timer = 0;
      const t = performance.now();
      // (while the view is on the move the words wait - but not for ever)
      if (t - lastFrame < 140 && t - first < 900) { timer = setTimeout(tick, 160); return; }
      first = 0;
      refresh();
    }
    // What reads the page presses with a click that no hand made.
    root.addEventListener('click', (e) => {
      const t = e.target.closest ? e.target : e.target.parentElement;
      const btn = t.closest('button'), link = t.closest('[data-go]'), box = t.closest('[data-box]'), note = t.closest('article');
      e.preventDefault();
      if (btn && btn.at) {
        ex.pointer(0, 77, btn.at[0], btn.at[1], 0.5, 0, 0, 0, now(), 0);
        ex.pointer(2, 77, btn.at[0], btn.at[1], 0, 0, 0, 0, now(), 0);
      } else if (box && note) ex.mirror_box(+note.dataset.id, +box.dataset.box, now());
      else if (link && note) ex.mirror_go(...put(link.dataset.go), +note.dataset.id, now());
      schedule();
    });
    return {
      due() {
        lastFrame = performance.now();
        if (!first) first = lastFrame;
        if (!timer) timer = setTimeout(tick, 160);
      },
      now: refresh,
      state: () => ({ notes: notes.size, buttons: buttons.length, shown: root.classList.contains('shown'), says: says.textContent, sheet: sheet.getAttribute('aria-label') }),
    };
  })();

  function schedule() {
    if (!raf) raf = requestAnimationFrame(() => { raf = 0; ex.frame(now()); mirror.due(); });
  }

  function resize(first) {
    dpr = Math.min(window.devicePixelRatio || 1, 3);
    const w = Math.max(window.innerWidth, 50), h = Math.max(window.innerHeight, 50);
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.textAlign = 'left';
    font = null;
    dir = null;
    if (first) ex.init(w, h); else ex.resize(w, h);
  }

  // ---------------------------------------------------------------- the page, in pieces

  const parts = () => [...document.body.querySelectorAll(':scope > script')];
  const sources = {};
  for (const el of parts()) {
    if (el.dataset.src) sources[el.dataset.src] = el.textContent;
    if (el.dataset.file) keep(el);
  }

  function exportStore(stamp) {
    const n = ex.export(...put(stamp));
    return str(ex.out_ptr(), n);
  }

  // The whole page as text. Every piece is written back exactly as it was read,
  // except the notes - and those too, unless something has changed.
  function serialize(stamp) {
    const fresh = ex.touched() ? exportStore(stamp) : null;
    return { html: page(fresh, true), store: fresh };
  }
  // The pieces of the page that are written out, with these notes (null: those of
  // the file); `whole`: with its earlier versions.
  function pieces(fresh, whole) {
    // a file that no note shows any more is not written out again
    const shown = (name) => fresh === null || fresh.includes('](' + name.replace(/ /g, '%20') + ')') || fresh.includes('](' + name + ')') || fresh.includes('](' + encodeURI(name) + ')');
    return parts().filter((el) => (!el.dataset.file || shown(el.dataset.file)) && (whole || !el.dataset.version));
  }
  const piece = (el, text) => {
    let attrs = '';
    for (const a of ['type', 'id', 'data-src', 'data-file', 'data-mime', 'data-version', 'data-z']) if (el.hasAttribute(a)) attrs += ' ' + a + '="' + el.getAttribute(a) + '"';
    return '<script' + attrs + '>' + text + '</scr' + 'ipt>';
  };
  const bound = (list) => sources['web/shell.html'].replace('{{parts}}', () => list.join('\n'));
  function page(fresh, whole) {
    return bound(pieces(fresh, whole).map((el) => piece(el, el === storeEl && fresh !== null ? fresh : el.textContent)));
  }

  // ---------------------------------------------------------------- the lock

  // A notebook under lock is saved in cipher: its notes, its earlier versions and
  // the files it carries are one sealed piece (AES-GCM, under a key made from the
  // password with PBKDF2). The program and its source stay as they are: they are
  // no secret. In the open page everything is as in any notebook; only what is
  // written out - the file, the draft - is sealed.
  let lock = null;   // the password, the salt it is stirred with, and the key the two make
  const ROUNDS = 600000;
  const flat = (bytes) => base64(bytes).replace(/\n/g, '');
  async function keyFor(pass, salt) {
    const raw = await crypto.subtle.importKey('raw', enc.encode(pass), 'PBKDF2', false, ['deriveKey']);
    return crypto.subtle.deriveKey({ name: 'PBKDF2', salt, iterations: ROUNDS, hash: 'SHA-256' }, raw, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  }
  async function seal(bytes) {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const c = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, lock.key, bytes));
    const out = new Uint8Array(12 + c.length);
    out.set(iv);
    out.set(c, 12);
    return out;
  }
  const unseal = async (bytes, key) => new Uint8Array(await crypto.subtle.decrypt({ name: 'AES-GCM', iv: bytes.subarray(0, 12) }, key, bytes.subarray(12)));
  // What is sealed: a list of what follows (how long each piece is), and the pieces.
  function pack(store, versions, files) {
    const text = enc.encode(store);
    const head = enc.encode(JSON.stringify({ store: text.length, versions: versions.map((v) => ({ id: v.id, z: v.z, len: v.bytes.length })), files: files.map((f) => ({ name: f.name, mime: f.mime, len: f.bytes.length })) }));
    const all = [text, ...versions.map((v) => v.bytes), ...files.map((f) => f.bytes)];
    const out = new Uint8Array(4 + head.length + all.reduce((n, b) => n + b.length, 0));
    new DataView(out.buffer).setUint32(0, head.length);
    out.set(head, 4);
    let at = 4 + head.length;
    for (const b of all) { out.set(b, at); at += b.length; }
    return out;
  }
  function unpack(plain) {
    const n = new DataView(plain.buffer, plain.byteOffset, plain.byteLength).getUint32(0);
    const head = JSON.parse(dec.decode(plain.subarray(4, 4 + n)));
    let at = 4 + n;
    const cut = (len) => plain.subarray(at, at += len);
    return { store: dec.decode(cut(head.store)), versions: head.versions.map((v) => ({ id: v.id, z: v.z, bytes: cut(v.len) })), files: head.files.map((f) => ({ name: f.name, mime: f.mime, bytes: cut(f.len) })) };
  }
  // What stands in place of the notes in a locked file - or null, for notes in the clear.
  const stubOf = (text) => { try { const j = JSON.parse(text); return j && j.locked ? j : null; } catch (_) { return null; } };
  async function lockedPage(fresh, whole) {
    const els = pieces(fresh, whole);
    const store = fresh !== null ? fresh : storeEl.textContent;
    const sealed = await seal(pack(store,
      els.filter((el) => el.dataset.version).map((el) => ({ id: el.dataset.version, z: el.dataset.z || '0', bytes: unbase64(el.textContent) })),
      els.filter((el) => el.dataset.file).map((el) => ({ name: el.dataset.file, mime: el.dataset.mime || '', bytes: unbase64(el.textContent) }))));
    // (which state of the notebook this is can be seen without the key: that is no secret)
    let stamp = '';
    try { stamp = JSON.parse(store).stamp || ''; } catch (_) { /* notes without a stamp */ }
    // (nor is the notebook's name for links: other notebooks find it by that)
    let id = '';
    try { id = JSON.parse(store).id || ''; } catch (_) { /* notes without one */ }
    const stub = JSON.stringify({ locked: 1, stamp, ...(id ? { id } : {}), salt: flat(lock.salt), rounds: ROUNDS });
    return bound(els.filter((el) => !el.dataset.version && !el.dataset.file).map((el) => (el === storeEl ? piece(el, stub) + '\n<script type="application/octet-stream" id="vault">' + base64(sealed) + '</scr' + 'ipt>' : piece(el, el.textContent))));
  }
  // Ask for a password: once to open something, twice to set one (nothing, twice: no lock).
  function askPassword(twice, wrong, mayCancel) {
    // (first the question, then where the answer lies: it lies somewhere new each time)
    const said = ex.lock_words();
    const words = str(ex.out_ptr(), said).split('\n');
    return new Promise((res) => {
      const box = document.createElement('form');
      box.id = 'lock';
      box.style.cssText = 'position:fixed;inset:0;z-index:9;display:flex;flex-direction:column;gap:10px;align-items:center;justify-content:center;background:rgba(11,15,30,.92);font:17px Georgia,serif;color:#f5edda';
      const field = (hint) => {
        const i = document.createElement('input');
        i.type = 'password';
        i.placeholder = hint;
        i.setAttribute('aria-label', hint);
        i.autocomplete = twice ? 'new-password' : 'current-password';
        i.style.cssText = 'font:inherit;padding:8px 12px;width:16em;max-width:80vw;border:1px solid #f5edda;border-radius:6px;background:#f1e9d6;color:#1d2545;text-align:center';
        box.append(i);
        return i;
      };
      const a = field(words[0]), b = twice ? field(words[1]) : null;
      const note = document.createElement('div');
      note.style.minHeight = '1.4em';
      note.textContent = wrong ? words[2] : '';
      const row = document.createElement('div');
      const button = (label, type) => {
        const k = document.createElement('button');
        k.type = type;
        k.textContent = label;
        k.style.cssText = 'font:inherit;margin:0 4px;padding:6px 16px;border:1px solid #f5edda;border-radius:6px;background:transparent;color:inherit;cursor:pointer';
        row.append(k);
        return k;
      };
      button(twice ? words[3] : '→', 'submit');
      const done = (v) => { box.remove(); res(v); };
      if (mayCancel) button('×', 'button').addEventListener('click', () => done(null));
      box.append(note, row);
      box.addEventListener('submit', (e) => {
        e.preventDefault();
        if (b && a.value !== b.value) { note.textContent = words[1]; b.value = ''; b.focus(); return; }
        done(a.value);
      });
      // (what is typed here is for here alone)
      box.addEventListener('keydown', (e) => { e.stopPropagation(); if (e.key === 'Escape' && mayCancel) done(null); });
      // (the tap that asked for this is followed by a click at the same place - where a
      // button of this box may now lie: that click is not meant for it)
      const born = performance.now();
      box.addEventListener('click', (e) => { if (performance.now() - born < 450) { e.preventDefault(); e.stopPropagation(); } }, true);
      document.body.append(box);
      a.focus();
    });
  }
  // Open what was sealed under this salt: with the password in use, if it fits, or
  // with one that is asked for until it does (or the asking is given up).
  // (`unasked`: with the password in use or not at all)
  async function unlockWith(salt, sealed, mayCancel, unasked) {
    const attempt = async (pass) => {
      const key = await keyFor(pass, salt);
      try { return { pass, salt, key, plain: await unseal(sealed, key) }; } catch (_) { return null; }
    };
    let got = lock ? await attempt(lock.pass) : null;
    if (!got && unasked) return null;
    for (let wrong = false; !got; wrong = true) {
      const pass = await askPassword(false, wrong, mayCancel);
      if (pass === null) return null;
      got = await attempt(pass);
    }
    return got;
  }
  async function setLock() {
    if (!window.crypto || !crypto.subtle) { ex.lock_state(2, now()); return; }
    const pass = await askPassword(true, false, true);
    if (pass === null) return;
    // (a draft is sealed with what was in use when it was written: it is written
    // anew, and the files that belong to it are sealed, or laid open, like it)
    const before = lock;
    dropDraft();
    draftRev = -1;
    if (pass === '') {
      if (lock) { lock = null; ex.lock_state(0, now()); await resealLoose(before); }
      return;
    }
    const salt = crypto.getRandomValues(new Uint8Array(16));
    lock = { pass, salt, key: await keyFor(pass, salt) };
    ex.lock_state(1, now());
    await resealLoose(before);
  }
  // A locked file, opened: its notes, versions and files are put where an open notebook has them.
  async function openOwn(stub) {
    const vault = $('vault');
    const got = await unlockWith(unbase64(stub.salt), unbase64(vault ? vault.textContent : ''), false);
    lock = { pass: got.pass, salt: got.salt, key: got.key };
    const held = unpack(got.plain);
    storeEl.textContent = held.store;
    for (const v of held.versions) {
      const el = document.createElement('script');
      el.type = 'application/octet-stream';
      el.dataset.version = v.id;
      el.dataset.z = v.z;
      el.textContent = base64(v.bytes);
      storeEl.before(el, '\n');
    }
    for (const f of held.files) {
      const el = document.createElement('script');
      el.type = 'application/octet-stream';
      el.dataset.file = f.name;
      el.dataset.mime = f.mime;
      el.textContent = base64(f.bytes);
      $('wasm').before(el, '\n');
      keep(el);
    }
    if (vault) vault.remove();
  }

  // ---------------------------------------------------------------- earlier versions

  // Each time the notebook is saved, what the file held until then stays in the
  // page, packed small: a notebook carries its own past with it.
  const versions = () => parts().filter((el) => el.dataset.version);
  // (a stamp begins with the time it was made)
  const whenOf = (id) => parseInt(String(id).split('-')[0], 36) || 0;
  // (the name of a state of the notes: its stamp; '0' for notes that never were saved from here)
  const stampIdOf = (text) => { const m = /"stamp":\s*"([^"]*)"/.exec(text.slice(0, 400)); return m ? m[1] || '0' : text.includes('"dice"') ? '0' : null; };
  const through = (bytes, s) => new Response(new Blob([bytes]).stream().pipeThrough(s)).arrayBuffer();
  async function versionText(el) {
    const bytes = unbase64(el.textContent);
    return dec.decode(el.dataset.z === '1' ? await through(bytes, new DecompressionStream('deflate-raw')) : bytes);
  }
  // (`text`: a state of the notes to keep - what the file holds, if none is given)
  async function keepVersion(text = storeEl.textContent) {
    const id = stampIdOf(text);
    if (id === null || (text !== storeEl.textContent && (id === '0' || id === stampIdOf(storeEl.textContent))) || versions().some((el) => el.dataset.version === id)) return;
    let z = null;
    try { z = new Uint8Array(await through(enc.encode(text), new CompressionStream('deflate-raw'))); } catch (_) { /* then it is kept as it is */ }
    const el = document.createElement('script');
    el.type = 'application/octet-stream';
    el.dataset.version = id;
    el.dataset.z = z ? '1' : '0';
    el.textContent = base64(z || enc.encode(text));
    storeEl.before(el, '\n');
    // not without end: of the older ones, those go first that share a day with a later one
    const all = versions(), day = (e) => Math.floor(whenOf(e.dataset.version) / 864e5);
    let total = all.reduce((n, e) => n + e.textContent.length, 0);
    while (all.length > 24 || (total > 8e6 && all.length > 2)) {
      let i = all.findIndex((e, k) => k < all.length - 8 && day(e) === day(all[k + 1]));
      if (i < 0) i = 0;
      total -= all[i].textContent.length;
      all[i].remove();
      all.splice(i, 1);
    }
  }

  // (a notebook that is saved by itself is saved every few moments, and so is one that takes in what is
  // saved that way elsewhere. Of the states kept then, those that lie close together in time go again -
  // all but the latest, and the one such a run began with: so the earlier versions reach back further
  // than a minute. Whatever is taken in later goes by a state both sides still keep.)
  function sparse() {
    const all = versions(), n = all.length, at = (i) => whenOf(all[i].dataset.version);
    if (n < 3) return;
    const [a, b, c] = [at(n - 3), at(n - 2), at(n - 1)];
    if (a <= b && b <= c && b - a < 3e5 && c - b < 3e5) all[n - 2].remove();
  }

  // Another copy of this notebook, to be taken in note by note. The state both
  // copies come from - the latest that both have kept - tells what was changed where.
  const merger = document.createElement('input');
  merger.type = 'file';
  merger.accept = '.html,text/html';
  merger.addEventListener('change', async () => {
    const file = merger.files[0];
    merger.value = '';
    if (file) mergeWith(await file.text());
  });
  // What another copy holds: its notes, the names of the states it has kept, its files,
  // and the program it carries. (A locked copy is opened with the password in use here,
  // or one that is asked for - `unasked`: or not at all.)
  async function readCopy(html, unasked) {
    const doc = new DOMParser().parseFromString(html, 'text/html');
    const theirs = doc.getElementById('store'), prog = doc.getElementById('wasm');
    if (!theirs || !prog) throw new Error('no notebook');
    const stub = stubOf(theirs.textContent);
    if (!stub) {
      return {
        store: theirs.textContent, wasm: prog.textContent, locked: false,
        kept: [...doc.querySelectorAll('script[data-version]')].map((el) => el.dataset.version),
        files: [...doc.querySelectorAll('script[data-file]')].map((el) => ({ name: el.dataset.file, mime: el.dataset.mime || '', text: el.textContent })),
      };
    }
    const vault = doc.getElementById('vault');
    const got = await unlockWith(unbase64(stub.salt), unbase64(vault ? vault.textContent : ''), true, unasked);
    if (!got) throw new Error('not opened');
    const held = unpack(got.plain);
    return { store: held.store, wasm: prog.textContent, locked: true, kept: held.versions.map((v) => v.id), files: held.files.map((f) => ({ name: f.name, mime: f.mime, bytes: f.bytes })) };
  }
  // (`live`: it was saved elsewhere while the notebook lay open here, and is taken in
  // unasked. If nothing is unsaved here - `live.clean` - there is nothing of this
  // notebook's own to keep beside it: whatever the file holds now, the notebook becomes.)
  async function takeCopy(copy, live) {
    if (!JSON.parse(copy.store).dice) throw new Error('no notes');
    let base = '';
    if (live && live.clean) {
      base = storeEl.textContent;
    } else {
      const there = new Set([...copy.kept, stampIdOf(copy.store)]);
      const mine = [[stampIdOf(storeEl.textContent), storeEl], ...versions().map((el) => [el.dataset.version, el])];
      const both = mine.filter(([id]) => id && id !== '0' && there.has(id)).sort((a, b) => whenOf(b[0]) - whenOf(a[0]))[0];
      base = !both ? '' : both[1] === storeEl ? storeEl.textContent : await versionText(both[1]);
    }
    // the files the other copy carries and this one does not
    for (const f of copy.files) if (!attachments.has(f.name)) putFile(f.name, f.mime, f.bytes, f.text);
    if (live) ex.taken(...put(base + '\n' + copy.store), live.clean ? 1 : 0, now());
    else ex.merge(...put(base + '\n' + copy.store), now());
    // what the other copy holds is a state both now come from: the next merge goes by it
    await keepVersion(copy.store);
  }
  // (says whether the copy was taken in)
  async function mergeWith(html) {
    try {
      await takeCopy(await readCopy(html));
      return true;
    } catch (_) { ex.merge(0, 0, now()); return false; }
  }

  // A talk on paper (or as a PDF, where the printer is one): every slide is drawn
  // without the tools and kept as a picture, and the pictures are printed, one a page.
  // What a note says in HTML, as a picture for the paper: drawn through an SVG,
  // without its scripts. (null where the browser will not have such a picture read.)
  async function htmlPicture(html, w, h, k) {
    try {
      const doc = new DOMParser().parseFromString('<!doctype html><body>' + html, 'text/html');
      for (const el of doc.querySelectorAll('script,iframe,object,embed,link,meta,base')) el.remove();
      const ser = new XMLSerializer();
      const inner = [...doc.body.childNodes].map((node) => ser.serializeToString(node)).join('');
      const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w * k}" height="${h * k}" viewBox="0 0 ${w} ${h}"><foreignObject width="${w}" height="${h}">` +
        `<div xmlns="http://www.w3.org/1999/xhtml" style="box-sizing:border-box;width:${w}px;height:${h}px;overflow:hidden;padding:12px;font:16px/1.5 Georgia,serif;color:#1d2545;background:#f1e9d6">${inner}</div></foreignObject></svg>`;
      const im = new Image();
      await new Promise((res, rej) => { im.onload = res; im.onerror = rej; im.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg); });
      const c = document.createElement('canvas');
      c.width = Math.max(1, Math.round(w * k));
      c.height = Math.max(1, Math.round(h * k));
      const g = c.getContext('2d');
      g.drawImage(im, 0, 0, c.width, c.height);
      g.getImageData(0, 0, 1, 1);
      return c;
    } catch (_) { return null; }
  }
  // The paper as it is painted, and on it what lies over it in frames of its own:
  // HTML written in a note as a picture of it, a page from elsewhere as its address.
  async function pictureOfPaper() {
    const open = media.filter((m) => m && m.frame && m.frame.style.visibility !== 'hidden');
    if (!open.length) return canvas;
    const shot = document.createElement('canvas');
    shot.width = canvas.width;
    shot.height = canvas.height;
    const g = shot.getContext('2d'), k = canvas.width / Math.max(1, canvas.clientWidth);
    g.drawImage(canvas, 0, 0);
    for (const m of open) {
      const r = m.frame.getBoundingClientRect();
      const pic = m.to && m.to.html !== undefined ? await htmlPicture(m.to.html, m.frame.offsetWidth, m.frame.offsetHeight, k * r.width / Math.max(1, m.frame.offsetWidth)) : null;
      if (pic) {
        g.drawImage(pic, r.left * k, r.top * k, r.width * k, r.height * k);
      } else {
        g.fillStyle = '#f1e9d6';
        g.fillRect(r.left * k, r.top * k, r.width * k, r.height * k);
        g.fillStyle = '#1d2545';
        g.font = `italic ${13 * k}px Georgia, serif`;
        g.textBaseline = 'top';
        g.fillText(m.to && m.to.html !== undefined ? 'HTML' : m.src, (r.left + 10) * k, (r.top + 10) * k, Math.max(10, (r.width - 20) * k));
      }
      g.strokeStyle = '#1d2545';
      g.lineWidth = k;
      g.strokeRect(r.left * k, r.top * k, r.width * k, r.height * k);
    }
    return shot;
  }

  async function printTalk(n) {
    const pages = [];
    // (paper from a printer is light, whatever the paper on the screen)
    const dark = night;
    if (dark) setNight(false);
    for (let i = 0; i < n; i++) {
      ex.print_page(i, now());
      ex.frame(now());
      await new Promise((r) => setTimeout(r, 70));
      ex.frame(now());
      const shot = await pictureOfPaper();
      const blob = await new Promise((r) => { try { shot.toBlob(r, 'image/png'); } catch (_) { r(null); } });
      if (blob) { pages.push(URL.createObjectURL(blob)); continue; }
      // (a picture from another site is on the paper: the browser hands out no copy
      // of such a canvas, but it prints one)
      const copy = document.createElement('canvas');
      copy.width = shot.width;
      copy.height = shot.height;
      copy.getContext('2d').drawImage(shot, 0, 0);
      pages.push(copy);
    }
    if (dark) setNight(true);
    ex.print_page(-1, now());
    const box = document.createElement('div'), style = document.createElement('style');
    box.id = 'print';
    // (the page itself is as high as its window and shows nothing beyond: on paper it has to run on)
    style.textContent = '@page{size:landscape;margin:0}@media screen{#print{display:none}}@media print{html,body{height:auto!important;overflow:visible!important;background:#fff!important}body>:not(#print){display:none!important}#print .page{display:block;width:100vw;height:100vh;object-fit:contain;break-after:page;break-inside:avoid}#print .page:last-child{break-after:auto}}';
    box.append(style);
    await Promise.all(pages.map((u) => new Promise((r) => {
      if (typeof u !== 'string') { u.className = 'page'; box.append(u); r(); return; }
      const im = new Image();
      im.className = 'page';
      im.onload = im.onerror = r;
      im.src = u;
      box.append(im);
    })));
    document.body.append(box);
    const done = () => { removeEventListener('afterprint', done); box.remove(); for (const u of pages) if (typeof u === 'string') URL.revokeObjectURL(u); };
    addEventListener('afterprint', done);
    window.print();
  }

  // ---------------------------------------------------------------- saving

  // A browser does not tell a page where its file lies, and lets no page write
  // to disk unasked. So the notebook saves itself over itself in the ways that
  // are open to it:
  //  - served by something that takes PUT (WebDAV and the like), it is sent back
  //    to the address it came from;
  //  - where the browser lets a page hold on to a file (Chromium), the first
  //    save asks which file this is, and from then on - in later sittings too,
  //    the browser asking once whether it still may - it is written in place;
  //  - anywhere else, saving hands the file to the browser as a download.
  // Nothing is written over a file that is not the one that was opened: what
  // lies there is read first, and if it has changed, the reader is asked.
  let handle = null, dav = null, etag = null;
  // (saving, and taking in what was saved elsewhere, go one after the other)
  let turn = Promise.resolve();
  const inTurn = (f) => { const p = turn.then(f); turn = p.catch(() => {}); return p; };
  // ---------------------------------------------------------------- modules and plugins
  //
  // A notebook may carry pieces of program of its own: fenced blocks named
  // `module` and `plugin`, written in JavaScript. A module makes things a note
  // can call upon - macros, widgets, filters, sorters, sums. A plugin may also
  // act on the notebook: commands among the buttons, moments it is told of,
  // ways out of the notebook and into it.
  //
  // None of it runs in this page. It runs in a worker inside a frame that is
  // shut off from everything: no network, no storage, no page to reach into.
  // What it may do, it asks for by message; and it does not run at all before
  // the reader has let it - unless they wrote it themselves in this browser, or
  // it is one of the examples the notebook is planted with.

  // What runs in there: the `kubushka` a block is handed, and the answering of calls.
  function moduleRoom(post, listen) {
    let reg = null, provided = new Map(), asks = new Map(), askN = 0, asked = 0;
    let lang = 'en', today = '', night = false;
    const fresh = () => ({ macro: new Map(), widget: new Map(), block: new Map(), filter: new Map(), sorter: new Map(), command: [], exporter: [], importer: [], offer: [], on: { open: [], leave: [], save: [] } });
    const ask = (what, data) => new Promise((res) => { asks.set(++askN, res); post({ t: 'ask', n: askN, what, data }); });
    const named = (n) => {
      n = String(n).trim().toLowerCase();
      if (!/^\p{L}[\p{L}\p{N}_-]*$/u.test(n)) throw new Error('not a name: ' + n);
      return n;
    };
    const line = (s) => String(s).replace(/\s+/g, ' ').trim().slice(0, 60);
    const api = (block) => {
      const plugin = block.kind === 'plugin', id = block.id;
      const only = (what) => { if (!plugin) throw new Error('kubushka.' + what + ': only a plugin can do that'); };
      const fn = (f) => { if (typeof f !== 'function') throw new Error('a function is wanted'); return f; };
      const a = {
        // ---- what a note can call upon
        macro(n, f) { reg.macro.set(named(n), { fn: fn(f), block: id }); },
        widget(n, draw, click) { reg.widget.set(named(n), { fn: fn(draw), click: typeof click === 'function' ? click : null, block: id }); },
        // (a fenced block named so is drawn: `text` is what stands between the fences)
        block(n, draw, click) {
          const name = named(n);
          if (['html', 'css', 'module', 'plugin'].includes(name)) throw new Error('that name is taken: ' + name);
          reg.block.set(name, { fn: fn(draw), click: typeof click === 'function' ? click : null, block: id });
        },
        filter(n, f) { reg.filter.set(named(n), { fn: fn(f), block: id }); },
        sorter(n, f) { reg.sorter.set(named(n), { fn: fn(f), block: id }); },
        calc(n, f) {
          fn(f);
          reg.macro.set(named(n), { calc: true, block: id, fn: async (args, ctx) => {
            const things = await a.notes(args, ctx.block);
            const out = await f(things.map((t) => t.n).filter((v) => typeof v === 'number'), things);
            return typeof out === 'number' ? a.number(out) : out == null ? '—' : String(out);
          } });
        },
        // ---- what blocks have for one another
        provide(n, what) { provided.set(String(n), what); reg.offer.push([line(n), id]); },
        use(n) {
          n = String(n);
          return new Proxy({}, { get: (_, key) => {
            const p = provided.get(n);
            if (p) return p[key];
            return (...args) => { const q = provided.get(n); if (!q) throw new Error('nothing provides ' + n); return q[key](...args); };
          } });
        },
        // ---- what there is to know
        // (`near`: the note from which `sheet:here` and `die:here` are meant)
        notes(filter, near) { asked++; return ask('notes', { filter: String(filter || ''), near: near | 0 }); },
        tasks(filter, near) { return a.notes('is:task ' + String(filter || ''), near); },
        note(id) { asked++; return ask('here', id | 0); },
        today() { return today; },
        get lang() { return lang; },
        get night() { return night; },
        number(v, digits) { try { return new Intl.NumberFormat(lang, { maximumFractionDigits: digits === undefined ? 2 : digits, numberingSystem: 'latn' }).format(v); } catch (_) { return String(v); } },
        date(day, how) { try { return new Intl.DateTimeFormat(lang, how || { dateStyle: 'medium' }).format(new Date(day + 'T12:00:00')); } catch (_) { return String(day); } },
        say(text) { post({ t: 'say', text: line(text) }); },
        // ---- what only a plugin may do
        command(label, f) { only('command'); reg.command.push({ label: line(label), fn: fn(f), block: id }); },
        exporter(label, how, f) { only('exporter'); reg.exporter.push({ label: line(label), how: { ext: String((how && how.ext) || 'txt').replace(/[^\w]/g, '').slice(0, 8), mime: String((how && how.mime) || 'text/plain'), filter: String((how && how.filter) || '') }, fn: fn(f), block: id }); },
        importer(label, how, f) { only('importer'); reg.importer.push({ label: line(label), how: { accept: String((how && how.accept) || '') }, fn: fn(f), block: id }); },
        on(what, f) { only('on'); if (!reg.on[what]) throw new Error('no such moment: ' + what); reg.on[what].push({ fn: fn(f), block: id }); },
        change(note, text) { only('change'); return ask('edit', [{ op: 'set', id: note | 0, text: String(text) }]); },
        add(text, how) { only('add'); return ask('edit', [{ op: 'add', near: ((how && how.near) || 0) | 0, text: String(text) }]); },
        save(file, text, mime) { only('save'); return ask('save', { file: String(file), text: String(text), mime: String(mime || 'text/plain') }); },
        async run(label, note) { only('run'); const c = reg.command.find((x) => x.label === line(label)); if (!c) throw new Error('no such command: ' + label); await c.fn(context({ note: note || await ask('here', 0) })); },
      };
      return a;
    };
    const context = (m) => {
      const c = { note: m.note || null, block: m.block || 0, today, lang, night, wait: 0, again(seconds) { c.wait = Math.max(1, +seconds || 0); } };
      return c;
    };
    // What a widget draws with: it is written down here, and painted by the page.
    const pen = () => {
      const list = [];
      let w = 120, h = 24;
      const o = (how) => (how && typeof how === 'object' ? how : {});
      const g = {
        size(a, b) { w = Math.min(2000, Math.max(1, +a || w)); h = Math.min(2000, Math.max(1, +b || h)); return g; },
        rect(x, y, ww, hh, how) { list.push(['r', +x, +y, +ww, +hh, o(how)]); return g; },
        line(x1, y1, x2, y2, how) { list.push(['l', +x1, +y1, +x2, +y2, o(how)]); return g; },
        circle(x, y, r, how) { list.push(['c', +x, +y, +r, o(how)]); return g; },
        arc(x, y, r, from, to, how) { list.push(['a', +x, +y, +r, +from, +to, o(how)]); return g; },
        path(points, how) { list.push(['p', [].concat(...points).map(Number), o(how)]); return g; },
        text(s, x, y, how) { list.push(['t', String(s).slice(0, 400), +x, +y, o(how)]); return g; },
      };
      return { g, done: () => ({ w, h, list: list.slice(0, 4000) }) };
    };
    // (of a task, the words: not the box in front of them)
    const thing = (t) => ({ kind: t[0], due: t[1], tags: t[2] ? t[2].split(' ') : [], text: t[0] === 'task' || t[0] === 'done' ? t[3].replace(/^\s*[-*+]\s+\[.\]\s*/, '') : t[3] });
    const calls = {
      async macro(m) { const c = context(m); const out = await reg.macro.get(m.name).fn(m.args, c); return { text: out == null ? '' : String(out), wait: c.wait }; },
      async widget(m) { const c = context(m), p = pen(); await (m.fence ? reg.block : reg.widget).get(m.name).fn(m.args, p.g, c); return Object.assign(p.done(), { wait: c.wait }); },
      async click(m) {
        const e = (m.fence ? reg.block : reg.widget).get(m.name);
        if (!e || !e.click) return {};
        // (whoever is clicked is told which note it stands in)
        const c = context(m);
        c.note = m.block ? await ask('here', m.block) : null;
        const out = await e.click(m.args, { x: m.x, y: m.y, w: m.w, h: m.h }, c);
        return { args: out == null ? null : String(out) };
      },
      async filter(m) { const out = []; for (const [name, arg, t] of m.items) { let ok = false; try { ok = !!(await reg.filter.get(name).fn(thing(t), arg)); } catch (_) { /* then it is not let through */ } out.push(ok); } return out; },
      async sorter(m) { const out = []; for (const [name, t] of m.items) { let k = ''; try { k = await reg.sorter.get(name).fn(thing(t)); } catch (_) { /* then it comes first */ } out.push(typeof k === 'number' ? k : String(k == null ? '' : k).slice(0, 200)); } return out; },
      async command(m) { await reg.command[m.i].fn(context(m)); return {}; },
      async exporter(m) { const e = reg.exporter[m.i]; const things = await ask('notes', { filter: e.how.filter, near: 0 }); return { text: String(await e.fn(things, context(m))) }; },
      async importer(m) {
        const out = await reg.importer[m.i].fn(m.text, m.file);
        const notes = (Array.isArray(out) ? out : [out]).filter((x) => x != null && String(x).trim()).map(String).slice(0, 500);
        if (notes.length) await ask('edit', notes.map((text) => ({ op: 'add', near: 0, text })));
        return { n: notes.length };
      },
      async on(m) {
        let note = m.note;
        for (const h of reg.on[m.moment]) {
          if (m.only && !m.only.includes(h.block)) continue;
          const out = await h.fn(note, context(m));
          // (whoever is told that a note was left may say how it should read)
          if (m.moment === 'leave' && note && typeof out === 'string' && out !== note.text) { await ask('edit', [{ op: 'set', id: note.id, text: out }]); note = { id: note.id, text: out }; }
        }
        return {};
      },
    };
    listen(async (m) => {
      if (m.t === 'load') {
        reg = fresh(); provided = new Map(); lang = m.lang; today = m.today; night = m.night;
        const errors = {};
        for (const b of m.blocks) {
          try { new Function('kubushka', '"use strict";' + b.src + '\n')(api(b)); } catch (err) { errors[b.id] = String((err && err.message) || err); }
        }
        const of = (map) => [...map].map(([n, e]) => [n, e.block, e.calc ? 1 : 0]);
        post({ t: 'loaded', gen: m.gen, errors, macro: of(reg.macro), widget: of(reg.widget), block: of(reg.block), filter: of(reg.filter), sorter: of(reg.sorter),
          command: reg.command.map((c) => [c.label, c.block]), exporter: reg.exporter.map((c) => [c.label, c.block, c.how]), importer: reg.importer.map((c) => [c.label, c.block, c.how]), offer: reg.offer,
          on: Object.keys(reg.on).map((k) => [k, reg.on[k].map((h) => h.block)]) });
      } else if (m.t === 'answer') {
        const r = asks.get(m.n);
        asks.delete(m.n);
        if (r) r(m.value);
      } else if (m.t === 'call') {
        const before = asked;
        today = m.today; night = m.night;
        try { post({ t: 'done', n: m.n, value: await calls[m.what](m), dep: asked !== before }); } catch (err) { post({ t: 'done', n: m.n, error: String((err && err.message) || err) }); }
      }
    });
    post({ t: 'up' });
  }

  // A hash of a piece of program: what the reader has let run is remembered by it.
  function sha256(s) {
    const K = [], H = [], frac = (x) => ((x - Math.floor(x)) * 4294967296) | 0;
    for (let n = 2, c = 0; c < 64; n++) {
      let prime = true;
      for (let i = 2; i * i <= n; i++) if (n % i === 0) { prime = false; break; }
      if (prime) { if (c < 8) H[c] = frac(Math.sqrt(n)); K[c++] = frac(Math.cbrt(n)); }
    }
    const b = enc.encode(s), l = b.length, w = new Int32Array(((l + 72) >> 6) << 4);
    for (let i = 0; i < l; i++) w[i >> 2] |= b[i] << (24 - (i % 4) * 8);
    w[l >> 2] |= 0x80 << (24 - (l % 4) * 8);
    w[w.length - 2] = (l / 536870912) | 0;
    w[w.length - 1] = l << 3;
    const r = (x, k) => (x >>> k) | (x << (32 - k)), m = new Int32Array(64);
    for (let o = 0; o < w.length; o += 16) {
      let [a, bb, c, d, e, f, g, h] = H;
      for (let i = 0; i < 64; i++) {
        if (i < 16) m[i] = w[o + i];
        else { const x = m[i - 15], y = m[i - 2]; m[i] = (m[i - 16] + (r(x, 7) ^ r(x, 18) ^ (x >>> 3)) + m[i - 7] + (r(y, 17) ^ r(y, 19) ^ (y >>> 10))) | 0; }
        const t1 = (h + (r(e, 6) ^ r(e, 11) ^ r(e, 25)) + ((e & f) ^ (~e & g)) + K[i] + m[i]) | 0;
        const t2 = ((r(a, 2) ^ r(a, 13) ^ r(a, 22)) + ((a & bb) ^ (a & c) ^ (bb & c))) | 0;
        h = g; g = f; f = e; e = (d + t1) | 0; d = c; c = bb; bb = a; a = (t1 + t2) | 0;
      }
      [a, bb, c, d, e, f, g, h].forEach((v, i) => { H[i] = (H[i] + v) | 0; });
    }
    return H.map((x) => (x >>> 0).toString(16).padStart(8, '0')).join('');
  }

  const rooms = (() => {
    const PATIENCE = 4000;
    let frame = null, gen = 0, up = false, loaded = false, direct = false;
    let blocks = [], known = new Map(), running = '', reg = null, errors = {}, waiting = 0, timer = 0;
    let told = '', opened = new Set(), actions = [], dead = new Set(), again = false, seen = false, held = [];
    const pending = new Map();
    let callN = 0;
    // what the modules have said, kept until the notes or the modules change
    const macros = new Map(), widgets = new Map(), widgetList = [], tests = new Map(), keys = new Map();
    let queue = { filter: [], sorter: [] }, flushing = false, wake = 0, careful = false, line = [], alone = 0;
    const approved = new Set();
    try { for (const h of JSON.parse(localStorage.getItem('kubushka.code') || '[]')) approved.add(h); } catch (_) { /* a browser that keeps nothing */ }
    const keep = () => { try { localStorage.setItem('kubushka.code', JSON.stringify([...approved].slice(-400))); } catch (_) { /* then for this sitting */ } };
    const hashOf = (b) => b.hash || (b.hash = sha256(b.kind + '\n' + b.src.trim()));
    const todayIs = () => { const d = new Date(), two = (v) => String(v).padStart(2, '0'); return d.getFullYear() + '-' + two(d.getMonth() + 1) + '-' + two(d.getDate()); };
    const relayout = () => changed(true);
    const send = (m) => { if (frame && frame.contentWindow) frame.contentWindow.postMessage(m, '*'); };

    function build() {
      if (frame) frame.remove();
      for (const [, p] of pending) { clearTimeout(p.timer); p.rej(new Error('started again')); }
      pending.clear();
      line = [];
      alone = 0;
      queue = { filter: [], sorter: [] };
      up = loaded = false;
      gen++;
      const src = '(' + moduleRoom.toString() + ')(' + (direct
        ? "function (m) { parent.postMessage(m, '*'); }, function (f) { addEventListener('message', function (e) { if (e.source === parent) f(e.data); }); }"
        : 'function (m) { self.postMessage(m); }, function (f) { self.onmessage = function (e) { f(e.data); }; }') + ');';
      const inner = direct ? src : '(function () {' +
        'var w, alive = false, fail = function () { if (!alive) parent.postMessage({ t: "noworker" }, "*"); };' +
        'try { w = new Worker(URL.createObjectURL(new Blob([' + JSON.stringify(src) + '], { type: "text/javascript" }))); } catch (e) { fail(); return; }' +
        'w.onmessage = function (e) { alive = true; parent.postMessage(e.data, "*"); };' +
        'w.onerror = fail;' +
        'addEventListener("message", function (e) { if (e.source === parent) w.postMessage(e.data); });' +
        '})();';
      frame = document.createElement('iframe');
      frame.setAttribute('sandbox', 'allow-scripts');
      frame.setAttribute('aria-hidden', 'true');
      frame.tabIndex = -1;
      frame.style.cssText = 'position:fixed;width:0;height:0;border:0;visibility:hidden;left:-10px;top:-10px';
      // (nothing may be fetched, and nothing sent: there is no address this frame may speak to)
      frame.srcdoc = '<!doctype html><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; script-src \'unsafe-inline\' \'unsafe-eval\' blob:; worker-src blob:"><script>' +
        inner.replace(/<\/(script)/gi, '<\\/$1').replace(new RegExp('<!' + '--', 'g'), '<\\!--') + '<\/script>';
      document.body.appendChild(frame);
    }

    function call(what, m, act, tag) {
      return new Promise((res, rej) => {
        if (!loaded) { rej(new Error('not ready')); return; }
        const n = ++callN;
        pending.set(n, { res, rej, act: act || '', what, tag: tag || '', timer: 0, msg: Object.assign({ t: 'call', n, what, today: todayIs(), night }, m) });
        if (careful) { line.push(n); pump(); } else go(n);
      });
    }
    const go = (n) => { const p = pending.get(n); p.timer = setTimeout(() => late(n), PATIENCE); send(p.msg); };
    // (one at a time, once something has hung: so that it is known which one it is)
    const pump = () => {
      while (!alone && line.length) { const n = line.shift(); if (pending.has(n)) { alone = n; go(n); } }
    };
    // Something in there does not come back: the room is torn down and built again. The
    // first time, it is not known which call it is that hangs - they were all in there
    // together - and nothing is blamed; from then on they are let in one at a time, and
    // the one that does not come back is not asked again, until the program is another.
    function late(n) {
      const p = pending.get(n);
      if (!p) return;
      if (careful) {
        pending.delete(n);
        if (p.tag) dead.add(p.tag);
        p.rej(new Error('took too long'));
      }
      careful = again = true;
      build();
    }
    const acting = (...kinds) => [...pending.values()].some((p) => kinds.includes(p.act));

    addEventListener('message', (e) => {
      if (!frame || e.source !== frame.contentWindow || !e.data || typeof e.data !== 'object') return;
      const m = e.data;
      if (m.t === 'noworker') {
        // (a browser that will not start a worker in there: the frame runs it itself)
        if (!direct) { direct = true; build(); }
      } else if (m.t === 'up') {
        up = true;
        load();
      } else if (m.t === 'loaded') {
        if (m.gen !== gen) return;
        loaded = true;
        reg = m;
        errors = m.errors || {};
        for (const k of ['macro', 'widget', 'block', 'filter', 'sorter']) m[k + 's'] = new Map(m[k].map((x) => [x[0], x]));
        forget();
        tell();
        const fresh = blocks.filter((b) => b.go && !opened.has(hashOf(b))).map((b) => b.id);
        for (const b of blocks) if (b.go) opened.add(hashOf(b));
        if (fresh.length && (m.on.find((x) => x[0] === 'open') || [0, []])[1].some((id) => fresh.includes(id))) call('on', { moment: 'open', only: fresh }, 'moment').catch(() => {});
      } else if (m.t === 'done') {
        const p = pending.get(m.n);
        if (!p) return;
        pending.delete(m.n);
        clearTimeout(p.timer);
        if (alone === m.n) { alone = 0; pump(); }
        if (m.error !== undefined) { p.rej(new Error(m.error)); return; }
        const v = Array.isArray(m.value) ? { list: m.value } : m.value && typeof m.value === 'object' ? m.value : {};
        v.dep = !!m.dep;
        p.res(v);
      } else if (m.t === 'say') {
        say(String(m.text || ''));
      } else if (m.t === 'ask') {
        let value = null;
        try {
          if (m.what === 'notes') { const n = ex.module_query(...put(String((m.data && m.data.filter) || '')), (m.data && m.data.near) >>> 0); value = JSON.parse(str(ex.out_ptr(), n)); }
          else if (m.what === 'here') { const n = ex.module_here(m.data >>> 0); value = JSON.parse(str(ex.out_ptr(), n)); }
          // (notes are changed while something is being done, not while something is being shown)
          else if (m.what === 'edit' && acting('act', 'moment')) value = ex.module_edit(...put(JSON.stringify(m.data)), now());
          else if (m.what === 'save' && acting('act')) { download(new Blob([m.data.text], { type: m.data.mime }), String(m.data.file).replace(/[\\/:*?"<>|\x00-\x1f]/g, '_').slice(0, 120) || 'kubushka.txt'); value = true; }
        } catch (_) { /* then there is no answer */ }
        send({ t: 'answer', n: m.n, value });
      }
    });

    const say = (text) => { if (ex && text) ex.say(...put(text.slice(0, 300)), now()); };
    const forget = () => {
      macros.clear(); tests.clear(); keys.clear();
      if (!again) { dead.clear(); careful = false; }
      again = false;
      for (const w of widgets.values()) { w.fresh = false; w.dead = false; }
    };

    function load() {
      if (!up) return;
      send({ t: 'load', gen, lang: speech(), today: todayIs(), night, blocks: blocks.filter((b) => b.go).map((b) => ({ id: b.id, kind: b.kind, src: b.src })) });
    }

    // What the program is told of it all: how many blocks wait, the names lists may use, the buttons.
    function tell() {
      actions = [];
      held = blocks.filter((b) => !b.go);
      const lines = [[String(waiting)].concat(held.map((b) => b.id + ':' + b.kind)).join(' '), '', ''];
      if (reg && loaded) {
        lines[1] = reg.filter.map((x) => x[0]).join(' ');
        lines[2] = reg.sorter.map((x) => x[0]).join(' ');
        for (const [kind, list] of [['command', reg.command], ['exporter', reg.exporter], ['importer', reg.importer]]) list.forEach((c, i) => { actions.push({ kind, i, how: c[2] }); lines.push(c[0]); });
      }
      const said = lines.join('\n');
      if (!ex) return;
      if (said !== told) { told = said; ex.modules(...put(said), now()); }
      relayout();
    }

    // The blocks the notebook carries have changed (or are told for the first time).
    function take(list) {
      const first = !seen;
      seen = true;
      for (const b of list) {
        const was = known.get(b.id);
        // written here and now, by the hand at this browser: that needs nobody's leave
        if (b.typed && !first && was !== b.src) approved.add(hashOf(b));
        b.go = !!b.own || approved.has(hashOf(b));
      }
      known = new Map(list.map((b) => [b.id, b.src]));
      blocks = list;
      keep();
      waiting = blocks.filter((b) => !b.go).length;
      const now_ = blocks.filter((b) => b.go).map((b) => b.id + ':' + hashOf(b)).join(' ');
      if (now_ === running) { tell(); return; }
      running = now_;
      if (!now_ && !frame) { reg = null; loaded = false; tell(); return; }
      build();
    }

    // The words `{{modules}}` come to: every block, what it has made, and how it stands.
    function listing() {
      if (!blocks.length) return '—';
      const out = [];
      for (const b of blocks) {
        const made = [];
        if (reg && loaded && b.go) {
          for (const k of ['macro', 'widget', 'block', 'filter', 'sorter']) { const names = reg[k].filter((x) => x[1] === b.id).map((x) => (x[2] ? 'calc ' : k + ' ') + x[0]); made.push(...names); }
          for (const k of ['command', 'exporter', 'importer']) made.push(...reg[k].filter((x) => x[1] === b.id).map((x) => k + ' “' + x[0] + '”'));
          made.push(...(reg.offer || []).filter((x) => x[1] === b.id).map((x) => 'provide ' + x[0]));
          for (const [what, ids] of reg.on) if (ids.includes(b.id)) made.push('on ' + what);
        }
        const state = !b.go ? '◌' : errors[b.id] ? '⚠ ' + errors[b.id] : '✓';
        out.push('[[^b' + b.id.split('.')[0] + '|' + b.kind + ']] ' + state + (made.length ? ' ' + made.join(' · ') : ''));
      }
      return out.join('\n');
    }

    const give = (text, out, cap, state) => {
      let b = enc.encode(text);
      if (b.length > cap) b = enc.encode(text.slice(0, Math.floor(cap / 4)));
      mem().set(b, out);
      return state | (b.length << 2);
    };

    // A macro or a widget is asked for - again, if what it was made of has changed.
    function refresh(e, epoch, tag) {
      if (e.busy || e.dead || !loaded) return;
      if (dead.has(tag)) {
        e.fresh = e.dead = true;
        if (e.widget) { e.failed = true; if (e.media) e.media.state = 2; } else e.text = '⚠ ' + e.name;
        return;
      }
      const stale = !e.fresh || (e.dep && e.epoch !== epoch) || (e.until && Date.now() >= e.until);
      if (!stale) return;
      e.busy = true;
      const asked = epoch;
      call(e.widget ? 'widget' : 'macro', { name: e.name, args: e.args, block: e.block, fence: !!e.fence }, '', tag).then((v) => {
        e.busy = false; e.fresh = true; e.dep = v.dep; e.epoch = asked; e.until = v.wait ? Date.now() + v.wait * 1000 : 0;
        if (v.wait) { clearTimeout(wake); wake = setTimeout(relayout, v.wait * 1000 + 20); }
        if (e.widget) {
          const m = e.media, grew = !m || m.w !== v.w || m.h !== v.h || m.state !== 1;
          e.w = v.w; e.h = v.h; e.list = v.list; e.failed = false;
          if (m) { m.state = 1; m.w = v.w; m.h = v.h; m.version++; }
          changed(grew);
        } else if (e.text !== v.text) { e.text = v.text; relayout(); }
      }, (err) => {
        e.busy = false;
        if (err.message === 'started again' || err.message === 'not ready') return;
        e.fresh = true; e.dead = true;
        if (e.widget) { e.failed = true; if (e.media) { e.media.state = 2; e.media.version++; } changed(true); } else { e.text = '⚠ ' + e.name + ': ' + err.message; relayout(); }
        say('⚠ ' + e.name + ': ' + err.message);
      });
    }

    function flush() {
      flushing = false;
      if (!loaded) return;
      for (const what of ['filter', 'sorter']) {
        const all = queue[what];
        if (!all.length) continue;
        queue[what] = [];
        const store = what === 'filter' ? tests : keys;
        // (each name by itself: if one does not come back, it is known which)
        for (const name of new Set(all.map((x) => x.item[0]))) {
          const q = all.filter((x) => x.item[0] === name);
          call(what, { items: q.map((x) => x.item) }, '', what + ' ' + name).then((v) => {
            q.forEach((x, i) => store.set(x.key, v.list[i]));
            relayout();
          }, (err) => {
            // (a filter that does not come back lets nothing through from now on)
            if (err.message === 'took too long') say('⚠ ' + what + ' ' + name + ': ' + err.message);
            for (const x of q) store.delete(x.key);
            if (err.message !== 'started again' && err.message !== 'not ready') relayout();
          });
        }
      }
    }
    const later = (what, key, item) => {
      const store = what === 'filter' ? tests : keys;
      if (store.size > 60000) store.clear();
      store.set(key, undefined);
      queue[what].push({ key, item });
      if (!flushing) { flushing = true; setTimeout(flush, 0); }
    };
    const KINDS = ['note', 'task', 'done', 'card', 'sheet', 'drawing'];
    const dayOf = (n) => (n === -2147483648 ? null : new Date(n * 86400000).toISOString().slice(0, 10));

    return {
      code(json) {
        let list = [];
        try { list = JSON.parse(json); } catch (_) { /* nothing to run */ }
        clearTimeout(timer);
        // (while somebody types, not every letter starts the room again)
        timer = setTimeout(() => take(list), list.some((b) => b.typed) ? 350 : 0);
      },
      module(name, args, block, at, epoch, out, cap) {
        name = name.toLowerCase();
        // (a name that begins with a backtick is that of a fenced block: what stands between the fences is its args)
        const fence = name[0] === '`';
        if (fence) name = name.slice(1);
        const w = reg && loaded && (fence ? reg.blocks : reg.widgets).get(name), m = !fence && reg && loaded && reg.macros.get(name);
        if (!w && !m) return name === 'modules' && !fence ? give(listing(), out, cap, 2) : 0;
        const key = (fence ? '`' : '') + name + '\0' + args + '\0' + block + '\0' + at;
        if (w) {
          let e = widgets.get(key);
          if (!e) { e = { widget: true, fence, name, args, block, at, n: widgetList.length, fresh: false, media: null, list: null, w: 0, h: 0 }; widgets.set(key, e); widgetList.push(e); }
          refresh(e, epoch, (fence ? 'block ' : 'widget ') + name);
          return give('module:' + e.n, out, cap, 3);
        }
        let e = macros.get(key);
        if (!e) macros.set(key, (e = { name, args, block, fresh: false, text: null }));
        refresh(e, epoch, 'macro ' + name);
        return e.text === null ? 1 : give(e.text, out, cap, 2);
      },
      test(name, arg, kind, due, tags, low) {
        if (!loaded || dead.has('filter ' + name)) return 0;
        const key = name + '\0' + arg + '\0' + kind + '\0' + due + '\0' + tags + '\0' + low;
        const v = tests.get(key);
        if (v === undefined && !tests.has(key)) later('filter', key, [name, arg, [KINDS[kind], dayOf(due), tags, low]]);
        return v === undefined ? -1 : v ? 1 : 0;
      },
      key(name, kind, due, tags, low) {
        if (!loaded || dead.has('sorter ' + name)) return '';
        const key = name + '\0' + kind + '\0' + due + '\0' + tags + '\0' + low;
        const v = keys.get(key);
        if (v === undefined && !keys.has(key)) later('sorter', key, [name, [KINDS[kind], dayOf(due), tags, low]]);
        return v === undefined ? '' : String(v);
      },
      // A button of a plugin was clicked; or (all ones) the reader lets what waits run.
      command(i) {
        if (i === 0xffffffff) {
          Promise.resolve().then(() => { for (const b of blocks) approved.add(hashOf(b)); take(blocks); });
          return;
        }
        // (one of those that wait, and that one alone)
        if (i >= 0x80000000) {
          const b = held[i - 0x80000000];
          if (b) Promise.resolve().then(() => { approved.add(hashOf(b)); take(blocks); });
          return;
        }
        const a = actions[i];
        if (!a || !loaded) return;
        const failed = (err) => say('⚠ ' + err.message);
        if (a.kind === 'command') {
          Promise.resolve().then(() => { const n = ex.module_here(0); return call('command', { i: a.i, note: JSON.parse(str(ex.out_ptr(), n)) }, 'act'); }).catch(failed);
        } else if (a.kind === 'exporter') {
          Promise.resolve().then(() => call('exporter', { i: a.i }, 'act')).then((v) => {
            download(new Blob([v.text], { type: a.how.mime }), savedName().replace(/\.html?$/i, '') + '.' + a.how.ext);
          }).catch(failed);
        } else {
          // (a file is chosen while the click still counts as the reader's own)
          const pick = document.createElement('input');
          pick.type = 'file';
          if (a.how.accept) pick.accept = a.how.accept;
          pick.addEventListener('change', async () => {
            const f = pick.files[0];
            if (!f) return;
            try { await call('importer', { i: a.i, text: await f.text(), file: f.name }, 'act'); } catch (err) { failed(err); }
          });
          rooms.picker = pick;
          pick.click();
        }
      },
      // Something has happened that a plugin may have asked to be told of.
      event(what, id) {
        if (!loaded || !reg || !(reg.on.find((x) => x[0] === what) || [0, []])[1].length) return;
        Promise.resolve().then(() => {
          let note = null;
          if (id) { const n = ex.module_here(id); note = JSON.parse(str(ex.out_ptr(), n)); if (!note) return null; }
          return call('on', { moment: what, note }, 'moment');
        }).catch((err) => say('⚠ on ' + what + ': ' + err.message));
      },
      media(src) {
        const e = widgetList[+src.slice(7)];
        const m = { what: 5, src, to: null, state: e && e.list ? 1 : e && e.failed ? 2 : 0, w: e ? e.w : 0, h: e ? e.h : 0, el: null, frame: null, open: false, placed: false, version: 0, widget: e || null };
        if (e) e.media = m;
        return m;
      },
      click(m, v) {
        const e = m.widget;
        if (!e || !e.list || !loaded) return;
        const fx = Math.floor(v) / 10000, fy = v - Math.floor(v);
        Promise.resolve().then(() => call('click', { name: e.name, args: e.args, block: e.block, fence: !!e.fence, x: fx * e.w, y: fy * e.h, w: e.w, h: e.h }, 'act')).then((r) => {
          if (typeof r.args !== 'string' || r.args === e.args || e.at === 0xffffffff) return;
          ex.module_edit(...put(JSON.stringify([e.fence ? { op: 'fence', id: e.block, at: e.at, old: e.args, text: r.args } : { op: 'args', id: e.block, at: e.at, name: e.name, old: e.args, text: r.args }])), now());
        }).catch((err) => say('⚠ ' + e.name + ': ' + err.message));
      },
      // What a widget has drawn, set into a rectangle of the sheet, in the ink of the place.
      draw(m, x, y, w, h, inkc) {
        const e = m.widget;
        if (!e || !e.list || !(e.w > 0)) return;
        const k = w / e.w, base = col(inkc);
        // (where on the window it was last painted: for scripts and tests)
        const t = ctx.getTransform(), spot = (px, py) => [(t.a * px + t.c * py + t.e) / dpr, (t.b * px + t.d * py + t.f) / dpr];
        e.seen = [...spot(x, y), ...spot(x + w, y + h)];
        const paint = (c, alpha) => {
          ctx.globalAlpha = Math.min(1, Math.max(0, alpha === undefined ? 1 : +alpha || 0)) * (c === 'faint' ? 0.22 : 1);
          return c === undefined || c === 'ink' || c === 'faint' || c === true ? base : String(c).slice(0, 64);
        };
        const done = (o, filled) => {
          if (o.fill !== undefined || (filled && o.stroke === undefined)) { ctx.fillStyle = base; ctx.fillStyle = paint(o.fill, o.alpha); ctx.fill(); }
          if (o.stroke !== undefined) { ctx.strokeStyle = base; ctx.strokeStyle = paint(o.stroke, o.alpha); ctx.lineWidth = Math.min(60, Math.max(0.1, +o.width || 1)); ctx.lineCap = ctx.lineJoin = 'round'; ctx.stroke(); }
        };
        ctx.save();
        ctx.translate(x, y);
        ctx.scale(k, k);
        ctx.beginPath();
        ctx.rect(0, 0, e.w, e.h);
        ctx.clip();
        ctx.setLineDash([]);
        for (const s of e.list) {
          const o = s[s.length - 1] || {};
          ctx.beginPath();
          if (s[0] === 'r') {
            if (o.round && ctx.roundRect) ctx.roundRect(s[1], s[2], s[3], s[4], Math.max(0, +o.round || 0)); else ctx.rect(s[1], s[2], s[3], s[4]);
            done(o, true);
          } else if (s[0] === 'l') {
            ctx.moveTo(s[1], s[2]); ctx.lineTo(s[3], s[4]);
            done({ stroke: o.stroke === undefined ? 'ink' : o.stroke, width: o.width, alpha: o.alpha }, false);
          } else if (s[0] === 'c') {
            ctx.arc(s[1], s[2], Math.max(0, s[3]), 0, TAU);
            done(o, true);
          } else if (s[0] === 'a') {
            ctx.arc(s[1], s[2], Math.max(0, s[3]), s[4], s[5]);
            done({ stroke: o.stroke === undefined ? 'ink' : o.stroke, width: o.width, alpha: o.alpha, fill: o.fill }, false);
          } else if (s[0] === 'p') {
            const p = s[1];
            for (let i = 0; i + 1 < p.length; i += 2) if (i) ctx.lineTo(p[i], p[i + 1]); else ctx.moveTo(p[0], p[1]);
            if (o.close) ctx.closePath();
            done(o.fill === undefined && o.stroke === undefined ? { stroke: 'ink', width: o.width, alpha: o.alpha } : o, false);
          } else if (s[0] === 't') {
            ctx.font = fontOf((o.bold ? 1 : 0) | (o.italic ? 2 : 0) | (o.mono ? 4 : 0), Math.min(400, Math.max(1, +o.size || 12)));
            ctx.textAlign = o.align === 'center' || o.align === 'right' || o.align === 'left' ? o.align : 'left';
            ctx.textBaseline = o.base === 'top' || o.base === 'middle' ? o.base : 'alphabetic';
            ctx.direction = 'ltr';
            ctx.fillStyle = base;
            ctx.fillStyle = paint(o.fill, o.alpha);
            ctx.fillText(s[1], s[2], s[3]);
          }
        }
        ctx.restore();
      },
      state: () => ({ loaded, direct, waiting, gen, told, tests: tests.size, blocks: blocks.map((b) => ({ id: b.id, kind: b.kind, go: b.go, error: errors[b.id] || null })), reg: reg && loaded ? { macro: reg.macro.map((x) => x[0]), widget: reg.widget.map((x) => x[0]), block: reg.block.map((x) => x[0]), filter: reg.filter.map((x) => x[0]), sorter: reg.sorter.map((x) => x[0]), command: reg.command.map((x) => x[0]), exporter: reg.exporter.map((x) => x[0]), importer: reg.importer.map((x) => x[0]) } : null, listing: listing() }),
      forgetLeave() { approved.clear(); keep(); },
      // (as in a browser that will not start a worker in the frame: for tests)
      goDirect() { direct = true; build(); },
      widgets: () => widgetList.filter((e) => e.list && e.seen).map((e) => ({ name: e.name, args: e.args, note: e.block, at: e.seen, fence: !!e.fence })),
      picker: null,
    };
  })();

  const fileName = () => decodeURIComponent(location.pathname.split('/').pop() || '') || 'kubushka.html';
  const here = location.protocol + '//' + location.host + location.pathname;
  const newStamp = () => Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 8);
  const stopped = () => new DOMException('not allowed', 'AbortError');

  function download(html, name) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(html instanceof Blob ? html : new Blob([html], { type: 'text/html' }));
    // (opened from the files of a phone, a page may have an address that ends in no name at all)
    a.download = name || savedName();
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  }

  // The file a notebook was saved to is remembered by the browser, under the
  // address the notebook was opened from.
  const shelf = () => new Promise((res) => {
    try {
      const r = indexedDB.open('kubushka', 2);
      r.onupgradeneeded = () => { for (const n of ['files', 'loose']) if (!r.result.objectStoreNames.contains(n)) r.result.createObjectStore(n); };
      r.onsuccess = () => res(r.result);
      r.onerror = () => res(null);
    } catch (_) { res(null); }
  });
  async function remembered() {
    const db = await shelf();
    if (!db) return null;
    return new Promise((res) => {
      try {
        const q = db.transaction('files').objectStore('files').get(here);
        q.onsuccess = () => res(q.result || null);
        q.onerror = () => res(null);
      } catch (_) { res(null); }
    });
  }
  async function remember(h) {
    const db = await shelf();
    try { if (db) db.transaction('files', 'readwrite').objectStore('files').put(h, here); } catch (_) { /* a file that cannot be kept is asked for again */ }
  }

  // Which state of which notebook a page of HTML is: the stamp its notes carry.
  function stampIn(html) {
    try {
      const doc = new DOMParser().parseFromString(html, 'text/html');
      const store = doc.getElementById('store'), prog = doc.getElementById('wasm');
      if (!store || !prog) return null;
      return stampOf(store.textContent, prog.textContent);
    } catch (_) { return null; }
  }

  // (the same, without reading the whole page as a page: its notes are the first thing in it that is called so)
  const STORE = '<scr' + 'ipt type="application/json" id="store">';
  function stampAt(html) {
    const at = html.indexOf(STORE);
    const id = at < 0 ? null : stampIdOf(html.slice(at + STORE.length, at + STORE.length + 400));
    return id && id !== '0' ? id : stampIn(html);
  }

  // What the file behind a handle holds now, if it is no longer the notebook that was
  // opened here - null if it still is. (An empty file is: it was just made to be written to.)
  async function elsewhere(h) {
    if ((await h.queryPermission({ mode: 'readwrite' })) !== 'granted' && (await h.requestPermission({ mode: 'readwrite' })) !== 'granted') throw stopped();
    const text = await (await h.getFile()).text();
    return text === '' || stampIn(text) === fileStamp ? null : text;
  }

  // Can the notebook be sent back to where it came from?
  // (asked once; whoever asks while that is under way waits for the answer)
  let putAsked = null;
  function canPut() {
    if (!putAsked) putAsked = (async () => {
      if (!/^https?:$/.test(location.protocol)) { dav = false; return; }
      let can = false;
      try {
        const r = await fetch(here, { method: 'OPTIONS', cache: 'no-store' });
        can = r.ok && (r.headers.has('dav') || /\bPUT\b/i.test(r.headers.get('allow') || ''));
        if (can) etag = (await fetch(here, { method: 'HEAD', cache: 'no-store' })).headers.get('etag');
      } catch (_) { can = false; }
      dav = can;
    })();
    return putAsked.then(() => !!dav);
  }
  // true: written; false: not possible here; 'changed': somebody else has written it meanwhile
  // (`again`: it is tried again later - a place that did not take it this once is still the place)
  async function sendBack(html, again) {
    if (!(await canPut())) return false;
    const headers = { 'Content-Type': 'text/html; charset=utf-8' };
    if (etag) headers['If-Match'] = etag;
    const r = await fetch(here, { method: 'PUT', headers, body: html });
    if (r.status === 412) return 'changed';
    if (!r.ok) { if (!again) dav = false; return false; }
    etag = r.headers.get('etag');
    if (!etag) try { etag = (await fetch(here, { method: 'HEAD', cache: 'no-store' })).headers.get('etag'); } catch (_) { etag = null; }
    return true;
  }

  function save() { return inTurn(() => saveNow(false)); }
  // (`quiet`: by itself, with nobody asked and nothing said - only where the notebook can be written
  // without a question, and only over what was last seen there. It says: true - written; false - it
  // could not be; null - there was nothing to do, or no way; 'later' - what lies there is another state
  // by now, and that is taken in first.)
  async function saveNow(quiet) {
    let how = null;
    if (quiet) {
      if (!ex.changed() && !loose) return null;
      if (await canPut()) how = 'put';
      else if (handle && handle.queryPermission && (await handle.queryPermission({ mode: 'readwrite' })) === 'granted') how = 'handle';
      else return null;
      try {
        if (how === 'put') {
          if (!sure) return 'later';
          const mark = (await fetch(here, { method: 'HEAD', cache: 'no-store' })).headers.get('etag');
          if (mark && etag && mark !== etag) return 'later';
        } else if (seen === null || markOf(await handle.getFile()) !== seen) return 'later';
      } catch (_) { return false; }
    }
    const stamp = newStamp();
    // (a notebook that is written into its file has a name for links from then on)
    if (ex.touched()) ex.name_for_links();
    // (what the file holds until now becomes an earlier version)
    if (ex.touched()) await keepVersion();
    if (quiet) sparse();
    // (what is written from here on, while the file is on its way, is not in it)
    let rev = ex.rev(), store = ex.touched() ? exportStore(stamp) : null;
    let html = lock ? await lockedPage(store, true) : page(store, true);
    let ok = false, taken = false;
    // What somebody else has saved there meanwhile - on another computer, in another
    // window - is taken in note by note, and all of it is what is written.
    const takeIn = async (other) => {
      if (!other || stampIn(other) === null || !(await mergeWith(other))) return false;
      rev = ex.rev();
      store = exportStore(stamp);
      html = lock ? await lockedPage(store, true) : page(store, true);
      taken = true;
      return true;
    };
    if (quiet) {
      try {
        if (how === 'put') {
          const sent = await sendBack(html, true);
          if (sent === 'changed') return 'later';
          ok = sent === true;
        } else {
          const w = await handle.createWritable();
          await w.write(html);
          await w.close();
          try { seen = markOf(await handle.getFile()); } catch (_) { seen = null; }
          ok = true;
        }
      } catch (_) { ok = false; }
    } else try {
      let sent = await sendBack(html);
      for (let i = 0; sent === 'changed' && i < 3; i++) {
        let other = null;
        try {
          // (the mark of what lies there is asked for first: if it is saved once more
          // while it is read, the next writing is refused again, and it is read again)
          const mark = (await fetch(here, { method: 'HEAD', cache: 'no-store' })).headers.get('etag');
          const r = await fetch(here, { cache: 'no-store' });
          if (r.ok) { other = await r.text(); etag = r.headers.get('etag') || mark || etag; }
        } catch (_) { /* then it is as it was: not written over */ }
        if (!(await takeIn(other))) break;
        sent = await sendBack(html);
      }
      if (sent === true) {
        ok = true;
      } else if (window.showSaveFilePicker) {
        let changed = sent === 'changed';
        if (handle && !changed) {
          try {
            const other = await elsewhere(handle);
            if (other !== null && !(await takeIn(other))) changed = true;
          } catch (err) { if (err && err.name === 'AbortError') throw err; handle = null; }
        }
        if (changed) {
          // not over somebody else's work: say so, and ask where this is to go
          handle = null;
          tellSaved(2);
        }
        const asked = !handle;
        if (asked) handle = await window.showSaveFilePicker({ id: 'kubushka', suggestedName: fileName(), types: [{ description: fileKind, accept: { 'text/html': ['.html'] } }] });
        const w = await handle.createWritable();
        await w.write(html);
        await w.close();
        try { seen = markOf(await handle.getFile()); } catch (_) { seen = null; }
        // (a file of another name is a copy: this notebook is not that file)
        if (asked && handle.name === fileName()) remember(handle);
        ok = true;
      } else {
        if (sent === 'changed') tellSaved(2);
        download(html);
        ok = true;
      }
    } catch (err) {
      if (!err || err.name !== 'AbortError') {
        handle = null;
        try { download(html); ok = true; } catch (_) { /* nothing more to try */ }
      }
    }
    if (ok && store !== null) {
      storeEl.textContent = store;
      fileStamp = stamp;
      dropDraft();
    }
    // (a file put in while the notebook was on its way is not in what was written)
    if (ok && (!quiet || ex.rev() === rev)) { loose = false; dropLoose(); }
    if (!quiet) tellSaved(!ok ? 0 : taken ? 3 : 1, rev);
    else if (ok) tellSaved(4, rev);
    // (and what was written meanwhile is a draft again)
    if (ok) draftRev = rev;
    return ok;
  }

  // ---------------------------------------------------------------- the other notebooks of the folder

  // Where the notebook is opened by the launcher or the app, they answer at its own address,
  // under `.kubushka/`: which notebooks lie in the folder (`books`), what the notes of one of them
  // are called (`names`), which notes of others link here (`in`) - and they open another
  // notebook where a link leads (`go`), and give one a name for links (`name`). Anywhere else
  // nobody answers there, and the program says, of a link into another notebook, where it leads.
  const library = {
    // (all of it asked for, with what goes with it in the address: a phone's app sees no more of a question than that)
    async call(path, said = {}) {
      const q = new URLSearchParams(said).toString();
      const r = await fetch('.kubushka/' + path + (q ? '?' + q : ''), { cache: 'no-store' });
      if (!r.ok) throw new Error(String(r.status));
      return r.status === 204 ? null : r.json();
    },
    tell(what) { if (ex) ex.library(...put(JSON.stringify(what)), now()); },
    // (asked when the notebook is opened, when it is come back to, and when the launcher says the folder has changed)
    // (`first`: the first asking, as long as it is not answered - whether somebody answers is what it says in the end)
    first: null,
    async look() {
      if (!dav) return false;
      try {
        const books = await library.call('books');
        if (!books || !Array.isArray(books.books)) return false;
        library.tell(books);
        library.tell({ in: (await library.call('in')).in || [] });
        return true;
      } catch (_) { return false; /* nobody answers: there is no folder to speak of */ }
    },
    async ask(kind, what) {
      try {
        if (kind === 1) {
          const [id, to] = what.split('\t');
          await library.call('go', { id, to: to || '' });
        } else if (kind === 2) {
          const r = await library.call('names', { id: what });
          library.tell({ of: what, names: (r && r.names) || [] });
        } else if (kind === 3) {
          const r = await library.call('name', { file: what });
          library.tell(r && r.id ? { file: what, named: r.id } : { refused: what });
        } else if (kind === 4) {
          const [file, to, id] = what.split('\t');
          // (a notebook just opened has not heard from its folder yet: that is waited for, and the folder asked)
          if (library.first && id && await library.first) {
            try { await library.call('go', { id, to: to || '' }); } catch (_) { library.tell({ nowhere: id }); }
            return;
          }
          // (in a browser alone: the other notebook's file, beside this one, in a tab of its own)
          // (said a moment later: the program is in the middle of following the link, and is not to be told now)
          if (!file) { setTimeout(() => library.tell({ nowhere: id || '' }), 0); return; }
          const at = new URL(encodeURIComponent(file), location.href);
          if (to) at.hash = 'go=' + encodeURIComponent(to);
          window.open(at.href, '_blank', 'noopener');
        }
      } catch (_) {
        if (kind === 3) library.tell({ refused: what });
        else if (kind === 1) library.look();
      }
    },
  };
  document.addEventListener('visibilitychange', () => { if (!document.hidden) library.look(); });
  function goWhereSaid() {
    const m = /^#go=(.*)$/.exec(location.hash || '');
    if (!m || !ex) return;
    let what = m[1];
    try { what = decodeURIComponent(what); } catch (_) { /* as it is written */ }
    // (said once: the address is the notebook's again, so that the same place can be asked for again)
    try { history.replaceState(null, '', location.pathname + location.search); } catch (_) { /* a page that may not */ }
    ex.go_deep(...put(what), now());
  }

  // ---------------------------------------------------------------- what is saved elsewhere meanwhile

  // The file may be written while the notebook lies open: on another computer, and
  // carried here by whatever keeps the two folders alike. So the notebook looks at its
  // file now and then - and at once, when whoever holds the file says it has changed
  // (`lookAgain`). What it finds there is taken in note by note, as at saving. If
  // nothing was unsaved here, the notebook then is what the file is; if something
  // was, it holds both, and that is still to be saved.
  // Nothing of this goes by how the file got there. A file that is half written is
  // waited for; one that is no notebook is left alone; and nothing changes under the
  // hands of a reader who is writing - it waits until the note is left.
  let watching = true, sure = false, owed = false, lastLook = 0, dull = null, halves = 0, seen = null;
  const markOf = (f) => f.lastModified + '-' + f.size;
  const whole = (text) => /<\/html>\s*$/i.test(text.slice(-200));
  // (a file close by is looked at often: it costs nothing. A server far away, less often -
  // and whoever holds the file may say how often)
  const near = /(^|\.)localhost$|^127\.|^\[::1\]$/.test(location.hostname);
  const pace = () => { const h = window.__kubushkaHost; return (h && h.pace > 0 && +h.pace) || (near || !dav ? 3000 : 15000); };
  // What lies there now, if it is not what was last seen there: its mark, and all of it.
  async function lookAtFile() {
    if (await canPut()) {
      // (the mark is asked for before the file: if that is written once more while it is
      // read, the mark is an old one, and the file is looked at again)
      const mark = (await fetch(here, { method: 'HEAD', cache: 'no-store' })).headers.get('etag');
      // (the first time it is read whatever its mark: the page cannot know which state it was opened from)
      if (!mark || mark === dull || (sure && mark === etag)) return null;
      const r = await fetch(here, { cache: 'no-store' });
      return r.ok ? { mark, text: await r.text(), dav: true } : null;
    }
    if (handle && handle.queryPermission && (await handle.queryPermission({ mode: 'readwrite' })) === 'granted') {
      const f = await handle.getFile(), mark = markOf(f);
      return mark === seen || mark === dull ? null : { mark, text: await f.text(), dav: false };
    }
    return null;
  }
  // (says whether something was taken in)
  function lookAgain() {
    return inTurn(async () => {
      lastLook = performance.now();
      // (not under the hands of whoever is writing, and not while a password is asked for)
      if (!ex || ex.busy() || $('lock')) { owed = true; return false; }
      owed = false;
      let got = null;
      try { got = await lookAtFile(); } catch (_) { /* not to be reached just now: it is looked at again */ }
      if (!got) return false;
      const mind = () => { if (got.dav) { etag = got.mark; sure = true; } else seen = got.mark; };
      const stamp = whole(got.text) ? stampAt(got.text) : null;
      if (stamp === null) {
        // (half a file: it is being written, or carried over. It is looked at again in a
        // moment - and what stays that way is no notebook, and is left alone as at saving)
        if (++halves < 6) owed = true; else { halves = 0; dull = got.mark; }
        return false;
      }
      halves = 0;
      // (the same state: the file was touched, or it is what was written from here)
      if (stamp === fileStamp) { mind(); return false; }
      if (ex.busy()) { owed = true; return false; }
      const clean = !ex.changed() && !loose;
      let copy = null;
      try { copy = await readCopy(got.text, true); } catch (_) { /* under another lock, or broken */ }
      // (nothing unsaved here, and the file is under another lock or carries another
      // program: then it is opened anew, as the file it now is)
      if (clean && (!copy || copy.locked !== !!lock || copy.wasm !== $('wasm').textContent)) {
        dropDraft();
        watching = false;
        location.reload();
        return true;
      }
      if (!copy) { dull = got.mark; return false; }
      // (what the file held until now becomes an earlier version, as at saving)
      await keepVersion();
      try { await takeCopy(copy, { clean }); } catch (_) { dull = got.mark; return false; }
      sparse();
      storeEl.textContent = copy.store;
      fileStamp = stamp;
      mind();
      if (clean) {
        dropDraft();
        draftRev = ex.rev();
      } else {
        // (what is unsaved here now belongs to this state of the file: its draft is written anew)
        await resealLoose(lock);
        draftRev = -1;
        writeDraft();
      }
      return true;
    });
  }
  setInterval(() => {
    if (!watching || document.hidden) return;
    if (owed || performance.now() - lastLook >= pace()) lookAgain().catch(() => {});
  }, 1000);
  document.addEventListener('visibilitychange', () => { if (watching && !document.hidden) lookAgain().catch(() => {}); });
  addEventListener('online', () => { owed = true; });

  // ---------------------------------------------------------------- saved by itself

  // Whoever holds the notebook - the launcher, the app - may have it saved unasked, if its reader wants
  // that: `__kubushkaAuto` says after how many thousandths of a second in which nothing was written.
  // Then it is saved a moment after the writing stops (a note need not be left for that), now and then
  // while the writing goes on and on, and when the notebook is put aside. Only where it can be written
  // without a question: never as a download, never with a window that asks where to. Not over what
  // somebody else has saved there meanwhile - that is taken in first, as above - and not in the middle of
  // a stroke, a look back or a talk. What cannot be written is said once, and tried again, less and less often.
  let autoRev = -1, autoQuiet = 0, autoSince = 0, autoNext = 0, autoFails = 0, autoBusy = false;
  function saveItself(leaving) {
    const wait = Math.max(0, +window.__kubushkaAuto || 0);
    if (!wait || !ex || autoBusy) return;
    const t = performance.now(), rev = ex.rev();
    if (rev !== autoRev) { autoRev = rev; autoQuiet = t; }
    if (!ex.changed() && !loose) { autoSince = 0; return; }
    if (!autoSince) autoSince = t;
    if ((ex.busy() & 2) || $('lock') || t < autoNext) return;
    if (leaving !== true && t - autoQuiet < wait && t - autoSince < 20 * wait) return;
    autoBusy = true;
    inTurn(() => saveNow(true)).then((r) => {
      const t = performance.now();
      if (r === 'later') {
        autoNext = t + 2000;
        owed = true;
        lookAgain().catch(() => {});
      } else if (r === false) {
        if (!autoFails++) tellSaved(0);
        autoNext = t + Math.min(60000, 5000 * 2 ** (autoFails - 1));
      } else {
        autoFails = 0;
        if (r === true) autoSince = 0;
      }
    }, () => { autoNext = performance.now() + 5000; }).then(() => { autoBusy = false; });
  }
  setInterval(saveItself, 500);
  document.addEventListener('visibilitychange', () => { if (document.hidden) saveItself(true); });

  // Where a page cannot write a file in place - on a phone - every save is one more
  // download. But a phone can hand a file to another app: its file manager, a folder
  // in the cloud, a letter. That counts as saved, as a download does.
  // (a plugin may have asked to be told when the notebook has been saved)
  const tellSaved = (how, rev = ex.rev()) => { ex.saved(how, rev); if (how) rooms.event('save', 0); };
  const savedName = () => (/\.html?$/i.test(fileName()) ? fileName() : 'kubushka.html');
  const canShare = () => {
    try { return !!(navigator.share && navigator.canShare && navigator.canShare({ files: [new File(['<!doctype html>'], 'kubushka.html', { type: 'text/html' })] })); } catch (_) { return false; }
  };
  async function handOver() {
    const stamp = newStamp();
    if (ex.touched()) await keepVersion();
    const store = ex.touched() ? exportStore(stamp) : null;
    const html = lock ? await lockedPage(store, true) : page(store, true);
    let ok = false;
    try {
      await navigator.share({ files: [new File([html], savedName(), { type: 'text/html' })], title: savedName().replace(/\.html?$/i, '') });
      ok = true;
    } catch (err) {
      // (the reader thought better of it: nothing is saved. Anything else: the file goes the way a save would send it)
      if (!err || err.name !== 'AbortError') { try { download(html); ok = true; } catch (_) { /* nothing more to try */ } }
    }
    if (ok && store !== null) {
      storeEl.textContent = store;
      fileStamp = stamp;
      dropDraft();
    }
    if (ok) { loose = false; dropLoose(); }
    tellSaved(ok ? 1 : 0);
    if (ok) draftRev = ex.rev();
  }

  // ---------------------------------------------------------------- a draft, in case the tab closes

  // Changes are kept in the browser's storage until they are saved to the file.
  // A draft belongs to one state of one file and is ignored by any other.
  const draftKey = 'kubushka:' + location.pathname;
  const hash = (s) => {
    let h = 2166136261;
    for (let i = 0; i < s.length; i += 7) h = Math.imul(h ^ s.charCodeAt(i), 16777619);
    return (h >>> 0).toString(36);
  };
  // (a notebook that was never saved is known by the program it carries)
  function stampOf(storeText, wasmText) {
    let stamp = '';
    try { stamp = JSON.parse(storeText).stamp || ''; } catch (_) { /* a broken store starts a fresh notebook */ }
    return stamp || 'new:' + hash(wasmText);
  }
  let fileStamp = stampOf(storeEl.textContent, $('wasm').textContent), fileRev = 0, draftRev = 0;
  try { fileRev = JSON.parse(storeEl.textContent).rev || 0; } catch (_) { /* as above */ }

  // (the draft of a notebook under lock is sealed like its file; one that was locked
  // but not yet saved is opened with the password it was given)
  async function readDraft() {
    try {
      const d = JSON.parse(localStorage.getItem(draftKey) || 'null');
      if (!d) return null;
      // (the file has gone on since - it was saved elsewhere. The state this draft was written on
      // tells what the draft changed: the file may still keep it, and the draft carries it. Then
      // both are kept, note by note - `onto`: that state)
      const aside = d.base !== fileStamp, kept = aside ? versions().find((el) => el.dataset.version === d.base) : null;
      if (aside ? !kept && typeof d.from !== 'string' : !(d.rev > fileRev)) return null;
      let key = null;
      if (typeof d.json !== 'string') {
        if (typeof d.sealed !== 'string') return null;
        const got = await unlockWith(unbase64(d.salt), unbase64(d.sealed), true);
        if (!got) return null;
        lock = { pass: got.pass, salt: got.salt, key: got.key };
        d.json = dec.decode(got.plain);
        key = got.key;
      }
      if (aside) {
        d.onto = kept ? await versionText(kept) : null;
        if (d.onto === null) {
          const z = unbase64(d.from);
          d.onto = dec.decode(await through(key ? await unseal(z, key) : z, new DecompressionStream('deflate-raw')));
        }
      }
      return d;
    } catch (_) { /* no storage, no draft */ }
    return null;
  }
  // The files put in since the last save are part of the draft: they are kept where
  // the browser keeps large things, each under the address of the page and its name.
  const looseRange = () => IDBKeyRange.bound(draftKey + '\n', draftKey + '\n\uffff');
  async function keepLoose(name, mime, bytes) {
    const db = await shelf();
    if (!db) return false;
    const held = lock ? { bytes: await seal(bytes), sealed: true } : { bytes, sealed: false };
    return new Promise((res) => {
      try {
        const tx = db.transaction('loose', 'readwrite');
        tx.objectStore('loose').put({ base: fileStamp, name, mime, ...held }, draftKey + '\n' + name);
        tx.oncomplete = () => res(true);
        tx.onerror = tx.onabort = () => res(false);
      } catch (_) { res(false); }
    });
  }
  async function dropLoose() {
    const db = await shelf();
    try { if (db) db.transaction('loose', 'readwrite').objectStore('loose').delete(looseRange()); } catch (_) { /* nothing to drop */ }
  }
  async function looseFiles() {
    const db = await shelf();
    if (!db) return [];
    return new Promise((res) => {
      try {
        const q = db.transaction('loose').objectStore('loose').getAll(looseRange());
        q.onsuccess = () => res(q.result || []);
        q.onerror = () => res([]);
      } catch (_) { res([]); }
    });
  }
  // (`before`: the lock they were kept under until now)
  async function resealLoose(before) {
    for (const f of await looseFiles()) {
      try { await keepLoose(f.name, f.mime, f.sealed ? await unseal(f.bytes, before.key) : f.bytes); } catch (_) { /* it stays as it is */ }
    }
  }
  async function takeLoose(base = fileStamp) {
    for (const f of await looseFiles()) {
      if (f.base !== base || attachments.has(f.name)) continue;
      try {
        const bytes = f.sealed ? await unseal(f.bytes, lock.key) : f.bytes;
        const el = document.createElement('script');
        el.type = 'application/octet-stream';
        el.dataset.file = f.name;
        el.dataset.mime = f.mime || '';
        el.textContent = base64(bytes);
        $('wasm').before(el, '\n');
        keep(el);
      } catch (_) { /* sealed with a key that is not in use: it stays where it is */ }
    }
  }
  // The draft is the whole notebook, written in one go - a pause that grows with the
  // notebook. So it is written when the hands rest (or, if they never do, twice a minute).
  let lastAct = 0, lastDraft = 0;
  for (const kind of ['pointerdown', 'pointermove', 'keydown', 'input', 'wheel']) addEventListener(kind, () => { lastAct = performance.now(); }, { capture: true, passive: true });
  function draftWhenIdle() {
    const t = performance.now();
    if (t - lastAct > 1200 || t - lastDraft > 30000) writeDraft();
  }
  // A draft carries the state it was written on, packed (and sealed, under a password): the file may
  // be saved elsewhere many times before the notebook is opened here again, and keep that state no longer.
  let under = null, packing = null;
  const underOf = (stamp) => (under && under.stamp === stamp && under.lock === lock ? under.text : undefined);
  function packUnder() {
    const stamp = fileStamp, l = lock;
    if (underOf(stamp) !== undefined || packing === stamp) return;
    packing = stamp;
    (async () => {
      const z = new Uint8Array(await through(enc.encode(storeEl.textContent), new CompressionStream('deflate-raw')));
      const text = flat(l ? await seal(z) : z);
      if (lock !== l) return;
      under = { stamp, lock: l, text };
      // (a draft that was written meanwhile is given it)
      const d = JSON.parse(localStorage.getItem(draftKey) || 'null');
      if (d && d.base === stamp && !d.from && stamp === fileStamp) localStorage.setItem(draftKey, JSON.stringify({ ...d, from: text }));
    })().catch(() => { /* then the draft goes by what the file keeps */ }).then(() => { if (packing === stamp) packing = null; });
  }
  function writeDraft() {
    if (!ex || ex.rev() === draftRev) return;
    lastDraft = performance.now();
    draftRev = ex.rev();
    packUnder();
    const d = { base: fileStamp, rev: draftRev }, json = exportStore(fileStamp);
    const write = (more) => { try { localStorage.setItem(draftKey, JSON.stringify({ ...d, ...more, from: underOf(d.base) })); } catch (_) { /* full or forbidden */ } };
    if (!lock) { write({ json }); return; }
    const salt = flat(lock.salt);
    seal(enc.encode(json)).then((b) => write({ sealed: flat(b), salt })).catch(() => {});
  }
  function dropDraft() {
    try { localStorage.removeItem(draftKey); } catch (_) { /* nothing to drop */ }
  }

  // ---------------------------------------------------------------- start

  const wasm = unbase64($('wasm').textContent);
  ex = (await WebAssembly.instantiate(wasm, { env })).instance.exports;
  resize(true);
  for (const path in sources) ex.add_source(...put(path), ...put(sources[path]));
  // a notebook under lock is opened with its password - and then is like any other
  const stub = stubOf(storeEl.textContent);
  if (stub) {
    await openOwn(stub);
    fileStamp = stampOf(storeEl.textContent, $('wasm').textContent);
    try { fileRev = JSON.parse(storeEl.textContent).rev || 0; } catch (_) { /* as above */ }
  }
  const draft = await readDraft();
  if (draft) await takeLoose(draft.base); else dropLoose();
  ex.load(...put(draft && !draft.onto ? draft.json : storeEl.textContent));
  if (lock) ex.lock_state(3, now());
  if (draft && !draft.onto) ex.unsaved();
  draftRev = ex.rev();
  if (draft && draft.onto) {
    const from = draft.onto;
    // (a draft may outlive the saving that took it in: a browser lays down what a page keeps
    // some seconds late, and may be stopped before it has. Such a draft brings nothing to the
    // state that was saved after it was written, or to a later one - and is let go)
    let old = false;
    for (const el of versions()) {
      if (old || !(whenOf(el.dataset.version) > whenOf(draft.base))) continue;
      old = !ex.brings(...put(from + '\n' + (await versionText(el)) + '\n' + draft.json));
    }
    // what was written here and never saved, on a file that was saved elsewhere since:
    // the file as it is now, and the draft taken in - both come from the state it kept
    if (!old) ex.taken(...put(from + '\n' + draft.json), 2, now());
    if (ex.changed()) {
      await resealLoose(lock);
      draftRev = -1;
    } else {
      // (the file holds all of it already - a saving that got there after all: nothing is unsaved)
      dropDraft();
      dropLoose();
      draftRev = ex.rev();
    }
  }
  setInterval(draftWhenIdle, 1500);
  // where this notebook was saved to the last time, and whether it can be sent back
  remembered().then((h) => { if (h && !handle && h.name === fileName()) handle = h; });
  // (until it is known whether a folder answers, a link into another notebook waits for that: see `library.ask`)
  library.first = canPut().then(() => library.look(), () => false);
  library.first.then(() => { library.first = null; });
  // an address may say where in the notebook to go: `kubushka.html#go=^b12` (see `go_deep`)
  goWhereSaid();
  addEventListener('hashchange', goWhereSaid);
  addEventListener('pagehide', writeDraft);
  document.addEventListener('visibilitychange', () => { if (document.hidden) writeDraft(); });

  // ---------------------------------------------------------------- hands

  const mods = (e) => (e.shiftKey ? 1 : 0) | (e.ctrlKey || e.metaKey ? 2 : 0) | (e.altKey ? 4 : 0);
  const kind = { mouse: 0, touch: 1, pen: 2 };
  // (with each: when the hand did it - the page may get to it later, see `pointer` in lib.rs)
  const point = (k, e) => ex.pointer(k, e.pointerId, e.clientX, e.clientY, e.pressure || 0, kind[e.pointerType] || 0, e.button, mods(e), now(), e.timeStamp > 0 ? e.timeStamp + 1 : 0);
  // The fingers that are down, and where each went down. One of which no more was heard - it
  // was lifted, and no word of it came - would make two of the next finger, which then slides
  // nothing: when a hand begins anew, what is left of the last one is let go.
  const fingersDown = new Map();

  canvas.addEventListener('pointerdown', (e) => {
    e.preventDefault();
    try { canvas.setPointerCapture(e.pointerId); } catch (_) { /* a pointer that is already gone */ }
    if (e.pointerType === 'touch') {
      if (e.isPrimary) {
        for (const [id, at] of fingersDown) if (id !== e.pointerId) ex.pointer(3, id, at[0], at[1], 0, 1, 0, 0, now(), 0);
        fingersDown.clear();
        onField.clear();
      }
      // (a finger that waits on the text field over a note is one of two now: the program is told of it first)
      for (const [id, h] of onField) if (!h.handed && !h.its) lendFinger(id, h);
      fingersDown.set(e.pointerId, [e.clientX, e.clientY]);
    }
    point(0, e);
  });

  // Fingers on the text field that lies over the note being written in (see `h_field`). A tap, a finger
  // held still, two taps: all that is the field's - its caret, its handles, its menu -, as in any field
  // of the device. A finger that sets off at once slides the view, as it would on the paper, and two
  // fingers pinch: those are the program's, handed over as if the canvas had them.
  const onField = new Map();
  const SLOP = 8, OWN_MS = 450;
  function lendFinger(id, h) {
    h.handed = true;
    fingersDown.set(id, [h.x, h.y]);
    ex.pointer(0, id, h.x, h.y, h.pressure, 1, 0, 0, now(), 0);
  }
  quill.addEventListener('pointerdown', (e) => {
    if (!fieldOn || e.pointerType !== 'touch') return;
    if (e.isPrimary) {
      for (const [id, at] of fingersDown) if (id !== e.pointerId) ex.pointer(3, id, at[0], at[1], 0, 1, 0, 0, now(), 0);
      fingersDown.clear();
      onField.clear();
    }
    onField.set(e.pointerId, { x: e.clientX, y: e.clientY, t: performance.now(), pressure: e.pressure || 0, handed: false, its: false });
    // (a second finger, wherever the first is: the two are the program's)
    if (onField.size + fingersDown.size > 1) for (const [id, h] of onField) if (!h.handed && !h.its) lendFinger(id, h);
  });
  quill.addEventListener('pointermove', (e) => {
    const h = onField.get(e.pointerId);
    if (!h || h.its) return;
    if (!h.handed) {
      if (Math.hypot(e.clientX - h.x, e.clientY - h.y) <= SLOP) return;
      // (one that rested first has the field's selection in hand: it goes on choosing words)
      if (performance.now() - h.t > OWN_MS) { h.its = true; return; }
      lendFinger(e.pointerId, h);
    }
    const many = e.getCoalescedEvents ? e.getCoalescedEvents() : [];
    if (many.length > 1) for (const c of many) point(1, c); else point(1, e);
  });
  const offField = (e, kind) => {
    const h = onField.get(e.pointerId);
    onField.delete(e.pointerId);
    if (h && h.handed) { fingersDown.delete(e.pointerId); point(kind, e); }
  };
  quill.addEventListener('pointerup', (e) => offField(e, 2));
  quill.addEventListener('pointercancel', (e) => offField(e, 3));
  // (a finger held on the field has words chosen, or the field's menu up: what it does from now on is the field's)
  quill.addEventListener('contextmenu', () => { for (const h of onField.values()) if (!h.handed) h.its = true; });
  canvas.addEventListener('pointermove', (e) => {
    const many = e.buttons && e.getCoalescedEvents ? e.getCoalescedEvents() : [];
    if (many.length > 1) for (const c of many) point(1, c); else point(1, e);
  });
  canvas.addEventListener('pointerup', (e) => { fingersDown.delete(e.pointerId); point(2, e); });
  canvas.addEventListener('pointercancel', (e) => { fingersDown.delete(e.pointerId); point(3, e); });
  canvas.addEventListener('mousedown', (e) => e.preventDefault());
  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? window.innerHeight : 1;
    ex.wheel(e.clientX, e.clientY, e.deltaX * unit, e.deltaY * unit, mods(e), now());
  }, { passive: false });
  for (const g of ['gesturestart', 'gesturechange']) document.addEventListener(g, (e) => e.preventDefault());

  // Files, addresses and words can be dropped onto the paper, and files pasted.
  addEventListener('dragover', (e) => e.preventDefault());
  addEventListener('drop', (e) => {
    e.preventDefault();
    const dt = e.dataTransfer;
    if (!dt) return;
    if (dt.files && dt.files.length) { takeFiles([...dt.files], e.clientX, e.clientY); return; }
    const link = (dt.getData('text/uri-list') || '').split('\n').find((l) => l && l[0] !== '#');
    if (link && /^https?:/i.test(link.trim())) { ex.attached(...put(link.trim()), e.clientX, e.clientY, 1, now()); return; }
    // (words marked on another page and dragged here: a note of them, where they are let go)
    const words = dt.getData('text/plain');
    if (words && words.trim()) ex.dropped(...put(words), e.clientX, e.clientY, now());
  });
  addEventListener('paste', (e) => {
    const files = e.clipboardData ? [...e.clipboardData.files] : [];
    if (files.length) { e.preventDefault(); takeFiles(files, -1, -1); return; }
    // (words, while nothing is being written in: notes that were copied or cut here are put down
    // again, and anything else is a new note - where the pointer is)
    const el = document.activeElement;
    if (el && (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT' || el.isContentEditable)) return;
    const words = e.clipboardData ? e.clipboardData.getData('text/plain') : '';
    if (!words || !words.trim()) return;
    e.preventDefault();
    ex.pasted(...put(words), now());
  });
  // Files that were put in and could not be kept with the draft live only in this page until it is saved.
  addEventListener('beforeunload', (e) => { if (loose) { e.preventDefault(); e.returnValue = ''; } });

  // A keyboard on a screen may break the line without ever saying that Enter was pressed.
  let entered = false;
  addEventListener('keydown', (e) => {
    if (e.isComposing) return;
    if (e.key === 'Enter') { entered = true; setTimeout(() => { entered = false; }, 0); }
    let done = ex.key(...put(e.key), mods(e), now());
    // a keyboard that writes other letters: the keys still lie where they lie
    if (!done && e.key.length === 1 && e.key.charCodeAt(0) > 127 && /^Key[A-Z]$/.test(e.code)) done = ex.key(...put(e.code[3].toLowerCase()), mods(e), now());
    if (done) e.preventDefault();
  });
  // Letting go of Ctrl lets a die that was being turned or zoomed come to rest.
  addEventListener('keyup', (e) => ex.key_up(...put(e.key), now()));
  addEventListener('blur', () => ex.key_up(...put('Control'), now()));

  // The hidden text field does the typing: keyboards, input methods, paste and
  // dictation all work as they do anywhere. The program is told what the text is.
  const offsets = () => {
    const v = quill.value, s = quill.selectionStart, e = quill.selectionEnd;
    return [enc.encode(v.slice(0, s)).length, enc.encode(v.slice(0, e)).length, quill.selectionDirection === 'backward' ? 1 : 0];
  };
  // (the field over a note is measured first: the program follows its caret, not one of its own)
  quill.addEventListener('input', () => { reshape(); ex.editor_input(...put(quill.value), ...offsets(), now()); });
  // ... then the line break itself is the news: the program is asked what Enter does here - go on with
  // a list, take what was typed to find a note - before the field breaks the line on its own.
  quill.addEventListener('beforeinput', (e) => {
    if (entered || e.isComposing || (e.inputType !== 'insertLineBreak' && e.inputType !== 'insertParagraph')) return;
    if (ex.key(...put('Enter'), 0, now())) e.preventDefault();
  });
  document.addEventListener('selectionchange', () => {
    if (document.activeElement !== quill) return;
    reshape();
    ex.editor_sel(...offsets(), now());
    // (words chosen under a finger that is held on the field: what that finger does from now on is the field's)
    if (quill.selectionStart !== quill.selectionEnd) for (const h of onField.values()) if (!h.handed) h.its = true;
  });

  // A keyboard on the screen covers the foot of the window without making the window smaller. The
  // program is told how much of it: it puts its buttons away for as long, and keeps the line being
  // written above the keyboard. (A program that shows this page - an app on a phone - may know of a
  // keyboard the browser does not tell of: it says so with `kubushka.cover`, and that holds until it
  // says otherwise.)
  const vv = window.visualViewport;
  let toldCover = 0;
  const covered = () => {
    const c = vv && Math.abs(vv.scale - 1) < 0.02 ? window.innerHeight - vv.height - vv.offsetTop : 0;
    ex.cover(Math.max(c > 80 ? c : 0, toldCover), now());
  };
  if (vv) for (const what of ['resize', 'scroll']) vv.addEventListener(what, covered);
  // (1: fingers; 3: fingers, on Android)
  ex.hands(fingers ? (android ? 3 : 1) : 0, now());
  ex.sharing(canShare() ? 1 : 0, now());

  // Dark paper where the device is set to dark - unless the reader has said otherwise: in
  // the address (kubushka.html?paper=light), or with the button, which this browser remembers
  // for as long as it is not what the device says anyway.
  const scheme = window.matchMedia ? matchMedia('(prefers-color-scheme: dark)') : null;
  const deviceDark = () => !!(scheme && scheme.matches);
  let paperWish = null;
  try { paperWish = localStorage.getItem('kubushka.paper'); } catch (_) { /* a browser that keeps nothing */ }
  const asked = new URLSearchParams(location.search).get('paper');
  if (asked === 'dark' || asked === 'light') paperWish = asked;
  if (paperWish !== 'dark' && paperWish !== 'light') paperWish = null;
  function choosePaper(dark) {
    paperWish = dark === deviceDark() ? null : dark ? 'dark' : 'light';
    try { if (paperWish) localStorage.setItem('kubushka.paper', paperWish); else localStorage.removeItem('kubushka.paper'); } catch (_) { /* then for this sitting */ }
    setNight(dark);
  }
  // (a style sheet may ask about the device too: every style is asked about anew either way)
  if (scheme) scheme.addEventListener('change', () => setNight(paperWish ? night : deviceDark()));
  if (paperWish ? paperWish === 'dark' : deviceDark()) setNight(true);

  // Esc gives the screen back - and that ends a talk.
  // (and the page says whether it has the whole screen, or can have it: the square in the corner goes by that)
  const wholeScreen = () => (document.fullscreenElement ? 2 : document.fullscreenEnabled && document.documentElement.requestFullscreen ? 1 : 0);
  document.addEventListener('fullscreenchange', () => { ex.whole(wholeScreen(), now()); if (!document.fullscreenElement) ex.talk(0, now()); });
  ex.whole(wholeScreen(), now());
  addEventListener('resize', () => resize(false));
  if (window.matchMedia) {
    const watch = () => matchMedia('(resolution: ' + (window.devicePixelRatio || 1) + 'dppx)').addEventListener('change', () => { resize(false); watch(); }, { once: true });
    watch();
  }
  if (document.fonts && document.fonts.ready) document.fonts.ready.then(schedule);

  // For scripts, tests and the curious: the program, the page as text, and two questions to ask.
  window.kubushka = {
    // (a day as the language spoken writes it - what the program is told when it asks)
    day: (y, m, d) => { const at = ex.out_ptr(); return str(at, env.h_date(y, m, d, at, 96)); },
    numbers: () => { const at = ex.out_ptr(); return str(at, env.h_numbers(at, 96)); },
    ex, serialize, save, sources, media, attachments, takeFiles, takeShared, mergeWith, lookAgain, watch: (on) => { watching = !!on; }, versions, htmlPicture, importFiles, zip, unzip, stamp: () => fileStamp,
    locked: () => !!lock,
    // (a hand with fingers, and a keyboard on the screen: what a phone would say)
    hands: (n) => ex.hands(n, now()), cover: (px) => { toldCover = Math.max(0, +px || 0); covered(); },
    // (dark paper or light, as the button would have it)
    paper: (dark) => choosePaper(!!dark),
    // (is there another app to hand the notebook to? asked again, for a browser that has learnt to)
    sharing: () => { const can = canShare(); ex.sharing(can ? 1 : 0, now()); return can; },
    // (the pieces of program the notebook carries, and how they stand)
    modules: () => rooms.state(),
    forgetLeave: () => rooms.forgetLeave(),
    modulesDirect: () => rooms.goDirect(),
    // (the sheet as words, brought up to date now; and how that stands)
    mirror: () => { mirror.now(); return mirror.state(); },
    widgets: () => rooms.widgets(),
    styled: () => styleList.length - 1,
    // (how many styles move; and - for whoever cannot wait for a frame - what they say now: true if something changed)
    moving: () => live.size,
    // (can the browser's own pictures of a box be used here?)
    pictures: () => pictures,
    moved: () => moved(true),
    inks: () => styleList.slice(1).map((st) => st.color),
    probe: () => { const n = ex.probe(); return JSON.parse(str(ex.out_ptr(), n)); },
    locate: (name) => { const n = ex.locate(...put(name)); return n ? JSON.parse(str(ex.out_ptr(), n)) : null; },
    notes: () => exportStore(fileStamp),
    // (the launcher or the app says that the folder has changed: what is said of the other notebooks is asked anew)
    library: () => library.look(),
    go: (what) => ex.go_deep(...put(String(what || '')), now()),
  };
  schedule();
})();
