//! GYB-Rust template processor.
//!
//! A gyb (Generate Your Boilerplate) template processor for Rust, supporting
//! both CLI and compile-time template processing.
//!
//! # CLI Mode
//!
//! Process templates from the command line:
//!
//! ```bash
//! gyb template.gyb -o output.rs
//! ```
//!
//! # Library Mode
//!
//! Use `#[derive(GybTemplate)]` for compile-time templates:
//!
//! ```rust,ignore
//! use gyb::GybTemplate;
//!
//! #[derive(GybTemplate)]
//! #[template(path = "hello.gyb")]
//! struct HelloTemplate {
//!     name: String,
//! }
//!
//! let tmpl = HelloTemplate { name: "World".to_string() };
//! println!("{}", tmpl.render().unwrap());
//! ```

pub mod runner;
pub mod template;

// Re-export core types from gyb-core
pub use gyb_core::{parse_template, ASTNode, Lines, AST};
pub use template::Template;

// Re-export derive macro when feature is enabled
#[cfg(feature = "derive")]
pub use gyb_derive::GybTemplate;
