//! Template trait for compile-time template processing.

/// Types that can be rendered from a template.
///
/// Automatically implemented by `#[derive(GybTemplate)]`.
///
/// # Example
///
/// ```rust,ignore
/// use gyb::{GybTemplate, Template};
///
/// #[derive(GybTemplate)]
/// #[template(path = "hello.gyb")]
/// struct HelloTemplate {
///     name: String,
/// }
///
/// let tmpl = HelloTemplate { name: "World".to_string() };
/// let output = tmpl.render().unwrap();
/// assert_eq!(output, "Hello, World!");
/// ```
pub trait Template {
    /// Renders the template to a string.
    ///
    /// Returns an error if formatting operations fail.
    fn render(&self) -> Result<String, std::fmt::Error>;
}
