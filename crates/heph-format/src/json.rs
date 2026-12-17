//! Order-preserving JSON value with lexically preserved numbers and the
//! canonical writer (UTF-8, LF, two-space indent, stable key order).
use crate::FormatError;
use heph_schema::ErrorCode;
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Write as _;

/// A JSON value. Objects keep member order (author order or registry order
/// when produced from a typed document); numbers keep their canonical
/// decimal lexeme so no precision is lost before `heph-math` rounds them.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    /// Canonical decimal lexeme (see [`canonical_number`]).
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    pub fn object() -> Self {
        Json::Object(Vec::new())
    }
    pub fn str(s: impl Into<String>) -> Self {
        Json::String(s.into())
    }
    pub fn int(n: i64) -> Self {
        Json::Number(n.to_string())
    }
    pub fn uint(n: u64) -> Self {
        Json::Number(n.to_string())
    }
    /// Finite floats only; non-finite values become `null`.
    pub fn float(x: f64) -> Self {
        if x.is_finite() {
            Json::Number(format_f64(x))
        } else {
            Json::Null
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }
    pub fn is_container(&self) -> bool {
        matches!(self, Json::Array(_) | Json::Object(_))
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Number(n) => n.parse().ok(),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Number(n) => n.parse().ok(),
            _ => None,
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Json::Number(n) => n.parse().ok(),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Array(a) => Some(a),
            _ => None,
        }
    }
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Json>> {
        match self {
            Json::Array(a) => Some(a),
            _ => None,
        }
    }
    pub fn as_object(&self) -> Option<&Vec<(String, Json)>> {
        match self {
            Json::Object(o) => Some(o),
            _ => None,
        }
    }
    pub fn as_object_mut(&mut self) -> Option<&mut Vec<(String, Json)>> {
        match self {
            Json::Object(o) => Some(o),
            _ => None,
        }
    }
    /// Object member lookup.
    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_object()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Json> {
        self.as_object_mut()?
            .iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }
    /// Insert or replace an object member, keeping the position of an existing key.
    /// Returns the previous value. No-op (returns `None`) on non-objects.
    pub fn set(&mut self, key: &str, value: Json) -> Option<Json> {
        let obj = self.as_object_mut()?;
        if let Some(slot) = obj.iter_mut().find(|(k, _)| k == key) {
            return Some(std::mem::replace(&mut slot.1, value));
        }
        obj.push((key.to_string(), value));
        None
    }
    /// Remove an object member.
    pub fn remove(&mut self, key: &str) -> Option<Json> {
        let obj = self.as_object_mut()?;
        let i = obj.iter().position(|(k, _)| k == key)?;
        Some(obj.remove(i).1)
    }
    /// The `uid` string of an entity-like object.
    pub fn uid(&self) -> Option<&str> {
        self.get("uid")?.as_str()
    }

    /// Parse strict JSON text (RFC 8259). A leading UTF-8 BOM is tolerated,
    /// duplicate object keys are rejected.
    pub fn parse(text: &str) -> Result<Self, FormatError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut p = Parser {
            s: text.as_bytes(),
            i: 0,
            depth: 0,
        };
        p.ws();
        let v = p.value()?;
        p.ws();
        if p.i != p.s.len() {
            return Err(p.err("trailing characters after JSON value"));
        }
        Ok(v)
    }
    pub fn parse_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        let text = std::str::from_utf8(bytes).map_err(|e| {
            FormatError::new(
                ErrorCode::ContractSchemaInvalid,
                format!("invalid UTF-8: {e}"),
            )
        })?;
        Self::parse(text)
    }

    /// Canonical text: UTF-8, LF, two-space indent, trailing newline.
    /// Object members keep their order except the members of any
    /// `components` object, which are sorted by ASCII key.
    pub fn to_canonical_string(&self) -> String {
        let mut out = String::new();
        write_value(&mut out, self, 0, false);
        out.push('\n');
        out
    }
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        self.to_canonical_string().into_bytes()
    }
    /// Single-line compact text (same member order and lexemes).
    pub fn to_compact_string(&self) -> String {
        let mut out = String::new();
        write_compact(&mut out, self);
        out
    }

    /// Convert a typed value. Serialization goes through text so that struct
    /// field order (the registry order) and shortest float lexemes survive.
    pub fn from_serialize<T: Serialize + ?Sized>(value: &T) -> Result<Self, FormatError> {
        let text = serde_json::to_string(value).map_err(|e| {
            FormatError::new(ErrorCode::ContractSchemaInvalid, format!("serialize: {e}"))
        })?;
        Self::parse(&text)
    }
    /// Deserialize into a typed document (schema check through serde).
    pub fn deserialize<T: DeserializeOwned>(&self) -> Result<T, FormatError> {
        serde_json::from_str(&self.to_compact_string()).map_err(|e| FormatError::from_serde(&e))
    }
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::from_str(&self.to_compact_string()).unwrap_or(serde_json::Value::Null)
    }
    pub fn from_value(v: &serde_json::Value) -> Self {
        match v {
            serde_json::Value::Null => Json::Null,
            serde_json::Value::Bool(b) => Json::Bool(*b),
            serde_json::Value::Number(n) => {
                Json::Number(canonical_number(&n.to_string()).unwrap_or_else(|| "0".into()))
            }
            serde_json::Value::String(s) => Json::String(s.clone()),
            serde_json::Value::Array(a) => Json::Array(a.iter().map(Self::from_value).collect()),
            serde_json::Value::Object(o) => Json::Object(
                o.iter()
                    .map(|(k, v)| (k.clone(), Self::from_value(v)))
                    .collect(),
            ),
        }
    }
    /// BLAKE3 of the canonical bytes.
    pub fn canonical_hash(&self) -> [u8; 32] {
        *blake3::hash(&self.to_canonical_bytes()).as_bytes()
    }
}

