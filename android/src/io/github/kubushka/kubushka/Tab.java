package io.github.kubushka.kubushka;

import android.annotation.SuppressLint;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.Message;
import android.util.Base64;
import android.view.View;
import android.webkit.JavascriptInterface;
import android.webkit.JsResult;
import android.webkit.PermissionRequest;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;

/// One open notebook: a browser of its own, without anything of a browser around it.
///
/// A notebook is a page that saves itself by sending itself back to where it came
/// from (see "Saving" in web/boot.js). So each notebook is given an address of its
/// own - http://<id>.kubushka.localhost/<its file's name> - that leads to no network
/// at all, and to no port of the phone either: whatever is asked of such an address
/// is answered here, from the file, and what a notebook sends back is written to that
/// file. It is what launcher/main.js does on a computer, question for question.
final class Tab {
  static final String HOST = ".kubushka.localhost";
  private static final String HTML = "text/html";
  /// More than this is not taken from a page before it is written: no notebook is as long.
  private static final long MOST = 512L << 20;

  /// The notebook a tab shows: where its file is kept, and what it is called there.
  static final class Book {
    final String id, file;
    final Shelf shelf;
    /// One of the folder - or one that lies elsewhere.
    boolean lib;
    /// May its file be written?
    final boolean writable;

    Book(String id, String file, Shelf shelf, boolean lib, boolean writable) {
      this.id = id;
      this.file = file;
      this.shelf = shelf;
      this.lib = lib;
      this.writable = writable;
    }

    String origin() { return "http://" + id + HOST; }
    String address() { return origin() + "/" + Uri.encode(file); }
    String name() { return Library.nameOf(file); }
  }

  final int key;
  final Book book;
  final WebView view;
  private final Main main;
  int color;
  boolean touched, loading = true, ready, locked;
  /// Can the notebook be told of the keyboard of the phone (null: not asked yet)? And how much of it was it told of?
  Boolean covers;
  boolean asking;
  int told;
  /// What was shared with the app and is to go into this notebook, until the notebook says it has it.
  volatile Main.Share share;
  long snapped;
  /// A word that only this notebook's own page is told (see web/book.js).
  private final String secret;
  private final String start;
  /// What the page is handing over: what it is about to send back, and files it hands out.
  private final Map<String, StringBuilder> texts = new HashMap<>();
  private final Map<String, Out> files = new HashMap<>();
  private long held;
  /// A file the notebook carries, opened in a window of its own.
  WebView window;
  /// What tells when the notebook's file is written by somebody else (see `Shelf.watch`), and the
  /// notebook being told: it looks at its file and takes in what it finds there. (It also looks by
  /// itself now and then - see web/boot.js: not every keeper of files tells.)
  private AutoCloseable watch;
  private static final android.os.Handler UI = new android.os.Handler(android.os.Looper.getMainLooper());
  private final Runnable look = () -> { if (!loading) ask("(() => { const n = window.kubushka || window.alea; if (n && n.lookAgain) n.lookAgain(); })()", null); };
  private void changed() {
    // (one writing is told of more than once, and the app's own saving too: the notebook is asked once)
    UI.removeCallbacks(look);
    UI.postDelayed(look, 80);
  }

  private static final class Out {
    String name, mime;
    final ByteArrayOutputStream bytes = new ByteArrayOutputStream();
  }

  @SuppressLint("SetJavaScriptEnabled")
  Tab(Main main, int key, Book book, int color, boolean fresh, boolean locked) {
    this.main = main;
    this.key = key;
    this.book = book;
    this.color = color;
    this.locked = locked;
    byte[] b = new byte[24];
    new SecureRandom().nextBytes(b);
    this.secret = Base64.encodeToString(b, Base64.URL_SAFE | Base64.NO_WRAP | Base64.NO_PADDING);
    this.start = book.address() + (fresh ? "?lang=" + main.lang() : "");
    view = new WebView(main);
    view.setBackgroundColor(main.paper());
    settle(view.getSettings());
    view.addJavascriptInterface(new Door(), "KubushkaBook");
    view.setWebViewClient(new Client());
    view.setWebChromeClient(new Chrome());
    // (the browser in the app has no downloads: what it would fetch is handed over by the page - see web/book.js)
    view.setDownloadListener((url, agent, disposition, mime, length) -> { /* nothing is fetched from here */ });
    // (the reader's name, if the app was told one and the notebook has not been told another: a notebook keeps
    // it in the storage of its address. It is written there by a page of nothing else, before the notebook begins)
    view.loadUrl(main.me().isEmpty() ? start : book.origin() + "/.kubushka/begin");
    try { watch = book.shelf.watch(this::changed); } catch (Exception e) { watch = null; }
  }

