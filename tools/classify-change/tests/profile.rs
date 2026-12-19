//! Scenarios of the recommended profile (specification §3.2, §3.6, §8.2, §9), with their
//! expected results, followed by counterexamples that must be refused. The expected results
//! were approved by the owner row by row (issue #49); the row identifiers are those of that
//! table. Invented values only.

use classify_change::{Decisive, ErrorId, Level, Profile, ProjectFactor, compute, profile};

const RULES: &str = "0123456789abcdef0123456789abcdef01234567";

/// The project part of a decisions file (schema v1); the rest is fixed.
#[derive(Clone, Copy)]
struct Project {
    data: &'static str,
    exposure: &'static str,
    impact: &'static str,
    data_provenance: &'static str,
    exposure_provenance: &'static str,
    impact_provenance: &'static str,
    recommended: &'static str,
    adopted: &'static str,
    gap_justification: Option<&'static str>,
}

impl Project {
    const fn new(
        data: &'static str,
        exposure: &'static str,
        impact: &'static str,
        recorded: &'static str,
    ) -> Self {
        Project {
            data,
            exposure,
            impact,
            data_provenance: "declared",
            exposure_provenance: "declared",
            impact_provenance: "declared",
            recommended: recorded,
            adopted: recorded,
            gap_justification: None,
        }
    }

