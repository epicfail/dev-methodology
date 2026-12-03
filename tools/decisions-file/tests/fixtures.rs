//! Fixture tests: acceptance criteria 1 (valid files), 2 (invalid files, rejected for the
//! declared reason) and 3 (no invalid fixture without a declared expectation).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use decisions_file::ErrorId::{self, *};
use decisions_file::validate;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// Valid fixtures and what each one shows.
const VALID: &[(&str, &str)] = &[
    (
        "valid/v1-minimal.yaml",
        "V1: empty lists, adopted_practices included (no practice is mandatory), no gap and agent_trailer false are enough",
    ),
    (
        "valid/v2-full.yaml",
        "V2: gap with justification, two derogations, non-empty lists, agent_trailer true",
    ),
    (
        "valid/v3-adopted-higher.yaml",
        "V3: an adopted profile higher than recommended needs no justification",
    ),
    (
        "valid/v4-non-ascii.yaml",
        "V4: free text is in the project's language, non-ASCII included",
    ),
    (
        "valid/v5-provenance-unknown.yaml",
        "V5: provenance unknown with the most unfavorable value of each factor",
    ),
    (
        "valid/v6-date-plain.yaml",
        "V6: a valid leap-day date written without quotes",
    ),
    (
        "valid/v6-date-quoted.yaml",
        "V6: the same date written in quotes",
    ),
    (
        "valid/bom-leading.yaml",
        "a UTF-8 byte order mark at the start of the file is removed before parsing",
    ),
    (
        "valid/bom-escaped.yaml",
        "an escaped U+FEFF in a double-quoted string is not a byte order mark and is accepted",
    ),
    (
        "valid/bidi-marks.yaml",
        "the marks U+200E, U+200F and U+061C are allowed; only bidirectional controls are rejected",
    ),
    (
        "valid/nbsp-soft-hyphen.yaml",
        "U+00A0 and U+00AD are accepted: escaping them in diagnostics is a presentation rule",
    ),
];

struct Case {
    file: &'static str,
    why: &'static str,
    expect: &'static [(ErrorId, &'static str)],
}

const fn case(
    file: &'static str,
    why: &'static str,
    expect: &'static [(ErrorId, &'static str)],
) -> Case {
    Case { file, why, expect }
}