  static void settle(WebSettings s) {
    s.setJavaScriptEnabled(true);
    s.setDomStorageEnabled(true);
    s.setDatabaseEnabled(true);
    s.setAllowFileAccess(false);
    s.setAllowContentAccess(false);
    s.setSupportMultipleWindows(true);
    s.setJavaScriptCanOpenWindowsAutomatically(false);
    s.setMediaPlaybackRequiresUserGesture(true);
    s.setSupportZoom(false);
    s.setBuiltInZoomControls(false);
    s.setTextZoom(100);
    s.setGeolocationEnabled(false);
    s.setSaveFormData(false);
    s.setMixedContentMode(WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE);
  }

  /// Ask the notebook's page something; `then` hears the answer as JSON (or "null").
  void ask(String code, ValueCallback<String> then) {
    try { view.evaluateJavascript(code, then); } catch (Exception e) { if (then != null) then.onReceiveValue("null"); }
  }

  void close() {
    UI.removeCallbacks(look);
    if (watch != null) try { watch.close(); } catch (Exception e) { /* it tells no more */ }
    watch = null;
    if (window != null) main.shut(this);
    try {
      view.stopLoading();
      view.setWebViewClient(new WebViewClient());
      view.setWebChromeClient(null);
      view.removeJavascriptInterface("KubushkaBook");
      view.destroy();
    } catch (Exception e) { /* gone already */ }
  }

  /// The notebook is handed what was shared with the app: told what there is, it fetches the files from
  /// its own address and lays everything on a die that holds nothing yet. (Asked again when the page has
  /// loaded: before that there is nobody to tell.)
  void give() {
    final Main.Share s = share;
    if (s == null || s.told || loading) return;
    ask("(window.__kubushkaHost && __kubushkaHost.take) ? (__kubushkaHost.take(" + s.forBook(book.writable) + "), true) : false", (v) -> { if ("true".equals(v)) s.told = true; else main.shared(this, s.token, -1); });
  }

  void reload() {
    final Main.Share s = share;
    if (s != null) s.told = false;
    loading = true;
    ready = false;
    covers = null;
    asking = false;
    told = 0;
    view.loadUrl(book.address());
  }

  // ---------------------------------------------------------------- the notebook's address

  private static WebResourceResponse no(int status) {
    String why = status == 403 ? "Forbidden" : status == 404 ? "Not Found" : status == 405 ? "Method Not Allowed" : status == 412 ? "Precondition Failed" : status == 422 ? "Unprocessable Content" : status == 400 ? "Bad Request" : "Internal Server Error";
    return new WebResourceResponse(null, null, status, why, new HashMap<>(), new ByteArrayInputStream(new byte[0]));
  }

  private static String header(WebResourceRequest q, String name) {
    Map<String, String> h = q.getRequestHeaders();
    if (h == null) return null;
    for (Map.Entry<String, String> e : h.entrySet()) if (name.equalsIgnoreCase(e.getKey())) return e.getValue();
    return null;
  }

  /// The mark of what a file holds: another one whenever it was written.
  private static String mark(Shelf.Item i) {
    return "\"" + Long.toString(i.mtime, 36) + "-" + Long.toString(i.size, 36) + "\"";
  }

  private String begin() {
    String me = org.json.JSONObject.quote(main.me()).replace("<", "\\u003c"), to = org.json.JSONObject.quote(start).replace("<", "\\u003c");
    return "<!DOCTYPE html><meta charset=\"utf-8\"><meta name=\"color-scheme\" content=\"light dark\"><title></title>"
      + "<style>html{background:#ebe5d3}@media(prefers-color-scheme:dark){html{background:#24272f}}</style>"
      + "<script>try{var me=" + me + ";for(var k of['kubushka.me','alea.me'])if(me&&!localStorage.getItem(k))localStorage.setItem(k,me)}catch(e){}location.replace(" + to + ")</script>";
  }

