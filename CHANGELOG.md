# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2024-11-24

### Added

- Initial release of gyb, a Rust implementation of Apple's GYB template processor
- CLI mode for processing `.gyb` template files from command line or stdin/stdout
- Library mode with `#[derive(GybTemplate)]` for compile-time template processing
- Full Rust syntax support in templates with:
  - Substitutions: `${<rust-expr>}` for expression evaluation
  - Code blocks: `%{<rust-code>}%` for function/variable definitions
  - Code lines: Lines starting with `%` for Rust statements
  - Literal text with escape sequences (`%%` for `%`, `$$` for `$`)
- Variable bindings via command-line arguments (`-D NAME=VALUE`)
- Unified syntax using `self.variable` for accessing bindings in both CLI and library modes
- Comprehensive test suite with 56+ tests across all crates
- Three-crate workspace structure:
  - `gyb-core`: Core parsing, tokenization, AST, and code generation
  - `gyb-derive`: Procedural macro for `#[derive(GybTemplate)]`
  - `gyb`: CLI binary and library interface
- Command-line options:
  - `-o, --output`: Specify output file
  - `-D`: Variable bindings
  - `--line-directive`: Custom line directive format
  - `--dump`: Display parsed AST
  - `--dump-code`: Display generated Rust code
- Example templates demonstrating various features
- Comprehensive README with usage examples

### Technical Details

- Minimum Rust version: 1.70.0
- Uses `syn`, `quote`, and `proc-macro2` for parsing and code generation
- Runtime code execution via `rustc` compilation
- Error handling with `anyhow`
- CLI parsing with `clap` 4.5

[0.1.0]: https://github.com/nickpdemarco/gyb-rust/releases/tag/v0.1.0
