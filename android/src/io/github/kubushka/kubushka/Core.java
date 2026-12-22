package io.github.kubushka.kubushka;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.text.Normalizer;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

/// What a notebook's file says of itself, and how the program in it is renewed.
///
/// This is launcher/library.js, said again in Java: the same parts of a page,
/// the same mark of a program, the same renewed page - byte for byte (the test
/// in android/test/ holds the two against each other). Nothing here knows of
/// Android: it reads text and gives text.
final class Core {
  private Core() {}

  static final String STORE = "<script type=\"application/json\" id=\"store\">";
  static final int MOST = 80;
  private static final String OPEN = "<script", CLOSE = "</script>";

  // ---------------------------------------------------------------- the parts of a notebook's page

  static final class Part {
    String attrs, text;
    int from, to;
  }

  /// The script elements of a page: their attributes, their text, and where they stand.
  static List<Part> parts(String html) {
    List<Part> out = new ArrayList<>();
    int at = 0;
    for (;;) {
      int i = html.indexOf("\n" + OPEN + " ", at);
      if (i < 0) break;
      int a = i + 1 + OPEN.length(), gt = html.indexOf('>', a), end = html.indexOf(CLOSE, a);
      if (gt < 0 || end < 0 || gt > end) break;
      Part p = new Part();
      p.attrs = html.substring(a, gt);
      p.text = html.substring(gt + 1, end);
      p.from = i + 1;
      p.to = end + CLOSE.length();
      out.add(p);
      at = p.to;
    }
    return out;
  }

  static String attr(String attrs, String name) {
    String key = " " + name + "=\"";
    int i = attrs.indexOf(key);
    if (i < 0) return null;
    int j = attrs.indexOf('"', i + key.length());
    return j < 0 ? null : attrs.substring(i + key.length(), j);
  }

  static boolean plainName(String n) {
    if (n == null || n.isEmpty() || n.startsWith(".")) return false;
    for (int i = 0; i < n.length(); i++) {
      char c = n.charAt(i);
      if (c == '/' || c == '\\' || c == '"' || c == '<' || c == '>' || c == '&' || c <= 0x1f || c == 0x7f) return false;
    }
    return true;
  }

  private static boolean isReaders(Part p) {
    return "store".equals(attr(p.attrs, "id")) || "vault".equals(attr(p.attrs, "id")) || attr(p.attrs, "data-file") != null || attr(p.attrs, "data-version") != null;
  }

  private static Part byId(List<Part> list, String id) {
    for (Part p : list) if (id.equals(attr(p.attrs, "id"))) return p;
    return null;
  }

  static final class Program {
    String version = "", mark = "";
  }

  /// Which program a page carries: its number (from the Cargo.toml it holds), and a
  /// mark that is the same for two pages exactly when everything but the reader's
  /// own - notes, vault, kept files - is the same in both.
  static Program program(String html) {
    List<Part> list = parts(html);
    if (byId(list, "wasm") == null) return null;
    MessageDigest h;
    try { h = MessageDigest.getInstance("SHA-256"); } catch (Exception e) { throw new IllegalStateException(e); }
    Program out = new Program();
    int at = 0;
    for (Part p : list) {
      if ("Cargo.toml".equals(attr(p.attrs, "data-src"))) out.version = versionIn(p.text);
      if (!isReaders(p)) continue;
      // (with the line it stands on: how many of them there are says nothing of the program)
      h.update(html.substring(at, p.from - 1).getBytes(StandardCharsets.UTF_8));
      at = p.to;
    }
    h.update(html.substring(at).getBytes(StandardCharsets.UTF_8));
    StringBuilder hex = new StringBuilder();
    for (byte b : h.digest()) hex.append(Character.forDigit((b >> 4) & 15, 16)).append(Character.forDigit(b & 15, 16));
    out.mark = hex.substring(0, 24);
    return out;
  }

