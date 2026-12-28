//! `toml-diff` — Fast, zero-dependency semantic diff tool for TOML and JSON configuration files.

pub mod diff;
pub mod json_parser;
pub mod output;
pub mod toml_parser;
pub mod value;

pub use diff::{diff_values, DiffEntry, DiffOptions};
pub use json_parser::parse_json;
pub use output::{format_diffs, OutputFormat};
pub use toml_parser::parse_toml;
pub use value::ConfigValue;

/// Supported input document formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    Auto,
    Toml,
    Json,
}

impl InputFormat {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "auto" => Ok(InputFormat::Auto),
            "toml" => Ok(InputFormat::Toml),
            "json" => Ok(InputFormat::Json),
            other => Err(format!(
                "unsupported input format '{}': expected auto, toml, or json",
                other
            )),
        }
    }
}

/// Parses configuration text using the specified format or file extension auto-detection.
pub fn parse_config(
    file_name: &str,
    content: &str,
    format: InputFormat,
) -> Result<ConfigValue, String> {
    let resolved = match format {
        InputFormat::Auto => {
            if file_name.to_ascii_lowercase().ends_with(".json") {
                InputFormat::Json
            } else {
                InputFormat::Toml
            }
        }
        other => other,
    };

    match resolved {
        InputFormat::Json => parse_json(content),
        InputFormat::Toml | InputFormat::Auto => parse_toml(content),
    }
}
