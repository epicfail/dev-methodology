//! Classifier of the methodology (specification §3.2–§3.4, §3.6). It was written for step 2
//! of the field test (`docs/roadmap.md`, "Field test"); phase 3 added the recommended profile.
//!
//! [`profile`] reads the project's decisions file and computes the recommended profile from
//! the project factors, with the decisive factors. It refuses the file when the recommended
//! profile recorded there differs.
//!
//! [`compute`] reads a classification block and the project's decisions file. The block holds
//! the factor values that the agent declares and the owner confirms; the decisions file gives
//! the adopted profile, the permanent derogations and the rules version. The result is the
//! change level, the effective level and the decisive factors, followed by the general
//! guarantees and specific activities that §6.3 requires for the change. The thresholds are
//! in [`rules`]. The block format is described in `README.md` next to this crate.
//!
//! The calculation does not prove that the declared values are true (§3.6).
//!
//! [`verify`], added for step 3, reads the block from a pull request description and checks
//! that its commit is the head of the pull request and that its published result is the one
//! computed. It is a building block of the check of step 3, not the check itself.

mod block;
mod description;
pub mod rules;

use std::fmt;

/// Change level (§3.3), from the least to the most demanding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Minimum,
    Ordinary,
    High,
}

/// Adopted profile and effective level (§3.2, §3.4), from the least to the most demanding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Profile {
    Light,
    Intermediate,
    Rigorous,
}

/// P1, data handled (§3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Data {
    None,
    Ordinary,
    Sensitive,
}

/// P2, exposure (§3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exposure {
    Local,
    PrivateNetwork,
    Internet,
}

/// P3, impact of an error (§3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Impact {
    Negligible,
    Recoverable,
    Severe,
}

/// M1, area touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M1 {
    Form,
    Logic,
    Security,
    Unknown,
}

/// M2, data affected by the change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M2 {
    None,
    Ordinary,
    Sensitive,
    Unknown,
}

/// M3, reversibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M3 {
    Revert,
    Procedure,
    Irreversible,
    Unknown,
}

/// M4, dependencies: none, change to existing dependencies, significant introduction or
/// change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M4 {
    None,
    Existing,
    Significant,
    Unknown,
}

/// Answer to a yes-or-no question: a signal, an applicability condition or a critical
/// characteristic of M4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    Unknown,
}

impl Answer {
    /// An unknown answer counts as yes (§3.6).
    pub const fn counts_as_yes(self) -> bool {
        !matches!(self, Answer::No)
    }
}

/// What made the effective level what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decisive {
    M1,
    M2,
    M3,
    M4,
    ExternalDataFlow,
    Profile,
}

impl Decisive {
    pub const fn as_str(self) -> &'static str {
        match self {
            Decisive::M1 => "m1",
            Decisive::M2 => "m2",
            Decisive::M3 => "m3",
            Decisive::M4 => "m4",
            Decisive::ExternalDataFlow => "external_data_flow",
            Decisive::Profile => "profile",
        }
    }
}

/// A general guarantee or a specific activity of §6.3, with the identifier of the decisions
/// file (schema v1, "Activity identifiers"). The order is that of the two tables of §6.3 and of
/// `decisions_file::schema::ACTIVITIES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    // General guarantees.
    BranchAndPr,
    MainBranchProtection,
    SecretScanning,
    ClassificationBlock,
    DescribedTests,
    LocalTests,
    WorkItem,
    CiChecks,
    TestVerification,
    OwnerReview,
    SpecificationAndPlan,
    IndependentReview,
    // Specific activities.
    DependencyVerification,
    RestorationTest,
    IrreversibilityConfirmation,
    ExternalFlowSheet,
    ControlChangeTest,
    ThreatAnalysis,
    SecurityChecks,
}

