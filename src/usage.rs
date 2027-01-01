//! Usage text kept separate so tests can assert on it.

pub const USAGE: &str = "usage: dstat <left> <right>\n\nPrint added and removed line counts between two files.\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_names_the_binary() {
        assert!(USAGE.starts_with("usage: dstat"));
    }

    #[test]
    fn usage_ends_with_newline() {
        assert!(USAGE.ends_with('\n'));
    }
}
