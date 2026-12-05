//! A very small JSON reader and writer, so the notebook depends on nothing but `std`.
//! The writer never emits a `<`, so its output can live inside a script element.

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

static NULL: J = J::Null;

impl J {
    pub fn get(&self, key: &str) -> &J {
        if let J::Obj(o) = self {
            for (k, v) in o {
                if k == key {
                    return v;
                }
            }
        }
        &NULL
    }
    pub fn at(&self, i: usize) -> &J {
        if let J::Arr(a) = self {
            if let Some(v) = a.get(i) {
                return v;
            }
        }
        &NULL
    }
    pub fn num(&self) -> f64 {
        if let J::Num(n) = self {
            *n
        } else {
            0.0
        }
    }
    pub fn int(&self) -> u32 {
        let n = self.num();
        if n.is_finite() && n > 0.0 {
            n as u32
        } else {
            0
        }
    }
    pub fn str(&self) -> &str {
        if let J::Str(s) = self {
            s
        } else {
            ""
        }
    }
    pub fn arr(&self) -> &[J] {
        if let J::Arr(a) = self {
            a
        } else {
            &[]
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, J::Null)
    }
}

/// Append a number in its shortest exact form.
pub fn num(v: f64, out: &mut String) {
    use std::fmt::Write;
    if !v.is_finite() {
        out.push('0');
    } else {
        let _ = write!(out, "{}", v);
    }
}

/// Append a quoted, escaped string.
pub fn esc(s: &str, out: &mut String) {
    use std::fmt::Write;
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' | '>' | '&' | '\u{2028}' | '\u{2029}' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn parse(s: &str) -> Option<J> {
    let mut p = P { b: s.as_bytes(), i: 0, s };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.i == p.b.len() {
        Some(v)
    } else {
        None
    }
}

struct P<'a> {
    b: &'a [u8],
    s: &'a str,
    i: usize,
}

impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn eat(&mut self, lit: &str) -> bool {
        if self.b[self.i..].starts_with(lit.as_bytes()) {
            self.i += lit.len();
            true
        } else {
            false
        }
    }
    fn value(&mut self, depth: u32) -> Option<J> {
        if depth > 200 || self.i >= self.b.len() {
            return None;
        }
        match self.b[self.i] {
            b'n' => self.eat("null").then_some(J::Null),
            b't' => self.eat("true").then_some(J::Bool(true)),
            b'f' => self.eat("false").then_some(J::Bool(false)),
            b'"' => self.string().map(J::Str),
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b']' {
                    self.i += 1;
                    return Some(J::Arr(a));
                }
                loop {
                    self.ws();
                    a.push(self.value(depth + 1)?);
                    self.ws();
                    match self.b.get(self.i)? {
                        b',' => self.i += 1,
                        b']' => {
                            self.i += 1;
                            return Some(J::Arr(a));
                        }
                        _ => return None,
                    }
                }
            }
            b'{' => {
                self.i += 1;
                let mut o = Vec::new();
                self.ws();
                if self.i < self.b.len() && self.b[self.i] == b'}' {
                    self.i += 1;
                    return Some(J::Obj(o));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if *self.b.get(self.i)? != b':' {
                        return None;
                    }
                    self.i += 1;
                    self.ws();
                    o.push((k, self.value(depth + 1)?));
                    self.ws();
                    match self.b.get(self.i)? {
                        b',' => self.i += 1,
                        b'}' => {
                            self.i += 1;
                            return Some(J::Obj(o));
                        }
                        _ => return None,
                    }
                }
            }
            _ => {
                let st = self.i;
                while self.i < self.b.len()
                    && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
                {
                    self.i += 1;
                }
                self.s[st..self.i].parse::<f64>().ok().map(J::Num)
            }
        }
    }
    fn hex4(&mut self) -> Option<u32> {
        let h = self.s.get(self.i..self.i + 4)?;
        self.i += 4;
        u32::from_str_radix(h, 16).ok()
    }
    fn string(&mut self) -> Option<String> {
        if *self.b.get(self.i)? != b'"' {
            return None;
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let st = self.i;
            while self.i < self.b.len() && self.b[self.i] != b'"' && self.b[self.i] != b'\\' {
                self.i += 1;
            }
            out.push_str(&self.s[st..self.i]);
            match *self.b.get(self.i)? {
                b'"' => {
                    self.i += 1;
                    return Some(out);
                }
                _ => {
                    self.i += 1;
                    let c = *self.b.get(self.i)?;
                    self.i += 1;
                    match c {
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xd800..0xdc00).contains(&cp) && self.eat("\\u") {
                                let lo = self.hex4()?;
                                cp = 0x10000 + ((cp - 0xd800) << 10) + (lo.wrapping_sub(0xdc00) & 0x3ff);
                            }
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        c => out.push(c as char),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let src = r#"{"a":[1,2.5,-3e2,"x\ny"],"b":{"c":null,"d":true},"e":"é🎲"}"#;
        let j = parse(src).unwrap();
        assert_eq!(j.get("a").at(1).num(), 2.5);
        assert_eq!(j.get("a").at(2).num(), -300.0);
        assert_eq!(j.get("a").at(3).str(), "x\ny");
        assert!(j.get("b").get("c").is_null());
        assert_eq!(j.get("e").str(), "é🎲");
        assert!(j.get("nope").at(3).get("x").is_null());
    }

    #[test]
    fn writer_is_script_safe_and_exact() {
        // (spelled in pieces: this very file is carried inside a script element)
        let nasty = concat!("</scr", "ipt><!", "-- \"q\" \\ \u{1}");
        let mut s = String::new();
        esc(nasty, &mut s);
        assert!(!s.contains('<') && !s.contains('>'));
        assert_eq!(parse(&s).unwrap().str(), nasty);
        for v in [0.0, 1.0, -1.5, 0.1 + 0.2, 1e-9, 123456789.125, 2e7] {
            let mut n = String::new();
            num(v, &mut n);
            assert_eq!(n.parse::<f64>().unwrap(), v, "{n}");
        }
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("{").is_none());
        assert!(parse("[1,]").is_none());
        assert!(parse("{} x").is_none());
        assert_eq!(parse(" {} ").unwrap(), J::Obj(vec![]));
    }
}
