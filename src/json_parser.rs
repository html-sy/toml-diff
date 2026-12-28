use std::collections::BTreeMap;

use crate::value::ConfigValue;

/// Parses a JSON document into a normalized `ConfigValue`.
pub fn parse_json(input: &str) -> Result<ConfigValue, String> {
    let mut parser = JsonParser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    parser.skip_ws();
    let value = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos < parser.bytes.len() {
        return Err(format!("unexpected trailing content at byte {}", parser.pos));
    }
    Ok(value)
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<ConfigValue, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(ConfigValue::String),
            Some(b't') => self.expect_literal("true", ConfigValue::Bool(true)),
            Some(b'f') => self.expect_literal("false", ConfigValue::Bool(false)),
            Some(b'n') => self.expect_literal("null", ConfigValue::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(other) => Err(format!(
                "unexpected character '{}' at byte {}",
                other as char, self.pos
            )),
            None => Err("unexpected end of JSON input".to_string()),
        }
    }

    fn expect_literal(&mut self, lit: &str, value: ConfigValue) -> Result<ConfigValue, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(value)
        } else {
            Err(format!("expected '{}' at byte {}", lit, self.pos))
        }
    }

    fn parse_object(&mut self) -> Result<ConfigValue, String> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(ConfigValue::Table(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let value = self.parse_value()?;
            map.insert(key, value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(ConfigValue::Table(map));
                }
                _ => return Err(format!("expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }

    fn parse_array(&mut self) -> Result<ConfigValue, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(ConfigValue::Array(items));
        }
        loop {
            let value = self.parse_value()?;
            items.push(value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(ConfigValue::Array(items));
                }
                _ => return Err(format!("expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("expected '\"' at byte {}", self.pos));
        }
        self.pos += 1;
        let rest = std::str::from_utf8(&self.bytes[self.pos..])
            .map_err(|_| "invalid UTF-8 in JSON string".to_string())?;
        let mut out = String::new();
        let mut chars = rest.chars();
        let mut consumed = 0usize;

        while let Some(ch) = chars.next() {
            consumed += ch.len_utf8();
            if ch == '\\' {
                let Some(esc) = chars.next() else {
                    return Err("unterminated escape in JSON string".to_string());
                };
                consumed += esc.len_utf8();
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000C}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    other => {
                        out.push('\\');
                        out.push(other);
                    }
                }
            } else if ch == '"' {
                self.pos += consumed;
                return Ok(out);
            } else {
                out.push(ch);
            }
        }
        Err("unterminated JSON string".to_string())
    }

    fn parse_number(&mut self) -> Result<ConfigValue, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid number".to_string())?;
        if let Ok(i) = slice.parse::<i64>() {
            Ok(ConfigValue::Int(i))
        } else if let Ok(f) = slice.parse::<f64>() {
            Ok(ConfigValue::Float(f))
        } else {
            Err(format!("invalid JSON number '{}'", slice))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_object() {
        let json = r#"{"name": "app", "port": 8080, "tags": ["a", "b"], "debug": false}"#;
        let parsed = parse_json(json).expect("should parse JSON");
        if let ConfigValue::Table(map) = parsed {
            assert_eq!(map.get("name"), Some(&ConfigValue::String("app".to_string())));
            assert_eq!(map.get("port"), Some(&ConfigValue::Int(8080)));
        } else {
            panic!("expected object");
        }
    }
}
