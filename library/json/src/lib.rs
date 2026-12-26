//! JSON, as Discord sends it.
//!
//! This is in Rattle's Rust dialect. It isn't proved yet, beyond what the compiler shows by itself.

/// How deep arrays and objects may nest. It bounds the stack that parsing, printing and dropping a value take.
pub const MAX_DEPTH: usize = 128;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    /// The number's own text, so that no digit is lost.
    Number(String),
    Text(String),
    Array(Vec<Value>),
    /// In the order of the text.
    Object(Vec<(String, Value)>),
}

#[derive(Clone, Copy, Debug)]
pub struct ParseError {
    /// The byte where parsing stopped.
    pub at: usize,
    pub message: &'static str,
}

/// Reads one JSON value, with nothing but space around it.
///
/// ```rattle
/// let value = json::parse("{\"op\": 10}")?;
/// assert!(value.get("op").as_u64() == Some(10));
/// ```
pub fn parse(text: &str) -> Result<Value, ParseError> {
    let mut parser = Parser { bytes: text.as_bytes(), at: 0 };
    parser.skip_space();
    let value = parser.value(0)?;
    parser.skip_space();
    if parser.at < parser.bytes.len() {
        return Err(parser.error("there is more after the value"));
    }
    Ok(value)
}

static NULL: Value = Value::Null;

impl Value {
    /// A number, from an integer.
    pub fn from_u64(number: u64) -> Value {
        Value::Number(number.to_string())
    }

    /// A text, from a `&str`.
    pub fn from_text(text: &str) -> Value {
        Value::Text(text.to_string())
    }

    /// An object, from its fields.
    ///
    /// ```rattle
    /// let payload = Value::object(vec![("op", Value::from_u64(1)), ("d", Value::Null)]);
    /// ```
    pub fn object(fields: Vec<(&str, Value)>) -> Value {
        let mut owned = Vec::new();
        for (name, value) in fields {
            owned.push((name.to_string(), value));
        }
        Value::Object(owned)
    }