  /// Whatever is asked of an address of the notebooks is answered here. (Called beside
  /// the app's own thread: files are read and written without holding up what is shown.)
  WebResourceResponse serve(WebResourceRequest q) {
    Uri u = q.getUrl();
    String host = u.getHost() == null ? "" : u.getHost().toLowerCase(Locale.ROOT);
    // (anything else is the network's - if there is one)
    if (!host.endsWith(HOST) && !host.equals(HOST.substring(1))) return null;
    String method = q.getMethod() == null ? "GET" : q.getMethod().toUpperCase(Locale.ROOT);
    // Who may ask for a notebook's file, to read it or to write it: the notebook itself,
    // in the tab it is open in - not another notebook, and not a page in a frame of it.
    if (!host.equals(book.id + HOST) || !"http".equals(u.getScheme())) return no(404);
    String origin = header(q, "Origin");
    if (origin != null && !origin.equals(book.origin())) return no(403);
    if (q.isForMainFrame()) {
      if (!method.equals("GET")) return no(405);
      if ("/.kubushka/begin".equals(u.getPath())) {
        Map<String, String> h = new HashMap<>();
        h.put("Cache-Control", "no-store");
        return new WebResourceResponse(HTML, "utf-8", 200, "OK", h, new ByteArrayInputStream(begin().getBytes(StandardCharsets.UTF_8)));
      }
    } else {
      // (a frame that is led to this address is a page being opened, not the notebook asking for its file)
      String accept = header(q, "Accept");
      if (header(q, "Upgrade-Insecure-Requests") != null || (accept != null && accept.toLowerCase(Locale.ROOT).startsWith("text/html"))) return no(403);
    }
    // (what was shared with the app, for the notebook it is to go into - and for nobody else)
    final String asked = u.getPath() == null ? "" : u.getPath();
    if (asked.startsWith("/.kubushka/shared/")) {
      final Main.Share s = share;
      final String[] part = asked.substring(18).split("/");
      java.io.File f = null;
      if (s != null && method.equals("GET") && !q.isForMainFrame() && part.length == 2 && part[0].equals(s.token)) try { f = s.files.get(Integer.parseInt(part[1])); } catch (RuntimeException e) { f = null; }
      if (f == null) return no(404);
      Map<String, String> sh = new HashMap<>();
      sh.put("Cache-Control", "no-store");
      try { return new WebResourceResponse("application/octet-stream", null, 200, "OK", sh, new java.io.FileInputStream(f)); } catch (IOException e) { return no(404); }
    }
    // (what a notebook of the folder may ask of the others: see `Main.shelfAnswer`)
    if (asked.startsWith("/.kubushka/")) {
      if (!method.equals("GET") || q.isForMainFrame()) return no(405);
      String said = main.shelfAnswer(this, asked.substring(11), u);
      if (said == null) return no(404);
      Map<String, String> jh = new HashMap<>();
      jh.put("Cache-Control", "no-store");
      if (said.isEmpty()) return new WebResourceResponse(null, null, 204, "No Content", jh, new ByteArrayInputStream(new byte[0]));
      return new WebResourceResponse("application/json", "utf-8", 200, "OK", jh, new ByteArrayInputStream(said.getBytes(StandardCharsets.UTF_8)));
    }
    if (!book.file.equals(u.getPath() == null || u.getPath().isEmpty() ? null : u.getPath().substring(1))) return no(404);
    Map<String, String> h = new HashMap<>();
    try {
      switch (method) {
        case "OPTIONS":
          h.put("Allow", book.writable ? "GET, HEAD, PUT, OPTIONS" : "GET, HEAD, OPTIONS");
          return new WebResourceResponse(null, null, 204, "No Content", h, new ByteArrayInputStream(new byte[0]));
        case "HEAD":
        case "GET": {
          Shelf.Item now = book.shelf.stat(book.file);
          if (now == null) return no(404);
          h.put("Cache-Control", "no-store");
          if (!book.lib && method.equals("GET")) {
            // (read whole, to know what the mark that goes with it stands for: see `steady`)
            byte[] all = book.shelf.read(book.file);
            h.put("ETag", given(mark(now), all));
            return new WebResourceResponse(HTML, "utf-8", 200, "OK", h, new ByteArrayInputStream(all));
          }
          h.put("ETag", steady(now));
          return new WebResourceResponse(HTML, "utf-8", 200, "OK", h, method.equals("HEAD") ? new ByteArrayInputStream(new byte[0]) : book.shelf.open(book.file));
        }
        case "PUT": {
          // (what is sent was handed over before, under a name the sending carries: see web/book.js)
          String token = header(q, "X-Kubushka-Body");
          StringBuilder body;
          synchronized (texts) {
            body = token == null ? null : texts.remove(token);
            if (body != null) held -= body.length();
          }
          if (!book.writable) return no(405);
          if (origin == null || body == null) return no(400);
          // (not over what somebody else has written there meanwhile: the notebook reads that, and takes it in)
          String wish = header(q, "If-Match");
          Shelf.Item now = book.shelf.stat(book.file);
          if (wish != null && now != null && !wish.equals(steady(now))) return no(412);
          String text = body.toString();
          Core.Info sent = Core.inspect(text);
          if (sent == null) return no(422);
          // (the name for links the file has is the name it keeps, or links into it would lead nowhere. A notebook
          // that carries an earlier Kubushka does not know of names for links and would save itself without one;
          // and one that was open while its file was given a name may have taken another for itself.
          // Asked of the file itself, as it lies there now: what is remembered of it may be older than its name)
          if (book.lib && !sent.locked && now != null) {
            String had = "";
            try { Core.Info there = Core.inspect(new String(book.shelf.read(book.file), StandardCharsets.UTF_8)); if (there != null && there.book != null) had = there.book; } catch (Exception e) { /* not to be read: no name known */ }
            String named = had.isEmpty() || had.equals(sent.book) ? null : Core.withBookId(text, had);
            if (named != null) text = named;
          }
          byte[] all = text.getBytes(StandardCharsets.UTF_8);
          book.shelf.write(book.file, all);
          Shelf.Item then = book.shelf.stat(book.file);
          if (then != null) h.put("ETag", given(mark(then), all));
          main.written(this, text);
          return new WebResourceResponse(null, null, 204, "No Content", h, new ByteArrayInputStream(new byte[0]));
        }
        default:
          return no(405);
      }
    } catch (FileNotFoundException e) {
      return no(404);
    } catch (Exception e) {
      return no(500);
    }
  }

