//! Command-line behaviour: exit statuses (criteria 1 and 3) and determinism (criterion 4).
//! The binary runs with an empty environment, which it must not need.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use decisions_file::ErrorId;

const BIN: &str = env!("CARGO_BIN_EXE_validate-decisions");
const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../decisions-file/tests/fixtures"
);

fn run(args: &[&Path]) -> Output {
    Command::new(BIN).args(args).env_clear().output().unwrap()
}

fn files_under(dir: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![Path::new(FIXTURES).join(dir)];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    assert!(!found.is_empty(), "no fixtures under {dir}");
    found
}

/// Criterion 1 through the binary: every valid fixture exits 0 and prints nothing.
#[test]
fn valid_fixtures_exit_0() {
    for file in files_under("valid") {
        let output = run(&[&file]);
        assert_eq!(output.status.code(), Some(0), "{}", file.display());
        assert!(
            output.stdout.is_empty() && output.stderr.is_empty(),
            "{}",
            file.display()
        );
    }
}

/// Criterion 3: every invalid fixture exits 1; each output line starts with a known identifier.
#[test]
fn every_invalid_fixture_exits_1_with_violations() {
    for file in files_under("invalid") {
        let output = run(&[&file]);
        assert_eq!(output.status.code(), Some(1), "{}", file.display());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(!stdout.is_empty(), "{} printed nothing", file.display());
        for line in stdout.lines() {
            let id = line.split(" at ").next().unwrap();
            assert!(
                ErrorId::ALL.iter().any(|known| known.as_str() == id),
                "{}: unexpected line {line:?}",
                file.display()
            );
        }
    }
}

/// Criterion 3: usage and read errors exit 2 and print to standard error only.
#[test]
fn usage_and_read_errors_exit_2() {
    let valid = Path::new(FIXTURES).join("valid/v1-minimal.yaml");
    let missing = Path::new(FIXTURES).join("does-not-exist.yaml");
    let directory = Path::new(FIXTURES).join("valid");
    let cases: [(&str, Vec<&Path>); 4] = [
        ("no argument", vec![]),
        ("two arguments", vec![&valid, &valid]),
        ("a nonexistent path", vec![&missing]),
        ("a directory", vec![&directory]),
    ];
    for (what, args) in cases {
        let output = run(&args);
        assert_eq!(output.status.code(), Some(2), "{what}");
        assert!(
            output.stdout.is_empty() && !output.stderr.is_empty(),
            "{what}"
        );
    }
}

/// Criterion 4: two runs on every fixture give the same exit status and the same output.
#[test]
fn output_is_deterministic() {
    for file in files_under("") {
        let first = run(&[&file]);
        let second = run(&[&file]);
        assert_eq!(first.status, second.status, "{}", file.display());
        assert_eq!(first.stdout, second.stdout, "{}", file.display());
        assert_eq!(first.stderr, second.stderr, "{}", file.display());
    }
}
