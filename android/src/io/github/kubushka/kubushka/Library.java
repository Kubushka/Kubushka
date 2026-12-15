package io.github.kubushka.kubushka;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.SecureRandom;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/// The notebooks the app knows: every Kubushka notebook that lies in one folder.
/// A notebook is a single HTML file; nothing about it is kept anywhere else but
/// what the app adds for its own overview - a colour, a small picture, and what it
/// read off the file the last time it looked (so that it need not read every file
/// again each time it starts). This is the `Library` of launcher/library.js, for a
/// folder as a phone gives one.
final class Library {
  /// The form of what is kept about the notebooks between two runs.
  private static final int KEPT = 3;

  /// The notebook new ones begin as: the one the app brings along.
  interface Guide {
    String text() throws IOException;
    /// Another word whenever it is another notebook.
    String key();
  }

  final Shelf shelf;
  final File dataDir, thumbs;
  private final Guide guide;
  private final File indexFile;
  private JSONObject index = new JSONObject();
  private Core.Program newest;
  private String newestKey = "";

  Library(Shelf shelf, File dataDir, File thumbs, Guide guide) {
    this.shelf = shelf;
    this.dataDir = dataDir;
    this.thumbs = thumbs;
    this.guide = guide;
    this.indexFile = new File(dataDir, "library.json");
    try {
      JSONObject j = new JSONObject(new String(Files.readAllBytes(indexFile.toPath()), StandardCharsets.UTF_8));
      if (shelf.key().equals(j.optString("dir")) && j.optJSONObject("books") != null) index = j.getJSONObject("books");
      // (what an earlier app read off the files is read again; who they are, and their colours, stay)
      if (j.optInt("v") != KEPT) for (Iterator<String> k = index.keys(); k.hasNext();) { JSONObject e = index.optJSONObject(k.next()); if (e != null) e.remove("mtime"); }
    } catch (Exception e) { /* nothing kept yet */ }
  }

  void keep() {
    try {
      dataDir.mkdirs();
      Shelf.writeWhole(indexFile, new JSONObject().put("v", KEPT).put("dir", shelf.key()).put("books", index).toString().getBytes(StandardCharsets.UTF_8));
    } catch (Exception e) { /* then it is read off the files again next time */ }
  }

  private static String newId() {
    byte[] b = new byte[6];
    new SecureRandom().nextBytes(b);
    StringBuilder hex = new StringBuilder();
    for (byte x : b) hex.append(Character.forDigit((x >> 4) & 15, 16)).append(Character.forDigit(x & 15, 16));
    return hex.toString();
  }

  private JSONObject entry(String file) throws JSONException {
    JSONObject e = index.optJSONObject(file);
    if (e == null) index.put(file, e = new JSONObject().put("id", newId()).put("color", 0).put("opened", 0));
    return e;
  }

  JSONObject known(String file) { return index.optJSONObject(file); }

  File thumbOf(String id) { return new File(thumbs, id + ".jpg"); }

  static boolean isPage(String name) {
    String l = name.toLowerCase(Locale.ROOT);
    return (l.endsWith(".html") || l.endsWith(".htm")) && !name.startsWith(".");
  }

  static String nameOf(String file) { return file.replaceAll("(?i)\\.html?$", ""); }

  String text(String file) throws IOException { return new String(shelf.read(file), StandardCharsets.UTF_8); }

  /// The program new notebooks begin with - the app's own: its number and its mark.
  Core.Program latest() {
    if (guide == null) return null;
    try {
      if (newest == null || !newestKey.equals(guide.key())) {
        newest = Core.program(guide.text());
        newestKey = guide.key();
      }
    } catch (Exception e) { return null; }
    return newest != null && !newest.mark.isEmpty() ? newest : null;
  }

  /// Does a notebook carry an earlier Kubushka than the app's? Its number says so, and nothing else: one of the
  /// same number may have been built a little later than the app's own, and is left as it is.
  private boolean stale(JSONObject info) { return stale(info, latest()); }

  static boolean stale(JSONObject info, Core.Program now) {
    String mark = info == null ? "" : info.optString("mark");
    return now != null && !mark.isEmpty() && !mark.equals(now.mark) && Core.later(now.version, info.optString("version"));
  }

  static JSONObject json(Core.Info i) throws JSONException {
    JSONObject o = new JSONObject().put("fresh", i.fresh).put("locked", i.locked).put("plain", i.plain).put("sheets", i.sheets).put("notes", i.notes).put("todo", i.todo).put("aside", i.aside).put("title", i.title);
    if (i.mark != null) o.put("version", i.version).put("mark", i.mark);
    return o;
  }