  /// `version = "…"` at the beginning of a line of a Cargo.toml - the first there is.
  private static String versionIn(String toml) {
    int i = 0;
    while (i <= toml.length()) {
      if (toml.startsWith("version", i)) {
        int j = i + 7;
        while (j < toml.length() && space(toml.charAt(j))) j++;
        if (j < toml.length() && toml.charAt(j) == '=') {
          j++;
          while (j < toml.length() && space(toml.charAt(j))) j++;
          if (j < toml.length() && toml.charAt(j) == '"') {
            int k = toml.indexOf('"', j + 1);
            if (k > j + 1) return toml.substring(j + 1, k);
          }
        }
      }
      // (the next beginning of a line)
      int n = i;
      while (n < toml.length() && !lineEnd(toml.charAt(n))) n++;
      if (n >= toml.length()) break;
      i = n + 1;
    }
    return "";
  }

  /// What is lower than this at the foot of a window is no keyboard (in dp): a bar of the phone, a strip of
  /// suggestions beside a keyboard with real keys. A keyboard on glass is higher.
  static final int LOW = 80;

  /// An Android before 11 says only how much of the foot of the window is taken (`taken`), and how much its own bar
  /// takes for good (`stable`) - in pixels. Of that: { what the phone's bar takes, what the keyboard takes with it }.
  /// What is taken beyond the bar is a keyboard only if it is as high as one: there are phones whose bar can be put
  /// away, and which say of it that it takes nothing for good - the bar is no keyboard for that, and stays a bar.
  static int[] barAndKeys(int taken, int stable, float density) {
    taken = Math.max(0, taken);
    stable = Math.max(0, stable);
    if (taken - stable > LOW * density) return new int[] { Math.min(stable, taken), taken };
    return new int[] { taken, 0 };
  }

  /// How much of the foot of the window the keyboard takes above the phone's own bar, in pixels: nothing, if what
  /// lies there is too low to be a keyboard.
  static int keysAbove(int bars, int ime, float density) {
    int k = ime - Math.max(0, bars);
    return k > LOW * density ? k : 0;
  }

  /// Is version `a` later than version `b`? (1.10.0 is later than 1.9.3; a page without a number is the earliest.)
  static boolean later(String a, String b) {
    long[] x = numbers(a), y = numbers(b);
    for (int i = 0; i < 3; i++) if (x[i] != y[i]) return x[i] > y[i];
    return false;
  }

  private static long[] numbers(String v) {
    long[] out = new long[3];
    if (v == null) return out;
    int n = 0, at = 0;
    for (int i = 0; i <= v.length() && n < 3; i++) {
      if (i == v.length() || v.charAt(i) == '.' || v.charAt(i) == '+' || v.charAt(i) == '-') {
        out[n++] = leading(v.substring(at, i));
        at = i + 1;
      }
    }
    return out;
  }

  /// The whole number a text begins with, or nothing.
  private static long leading(String s) {
    int i = 0;
    while (i < s.length() && space(s.charAt(i))) i++;
    long n = 0;
    boolean any = false;
    for (; i < s.length() && s.charAt(i) >= '0' && s.charAt(i) <= '9'; i++) {
      any = true;
      if (n < 1_000_000_000_000L) n = n * 10 + (s.charAt(i) - '0');
    }
    return any ? n : 0;
  }

  private static String el(String attrs, String text) {
    return OPEN + attrs + ">" + text + CLOSE;
  }

