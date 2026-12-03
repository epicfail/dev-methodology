//! Acceptance criterion 5: the schema reference `schema-v1.md` and the schema encoded in the
//! validator describe the same paths, values and error identifiers; the practice identifiers
//! are those of the catalogue `core/catalogue.md`.

use std::collections::BTreeSet;

use decisions_file::ErrorId;
use decisions_file::schema::{self, Field, Kind};

const REFERENCE: &str = include_str!("../schema-v1.md");
/// The practice catalogue, read from outside `tools/`.
const CATALOGUE: &str = include_str!("../../../core/catalogue.md");

/// Text of the `## <title>` section, up to the next `## ` heading.
fn section(title: &str) -> &'static str {
    let start = REFERENCE
        .find(&format!("\n## {title}\n"))
        .unwrap_or_else(|| panic!("no section {title}"));
    let body = &REFERENCE[start + 1..];
    body.find("\n## ").map_or(body, |end| &body[..end])
}

/// First cell of each table row whose first cell is code, such as `schema_version`.
fn first_cells(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .map(|rest| rest[..rest.find('`').unwrap()].to_owned())
        .collect()
}

fn schema_paths(fields: &[Field], prefix: &str, out: &mut BTreeSet<String>) {
    for field in fields {
        let path = if prefix.is_empty() {
            field.key.to_owned()
        } else {
            format!("{prefix}.{}", field.key)
        };
        match &field.kind {
            Kind::Map(inner) => schema_paths(inner, &path, out),
            Kind::MapList(inner) => schema_paths(inner, &format!("{path}[]"), out),
            _ => {}
        }
        out.insert(path);
    }
}

fn enum_values(fields: &[Field], out: &mut BTreeSet<&'static str>) {
    for field in fields {
        match &field.kind {
            Kind::Enum(values) | Kind::EnumList(values) => out.extend(values.iter().copied()),
            Kind::Map(inner) | Kind::MapList(inner) => enum_values(inner, out),
            _ => {}
        }
    }
}

/// The Fields table lists exactly the paths of the schema encoded in the validator.
#[test]
fn reference_lists_every_field_path() {
    let mut expected = BTreeSet::new();
    schema_paths(schema::ROOT, "", &mut expected);
    assert_eq!(first_cells(section("Fields")), expected);
}

/// Every allowed value and activity identifier of the encoded schema appears in the reference.
#[test]
fn reference_lists_every_allowed_value() {
    let mut values = BTreeSet::new();
    enum_values(schema::ROOT, &mut values);
    assert!(values.is_superset(&schema::ACTIVITIES.iter().copied().collect()));
    assert!(values.is_superset(&schema::PRACTICES.iter().copied().collect()));
    let fields = section("Fields");
    let activities = section("Activity identifiers");
    let practices = section("Practice identifiers");
    for value in values {
        let quoted = format!("`{value}`");
        let listed = if schema::ACTIVITIES.contains(&value) {
            activities.contains(&quoted)
        } else if schema::PRACTICES.contains(&value) {
            practices.contains(&quoted)
        } else {
            fields.contains(&quoted)
        };
        assert!(listed, "{value} is not in the reference");
    }
}

/// The practice identifiers are exactly those of the catalogue `core/catalogue.md`.
#[test]
fn practice_identifiers_match_the_catalogue() {
    let practices: BTreeSet<String> = schema::PRACTICES
        .iter()
        .map(|practice| (*practice).to_owned())
        .collect();
    assert_eq!(
        practices.len(),
        schema::PRACTICES.len(),
        "a practice identifier is repeated"
    );
    assert_eq!(first_cells(CATALOGUE), practices);
}

/// The error table lists exactly the identifiers the validator can report.
#[test]
fn reference_lists_every_error_identifier() {
    let expected: BTreeSet<String> = ErrorId::ALL
        .iter()
        .map(|id| id.as_str().to_owned())
        .collect();
    assert_eq!(
        expected.len(),
        ErrorId::ALL.len(),
        "an identifier string is repeated"
    );
    assert_eq!(first_cells(section("Error identifiers")), expected);
}