  /// What the overview shows of one notebook.
  JSONObject card(String file) throws JSONException {
    JSONObject e = index.getJSONObject(file), info = e.optJSONObject("info");
    if (info == null) info = new JSONObject();
    File t = thumbOf(e.optString("id"));
    long thumb = t.isFile() ? t.lastModified() : 0;
    return new JSONObject().put("file", file).put("id", e.optString("id")).put("name", nameOf(file)).put("color", e.optInt("color")).put("opened", e.optLong("opened"))
      .put("mtime", e.optLong("mtime")).put("size", e.optLong("size")).put("info", info).put("template", e.optBoolean("template")).put("stale", stale(info))
      .put("thumb", thumb != 0 && !info.optBoolean("locked") ? "thumbs/" + e.optString("id") + ".jpg?" + thumb : "");
  }

  /// Every notebook in the folder. Files that have not changed since they were last
  /// read are not read again.
  JSONArray list() throws IOException, JSONException {
    List<Shelf.Item> items = shelf.list();
    Set<String> names = new HashSet<>();
    List<String> found = new ArrayList<>();
    boolean changed = false;
    for (Shelf.Item it : items) {
      if (!isPage(it.name)) continue;
      names.add(it.name);
      JSONObject known = index.optJSONObject(it.name);
      if (known != null && known.has("mtime") && known.optLong("mtime") == it.mtime && known.optLong("size") == it.size) {
        if (known.optJSONObject("info") != null) found.add(it.name);
        continue;
      }
      Core.Info info = null;
      try { info = Core.inspect(text(it.name)); } catch (Exception e) { info = null; }
      changed = true;
      if (info == null) {
        // (some other page: remembered as such, so that it is not read again)
        JSONObject e = known != null && known.optJSONObject("info") == null ? known : new JSONObject().put("id", "").put("color", 0).put("opened", 0);
        index.put(it.name, e.put("mtime", it.mtime).put("size", it.size).put("info", JSONObject.NULL));
        continue;
      }
      JSONObject e = entry(it.name);
      if (e.optString("id").isEmpty()) e.put("id", newId());
      e.put("mtime", it.mtime).put("size", it.size).put("info", json(info));
      // (a notebook that is under lock now: the picture taken of it before does not stay in the open)
      if (info.locked) thumbOf(e.optString("id")).delete();
      found.add(it.name);
    }
    List<String> gone = new ArrayList<>();
    for (Iterator<String> k = index.keys(); k.hasNext();) { String file = k.next(); if (!names.contains(file)) gone.add(file); }
    for (String file : gone) {
      JSONObject e = index.optJSONObject(file);
      index.remove(file);
      changed = true;
      if (e != null && !e.optString("id").isEmpty()) thumbOf(e.optString("id")).delete();
    }
    if (changed) keep();
    JSONArray out = new JSONArray();
    for (String f : found) out.put(card(f));
    return out;
  }

  private Set<String> taken() throws IOException {
    Set<String> t = new HashSet<>();
    for (Shelf.Item i : shelf.list()) t.add(i.name.toLowerCase(Locale.ROOT));
    return t;
  }

  /// A name nothing in the folder has yet: the one asked for, or that with a number.
  String freeName(String wish) throws IOException {
    String base = Core.cleanName(wish);
    if (base.isEmpty()) return "";
    Set<String> t = taken();
    if (!t.contains((base + ".html").toLowerCase(Locale.ROOT))) return base;
    for (int i = 2; i < 10000; i++) if (!t.contains((base + " " + i + ".html").toLowerCase(Locale.ROOT))) return base + " " + i;
    return "";
  }

  /// A new notebook of a kind: 'guide' (it begins with its first notes), 'blank' (how it
  /// works is out of sight), or 'template': a copy of the notebook `from` of this folder,
  /// one that is marked as a template. Nothing is ever written over.
  /// A template of the folder, as it is now: what a new notebook made from it begins as.
  byte[] template(String from) throws IOException {
    JSONObject e = from == null ? null : index.optJSONObject(from);
    if (e == null || !e.optBoolean("template") || e.optJSONObject("info") == null) throw new Shelf.Problem("bad_kind");
    return mine(from);
  }

  String create(String name, String kind, int color, String from) throws IOException, JSONException {
    String n = Core.cleanName(name);
    if (n.isEmpty()) throw new Shelf.Problem("bad_name");
    String file = n + ".html";
    if (taken().contains(file.toLowerCase(Locale.ROOT))) throw new Shelf.Problem("exists");
    if ("template".equals(kind)) {
      JSONObject e = from == null ? null : index.optJSONObject(from);
      if (e == null || !e.optBoolean("template") || e.optJSONObject("info") == null) throw new Shelf.Problem("bad_kind");
      shelf.create(file, shelf.read(from));
      // (the copy is a notebook like any other: it is no template itself)
      entry(file).put("color", color);
      keep();
      return file;
    }
    if (guide == null || !("guide".equals(kind) || "blank".equals(kind))) throw new Shelf.Problem("bad_kind");
    String html = guide.text();
    if ("blank".equals(kind)) {
      int at = html.indexOf(Core.STORE), a = at + Core.STORE.length(), b = html.indexOf("</script>", a);
      if (at < 0 || b < 0 || !Core.trim(html.substring(a, b)).equals("{}")) throw new Shelf.Problem("bad_kind");
      html = html.substring(0, a) + "{\"plain\":1}" + html.substring(b);
    }
    shelf.create(file, html.getBytes(StandardCharsets.UTF_8));
    entry(file).put("color", color);
    keep();
    return file;
  }