impl serde::Serialize for Json {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{SerializeMap, SerializeSeq};
        match self {
            Json::Null => s.serialize_unit(),
            Json::Bool(b) => s.serialize_bool(*b),
            Json::Number(n) => {
                if let Ok(i) = n.parse::<i64>() {
                    s.serialize_i64(i)
                } else if let Ok(u) = n.parse::<u64>() {
                    s.serialize_u64(u)
                } else {
                    s.serialize_f64(n.parse::<f64>().unwrap_or(0.))
                }
            }
            Json::String(x) => s.serialize_str(x),
            Json::Array(a) => {
                let mut seq = s.serialize_seq(Some(a.len()))?;
                for v in a {
                    seq.serialize_element(v)?;
                }
                seq.end()
            }
            Json::Object(o) => {
                let mut map = s.serialize_map(Some(o.len()))?;
                for (k, v) in o {
                    map.serialize_entry(k, v)?;
                }
                map.end()
            }
        }
    }
}
impl<'de> serde::Deserialize<'de> for Json {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        Ok(Json::from_value(&v))
    }
}

/// Canonicalize a JSON number lexeme. Integers keep all digits (so values
/// beyond 64 bits are preserved) with `-0` mapped to `0`. Other values are
/// written as the shortest round-trip `f64` text; integral values below
/// 10^15 drop the fraction. Returns `None` for invalid or non-finite input.
pub fn canonical_number(lexeme: &str) -> Option<String> {
    if !valid_number(lexeme) {
        return None;
    }
    if !lexeme.contains(['.', 'e', 'E']) {
        let digits = lexeme.strip_prefix('-').unwrap_or(lexeme);
        return Some(if digits.bytes().all(|b| b == b'0') {
            "0".into()
        } else {
            lexeme.to_string()
        });
    }
    let x: f64 = lexeme.parse().ok()?;
    x.is_finite().then(|| format_f64(x))
}
fn format_f64(x: f64) -> String {
    if x == 0. {
        return "0".into();
    }
    if x.fract() == 0. && x.abs() < 1e15 {
        return format!("{}", x as i64);
    }
    // Debug is the shortest round-trip form; it may emit "1e-7" or "1.5e300".
    format!("{x:?}")
}
fn valid_number(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    if b.get(i) == Some(&b'-') {
        i += 1;
    }
    match b.get(i) {
        Some(b'0') => i += 1,
        Some(b'1'..=b'9') => {
            while matches!(b.get(i), Some(b'0'..=b'9')) {
                i += 1
            }
        }
        _ => return false,
    }
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while matches!(b.get(i), Some(b'0'..=b'9')) {
            i += 1
        }
        if i == start {
            return false;
        }
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1
        }
        let start = i;
        while matches!(b.get(i), Some(b'0'..=b'9')) {
            i += 1
        }
        if i == start {
            return false;
        }
    }
    i == b.len()
}

