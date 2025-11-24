//! Rust script runner.
//!
//! Compiles and executes generated Rust code using `rustc`.

use anyhow::{Context, Result};
use std::fs;
use std::process::Command;
use uuid::Uuid;

/// Compiles and runs Rust code.
pub struct RustScriptRunner {
    /// Source filename for error messages.
    filename: String,
}

impl RustScriptRunner {
    /// Creates a new runner.
    pub fn new(filename: String) -> Self {
        Self { filename }
    }

    /// Compiles and executes Rust code, returning stdout.
    ///
    /// Creates temporary files for compilation, then cleans them up.
    /// Line endings in output are normalized to Unix style.
    ///
    /// - Precondition: `rustc` is available in PATH.
    pub fn execute(&self, rust_code: &str) -> Result<String> {
        let temp_dir = std::env::temp_dir();
        let uuid = Uuid::new_v4();

        // Create temporary files
        let source_file = temp_dir.join(format!("gyb_{}.rs", uuid));
        let executable = if cfg!(windows) {
            temp_dir.join(format!("gyb_{}.exe", uuid))
        } else {
            temp_dir.join(format!("gyb_{}", uuid))
        };

        // Write source file
        fs::write(&source_file, rust_code).context("Failed to write temporary Rust source file")?;

        // Compile with rustc
        let compile_result = Command::new("rustc")
            .arg(&source_file)
            .arg("-o")
            .arg(&executable)
            .arg("--edition")
            .arg("2021")
            .output()
            .context("Failed to run rustc")?;

        // Clean up source file
        if let Err(e) = fs::remove_file(&source_file) {
            eprintln!("Warning: Failed to remove temporary source file: {}", e);
        }

        if !compile_result.status.success() {
            let stderr = String::from_utf8_lossy(&compile_result.stderr);
            return Err(anyhow::anyhow!(
                "Failed to compile generated code from {}:\n{}",
                self.filename,
                stderr
            ));
        }

        // Run the executable
        let run_result = Command::new(&executable)
            .output()
            .context("Failed to run compiled executable")?;

        // Clean up executable
        if let Err(e) = fs::remove_file(&executable) {
            eprintln!("Warning: Failed to remove temporary executable: {}", e);
        }

        if !run_result.status.success() {
            let stderr = String::from_utf8_lossy(&run_result.stderr);
            return Err(anyhow::anyhow!(
                "Execution failed for {}:\n{}",
                self.filename,
                stderr
            ));
        }

        let stdout = String::from_utf8(run_result.stdout).context("Output is not valid UTF-8")?;

        Ok(normalize_line_endings(&stdout))
    }
}

/// Normalizes line endings to Unix style.
///
/// Converts CRLF to LF for cross-platform consistency.
fn normalize_line_endings(s: &str) -> String {
    s.replace("\r\n", "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute_simple_program() {
        let runner = RustScriptRunner::new("test".to_string());
        let code = r#"
fn main() {
    print!("Hello, world!");
}
"#;
        let result = runner.execute(code).unwrap();
        assert_eq!(result, "Hello, world!");
    }

    #[test]
    fn test_execute_with_variables() {
        let runner = RustScriptRunner::new("test".to_string());
        let code = r#"
fn main() {
    let x = 42;
    print!("The answer is {}", x);
}
"#;
        let result = runner.execute(code).unwrap();
        assert_eq!(result, "The answer is 42");
    }

    #[test]
    fn test_execute_with_loops() {
        let runner = RustScriptRunner::new("test".to_string());
        let code = r#"
fn main() {
    for i in 0..3 {
        print!("{}", i);
    }
}
"#;
        let result = runner.execute(code).unwrap();
        assert_eq!(result, "012");
    }

    #[test]
    fn test_compile_error() {
        let runner = RustScriptRunner::new("test".to_string());
        let code = r#"
fn main() {
    let x = "not a number";
    let y: i32 = x; // Type error
}
"#;
        let result = runner.execute(code);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Failed to compile"));
    }

    #[test]
    fn test_normalize_line_endings() {
        assert_eq!(normalize_line_endings("hello\r\nworld"), "hello\nworld");
        assert_eq!(normalize_line_endings("hello\nworld"), "hello\nworld");
        assert_eq!(normalize_line_endings("hello"), "hello");
    }
}
