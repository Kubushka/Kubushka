//! Lists. A line that reads
//!
//!   {{list: filter}}
//!
//! shows everything in the notebook that the filter lets through, one line for
//! each, every line a link to what it names. The filter is made of
//!
//!   #tag             carries the tag (a note: written in it; a sheet: given to it)
//!   [[Name]]         links to the note or drawing of that name
//!   word  "two words"   contains the text
//!   sheet:here       lies on this sheet        die:here    on this die
//!   sheet:#tag       lies on a sheet that carries the tag
//!   is:note  is:task  is:todo  is:done  is:sheet  is:drawing
//!                    what kind of thing it is
//!   -x               not x
//!   x y              x and y
//!   x | y            x or y
//!   ( ... )          to say which goes with which
//!   limit:20         no more lines than that
//!   as:embed         not a line for each, but the thing itself: every note that
//!                    is found is shown in full, as `![[...]]` shows it (a sheet:
//!                    all its notes); `::transclude` says the same
//!
//! Without an `is:` a list holds notes. With one, it holds whatever kinds are
//! asked for - and notes too, where another part of the filter lets them in:
//! `#urgent | is:todo` lists the notes tagged urgent and every open task.

use crate::host;
use crate::mark;
use crate::model::{Block, Meta, Store};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// What a filter wants to know of a text, worked out once and kept while the text
/// stays as it is: a list looks at every note of the notebook, and a sheet may hold
/// several lists.
pub struct Fact {
    /// Lower case.
    pub low: String,
    pub tags: Vec<String>,
    pub links: Vec<String>,
    /// The day it is due - `@2026-12-10`, or a link to the note of that day - as a number of days.
    pub due: Option<i32>,
    /// How that day comes round again, if it does: `@2026-12-10+1w`.
    pub every: Option<Every>,
}

impl Fact {
    /// The day that counts today. A task is due on the day it says until it is ticked
    /// off; anything else that comes round again is due the next time it does.
    pub fn day(&self, task: bool, today: i32) -> Option<i32> {
        match (self.due, self.every) {
            (Some(d), Some(e)) if !task => Some(next_from(d, e, today)),
            (d, _) => d,
        }
    }
}

/// A text in which the days that follow an `@` and are written the way people write
/// them - 24.12.2027, 12/24/2027, 2027/12/24, 2027年12月24日 - are written the way they
/// are kept: @2027-12-24. Or nothing, if there is no such day in it. With dots the
/// day comes first, with the year in front the month follows it; where the year
/// comes last between strokes, `order` says which of the two is the day.
pub fn days_as_kept(text: &str, order: [u8; 3]) -> Option<String> {
    let b = text.as_bytes();
    let mut out: Option<String> = None;
    let (mut i, mut from) = (0, 0);
    while i < b.len() {
        if b[i] != b'@' || (i > 0 && crate::mark::is_word(b[i - 1])) {
            i += 1;
            continue;
        }
        // three numbers, and what stands between them
        let mut nums: Vec<&str> = Vec::new();
        let mut seps: Vec<&str> = Vec::new();
        let mut j = i + 1;
        loop {
            let a = j;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j == a || j - a > 4 {
                break;
            }
            nums.push(&text[a..j]);
            if nums.len() == 3 {
                break;
            }
            let rest = &text[j..];
            let Some(sep) = [".", "/", "-", "年", "月", "년", "월"].iter().find(|s| rest.starts_with(**s)) else { break };
            seps.push(sep);
            j += sep.len();
        }
        let mut day: Option<(String, usize)> = None;
        if nums.len() == 3 {
            let end = j + ["日", "일"].iter().find(|s| text[j..].starts_with(**s)).map(|s| s.len()).unwrap_or(0);
            let said = end > j;
            let alike = seps[0] == seps[1] && matches!(seps[0], "." | "/" | "-");
            let (y, m, d) = if nums[0].len() == 4 && (alike && !said || matches!((seps[0], seps[1]), ("年", "月") | ("년", "월")) && said) {
                (nums[0], nums[1], nums[2])
            } else if nums[2].len() == 4 && alike && !said && nums[0].len() <= 2 {
                if seps[0] == "." || order != *b"mdy" {
                    (nums[2], nums[1], nums[0])
                } else {
                    (nums[2], nums[0], nums[1])
                }
            } else {
                ("", "", "")
            };
            let after = text[end..].chars().next().unwrap_or(' ');
            let iso = format!("{:0>4}-{:0>2}-{:0>2}", y, m, d);
            if m.len() <= 2 && d.len() <= 2 && !after.is_ascii_digit() && !(after.is_alphabetic() && after != '+') && day_number(&iso).map(day_name).as_deref() == Some(iso.as_str()) && text[i + 1..end] != iso {
                day = Some((iso, end));
            }
        }
        match day {
            Some((iso, end)) => {
                let o = out.get_or_insert_with(String::new);
                o.push_str(&text[from..=i]);
                o.push_str(&iso);
                i = end;
                from = end;
            }
            None => i += 1,
        }
    }
    out.map(|mut o| {
        o.push_str(&text[from..]);
        o
    })
}

/// How often a day comes round again: every so many days (`d`), weeks (`w`), months (`m`) or years (`y`).
pub type Every = (i32, u8);

/// The `k`-th coming round of a day. (The 31st, in a month that has none, is its last day.)
pub fn step(day: i32, e: Every, k: i32) -> i32 {
    match e.1 {
        b'd' => day + k * e.0,
        b'w' => day + k * e.0 * 7,
        _ => {
            let s = day_name(day);
            let part = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i32>().ok()).unwrap_or(1);
            let months = part(0, 4) * 12 + part(5, 7) - 1 + k * e.0 * if e.1 == b'y' { 12 } else { 1 };
            let (first, days) = month_days(months);
            first + (part(8, 10) - 1).min(days - 1)
        }
    }
}

/// A month, counted from the year 0 (year * 12 + month - 1): its first day, and how many days it has.
pub fn month_days(months: i32) -> (i32, i32) {
    let first = |n: i32| day_number(&format!("{:04}-{:02}-01", n.div_euclid(12).clamp(0, 9999), n.rem_euclid(12) + 1)).unwrap_or(0);
    (first(months), first(months + 1) - first(months))
}

/// The first coming round of a day that is not before `from`.
pub fn next_from(day: i32, e: Every, from: i32) -> i32 {
    if from <= day {
        return day;
    }
    // (begin no later than it can be: a step is never longer than this)
    let span = e.0.max(1) * match e.1 {
        b'd' => 1,
        b'w' => 7,
        b'm' => 31,
        _ => 366,
    };
    let mut k = (from - day) / span;
    loop {
        let n = step(day, e, k);
        if n >= from || k > 100_000 {
            return n;
        }
        k += 1;
    }
}

/// The day written at byte `at` of a text, and how it comes round again (`+1w`, `+2m`,
/// `+y`): its number, the rhythm, and how many bytes all of it takes.
pub fn day_at(text: &str, at: usize) -> Option<(i32, Option<Every>, usize)> {
    let n = text.get(at..at + 10).and_then(day_number)?;
    let rest = text[at + 10..].as_bytes();
    if rest.first() == Some(&b'+') {
        let digits = rest[1..].iter().take_while(|c| c.is_ascii_digit()).count();
        let unit = rest.get(1 + digits).copied().filter(|u| matches!(u, b'd' | b'w' | b'm' | b'y'));
        let after = rest.get(2 + digits).copied().unwrap_or(b' ');
        if let Some(u) = unit.filter(|_| digits <= 3 && !mark::is_word(after)) {
            let k = rest[1..1 + digits].iter().fold(0, |v, c| v * 10 + (c - b'0') as i32).max(1);
            return Some((n, Some((k, u)), 12 + digits));
        }
    }
    Some((n, None, 10))
}

/// The first day written in a text - `@2026-12-10` - : where its figures begin, the
/// day, how it comes round again, and how many bytes it takes.
pub fn dated(text: &str) -> Option<(usize, i32, Option<Every>, usize)> {
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(a) = text[i..].find('@') {
        let at = i + a;
        let before = if at == 0 { b' ' } else { b[at - 1] };
        // (a day shown as code is an example, not an appointment)
        if !mark::is_word(before) && before != b'`' {
            if let Some((n, every, len)) = day_at(text, at + 1) {
                return Some((at + 1, n, every, len));
            }
        }
        i = at + 1;
    }
    None
}

/// A day, written 2026-12-10, as a number of days (since 1970-01-01).
pub fn day_number(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return None;
    }
    let (y, m, d): (i32, i32, i32) = (s[0..4].parse().ok()?, s[5..7].parse().ok()?, s[8..10].parse().ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

/// The other way round: the number of a day, written out.
pub fn day_name(n: i32) -> String {
    let z = n + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

/// The day a piece of text is due: the first `@2026-12-10` in it, or else the first link to a day.
pub fn due_of(text: &str, links: &[String]) -> Option<i32> {
    dated(text).map(|d| d.1).or_else(|| links.iter().find_map(|l| day_number(l)))
}

/// How the language spoken writes a number: what stands before the decimals, what
/// between the thousands (`'\0'`: nothing), whether the thousands above the first
/// are counted in pairs (12,34,567 - as in India), and how many digits a number
/// must have before its first thousand is set apart (1234 but 12.345 in Spain: 2).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Numbers {
    pub dec: char,
    pub group: char,
    pub pairs: bool,
    pub least: u8,
}

/// Numbers as they are written where nobody says otherwise: 1,234,567.5.
pub const PLAIN_NUMBERS: Numbers = Numbers { dec: '.', group: ',', pairs: false, least: 1 };

thread_local! {
    static NUMBERS: std::cell::Cell<Numbers> = const { std::cell::Cell::new(PLAIN_NUMBERS) };
}

/// From now on numbers are written, and read, this way.
pub fn set_numbers(n: Numbers) {
    NUMBERS.with(|c| c.set(n));
}
pub fn numbers() -> Numbers {
    NUMBERS.with(|c| c.get())
}

/// How numbers are written, read off two that somebody wrote: 1234567.5 and 1234,
/// as in "1.234.567,5\n1234".
pub fn numbers_from(said: &str) -> Numbers {
    let (long, short) = said.split_once('\n').unwrap_or((said, ""));
    let digits: String = long.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits != "12345675" {
        return PLAIN_NUMBERS;
    }
    // what stands between the digits, and how many digits stand before each
    let mut runs: Vec<usize> = vec![0];
    let mut seps: Vec<char> = Vec::new();
    for c in long.trim_matches(|c: char| !c.is_ascii_digit()).chars() {
        if c.is_ascii_digit() {
            *runs.last_mut().unwrap() += 1;
        } else if *runs.last().unwrap() > 0 {
            seps.push(c);
            runs.push(0);
        }
    }
    let Some(&dec) = seps.last() else { return PLAIN_NUMBERS };
    let group = if seps.len() > 1 { seps[0] } else { '\0' };
    Numbers { dec, group, pairs: runs.len() > 2 && runs[1] == 2, least: if short.chars().all(|c| c.is_ascii_digit()) && group != '\0' { 2 } else { 1 } }
}

/// The digits 0 to 9, whatever script a figure is written in: ٣, ۳, ३ and ３ are 3.
fn plain_digit(c: char) -> Option<char> {
    let n = match c as u32 {
        0x30..=0x39 => c as u32 - 0x30,
        0x660..=0x669 => c as u32 - 0x660,
        0x6f0..=0x6f9 => c as u32 - 0x6f0,
        0x966..=0x96f => c as u32 - 0x966,
        0xff10..=0xff19 => c as u32 - 0xff10,
        _ => return None,
    };
    Some((b'0' + n as u8) as char)
}

/// A text with its figures made plain: the digits of other scripts become 0 to 9,
/// and what only sets the thousands apart - a space that does not break, an
/// apostrophe, the Arabic mark - goes. Where the language sets them apart with a
/// space, a plain space between a number and three digits goes too. The Arabic
/// decimal mark becomes `;`, which is no part of a number otherwise.
fn plain_figures(text: &str, n: Numbers) -> String {
    let c: Vec<char> = text.chars().map(|c| plain_digit(c).unwrap_or(c)).collect();
    let spaced = matches!(n.group, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}');
    let digit = |i: usize| c.get(i).is_some_and(|x| x.is_ascii_digit());
    let mut out = String::with_capacity(text.len());
    // (how many digits stand before this place without a break, and whether thousands were joined on the way)
    let (mut run, mut joined) = (0usize, false);
    for i in 0..c.len() {
        let x = c[i];
        if x.is_ascii_digit() {
            run += 1;
            out.push(x);
            continue;
        }
        let between = run > 0 && digit(i + 1);
        let three = digit(i + 1) && digit(i + 2) && digit(i + 3) && !digit(i + 4);
        let first = if joined { run == 3 } else { (1..=3).contains(&run) && !(i > run && matches!(c[i - run - 1], '.' | ',' | ';')) };
        let goes = match x {
            '\u{a0}' | '\u{202f}' | '\u{2009}' => between && three && first,
            ' ' => spaced && between && three && first,
            '\'' | '’' | '_' | '\u{66c}' => between,
            _ => false,
        };
        if goes {
            joined = matches!(x, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}');
            run = if joined { 0 } else { run };
            continue;
        }
        (run, joined) = (0, false);
        out.push(match x {
            '\u{66b}' => ';',
            '．' => '.',
            '，' => ',',
            _ => x,
        });
    }
    out
}

/// The digits of a number as written, read: `whole` and `part` are digits only.
fn value(whole: &str, part: &str) -> f64 {
    // (read by hand: the library's reader of numbers is a heavy thing to carry)
    let mut v = whole.bytes().fold(0.0f64, |v, c| v * 10.0 + (c - b'0') as f64);
    let mut unit = 0.1;
    for c in part.bytes() {
        v += (c - b'0') as f64 * unit;
        unit *= 0.1;
    }
    v
}

/// Are these the thousands of one number, set apart: 1 to 3 digits, then threes
/// (or, counted in pairs, twos and a last three)?
fn thousands(groups: &[&str]) -> bool {
    let n = groups.len();
    let threes = groups[1..].iter().all(|g| g.len() == 3);
    let pairs = n > 2 && groups[1..n - 1].iter().all(|g| g.len() == 2) && groups[n - 1].len() == 3;
    n > 1 && (1..=3).contains(&groups[0].len()) && (threes || pairs)
}

/// A number as it is written - digits, points and commas - read: 1,250.50 and
/// 1.250,50 are both 1250.5, whoever reads them, and 3,5 is 3.5. Only where a
/// single mark is followed by exactly three digits (1.234) does it take the
/// language to say whether these are thousands.
fn read_number(s: &str, n: Numbers) -> Option<f64> {
    if let Some((whole, part)) = s.split_once(';') {
        let whole: String = whole.chars().filter(|c| c.is_ascii_digit()).collect();
        return (part.bytes().all(|c| c.is_ascii_digit()) && !whole.is_empty()).then(|| value(&whole, part));
    }
    let points = s.matches('.').count();
    let commas = s.matches(',').count();
    let plain = |x: &str| -> String { x.chars().filter(|c| c.is_ascii_digit()).collect() };
    match (points, commas) {
        (0, 0) => Some(value(s, "")),
        (p, c) if p > 0 && c > 0 => {
            // both: the one that comes last stands before the decimals, and stands once
            let dec = if s.rfind('.') > s.rfind(',') { '.' } else { ',' };
            let (whole, part) = s.rsplit_once(dec)?;
            let other = if dec == '.' { ',' } else { '.' };
            (!whole.contains(dec) && !part.contains(other) && thousands(&whole.split(other).collect::<Vec<_>>())).then(|| value(&plain(whole), part))
        }
        (p, c) => {
            let mark = if p > 0 { '.' } else { ',' };
            let groups: Vec<&str> = s.split(mark).collect();
            if p + c > 1 {
                return thousands(&groups).then(|| value(&plain(s), ""));
            }
            let (whole, part) = (groups[0], groups[1]);
            if whole.is_empty() {
                return None;
            }
            let either = part.len() == 3 && (1..=3).contains(&whole.len()) && !whole.starts_with('0');
            if either && mark == n.group {
                Some(value(&plain(s), ""))
            } else {
                Some(value(whole, part))
            }
        }
    }
}

/// The last number that stands in a text - dates, times, tags and names of notes
/// are no numbers. It is read as it is written (see `read_number`), in whatever
/// digits.
pub fn last_number(text: &str) -> Option<f64> {
    // (what stands in a link is a name)
    let mut bare = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(a) = rest.find("[[") {
        bare.push_str(&rest[..a]);
        rest = match rest[a..].find("]]") {
            Some(z) => &rest[a + z + 2..],
            None => "",
        };
        bare.push(' ');
    }
    bare.push_str(rest);
    let n = numbers();
    let bare = plain_figures(&bare, n);
    let mut found = None;
    for word in bare.split_whitespace() {
        if word.starts_with(['@', '#', '[', '(', '`', '!']) || day_number(word.trim_matches(|c: char| !c.is_ascii_digit())).is_some() {
            continue;
        }
        let Some(a) = word.find(|c: char| c.is_ascii_digit()) else { continue };
        let rest = &word[a..];
        let z = rest.find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',' | ';')).unwrap_or(rest.len());
        // (12/07/2026, 14:30, 3/4: a day, a time, a part - not a number)
        if rest[z..].starts_with(['/', ':']) && rest[z + 1..].starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let digits = rest[..z].trim_end_matches(['.', ',', ';']);
        if let Some(v) = read_number(digits, n) {
            let neg = word[..a].ends_with(['-', '−']);
            found = Some(if neg { -v } else { v });
        }
    }
    found
}

