//! `classify-change compute --block <file> --decisions <file>`: computes the change level and
//! the effective level of a classification block, with the adopted profile and the rules
//! version of a decisions file.
//!
//! Exit status: 0 computed, the `result` section on standard output; 1 refused, one line per
//! diagnostic on standard error; 2 usage or read error, on standard error. The classifier
//! reads no environment variables, uses no network or clock and writes no files.

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: classify-change compute --block <file> --decisions <file>";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some((block, decisions)) = paths(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let (Some(block), Some(decisions)) = (read(block), read(decisions)) else {
        return ExitCode::from(2);
    };
    match classify_change::compute(&block, &decisions) {
        Ok(outcome) => {
            // The exit status already reports the outcome if standard output is closed.
            let _ = std::io::stdout()
                .lock()
                .write_all(outcome.to_yaml().as_bytes());
            ExitCode::SUCCESS
        }
        Err(diagnostics) => {
            let mut stderr = std::io::stderr().lock();
            for diagnostic in &diagnostics {
                let _ = writeln!(stderr, "{diagnostic}");
            }
            ExitCode::from(1)
        }
    }
}

/// `compute` followed by `--block <file>` and `--decisions <file>`, in either order, once each.
fn paths(args: &[OsString]) -> Option<(&Path, &Path)> {
    let (command, mut options) = (args.first()?, args[1..].iter());
    if command != "compute" {
        return None;
    }
    let (mut block, mut decisions) = (None, None);
    while let Some(option) = options.next() {
        let slot = if option == "--block" {
            &mut block
        } else if option == "--decisions" {
            &mut decisions
        } else {
            return None;
        };
        if slot.is_some() {
            return None;
        }
        *slot = Some(Path::new(options.next()?));
    }
    Some((block?, decisions?))
}

fn read(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path)
        .map_err(|error| eprintln!("error: cannot read {}: {error}", path.display()))
        .ok()
}
