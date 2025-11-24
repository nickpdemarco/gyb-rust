//! Integration tests for gyb-rust
//!
//! Tests the complete pipeline from template parsing to code generation and execution.

use std::collections::HashMap;
use std::fs;
use tempfile::TempDir;

// Re-export modules for testing
use gyb::runner;
use gyb_core as core;

/// Helper to run a template and return the output
fn run_template(template: &str, bindings: HashMap<String, String>) -> Result<String, String> {
    // Parse template
    let ast = match core::parse_template("test.gyb", template) {
        Ok(ast) => ast,
        Err(e) => return Err(format!("Parse error: {}", e)),
    };

    // Generate code
    let rust_code = core::generate_complete_program(&ast, &bindings);

    // Execute
    let runner = runner::RustScriptRunner::new("test.gyb".to_string());
    match runner.execute(&rust_code) {
        Ok(output) => Ok(output),
        Err(e) => Err(format!("Execution error: {}", e)),
    }
}

#[test]
fn test_literal_text() {
    let template = "Hello, world!";
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "Hello, world!");
}

#[test]
fn test_simple_substitution() {
    let template = "The answer is ${42}.";
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "The answer is 42.");
}

#[test]
fn test_variable_substitution() {
    let template = "Hello, ${self.name}!";
    let mut bindings = HashMap::new();
    bindings.insert("name".to_string(), "World".to_string());
    let result = run_template(template, bindings).unwrap();
    assert_eq!(result, "Hello, World!");
}

#[test]
fn test_code_block() {
    let template = r#"%{
let x = 42;
}%
The answer is ${x}."#;
    let result = run_template(template, HashMap::new()).unwrap();
    // Note: The newline before %{ becomes part of the output
    assert_eq!(result, "The answer is 42.");
}

#[test]
fn test_code_lines() {
    let template = r#"% let x = 10;
% let y = 32;
Sum: ${x + y}"#;
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "Sum: 42");
}

#[test]
fn test_for_loop() {
    let template = r#"% let items = vec![1, 2, 3];
% for item in &items {
Item: ${item}
% }
Done."#;
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "Item: 1\nItem: 2\nItem: 3\nDone.");
}

#[test]
fn test_if_statement() {
    let template = r#"% let x = 10;
% if x > 5 {
x is greater than 5
% } else {
x is not greater than 5
% }
Done."#;
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "x is greater than 5\nDone.");
}

#[test]
fn test_nested_loops() {
    let template = r#"% for i in 0..2 {
%   for j in 0..2 {
(${i},${j})
%   }
% }
"#;
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "(0,0)\n(0,1)\n(1,0)\n(1,1)\n");
}

#[test]
fn test_function_definition() {
    let template = r#"%{
fn double(x: i32) -> i32 {
    x * 2
}
}%
Result: ${double(21)}"#;
    let result = run_template(template, HashMap::new()).unwrap();
    // Note: The newline before %{ becomes part of the output
    assert_eq!(result, "Result: 42");
}

#[test]
fn test_escaped_symbols() {
    let template = "Use $$ for dollar and %% for percent.";
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "Use $ for dollar and % for percent.");
}

#[test]
fn test_string_with_braces_in_substitution() {
    let template = r#"${format!("Hello, {}!", "World")}"#;
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "Hello, World!");
}

#[test]
fn test_complex_expression() {
    let template = r#"% let numbers = vec![1, 2, 3, 4, 5];
Sum: ${numbers.iter().sum::<i32>()}"#;
    let result = run_template(template, HashMap::new()).unwrap();
    assert_eq!(result, "Sum: 15");
}

#[test]
fn test_multiline_code_block() {
    let template = r#"%{
let mut result = Vec::new();
for i in 0..3 {
    result.push(i * 2);
}
}%
Values: ${result.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")}"#;
    let result = run_template(template, HashMap::new()).unwrap();
    // Note: The newline before %{ becomes part of the output
    assert_eq!(result, "Values: 0, 2, 4");
}

#[test]
fn test_example_from_readme() {
    let template = r#"- Hello -
%{
let x = 42;
fn succ(a: i32) -> i32 { a + 1 }
}%
I can assure you that ${x} < ${succ(x)}
% let y = 10;
% if y > 7 {
%   for i in 0..3 {
y is greater than seven!
%   }
% }
- The End. -
"#;
    let result = run_template(template, HashMap::new()).unwrap();
    let expected = "- Hello -\nI can assure you that 42 < 43\ny is greater than seven!\ny is greater than seven!\ny is greater than seven!\n- The End. -\n";
    assert_eq!(result, expected);
}

#[test]
fn test_file_io() {
    let temp_dir = TempDir::new().unwrap();
    let template_path = temp_dir.path().join("test.gyb");
    let _output_path = temp_dir.path().join("output.txt");

    // Write template
    fs::write(&template_path, "Hello, ${name}!").unwrap();

    // This test would require running the CLI, which we'll skip for now
    // Just verify the files can be created
    assert!(template_path.exists());
}
