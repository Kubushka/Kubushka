//! What a fresh notebook starts with: a few notes that explain it, a drawing,
//! a die inside a pip - and the program's own source, written in small print
//! on the dice in the six wells of the last face.

use crate::geom::*;
use crate::i18n::Seed;
use crate::model::*;

/// The pieces of program a fresh notebook carries, as examples (see `plant`): a module
/// for each kind of thing a note can call on, a plugin for each way of acting. Where
/// `{sort}`, `{ics}` and `{csv}` stand, the language's own words for the buttons go.
const MACRO: &str = r#"kubushka.macro('stars', (n) => {
  const k = Math.min(5, Math.max(0, Math.round(n) || 0));
  return '★'.repeat(k) + '☆'.repeat(5 - k);
});
kubushka.macro('days-to', (day) => {
  const left = (Date.parse(day) - Date.parse(kubushka.today())) / 864e5;
  return isNaN(left) ? '?' : kubushka.number(Math.round(left));
});"#;
const WIDGET: &str = r#"kubushka.widget('meter', (args, g) => {
  const [a, b] = args.split('/').map(Number);
  g.size(220, 22);
  g.rect(1, 1, 218, 20, { stroke: 'ink', round: 10 });
  g.rect(1, 1, 218 * a / b, 20, { fill: 'faint', round: 10 });
  g.text(a + ' / ' + b, 110, 15.5, { align: 'center', size: 12 });
}, (args, at) => {
  const b = +args.split('/')[1];
  return Math.round(at.x / at.w * b) + '/' + b;
});
kubushka.widget('spark', (args, g) => {
  const v = args.split(/\s+/).map(Number), top = Math.max(...v, 1);
  const at = (y, i) => [5 + 210 * i / (v.length - 1), 35 - 30 * y / top];
  g.size(220, 40);
  g.path(v.map(at), { stroke: 'ink', width: 1.5 });
  v.forEach((y, i) => g.circle(...at(y, i), 2.2, { fill: 'ink' }));
});"#;
const FILTER: &str = r#"kubushka.filter('over', (thing, n) => {
  const found = thing.text.replace(/[@#]\S+/g, '').match(/\d+(?:[.,]\d+)?/g);
  return !!found && parseFloat(found.pop().replace(',', '.')) > n;
});
kubushka.sorter('length', (thing) => thing.text.length);"#;
const CALC: &str = r#"kubushka.calc('median', (n) => {
  n.sort((a, b) => a - b);
  return n.length ? (n[(n.length - 1) >> 1] + n[n.length >> 1]) / 2 : null;
});
kubushka.calc('spread', (n) => (n.length ? Math.max(...n) - Math.min(...n) : null));"#;
const COMMAND: &str = r#"kubushka.command('{sort}', async (ctx) => {
  if (!ctx.note) return kubushka.say('?');
  const lines = ctx.note.text.split('\n');
  const at = lines.map((l, i) => (l.startsWith('- ') ? i : -1)).filter((i) => i >= 0);
  const sorted = at.map((i) => lines[i]).sort((a, b) => a.localeCompare(b, kubushka.lang));
  at.forEach((i, k) => { lines[i] = sorted[k]; });
  await kubushka.change(ctx.note.id, lines.join('\n'));
});
kubushka.widget('button', (label, g) => {
  g.size(220, 28);
  g.rect(1, 1, 218, 26, { fill: 'faint', stroke: 'ink', round: 13 });
  g.text(label, 110, 18.5, { align: 'center', size: 13 });
}, (label, at, ctx) => kubushka.run(label, ctx.note));"#;
const HOOK: &str = r#"kubushka.on('leave', (note) => {
  const day = (n) => new Date(Date.parse(kubushka.today()) + n * 864e5).toISOString().slice(0, 10);
  return note.text.replace(/@(today|tomorrow)(?=\s|$)/gm, (_, w) => '@' + day(w === 'today' ? 0 : 1));
});"#;
const EXPORT: &str = r#"kubushka.exporter('{ics}', { ext: 'ics', mime: 'text/calendar', filter: 'is:todo due:any' }, (tasks) => {
  const day = (d, n) => new Date(Date.parse(d) + n * 864e5).toISOString().slice(0, 10).replace(/-/g, '');
  const text = (s) => s.replace(/\s*@\S+/g, '').replace(/[\;,]/g, '\\$&');
  const events = tasks.filter((t) => t.due).map((t, i) => [
    'BEGIN:VEVENT',
    'UID:' + t.id + '-' + i + '-' + t.due + '@kubushka',
    'DTSTAMP:' + day(kubushka.today(), 0) + 'T000000Z',
    'DTSTART;VALUE=DATE:' + day(t.due, 0),
    'DTEND;VALUE=DATE:' + day(t.due, 1),
    'SUMMARY:' + text(t.text),
    'BEGIN:VALARM', 'ACTION:DISPLAY', 'DESCRIPTION:' + text(t.text), 'TRIGGER:PT9H', 'END:VALARM',
    'END:VEVENT',
  ].join('\r\n'));
  return ['BEGIN:VCALENDAR', 'VERSION:2.0', 'PRODID:-//Kubushka//EN', ...events, 'END:VCALENDAR', ''].join('\r\n');
});"#;
const IMPORT: &str = r#"kubushka.importer('{csv}', { accept: '.csv,.tsv,.txt' }, (text, file) => {
  const cut = /[;\t]/.test(text) ? /[;\t]/ : /,/;
  const rows = text.trim().split(/\r?\n/).map((l) => l.split(cut).map((c) => c.trim()));
  const line = (r) => '| ' + r.join(' | ') + ' |';
  return '## ' + file + '\n' + [line(rows[0]), line(rows[0].map(() => '---')), ...rows.slice(1).map(line)].join('\n');
});"#;
const OFFER: &str = r#"kubushka.provide('money', { show: (n) => kubushka.number(n) + ' €' });"#;
const TAKE: &str = r#"const money = kubushka.use('money');
kubushka.calc('total', (n) => money.show(n.reduce((a, b) => a + b, 0)));"#;
const ASK: &str = r#"kubushka.macro('next', async () => {
  const tasks = await kubushka.tasks('is:todo due:any');
  const t = tasks.sort((a, b) => a.due.localeCompare(b.due))[0];
  return t ? '**' + kubushka.date(t.due) + '** ' + t.text.replace(/\s*@\S+/g, '') : '—';
});"#;
const PIXELS: &str = r#"kubushka.block('pixels', (text, g) => {
  const rows = text.split('\n'), s = 16;
  g.size(s * Math.max(...rows.map((r) => r.length)), s * rows.length);
  rows.forEach((r, y) => [...r].forEach((c, x) => g.rect(x * s + 1, y * s + 1, s - 2, s - 2, c === '#' ? { fill: 'ink' } : { stroke: 'faint' })));
}, (text, at) => {
  const rows = text.split('\n').map((r) => [...r]), x = Math.floor(at.x / 16), y = Math.floor(at.y / 16);
  if (rows[y] && rows[y][x]) rows[y][x] = rows[y][x] === '#' ? '.' : '#';
  return rows.map((r) => r.join('')).join('\n');
});"#;
pub const CODE: [(&str, &str); 12] = [
    ("module", MACRO),
    ("module", WIDGET),
    ("module", FILTER),
    ("module", CALC),
    ("plugin", COMMAND),
    ("plugin", HOOK),
    ("plugin", EXPORT),
    ("plugin", IMPORT),
    ("module", OFFER),
    ("module", TAKE),
    ("module", ASK),
    ("module", PIXELS),
];

