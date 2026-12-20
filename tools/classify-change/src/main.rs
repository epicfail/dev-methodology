//! `classify-change profile --decisions <file>`: computes the recommended profile of a
//! decisions file from its project factors, and checks the one recorded there.
//!
//! `classify-change compute --block <file> --decisions <file>`: computes the change level and
//! the effective level of a classification block, with the adopted profile and the rules
//! version of a decisions file.
//!
//! `classify-change verify --description <file> --head <commit> --decisions <file>`: extracts
//! the block from a pull request description and checks it against the head of the pull
//! request and a new calculation.
//!
//! Exit status, for all three: 0 computed or verified, the result on standard output (for
//! `compute` and `verify`, the `result` section, then the `activities` section that the block
//! does not hold); 1 refused, one line per diagnostic on standard error; 2 usage or read
//! error, on standard error. The classifier reads no environment variables, uses no network
//! or clock and writes no files.

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use classify_change::Diagnostic;

const USAGE: &str = "usage: classify-change profile --decisions <file>
       classify-change compute --block <file> --decisions <file>
       classify-change verify --description <file> --head <commit> --decisions <file>";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some(outcome) = run(&args) else {
        return ExitCode::from(2);
    };
    match outcome {
        Ok(output) => {
            // The exit status already reports the outcome if standard output is closed.
            let _ = std::io::stdout().lock().write_all(output.as_bytes());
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

/// The output of the command, or `None` once a usage or read error has been reported.
fn run(args: &[OsString]) -> Option<Result<String, Vec<Diagnostic>>> {
    let (command, options) = args.split_first().or_else(usage)?;
    if command == "profile" {
        let [decisions] = values(options, ["--decisions"]).or_else(usage)?;
        Some(classify_change::profile(&read(decisions)?).map(|outcome| outcome.to_yaml()))
    } else if command == "compute" {
        let [block, decisions] = values(options, ["--block", "--decisions"]).or_else(usage)?;
        let (block, decisions) = (read(block), read(decisions));
        Some(classify_change::compute(&block?, &decisions?).map(|outcome| outcome.to_yaml()))
    } else if command == "verify" {
        let [description, head, decisions] =
            values(options, ["--description", "--head", "--decisions"]).or_else(usage)?;
        let head = head
            .to_str()
            .filter(|head| classify_change::is_full_commit(head))
            .or_else(usage)?;
        let (description, decisions) = (read(description), read(decisions));
        Some(
            classify_change::verify(&description?, head, &decisions?)
                .map(|outcome| outcome.to_yaml()),
        )
    } else {
        usage()
    }
}

fn usage<T>() -> Option<T> {
    eprintln!("{USAGE}");
    None
}

/// The value of each option in `names`, given once each, in any order, and nothing else.
fn values<'a, const N: usize>(
    options: &'a [OsString],
    names: [&str; N],
) -> Option<[&'a OsString; N]> {
    let mut values = [None; N];
    let mut options = options.iter();
    while let Some(option) = options.next() {
        let slot = &mut values[names.iter().position(|name| option == name)?];
        if slot.is_some() {
            return None;
        }
        *slot = Some(options.next()?);
    }
    values
        .into_iter()
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()
}

fn read(path: &OsString) -> Option<Vec<u8>> {
    let path = Path::new(path);
    std::fs::read(path)
        .map_err(|error| eprintln!("error: cannot read {}: {error}", path.display()))
        .ok()
}
