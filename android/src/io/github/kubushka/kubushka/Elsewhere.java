package io.github.kubushka.kubushka;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.UriPermission;
import android.content.pm.PackageManager;
import android.content.pm.ProviderInfo;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import java.io.File;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/// Notebooks that lie elsewhere: single files the reader opened, or made, with the chooser of the
/// phone - in a drive that is kept the same on other devices, for one, whose keeper lets a program
/// have a file but not a folder. Each is read and written where it lies; what the app keeps is the
/// leave the phone gave for it, and what the overview shows of it: its name, its colour, what was
/// in it when it was last read here. Nothing of this is asked of the keeper for the overview - a
/// drive far away is not made to hand out every notebook whenever the app comes to the front.
final class Elsewhere {
  private final Context context;
  private final ContentResolver res;
  private final JSONObject settings;
  private final Runnable keep;
  private final File thumbs;

  Elsewhere(Context context, JSONObject settings, Runnable keep, File thumbs) {
    this.context = context;
    this.res = context.getContentResolver();
    this.settings = settings;
    this.keep = keep;
    this.thumbs = thumbs;
  }

  static boolean is(String file) { return file != null && file.startsWith("content:"); }

  static String idOf(String uri) { return "x" + Shelf.sha1(uri).substring(0, 11); }

  File thumbOf(String uri) { return new File(thumbs, idOf(uri) + ".jpg"); }

  /// (Only ever with `settings` held.)
  private JSONObject all() throws JSONException {
    JSONObject a = settings.optJSONObject("elsewhere");
    if (a == null) { a = new JSONObject(); settings.put("elsewhere", a); }
    return a;
  }

  boolean has(String uri) {
    synchronized (settings) {
      JSONObject a = settings.optJSONObject("elsewhere");
      return a != null && a.has(uri);
    }
  }

  /// The leave to read a file - and to write it - is asked to last: the phone forgets it otherwise when the app is
  /// put away. Says whether it lasts.
  boolean hold(Uri uri) {
    for (int flags : new int[] { Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION, Intent.FLAG_GRANT_READ_URI_PERMISSION }) {
      try { res.takePersistableUriPermission(uri, flags); return true; } catch (Exception e) { /* not given that way */ }
    }
    return false;
  }

  /// May the file be written where it lies? The phone must have let the app, and its keeper must take what is written.
  boolean writable(Uri uri, int flags) {
    boolean let = (flags & Intent.FLAG_GRANT_WRITE_URI_PERMISSION) != 0 || context.checkCallingOrSelfUriPermission(uri, Intent.FLAG_GRANT_WRITE_URI_PERMISSION) == PackageManager.PERMISSION_GRANTED;
    if (!let) for (UriPermission p : res.getPersistedUriPermissions()) if (p.getUri().equals(uri) && p.isWritePermission()) let = true;
    if (!let) return false;
    try (Cursor c = res.query(uri, new String[] { DocumentsContract.Document.COLUMN_FLAGS }, null, null, null)) {
      if (c != null && c.moveToFirst() && !c.isNull(0)) return (c.getInt(0) & DocumentsContract.Document.FLAG_SUPPORTS_WRITE) != 0;
    } catch (Exception e) {
      // (a keeper that says nothing of its files: then the leave of the phone is all there is to go by)
    }
    return true;
  }

  /// Whose file it is: the name of its keeper, as the phone shows it ("Drive", "Files" …) - or nothing.
  String where(Uri uri) {
    try {
      PackageManager pm = context.getPackageManager();
      ProviderInfo p = pm.resolveContentProvider(uri.getAuthority(), 0);
      if (p == null) return "";
      CharSequence own = p.loadLabel(pm);
      return own == null ? "" : own.toString().trim();
    } catch (Exception e) {
      return "";
    }
  }

  /// A notebook is among those the overview shows from now on - with what is in it now.
  void remember(Uri uri, String name, Core.Info info, Shelf.Item now, int color) {
    try {
      synchronized (settings) {
        JSONObject e = all().optJSONObject(uri.toString());
        if (e == null) { e = new JSONObject().put("color", Math.max(0, Math.min(5, color))); all().put(uri.toString(), e); }
        e.put("name", Library.nameOf(name)).put("where", where(uri)).put("opened", System.currentTimeMillis());
        if (info != null) e.put("info", Library.json(info));
        if (now != null) e.put("mtime", now.mtime != 0 ? now.mtime : System.currentTimeMillis()).put("size", now.size);
      }
      keep.run();
    } catch (JSONException e) { /* cannot be */ }
  }

  /// What is in a notebook now: it has just been written.
  void note(String uri, Core.Info info, long size) {
    try {
      synchronized (settings) {
        JSONObject e = all().optJSONObject(uri);
        if (e == null) return;
        if (info != null) e.put("info", Library.json(info));
        e.put("mtime", System.currentTimeMillis()).put("size", size);
        if (info != null && info.locked) thumbOf(uri).delete();
      }
      keep.run();
    } catch (JSONException e) { /* cannot be */ }
  }

  void setColor(String uri, int color) {
    try {
      synchronized (settings) {
        JSONObject e = all().optJSONObject(uri);
        if (e == null) return;
        e.put("color", Math.max(0, Math.min(5, color)));
      }
      keep.run();
    } catch (JSONException e) { /* cannot be */ }
  }

  int colorOf(String uri) {
    synchronized (settings) {
      JSONObject a = settings.optJSONObject("elsewhere"), e = a == null ? null : a.optJSONObject(uri);
      return e == null ? 0 : e.optInt("color");
    }
  }

  /// No longer shown: the file stays where it is, and the app gives back its leave for it.
  void forget(String uri) {
    synchronized (settings) {
      JSONObject a = settings.optJSONObject("elsewhere");
      if (a == null || a.remove(uri) == null) return;
    }
    thumbOf(uri).delete();
    try { res.releasePersistableUriPermission(Uri.parse(uri), Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION); } catch (Exception e) { /* none was held */ }
    keep.run();
  }

  /// Their cards for the overview, as the folder's notebooks have theirs.
  JSONArray cards(Core.Program own) {
    JSONArray out = new JSONArray();
    try {
      synchronized (settings) {
        JSONObject a = settings.optJSONObject("elsewhere");
        if (a == null) return out;
        JSONArray names = a.names();
        for (int i = 0; names != null && i < names.length(); i++) {
          String uri = names.getString(i);
          JSONObject e = a.optJSONObject(uri);
          if (e == null) continue;
          JSONObject info = e.optJSONObject("info");
          if (info == null) info = new JSONObject();
          long thumb = info.optBoolean("locked") ? 0 : thumbOf(uri).lastModified();
          out.put(new JSONObject().put("file", uri).put("id", idOf(uri)).put("name", e.optString("name")).put("color", e.optInt("color")).put("opened", e.optLong("opened"))
            .put("mtime", e.optLong("mtime")).put("size", e.optLong("size")).put("info", info).put("template", false).put("stale", Library.stale(info, own))
            .put("elsewhere", true).put("where", e.optString("where")).put("thumb", thumb != 0 ? "thumbs/" + idOf(uri) + ".jpg?" + thumb : ""));
        }
      }
    } catch (JSONException e) { /* cannot be */ }
    return out;
  }
}