/// A piece of program with the words of a language in it.
fn worded(src: &str, t: &Seed) -> String {
    src.replace("{sort}", t.mod_sort).replace("{ics}", t.mod_ics).replace("{csv}", t.mod_csv)
}

/// Is this one of the notebook's own examples, word for word - in whatever language it
/// was planted? Those need nobody's leave to run.
pub fn own_code(src: &str) -> bool {
    let src = src.trim();
    CODE.iter().any(|c| match c.1.find("('{") {
        // (the words of a language stand in it: only what begins alike is looked at in every language)
        Some(cut) => src.starts_with(&c.1[..cut]) && crate::i18n::LANGS.iter().any(|l| worded(c.1, &l.seed) == src),
        None => c.1 == src,
    })
}

#[inline(never)]
pub fn plant(s: &mut Store, t: &Seed) {
    let r = 0;
    let z = t.scale;
    // Every sheet has its well in the middle and its mark in the top corner;
    // the notes are set around them.
    // one
    s.add_block(r, 0, 0.08, 0.07, 0.84, 0.0205 * z, t.kubushka);
    s.add_block(r, 0, 0.045, 0.325, 0.365, 0.0155 * z, t.turning);
    s.add_block(r, 0, 0.615, 0.325, 0.325, 0.0178 * z, t.wells);
    s.add_block(r, 0, 0.08, 0.705, 0.84, 0.0178 * z, t.where_to);
    // two
    s.add_block(r, 1, 0.08, 0.07, 0.84, 0.0182 * z, t.writing);
    s.add_block(r, 1, 0.07, 0.445, 0.325, 0.0178 * z, t.media_hint);
    s.add_block(r, 1, 0.615, 0.435, 0.325, 0.0132 * z, t.keys);
    s.add_block(r, 1, 0.08, 0.635, 0.84, 0.0182 * z, t.selecting);
    let album = s.ensure_child(r, 1);
    let (words, picture) = t.media.rsplit_once('\n').unwrap_or((t.media, ""));
    s.add_block(album, 0, 0.08, 0.07, 0.84, 0.019 * z, words);
    s.add_block(album, 0, 0.10, 0.60, 0.22, 0.03, picture);
    // (the note on styles says where sheets are told about)
    let heading = |note: &str| note.lines().next().unwrap_or("").trim_start_matches('#').trim().to_string();
    s.add_block(album, 1, 0.06, 0.08, 0.34, 0.021 * z, &format!("{}\n\n→ [[{}]] · [[{}]] · [[{}]]", t.styles, heading(t.sheets), heading(t.sheet_ways), heading(t.talks)));
    // a talk to try: the note on talks lists the sheets of the first die, and one single note
    let tour: Vec<String> = [t.home.to_string(), heading(t.writing), heading(t.links), t.motto.to_string(), heading(t.drawing), heading(t.dice)].iter().enumerate().map(|(i, n)| format!("{}. [[{}]]", i + 1, n)).collect();
    let (told, invite) = t.talks.rsplit_once("\n\n").unwrap_or((t.talks, ""));
    s.add_block(album, 4, 0.08, 0.07, 0.84, 0.0185 * z, told);
    s.add_block(album, 4, 0.08, 0.62, 0.5, 0.0185 * z, &format!("{}\n\n{}", invite, tour.join("\n")));
    s.add_block(album, 1, 0.61, 0.2, 0.3, 0.024 * z, t.styled);
    s.add_block(album, 2, 0.06, 0.08, 0.36, 0.0205 * z, t.lists);
    // beside it, lists at work: each filter as it is written, and under it what it finds here
    let filters = [
        "is:done".to_string(),
        format!("#{}", t.motto),
        format!("#{} as:embed", t.motto),
        format!("[[{}]] limit:3", t.home),
        format!("[[{m}]] | #{m} limit:3", m = t.motto),
        format!("is:sheet #{}", t.sheet_tag),
        format!("sheet:#{}", t.sheet_tag),
        "is:drawing".to_string(),
        "sheet:here".to_string(),
        "die:here -sheet:here limit:3".to_string(),
        "\"Ctrl\" -\"Alt\" limit:3".to_string(),
        "is:sheet limit:3".to_string(),
        "(is:todo | is:done) -sheet:here".to_string(),
    ];
    let examples: Vec<String> = filters.iter().map(|f| ["`{{list: ", f, "}}`\n{{list: ", f, "}}"].concat()).collect();
    // (far more than the sheet has room for: a note as long as this is wound through a window)
    s.add_block(album, 2, 0.59, 0.07, 0.36, 0.0165 * z, &examples.join("\n\n"));
    s.add_block(album, 3, 0.06, 0.08, 0.36, 0.0205 * z, t.sheets);
    s.dice[album].faces[3].tags = t.sheet_tag.to_string();
    // every way of addressing this very sheet, and what a style sheet can give it
    let tag = t.sheet_tag;
    let ways = format!(
        "{}\n\n```\n.sheet\n.sheet[data-tag=\"{tag}\"]\n.sheet[data-tags~=\"{tag}\"]\n.sheet[data-face=\"4\"]\n.sheet[data-die=\"{album}\"][data-face=\"4\"]\n.sheet[data-tag=\"{tag}\"] .note\n```\n\n```\ncolor  background  border\nborder-radius  padding\nbox-shadow  opacity  filter\n```",
        t.sheet_ways
    );
    s.add_block(album, 3, 0.6, 0.1, 0.37, 0.0175 * z, &ways);
    // three
    s.add_block(r, 2, 0.08, 0.07, 0.84, 0.019 * z, t.links);
    s.add_block(r, 2, 0.07, 0.385, 0.325, 0.0178 * z, t.backlinks);
    s.add_block(r, 2, 0.615, 0.385, 0.315, 0.0178 * z, t.transclusion);
    s.add_block(r, 2, 0.08, 0.74, 0.6, 0.0195 * z, t.motto_note);
    // on the die in its well: what a notebook is put to work with, each with something to try
    let work = s.ensure_child(r, 2);
    // (each says where what goes further is told)
    s.add_block(work, 0, 0.05, 0.08, 0.36, 0.0185 * z, &format!("{}\n\n→ [[{}]]", t.tables, heading(t.charts)));
    // (how a day is written is told where days are first spoken of)
    let (lead, rest) = t.days.split_once("\n\n").unwrap_or((t.days, ""));
    s.add_block(work, 0, 0.6, 0.08, 0.35, 0.0185 * z, &format!("{} {}\n\n{}\n\n→ [[{}]] · [[{}]]", lead, t.day_form, rest, heading(t.again_note), heading(t.month)));
    // (the templates say where the program a notebook can carry is told about)
    s.add_block(work, 1, 0.05, 0.08, 0.36, 0.0185 * z, &format!("{}\n\n→ [[{}]]", t.templates, heading(t.mod_intro)));
    s.add_block(work, 1, 0.6, 0.08, 0.35, 0.0185 * z, t.cards);
    let shown = "$$\\sum_{k=1}^{n} k = \\frac{n(n+1)}{2}$$\n\n$x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}$, $e^{i\\pi} + 1 = 0$\n\n```rust\nfn main() {\n    let die = 1..=6; // kubushka\n    println!(\"{:?}\", die);\n}\n```";
    s.add_block(work, 2, 0.05, 0.08, 0.36, 0.0185 * z, &format!("{}\n\n{}\n\n→ [[{}]]", t.formulas, shown, heading(t.matrices)));
    s.add_block(work, 2, 0.6, 0.08, 0.35, 0.0185 * z, t.finding);
    let pen = s.add_block(work, 3, 0.05, 0.08, 0.36, 0.0185 * z, t.pen);
    let kept: Vec<String> = [t.lock_note, t.markdown, t.readers, t.together, t.mirror_note, t.plain_note, t.chance_note, t.board_note, t.film_note, t.meta_note].iter().map(|n| format!("[[{}]]", heading(n))).collect();
    s.add_block(work, 3, 0.6, 0.08, 0.35, 0.0185 * z, &format!("{}\n\n→ {}", t.keeping, kept.join(" · ")));
    // an arrow that holds on to two notes (where it runs is worked out from where they lie)
    let held = s.add_block(work, 3, 0.05, 0.62, 0.36, 0.0175 * z, t.arrows);
    let id = s.id();
    let mut st = Stroke::from_points(id, &[(0.23, 0.5, 1.0), (0.23, 0.6, 1.0)], 0.0032);
    (st.a, st.b) = (pen, held);
    s.dice[work].faces[3].strokes.push(st);
    // days that come again and the month they fall in; a chart, and more of TeX
    s.add_block(work, 4, 0.05, 0.08, 0.36, 0.0185 * z, t.again_note);
    s.add_block(work, 4, 0.6, 0.08, 0.35, 0.0185 * z, t.month);
    s.add_block(work, 5, 0.05, 0.08, 0.36, 0.0185 * z, t.charts);
    let set = "$$\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix} \\begin{pmatrix} x \\\\ y \\end{pmatrix} = \\begin{pmatrix} ax + by \\\\ cx + dy \\end{pmatrix}$$\n\n$$|x| = \\begin{cases} x & x \\ge 0 \\\\ -x & x < 0 \\end{cases}$$\n\n$$\\begin{aligned} (a+b)^2 &= (a+b)(a+b) \\\\ &= a^2 + 2ab + b^2 \\end{aligned}$$";
    s.add_block(work, 5, 0.6, 0.08, 0.35, 0.0185 * z, &format!("{}\n\n{}", t.matrices, set));
    // on the die in the well beside the templates: the program a notebook can carry -
    // a note for each kind of module and of plugin, with one to try
    let ext = s.ensure_child(work, 1);
    let fence = |c: usize| format!("```{}\n{}\n```", CODE[c].0, worded(CODE[c].1, t));
    // (a call as it is written, and under it - or after it - what it comes to)
    let under = |c: &str| format!("`{{{{{c}}}}}`\n{{{{{c}}}}}");
    let after = |c: &str| format!("`{{{{{c}}}}}` → {{{{{c}}}}}");
    // the things of the table once more: as tasks to reckon with, and as a list to put in order
    let things: Vec<(&str, &str)> = t
        .tables
        .lines()
        .filter(|l| l.starts_with('|'))
        .skip(2)
        .filter_map(|l| {
            let mut c = l.trim_matches('|').split('|').map(str::trim);
            Some((c.next()?, c.next()?))
        })
        .filter(|(_, n)| !n.starts_with('='))
        .collect();
    let tasks: Vec<String> = things.iter().map(|(a, n)| format!("- [ ] {a} {n}")).collect();
    let list: Vec<String> = things.iter().rev().map(|(a, _)| format!("- {a}")).collect();
    let kinds = [t.mod_macro, t.mod_widget, t.mod_filter, t.mod_calc, t.mod_command, t.mod_hook, t.mod_export, t.mod_import, t.mod_iface, t.mod_api, t.mod_block, t.mod_leave];
    let told: Vec<String> = kinds.iter().map(|n| format!("[[{}]]", heading(n))).collect();
    let (lx, rx, w, size) = (0.04, 0.585, 0.375, 0.0165 * z);
    s.add_block(ext, 0, lx, 0.08, w, 0.0185 * z, &format!("{}\n\n→ {}", t.mod_intro, told.join(" · ")));
    s.add_block(ext, 0, rx, 0.08, w, 0.0185 * z, &format!("{}\n\n{{{{modules}}}}", t.mod_room));
    s.add_block(ext, 1, lx, 0.07, w, size, &format!("{}\n\n{}\n\n{}\n\n{}", t.mod_macro, under("stars: 4"), after("days-to: 2030-01-05"), fence(0)));
    s.add_block(ext, 1, rx, 0.07, w, size, &format!("{}\n\n{}\n\n{}\n\n{}", t.mod_widget, under("meter: 3/8"), under("spark: 3 5 2 8 6 9 7"), fence(1)));
    s.add_block(ext, 2, lx, 0.07, w, size, &format!("{}\n\n{}\n\n{}\n\n{}", t.mod_filter, under("list: is:task die:here over:5"), under("list: is:task die:here sort:length"), fence(2)));
    s.add_block(ext, 2, rx, 0.07, w, size, &format!("{}\n\n{}\n\n{}\n\n{}\n\n{}", t.mod_calc, tasks.join("\n"), after("median: is:task die:here"), after("spread: is:task die:here"), fence(3)));
    s.add_block(ext, 3, lx, 0.07, w, size, &format!("{}\n\n{{{{button: {}}}}}\n{}\n\n{}", t.mod_command, t.mod_sort, list.join("\n"), fence(4)));
    s.add_block(ext, 3, rx, 0.07, w, size, &format!("{}\n\n{}", t.mod_hook, fence(5)));
    s.add_block(ext, 4, lx, 0.07, w, size, &format!("{}\n\n{}", t.mod_export, fence(6)));
    s.add_block(ext, 4, rx, 0.07, w, size, &format!("{}\n\n{}", t.mod_import, fence(7)));
    s.add_block(ext, 5, lx, 0.07, w, size, &format!("{}\n\n{}\n\n{}\n\n{}", t.mod_iface, after("total: is:task die:here"), fence(8), fence(9)));
    s.add_block(ext, 5, rx, 0.07, w, size, &format!("{}\n\n{}\n\n{}", t.mod_api, after("next"), fence(10)));
    // on the die in the well beside the note on keeping: the lock, other computers, Markdown, readers
    let safe = s.ensure_child(work, 3);
    s.add_block(safe, 0, 0.05, 0.08, 0.36, 0.0185 * z, t.lock_note);
    s.add_block(safe, 0, 0.6, 0.08, 0.35, 0.0185 * z, t.together);
    s.add_block(safe, 1, 0.05, 0.08, 0.36, 0.0185 * z, t.markdown);
    s.add_block(safe, 1, 0.6, 0.08, 0.35, 0.0185 * z, t.readers);
    // and on its other sheets, what else there is: words for every reader, how it works put
    // out of sight; chance, a board; the versions as a film; and two more things of modules
    s.add_block(safe, 2, 0.05, 0.08, 0.36, 0.0185 * z, t.mirror_note);
    s.add_block(safe, 2, 0.6, 0.08, 0.35, 0.0185 * z, t.plain_note);
    s.add_block(safe, 3, 0.05, 0.08, 0.36, 0.0185 * z, t.chance_note);
    s.add_block(safe, 3, 0.6, 0.08, 0.35, 0.0185 * z, t.board_note);
    s.add_block(safe, 4, 0.05, 0.08, 0.36, 0.0185 * z, t.film_note);
    s.add_block(safe, 4, 0.6, 0.08, 0.35, 0.0185 * z, t.mod_leave);
    // (and what a sheet knows of itself: when it was written, and by whom)
    s.add_block(safe, 5, 0.6, 0.08, 0.35, 0.0185 * z, t.meta_note);
    s.add_block(safe, 5, 0.05, 0.07, 0.36, size, &format!("{}\n\n```pixels\n.#.#.\n#####\n.###.\n..#..\n```\n\n{}", t.mod_block, fence(11)));
    // (and from the sheet of links, the way there)
    let ways: Vec<String> = [t.tables, t.templates, t.formulas, t.pen, t.mod_intro].iter().map(|n| format!("[[{}]]", heading(n))).collect();
    s.add_block(r, 2, 0.72, 0.76, 0.23, 0.0165 * z, &format!("→ {}", ways.join(" · ")));
    // four
    s.add_block(r, 3, 0.08, 0.07, 0.56, 0.0185 * z, t.drawing);
    s.add_block(r, 3, 0.07, 0.27, 0.325, 0.0178 * z, t.sketches);
    s.add_block(r, 3, 0.50, 0.72, 0.42, 0.0185 * z, t.inklink);
    spiral(s, r, 3, 0.775, 0.37, 0.085, t);
    arrow(s, r, 3, (0.69, 0.705), (0.77, 0.475));
    // five
    s.add_block(r, 4, 0.08, 0.07, 0.6, 0.0185 * z, t.dice);
    s.add_block(r, 4, 0.07, 0.33, 0.325, 0.0185 * z, t.zoom_in);
    s.add_block(r, 4, 0.615, 0.33, 0.315, 0.0185 * z, t.spin);
    s.add_block(r, 4, 0.08, 0.70, 0.6, 0.0185 * z, t.zoom_out);
    let inner = s.ensure_child(r, 4);
    s.add_block(inner, 0, 0.08, 0.08, 0.84, 0.032 * z, t.inside);
    // (this die is one level in: here the levels are told of)
    s.add_block(inner, 0, 0.08, 0.63, 0.84, 0.0185 * z, t.levels);
    // six
    let mut colophon = String::from(t.colophon);
    let names: Vec<String> = s.sources.iter().map(|(p, _)| format!("[[{}]]", short(p))).collect();
    colophon.push_str(&names.join(" · "));
    s.add_block(r, 5, 0.08, 0.07, 0.84, 0.0165 * z, &colophon);
    s.add_block(r, 5, 0.08, 0.66, 0.84, 0.0175 * z, t.made);
    sources(s, r);
}