  /// The program of `fresh` around what is the reader's in `old`: its notes, what its
  /// lock has sealed, the files kept in it, and the earlier versions it keeps of itself. Byte for byte what
  /// `./build.sh --notes old.html` makes of the same two.
  static String renew(String fresh, String old) {
    List<Part> mine = parts(old), theirs = parts(fresh);
    Part store = byId(mine, "store"), slot = byId(theirs, "store"), wasm = byId(theirs, "wasm");
    if (store == null || slot == null || wasm == null || slot.from > wasm.from) throw new IllegalArgumentException("not_a_notebook");
    Part vault = byId(mine, "vault");
    List<Part> kept = new ArrayList<>();
    Set<String> names = new HashSet<>();
    for (Part p : mine) {
      String f = attr(p.attrs, "data-file");
      if (plainName(f)) { kept.add(p); names.add(f); }
    }
    StringBuilder out = new StringBuilder(fresh.length() + old.length() / 2);
    int at = 0;
    for (Part p : theirs) {
      String id = attr(p.attrs, "id"), file = attr(p.attrs, "data-file");
      if ("store".equals(id)) {
        out.append(fresh, at, p.from);
        for (Part v : mine) if (attr(v.attrs, "data-version") != null) out.append(el(v.attrs, v.text)).append('\n');
        out.append(el(" type=\"application/json\" id=\"store\"", store.text));
        if (vault != null) out.append('\n').append(el(" type=\"application/octet-stream\" id=\"vault\"", vault.text));
      } else if ("vault".equals(id) || attr(p.attrs, "data-version") != null || (file != null && names.contains(file))) {
        // (the new page's own is put aside for the reader's: with the line it stood on)
        out.append(fresh, at, p.from - 1);
        at = p.to;
        continue;
      } else if ("wasm".equals(id)) {
        out.append(fresh, at, p.from);
        for (Part k : kept) {
          String mime = attr(k.attrs, "data-mime");
          out.append(el(" type=\"application/octet-stream\" data-file=\"" + attr(k.attrs, "data-file") + "\" data-mime=\"" + (mime == null ? "" : mime) + "\"", k.text)).append('\n');
        }
        out.append(fresh, p.from, p.to);
      } else {
        continue;
      }
      at = p.to;
    }
    return out.append(fresh, at, fresh.length()).toString();
  }

  /// Is the renewed page what it must be: the notes as they were, the program the new
  /// one, and nothing of the reader's missing - what a lock has sealed, the files, the
  /// earlier versions?
  static boolean renewedWell(String old, String made, String wantMark) {
    Part a = byId(parts(old), "store"), b = byId(parts(made), "store");
    Program prog = program(made);
    if (a == null || b == null || !a.text.equals(b.text) || prog == null || !prog.mark.equals(wantMark)) return false;
    Set<String> has = new HashSet<>();
    for (Part p : parts(made)) has.add(p.attrs + ">" + p.text);
    for (Part p : parts(old)) {
      boolean readers = "vault".equals(attr(p.attrs, "id")) || attr(p.attrs, "data-version") != null || plainName(attr(p.attrs, "data-file"));
      if (readers && !has.contains(p.attrs + ">" + p.text)) return false;
    }
    return true;
  }

  // ---------------------------------------------------------------- what a file says of its notebook

  static final class Info {
    boolean fresh = true, locked, plain;
    int sheets, notes, todo, aside;
    String title = "", version, mark;
    /// Its name for links ("": none).
    String book = "";
  }

  /// Is this the page of a notebook at all? (What `inspect` asks first.)
  static boolean isNotebook(String html) {
    return html.contains(STORE) && html.contains("id=\"wasm\"");
  }

  /// What a notebook's file says of it - or null, if the file is not a notebook.
  static Info inspect(String html) {
    int at = html.indexOf(STORE);
    if (at < 0 || !html.contains("id=\"wasm\"")) return null;
    int a = at + STORE.length(), b = html.indexOf("</script>", a);
    // (what is counted is what is shown: of a notebook that keeps how it works out of
    // sight, the sheets and notes that explain it are not its contents)
    Info info = new Info();
    Object s;
    try { s = new Json(html.substring(a, b < 0 ? a : b)).whole(); } catch (RuntimeException e) { return info; }
    if (!(s instanceof Map) && !(s instanceof List)) return info;
    Map<?, ?> m = s instanceof Map ? (Map<?, ?>) s : null;
    info.locked = m != null && truthy(m.get("locked"));
    info.plain = m != null && truthy(m.get("plain"));
    info.book = m != null && m.get("id") instanceof String && validBook((String) m.get("id")) ? (String) m.get("id") : "";
    Program prog = program(html);
    if (prog != null) { info.version = prog.version; info.mark = prog.mark; }
    List<?> dice = m != null && m.get("dice") instanceof List ? (List<?>) m.get("dice") : new ArrayList<>();
    info.fresh = !info.locked && dice.isEmpty();
    for (Object d : dice) {
      if (!(d instanceof Map)) continue;
      for (int g = 0; g < 2; g++) {
        Object group = ((Map<?, ?>) d).get(g == 0 ? "f" : "h");
        if (!(group instanceof List)) continue;
        for (Object f : (List<?>) group) {
          if (!(f instanceof Map)) continue;
          Object nb = ((Map<?, ?>) f).get("b"), sk = ((Map<?, ?>) f).get("s");
          List<?> notes = nb instanceof List ? (List<?>) nb : new ArrayList<>();
          if (g == 1) { info.aside += notes.size(); continue; }
          if (!notes.isEmpty() || (sk instanceof List && !((List<?>) sk).isEmpty())) info.sheets++;
          info.notes += notes.size();
          for (Object n : notes) {
            String text = n instanceof List && ((List<?>) n).size() > 5 && ((List<?>) n).get(5) instanceof String ? (String) ((List<?>) n).get(5) : "";
            info.todo += openTasks(text);
            if (info.title.isEmpty() && text.startsWith("#")) {
              String h = head(text);
              info.title = h.length() > 120 ? h.substring(0, 120) : h;
            }
          }
        }
      }
    }
    return info;
  }

