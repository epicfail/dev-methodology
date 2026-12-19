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

/// The `result` section, then the `activities` section: every general guarantee at the
/// rigorous level, because the change alters behavior, and dependency verification, because
/// M4 is significant (§6.3).
const DEPENDENCY_RESULT: &str = "result:
  change_level: high
  effective_level: rigorous
  decisive: [m4]
  licence_decision_required: no
activities:
  required: [branch_and_pr, main_branch_protection, secret_scanning, classification_block, described_tests, local_tests, work_item, ci_checks, test_verification, owner_review, specification_and_plan, independent_review, dependency_verification]
  derogated: []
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

// --- profile ------------------------------------------------------------------------------

fn profile(decisions: &str) -> Output {
    run(&["profile", "--decisions", &fixture(decisions)])
}

#[test]
fn recommended_profile_goes_to_standard_output_with_status_0() {
    let output = profile("decisions-light.yaml");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "recommended_profile: light\ndecisive: [data, exposure]\n"
    );
    assert!(output.stderr.is_empty());
}

/// R2. §3.6: "It is deterministic: the same input and the same rules version give the same
/// result."
#[test]
fn profile_same_input_gives_the_same_output() {
    let first = profile("decisions-light.yaml");
    for _ in 0..5 {
        assert_eq!(profile("decisions-light.yaml"), first);
    }
}

#[test]
fn profile_mismatch_exits_1() {
    let output = profile("decisions-recommended-mismatch.yaml");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("recommended_profile_mismatch at (decisions file): "),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
}

#[test]
fn profile_wrong_usage_exits_2() {
    let decisions = fixture("decisions-light.yaml");
    let cases: [&[&str]; 6] = [
        &["profile"],
        &["profile", "--decisions"],
        &["profile", "--block", &decisions],
        &[
            "profile",
            "--decisions",
            &decisions,
            "--decisions",
            &decisions,
        ],
        &["profile", "--decisions", &decisions, "--extra"],
        &["profile", &decisions],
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
fn profile_unreadable_file_exits_2() {
    let output = profile("absent.yaml");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("error: cannot read ")
    );
}

// --- verify -------------------------------------------------------------------------------

const HEAD: &str = "89abcdef0123456789abcdef0123456789abcdef";

fn verify(head: &str) -> Output {
    run(&[
        "verify",
        "--description",
        &fixture("description-dependency.md"),
        "--head",
        head,
        "--decisions",
        &fixture("decisions-light.yaml"),
    ])
}

#[test]
fn verified_result_goes_to_standard_output_with_status_0() {
    let output = verify(HEAD);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), DEPENDENCY_RESULT);
    assert!(output.stderr.is_empty());
}

#[test]
fn verify_refusal_exits_1() {
    let output = verify("0123456789abcdef0123456789abcdef01234567");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("commit_mismatch at commit (line 1): "),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
}

#[test]
fn verify_wrong_usage_exits_2() {
    let description = fixture("description-dependency.md");
    let decisions = fixture("decisions-light.yaml");
    let cases: [&[&str]; 6] = [
        &[
            "verify",
            "--description",
            &description,
            "--decisions",
            &decisions,
        ],
        &["verify", "--description", &description, "--head", HEAD],
        &[
            "verify",
            "--block",
            &description,
            "--head",
            HEAD,
            "--decisions",
            &decisions,
        ],
        &[
            "verify",
            "--description",
            &description,
            "--head",
            HEAD,
            "--head",
            HEAD,
            "--decisions",
            &decisions,
        ],
        // The head must be a full commit, so that a wrong argument is not read as a
        // classification refused.
        &[
            "verify",
            "--description",
            &description,
            "--head",
            "89abcdef",
            "--decisions",
            &decisions,
        ],
        &[
            "verify",
            "--description",
            &description,
            "--head",
            &HEAD.to_uppercase(),
            "--decisions",
            &decisions,
        ],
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
fn verify_unreadable_description_exits_2() {
    let output = run(&[
        "verify",
        "--description",
        &fixture("absent.md"),
        "--head",
        HEAD,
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