/// Invalid fixtures, one defect each, with the exact (identifier, path) list; "" is the document.
const INVALID: &[Case] = &[
    case(
        "document/empty.yaml",
        "an empty file contains no decisions file",
        &[(EmptyDocument, "")],
    ),
    case(
        "document/comments-only.yaml",
        "a file with only comments contains no document",
        &[(EmptyDocument, "")],
    ),
    case(
        "document/not-utf8.yaml",
        "input that is not UTF-8 is rejected before parsing",
        &[(InvalidUtf8, "")],
    ),
    case(
        "document/syntax-error.yaml",
        "an unterminated quoted string is a syntax error, reported alone",
        &[(SyntaxError, "")],
    ),
    case(
        "document/root-list.yaml",
        "a root that is a list, not a mapping, is rejected",
        &[(RootNotMapping, "")],
    ),
    case(
        "document/two-documents.yaml",
        "a second document could carry conflicting decisions",
        &[(MultipleDocuments, "")],
    ),
    case(
        "document/duplicate-key-top.yaml",
        "a repeated top-level key would let one value silently override the other",
        &[(DuplicateKey, "agent_trailer")],
    ),
    case(
        "document/duplicate-key-nested.yaml",
        "a repeated nested key is rejected like a top-level one",
        &[(DuplicateKey, "profile.adopted")],
    ),
    case(
        "document/duplicate-key-quoted.yaml",
        "a quoted key equal to a plain key is the same key",
        &[(DuplicateKey, "agent_trailer")],
    ),
    case(
        "document/anchor.yaml",
        "anchors are rejected even when no alias uses them",
        &[(AnchorNotAllowed, "project_factors.data.reason")],
    ),
    case(
        "document/alias.yaml",
        "an alias reuses a value invisibly; anchor and alias are both reported",
        &[
            (AnchorNotAllowed, "project_factors.data.reason"),
            (AliasNotAllowed, "project_factors.exposure.reason"),
        ],
    ),
    case(
        "document/merge-key.yaml",
        "a merge key could hide an override of a decision",
        &[(MergeKeyNotAllowed, "profile.<<")],
    ),
    case(
        "document/tag-bool.yaml",
        "an explicit tag is rejected, not interpreted",
        &[(TagNotAllowed, "agent_trailer")],
    ),
    case(
        "document/tag-str.yaml",
        "a !!str tag cannot turn an unquoted number into accepted text",
        &[(TagNotAllowed, "methodology_version")],
    ),
    case(
        "document/non-scalar-key.yaml",
        "a list used as a mapping key is rejected",
        &[(NonScalarKey, "")],
    ),
    case(
        "document/too-deep.yaml",
        "nesting beyond the depth limit is rejected before it exhausts resources",
        &[(TooDeep, "")],
    ),
    case(
        "document/unknown-key-top.yaml",
        "an unknown top-level key is rejected, not ignored",
        &[(UnknownKey, "notes")],
    ),
    case(
        "document/unknown-key-nested.yaml",
        "a misspelled required key is reported as unknown and the real key as missing",
        &[
            (UnknownKey, "profile.adoptd"),
            (MissingField, "profile.adopted"),
        ],
    ),
    case(
        "document/anchor-on-mapping.yaml",
        "an anchor on a mapping is rejected like one on a scalar",
        &[(AnchorNotAllowed, "profile")],
    ),
    case(
        "document/tag-on-sequence.yaml",
        "an explicit tag on a list is rejected like one on a scalar",
        &[(TagNotAllowed, "permanent_derogations")],
    ),
    case(
        "document/newline-in-key.yaml",
        "a key containing a newline is reported, escaped on one output line",
        &[(UnknownKey, "notes\nmore")],
    ),
    case(
        "document/bom-in-value.yaml",
        "a byte order mark inside a value is rejected",
        &[(SyntaxError, "")],
    ),
    case(
        "document/bom-at-line-start.yaml",
        "a byte order mark at the start of a later line is rejected",
        &[(SyntaxError, "")],
    ),
    case(
        "document/bom-twice.yaml",
        "only the first of two leading byte order marks is removed",
        &[(SyntaxError, "")],
    ),
    case(
        "document/bom-in-quoted-value.yaml",
        "a byte order mark inside a quoted value is rejected",
        &[(SyntaxError, "")],
    ),
    case(
        "document/bidi-in-value.yaml",
        "a right-to-left override in a value is rejected (#26)",
        &[(BidiControlNotAllowed, "project_factors.data.reason")],
    ),
    case(
        "document/bidi-in-key.yaml",
        "isolates make a key look like agent_trailer; rejected (#26)",
        &[(BidiControlNotAllowed, "\u{2066}agent_trailer\u{2069}")],
    ),
    case(
        "document/bidi-escaped.yaml",
        "an escaped bidirectional control is rejected too: the check reads the parsed value",
        &[(BidiControlNotAllowed, "project_factors.exposure.reason")],
    ),
    case(
        "document/bidi-before-version.yaml",
        "a bidirectional control is reported alone, before an unsupported version",
        &[(BidiControlNotAllowed, "project_factors.data.reason")],
    ),
    case(
        "document/nbsp-after-key.yaml",
        "a no-break space after a key makes another key, shown escaped (#26)",
        &[
            (UnknownKey, "agent_trailer\u{a0}"),
            (MissingField, "agent_trailer"),
        ],
    ),
    case(
        "document/nbsp-before-key.yaml",
        "a no-break space before a key makes another key, shown escaped (#26)",
        &[
            (UnknownKey, "\u{a0}agent_trailer"),
            (MissingField, "agent_trailer"),
        ],
    ),
    case(
        "document/soft-hyphen-in-key.yaml",
        "a soft hyphen inside a key makes another key, shown escaped (#26)",
        &[
            (UnknownKey, "agent_\u{ad}trailer"),
            (MissingField, "agent_trailer"),
        ],
    ),
    case(
        "version/missing.yaml",
        "a file without schema_version is never read with defaults",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/zero.yaml",
        "version 0 is not supported",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/two.yaml",
        "a future version 2 is not read as version 1",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/string.yaml",
        "the string \"1\" is not the integer 1",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/float.yaml",
        "the float 1.0 is not the integer 1",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/leading-zero.yaml",
        "01 is read as 1 by YAML but is not the canonical spelling",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/plus-sign.yaml",
        "+1 is read as 1 by YAML but is not the canonical spelling",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/hexadecimal.yaml",
        "0x1 is read as 1 by YAML but is not the canonical spelling",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "version/with-other-defect.yaml",
        "an unsupported version is the only error reported, even with a semantic defect",
        &[(UnsupportedSchemaVersion, "schema_version")],
    ),
    case(
        "completeness/missing-rules-version.yaml",
        "a missing required top-level field is reported at its path",
        &[(MissingField, "rules_version")],
    ),
    case(
        "completeness/null-explicit.yaml",
        "null is never a value",
        &[(NullValue, "rules_version")],
    ),
    case(
        "completeness/null-tilde.yaml",
        "~ is null too",
        &[(NullValue, "methodology_version")],
    ),
    case(
        "completeness/null-empty.yaml",
        "a key with no value is null",
        &[(NullValue, "project_factors.exposure.reason")],
    ),
    case(
        "completeness/empty-string.yaml",
        "an empty string is not a value",
        &[(EmptyString, "rules_version")],
    ),
    case(
        "completeness/whitespace-string.yaml",
        "a whitespace-only string is empty after trimming",
        &[(EmptyString, "rules_version")],
    ),
    case(
        "values/data-outside.yaml",
        "a data value outside the enumeration",
        &[(InvalidValue, "project_factors.data.value")],
    ),
    case(
        "values/exposure-outside.yaml",
        "an exposure value outside the enumeration",
        &[(InvalidValue, "project_factors.exposure.value")],
    ),
    case(
        "values/impact-outside.yaml",
        "an impact value outside the enumeration",
        &[(InvalidValue, "project_factors.impact.value")],
    ),
    case(
        "values/provenance-outside.yaml",
        "a provenance outside the enumeration",
        &[(InvalidValue, "project_factors.exposure.provenance")],
    ),
    case(
        "values/profile-outside.yaml",
        "a profile level outside the enumeration",
        &[(InvalidValue, "profile.recommended")],
    ),
    case(
        "values/wrong-case.yaml",
        "enumerated values are case-sensitive",
        &[(InvalidValue, "profile.adopted")],
    ),
    case(
        "values/spelling-with-space.yaml",
        "the specification's spelling with a space is not the identifier",
        &[(InvalidValue, "project_factors.exposure.value")],
    ),
    case(
        "values/bool-as-string.yaml",
        "the string \"false\" is not a boolean",
        &[(WrongType, "agent_trailer")],
    ),
    case(
        "values/bool-no.yaml",
        "no is not a boolean (YAML 1.1 reading not applied)",
        &[(WrongType, "agent_trailer")],
    ),
    case(
        "values/bool-capitalized.yaml",
        "booleans are only true and false",
        &[(WrongType, "agent_trailer")],
    ),
    case(
        "values/scalar-for-list.yaml",
        "a scalar where a list is required",
        &[(WrongType, "agent_data_policy.allowed_providers")],
    ),
    case(
        "values/list-for-mapping.yaml",
        "a list where a mapping is required",
        &[(WrongType, "profile")],
    ),
    case(
        "values/number-for-string.yaml",
        "an unquoted number in a string field is rejected, not converted",
        &[(WrongType, "methodology_version")],
    ),
    case(
        "values/date-invalid-day.yaml",
        "February 30 is not a calendar date",
        &[(InvalidDate, "review_conditions.last_declared_check")],
    ),
    case(
        "values/date-invalid-day-quoted.yaml",
        "the quoted form of an invalid date gives the same result",
        &[(InvalidDate, "review_conditions.last_declared_check")],
    ),
    case(
        "values/date-not-leap.yaml",
        "February 29 of a non-leap year is not a calendar date",
        &[(InvalidDate, "review_conditions.last_declared_check")],
    ),
    case(
        "values/date-with-time.yaml",
        "a timestamp with a time is not a date",
        &[(InvalidDate, "review_conditions.last_declared_check")],
    ),
    case(
        "values/date-slashes.yaml",
        "a date in another format is rejected",
        &[(InvalidDate, "review_conditions.last_declared_check")],
    ),
    case(
        "values/practice-outside.yaml",
        "a practice outside the catalogue",
        &[(InvalidValue, "adopted_practices[1]")],
    ),
    case(
        "values/nbsp-after-value.yaml",
        "a no-break space after an enumerated value makes it invalid, shown escaped (#26)",
        &[(InvalidValue, "profile.adopted")],
    ),
    case(
        "values/practices-not-a-list.yaml",
        "a single practice is still written as a list",
        &[(WrongType, "adopted_practices")],
    ),
    case(
        "values/practice-as-mapping.yaml",
        "a list item that is a mapping is not a practice identifier",
        &[(WrongType, "adopted_practices[0]")],
    ),
    case(
        "cross-field/gap-without-justification.yaml",
        "an adopted profile lower than recommended needs a justification",
        &[(GapJustificationRequired, "profile.gap_justification")],
    ),
    case(
        "cross-field/justification-without-gap.yaml",
        "a stale justification without a gap is rejected",
        &[(GapJustificationWithoutGap, "profile.gap_justification")],
    ),
    case(
        "cross-field/justification-adopted-higher.yaml",
        "an adopted profile higher than recommended has no gap to justify",
        &[(GapJustificationWithoutGap, "profile.gap_justification")],
    ),
    case(
        "cross-field/secret-scanning-derogation.yaml",
        "secret scanning can never be derogated",
        &[(
            SecretScanningNotDerogable,
            "permanent_derogations[0].activity",
        )],
    ),
    case(
        "cross-field/duplicate-derogation.yaml",
        "at most one derogation per activity",
        &[(DuplicateDerogation, "permanent_derogations[1].activity")],
    ),
    case(
        "cross-field/duplicate-practice.yaml",
        "a practice is listed at most once",
        &[(DuplicatePractice, "adopted_practices[1]")],
    ),
    case(
        "cross-field/derogation-missing-field.yaml",
        "every derogation field is required",
        &[(MissingField, "permanent_derogations[1].risk_accepted")],
    ),
    case(
        "cross-field/derogation-empty-field.yaml",
        "every derogation field is non-empty",
        &[(EmptyString, "permanent_derogations[0].review_when")],
    ),
    case(
        "cross-field/activity-outside-list.yaml",
        "a derogation names only an activity of the closed list (O5)",
        &[(InvalidValue, "permanent_derogations[0].activity")],
    ),
    case(
        "cross-field/unknown-provenance-data.yaml",
        "unknown data provenance requires sensitive (O4)",
        &[(
            UnknownProvenanceRequiresWorstValue,
            "project_factors.data.value",
        )],
    ),
    case(
        "cross-field/unknown-provenance-exposure.yaml",
        "unknown exposure provenance requires internet (O4)",
        &[(
            UnknownProvenanceRequiresWorstValue,
            "project_factors.exposure.value",
        )],
    ),
    case(
        "cross-field/unknown-provenance-impact.yaml",
        "unknown impact provenance requires severe (O4)",
        &[(
            UnknownProvenanceRequiresWorstValue,
            "project_factors.impact.value",
        )],
    ),
];

