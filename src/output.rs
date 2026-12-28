use crate::diff::DiffEntry;
use crate::value::escape_str;

/// Supported output formats for `toml-diff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
    Github,
}

impl OutputFormat {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "text" => Ok(OutputFormat::Text),
            "json" => Ok(OutputFormat::Json),
            "github" => Ok(OutputFormat::Github),
            other => Err(format!(
                "unsupported output format '{}': expected text, json, or github",
                other
            )),
        }
    }
}

/// Renders diff entries in the requested format.
pub fn format_diffs(diffs: &[DiffEntry], format: OutputFormat) -> String {
    match format {
        OutputFormat::Text => format_text(diffs),
        OutputFormat::Json => format_json(diffs),
        OutputFormat::Github => format_github(diffs),
    }
}

fn format_text(diffs: &[DiffEntry]) -> String {
    if diffs.is_empty() {
        return "No semantic differences found.\n".to_string();
    }

    let mut out = String::new();
    for entry in diffs {
        match entry {
            DiffEntry::Added { path, value } => {
                out.push_str(&format!("+ {} = {}\n", path, value));
            }
            DiffEntry::Removed { path, value } => {
                out.push_str(&format!("- {} = {}\n", path, value));
            }
            DiffEntry::Changed { path, old, new } => {
                out.push_str(&format!("~ {}: {} -> {}\n", path, old, new));
            }
        }
    }
    out.push_str(&format!("\n{} difference(s) found.\n", diffs.len()));
    out
}

fn format_github(diffs: &[DiffEntry]) -> String {
    let mut out = String::new();
    for entry in diffs {
        let msg = match entry {
            DiffEntry::Added { path, value } => format!("Added {} = {}", path, value),
            DiffEntry::Removed { path, value } => format!("Removed {} = {}", path, value),
            DiffEntry::Changed { path, old, new } => {
                format!("Changed {}: {} -> {}", path, old, new)
            }
        };
        out.push_str(&format!("::notice title=toml-diff::{} \n", msg));
    }
    out
}

fn format_json(diffs: &[DiffEntry]) -> String {
    let mut out = String::from("[\n");
    for (idx, entry) in diffs.iter().enumerate() {
        let line = match entry {
            DiffEntry::Added { path, value } => format!(
                "  {{\"kind\": \"added\", \"path\": \"{}\", \"value\": \"{}\"}}",
                escape_str(path),
                escape_str(&value.to_compact_string())
            ),
            DiffEntry::Removed { path, value } => format!(
                "  {{\"kind\": \"removed\", \"path\": \"{}\", \"value\": \"{}\"}}",
                escape_str(path),
                escape_str(&value.to_compact_string())
            ),
            DiffEntry::Changed { path, old, new } => format!(
                "  {{\"kind\": \"changed\", \"path\": \"{}\", \"old\": \"{}\", \"new\": \"{}\"}}",
                escape_str(path),
                escape_str(&old.to_compact_string()),
                escape_str(&new.to_compact_string())
            ),
        };
        out.push_str(&line);
        if idx + 1 < diffs.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("]\n");
    out
}
