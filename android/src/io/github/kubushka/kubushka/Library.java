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
  private static final int KEPT = 4;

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
    JSONObject o = new JSONObject().put("fresh", i.fresh).put("locked", i.locked).put("plain", i.plain).put("sheets", i.sheets).put("notes", i.notes).put("todo", i.todo).put("aside", i.aside).put("title", i.title).put("book", i.book);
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
      shelf.create(file, ownName(shelf.read(from)));
      // (the copy is a notebook like any other: it is no template itself, and has a name for links of its own)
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
    shelf.create(file, ownName(html.getBytes(StandardCharsets.UTF_8)));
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
    shelf.create(to, ownName(mine(file)));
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
    Core.Info info = Core.inspect(new String(data, StandardCharsets.UTF_8));
    if (info == null) return "";
    String n = freeName(name);
    if (n.isEmpty()) return "";
    // (a notebook that comes from elsewhere keeps its name for links - unless one of the folder has that already)
    if (!info.book.isEmpty() && fileOf(info.book) != null) data = ownName(data);
    shelf.create(n + ".html", data);
    entry(n + ".html");
    keep();
    return n;
  }

  // ---------------------------------------------------------------- the notebooks among each other
  //
  // Names for links, and what the notebooks hold: launcher/library.js says the same, question for question.

  /// A copy has a name for links of its own (one under lock cannot: see `Core.withBookId`).
  private static byte[] ownName(byte[] data) {
    String named = Core.withBookId(new String(data, StandardCharsets.UTF_8), Core.newBookId());
    return named == null ? data : named.getBytes(StandardCharsets.UTF_8);
  }

  /// The files of the folder that are notebooks, and what is known of each. (Read while the overview may be
  /// reading the folder anew: what changes meanwhile is read again.)
  private List<String[]> notebooks() {
    for (int tries = 0; ; tries++) {
      try {
        List<String[]> out = new ArrayList<>();
        for (Iterator<String> k = index.keys(); k.hasNext();) {
          String file = k.next();
          JSONObject e = index.optJSONObject(file), info = e == null ? null : e.optJSONObject("info");
          if (info != null) out.add(new String[] { file, info.optString("book"), String.valueOf(e.optLong("mtime")), String.valueOf(info.optBoolean("locked")) });
        }
        return out;
      } catch (java.util.ConcurrentModificationException x) {
        if (tries > 5) return new ArrayList<>();
      }
    }
  }

  private static boolean conflictCopy(String f) {
    String low = f.toLowerCase(Locale.ROOT);
    return low.contains("sync-conflict") || low.contains("conflicted copy") || low.contains("(conflict");
  }

  /// The notebook of the folder that has this name for links - of copies that share it, the one that is no copy
  /// made by a program that keeps folders alike, or else the latest.
  String fileOf(String id) {
    if (!Core.validBook(id)) return null;
    String best = null;
    long when = 0;
    boolean copy = true;
    for (String[] n : notebooks()) {
      if (!id.equals(n[1])) continue;
      boolean c = conflictCopy(n[0]);
      long m = Long.parseLong(n[2]);
      if (best == null || (copy && !c) || (c == copy && m > when)) { best = n[0]; when = m; copy = c; }
    }
    return best;
  }

  /// The notebooks of the folder as a notebook is told of them: name for links, what it is called, file.
  JSONArray shelfOf() throws JSONException {
    List<String[]> all = notebooks();
    all.sort((x, y) -> nameOf(x[0]).compareTo(nameOf(y[0])));
    JSONArray out = new JSONArray();
    for (String[] n : all) out.put(new JSONObject().put("id", n[1]).put("title", nameOf(n[0])).put("file", n[0]));
    return out;
  }

  /// Gives a notebook of the folder a name for links, if it has none, and says what it is (null: it cannot have one).
  String nameForLinks(String file) throws IOException {
    if (file == null || !isPage(file) || file.contains("/")) return null;
    byte[] data = mine(file);
    String html = new String(data, StandardCharsets.UTF_8);
    Core.Info info = Core.inspect(html);
    if (info != null && !info.book.isEmpty()) return info.book;
    String id = Core.newBookId(), named = Core.withBookId(html, id);
    if (named == null) return null;
    shelf.write(file, named.getBytes(StandardCharsets.UTF_8));
    return id;
  }

  /// What a notebook of the folder holds (see `Core.contents`), read once for each state of its file.
  private final java.util.Map<String, Object[]> held = new java.util.HashMap<>();
  Core.Contents inside(String file) {
    Shelf.Item st;
    try { st = shelf.stat(file); } catch (IOException e) { st = null; }
    synchronized (held) {
      if (st == null) { held.remove(file); return null; }
      Object[] known = held.get(file);
      if (known != null && (Long) known[0] == st.mtime && (Long) known[1] == st.size) return (Core.Contents) known[2];
    }
    Core.Contents c;
    try { c = Core.contents(text(file)); } catch (Exception e) { return null; }
    synchronized (held) { held.put(file, new Object[] { st.mtime, st.size, c }); }
    return c;
  }

  /// The note that is nearest to a place in a notebook, as `^b12` (see `nearOf` in launcher/library.js): a notebook
  /// that carries an earlier Kubushka can be led to a note, not shown a sheet or a die.
  String nearOf(String file, String at) {
    at = Core.trim(at == null ? "" : at);
    java.util.regex.Matcher m = java.util.regex.Pattern.compile("^[§⬡]?\\^b(\\d+)").matcher(at);
    if (m.find()) return "^b" + m.group(1);
    if (at.isEmpty()) return "";
    Core.Contents c = inside(file);
    if (c == null) return "";
    m = java.util.regex.Pattern.compile("^§(\\d{1,9})\\.(\\d{1,9})$").matcher(at);
    if (m.matches()) {
      for (Core.Sheet sh : c.sheets) if (sh.die == Integer.parseInt(m.group(1)) && sh.face == Integer.parseInt(m.group(2)) && sh.first != 0) return "^b" + sh.first;
      return "";
    }
    m = java.util.regex.Pattern.compile("^⬡(\\d{1,9})$").matcher(at);
    if (m.matches()) {
      for (Core.Sheet sh : c.sheets) if (sh.die == Integer.parseInt(m.group(1)) && sh.first != 0) return "^b" + sh.first;
      return "";
    }
    if (at.startsWith("§") || at.startsWith("⬡")) return "";
    for (Core.Note n : c.notes) if (!n.name.isEmpty() && n.name.equalsIgnoreCase(at)) return "^b" + n.id;
    return "";
  }

  /// What the notes of a notebook are called: [number, name] of each note that begins with a heading.
  JSONArray names(String id) {
    String file = fileOf(id);
    Core.Contents c = file == null ? null : inside(file);
    if (c == null) return null;
    JSONArray out = new JSONArray();
    for (Core.Note n : c.notes) if (!n.name.isEmpty()) out.put(new JSONArray().put(n.id).put(n.name));
    return out;
  }

  /// The notes of the other notebooks of the folder that link into the notebook of the name `id`.
  JSONArray linksInto(String id, String self) throws JSONException {
    JSONArray out = new JSONArray();
    if (!Core.validBook(id)) return out;
    for (String[] n : notebooks()) {
      if (n[0].equals(self) || n[1].isEmpty() || n[1].equals(id)) continue;
      Core.Contents c = inside(n[0]);
      if (c == null) continue;
      for (Core.Link l : c.links) {
        if (!l.book.equals(id)) continue;
        String head = "";
        for (Core.Note x : c.notes) if (x.id == l.from) { head = Core.headOf(x.text, 60); break; }
        out.put(new JSONObject().put("book", n[1]).put("title", nameOf(n[0])).put("from", l.from).put("head", head).put("to", l.to));
      }
    }
    return out;
  }

  /// What is found inside the notebooks of the folder (see `search` in launcher/library.js).
  JSONArray search(String q, int most) throws JSONException {
    List<String> words = new ArrayList<>();
    for (String w : Core.trim(q == null ? "" : q).toLowerCase(Locale.ROOT).split("\\s+")) if (!w.isEmpty() && words.size() < 12) words.add(w);
    JSONArray out = new JSONArray();
    if (words.isEmpty()) return out;
    List<String[]> all = notebooks();
    all.sort((x, y) -> Long.compare(Long.parseLong(y[2]), Long.parseLong(x[2])));
    int left = most;
    for (String[] nb : all) {
      if (left <= 0) break;
      if (Boolean.parseBoolean(nb[3])) continue;
      Core.Contents c = inside(nb[0]);
      if (c == null) continue;
      List<JSONObject> found = new ArrayList<>();
      List<Integer> rank = new ArrayList<>();
      for (Core.Sheet sh : c.sheets) if ((!sh.title.isEmpty() || !sh.tags.isEmpty()) && has(sh.title + " " + sh.tags, words)) { found.add(hit("sheet", "§" + sh.die + "." + sh.face, sh.title, sh.tags, "")); rank.add(0); }
      for (Core.Die d : c.dice) if (has(d.name, words)) { found.add(hit("die", "⬡" + d.die, d.name, "", "")); rank.add(1); }
      for (Core.Note n : c.notes) {
        if (!has(n.text, words)) continue;
        String low = n.text.toLowerCase(Locale.ROOT);
        int i = Math.max(0, low.indexOf(words.get(0)));
        int ls = n.text.lastIndexOf('\n', i) + 1, le = n.text.indexOf('\n', ls);
        String line = Core.headOf(n.text.substring(ls, le < 0 ? n.text.length() : le), 120);
        String title = n.name.isEmpty() ? Core.headOf(n.text, 60) : n.name;
        String sheet = "";
        for (Core.Sheet sh : c.sheets) if (sh.die == n.die && sh.face == n.face) { sheet = sh.title; break; }
        found.add(hit("note", "^b" + n.id, title, sheet, !n.name.isEmpty() && !line.equals(n.name) ? line : ""));
        rank.add(has(title, words) ? 2 : 3);
      }
      if (found.isEmpty()) continue;
      Integer[] order = new Integer[found.size()];
      for (int i = 0; i < order.length; i++) order[i] = i;
      java.util.Arrays.sort(order, (x, y) -> rank.get(x) - rank.get(y));
      JSONArray shown = new JSONArray();
      int take = Math.min(left, 60);
      for (int i = 0; i < order.length && i < take; i++) shown.put(found.get(order[i]));
      out.put(new JSONObject().put("file", nb[0]).put("name", nameOf(nb[0])).put("found", shown).put("more", Math.max(0, found.size() - 60)));
      left -= Math.min(found.size(), 60);
    }
    return out;
  }

  private static boolean has(String text, List<String> words) {
    String low = text.toLowerCase(Locale.ROOT);
    for (String w : words) if (!low.contains(w)) return false;
    return true;
  }

  private static JSONObject hit(String kind, String go, String title, String tags, String text) throws JSONException {
    return new JSONObject().put("kind", kind).put("go", go).put("title", title).put("tags", tags).put("text", text);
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
