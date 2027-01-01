//! Line diff statistics built on a longest common subsequence table.

/// Added, removed and unchanged line counts for a pair of files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiffStat {
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
}

impl DiffStat {
    /// Total number of lines that changed in either direction.
    pub fn changed(self) -> usize {
        self.added + self.removed
    }

    /// True when both inputs have exactly the same lines.
    pub fn is_identical(self) -> bool {
        self.changed() == 0
    }
}

/// Split text into lines without the trailing terminator.
pub fn split_lines(text: &str) -> Vec<&str> {
    text.lines().collect()
}

/// Compare two line slices and count added, removed and unchanged lines.
pub fn diff_lines(left: &[&str], right: &[&str]) -> DiffStat {
    let rows = left.len();
    let cols = right.len();
    let mut table = vec![vec![0usize; cols + 1]; rows + 1];

    for i in (0..rows).rev() {
        for j in (0..cols).rev() {
            table[i][j] = if left[i] == right[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }

    let unchanged = table[0][0];
    DiffStat {
        added: cols - unchanged,
        removed: rows - unchanged,
        unchanged,
    }
}

/// Convenience wrapper that splits both texts before comparing.
pub fn diff_text(left: &str, right: &str) -> DiffStat {
    diff_lines(&split_lines(left), &split_lines(right))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_texts_have_no_changes() {
        let stat = diff_text("a\nb\nc\n", "a\nb\nc\n");
        assert_eq!(stat, DiffStat { added: 0, removed: 0, unchanged: 3 });
        assert!(stat.is_identical());
    }

    #[test]
    fn pure_addition_counts_new_lines() {
        let stat = diff_text("a\n", "a\nb\nc\n");
        assert_eq!(stat.added, 2);
        assert_eq!(stat.removed, 0);
        assert_eq!(stat.unchanged, 1);
    }

    #[test]
    fn pure_removal_counts_dropped_lines() {
        let stat = diff_text("a\nb\nc\n", "a\n");
        assert_eq!(stat.removed, 2);
        assert_eq!(stat.added, 0);
    }

    #[test]
    fn replacement_shows_both_sides() {
        let stat = diff_text("keep\nold\n", "keep\nnew\n");
        assert_eq!(stat, DiffStat { added: 1, removed: 1, unchanged: 1 });
        assert_eq!(stat.changed(), 2);
    }

    #[test]
    fn empty_files_are_handled() {
        assert_eq!(diff_text("", ""), DiffStat::default());
        assert_eq!(diff_text("", "x\n").added, 1);
        assert_eq!(diff_text("x\n", "").removed, 1);
    }

    #[test]
    fn trailing_newline_does_not_add_a_line() {
        assert_eq!(split_lines("a\nb\n").len(), 2);
        assert_eq!(split_lines("a\nb").len(), 2);
    }

    #[test]
    fn trailing_whitespace_is_significant() {
        let stat = diff_text("a\n", "a \n");
        assert_eq!(stat.added, 1);
        assert_eq!(stat.removed, 1);
        assert_eq!(stat.unchanged, 0);
    }

    #[test]
    fn repeated_lines_count_once_per_occurrence() {
        let stat = diff_text("x\nx\n", "x\n");
        assert_eq!(stat.removed, 1);
        assert_eq!(stat.unchanged, 1);
    }
}
