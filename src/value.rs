use std::collections::BTreeMap;
use std::fmt;

/// A normalized configuration value parsed from TOML or JSON.
#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Array(Vec<ConfigValue>),
    Table(BTreeMap<String, ConfigValue>),
}

impl ConfigValue {
    /// Returns a compact, deterministic representation suitable for diff output.
    pub fn to_compact_string(&self) -> String {
        match self {
            ConfigValue::Null => "null".to_string(),
            ConfigValue::Bool(b) => b.to_string(),
            ConfigValue::Int(i) => i.to_string(),
            ConfigValue::Float(f) => f.to_string(),
            ConfigValue::String(s) => format!("\"{}\"", escape_str(s)),
            ConfigValue::Array(items) => {
                let parts: Vec<String> = items.iter().map(ConfigValue::to_compact_string).collect();
                format!("[{}]", parts.join(", "))
            }
            ConfigValue::Table(map) => {
                let parts: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("{} = {}", k, v.to_compact_string()))
                    .collect();
                format!("{{ {} }}", parts.join(", "))
            }
        }
    }
}

impl fmt::Display for ConfigValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_compact_string())
    }
}

pub fn escape_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}