fn short(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// A spiral, drawn the way a hand would: pressing harder in the middle of the stroke.
fn spiral(s: &mut Store, d: usize, f: usize, cx: f64, cy: f64, radius: f64, t: &Seed) {
    let turns = 3.25 * std::f64::consts::TAU;
    let n = 150;
    let pts: Vec<(f64, f64, f64)> = (0..=n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let th = turns * u;
            let rr = radius * (0.06 + 0.94 * u);
            (cx + rr * th.cos(), cy + rr * th.sin(), 0.5 + 0.85 * (std::f64::consts::PI * u).sin().powf(0.7))
        })
        .collect();
    let id = s.id();
    let g = s.id();
    let mut st = Stroke::from_points(id, &pts, 0.0042);
    st.g = g;
    s.dice[d].faces[f].strokes.push(st);
    s.sketches.insert(g, Sketch { name: t.spiral.into(), links: vec![t.motto.into()] });
    s.touch();
}

/// A small arrow, as one draws it: a bowed shaft and two short strokes for the head.
fn arrow(s: &mut Store, d: usize, f: usize, from: (f64, f64), to: (f64, f64)) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let len = dx.hypot(dy).max(1e-9);
    let (ux, uy) = (dx / len, dy / len);
    // the control point lies to one side of the straight line
    let c = (from.0 + dx * 0.5 + uy * len * 0.22, from.1 + dy * 0.5 - ux * len * 0.22);
    let shaft: Vec<(f64, f64, f64)> = (0..=24)
        .map(|i| {
            let v = i as f64 / 24.0;
            let u = 1.0 - v;
            (u * u * from.0 + 2.0 * u * v * c.0 + v * v * to.0, u * u * from.1 + 2.0 * u * v * c.1 + v * v * to.1, 0.6 + 0.7 * v)
        })
        .collect();
    // the head follows the direction in which the shaft arrives
    let (ax, ay) = (to.0 - c.0, to.1 - c.1);
    let al = ax.hypot(ay).max(1e-9);
    let (ax, ay) = (ax / al, ay / al);
    let barb = |side: f64| (to.0 - ax * 0.03 + side * ay * 0.016, to.1 - ay * 0.03 - side * ax * 0.016);
    let (b1, b2) = (barb(1.0), barb(-1.0));
    let head = [(b1.0, b1.1, 0.9), (to.0, to.1, 1.2), (b2.0, b2.1, 0.8)];
    for pts in [&shaft[..], &head[..]] {
        let id = s.id();
        s.dice[d].faces[f].strokes.push(Stroke::from_points(id, pts, 0.0032));
    }
    s.touch();
}

