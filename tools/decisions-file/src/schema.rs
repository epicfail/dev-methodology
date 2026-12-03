//! Schema v1 of the decisions file, as data. The reference for people is `schema-v1.md`
//! next to this crate; a test keeps the two consistent.

/// The only schema version this crate accepts.
pub const SCHEMA_VERSION: &str = "1";

/// Levels of `profile.recommended` and `profile.adopted`, from lowest to highest.
pub const PROFILE_LEVELS: &[&str] = &["light", "intermediate", "rigorous"];

pub const PROVENANCE: &[&str] = &["detected", "declared", "unknown"];

/// Activities that a permanent derogation can name: the general guarantees and the specific
/// activities of specification §6.3 (decision O5). `secret_scanning` is in the list so that a
/// derogation of it is reported as non-derogable rather than as an unknown activity.
pub const ACTIVITIES: &[&str] = &[
    // General guarantees.
    "branch_and_pr",
    "main_branch_protection",
    "secret_scanning",
    "classification_block",
    "described_tests",
    "local_tests",
    "work_item",
    "ci_checks",
    "test_verification",
    "owner_review",
    "specification_and_plan",
    "independent_review",
    // Specific activities.
    "dependency_verification",
    "restoration_test",
    "irreversibility_confirmation",
    "external_flow_sheet",
    "control_change_test",
    "threat_analysis",
    "security_checks",
];

/// The activity that can never be derogated (§4.3, §6.3).
pub const NON_DEROGABLE: &str = "secret_scanning";

/// Practice identifiers of the catalogue `core/catalogue.md` (§2.3); a test keeps the two
/// lists equal.
pub const PRACTICES: &[&str] = &[
    "bdd",
    "tdd",
    "full_mutation_testing",
    "domain_driven_design",
    "hexagonal_architecture",
    "fitness_function",
    "walking_skeleton",
    "spike_before_stub",
    "immutable_migrations",
    "threat_modeling",
    "agent_isolation",
    "sbom",
    "dast",
];

/// Project factors P1–P3 with their allowed values, from least to most unfavorable.
pub const FACTORS: &[(&str, &[&str])] = &[
    ("data", &["none", "ordinary", "sensitive"]),
    ("exposure", &["local", "private_network", "internet"]),
    ("impact", &["negligible", "recoverable", "severe"]),
];

#[derive(Debug)]
pub enum Kind {
    /// `schema_version`: checked before the rest of the schema.
    Version,
    /// A string that is not empty after trimming.
    Text,
    /// One of the listed strings, case-sensitive.
    Enum(&'static [&'static str]),
    /// `true` or `false`, plain.
    Bool,
    /// A calendar date `YYYY-MM-DD`, quoted or plain.
    Date,
    /// A list, possibly empty, of `Text` items.
    TextList,
    /// A list, possibly empty, of `Enum` items.
    EnumList(&'static [&'static str]),
    Map(&'static [Field]),
    /// A list, possibly empty, of mappings with the given fields.
    MapList(&'static [Field]),
}

#[derive(Debug)]
pub struct Field {
    pub key: &'static str,
    pub kind: Kind,
    /// False only for `profile.gap_justification`, whose presence is a cross-field rule.
    pub required: bool,
}

const fn required(key: &'static str, kind: Kind) -> Field {
    Field {
        key,
        kind,
        required: true,
    }
}

const DATA: &[Field] = &[
    required("value", Kind::Enum(FACTORS[0].1)),
    required("provenance", Kind::Enum(PROVENANCE)),
    required("reason", Kind::Text),
];
const EXPOSURE: &[Field] = &[
    required("value", Kind::Enum(FACTORS[1].1)),
    required("provenance", Kind::Enum(PROVENANCE)),
    required("reason", Kind::Text),
];
const IMPACT: &[Field] = &[
    required("value", Kind::Enum(FACTORS[2].1)),
    required("provenance", Kind::Enum(PROVENANCE)),
    required("reason", Kind::Text),
];

/// Fields of the root mapping, in the order the validator checks and reports them.
pub const ROOT: &[Field] = &[
    required("schema_version", Kind::Version),
    required("rules_version", Kind::Text),
    required(
        "project_factors",
        Kind::Map(&[
            required("data", Kind::Map(DATA)),
            required("exposure", Kind::Map(EXPOSURE)),
            required("impact", Kind::Map(IMPACT)),
        ]),
    ),
    required(
        "profile",
        Kind::Map(&[
            required("recommended", Kind::Enum(PROFILE_LEVELS)),
            required("adopted", Kind::Enum(PROFILE_LEVELS)),
            Field {
                key: "gap_justification",
                kind: Kind::Text,
                required: false,
            },
        ]),
    ),
    required(
        "permanent_derogations",
        Kind::MapList(&[
            required("activity", Kind::Enum(ACTIVITIES)),
            required("reason", Kind::Text),
            required("risk_accepted", Kind::Text),
            required("review_when", Kind::Text),
        ]),
    ),
    required("adopted_practices", Kind::EnumList(PRACTICES)),
    required(
        "agent_data_policy",
        Kind::Map(&[
            required("allowed_providers", Kind::TextList),
            required("excluded_paths", Kind::TextList),
        ]),
    ),
    required(
        "review_conditions",
        Kind::Map(&[
            required("last_declared_check", Kind::Date),
            required("observable", Kind::TextList),
            required("declared", Kind::TextList),
        ]),
    ),
    required("agent_trailer", Kind::Bool),
    required("methodology_version", Kind::Text),
];
