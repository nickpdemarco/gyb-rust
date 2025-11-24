//! Template tokenization.
//!
//! Tokenizes template text into literals, substitutions, code blocks, and code lines.
//! Uses `syn` to correctly handle braces within Rust strings, comments, and other constructs.

use anyhow::{Context, Result};

/// A token extracted from a template.
///
/// Invariant: `start` is a valid byte position in the source template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateToken {
    /// The token type.
    pub kind: TokenKind,
    /// The token text from the template.
    pub text: String,
    /// Byte position in the template.
    pub start: usize,
}

/// The type of template token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// Literal text to output as-is.
    Literal,
    /// A ${...} substitution expression.
    Substitution,
    /// One or more %-prefixed lines of Rust code.
    CodeLines,
    /// A %{...}% code block.
    CodeBlock,
    /// An escaped symbol (%% or $$).
    EscapedSymbol,
}

/// Tokenizes template text into tokens.
///
/// Invariant: `pos <= text.len()`.
pub struct TemplateTokenizer<'a> {
    /// The template text.
    text: &'a str,
    /// Current byte position.
    pos: usize,
}

impl<'a> TemplateTokenizer<'a> {
    /// Creates a new tokenizer.
    pub fn new(text: &'a str) -> Self {
        Self { text, pos: 0 }
    }

    /// Returns the next token, or None if at end.
    pub fn next_token(&mut self) -> Result<Option<TemplateToken>> {
        if self.pos >= self.text.len() {
            return Ok(None);
        }

        let start = self.pos;
        let remaining = &self.text[self.pos..];

        // Check for special sequences
        if remaining.starts_with('$') {
            self.handle_dollar(start)
        } else if remaining.starts_with('%') {
            self.handle_percent(start)
        } else {
            self.handle_literal(start)
        }
    }

    /// Handles $ character, producing a substitution, escape, or literal.
    fn handle_dollar(&mut self, start: usize) -> Result<Option<TemplateToken>> {
        let remaining = &self.text[self.pos..];

        if remaining.len() < 2 {
            // Just a lone $
            self.pos += 1;
            return Ok(Some(TemplateToken {
                kind: TokenKind::Literal,
                text: "$".to_string(),
                start,
            }));
        }

        match remaining.chars().nth(1).unwrap() {
            '$' => {
                // $$ -> escaped $
                self.pos += 2;
                Ok(Some(TemplateToken {
                    kind: TokenKind::EscapedSymbol,
                    text: "$$".to_string(),
                    start,
                }))
            }
            '{' => {
                // ${...} -> substitution
                self.handle_substitution(start)
            }
            _ => {
                // Just a literal $
                self.pos += 1;
                Ok(Some(TemplateToken {
                    kind: TokenKind::Literal,
                    text: "$".to_string(),
                    start,
                }))
            }
        }
    }

    /// Handles % character, producing code, escape, or literal.
    fn handle_percent(&mut self, start: usize) -> Result<Option<TemplateToken>> {
        let remaining = &self.text[self.pos..];

        if remaining.len() < 2 {
            // Just a lone %
            self.pos += 1;
            return Ok(Some(TemplateToken {
                kind: TokenKind::Literal,
                text: "%".to_string(),
                start,
            }));
        }

        let next_char = remaining.chars().nth(1).unwrap();

        match next_char {
            '%' => {
                // %% -> escaped %
                self.pos += 2;
                Ok(Some(TemplateToken {
                    kind: TokenKind::EscapedSymbol,
                    text: "%%".to_string(),
                    start,
                }))
            }
            '{' => {
                // %{...}% -> code block
                self.handle_code_block(start)
            }
            _ => {
                // % at start of line followed by code
                self.handle_code_line(start)
            }
        }
    }

    /// Handles ${...} substitution.
    ///
    /// Uses `syn` to find the matching closing brace.
    fn handle_substitution(&mut self, start: usize) -> Result<Option<TemplateToken>> {
        // Skip ${
        self.pos += 2;
        let code_start = self.pos;

        // Use syn to find the real closing }
        let code_part = &self.text[code_start..];
        let close_offset = find_unmatched_close_brace(code_part)
            .context("Failed to parse Rust code in substitution")?;

        if close_offset < code_part.len() {
            // Found closing }
            let end = code_start + close_offset;
            self.pos = end + 1; // Skip past the }

            Ok(Some(TemplateToken {
                kind: TokenKind::Substitution,
                text: self.text[start..self.pos].to_string(),
                start,
            }))
        } else {
            // Unclosed substitution - treat ${ as literal
            self.pos = start + 1;
            Ok(Some(TemplateToken {
                kind: TokenKind::Literal,
                text: "$".to_string(),
                start,
            }))
        }
    }