    fn yaml(&self) -> String {
        let Project {
            data,
            exposure,
            impact,
            data_provenance,
            exposure_provenance,
            impact_provenance,
            recommended,
            adopted,
            gap_justification,
        } = *self;
        let gap = gap_justification
            .map(|text| format!("  gap_justification: \"{text}\"\n"))
            .unwrap_or_default();
        format!(
            "schema_version: 1
methodology_version: \"test\"
rules_version: \"{RULES}\"
project_factors:
  data: {{value: {data}, provenance: {data_provenance}, reason: \"Invented reason\"}}
  exposure: {{value: {exposure}, provenance: {exposure_provenance}, reason: \"Invented reason\"}}
  impact: {{value: {impact}, provenance: {impact_provenance}, reason: \"Invented reason\"}}
profile:
  recommended: {recommended}
  adopted: {adopted}
{gap}permanent_derogations: []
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
}

/// A classification block with the given M1 and M2; M3 revert, M4 none, no external flow.
fn block(m1: &str, m2: &str) -> String {
    let entry = |value: &str| {
        format!("{{value: {value}, provenance: declared, reason: \"Invented reason\"}}")
    };
    let behavior = if m1 == "form" { "no" } else { "yes" };
    format!(
        "rules_version: \"{RULES}\"
factors:
  m1: {}
  m2: {}
  m3: {}
  m4: {}
signals:
  external_data_flow: {}
conditions:
  alters_behavior: {}
  changes_control_artifact: {}
",
        entry(m1),
        entry(m2),
        entry("revert"),
        entry("none"),
        entry("no"),
        entry(behavior),
        entry("no"),
    )
}

use ProjectFactor::{Data, Exposure, Impact};

/// Accepted, with the given recommended profile and decisive factors.
fn expect(project: &Project, expected: Profile, decisive: &[ProjectFactor]) {
    let yaml = project.yaml();
    match profile(yaml.as_bytes()) {
        Ok(outcome) => {
            assert_eq!(outcome.profile, expected, "{yaml}");
            assert_eq!(outcome.decisive, decisive, "{yaml}");
        }
        Err(diagnostics) => panic!("refused: {diagnostics:#?}\n{yaml}"),
    }
}

/// Refused with exactly one diagnostic, whose message starts with `message`.
fn expect_refused(yaml: &str, id: ErrorId, message: &str) {
    match profile(yaml.as_bytes()) {
        Ok(outcome) => panic!("accepted: {outcome:?}\n{yaml}"),
        Err(diagnostics) => {
            assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
            assert_eq!(diagnostics[0].id, id, "{diagnostics:#?}");
            assert!(
                diagnostics[0].message.starts_with(message),
                "{diagnostics:#?}"
            );
        }
    }
}

/// `compute` on a block with the given M1 and M2 and a decisions file.
fn expect_change(
    project: &Project,
    (m1, m2): (&str, &str),
    change: Level,
    effective: Profile,
    decisive: &[Decisive],
) {
    let block = block(m1, m2);
    match compute(block.as_bytes(), project.yaml().as_bytes()) {
        Ok(outcome) => {
            assert_eq!(outcome.change_level, change, "{outcome:?}");
            assert_eq!(outcome.effective_level, effective, "{outcome:?}");
            assert_eq!(outcome.decisive, decisive, "{outcome:?}");
        }
        Err(diagnostics) => panic!("refused: {diagnostics:#?}\n{block}"),
    }
}

// --- R: rules ------------------------------------------------------------------------------

/// R1. §3.2: "Data × exposure table. If P3 is severe, the profile is rigorous whatever the
/// table says; P3 can only raise the profile, never lower it." All 27 combinations, each
/// expected value written out. Decisive factors: data and exposure when the table sets the
/// profile, impact when it is severe (owner decision, issue #49).
#[test]
fn r1_every_combination_follows_the_table_and_the_rule_on_impact() {
    use Profile::{Intermediate as I, Light as L, Rigorous as R};
    #[rustfmt::skip]
    const TABLE: [(&str, &str, &str, Profile, &[ProjectFactor]); 27] = [
        ("none",      "local",           "negligible",  L, &[Data, Exposure]),
        ("none",      "local",           "recoverable", L, &[Data, Exposure]),
        ("none",      "local",           "severe",      R, &[Impact]),
        ("none",      "private_network", "negligible",  L, &[Data, Exposure]),
        ("none",      "private_network", "recoverable", L, &[Data, Exposure]),
        ("none",      "private_network", "severe",      R, &[Impact]),
        ("none",      "internet",        "negligible",  I, &[Data, Exposure]),
        ("none",      "internet",        "recoverable", I, &[Data, Exposure]),
        ("none",      "internet",        "severe",      R, &[Impact]),
        ("ordinary",  "local",           "negligible",  L, &[Data, Exposure]),
        ("ordinary",  "local",           "recoverable", L, &[Data, Exposure]),
        ("ordinary",  "local",           "severe",      R, &[Impact]),
        ("ordinary",  "private_network", "negligible",  I, &[Data, Exposure]),
        ("ordinary",  "private_network", "recoverable", I, &[Data, Exposure]),
        ("ordinary",  "private_network", "severe",      R, &[Impact]),
        ("ordinary",  "internet",        "negligible",  I, &[Data, Exposure]),
        ("ordinary",  "internet",        "recoverable", I, &[Data, Exposure]),
        ("ordinary",  "internet",        "severe",      R, &[Impact]),
        ("sensitive", "local",           "negligible",  I, &[Data, Exposure]),
        ("sensitive", "local",           "recoverable", I, &[Data, Exposure]),
        ("sensitive", "local",           "severe",      R, &[Impact]),
        ("sensitive", "private_network", "negligible",  I, &[Data, Exposure]),
        ("sensitive", "private_network", "recoverable", I, &[Data, Exposure]),
        ("sensitive", "private_network", "severe",      R, &[Impact]),
        ("sensitive", "internet",        "negligible",  R, &[Data, Exposure]),
        ("sensitive", "internet",        "recoverable", R, &[Data, Exposure]),
        ("sensitive", "internet",        "severe",      R, &[Data, Exposure, Impact]),
    ];
    for (data, exposure, impact, expected, decisive) in TABLE {
        let project = Project::new(data, exposure, impact, expected.as_str());
        expect(&project, expected, decisive);
    }
}

// --- F: household expenses app and further scenarios of §8.2 -------------------------------

/// F1. §9, variant A: "| A | Local application, one user | P1 ordinary, P2 local, P3
/// recoverable | Light |".
#[test]
fn f1_local_expenses_app_for_one_user_is_light() {
    let f1 = Project::new("ordinary", "local", "recoverable", "light");
    expect(&f1, Profile::Light, &[Data, Exposure]);
}

/// F2. §9, variant B: "| B | Web application reachable from the Internet, several family
/// users, authentication | P1 ordinary, P2 Internet, P3 recoverable | Intermediate |".
const F2: Project = Project::new("ordinary", "internet", "recoverable", "intermediate");

#[test]
fn f2_expenses_app_shared_in_the_family_is_intermediate() {
    expect(&F2, Profile::Intermediate, &[Data, Exposure]);
}

/// F3. §9, variant C: "| C | Like B, connected to bank accounts | P1 sensitive, P2 Internet,
/// P3 severe (presumptive indicator: sensitive data of other people) | Rigorous |".
const F3: Project = Project::new("sensitive", "internet", "severe", "rigorous");

#[test]
fn f3_expenses_app_connected_to_bank_accounts_is_rigorous() {
    expect(&F3, Profile::Rigorous, &[Data, Exposure, Impact]);
}

/// F4. Banking app: P1 sensitive ("online banking credentials"), P2 Internet, P3 severe ("It
/// executes or orders real economic transactions."). The same calculation as F3.
#[test]
fn f4_banking_app_is_rigorous() {
    let f4 = Project::new("sensitive", "internet", "severe", "rigorous");
    expect(&f4, Profile::Rigorous, &[Data, Exposure, Impact]);
}

/// F5. Family medication app on a home tablet: P1 sensitive (art. 9, health), P2 local, P3
/// severe ("It affects health or physical safety."). The table alone would give
/// intermediate: "If P3 is severe, the profile is rigorous whatever the table says".
const F5: Project = Project::new("sensitive", "local", "severe", "rigorous");

#[test]
fn f5_family_medication_app_is_rigorous_because_of_impact() {
    expect(&F5, Profile::Rigorous, &[Impact]);
}

/// F6. Association management app on the Internet with login: P1 ordinary ("confidential data
/// that is not sensitive (for example, internal documents of an association)"), P2 Internet,
/// P3 recoverable. The same calculation as F2.
#[test]
fn f6_association_management_app_is_intermediate() {
    let f6 = Project::new("ordinary", "internet", "recoverable", "intermediate");
    expect(&f6, Profile::Intermediate, &[Data, Exposure]);
}

// --- S: minimum scenarios of §8.2 ----------------------------------------------------------

/// S1. §8.2: "Multi-user web app reachable from the Internet with ordinary data, new CSV
/// export | Profile intermediate; effective level intermediate". §9: "| Export expenses to
/// CSV | M1 logic, M2 ordinary → ordinary | Intermediate |". The activities named by §8.2 are
/// out of scope (issue #49, decision 1).
#[test]
fn s1_csv_export_on_a_multi_user_web_app_is_intermediate() {
    expect(&F2, Profile::Intermediate, &[Data, Exposure]);
    expect_change(
        &F2,
        ("logic", "ordinary"),
        Level::Ordinary,
        Profile::Intermediate,
        &[Decisive::M1, Decisive::M2, Decisive::Profile],
    );
}

/// S2. §8.2: "Rigorous profile recommended, light adopted | Both recorded with the
/// justification of the gap; effective level = the higher of light and the change level".
/// §3.2: "The recommended profile stays recorded but does not enter the calculation of the
/// effective level." §9: "every change that alters the handling of banking data has M2 =
/// sensitive, so its effective level is rigorous anyway."
const S2: Project = Project {
    adopted: "light",
    gap_justification: Some("Invented justification and accepted risk"),
    ..F3
};

#[test]
fn s2_light_adopted_under_a_rigorous_recommendation_keeps_both() {
    expect(&S2, Profile::Rigorous, &[Data, Exposure, Impact]);
    use Decisive::{M1, M2, M3, M4, Profile as P};
    expect_change(
        &S2,
        ("form", "none"),
        Level::Minimum,
        Profile::Light,
        &[M1, M2, M3, M4, P],
    );
    expect_change(
        &S2,
        ("logic", "ordinary"),
        Level::Ordinary,
        Profile::Intermediate,
        &[M1, M2],
    );
    expect_change(
        &S2,
        ("logic", "sensitive"),
        Level::High,
        Profile::Rigorous,
        &[M2],
    );
}

/// S2-N. §3.2: "If it is lower than the recommended one, the gap is an accepted risk with a
/// written justification."
#[test]
fn s2n_gap_without_justification_is_refused() {
    let s2n = Project {
        gap_justification: None,
        ..S2
    };
    expect_refused(
        &s2n.yaml(),
        ErrorId::InvalidDecisionsFile,
        "gap_justification_required",
    );
}

/// S3. §8.2: "A factor answered "unknown" … | Most unfavorable value applied and noted". §3.6:
/// ""Unknown" (declared) is accepted with the most unfavorable value". In the decisions file
/// "unknown" is the provenance, with the worst value (schema v1, O4); the file keeps it.
#[test]
fn s3_unknown_factor_with_the_worst_value_is_accepted() {
    let s3 = Project {
        data_provenance: "unknown",
        ..Project::new("sensitive", "local", "recoverable", "intermediate")
    };
    expect(&s3, Profile::Intermediate, &[Data, Exposure]);
}

/// S3-N. §3.1: "Missing or unverified information is never replaced with the favorable
/// value". Refused, not corrected (issue #49, decision 6), for each of the three factors.
const S3N: Project = Project::new("ordinary", "local", "recoverable", "light");

#[test]
fn s3n_unknown_data_with_a_favorable_value_is_refused() {
    let s3n = Project {
        data_provenance: "unknown",
        ..S3N
    };
    expect_refused(
        &s3n.yaml(),
        ErrorId::InvalidDecisionsFile,
        "unknown_provenance_requires_worst_value at project_factors.data.value",
    );
}

#[test]
fn s3n_unknown_exposure_with_a_favorable_value_is_refused() {
    let s3n = Project {
        exposure_provenance: "unknown",
        ..S3N
    };
    expect_refused(
        &s3n.yaml(),
        ErrorId::InvalidDecisionsFile,
        "unknown_provenance_requires_worst_value at project_factors.exposure.value",
    );
}

#[test]
fn s3n_unknown_impact_with_a_favorable_value_is_refused() {
    let s3n = Project {
        impact_provenance: "unknown",
        ..S3N
    };
    expect_refused(
        &s3n.yaml(),
        ErrorId::InvalidDecisionsFile,
        "unknown_provenance_requires_worst_value at project_factors.impact.value",
    );
}

/// S4. §3.6: ""Missing" (field not filled in) makes the script refuse the calculation." §4.4:
/// "If it is invalid, incomplete or has an unsupported schema version, the checks fail".
#[test]
fn s4_empty_or_absent_factor_is_refused() {
    let yaml = Project::new("ordinary", "local", "recoverable", "light").yaml();
    let impact =
        "  impact: {value: recoverable, provenance: declared, reason: \"Invented reason\"}\n";
    assert!(yaml.contains(impact));
    for altered in [
        yaml.replace(impact, &impact.replace("recoverable", "\"\"")),
        yaml.replace(impact, &impact.replace("recoverable", "~")),
        yaml.replace(impact, ""),
    ] {
        match profile(altered.as_bytes()) {
            Ok(outcome) => panic!("accepted: {outcome:?}\n{altered}"),
            Err(diagnostics) => {
                assert!(!diagnostics.is_empty());
                assert!(
                    diagnostics
                        .iter()
                        .all(|d| d.id == ErrorId::InvalidDecisionsFile),
                    "{diagnostics:#?}"
                );
            }
        }
    }
}

// --- C: counterexamples --------------------------------------------------------------------

/// C1. Recorded lower than computed. The validator accepts it, because adopted and recommended
/// are equal. §3.6: "Invalid or incomplete input is never accepted silently."
#[test]
fn c1_recorded_recommendation_lower_than_computed_is_refused() {
    let c1 = Project::new("sensitive", "internet", "recoverable", "light");
    expect_refused(
        &c1.yaml(),
        ErrorId::RecommendedProfileMismatch,
        "profile.recommended is light, the rules give rigorous",
    );
}

/// C2. Recorded higher than computed. §3.6: "the owner confirms; the script computes."
const C2: Project = Project::new("ordinary", "local", "recoverable", "rigorous");

#[test]
fn c2_recorded_recommendation_higher_than_computed_is_refused() {
    expect_refused(
        &C2.yaml(),
        ErrorId::RecommendedProfileMismatch,
        "profile.recommended is rigorous, the rules give light",
    );
}

/// C2-P. More rigor in the right place. §3.2: "The owner decides the adopted profile."
#[test]
fn c2p_higher_adopted_profile_is_accepted() {
    let c2p = Project {
        recommended: "light",
        ..C2
    };
    expect(&c2p, Profile::Light, &[Data, Exposure]);
}

/// C3. The rule on P3 forgotten: the value the table alone would give. §3.2: "If P3 is
/// severe, the profile is rigorous whatever the table says".
#[test]
fn c3_recommendation_that_ignores_severe_impact_is_refused() {
    let c3 = Project::new("sensitive", "local", "severe", "intermediate");
    assert_eq!(
        (c3.data, c3.exposure, c3.impact),
        (F5.data, F5.exposure, F5.impact)
    );
    expect_refused(
        &c3.yaml(),
        ErrorId::RecommendedProfileMismatch,
        "profile.recommended is intermediate, the rules give rigorous",
    );
}

// --- Output --------------------------------------------------------------------------------

#[test]
fn output_gives_the_profile_and_the_decisive_factors() {
    let outcome = profile(F5.yaml().as_bytes()).unwrap();
    assert_eq!(
        outcome.to_yaml(),
        "recommended_profile: rigorous\ndecisive: [impact]\n"
    );
    let outcome = profile(F3.yaml().as_bytes()).unwrap();
    assert_eq!(
        outcome.to_yaml(),
        "recommended_profile: rigorous\ndecisive: [data, exposure, impact]\n"
    );
}