    /// An object's field. It is `Null` if there is none, or if this is no object.
    pub fn get(&self, name: &str) -> &Value {
        if let Value::Object(fields) = self {
            // As in most parsers, the last of two equal names wins.
            for field in fields.iter().rev() {
                if field.0.as_str() == name {
                    return &field.1;
                }
            }
        }
        &NULL
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text.as_str()),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(it) => Some(*it),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::Number(text) => text.parse::<u64>().ok(),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Number(text) => text.parse::<f64>().ok(),
            _ => None,
        }
    }

    /// One of Discord's ids, which are numbers in quotes.
    pub fn as_id(&self) -> Option<u64> {
        match self {
            Value::Text(text) => text.parse::<u64>().ok(),
            _ => None,
        }
    }

    /// The value as JSON, on one line.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(true) => out.push_str("true"),
            Value::Bool(false) => out.push_str("false"),
            Value::Number(text) => out.push_str(text.as_str()),
            Value::Text(text) => write_text(text.as_str(), out),
            Value::Array(items) => {
                out.push('[');
                let mut is_first = true;
                for item in items.iter() {
                    if !is_first {
                        out.push(',');
                    }
                    is_first = false;
                    item.write(out);
                }
                out.push(']');
            }
            Value::Object(fields) => {
                out.push('{');
                let mut is_first = true;
                for field in fields.iter() {
                    if !is_first {
                        out.push(',');
                    }
                    is_first = false;
                    write_text(field.0.as_str(), out);
                    out.push(':');
                    field.1.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_text(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => {
                let code = c as u32;
                if code < 0x20 {
                    out.push_str("\\u00");
                    out.push(if code < 0x10 { '0' } else { '1' });
                    let digit = (code % 16) as u8;
                    out.push((if digit < 10 { b'0' + digit } else { b'a' + digit - 10 }) as char);
                } else {
                    out.push(c);
                }
            }
        }
    }
    out.push('"');
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn error(&self, message: &'static str) -> ParseError {
        ParseError { at: self.at, message }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while let Some(b' ' | b'\n' | b'\r' | b'\t') = self.peek() {
            self.at += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, ParseError> {
        match self.peek() {
            Some(b'n') => self.word("null", Value::Null),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'"') => Ok(Value::Text(self.text()?)),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b'[' | b'{') if depth >= MAX_DEPTH => Err(self.error("it nests too deeply")),
            Some(b'[') => self.array(depth + 1),
            Some(b'{') => self.object(depth + 1),
            Some(_) => Err(self.error("no value starts like this")),
            None => Err(self.error("a value is missing at the end")),
        }
    }

    fn word(&mut self, word: &str, value: Value) -> Result<Value, ParseError> {
        for byte in word.bytes() {
            if self.peek() != Some(byte) {
                return Err(self.error("no value starts like this"));
            }
            self.at += 1;
        }
        Ok(value)
    }

    fn array(&mut self, depth: usize) -> Result<Value, ParseError> {
        let mut items = Vec::new();
        self.at += 1;
        self.skip_space();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_space();
            items.push(self.value(depth)?);
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.error("an array needs `,` or `]` here")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, ParseError> {
        let mut fields = Vec::new();
        self.at += 1;
        self.skip_space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Value::Object(fields));
        }
        loop {
            self.skip_space();
            if self.peek() != Some(b'"') {
                return Err(self.error("a field needs a name in quotes"));
            }
            let name = self.text()?;
            self.skip_space();
            if self.peek() != Some(b':') {
                return Err(self.error("a field needs `:` after its name"));
            }
            self.at += 1;
            self.skip_space();
            let value = self.value(depth)?;
            fields.push((name, value));
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(fields));
                }
                _ => return Err(self.error("an object needs `,` or `}` here")),
            }
        }
    }

    fn digits(&mut self, out: &mut String) -> Result<(), ParseError> {
        let start = self.at;
        while let Some(byte @ b'0'..=b'9') = self.peek() {
            out.push(byte as char);
            self.at += 1;
        }
        if self.at == start { Err(self.error("a digit is missing")) } else { Ok(()) }
    }

    fn number(&mut self) -> Result<Value, ParseError> {
        let mut out = String::new();
        if self.peek() == Some(b'-') {
            out.push('-');
            self.at += 1;
        }
        if self.peek() == Some(b'0') {
            out.push('0');
            self.at += 1;
        } else {
            self.digits(&mut out)?;
        }
        if self.peek() == Some(b'.') {
            out.push('.');
            self.at += 1;
            self.digits(&mut out)?;
        }
        if let Some(b'e' | b'E') = self.peek() {
            out.push('e');
            self.at += 1;
            if let Some(sign @ (b'+' | b'-')) = self.peek() {
                out.push(sign as char);
                self.at += 1;
            }
            self.digits(&mut out)?;
        }
        Ok(Value::Number(out))
    }

    fn text(&mut self) -> Result<String, ParseError> {
        let mut out: Vec<u8> = Vec::new();
        self.at += 1;
        loop {
            match self.peek() {
                None => return Err(self.error("a text has no end")),
                Some(b'"') => {
                    self.at += 1;
                    // The input is UTF-8 and is only cut at ASCII, so this can't fail.
                    return match String::from_utf8(out) {
                        Ok(text) => Ok(text),
                        Err(_) => Err(self.error("a text isn't UTF-8")),
                    };
                }
                Some(b'\\') => {
                    self.at += 1;
                    let c = self.escape()?;
                    let mut buffer = [0u8; 4];
                    out.extend_from_slice(c.encode_utf8(&mut buffer).as_bytes());
                }
                Some(byte) if byte < 0x20 => return Err(self.error("a text has a raw control character")),
                Some(byte) => {
                    out.push(byte);
                    self.at += 1;
                }
            }
        }
    }

    fn escape(&mut self) -> Result<char, ParseError> {
        let Some(byte) = self.peek() else { return Err(self.error("a text has no end")) };
        let c = match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                self.at += 1;
                return self.unicode();
            }
            _ => return Err(self.error("there is no such escape")),
        };
        self.at += 1;
        Ok(c)
    }

    /// The part after `\u`. Half of a pair without the other becomes U+FFFD.
    fn unicode(&mut self) -> Result<char, ParseError> {
        let first = self.four_digits()?;
        if first >= 0xd800 && first < 0xdc00 && self.peek() == Some(b'\\') && self.bytes.get(self.at + 1) == Some(&b'u') {
            let start = self.at;
            self.at += 2;
            let second = self.four_digits()?;
            if second >= 0xdc00 && second < 0xe000 {
                let code = 0x10000 + (first - 0xd800) * 0x400 + (second - 0xdc00);
                return Ok(char::from_u32(code).unwrap_or('\u{fffd}'));
            }
            // The second escape stands for itself.
            self.at = start;
        }
        Ok(char::from_u32(first).unwrap_or('\u{fffd}'))
    }

    fn four_digits(&mut self) -> Result<u32, ParseError> {
        let mut code = 0u32;
        for _ in 0..4 {
            let digit = match self.peek() {
                Some(byte @ b'0'..=b'9') => byte - b'0',
                Some(byte @ b'a'..=b'f') => byte - b'a' + 10,
                Some(byte @ b'A'..=b'F') => byte - b'A' + 10,
                _ => return Err(self.error("an escape needs four hex digits")),
            };
            code = code * 16 + digit as u32;
            self.at += 1;
        }
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_DEPTH, parse};

    #[test]
    fn prints_what_it_reads() {
        for text in [
            "null", "true", "[]", "{}", "[1,-0.5e+3,\"a\"]", "{\"a\":{\"b\":[null,false]}}", "18446744073709551616",
            "\"\\\"\\\\\\n\\r\\t\\u0000\\u001f\u{e9}\u{1f980}\"",
        ] {
            assert!(parse(text).unwrap().to_json().as_str() == text, "{text}");
        }
    }

    #[test]
    fn reads_escapes() {
        let value = parse(" \"\\ud83e\\udd80 \\ud83e \\udd80\\ud83e\\u0041 \\/\\b\" ").unwrap();
        assert!(value.as_text() == Some("\u{1f980} \u{fffd} \u{fffd}\u{fffd}A /\u{8}"));
    }

    #[test]
    fn refuses_what_is_not_json() {
        for text in [
            "", " ", "nul", "nullx", "[1,]", "[1", "{\"a\"}", "{\"a\":1,}", "{a:1}", "01", "1.", "-", "1e", "\"a", "\"\\x\"",
            "\"\\u12g4\"", "\"\n\"", "1 2", "+1", "\"\\", "\"\\u", "'a'", "[", "{\"a\":",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn limits_the_depth() {
        let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        assert!(parse(nested(MAX_DEPTH).as_str()).is_ok());
        assert!(parse(nested(MAX_DEPTH + 1).as_str()).is_err());
        assert!(parse("[".repeat(1000000).as_str()).is_err());
    }

    #[test]
    fn finds_fields() {
        let value = parse("{\"id\":\"42\",\"n\":7,\"n\":8,\"x\":-1}").unwrap();
        assert!(value.get("id").as_id() == Some(42) && value.get("n").as_u64() == Some(8));
        assert!(value.get("x").as_u64().is_none() && value.get("y").get("z").as_text().is_none());
    }
}