/// A number as a list shows it: whole when it is whole, else with two decimals -
/// and written the way the language spoken writes numbers.
pub fn show_number(v: f64) -> String {
    if !v.is_finite() {
        return "—".to_string();
    }
    let n = numbers();
    let cents = (v.abs() * 100.0).round() as i64;
    let sign = if v < 0.0 && cents != 0 { "-" } else { "" };
    let whole = (cents / 100).to_string();
    let mut s = String::from(sign);
    let set_apart = n.group != '\0' && whole.len() >= 3 + n.least.max(1) as usize;
    for (i, c) in whole.chars().enumerate() {
        let left = whole.len() - i;
        if set_apart && i > 0 && (left == 3 || (left > 3 && if n.pairs { left % 2 == 1 } else { left % 3 == 0 })) {
            s.push(n.group);
        }
        s.push(c);
    }
    let part = format!("{:02}", cents % 100);
    let part = part.trim_end_matches('0');
    if !part.is_empty() {
        s.push(n.dec);
        s.push_str(part);
    }
    s
}

/// The facts of every note: kept by note, with the number its text had (see
/// `model::fresh`) - and set out as the notes lie, by die and by sheet, for the
/// notebook as it last was, so that a list need not look anything up.
#[derive(Default)]
pub struct Facts {
    by_note: HashMap<u32, (u32, Rc<Fact>)>,
    epoch: u32,
    laid: Vec<[Vec<Rc<Fact>>; 6]>,
    /// The tags of every sheet, in lower case.
    sheets: Vec<[Vec<String>; 6]>,
    /// The number of today (see `day_number`), as the program was last told.
    pub today: i32,
}

impl Facts {
    pub fn new() -> Facts {
        Facts::default()
    }

    fn sync(&mut self, store: &Store) {
        if self.epoch == store.epoch && self.laid.len() == store.dice.len() {
            return;
        }
        let by = &mut self.by_note;
        let mut n = 0;
        self.laid = store
            .dice
            .iter()
            .map(|d| {
                std::array::from_fn(|f| {
                    n += d.faces[f].blocks.len();
                    d.faces[f].blocks.iter().map(|b| fact(by, b)).collect()
                })
            })
            .collect();
        self.sheets = store
            .dice
            .iter()
            .map(|d| {
                std::array::from_fn(|f| {
                    let mut tags: Vec<String> = d.faces[f].tags.split_whitespace().map(|t| t.to_lowercase()).collect();
                    tags.dedup();
                    tags
                })
            })
            .collect();
        self.epoch = store.epoch;
        // (notes that are gone need not be remembered)
        if by.len() > n * 2 + 256 {
            let live: std::collections::HashSet<u32> = store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).map(|b| b.id).collect();
            by.retain(|id, _| live.contains(id));
        }
    }
}

impl Facts {
    /// The notes that say one of `names` (in lower case) somewhere in their text:
    /// candidates for a mention - where they lie, and which note they are.
    pub fn saying(&mut self, store: &Store, names: &[String]) -> Vec<(usize, usize, u32)> {
        self.sync(store);
        let mut out = Vec::new();
        for (di, d) in store.dice.iter().enumerate() {
            for (fi, face) in d.faces.iter().enumerate() {
                for (b, known) in face.blocks.iter().zip(&self.laid[di][fi]) {
                    if names.iter().any(|n| known.low.contains(n.as_str())) {
                        out.push((di, fi, b.id));
                    }
                }
            }
        }
        out
    }
}

/// The text a new note of this name begins with, if a note is the template for it: one
/// tagged `#template/kind`, where the name begins with the kind (`#template/day`: names
/// that are days). Of several the most particular. The template's own heading and tag
/// stay behind; `{{title}}` and `{{date}}` are filled in.
pub fn template_for(store: &Store, name: &str, today: &str) -> Option<String> {
    let low = name.trim().to_lowercase();
    let mut best: Option<(usize, String)> = None;
    for b in store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()) {
        if !b.text.to_lowercase().contains("#template/") {
            continue;
        }
        for l in mark::scan(&b.text).links {
            let (s, e) = (l.s as usize, (l.e as usize).min(b.text.len()));
            let Some(kind) = b.text.get(s..e).and_then(|t| t.strip_prefix('#')).map(|t| t.to_lowercase()).and_then(|t| t.strip_prefix("template/").map(|k| k.to_string())) else { continue };
            let fits = if kind == "day" { day_number(&low).is_some() } else { !kind.is_empty() && low.starts_with(&kind.replace(['-', '_'], " ")) || low.starts_with(&kind) };
            if !fits || best.as_ref().is_some_and(|x| x.0 >= kind.len()) {
                continue;
            }
            // the template without its tag - and without its heading, which is its own
            let mut text = format!("{}{}", &b.text[..s], b.text[e..].trim_start_matches(' '));
            if text.starts_with('#') {
                text = text.split_once('\n').map(|x| x.1.to_string()).unwrap_or_default();
            }
            let body: Vec<&str> = text.lines().collect();
            let from = body.iter().position(|l| !l.trim().is_empty()).unwrap_or(body.len());
            let text = body[from..].join("\n").replace("{{title}}", name.trim()).replace("{{date}}", today);
            best = Some((kind.len(), text.trim_end().to_string()));
        }
    }
    best.map(|x| x.1)
}

fn fact_of(text: &str) -> Fact {
    let (tags, links) = tags_and_links(text);
    let due = due_of(text, &links);
    Fact { low: text.to_lowercase(), tags, links, due, every: dated(text).and_then(|d| d.2) }
}

fn fact(by: &mut HashMap<u32, (u32, Rc<Fact>)>, b: &Block) -> Rc<Fact> {
    if let Some((rev, f)) = by.get(&b.id) {
        if *rev == b.rev {
            return f.clone();
        }
    }
    let f = Rc::new(fact_of(&b.text));
    by.insert(b.id, (b.rev, f.clone()));
    f
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Note,
    Task(bool),
    Sheet,
    Drawing,
    /// A line to learn by heart: `question :: answer`.
    Card,
}

/// A card: where it is written, what it asks and answers, and the name its schedule is kept under.
#[derive(Clone, Debug)]
pub struct CardAt {
    pub die: usize,
    pub face: usize,
    pub id: u32,
    pub q: String,
    pub a: String,
    pub key: String,
    /// Both as they are written, with all a note can hold: they are shown as a note is.
    pub q_src: String,
    pub a_src: String,
}

/// A line that is a card: `question :: answer`.
pub fn card_line(line: &str) -> Option<(&str, &str)> {
    let tr = line.trim_start();
    if tr.starts_with("{{") || tr.starts_with('|') || tr.starts_with("```") {
        return None;
    }
    // (the sign counts where it is written out, not where it is shown as code)
    let at = line.match_indices(" :: ").map(|(i, _)| i).find(|&i| line[..i].bytes().filter(|&b| b == b'`').count() % 2 == 0)?;
    let (q, a) = (&line[..at], &line[at + 4..]);
    let q = q.trim().trim_start_matches(['-', '*', '#', '>', '+']).trim();
    let a = a.trim();
    (!q.is_empty() && !a.is_empty()).then_some((q, a))
}

/// The cards of a text: the line each is told by, what it asks and what it answers.
/// (What stands in code is no card.) A card is one line, `question :: answer` - or it
/// runs over several: after a line that ends in ` ::` the answer is the lines that
/// follow, down to the next empty line; and around a line that is `::` and no more,
/// the question is the lines above it, back to the last empty line, and the answer the
/// lines below, down to the next.
fn card_lines(text: &str) -> Vec<(&str, String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let n = lines.len();
    let mut code = vec![false; n];
    let mut fence = false;
    for (i, l) in lines.iter().enumerate() {
        let mark = l.trim_start().starts_with("```");
        if mark {
            fence = !fence;
        }
        code[i] = fence || mark;
    }
    let free = |i: usize| !code[i] && !lines[i].trim().is_empty();
    let mut taken = vec![false; n];
    let mut out: Vec<(usize, String, String)> = Vec::new();
    for i in 0..n {
        if code[i] || taken[i] {
            continue;
        }
        let tr = lines[i].trim();
        let (from, head) = if tr == "::" {
            let mut a = i;
            while a > 0 && free(a - 1) && !taken[a - 1] {
                a -= 1;
            }
            (a, None)
        } else if let Some(q) = tr.strip_suffix(" ::").filter(|_| !tr.starts_with("{{") && !tr.starts_with('|') && tr.bytes().filter(|&b| b == b'`').count() % 2 == 0) {
            let q = q.trim().trim_start_matches(['-', '*', '#', '>', '+']).trim();
            if q.is_empty() || card_line(lines[i]).is_some() {
                continue;
            }
            (i, Some(q))
        } else {
            continue;
        };
        let mut to = i + 1;
        while to < n && free(to) {
            to += 1;
        }
        // (a question and an answer, both: else these are lines like any others)
        if to == i + 1 || head.is_none() && from == i {
            continue;
        }
        let q = match head {
            Some(q) => q.to_string(),
            None => lines[from..i].join("\n"),
        };
        for t in taken[from..to].iter_mut() {
            *t = true;
        }
        out.push((from, q, lines[i + 1..to].join("\n")));
    }
    for i in 0..n {
        if !code[i] && !taken[i] {
            if let Some((q, a)) = card_line(lines[i]) {
                out.push((i, q.to_string(), a.to_string()));
            }
        }
    }
    out.sort_by_key(|c| c.0);
    out.into_iter().map(|c| (lines[c.0], c.1, c.2)).collect()
}

