//! Scenarios of the general guarantees and specific activities of specification §6.3, with
//! their expected results, followed by counterexamples that must be refused. The owner
//! approved the rows on 2026-12-20 (plan of block I, issue #54); the row identifiers are those
//! of that plan. Invented values only.
//!
//! Inputs start from a documentation-only block: m1 form, m2 none, m3 revert, m4 none, no
//! external data flow, `alters_behavior` no, `changes_control_artifact` no. Each row states
//! what it changes. The profile is the adopted one.

use classify_change::{
    Activity, Answer, Criteria, ErrorId, M1, M2, M3, M4, Outcome, Profile, compute, rules, verify,
};

const RULES: &str = "0123456789abcdef0123456789abcdef01234567";
const HEAD: &str = "89abcdef0123456789abcdef0123456789abcdef";

// --- Expected lists, written out in the order of the output --------------------------------

/// G(L, no): the general guarantees of the light level, without the one that presupposes a
/// behavior change.
const G_L_NO: &str =
    "branch_and_pr, main_branch_protection, secret_scanning, classification_block, local_tests";
/// G(L, yes).
const G_L_YES: &str = "branch_and_pr, main_branch_protection, secret_scanning, classification_block, described_tests, local_tests";
/// G(I, no).
const G_I_NO: &str = "branch_and_pr, main_branch_protection, secret_scanning, classification_block, local_tests, work_item, ci_checks, owner_review";
/// G(I, yes).
const G_I_YES: &str = "branch_and_pr, main_branch_protection, secret_scanning, classification_block, described_tests, local_tests, work_item, ci_checks, test_verification, owner_review";
/// G(R, no).
const G_R_NO: &str = "branch_and_pr, main_branch_protection, secret_scanning, classification_block, local_tests, work_item, ci_checks, owner_review, specification_and_plan, independent_review";
/// G(R, yes): all twelve general guarantees.
const G_R_YES: &str = "branch_and_pr, main_branch_protection, secret_scanning, classification_block, described_tests, local_tests, work_item, ci_checks, test_verification, owner_review, specification_and_plan, independent_review";

/// A list of general guarantees followed by specific activities.
fn with(guarantees: &str, activities: &str) -> String {
    format!("{guarantees}, {activities}")
}

// --- Inputs ---------------------------------------------------------------------------------

/// The project part of a decisions file (schema v1); the rest is fixed.
#[derive(Clone, Copy)]
struct Project {
    data: &'static str,
    exposure: &'static str,
    impact: &'static str,
    recommended: &'static str,
    adopted: &'static str,
    gap_justification: Option<&'static str>,
    derogation: Option<&'static str>,
}

/// A local tool with ordinary data: recommended and adopted light.
const LIGHT: Project = Project {
    data: "ordinary",
    exposure: "local",
    impact: "recoverable",
    recommended: "light",
    adopted: "light",
    gap_justification: None,
    derogation: None,
};

/// F2 of `tests/profile.rs` (§9, variant B): ordinary data, Internet, recoverable;
/// intermediate.
const INTERMEDIATE: Project = Project {
    exposure: "internet",
    recommended: "intermediate",
    adopted: "intermediate",
    ..LIGHT
};

/// F3 of `tests/profile.rs` (§9, variant C): sensitive data, Internet, severe; rigorous.
const RIGOROUS: Project = Project {
    data: "sensitive",
    exposure: "internet",
    impact: "severe",
    recommended: "rigorous",
    adopted: "rigorous",
    ..LIGHT
};

