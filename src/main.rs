//! Command line entry point for `dstat`.

mod diff;
mod error;
mod report;

use std::env;
use std::fs;
use std::process::ExitCode;

use diff::diff_text;
use error::DstatError;
use report::summary;

const USAGE: &str = "usage: dstat <left> <right>\n\nPrint added and removed line counts between two files.\n";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    match run(&args) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("dstat: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}

fn run(args: &[String]) -> Result<String, DstatError> {
    let files = operands(args)?;
    let left = read_file(&files[0])?;
    let right = read_file(&files[1])?;
    Ok(summary(diff_text(&left, &right)))
}

fn operands(args: &[String]) -> Result<Vec<String>, DstatError> {
    let files: Vec<String> = args
        .iter()
        .filter(|arg| !arg.starts_with('-') || arg.as_str() == "-")
        .cloned()
        .collect();

    match files.len() {
        2 => Ok(files),
        n if n > 2 => Err(DstatError::TooManyOperands(n)),
        _ => Err(DstatError::MissingOperands),
    }
}

fn read_file(path: &str) -> Result<String, DstatError> {
    let meta = fs::metadata(path).map_err(|err| DstatError::unreadable(path, &err.to_string()))?;
    if !meta.is_file() {
        return Err(DstatError::NotAFile(path.to_string()));
    }
    fs::read_to_string(path).map_err(|err| DstatError::unreadable(path, &err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_operands_are_accepted() {
        let args = vec!["a.txt".to_string(), "b.txt".to_string()];
        assert_eq!(operands(&args).unwrap(), args);
    }

    #[test]
    fn flags_are_ignored_between_operands() {
        let args = vec!["a.txt".to_string(), "--".to_string(), "b.txt".to_string()];
        assert_eq!(operands(&args).unwrap().len(), 2);
    }

    #[test]
    fn missing_operand_is_a_usage_error() {
        let args = vec!["a.txt".to_string()];
        assert_eq!(operands(&args), Err(DstatError::MissingOperands));
    }

    #[test]
    fn three_operands_are_rejected() {
        let args: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(operands(&args), Err(DstatError::TooManyOperands(3)));
    }

    #[test]
    fn missing_file_reports_io_error() {
        let err = read_file("definitely-not-here.txt").unwrap_err();
        assert_eq!(err.exit_code(), 3);
    }
}
