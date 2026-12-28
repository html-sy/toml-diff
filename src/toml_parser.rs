use std::collections::BTreeMap;

use crate::value::ConfigValue;

/// Parses a TOML document into a normalized `ConfigValue::Table`.
///
/// Supports `[table]` headers, `[[array_of_tables]]`, dotted keys, quoted/literal strings,
/// booleans, integers, floats, inline arrays (single- and multi-line), and inline tables.
pub fn parse_toml(input: &str) -> Result<ConfigValue, String> {
    let mut root = BTreeMap::new();
    let mut current_path: Vec<String> = Vec::new();
    let mut in_array_table = false;

    let lines: Vec<&str> = input.lines().collect();
    let mut idx = 0;

    while idx < lines.len() {
        let line_no = idx + 1;
        let line = strip_comment(lines[idx]).trim();
        idx += 1;

        if line.is_empty() {
            continue;
        }

        if let Some(inner) = line.strip_prefix("[[").and_then(|s| s.strip_suffix("]]")) {
            let path = split_key_path(inner.trim())?;
            if path.is_empty() {
                return Err(format!("line {}: empty array-of-tables header", line_no));
            }
            push_array_table(&mut root, &path)?;
            current_path = path;
            in_array_table = true;
            continue;
        }

        if let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let path = split_key_path(inner.trim())?;
            if path.is_empty() {
                return Err(format!("line {}: empty table header", line_no));
            }
            ensure_table_path(&mut root, &path)?;
            current_path = path;
            in_array_table = false;
            continue;
        }

        let Some(eq_pos) = find_top_level_char(line, '=') else {
            return Err(format!("line {}: expected 'key = value'", line_no));
        };

        let key_part = line[..eq_pos].trim();
        let mut val_part = line[eq_pos + 1..].trim().to_string();

        // Accumulate multi-line arrays or inline tables when brackets are still open.
        while has_unclosed_delimiters(&val_part) && idx < lines.len() {
            let next_line = strip_comment(lines[idx]).trim();
            idx += 1;
            if !next_line.is_empty() {
                val_part.push(' ');
                val_part.push_str(next_line);
            }
        }

        let key_path = split_key_path(key_part)?;
        if key_path.is_empty() {
            return Err(format!("line {}: empty key name", line_no));
        }

        let value = parse_toml_value(val_part.trim())
            .map_err(|e| format!("line {}: {}", line_no, e))?;

        let target = if in_array_table {
            get_last_array_table_mut(&mut root, &current_path)?
        } else {
            ensure_table_path(&mut root, &current_path)?
        };
        insert_key_path(target, &key_path, value)?;
    }

    Ok(ConfigValue::Table(root))
}

fn strip_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;

    for (i, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            }
        } else if in_single {
            if ch == '\'' {
                in_single = false;
            }
        } else {
            match ch {
                '"' => in_double = true,
                '\'' => in_single = true,
                '#' => return &line[..i],
                _ => {}
            }
        }
    }
    line
}

fn find_top_level_char(s: &str, target: char) -> Option<usize> {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut depth = 0usize;

    for (i, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            }
        } else if in_single {
            if ch == '\'' {
                in_single = false;
            }
        } else {
            match ch {
                '"' => in_double = true,
                '\'' => in_single = true,
                '[' | '{' => depth += 1,
                ']' | '}' => depth = depth.saturating_sub(1),
                c if c == target && depth == 0 => return Some(i),
                _ => {}
            }
        }
    }
    None
}

fn has_unclosed_delimiters(s: &str) -> bool {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut brackets = 0i32;
    let mut braces = 0i32;

    for ch in s.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            }
        } else if in_single {
            if ch == '\'' {
                in_single = false;
            }
        } else {
            match ch {
                '"' => in_double = true,
                '\'' => in_single = true,
                '[' => brackets += 1,
                ']' => brackets -= 1,
                '{' => braces += 1,
                '}' => braces -= 1,
                _ => {}
            }
        }
    }
    brackets > 0 || braces > 0
}

fn split_key_path(raw: &str) -> Result<Vec<String>, String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;

    for ch in raw.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        if in_double {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            } else {
                current.push(ch);
            }
        } else if in_single {
            if ch == '\'' {
                in_single = false;
            } else {
                current.push(ch);
            }
        } else {
            match ch {
                '"' => in_double = true,
                '\'' => in_single = true,
                '.' => {
                    let seg = current.trim().to_string();
                    if seg.is_empty() {
                        return Err(format!("invalid dotted key '{}'", raw));
                    }
                    parts.push(seg);
                    current.clear();
                }
                _ => current.push(ch),
            }
        }
    }

    if in_double || in_single {
        return Err(format!("unclosed quote in key '{}'", raw));
    }

    let last = current.trim().to_string();
    if !last.is_empty() {
        parts.push(last);
    }
    Ok(parts)
}

