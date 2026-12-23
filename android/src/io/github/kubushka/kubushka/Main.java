package io.github.kubushka.kubushka;

import android.Manifest;
import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.UiModeManager;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.graphics.drawable.Drawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.Message;
import android.print.PrintAttributes;
import android.print.PrintManager;
import android.provider.DocumentsContract;
import android.provider.MediaStore;
import android.view.PixelCopy;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.webkit.JavascriptInterface;
import android.webkit.MimeTypeMap;
import android.webkit.PermissionRequest;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.Callable;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/// Kubushka on a phone: one window, a slim strip of tabs, and nothing else of a
/// browser. The first tab is an overview of the notebooks in a folder; every other
/// tab is a notebook (see Tab).
///
/// It is the launcher of a computer (launcher/main.js), said again for Android: the
/// overview is the very same page (launcher/shell.html and what belongs to it), and
/// what it asks for is answered here as it is answered there. What differs is what a
/// phone makes differ: the folder of the notebooks is one the reader gives the app,
/// with the system's own chooser - the app reads and writes there, and nowhere else.
public final class Main extends Activity {
  private static final String SHELL = "shell" + Tab.HOST;
  private static final int ASK_FOLDER = 1, ASK_TAKE = 2, ASK_FILES = 3, ASK_HEAR = 4, ASK_OPEN = 5, ASK_NEW = 6;
  private static final String[] CODES = { "en", "de", "fr", "es", "pt", "it", "ru", "ar", "fa", "he", "hi", "zh", "ja", "ko" };
  // (a notebook carries the program it was saved with: one from the time when that was called Alea answers to that name)
  private static final String BOOK = "(window.kubushka || window.alea)";
  private static final String TOUCHED = "(() => { const n = " + BOOK + "; return !!(n && n.ex && n.ex.touched && n.ex.touched()); })()";
  private static final String LOCKED = "(() => { try { const p = " + BOOK + ".probe(); return !!(typeof p === \"string\" ? JSON.parse(p) : p).locked; } catch (e) { return true; } })()";
  /// Not an answer yet: it is given when the reader has chosen.
  private static final Object LATER = new Object();

  private final Handler ui = new Handler(Looper.getMainLooper());
  /// Everything that touches a file is done here, one thing after the other - never on the thread that draws.
  private final ExecutorService io = Executors.newSingleThreadExecutor();
  private FrameLayout root;
  private WebView shell;
  private float density = 1;
  private int topInset;
  private boolean debug, resumed;

  // ---------------------------------------------------------------- what is kept between sittings

  private JSONObject settings = new JSONObject();
  private File settingsFile;

