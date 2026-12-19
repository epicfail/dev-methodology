//! Scenarios with their expected result, derived from specification §3.3, §3.4 and §3.6 and
//! from the minimum scenarios of §8.2 that fall within this classifier, followed by
//! counterexamples that must be refused. Invented values only.

use classify_change::{Decisive, ErrorId, Level, Outcome, Profile, compute};

const RULES: &str = "0123456789abcdef0123456789abcdef01234567";

/// A valid decisions file (schema v1) with the given adopted profile.
fn decisions(profile: &str) -> String {
    format!(
        "schema_version: 1
methodology_version: \"test\"
rules_version: \"{RULES}\"
project_factors:
  data: {{value: ordinary, provenance: declared, reason: \"Invented sample records only\"}}
  exposure: {{value: local, provenance: declared, reason: \"A local tool with no network service\"}}
  impact: {{value: recoverable, provenance: declared, reason: \"Errors can be fixed by hand\"}}
profile:
  recommended: {profile}
  adopted: {profile}
permanent_derogations: []
adopted_practices: []
agent_data_policy:
  allowed_providers: []
  excluded_paths: []
review_conditions:
  observable: []
  declared: []
  last_declared_check: 2026-12-01
agent_trailer: false
"
    )
}

/// A block; the defaults describe a documentation-only change.
#[derive(Clone)]
struct Block {
    m1: &'static str,
    m2: &'static str,
    m3: &'static str,
    m4: &'static str,
    critical: Option<&'static str>,
    flow: &'static str,
    behavior: &'static str,
    control: &'static str,
}

const DOCS: Block = Block {
    m1: "form",
    m2: "none",
    m3: "revert",
    m4: "none",
    critical: None,
    flow: "no",
    behavior: "no",
    control: "no",
};

/// Critical characteristics, in the order sensitive function, executes code, identity and
/// provenance, status, licence.
fn critical(answers: [&str; 5]) -> String {
    let [
        sensitive_function,
        executes_code,
        identity_provenance,
        status,
        licence,
    ] = answers;
    format!(
        "{{sensitive_function: {sensitive_function}, executes_code: {executes_code}, identity_provenance: {identity_provenance}, status: {status}, licence: {licence}}}"
    )
}

impl Block {
    fn yaml(&self) -> String {
        let entry = |value: &str| {
            format!("{{value: {value}, provenance: declared, reason: \"Invented reason\"}}")
        };
        let m4 = match self.critical {
            Some(critical) => format!(
                "\n    value: {}\n    provenance: declared\n    reason: \"Invented reason\"\n    critical: {critical}",
                self.m4
            ),
            None => format!(" {}", entry(self.m4)),
        };
        format!(
            "commit: \"89abcdef0123456789abcdef0123456789abcdef\"
rules_version: \"{RULES}\"
factors:
  m1: {}
  m2: {}
  m3: {}
  m4:{m4}
signals:
  external_data_flow: {}
conditions:
  alters_behavior: {}
  changes_control_artifact: {}
",
            entry(self.m1),
            entry(self.m2),
            entry(self.m3),
            entry(self.flow),
            entry(self.behavior),
            entry(self.control),
        )
    }
}

fn run(block: &str, profile: &str) -> Outcome {
    match compute(block.as_bytes(), decisions(profile).as_bytes()) {
        Ok(outcome) => outcome,
        Err(diagnostics) => panic!("refused: {diagnostics:#?}\n{block}"),
    }
}

/// The identifiers of a refused calculation, in the order reported.
fn refused(block: &str, profile: &str) -> Vec<ErrorId> {
    match compute(block.as_bytes(), decisions(profile).as_bytes()) {
        Ok(outcome) => panic!("accepted: {outcome:?}\n{block}"),
        Err(diagnostics) => diagnostics.iter().map(|d| d.id).collect(),
    }
}

fn expect(outcome: &Outcome, change: Level, effective: Profile, decisive: &[Decisive]) {
    assert_eq!(outcome.change_level, change, "{outcome:?}");
    assert_eq!(outcome.effective_level, effective, "{outcome:?}");
    assert_eq!(outcome.decisive, decisive, "{outcome:?}");
}

use Decisive::{ExternalDataFlow, M1, M2, M3, M4, Profile as P};

// --- Scenarios (§8.2 and §3.3–§3.6) -------------------------------------------------------

/// §8.2: local script, documentation-only change → light.
#[test]
fn documentation_only_change_on_a_light_project_is_light() {
    let outcome = run(&DOCS.yaml(), "light");
    expect(
        &outcome,
        Level::Minimum,
        Profile::Light,
        &[M1, M2, M3, M4, P],
    );
    assert!(!outcome.licence_decision_required);
}

/// §8.2: light project that introduces authentication → M1 = security, high, rigorous.
#[test]
fn light_project_introducing_authentication_is_rigorous() {
    let block = Block {
        m1: "security",
        m2: "ordinary",
        behavior: "yes",
        ..DOCS
    };
    expect(
        &run(&block.yaml(), "light"),
        Level::High,
        Profile::Rigorous,
        &[M1],
    );
}

/// §8.2: rigorous project, typo fix → rigorous, decided by the profile.
#[test]
fn typo_fix_on_a_rigorous_project_stays_rigorous() {
    expect(
        &run(&DOCS.yaml(), "rigorous"),
        Level::Minimum,
        Profile::Rigorous,
        &[P],
    );
}

/// §3.3: a logic change is ordinary; on a light project it is intermediate.
#[test]
fn logic_change_on_a_light_project_is_intermediate() {
    let block = Block {
        m1: "logic",
        m2: "ordinary",
        behavior: "yes",
        ..DOCS
    };
    expect(
        &run(&block.yaml(), "light"),
        Level::Ordinary,
        Profile::Intermediate,
        &[M1, M2],
    );
}

/// §3.4: when profile and change level correspond, both are decisive.
#[test]
fn equal_profile_and_change_level_are_both_decisive() {
    let block = Block {
        m1: "logic",
        behavior: "yes",
        ..DOCS
    };
    expect(
        &run(&block.yaml(), "intermediate"),
        Level::Ordinary,
        Profile::Intermediate,
        &[M1, P],
    );
}

/// §8.2: new dependency with the "status" group unknown → high until verified.
#[test]
fn new_dependency_with_unknown_status_is_high() {
    let block = Block {
        m4: "significant",
        critical: Some(leak(critical(["no", "no", "no", "unknown", "no"]))),
        ..DOCS
    };
    expect(
        &run(&block.yaml(), "light"),
        Level::High,
        Profile::Rigorous,
        &[M4],
    );
}

/// §3.3: a significant change with a critical characteristic other than licence is high.
#[test]
fn dependency_that_executes_code_at_build_time_is_high() {
    let block = Block {
        m1: "logic",
        m2: "ordinary",
        m4: "significant",
        critical: Some(leak(critical(["no", "yes", "no", "no", "no"]))),
        behavior: "yes",
        ..DOCS
    };
    let outcome = run(&block.yaml(), "light");
    expect(&outcome, Level::High, Profile::Rigorous, &[M4]);
    assert!(!outcome.licence_decision_required);
}

/// §3.3: without critical characteristics a significant change is ordinary.
#[test]
fn verified_dependency_without_critical_characteristics_is_ordinary() {
    let block = Block {
        m4: "significant",
        critical: Some(leak(critical(["no", "no", "no", "no", "no"]))),
        ..DOCS
    };
    expect(
        &run(&block.yaml(), "light"),
        Level::Ordinary,
        Profile::Intermediate,
        &[M4],
    );
}

/// §3.3: licence does not raise the level; it requires an owner decision.
#[test]
fn problematic_licence_asks_for_a_decision_without_raising_the_level() {
    for licence in ["yes", "unknown"] {
        let block = Block {
            m4: "significant",
            critical: Some(leak(critical(["no", "no", "no", "no", licence]))),
            ..DOCS
        };
        let outcome = run(&block.yaml(), "light");
        expect(&outcome, Level::Ordinary, Profile::Intermediate, &[M4]);
        assert!(outcome.licence_decision_required, "licence {licence}");
    }
}

/// §3.3: a change to existing dependencies is ordinary.
#[test]
fn change_to_existing_dependencies_is_ordinary() {
    let block = Block {
        m4: "existing",
        ..DOCS
    };
    expect(
        &run(&block.yaml(), "light"),
        Level::Ordinary,
        Profile::Intermediate,
        &[M4],
    );
}

/// §3.3: the external data flow signal raises the level to at least ordinary, and an unknown
/// answer counts as yes (§3.6).
#[test]
fn external_data_flow_raises_the_level_to_ordinary() {
    for flow in ["yes", "unknown"] {
        let block = Block { flow, ..DOCS };
        expect(
            &run(&block.yaml(), "light"),
            Level::Ordinary,
            Profile::Intermediate,
            &[ExternalDataFlow],
        );
    }
}

/// §3.3: an absent signal is never decisive, even when everything else is minimum.
#[test]
fn absent_signal_is_not_decisive() {
    let outcome = run(&DOCS.yaml(), "light");
    assert!(!outcome.decisive.contains(&ExternalDataFlow));
}

/// §8.2 and §3.6: a factor answered "unknown" takes the most unfavorable value.
#[test]
fn unknown_factor_takes_the_most_unfavorable_value() {
    let cases = [
        (
            Block {
                m1: "unknown",
                ..DOCS
            },
            M1,
        ),
        (
            Block {
                m2: "unknown",
                ..DOCS
            },
            M2,
        ),
        (
            Block {
                m3: "unknown",
                ..DOCS
            },
            M3,
        ),
        (
            Block {
                m4: "unknown",
                ..DOCS
            },
            M4,
        ),
    ];
    for (block, factor) in cases {
        let outcome = run(&block.yaml(), "light");
        expect(&outcome, Level::High, Profile::Rigorous, &[factor]);
    }
    // An unknown M4 also leaves the licence unknown.
    let outcome = run(
        &Block {
            m4: "unknown",
            ..DOCS
        }
        .yaml(),
        "light",
    );
    assert!(outcome.licence_decision_required);
}

/// §3.6: a change to a control artifact is M1 = security; an unknown M1 is consistent with it.
#[test]
fn control_artifact_change_with_security_or_unknown_m1_is_accepted() {
    for m1 in ["security", "unknown"] {
        for control in ["yes", "unknown"] {
            let block = Block {
                m1,
                control,
                ..DOCS
            };
            expect(
                &run(&block.yaml(), "light"),
                Level::High,
                Profile::Rigorous,
                &[M1],
            );
        }
    }
}

/// The highest factor wins and every factor at that level is decisive.
#[test]
fn several_factors_at_the_highest_level_are_all_decisive() {
    let block = Block {
        m1: "security",
        m2: "sensitive",
        m3: "procedure",
        ..DOCS
    };
    expect(
        &run(&block.yaml(), "light"),
        Level::High,
        Profile::Rigorous,
        &[M1, M2],
    );
}

/// The `result` section, then the `activities` section (§6.3): without a behavior change,
/// neither `described_tests` nor `test_verification` (`tests/activities.rs`).
#[test]
fn output_is_the_result_section_then_the_activities() {
    let block = Block {
        m4: "significant",
        critical: Some(leak(critical(["no", "yes", "no", "no", "no"]))),
        ..DOCS
    };
    assert_eq!(
        run(&block.yaml(), "light").to_yaml(),
        "result:\n  change_level: high\n  effective_level: rigorous\n  decisive: [m4]\n  licence_decision_required: no\nactivities:\n  required: [branch_and_pr, main_branch_protection, secret_scanning, classification_block, local_tests, work_item, ci_checks, owner_review, specification_and_plan, independent_review, dependency_verification]\n  derogated: []\n"
    );
}

/// The `result` section is accepted and not read: an altered result is not detected here.
/// Comparing it with a new calculation is up to whoever runs the classifier.
#[test]
fn result_section_is_not_read() {
    let block = DOCS.yaml()
        + "result:\n  change_level: high\n  effective_level: rigorous\n  decisive: [m1]\n  anything: 1\n";
    expect(
        &run(&block, "light"),
        Level::Minimum,
        Profile::Light,
        &[M1, M2, M3, M4, P],
    );
}

/// `commit` is optional: a change is classified before it has a commit.
#[test]
fn commit_is_optional() {
    let block = DOCS
        .yaml()
        .replace("commit: \"89abcdef0123456789abcdef0123456789abcdef\"\n", "");
    run(&block, "light");
}

/// A block copied from a web page can have CRLF line endings.
#[test]
fn crlf_line_endings_give_the_same_result() {
    let block = DOCS.yaml().replace('\n', "\r\n");
    assert_eq!(run(&block, "light"), run(&DOCS.yaml(), "light"));
}

#[test]
fn same_input_gives_the_same_output() {
    let block = Block {
        m1: "logic",
        m4: "significant",
        critical: Some(leak(critical(["unknown", "no", "no", "no", "unknown"]))),
        ..DOCS
    };
    let first = run(&block.yaml(), "intermediate");
    for _ in 0..10 {
        assert_eq!(run(&block.yaml(), "intermediate"), first);
    }
}

// --- Counterexamples ----------------------------------------------------------------------

/// §3.6: a field left empty makes the calculation refused.
#[test]
fn empty_or_absent_field_is_refused() {
    let base = DOCS.yaml();
    let cases = [
        base.replace("m3: {value: revert,", "m3: {value: ,"),
        base.replace("m3: {value: revert,", "m3: {value: null,"),
        base.replace("m3: {value: revert,", "m3: {value: \"  \","),
        base.replace(
            "m2: {value: none, provenance: declared,",
            "m2: {value: none,",
        ),
        base.replace(
            "m1: {value: form, provenance: declared, reason: \"Invented reason\"}",
            "m1: {value: form, provenance: declared, reason: ~}",
        ),
        base.replace(
            "  alters_behavior: {value: no, provenance: declared, reason: \"Invented reason\"}\n",
            "",
        ),
        base.replace(&format!("rules_version: \"{RULES}\"\n"), ""),
        base.replace(
            "commit: \"89abcdef0123456789abcdef0123456789abcdef\"",
            "commit:",
        ),
    ];
    for block in cases {
        assert_eq!(refused(&block, "light"), [ErrorId::MissingField], "{block}");
    }
}

#[test]
fn missing_sections_are_all_reported() {
    let block = format!("rules_version: \"{RULES}\"\n");
    assert_eq!(
        refused(&block, "light"),
        [
            ErrorId::MissingField,
            ErrorId::MissingField,
            ErrorId::MissingField
        ]
    );
}

#[test]
fn unknown_fields_are_refused_at_every_level() {
    let base = DOCS.yaml();
    let cases = [
        base.clone() + "level: minimum\n",
        base.replace("  m1:", "  m5: {value: form}\n  m1:"),
        base.replace("{value: form,", "{value: form, confirmed: yes,"),
        base.replace(
            "external_data_flow:",
            "external_flow: {value: no}\n  external_data_flow:",
        ),
    ];
    for block in cases {
        assert!(
            refused(&block, "light").contains(&ErrorId::UnknownField),
            "{block}"
        );
    }
}

#[test]
fn values_outside_the_allowed_lists_are_refused() {
    let base = DOCS.yaml();
    let cases = [
        base.replace("{value: form,", "{value: Form,"),
        base.replace("{value: form,", "{value: medium,"),
        base.replace("{value: form,", "{value: true,"),
        base.replace("{value: form,", "{value: [form],"),
        base.replace("{value: revert,", "{value: reversible,"),
        base.replace(
            "external_data_flow: {value: no,",
            "external_data_flow: {value: false,",
        ),
        base.replace(
            "{value: form, provenance: declared,",
            "{value: form, provenance: guessed,",
        ),
        base.replace(
            "commit: \"89abcdef0123456789abcdef0123456789abcdef\"",
            "commit: 89abcdef",
        ),
        base.replace(
            "commit: \"89abcdef0123456789abcdef0123456789abcdef\"",
            "commit: \"89ABCDEF0123456789ABCDEF0123456789ABCDEF\"",
        ),
        base.replace("factors:\n", "factors: none\n")
            .replace("  m", "#  m"),
    ];
    for block in cases {
        assert_eq!(refused(&block, "light"), [ErrorId::InvalidValue], "{block}");
    }
}

/// §3.6 and §3.7: "unknown" is a declaration, never a detected fact.
#[test]
fn unknown_with_detected_provenance_is_refused() {
    let block = DOCS.yaml().replace(
        "m2: {value: none, provenance: declared,",
        "m2: {value: unknown, provenance: detected,",
    );
    assert_eq!(refused(&block, "light"), [ErrorId::UnknownRequiresDeclared]);
}

#[test]
fn critical_characteristics_are_required_for_a_significant_change() {
    let block = Block {
        m4: "significant",
        ..DOCS
    };
    assert_eq!(refused(&block.yaml(), "light"), [ErrorId::MissingField]);
}

#[test]
fn every_critical_characteristic_is_required_and_checked() {
    let block = Block {
        m4: "significant",
        critical: Some("{sensitive_function: no, executes_code: maybe, status: ~, licence: no}"),
        ..DOCS
    };
    assert_eq!(
        refused(&block.yaml(), "light"),
        [
            ErrorId::InvalidValue,
            ErrorId::MissingField,
            ErrorId::MissingField
        ]
    );
}

/// The block cannot keep characteristics of a dependency change that is no longer there.
#[test]
fn critical_characteristics_without_a_significant_change_are_refused() {
    for m4 in ["none", "existing", "unknown"] {
        let block = Block {
            m4,
            critical: Some(leak(critical(["no", "no", "no", "no", "no"]))),
            ..DOCS
        };
        assert_eq!(
            refused(&block.yaml(), "light"),
            [ErrorId::CriticalNotAllowed],
            "m4 {m4}"
        );
    }
}

/// §3.6: a change to a control artifact is always M1 = security.
#[test]
fn control_artifact_change_with_a_lower_m1_is_refused() {
    for m1 in ["form", "logic"] {
        for control in ["yes", "unknown"] {
            let block = Block {
                m1,
                control,
                ..DOCS
            };
            assert_eq!(
                refused(&block.yaml(), "light"),
                [ErrorId::ControlArtifactRequiresSecurity],
                "m1 {m1}, control {control}"
            );
        }
    }
}

/// README, "Rules version": the block and the decisions file must give the same rules version.
#[test]
fn different_rules_version_is_refused() {
    let block = DOCS
        .yaml()
        .replace(RULES, "fedcba9876543210fedcba9876543210fedcba98");
    assert_eq!(refused(&block, "light"), [ErrorId::RulesVersionMismatch]);
}

#[test]
fn invalid_decisions_file_is_refused() {
    let invalid = decisions("light").replace("adopted: light", "adopted: medium");
    let diagnostics = compute(DOCS.yaml().as_bytes(), invalid.as_bytes()).unwrap_err();
    assert_eq!(
        diagnostics.iter().map(|d| d.id).collect::<Vec<_>>(),
        [ErrorId::InvalidDecisionsFile]
    );
    assert!(
        diagnostics[0].to_string().contains("profile.adopted"),
        "{}",
        diagnostics[0]
    );
}

/// The block follows the lexical rules of the decisions-file parser.
#[test]
fn malformed_yaml_is_refused() {
    let base = DOCS.yaml();
    let cases = [
        "factors: [\n".to_owned(),
        "- a list at the root\n".to_owned(),
        base.clone() + &format!("rules_version: \"{RULES}\"\n"),
        base.replace("m2: {value: none,", "m2: {value: &a none,"),
        base.clone() + "---\nrules_version: x\n",
        base.replace("Invented reason", "Invented \u{202e}reason"),
    ];
    for block in cases {
        let ids = refused(&block, "light");
        assert!(
            !ids.is_empty() && ids.iter().all(|id| *id == ErrorId::InvalidYaml),
            "{ids:?}\n{block}"
        );
    }
}

/// Text copied from the block cannot split an output line.
#[test]
fn diagnostics_escape_copied_text() {
    let block = DOCS
        .yaml()
        .replace("{value: form,", "{value: \"form\\nfake_line\",");
    let diagnostics = compute(block.as_bytes(), decisions("light").as_bytes()).unwrap_err();
    let line = diagnostics[0].to_string();
    assert!(
        !line.contains('\n') && line.contains("form\\nfake_line"),
        "{line}"
    );
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}