/// A side of a card in plain words, for lists and for whoever cannot see it: of a
/// picture, a film or a sound, what it is called (its address says nothing); of a note
/// shown in place, its name.
pub fn card_words(src: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    loop {
        let Some(i) = [rest.find("!["), rest.find("<iframe")].into_iter().flatten().min() else { break };
        let tail = &rest[i..];
        let (end, says) = if tail.starts_with("![[") {
            (tail.find("]]").map(|e| e + 2), 1)
        } else if tail.starts_with("![") {
            (tail.find("](").and_then(|m| tail[m..].find(')').map(|e| m + e + 1)), 2)
        } else {
            (tail.find("</iframe>").map(|e| e + 9).or_else(|| tail.find('>').map(|e| e + 1)), 0)
        };
        let Some(end) = end.filter(|e| !tail[..*e].contains('\n')) else {
            out.push_str(&rest[..i + 2]);
            rest = &rest[i + 2..];
            continue;
        };
        out.push_str(&rest[..i]);
        match says {
            // (as a link: the plain words of that are the name)
            1 => out.push_str(&tail[1..end]),
            2 => {
                let alt = &tail[2..tail.find("](").unwrap_or(2)];
                out.push_str(alt.split('|').next().unwrap_or(""));
            }
            _ => {}
        }
        rest = &rest[i + end..];
    }
    out.push_str(rest);
    out.lines().map(|l| mark::plain(l).trim().to_string()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

/// A side of a card as it is laid out: every picture, film, sound and page - `![..](..)`,
/// or the frame a film site hands out - and every note shown in place (`![[..]]`) stands
/// on a line of its own, as it has to in a note. (The words a picture is called by are
/// left out: on a card they would be read before the answer is.)
pub fn card_side(src: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    loop {
        let Some(i) = [rest.find("!["), rest.find("<iframe")].into_iter().flatten().min() else { break };
        let tail = &rest[i..];
        let end = if tail.starts_with("![[") {
            tail.find("]]").map(|e| e + 2)
        } else if tail.starts_with("![") {
            tail.find("](").and_then(|m| tail[m..].find(')').map(|e| m + e + 1))
        } else {
            tail.find("</iframe>").map(|e| e + 9).or_else(|| tail.find('>').map(|e| e + 1))
        };
        // (begun and not ended: words like any others)
        let Some(end) = end.filter(|e| !tail[..*e].contains('\n')) else {
            out.push_str(&rest[..i + 2]);
            rest = &rest[i + 2..];
            continue;
        };
        let before = rest[..i].trim_end_matches([' ', '\t']);
        out.push_str(before);
        if !before.is_empty() && !before.ends_with('\n') {
            out.push('\n');
        }
        // (what a picture is called is not written under it here: it may be what is asked for.
        // The size it was given stays)
        match tail[..end].find("](").filter(|_| !tail.starts_with("![[") && tail.starts_with("![")) {
            Some(m) => {
                out.push_str("![");
                out.push_str(tail[2..m].find('|').map(|bar| &tail[2 + bar..m]).unwrap_or(""));
                out.push_str(&tail[m..end]);
            }
            None => out.push_str(&tail[..end]),
        }
        rest = rest[i + end..].trim_start_matches([' ', '\t']);
        if !rest.is_empty() && !rest.starts_with('\n') {
            out.push('\n');
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

fn card_key(id: u32, q: &str) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for b in q.to_lowercase().bytes() {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    format!("{id}:{h:x}")
}

/// Every card of the notebook, in the order they are written.
pub fn cards(store: &Store) -> Vec<CardAt> {
    let mut out = Vec::new();
    for (die, d) in store.dice.iter().enumerate() {
        for (face, f) in d.faces.iter().enumerate() {
            for b in f.blocks.iter().filter(|b| b.text.contains("::") && !b.text.to_lowercase().contains("#template/")) {
                for (_, q, a) in card_lines(&b.text) {
                    out.push(CardAt { die, face, id: b.id, q: card_words(&q), a: card_words(&a), key: card_key(b.id, &q), q_src: q, a_src: a });
                }
            }
        }
    }
    out
}

/// When a card comes up again after it was answered - 1 again, 2 hard, 3 good, 4 easy:
/// the day, the days until then, and how easy the card is now.
pub fn reschedule(old: Option<[i32; 3]>, grade: u8, today: i32) -> [i32; 3] {
    let [_, ivl, ease] = old.unwrap_or([today, 0, 2500]);
    let by = |f: f64, least: i32| ((ivl as f64 * f).round() as i32).max(least);
    let (ivl, ease) = match grade {
        1 => (0, (ease - 200).max(1300)),
        2 => (by(1.2, 1), (ease - 150).max(1300)),
        3 => (if ivl == 0 { 1 } else { by(ease as f64 / 1000.0, ivl + 1) }, ease),
        _ => (if ivl == 0 { 4 } else { by(ease as f64 / 1000.0 * 1.3, ivl + 2) }, ease + 150),
    };
    [today + ivl, ivl, ease]
}

/// When something is due, as a filter asks for it (`rel`: counted from today).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum When {
    Any,
    Never,
    Within { rel: bool, lo: Option<i32>, hi: Option<i32> },
}

/// What a list shows of what it finds, when not a line for each.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Calc {
    Count,
    Sum,
    Avg,
    Min,
    Max,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Term {
    Tag(String),
    Links(String),
    Text(String),
    /// `is:` - any task, or a kind exactly.
    Is(Option<Kind>),
    SheetHere,
    DieHere,
    SheetTag(String),
    /// `due:` - has a day (or none), or one within bounds.
    Due(When),
    /// `created:` and (true) `modified:` - the sheet it lies on was begun, or last changed, then.
    Stamp(bool, When),
    /// `creator:` and (true) `modifier:` - by somebody of that name (in lower case).
    Who(bool, String),
    /// `name:arg` - a filter that a module of the notebook has made.
    Module(String, String),
    Not(Box<Term>),
    And(Vec<Term>),
    Or(Vec<Term>),
}

thread_local! {
    /// The filters and the sorters the modules of the notebook have made, by name.
    static MODULES: RefCell<(Vec<String>, Vec<String>)> = const { RefCell::new((Vec::new(), Vec::new())) };
    /// What a list finds, kept as JSON too while somebody asks for that (see `things`).
    static COLLECT: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    /// The name of whoever writes here, in lower case: what `creator:me` asks for.
    static ME: RefCell<String> = const { RefCell::new(String::new()) };
}

thread_local! {
    /// "created" and "modified" in the language spoken: what `{{sheet}}` says.
    static WORDS: RefCell<(String, String)> = RefCell::new(("created".to_string(), "modified".to_string()));
}

/// From now on `{{sheet}}` says it in these words.
pub fn set_words(created: &str, modified: &str) {
    WORDS.with(|w| *w.borrow_mut() = (created.to_string(), modified.to_string()));
}

/// `{{sheet}}` - what is known of the sheet a note lies on: a line for when it was
/// begun, one for when it was last changed, each with who did it (if that was said).
fn sheet_lines(store: &Store, here: (usize, usize, u32)) -> String {
    let Some(m) = store.dice.get(here.0).and_then(|d| d.faces.get(here.1)).map(|f| &f.meta) else { return "—".to_string() };
    let (created, modified) = WORDS.with(|w| w.borrow().clone());
    let mut lines = Vec::new();
    for (word, at, who) in [(created, m.created, &m.creator), (modified, m.modified, &m.modifier)] {
        if at > 0.0 {
            let when = host::when(at);
            let when = if when.is_empty() { day_name(host::local_day(at)) } else { when };
            let who = label(who, 60);
            lines.push(if who.is_empty() { format!("*{word} {when}*") } else { format!("*{word} {when} · {who}*") });
        }
    }
    if lines.is_empty() {
        return "—".to_string();
    }
    lines.join("\n")
}

/// From now on `creator:me` and `modifier:me` ask for this name.
pub fn set_me(name: &str) {
    ME.with(|m| *m.borrow_mut() = name.trim().to_lowercase());
}

/// From now on these names are filters (`name:arg`) and sorters (`sort:name`).
pub fn set_modules(filters: Vec<String>, sorters: Vec<String>) {
    MODULES.with(|m| *m.borrow_mut() = (filters, sorters));
}

fn kind_code(k: Kind) -> u32 {
    match k {
        Kind::Note => 0,
        Kind::Task(false) => 1,
        Kind::Task(true) => 2,
        Kind::Card => 3,
        Kind::Sheet => 4,
        Kind::Drawing => 5,
    }
}

/// One more thing a list has found: what a module's sorter makes of it, and - for
/// whoever asked for the things themselves - what it is, as JSON.
#[allow(clippy::too_many_arguments)]
fn seen(keys: &mut Vec<String>, by_key: &Option<String>, kind: Kind, id: u32, at: (usize, usize), text: &str, fact: &Fact, n: Option<f64>) {
    if let Some(name) = by_key {
        keys.push(host::module_key(name, kind_code(kind), fact.due.unwrap_or(i32::MIN), &fact.tags.join(" "), &fact.low));
    }
    COLLECT.with(|c| {
        if let Some(v) = c.borrow_mut().as_mut() {
            let mut o = format!("{{\"kind\":\"{}\",\"id\":{},\"die\":{},\"face\":{},\"text\":", ["note", "task", "done", "card", "sheet", "drawing"][kind_code(kind) as usize], id, at.0, at.1 + 1);
            crate::json::esc(text, &mut o);
            o.push_str(",\"tags\":[");
            for (i, t) in fact.tags.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                crate::json::esc(t, &mut o);
            }
            o.push_str("],\"due\":");
            match fact.due {
                Some(d) => crate::json::esc(&day_name(d), &mut o),
                None => o.push_str("null"),
            }
            o.push_str(",\"n\":");
            match n.filter(|v| v.is_finite()) {
                Some(v) => crate::json::num(v, &mut o),
                None => o.push_str("null"),
            }
            o.push('}');
            v.push(o);
        }
    });
}

/// What a filter finds, as JSON: an array of notes and - where the filter asks for
/// them - tasks and cards, each with its text, its tags, its day and its number.
pub fn things(store: &Store, filter: &str, here: (usize, usize, u32), facts: &RefCell<Facts>) -> String {
    COLLECT.with(|c| *c.borrow_mut() = Some(Vec::new()));
    let asked = if filter.contains("limit:") { filter.to_string() } else { format!("{filter} limit:5000") };
    list(store, &asked, here, facts);
    let found = COLLECT.with(|c| c.borrow_mut().take()).unwrap_or_default();
    format!("[{}]", found.join(","))
}

pub struct Filter {
    pub term: Term,
    pub limit: usize,
    /// Show what is found in full, instead of a line that links to it.
    pub embed: bool,
    /// Show a number instead: how many are found, or what their numbers add up to.
    pub calc: Option<Calc>,
    /// `sort:name` - put in order by what a module's sorter says.
    pub by_key: Option<String>,
    /// In the order of their days; and (`agenda`) each day with a line of its own.
    pub by_day: bool,
    /// `sort:created`, and (true) `sort:modified`: the sheet last begun, or last changed, first.
    pub by_stamp: Option<bool>,
    pub agenda: bool,
    /// A month, set out in weeks, and under it what is due in it: which month - so
    /// many months from this one (true), or one counted from the year 0.
    pub calendar: Option<(bool, i32)>,
}

/// One thing a list may hold, as a filter sees it.
pub struct Item<'a> {
    pub kind: Kind,
    pub die: usize,
    pub face: usize,
    /// The texts it is made of: one for a note, all its notes for a sheet.
    pub facts: &'a [Rc<Fact>],
    /// The tags that count as its own (a sheet: those given to it, not those written on it).
    pub tags: &'a [String],
    /// The tags of the sheet it lies on, in lower case.
    pub sheet_tags: &'a [String],
    /// What is known of the sheet it lies on.
    pub meta: &'a Meta,
    pub today: i32,
}

struct Parser<'a> {
    s: &'a str,
    i: usize,
    limit: usize,
    limited: bool,
    embed: bool,
    calc: Option<Calc>,
    by_day: bool,
    by_stamp: Option<bool>,
    by_key: Option<String>,
    agenda: bool,
    calendar: Option<(bool, i32)>,
}

impl<'a> Parser<'a> {
    fn blanks(&mut self) {
        while self.s[self.i..].starts_with([' ', '\t']) {
            self.i += 1;
        }
    }
    fn or(&mut self) -> Term {
        let mut alts = vec![self.and()];
        loop {
            self.blanks();
            if self.s[self.i..].starts_with('|') {
                self.i += 1;
                alts.push(self.and());
            } else {
                break;
            }
        }
        if alts.len() == 1 {
            alts.pop().unwrap_or(Term::And(Vec::new()))
        } else {
            Term::Or(alts)
        }
    }
    fn and(&mut self) -> Term {
        let mut all = Vec::new();
        loop {
            self.blanks();
            let rest = &self.s[self.i..];
            if rest.is_empty() || rest.starts_with('|') || rest.starts_with(')') {
                break;
            }
            if let Some(t) = self.term() {
                all.push(t);
            }
        }
        if all.len() == 1 {
            all.pop().unwrap_or(Term::And(Vec::new()))
        } else {
            Term::And(all)
        }
    }
    /// A word: up to the next blank, bar or bracket.
    fn word(&mut self) -> &'a str {
        let rest = &self.s[self.i..];
        let n = rest.find([' ', '\t', '|', '(', ')']).unwrap_or(rest.len());
        self.i += n.max(1).min(rest.len());
        &rest[..n.max(1).min(rest.len())]
    }
    fn term(&mut self) -> Option<Term> {
        let rest = &self.s[self.i..];
        if self.calendar.is_some() {
            // which month: `2027-03`, or so many months before or after this one (`+1`, `-2`)
            let w = rest.split([' ', '\t', ')']).next().unwrap_or("");
            let b = w.as_bytes();
            let month = if b.len() == 7 && b[4] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || c.is_ascii_digit()) {
                let (y, m): (i32, i32) = (w[..4].parse().unwrap_or(0), w[5..].parse().unwrap_or(0));
                (1..=12).contains(&m).then_some((false, y * 12 + m - 1))
            } else if b.len() > 1 && b.len() < 6 && matches!(b[0], b'+' | b'-') && b[1..].iter().all(|c| c.is_ascii_digit()) {
                w.trim_start_matches('+').parse::<i32>().ok().map(|n| (true, n))
            } else {
                None
            };
            if month.is_some() {
                self.i += w.len();
                self.calendar = month;
                return None;
            }
        }
        if let Some(r) = rest.strip_prefix('-') {
            if !r.is_empty() && !r.starts_with([' ', '\t']) {
                self.i += 1;
                return self.term().map(|t| Term::Not(Box::new(t)));
            }
        }
        if rest.starts_with('(') {
            self.i += 1;
            let t = self.or();
            self.blanks();
            if self.s[self.i..].starts_with(')') {
                self.i += 1;
            }
            return Some(t);
        }
        if let Some(r) = rest.strip_prefix('"') {
            let n = r.find('"').unwrap_or(r.len());
            self.i += 1 + n + usize::from(n < r.len());
            let t = r[..n].trim().to_lowercase();
            return if t.is_empty() { None } else { Some(Term::Text(t)) };
        }
        if let Some(r) = rest.strip_prefix("[[") {
            if let Some(n) = r.find("]]") {
                self.i += 2 + n + 2;
                let name = r[..n].split('|').next().unwrap_or("").trim().to_lowercase();
                return if name.is_empty() { None } else { Some(Term::Links(name)) };
            }
        }
        let w = self.word();
        let low = w.to_lowercase();
        if let Some(tag) = low.strip_prefix('#') {
            return if tag.is_empty() { None } else { Some(Term::Tag(tag.to_string())) };
        }
        if let Some(v) = low.strip_prefix("is:") {
            return Some(Term::Is(match v {
                "note" | "notes" => Some(Kind::Note),
                "todo" | "open" => Some(Kind::Task(false)),
                "done" => Some(Kind::Task(true)),
                "sheet" | "sheets" => Some(Kind::Sheet),
                "drawing" | "drawings" | "sketch" => Some(Kind::Drawing),
                "card" | "cards" => Some(Kind::Card),
                // any task, done or not
                _ => None,
            }));
        }
        if let Some(v) = low.strip_prefix("sheet:") {
            return match v.trim_start_matches('#') {
                "" => None,
                "here" => Some(Term::SheetHere),
                tag => Some(Term::SheetTag(tag.to_string())),
            };
        }
        if low == "die:here" {
            return Some(Term::DieHere);
        }
        if let Some(v) = low.strip_prefix("due:") {
            self.by_day = true;
            return when(v).map(Term::Due);
        }
        for (key, modified) in [("created:", false), ("modified:", true)] {
            if let Some(v) = low.strip_prefix(key) {
                return when_past(v).map(|w| Term::Stamp(modified, w));
            }
        }
        for (key, modifier) in [("creator:", false), ("modifier:", true)] {
            if let Some(v) = low.strip_prefix(key) {
                return Some(Term::Who(modifier, v.to_string()));
            }
        }
        if low == "sort:created" || low == "sort:modified" {
            self.by_stamp = Some(low == "sort:modified");
            return None;
        }
        if low == "sort:due" || low == "sort:day" {
            self.by_day = true;
            return None;
        }
        // (dealt with where the list is made: see `list`)
        if matches!(low.as_str(), "as:spots" | "as:roll" | "as:board") || (low == "sort:random" && !MODULES.with(|m| m.borrow().1.iter().any(|n| n == "random"))) {
            return None;
        }
        if let Some(v) = low.strip_prefix("limit:") {
            if let Ok(n) = v.parse::<usize>() {
                self.limit = n.max(1);
                self.limited = true;
            }
            return None;
        }
        let calc = match low.as_str() {
            "as:count" => Some(Calc::Count),
            "as:sum" => Some(Calc::Sum),
            "as:avg" | "as:mean" => Some(Calc::Avg),
            "as:min" => Some(Calc::Min),
            "as:max" => Some(Calc::Max),
            _ => None,
        };
        if calc.is_some() {
            self.calc = calc;
            return None;
        }
        if low == "as:agenda" {
            self.agenda = true;
            self.by_day = true;
            return None;
        }
        if low == "as:calendar" {
            self.by_day = true;
            return None;
        }
        match low.as_str() {
            "as:embed" | "as:embeds" | "as:transclude" | "as:transclusion" | "as:full" | "::transclude" | "::embed" => {
                self.embed = true;
                return None;
            }
            "as:links" | "as:lines" | "::link" => {
                self.embed = false;
                return None;
            }
            _ => {}
        }
        // what the modules of the notebook have made: a sorter, a filter
        if let Some(name) = low.strip_prefix("sort:") {
            if MODULES.with(|m| m.borrow().1.iter().any(|n| n == name)) {
                self.by_key = Some(name.to_string());
                return None;
            }
        }
        if let Some((name, _)) = low.split_once(':') {
            if MODULES.with(|m| m.borrow().0.iter().any(|n| n == name)) {
                // (what follows the colon is the module's to read: it stands as it is written)
                let arg = w.split_once(':').map(|x| x.1).unwrap_or("");
                return Some(Term::Module(name.to_string(), arg.to_string()));
            }
        }
        Some(Term::Text(low))
    }
}

