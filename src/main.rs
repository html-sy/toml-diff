use std::env;
use std::fs;
use std::process::ExitCode;

use toml_diff::{diff_values, format_diffs, parse_config, DiffOptions, InputFormat, OutputFormat};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "\
toml-diff — Fast, zero-dependency semantic diff tool for TOML and JSON files

USAGE:
    toml-diff [OPTIONS] <OLD_FILE> <NEW_FILE>

ARGS:
    <OLD_FILE>    Path to the baseline TOML or JSON file
    <NEW_FILE>    Path to the updated TOML or JSON file

OPTIONS:
    -f, --format <FORMAT>     Output format: text, json, github [default: text]
    -i, --input <TYPE>        Input parser: auto, toml, json [default: auto]
        --ignore <PATH>       Ignore a key path prefix (repeatable, e.g. --ignore package.version)
        --ignore-array-order  Compare arrays without regard to element order
    -e, --exit-code           Exit with code 1 when differences are found (useful in CI)
    -h, --help                Print help information
    -V, --version             Print version information
";

struct CliArgs {
    old_file: String,
    new_file: String,
    output_format: OutputFormat,
    input_format: InputFormat,
    options: DiffOptions,
    exit_code_on_diff: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cli = match parse_args(&args) {
        Ok(Some(c)) => c,
        Ok(None) => return ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {}", msg);
            eprintln!("Run `toml-diff --help` for usage.");
            return ExitCode::from(2);
        }
    };

    let old_text = match fs::read_to_string(&cli.old_file) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: failed to read '{}': {}", cli.old_file, err);
            return ExitCode::from(2);
        }
    };

    let new_text = match fs::read_to_string(&cli.new_file) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: failed to read '{}': {}", cli.new_file, err);
            return ExitCode::from(2);
        }
    };

    let old_val = match parse_config(&cli.old_file, &old_text, cli.input_format) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("error: failed to parse '{}': {}", cli.old_file, err);
            return ExitCode::from(2);
        }
    };

    let new_val = match parse_config(&cli.new_file, &new_text, cli.input_format) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("error: failed to parse '{}': {}", cli.new_file, err);
            return ExitCode::from(2);
        }
    };

    let diffs = diff_values(&old_val, &new_val, &cli.options);
    print!("{}", format_diffs(&diffs, cli.output_format));

    if cli.exit_code_on_diff && !diffs.is_empty() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn parse_args(args: &[String]) -> Result<Option<CliArgs>, String> {
    let mut positional = Vec::new();
    let mut output_format = OutputFormat::Text;
    let mut input_format = InputFormat::Auto;
    let mut options = DiffOptions::default();
    let mut exit_code_on_diff = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print!("{}", HELP);
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("toml-diff {}", VERSION);
                return Ok(None);
            }
            "-f" | "--format" => {
                let Some(val) = args.get(i + 1) else {
                    return Err("missing value for --format".to_string());
                };
                output_format = OutputFormat::parse(val)?;
                i += 2;
            }
            "-i" | "--input" => {
                let Some(val) = args.get(i + 1) else {
                    return Err("missing value for --input".to_string());
                };
                input_format = InputFormat::parse(val)?;
                i += 2;
            }
            "--ignore" => {
                let Some(val) = args.get(i + 1) else {
                    return Err("missing value for --ignore".to_string());
                };
                options.ignore_paths.push(val.clone());
                i += 2;
            }
            "--ignore-array-order" => {
                options.ignore_array_order = true;
                i += 1;
            }
            "-e" | "--exit-code" => {
                exit_code_on_diff = true;
                i += 1;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option '{}'", flag));
            }
            arg => {
                positional.push(arg.to_string());
                i += 1;
            }
        }
    }

    if positional.len() != 2 {
        return Err(format!(
            "expected exactly 2 file arguments (<OLD_FILE> <NEW_FILE>), got {}",
            positional.len()
        ));
    }

    Ok(Some(CliArgs {
        old_file: positional[0].clone(),
        new_file: positional[1].clone(),
        output_format,
        input_format,
        options,
        exit_code_on_diff,
    }))
}