  private static boolean truthy(Object v) {
    if (v == null || v == Json.NULL) return false;
    if (v instanceof Boolean) return (Boolean) v;
    if (v instanceof Double) return (Double) v != 0 && !((Double) v).isNaN();
    if (v instanceof String) return !((String) v).isEmpty();
    return true;
  }

  /// White space, as the pages of the web count it.
  static boolean space(char c) {
    return c == ' ' || (c >= 9 && c <= 13) || c == 0xa0 || c == 0x1680 || (c >= 0x2000 && c <= 0x200a) || c == 0x2028 || c == 0x2029 || c == 0x202f || c == 0x205f || c == 0x3000 || c == 0xfeff;
  }

  private static boolean lineEnd(char c) {
    return c == '\n' || c == '\r' || c == 0x2028 || c == 0x2029;
  }

  static String trim(String s) {
    int a = 0, b = s.length();
    while (a < b && space(s.charAt(a))) a++;
    while (b > a && space(s.charAt(b - 1))) b--;
    return s.substring(a, b);
  }

  /// How many lines of a note are tasks still to do: `- [ ]`, `1. [ ]`.
  private static int openTasks(String t) {
    int count = 0, n = t.length(), from = 0;
    for (int i = 0; i < n; i++) {
      if (i < from || !(i == 0 || lineEnd(t.charAt(i - 1)))) continue;
      int j = i;
      while (j < n && space(t.charAt(j))) j++;
      if (j < n && (t.charAt(j) == '-' || t.charAt(j) == '*' || t.charAt(j) == '+')) j++;
      else {
        int d = j;
        while (j < n && t.charAt(j) >= '0' && t.charAt(j) <= '9') j++;
        if (j == d || j >= n || (t.charAt(j) != '.' && t.charAt(j) != ')')) continue;
        j++;
      }
      int w = j;
      while (j < n && space(t.charAt(j))) j++;
      if (j == w || !t.startsWith("[ ]", j)) continue;
      count++;
      from = j + 3;
    }
    return count;
  }

  /// The heading a note begins with, as plain words.
  private static String head(String text) {
    int nl = text.indexOf('\n');
    String s = nl < 0 ? text : text.substring(0, nl);
    int i = 0;
    while (i < s.length() && s.charAt(i) == '#') i++;
    if (i > 0) while (i < s.length() && space(s.charAt(i))) i++;
    s = s.substring(i);
    // (tags are no part of a name: " #tag" becomes a blank)
    StringBuilder b = new StringBuilder();
    for (i = 0; i < s.length();) {
      int hash = -1;
      if (i == 0 && s.charAt(0) == '#') hash = 0;
      else if (space(s.charAt(i)) && i + 1 < s.length() && s.charAt(i + 1) == '#') hash = i + 1;
      if (hash >= 0) {
        int j = hash + 1;
        while (j < s.length() && !space(s.charAt(j)) && s.charAt(j) != '#') j++;
        if (j > hash + 1) { b.append(' '); i = j; continue; }
      }
      b.append(s.charAt(i++));
    }
    StringBuilder c = new StringBuilder();
    for (i = 0; i < b.length(); i++) {
      char ch = b.charAt(i);
      if (ch != '*' && ch != '_' && ch != '~' && ch != '=' && ch != '`' && ch != '[' && ch != ']') c.append(ch);
    }
    return trim(c.toString());
  }