  // A keeper of files far away - a drive that is kept the same on other devices - may say another time, or another
  // length, for a file a moment after it was written, though nobody else has written it. A notebook would take that
  // for somebody else's doing, and take its own file in again with every saving. For a notebook that lies elsewhere
  // the mark it is given therefore stands for what is in the file: for as long as that is what was last read or
  // written here, the mark stays the one that was given - whatever the keeper says of times.
  private String markGiven, markSeen;
  private byte[] sumGiven;

  private static byte[] sum(byte[] data) {
    try { return java.security.MessageDigest.getInstance("SHA-256").digest(data); } catch (Exception e) { return new byte[0]; }
  }

  /// The mark that goes out with these bytes, read or written just now.
  private synchronized String given(String raw, byte[] data) {
    if (book.lib) return raw;
    markGiven = raw;
    markSeen = raw;
    sumGiven = sum(data);
    return raw;
  }

  /// The mark of the file as it lies there now.
  private synchronized String steady(Shelf.Item now) {
    String raw = mark(now);
    if (book.lib || markGiven == null || raw.equals(markSeen)) return book.lib || markGiven == null ? raw : markGiven;
    try {
      if (java.util.Arrays.equals(sum(book.shelf.read(book.file)), sumGiven)) { markSeen = raw; return markGiven; }
    } catch (Exception e) { /* then it is taken for another file */ }
    markGiven = null;
    return raw;
  }

  // ---------------------------------------------------------------- what the page hands over

  private final class Door {
    private boolean mine(String word) { return secret.equals(word); }

    @JavascriptInterface public void begin(String word, String id) {
      if (!mine(word) || id == null) return;
      synchronized (texts) {
        // (one notebook is sent at a time: what was handed over and never sent is let go)
        if (texts.size() > 3) { texts.clear(); held = 0; }
        texts.put(id, new StringBuilder());
      }
    }

    @JavascriptInterface public void part(String word, String id, String piece) {
      if (!mine(word) || piece == null) return;
      synchronized (texts) {
        StringBuilder b = texts.get(id);
        if (b == null) return;
        if (held + piece.length() > MOST) { texts.remove(id); held -= b.length(); return; }
        held += piece.length();
        b.append(piece);
      }
    }

    @JavascriptInterface public void fileBegin(String word, String id, String name, String mime) {
      if (!mine(word) || id == null) return;
      Out o = new Out();
      o.name = name == null ? "" : name;
      o.mime = mime == null ? "" : mime;
      synchronized (files) {
        if (files.size() > 3) files.clear();
        files.put(id, o);
      }
    }

