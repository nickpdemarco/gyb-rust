//! Unified code generation for CLI and proc macro.
//!
//! Generates Rust code from AST nodes using a single template body generator
//! with thin wrappers for different use cases.

use crate::{ASTNode, AST};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::HashMap;

/// Generates a render body that accumulates output into a String.
pub fn generate_render_body(ast: &AST) -> String {
    let mut code = String::new();
    code.push_str("let mut __output = String::new();\n");

    for node in ast {
        match node {
            ASTNode::Literal(lit) => {
                if !lit.text.is_empty() {
                    let escaped = escape_for_rust_string(&lit.text);
                    code.push_str(&format!("__output.push_str(\"{}\");\n", escaped));
                }
            }
            ASTNode::Substitution(sub) => {
                code.push_str(&format!(
                    "__output.push_str(&format!(\"{{}}\", {}));\n",
                    sub.expression
                ));
            }
            ASTNode::Code(code_node) => {
                code.push_str(&code_node.code);
                code.push('\n');
            }
        }
    }

    code.push_str("__output\n");
    code
}

/// Generates a complete CLI program with Context struct and main function.
///
/// Uses quote! for program structure validation while keeping the template
/// body as strings to handle incomplete code fragments.
///
/// Creates:
/// - Context struct with fields from bindings
/// - Context::render() method containing the template body
/// - main() function that instantiates Context and prints result
pub fn generate_complete_program(ast: &AST, bindings: &HashMap<String, String>) -> String {
    let body_str = generate_render_body(ast);
    let body_tokens: TokenStream = body_str.parse().unwrap();

    // Generate field definitions using quote (empty vec if no bindings)
    let fields: Vec<TokenStream> = bindings
        .keys()
        .map(|k| {
            let ident = format_ident!("{}", k);
            quote! { #ident: String }
        })
        .collect();

    let inits: Vec<TokenStream> = bindings
        .iter()
        .map(|(k, v)| {
            let ident = format_ident!("{}", k);
            quote! { #ident: #v.to_string() }
        })
        .collect();

    quote! {
        #[allow(dead_code)]
        struct Context {
            #(#fields),*
        }

        impl Context {
            fn render(&self) -> String {
                #body_tokens
            }
        }

        fn main() {
            let ctx = Context {
                #(#inits),*
            };
            print!("{}", ctx.render());
        }
    }
    .to_string()
}

/// Generates a render implementation for proc macros.
///
/// Wraps the unified template body in Ok() for Result<String, std::fmt::Error>
/// return type used by the derive macro.
pub fn generate_render_impl(ast: &AST) -> String {
    let body_str = generate_render_body(ast);
    let body_tokens: TokenStream = body_str.parse().unwrap();

    quote! {
        Ok({ #body_tokens })
    }
    .to_string()
}

/// Escapes a string for use in Rust string literals.
///
/// Handles:
/// - Backslashes and quotes for string literals
/// - Braces for format! macro syntax
/// - Control characters (newlines, tabs, etc.)
fn escape_for_rust_string(s: &str) -> String {
    s.chars()
        .flat_map(|ch| match ch {
            '\\' => vec!['\\', '\\'],
            '"' => vec!['\\', '"'],
            '{' => vec!['{', '{'],
            '}' => vec!['}', '}'],
            '\n' => vec!['\\', 'n'],
            '\r' => vec!['\\', 'r'],
            '\t' => vec!['\\', 't'],
            // e.g. "\u{0001}"
            ch if ch.is_control() => format!("\\u{{{{{:04x}}}}}", ch as u32).chars().collect(),
            ch => vec![ch],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CodeNode, LiteralNode, SubstitutionNode};

    #[test]
    fn test_escape_for_rust_string() {
        assert_eq!(escape_for_rust_string("hello"), "hello");
        assert_eq!(escape_for_rust_string("hello\nworld"), "hello\\nworld");
        assert_eq!(escape_for_rust_string("say \"hi\""), "say \\\"hi\\\"");
        assert_eq!(escape_for_rust_string("back\\slash"), "back\\\\slash");
        assert_eq!(escape_for_rust_string("braces {and}"), "braces {{and}}");
        assert_eq!(escape_for_rust_string("\x01"), "\\u{{0001}}");
    }

    #[test]
    fn test_generate_render_body() {
        let ast = vec![
            ASTNode::Literal(LiteralNode {
                text: "Hello, ".to_string(),
                start: 0,
            }),
            ASTNode::Substitution(SubstitutionNode {
                expression: "name".to_string(),
                start: 7,
            }),
        ];

        let body = generate_render_body(&ast);
        assert!(body.contains("let mut __output = String::new()"));
        assert!(body.contains("__output.push_str(\"Hello, \")"));
        assert!(body.contains("__output.push_str(&format!(\"{}\", name))"));
        assert!(body.contains("__output"));
    }

    #[test]
    fn test_generate_render_body_with_code() {
        let ast = vec![
            ASTNode::Code(CodeNode {
                code: "let x = 42;".to_string(),
                start: 0,
            }),
            ASTNode::Literal(LiteralNode {
                text: "Value: ".to_string(),
                start: 12,
            }),
            ASTNode::Substitution(SubstitutionNode {
                expression: "x".to_string(),
                start: 20,
            }),
        ];

        let body = generate_render_body(&ast);
        assert!(body.contains("let x = 42;"));
        assert!(body.contains("__output.push_str(\"Value: \")"));
        assert!(body.contains("__output.push_str(&format!(\"{}\", x))"));
    }

    #[test]
    fn test_generate_complete_program_no_bindings() {
        let ast = vec![ASTNode::Literal(LiteralNode {
            text: "Hello, world!".to_string(),
            start: 0,
        })];

        let program = generate_complete_program(&ast, &HashMap::new());
        assert!(program.contains("struct Context"));
        assert!(program.contains("fn render"));
        assert!(program.contains("String"));
        assert!(program.contains("fn main"));
        assert!(program.contains("let ctx"));
        assert!(program.contains("Context"));
        assert!(program.contains("print"));
    }

    #[test]
    fn test_generate_complete_program_with_bindings() {
        let ast = vec![ASTNode::Substitution(SubstitutionNode {
            expression: "self.name".to_string(),
            start: 0,
        })];

        let mut bindings = HashMap::new();
        bindings.insert("name".to_string(), "World".to_string());

        let program = generate_complete_program(&ast, &bindings);
        assert!(program.contains("struct Context"));
        assert!(program.contains("name"));
        assert!(program.contains("String"));
        assert!(program.contains("fn render"));
        assert!(program.contains("let ctx"));
        assert!(program.contains("Context"));
        assert!(program.contains("World"));
        assert!(program.contains("to_string"));
    }

    #[test]
    fn test_generate_render_impl() {
        let ast = vec![ASTNode::Literal(LiteralNode {
            text: "Hello".to_string(),
            start: 0,
        })];

        let impl_code = generate_render_impl(&ast);
        assert!(impl_code.contains("Ok"));
        // The body is parsed as TokenStream, so exact formatting varies
        assert!(impl_code.contains("__output"));
        assert!(impl_code.contains("String"));
        assert!(impl_code.contains("Hello"));
    }

    #[test]
    fn test_incomplete_code_fragments() {
        // Test that incomplete code fragments work (they're just strings)
        let ast = vec![
            ASTNode::Code(CodeNode {
                code: "for i in 0..3 {".to_string(),
                start: 0,
            }),
            ASTNode::Literal(LiteralNode {
                text: "Item\n".to_string(),
                start: 16,
            }),
            ASTNode::Code(CodeNode {
                code: "}".to_string(),
                start: 22,
            }),
        ];

        let body = generate_render_body(&ast);
        assert!(body.contains("for i in 0..3 {"));
        assert!(body.contains("__output.push_str(\"Item\\n\")"));
        assert!(body.contains("}"));
    }
}
