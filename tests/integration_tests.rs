use toml_diff::{
    diff_values, format_diffs, parse_config, DiffOptions, InputFormat, OutputFormat,
};

#[test]
fn semantic_diff_of_cargo_toml_ignores_formatting_and_order() {
    let old_toml = r#"
# Baseline manifest
[package]
edition = "2021"
name = "sample"
version = "0.1.0"

[dependencies]
serde = { version = "1.0.190", features = ["derive"] }
anyhow = "1.0"
"#;

    let new_toml = r#"
[package]
name = "sample"
version = "0.2.0"
edition = "2021"

[dependencies]
serde = { features = ["derive", "rc"], version = "1.0.200" }
thiserror = "2.0"
"#;

    let old_val = parse_config("Cargo.toml", old_toml, InputFormat::Auto).unwrap();
    let new_val = parse_config("Cargo.toml", new_toml, InputFormat::Auto).unwrap();

    let diffs = diff_values(&old_val, &new_val, &DiffOptions::default());

    assert!(diffs
        .iter()
        .any(|d| d.kind() == "changed" && d.path() == "package.version"));
    assert!(diffs
        .iter()
        .any(|d| d.kind() == "changed" && d.path() == "dependencies.serde.version"));
    assert!(diffs
        .iter()
        .any(|d| d.kind() == "added" && d.path() == "dependencies.serde.features[1]"));
    assert!(diffs
        .iter()
        .any(|d| d.kind() == "removed" && d.path() == "dependencies.anyhow"));
    assert!(diffs
        .iter()
        .any(|d| d.kind() == "added" && d.path() == "dependencies.thiserror"));

    let json_out = format_diffs(&diffs, OutputFormat::Json);
    assert!(json_out.contains("\"kind\": \"changed\""));
    assert!(json_out.contains("dependencies.serde.version"));
}

#[test]
fn ignore_paths_and_array_order_options_work() {
    let old_json = r#"{"version": "1.0", "tags": ["rust", "cli"], "port": 8080}"#;
    let new_json = r#"{"port": 8080, "tags": ["cli", "rust"], "version": "2.0"}"#;

    let old_val = parse_config("config.json", old_json, InputFormat::Auto).unwrap();
    let new_val = parse_config("config.json", new_json, InputFormat::Auto).unwrap();

    let options = DiffOptions {
        ignore_paths: vec!["version".to_string()],
        ignore_array_order: true,
    };

    let diffs = diff_values(&old_val, &new_val, &options);
    assert!(diffs.is_empty(), "expected no diffs, got {:?}", diffs);
}