  private static JSONObject readSettings(File file) {
    JSONObject s = new JSONObject();
    try { s = new JSONObject(new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8)); } catch (Exception e) { /* the first sitting */ }
    try {
      if (!Arrays.asList("device", "light", "dark").contains(s.optString("paper"))) s.put("paper", "device");
      if (!Arrays.asList(CODES).contains(s.optString("lang"))) s.put("lang", "");
      if (!"name".equals(s.optString("sort"))) s.put("sort", "recent");
      if (s.optJSONObject("update") == null) s.put("update", new JSONObject());
      if (!s.has("updates")) s.put("updates", true);
    } catch (JSONException e) { /* cannot be */ }
    return s;
  }

  void keepSettings() {
    try {
      String text;
      synchronized (settings) { text = settings.toString(); }
      Shelf.writeWhole(settingsFile, text.getBytes(StandardCharsets.UTF_8));
    } catch (Exception e) { /* then they hold for this sitting */ }
  }

  /// The language that was chosen; before any was, the one the phone speaks.
  String lang() {
    String chosen;
    synchronized (settings) { chosen = settings.optString("lang"); }
    if (!chosen.isEmpty()) return chosen;
    String wish = debug && getIntent().getStringExtra("lang") != null ? getIntent().getStringExtra("lang") : Locale.getDefault().toLanguageTag();
    wish = wish.toLowerCase(Locale.ROOT).replace('_', '-');
    for (String c : CODES) if (wish.equals(c)) return c;
    for (String c : CODES) if (wish.startsWith(c + "-")) return c;
    return "en";
  }

  String me() {
    synchronized (settings) { return settings.optString("me"); }
  }

  private boolean dark() {
    return (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
  }

  int paper() { return dark() ? 0xff24272f : 0xffebe5d3; }

  private JSONObject settingsView() throws JSONException {
    synchronized (settings) {
      return new JSONObject().put("lang", lang()).put("paper", settings.optString("paper")).put("me", settings.optString("me")).put("sort", settings.optString("sort"))
        .put("updates", settings.optBoolean("updates", true)).put("auto", settings.optBoolean("auto", false)).put("dir", shelf == null ? "" : shelf.label());
    }
  }

  // ---------------------------------------------------------------- the folder of the notebooks

  private volatile Shelf shelf;
  /// The notebooks that lie elsewhere, each where the reader opened or made it.
  private Elsewhere away;
  private volatile Library lib;
  private volatile JSONArray listing = new JSONArray();
  private String guideText;

  private final Library.Guide guide = new Library.Guide() {
    @Override public synchronized String text() throws java.io.IOException {
      if (guideText == null) try (InputStream in = getAssets().open("kubushka.html")) { guideText = new String(Shelf.all(in), StandardCharsets.UTF_8); }
      return guideText;
    }
    @Override public String key() { return "own"; }
  };

  private void openLibrary() {
    shelf = null;
    lib = null;
    listing = new JSONArray();
    String dir, test = debug ? getIntent().getStringExtra("folder") : null;
    synchronized (settings) { dir = settings.optString("dir"); }
    Shelf s = null;
    // (a test names a folder as a computer has one; a reader gives one, with the chooser of the phone)
    if (test != null) s = new Shelf.Folder(new File(test));
    else if (!dir.isEmpty()) {
      Shelf.Tree t = new Shelf.Tree(this, Uri.parse(dir), new File(getFilesDir(), "pending-" + Shelf.sha1(dir).substring(0, 10)));
      // (it may have been taken from the app again, in the settings of the phone: then it is asked for anew)
      if (t.granted()) s = t;
    }
    if (s == null) return;
    // (what was being written when the app was stopped is written now)
    s.recover();
    lib = new Library(s, new File(getFilesDir(), "library-" + Shelf.sha1(s.key()).substring(0, 10)), new File(getFilesDir(), "thumbs"), guide);
    lib.thumbs.mkdirs();
    shelf = s;
  }

  /// The notebooks of the folder, read anew - and said to the overview.
  private JSONArray refresh() {
    JSONArray books = new JSONArray();
    Library l = lib;
    if (l != null) try { books = l.list(); } catch (Exception e) { books = new JSONArray(); }
    // (and those that lie elsewhere, as they were when they were last read here)
    JSONArray far = away == null ? new JSONArray() : away.cards(own());
    for (int i = 0; i < far.length(); i++) books.put(far.opt(i));
    listing = books;
    final JSONArray now = books;
    ui.post(() -> {
      // (a notebook that is open may have another colour now)
      for (Tab t : tabs) {
        JSONObject b = cardOf(now, t.book.lib ? t.book.file : t.book.shelf.key());
        if (b != null) t.color = b.optInt("color");
      }
      tell("books", now);
      tellState();
      for (Tab t : tabs) if (t.book.lib && !t.loading) t.ask(SHELF, null);
    });
    return books;
  }

  private static JSONObject cardOf(JSONArray books, String file) {
    for (int i = 0; i < books.length(); i++) {
      JSONObject b = books.optJSONObject(i);
      if (b != null && file.equals(b.optString("file"))) return b;
    }
    return null;
  }

  private final Runnable refreshSoon = () -> io.execute(this::refresh);

  // ---------------------------------------------------------------- the window and its tabs

  /// The open notebooks, in the order of their tabs.
  private final List<Tab> tabs = new ArrayList<>();
  /// "start", or the key of a tab.
  private Object active = "start";
  private int nextKey = 1;
  /// Notebooks that are not saved, and somebody wants to close them.
  private List<Integer> ask;
  /// How high the strip of tabs is, and the question under it: the overview says so.
  private float strip = 46, bar = 48;
  private View whole;
  private WebChromeClient.CustomViewCallback wholeBack;

  private Tab tabOf(Object key) {
    if (key instanceof Integer) for (Tab t : tabs) if (t.key == (Integer) key) return t;
    return null;
  }

  private JSONObject state() {
    try {
      JSONArray list = new JSONArray();
      for (Tab t : tabs) list.put(new JSONObject().put("key", t.key).put("file", t.book.lib ? t.book.file : t.book.shelf.key()).put("name", t.book.name()).put("color", t.color).put("touched", t.touched).put("loading", t.loading));
      JSONObject s = new JSONObject().put("tabs", list).put("active", active).put("full", false);
      if (ask != null) {
        JSONArray names = new JSONArray();
        for (int k : ask) { Tab t = tabOf(k); if (t != null) names.put(t.book.name()); }
        s.put("ask", new JSONObject().put("names", names));
      } else s.put("ask", JSONObject.NULL);
      Share w = waiting;
      s.put("share", w == null ? JSONObject.NULL : w.view());
      return s;
    } catch (JSONException e) {
      return new JSONObject();
    }
  }

  void tellState() { tell("state", state()); }

  // ---------------------------------------------------------------- what is shared with the app

  /// What another app shared with this one - words, a link, files - until it lies in a notebook: the files
  /// are copied at once (the leave to read them ends with the sharing), the reader says into which
  /// notebook it goes, and that notebook fetches it and lays it on a die that holds nothing yet.
  static final class Share {
    /// More than a notebook takes as one file is not copied at all (LIMIT in web/boot.js).
    static final long MOST = 64L << 20;
    final String token;
    final File dir;
    final List<File> files = new ArrayList<>();
    /// What the notebook is told: words as `{text, title}`, a file as `{file, name, type}`.
    final JSONArray things = new JSONArray();
    /// The first words, and the names of the files: for the question into which notebook it goes.
    String words = "";
    final JSONArray names = new JSONArray();
    /// A file that was too large to be taken.
    String big;
    volatile boolean told;

    Share(File cache) {
      byte[] r = new byte[12];
      new java.security.SecureRandom().nextBytes(r);
      StringBuilder b = new StringBuilder();
      for (byte x : r) b.append(String.format("%02x", x));
      token = b.toString();
      dir = new File(cache, token);
    }

    String forBook(boolean save) {
      try { return new JSONObject().put("token", token).put("things", things).put("save", save).toString(); } catch (JSONException e) { return "null"; }
    }

    JSONObject view() throws JSONException { return new JSONObject().put("words", words).put("files", names).put("n", things.length()); }

    void drop() {
      for (File f : files) f.delete();
      dir.delete();
    }
  }

  /// What was shared and waits for the reader to say into which notebook it goes.
  private volatile Share waiting;

  private static String clip(CharSequence c) { return c == null ? "" : c.toString().trim(); }

  /// Another app shares something with this one. (Beside the drawing thread: files are copied.)
  @SuppressWarnings("deprecation")
  private void sharedWith(Intent i) {
    final boolean many = Intent.ACTION_SEND_MULTIPLE.equals(i.getAction());
    File cache = new File(getCacheDir(), "shared");
    // (what an earlier sharing left behind - the app was put away before it was laid anywhere)
    if (waiting == null) { boolean held = false; try { held = onUi(() -> { for (Tab t : tabs) if (t.share != null) return true; return false; }); } catch (Exception e) { held = true; } if (!held) wipe(cache); }
    final Share s = new Share(cache);
    try {
      String title = clip(i.getCharSequenceExtra(Intent.EXTRA_SUBJECT));
      if (title.isEmpty()) title = clip(i.getCharSequenceExtra(Intent.EXTRA_TITLE));
      List<CharSequence> texts = new ArrayList<>();
      List<Uri> uris = new ArrayList<>();
      if (many) {
        ArrayList<CharSequence> t = i.getCharSequenceArrayListExtra(Intent.EXTRA_TEXT);
        if (t != null) texts.addAll(t);
        ArrayList<Uri> u = i.getParcelableArrayListExtra(Intent.EXTRA_STREAM);
        if (u != null) uris.addAll(u);
      } else {
        texts.add(i.getCharSequenceExtra(Intent.EXTRA_TEXT));
        Object u = i.getParcelableExtra(Intent.EXTRA_STREAM);
        if (u instanceof Uri) uris.add((Uri) u);
      }
      android.content.ClipData clip = i.getClipData();
      if (uris.isEmpty() && clip != null) for (int k = 0; k < clip.getItemCount(); k++) { Uri u = clip.getItemAt(k).getUri(); if (u != null) uris.add(u); }
      for (CharSequence c : texts) {
        String text = clip(c);
        if (text.isEmpty()) continue;
        s.things.put(new JSONObject().put("text", text).put("title", texts.size() == 1 ? title : ""));
        if (s.words.isEmpty()) s.words = (title.isEmpty() || title.equals(text) ? text : title).replaceAll("\\s+", " ");
      }
      if (s.words.length() > 90) s.words = s.words.substring(0, s.words.offsetByCodePoints(0, Math.min(88, s.words.codePointCount(0, 88)))) + "…";
      String kind = i.getType();
      for (Uri u : uris) {
        // (a file is named by whoever keeps it: not by a path into the app's own keeping, which a stranger could name)
        if (u == null || !("content".equals(u.getScheme()) || (debug && "file".equals(u.getScheme())))) continue;
        String name = "", mime = null;
        try (android.database.Cursor c = getContentResolver().query(u, new String[] { android.provider.OpenableColumns.DISPLAY_NAME }, null, null, null)) {
          if (c != null && c.moveToFirst() && !c.isNull(0)) name = c.getString(0);
        } catch (Exception e) { /* then it has no name */ }
        try { mime = getContentResolver().getType(u); } catch (Exception e) { mime = null; }
        if ((mime == null || mime.isEmpty()) && kind != null && kind.indexOf('*') < 0 && uris.size() == 1) mime = kind;
        if (name.isEmpty()) name = u.getLastPathSegment() == null ? "" : u.getLastPathSegment();
        name = name.replaceAll("[\\\\/:\\u0000-\\u001f]", " ").trim();
        if (name.length() > 120) name = name.substring(name.length() - 120).trim();
        if (name.isEmpty()) name = "file";
        if (name.lastIndexOf('.') <= 0 && mime != null) {
          String ext = MimeTypeMap.getSingleton().getExtensionFromMimeType(mime);
          if (ext != null && !ext.isEmpty()) name += "." + ext;
        }
        if (mime == null || mime.isEmpty()) {
          String ext = name.lastIndexOf('.') > 0 ? name.substring(name.lastIndexOf('.') + 1).toLowerCase(Locale.ROOT) : "";
          mime = MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext);
        }
        s.dir.mkdirs();
        File f = new File(s.dir, String.valueOf(s.files.size()));
        boolean whole = false;
        try (InputStream in = getContentResolver().openInputStream(u); OutputStream out = new java.io.FileOutputStream(f)) {
          if (in != null) {
            byte[] buf = new byte[65536];
            long all = 0;
            int n;
            whole = true;
            while ((n = in.read(buf)) > 0) {
              all += n;
              if (all > Share.MOST) { whole = false; s.big = name; break; }
              out.write(buf, 0, n);
            }
          }
        } catch (Exception e) { whole = false; }
        if (!whole) { f.delete(); continue; }
        s.things.put(new JSONObject().put("file", s.files.size()).put("name", name).put("type", mime == null ? "" : mime));
        s.files.add(f);
        s.names.put(name);
      }
    } catch (Exception e) { /* what could be read of it is what there is */ }
    if (s.big != null) say("share_big", s.big);
    if (s.things.length() == 0) {
      s.drop();
      if (s.big == null) say("share_none", "");
      return;
    }
    Share was = waiting;
    waiting = s;
    if (was != null) was.drop();
    // (the reader says into which notebook: the overview asks)
    ui.post(() -> { if (whole != null) unwhole(); select("start"); });
  }

  private static void wipe(File dir) {
    File[] all = dir.listFiles();
    if (all == null) return;
    for (File f : all) { if (f.isDirectory()) wipe(f); f.delete(); }
  }

  /// The notebook the reader chose is handed what waits. (On the drawing thread.)
  private void hand(Tab t) {
    Share s = waiting;
    if (s == null || t == null) return;
    waiting = null;
    Share before = t.share;
    if (before != null) before.drop();
    t.share = s;
    tellState();
    t.give();
  }

  /// A notebook says what came of what it was handed: so many notes.
  void shared(Tab t, String token, int notes) {
    Share s = t.share;
    if (s == null || !s.token.equals(token)) return;
    t.share = null;
    io.execute(s::drop);
    if (notes <= 0) say("share_none", "");
  }

  private Tab tabFor(String file) {
    for (Tab t : tabs) if ((t.book.lib ? t.book.file : t.book.shelf.key()).equals(file)) return t;
    return null;
  }

  /// How much of the foot of the window the keyboard of the phone takes, above the phone's own bar: in pixels.
  private int keys;

  /// The notebook in front is told of the keyboard - asked first whether it can be told, if that is not known yet.
  private void tellKeys() {
    final Tab front = whole == null ? tabOf(active) : null;
    for (final Tab t : tabs) {
      final int css = t == front && keys > 0 ? Math.round(keys / density) : 0;
      if (t.covers == null) {
        if (css == 0 || t.asking || t.loading) continue;
        t.asking = true;
        t.ask("!!(window.__kubushkaHost && __kubushkaHost.cover && __kubushkaHost.cover(" + css + "))", (v) -> {
          t.asking = false;
          t.covers = "true".equals(v);
          if (!t.covers) return;
          t.told = css;
          // (now the keyboard may lie over it)
          root.requestApplyInsets();
        });
      } else if (t.covers && t.told != css) {
        t.told = css;
        t.ask("window.__kubushkaHost && __kubushkaHost.cover(" + css + "), 0", null);
      }
    }
  }

  private void layout() {
    int top = Math.round((strip + (ask != null ? bar : 0)) * density);
    for (Tab t : tabs) {
      FrameLayout.LayoutParams p = (FrameLayout.LayoutParams) t.view.getLayoutParams();
      if (p.topMargin == top) continue;
      p.topMargin = top;
      t.view.setLayoutParams(p);
    }
  }

  private void select(Object key) {
    Tab to = tabOf(key);
    if (!"start".equals(key) && to == null) return;
    Tab was = tabOf(active);
    active = to == null ? "start" : (Object) to.key;
    // (a keyboard that was up for what is left - the name of a new notebook, a note - does not come along)
    if (was != to) try {
      android.view.inputmethod.InputMethodManager keys = (android.view.inputmethod.InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
      if (keys != null) keys.hideSoftInputFromWindow(root.getWindowToken(), 0);
    } catch (Exception e) { /* then it stays */ }
    if (was != null && was != to) {
      // (looked at once more, for its picture, before it goes out of sight)
      final Tab leave = was;
      leave.view.bringToFront();
      above();
      final boolean[] done = { false };
      Runnable hide = () -> {
        if (done[0]) return;
        done[0] = true;
        if (tabOf(active) != leave && tabs.contains(leave)) leave.view.setVisibility(View.INVISIBLE);
      };
      snap(leave, true, hide);
      ui.postDelayed(hide, 160);
    }
    for (Tab t : tabs) if (t != to && t != was) t.view.setVisibility(View.INVISIBLE);
    if (to != null) {
      to.view.setVisibility(View.VISIBLE);
      to.view.requestFocus();
    } else shell.requestFocus();
    layout();
    // (the keyboard lies over a notebook, and the overview ends where it begins)
    root.requestApplyInsets();
    tellState();
  }

  /// What lies over everything stays over everything.
  private void above() {
    for (Tab t : tabs) if (t.window != null && t.window.getParent() == root) t.window.bringToFront();
    if (whole != null) whole.bringToFront();
  }

  private Tab openTab(Tab.Book book, int color, boolean fresh, boolean locked) {
    Tab t = new Tab(this, nextKey++, book, color, fresh, locked);
    FrameLayout.LayoutParams p = new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
    p.topMargin = Math.round((strip + (ask != null ? bar : 0)) * density);
    root.addView(t.view, p);
    tabs.add(t);
    select(t.key);
    above();
    return t;
  }

  /// Open a notebook of the folder - or go to the tab it is open in. (Beside the drawing thread.)
  private void openBook(String file) throws Exception { openBook(file, ""); }

  /// `at`: where in it to go (see `go_deep` in the program) - nothing: where it was left.
  private void openBook(String file, String at) throws Exception {
    if (Elsewhere.is(file)) { openAway(Uri.parse(file), 0, false); return; }
    Library l = lib;
    Shelf s = shelf;
    JSONObject card = cardOf(listing, file);
    Tab there = onUi(() -> {
      for (Tab t : tabs) if (t.book.lib && t.book.file.equals(file)) { select(t.key); return t; }
      return null;
    });
    if (there != null) { if (!at.isEmpty()) goIn(there, at, 0); return; }
    if (card == null || l == null) return;
    l.touchOpened(file);
    JSONObject info = card.optJSONObject("info");
    final boolean fresh = info != null && info.optBoolean("fresh"), locked = info != null && info.optBoolean("locked");
    Tab t = onUi(() -> openTab(new Tab.Book(card.optString("id"), file, s, true, true), card.optInt("color"), fresh, locked));
    if (!at.isEmpty()) goIn(t, at, 0);
  }

  /// Go where an address says in a notebook that lies open - once it can. A notebook that carries an earlier
  /// Kubushka knows no such word: it is led to the nearest note (see `Library.nearOf`) the way one of its own links
  /// leads there. (Beside the drawing thread.)
  private void goIn(final Tab t, final String at, final int tries) {
    Library l = lib;
    String near = "";
    if (l != null && t.book.lib) try { near = l.nearOf(t.book.file, at); } catch (Exception e) { near = ""; }
    final String code = "(() => { const n = window.kubushka || window.alea; if (!n || !n.probe) return false;"
      + " if (n.go) { n.go(" + org.json.JSONObject.quote(at).replace("<", "\\u003c") + "); return true; }"
      + " const e = n.ex, near = " + org.json.JSONObject.quote(near).replace("<", "\\u003c") + ";"
      + " if (!e || !e.mirror_go || !e.alloc || !e.memory) return false; if (!near) return true;"
      + " const lead = () => { const b = new TextEncoder().encode(near), p = e.alloc(b.length); new Uint8Array(e.memory.buffer, p, b.length).set(b);"
      + " e.mirror_go(p, b.length, 0, performance.now() + 1); }; lead();"
      // (an earlier Kubushka gives up its way when its window changes shape - as it does when the keyboard of the
      // phone goes, or a tab comes to the front: it is led there once more, a moment after the window has come to rest)
      + " const again = () => { clearTimeout(window.__kubushkaLed); window.__kubushkaLed = setTimeout(lead, 120); };"
      + " addEventListener('resize', again); setTimeout(() => removeEventListener('resize', again), 2000); return true; })()";
    goInWith(t, code, tries);
  }

  private void goInWith(final Tab t, final String code, final int tries) {
    if (tries > 150) return;
    ui.post(() -> {
      if (!tabs.contains(t)) return;
      if (t.loading) { ui.postDelayed(() -> goInWith(t, code, tries + 1), 100); return; }
      t.ask(code, (v) -> { if (!"true".equals(v)) ui.postDelayed(() -> goInWith(t, code, tries + 1), 100); });
    });
  }

  /// Open notebooks are told that the folder has changed: what they know of the other notebooks is asked anew.
  private static final String SHELF = "(() => { const n = window.kubushka || window.alea; if (n && n.library) n.library(); })()";

  /// What a notebook of the folder may ask of the others, at its own address (see `library` in web/boot.js, and
  /// `shelfAnswer` in launcher/main.js): JSON - "" for nothing to say, null for no such thing. (Beside the drawing thread.)
  String shelfAnswer(Tab t, String what, Uri u) {
    Library l = lib;
    if (l == null || !t.book.lib) return null;
    try {
      JSONObject e = l.known(t.book.file), info = e == null ? null : e.optJSONObject("info");
      String me = info == null ? "" : info.optString("book");
      switch (what) {
        case "books": return new JSONObject().put("me", me).put("books", l.shelfOf()).toString();
        case "in": return new JSONObject().put("in", me.isEmpty() ? new JSONArray() : l.linksInto(me, t.book.file)).toString();
        case "names": { JSONArray n = l.names(u.getQueryParameter("id")); return n == null ? null : new JSONObject().put("names", n).toString(); }
        case "go": {
          final String file = l.fileOf(u.getQueryParameter("id"));
          if (file == null) return null;
          String to = u.getQueryParameter("to");
          final String at = to == null ? "" : to.length() > 200 ? to.substring(0, 200) : to;
          io.execute(() -> { try { openBook(file, at); } catch (Exception x) { /* gone meanwhile */ } });
          return "";
        }
        case "name": {
          String id = l.nameForLinks(u.getQueryParameter("file"));
          if (id == null) return null;
          refresh();
          return new JSONObject().put("id", id).toString();
        }
        default: return null;
      }
    } catch (Exception x) {
      return null;
    }
  }

  /// Open a notebook that lies anywhere: one of the folder as such; any other where it lies,
  /// if it may be written there - and as a copy in the folder, if it may only be read.
  private void openUri(Uri uri, int flags, boolean readOnly) {
    try {
      Shelf s = shelf;
      Library l = lib;
      if (s instanceof Shelf.Tree) {
        String own = ((Shelf.Tree) s).nameIn(uri);
        if (own != null) { refresh(); if (cardOf(listing, own) != null) { openBook(own); return; } }
      }
      boolean writable = !readOnly && "content".equals(uri.getScheme()) && ((flags & Intent.FLAG_GRANT_WRITE_URI_PERMISSION) != 0 || checkCallingOrSelfUriPermission(uri, Intent.FLAG_GRANT_WRITE_URI_PERMISSION) == PackageManager.PERMISSION_GRANTED);
      Shelf.One one = new Shelf.One(this, uri, writable);
      byte[] data;
      Core.Info info;
      try {
        data = one.read(one.name);
        info = Core.inspect(new String(data, StandardCharsets.UTF_8));
      } catch (Exception e) { info = null; data = null; }
      if (info == null) { say("not_notebook", one.name); return; }
      if (!writable && l != null) {
        // (the same notebook, taken in before and not written in since: then that one is opened)
        String base = Core.cleanName(one.name);
        JSONArray books = refresh();
        for (int i = 0; i < books.length(); i++) {
          JSONObject b = books.getJSONObject(i);
          String n = b.optString("name");
          if (b.optLong("size") == data.length && (n.equals(base) || n.startsWith(base + " ")) && Arrays.equals(s.read(b.optString("file")), data)) { openBook(b.optString("file")); return; }
        }
        String name = l.takeIn(one.name, data);
        if (!name.isEmpty()) {
          refresh();
          say("taken_in", name);
          openBook(name + ".html");
          return;
        }
      }
      // (if the phone lets its leave last, the notebook is among those of the overview from now on)
      if (writable && "content".equals(uri.getScheme()) && away.hold(uri)) {
        away.remember(uri, one.name, info, one.stat(one.name), 0);
        refresh();
      }
      final String id = Elsewhere.idOf(uri.toString());
      final boolean locked = info.locked;
      final int color = away.colorOf(uri.toString());
      onUi(() -> {
        for (Tab t : tabs) if (t.book.id.equals(id)) { select(t.key); return null; }
        return openTab(new Tab.Book(id, one.name, one, false, writable), color, false, locked);
      });
    } catch (Exception e) {
      say("not_notebook", String.valueOf(uri.getLastPathSegment()));
    }
  }

  /// Open a notebook where it lies, elsewhere: one the reader has just chosen with the chooser of the phone (`chosen`),
  /// or one of those the overview shows. Says whether it is open.
  private boolean openAway(Uri uri, int flags, boolean chosen) {
    final String key = uri.toString(), id = Elsewhere.idOf(key);
    try {
      Boolean there = onUi(() -> {
        for (Tab t : tabs) if (t.book.id.equals(id)) { select(t.key); return true; }
        return false;
      });
      if (there) return true;
      // (one of the folder, chosen the long way round, is one of the folder)
      Shelf s = shelf;
      if (chosen && s instanceof Shelf.Tree) {
        String own = ((Shelf.Tree) s).nameIn(uri);
        if (own != null) { refresh(); if (cardOf(listing, own) != null) { openBook(own); return true; } }
      }
      boolean held = !chosen || away.hold(uri);
      boolean writable = away.writable(uri, flags);
      Shelf.One one = new Shelf.One(this, uri, writable);
      byte[] data;
      try { data = one.read(one.name); } catch (Exception e) { say("not_reached", Library.nameOf(one.name)); return false; }
      Core.Info info = Core.inspect(new String(data, StandardCharsets.UTF_8));
      if (info == null) {
        say("not_notebook", one.name);
        // (nothing of it is kept: not the leave for it either)
        if (chosen) away.forget(key);
        if (chosen) try { getContentResolver().releasePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION); } catch (Exception e) { /* none was held */ }
        return false;
      }
      if (held) away.remember(uri, one.name, info, one.stat(one.name), 0);
      refresh();
      final boolean locked = info.locked;
      final int color = away.colorOf(key);
      onUi(() -> openTab(new Tab.Book(id, one.name, one, false, writable), color, false, locked));
      return true;
    } catch (Exception e) {
      say("not_reached", String.valueOf(uri.getLastPathSegment()));
      return false;
    }
  }

  /// The program the app brings along: its number and its mark.
  private Core.Program ownProgram;
  private Core.Program own() {
    try { if (ownProgram == null) ownProgram = Core.program(guide.text()); } catch (Exception e) { return null; }
    return ownProgram != null && !ownProgram.mark.isEmpty() ? ownProgram : null;
  }

  /// What a new notebook begins as: with the first notes, or with nothing in sight.
  private byte[] begun(String kind) throws IOException {
    String html = guide.text();
    if ("blank".equals(kind)) {
      int at = html.indexOf(Core.STORE), a = at + Core.STORE.length(), b = html.indexOf("</script>", a);
      if (at < 0 || b < 0 || !Core.trim(html.substring(a, b)).equals("{}")) throw new Shelf.Problem("bad_kind");
      html = html.substring(0, a) + "{\"plain\":1}" + html.substring(b);
    } else if (!"guide".equals(kind)) throw new Shelf.Problem("bad_kind");
    return html.getBytes(StandardCharsets.UTF_8);
  }

  /// Where a link in a notebook leads: another notebook of the folder opens in a tab,
  /// the web in the reader's browser.
  void elsewhere(Tab t, String url) {
    Uri u;
    try { u = Uri.parse(url); } catch (Exception e) { return; }
    String host = u.getHost() == null ? "" : u.getHost().toLowerCase(Locale.ROOT), scheme = u.getScheme() == null ? "" : u.getScheme().toLowerCase(Locale.ROOT);
    if (host.equals(t.book.id + Tab.HOST)) {
      String name = u.getPath() == null || u.getPath().isEmpty() ? "" : u.getPath().substring(1);
      if (t.book.lib && !name.equals(t.book.file) && Library.isPage(name) && !name.contains("/")) io.execute(() -> { try { openBook(name); } catch (Exception e) { /* no such notebook */ } });
    } else if (Arrays.asList("http", "https", "mailto").contains(scheme) && !host.endsWith(Tab.HOST)) {
      try { startActivity(new Intent(Intent.ACTION_VIEW, u).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)); } catch (Exception e) { /* nothing on this phone opens it */ }
    }
  }

  /// A window a notebook opens: a link leads elsewhere; a file the notebook carries is
  /// shown over everything, until the reader goes back.
  @SuppressLint("SetJavaScriptEnabled")
  boolean window(Tab t, Message result) {
    if (t.window != null) shut(t);
    final WebView pop = new WebView(this);
    Tab.settle(pop.getSettings());
    // (a file is shown, not run: it shares the notebook's address, and what is kept under it)
    pop.getSettings().setJavaScriptEnabled(false);
    pop.getSettings().setSupportMultipleWindows(false);
    pop.getSettings().setSupportZoom(true);
    pop.getSettings().setBuiltInZoomControls(true);
    pop.getSettings().setDisplayZoomControls(false);
    pop.getSettings().setLoadWithOverviewMode(true);
    pop.getSettings().setUseWideViewPort(true);
    pop.setBackgroundColor(paper());
    final boolean[] routed = { false };
    pop.setWebViewClient(new WebViewClient() {
      /// Says whether the address was led elsewhere.
      private boolean route(String url) {
        if (url == null || url.isEmpty() || url.startsWith("about:")) return false;
        if (routed[0]) return !url.startsWith("blob:");
        routed[0] = true;
        if (url.startsWith("blob:")) {
          if (t.window == pop && pop.getParent() == null) {
            root.addView(pop, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            above();
          }
          return false;
        }
        elsewhere(t, url);
        ui.post(() -> { if (t.window == pop) shut(t); });
        return true;
      }
      @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest q) { return route(q.getUrl().toString()); }
      @Override public void onPageStarted(WebView v, String url, Bitmap icon) { if (route(url)) v.stopLoading(); }
      @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest q) {
        // (what is shown here is a file, not a notebook: it has nothing to ask of the notebooks' addresses)
        String host = q.getUrl().getHost();
        return host != null && host.toLowerCase(Locale.ROOT).endsWith(Tab.HOST) ? gone() : null;
      }
    });
    // (what the browser in the app cannot show is handed out instead: it goes to the downloads)
    pop.setDownloadListener((url, agent, disposition, mime, length) -> {
      if (url != null && url.startsWith("blob:")) t.ask("window.__kubushkaHost && window.__kubushkaHost.out(" + JSONObject.quote(url) + ", '')", null);
      if (t.window == pop) shut(t);
    });
    t.window = pop;
    ((WebView.WebViewTransport) result.obj).setWebView(pop);
    result.sendToTarget();
    return true;
  }

  void shut(Tab t) {
    WebView pop = t.window;
    t.window = null;
    if (pop == null) return;
    try {
      if (pop.getParent() == root) root.removeView(pop);
      pop.destroy();
    } catch (Exception e) { /* gone already */ }
  }

  private void dropTab(Tab t) {
    int i = tabs.indexOf(t);
    if (i < 0) return;
    tabs.remove(i);
    if (ask != null) ask.remove((Integer) t.key);
    root.removeView(t.view);
    t.close();
    // (what it was to be handed and never took goes with it)
    final Share owed = t.share;
    t.share = null;
    if (owed != null) io.execute(owed::drop);
    if (Integer.valueOf(t.key).equals(active)) {
      active = "start";
      Tab next = i < tabs.size() ? tabs.get(i) : i > 0 ? tabs.get(i - 1) : null;
      if (next != null) select(next.key);
      else shell.requestFocus();
    }
    layout();
    tellState();
  }

  void lost(Tab t) { ui.post(() -> dropTab(t)); }

  void loaded(Tab t) {
    tellState();
    t.give();
    ui.postDelayed(() -> {
      t.ready = true;
      snap(t, false, null);
      // (asked now whether it can be told of a keyboard, so that the first one need not make it smaller; a "no" may
      // only mean "not yet", and is asked again when a keyboard comes)
      if (t.covers == null && !t.asking && tabs.contains(t)) t.ask("!!(window.__kubushkaHost && __kubushkaHost.cover && __kubushkaHost.cover(0))", (v) -> { if ("true".equals(v) && t.covers == null) { t.covers = true; root.requestApplyInsets(); } });
      else tellKeys();
    }, 1500);
  }

  /// A notebook has written its file: the overview shows what is in it now.
  void written(Tab t, String text) {
    if (!t.book.lib) {
      final String key = t.book.shelf.key();
      io.execute(() -> { if (away.has(key)) away.note(key, Core.inspect(text), text.getBytes(StandardCharsets.UTF_8).length); });
    }
    ui.removeCallbacks(refreshSoon);
    ui.postDelayed(refreshSoon, 300);
    ui.postDelayed(() -> { if (tabs.contains(t)) { t.snapped = 0; snap(t, false, null); } }, 900);
  }

  /// A small picture of a notebook as it is right now, for the overview. Never of one
  /// that is under lock: its picture would lie in the open.
  private void snap(Tab t, boolean leaving, Runnable then) {
    final Runnable after = then == null ? () -> { } : then;
    final Library l = lib;
    final String card = t.book.lib ? t.book.file : t.book.shelf.key();
    if (t.loading || !t.ready || !tabs.contains(t) || (t.book.lib ? l == null : !away.has(card))) { after.run(); return; }
    final File file = new File(new File(getFilesDir(), "thumbs"), t.book.id + ".jpg");
    // (asked every time, and before anything else: a notebook that was locked a moment ago
    // must lose the picture it has, however lately that was taken)
    t.ask(LOCKED, (v) -> {
      if (t.locked || !"false".equals(v)) {
        t.locked = true;
        io.execute(file::delete);
        after.run();
        return;
      }
      int w = t.view.getWidth(), h = t.view.getHeight();
      boolean front = leaving || Integer.valueOf(t.key).equals(active);
      if (!front || !resumed || whole != null || t.window != null || w < 8 || h < 8 || System.currentTimeMillis() - t.snapped < 4000 || !tabs.contains(t)) { after.run(); return; }
      t.snapped = System.currentTimeMillis();
      try {
        // (a part of it as wide as it is, in the shape of a cover)
        int[] at = new int[2];
        t.view.getLocationInWindow(at);
        int part = Math.min(h, Math.round(w * 10f / 16f));
        final Bitmap picture = Bitmap.createBitmap(720, Math.max(1, Math.round(720f * part / w)), Bitmap.Config.ARGB_8888);
        // (a sheet written on a desk lies across the middle of a tall window, with empty paper above and below it:
        // the picture is taken from there, a little above the middle, where its heading is)
        final int from = at[1] + Math.round((h - part) * 0.4f);
        PixelCopy.request(getWindow(), new Rect(at[0], from, at[0] + w, from + part), picture, (result) -> {
          after.run();
          if (result != PixelCopy.SUCCESS) return;
          io.execute(() -> {
            try {
              ByteArrayOutputStream out = new ByteArrayOutputStream();
              picture.compress(Bitmap.CompressFormat.JPEG, 84, out);
              picture.recycle();
              Shelf.writeWhole(file, out.toByteArray());
              // (locked while the picture was being taken: then it is not kept)
              if (!"false".equals(page(t, LOCKED))) {
                t.locked = true;
                file.delete();
                return;
              }
              tell("thumb", card, "thumbs/" + t.book.id + ".jpg?" + System.currentTimeMillis());
            } catch (Exception e) { /* no picture, then */ }
          });
        }, ui);
      } catch (Exception e) {
        after.run();
      }
    });
  }

  // ---------------------------------------------------------------- asking a notebook's page, and waiting for what it says

  private <T> T onUi(Callable<T> f) throws Exception {
    if (Looper.myLooper() == Looper.getMainLooper()) return f.call();
    FutureTask<T> task = new FutureTask<>(f);
    ui.post(task);
    return task.get(20, TimeUnit.SECONDS);
  }

  /// What a notebook's page says to a question, as JSON. (Never asked from the drawing thread: it is what answers.)
  private String page(Tab t, String code) {
    final String[] said = { "null" };
    final CountDownLatch heard = new CountDownLatch(1);
    ui.post(() -> {
      if (!tabs.contains(t)) { heard.countDown(); return; }
      t.ask(code, (v) -> { said[0] = v == null ? "null" : v; heard.countDown(); });
    });
    try { heard.await(4, TimeUnit.SECONDS); } catch (InterruptedException e) { /* then nothing was said */ }
    return said[0];
  }

  private boolean touched(Tab t) { return "true".equals(page(t, TOUCHED)); }

  /// Are notebooks to save themselves? And how long after the last thing written (0: not at all) -
  /// one that a keeper far away has to be asked for is given more time.
  boolean auto() { synchronized (settings) { return settings.optBoolean("auto", false); } }
  int autoWait(Tab.Book book) { return !auto() ? 0 : book.shelf.near() ? 2000 : 6000; }
  /// Is nothing unsaved in it? (A notebook that saves itself is saved for that: nobody is asked.)
  private boolean settled(Tab t) throws Exception { return !touched(t) || (auto() && saveTab(t)); }

  private boolean saveTab(Tab t) throws Exception {
    page(t, BOOK + ".save(), 0");
    for (int i = 0; i < 100; i++) {
      if ("false".equals(page(t, TOUCHED))) { t.touched = false; return true; }
      Thread.sleep(100);
    }
    return false;
  }

  private void closeTab(int key, boolean sure) throws Exception {
    Tab t = onUi(() -> tabOf(key));
    if (t == null) return;
    if (!sure && !settled(t)) {
      onUi(() -> {
        t.touched = true;
        ask = new ArrayList<>(Arrays.asList(key));
        select(key);
        return null;
      });
      return;
    }
    final CountDownLatch taken = new CountDownLatch(1);
    ui.post(() -> { if (Integer.valueOf(key).equals(active)) snap(t, true, taken::countDown); else taken.countDown(); });
    taken.await(160, TimeUnit.MILLISECONDS);
    onUi(() -> { dropTab(t); return null; });
  }

  private void answer(String what) throws Exception {
    List<Integer> keys = onUi(() -> ask == null ? null : new ArrayList<>(ask));
    if (keys == null) return;
    if (what.equals("stay")) {
      onUi(() -> { ask = null; layout(); tellState(); return null; });
      return;
    }
    for (int k : keys) {
      Tab t = onUi(() -> tabOf(k));
      if (t == null) continue;
      if (what.equals("save") && !saveTab(t)) {
        say("not_saved", t.book.name());
        onUi(() -> { ask = null; layout(); select(t.key); return null; });
        return;
      }
      // (closed without saving, a notebook keeps what was written as a draft, as it does in a browser:
      // it is told that it is being left, and given a moment for it)
      if (!what.equals("save")) {
        page(t, "dispatchEvent(new Event(\"pagehide\")), 0");
        if (t.locked) Thread.sleep(250);
      }
      onUi(() -> { dropTab(t); return null; });
    }
    onUi(() -> { ask = null; layout(); tellState(); return null; });
  }

  // ---------------------------------------------------------------- what the overview asks for

  private void tell(String what, Object... args) {
    final JSONArray list = new JSONArray();
    for (Object a : args) list.put(a == null ? JSONObject.NULL : a);
    ui.post(() -> { if (shell != null) shell.evaluateJavascript("window.__kubushka && __kubushka.told(" + JSONObject.quote(what) + "," + list + ")", null); });
  }

  /// A word at the foot of the window, in the reader's language.
  void say(String key, String arg) { tell("toast", key, arg); }

  private void reply(int id, Object value) {
    final String json = value == null ? "null" : value instanceof String ? JSONObject.quote((String) value) : value.toString();
    ui.post(() -> { if (shell != null) shell.evaluateJavascript("window.__kubushka && __kubushka.answer(" + id + "," + json + ")", null); });
  }

  private final class Host {
    @JavascriptInterface public void ask(final int id, final String what, final String args) {
      io.execute(() -> {
        Object value;
        try {
          value = answerTo(id, what, new JSONArray(args));
        } catch (Throwable e) {
          value = problem(e);
        }
        if (value != LATER) reply(id, value);
      });
    }
  }

  private static JSONObject problem(Throwable e) {
    String word = e instanceof Shelf.Problem ? e.getMessage() : "failed";
    try {
      return new JSONObject().put("error", Arrays.asList("exists", "bad_name", "bad_kind", "not_a_notebook", "no_folder", "not_here").contains(word) ? word : "failed").put("detail", String.valueOf(e.getMessage() == null ? e : e.getMessage()));
    } catch (JSONException x) {
      return new JSONObject();
    }
  }

  private int waitingFolder = -1, waitingTake = -1, waitingOpen = -1, waitingNew = -1;
  private byte[] newBytes;
  private int newColor;
  private ValueCallback<Uri[]> waitingFiles;
  private PermissionRequest waitingHear;

  private Object answerTo(int id, String what, JSONArray a) throws Exception {
    final Library l = lib;
    switch (what) {
      case "boot":
        return new JSONObject().put("settings", settingsView()).put("books", listing).put("state", onUi(this::state)).put("kinds", new JSONArray().put("guide").put("blank"))
          .put("frameless", false).put("platform", "android").put("update", updates == null ? JSONObject.NULL : updates.view());
      case "ready":
        // (what was shared with the app before its overview stood is asked about now)
        tellState();
        return null;
      case "shareInto": {
        final String file = a.getString(0);
        if (waiting == null) return null;
        openBook(file);
        boolean given = onUi(() -> { Tab t = tabFor(file); if (t == null) return false; select(t.key); hand(t); return true; });
        return given ? null : new JSONObject().put("error", "not_reached");
      }
      case "shareDrop": {
        Share w = waiting;
        waiting = null;
        if (w != null) w.drop();
        tellState();
        return null;
      }
      case "books":
        return refresh();
      case "open":
        openBook(a.getString(0), a.optString(1, "").length() > 200 ? "" : a.optString(1, ""));
        return null;
      case "search":
        return l == null ? new JSONArray() : l.search(a.optString(0, ""), 400);
      case "select": {
        final Object key = "start".equals(a.opt(0)) ? "start" : (Object) a.getInt(0);
        onUi(() -> { select(key); return null; });
        return null;
      }
      case "close":
        closeTab(a.getInt(0), false);
        return null;
      case "answer":
        answer(a.getString(0));
        return null;
      case "layout": {
        final JSONObject o = a.getJSONObject(0);
        onUi(() -> {
          if (o.optDouble("strip") > 0) strip = (float) o.optDouble("strip");
          if (o.optDouble("bar") > 0) bar = (float) o.optDouble("bar");
          layout();
          return null;
        });
        return null;
      }
      case "leave":
        onUi(() -> moveTaskToBack(true));
        return null;
      case "folder":
        onUi(() -> {
          waitingFolder = id;
          Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
          Shelf s = shelf;
          if (s instanceof Shelf.Tree) i.putExtra(DocumentsContract.EXTRA_INITIAL_URI, Uri.parse(s.key()));
          startActivityForResult(i, ASK_FOLDER);
          return null;
        });
        return LATER;
      case "set": {
        JSONObject wish = a.getJSONObject(0);
        String paper = null;
        synchronized (settings) {
          if (wish.opt("lang") instanceof String && Arrays.asList(CODES).contains(wish.getString("lang"))) settings.put("lang", wish.getString("lang"));
          if (Arrays.asList("device", "light", "dark").contains(wish.optString("paper"))) settings.put("paper", paper = wish.getString("paper"));
          if (wish.opt("me") instanceof String) {
            String me = Core.trim(wish.getString("me").replaceAll("\\s+", " "));
            settings.put("me", me.length() > 60 ? me.substring(0, 60) : me);
          }
          if (Arrays.asList("recent", "name").contains(wish.optString("sort"))) settings.put("sort", wish.getString("sort"));
          if (wish.opt("updates") instanceof Boolean) settings.put("updates", wish.getBoolean("updates"));
          if (wish.opt("auto") instanceof Boolean) settings.put("auto", wish.getBoolean("auto"));
        }
        keepSettings();
        if (wish.opt("auto") instanceof Boolean) onUi(() -> { for (Tab t : tabs) t.auto(); return null; });
        if (paper != null) { final String p = paper; onUi(() -> { paperIs(p); return null; }); }
        if (wish.opt("updates") instanceof Boolean && updates != null) {
          tell("update", updates.view());
          if (wish.getBoolean("updates")) updates.check(false);
        }
        return settingsView();
      }
      case "upgrade": {
        if (updates == null) return null;
        String w = a.optString(0);
        if (w.equals("look")) updates.check(true);
        else if (w.equals("page")) { final String page = updates.page(); if (!page.isEmpty()) onUi(() -> { try { startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(page))); } catch (Exception e) { /* no browser */ } return null; }); }
        else if (w.equals("skip")) updates.skip();
        return updates.view();
      }
      default:
        break;
    }
    // what is asked about a notebook that lies elsewhere
    switch (what) {
      case "openElsewhere":
        onUi(() -> {
          waitingOpen = id;
          startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("text/html")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION), ASK_OPEN);
          return null;
        });
        return LATER;
      case "forget": {
        final String file = a.getString(0);
        if (!Elsewhere.is(file)) return null;
        final String gone = Elsewhere.idOf(file);
        onUi(() -> { for (Tab t : new ArrayList<>(tabs)) if (t.book.id.equals(gone)) dropTab(t); return null; });
        away.forget(file);
        refresh();
        return new JSONObject();
      }
      case "open":
        if (Elsewhere.is(a.optString(0))) { openBook(a.getString(0)); return null; }
        break;
      case "color":
        if (Elsewhere.is(a.optString(0))) { away.setColor(a.getString(0), a.optInt(1)); refresh(); return null; }
        break;
      case "create": {
        // (made elsewhere: the chooser of the phone says where, and under what name)
        final JSONObject wish = a.getJSONObject(0);
        if (!wish.optBoolean("elsewhere")) break;
        final String n = Core.cleanName(wish.optString("name"));
        if (n.isEmpty()) throw new Shelf.Problem("bad_name");
        final byte[] made = "template".equals(wish.optString("kind")) && l != null && wish.opt("from") instanceof String ? l.template(wish.getString("from")) : begun(wish.optString("kind"));
        onUi(() -> {
          waitingNew = id;
          newBytes = made;
          newColor = wish.optInt("color");
          startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("text/html").putExtra(Intent.EXTRA_TITLE, n + ".html")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION), ASK_NEW);
          return null;
        });
        return LATER;
      }
      case "update": {
        // (the app's own program around the notes of a notebook that lies elsewhere, as for one of the folder: what
        // the file was before is kept by the app)
        final String file = a.optString(0), key = Elsewhere.idOf(file);
        if (!Elsewhere.is(file)) break;
        final List<Tab> open = onUi(() -> { List<Tab> o = new ArrayList<>(); for (Tab t : tabs) if (t.book.id.equals(key)) o.add(t); return o; });
        for (Tab t : open) if (!settled(t)) return new JSONObject().put("error", "unsaved");
        final Uri uri = Uri.parse(file);
        final Shelf.One one = new Shelf.One(this, uri, away.writable(uri, 0));
        final Core.Program now = own();
        final byte[] was = one.read(one.name);
        final String old = new String(was, StandardCharsets.UTF_8);
        String made;
        try { made = Core.renew(guide.text(), old); } catch (IllegalArgumentException x) { throw new Shelf.Problem("not_a_notebook"); }
        if (now == null || !Core.renewedWell(old, made, now.mark)) throw new Shelf.Problem("not_a_notebook");
        File before = new File(getFilesDir(), "before-update-elsewhere");
        before.mkdirs();
        Shelf.writeWhole(new File(before, key + " " + one.name), was);
        final byte[] out = made.getBytes(StandardCharsets.UTF_8);
        one.write(one.name, out);
        away.note(file, Core.inspect(made), out.length);
        onUi(() -> { for (Tab t : open) if (tabs.contains(t)) t.reload(); tellState(); return null; });
        refresh();
        return new JSONObject().put("file", file);
      }
      case "rename": case "duplicate": case "trash": case "template": case "reveal":
        // (done to the notebooks of the folder only: one that lies elsewhere is its keeper's to rename or to throw away)
        if (Elsewhere.is(a.optString(0))) throw new Shelf.Problem("not_here");
        break;
      default:
        break;
    }
    // (everything below is about the notebooks of the folder: without one there is nothing to do it to)
    if (l == null) throw new Shelf.Problem("no_folder");
    switch (what) {
      case "create": {
        JSONObject wish = a.getJSONObject(0);
        String file = l.create(wish.optString("name"), wish.optString("kind"), wish.optInt("color"), wish.opt("from") instanceof String ? wish.getString("from") : null);
        refresh();
        openBook(file);
        return new JSONObject().put("file", file);
      }
      case "rename": {
        final String file = a.getString(0);
        final List<Tab> open = onUi(() -> openOf(file));
        for (Tab t : open) if (!settled(t)) return new JSONObject().put("error", "unsaved");
        final String to = l.rename(file, a.getString(1));
        // (its address has its name in it: it is opened again under the new one)
        final int[] at = { -1 };
        final boolean[] front = { false };
        final Object[] was = { "start" };
        onUi(() -> {
          at[0] = open.isEmpty() ? -1 : tabs.indexOf(open.get(0));
          for (Tab t : open) if (Integer.valueOf(t.key).equals(active)) front[0] = true;
          for (Tab t : open) dropTab(t);
          was[0] = active;
          return null;
        });
        refresh();
        if (at[0] >= 0) {
          openBook(to);
          onUi(() -> {
            Tab t = tabs.remove(tabs.size() - 1);
            tabs.add(Math.min(at[0], tabs.size()), t);
            if (!front[0]) select(was[0]);
            else tellState();
            return null;
          });
        }
        return new JSONObject().put("file", to);
      }
      case "duplicate": {
        String to = l.duplicate(a.getString(0));
        refresh();
        return new JSONObject().put("file", to);
      }
      case "trash": {
        final String file = a.getString(0);
        onUi(() -> { for (Tab t : openOf(file)) dropTab(t); return null; });
        l.remove(file);
        refresh();
        return new JSONObject();
      }
      case "update": {
        // The app's own program around the notes of a notebook that has an older one.
        final String file = a.getString(0);
        final List<Tab> open = onUi(() -> openOf(file));
        for (Tab t : open) if (!settled(t)) return new JSONObject().put("error", "unsaved");
        l.update(file);
        // (where it is open, it is read again: it is another program now)
        onUi(() -> { for (Tab t : open) if (tabs.contains(t)) t.reload(); tellState(); return null; });
        refresh();
        return new JSONObject().put("file", file);
      }
      case "reveal":
        onUi(() -> { reveal(); return null; });
        return null;
      case "template":
        l.setTemplate(a.getString(0), a.optBoolean(1));
        refresh();
        return null;
      case "color":
        l.setColor(a.getString(0), a.optInt(1));
        refresh();
        return null;
      case "takeIn":
        onUi(() -> {
          waitingTake = id;
          Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("text/html").putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
          startActivityForResult(i, ASK_TAKE);
          return null;
        });
        return LATER;
      default:
        throw new IllegalArgumentException("no such thing: " + what);
    }
  }

  private List<Tab> openOf(String file) {
    List<Tab> open = new ArrayList<>();
    for (Tab t : tabs) if (t.book.lib && t.book.file.equals(file)) open.add(t);
    return open;
  }

  /// The folder of the notebooks, in the files of the phone.
  private void reveal() {
    Shelf s = shelf;
    if (!(s instanceof Shelf.Tree)) return;
    try {
      Uri tree = Uri.parse(s.key());
      Uri folder = DocumentsContract.buildDocumentUri(tree.getAuthority(), DocumentsContract.getTreeDocumentId(tree));
      startActivity(new Intent(Intent.ACTION_VIEW).setDataAndType(folder, DocumentsContract.Document.MIME_TYPE_DIR).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
    } catch (Exception e) {
      // (a phone without a program for its files: where the folder is, the settings say)
    }
  }

  @Override protected void onActivityResult(int request, int result, Intent data) {
    super.onActivityResult(request, result, data);
    final Uri one = result == RESULT_OK && data != null ? data.getData() : null;
    if (request == ASK_FOLDER) {
      final int id = waitingFolder;
      waitingFolder = -1;
      io.execute(() -> {
        try {
          if (one != null) {
            getContentResolver().takePersistableUriPermission(one, Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            synchronized (settings) { settings.put("dir", one.toString()); }
            keepSettings();
            // (notebooks that are open stay open, as what they now are: notebooks that lie elsewhere)
            onUi(() -> { for (Tab t : tabs) t.book.lib = false; return null; });
            openLibrary();
            refresh();
          }
          if (id >= 0) reply(id, new JSONObject().put("dir", shelf == null ? "" : shelf.label()).put("kinds", new JSONArray().put("guide").put("blank")));
        } catch (Exception e) {
          if (id >= 0) reply(id, problem(e));
        }
      });
    } else if (request == ASK_TAKE) {
      final int id = waitingTake;
      waitingTake = -1;
      final List<Uri> picked = new ArrayList<>();
      if (result == RESULT_OK && data != null) {
        if (data.getClipData() != null) for (int i = 0; i < data.getClipData().getItemCount(); i++) picked.add(data.getClipData().getItemAt(i).getUri());
        else if (one != null) picked.add(one);
      }
      io.execute(() -> {
        JSONArray taken = new JSONArray(), refused = new JSONArray();
        Library l = lib;
        for (Uri u : picked) {
          Shelf.One file = new Shelf.One(this, u, false);
          String name = "";
          try { if (l != null) name = l.takeIn(file.name, file.read(file.name)); } catch (Exception e) { name = ""; }
          if (name.isEmpty()) refused.put(file.name);
          else taken.put(name);
        }
        if (taken.length() > 0) refresh();
        try { if (id >= 0) reply(id, new JSONObject().put("taken", taken).put("refused", refused)); } catch (JSONException e) { /* cannot be */ }
      });
    } else if (request == ASK_OPEN) {
      final int id = waitingOpen;
      waitingOpen = -1;
      final int flags = data == null ? 0 : data.getFlags();
      io.execute(() -> {
        boolean open = one != null && openAway(one, flags, true);
        try { if (id >= 0) reply(id, new JSONObject().put("opened", open)); } catch (JSONException e) { /* cannot be */ }
      });
    } else if (request == ASK_NEW) {
      final int id = waitingNew, color = newColor, flags = data == null ? 0 : data.getFlags();
      final byte[] made = newBytes;
      waitingNew = -1;
      newBytes = null;
      io.execute(() -> {
        try {
          if (one == null || made == null) { if (id >= 0) reply(id, new JSONObject().put("cancelled", true)); return; }
          // (the file is there, and empty: the notebook is written into it - and it is opened where it lies)
          away.hold(one);
          Shelf.One file = new Shelf.One(this, one, true);
          file.write(file.name, made);
          final Core.Info info = Core.inspect(new String(made, StandardCharsets.UTF_8));
          away.remember(one, file.name, info, file.stat(file.name), color);
          refresh();
          // (opened as what was just written: its keeper is not asked whether it has it yet)
          final String key = Elsewhere.idOf(one.toString());
          onUi(() -> openTab(new Tab.Book(key, file.name, file, false, true), color, info != null && info.fresh, false));
          if (id >= 0) reply(id, new JSONObject().put("file", one.toString()));
        } catch (Throwable e) {
          // (what could not be written is not left lying there as an empty file)
          try { if (one != null) DocumentsContract.deleteDocument(getContentResolver(), one); } catch (Throwable x) { /* its keeper's, then */ }
          if (id >= 0) reply(id, problem(e));
        }
      });
    } else if (request == ASK_FILES) {
      ValueCallback<Uri[]> to = waitingFiles;
      waitingFiles = null;
      if (to == null) return;
      List<Uri> picked = new ArrayList<>();
      if (result == RESULT_OK && data != null) {
        if (data.getClipData() != null) for (int i = 0; i < data.getClipData().getItemCount(); i++) picked.add(data.getClipData().getItemAt(i).getUri());
        else if (one != null) picked.add(one);
      }
      to.onReceiveValue(picked.isEmpty() ? null : picked.toArray(new Uri[0]));
    }
  }

  // ---------------------------------------------------------------- what a notebook asks of the phone

  /// A file for a note: the phone's own chooser.
  boolean choose(ValueCallback<Uri[]> files, WebChromeClient.FileChooserParams params) {
    if (waitingFiles != null) waitingFiles.onReceiveValue(null);
    waitingFiles = files;
    try {
      startActivityForResult(params.createIntent(), ASK_FILES);
    } catch (Exception e) {
      waitingFiles = null;
      return false;
    }
    return true;
  }

  /// To hear, for a recording: the reader is asked, by the phone, the first time.
  void hear(PermissionRequest r) {
    if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) { r.grant(new String[] { PermissionRequest.RESOURCE_AUDIO_CAPTURE }); return; }
    if (waitingHear != null) waitingHear.deny();
    waitingHear = r;
    requestPermissions(new String[] { Manifest.permission.RECORD_AUDIO }, ASK_HEAR);
  }

  @Override public void onRequestPermissionsResult(int request, String[] what, int[] granted) {
    super.onRequestPermissionsResult(request, what, granted);
    if (request != ASK_HEAR || waitingHear == null) return;
    PermissionRequest r = waitingHear;
    waitingHear = null;
    if (granted.length > 0 && granted[0] == PackageManager.PERMISSION_GRANTED) r.grant(new String[] { PermissionRequest.RESOURCE_AUDIO_CAPTURE });
    else r.deny();
  }

  /// Something of a notebook takes the whole screen.
  void whole(View shown, WebChromeClient.CustomViewCallback back) {
    if (whole != null) { back.onCustomViewHidden(); return; }
    whole = shown;
    wholeBack = back;
    root.addView(shown, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    shown.setBackgroundColor(0xff000000);
    bars(false);
    root.requestApplyInsets();
  }

  void unwhole() {
    if (whole == null) return;
    root.removeView(whole);
    whole = null;
    wholeBack = null;
    bars(true);
    root.requestApplyInsets();
    // (What had the screen had the keyboard as well. An earlier Android gives the focus back to the page while that is
    // still going - and then serves the keyboard to nobody: a field that is tapped has its caret, and no keyboard comes.
    // So once it is gone the page lets go of the focus and takes it again, unless it is served.)
    ui.post(() -> {
      Tab t = tabOf(active);
      View to = whole != null ? null : t == null ? shell : t.window != null ? t.window : t.view;
      android.view.inputmethod.InputMethodManager keys = (android.view.inputmethod.InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
      if (to == null || keys != null && keys.isActive(to)) return;
      to.clearFocus();
      to.requestFocus();
    });
  }

  @SuppressWarnings("deprecation")
  private void bars(boolean shown) {
    if (Build.VERSION.SDK_INT >= 30) {
      WindowInsetsController c = getWindow().getInsetsController();
      if (c == null) return;
      if (shown) c.show(WindowInsets.Type.systemBars());
      else {
        c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        c.hide(WindowInsets.Type.systemBars());
      }
    } else {
      int keep = View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | (dark() ? 0 : View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
      getWindow().getDecorView().setSystemUiVisibility(shown ? keep : keep | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
    }
  }

  void print(Tab t) {
    ui.post(() -> {
      try {
        if (!tabs.contains(t)) return;
        PrintManager pm = (PrintManager) getSystemService(Context.PRINT_SERVICE);
        pm.print(t.book.name(), t.view.createPrintDocumentAdapter(t.book.name()), new PrintAttributes.Builder().build());
      } catch (Exception e) { /* a phone that cannot print */ }
    });
  }

  /// A file a notebook hands out is laid into the downloads of the phone.
  void handOut(Tab t, String name, String mime, byte[] data) {
    io.execute(() -> {
      String type = mime == null || mime.isEmpty() ? "application/octet-stream" : mime.split(";")[0].trim();
      String n = name == null ? "" : name.replaceAll("[\\\\/:*?\"<>|\\x00-\\x1f]", " ").trim();
      if (n.isEmpty()) {
        String ext = MimeTypeMap.getSingleton().getExtensionFromMimeType(type);
        n = t.book.name() + (ext == null ? "" : "." + ext);
      }
      try {
        ContentValues v = new ContentValues();
        v.put(MediaStore.MediaColumns.DISPLAY_NAME, n);
        v.put(MediaStore.MediaColumns.MIME_TYPE, type);
        v.put(MediaStore.MediaColumns.IS_PENDING, 1);
        Uri at = getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, v);
        if (at == null) throw new java.io.IOException("downloads");
        try (OutputStream out = getContentResolver().openOutputStream(at)) {
          if (out == null) throw new java.io.IOException("downloads");
          out.write(data);
        } catch (Exception e) {
          getContentResolver().delete(at, null, null);
          throw e;
        }
        v.clear();
        v.put(MediaStore.MediaColumns.IS_PENDING, 0);
        getContentResolver().update(at, v, null, null);
        say("in_downloads", n);
      } catch (Exception e) {
        say("not_saved", n);
      }
    });
  }

  private String bookJs;

  /// What is put into every notebook's page (web/book.js).
  String bookScript() {
    if (bookJs == null) try (InputStream in = getAssets().open("book.js")) { bookJs = new String(Shelf.all(in), StandardCharsets.UTF_8); } catch (Exception e) { return null; }
    return bookJs;
  }

  // ---------------------------------------------------------------- the overview's own page

  private static WebResourceResponse gone() {
    return new WebResourceResponse(null, null, 404, "Not Found", new HashMap<>(), new ByteArrayInputStream(new byte[0]));
  }

  private WebResourceResponse shellFile(WebResourceRequest q) {
    Uri u = q.getUrl();
    // (the overview asks nothing of any network: what is not its own is not there)
    if (!SHELL.equals(u.getHost()) || !"GET".equals(q.getMethod()) || u.getPath() == null) return gone();
    String path = u.getPath().substring(1);
    Map<String, String> h = new HashMap<>();
    h.put("Cache-Control", "no-store");
    try {
      if (path.startsWith("thumbs/")) {
        String name = path.substring(7);
        if (!name.matches("[0-9a-z]{1,40}\\.jpg")) return gone();
        File f = new File(new File(getFilesDir(), "thumbs"), name);
        return f.isFile() ? new WebResourceResponse("image/jpeg", null, 200, "OK", h, new FileInputStream(f)) : gone();
      }
      String type = path.equals("shell.html") ? "text/html" : path.equals("shell.css") ? "text/css" : Arrays.asList("shell.js", "words.js", "bridge.js").contains(path) ? "text/javascript" : null;
      if (type == null) return gone();
      return new WebResourceResponse(type, "utf-8", 200, "OK", h, getAssets().open(path));
    } catch (Exception e) {
      return gone();
    }
  }

  @SuppressLint("SetJavaScriptEnabled")
  private void openShell() {
    shell = new WebView(this);
    shell.setBackgroundColor(paper());
    Tab.settle(shell.getSettings());
    shell.getSettings().setSupportMultipleWindows(false);
    shell.addJavascriptInterface(new Host(), "KubushkaHost");
    shell.setWebViewClient(new WebViewClient() {
      @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest q) { return shellFile(q); }
      @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest q) { return true; }
      @Override public boolean onRenderProcessGone(WebView v, android.webkit.RenderProcessGoneDetail d) {
        // (the overview is drawn anew: the notebooks that are open are not touched by it)
        ui.post(() -> { root.removeView(shell); shell.destroy(); openShell(); });
        return true;
      }
    });
    shell.setWebChromeClient(new WebChromeClient());
    root.addView(shell, 0, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    shell.loadUrl("http://" + SHELL + "/shell.html");
  }

  // ---------------------------------------------------------------- paper by day, and by night

  /// The paper the reader chose: as the phone has it, light, or dark.
  private void paperIs(String paper) {
    if (Build.VERSION.SDK_INT >= 31) {
      UiModeManager m = (UiModeManager) getSystemService(Context.UI_MODE_SERVICE);
      m.setApplicationNightMode(paper.equals("dark") ? UiModeManager.MODE_NIGHT_YES : paper.equals("light") ? UiModeManager.MODE_NIGHT_NO : UiModeManager.MODE_NIGHT_AUTO);
    } else if (tabs.isEmpty()) {
      // (an earlier Android turns the paper only when the window is made anew - not under an open notebook)
      recreate();
    }
  }

  @Override protected void attachBaseContext(Context base) {
    super.attachBaseContext(base);
    if (Build.VERSION.SDK_INT >= 31) return;
    String paper = readSettings(new File(base.getFilesDir(), "settings.json")).optString("paper");
    if (!paper.equals("light") && !paper.equals("dark")) return;
    Configuration c = new Configuration();
    c.uiMode = paper.equals("dark") ? Configuration.UI_MODE_NIGHT_YES : Configuration.UI_MODE_NIGHT_NO;
    applyOverrideConfiguration(c);
  }

  /// The strip's colour above, the paper's below: what is seen behind the bars of the phone.
  private final Drawable desk = new Drawable() {
    private final Paint paint = new Paint();
    @Override public void draw(Canvas c) {
      boolean d = dark();
      c.drawColor(d ? 0xff24272f : 0xffebe5d3);
      paint.setColor(d ? 0xff32343a : 0xffdcd7c9);
      if (whole == null) c.drawRect(0, 0, getBounds().width(), topInset, paint);
    }
    @Override public void setAlpha(int a) { }
    @Override public void setColorFilter(ColorFilter f) { }
    @Override public int getOpacity() { return PixelFormat.OPAQUE; }
  };

  @SuppressWarnings("deprecation")
  private void repaint() {
    boolean d = dark();
    desk.invalidateSelf();
    root.invalidate();
    if (shell != null) shell.setBackgroundColor(paper());
    for (Tab t : tabs) t.view.setBackgroundColor(paper());
    if (Build.VERSION.SDK_INT >= 30) {
      WindowInsetsController c = getWindow().getInsetsController();
      int light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
      if (c != null) c.setSystemBarsAppearance(d ? 0 : light, light);
    } else bars(whole == null);
    if (Build.VERSION.SDK_INT < 35) {
      getWindow().setStatusBarColor(0);
      getWindow().setNavigationBarColor(0);
    }
  }

  @Override public void onConfigurationChanged(Configuration c) {
    super.onConfigurationChanged(c);
    density = getResources().getDisplayMetrics().density;
    repaint();
    layout();
  }

  // ---------------------------------------------------------------- beginning and end

  private Updates updates;
  private final Runnable poll = new Runnable() {
    @Override public void run() {
      // every second or so, each open notebook is asked whether it holds what is not saved
      for (final Tab t : new ArrayList<>(tabs)) {
        if (t.loading) continue;
        t.ask(TOUCHED, (v) -> {
          boolean now = "true".equals(v);
          if (now != t.touched && tabs.contains(t)) { t.touched = now; tellState(); }
        });
      }
      if (resumed) ui.postDelayed(this, 1200);
    }
  };

  @SuppressWarnings("deprecation")
  @Override protected void onCreate(Bundle saved) {
    super.onCreate(saved);
    debug = (getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0;
    if (debug) WebView.setWebContentsDebuggingEnabled(true);
    settingsFile = new File(getFilesDir(), "settings.json");
    settings = readSettings(settingsFile);
    new File(getFilesDir(), "thumbs").mkdirs();
    away = new Elsewhere(this, settings, this::keepSettings, new File(getFilesDir(), "thumbs"));
    density = getResources().getDisplayMetrics().density;

    root = new FrameLayout(this);
    root.setBackground(desk);
    setContentView(root);
    if (Build.VERSION.SDK_INT >= 30) getWindow().setDecorFitsSystemWindows(false);
    root.setOnApplyWindowInsetsListener((v, in) -> {
      int l, t, r, b, bars, ime;
      if (Build.VERSION.SDK_INT >= 30) {
        android.graphics.Insets s = in.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()), k = in.getInsets(WindowInsets.Type.ime());
        l = s.left; t = s.top; r = s.right; bars = s.bottom; ime = k.bottom;
      } else {
        // (an earlier Android says only how much is taken at the foot: what is more than its own bar, and as high
        // as a keyboard, is the keyboard)
        l = in.getSystemWindowInsetLeft(); t = in.getSystemWindowInsetTop(); r = in.getSystemWindowInsetRight();
        int[] foot = Core.barAndKeys(in.getSystemWindowInsetBottom(), in.getStableInsetBottom(), density);
        bars = foot[0]; ime = foot[1];
      }
      // The keyboard lies over a notebook, which is told how much of it (as a browser on a phone has it: a sheet has
      // the shape of the window, and is not to change it with every word). The overview, and a notebook that
      // cannot be told, end where the keyboard begins.
      Tab front = whole == null ? tabOf(active) : null;
      // (What is too low to be a keyboard - a strip of suggestions - is not told of: the notebook ends above it.)
      keys = Core.keysAbove(bars, ime, density);
      b = keys > 0 && front != null && Boolean.TRUE.equals(front.covers) ? bars : Math.max(bars, ime);
      ui.post(this::tellKeys);
      // (what takes the whole screen takes all of it)
      if (whole != null) { l = 0; t = 0; r = 0; b = 0; }
      topInset = t;
      v.setPadding(l, t, r, b);
      desk.invalidateSelf();
      return Build.VERSION.SDK_INT >= 30 ? WindowInsets.CONSUMED : in.consumeSystemWindowInsets();
    });
    repaint();
    // (a later Android asks the app what "back" means before it does anything of its own)
    if (Build.VERSION.SDK_INT >= 33) getOnBackInvokedDispatcher().registerOnBackInvokedCallback(android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::back);

    // (the folder is asked for its notebooks beside the drawing thread - and before the overview asks for them)
    io.execute(() -> { openLibrary(); refresh(); });
    openShell();

    String feed = debug ? getIntent().getStringExtra("updates") : null;
    // (a test may say it is an earlier one, to be told of a later)
    String mine = debug ? getIntent().getStringExtra("version") : null;
    updates = new Updates(mine != null ? mine : version(), feed, settings, this::keepSettings, () -> tell("update", updates.view()));

    final ArrayList<String> again = saved == null ? null : saved.getStringArrayList("open");
    final String front = saved == null ? null : saved.getString("front");
    final Intent first = saved == null ? getIntent() : null;
    io.execute(() -> {
      // (what was open when the phone put the app away is open again)
      if (again != null) for (String file : again) try { openBook(file); } catch (Exception e) { /* gone meanwhile */ }
      if (again != null) try {
        onUi(() -> {
          Object to = "start";
          for (Tab t : tabs) if ((t.book.lib ? t.book.file : t.book.shelf.key()).equals(front)) to = t.key;
          select(to);
          return null;
        });
      } catch (Exception e) { /* then the last one is in front */ }
      if (first != null) opened(first);
    });
  }

  private String version() {
    try { return getPackageManager().getPackageInfo(getPackageName(), 0).versionName; } catch (Exception e) { return "0.0.0"; }
  }

  /// A notebook that was opened with the app, from the files of the phone.
  private void opened(Intent i) {
    if (i != null && (Intent.ACTION_SEND.equals(i.getAction()) || Intent.ACTION_SEND_MULTIPLE.equals(i.getAction()))) { sharedWith(i); return; }
    if (i == null || !Intent.ACTION_VIEW.equals(i.getAction()) || i.getData() == null) return;
    // (a test can say that the file may only be read: nothing else on an emulator hands one over like that)
    openUri(i.getData(), i.getFlags(), debug && i.getBooleanExtra("readonly", false));
  }

  @Override protected void onNewIntent(Intent i) {
    super.onNewIntent(i);
    io.execute(() -> opened(i));
  }

  @Override protected void onSaveInstanceState(Bundle out) {
    super.onSaveInstanceState(out);
    ArrayList<String> open = new ArrayList<>();
    for (Tab t : tabs) if (t.book.lib) open.add(t.book.file); else if (away.has(t.book.shelf.key())) open.add(t.book.shelf.key());
    out.putStringArrayList("open", open);
    Tab front = tabOf(active);
    out.putString("front", front == null ? null : front.book.lib ? front.book.file : front.book.shelf.key());
  }

  @Override protected void onResume() {
    super.onResume();
    resumed = true;
    ui.removeCallbacks(poll);
    ui.postDelayed(poll, 1200);
    // (what was done to the folder elsewhere meanwhile is seen now)
    io.execute(() -> {
      Shelf s = shelf;
      // (the folder may have been taken from the app meanwhile, in the settings of the phone - or given back)
      if (s instanceof Shelf.Tree ? !((Shelf.Tree) s).granted() : s == null && !settings.optString("dir").isEmpty()) {
        openLibrary();
        try { tell("folder", settingsView().optString("dir"), new JSONArray().put("guide").put("blank")); } catch (JSONException e) { /* cannot be */ }
      }
      refresh();
    });
    if (updates != null) updates.check(false);
  }

  @Override protected void onPause() {
    resumed = false;
    super.onPause();
  }

  @SuppressWarnings("deprecation")
  @Override public void onBackPressed() { back(); }

  /// The way back: out of what takes the whole screen, out of a file shown over a notebook,
  /// from a notebook to the overview - and from there out of the app, which stays as it is.
  private void back() {
    Tab t = tabOf(active);
    if (whole != null) {
      WebChromeClient.CustomViewCallback back = wholeBack;
      unwhole();
      if (back != null) back.onCustomViewHidden();
    } else if (t != null && t.window != null) shut(t);
    else if (t != null) select("start");
    // (on the overview, what is open there is closed first; with nothing open, the app is left)
    else tell("back");
  }

  @Override protected void onDestroy() {
    for (Tab t : new ArrayList<>(tabs)) t.close();
    tabs.clear();
    if (shell != null) { shell.destroy(); shell = null; }
    io.shutdown();
    super.onDestroy();
  }
}