impl Project {
    fn yaml(&self) -> String {
        let gap = self
            .gap_justification
            .map(|text| format!("  gap_justification: \"{text}\"\n"))
            .unwrap_or_default();
        let derogations = match self.derogation {
            Some(activity) => format!(
                "permanent_derogations:\n  - activity: {activity}\n    reason: \"Invented reason\"\n    risk_accepted: \"Invented accepted risk\"\n    review_when: \"Invented review condition\"\n"
            ),
            None => "permanent_derogations: []\n".to_owned(),
        };
        format!(
            "schema_version: 1
methodology_version: \"test\"
rules_version: \"{RULES}\"
project_factors:
  data: {{value: {}, provenance: declared, reason: \"Invented reason\"}}
  exposure: {{value: {}, provenance: declared, reason: \"Invented reason\"}}
  impact: {{value: {}, provenance: declared, reason: \"Invented reason\"}}
profile:
  recommended: {}
  adopted: {}
{gap}{derogations}adopted_practices: []
agent_data_policy:
  allowed_providers: []
  excluded_paths: []
review_conditions:
  observable: []
  declared: []
  last_declared_check: 2026-12-01
agent_trailer: false
",
            self.data, self.exposure, self.impact, self.recommended, self.adopted,
        )
    }
}

/// A block; the defaults describe a documentation-only change.
#[derive(Clone, Copy)]
struct Block {
    m1: &'static str,
    m2: &'static str,
    m3: &'static str,
    m4: &'static str,
    /// Critical characteristics, in the order sensitive function, executes code, identity and
    /// provenance, status, licence; given exactly when m4 is significant.
    critical: Option<[&'static str; 5]>,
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

impl Block {
    fn yaml(&self) -> String {
        let entry = |value: &str| {
            format!("{{value: {value}, provenance: declared, reason: \"Invented reason\"}}")
        };
        let m4 = match self.critical {
            Some(
                [
                    sensitive_function,
                    executes_code,
                    identity_provenance,
                    status,
                    licence,
                ],
            ) => {
                format!(
                    "\n    value: {}\n    provenance: declared\n    reason: \"Invented reason\"\n    critical: {{sensitive_function: {sensitive_function}, executes_code: {executes_code}, identity_provenance: {identity_provenance}, status: {status}, licence: {licence}}}",
                    self.m4
                )
            }
            None => format!(" {}", entry(self.m4)),
        };
        format!(
            "commit: \"{HEAD}\"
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

fn run(block: &Block, project: &Project) -> Outcome {
    let (block, decisions) = (block.yaml(), project.yaml());
    match compute(block.as_bytes(), decisions.as_bytes()) {
        Ok(outcome) => outcome,
        Err(diagnostics) => panic!("refused: {diagnostics:#?}\n{block}\n{decisions}"),
    }
}

fn names(activities: &[Activity]) -> String {
    let names: Vec<&str> = activities.iter().map(|a| a.as_str()).collect();
    names.join(", ")
}

/// The effective level, `required` and `derogated` of an accepted calculation.
fn expect(block: &Block, project: &Project, effective: Profile, required: &str, derogated: &str) {
    let outcome = run(block, project);
    assert_eq!(outcome.effective_level, effective, "{outcome:?}");
    assert_eq!(names(&outcome.required), required, "required: {outcome:?}");
    assert_eq!(
        names(&outcome.derogated),
        derogated,
        "derogated: {outcome:?}"
    );
}

fn refused(block: &str, project: &Project) -> Vec<ErrorId> {
    match compute(block.as_bytes(), project.yaml().as_bytes()) {
        Ok(outcome) => panic!("accepted: {outcome:?}\n{block}"),
        Err(diagnostics) => diagnostics.iter().map(|d| d.id).collect(),
    }
}

// --- T: rules tables ------------------------------------------------------------------------

/// The criteria of the documentation-only block: no condition or criterion holds.
const NEUTRAL: Criteria = Criteria {
    m1: M1::Form,
    m2: M2::None,
    m3: M3::Revert,
    m4: M4::None,
    external_data_flow: Answer::No,
    alters_behavior: Answer::No,
    changes_control_artifact: Answer::No,
};

const LEVELS: [Profile; 3] = [Profile::Light, Profile::Intermediate, Profile::Rigorous];

/// T1. §6.3: "Levels are cumulative." "| New or changed behavior covered by a test with a
/// short description | ✔ | ✔ | ✔ |", "| Work item with goal and completion criterion | — | ✔ |
/// ✔ |", and the other ten rows of "General guarantees". ""New or changed behavior covered
/// by a test with a short description" and "Test verification independent of the
/// implementing agent" presuppose that the change alters behavior." §3.6: "a missing
/// condition is refused, an unknown one counts as yes." Every effective level with
/// `alters_behavior` yes, no and unknown, on the rules function: the light rows with a
/// behavior change are reached only here (plan of block I on issue #54, section 6).
#[test]
fn t1_general_guarantees_follow_the_level_and_the_behavior_condition() {
    use Answer::{No, Unknown, Yes};
    use Profile::{Intermediate as I, Light as L, Rigorous as R};
    #[rustfmt::skip]
    let table: [(Profile, Answer, &str); 9] = [
        (L, No, G_L_NO), (L, Yes, G_L_YES), (L, Unknown, G_L_YES),
        (I, No, G_I_NO), (I, Yes, G_I_YES), (I, Unknown, G_I_YES),
        (R, No, G_R_NO), (R, Yes, G_R_YES), (R, Unknown, G_R_YES),
    ];
    for (level, alters_behavior, expected) in table {
        let criteria = Criteria {
            alters_behavior,
            ..NEUTRAL
        };
        let applies: Vec<Activity> = Activity::ALL
            .into_iter()
            .filter(|&activity| rules::applies(activity, level, &criteria))
            .collect();
        assert_eq!(names(&applies), expected, "{level:?}, {alters_behavior:?}");
    }
}

/// T2. §6.3, "Specific activities": "| Dependency verification (identity, provenance, security
/// advisories, licence) | M4 = significant introduction or change | All |", "| Restoration
/// test; earlier evidence is reused if still valid and on a system of the same type | M3 =
/// reversible by procedure | All |", "| Explicit owner confirmation before merge,
/// distinguishing established from precautionary irreversibility | M3 = irreversible | All
/// |", "| External flow sheet: which data, to whom, why | Signal "external data flow" | All
/// |", "| Test of the changed control: it blocks what it must and lets through what it must |
/// The change modifies a control artifact (3.6, 4.6) | All |", "| Proportionate threat
/// analysis | M1 = security, or M2 = sensitive, or external data flow | Rigorous |", "|
/// Automated security checks of the tech package | M1 = security, or M2 = sensitive |
/// Intermediate |". Each value of each input of a criterion, the other inputs neutral, at the
/// three levels; "unknown" counts as the most unfavorable value (§3.6), and M3 unknown as
/// irreversible (decision I-5).
#[test]
fn t2_specific_activities_follow_their_criterion_and_level() {
    use Activity::{
        ControlChangeTest, DependencyVerification, ExternalFlowSheet, IrreversibilityConfirmation,
        RestorationTest, SecurityChecks, ThreatAnalysis,
    };
    const ALL: [bool; 3] = [true, true, true];
    const NONE: [bool; 3] = [false, false, false];
    const RIGOROUS_ONLY: [bool; 3] = [false, false, true];
    const FROM_INTERMEDIATE: [bool; 3] = [false, true, true];
    let n = NEUTRAL;
    #[rustfmt::skip]
    let table: [(Activity, Criteria, [bool; 3]); 40] = [
        (DependencyVerification, Criteria { m4: M4::None, ..n }, NONE),
        (DependencyVerification, Criteria { m4: M4::Existing, ..n }, NONE),
        (DependencyVerification, Criteria { m4: M4::Significant, ..n }, ALL),
        (DependencyVerification, Criteria { m4: M4::Unknown, ..n }, ALL),
        (RestorationTest, Criteria { m3: M3::Revert, ..n }, NONE),
        (RestorationTest, Criteria { m3: M3::Procedure, ..n }, ALL),
        (RestorationTest, Criteria { m3: M3::Irreversible, ..n }, NONE),
        (RestorationTest, Criteria { m3: M3::Unknown, ..n }, NONE),
        (IrreversibilityConfirmation, Criteria { m3: M3::Revert, ..n }, NONE),
        (IrreversibilityConfirmation, Criteria { m3: M3::Procedure, ..n }, NONE),
        (IrreversibilityConfirmation, Criteria { m3: M3::Irreversible, ..n }, ALL),
        (IrreversibilityConfirmation, Criteria { m3: M3::Unknown, ..n }, ALL),
        (ExternalFlowSheet, Criteria { external_data_flow: Answer::No, ..n }, NONE),
        (ExternalFlowSheet, Criteria { external_data_flow: Answer::Yes, ..n }, ALL),
        (ExternalFlowSheet, Criteria { external_data_flow: Answer::Unknown, ..n }, ALL),
        (ControlChangeTest, Criteria { changes_control_artifact: Answer::No, ..n }, NONE),
        (ControlChangeTest, Criteria { changes_control_artifact: Answer::Yes, ..n }, ALL),
        (ControlChangeTest, Criteria { changes_control_artifact: Answer::Unknown, ..n }, ALL),
        (ThreatAnalysis, Criteria { m1: M1::Form, ..n }, NONE),
        (ThreatAnalysis, Criteria { m1: M1::Logic, ..n }, NONE),
        (ThreatAnalysis, Criteria { m1: M1::Security, ..n }, RIGOROUS_ONLY),
        (ThreatAnalysis, Criteria { m1: M1::Unknown, ..n }, RIGOROUS_ONLY),
        (ThreatAnalysis, Criteria { m2: M2::None, ..n }, NONE),
        (ThreatAnalysis, Criteria { m2: M2::Ordinary, ..n }, NONE),
        (ThreatAnalysis, Criteria { m2: M2::Sensitive, ..n }, RIGOROUS_ONLY),
        (ThreatAnalysis, Criteria { m2: M2::Unknown, ..n }, RIGOROUS_ONLY),
        (ThreatAnalysis, Criteria { external_data_flow: Answer::No, ..n }, NONE),
        (ThreatAnalysis, Criteria { external_data_flow: Answer::Yes, ..n }, RIGOROUS_ONLY),
        (ThreatAnalysis, Criteria { external_data_flow: Answer::Unknown, ..n }, RIGOROUS_ONLY),
        (SecurityChecks, Criteria { m1: M1::Form, ..n }, NONE),
        (SecurityChecks, Criteria { m1: M1::Logic, ..n }, NONE),
        (SecurityChecks, Criteria { m1: M1::Security, ..n }, FROM_INTERMEDIATE),
        (SecurityChecks, Criteria { m1: M1::Unknown, ..n }, FROM_INTERMEDIATE),
        (SecurityChecks, Criteria { m2: M2::None, ..n }, NONE),
        (SecurityChecks, Criteria { m2: M2::Ordinary, ..n }, NONE),
        (SecurityChecks, Criteria { m2: M2::Sensitive, ..n }, FROM_INTERMEDIATE),
        (SecurityChecks, Criteria { m2: M2::Unknown, ..n }, FROM_INTERMEDIATE),
        (SecurityChecks, Criteria { external_data_flow: Answer::No, ..n }, NONE),
        (SecurityChecks, Criteria { external_data_flow: Answer::Yes, ..n }, NONE),
        (SecurityChecks, Criteria { external_data_flow: Answer::Unknown, ..n }, NONE),
    ];
    for (activity, criteria, expected) in table {
        let found = LEVELS.map(|level| rules::applies(activity, level, &criteria));
        assert_eq!(found, expected, "{activity:?}, {criteria:?}");
    }
}

// --- V: the three cases of v5.4 -------------------------------------------------------------

/// V1. A `Cargo.toml` setting that stops running a test file. §3.3, Logic: "configuration that
/// changes program behavior or the execution or effectiveness of tests". §3.6: "whether the
/// change alters behavior, meaning the behavior of the program or the execution or
/// effectiveness of tests (3.3)". Issue #54, decision 2, first example. The "not verifiable"
/// outcome of §6.1 is phase 5; how `described_tests` is met by such a change is the limit
/// accepted with v5.4.
#[test]
fn v1_test_configuration_that_stops_a_test_alters_behavior() {
    let block = Block {
        m1: "logic",
        behavior: "yes",
        ..DOCS
    };
    expect(&block, &LIGHT, Profile::Intermediate, G_I_YES, "");
}

/// V2a. `.gitattributes` with `*.toml -diff`, not a control artifact. §3.3, Security:
/// "configuration that touches credentials or permissions, or changes the behavior of a
/// control". §3.6: "A change that affects a control, but neither the program nor the tests,
/// does not alter behavior; the second condition applies to it only if it changes a control
/// artifact (4.6)." Issue #54, decision 2, second example. M1 security is the agent's input
/// choice: with that file, gitleaks 8.30.1 reports no invented credential (issue #36, case 3).
#[test]
fn v2a_gitattributes_not_a_control_artifact() {
    let block = Block {
        m1: "security",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_NO, "threat_analysis, security_checks"),
        "",
    );
}

/// V2b. The same file, if block F makes it a control artifact. §6.3: "| Test of the changed
/// control: it blocks what it must and lets through what it must | The change modifies a
/// control artifact (3.6, 4.6) | All |". §3.6: "and whether it changes a control artifact
/// (4.6), which is always M1 = security."
#[test]
fn v2b_gitattributes_as_a_control_artifact() {
    let block = Block {
        m1: "security",
        control: "yes",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(
            G_R_NO,
            "control_change_test, threat_analysis, security_checks",
        ),
        "",
    );
}

/// V3. §8.2: "| Rigorous project, typo fix | Effective level rigorous; guarantees that
/// presuppose a behavior change (new tests, test verification) do not apply; specification
/// reduced to one sentence; independent review still applies |". Issue #54, decision 2, third
/// example. A specification "reduced to one sentence" is proportion, not calculation.
#[test]
fn v3_typo_in_a_rigorous_project() {
    expect(&DOCS, &RIGOROUS, Profile::Rigorous, G_R_NO, "");
}

// --- S: minimum scenarios of §8.2 that name activities --------------------------------------

/// S1. §8.2: "| Local script, documentation-only change | Effective level light; no new tests
/// or test verification; work item optional |". "Optional": `work_item` is not required.
#[test]
fn s1_documentation_only_change_on_a_local_script() {
    expect(&DOCS, &LIGHT, Profile::Light, G_L_NO, "");
}

/// S2. §8.2: "| Multi-user web app reachable from the Internet with ordinary data, new CSV
/// export | Profile intermediate; effective level intermediate; work item, test verification
/// in CI, owner review |". §9: "| Export expenses to CSV | M1 logic, M2 ordinary → ordinary |
/// Intermediate | Work item with completion criterion; described tests, verified in CI
/// independently of the implementer; owner review with checklist; user documentation |".
/// User documentation is not a guarantee of §6.3.
#[test]
fn s2_csv_export_on_a_multi_user_web_app() {
    let block = Block {
        m1: "logic",
        m2: "ordinary",
        behavior: "yes",
        ..DOCS
    };
    expect(&block, &INTERMEDIATE, Profile::Intermediate, G_I_YES, "");
}

/// S3. §8.2: "| Light project that introduces authentication | M1 = security, change level
/// high, effective level rigorous; threat analysis and the tech package's security checks are
/// pertinent |".
#[test]
fn s3_light_project_introducing_authentication() {
    let block = Block {
        m1: "security",
        m2: "ordinary",
        behavior: "yes",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_YES, "threat_analysis, security_checks"),
        "",
    );
}

/// S4. §8.2: "| New dependency with the "status" group unknown | Change level high until
/// verified |". §6.3: "| Dependency verification (identity, provenance, security advisories,
/// licence) | M4 = significant introduction or change | All |".
#[test]
fn s4_new_dependency_with_unknown_status() {
    let block = Block {
        m4: "significant",
        critical: Some(["no", "no", "no", "unknown", "no"]),
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_NO, "dependency_verification"),
        "",
    );
}

/// S5. §8.2: "| Rigorous profile recommended, light adopted | Both recorded with the
/// justification of the gap; effective level = the higher of light and the change level |".
/// §3.2: "The recommended profile stays recorded but does not enter the calculation of the
/// effective level." §6.3: "What a change requires depends on its effective level (3.4)."
#[test]
fn s5_light_adopted_under_a_rigorous_recommendation() {
    let s5 = Project {
        adopted: "light",
        gap_justification: Some("Invented justification and accepted risk"),
        ..RIGOROUS
    };
    expect(&DOCS, &s5, Profile::Light, G_L_NO, "");
}

// S6. §8.2: "| A factor answered "unknown" / a field left empty | Most unfavorable value
// applied and noted / calculation refused |". §3.6: ""Unknown" (declared) is accepted with
// the most unfavorable value, signals included." and "an unknown one counts as yes." Light
// profile, one input at a time. The field left empty is C3.

/// S6a. `alters_behavior` unknown counts as yes.
#[test]
fn s6a_unknown_behavior_change_counts_as_yes() {
    let block = Block {
        m1: "logic",
        behavior: "unknown",
        ..DOCS
    };
    expect(&block, &LIGHT, Profile::Intermediate, G_I_YES, "");
}

/// S6b. `changes_control_artifact` unknown counts as yes.
#[test]
fn s6b_unknown_control_artifact_counts_as_yes() {
    let block = Block {
        m1: "security",
        control: "unknown",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(
            G_R_NO,
            "control_change_test, threat_analysis, security_checks",
        ),
        "",
    );
}

/// S6c. M3 unknown counts as irreversible, not as reversible by procedure (decision I-5).
/// §3.1: "the most unfavorable value compatible with what is known is used, and noted". §3.3:
/// "Full restoration is not possible, or not demonstrated (for example, a backup never tested:
/// a precautionary value, noted as such)".
#[test]
fn s6c_unknown_reversibility_asks_for_the_irreversibility_confirmation() {
    let block = Block {
        m3: "unknown",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_NO, "irreversibility_confirmation"),
        "",
    );
}

/// S6d. M4 unknown counts as a significant change; the licence decision stays required.
#[test]
fn s6d_unknown_dependency_change_asks_for_dependency_verification() {
    let block = Block {
        m4: "unknown",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_NO, "dependency_verification"),
        "",
    );
    assert!(run(&block, &LIGHT).licence_decision_required);
}

/// S6e. An unknown external data flow counts as yes.
#[test]
fn s6e_unknown_external_flow_asks_for_the_flow_sheet() {
    let block = Block {
        flow: "unknown",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Intermediate,
        &with(G_I_NO, "external_flow_sheet"),
        "",
    );
}

/// S6f. M1 unknown counts as security.
#[test]
fn s6f_unknown_area_counts_as_security() {
    let block = Block {
        m1: "unknown",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_NO, "threat_analysis, security_checks"),
        "",
    );
}

/// S6g. M2 unknown counts as sensitive data.
#[test]
fn s6g_unknown_data_counts_as_sensitive() {
    let block = Block {
        m2: "unknown",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_NO, "threat_analysis, security_checks"),
        "",
    );
}

// --- E: worked example of §9, variant B (intermediate profile) ------------------------------

/// E1. §9: "| Change a button's color | M1 form, nothing else → minimum | Intermediate | Work
/// item; no new tests, because behavior does not change; CI checks; owner review."
#[test]
fn e1_button_color_on_an_intermediate_project() {
    expect(&DOCS, &INTERMEDIATE, Profile::Intermediate, G_I_NO, "");
}

/// E2. §9: "| Sign in with a Google account | M1 security; M4 new authentication library, with
/// a critical characteristic (sensitive function) → high | Rigorous | Specification and plan;
/// proportionate threat analysis; the tech package's security checks; dependency
/// verification; tests for denied access; independent review." M2 ordinary is the agent's
/// input choice: §9 does not give it.
const E2: Block = Block {
    m1: "security",
    m2: "ordinary",
    m4: "significant",
    critical: Some(["yes", "no", "no", "no", "no"]),
    behavior: "yes",
    ..DOCS
};

#[test]
fn e2_sign_in_with_an_external_account() {
    expect(
        &E2,
        &INTERMEDIATE,
        Profile::Rigorous,
        &with(
            G_R_YES,
            "dependency_verification, threat_analysis, security_checks",
        ),
        "",
    );
}

/// E2-F. §9: "If the change sends project data to Google, the external flow sheet is also
/// pertinent".
#[test]
fn e2f_sign_in_that_sends_project_data_out() {
    let block = Block { flow: "yes", ..E2 };
    expect(
        &block,
        &INTERMEDIATE,
        Profile::Rigorous,
        &with(
            G_R_YES,
            "dependency_verification, external_flow_sheet, threat_analysis, security_checks",
        ),
        "",
    );
}

// --- P: pertinence and level ----------------------------------------------------------------

/// P1. §6.3: "| External flow sheet: which data, to whom, why | Signal "external data flow" |
/// All |" and "| Proportionate threat analysis | M1 = security, or M2 = sensitive, or external
/// data flow | Rigorous |": on a light project the flow gives intermediate, so no threat
/// analysis.
#[test]
fn p1_external_flow_on_a_light_project_has_no_threat_analysis() {
    let block = Block {
        flow: "yes",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Intermediate,
        &with(G_I_NO, "external_flow_sheet"),
        "",
    );
}

/// P2. The same rows of §6.3, on a rigorous project.
#[test]
fn p2_external_flow_on_a_rigorous_project_has_threat_analysis() {
    let block = Block {
        flow: "yes",
        ..DOCS
    };
    expect(
        &block,
        &RIGOROUS,
        Profile::Rigorous,
        &with(G_R_NO, "external_flow_sheet, threat_analysis"),
        "",
    );
}

/// P3. §6.3: "| Dependency verification (identity, provenance, security advisories, licence)
/// | M4 = significant introduction or change | All |", also when the level is not high.
#[test]
fn p3_significant_dependency_change_without_critical_characteristics() {
    let block = Block {
        m4: "significant",
        critical: Some(["no", "no", "no", "no", "no"]),
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Intermediate,
        &with(G_I_NO, "dependency_verification"),
        "",
    );
}

/// P3-N. The same row: a change to existing dependencies is not "M4 = significant
/// introduction or change".
#[test]
fn p3n_change_to_existing_dependencies_has_no_dependency_verification() {
    let block = Block {
        m4: "existing",
        ..DOCS
    };
    expect(&block, &LIGHT, Profile::Intermediate, G_I_NO, "");
}

/// P4. §6.3: "| Restoration test; earlier evidence is reused if still valid and on a system of
/// the same type | M3 = reversible by procedure | All |".
#[test]
fn p4_reversible_by_procedure_asks_for_a_restoration_test() {
    let block = Block {
        m3: "procedure",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Intermediate,
        &with(G_I_NO, "restoration_test"),
        "",
    );
}

/// P5. §6.3: "| Explicit owner confirmation before merge, distinguishing established from
/// precautionary irreversibility | M3 = irreversible | All |".
#[test]
fn p5_irreversible_change_asks_for_the_owner_confirmation() {
    let block = Block {
        m3: "irreversible",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_NO, "irreversibility_confirmation"),
        "",
    );
}

/// P6. A change to a CI workflow. §4.6: "The control artifacts live in the same repository as
/// the code they check: decisions file, CI workflows, gate script, classifier and its rules
/// table, git hooks, platform rules and their versioned copies, AGENTS.md." With the rows of
/// T2 and V2b: a control artifact means M1 = security, so the threat analysis and the security
/// checks are pertinent too.
#[test]
fn p6_change_to_a_control_artifact() {
    let block = Block {
        m1: "security",
        control: "yes",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(
            G_R_NO,
            "control_change_test, threat_analysis, security_checks",
        ),
        "",
    );
}

/// P7. §6.3: "| Proportionate threat analysis | M1 = security, or M2 = sensitive, or external
/// data flow | Rigorous |" and "| Automated security checks of the tech package | M1 =
/// security, or M2 = sensitive | Intermediate |", from sensitive data alone.
#[test]
fn p7_sensitive_data_asks_for_threat_analysis_and_security_checks() {
    let block = Block {
        m1: "logic",
        m2: "sensitive",
        behavior: "yes",
        ..DOCS
    };
    expect(
        &block,
        &LIGHT,
        Profile::Rigorous,
        &with(G_R_YES, "threat_analysis, security_checks"),
        "",
    );
}

// --- D: permanent derogations (decision I-3) ------------------------------------------------

/// D1. §3.4: "Gates apply the effective level, taking recorded derogations into account."
/// §6.3: "| Permanent derogation | Owner only | Decisions file | Activity, reason, accepted
/// risk, review condition |".
#[test]
fn d1_permanent_derogation_of_an_applicable_activity() {
    let project = Project {
        derogation: Some("work_item"),
        ..INTERMEDIATE
    };
    expect(
        &DOCS,
        &project,
        Profile::Intermediate,
        "branch_and_pr, main_branch_protection, secret_scanning, classification_block, local_tests, ci_checks, owner_review",
        "work_item",
    );
}

/// D2. A permanent derogation of an activity that does not apply to the change is not listed.
/// A behavior chosen by the owner on 2026-12-20, not prescribed by the specification, which
/// says only (§4.2): "Non-pertinent activities need no derogation."
#[test]
fn d2_permanent_derogation_of_an_activity_that_does_not_apply() {
    let project = Project {
        derogation: Some("work_item"),
        ..LIGHT
    };
    expect(&DOCS, &project, Profile::Light, G_L_NO, "");
}

/// D3. §6.3: "The minimum threshold admits no derogation." The validator refuses the file.
#[test]
fn d3_permanent_derogation_of_secret_scanning_is_refused() {
    let project = Project {
        derogation: Some("secret_scanning"),
        ..LIGHT
    };
    let diagnostics = compute(DOCS.yaml().as_bytes(), project.yaml().as_bytes()).unwrap_err();
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].id, ErrorId::InvalidDecisionsFile);
    assert!(
        diagnostics[0]
            .message
            .starts_with("secret_scanning_not_derogable"),
        "{diagnostics:#?}"
    );
}

// --- C: counterexamples ---------------------------------------------------------------------

/// C1. §3.3, Form: "Documentation, comments, formatting, interface text without effects on
/// behavior; build, tool and repository configuration that changes neither the program's
/// behavior, the execution or effectiveness of tests, nor a control" (decision I-6). The
/// refusal concerns form only: with `alters_behavior` no, logic, security and unknown stay
/// accepted.
#[test]
fn c1_form_change_that_alters_behavior_is_refused() {
    let block = Block {
        behavior: "yes",
        ..DOCS
    };
    let diagnostics = compute(block.yaml().as_bytes(), LIGHT.yaml().as_bytes()).unwrap_err();
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].id, ErrorId::BehaviorChangeExcludesForm);
    assert_eq!(diagnostics[0].path, "conditions.alters_behavior");
    for m1 in ["logic", "security", "unknown"] {
        run(&Block { m1, ..DOCS }, &LIGHT);
    }
}

