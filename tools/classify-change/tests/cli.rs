//! Command-line behaviour: output, exit statuses and determinism. The binary runs with an
//! empty environment, which it must not need.

use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_classify-change");
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn fixture(name: &str) -> String {
    format!("{FIXTURES}/{name}")
}

fn run(args: &[&str]) -> Output {
    Command::new(BIN).args(args).env_clear().output().unwrap()
}

fn compute(block: &str) -> Output {
    run(&[
        "compute",
        "--block",
        &fixture(block),
        "--decisions",
        &fixture("decisions-light.yaml"),
    ])
}

const DEPENDENCY_RESULT: &str = "result:
  change_level: high
  effective_level: rigorous
  decisive: [m4]
  licence_decision_required: no
";

#[test]
fn computed_result_goes_to_standard_output_with_status_0() {
    let output = compute("block-dependency.yaml");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), DEPENDENCY_RESULT);
    assert!(output.stderr.is_empty());
}

#[test]
fn options_are_accepted_in_either_order() {
    let output = run(&[
        "compute",
        "--decisions",
        &fixture("decisions-light.yaml"),
        "--block",
        &fixture("block-dependency.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), DEPENDENCY_RESULT);
}

#[test]
fn same_input_gives_the_same_output() {
    let first = compute("block-dependency.yaml");
    for _ in 0..5 {
        assert_eq!(compute("block-dependency.yaml"), first);
    }
}

#[test]
fn refusal_reports_every_diagnostic_on_standard_error_with_status_1() {
    let output = compute("block-refused.yaml");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 2, "{stderr}");
    assert!(
        lines[0].starts_with("unknown_field at factors.m5 (line 8): "),
        "{stderr}"
    );
    assert!(
        lines[1].starts_with("invalid_value at signals.external_data_flow.value (line 10): "),
        "{stderr}"
    );
}

#[test]
fn wrong_usage_exits_2() {
    let block = fixture("block-dependency.yaml");
    let decisions = fixture("decisions-light.yaml");
    let cases: [&[&str]; 7] = [
        &[],
        &["check", "--block", &block, "--decisions", &decisions],
        &["compute", "--block", &block],
        &["compute", "--block", &block, "--decisions"],
        &[
            "compute",
            "--block",
            &block,
            "--block",
            &block,
            "--decisions",
            &decisions,
        ],
        &[
            "compute",
            "--block",
            &block,
            "--decisions",
            &decisions,
            "--extra",
        ],
        &["compute", &block, &decisions],
    ];
    for args in cases {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .starts_with("usage: "),
            "{args:?}"
        );
    }
}

#[test]
fn unreadable_file_exits_2() {
    let output = run(&[
        "compute",
        "--block",
        &fixture("absent.yaml"),
        "--decisions",
        &fixture("decisions-light.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("error: cannot read ")
    );
}
