//! `validate-decisions <file>`: validates a decisions file against schema v1.
//!
//! Exit status: 0 valid; 1 invalid, one line per violation on standard output; 2 usage or
//! read error, on standard error. The validator has no options, reads no environment
//! variables, uses no network or clock and writes no files.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: validate-decisions <decisions-file>";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [path] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let path = Path::new(path);
    let input = match std::fs::read(path) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("error: cannot read {}: {error}", path.display());
            return ExitCode::from(2);
        }
    };
    let violations = decisions_file::validate(&input);
    if violations.is_empty() {
        return ExitCode::SUCCESS;
    }
    let mut stdout = std::io::stdout().lock();
    for violation in &violations {
        // The exit status already reports the failure if standard output is closed.
        let _ = writeln!(stdout, "{violation}");
    }
    ExitCode::from(1)
}