impl Activity {
    /// Every activity, in the order of the output.
    pub const ALL: [Activity; 19] = [
        Activity::BranchAndPr,
        Activity::MainBranchProtection,
        Activity::SecretScanning,
        Activity::ClassificationBlock,
        Activity::DescribedTests,
        Activity::LocalTests,
        Activity::WorkItem,
        Activity::CiChecks,
        Activity::TestVerification,
        Activity::OwnerReview,
        Activity::SpecificationAndPlan,
        Activity::IndependentReview,
        Activity::DependencyVerification,
        Activity::RestorationTest,
        Activity::IrreversibilityConfirmation,
        Activity::ExternalFlowSheet,
        Activity::ControlChangeTest,
        Activity::ThreatAnalysis,
        Activity::SecurityChecks,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Activity::BranchAndPr => "branch_and_pr",
            Activity::MainBranchProtection => "main_branch_protection",
            Activity::SecretScanning => "secret_scanning",
            Activity::ClassificationBlock => "classification_block",
            Activity::DescribedTests => "described_tests",
            Activity::LocalTests => "local_tests",
            Activity::WorkItem => "work_item",
            Activity::CiChecks => "ci_checks",
            Activity::TestVerification => "test_verification",
            Activity::OwnerReview => "owner_review",
            Activity::SpecificationAndPlan => "specification_and_plan",
            Activity::IndependentReview => "independent_review",
            Activity::DependencyVerification => "dependency_verification",
            Activity::RestorationTest => "restoration_test",
            Activity::IrreversibilityConfirmation => "irreversibility_confirmation",
            Activity::ExternalFlowSheet => "external_flow_sheet",
            Activity::ControlChangeTest => "control_change_test",
            Activity::ThreatAnalysis => "threat_analysis",
            Activity::SecurityChecks => "security_checks",
        }
    }
}

/// The fields of the block that the conditions of the general guarantees and the pertinence
/// criteria of the specific activities read (§6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Criteria {
    pub m1: M1,
    pub m2: M2,
    pub m3: M3,
    pub m4: M4,
    pub external_data_flow: Answer,
    pub alters_behavior: Answer,
    pub changes_control_artifact: Answer,
}

/// A project factor that made the recommended profile what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectFactor {
    Data,
    Exposure,
    Impact,
}

impl ProjectFactor {
    pub const fn as_str(self) -> &'static str {
        match self {
            ProjectFactor::Data => "data",
            ProjectFactor::Exposure => "exposure",
            ProjectFactor::Impact => "impact",
        }
    }
}

impl Level {
    pub const fn as_str(self) -> &'static str {
        match self {
            Level::Minimum => "minimum",
            Level::Ordinary => "ordinary",
            Level::High => "high",
        }
    }
}

impl Profile {
    pub const fn as_str(self) -> &'static str {
        match self {
            Profile::Light => "light",
            Profile::Intermediate => "intermediate",
            Profile::Rigorous => "rigorous",
        }
    }
}

/// Result of the calculation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub change_level: Level,
    pub effective_level: Profile,
    /// The factors and the signal that reach the change level, when the change level sets
    /// the effective level, followed by `Profile` when the adopted profile sets it. In the
    /// order m1, m2, m3, m4, external data flow, profile.
    pub decisive: Vec<Decisive>,
    pub licence_decision_required: bool,
    /// The general guarantees that apply and the specific activities that are pertinent at
    /// the effective level (§6.3), without those with a permanent derogation; in the order of
    /// [`Activity::ALL`].
    pub required: Vec<Activity>,
    /// Those that apply or are pertinent and have a permanent derogation in the decisions
    /// file; in the same order. Disjoint from `required`.
    pub derogated: Vec<Activity>,
}

impl Outcome {
    /// The output of `compute` and `verify`, as YAML, ending with a newline: the `result`
    /// section of the block, then the `activities` section, which the block does not hold.
    pub fn to_yaml(&self) -> String {
        let decisive: Vec<&str> = self.decisive.iter().map(|d| d.as_str()).collect();
        let names = |activities: &[Activity]| {
            let names: Vec<&str> = activities.iter().map(|a| a.as_str()).collect();
            names.join(", ")
        };
        format!(
            "result:\n  change_level: {}\n  effective_level: {}\n  decisive: [{}]\n  licence_decision_required: {}\nactivities:\n  required: [{}]\n  derogated: [{}]\n",
            self.change_level.as_str(),
            self.effective_level.as_str(),
            decisive.join(", "),
            if self.licence_decision_required {
                "yes"
            } else {
                "no"
            },
            names(&self.required),
            names(&self.derogated),
        )
    }
}

