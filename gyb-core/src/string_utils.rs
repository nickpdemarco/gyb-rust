//! String utilities and line tracking.
//!
//! Provides efficient line-based operations on string content.

/// Content split into lines with precomputed boundaries.
///
/// Provides efficient line-based operations. Line numbers are 1-based,
/// while line indices are 0-based.
///
/// Invariant: `line_bounds` is non-empty, starts with 0, ends with `content.len()`,
/// and is sorted in ascending order.
#[derive(Debug, Clone)]
pub struct Lines {
    /// The source content.
    content: String,
    /// Start index of each line, plus `content.len()` as sentinel.
    line_bounds: Vec<usize>,
}

impl Lines {
    /// Creates a Lines from content.
    pub fn new(content: String) -> Self {
        let line_bounds = Self::compute_line_bounds(&content);
        Self {
            content,
            line_bounds,
        }
    }

    /// Returns the 1-based line number containing the byte position.
    ///
    /// - Complexity: O(log n) where n is the number of lines.
    pub fn line_number(&self, position: usize) -> usize {
        // Binary search to find the first line boundary that is after the given position
        match self.line_bounds.binary_search(&position) {
            Ok(idx) => idx + 1,
            Err(idx) => idx,
        }
    }

    /// Returns the 0-based line index containing the byte position.
    ///
    /// Returns None if the position exceeds the content length.
    pub fn line_index(&self, position: usize) -> Option<usize> {
        if position > self.content.len() {
            return None;
        }
        let line_num = self.line_number(position);
        if line_num > 0 {
            Some(line_num - 1)
        } else {
            None
        }
    }

    /// Returns the line at the 0-based index.
    ///
    /// Returns None if the index is out of bounds.
    pub fn get_line(&self, index: usize) -> Option<&str> {
        if index >= self.line_bounds.len() - 1 {
            return None;
        }
        let start = self.line_bounds[index];
        let end = self.line_bounds[index + 1];
        Some(&self.content[start..end])
    }

    /// Returns the number of lines.
    pub fn len(&self) -> usize {
        self.line_bounds.len().saturating_sub(1)
    }

    /// Returns true if there are no lines.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the full content.
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Computes line boundaries.
    ///
    /// Returns a vector of start indices for each line, with `content.len()` as sentinel.
    ///
    /// - Complexity: O(n) where n is the content length.
    fn compute_line_bounds(content: &str) -> Vec<usize> {
        let mut bounds = vec![0];
        for (i, ch) in content.char_indices() {
            if ch == '\n' {
                bounds.push(i + ch.len_utf8());
            }
        }
        // Add end sentinel
        if bounds.last() != Some(&content.len()) {
            bounds.push(content.len());
        }
        bounds
    }
}

impl<'a> IntoIterator for &'a Lines {
    type Item = &'a str;
    type IntoIter = LineIterator<'a>;

    fn into_iter(self) -> Self::IntoIter {
        LineIterator {
            lines: self,
            index: 0,
        }
    }
}

/// Iterator over lines.
pub struct LineIterator<'a> {
    lines: &'a Lines,
    index: usize,
}

impl<'a> Iterator for LineIterator<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        let line = self.lines.get_line(self.index)?;
        self.index += 1;
        Some(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_lines() {
        let lines = Lines::new(String::new());
        assert_eq!(lines.len(), 0);
        assert!(lines.is_empty());
    }

    #[test]
    fn test_single_line() {
        let lines = Lines::new("hello".to_string());
        assert_eq!(lines.len(), 1);
        assert_eq!(lines.get_line(0), Some("hello"));
        assert_eq!(lines.line_number(0), 1);
        assert_eq!(lines.line_number(4), 1);
    }

    #[test]
    fn test_multiple_lines() {
        let content = "line1\nline2\nline3".to_string();
        let lines = Lines::new(content);

        assert_eq!(lines.len(), 3);
        assert_eq!(lines.get_line(0), Some("line1\n"));
        assert_eq!(lines.get_line(1), Some("line2\n"));
        assert_eq!(lines.get_line(2), Some("line3"));

        // Test line numbers
        assert_eq!(lines.line_number(0), 1); // 'l' in line1
        assert_eq!(lines.line_number(6), 2); // 'l' in line2
        assert_eq!(lines.line_number(12), 3); // 'l' in line3
    }

    #[test]
    fn test_line_with_newline_at_end() {
        let content = "line1\nline2\n".to_string();
        let lines = Lines::new(content);

        assert_eq!(lines.len(), 2);
        assert_eq!(lines.get_line(0), Some("line1\n"));
        assert_eq!(lines.get_line(1), Some("line2\n"));
    }

    #[test]
    fn test_iterator() {
        let content = "a\nb\nc".to_string();
        let lines = Lines::new(content);

        let collected: Vec<&str> = lines.into_iter().collect();
        assert_eq!(collected, vec!["a\n", "b\n", "c"]);
    }

    #[test]
    fn test_line_index() {
        let content = "line1\nline2\nline3".to_string();
        let lines = Lines::new(content);

        assert_eq!(lines.line_index(0), Some(0));
        assert_eq!(lines.line_index(6), Some(1));
        assert_eq!(lines.line_index(12), Some(2));
        assert_eq!(lines.line_index(999), None);
    }
}