fn read(relative: &str) -> Vec<u8> {
    let path = Path::new(FIXTURES).join(relative);
    std::fs::read(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

fn ids_and_paths(input: &[u8]) -> Vec<(ErrorId, String)> {
    validate(input)
        .into_iter()
        .map(|violation| (violation.id, violation.path))
        .collect()
}

/// Lists the files under `dir`, as paths relative to the fixtures directory.
fn files_under(dir: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut pending: Vec<PathBuf> = vec![Path::new(FIXTURES).join(dir)];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path.strip_prefix(FIXTURES).unwrap();
                found.insert(relative.to_str().unwrap().to_owned());
            }
        }
    }
    found
}

/// Criterion 1: every valid fixture is accepted with no violation.
#[test]
fn valid_fixtures_are_accepted() {
    for (file, why) in VALID {
        let violations = validate(&read(file));
        assert!(
            violations.is_empty(),
            "{file} ({why}) was rejected: {violations:?}"
        );
    }
}

/// Criterion 1, V6: a date gives the same result quoted and unquoted, valid or not.
#[test]
fn quoted_and_plain_dates_give_the_same_result() {
    let pairs = [
        ("valid/v6-date-plain.yaml", "valid/v6-date-quoted.yaml"),
        (
            "invalid/values/date-invalid-day.yaml",
            "invalid/values/date-invalid-day-quoted.yaml",
        ),
    ];
    for (plain, quoted) in pairs {
        assert_eq!(
            ids_and_paths(&read(plain)),
            ids_and_paths(&read(quoted)),
            "{plain} vs {quoted}"
        );
    }
}