/// Recommended profile of the project (§3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recommendation {
    pub profile: Profile,
    /// `Data` and `Exposure` when the table of §3.2 sets the profile, then `Impact` when it
    /// is severe.
    pub decisive: Vec<ProjectFactor>,
}

impl Recommendation {
    /// The output of `classify-change profile`, as YAML, ending with a newline.
    pub fn to_yaml(&self) -> String {
        format!(
            "recommended_profile: {}\ndecisive: [{}]\n",
            self.profile.as_str(),
            self.decisive_list()
        )
    }

    fn decisive_list(&self) -> String {
        let names: Vec<&str> = self.decisive.iter().map(|d| d.as_str()).collect();
        names.join(", ")
    }
}

/// Stable identifiers of the reasons for refusing a calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorId {
    /// The decisions file is not valid against schema v1; the validator's violation follows.
    InvalidDecisionsFile,
    /// The block is not a well-formed YAML mapping, or uses a feature the parser rejects.
    InvalidYaml,
    /// A required field is absent or not filled in (§3.6: "missing").
    MissingField,
    UnknownField,
    InvalidValue,
    /// "unknown" is a declaration: its provenance cannot be `detected` (§3.6, §3.7).
    UnknownRequiresDeclared,
    /// `critical` is given for an M4 value other than `significant`.
    CriticalNotAllowed,
    /// A change to a control artifact is always M1 = security (§3.6).
    ControlArtifactRequiresSecurity,
    /// A change that alters behavior, or may, is not M1 = form (§3.3).
    BehaviorChangeExcludesForm,
    /// The block's rules version differs from the one in the decisions file.
    RulesVersionMismatch,
    /// The pull request description has no fenced code block.
    MissingBlock,
    /// The description does not hold exactly one classification block in the only accepted
    /// form, or holds text that can be hidden from its rendered form.
    InvalidDescription,
    /// The block's commit is not the head of the pull request.
    CommitMismatch,
    /// The published result differs from the calculation.
    ResultMismatch,
    /// The recommended profile recorded in the decisions file differs from the one its
    /// project factors give (§3.2).
    RecommendedProfileMismatch,
}

impl ErrorId {
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorId::InvalidDecisionsFile => "invalid_decisions_file",
            ErrorId::InvalidYaml => "invalid_yaml",
            ErrorId::MissingField => "missing_field",
            ErrorId::UnknownField => "unknown_field",
            ErrorId::InvalidValue => "invalid_value",
            ErrorId::UnknownRequiresDeclared => "unknown_requires_declared",
            ErrorId::CriticalNotAllowed => "critical_not_allowed",
            ErrorId::ControlArtifactRequiresSecurity => "control_artifact_requires_security",
            ErrorId::BehaviorChangeExcludesForm => "behavior_change_excludes_form",
            ErrorId::RulesVersionMismatch => "rules_version_mismatch",
            ErrorId::MissingBlock => "missing_block",
            ErrorId::InvalidDescription => "invalid_description",
            ErrorId::CommitMismatch => "commit_mismatch",
            ErrorId::ResultMismatch => "result_mismatch",
            ErrorId::RecommendedProfileMismatch => "recommended_profile_mismatch",
        }
    }
}

/// One reason why the calculation is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub id: ErrorId,
    /// Field path in the block, such as `factors.m4.critical.status`; empty for the whole
    /// block. Diagnostics about the decisions file use `(decisions file)`, those about the
    /// pull request description `(description)`.
    pub path: String,
    /// 1-based line, when known: in the description for diagnostics about the description,
    /// otherwise in the block, whose first line is the one after the opening fence.
    pub line: Option<usize>,
    /// English technical diagnostic; not part of the stable interface. Text copied from the
    /// input is escaped.
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(
        id: ErrorId,
        path: impl Into<String>,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Diagnostic {
            id,
            path: path.into(),
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for Diagnostic {
    /// `<id> at <path> (line <n>): <message>` on one line; the whole block is `(block)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = if self.path.is_empty() {
            "(block)"
        } else {
            &self.path
        };
        write!(f, "{} at {}", self.id.as_str(), path.escape_debug())?;
        if let Some(line) = self.line {
            write!(f, " (line {line})")?;
        }
        write!(f, ": {}", self.message)
    }
}

