package io.github.kubushka.kubushka;

import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import org.json.JSONException;
import org.json.JSONObject;

/// A later Kubushka: whether there is one.
///
/// Once a day, and only as long as it has not been turned off, the app asks the
/// place its releases are published at for the latest of them. That is one question;
/// it says nothing of the reader or of the notebooks - only what every question on a
/// network says: where it comes from. What comes back is compared with the number of
/// this app. A later one is shown on the overview, with the way to the page of the
/// release: an app on a phone does not put another in its own place.
/// (On a computer this is launcher/update.js.)
final class Updates {
  private static final String REPO = "Kubushka/Kubushka";
  private static final String FEED = "https://api.github.com/repos/" + REPO + "/releases/latest";
  /// How long an answer is good for: nobody is asked twice in this time.
  private static final long GOOD_FOR = 20L * 3600 * 1000;

  private final String version, feed;
  private final boolean off;
  private final JSONObject settings;
  private final Runnable keep, changed;
  private volatile boolean asking;

  /// version: this app's; feed: another place to ask, or "off" (a test says so); settings:
  /// what is remembered between sittings (and `keep` writes it down); changed: something to show anew.
  Updates(String version, String feed, JSONObject settings, Runnable keep, Runnable changed) {
    this.version = version;
    this.off = "off".equals(feed);
    this.feed = feed == null || feed.isEmpty() || off ? FEED : feed;
    this.settings = settings;
    this.keep = keep;
    this.changed = changed;
  }

  private JSONObject kept() {
    JSONObject k = settings.optJSONObject("update");
    return k == null ? new JSONObject() : k;
  }

  private boolean on() {
    return !off && settings.optBoolean("updates", true);
  }

  /// Is a later one known - one the reader has not put off?
  private boolean found() {
    JSONObject k = kept();
    String v = k.optString("version");
    return on() && !v.isEmpty() && Core.later(v, version) && !v.equals(k.optString("skip"));
  }

  /// What the overview shows of all this.
  JSONObject view() {
    synchronized (settings) {
      try {
        boolean f = found();
        return new JSONObject().put("on", on()).put("mine", version).put("version", f ? kept().optString("version") : "").put("step", f ? "found" : "").put("how", "page").put("part", 0).put("page", !kept().optString("page").isEmpty());
      } catch (JSONException e) {
        return new JSONObject();
      }
    }
  }

  String page() {
    synchronized (settings) { return kept().optString("page"); }
  }

  /// Put this release off: nothing more is said of it. The next one is shown again.
  void skip() {
    synchronized (settings) {
      try { kept().put("skip", kept().optString("version")); } catch (JSONException e) { /* cannot be */ }
    }
    keep.run();
    changed.run();
  }

  /// May the page of a release lie at this address? Only in the release's own place.
  private boolean trusted(String url) {
    try {
      URL u = new URL(url);
      if (feed.equals(FEED)) return "https".equals(u.getProtocol()) && "github.com".equals(u.getHost()) && u.getPath().startsWith("/" + REPO + "/releases/");
      URL f = new URL(feed);
      return u.getProtocol().equals(f.getProtocol()) && u.getHost().equals(f.getHost()) && u.getPort() == f.getPort();
    } catch (Exception e) {
      return false;
    }
  }

  /// Ask for the latest release - not more often than once in a while, unless told to.
  /// With `now`, the answer is waited for; otherwise it is asked beside everything else.
  void check(boolean now) {
    synchronized (settings) {
      if (!on() || asking) return;
      if (!now && System.currentTimeMillis() - kept().optLong("at") < GOOD_FOR) return;
      asking = true;
    }
    Runnable ask = () -> {
      try {
        HttpURLConnection c = (HttpURLConnection) new URL(feed).openConnection();
        c.setConnectTimeout(12000);
        c.setReadTimeout(12000);
        c.setInstanceFollowRedirects(false);
        c.setRequestProperty("Accept", "application/vnd.github+json");
        c.setRequestProperty("User-Agent", "Kubushka-launcher/" + version);
        int status = c.getResponseCode();
        JSONObject json = null;
        if (status >= 200 && status < 300) try (InputStream in = c.getInputStream()) { json = new JSONObject(new String(Shelf.all(in), StandardCharsets.UTF_8)); }
        c.disconnect();
        synchronized (settings) {
          JSONObject k = kept();
          settings.put("update", k);
          k.put("at", System.currentTimeMillis());
          // (what a release says of itself is read with suspicion: its number, and its page)
          if (json != null && !json.optBoolean("draft") && !json.optBoolean("prerelease")) {
            String v = json.optString("tag_name").replaceFirst("^v", "");
            if (v.matches("\\d+\\.\\d+\\.\\d+")) k.put("version", v).put("page", trusted(json.optString("html_url")) ? json.optString("html_url") : "");
          }
        }
        keep.run();
      } catch (Exception e) {
        // (no network, or no answer: asked again the next time)
      } finally {
        asking = false;
      }
      changed.run();
    };
    if (now) ask.run();
    else new Thread(ask, "updates").start();
  }
}