/// Criterion 2: every invalid fixture gives exactly its declared identifiers and paths.
#[test]
fn invalid_fixtures_are_rejected_for_the_declared_reason() {
    let mut failures = Vec::new();
    for case in INVALID {
        let actual = ids_and_paths(&read(&format!("invalid/{}", case.file)));
        let expected: Vec<(ErrorId, String)> = case
            .expect
            .iter()
            .map(|&(id, path)| (id, path.to_owned()))
            .collect();
        if actual != expected {
            failures.push(format!(
                "{} ({}): expected {expected:?}, got {actual:?}",
                case.file, case.why
            ));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// Criterion 3: an undeclared fixture file, or a declared one without a file, fails the suite.
#[test]
fn every_fixture_file_is_declared() {
    let declared_valid: BTreeSet<String> =
        VALID.iter().map(|(file, _)| (*file).to_owned()).collect();
    assert_eq!(
        declared_valid.len(),
        VALID.len(),
        "a valid fixture is declared twice"
    );
    assert_eq!(files_under("valid"), declared_valid);

    let declared_invalid: BTreeSet<String> = INVALID
        .iter()
        .map(|case| format!("invalid/{}", case.file))
        .collect();
    assert_eq!(
        declared_invalid.len(),
        INVALID.len(),
        "an invalid fixture is declared twice"
    );
    assert_eq!(files_under("invalid"), declared_invalid);
    assert!(INVALID.iter().all(|case| !case.expect.is_empty()));
}

/// Issue #26: each of the nine bidirectional controls is rejected in a value.
#[test]
fn every_bidirectional_control_is_rejected() {
    let v1 = String::from_utf8(read("valid/v1-minimal.yaml")).unwrap();
    for control in ('\u{202a}'..='\u{202e}').chain('\u{2066}'..='\u{2069}') {
        let input = v1.replace(
            "only invented sample",
            &format!("only in{control}vented sample"),
        );
        assert_eq!(
            ids_and_paths(input.as_bytes()),
            vec![(
                BidiControlNotAllowed,
                "project_factors.data.reason".to_owned()
            )],
            "U+{:04X}",
            u32::from(control)
        );
    }
}

/// Issue #26: the output shows invisible characters in keys and values escaped, so a key or
/// value that looks like a valid one is told apart.
#[test]
fn diagnostics_show_invisible_characters_escaped() {
    let cases: &[(&str, &[&str])] = &[
        (
            "invalid/document/bidi-in-key.yaml",
            &[
                r"bidi_control_not_allowed at \u{2066}agent_trailer\u{2069} (line 28): bidirectional control U+2066 is not allowed",
            ],
        ),
        (
            "invalid/document/nbsp-after-key.yaml",
            &[
                r"unknown_key at agent_trailer\u{a0} (line 28): unknown key; a misspelled key would drop a decision silently",
                "missing_field at agent_trailer (line 1): required field is missing",
            ],
        ),
        (
            "invalid/document/nbsp-before-key.yaml",
            &[
                r"unknown_key at \u{a0}agent_trailer (line 28): unknown key; a misspelled key would drop a decision silently",
                "missing_field at agent_trailer (line 1): required field is missing",
            ],
        ),
        (
            "invalid/document/soft-hyphen-in-key.yaml",
            &[
                r"unknown_key at agent_\u{ad}trailer (line 28): unknown key; a misspelled key would drop a decision silently",
                "missing_field at agent_trailer (line 1): required field is missing",
            ],
        ),
        (
            "invalid/values/nbsp-after-value.yaml",
            &[
                r"invalid_value at profile.adopted (line 18): plain scalar `light\u{a0}` is not one of: light, intermediate, rigorous (case-sensitive)",
            ],
        ),
    ];
    for (file, expected) in cases {
        let lines: Vec<String> = validate(&read(file))
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(lines, *expected, "{file}");
    }
}
