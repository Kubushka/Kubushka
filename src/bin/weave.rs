//! weave - binds the compiled program, all of its source and the notes into
//! one HTML page. The page it writes is the notebook, and the notebook can
//! write that page again by itself.
//!
//!   weave                       write kubushka.html with a fresh notebook
//!   weave --notes old.html      ... carrying over the notes of another notebook
//!   weave --out file.html       ... to another place
//!   weave --store notes.json    ... around notes that a program has made (a notebook's JSON)
//!   weave --attach dir          ... keeping every file of that folder in the notebook as well
//!   weave --plain               ... with how it works - first notes, source, what is tagged
//!                                   #workings - out of sight until its reader asks for it
//!   weave --unweave file.html dir   take a notebook apart again: source files, wasm, notes,
//!                                   and the files kept in it (into dir/web/attach)
//!
//! Every file in web/attach is put into the notebook as a file that notes can
//! show: `![](name)`. `--notes` also carries over the files kept in the old notebook,
//! and the earlier versions it keeps of itself.

use std::fs;
use std::path::Path;
use std::process::exit;

/// Everything the program is made of. The page carries all of it, and the
/// first notebook shows it: six files to a die, in this order.
const SOURCES: &[&str] = &[
    "src/lib.rs",
    "src/app.rs",
    "src/view.rs",
    "src/act.rs",
    "src/space.rs",
    "src/tree.rs",
    "src/menus.rs",
    "src/help.rs",
    "src/mark.rs",
    "src/model.rs",
    "src/query.rs",
    "src/geom.rs",
    "src/json.rs",
    "src/host.rs",
    "src/seed.rs",
    "src/i18n.rs",
    "src/lang/en.rs",
    "src/lang/de.rs",
    "src/lang/fr.rs",
    "src/lang/es.rs",
    "src/lang/ar.rs",
    "src/lang/he.rs",
    "src/lang/pt.rs",
    "src/lang/it.rs",
    "src/lang/ru.rs",
    "src/lang/fa.rs",
    "src/lang/hi.rs",
    "src/lang/zh.rs",
    "src/lang/ja.rs",
    "src/lang/ko.rs",
    "src/bin/weave.rs",
    "web/shell.html",
    "build.sh",
    "Cargo.toml",
    "mise.toml",
    "README.md",
    "LICENSE",
    "THIRD-PARTY-LICENSES.md",
    "docs/MANUAL.md",
    "tests/browser.mjs",
    "tests/check_lang.py",
];
const BOOT: &str = "web/boot.js";
const ATTACH: &str = "web/attach";
const WASM: &str = "target/wasm32-unknown-unknown/release/kubushka.wasm";
const OPEN: &str = "<script";
const CLOSE: &str = concat!("</scr", "ipt>");

fn die(msg: &str) -> ! {
    eprintln!("weave: {msg}");
    exit(1)
}

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| die(&format!("cannot read {path}: {e}")))
}

fn base64(data: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() / 3 * 4 + data.len() / 57 + 8);
    for (i, chunk) in data.chunks(3).enumerate() {
        if i > 0 && i % 25 == 0 {
            out.push('\n');
        }
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(ABC[(n >> 18) as usize & 63] as char);
        out.push(ABC[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ABC[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ABC[n as usize & 63] as char } else { '=' });
    }
    out
}

fn unbase64(text: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0);
    for v in text.bytes().filter_map(val) {
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// Text that goes inside a script element must not end the element early.
fn check(path: &str, text: &str) {
    let low = text.to_ascii_lowercase();
    for bad in [concat!("</scr", "ipt"), concat!("<!", "--")] {
        if low.contains(bad) {
            die(&format!("{path} contains {bad:?}, which cannot be carried inside a script element"));
        }
    }
    if text.contains('\r') {
        die(&format!("{path} has carriage returns; a browser would not give them back"));
    }
}

fn part(attrs: &str, text: &str) -> String {
    format!("{OPEN}{attrs}>{text}{CLOSE}")
}

/// The script elements of a woven page: (attributes, content).
fn parts(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(i) = rest.find(&format!("\n{OPEN} ")) {
        rest = &rest[i + 1 + OPEN.len()..];
        let Some(gt) = rest.find('>') else { break };
        let Some(end) = rest.find(CLOSE) else { break };
        out.push((rest[..gt].to_string(), rest[gt + 1..end].to_string()));
        rest = &rest[end + CLOSE.len()..];
    }
    out
}

fn attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let i = attrs.find(&key)? + key.len();
    Some(&attrs[i..i + attrs[i..].find('"')?])
}