    /// Handles %{...}% code block.
    ///
    /// Uses `syn` to find the matching closing brace.
    fn handle_code_block(&mut self, start: usize) -> Result<Option<TemplateToken>> {
        // Skip %{
        self.pos += 2;
        let code_start = self.pos;

        // Use syn to find the real closing }
        let code_part = &self.text[code_start..];
        let close_offset = find_unmatched_close_brace(code_part)
            .context("Failed to parse Rust code in code block")?;

        if close_offset < code_part.len() {
            let close_pos = code_start + close_offset;

            // Check for }%
            if close_pos + 1 < self.text.len() && self.text[close_pos + 1..].starts_with('%') {
                let mut end = close_pos + 2; // Include }%

                // Skip trailing newline if present
                if end < self.text.len() && self.text[end..].starts_with('\n') {
                    end += 1;
                }

                self.pos = end;

                return Ok(Some(TemplateToken {
                    kind: TokenKind::CodeBlock,
                    text: self.text[start..end].to_string(),
                    start,
                }));
            }
        }

        // Unclosed block - treat %{ as literal
        self.pos = start + 1;
        Ok(Some(TemplateToken {
            kind: TokenKind::Literal,
            text: "%".to_string(),
            start,
        }))
    }

    /// Handles %-prefixed code lines.
    fn handle_code_line(&mut self, start: usize) -> Result<Option<TemplateToken>> {
        // Read entire line as code
        let line_start = self.pos;
        while self.pos < self.text.len() && !self.text[self.pos..].starts_with('\n') {
            self.pos += 1;
        }

        let line_end = self.pos;

        // Skip the newline if present
        if self.pos < self.text.len() {
            self.pos += 1;
        }

        Ok(Some(TemplateToken {
            kind: TokenKind::CodeLines,
            text: self.text[line_start..line_end].to_string(),
            start,
        }))
    }

    /// Handles literal text.
    fn handle_literal(&mut self, start: usize) -> Result<Option<TemplateToken>> {
        // Read until we hit $ or %
        let lit_start = self.pos;
        while self.pos < self.text.len() {
            let ch = self.text[self.pos..].chars().next().unwrap();
            if ch == '$' || ch == '%' {
                break;
            }
            self.pos += ch.len_utf8();
        }

        Ok(Some(TemplateToken {
            kind: TokenKind::Literal,
            text: self.text[lit_start..self.pos].to_string(),
            start,
        }))
    }

    /// Tokenizes the entire template.
    ///
    /// - Complexity: O(n) where n is the template length, though `syn` parsing
    ///   may require O(n²) in worst case for deeply nested braces.
    pub fn tokenize(mut self) -> Result<Vec<TemplateToken>> {
        let mut tokens = Vec::new();
        while let Some(token) = self.next_token()? {
            tokens.push(token);
        }
        Ok(tokens)
    }
}

/// Finds the first unmatched closing brace in Rust code.
///
/// Uses `syn` to correctly handle braces within strings, comments, and other constructs.
/// Returns the byte offset of the closing brace, or the code length if none found.
///
/// - Complexity: O(n²) worst case, where n is the code length.
fn find_unmatched_close_brace(code: &str) -> Result<usize> {
    // Try to parse increasingly larger prefixes as valid Rust code
    // This lets syn handle all the complexity of strings, raw strings, comments, etc.
    let bytes = code.as_bytes();

    for end in 1..=code.len() {
        // Check if this position is a closing brace
        if bytes.get(end.saturating_sub(1)) == Some(&b'}') {
            // Try parsing everything up to (but not including) this closing brace
            if end > 1 {
                if let Ok(prefix) = std::str::from_utf8(&bytes[..end - 1]) {
                    // Try multiple parsing strategies:
                    // 1. As an expression (for ${expr})
                    if syn::parse_str::<syn::Expr>(prefix).is_ok() {
                        return Ok(end - 1);
                    }
                    // 2. As a file with items/statements (for code blocks)
                    if syn::parse_str::<syn::File>(prefix).is_ok() {
                        return Ok(end - 1);
                    }
                    // 3. Wrap in braces and try as a block (for statement sequences)
                    let wrapped = format!("{{{}}}", prefix);
                    if syn::parse_str::<syn::Block>(&wrapped).is_ok() {
                        return Ok(end - 1);
                    }
                }
            }
        }
    }

    // No valid closing brace found
    Ok(code.len())
}

