// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 Fernando Ramirez

//! Self-contained, strict RFC 8259 compact JSON serializer and parser used for
//! shareable [`crate::palettes::ThemeBundle`] export/import without adding any
//! external JSON crate dependency to `pulse-config`.

use std::collections::BTreeMap;
use std::fmt;

/// Maximum JSON container nesting depth permitted during parsing.
const MAX_JSON_DEPTH: usize = 32;

/// Strict RFC 8259 JSON value representation with deterministic key ordering.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Self>),
    Object(BTreeMap<String, Self>),
}

/// Error returned while parsing or encoding compact JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum JsonError {
    UnexpectedEof,
    UnexpectedChar { pos: usize, ch: char },
    InvalidEscape { pos: usize },
    InvalidNumber { pos: usize },
    DuplicateKey { key: String },
    MaxDepthExceeded,
    TrailingData { pos: usize },
    NonFiniteNumber,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => f.write_str("unexpected end of JSON input"),
            Self::UnexpectedChar { pos, ch } => {
                write!(f, "unexpected character '{ch}' at byte {pos}")
            }
            Self::InvalidEscape { pos } => write!(f, "invalid string escape at byte {pos}"),
            Self::InvalidNumber { pos } => write!(f, "invalid JSON number at byte {pos}"),
            Self::DuplicateKey { key } => write!(f, "duplicate JSON object key '{key}'"),
            Self::MaxDepthExceeded => f.write_str("JSON nesting depth exceeds maximum limit"),
            Self::TrailingData { pos } => {
                write!(f, "unexpected trailing data at byte {pos}")
            }
            Self::NonFiniteNumber => f.write_str("cannot serialize non-finite float to JSON"),
        }
    }
}

impl std::error::Error for JsonError {}

impl JsonValue {
    /// Serializes this value into deterministic, compact single-line JSON.
    pub(crate) fn to_compact_string(&self) -> Result<String, JsonError> {
        let mut out = String::with_capacity(256);
        self.write_compact(&mut out)?;
        Ok(out)
    }

    fn write_compact(&self, out: &mut String) -> Result<(), JsonError> {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Number(n) => {
                if !n.is_finite() {
                    return Err(JsonError::NonFiniteNumber);
                }
                if *n == 0.0 {
                    // Canonicalize -0.0 to 0.
                    out.push('0');
                } else if n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 {
                    #[allow(clippy::cast_possible_truncation)]
                    let int_val = *n as i64;
                    out.push_str(&int_val.to_string());
                } else {
                    out.push_str(&n.to_string());
                }
            }
            Self::String(s) => write_json_string(s, out),
            Self::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_compact(out)?;
                }
                out.push(']');
            }
            Self::Object(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_string(k, out);
                    out.push(':');
                    v.write_compact(out)?;
                }
                out.push('}');
            }
        }
        Ok(())
    }
}

