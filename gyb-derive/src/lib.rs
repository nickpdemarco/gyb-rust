//! Procedural macros for gyb-rust.
//!
//! Provides `#[derive(GybTemplate)]` for compile-time template processing.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

/// Derives the `Template` trait for compile-time template processing.
///
/// Requires a `#[template(path = "...")]` attribute specifying the template file path
/// relative to the crate root. The template is parsed and code-generated at compile time.
///
/// # Example
///
/// ```rust,ignore
/// use gyb::GybTemplate;
///
/// #[derive(GybTemplate)]
/// #[template(path = "hello.gyb")]
/// struct HelloTemplate {
///     name: String,
/// }
///
/// let tmpl = HelloTemplate { name: "World".to_string() };
/// println!("{}", tmpl.render().unwrap());
/// ```
///
/// - Precondition: The template file exists and is valid gyb syntax.
#[proc_macro_derive(GybTemplate, attributes(template))]
pub fn derive_gyb_template(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    // Extract the template path from #[template(path = "...")]
    let template_path = extract_template_path(&input);

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // Read and process the template at compile time
    let template_code = match read_and_process_template(&template_path) {
        Ok(code) => code,
        Err(e) => {
            return syn::Error::new_spanned(&input, format!("Failed to process template: {}", e))
                .to_compile_error()
                .into();
        }
    };

    // Parse the generated code as a TokenStream
    let template_impl: proc_macro2::TokenStream = template_code
        .parse()
        .unwrap_or_else(|e| panic!("Failed to parse generated template code: {}", e));

    let expanded = quote! {
        impl #impl_generics gyb::Template for #name #ty_generics #where_clause {
            fn render(&self) -> Result<String, std::fmt::Error> {
                #template_impl
            }
        }
    };

    TokenStream::from(expanded)
}

/// Extracts the template path from the `#[template(path = "...")]` attribute.
///
/// - Precondition: The attribute exists and is properly formatted.
fn extract_template_path(input: &DeriveInput) -> String {
    for attr in &input.attrs {
        if attr.path().is_ident("template") {
            if let Ok(meta_list) = attr.parse_args::<syn::MetaNameValue>() {
                if meta_list.path.is_ident("path") {
                    if let syn::Expr::Lit(expr_lit) = &meta_list.value {
                        if let syn::Lit::Str(lit_str) = &expr_lit.lit {
                            return lit_str.value();
                        }
                    }
                }
            }
        }
    }

    panic!("Missing #[template(path = \"...\")] attribute");
}

/// Reads and processes the template at compile time.
///
/// Resolves the path relative to `CARGO_MANIFEST_DIR` and parses the template.
fn read_and_process_template(path: &str) -> Result<String, String> {
    use std::path::PathBuf;

    // Get the directory of the file where the macro is being invoked
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|e| format!("Failed to get CARGO_MANIFEST_DIR: {}", e))?;

    let template_path = PathBuf::from(manifest_dir).join(path);

    let template_content = std::fs::read_to_string(&template_path)
        .map_err(|e| format!("Failed to read template file {:?}: {}", template_path, e))?;

    // Use the real parser from gyb-core!
    let ast = gyb_core::parse_template(&template_path.to_string_lossy(), &template_content)
        .map_err(|e| format!("Parse error: {}", e))?;

    // Use unified core generator for proc macro
    Ok(gyb_core::generate_render_impl(&ast))
}