/// A full commit identifier: 40 lowercase hexadecimal digits.
pub fn is_full_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Text copied from the input, escaped so that it cannot split or disguise an output line.
pub(crate) fn shown(text: &str) -> String {
    text.escape_debug().to_string()
}

/// Computes the recommended profile of a decisions file from its project factors (§3.2).
///
/// Refused when the decisions file is not valid, and when its `profile.recommended` differs
/// from the computed profile, in either direction. The same input always gives the same
/// output.
pub fn profile(decisions: &[u8]) -> Result<Recommendation, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let Some(root) = validated(decisions, &mut diagnostics) else {
        return Err(diagnostics);
    };
    // A valid file has every field with an allowed value; the fallback only keeps the
    // function total.
    let read = (
        choice_at(&root, &["project_factors", "data", "value"], DATA_VALUES),
        choice_at(
            &root,
            &["project_factors", "exposure", "value"],
            EXPOSURE_VALUES,
        ),
        choice_at(
            &root,
            &["project_factors", "impact", "value"],
            IMPACT_VALUES,
        ),
        choice_at(&root, &["profile", "recommended"], PROFILE_VALUES),
    );
    let (Some(data), Some(exposure), Some(impact), Some(recorded)) = read else {
        return Err(vec![decisions_diagnostic(
            "the project factors or profile.recommended cannot be read".into(),
        )]);
    };
    let recommendation = recommend(data, exposure, impact);
    if recommendation.profile != recorded {
        return Err(vec![Diagnostic::new(
            ErrorId::RecommendedProfileMismatch,
            "(decisions file)",
            None,
            format!(
                "profile.recommended is {}, the rules give {} (decisive: {})",
                recorded.as_str(),
                recommendation.profile.as_str(),
                recommendation.decisive_list()
            ),
        )]);
    }
    Ok(recommendation)
}

/// The recommended profile and its decisive factors, by analogy with the change level: the
/// table sets the profile through both its inputs, and impact counts only when severe.
fn recommend(data: Data, exposure: Exposure, impact: Impact) -> Recommendation {
    let profile = rules::recommended_profile(data, exposure, impact);
    let mut decisive = Vec::new();
    if rules::data_exposure(data, exposure) == profile {
        decisive.extend([ProjectFactor::Data, ProjectFactor::Exposure]);
    }
    if impact == Impact::Severe {
        decisive.push(ProjectFactor::Impact);
    }
    Recommendation { profile, decisive }
}

/// Computes the result for a classification block and a decisions file.
///
/// The calculation is refused, with every diagnostic found, when the decisions file is not
/// valid, when the block is invalid or incomplete, or when the two give different rules
/// versions. The same input always gives the same output.
pub fn compute(block: &[u8], decisions: &[u8]) -> Result<Outcome, Vec<Diagnostic>> {
    calculate(block, decisions, false).map(|(_, outcome)| outcome)
}

/// Checks the classification block of a pull request description against the head of the
/// pull request and a new calculation.
///
/// The block is extracted by the rules of `README.md`; `commit` and `result` are required.
/// The calculation is the one of [`compute`]. The block's commit must equal `head`, and its
/// published result must have the computed values. Every difference found is reported.
pub fn verify(
    description: &[u8],
    head: &str,
    decisions: &[u8],
) -> Result<Outcome, Vec<Diagnostic>> {
    let block = description::block(description).map_err(|diagnostic| vec![diagnostic])?;
    let (input, outcome) = calculate(block.as_bytes(), decisions, true)?;
    let mut diagnostics = Vec::new();
    // A block read with `published` has both fields; an absent one still counts as different.
    let commit = input.commit.as_ref();
    if commit.map(|(text, _)| text.as_str()) != Some(head) {
        diagnostics.push(Diagnostic::new(
            ErrorId::CommitMismatch,
            "commit",
            commit.map(|&(_, line)| line),
            format!("the head of the pull request is {}", shown(head)),
        ));
    }
    let computed = block::Published {
        change_level: outcome.change_level.as_str().to_owned(),
        effective_level: outcome.effective_level.as_str().to_owned(),
        decisive: outcome
            .decisive
            .iter()
            .map(|d| d.as_str().to_owned())
            .collect(),
        licence_decision_required: if outcome.licence_decision_required {
            "yes"
        } else {
            "no"
        }
        .to_owned(),
    };
    let result = input.result.as_ref();
    if result.map(|(published, _)| published) != Some(&computed) {
        // Only the computed values are shown: the published ones are untrusted text.
        diagnostics.push(Diagnostic::new(
            ErrorId::ResultMismatch,
            "result",
            result.map(|&(_, line)| line),
            format!(
                "the published result differs from the calculation, which gives change_level {}, effective_level {}, decisive [{}], licence_decision_required {}",
                computed.change_level,
                computed.effective_level,
                computed.decisive.join(", "),
                computed.licence_decision_required
            ),
        ));
    }
    if diagnostics.is_empty() {
        Ok(outcome)
    } else {
        Err(diagnostics)
    }
}