fn write_json_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0C' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Parses strict RFC 8259 JSON text into a [`JsonValue`].
pub(crate) fn parse_json(input: &str) -> Result<JsonValue, JsonError> {
    let mut parser = Parser {
        src: input,
        bytes: input.as_bytes(),
        pos: 0,
        depth: 0,
    };
    parser.skip_ws();
    let value = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(JsonError::TrailingData { pos: parser.pos });
    }
    Ok(value)
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl Parser<'_> {
    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_char(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn parse_value(&mut self) -> Result<JsonValue, JsonError> {
        self.skip_ws();
        let Some(b) = self.peek_byte() else {
            return Err(JsonError::UnexpectedEof);
        };
        match b {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => self.parse_string().map(JsonValue::String),
            b't' => self.expect_literal("true").map(|()| JsonValue::Bool(true)),
            b'f' => self
                .expect_literal("false")
                .map(|()| JsonValue::Bool(false)),
            b'n' => self.expect_literal("null").map(|()| JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number().map(JsonValue::Number),
            _ => {
                let ch = self.peek_char().unwrap_or('\u{FFFD}');
                Err(JsonError::UnexpectedChar { pos: self.pos, ch })
            }
        }
    }

    fn expect_literal(&mut self, literal: &str) -> Result<(), JsonError> {
        if self.src[self.pos..].starts_with(literal) {
            self.pos += literal.len();
            Ok(())
        } else {
            let ch = self.peek_char().ok_or(JsonError::UnexpectedEof)?;
            Err(JsonError::UnexpectedChar { pos: self.pos, ch })
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_JSON_DEPTH {
            return Err(JsonError::MaxDepthExceeded);
        }
        self.depth += 1;
        self.pos += 1; // consume '{'
        self.skip_ws();

        let mut map = BTreeMap::new();
        if self.peek_byte() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Object(map));
        }

        loop {
            self.skip_ws();
            if self.peek_byte() != Some(b'"') {
                let ch = self.peek_char().ok_or(JsonError::UnexpectedEof)?;
                return Err(JsonError::UnexpectedChar { pos: self.pos, ch });
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek_byte() != Some(b':') {
                let ch = self.peek_char().ok_or(JsonError::UnexpectedEof)?;
                return Err(JsonError::UnexpectedChar { pos: self.pos, ch });
            }
            self.pos += 1; // consume ':'
            let value = self.parse_value()?;
            if map.contains_key(&key) {
                return Err(JsonError::DuplicateKey { key });
            }
            map.insert(key, value);

            self.skip_ws();
            match self.peek_byte() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Object(map));
                }
                Some(_) => {
                    let ch = self.peek_char().unwrap_or('\u{FFFD}');
                    return Err(JsonError::UnexpectedChar { pos: self.pos, ch });
                }
                None => return Err(JsonError::UnexpectedEof),
            }
        }
    }

    fn parse_array(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= MAX_JSON_DEPTH {
            return Err(JsonError::MaxDepthExceeded);
        }
        self.depth += 1;
        self.pos += 1; // consume '['
        self.skip_ws();

        let mut items = Vec::new();
        if self.peek_byte() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Array(items));
        }

        loop {
            let value = self.parse_value()?;
            items.push(value);
            self.skip_ws();
            match self.peek_byte() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Array(items));
                }
                Some(_) => {
                    let ch = self.peek_char().unwrap_or('\u{FFFD}');
                    return Err(JsonError::UnexpectedChar { pos: self.pos, ch });
                }
                None => return Err(JsonError::UnexpectedEof),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        self.pos += 1; // consume opening '"'
        let mut out = String::new();
        while let Some(ch) = self.peek_char() {
            match ch {
                '"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                '\\' => {
                    let esc_pos = self.pos;
                    self.pos += 1;
                    let Some(esc) = self.peek_char() else {
                        return Err(JsonError::UnexpectedEof);
                    };
                    self.pos += esc.len_utf8();
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\x08'),
                        'f' => out.push('\x0C'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let code = self.parse_hex4(esc_pos)?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                // High surrogate MUST be followed by \uXXXX low surrogate.
                                if !self.src[self.pos..].starts_with("\\u") {
                                    return Err(JsonError::InvalidEscape { pos: esc_pos });
                                }
                                self.pos += 2;
                                let low = self.parse_hex4(esc_pos)?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err(JsonError::InvalidEscape { pos: esc_pos });
                                }
                                let cp = 0x10000
                                    + ((u32::from(code) - 0xD800) << 10)
                                    + (u32::from(low) - 0xDC00);
                                let decoded = char::from_u32(cp)
                                    .ok_or(JsonError::InvalidEscape { pos: esc_pos })?;
                                out.push(decoded);
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                return Err(JsonError::InvalidEscape { pos: esc_pos });
                            } else {
                                let decoded = char::from_u32(u32::from(code))
                                    .ok_or(JsonError::InvalidEscape { pos: esc_pos })?;
                                out.push(decoded);
                            }
                        }
                        _ => return Err(JsonError::InvalidEscape { pos: esc_pos }),
                    }
                }
                c if (c as u32) < 0x20 => {
                    return Err(JsonError::UnexpectedChar {
                        pos: self.pos,
                        ch: c,
                    });
                }
                c => {
                    self.pos += c.len_utf8();
                    out.push(c);
                }
            }
        }
        Err(JsonError::UnexpectedEof)
    }

    fn parse_hex4(&mut self, esc_pos: usize) -> Result<u16, JsonError> {
        let Some(slice) = self.src.get(self.pos..self.pos + 4) else {
            return Err(JsonError::InvalidEscape { pos: esc_pos });
        };
        if !slice.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(JsonError::InvalidEscape { pos: esc_pos });
        }
        self.pos += 4;
        u16::from_str_radix(slice, 16).map_err(|_| JsonError::InvalidEscape { pos: esc_pos })
    }

    fn parse_number(&mut self) -> Result<f64, JsonError> {
        let start = self.pos;
        if self.peek_byte() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek_byte() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                    return Err(JsonError::InvalidNumber { pos: start });
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(JsonError::InvalidNumber { pos: start }),
        }

        if self.peek_byte() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                return Err(JsonError::InvalidNumber { pos: start });
            }
            while matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }

        if matches!(self.peek_byte(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek_byte(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                return Err(JsonError::InvalidNumber { pos: start });
            }
            while matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }

        let num_str = &self.src[start..self.pos];
        let parsed = num_str
            .parse::<f64>()
            .map_err(|_| JsonError::InvalidNumber { pos: start })?;
        if !parsed.is_finite() {
            return Err(JsonError::InvalidNumber { pos: start });
        }
        Ok(parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_strings_escapes_and_surrogates() {
        let raw = r#"{"emoji":"\uD83D\uDD25","esc":"line1\n\t\"\\\/","ok":true,"n":null,"arr":[1,-2.5,0]}"#;
        let parsed = parse_json(raw).expect("valid JSON should parse");
        let JsonValue::Object(ref map) = parsed else {
            panic!("expected root object");
        };
        assert_eq!(map.get("emoji"), Some(&JsonValue::String("🔥".to_owned())));
        assert_eq!(
            map.get("esc"),
            Some(&JsonValue::String("line1\n\t\"\\/".to_owned()))
        );
        assert_eq!(map.get("ok"), Some(&JsonValue::Bool(true)));
        assert_eq!(map.get("n"), Some(&JsonValue::Null));

        let compact = parsed.to_compact_string().expect("should serialize");
        assert!(!compact.contains('\n'));
        // Deterministic sorted keys: arr, emoji, esc, n, ok
        assert!(compact.starts_with(r#"{"arr":[1,-2.5,0],"emoji":"🔥""#));
        let reparsed = parse_json(&compact).expect("serialized JSON should reparse");
        assert_eq!(parsed, reparsed);
    }

    #[test]
    fn rejects_invalid_json_edge_cases() {
        let invalid_cases = [
            "",
            "{",
            r#"{"a":1,"a":2}"#,         // duplicate key
            r#"{"a":1,}"#,              // trailing comma
            r#"{"a":01}"#,              // leading zero
            r#"{"a":+1}"#,              // leading plus
            r#"{"a":1.}"#,              // trailing dot
            r#"{"a":1e}"#,              // missing exponent digits
            r#"{"a":"\x20"}"#,          // invalid escape
            r#"{"a":"\uD800"}"#,        // lone high surrogate
            r#"{"a":"\uDC00"}"#,        // lone low surrogate
            r#"{"a":"\uD800\u0041"}"#,  // invalid surrogate pair
            "{\"a\":\"raw\nnewline\"}", // unescaped control char
            r#"{"a":1} trailing"#,      // trailing garbage
            r"[1,2,]",                  // trailing comma in array
            r#"{"a":NaN}"#,             // non-JSON literal
        ];
        for case in invalid_cases {
            assert!(parse_json(case).is_err(), "expected error for: {case:?}");
        }

        // Deep nesting beyond MAX_JSON_DEPTH must be rejected cleanly without stack overflow.
        let deep = format!("{}{}", "[".repeat(40), "]".repeat(40));
        assert_eq!(parse_json(&deep), Err(JsonError::MaxDepthExceeded));

        // Non-finite numbers fail compact serialization.
        assert_eq!(
            JsonValue::Number(f64::NAN).to_compact_string(),
            Err(JsonError::NonFiniteNumber)
        );
        assert_eq!(
            JsonValue::Number(f64::INFINITY).to_compact_string(),
            Err(JsonError::NonFiniteNumber)
        );
    }
}
