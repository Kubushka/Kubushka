package io.github.kubushka.kubushka;

import android.content.ContentResolver;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Date;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/// A folder of notebooks: what lies in it, and what can be done with a file of it.
///
/// On a phone a program does not go about the files as it likes: it is given one
/// folder, by the reader, with the system's own chooser - and that is `Tree`. (`Folder`
/// is a folder as a computer has it: the tests use it, and it is what stands in
/// before a folder was chosen.) Whatever is written, is written so that a notebook
/// is never left half written.
abstract class Shelf {
  static final class Item {
    String name;
    long size, mtime;
  }

  /// What went wrong, in a word the overview knows: exists, bad_name, gone.
  static final class Problem extends IOException {
    Problem(String word) { super(word); }
  }

  /// What tells this folder from every other, and what the reader calls it.
  abstract String key();
  abstract String label();
  /// The files of the folder - not what lies in folders within it.
  abstract List<Item> list() throws IOException;
  abstract InputStream open(String name) throws IOException;
  /// Over what is there, whole or not at all.
  abstract void write(String name, byte[] data) throws IOException;
  /// A new file - never over one that is there.
  abstract void create(String name, byte[] data) throws IOException;
  abstract void rename(String from, String to) throws IOException;
  /// Out of the folder, to where it can be taken back from: `.trash`, within it.
  abstract void trash(String name) throws IOException;
  /// Tells when something in the folder was written, by whoever it was - as far as the keeper of the folder
  /// tells of it: not every one does, so nobody may rely on being told. (Closed, it tells no more. `changed`
  /// is called on any thread, and more than once for one writing.)
  AutoCloseable watch(Runnable changed) { return null; }
  /// Does the folder lie on the phone itself? (Asking after a file there costs nothing; of a keeper that
  /// has its files far away, less is asked.)
  boolean near() { return true; }
  static boolean near(Uri at) { return "com.android.externalstorage.documents".equals(at.getAuthority()); }
  /// What was being written when the program was stopped is written now. Says which notebooks that were.
  List<String> recover() { return new ArrayList<>(); }

  Item stat(String name) throws IOException {
    for (Item i : list()) if (i.name.equals(name)) return i;
    return null;
  }

  byte[] read(String name) throws IOException {
    try (InputStream in = open(name)) { return all(in); }
  }

  static byte[] all(InputStream in) throws IOException {
    ByteArrayOutputStream out = new ByteArrayOutputStream(1 << 20);
    byte[] buf = new byte[1 << 16];
    for (int n; (n = in.read(buf)) > 0;) out.write(buf, 0, n);
    return out.toByteArray();
  }

  static String sha1(String s) {
    try {
      StringBuilder hex = new StringBuilder();
      for (byte b : MessageDigest.getInstance("SHA-1").digest(s.getBytes(StandardCharsets.UTF_8))) hex.append(Character.forDigit((b >> 4) & 15, 16)).append(Character.forDigit(b & 15, 16));
      return hex.toString();
    } catch (Exception e) { throw new IllegalStateException(e); }
  }

  /// The name a file has in the trash: its own, and when it was put there.
  static String trashName(String name) {
    int dot = name.lastIndexOf('.');
    String stem = dot > 0 ? name.substring(0, dot) : name, ext = dot > 0 ? name.substring(dot) : "";
    return stem + " " + new SimpleDateFormat("yyyy-MM-dd HH.mm.ss", Locale.ROOT).format(new Date()) + ext;
  }