/// Write every source file onto a sheet of its own. The well of sheet six holds
/// one die, the shelf; each of its six sheets names six files, and the die in that
/// sheet's well carries them, one to a sheet. Each file flows through the columns
/// of paper that the well leaves free.
///
/// Thirty-six files fill the shelf. With more of them, the die of its last sheet
/// carries five, and keeps its own sixth sheet to go on: that names the files
/// that are left, and the die in its well carries them - in the same way, as far
/// as it has to go.
fn sources(s: &mut Store, root: usize) {
    let files: Vec<(String, String)> = s.sources.clone();
    let names = |group: &[(String, String)]| group.iter().map(|(p, _)| format!("[[{}]]", short(p))).collect::<Vec<String>>().join("\n");
    let shelf = s.ensure_child(root, 5);
    let mut rest: &[(String, String)] = &files;
    for gi in 0..6 {
        if rest.is_empty() {
            break;
        }
        // (the last sheet of the shelf names all that is left: its die carries what does not fit by going on)
        let group = if gi == 5 { rest } else { &rest[..rest.len().min(6)] };
        rest = &rest[group.len()..];
        s.add_block(shelf, gi, 0.09, 0.09, 0.31, 0.04, &names(group));
        let mut die = s.ensure_child(shelf, gi);
        let mut group = group;
        while group.len() > 6 {
            for (face, (path, text)) in group[..5].iter().enumerate() {
                source_sheet(s, die, face, path, text);
            }
            group = &group[5..];
            s.add_block(die, 5, 0.09, 0.09, 0.31, 0.04, &names(group));
            die = s.ensure_child(die, 5);
        }
        for (face, (path, text)) in group.iter().enumerate() {
            source_sheet(s, die, face, path, text);
        }
    }
}

