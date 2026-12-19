//! Rules table: the thresholds of specification §3.2, §3.3 and §3.4, and the general
//! guarantees and specific activities of §6.3, as data.
//!
//! This module holds only the tables; the calculation that uses them is in the crate root.
//! Every function is an exhaustive `match`, so the compiler rejects a value without a level,
//! and an activity without a level or a criterion.
//! The rules version is the commit of the methodology repository at which the classifier is
//! built: the tables are compiled into the binary, so that commit identifies their content.
//!
//! "Unknown" maps to the level of the most unfavorable value (§3.6); the tests below check it.
//! The tables of the recommended profile are checked value by value in `tests/profile.rs`.

use crate::{Activity, Answer, Criteria, Data, Exposure, Impact, Level, M1, M2, M3, M4, Profile};

/// Recommended profile from data (rows) and exposure (columns), the table of §3.2.
pub const fn data_exposure(data: Data, exposure: Exposure) -> Profile {
    match (data, exposure) {
        (Data::None, Exposure::Local) => Profile::Light,
        (Data::None, Exposure::PrivateNetwork) => Profile::Light,
        (Data::None, Exposure::Internet) => Profile::Intermediate,
        (Data::Ordinary, Exposure::Local) => Profile::Light,
        (Data::Ordinary, Exposure::PrivateNetwork) => Profile::Intermediate,
        (Data::Ordinary, Exposure::Internet) => Profile::Intermediate,
        (Data::Sensitive, Exposure::Local) => Profile::Intermediate,
        (Data::Sensitive, Exposure::PrivateNetwork) => Profile::Intermediate,
        (Data::Sensitive, Exposure::Internet) => Profile::Rigorous,
    }
}

/// Recommended profile (§3.2): "If P3 is severe, the profile is rigorous whatever the table
/// says; P3 can only raise the profile, never lower it."
pub const fn recommended_profile(data: Data, exposure: Exposure, impact: Impact) -> Profile {
    match impact {
        Impact::Severe => Profile::Rigorous,
        Impact::Negligible | Impact::Recoverable => data_exposure(data, exposure),
    }
}

/// M1, area touched (§3.3).
pub const fn m1(value: M1) -> Level {
    match value {
        M1::Form => Level::Minimum,
        M1::Logic => Level::Ordinary,
        M1::Security => Level::High,
        M1::Unknown => Level::High,
    }
}

/// M2, data affected by the change (§3.3).
pub const fn m2(value: M2) -> Level {
    match value {
        M2::None => Level::Minimum,
        M2::Ordinary => Level::Ordinary,
        M2::Sensitive => Level::High,
        M2::Unknown => Level::High,
    }
}

/// M3, reversibility (§3.3).
pub const fn m3(value: M3) -> Level {
    match value {
        M3::Revert => Level::Minimum,
        M3::Procedure => Level::Ordinary,
        M3::Irreversible => Level::High,
        M3::Unknown => Level::High,
    }
}

/// M4, dependencies (§3.3). `critical` is true when at least one critical characteristic
/// other than licence is present or unknown; it matters only for a significant change.
pub const fn m4(value: M4, critical: bool) -> Level {
    match (value, critical) {
        (M4::None, _) => Level::Minimum,
        (M4::Existing, _) => Level::Ordinary,
        (M4::Significant, false) => Level::Ordinary,
        (M4::Significant, true) => Level::High,
        (M4::Unknown, _) => Level::High,
    }
}

/// Signal "external data flow": it raises the level to at least ordinary (§3.3).
pub const fn external_data_flow(value: Answer) -> Level {
    match value {
        Answer::No => Level::Minimum,
        Answer::Yes => Level::Ordinary,
        Answer::Unknown => Level::Ordinary,
    }
}

/// Licence is the only critical characteristic that does not raise the level: a problematic
/// or unknown licence requires an explicit owner decision (§3.3).
pub const fn licence_decision_required(value: M4, licence: Answer) -> bool {
    match (value, licence) {
        (M4::None | M4::Existing, _) => false,
        (M4::Significant, Answer::No) => false,
        (M4::Significant, Answer::Yes | Answer::Unknown) => true,
        (M4::Unknown, _) => true,
    }
}

