//! Output formatting for diff statistics.

use crate::diff::DiffStat;

/// Single-line summary such as `+3 -1 (12 unchanged)`.
pub fn summary(stat: DiffStat) -> String {
    format!("+{} -{} ({} unchanged)", stat.added, stat.removed, stat.unchanged)
}

/// Multi-line report naming each operand.
pub fn verbose(left: &str, right: &str, stat: DiffStat) -> String {
    format!(
        "{left} -> {right}\n  added: {}\n  removed: {}\n  unchanged: {}\n",
        stat.added, stat.removed, stat.unchanged
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> DiffStat {
        DiffStat { added: 3, removed: 1, unchanged: 12 }
    }

    #[test]
    fn summary_lists_all_three_counts() {
        assert_eq!(summary(sample()), "+3 -1 (12 unchanged)");
    }

    #[test]
    fn verbose_names_both_operands() {
        let text = verbose("a.txt", "b.txt", sample());
        assert!(text.contains("a.txt -> b.txt"));
        assert!(text.contains("removed: 1"));
    }
}
