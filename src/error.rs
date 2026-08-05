//! Error type shared by the CLI and the diff core.

use std::fmt;

/// Errors surfaced by the `dstat` command line tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DstatError {
    /// No file operands were supplied.
    MissingOperands,
    /// More than two operands were supplied.
    TooManyOperands(usize),
    /// A file could not be read; the message mirrors the io error kind.
    Unreadable { path: String, reason: String },
    /// The path exists but is not a regular file.
    NotAFile(String),
}

impl DstatError {
    /// Build an `Unreadable` variant from a path and an io message.
    pub fn unreadable(path: &str, reason: &str) -> Self {
        DstatError::Unreadable {
            path: path.to_string(),
            reason: reason.to_string(),
        }
    }

    /// Process exit code associated with the error class.
    pub fn exit_code(&self) -> u8 {
        match self {
            DstatError::MissingOperands | DstatError::TooManyOperands(_) => 2,
            DstatError::Unreadable { .. } | DstatError::NotAFile(_) => 3,
        }
    }
}

impl fmt::Display for DstatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DstatError::MissingOperands => write!(f, "expected two file operands"),
            DstatError::TooManyOperands(n) => write!(f, "expected two operands, got {n}"),
            DstatError::Unreadable { path, reason } => write!(f, "cannot read {path}: {reason}"),
            DstatError::NotAFile(path) => write!(f, "{path} is not a regular file"),
        }
    }
}

impl std::error::Error for DstatError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_errors_exit_two() {
        assert_eq!(DstatError::MissingOperands.exit_code(), 2);
        assert_eq!(DstatError::TooManyOperands(3).exit_code(), 2);
    }

    #[test]
    fn io_errors_exit_three() {
        assert_eq!(DstatError::unreadable("a.txt", "missing").exit_code(), 3);
        assert_eq!(DstatError::NotAFile("dir".to_string()).exit_code(), 3);
    }

    #[test]
    fn display_mentions_path() {
        let err = DstatError::unreadable("left.txt", "no such file");
        assert_eq!(err.to_string(), "cannot read left.txt: no such file");
    }
}