  static void writeWhole(File file, byte[] data) throws IOException {
    // (first beside it, whole and on the disk; then in its place: a crash leaves the old file or the new one)
    File part = new File(file.getParentFile(), "." + file.getName() + "." + Long.toString(System.nanoTime(), 36) + ".part");
    try (FileOutputStream out = new FileOutputStream(part)) {
      out.write(data);
      out.getFD().sync();
    }
    try {
      Files.move(part.toPath(), file.toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
    } catch (IOException e) {
      part.delete();
      throw e;
    }
  }

  // ---------------------------------------------------------------- a folder, as a computer has it

  static final class Folder extends Shelf {
    final File dir;

    Folder(File dir) { this.dir = dir; }

    @Override String key() { return dir.getAbsolutePath(); }
    @Override String label() { return dir.getAbsolutePath(); }

    @Override AutoCloseable watch(final Runnable changed) {
      dir.mkdirs();
      // (a file is written over itself, or beside itself and then given its name: either is a change)
      final android.os.FileObserver o = new android.os.FileObserver(dir, android.os.FileObserver.CLOSE_WRITE | android.os.FileObserver.MOVED_TO | android.os.FileObserver.MOVED_FROM | android.os.FileObserver.CREATE | android.os.FileObserver.DELETE) {
        @Override public void onEvent(int event, String path) { changed.run(); }
      };
      o.startWatching();
      return o::stopWatching;
    }

    @Override List<Item> list() {
      dir.mkdirs();
      List<Item> out = new ArrayList<>();
      File[] files = dir.listFiles();
      if (files == null) return out;
      for (File f : files) {
        if (!f.isFile()) continue;
        Item i = new Item();
        i.name = f.getName();
        i.size = f.length();
        i.mtime = f.lastModified();
        out.add(i);
      }
      return out;
    }

    private File file(String name) throws IOException {
      if (name == null || name.isEmpty() || name.equals(".") || name.equals("..") || name.indexOf('/') >= 0 || name.indexOf('\\') >= 0) throw new Problem("bad_name");
      return new File(dir, name);
    }

    @Override InputStream open(String name) throws IOException { return new FileInputStream(file(name)); }

    @Override void write(String name, byte[] data) throws IOException {
      dir.mkdirs();
      writeWhole(file(name), data);
    }

    @Override void create(String name, byte[] data) throws IOException {
      dir.mkdirs();
      File f = file(name);
      if (!f.createNewFile()) throw new Problem("exists");
      try { writeWhole(f, data); } catch (IOException e) { f.delete(); throw e; }
    }

    @Override void rename(String from, String to) throws IOException {
      File a = file(from), b = file(to);
      if (b.exists() && !a.getCanonicalFile().equals(b.getCanonicalFile())) throw new Problem("exists");
      if (!a.renameTo(b)) throw new IOException("rename");
    }

    @Override void trash(String name) throws IOException {
      File bin = new File(dir, ".trash");
      bin.mkdirs();
      if (!file(name).renameTo(new File(bin, trashName(name)))) throw new IOException("trash");
    }
  }

  /// What a keeper of files says of one of them - or nothing, if it is not there.
  static Item about(ContentResolver res, Uri doc) {
    try (Cursor c = res.query(doc, null, null, null, null)) {
      if (c == null || !c.moveToFirst()) return null;
      Item i = new Item();
      int n = c.getColumnIndex(Document.COLUMN_DISPLAY_NAME), s = c.getColumnIndex(Document.COLUMN_SIZE), m = c.getColumnIndex(Document.COLUMN_LAST_MODIFIED);
      i.name = n >= 0 ? c.getString(n) : null;
      i.size = s >= 0 && !c.isNull(s) ? c.getLong(s) : -1;
      i.mtime = m >= 0 && !c.isNull(m) ? c.getLong(m) : 0;
      return i;
    } catch (Exception e) {
      return null;
    }
  }

  /// Listening to a keeper of files. One keeper tells whoever holds a listing of the folder open - the phone's
  /// own does: it watches a folder for as long as somebody looks at it -, another whoever listens at the
  /// address. Both are done; whether anything is ever told is the keeper's affair.
  static final class Listening extends android.database.ContentObserver implements AutoCloseable {
    private final ContentResolver res;
    private final Runnable changed;
    private Cursor held;
    private boolean shut;

    Listening(ContentResolver res, final Uri at, Runnable changed) {
      super(new android.os.Handler(android.os.Looper.getMainLooper()));
      this.res = res;
      this.changed = changed;
      try { res.registerContentObserver(at, true, this); } catch (Exception e) { /* then the listing may tell */ }
      // (asking a keeper far away can take its time)
      new Thread(() -> {
        Cursor c = null;
        try {
          c = res.query(at, new String[] { Document.COLUMN_DOCUMENT_ID }, null, null, null);
          if (c != null) { c.getCount(); c.registerContentObserver(this); }
        } catch (Exception e) {
          if (c != null) try { c.close(); } catch (Exception x) { /* gone */ }
          c = null;
        }
        synchronized (this) {
          if (!shut) { held = c; return; }
        }
        shut(c);
      }).start();
    }

    private void shut(Cursor c) {
      if (c == null) return;
      try { c.unregisterContentObserver(this); } catch (Exception e) { /* not listening */ }
      try { c.close(); } catch (Exception e) { /* gone */ }
    }

    @Override public void onChange(boolean self) { changed.run(); }

    @Override public void close() {
      Cursor c;
      synchronized (this) { shut = true; c = held; held = null; }
      try { res.unregisterContentObserver(this); } catch (Exception e) { /* not listening */ }
      shut(c);
    }
  }

  // ---------------------------------------------------------------- a folder the reader has given, on a phone

  static final class Tree extends Shelf {
    private final ContentResolver res;
    private final Uri tree, root;
    /// Where what is about to be written lies until it is written.
    private final File journal;
    private Map<String, String> ids = new HashMap<>();
    private static final String[] COLS = { Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED, Document.COLUMN_MIME_TYPE };

    Tree(Context context, Uri tree, File journal) {
      this.res = context.getContentResolver();
      this.tree = tree;
      this.root = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree));
      this.journal = journal;
    }