/// What kind of file a name promises, for the files in web/attach.
fn mime(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).as_deref() {
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mp3") => "audio/mpeg",
        Some("ogg") => "audio/ogg",
        Some("wav") => "audio/wav",
        Some("pdf") => "application/pdf",
        Some("html") => "text/html",
        Some("txt") | Some("md") => "text/plain",
        _ => "application/octet-stream",
    }
}

/// A name that can stand in an attribute and in a path of one step.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', '"', '<', '>', '&']) && !name.chars().any(|c| c.is_control())
}

/// The files to keep in the notebook: (name, kind, bytes in base64).
fn attachments(old: Option<&str>) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    if let Ok(dir) = fs::read_dir(ATTACH) {
        let mut names: Vec<String> = dir.filter_map(|e| e.ok()).filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).collect();
        names.sort();
        for name in names.into_iter().filter(|n| plain_name(n)) {
            let bytes = fs::read(Path::new(ATTACH).join(&name)).unwrap_or_else(|e| die(&format!("cannot read {ATTACH}/{name}: {e}")));
            out.push((name.clone(), mime(&name).to_string(), base64(&bytes)));
        }
    }
    if let Some(html) = old {
        for (attrs, text) in parts(html) {
            let Some(name) = attr(&attrs, "data-file").filter(|n| plain_name(n)) else { continue };
            let kind = attr(&attrs, "data-mime").unwrap_or("").to_string();
            out.retain(|a| a.0 != name);
            out.push((name.to_string(), kind, text));
        }
    }
    out
}