const MAX_DEPTH: usize = 512;
struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    depth: usize,
}
impl Parser<'_> {
    fn err(&self, msg: &str) -> FormatError {
        let line = self.s[..self.i.min(self.s.len())]
            .iter()
            .filter(|&&b| b == b'\n')
            .count()
            + 1;
        FormatError::new(
            ErrorCode::ContractSchemaInvalid,
            format!("JSON syntax error at byte {} (line {line}): {msg}", self.i),
        )
    }
    fn ws(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1
        }
    }
    fn lit(&mut self, word: &str, v: Json) -> Result<Json, FormatError> {
        if self.s[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Ok(v)
        } else {
            Err(self.err("invalid literal"))
        }
    }
    fn value(&mut self) -> Result<Json, FormatError> {
        match self.s.get(self.i) {
            None => Err(self.err("unexpected end of input")),
            Some(b'n') => self.lit("null", Json::Null),
            Some(b't') => self.lit("true", Json::Bool(true)),
            Some(b'f') => self.lit("false", Json::Bool(false)),
            Some(b'"') => Ok(Json::String(self.string()?)),
            Some(b'[') => {
                self.enter()?;
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    self.depth -= 1;
                    return Ok(Json::Array(items));
                }
                loop {
                    self.ws();
                    items.push(self.value()?);
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err(self.err("expected ',' or ']'")),
                    }
                }
                self.depth -= 1;
                Ok(Json::Array(items))
            }
            Some(b'{') => {
                self.enter()?;
                self.i += 1;
                let mut members: Vec<(String, Json)> = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    self.depth -= 1;
                    return Ok(Json::Object(members));
                }
                loop {
                    self.ws();
                    if self.s.get(self.i) != Some(&b'"') {
                        return Err(self.err("expected object key"));
                    }
                    let key = self.string()?;
                    if members.iter().any(|(k, _)| *k == key) {
                        return Err(self.err(&format!("duplicate key '{key}'")));
                    }
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') {
                        return Err(self.err("expected ':'"));
                    }
                    self.i += 1;
                    self.ws();
                    let v = self.value()?;
                    members.push((key, v));
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err(self.err("expected ',' or '}'")),
                    }
                }
                self.depth -= 1;
                Ok(Json::Object(members))
            }
            Some(b'-' | b'0'..=b'9') => {
                let start = self.i;
                while matches!(
                    self.s.get(self.i),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.i += 1
                }
                let lexeme = std::str::from_utf8(&self.s[start..self.i]).unwrap_or("");
                canonical_number(lexeme)
                    .map(Json::Number)
                    .ok_or_else(|| self.err("invalid or non-finite number"))
            }
            Some(_) => Err(self.err("unexpected character")),
        }
    }
    fn enter(&mut self) -> Result<(), FormatError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.err("nesting too deep"));
        }
        Ok(())
    }
    fn hex4(&mut self) -> Result<u32, FormatError> {
        let h = self
            .s
            .get(self.i..self.i + 4)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .ok_or_else(|| self.err("invalid \\u escape"))?;
        self.i += 4;
        Ok(h)
    }
    fn string(&mut self) -> Result<String, FormatError> {
        self.i += 1;
        let mut out = String::new();
        loop {
            let start = self.i;
            while let Some(&b) = self.s.get(self.i) {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.i += 1;
            }
            out.push_str(
                std::str::from_utf8(&self.s[start..self.i])
                    .map_err(|_| self.err("invalid UTF-8 in string"))?,
            );
            match self.s.get(self.i) {
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let c = *self.s.get(self.i).ok_or_else(|| self.err("bad escape"))?;
                    self.i += 1;
                    match c {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let cp = if (0xd800..0xdc00).contains(&hi) {
                                if self.s.get(self.i..self.i + 2) != Some(b"\\u") {
                                    return Err(self.err("unpaired surrogate"));
                                }
                                self.i += 2;
                                let lo = self.hex4()?;
                                if !(0xdc00..0xe000).contains(&lo) {
                                    return Err(self.err("unpaired surrogate"));
                                }
                                0x10000 + ((hi - 0xd800) << 10) + (lo - 0xdc00)
                            } else {
                                hi
                            };
                            out.push(char::from_u32(cp).ok_or_else(|| self.err("bad code point"))?);
                        }
                        _ => return Err(self.err("bad escape")),
                    }
                }
                Some(_) => return Err(self.err("control character in string")),
                None => return Err(self.err("unterminated string")),
            }
        }
    }
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
fn indent(out: &mut String, n: usize) {
    for _ in 0..n {
        out.push_str("  ");
    }
}
fn sorted_members(members: &[(String, Json)], sort: bool) -> Vec<&(String, Json)> {
    let mut v: Vec<_> = members.iter().collect();
    if sort {
        v.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    }
    v
}
fn write_value(out: &mut String, v: &Json, level: usize, sort_keys: bool) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Number(n) => out.push_str(n),
        Json::String(s) => write_string(out, s),
        Json::Array(a) if a.is_empty() => out.push_str("[]"),
        Json::Array(a) if a.iter().all(|x| !x.is_container()) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_value(out, x, level, false);
            }
            out.push(']');
        }
        Json::Array(a) => {
            out.push_str("[\n");
            for (i, x) in a.iter().enumerate() {
                indent(out, level + 1);
                write_value(out, x, level + 1, false);
                if i + 1 < a.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            indent(out, level);
            out.push(']');
        }
        Json::Object(o) if o.is_empty() => out.push_str("{}"),
        Json::Object(o) => {
            out.push_str("{\n");
            let members = sorted_members(o, sort_keys);
            for (i, (k, x)) in members.iter().enumerate() {
                indent(out, level + 1);
                write_string(out, k);
                out.push_str(": ");
                write_value(out, x, level + 1, k == "components");
                if i + 1 < members.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            indent(out, level);
            out.push('}');
        }
    }
}
fn write_compact(out: &mut String, v: &Json) {
    match v {
        Json::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_compact(out, x);
            }
            out.push(']');
        }
        Json::Object(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(out, k);
                out.push(':');
                write_compact(out, x);
            }
            out.push('}');
        }
        other => write_value(out, other, 0, false),
    }
}

/// Parse, then write canonical bytes.
pub fn canonicalize(text: &str) -> Result<String, FormatError> {
    Ok(Json::parse(text)?.to_canonical_string())
}
/// Typed document → canonical text in registry (struct declaration) order.
pub fn to_canonical_string<T: Serialize + ?Sized>(value: &T) -> Result<String, FormatError> {
    Ok(Json::from_serialize(value)?.to_canonical_string())
}
/// Canonical text → typed document.
pub fn from_str<T: DeserializeOwned>(text: &str) -> Result<T, FormatError> {
    Json::parse(text)?.deserialize()
}
/// Whether `text` is byte-identical to its canonical form.
pub fn is_canonical(text: &str) -> bool {
    canonicalize(text).is_ok_and(|c| c == text)
}
