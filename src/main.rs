//! Command line entry point for `dstat`.

mod diff;
mod error;

use std::env;
use std::fs;
use std::process::ExitCode;

use diff::diff_text;
use error::DstatError;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    match run(&args) {
        Ok(stat) => {
            println!("+{} -{} ({} unchanged)", stat.added, stat.removed, stat.unchanged);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("dstat: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}

fn run(args: &[String]) -> Result<diff::DiffStat, DstatError> {
    if args.len() < 2 {
        return Err(DstatError::MissingOperands);
    }
    if args.len() > 2 {
        return Err(DstatError::TooManyOperands(args.len()));
    }

    let left = read_file(&args[0])?;
    let right = read_file(&args[1])?;
    Ok(diff_text(&left, &right))
}

fn read_file(path: &str) -> Result<String, DstatError> {
    let meta = fs::metadata(path).map_err(|err| DstatError::unreadable(path, &err.to_string()))?;
    if !meta.is_file() {
        return Err(DstatError::NotAFile(path.to_string()));
    }
    fs::read_to_string(path).map_err(|err| DstatError::unreadable(path, &err.to_string()))
}