/// The calculation of [`compute`], keeping the block that was read. With `published`, the
/// block's `commit` and `result` are required and `result` is read.
fn calculate(
    block: &[u8],
    decisions: &[u8],
    published: bool,
) -> Result<(block::Input, Outcome), Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let project = read_decisions(decisions, &mut diagnostics);
    let input = block::read(block, published, &mut diagnostics);
    let (Some(project), Some(input)) = (project, input) else {
        return Err(diagnostics);
    };
    if input.rules_version != project.rules_version {
        return Err(vec![Diagnostic::new(
            ErrorId::RulesVersionMismatch,
            "rules_version",
            Some(input.rules_version_line),
            format!(
                "the block gives {}, the decisions file gives {}",
                shown(&input.rules_version),
                shown(&project.rules_version)
            ),
        )]);
    }
    let outcome = classify(&input, &project);
    Ok((input, outcome))
}

struct Project {
    profile: Profile,
    rules_version: String,
    /// The activities of `permanent_derogations`.
    derogations: Vec<Activity>,
}

/// Values of the decisions file (schema v1).
const PROFILE_VALUES: &[(&str, Profile)] = &[
    ("light", Profile::Light),
    ("intermediate", Profile::Intermediate),
    ("rigorous", Profile::Rigorous),
];
const DATA_VALUES: &[(&str, Data)] = &[
    ("none", Data::None),
    ("ordinary", Data::Ordinary),
    ("sensitive", Data::Sensitive),
];
const EXPOSURE_VALUES: &[(&str, Exposure)] = &[
    ("local", Exposure::Local),
    ("private_network", Exposure::PrivateNetwork),
    ("internet", Exposure::Internet),
];
const IMPACT_VALUES: &[(&str, Impact)] = &[
    ("negligible", Impact::Negligible),
    ("recoverable", Impact::Recoverable),
    ("severe", Impact::Severe),
];

/// A refusal because of the decisions file.
fn decisions_diagnostic(message: String) -> Diagnostic {
    Diagnostic::new(
        ErrorId::InvalidDecisionsFile,
        "(decisions file)",
        None,
        message,
    )
}

/// Parses the decisions file and validates it with the schema v1 validator.
fn validated(input: &[u8], diagnostics: &mut Vec<Diagnostic>) -> Option<decisions_file::Node> {
    let root = match decisions_file::parse(input) {
        Ok(root) => root,
        Err(violations) => {
            for violation in violations {
                diagnostics.push(decisions_diagnostic(violation.to_string()));
            }
            return None;
        }
    };
    let violations = decisions_file::check(&root);
    if !violations.is_empty() {
        for violation in violations {
            diagnostics.push(decisions_diagnostic(violation.to_string()));
        }
        return None;
    }
    Some(root)
}