fn ensure_table_path<'a>(
    mut current: &'a mut BTreeMap<String, ConfigValue>,
    path: &[String],
) -> Result<&'a mut BTreeMap<String, ConfigValue>, String> {
    for segment in path {
        let entry = current
            .entry(segment.clone())
            .or_insert_with(|| ConfigValue::Table(BTreeMap::new()));
        match entry {
            ConfigValue::Table(map) => current = map,
            _ => {
                return Err(format!(
                    "key '{}' already exists as a non-table value",
                    segment
                ));
            }
        }
    }
    Ok(current)
}

fn push_array_table(root: &mut BTreeMap<String, ConfigValue>, path: &[String]) -> Result<(), String> {
    let (last, parents) = path
        .split_last()
        .ok_or_else(|| "empty array-of-tables path".to_string())?;
    let parent_table = ensure_table_path(root, parents)?;
    let entry = parent_table
        .entry(last.clone())
        .or_insert_with(|| ConfigValue::Array(Vec::new()));
    match entry {
        ConfigValue::Array(items) => {
            items.push(ConfigValue::Table(BTreeMap::new()));
            Ok(())
        }
        _ => Err(format!(
            "key '{}' already exists as a non-array value",
            last
        )),
    }
}

fn get_last_array_table_mut<'a>(
    root: &'a mut BTreeMap<String, ConfigValue>,
    path: &[String],
) -> Result<&'a mut BTreeMap<String, ConfigValue>, String> {
    let (last, parents) = path
        .split_last()
        .ok_or_else(|| "empty array-of-tables path".to_string())?;
    let parent_table = ensure_table_path(root, parents)?;
    match parent_table.get_mut(last) {
        Some(ConfigValue::Array(items)) => match items.last_mut() {
            Some(ConfigValue::Table(map)) => Ok(map),
            _ => Err(format!("array table '{}' has no table entry", last)),
        },
        _ => Err(format!("array table '{}' not found", last)),
    }
}

fn insert_key_path(
    table: &mut BTreeMap<String, ConfigValue>,
    path: &[String],
    value: ConfigValue,
) -> Result<(), String> {
    let (last, parents) = path
        .split_last()
        .ok_or_else(|| "empty key path".to_string())?;
    let target = ensure_table_path(table, parents)?;
    target.insert(last.clone(), value);
    Ok(())
}

fn parse_toml_value(raw: &str) -> Result<ConfigValue, String> {
    if raw.is_empty() {
        return Err("missing value".to_string());
    }

    if raw == "true" {
        return Ok(ConfigValue::Bool(true));
    }
    if raw == "false" {
        return Ok(ConfigValue::Bool(false));
    }

    if let Some(rest) = raw.strip_prefix('"') {
        return parse_double_quoted(rest).map(ConfigValue::String);
    }

    if let Some(rest) = raw.strip_prefix('\'') {
        let Some(inner) = rest.strip_suffix('\'') else {
            return Err("unclosed single-quoted string".to_string());
        };
        return Ok(ConfigValue::String(inner.to_string()));
    }

    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let mut items = Vec::new();
        for part in split_top_level_commas(inner) {
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                items.push(parse_toml_value(trimmed)?);
            }
        }
        return Ok(ConfigValue::Array(items));
    }

    if let Some(inner) = raw.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        let mut map = BTreeMap::new();
        for part in split_top_level_commas(inner) {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some(eq_pos) = find_top_level_char(trimmed, '=') else {
                return Err(format!("invalid inline table entry '{}'", trimmed));
            };
            let k_path = split_key_path(trimmed[..eq_pos].trim())?;
            let v = parse_toml_value(trimmed[eq_pos + 1..].trim())?;
            insert_key_path(&mut map, &k_path, v)?;
        }
        return Ok(ConfigValue::Table(map));
    }

    let cleaned = raw.replace('_', "");
    if let Ok(int_val) = cleaned.parse::<i64>() {
        return Ok(ConfigValue::Int(int_val));
    }
    if let Ok(float_val) = cleaned.parse::<f64>() {
        return Ok(ConfigValue::Float(float_val));
    }

    // Fallback for TOML dates/times or bare literals as strings
    Ok(ConfigValue::String(raw.to_string()))
}

fn parse_double_quoted(rest: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = rest.chars();
    let mut closed = false;

    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => return Err("unterminated escape sequence".to_string()),
            }
        } else if ch == '"' {
            closed = true;
            break;
        } else {
            out.push(ch);
        }
    }

    if !closed || !chars.as_str().trim().is_empty() {
        return Err("unclosed or malformed double-quoted string".to_string());
    }
    Ok(out)
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut depth = 0usize;

    for (i, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double = false;
            }
        } else if in_single {
            if ch == '\'' {
                in_single = false;
            }
        } else {
            match ch {
                '"' => in_double = true,
                '\'' => in_single = true,
                '[' | '{' => depth += 1,
                ']' | '}' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    parts.push(&s[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    parts.push(&s[start..]);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cargo_toml_style_document() {
        let toml = r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
"#;
        let parsed = parse_toml(toml).expect("should parse TOML");
        if let ConfigValue::Table(root) = parsed {
            assert!(root.contains_key("package"));
            assert!(root.contains_key("dependencies"));
        } else {
            panic!("expected root table");
        }
    }
}