pub fn parse(filter: &str) -> Filter {
    let calendar = filter.split_whitespace().any(|w| w.eq_ignore_ascii_case("as:calendar")).then_some((true, 0));
    let mut p = Parser { s: filter, i: 0, limit: 200, limited: false, embed: false, calc: None, by_day: false, by_stamp: None, by_key: None, agenda: false, calendar };
    let mut term = p.or();
    // (a stray closing bracket ends nothing: read on)
    while p.i < p.s.len() {
        p.i += 1;
        let more = p.or();
        term = Term::And(vec![term, more]);
    }
    // (whole notes take more room than lines: fewer of them, unless a number is asked for)
    let limit = if p.embed && !p.limited { 24 } else { p.limit };
    // (an agenda holds what has a day: the open tasks, unless something else is asked for)
    if p.agenda || p.calendar.is_some() {
        let mut asked = Vec::new();
        term.kinds(&mut asked);
        let mut all = vec![term, Term::Due(When::Any)];
        if asked.is_empty() {
            all.push(Term::Is(Some(Kind::Task(false))));
        }
        term = Term::And(all);
    }
    let calendar = p.calendar.filter(|_| p.calc.is_none());
    Filter { term, limit, embed: p.embed && p.calc.is_none() && !p.agenda && calendar.is_none(), calc: p.calc, by_key: p.by_key, by_day: p.by_day, by_stamp: p.by_stamp, agenda: p.agenda, calendar }
}

/// What stands after `due:` - `any`, `none`, `today`, `<today`, `>=+7`, `<2027-01-01`, `week`, `overdue`.
fn when(v: &str) -> Option<When> {
    match v {
        "" | "any" | "yes" => return Some(When::Any),
        "none" | "no" | "never" => return Some(When::Never),
        "week" => return Some(When::Within { rel: true, lo: Some(0), hi: Some(7) }),
        "overdue" | "late" => return Some(When::Within { rel: true, lo: None, hi: Some(-1) }),
        _ => {}
    }
    let (op, rest) = ["<=", ">=", "<", ">", "="].iter().find_map(|op| v.strip_prefix(op).map(|r| (*op, r))).unwrap_or(("=", v));
    let (rel, n) = match rest {
        "today" | "now" => (true, 0),
        "tomorrow" => (true, 1),
        "yesterday" => (true, -1),
        // (a day as it is kept - or as people write it where the reader is: 24.12.2027)
        r => match day_number(r).or_else(|| days_as_kept(&format!("@{r}"), host::date_order()).and_then(|k| day_number(k.get(1..11)?))) {
            Some(n) => (false, n),
            None => (true, r.trim_start_matches('+').parse::<i32>().ok()?),
        },
    };
    let (lo, hi) = match op {
        "<" => (None, Some(n - 1)),
        "<=" => (None, Some(n)),
        ">" => (Some(n + 1), None),
        ">=" => (Some(n), None),
        _ => (Some(n), Some(n)),
    };
    Some(When::Within { rel, lo, hi })
}

/// What stands after `created:` and `modified:` - as after `due:`, but a week, a month
/// and a year are those that have just gone by: `week`, `today`, `>=-3`, `<2026-01-01`.
fn when_past(v: &str) -> Option<When> {
    let back = |n: i32| Some(When::Within { rel: true, lo: Some(-n), hi: Some(0) });
    match v {
        "week" => back(7),
        "month" => back(31),
        "year" => back(366),
        _ => when(v),
    }
}

impl Term {
    /// The kinds of thing this filter asks for by name.
    fn kinds(&self, out: &mut Vec<Option<Kind>>) {
        match self {
            Term::Is(k) => out.push(*k),
            Term::Not(t) => t.kinds(out),
            Term::And(v) | Term::Or(v) => v.iter().for_each(|t| t.kinds(out)),
            _ => {}
        }
    }

    /// Does the filter ask - and not deny - for something of the kind `of` names?
    fn asks(&self, of: &dyn Fn(&Term) -> bool) -> bool {
        match self {
            Term::Not(_) => false,
            Term::And(v) | Term::Or(v) => v.iter().any(|t| t.asks(of)),
            t => of(t),
        }
    }

    /// … and is one of those things true of this one? (What a list finds when no kind is
    /// named has to be spoken of itself: see `list`.)
    fn says(&self, it: &Item, here: (usize, usize), of: &dyn Fn(&Term) -> bool) -> bool {
        match self {
            Term::Not(_) => false,
            Term::And(v) | Term::Or(v) => v.iter().any(|t| t.says(it, here, of)),
            t => of(t) && t.lets(it, here, true),
        }
    }

    pub fn lets(&self, it: &Item, here: (usize, usize), plain: bool) -> bool {
        match self {
            Term::Tag(t) => it.tags.iter().any(|x| x == t),
            Term::Links(n) => it.facts.iter().any(|f| f.links.iter().any(|x| x == n)),
            Term::Text(t) => it.facts.iter().any(|f| f.low.contains(t.as_str())),
            Term::Is(None) => matches!(it.kind, Kind::Task(_)),
            Term::Is(Some(k)) => it.kind == *k,
            Term::SheetHere => (it.die, it.face) == here,
            Term::DieHere => it.die == here.0,
            Term::SheetTag(t) => it.sheet_tags.iter().any(|x| x == t),
            Term::Due(w) => match *w {
                When::Any => it.facts.iter().any(|f| f.due.is_some()),
                When::Never => it.facts.iter().all(|f| f.due.is_none()),
                When::Within { rel, lo, hi } => {
                    let base = if rel { it.today } else { 0 };
                    let task = matches!(it.kind, Kind::Task(_));
                    it.facts.iter().filter_map(|f| f.day(task, it.today)).any(|d| lo.is_none_or(|l| d >= base + l) && hi.is_none_or(|h| d <= base + h))
                }
            },
            Term::Stamp(modified, w) => {
                let at = if *modified { it.meta.modified } else { it.meta.created };
                match *w {
                    When::Any => at > 0.0,
                    When::Never => at <= 0.0,
                    When::Within { rel, lo, hi } => {
                        at > 0.0 && {
                            let (d, base) = (host::local_day(at), if rel { it.today } else { 0 });
                            lo.is_none_or(|l| d >= base + l) && hi.is_none_or(|h| d <= base + h)
                        }
                    }
                }
            }
            Term::Who(modifier, name) => {
                let who = if *modifier { &it.meta.modifier } else { &it.meta.creator }.to_lowercase();
                match name.as_str() {
                    "" | "any" => !who.is_empty(),
                    "none" => who.is_empty(),
                    "me" => ME.with(|m| !m.borrow().is_empty() && *m.borrow() == who),
                    n => who.contains(n),
                }
            }
            Term::Module(name, arg) => it.facts.iter().any(|f| host::module_test(name, arg, kind_code(it.kind), f.due.unwrap_or(i32::MIN), &f.tags.join(" "), &f.low) == 1),
            Term::Not(t) => !t.lets(it, here, plain),
            Term::And(v) => v.iter().all(|t| t.lets(it, here, plain)),
            Term::Or(v) => v.iter().any(|t| t.lets(it, here, plain)),
        }
    }
}

/// What a link's label may hold: nothing that would end the link early.
fn label(s: &str, most: usize) -> String {
    let mut t: String = s.chars().filter(|c| !matches!(c, '[' | ']' | '|' | '`' | '*' | '=' | '~' | '\n')).collect();
    t = t.trim().trim_start_matches('#').trim().to_string();
    if t.chars().count() > most {
        t = t.chars().take(most).collect::<String>() + "…";
    }
    // Among words written from the right, the parts of a day would change places
    // (2030-01-05 read as 05-01-2030): a mark that is not seen holds them in order.
    if t.contains('@') && t.chars().any(|c| matches!(c as u32, 0x590..=0x8FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC)) {
        let mut held = String::with_capacity(t.len() + 6);
        for (i, c) in t.char_indices() {
            held.push(c);
            if c == '@' && t.get(i + 1..i + 11).and_then(day_number).is_some() {
                held.push('\u{200E}');
            }
        }
        t = held;
    }
    if t.is_empty() {
        "—".to_string()
    } else {
        t
    }
}

/// The tags (written with #) and all the names linked to, in a piece of note text.
/// Does a note carry this tag?
pub fn carries_tag(text: &str, tag: &str) -> bool {
    tags_and_links(text).0.iter().any(|t| t.eq_ignore_ascii_case(tag))
}

fn tags_and_links(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut tags, mut links) = (Vec::new(), Vec::new());
    for l in mark::scan(text).links {
        let name = l.name.trim().to_lowercase();
        if text.as_bytes().get(l.s as usize) == Some(&b'#') && !tags.contains(&name) {
            tags.push(name.clone());
        }
        if !links.contains(&name) {
            links.push(name);
        }
    }
    (tags, links)
}