/// Validates the decisions file, then reads the adopted profile, the rules version and the
/// permanent derogations.
fn read_decisions(input: &[u8], diagnostics: &mut Vec<Diagnostic>) -> Option<Project> {
    let root = validated(input, diagnostics)?;
    // A valid file has these fields; the fallbacks only keep the function total.
    let Some(profile) = choice_at(&root, &["profile", "adopted"], PROFILE_VALUES) else {
        diagnostics.push(decisions_diagnostic(
            "profile.adopted cannot be read".into(),
        ));
        return None;
    };
    let Some(rules_version) = scalar_at(&root, &["rules_version"]) else {
        diagnostics.push(decisions_diagnostic("rules_version cannot be read".into()));
        return None;
    };
    let Some(derogations) = derogations(&root) else {
        diagnostics.push(decisions_diagnostic(
            "permanent_derogations cannot be read".into(),
        ));
        return None;
    };
    Some(Project {
        profile,
        rules_version: rules_version.to_owned(),
        derogations,
    })
}

/// The `activity` of each entry of `permanent_derogations`. The validator has already checked
/// that each one is in the closed list and appears at most once.
fn derogations(root: &decisions_file::Node) -> Option<Vec<Activity>> {
    let decisions_file::Value::Map(entries) = &root.value else {
        return None;
    };
    let (_, list) = entries
        .iter()
        .find(|(key, _)| key.text == "permanent_derogations")?;
    let decisions_file::Value::Seq(items) = &list.value else {
        return None;
    };
    items
        .iter()
        .map(|item| {
            let text = scalar_at(item, &["activity"])?;
            Activity::ALL
                .into_iter()
                .find(|activity| activity.as_str() == text)
        })
        .collect()
}

/// The scalar at `path`, when it is one of `options`.
fn choice_at<T: Copy>(
    node: &decisions_file::Node,
    path: &[&str],
    options: &[(&str, T)],
) -> Option<T> {
    let text = scalar_at(node, path)?;
    options
        .iter()
        .find(|(name, _)| *name == text)
        .map(|&(_, value)| value)
}

fn scalar_at<'a>(node: &'a decisions_file::Node, path: &[&str]) -> Option<&'a str> {
    let mut node = node;
    for key in path {
        let decisions_file::Value::Map(entries) = &node.value else {
            return None;
        };
        node = &entries.iter().find(|(k, _)| k.text == *key)?.1;
    }
    match &node.value {
        decisions_file::Value::Scalar { text, .. } => Some(text),
        _ => None,
    }
}

/// The calculation proper: §3.3 for the change level, §3.4 for the effective level, §6.3 for
/// the guarantees and activities, with the permanent derogations of the decisions file.
fn classify(input: &block::Input, project: &Project) -> Outcome {
    let profile = project.profile;
    let critical = input.critical.is_some_and(|c| {
        c.sensitive_function.counts_as_yes()
            || c.executes_code.counts_as_yes()
            || c.identity_provenance.counts_as_yes()
            || c.status.counts_as_yes()
    });
    let licence = input.critical.map_or(Answer::Unknown, |c| c.licence);
    let levels = [
        (Decisive::M1, rules::m1(input.m1), true),
        (Decisive::M2, rules::m2(input.m2), true),
        (Decisive::M3, rules::m3(input.m3), true),
        (Decisive::M4, rules::m4(input.m4, critical), true),
        (
            Decisive::ExternalDataFlow,
            rules::external_data_flow(input.external_data_flow),
            // An absent signal raises nothing, so it is never decisive.
            input.external_data_flow.counts_as_yes(),
        ),
    ];
    let change_level = levels
        .iter()
        .map(|&(_, level, _)| level)
        .max()
        .unwrap_or(Level::Minimum);
    let effective_level = rules::effective_level(profile, change_level);
    let mut decisive = Vec::new();
    if rules::corresponding_profile(change_level) == effective_level {
        for (factor, level, active) in levels {
            if active && level == change_level {
                decisive.push(factor);
            }
        }
    }
    if profile == effective_level {
        decisive.push(Decisive::Profile);
    }
    let criteria = input.criteria();
    let (mut required, mut derogated) = (Vec::new(), Vec::new());
    for activity in Activity::ALL {
        if !rules::applies(activity, effective_level, &criteria) {
            continue;
        }
        if project.derogations.contains(&activity) {
            derogated.push(activity);
        } else {
            required.push(activity);
        }
    }
    Outcome {
        change_level,
        effective_level,
        decisive,
        licence_decision_required: rules::licence_decision_required(input.m4, licence),
        required,
        derogated,
    }
}
