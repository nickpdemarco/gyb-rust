//! GYB-Rust: Generate Your Boilerplate in Rust.
//!
//! A template processor that executes embedded Rust code to generate text output.

use anyhow::{Context, Result};
use clap::Parser as ClapParser;
use gyb::runner;
use gyb_core as core;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// Source or destination for I/O operations.
#[derive(Debug, Clone, Default)]
enum IoSource {
    /// A file path.
    File(PathBuf),
    /// Standard input/output.
    #[default]
    Pipe,
}

impl FromStr for IoSource {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Handle the Display round-trip case (clap converts default to string and back)
        if s == "<pipe>" {
            Ok(IoSource::Pipe)
        } else {
            // Any other string is treated as a file path
            Ok(IoSource::File(PathBuf::from(s)))
        }
    }
}

impl fmt::Display for IoSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IoSource::File(path) => write!(f, "{}", path.display()),
            IoSource::Pipe => write!(f, "<pipe>"),
        }
    }
}

#[derive(ClapParser, Debug)]
#[command(name = "gyb-rust")]
#[command(author, version, about, long_about = None)]
#[command(after_help = r#"TEMPLATE SYNTAX:
  A GYB template consists of the following elements:

  - Literal text which is inserted directly into the output

  - %% or $$ in literal text, which insert literal '%' and '$' symbols respectively.

  - Substitutions of the form ${...}. The Rust expression is converted to a string
    and the result is inserted into the output.

  - Rust code delimited by %{...}%. Typically used to inject definitions (functions,
    variables) into the evaluation context of the template.

  - Lines beginning with optional whitespace followed by a single '%' and Rust code.
    %-lines use Rust's brace syntax for nesting.

  - Lines with '% }' close constructs opened by %-lines (Rust uses braces, not %end).

EXAMPLE:
  %{ let x = 42; }%
  % let items = vec![1, 2, 3];
  % for item in &items {
  Item: ${item}
  % }
  The answer is ${x}.
"#)]
struct Args {
    /// Path to GYB template file (omit for stdin)
    #[arg(default_value_t = IoSource::default())]
    source: IoSource,

    /// Output file (omit for stdout)
    #[arg(short, long, default_value_t = IoSource::default())]
    output: IoSource,

    /// Variable bindings in the form NAME=VALUE
    #[arg(short = 'D', value_name = "NAME=VALUE")]
    defines: Vec<String>,

    /// Dump the parsed template AST to stdout
    #[arg(long)]
    dump: bool,

    /// Dump the generated Rust code to stdout (without executing)
    #[arg(long)]
    dump_code: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Parse variable bindings
    let bindings = parse_bindings(&args.defines).context("Failed to parse variable bindings")?;

    // Read template
    let (template, filename) = read_template(&args.source).context("Failed to read template")?;

    // Parse template into AST
    let ast = core::parse_template(&filename, &template).context("Failed to parse template")?;

    // Dump AST if requested
    if args.dump {
        println!("{:#?}", ast);
        return Ok(());
    }

    // Generate code
    let rust_code = core::generate_complete_program(&ast, &bindings);

    // Dump code if requested
    if args.dump_code {
        println!("{}", rust_code);
        return Ok(());
    }

    // Change to template's directory for relative imports (if reading from file)
    if let IoSource::File(ref path) = args.source {
        if let Some(parent) = path.parent() {
            if parent != Path::new("") {
                std::env::set_current_dir(parent)
                    .context("Failed to change to template directory")?;
            }
        }
    }

    // Execute the generated code
    let runner = runner::RustScriptRunner::new(filename);
    let output = runner
        .execute(&rust_code)
        .context("Failed to execute generated code")?;

    // Write output
    write_output(&args.output, &output).context("Failed to write output")?;

    Ok(())
}

/// Parses variable bindings from command-line arguments.
///
/// Each binding should be in the form `NAME=VALUE`.
fn parse_bindings(defines: &[String]) -> Result<HashMap<String, String>> {
    let mut bindings = HashMap::new();

    for define in defines {
        let parts: Vec<&str> = define.splitn(2, '=').collect();
        if parts.len() != 2 {
            anyhow::bail!("Invalid binding format: '{}'. Expected NAME=VALUE", define);
        }
        bindings.insert(parts[0].to_string(), parts[1].to_string());
    }

    Ok(bindings)
}

/// Reads a template from a file or stdin.
///
/// Returns the template content and filename (or "stdin").
fn read_template(source: &IoSource) -> Result<(String, String)> {
    match source {
        IoSource::Pipe => {
            // Read from stdin
            let mut template = String::new();
            io::stdin()
                .read_to_string(&mut template)
                .context("Failed to read from stdin")?;
            Ok((template, "stdin".to_string()))
        }
        IoSource::File(path) => {
            // Read from file
            let template = fs::read_to_string(path)
                .with_context(|| format!("Failed to read template file '{}'", path.display()))?;
            Ok((template, path.to_string_lossy().to_string()))
        }
    }
}

/// Writes output to a file or stdout.
fn write_output(dest: &IoSource, content: &str) -> Result<()> {
    match dest {
        IoSource::Pipe => {
            // Write to stdout
            io::stdout()
                .write_all(content.as_bytes())
                .context("Failed to write to stdout")?;
        }
        IoSource::File(path) => {
            // Write to file
            fs::write(path, content)
                .with_context(|| format!("Failed to write output file '{}'", path.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_bindings() {
        let defines = vec!["x=42".to_string(), "name=World".to_string()];
        let bindings = parse_bindings(&defines).unwrap();

        assert_eq!(bindings.get("x"), Some(&"42".to_string()));
        assert_eq!(bindings.get("name"), Some(&"World".to_string()));
    }

    #[test]
    fn test_parse_bindings_invalid() {
        let defines = vec!["invalid".to_string()];
        assert!(parse_bindings(&defines).is_err());
    }

    #[test]
    fn test_parse_bindings_with_equals_in_value() {
        let defines = vec!["url=http://example.com?a=b".to_string()];
        let bindings = parse_bindings(&defines).unwrap();
        assert_eq!(
            bindings.get("url"),
            Some(&"http://example.com?a=b".to_string())
        );
    }
}