/// The lines of a list, as text the notebook can lay out: every line a link.
/// `here` is where the list itself stands (die, sheet, note): it does not list itself.
/// What `{{roll: filter}}` shows: a link that, followed, lands on one of the things the
/// filter finds - whichever the die says. (The filter is the link's name: bars and
/// brackets in it are written with signs that mean nothing to a link.)
pub fn roll_link(filter: &str) -> String {
    let name: String = filter.chars().map(|c| match c { '|' => '¦', '[' => '⟦', ']' => '⟧', c => c }).collect();
    let shown: String = filter.chars().filter(|c| !matches!(c, '[' | ']' | '`' | '\n')).map(|c| if c == '|' { '¦' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    if filter.trim().is_empty() { "[[⚄|🎲]]".to_string() } else { format!("[[⚄{}|🎲 {}]]", name.trim(), shown) }
}
/// The filter a link made by `roll_link` stands for.
pub fn rolled_filter(name: &str) -> Option<String> {
    name.strip_prefix('⚄').map(|f| f.chars().map(|c| match c { '¦' => '|', '⟦' => '[', '⟧' => ']', c => c }).collect())
}

/// The columns a board is asked for - its plain words, each a tag - and the filter that
/// narrows what stands in them (everything else).
pub fn board_columns(filter: &str) -> (Vec<String>, String) {
    let (mut cols, mut rest): (Vec<String>, Vec<&str>) = (Vec::new(), Vec::new());
    for w in filter.split_whitespace() {
        let plain = w.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/'));
        if plain && cols.len() < 8 {
            if !cols.contains(&w.to_lowercase()) {
                cols.push(w.to_lowercase());
            }
        } else if !w.eq_ignore_ascii_case("as:board") {
            rest.push(w);
        }
    }
    (cols, rest.join(" "))
}

/// Where a tag stands in a text (from byte `from` on, and before `to`), written with its
/// hash, whatever the case of its letters - and not as the beginning of a longer one.
pub fn tag_at(text: &str, tag: &str, from: usize, to: usize) -> Option<(usize, usize)> {
    let low = text.to_lowercase();
    // (lower case may be longer or shorter than what is written: then the place is not to be trusted)
    if low.len() != text.len() {
        return None;
    }
    let want = format!("#{}", tag.to_lowercase());
    let mut at = from;
    while let Some(i) = low.get(at..to.min(low.len()))?.find(&want) {
        let (s, e) = (at + i, at + i + want.len());
        let goes_on = low[e..].chars().next().is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/'));
        let begins = s == 0 || !low[..s].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '#' || c == '&');
        if !goes_on && begins {
            return Some((s, e));
        }
        at = e;
    }
    None
}

/// `{{board: todo doing done}}`: a column for each tag, and in it what carries the tag -
/// tasks, unless the filter says otherwise. As a table: each thing a link to where it
/// is written, with a link at either side that moves it to the column next door
/// (their names begin with ⇄ and say what, from where, to where: see `App::follow`).
fn board(store: &Store, filter: &str, here: (usize, usize, u32), facts: &RefCell<Facts>) -> String {
    let (cols, rest) = board_columns(filter);
    if cols.is_empty() {
        return "—".to_string();
    }
    let kinds = if rest.to_lowercase().split_whitespace().any(|w| w.trim_start_matches(['-', '(']).starts_with("is:")) { "" } else { "is:task" };
    let cards: Vec<Vec<(String, String)>> = cols
        .iter()
        .map(|c| {
            let found = list(store, &format!("{rest} {kinds} #{c} as:spots limit:60"), here, facts);
            found
                .lines()
                .filter_map(|l| {
                    let (name, shown) = l.strip_prefix("[[")?.strip_suffix("]]")?.split_once('|')?;
                    // (the tag of the column need not be said again on every card)
                    let mut shown = shown.to_string();
                    // (nor the tags the board itself asks for: every card has them)
                    for tag in std::iter::once(c.as_str()).chain(rest.split_whitespace().filter_map(|w| w.strip_prefix('#'))) {
                        while let Some((s, e)) = tag_at(&shown, tag, 0, shown.len()) {
                            shown.replace_range(s..e, "");
                        }
                    }
                    Some((name.to_string(), shown.split_whitespace().collect::<Vec<_>>().join(" ")))
                })
                .collect()
        })
        .collect();
    let mut out = format!("| {} |\n|{}", cols.iter().zip(&cards).map(|(c, k)| if k.is_empty() { c.clone() } else { format!("{c} · {}", k.len()) }).collect::<Vec<_>>().join(" | "), "---|".repeat(cols.len()));
    for row in 0..cards.iter().map(|c| c.len()).max().unwrap_or(0) {
        out.push_str("\n|");
        for (ci, col) in cards.iter().enumerate() {
            match col.get(row) {
                Some((name, shown)) => {
                    let to = |k: Option<usize>, sign: &str| k.filter(|k| *k < cols.len()).map(|k| format!("[[⇄{name} {} {}|{sign}]]", cols[ci], cols[k]));
                    // The arrows stand where they point: the one on the left leads to the column on
                    // the left. A card that reads the other way than its table has its ends changed
                    // over (and its signs are turned round by whoever draws them): so have its arrows.
                    let across = mark::reads_rtl(shown).unwrap_or(false) != mark::reads_rtl(&cols[0]).unwrap_or(false);
                    let (first, last) = if across { (Some(ci + 1), ci.checked_sub(1)) } else { (ci.checked_sub(1), Some(ci + 1)) };
                    let back = to(first, "«").map(|l| l + " ").unwrap_or_default();
                    let on = to(last, "»").map(|l| " ".to_string() + &l).unwrap_or_default();
                    out.push_str(&format!(" {back}[[{name}|{shown}]]{on} |"));
                }
                None => out.push_str(" |"),
            }
        }
    }
    out
}

pub fn list(store: &Store, filter: &str, here: (usize, usize, u32), facts: &RefCell<Facts>) -> String {
    let said = |w: &str| filter.split_whitespace().any(|x| x.eq_ignore_ascii_case(w));
    if said("as:roll") {
        return roll_link(&filter.split_whitespace().filter(|w| !w.eq_ignore_ascii_case("as:roll")).collect::<Vec<_>>().join(" "));
    }
    if said("as:board") {
        return board(store, filter, here, facts);
    }
    if said("as:sheet") {
        return sheet_lines(store, here);
    }
    // (in an order that is another one every day; and each task with the place of its line)
    let shuffle = said("sort:random") && !MODULES.with(|m| m.borrow().1.iter().any(|n| n == "random"));
    let spots = said("as:spots");
    let f = parse(filter);
    let mut asked = Vec::new();
    f.term.kinds(&mut asked);
    let plain = asked.is_empty();
    let wants = |k: Kind| -> bool {
        match k {
            Kind::Note => true,
            Kind::Task(_) => asked.iter().any(|a| matches!(a, None | Some(Kind::Task(_)))),
            other => asked.contains(&Some(other)),
        }
    };
    let spot = (here.0, here.1);
    let mut facts = facts.borrow_mut();
    facts.sync(store);
    let laid = &facts.laid;
    // With no `is:` at all a list holds notes - and sheets too, each for what is its own:
    // a sheet is found where the filter asks for something a sheet carries itself (the tags
    // given to it, when it was begun or changed, and by whom) and that is true of it; and a
    // note is not found merely for the sheet it lies on - `creator:ada` finds Ada's sheets,
    // not every note on them (`is:note creator:ada` finds those). Whoever asks for notes as
    // such (a module: `things`) is given notes, as ever.
    let free = plain && COLLECT.with(|c| c.borrow().is_none());
    let of_sheet = |t: &Term| matches!(t, Term::Tag(_) | Term::Stamp(..) | Term::Who(..));
    let kept_by_sheet = |t: &Term| matches!(t, Term::Stamp(..) | Term::Who(..));
    let of_note = |t: &Term| !matches!(t, Term::Stamp(..) | Term::Who(..) | Term::Is(_));
    let sheets_only_where_said = free && f.term.asks(&kept_by_sheet);
    let (sheets, tasks, drawings, cards) = (wants(Kind::Sheet) || free, wants(Kind::Task(false)), wants(Kind::Drawing), wants(Kind::Card));
    // (the day that counts, the number, the line - and how the day comes round again, from which day on)
    let mut out: Vec<(Option<i32>, Option<f64>, String, Option<(i32, Every)>)> = Vec::new();
    let today = facts.today;
    let again = |k: &Fact| k.due.zip(k.every);
    // (what is put in order, or added up, has to be found whole first)
    let whole = f.by_day || f.by_stamp.is_some() || f.by_key.is_some() || f.calc.is_some() || f.calendar.is_some() || shuffle;
    let mut keys: Vec<String> = Vec::new();
    let by_key = &f.by_key;
    // (for every line, when its sheet was begun or changed - if the list is put in that order)
    let (mut times, mut time): (Vec<f64>, f64) = (Vec::new(), 0.0);
    'all: for (di, d) in store.dice.iter().enumerate() {
        for (fi, face) in d.faces.iter().enumerate() {
            let sheet_tags = facts.sheets[di][fi].as_slice();
            let meta = &face.meta;
            if let Some(modified) = f.by_stamp {
                times.resize(out.len(), time);
                time = if modified { meta.modified } else { meta.created };
            }
            if sheets && !face.is_empty() {
                let it = Item { kind: Kind::Sheet, die: di, face: fi, facts: &laid[di][fi], tags: sheet_tags, sheet_tags, meta, today };
                if f.term.lets(&it, spot, plain) && (!free || f.term.says(&it, spot, &of_sheet)) {
                    let head = face.blocks.iter().find(|b| b.text.starts_with('#')).or(face.blocks.first());
                    let mut name = head.map(|b| label(b.text.lines().next().unwrap_or(""), 60)).unwrap_or_else(|| "—".to_string());
                    // (a sheet without a heading is known by its tags)
                    if !face.title.is_empty() {
                        // (one that was given a title is called by it)
                        name = label(&face.title, 60);
                    } else if !head.map(|b| b.text.starts_with('#')).unwrap_or(false) {
                        for t in face.tags.split_whitespace() {
                            name.push_str(&format!(" · {}", label(t, 30)));
                        }
                    }
                    let mut row = match head {
                        Some(b) => format!("[[^b{}|▢ {name}]]", b.id),
                        None => format!("▢ {name}"),
                    };
                    if f.embed {
                        // the sheet itself: everything that is written on it
                        for b in face.blocks.iter().filter(|b| (di, fi, b.id) != here) {
                            row.push_str(&format!("\n![[^b{}]]", b.id));
                        }
                    }
                    if by_key.is_some() {
                        keys.push(String::new());
                    }
                    out.push((laid[di][fi].iter().filter_map(|x| x.due).min(), None, row, None));
                }
            }
            for (b, known) in face.blocks.iter().zip(&laid[di][fi]) {
                // (a note is not in its own list, but its tasks and cards are; and what
                // stands in a template is nobody's task yet)
                let own = (di, fi, b.id) == here;
                let pattern = known.tags.iter().any(|t| t.starts_with("template/"));
                let one = std::slice::from_ref(known);
                let it = Item { kind: Kind::Note, die: di, face: fi, facts: one, tags: &known.tags, sheet_tags, meta, today };
                // (with no `is:` at all, a list holds notes; with one, a note has to be let in like anything else)
                if !own && f.term.lets(&it, spot, plain) && (!sheets_only_where_said || f.term.says(&it, spot, &of_note)) {
                    let row = if f.embed {
                        format!("![[^b{}]]", b.id)
                    } else {
                        format!("[[^b{}|{}]]", b.id, label(b.text.lines().find(|l| !l.trim().is_empty()).unwrap_or(""), 72))
                    };
                    let n = if f.calc.is_some() || COLLECT.with(|c| c.borrow().is_some()) { last_number(&b.text) } else { None };
                    seen(&mut keys, by_key, Kind::Note, b.id, (di, fi), &b.text, known, n);
                    out.push((known.day(false, today), n, row, again(known)));
                }
                if cards && !pattern && b.text.contains("::") {
                    for (line, q, _) in card_lines(&b.text) {
                        let q = card_words(&q);
                        let q = q.lines().next().unwrap_or("");
                        let one = [Rc::new(fact_of(line))];
                        let it = Item { kind: Kind::Card, die: di, face: fi, facts: &one, tags: &one[0].tags, sheet_tags, meta, today };
                        if f.term.lets(&it, spot, plain) {
                            seen(&mut keys, by_key, Kind::Card, b.id, (di, fi), line, &one[0], None);
                            out.push((one[0].day(false, today), None, format!("[[^b{}|◇ {}]]", b.id, label(q, 72)), again(&one[0])));
                        }
                    }
                }
                if tasks && !pattern {
                    // (a task written out in a block of code is an example, nobody's task)
                    let mut fence = false;
                    for line in b.text.lines() {
                        let done = match mark::classify(line, fence).kind {
                            mark::LineKind::Task(done) => done,
                            mark::LineKind::Fence => {
                                fence = !fence;
                                continue;
                            }
                            _ => continue,
                        };
                        let one = [Rc::new(fact_of(line))];
                        let it = Item { kind: Kind::Task(done), die: di, face: fi, facts: &one, tags: &one[0].tags, sheet_tags, meta, today };
                        if f.term.lets(&it, spot, plain) {
                            let words = line.trim_start().get(6..).unwrap_or("");
                            seen(&mut keys, by_key, Kind::Task(done), b.id, (di, fi), words, &one[0], last_number(words));
                            let at = if spots { format!(".{}", line.as_ptr() as usize - b.text.as_ptr() as usize) } else { String::new() };
                            out.push((one[0].due, last_number(words), format!("[[^b{}{at}|{} {}]]", b.id, if done { "☑" } else { "☐" }, label(words, 72)), again(&one[0]).filter(|_| !done)));
                        }
                    }
                }
            }
            if drawings {
                for (g, sk) in store.sketches.iter().filter(|(_, sk)| !sk.name.trim().is_empty()) {
                    if !face.strokes.iter().any(|s| s.g == *g) {
                        continue;
                    }
                    let links: Vec<String> = sk.links.iter().map(|l| l.trim().to_lowercase()).collect();
                    let one = [Rc::new(Fact { low: sk.name.to_lowercase(), tags: Vec::new(), links, due: None, every: None })];
                    let it = Item { kind: Kind::Drawing, die: di, face: fi, facts: &one, tags: &[], sheet_tags, meta, today };
                    if f.term.lets(&it, spot, plain) {
                        if by_key.is_some() {
                            keys.push(String::new());
                        }
                        out.push((None, None, if f.embed { format!("![[^s{g}]]") } else { format!("[[^s{g}|✎ {}]]", label(&sk.name, 60)) }, None));
                    }
                }
            }
            if (!whole && out.len() >= f.limit) || out.len() >= 20_000 {
                break 'all;
            }
        }
    }
    if let Some(c) = f.calc {
        let vals: Vec<f64> = out.iter().filter_map(|r| r.1).collect();
        return match c {
            Calc::Count => show_number(out.len() as f64),
            _ if vals.is_empty() => "—".to_string(),
            Calc::Sum => show_number(vals.iter().sum()),
            Calc::Avg => show_number(vals.iter().sum::<f64>() / vals.len() as f64),
            Calc::Min => show_number(vals.iter().cloned().fold(f64::INFINITY, f64::min)),
            Calc::Max => show_number(vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max)),
        };
    }
    if let Some((rel, n)) = f.calendar {
        // a month set out in weeks: the days on which something is due are marked,
        // and under it stands what is due, day by day
        let now = day_name(today);
        let this = now.get(0..4).and_then(|y| y.parse::<i32>().ok()).unwrap_or(1970) * 12 + now.get(5..7).and_then(|m| m.parse::<i32>().ok()).unwrap_or(1) - 1;
        let month = if rel { this + n } else { n };
        let (first, days) = month_days(month);
        let mut on: Vec<Vec<usize>> = vec![Vec::new(); days as usize];
        let mut marked = vec![false; days as usize];
        for (i, r) in out.iter().enumerate() {
            match r.3 {
                // (what comes round again marks every day it does, and is listed on the first)
                Some((from, e)) => {
                    let mut d = next_from(from, e, first);
                    let mut listed = false;
                    while d < first + days {
                        marked[(d - first) as usize] = true;
                        if !listed {
                            on[(d - first) as usize].push(i);
                            listed = true;
                        }
                        d = next_from(from, e, d + 1);
                    }
                }
                None => {
                    if let Some(d) = r.0.filter(|d| (first..first + days).contains(d)) {
                        marked[(d - first) as usize] = true;
                        on[(d - first) as usize].push(i);
                    }
                }
            }
        }
        let (starts, names) = host::weekdays();
        let (y, m) = (month.div_euclid(12), month.rem_euclid(12) + 1);
        let mut lines = vec![format!("**{}**", host::month_title(y, m))];
        lines.push(format!("| {} |", (0..7).map(|i| names[(starts + i) % 7].replace('|', "")).collect::<Vec<_>>().join(" | ")));
        lines.push("|---|---|---|---|---|---|---|".to_string());
        // (1970-01-01 was a Thursday)
        let lead = ((first + 3).rem_euclid(7) - starts as i32).rem_euclid(7);
        let mut cells: Vec<String> = vec![String::new(); lead as usize];
        for d in 0..days {
            let n = (d + 1).to_string();
            let n = if marked[d as usize] { format!("=={n}==") } else { n };
            cells.push(if first + d == today { format!("**{n}**") } else { n });
        }
        for week in cells.chunks(7) {
            let mut row: Vec<&str> = week.iter().map(|c| c.as_str()).collect();
            row.resize(7, "");
            lines.push(format!("| {} |", row.join(" | ")));
        }
        let mut shown = 0;
        for (d, rows) in on.iter().enumerate().filter(|x| !x.1.is_empty()) {
            if shown >= f.limit {
                break;
            }
            let day = first + d as i32;
            lines.push(format!("**{}**{}", day_name(day), if day == today { " ●" } else { "" }));
            for &i in rows {
                lines.push(out[i].2.clone());
                shown += 1;
            }
        }
        return lines.join("\n");
    }
    if f.by_day {
        // (what has no day comes last; the rest keeps the order it lies in)
        out.sort_by_key(|r| r.0.unwrap_or(i32::MAX));
    }
    times.resize(out.len(), time);
    if f.by_stamp.is_some() && !f.by_day {
        // the latest first; what nothing is known of comes last, in the order it lies in
        let mut order: Vec<usize> = (0..out.len()).collect();
        order.sort_by(|&a, &b| times[b].partial_cmp(&times[a]).unwrap_or(std::cmp::Ordering::Equal));
        COLLECT.with(|c| {
            if let Some(v) = c.borrow_mut().as_mut().filter(|v| v.len() == order.len()) {
                let mut taken: Vec<Option<String>> = std::mem::take(v).into_iter().map(Some).collect();
                *v = order.iter().filter_map(|&i| taken[i].take()).collect();
            }
        });
        let mut taken: Vec<Option<_>> = out.into_iter().map(Some).collect();
        out = order.into_iter().filter_map(|i| taken[i].take()).collect();
    }
    if shuffle {
        // as the die falls - and it falls anew every day, not every time the list is looked at
        let cast = |s: &str| {
            let mut x: u32 = 2166136261 ^ (today as u32).wrapping_mul(2654435761);
            for b in s.bytes() {
                x = (x ^ b as u32).wrapping_mul(16777619);
            }
            x ^ (x >> 15)
        };
        out.sort_by_key(|r| cast(&r.2));
    }
    if by_key.is_some() && keys.len() == out.len() {
        // by what the module's sorter says: numbers by their size, words by their letters
        let num = |s: &str| s.parse::<f64>().ok();
        let mut order: Vec<usize> = (0..out.len()).collect();
        order.sort_by(|&a, &b| match (num(&keys[a]), num(&keys[b])) {
            (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
            _ => keys[a].cmp(&keys[b]),
        });
        // (whoever asked for the things themselves has them in that order too)
        COLLECT.with(|c| {
            if let Some(v) = c.borrow_mut().as_mut().filter(|v| v.len() == order.len()) {
                let mut taken: Vec<Option<String>> = std::mem::take(v).into_iter().map(Some).collect();
                *v = order.iter().filter_map(|&i| taken[i].take()).collect();
            }
        });
        let mut taken: Vec<Option<_>> = out.into_iter().map(Some).collect();
        out = order.into_iter().filter_map(|i| taken[i].take()).collect();
    }
    out.truncate(f.limit);
    if out.is_empty() {
        return "—".to_string();
    }
    let mut lines: Vec<String> = Vec::with_capacity(out.len() + 8);
    let mut day = None;
    for (due, _, row, _) in out {
        if f.agenda && due != day {
            // every day with a line of its own: what is overdue is marked, and so is today
            if let Some(d) = due {
                let mark = if d < today { " ‼" } else if d == today { " ●" } else { "" };
                lines.push(format!("**{}**{}", day_name(d), mark));
            }
            day = due;
        }
        lines.push(row);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_notes_begin_from_templates() {
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Daily template #template/day\n\n## Plan for {{title}}\n- [ ] \n\n## Notes");
        s.add_block(0, 0, 0.1, 0.5, 0.3, 0.02, "# Meetings\n#template/meeting\nWith: \nOn {{date}}");
        assert_eq!(template_for(&s, "2026-12-03", "2026-12-03").as_deref(), Some("## Plan for 2026-12-03\n- [ ] \n\n## Notes"));
        assert_eq!(template_for(&s, "Meeting with Ada", "2026-12-03").as_deref(), Some("With: \nOn 2026-12-03"));
        assert_eq!(template_for(&s, "Shopping", "2026-12-03"), None);
    }

    #[test]
    fn a_list_holds_the_tasks_of_its_own_note_but_not_those_of_a_template() {
        let mut s = Store::new();
        let own = s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Week\n- [ ] rent @2030-01-05\n- [x] done @2030-01-02\n```\n- [ ] shown, not owed\n```\n{{agenda}}");
        s.add_block(0, 0, 0.5, 0.1, 0.3, 0.02, "# Plan #template/day\n- [ ] \n- q :: a");
        let facts = RefCell::new(Facts::new());
        let agenda = list(&s, "as:agenda", (0, 0, own), &facts);
        assert!(agenda.contains("rent") && !agenda.contains("done"), "{agenda}");
        assert_eq!(list(&s, "is:todo as:count", (0, 0, own), &facts), "1");
        assert_eq!(list(&s, "is:card as:count", (0, 0, own), &facts), "0");
        assert!(cards(&s).is_empty());
        // (a day among words written from the right is held in order)
        assert_eq!(label("ادفع @2030-01-05", 72), "ادفع @\u{200E}2030-01-05");
        assert_eq!(label("pay @2030-01-05", 72), "pay @2030-01-05");
        // (a card shown as code is none)
        assert_eq!(card_line("A line `question :: answer` is a card"), None);
        assert_eq!(card_line("- `a` :: b"), Some(("`a`", "b")));
        // (the note itself is not in its own list)
        assert_eq!(list(&s, "week", (0, 0, own), &facts), "—");
    }

    #[test]
    fn cards_come_back_at_longer_and_longer_intervals() {
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# French\n- le chien :: the **dog**\n- le [[chat|chat]] :: the cat\n```\nnot :: a card\n```\nplain line");
        let c = cards(&s);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].q.as_str(), c[0].a.as_str(), c[1].q.as_str()), ("le chien", "the dog", "le chat"));
        assert_ne!(c[0].key, c[1].key);
        let facts = RefCell::new(Facts::new());
        assert_eq!(list(&s, "is:card as:count", (9, 9, 0), &facts), "2");
        // cards of several lines: an answer under a line that ends in the sign, and a question
        // and an answer around a line that is the sign and no more - each down to an empty line
        let mut m = Store::new();
        m.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Birds\n\nWhich bird is this?\n![a bird](bird.png)\n::\nA **robin**.\nIt sings at night.\n\n- the capital of France ::\nParis\non the Seine\n\none :: line\nalone ::\n\n::\nno question\n```\ncode ::\nnot a card\n```");
        let c = cards(&m);
        assert_eq!(c.len(), 3, "{c:?}");
        assert_eq!((c[0].q_src.as_str(), c[0].a_src.as_str(), c[0].a.as_str()), ("Which bird is this?\n![a bird](bird.png)", "A **robin**.\nIt sings at night.", "A robin.\nIt sings at night."));
        assert_eq!((c[1].q.as_str(), c[1].a.as_str(), c[2].q.as_str(), c[2].a.as_str()), ("the capital of France", "Paris\non the Seine", "one", "line"));
        assert_eq!(list(&m, "is:card as:count", (9, 9, 0), &facts), "3");
        // (laid out, what is not writing stands on a line of its own)
        assert_eq!(card_side("this bird ![a robin|120](b.png) sings ![[Song]] so"), "this bird\n![|120](b.png)\nsings\n![[Song]]\nso");
        assert_eq!(card_side("![a](b.png)"), "![](b.png)");
        // (in plain words a picture is what it is called, and a note shown in place its name)
        assert_eq!(card_words("Which bird?\n![a robin|120](b.png)\nsee ![[Song]] and <iframe src=\"x\"></iframe>"), "Which bird?\na robin\nsee Song and");
        assert_eq!(c[0].q, "Which bird is this?\na bird");
        assert_eq!(card_side("a ![ half and <iframe src=\"x\"></iframe>"), "a ![ half and\n<iframe src=\"x\"></iframe>");
        // good, good, good: tomorrow, then days apart that grow; again: today, and harder
        let a = reschedule(None, 3, 100);
        let b = reschedule(Some(a), 3, a[0]);
        let c3 = reschedule(Some(b), 3, b[0]);
        assert_eq!((a[0], a[1]), (101, 1));
        assert!(b[1] > a[1] && c3[1] > b[1], "{a:?} {b:?} {c3:?}");
        let again = reschedule(Some(c3), 1, c3[0]);
        assert_eq!((again[0], again[1]), (c3[0], 0));
        assert!(again[2] < c3[2]);
        assert_eq!(reschedule(None, 4, 100)[0], 104);
        // the schedule is kept with the notebook
        s.cards.insert(c[0].key.clone(), a);
        s.recent = vec![1];
        let cam = crate::model::CamState { base: 0, q: crate::geom::Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        let j = s.to_json(&cam, "x");
        let (t, _) = Store::from_json(&crate::json::parse(&j).unwrap()).unwrap();
        assert_eq!(t.cards.get(&c[0].key), Some(&a));
        assert_eq!(t.recent, vec![1]);
    }

    #[test]
    fn days_are_kept_one_way() {
        let k = |s: &str, o: &[u8; 3]| days_as_kept(s, *o);
        assert_eq!(k("- [ ] tree @24.12.2027 early", b"dmy").as_deref(), Some("- [ ] tree @2027-12-24 early"));
        assert_eq!(k("@1.3.2027+1w and @2027-03-01", b"dmy").as_deref(), Some("@2027-03-01+1w and @2027-03-01"));
        assert_eq!(k("x @12/24/2027.", b"mdy").as_deref(), Some("x @2027-12-24."));
        assert_eq!(k("x @24/12/2027", b"dmy").as_deref(), Some("x @2027-12-24"));
        assert_eq!(k("x @24-12-2027", b"ymd").as_deref(), Some("x @2027-12-24"));
        assert_eq!(k("x @2027/3/1 @2027.12.24", b"ymd").as_deref(), Some("x @2027-03-01 @2027-12-24"));
        assert_eq!(k("会议 @2027年3月1日", b"ymd").as_deref(), Some("会议 @2027-03-01"));
        assert_eq!(k("모임 @2027년3월1일+1m", b"ymd").as_deref(), Some("모임 @2027-03-01+1m"));
        // what is kept already, what is no day, and what is no date at all
        for s in ["x @2027-03-01", "x @31.2.2027", "x @13/13/2027", "mail a@24.12.2027", "v @1.2.3", "@24.12.20271", "@24.12.2027x", "@2027/03-01"] {
            assert_eq!(k(s, b"dmy"), None, "{s}");
        }
        // (where nobody can be asked, a day is shown as it is kept)
        assert_eq!(crate::mark::show_dates("due 2027-03-01, not v2027-03-01 or 2027-03-011"), Some("due 2027-03-01, not v2027-03-01 or 2027-03-011".to_string()));
        assert_eq!(crate::mark::show_dates("no day here"), None);
    }

    #[test]
    fn days_come_round_again() {
        let d = |s: &str| day_number(s).unwrap();
        assert_eq!(dated("water @2027-03-01+1w now"), Some((7, d("2027-03-01"), Some((1, b'w')), 13)));
        assert_eq!(dated("x @2027-03-01+10d."), Some((3, d("2027-03-01"), Some((10, b'd')), 14)));
        assert_eq!(dated("x @2027-03-01+y"), Some((3, d("2027-03-01"), Some((1, b'y')), 12)));
        // (a sum is no rhythm)
        assert_eq!(dated("x @2027-03-01+2"), Some((3, d("2027-03-01"), None, 10)));
        assert_eq!(dated("x @2027-03-01+1week").unwrap().2, None);
        assert_eq!(day_name(step(d("2027-01-31"), (1, b'm'), 1)), "2027-02-28");
        assert_eq!(day_name(step(d("2028-02-29"), (1, b'y'), 1)), "2029-02-28");
        assert_eq!(day_name(step(d("2027-11-15"), (2, b'm'), 1)), "2028-01-15");
        assert_eq!(day_name(next_from(d("2027-03-01"), (1, b'w'), d("2027-03-09"))), "2027-03-15");
        assert_eq!(day_name(next_from(d("2027-03-01"), (1, b'w'), d("2027-03-15"))), "2027-03-15");
        assert_eq!(day_name(next_from(d("1990-05-17"), (1, b'y'), d("2027-03-01"))), "2027-05-17");
        assert_eq!(day_name(next_from(d("2027-03-01"), (3, b'd'), d("2020-01-01"))), "2027-03-01");
        // a task is due on its day until it is ticked off; a note the next time its day comes
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Ada\nborn @1815-12-10+1y");
        s.add_block(0, 0, 0.1, 0.4, 0.3, 0.02, "- [ ] water @2026-11-01+1w\n- [ ] once @2026-12-24");
        let facts = RefCell::new(Facts::new());
        facts.borrow_mut().today = d("2026-12-02");
        let got = |f: &str| list(&s, f, (0, 5, 0), &facts);
        assert!(got("due:<today is:todo").contains("water") && !got("due:<today is:todo").contains("once"));
        assert_eq!(got("ada is:note due:<=+10"), "[[^b1|Ada]]");
        assert_eq!(got("is:note due:<today"), "—");
        // the month: every Sunday the water is marked, and listed once; the note is let in when asked for
        let cal = got("2026-12 as:calendar");
        let lines: Vec<&str> = cal.lines().collect();
        assert_eq!(lines[0], "**2026-12**");
        assert_eq!(lines[1], "| Mo | Tu | We | Th | Fr | Sa | Su |");
        assert_eq!(lines[3], "|  | 1 | **2** | 3 | 4 | 5 | ==6== |");
        assert_eq!(lines[6], "| 21 | 22 | 23 | ==24== | 25 | 26 | ==27== |");
        assert_eq!(lines[7], "| 28 | 29 | 30 | 31 |  |  |  |");
        assert_eq!(&lines[8..], ["**2026-12-06**", "[[^b2|☐ water @2026-11-01+1w]]", "**2026-12-24**", "[[^b2|☐ once @2026-12-24]]"]);
        assert!(got("+1 as:calendar").starts_with("**2027-01**") && got("-12 as:calendar").starts_with("**2025-12**"));
        assert!(got("is:note 2026-12 as:calendar").contains("| 7 | 8 | 9 | ==10== |"));
        assert_eq!(crate::mark::classify("{{calendar: +1 #work}}", false).kind, crate::mark::LineKind::List("+1 #work as:calendar".into()));
    }

    #[test]
    fn days_and_numbers() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2026-12-03"), Some(20790));
        assert_eq!(day_name(20790), "2026-12-03");
        assert_eq!(day_name(day_number("2024-02-29").unwrap() + 1), "2024-03-01");
        assert_eq!(day_number("2026-13-01"), None);
        assert_eq!(due_of("call Anna @2026-12-10 early", &[]), Some(20797));
        assert_eq!(due_of("mail a@2026-12-10", &[]), None);
        assert_eq!(due_of("see [[2026-12-10]]", &["2026-12-10".into()]), Some(20797));
        assert_eq!(last_number("rent 950 € @2026-12-10 #q3"), Some(950.0));
        assert_eq!(last_number("1,250.50 for [[Tools 2]]"), Some(1250.5));
        assert_eq!(last_number("no number, see 2026-12-10."), None);
        assert_eq!(show_number(12.0), "12");
        assert_eq!(show_number(2.5), "2.5");
    }

    #[test]
    fn numbers_as_each_language_writes_them() {
        let german = numbers_from("1.234.567,5\n1.234");
        assert_eq!(german, Numbers { dec: ',', group: '.', pairs: false, least: 1 });
        let french = numbers_from("1\u{202f}234\u{202f}567,5\n1\u{202f}234");
        assert_eq!((french.dec, french.group), (',', '\u{202f}'));
        let spanish = numbers_from("1.234.567,5\n1234");
        assert_eq!(spanish.least, 2);
        let hindi = numbers_from("12,34,567.5\n1,234");
        assert!(hindi.pairs);
        assert_eq!(numbers_from("?"), PLAIN_NUMBERS);
        assert_eq!(numbers_from("1,234,567.5\n1,234"), PLAIN_NUMBERS);

        // written
        assert_eq!(show_number(1234567.5), "1,234,567.5");
        assert_eq!(show_number(-1234.0), "-1,234");
        assert_eq!(show_number(999.0), "999");
        assert_eq!(show_number(0.25), "0.25");
        set_numbers(german);
        assert_eq!(show_number(1234567.5), "1.234.567,5");
        assert_eq!(show_number(17.5), "17,5");
        set_numbers(french);
        assert_eq!(show_number(12345.25), "12\u{202f}345,25");
        set_numbers(spanish);
        assert_eq!(show_number(1234.0), "1234");
        assert_eq!(show_number(12345.0), "12.345");
        set_numbers(hindi);
        assert_eq!(show_number(1234567.0), "12,34,567");
        assert_eq!(show_number(123456.0), "1,23,456");
        assert_eq!(show_number(1234.5), "1,234.5");

        // read: whoever reads, what can only be one number is that number
        for n in [PLAIN_NUMBERS, german, french, spanish, hindi] {
            set_numbers(n);
            assert_eq!(last_number("1,250.50"), Some(1250.5), "{n:?}");
            assert_eq!(last_number("1.250,50"), Some(1250.5), "{n:?}");
            assert_eq!(last_number("3,5 kg"), Some(3.5), "{n:?}");
            assert_eq!(last_number("2.5"), Some(2.5), "{n:?}");
            assert_eq!(last_number("0,125"), Some(0.125), "{n:?}");
            assert_eq!(last_number("1.234.567"), Some(1234567.0), "{n:?}");
            assert_eq!(last_number("1,234,567"), Some(1234567.0), "{n:?}");
            assert_eq!(last_number("12,34,567"), Some(1234567.0), "{n:?}");
            assert_eq!(last_number("1\u{202f}234,5"), Some(1234.5), "{n:?}");
            assert_eq!(last_number("1\u{a0}234\u{a0}567"), Some(1234567.0), "{n:?}");
            assert_eq!(last_number("1’234.50"), Some(1234.5), "{n:?}");
            assert_eq!(last_number("-7,5"), Some(-7.5), "{n:?}");
            assert_eq!(last_number("it came to 12."), Some(12.0), "{n:?}");
            assert_eq!(last_number("۱۲۳٫۵"), Some(123.5), "{n:?}");
            assert_eq!(last_number("١٬٢٣٤"), Some(1234.0), "{n:?}");
            assert_eq!(last_number("१२३"), Some(123.0), "{n:?}");
            // days, times and parts are no numbers
            assert_eq!(last_number("on 1.3.2027"), None, "{n:?}");
            assert_eq!(last_number("on 12/07/2026"), None, "{n:?}");
            assert_eq!(last_number("at 14:30"), None, "{n:?}");
            assert_eq!(last_number("1.2.3"), None, "{n:?}");
        }
        // ... and where a mark and three digits could be either, the language says
        set_numbers(PLAIN_NUMBERS);
        assert_eq!(last_number("1,234"), Some(1234.0));
        assert_eq!(last_number("1.234"), Some(1.234));
        assert_eq!(last_number("2 500"), Some(500.0));
        set_numbers(german);
        assert_eq!(last_number("1,234"), Some(1.234));
        assert_eq!(last_number("1.234"), Some(1234.0));
        set_numbers(french);
        assert_eq!(last_number("2 500 g"), Some(2500.0));
        assert_eq!(last_number("12 345,5"), Some(12345.5));
        assert_eq!(last_number("3 12 500"), Some(12500.0));
        assert_eq!(last_number("1,234"), Some(1.234));
        assert_eq!(last_number("1.234"), Some(1.234));
        set_numbers(PLAIN_NUMBERS);
    }

    #[test]
    fn the_die_is_cast_and_boards_are_set_up() {
        let mut s = Store::new();
        let a = s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Work\n- [ ] write #todo\n- [ ] call Ada #Doing @2026-12-05\n- [x] plan #done");
        let b = s.add_block(0, 1, 0.1, 0.1, 0.3, 0.02, "# Idea one #idea #doing");
        s.add_block(0, 1, 0.1, 0.5, 0.3, 0.02, "# Idea two #idea");
        s.add_block(0, 1, 0.5, 0.5, 0.3, 0.02, "# Idea three #idea #todone");
        let facts = RefCell::new(Facts::new());
        facts.borrow_mut().today = day_number("2026-12-03").unwrap();
        let l = |f: &str| list(&s, f, (9, 9, 0), &facts);
        // a roll is a link that carries its filter; what it stands for is read back from it
        assert_eq!(l("as:roll"), "[[⚄|🎲]]");
        assert_eq!(l("#idea | [[Work]] as:roll"), "[[⚄#idea ¦ ⟦⟦Work⟧⟧|🎲 #idea ¦ Work]]");
        assert_eq!(rolled_filter("⚄#idea ¦ ⟦⟦Work⟧⟧").as_deref(), Some("#idea | [[Work]]"));
        assert_eq!(rolled_filter("Work"), None);
        // another order every day, the same all day
        let (one, again) = (l("#idea sort:random"), l("#idea sort:random"));
        assert_eq!(one, again);
        assert_eq!(one.lines().count(), 3);
        let orders: std::collections::BTreeSet<String> = (0..12).map(|d| { facts.borrow_mut().today += d; l("#idea sort:random") }).collect();
        assert!(orders.len() > 1, "{orders:?}");
        // a board: a column for each tag, the tasks that carry it, and the ways next door
        let (cols, rest) = board_columns("todo doing done die:here #work as:board");
        assert_eq!((cols.join(",").as_str(), rest.as_str()), ("todo,doing,done", "die:here #work"));
        let off = |t: &str| s.dice[0].faces[0].blocks[0].text.find(t).unwrap();
        let board = l("todo doing done as:board");
        let want = format!(
            "| todo · 1 | doing · 1 | done · 1 |\n|---|---|---|\n| [[^b{a}.{w}|☐ write]] [[⇄^b{a}.{w} todo doing|»]] | [[⇄^b{a}.{c} doing todo|«]] [[^b{a}.{c}|☐ call Ada @2026-12-05]] [[⇄^b{a}.{c} doing done|»]] | [[⇄^b{a}.{p} done doing|«]] [[^b{a}.{p}|☑ plan]] |",
            w = off("- [ ] write"), c = off("- [ ] call"), p = off("- [x] plan")
        );
        assert_eq!(board, want);
        // (notes instead of tasks - a note carries the tags written anywhere in it; a tag that only begins like the column's is another tag)
        assert_eq!(l("doing todo is:note as:board"), format!("| doing · 2 | todo · 1 |\n|---|---|\n| [[^b{a}|Work]] [[⇄^b{a} doing todo|»]] | [[⇄^b{a} todo doing|«]] [[^b{a}|Work]] |\n| [[^b{b}|Idea one #idea]] [[⇄^b{b} doing todo|»]] | |"));
        assert_eq!(l("as:board"), "—");
        assert_eq!(tag_at("a #Doing b #doings #doing", "doing", 0, 99), Some((2, 8)));
        assert_eq!(tag_at("a #doings b", "doing", 0, 99), None);
    }

    #[test]
    fn modules_make_words_for_lists() {
        let mut s = Store::new();
        let id = s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Basket #food\n- [ ] bread 3.20\n- [x] wine 12 @2026-12-05");
        let facts = RefCell::new(Facts::new());
        facts.borrow_mut().today = day_number("2026-12-03").unwrap();
        // without a module by that name, the words are words to look for
        set_modules(Vec::new(), Vec::new());
        assert!(matches!(parse("over:5").term, Term::Text(_)));
        assert!(parse("sort:length").by_key.is_none());
        set_modules(vec!["over".into()], vec!["length".into()]);
        let f = parse("is:task over:5 sort:length");
        assert_eq!(f.by_key.as_deref(), Some("length"));
        assert!(matches!(&f.term, Term::And(v) if v.iter().any(|t| matches!(t, Term::Module(n, a) if n == "over" && a == "5"))));
        // (what a module has not answered yet is not let through)
        assert_eq!(list(&s, "is:task over:5", (9, 9, 0), &facts), "—");
        set_modules(Vec::new(), Vec::new());
        // the things themselves, for whoever asks
        let got = crate::json::parse(&things(&s, "is:task", (0, 0, id), &facts)).unwrap();
        assert_eq!(got.arr().len(), 2);
        let (a, b) = (got.at(0), got.at(1));
        assert_eq!((a.get("kind").str(), a.get("text").str(), a.get("n").num(), a.get("id").int()), ("task", "bread 3.20", 3.2, id));
        assert_eq!((b.get("kind").str(), b.get("due").str(), b.get("n").num()), ("done", "2026-12-05", 12.0));
        let notes = crate::json::parse(&things(&s, "#food", (9, 9, 0), &facts)).unwrap();
        assert_eq!((notes.arr().len(), notes.at(0).get("kind").str(), notes.at(0).get("tags").at(0).str()), (1, "note", "food"));
    }

    #[test]
    fn lists_by_day_and_in_numbers() {
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Bills #bill\n- [ ] rent 950 @2026-12-05\n- [ ] power 60.5 @2026-12-01\n- [x] water 30 @2026-11-20\n- [ ] someday 5");
        s.add_block(0, 0, 0.1, 0.5, 0.3, 0.02, "a note for [[2026-12-03]]");
        let facts = RefCell::new(Facts::new());
        facts.borrow_mut().today = day_number("2026-12-03").unwrap();
        let l = |f: &str| list(&s, f, (9, 9, 0), &facts);
        assert_eq!(l("is:todo as:count"), "3");
        assert_eq!(l("is:task as:sum"), "1,045.5");
        assert_eq!(l("is:todo due:any as:max"), "950");
        assert_eq!(l("is:todo due:<today"), "[[^b1|☐ power 60.5 @2026-12-01]]");
        assert_eq!(l("is:todo due:overdue as:count"), "1");
        assert_eq!(l("is:todo due:week as:count"), "1");
        assert_eq!(l("due:today"), "[[^b2|a note for 2026-12-03]]");
        assert_eq!(l("is:todo due:none as:count"), "1");
        let by_day = l("is:task due:any");
        assert!(by_day.find("water").unwrap() < by_day.find("power").unwrap() && by_day.find("power").unwrap() < by_day.find("rent").unwrap(), "{by_day}");
        assert_eq!(l("as:agenda"), "**2026-12-01** ‼\n[[^b1|☐ power 60.5 @2026-12-01]]\n**2026-12-05**\n[[^b1|☐ rent 950 @2026-12-05]]");
        assert_eq!(crate::mark::brace_line("{{agenda: #work}}"), Some(("agenda", "#work")));
        assert_eq!(crate::mark::classify("{{count: is:todo}}", false).kind, crate::mark::LineKind::List("is:todo as:count".into()));
    }

    fn book() -> Store {
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Plan\nfor #garden and [[Tools]]\n- [ ] buy seeds #garden\n- [x] dig");
        s.add_block(0, 0, 0.1, 0.5, 0.3, 0.02, "# Tools\na spade");
        s.add_block(0, 1, 0.1, 0.1, 0.3, 0.02, "loose words about seeds");
        s.dice[0].faces[1].tags = "shed tidy".into();
        s
    }

    #[test]
    fn lists_ask_when_a_sheet_was_written_and_by_whom() {
        let mut s = book();
        // (today is 2026-12-02, the 20789th day)
        let day = |n: i32| (20789 + n) as f64 * 86400.0 + 3600.0;
        s.dice[0].faces[0].meta = Meta { created: day(-40), modified: day(0), creator: "Ada".into(), modifier: "Bo".into() };
        s.dice[0].faces[1].meta = Meta { created: day(-3), modified: day(-2), creator: "Bo Li".into(), modifier: "Bo Li".into() };
        s.add_block(0, 2, 0.1, 0.1, 0.3, 0.02, "# Old\nof which nothing is known");
        let facts = RefCell::new(Facts::new());
        facts.borrow_mut().today = 20789;
        let l = |f: &str| list(&s, f, (0, 5, 0), &facts).replace('\n', " | ");
        let has = |f: &str, yes: &[&str], no: &[&str]| {
            let got = l(f);
            assert!(yes.iter().all(|w| got.contains(w)) && no.iter().all(|w| !got.contains(w)), "{f}: {got}");
        };
        has("is:note modified:today", &["Plan", "Tools"], &["loose", "Old"]);
        has("is:note modified:week", &["Plan", "Tools", "loose"], &["Old"]);
        has("is:note modified:<today", &["loose"], &["Plan", "Old"]);
        has("is:note modified:>=-1", &["Plan"], &["loose", "Old"]);
        has("is:note created:<-30", &["Plan", "Tools"], &["loose", "Old"]);
        has("is:note created:2026-11-29", &["loose"], &["Plan", "Old"]);
        has("is:note created:month", &["loose"], &["Plan", "Old"]);
        has("is:note created:29.11.2026", &["loose"], &["Plan", "Old"]);
        has("is:note created:<2026/11/01", &["Plan"], &["loose", "Old"]);
        has("is:note created:none", &["Old"], &["Plan", "loose"]);
        has("is:note created:any", &["Plan", "loose"], &["Old"]);
        has("is:note creator:ada", &["Plan", "Tools"], &["loose", "Old"]);
        has("is:note modifier:bo", &["Plan", "loose"], &["Old"]);
        has("is:note creator:none", &["Old"], &["Plan", "loose"]);
        has("is:todo creator:ada", &["buy seeds"], &["dig"]);
        set_me(" bo LI ");
        has("is:note creator:me", &["loose"], &["Plan", "Old"]);
        has("is:note modifier:me", &["loose"], &["Plan", "Old"]);
        set_me("");
        assert_eq!(l("is:note creator:me"), "—");
        // the sheet last changed, or last begun, first; one of which nothing is known last
        let at = |got: &str, w: &str| got.find(w).unwrap_or_else(|| panic!("{w} in {got}"));
        let by = l("is:sheet sort:modified");
        assert!(at(&by, "Plan") < at(&by, "loose") && at(&by, "loose") < at(&by, "Old"), "{by}");
        // what a note says of the sheet it lies on
        assert_eq!(crate::mark::classify("{{sheet}}", false).kind, crate::mark::LineKind::List(" as:sheet".into()));
        assert_eq!(list(&s, "as:sheet", (0, 0, 1), &facts), "*created 2026-10-23 · Ada*\n*modified 2026-12-02 · Bo*");
        assert_eq!(list(&s, "as:sheet", (0, 2, 9), &facts), "—");
        let by = l("is:sheet sort:created");
        assert!(at(&by, "loose") < at(&by, "Plan") && at(&by, "Plan") < at(&by, "Old"), "{by}");
        assert_eq!(l("is:sheet modified:week as:count"), "2");
        // with no kind named, a list holds notes - and the sheets the filter speaks of: one that
        // carries the tag asked for, or was begun or changed then, or by them
        s.add_block(0, 3, 0.1, 0.1, 0.3, 0.02, "# Chorus
sung twice, tidy");
        s.add_block(0, 3, 0.1, 0.5, 0.3, 0.02, "a verse, marked #shed");
        s.dice[0].faces[3].tags = "Song".into();
        s.dice[0].faces[3].meta = Meta { created: day(-1), modified: day(0), creator: "Simon".into(), modifier: "Ada".into() };
        let facts = RefCell::new(Facts::new());
        facts.borrow_mut().today = 20789;
        let l = |f: &str| list(&s, f, (0, 5, 0), &facts).replace('\n', " | ");
        let rows = |f: &str| -> Vec<String> { let got = l(f); if got == "—" { Vec::new() } else { got.split(" | ").map(|r| r.split('|').nth(1).unwrap_or(r).trim_end_matches("]]").to_string()).collect() } };
        // (a tag: the notes that say it, and the sheets it was given to - the sheet first, as it lies)
        assert_eq!(rows("#song"), ["▢ Chorus"]);
        assert_eq!(rows("#shed"), ["▢ loose words about seeds · shed · tidy", "a verse, marked #shed"]);
        assert_eq!(rows("is:note #shed"), ["a verse, marked #shed"]);
        assert_eq!(rows("is:sheet #shed"), ["▢ loose words about seeds · shed · tidy"]);
        // (who began a sheet, who changed it, and when: the sheets - not every note that lies on them)
        assert_eq!(rows("creator:simon"), ["▢ Chorus"]);
        assert_eq!(rows("modifier:ada"), ["▢ Chorus"]);
        assert_eq!(rows("creator:ada"), ["▢ Plan"]);
        assert_eq!(rows("created:>=-3"), ["▢ loose words about seeds · shed · tidy", "▢ Chorus"]);
        assert_eq!(rows("is:note creator:simon"), ["Chorus", "a verse, marked #shed"]);
        assert_eq!(rows("creator:simon -#song"), Vec::<String>::new());
        assert_eq!(rows("creator:bo -#song"), ["▢ loose words about seeds · shed · tidy"]);
        // (… but a note that is asked for by something of its own is found there as before)
        // (and the sheet with it, if what is asked is true of the sheet as a whole)
        assert_eq!(rows("creator:simon \"verse\""), ["▢ Chorus", "a verse, marked #shed"]);
        assert_eq!(rows("modified:today #garden"), ["Plan"]);
        assert_eq!(rows("#song | \"spade\""), ["Tools", "▢ Chorus"]);
        // (what does not speak of a sheet finds none: words, places, and what is denied)
        assert_eq!(rows("tidy"), ["Chorus"]);
        assert!(!l("sheet:#song").contains('▢') && l("sheet:#song").contains("Chorus") && l("sheet:#song").contains("verse"), "{}", l("sheet:#song"));
        assert!(!l("-#garden").contains('▢') && !l("").contains('▢'));
        assert_eq!(l("#song as:count"), "1");
        assert_eq!(l("creator:any as:count"), "3");
        // (a module that asks for notes is given notes)
        let got = crate::json::parse(&things(&s, "#shed", (9, 9, 0), &facts)).unwrap();
        assert_eq!(got.arr().len(), 1);
        let got = crate::json::parse(&things(&s, "creator:simon", (9, 9, 0), &facts)).unwrap();
        assert_eq!(got.arr().len(), 2);
    }

    fn lines(s: &Store, f: &str) -> Vec<String> {
        // (asked twice: what is kept from the first time must give the same answer)
        let facts = RefCell::new(Facts::new());
        let first = list(s, f, (0, 5, 0), &facts);
        assert_eq!(first, list(s, f, (0, 5, 0), &facts));
        first.lines().map(|l| l.to_string()).collect()
    }

    #[test]
    fn filters_read_as_written() {
        assert_eq!(parse("#a b").term, Term::And(vec![Term::Tag("a".into()), Term::Text("b".into())]));
        assert_eq!(parse("#a | -[[B c]]").term, Term::Or(vec![Term::Tag("a".into()), Term::Not(Box::new(Term::Links("b c".into())))]));
        assert_eq!(parse("(a | b) \"c d\"").term, Term::And(vec![Term::Or(vec![Term::Text("a".into()), Term::Text("b".into())]), Term::Text("c d".into())]));
        assert_eq!(parse("is:todo limit:3").limit, 3);
        assert!(parse("#a as:embed").embed && parse("is:sheet ::transclude").embed && !parse("#a").embed);
        assert_eq!((parse("#a as:embed").limit, parse("#a as:embed limit:90").limit), (24, 90));
        assert_eq!(parse("").term, Term::And(Vec::new()));
    }

    #[test]
    fn lists_hold_what_the_filter_lets_through() {
        let s = book();
        assert_eq!(lines(&s, "#garden").len(), 1);
        assert!(lines(&s, "#garden")[0].ends_with("|Plan]]"));
        assert_eq!(lines(&s, "[[tools]]").len(), 1);
        assert_eq!(lines(&s, "seeds").len(), 2);
        assert_eq!(lines(&s, "seeds -#garden").len(), 1);
        assert_eq!(lines(&s, "sheet:#shed").len(), 1);
        assert_eq!(lines(&s, "").len(), 3);
        // tasks, one line each
        assert_eq!(lines(&s, "is:todo"), vec!["[[^b1|☐ buy seeds #garden]]".to_string()]);
        assert_eq!(lines(&s, "is:task").len(), 2);
        assert_eq!(lines(&s, "is:done").len(), 1);
        // sheets by their own tags
        let sheets = lines(&s, "is:sheet #tidy");
        assert_eq!(sheets.len(), 1);
        assert!(sheets[0].contains("shed") && sheets[0].starts_with("[[^b3|"));
        assert_eq!(lines(&s, "is:sheet").len(), 2);
        // either: the note that is tagged, and every open task
        assert_eq!(lines(&s, "spade | is:todo").len(), 2);
        // nothing: a dash; and a list does not list itself
        assert_eq!(lines(&s, "nowhere"), vec!["—".to_string()]);
        assert_eq!(list(&s, "spade", (0, 0, 2), &RefCell::new(Facts::new())), "—");
        assert_eq!(lines(&s, "limit:2").len(), 2);
        // the things themselves instead of lines that link to them
        let whole = lines(&s, "#garden as:embed");
        assert!(whole.len() == 1 && whole[0].starts_with("![[^b") && whole[0].ends_with("]]"), "{whole:?}");
        let sheet = lines(&s, "is:sheet #tidy ::transclude");
        assert!(sheet.len() >= 2 && sheet[0].starts_with("[[^b3|") && sheet[1..].iter().all(|l| l.starts_with("![[^b")), "{sheet:?}");
    }
}