/// One source file on one sheet: its name, and its lines in the columns the well leaves free.
fn source_sheet(s: &mut Store, die: usize, face: usize, path: &str, text: &str) {
    const COLS: [f64; 3] = [0.04, 0.355, 0.67];
    const COL_W: f64 = 0.29;
    const TOP: f64 = 0.15;
    const BOTTOM: f64 = 0.965;
    // layout units: a line of code is 13 * 1.42 high, a character about 6.9 wide, 14 are margin
    const LINE: f64 = 13.0 * 1.42;
    const CHAR: f64 = 13.0 * 0.88 * 0.6;
    s.add_block(die, face, 0.09, 0.035, 0.85, 0.042, &format!("# {}", short(path)));
    // free stretches of each column: what the well leaves over
    let mut boxes: Vec<(f64, f64, f64)> = Vec::new();
    for &x in &COLS {
        let mut cuts: Vec<(f64, f64)> = pips(face)
            .iter()
            .filter(|p| p.0 + PIP_R > x && p.0 - PIP_R < x + COL_W)
            .map(|p| (p.1 - PIP_R - 0.012, p.1 + PIP_R + 0.012))
            .collect();
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut y = TOP;
        for (a, b) in cuts {
            if a - y > 0.05 {
                boxes.push((x, y, a - y));
            }
            y = y.max(b);
        }
        if BOTTOM - y > 0.05 {
            boxes.push((x, y, BOTTOM - y));
        }
    }
    let lines: Vec<&str> = text.lines().collect();
    let room: f64 = boxes.iter().map(|b| b.2).sum();
    // find the size at which the file, with its long lines wrapped, fills the boxes
    let mut unit = (0.0125f64 / 16.0).min(room / (lines.len().max(1) as f64 * LINE * 1.02));
    let mut rows: Vec<f64> = Vec::new();
    for _ in 0..6 {
        let fit = ((COL_W / unit - 14.0) / CHAR).floor().max(8.0);
        rows = lines.iter().map(|l| (l.chars().count() as f64 / fit).ceil().max(1.0)).collect();
        let need = rows.iter().sum::<f64>() * LINE * unit;
        let spare = boxes.len() as f64 * 2.0 * LINE * unit;
        if need + spare <= room {
            break;
        }
        unit *= (room / (need + spare)).min(0.97);
    }
    let mut at = 0;
    for (bi, &(x, y, h)) in boxes.iter().enumerate() {
        if at >= lines.len() {
            break;
        }
        let cap = h / (LINE * unit);
        let mut used = 0.0;
        let from = at;
        while at < lines.len() && (used + rows[at] <= cap || bi == boxes.len() - 1) {
            used += rows[at];
            at += 1;
        }
        if at > from {
            s.add_block(die, face, x, y, COL_W, unit * 16.0, &format!("![[$:/{}:{}-{}]]", path, from + 1, at));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::LANGS;
    use crate::mark::{self, Ctx, Embed, Opts, EM};

    /// Letters of about the width a serif type has; enough to see whether notes collide.
    struct Rough;
    impl Ctx for Rough {
        fn width(&mut self, bits: u8, px: f64, s: &str) -> f64 {
            // (signs of Chinese, Japanese and Korean writing are as wide as they are high)
            let wide = |c: char| matches!(c as u32, 0x1100..=0x11FF | 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFF60);
            s.chars().map(|c| if wide(c) { 1.0 } else if bits & mark::MONO != 0 { 0.6 } else { 0.47 }).sum::<f64>() * px
        }
        fn embed(&self, _: &str) -> Embed {
            Embed::Text("# One\ntwo".into())
        }
        fn media(&mut self, _: &str, _: u8) -> mark::MediaBox {
            mark::MediaBox { id: 1, w: 320.0, h: 320.0 }
        }
        fn label(&self, _: &str) -> Option<String> {
            None
        }
        fn list(&self, _: &str) -> String {
            "one line\nand another".into()
        }
    }

    fn fresh(seed: &Seed) -> Store {
        let mut s = Store::new();
        s.sources.push(("src/demo.rs".into(), (0..400).map(|i| format!("let line_{i} = {i};")).collect::<Vec<_>>().join("\n")));
        for i in 0..27 {
            s.sources.push((format!("src/file{i}.rs"), "fn main() {}\n".into()));
        }
        plant(&mut s, seed);
        s
    }

    /// However many files the program is made of, each has its sheet: thirty-six fill the shelf,
    /// and beyond that its last die goes on in its own sixth sheet.
    #[test]
    fn every_source_file_has_a_sheet_of_its_own() {
        for n in [1usize, 6, 7, 35, 36, 37, 39, 41, 42, 47, 60] {
            let mut s = Store::new();
            for i in 0..n {
                s.sources.push((format!("src/file{i}.rs"), "fn main() {}\n".into()));
            }
            plant(&mut s, &LANGS[0].seed);
            let ix = Index::build(&s);
            let mut heads: Vec<(usize, usize)> = Vec::new();
            for (d, die) in s.dice.iter().enumerate() {
                for (f, face) in die.faces.iter().enumerate() {
                    heads.extend(face.blocks.iter().filter(|b| b.text.starts_with("# file")).map(|_| (d, f)));
                }
            }
            assert_eq!(heads.len(), n, "{n} files");
            // (no two of them on one sheet)
            let mut places = heads.clone();
            places.sort();
            places.dedup();
            assert_eq!(places.len(), n, "{n} files");
            for i in 0..n {
                assert!(ix.resolve(&format!("file{i}.rs")).is_some(), "{n} files: file{i}.rs");
            }
            for link in ix.links.iter().filter(|k| !["todo", "doing", "done"].contains(&k.name.as_str())) {
                assert!(link.to.is_some(), "{n} files: dangling link: {}", link.name);
            }
        }
    }

    #[test]
    fn every_language_has_a_consistent_seed() {
        for l in LANGS {
            let s = fresh(&l.seed);
            let ix = Index::build(&s);
            // the program it carries is its own, word for word: nobody is asked for leave to run it
            let mut found = 0;
            for b in s.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()) {
                let mut src: Option<String> = None;
                for line in b.text.split('\n') {
                    match (&mut src, line.trim()) {
                        (Some(code), "```") => {
                            assert!(own_code(code), "{}: not the notebook's own: {code}", l.code);
                            found += 1;
                            src = None;
                        }
                        (Some(code), _) => {
                            code.push_str(line);
                            code.push('\n');
                        }
                        (None, "```module" | "```plugin") => src = Some(String::new()),
                        _ => {}
                    }
                }
            }
            assert_eq!(found, CODE.len(), "{}", l.code);
            assert!(!own_code("kubushka.macro('stars', () => 'mine');"));
            // every link leads somewhere
            // (but for the tags that the board sets its columns by: they are tags, and no more)
            for link in ix.links.iter().filter(|k| !["todo", "doing", "done"].contains(&k.name.as_str())) {
                assert!(link.to.is_some(), "{}: dangling link in the seed: {}", l.code, link.name);
            }
            for name in [l.seed.home, l.seed.motto, l.seed.spiral, "demo.rs"] {
                assert!(ix.resolve(name).is_some(), "{}: {name}", l.code);
            }
            // the first die: notes stay on their sheet, off the pips, and off each other
            let written: Vec<&Die> = s.dice.iter().filter(|d| d.faces.iter().any(|f| f.blocks.iter().any(|b| !b.text.contains("$:/") && !b.text.contains(".rs")))).collect();
            assert!(written.len() >= 3);
            for (fi, f) in written.iter().flat_map(|d| d.faces.iter().enumerate()) {
                let mut boxes: Vec<(f64, f64, f64, f64, String)> = Vec::new();
                for b in &f.blocks {
                    let unit = b.size / EM;
                    let lay = mark::layout(&b.text, &Opts { width: b.w / unit, edit: false, unit, rtl: l.rtl }, &mut Rough);
                    let title = mark::plain_title(b.text.lines().next().unwrap());
                    // (a note too long for its sheet shows through a window that ends above the buttons)
                    boxes.push((b.x, b.y, b.x + b.w, (b.y + lay.h * unit).min(0.93), title));
                }
                for (i, a) in boxes.iter().enumerate() {
                    assert!(a.0 >= 0.03 && !(a.0 < 0.07 && a.1 < 0.07) && a.2 <= 0.98 && a.1 >= 0.02 && a.3 <= 0.93, "{}: {:?} leaves sheet {fi}: {:?}", l.code, a.4, (a.0, a.1, a.2, a.3));
                    for &(pa, pb) in pips(fi) {
                        let hit = a.0 < pa + PIP_R && a.2 > pa - PIP_R && a.1 < pb + PIP_R && a.3 > pb - PIP_R;
                        assert!(!hit, "{}: {:?} on sheet {fi} runs into a pip (ends at {:.3})", l.code, a.4, a.3);
                    }
                    for c in &boxes[i + 1..] {
                        let hit = a.0 < c.2 && a.2 > c.0 && a.1 < c.3 && a.3 > c.1;
                        assert!(!hit, "{}: {:?} and {:?} collide on sheet {fi}", l.code, a.4, c.4);
                    }
                }
            }
        }
    }

    #[test]
    fn the_source_is_written_out_completely() {
        let s = fresh(&LANGS[0].seed);
        let mut next = 1;
        for d in &s.dice {
            for f in &d.faces {
                for b in &f.blocks {
                    if let Some(r) = b.text.strip_prefix("![[$:/src/demo.rs:") {
                        let (a, z) = r.trim_end_matches("]]").split_once('-').unwrap();
                        assert_eq!(a.parse::<usize>().unwrap(), next);
                        next = z.parse::<usize>().unwrap() + 1;
                        assert!(b.x >= 0.0 && b.x + b.w <= 1.0 && b.y > 0.1);
                    }
                }
            }
        }
        assert_eq!(next, 401);
    }
}