  // ---------------------------------------------------------------- a notebook's name for links, and what it holds
  //
  // As launcher/library.js says them (`withBookId`, `contents`, `headOf`): notes of one notebook link into another
  // by its name for links, `[[@k3f9m2q8xw4t/Some note]]`, which it keeps in its notes (the store's `id`).

  private static final String SIGNS = "abcdefghijkmnpqrstuvwxyz23456789";
  private static final java.util.regex.Pattern BOOK = java.util.regex.Pattern.compile("[a-z0-9]{6,32}");
  private static final java.util.regex.Pattern LINK = java.util.regex.Pattern.compile("\\[\\[@([a-z0-9]{6,32})(?:/([^\\]|\n]*))?(?:\\|[^\\]\n]*)?\\]\\]");
  private static final java.util.regex.Pattern HEADING = java.util.regex.Pattern.compile("^[ \t]{0,3}#{1,6}[ \t]+(.*)$");
  private static final java.util.regex.Pattern FENCE = java.util.regex.Pattern.compile("^[ \t]*(```|~~~).*", java.util.regex.Pattern.DOTALL);

  static boolean validBook(String id) { return id != null && BOOK.matcher(id).matches(); }

  static String newBookId() {
    java.security.SecureRandom r = new java.security.SecureRandom();
    StringBuilder b = new StringBuilder();
    for (int i = 0; i < 12; i++) b.append(SIGNS.charAt(r.nextInt(SIGNS.length())));
    return b.toString();
  }

