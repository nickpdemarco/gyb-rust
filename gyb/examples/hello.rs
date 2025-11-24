//! Example of using gyb-rust as a library with derive macros
//!
//! Run with: cargo run --example hello

use gyb::{GybTemplate, Template};

#[derive(GybTemplate)]
#[template(path = "examples/hello.gyb")]
struct HelloTemplate {
    name: String,
    count: i32,
}

fn main() {
    let tmpl = HelloTemplate {
        name: "World".to_string(),
        count: 42,
    };

    match tmpl.render() {
        Ok(output) => {
            println!("Template output:");
            println!("{}", output);
        }
        Err(e) => {
            eprintln!("Error rendering template: {}", e);
            std::process::exit(1);
        }
    }
}
