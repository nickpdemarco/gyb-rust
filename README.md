# gyb-rust

A Rust implementation of Apple's GYB (Generate Your Boilerplate) template processor. Executes embedded Rust code to generate text output from templates.

## Features

- **CLI Mode**: Process `.gyb` template files via command line
- **Library Mode**: Compile-time template processing with `#[derive(GybTemplate)]`
- **Rust Expressions**: Full Rust syntax support in templates
- **Unified Syntax**: Both CLI and library modes use `self.variable` for accessing bindings
- **Variable Bindings**: Pass data via command-line arguments (`-D`) or struct fields

## Template Syntax

Templates consist of the following elements:

- **Literal text**: Inserted directly into output
- **Escapes**: `%%` produces `%`, `$$` produces `$`
- **Substitutions**: `${<rust-expr>}` evaluates expression and inserts result
- **Code blocks**: `%{<rust-code>}%` defines functions/variables
- **Code lines**: Lines starting with `%` followed by Rust code
- **Braces**: Rust's native `{` and `}` control nesting (no `%end` keyword, as in the original gyb)

### Example Template

**Template with local variables:**
```rust
%{ let x = 42; }%
% let items = vec![1, 2, 3];
% for item in &items {
Item: ${item}
% }
The answer is ${x}.
```

Output:
```
Item: 1
Item: 2
Item: 3
The answer is 42.
```

**Template with CLI variables (`-D` bindings):**
```rust
Hello, ${self.name}!
% let count = self.count.parse::<i32>().unwrap_or(0);
% if count > 0 {
You have ${count} items.
% }
```

Run with: `gyb-rust template.gyb -D name=Alice -D count=5`

Output:
```
Hello, Alice!
You have 5 items.
```

## Installation

Install from crates.io:

```bash
cargo install gyb
```

Or build from source:

```bash
cd gyb-rust
cargo build --release
```

The binary will be at `target/release/gyb`.

## Usage

### CLI Mode

Process templates from files or stdin:

```bash
# From file
gyb template.gyb -o output.txt

# From stdin/stdout (piped)
cat template.gyb | gyb > output.txt
```

#### Command-Line Options

```
gyb [OPTIONS] [SOURCE]

Arguments:
  [SOURCE]  Template file path (omit for stdin)

Options:
  -o, --output <OUTPUT>              Output file (omit for stdout)
  -D <NAME=VALUE>                    Variable bindings
  --dump                             Display parsed AST
  --dump-code                        Display generated Rust code
  -h, --help                         Print help
  -v, --version                      Print version
```

#### Example: Variable Bindings

Variables passed via `-D` are accessible as `self.variable_name`:

```bash
gyb template.gyb -D name=Alice -D count=5 -o output.txt
```

Template (`template.gyb`):
```rust
Hello, ${self.name}!
% let count = self.count.parse::<i32>().unwrap_or(0);
% if count > 0 {
You have ${count} items.
% }
```

Note: All `-D` variables are passed as strings, so parse as needed.

### Library Mode

Use derive macros for compile-time template processing.

**Cargo.toml:**
```toml
[dependencies]
gyb = "0.1"
```

**Template file (`templates/hello.gyb`):**
```rust
Hello, ${self.name}!
% if self.count > 0 {
You have ${self.count} items.
% }
```

**Rust code:**
```rust
use gyb::{GybTemplate, Template};

#[derive(GybTemplate)]
#[template(path = "templates/hello.gyb")]
struct HelloTemplate {
    name: String,
    count: i32,
}

fn main() {
    let tmpl = HelloTemplate {
        name: "World".to_string(),
        count: 42,
    };
    println!("{}", tmpl.render().unwrap());
}
```

Output:
```
Hello, World!
You have 42 items.
```

## Project Structure

This workspace contains three crates:

- **gyb**: CLI binary and library interface
- **gyb-core**: Template parser, tokenizer, AST, and code generation
- **gyb-derive**: Procedural macro for `#[derive(GybTemplate)]`

## Testing

### Run All Tests

```bash
cargo test
```

### Run Integration Tests

```bash
cargo test --test integration_tests
```

### Run Specific Test

```bash
cargo test test_for_loop
```

### Test CLI

```bash
# Basic test
echo 'Hello, ${40 + 2}!' | cargo run --bin gyb

# With variable bindings
cat examples/basic.gyb | cargo run --bin gyb -- -D name=Rust
```

### Test Library Mode

```bash
cargo run --example library_example
```

## Examples

Located in the `examples/` directory:

- **hello.gyb**: Basic substitution and conditionals
- **basic.gyb**: Variables, loops, functions
- **operators.gyb**: Generate operator trait implementations
- **variables.gyb**: CLI variable bindings with `-D`
- **portable.gyb**: Template that works in both CLI and library modes
- **library_example.rs**: Using the derive macro
- **portable_library.rs**: Same template as portable.gyb, used in library mode

Run examples:

```bash
# CLI examples
cargo run --bin gyb -- examples/basic.gyb
cargo run --bin gyb -- examples/variables.gyb -D name=Alice -D count=5

# Library examples
cargo run --example library_example
cargo run --example portable_library

# Same template, different modes (produces identical output):
cargo run --bin gyb -- examples/portable.gyb -D greeting=Hello -D "name=World User"
cargo run --example portable_library
```

## License

MIT

## Differences from Python GYB

- Uses Rust syntax instead of Python
- Relies on Rust's braces for nesting (no `%end` keyword)
- Compiles and executes generated code with `rustc`
- Supports both runtime (CLI) and compile-time (derive macro) processing