fn unweave(file: &str, dir: &str) {
    let html = read(file);
    let mut n = 0;
    for (attrs, text) in parts(&html) {
        let (name, bytes) = match (attr(&attrs, "data-src"), attr(&attrs, "id"), attr(&attrs, "data-file")) {
            (Some(src), _, _) => (src.to_string(), text.into_bytes()),
            (None, Some("wasm"), _) => ("kubushka.wasm".to_string(), unbase64(&text)),
            (None, Some("store"), _) => ("notes.json".to_string(), text.into_bytes()),
            // (of a notebook under lock: its notes and files, sealed - only its password opens them)
            (None, Some("vault"), _) => ("vault.bin".to_string(), unbase64(&text)),
            (None, None, Some(f)) if plain_name(f) => (format!("{ATTACH}/{f}"), unbase64(&text)),
            _ => continue,
        };
        if name.split('/').any(|p| p == ".." || p.is_empty()) || name.starts_with('/') {
            die(&format!("refusing to write {name:?}"));
        }
        let path = Path::new(dir).join(&name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| die(&format!("cannot create {}: {e}", parent.display())));
        }
        fs::write(&path, bytes).unwrap_or_else(|e| die(&format!("cannot write {}: {e}", path.display())));
        n += 1;
    }
    println!("weave: took {file} apart into {n} files in {dir}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = "kubushka.html".to_string();
    let mut notes = "{}".to_string();
    let mut plain = false;
    let mut old: Option<String> = None;
    let mut extra: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match (args[i].as_str(), args.get(i + 1), args.get(i + 2)) {
            ("--unweave", Some(file), Some(dir)) => return unweave(file, dir),
            ("--out", Some(file), _) => {
                out = file.clone();
                i += 2;
            }
            ("--notes", Some(file), _) => {
                let html = read(file);
                notes = parts(&html)
                    .into_iter()
                    .find(|(a, _)| attr(a, "id") == Some("store"))
                    .map(|(_, t)| t)
                    .unwrap_or_else(|| die(&format!("{file} is not a notebook")));
                old = Some(html);
                i += 2;
            }
            ("--store", Some(file), _) => {
                // the notes as they are: a notebook's JSON, made by a program
                // (what would end the script it is kept in is written another way)
                notes = read(file).trim().replace("</", "<\\/").replace(concat!("<!", "--"), "\\u003c!--");
                i += 2;
            }
            ("--attach", Some(dir), _) => {
                extra = Some(dir.clone());
                i += 2;
            }
            ("--plain", _, _) => {
                plain = true;
                i += 1;
            }
            _ => die("usage: weave [--notes old.html | --store notes.json] [--attach dir] [--plain] [--out file.html] | --unweave file.html dir"),
        }
    }
    // a notebook that keeps how it works out of sight - its first notes, its source, what is
    // tagged #workings - until its reader asks for it
    if plain && !notes.contains("\"plain\":") {
        notes = if notes.trim() == "{}" { "{\"plain\":1}".to_string() } else { notes.replacen('{', "{\"plain\":1,", 1) };
    }

    let wasm = fs::read(WASM).unwrap_or_else(|e| die(&format!("cannot read {WASM}: {e}\nbuild it first: cargo build --release --lib --target wasm32-unknown-unknown")));
    let shell = read("web/shell.html");
    if shell.matches("{{parts}}").count() != 1 {
        die("web/shell.html must contain {{parts}} exactly once");
    }
    check("the notes", &notes);

    let mut list = Vec::new();
    // the earlier versions a notebook keeps of itself come along, where it keeps them: before its notes
    for (attrs, text) in old.as_deref().map(parts).unwrap_or_default() {
        if attr(&attrs, "data-version").is_some() {
            check("an earlier version", &text);
            list.push(part(&attrs, &text));
        }
    }
    list.push(part(" type=\"application/json\" id=\"store\"", &notes));
    // a notebook under lock keeps what it has sealed: the new program opens it as the old one did
    if let Some(sealed) = old.as_deref().and_then(|html| parts(html).into_iter().find(|(a, _)| attr(a, "id") == Some("vault"))) {
        check("the sealed notes", &sealed.1);
        list.push(part(" type=\"application/octet-stream\" id=\"vault\"", &sealed.1));
    }
    for path in SOURCES {
        let text = read(path);
        check(path, &text);
        list.push(part(&format!(" type=\"text/plain\" data-src=\"{path}\""), &text));
    }
    let mut kept = attachments(old.as_deref());
    if let Some(dir) = &extra {
        // more files to keep in this notebook: every file of a folder
        let mut names: Vec<String> = fs::read_dir(dir).unwrap_or_else(|e| die(&format!("cannot read {dir}: {e}"))).filter_map(|e| e.ok()).filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).collect();
        names.sort();
        for name in names.into_iter().filter(|n| plain_name(n)) {
            let bytes = fs::read(Path::new(dir).join(&name)).unwrap_or_else(|e| die(&format!("cannot read {dir}/{name}: {e}")));
            kept.retain(|a| a.0 != name);
            kept.push((name.clone(), mime(&name).to_string(), base64(&bytes)));
        }
    }
    for (name, kind, data) in &kept {
        check(name, data);
        list.push(part(&format!(" type=\"application/octet-stream\" data-file=\"{name}\" data-mime=\"{kind}\""), data));
    }
    list.push(part(" type=\"application/wasm-base64\" id=\"wasm\"", &base64(&wasm)));
    let boot = read(BOOT);
    check(BOOT, &boot);
    list.push(part(&format!(" id=\"boot\" data-src=\"{BOOT}\""), &boot));

    let html = shell.replace("{{parts}}", &list.join("\n"));
    fs::write(&out, &html).unwrap_or_else(|e| die(&format!("cannot write {out}: {e}")));
    println!(
        "weave: {out} — {} bytes: {} of wasm, {} files of source, {} kept files, {} bytes of notes",
        html.len(),
        wasm.len(),
        SOURCES.len() + 1,
        kept.len(),
        notes.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        for n in [0usize, 1, 2, 3, 4, 74, 75, 76, 1000] {
            let data: Vec<u8> = (0..n).map(|i| (i * 37 % 251) as u8).collect();
            assert_eq!(unbase64(&base64(&data)), data, "{n}");
        }
        assert_eq!(base64(b"kubushka"), "a3VidXNoa2E=");
    }

    #[test]
    fn parts_and_attributes() {
        let page = format!("<body>\n{}\n{}\n</body>", part(" type=\"text/plain\" data-src=\"a/b.rs\"", "fn x() {}\n"), part(" id=\"store\"", "{}"));
        let p = parts(&page);
        assert_eq!(p.len(), 2);
        assert_eq!(attr(&p[0].0, "data-src"), Some("a/b.rs"));
        assert_eq!(p[0].1, "fn x() {}\n");
        assert_eq!(attr(&p[1].0, "id"), Some("store"));
        assert_eq!(attr(&p[1].0, "type"), None);
    }
}