  /// A string as JSON.stringify writes it.
  static String quote(String s) {
    StringBuilder b = new StringBuilder("\"");
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      switch (c) {
        case '"': b.append("\\\""); break;
        case '\\': b.append("\\\\"); break;
        case '\n': b.append("\\n"); break;
        case '\r': b.append("\\r"); break;
        case '\t': b.append("\\t"); break;
        case '\b': b.append("\\b"); break;
        case '\f': b.append("\\f"); break;
        default:
          if (c < 0x20 || (Character.isSurrogate(c) && !(Character.isHighSurrogate(c) && i + 1 < s.length() && Character.isLowSurrogate(s.charAt(i + 1))) && !(Character.isLowSurrogate(c) && i > 0 && Character.isHighSurrogate(s.charAt(i - 1))))) b.append(String.format("\\u%04x", (int) c));
          else b.append(c);
      }
    }
    return b.append('"').toString();
  }

  /// The page with `id` as the notebook's name for links: nothing else of it is changed. Null for a page whose
  /// notes cannot be read - or are under lock: the name lies inside too, and only the notebook can write there.
  static String withBookId(String html, String id) {
    int at = html.indexOf(STORE);
    if (at < 0 || !validBook(id)) return null;
    int a = at + STORE.length(), b = html.indexOf("</script>", a);
    if (b < 0) return null;
    Object s;
    try { s = new Json(html.substring(a, b)).whole(); } catch (RuntimeException e) { return null; }
    if (!(s instanceof Map) || truthy(((Map<?, ?>) s).get("locked"))) return null;
    Object old = ((Map<?, ?>) s).get("id");
    String text = trim(html.substring(a, b));
    if (old instanceof String && !((String) old).isEmpty()) {
      String was = "\"id\":" + quote((String) old);
      int i = text.indexOf(was);
      if (i < 0) return null;
      text = text.substring(0, i) + "\"id\":" + quote(id) + text.substring(i + was.length());
    } else {
      if (!text.startsWith("{")) return null;
      String rest = text.substring(1);
      text = "{\"id\":" + quote(id) + (trim(rest).startsWith("}") ? "" : ",") + rest;
    }
    try {
      Object again = new Json(text).whole();
      if (!(again instanceof Map) || !id.equals(((Map<?, ?>) again).get("id"))) return null;
    } catch (RuntimeException e) { return null; }
    return html.substring(0, a) + text + html.substring(b);
  }

  /// What a notebook holds, to be searched and linked to from outside (see `contents` in launcher/library.js).
  static final class Contents {
    String book = "";
    boolean locked;
    final List<Sheet> sheets = new ArrayList<>();
    final List<Die> dice = new ArrayList<>();
    final List<Note> notes = new ArrayList<>();
    final List<Link> links = new ArrayList<>();
  }
  static final class Sheet { int die, face, notes, first; String title, tags; }
  static final class Die { int die; String name; }
  static final class Note { int id, die, face; String text, name; }
  static final class Link { int from; String book, to; }

  private static int whole(Object v) {
    if (!(v instanceof Double)) return 0;
    double d = (Double) v;
    return Double.isNaN(d) || Double.isInfinite(d) ? 0 : (int) (long) d;
  }

  private static String plainTitle(String t) {
    String s = t.replace("**", "").replace("==", "").replace("~~", "");
    StringBuilder b = new StringBuilder();
    for (int i = 0; i < s.length(); i++) if (s.charAt(i) != '*' && s.charAt(i) != '`') b.append(s.charAt(i));
    return trim(b.toString());
  }

  static Contents contents(String html) {
    Contents out = new Contents();
    int at = html.indexOf(STORE);
    if (at < 0) return out;
    int a = at + STORE.length(), b = html.indexOf("</script>", a);
    if (b < 0) return out;
    Object s;
    try { s = new Json(html.substring(a, b)).whole(); } catch (RuntimeException e) { return out; }
    if (!(s instanceof Map)) return out;
    Map<?, ?> m = (Map<?, ?>) s;
    if (m.get("id") instanceof String && validBook((String) m.get("id"))) out.book = (String) m.get("id");
    if (truthy(m.get("locked"))) { out.locked = true; return out; }
    List<?> dice = m.get("dice") instanceof List ? (List<?>) m.get("dice") : new ArrayList<>();
    for (int die = 0; die < dice.size(); die++) {
      if (!(dice.get(die) instanceof Map)) continue;
      Map<?, ?> d = (Map<?, ?>) dice.get(die);
      if (d.get("n") instanceof String && !trim((String) d.get("n")).isEmpty()) { Die x = new Die(); x.die = die; x.name = trim((String) d.get("n")); out.dice.add(x); }
      List<?> faces = d.get("f") instanceof List ? (List<?>) d.get("f") : new ArrayList<>();
      for (int face = 0; face < faces.size(); face++) {
        if (!(faces.get(face) instanceof Map)) continue;
        Map<?, ?> f = (Map<?, ?>) faces.get(face);
        List<?> notes = f.get("b") instanceof List ? (List<?>) f.get("b") : new ArrayList<>();
        String title = f.get("n") instanceof String ? trim((String) f.get("n")) : "", tags = f.get("t") instanceof String ? trim((String) f.get("t")) : "";
        if (!notes.isEmpty() || !title.isEmpty() || !tags.isEmpty()) {
          Sheet sh = new Sheet();
          sh.die = die; sh.face = face; sh.title = title; sh.tags = tags; sh.notes = notes.size();
          sh.first = !notes.isEmpty() && notes.get(0) instanceof List && !((List<?>) notes.get(0)).isEmpty() ? whole(((List<?>) notes.get(0)).get(0)) : 0;
          out.sheets.add(sh);
        }
        for (Object n : notes) {
          if (!(n instanceof List) || ((List<?>) n).size() < 6 || !(((List<?>) n).get(5) instanceof String)) continue;
          String text = (String) ((List<?>) n).get(5);
          int id = whole(((List<?>) n).get(0));
          boolean fence = false;
          String name = "";
          String[] lines = text.split("\n", -1);
          for (int i = 0; i < lines.length; i++) {
            String line = lines[i];
            if (FENCE.matcher(line).matches()) { fence = !fence; continue; }
            if (fence) continue;
            if (i == 0) { java.util.regex.Matcher h = HEADING.matcher(line); if (h.matches()) name = plainTitle(h.group(1)); }
            if (line.contains("[[@")) {
              // (what stands between two backticks is code, as in the program: no link)
              java.util.regex.Matcher l = LINK.matcher(line.replaceAll("`[^`]*`", ""));
              while (l.find()) { Link k = new Link(); k.from = id; k.book = l.group(1); k.to = l.group(2) == null ? "" : trim(l.group(2)); out.links.add(k); }
            }
          }
          Note x = new Note();
          x.id = id; x.die = die; x.face = face; x.text = text; x.name = name;
          out.notes.add(x);
        }
      }
    }
    return out;
  }

  private static final java.util.regex.Pattern LEAD = java.util.regex.Pattern.compile("^[ \t]*(#{1,6}|[-*+>]|\\d+[.)])[ \t]+");
  private static final java.util.regex.Pattern WIKI = java.util.regex.Pattern.compile("\\[\\[(?:[^\\]|]*\\|)?([^\\]]*)\\]\\]");
  private static final java.util.regex.Pattern RULE = java.util.regex.Pattern.compile("^[ \t]*(```|~~~|---).*", java.util.regex.Pattern.DOTALL);

  /// How a note begins, to be shown in a line: its first line that says something, without the signs of its marks.
  static String headOf(String text, int most) {
    String line = "";
    for (String l : text.split("\n", -1)) if (!trim(l).isEmpty() && !RULE.matcher(l).matches()) { line = l; break; }
    line = LEAD.matcher(line).replaceFirst("");
    line = WIKI.matcher(line).replaceAll("$1");
    StringBuilder b = new StringBuilder();
    for (int i = 0; i < line.length(); i++) { char c = line.charAt(i); if (c != '*' && c != '_' && c != '~' && c != '=' && c != '`') b.append(c); }
    line = trim(b.toString());
    return line.length() > most ? line.substring(0, most - 1) + "…" : line;
  }

  // ---------------------------------------------------------------- names

  /// A name a file can have, here and on other computers: no strokes, no dots in front.
  static String cleanName(String name) {
    String n = Normalizer.normalize(name == null ? "" : name, Normalizer.Form.NFC);
    StringBuilder b = new StringBuilder();
    boolean gap = false;
    for (int i = 0; i < n.length(); i++) {
      char c = n.charAt(i);
      boolean bad = c <= 0x1f || c == 0x7f || c == '<' || c == '>' || c == ':' || c == '"' || c == '/' || c == '\\' || c == '|' || c == '?' || c == '*';
      if (bad || space(c)) { gap = true; continue; }
      if (gap && b.length() > 0) b.append(' ');
      gap = false;
      b.append(c);
    }
    n = b.toString();
    String low = n.toLowerCase(java.util.Locale.ROOT);
    if (low.endsWith(".html")) n = n.substring(0, n.length() - 5);
    else if (low.endsWith(".htm")) n = n.substring(0, n.length() - 4);
    int a = 0;
    while (a < n.length() && n.charAt(a) == '.') a++;
    int e = n.length();
    while (e > a && (n.charAt(e - 1) == '.' || n.charAt(e - 1) == ' ')) e--;
    n = trim(n.substring(a, e));
    // (names that Windows keeps for itself are no names for a file)
    String l = n.toLowerCase(java.util.Locale.ROOT);
    for (String w : new String[] { "con", "prn", "aux", "nul" }) if (l.equals(w) || l.startsWith(w + ".")) return "";
    for (String w : new String[] { "com", "lpt" }) {
      if (l.startsWith(w) && l.length() > 3 && l.charAt(3) >= '1' && l.charAt(3) <= '9' && (l.length() == 4 || l.charAt(4) == '.')) return "";
    }
    int count = n.codePointCount(0, n.length());
    if (count > MOST) n = n.substring(0, n.offsetByCodePoints(0, MOST));
    return trim(n);
  }

  // ---------------------------------------------------------------- JSON, as far as a notebook writes it

  /// Reads JSON into maps, lists, strings, numbers (as doubles), booleans and NULL.
  static final class Json {
    static final Object NULL = new Object();
    private final String s;
    private int i;

    Json(String text) { s = text; }

    Object whole() {
      Object v = value();
      blanks();
      if (i != s.length()) throw new IllegalArgumentException("json");
      return v;
    }

    private void blanks() {
      while (i < s.length() && (s.charAt(i) == ' ' || s.charAt(i) == '\t' || s.charAt(i) == '\n' || s.charAt(i) == '\r')) i++;
    }

    private Object value() {
      blanks();
      if (i >= s.length()) throw new IllegalArgumentException("json");
      char c = s.charAt(i);
      if (c == '{') {
        i++;
        Map<String, Object> m = new LinkedHashMap<>();
        blanks();
        if (i < s.length() && s.charAt(i) == '}') { i++; return m; }
        for (;;) {
          blanks();
          if (i >= s.length() || s.charAt(i) != '"') throw new IllegalArgumentException("json");
          String k = string();
          blanks();
          if (i >= s.length() || s.charAt(i++) != ':') throw new IllegalArgumentException("json");
          m.put(k, value());
          blanks();
          if (i >= s.length()) throw new IllegalArgumentException("json");
          char d = s.charAt(i++);
          if (d == '}') return m;
          if (d != ',') throw new IllegalArgumentException("json");
        }
      }
      if (c == '[') {
        i++;
        List<Object> l = new ArrayList<>();
        blanks();
        if (i < s.length() && s.charAt(i) == ']') { i++; return l; }
        for (;;) {
          l.add(value());
          blanks();
          if (i >= s.length()) throw new IllegalArgumentException("json");
          char d = s.charAt(i++);
          if (d == ']') return l;
          if (d != ',') throw new IllegalArgumentException("json");
        }
      }
      if (c == '"') return string();
      if (s.startsWith("true", i)) { i += 4; return Boolean.TRUE; }
      if (s.startsWith("false", i)) { i += 5; return Boolean.FALSE; }
      if (s.startsWith("null", i)) { i += 4; return NULL; }
      int a = i;
      if (i < s.length() && s.charAt(i) == '-') i++;
      int d0 = i;
      while (i < s.length() && s.charAt(i) >= '0' && s.charAt(i) <= '9') i++;
      if (i == d0 || (s.charAt(d0) == '0' && i > d0 + 1)) throw new IllegalArgumentException("json");
      if (i < s.length() && s.charAt(i) == '.') {
        int f = ++i;
        while (i < s.length() && s.charAt(i) >= '0' && s.charAt(i) <= '9') i++;
        if (i == f) throw new IllegalArgumentException("json");
      }
      if (i < s.length() && (s.charAt(i) == 'e' || s.charAt(i) == 'E')) {
        i++;
        if (i < s.length() && (s.charAt(i) == '+' || s.charAt(i) == '-')) i++;
        int e = i;
        while (i < s.length() && s.charAt(i) >= '0' && s.charAt(i) <= '9') i++;
        if (i == e) throw new IllegalArgumentException("json");
      }
      return Double.valueOf(s.substring(a, i));
    }

    private String string() {
      StringBuilder b = null;
      int a = ++i;
      for (;;) {
        if (i >= s.length()) throw new IllegalArgumentException("json");
        char c = s.charAt(i);
        if (c == '"') {
          String out = b == null ? s.substring(a, i) : b.append(s, a, i).toString();
          i++;
          return out;
        }
        if (c < 0x20) throw new IllegalArgumentException("json");
        if (c != '\\') { i++; continue; }
        if (b == null) b = new StringBuilder();
        b.append(s, a, i);
        if (i + 1 >= s.length()) throw new IllegalArgumentException("json");
        char e = s.charAt(i + 1);
        i += 2;
        switch (e) {
          case '"': b.append('"'); break;
          case '\\': b.append('\\'); break;
          case '/': b.append('/'); break;
          case 'b': b.append('\b'); break;
          case 'f': b.append('\f'); break;
          case 'n': b.append('\n'); break;
          case 'r': b.append('\r'); break;
          case 't': b.append('\t'); break;
          case 'u': {
            if (i + 4 > s.length()) throw new IllegalArgumentException("json");
            int v = 0;
            for (int k = 0; k < 4; k++) {
              int h = Character.digit(s.charAt(i + k), 16);
              if (h < 0) throw new IllegalArgumentException("json");
              v = v * 16 + h;
            }
            b.append((char) v);
            i += 4;
            break;
          }
          default: throw new IllegalArgumentException("json");
        }
        a = i;
      }
    }
  }
}
