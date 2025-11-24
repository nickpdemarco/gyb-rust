//! Core parsing functionality for gyb-rust.
//!
//! Provides template parsing, tokenization, AST construction, and code generation
//! for both the gyb-rust CLI and the gyb-rust-derive macro.
//!
//! The typical workflow is:
//! 1. Tokenize template text using [`TemplateTokenizer`]
//! 2. Parse tokens into an AST using [`parse_template`]
//! 3. Generate Rust code from the AST using code generation functions
//!
//! All operations are designed to preserve source positions for accurate error reporting.

pub mod ast;
pub mod codegen;
pub mod string_utils;
pub mod tokenization;

// Re-export commonly used types for convenience
pub use ast::{parse_template, ASTNode, CodeNode, LiteralNode, SubstitutionNode, AST};
pub use codegen::{generate_complete_program, generate_render_body, generate_render_impl};
pub use string_utils::Lines;
pub use tokenization::{
    extract_code_block_content, extract_code_from_lines, TemplateToken, TemplateTokenizer,
    TokenKind,
};