/// C2. As C1, with `alters_behavior` unknown. §3.6: "an unknown one counts as yes."
#[test]
fn c2_form_change_that_may_alter_behavior_is_refused() {
    let block = Block {
        behavior: "unknown",
        ..DOCS
    };
    assert_eq!(
        refused(&block.yaml(), &LIGHT),
        [ErrorId::BehaviorChangeExcludesForm]
    );
}

/// C3. §3.6: "a missing condition is refused".
#[test]
fn c3_absent_or_empty_behavior_condition_is_refused() {
    let base = DOCS.yaml();
    let line =
        "  alters_behavior: {value: no, provenance: declared, reason: \"Invented reason\"}\n";
    assert!(base.contains(line));
    let cases = [
        base.replace(line, ""),
        base.replace(
            line,
            "  alters_behavior: {value: , provenance: declared, reason: \"Invented reason\"}\n",
        ),
        base.replace(line, "  alters_behavior:\n"),
    ];
    for block in cases {
        assert_eq!(refused(&block, &LIGHT), [ErrorId::MissingField], "{block}");
    }
}

/// C4. A block that holds a copied `activities` section. §3.6: "Invalid or incomplete input is
/// never accepted silently." The block's fields are closed (README, "Block").
#[test]
fn c4_copied_activities_section_is_refused() {
    let copied = format!("activities:\n  required: [{G_L_NO}]\n  derogated: []\n");
    let block = DOCS.yaml() + &copied;
    assert_eq!(refused(&block, &LIGHT), [ErrorId::UnknownField]);
    let published = DOCS.yaml()
        + "result:\n  change_level: minimum\n  effective_level: light\n  decisive: [m1, m2, m3, m4, profile]\n  licence_decision_required: no\n"
        + &copied;
    let description = format!("```classification\n{published}```\n");
    let diagnostics = verify(description.as_bytes(), HEAD, LIGHT.yaml().as_bytes()).unwrap_err();
    let ids: Vec<ErrorId> = diagnostics.iter().map(|d| d.id).collect();
    assert_eq!(ids, [ErrorId::UnknownField], "{diagnostics:#?}");
}