    @Override String key() { return tree.toString(); }

    @Override AutoCloseable watch(Runnable changed) {
      return new Listening(res, DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree)), changed);
    }
    @Override boolean near() { return near(tree); }

    @Override String label() {
      // ("primary:Documents/Kubushka" is the folder Documents/Kubushka of the device itself)
      String id = DocumentsContract.getTreeDocumentId(tree);
      int colon = id.indexOf(':');
      String path = colon >= 0 ? id.substring(colon + 1) : id;
      if (colon >= 0 && id.startsWith("primary:")) return path.isEmpty() ? "/" : path;
      try (Cursor c = res.query(root, new String[] { Document.COLUMN_DISPLAY_NAME }, null, null, null)) {
        if (c != null && c.moveToFirst() && c.getString(0) != null) return c.getString(0);
      } catch (Exception e) { /* then by what it is called within */ }
      return path.isEmpty() ? id : path;
    }

    /// The name a file has in this folder, if the address is that of a file lying in it (and not deeper).
    String nameIn(Uri doc) {
      try {
        java.util.List<String> path = doc.getPathSegments();
        // (…/document/<id>, or …/tree/<id>/document/<id>)
        boolean plain = path.size() == 2 && "document".equals(path.get(0)), under = path.size() == 4 && "tree".equals(path.get(0)) && "document".equals(path.get(2));
        if (!tree.getAuthority().equals(doc.getAuthority()) || !(plain || under)) return null;
        String id = DocumentsContract.getDocumentId(doc), mine = DocumentsContract.getTreeDocumentId(tree);
        String lead = mine.endsWith(":") ? mine : mine + "/";
        if (!id.startsWith(lead)) return null;
        String name = id.substring(lead.length());
        return name.isEmpty() || name.contains("/") ? null : name;
      } catch (Exception e) {
        return null;
      }
    }

    /// May the folder still be read and written? (The reader can take that back in the settings of the phone.)
    boolean granted() {
      try (Cursor c = res.query(root, new String[] { Document.COLUMN_DOCUMENT_ID }, null, null, null)) {
        return c != null && c.moveToFirst();
      } catch (Exception e) {
        return false;
      }
    }

    private List<Item> children(String parentId, Map<String, String> into, Map<String, String> dirs) throws IOException {
      List<Item> out = new ArrayList<>();
      Uri kids = DocumentsContract.buildChildDocumentsUriUsingTree(tree, parentId);
      try (Cursor c = res.query(kids, COLS, null, null, null)) {
        if (c == null) throw new IOException("gone");
        while (c.moveToNext()) {
          String id = c.getString(0), name = c.getString(1);
          if (id == null || name == null) continue;
          if (Document.MIME_TYPE_DIR.equals(c.getString(4))) { if (dirs != null) dirs.put(name, id); continue; }
          Item i = new Item();
          i.name = name;
          i.size = c.isNull(2) ? -1 : c.getLong(2);
          i.mtime = c.isNull(3) ? 0 : c.getLong(3);
          out.add(i);
          if (into != null) into.put(name, id);
        }
      } catch (IOException e) {
        throw e;
      } catch (Exception e) {
        throw new IOException("gone", e);
      }
      return out;
    }

    @Override synchronized List<Item> list() throws IOException {
      Map<String, String> now = new HashMap<>();
      List<Item> out = children(DocumentsContract.getTreeDocumentId(tree), now, null);
      ids = now;
      return out;
    }

    @Override Item stat(String name) throws IOException {
      Uri doc;
      try { doc = doc(name); } catch (FileNotFoundException e) { return null; }
      Item i = about(res, doc);
      if (i != null) return i;
      // (not there any more under what it was known by: looked for anew)
      synchronized (this) { ids.remove(name); }
      return super.stat(name);
    }

    private synchronized Uri doc(String name) throws IOException {
      String id = ids.get(name);
      if (id == null) { list(); id = ids.get(name); }
      if (id == null) throw new FileNotFoundException(name);
      return DocumentsContract.buildDocumentUriUsingTree(tree, id);
    }

    @Override InputStream open(String name) throws IOException {
      InputStream in = res.openInputStream(doc(name));
      if (in == null) throw new FileNotFoundException(name);
      return in;
    }

    private static void into(ContentResolver res, Uri doc, byte[] data) throws IOException {
      // ("wt": what was there is cut off first - not every keeper of files knows that word)
      IOException last = null;
      // (and "w" alone, for a keeper that takes a file whole or not at all, as drives far away do)
      for (String mode : new String[] { "wt", "rwt", "w" }) {
        try (ParcelFileDescriptor fd = res.openFileDescriptor(doc, mode)) {
          if (fd == null) throw new IOException("no file");
          try (FileOutputStream out = new FileOutputStream(fd.getFileDescriptor())) {
            out.write(data);
            try { out.getChannel().truncate(data.length); } catch (Exception e) { /* a pipe: it holds what was written, and no more */ }
            try { out.getFD().sync(); } catch (Exception e) { /* written, if not yet on the disk */ }
          }
          return;
        } catch (IOException e) {
          last = e;
        } catch (Exception e) {
          last = new IOException(e);
        }
      }
      throw last;
    }

    private File pending(String name, String kind) { return new File(journal, sha1(name) + kind); }

    @Override void write(String name, byte[] data) throws IOException {
      Item was = stat(name);
      // (the file is gone: it is written anew)
      if (was == null) { create(name, data); return; }
      Uri doc = doc(name);
      // (a folder that was given cannot have one file put in the place of another in one
      // step. So what is to be written is laid down here first, whole, with a word on what
      // lies there now: if the program is stopped in the middle, it is written from here
      // when it starts again)
      journal.mkdirs();
      File part = pending(name, ".part"), who = pending(name, ".name");
      writeWhole(who, (was.mtime + " " + was.size + "\n" + name).getBytes(StandardCharsets.UTF_8));
      writeWhole(part, data);
      into(res, doc, data);
      part.delete();
      who.delete();
    }

    @Override List<String> recover() {
      List<String> done = new ArrayList<>();
      File[] left = journal.listFiles((d, n) -> n.endsWith(".name"));
      if (left == null) return done;
      for (File who : left) {
        File part = new File(journal, who.getName().substring(0, who.getName().length() - 5) + ".part");
        try {
          String said = new String(Files.readAllBytes(who.toPath()), StandardCharsets.UTF_8);
          int nl = said.indexOf('\n');
          String name = said.substring(nl + 1), before = nl < 0 ? "" : said.substring(0, nl);
          if (part.isFile()) {
            byte[] meant = Files.readAllBytes(part.toPath());
            Item now = stat(name);
            byte[] there = null;
            if (now != null) try { there = read(name); } catch (IOException e) { /* not to be read: it is written */ }
            if (there != null && Arrays.equals(there, meant)) {
              // (written already, to the last byte)
            } else {
              String text = there == null ? "" : new String(there, StandardCharsets.UTF_8);
              boolean whole = there != null && Core.isNotebook(text) && Core.trim(text).endsWith("</html>");
              boolean untouched = now != null && before.equals(now.mtime + " " + now.size);
              if (now == null) create(name, meant);
              // (what lay there when the writing began lies there still, or what lies there was cut short: it is written now)
              else if (untouched || !whole) into(res, doc(name), meant);
              // (a whole notebook that came from elsewhere since: it is not written over. What was meant to be written is laid beside it)
              else create(name.replaceAll("(?i)\\.html?$", "") + " " + new SimpleDateFormat("yyyy-MM-dd HH.mm.ss", Locale.ROOT).format(new Date()) + ".html", meant);
              done.add(name);
            }
          }
          part.delete();
          who.delete();
        } catch (Exception e) {
          // (not now: it stays laid down, and is tried the next time)
        }
      }
      return done;
    }

    @Override synchronized void create(String name, byte[] data) throws IOException {
      list();
      if (ids.containsKey(name)) throw new Problem("exists");
      Uri made;
      try {
        made = DocumentsContract.createDocument(res, root, name.toLowerCase(Locale.ROOT).endsWith(".html") || name.toLowerCase(Locale.ROOT).endsWith(".htm") ? "text/html" : "application/octet-stream", name);
      } catch (Exception e) {
        throw new IOException(e);
      }
      if (made == null) throw new IOException("create");
      // (a keeper of files may give a name of its own - "Notes (1).html": then it is not the file that was asked for)
      String got = null;
      try (Cursor c = res.query(made, new String[] { Document.COLUMN_DISPLAY_NAME }, null, null, null)) {
        if (c != null && c.moveToFirst()) got = c.getString(0);
      } catch (Exception e) { /* then it is taken as it was asked */ }
      if (got != null && !got.equals(name)) {
        try { DocumentsContract.deleteDocument(res, made); } catch (Exception e) { /* it lies there, empty */ }
        throw new Problem(got.equalsIgnoreCase(name) ? "exists" : "bad_name");
      }
      try {
        into(res, made, data);
      } catch (IOException e) {
        try { DocumentsContract.deleteDocument(res, made); } catch (Exception x) { /* it lies there, empty */ }
        throw e;
      }
      ids.put(name, DocumentsContract.getDocumentId(made));
    }

    @Override synchronized void rename(String from, String to) throws IOException {
      list();
      if (ids.containsKey(to) && !from.equals(to)) throw new Problem("exists");
      try {
        Uri now = DocumentsContract.renameDocument(res, doc(from), to);
        if (now == null) throw new IOException("rename");
      } catch (IOException e) {
        throw e;
      } catch (Exception e) {
        throw new IOException(e);
      }
      list();
      if (!ids.containsKey(to)) throw new Problem(ids.containsKey(from) ? "bad_name" : "gone");
    }

    @Override synchronized void trash(String name) throws IOException {
      Uri doc = doc(name);
      byte[] data = read(name);
      try {
        Map<String, String> dirs = new HashMap<>();
        children(DocumentsContract.getTreeDocumentId(tree), null, dirs);
        String binId = dirs.get(".trash");
        Uri bin = binId != null ? DocumentsContract.buildDocumentUriUsingTree(tree, binId) : DocumentsContract.createDocument(res, root, Document.MIME_TYPE_DIR, ".trash");
        if (bin == null) throw new IOException("trash");
        Uri copy = DocumentsContract.createDocument(res, bin, "text/html", trashName(name));
        if (copy == null) throw new IOException("trash");
        into(res, copy, data);
        // (only what lies in the trash, whole, is taken away here)
        try (InputStream in = res.openInputStream(copy)) {
          if (in == null || !Arrays.equals(all(in), data)) throw new IOException("trash");
        }
        if (!DocumentsContract.deleteDocument(res, doc)) throw new IOException("trash");
      } catch (IOException e) {
        throw e;
      } catch (Exception e) {
        throw new IOException(e);
      }
      ids.remove(name);
    }
  }

  // ---------------------------------------------------------------- one file, that lies anywhere

  /// A notebook that was opened from elsewhere: the one file, and nothing around it.
  static final class One extends Shelf {
    private final ContentResolver res;
    final Uri doc;
    final String name;
    /// May it be written where it lies?
    final boolean writable;
    private long wrote;

    One(Context context, Uri doc, boolean writable) {
      this.res = context.getContentResolver();
      this.doc = doc;
      this.writable = writable;
      Item i = about(res, doc);
      String n = i != null && i.name != null ? i.name : doc.getLastPathSegment();
      n = n == null ? "" : n.substring(n.lastIndexOf('/') + 1);
      this.name = Library.isPage(n) ? n : (Core.cleanName(n).isEmpty() ? "Notebook" : Core.cleanName(n)) + ".html";
    }

    @Override String key() { return doc.toString(); }
    @Override String label() { return name; }
    @Override AutoCloseable watch(Runnable changed) { return new Listening(res, doc, changed); }
    @Override boolean near() { return near(doc); }

    @Override Item stat(String n) throws IOException {
      if (!name.equals(n)) return null;
      Item i = about(res, doc);
      if (i == null) {
        // (a keeper that says nothing of its files: then the file is asked itself, how long it is)
        i = new Item();
        try (ParcelFileDescriptor fd = res.openFileDescriptor(doc, "r")) { i.size = fd == null ? -1 : fd.getStatSize(); } catch (Exception e) { return null; }
      }
      i.name = name;
      // (and one that knows no times: then what was written from here counts as a time)
      if (i.mtime == 0) i.mtime = wrote;
      return i;
    }

    @Override List<Item> list() throws IOException {
      List<Item> out = new ArrayList<>();
      Item i = stat(name);
      if (i != null) out.add(i);
      return out;
    }

    @Override InputStream open(String n) throws IOException {
      InputStream in = name.equals(n) ? res.openInputStream(doc) : null;
      if (in == null) throw new FileNotFoundException(n);
      return in;
    }

    @Override void write(String n, byte[] data) throws IOException {
      if (!writable || !name.equals(n)) throw new IOException("not here");
      Tree.into(res, doc, data);
      wrote = System.currentTimeMillis();
    }

    @Override void create(String n, byte[] data) throws IOException { throw new IOException("not here"); }
    @Override void rename(String from, String to) throws IOException { throw new IOException("not here"); }
    @Override void trash(String n) throws IOException { throw new IOException("not here"); }
  }
}