  /// This file of the folder, if it is a notebook - now, as it lies there. Nothing that is not is renamed, copied,
  /// thrown away or written by the app: a folder may hold other pages, and they are not its business.
  private byte[] mine(String file) throws IOException {
    byte[] data = shelf.read(file);
    if (Core.inspect(new String(data, StandardCharsets.UTF_8)) == null) throw new Shelf.Problem("not_a_notebook");
    return data;
  }

  String rename(String file, String wish) throws IOException, JSONException {
    String n = Core.cleanName(wish);
    if (n.isEmpty()) throw new Shelf.Problem("bad_name");
    String to = n + ".html";
    if (to.equals(file)) return file;
    // (another notebook of that name - but not this one, written with other capitals)
    if (!to.equalsIgnoreCase(file) && taken().contains(to.toLowerCase(Locale.ROOT))) throw new Shelf.Problem("exists");
    mine(file);
    shelf.rename(file, to);
    JSONObject e = index.optJSONObject(file);
    if (e != null) {
      index.put(to, e);
      index.remove(file);
    }
    keep();
    return to;
  }

  String duplicate(String file) throws IOException, JSONException {
    String n = freeName(nameOf(file));
    if (n.isEmpty()) throw new Shelf.Problem("bad_name");
    String to = n + ".html";
    shelf.create(to, mine(file));
    JSONObject from = index.optJSONObject(file);
    entry(to).put("color", from == null ? 0 : from.optInt("color"));
    keep();
    return to;
  }

  void remove(String file) throws IOException {
    JSONObject e = index.optJSONObject(file);
    mine(file);
    shelf.trash(file);
    if (e != null && !e.optString("id").isEmpty()) thumbOf(e.optString("id")).delete();
    index.remove(file);
    keep();
  }

  /// A copy of a notebook that lies elsewhere. Says the name it has here - or nothing, if it is no notebook.
  String takeIn(String name, byte[] data) throws IOException, JSONException {
    if (Core.inspect(new String(data, StandardCharsets.UTF_8)) == null) return "";
    String n = freeName(name);
    if (n.isEmpty()) return "";
    shelf.create(n + ".html", data);
    entry(n + ".html");
    keep();
    return n;
  }

  void setColor(String file, int color) throws JSONException {
    JSONObject e = index.optJSONObject(file);
    if (e == null) return;
    e.put("color", Math.max(0, Math.min(5, color)));
    keep();
  }

  /// A notebook is marked as one that new notebooks can be made from - or no longer.
  void setTemplate(String file, boolean on) throws JSONException {
    JSONObject e = index.optJSONObject(file);
    if (e == null || e.optJSONObject("info") == null) return;
    if (on) e.put("template", true);
    else e.remove("template");
    keep();
  }

  void touchOpened(String file) throws JSONException {
    JSONObject e = index.optJSONObject(file);
    if (e == null) return;
    e.put("opened", System.currentTimeMillis());
    keep();
  }

  /// The app's program around the notes of a notebook. What the file was before is
  /// kept beside the app's own things, one copy for each notebook.
  void update(String file) throws IOException, JSONException {
    Core.Program now = latest();
    JSONObject e = index.optJSONObject(file);
    if (now == null || e == null || e.optJSONObject("info") == null) throw new Shelf.Problem("not_a_notebook");
    byte[] was = shelf.read(file);
    String old = new String(was, StandardCharsets.UTF_8), made;
    try { made = Core.renew(guide.text(), old); } catch (IllegalArgumentException x) { throw new Shelf.Problem("not_a_notebook"); }
    // (never without having looked: the notes must be in it as they were, the program must be
    // the new one, and nothing of the reader's may be missing)
    if (!Core.renewedWell(old, made, now.mark)) throw new Shelf.Problem("not_a_notebook");
    File before = new File(dataDir, "before-update");
    before.mkdirs();
    String id = e.optString("id");
    File copy = new File(before, id + " " + file);
    File[] others = before.listFiles((d, n) -> n.startsWith(id + " ") && !n.equals(copy.getName()));
    if (others != null) for (File f : others) f.delete();
    Shelf.writeWhole(copy, was);
    shelf.write(file, made.getBytes(StandardCharsets.UTF_8));
  }
}
