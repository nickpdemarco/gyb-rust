//! Abstract syntax tree nodes and parsing.
//!
//! Provides the AST representation of a gyb template and parsing functionality.
//! The AST is a sequence of nodes representing literals, code, and substitutions.

use super::tokenization::{
    extract_code_block_content, extract_code_from_lines, TemplateToken, TemplateTokenizer,
    TokenKind,
};
use anyhow::{Context, Result};

/// A node in the template abstract syntax tree.
#[derive(Debug, Clone, PartialEq)]
pub enum ASTNode {
    /// Literal text to output as-is.
    Literal(LiteralNode),
    /// Rust code to execute (from %-lines or %{...}% blocks).
    Code(CodeNode),
    /// A ${...} expression whose result is inserted into output.
    Substitution(SubstitutionNode),
}

/// Literal text to output as-is.
///
/// Invariant: `start` is a valid byte position in the source template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiteralNode {
    /// The text content.
    pub text: String,
    /// Byte position in the source template.
    pub start: usize,
}

/// Rust code to execute.
///
/// Invariant: `start` is a valid byte position in the source template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeNode {
    /// The Rust code.
    pub code: String,
    /// Byte position in the source template.
    pub start: usize,
}

/// A ${...} expression whose result is inserted into output.
///
/// Invariant: `start` is a valid byte position in the source template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubstitutionNode {
    /// The Rust expression to evaluate and display.
    pub expression: String,
    /// Byte position in the source template.
    pub start: usize,
}

/// A parsed template as a sequence of AST nodes.
pub type AST = Vec<ASTNode>;

/// Parses a template into an AST.
pub struct Parser {
    /// Source filename for error reporting.
    filename: String,
    /// The complete template.
    template: String,
}

impl Parser {
    /// Creates a new parser.
    pub fn new(filename: String, template: String) -> Self {
        Self { filename, template }
    }

    /// Parses the template into an AST.
    ///
    /// - Complexity: O(n) where n is the template length.
    pub fn parse(&self) -> Result<AST> {
        let tokenizer = TemplateTokenizer::new(&self.template);
        let tokens = tokenizer
            .tokenize()
            .with_context(|| format!("Failed to tokenize template: {}", self.filename))?;

        tokens
            .into_iter()
            .map(|token| {
                self.token_to_node(token)
                    .with_context(|| format!("Failed to parse token in {}", self.filename))
            })
            .collect::<Result<Vec<_>>>()
    }

    /// Converts a token to an AST node.
    ///
    /// Extracts code or expressions from their delimiters and creates
    /// the appropriate node type.
    fn token_to_node(&self, token: TemplateToken) -> Result<ASTNode> {
        match token.kind {
            TokenKind::Literal => Ok(ASTNode::Literal(LiteralNode {
                text: token.text,
                start: token.start,
            })),

            TokenKind::Substitution => {
                // Extract expression between ${ and }
                let expr = if token.text.starts_with("${") && token.text.ends_with('}') {
                    &token.text[2..token.text.len() - 1]
                } else {
                    &token.text
                };

                Ok(ASTNode::Substitution(SubstitutionNode {
                    expression: expr.to_string(),
                    start: token.start,
                }))
            }

            TokenKind::CodeLines => {
                // Extract code from %-lines
                let code = extract_code_from_lines(&token.text);
                Ok(ASTNode::Code(CodeNode {
                    code,
                    start: token.start,
                }))
            }

            TokenKind::CodeBlock => {
                // Extract code between %{ and }%
                let code = extract_code_block_content(&token.text);
                Ok(ASTNode::Code(CodeNode {
                    code: code.to_string(),
                    start: token.start,
                }))
            }

            TokenKind::EscapedSymbol => {
                // %% or $$ becomes single % or $
                let text = if token.text == "%%" {
                    "%"
                } else if token.text == "$$" {
                    "$"
                } else {
                    &token.text
                };

                Ok(ASTNode::Literal(LiteralNode {
                    text: text.to_string(),
                    start: token.start,
                }))
            }
        }
    }
}

/// Parses a template into an AST.
///
/// - Complexity: O(n) where n is the template length.
pub fn parse_template(filename: &str, template: &str) -> Result<AST> {
    let parser = Parser::new(filename.to_string(), template.to_string());
    parser.parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_literal() {
        let ast = parse_template("test", "Hello, world!").unwrap();
        assert_eq!(ast.len(), 1);
        match &ast[0] {
            ASTNode::Literal(node) => assert_eq!(node.text, "Hello, world!"),
            _ => panic!("Expected literal node"),
        }
    }

    #[test]
    fn test_parse_substitution() {
        let ast = parse_template("test", "${42}").unwrap();
        assert_eq!(ast.len(), 1);
        match &ast[0] {
            ASTNode::Substitution(node) => assert_eq!(node.expression, "42"),
            _ => panic!("Expected substitution node"),
        }
    }

    #[test]
    fn test_parse_code_block() {
        let ast = parse_template("test", "%{let x = 42;}%").unwrap();
        assert_eq!(ast.len(), 1);
        match &ast[0] {
            ASTNode::Code(node) => assert_eq!(node.code, "let x = 42;"),
            _ => panic!("Expected code node"),
        }
    }

    #[test]
    fn test_parse_code_line() {
        let ast = parse_template("test", "% let x = 42;").unwrap();
        assert_eq!(ast.len(), 1);
        match &ast[0] {
            ASTNode::Code(node) => assert_eq!(node.code, "let x = 42;"),
            _ => panic!("Expected code node"),
        }
    }

    #[test]
    fn test_parse_escaped_symbols() {
        let ast = parse_template("test", "$$%%").unwrap();
        assert_eq!(ast.len(), 2);
        match &ast[0] {
            ASTNode::Literal(node) => assert_eq!(node.text, "$"),
            _ => panic!("Expected literal node"),
        }
        match &ast[1] {
            ASTNode::Literal(node) => assert_eq!(node.text, "%"),
            _ => panic!("Expected literal node"),
        }
    }

    #[test]
    fn test_parse_mixed_template() {
        let template = r#"
%{ let name = "World"; }%
Hello ${name}!
"#;
        let ast = parse_template("test", template).unwrap();

        // Template: "\n" + code block + "\nHello " + substitution + "!\n"
        assert_eq!(ast.len(), 5);
        assert!(matches!(ast[0], ASTNode::Literal(_))); // "\n"
        assert!(matches!(ast[1], ASTNode::Code(_))); // code block
        assert!(matches!(ast[2], ASTNode::Literal(_))); // "\nHello "
        assert!(matches!(ast[3], ASTNode::Substitution(_))); // ${name}
        assert!(matches!(ast[4], ASTNode::Literal(_))); // "!\n"
    }
}
