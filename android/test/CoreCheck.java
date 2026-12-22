package io.github.kubushka.kubushka;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;

/// Says what Core makes of files and names, a line of JSON for each question, so that
/// test/core.mjs can hold it against what launcher/library.js makes of the same.
///
///   inspect <file>          what the file says of its notebook
///   renew <fresh> <old> <out>   the program of the one around the notes of the other
///   name <text>             the name a file can have
///   contents <file>         what the notebook holds, to be searched and linked to from outside
///   named <file> <id> <out> the notebook with that name for links (null: it cannot have it)
///   head <text> <most>      how a note begins, in a line
///   later <a> <b>           is the one version later than the other?
///   foot <taken> <stable> <density>   an earlier Android: the phone's bar, the keyboard, and what the notebook is told
///   keys <bars> <ime> <density>       how much of the foot the keyboard takes above the bar
public final class CoreCheck {
  static String q(String s) {
    if (s == null) return "null";
    StringBuilder b = new StringBuilder("\"");
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      if (c == '"' || c == '\\') b.append('\\').append(c);
      else if (c < 0x20 || c == 0x2028 || c == 0x2029 || Character.isSurrogate(c)) b.append(String.format("\\u%04x", (int) c));
      else b.append(c);
    }
    return b.append('"').toString();
  }

  static String read(String file) throws Exception {
    return new String(Files.readAllBytes(Paths.get(file)), StandardCharsets.UTF_8);
  }

  public static void main(String[] a) throws Exception {
    java.io.PrintStream out = new java.io.PrintStream(System.out, true, "UTF-8");
    java.io.BufferedReader in = new java.io.BufferedReader(new java.io.InputStreamReader(System.in, StandardCharsets.UTF_8));
    for (String line; (line = in.readLine()) != null;) {
      String[] w = line.split("\t", -1);
      switch (w[0]) {
        case "inspect": {
          Core.Info i = Core.inspect(read(w[1]));
          if (i == null) { out.println("null"); break; }
          out.println("{\"fresh\":" + i.fresh + ",\"locked\":" + i.locked + ",\"plain\":" + i.plain + ",\"sheets\":" + i.sheets + ",\"notes\":" + i.notes + ",\"todo\":" + i.todo + ",\"aside\":" + i.aside
            + ",\"title\":" + q(i.title) + ",\"book\":" + q(i.book) + (i.mark == null ? "" : ",\"version\":" + q(i.version) + ",\"mark\":" + q(i.mark)) + "}");
          break;
        }
        case "renew": {
          try {
            String old = read(w[2]), made = Core.renew(read(w[1]), old);
            Files.write(Paths.get(w[3]), made.getBytes(StandardCharsets.UTF_8));
            Core.Program p = Core.program(made);
            out.println("{\"well\":" + (p != null && Core.renewedWell(old, made, p.mark)) + "}");
          } catch (IllegalArgumentException e) { out.println("{\"error\":" + q(e.getMessage()) + "}"); }
          break;
        }
        case "name": out.println(q(Core.cleanName(new Core.Json(w[1]).whole().toString()))); break;
        case "contents": {
          Core.Contents c = Core.contents(read(w[1]));
          StringBuilder b = new StringBuilder("{\"book\":" + q(c.book) + ",\"locked\":" + c.locked + ",\"sheets\":[");
          for (int k = 0; k < c.sheets.size(); k++) { Core.Sheet x = c.sheets.get(k); b.append(k > 0 ? "," : "").append("{\"die\":" + x.die + ",\"face\":" + x.face + ",\"title\":" + q(x.title) + ",\"tags\":" + q(x.tags) + ",\"notes\":" + x.notes + ",\"first\":" + x.first + "}"); }
          b.append("],\"dice\":[");
          for (int k = 0; k < c.dice.size(); k++) { Core.Die x = c.dice.get(k); b.append(k > 0 ? "," : "").append("{\"die\":" + x.die + ",\"name\":" + q(x.name) + "}"); }
          b.append("],\"notes\":[");
          for (int k = 0; k < c.notes.size(); k++) { Core.Note x = c.notes.get(k); b.append(k > 0 ? "," : "").append("{\"id\":" + x.id + ",\"die\":" + x.die + ",\"face\":" + x.face + ",\"text\":" + q(x.text) + ",\"name\":" + q(x.name) + "}"); }
          b.append("],\"links\":[");
          for (int k = 0; k < c.links.size(); k++) { Core.Link x = c.links.get(k); b.append(k > 0 ? "," : "").append("{\"from\":" + x.from + ",\"book\":" + q(x.book) + ",\"to\":" + q(x.to) + "}"); }
          out.println(b.append("]}"));
          break;
        }
        case "named": {
          String made = Core.withBookId(read(w[1]), w[2]);
          if (made == null) { out.println("null"); break; }
          Files.write(Paths.get(w[3]), made.getBytes(StandardCharsets.UTF_8));
          out.println("true");
          break;
        }
        case "head": out.println(q(Core.headOf(new Core.Json(w[1]).whole().toString(), Integer.parseInt(w[2])))); break;
        case "later": out.println(Core.later(w[1], w[2])); break;
        case "foot": {
          float d = Float.parseFloat(w[3]);
          int[] f = Core.barAndKeys(Integer.parseInt(w[1]), Integer.parseInt(w[2]), d);
          out.println("[" + f[0] + "," + f[1] + "," + Core.keysAbove(f[0], f[1], d) + "]");
          break;
        }
        case "keys": out.println(Core.keysAbove(Integer.parseInt(w[1]), Integer.parseInt(w[2]), Float.parseFloat(w[3]))); break;
        default: out.println("\"?\"");
      }
    }
  }
}