/// Correspondence between change levels and profiles (§3.4).
pub const fn corresponding_profile(level: Level) -> Profile {
    match level {
        Level::Minimum => Profile::Light,
        Level::Ordinary => Profile::Intermediate,
        Level::High => Profile::Rigorous,
    }
}

/// Effective level: adopted profile (rows) by change level (columns), the table of §3.4.
pub const fn effective_level(profile: Profile, change: Level) -> Profile {
    match (profile, change) {
        (Profile::Light, Level::Minimum) => Profile::Light,
        (Profile::Light, Level::Ordinary) => Profile::Intermediate,
        (Profile::Light, Level::High) => Profile::Rigorous,
        (Profile::Intermediate, Level::Minimum) => Profile::Intermediate,
        (Profile::Intermediate, Level::Ordinary) => Profile::Intermediate,
        (Profile::Intermediate, Level::High) => Profile::Rigorous,
        (Profile::Rigorous, _) => Profile::Rigorous,
    }
}

/// The effective level from which a general guarantee or a specific activity applies: the
/// level columns of the two tables of §6.3. "All" is light.
pub const fn from_level(activity: Activity) -> Profile {
    match activity {
        Activity::BranchAndPr => Profile::Light,
        Activity::MainBranchProtection => Profile::Light,
        Activity::SecretScanning => Profile::Light,
        Activity::ClassificationBlock => Profile::Light,
        Activity::DescribedTests => Profile::Light,
        Activity::LocalTests => Profile::Light,
        Activity::WorkItem => Profile::Intermediate,
        Activity::CiChecks => Profile::Intermediate,
        Activity::TestVerification => Profile::Intermediate,
        Activity::OwnerReview => Profile::Intermediate,
        Activity::SpecificationAndPlan => Profile::Rigorous,
        Activity::IndependentReview => Profile::Rigorous,
        Activity::DependencyVerification => Profile::Light,
        Activity::RestorationTest => Profile::Light,
        Activity::IrreversibilityConfirmation => Profile::Light,
        Activity::ExternalFlowSheet => Profile::Light,
        Activity::ControlChangeTest => Profile::Light,
        Activity::ThreatAnalysis => Profile::Rigorous,
        Activity::SecurityChecks => Profile::Intermediate,
    }
}

/// Whether the condition of a general guarantee or the pertinence criterion of a specific
/// activity holds (§6.3). Only the two guarantees that presuppose a behavior change have a
/// condition. "Unknown" counts as the most unfavorable value (§3.6), so M3 unknown counts as
/// irreversible, not as reversible by procedure (owner decision I-5, issue #54).
pub const fn criterion(activity: Activity, c: &Criteria) -> bool {
    let security = matches!(c.m1, M1::Security | M1::Unknown);
    let sensitive = matches!(c.m2, M2::Sensitive | M2::Unknown);
    match activity {
        Activity::BranchAndPr
        | Activity::MainBranchProtection
        | Activity::SecretScanning
        | Activity::ClassificationBlock
        | Activity::LocalTests
        | Activity::WorkItem
        | Activity::CiChecks
        | Activity::OwnerReview
        | Activity::SpecificationAndPlan
        | Activity::IndependentReview => true,
        Activity::DescribedTests | Activity::TestVerification => c.alters_behavior.counts_as_yes(),
        Activity::DependencyVerification => matches!(c.m4, M4::Significant | M4::Unknown),
        Activity::RestorationTest => matches!(c.m3, M3::Procedure),
        Activity::IrreversibilityConfirmation => matches!(c.m3, M3::Irreversible | M3::Unknown),
        Activity::ExternalFlowSheet => c.external_data_flow.counts_as_yes(),
        Activity::ControlChangeTest => c.changes_control_artifact.counts_as_yes(),
        Activity::ThreatAnalysis => security || sensitive || c.external_data_flow.counts_as_yes(),
        Activity::SecurityChecks => security || sensitive,
    }
}