    @JavascriptInterface public void filePart(String word, String id, String base64) {
      if (!mine(word) || base64 == null) return;
      Out o;
      synchronized (files) { o = files.get(id); }
      if (o == null) return;
      try {
        byte[] b = Base64.decode(base64, Base64.DEFAULT);
        synchronized (o) { if (o.bytes.size() + (long) b.length <= MOST) o.bytes.write(b, 0, b.length); }
      } catch (Exception e) { /* not a piece of a file */ }
    }

    @JavascriptInterface public void fileEnd(String word, String id) {
      if (!mine(word)) return;
      Out o;
      synchronized (files) { o = files.remove(id); }
      if (o != null) main.handOut(Tab.this, o.name, o.mime, o.bytes.toByteArray());
    }

    @JavascriptInterface public void fileFailed(String word, String name) {
      if (mine(word)) main.say("not_saved", name == null || name.isEmpty() ? book.name() : name);
    }

    @JavascriptInterface public void shared(String word, String token, int notes) {
      if (mine(word)) main.shared(Tab.this, token, notes);
    }

    @JavascriptInterface public void print(String word) {
      if (mine(word)) main.print(Tab.this);
    }
  }

  /// What joins the page to the app (web/book.js), with the word only this page is told.
  private void join() {
    String js = main.bookScript();
    if (js == null) return;
    ask(js.replace("'KEY'", "'" + secret + "'").replace("'ORIGIN'", "'" + book.origin() + "'").replace("'PACE'", book.shelf.near() ? "3000" : "10000").replace("'AUTO'", String.valueOf(main.autoWait(book))), null);
  }

  /// The notebook is told whether it is to save itself (it reads that where it lies, whenever it gets there).
  void auto() {
    if (!loading) ask("window.__kubushkaAuto = " + main.autoWait(book) + ", 0", null);
  }

  // ---------------------------------------------------------------- what the browser asks the app

  private final class Client extends WebViewClient {
    @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest q) {
      return serve(q);
    }

    @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest q) {
      String url = q.getUrl().toString();
      // (a notebook stays what it is: whatever leads away from it opens elsewhere)
      if (q.isForMainFrame()) {
        if (url.split("[?#]")[0].equals(book.address())) return false;
        main.elsewhere(Tab.this, url);
        return true;
      }
      return false;
    }

    @Override public void onPageStarted(WebView v, String url, Bitmap icon) { told = 0; join(); }
    @Override public void onPageCommitVisible(WebView v, String url) { join(); }

    @Override public void onPageFinished(WebView v, String url) {
      if (url == null || !url.split("[?#]")[0].equals(book.address())) return;
      join();
      loading = false;
      main.loaded(Tab.this);
    }

    @Override public void onReceivedError(WebView v, WebResourceRequest q, android.webkit.WebResourceError e) {
      if (q.isForMainFrame()) { loading = false; main.tellState(); }
    }

    @Override public boolean onRenderProcessGone(WebView v, RenderProcessGoneDetail d) {
      main.lost(Tab.this);
      return true;
    }
  }

  private final class Chrome extends WebChromeClient {
    @Override public boolean onCreateWindow(WebView v, boolean dialog, boolean gesture, Message result) {
      return main.window(Tab.this, result);
    }

    @Override public boolean onShowFileChooser(WebView v, ValueCallback<Uri[]> files, FileChooserParams params) {
      return main.choose(files, params);
    }

    @Override public void onPermissionRequest(PermissionRequest r) {
      // What a notebook may ask of the phone: to hear, for a recording - and that of nobody but the notebook itself.
      String[] what = r.getResources();
      boolean own = r.getOrigin() != null && (book.id + HOST).equals(r.getOrigin().getHost());
      if (own && what != null && what.length == 1 && PermissionRequest.RESOURCE_AUDIO_CAPTURE.equals(what[0])) main.hear(r);
      else r.deny();
    }

    @Override public void onShowCustomView(View shown, CustomViewCallback back) { main.whole(shown, back); }
    @Override public void onHideCustomView() { main.unwhole(); }

    @Override public boolean onJsBeforeUnload(WebView v, String url, String message, JsResult r) {
      // (whether a notebook holds what is not saved is asked before it is left: see Main)
      r.confirm();
      return true;
    }
  }
}