/// Extracts code from a code block token.
///
/// Strips the %{ }% delimiters and optional trailing newline.
pub fn extract_code_block_content(text: &str) -> &str {
    let mut content = text;

    // Strip %{
    if content.starts_with("%{") {
        content = &content[2..];
    }

    // Strip }% and optional newline
    if content.ends_with("}%\n") {
        content = &content[..content.len() - 3];
    } else if content.ends_with("}%") {
        content = &content[..content.len() - 2];
    }

    content
}

/// Extracts code from %-prefixed lines.
///
/// Removes the leading % and one following space or tab from each line.
pub fn extract_code_from_lines(text: &str) -> String {
    text.lines()
        .map(|line| {
            // Find the % and skip it and following whitespace
            if let Some(pos) = line.find('%') {
                let after_percent = &line[pos + 1..];
                // Skip one space or tab after % if present
                if after_percent.starts_with(' ') || after_percent.starts_with('\t') {
                    &after_percent[1..]
                } else {
                    after_percent
                }
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_literal_text() {
        let mut tokenizer = TemplateTokenizer::new("Hello, world!");
        let token = tokenizer.next_token().unwrap().unwrap();
        assert_eq!(token.kind, TokenKind::Literal);
        assert_eq!(token.text, "Hello, world!");
    }

    #[test]
    fn test_escaped_symbols() {
        let mut tokenizer = TemplateTokenizer::new("$$%%");

        let token1 = tokenizer.next_token().unwrap().unwrap();
        assert_eq!(token1.kind, TokenKind::EscapedSymbol);
        assert_eq!(token1.text, "$$");

        let token2 = tokenizer.next_token().unwrap().unwrap();
        assert_eq!(token2.kind, TokenKind::EscapedSymbol);
        assert_eq!(token2.text, "%%");
    }

    #[test]
    fn test_substitution() {
        let mut tokenizer = TemplateTokenizer::new("${42}");
        let token = tokenizer.next_token().unwrap().unwrap();
        assert_eq!(token.kind, TokenKind::Substitution);
        assert_eq!(token.text, "${42}");
    }

    #[test]
    fn test_substitution_with_string() {
        let mut tokenizer = TemplateTokenizer::new("${\"hello}\"}");
        let token = tokenizer.next_token().unwrap().unwrap();
        assert_eq!(token.kind, TokenKind::Substitution);
        assert_eq!(token.text, "${\"hello}\"}");
    }

    #[test]
    fn test_code_block() {
        let text = "%{\nlet x = 42;\n}%\n";
        let mut tokenizer = TemplateTokenizer::new(text);
        let token = tokenizer.next_token().unwrap().unwrap();
        assert_eq!(token.kind, TokenKind::CodeBlock);
        assert_eq!(token.text, "%{\nlet x = 42;\n}%\n");
    }

    #[test]
    fn test_code_line() {
        let mut tokenizer = TemplateTokenizer::new("% let x = 42;\n");
        let token = tokenizer.next_token().unwrap().unwrap();
        assert_eq!(token.kind, TokenKind::CodeLines);
        assert_eq!(token.text, "% let x = 42;");
    }

    #[test]
    fn test_extract_code_block_content() {
        assert_eq!(extract_code_block_content("%{code}%"), "code");
        assert_eq!(extract_code_block_content("%{code}%\n"), "code");
    }

    #[test]
    fn test_extract_code_from_lines() {
        assert_eq!(extract_code_from_lines("% let x = 1;"), "let x = 1;");
        assert_eq!(
            extract_code_from_lines("% if true {\n%   println!(\"hi\");\n% }"),
            "if true {\n  println!(\"hi\");\n}"
        );
    }

    #[test]
    fn test_mixed_template() {
        let text = "Hello ${name}!\n% let x = 42;\n";
        let tokenizer = TemplateTokenizer::new(text);
        let tokens = tokenizer.tokenize().unwrap();

        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0].kind, TokenKind::Literal);
        assert_eq!(tokens[1].kind, TokenKind::Substitution);
        assert_eq!(tokens[2].kind, TokenKind::Literal);
        assert_eq!(tokens[3].kind, TokenKind::CodeLines);
    }
}