/// Whether §6.3 requires the activity at the effective level: the level reaches the column of
/// the activity and its condition or criterion holds.
pub fn applies(activity: Activity, level: Profile, criteria: &Criteria) -> bool {
    level >= from_level(activity) && criterion(activity, criteria)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWERS: [Answer; 3] = [Answer::Yes, Answer::No, Answer::Unknown];
    const LEVELS: [Level; 3] = [Level::Minimum, Level::Ordinary, Level::High];
    const PROFILES: [Profile; 3] = [Profile::Light, Profile::Intermediate, Profile::Rigorous];

    /// The "Change level" table of §3.3, value by value.
    #[test]
    fn factor_levels_follow_the_table_of_section_3_3() {
        assert_eq!(m1(M1::Form), Level::Minimum);
        assert_eq!(m1(M1::Logic), Level::Ordinary);
        assert_eq!(m1(M1::Security), Level::High);
        assert_eq!(m2(M2::None), Level::Minimum);
        assert_eq!(m2(M2::Ordinary), Level::Ordinary);
        assert_eq!(m2(M2::Sensitive), Level::High);
        assert_eq!(m3(M3::Revert), Level::Minimum);
        assert_eq!(m3(M3::Procedure), Level::Ordinary);
        assert_eq!(m3(M3::Irreversible), Level::High);
        assert_eq!(m4(M4::None, true), Level::Minimum);
        assert_eq!(m4(M4::Existing, true), Level::Ordinary);
        assert_eq!(m4(M4::Significant, false), Level::Ordinary);
        assert_eq!(m4(M4::Significant, true), Level::High);
        assert_eq!(external_data_flow(Answer::No), Level::Minimum);
        assert_eq!(external_data_flow(Answer::Yes), Level::Ordinary);
    }

    /// §3.6: "unknown" takes the most unfavorable value, signals included.
    #[test]
    fn unknown_takes_the_most_unfavorable_level() {
        let worst = |levels: &[Level]| levels.iter().copied().max().unwrap();
        assert_eq!(
            m1(M1::Unknown),
            worst(&[m1(M1::Form), m1(M1::Logic), m1(M1::Security)])
        );
        assert_eq!(
            m2(M2::Unknown),
            worst(&[m2(M2::None), m2(M2::Ordinary), m2(M2::Sensitive)])
        );
        assert_eq!(
            m3(M3::Unknown),
            worst(&[m3(M3::Revert), m3(M3::Procedure), m3(M3::Irreversible)])
        );
        for critical in [false, true] {
            let known = [M4::None, M4::Existing, M4::Significant].map(|v| m4(v, true));
            assert_eq!(m4(M4::Unknown, critical), worst(&known));
        }
        assert_eq!(
            external_data_flow(Answer::Unknown),
            external_data_flow(Answer::Yes)
        );
        for licence in ANSWERS {
            assert!(licence_decision_required(M4::Unknown, licence));
        }
    }

    /// Licence never raises the level; a problematic or unknown one asks for a decision.
    #[test]
    fn licence_asks_for_a_decision_only_for_a_significant_change() {
        for licence in ANSWERS {
            assert!(!licence_decision_required(M4::None, licence));
            assert!(!licence_decision_required(M4::Existing, licence));
        }
        assert!(!licence_decision_required(M4::Significant, Answer::No));
        assert!(licence_decision_required(M4::Significant, Answer::Yes));
        assert!(licence_decision_required(M4::Significant, Answer::Unknown));
    }

    /// §3.4: "the higher of the adopted profile and the change level", with the stated
    /// correspondence; the matrix must say the same in every cell.
    #[test]
    fn effective_level_is_the_higher_of_profile_and_change() {
        for profile in PROFILES {
            for change in LEVELS {
                let expected = profile.max(corresponding_profile(change));
                assert_eq!(
                    effective_level(profile, change),
                    expected,
                    "{profile:?} × {change:?}"
                );
            }
        }
    }
}