// --- O: properties of the output ------------------------------------------------------------

/// O1. §3.6: "It is deterministic: the same input and the same rules version give the same
/// result."
#[test]
fn o1_same_input_gives_the_same_lists() {
    let project = Project {
        derogation: Some("threat_analysis"),
        ..RIGOROUS
    };
    let first = run(&E2, &project);
    assert_eq!(names(&first.derogated), "threat_analysis");
    for _ in 0..10 {
        assert_eq!(run(&E2, &project), first);
    }
}

/// O2. §3.6: "The PR description contains a structured block with M1–M4 and their provenance,
/// the signals, the change level, the effective level, the decisive factors and the rules
/// version." The lists are not in the block: `verify` accepts a `result` with its four fields
/// and does not compare the lists; its output holds them.
#[test]
fn o2_verify_does_not_compare_the_lists() {
    let published = DOCS.yaml()
        + "result:\n  change_level: minimum\n  effective_level: light\n  decisive: [m1, m2, m3, m4, profile]\n  licence_decision_required: no\n";
    let description = format!("```classification\n{published}```\n");
    let outcome = verify(description.as_bytes(), HEAD, LIGHT.yaml().as_bytes()).unwrap();
    assert_eq!(names(&outcome.required), G_L_NO);
    assert!(
        outcome.to_yaml().ends_with(&format!(
            "activities:\n  required: [{G_L_NO}]\n  derogated: []\n"
        )),
        "{}",
        outcome.to_yaml()
    );
}

/// O3. The identifiers and their order are those of the decisions file, schema v1, "Activity
/// identifiers": "derived only from the general guarantees and specific activities of §6.3".
#[test]
fn o3_activities_are_the_identifiers_of_the_decisions_file_in_order() {
    let names: Vec<&str> = Activity::ALL.iter().map(|a| a.as_str()).collect();
    assert_eq!(names, decisions_file::schema::ACTIVITIES);
}
