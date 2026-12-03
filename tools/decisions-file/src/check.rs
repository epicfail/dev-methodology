//! Schema v1 check of a parsed tree: version first, then fields, then cross-field rules.

use crate::error::{ErrorId, Violation};
use crate::schema::{self, Field, Kind};
use crate::tree::{Node, Value, join};

/// Checks a parsed tree against schema v1 and returns every violation, in a fixed order:
/// for each mapping, unknown keys in document order, then fields in schema order; then the
/// cross-field rules. An absent or unsupported `schema_version` is reported alone.
pub fn check(root: &Node) -> Vec<Violation> {
    let Value::Map(entries) = &root.value else {
        return vec![Violation::new(
            ErrorId::RootNotMapping,
            "",
            Some(root.line),
            "the root of the document must be a mapping",
        )];
    };
    let version = entries
        .iter()
        .find(|(key, _)| key.text == "schema_version")
        .map(|(_, node)| node);
    match version {
        Some(Node {
            value: Value::Scalar { text, plain: true },
            ..
        }) if text == schema::SCHEMA_VERSION => {}
        Some(node) => {
            return vec![Violation::new(
                ErrorId::UnsupportedSchemaVersion,
                "schema_version",
                Some(node.line),
                format!(
                    "unsupported schema version {}; this validator supports only the integer 1",
                    describe(node)
                ),
            )];
        }
        None => {
            return vec![Violation::new(
                ErrorId::UnsupportedSchemaVersion,
                "schema_version",
                Some(root.line),
                "schema_version is missing; this validator supports only the integer 1",
            )];
        }
    }

    let mut out = Vec::new();
    check_map(root, schema::ROOT, "", &mut out);
    cross_field(root, &mut out);
    out
}

fn check_map(node: &Node, fields: &[Field], path: &str, out: &mut Vec<Violation>) {
    let Value::Map(entries) = &node.value else {
        out.push(wrong_type(path, node, "a mapping"));
        return;
    };
    for (key, _) in entries {
        if !fields.iter().any(|field| field.key == key.text) {
            out.push(Violation::new(
                ErrorId::UnknownKey,
                join(path, &key.text),
                Some(key.line),
                "unknown key; a misspelled key would drop a decision silently",
            ));
        }
    }
    for field in fields {
        let field_path = join(path, field.key);
        match get(node, field.key) {
            Some(child) => check_node(child, &field.kind, &field_path, out),
            None if field.required => out.push(Violation::new(
                ErrorId::MissingField,
                field_path,
                Some(node.line),
                "required field is missing",
            )),
            None => {}
        }
    }
}

fn check_node(node: &Node, kind: &Kind, path: &str, out: &mut Vec<Violation>) {
    if scalar_type(node) == Some(ScalarType::Null) {
        out.push(Violation::new(
            ErrorId::NullValue,
            path,
            Some(node.line),
            "null is never a valid value",
        ));
        return;
    }
    match kind {
        // Checked before the walk.
        Kind::Version => {}
        Kind::Text => check_text(node, path, out),
        Kind::Enum(allowed) => match scalar_type(node) {
            Some(ScalarType::String(text)) if allowed.contains(&text) => {}
            Some(_) => out.push(Violation::new(
                ErrorId::InvalidValue,
                path,
                Some(node.line),
                format!(
                    "{} is not one of: {} (case-sensitive)",
                    describe(node),
                    allowed.join(", ")
                ),
            )),
            None => out.push(wrong_type(path, node, "a scalar")),
        },
        Kind::Bool => match &node.value {
            Value::Scalar { text, plain: true } if text == "true" || text == "false" => {}
            _ => out.push(wrong_type(path, node, "a boolean, written true or false")),
        },
        Kind::Date => match scalar_type(node) {
            Some(ScalarType::String(text)) if is_date(text) => {}
            Some(_) => out.push(Violation::new(
                ErrorId::InvalidDate,
                path,
                Some(node.line),
                format!("{} is not a calendar date YYYY-MM-DD", describe(node)),
            )),
            None => out.push(wrong_type(path, node, "a date")),
        },
        Kind::TextList => match &node.value {
            Value::Seq(items) => {
                for (index, item) in items.iter().enumerate() {
                    check_node(item, &Kind::Text, &format!("{path}[{index}]"), out);
                }
            }
            _ => out.push(wrong_type(path, node, "a list")),
        },
        Kind::EnumList(allowed) => match &node.value {
            Value::Seq(items) => {
                for (index, item) in items.iter().enumerate() {
                    check_node(item, &Kind::Enum(allowed), &format!("{path}[{index}]"), out);
                }
            }
            _ => out.push(wrong_type(path, node, "a list")),
        },
        Kind::Map(fields) => check_map(node, fields, path, out),
        Kind::MapList(fields) => match &node.value {
            Value::Seq(items) => {
                for (index, item) in items.iter().enumerate() {
                    check_node(item, &Kind::Map(fields), &format!("{path}[{index}]"), out);
                }
            }
            _ => out.push(wrong_type(path, node, "a list")),
        },
    }
}

fn check_text(node: &Node, path: &str, out: &mut Vec<Violation>) {
    match scalar_type(node) {
        Some(ScalarType::String(text)) if text.trim().is_empty() => out.push(Violation::new(
            ErrorId::EmptyString,
            path,
            Some(node.line),
            "the string is empty or contains only whitespace",
        )),
        Some(ScalarType::String(_)) => {}
        Some(ScalarType::Bool | ScalarType::Number) => out.push(wrong_type(
            path,
            node,
            "a string (a plain number or boolean is not converted to text; quote it)",
        )),
        Some(ScalarType::Null) | None => out.push(wrong_type(path, node, "a string")),
    }
}

/// Cross-field rules, run on whatever parts of the tree are well formed.
fn cross_field(root: &Node, out: &mut Vec<Violation>) {
    // Decision O4: `provenance: unknown` requires the most unfavorable value.
    for (factor, values) in schema::FACTORS {
        let worst = values[values.len() - 1];
        let Some(factor_node) = get(root, "project_factors").and_then(|n| get(n, factor)) else {
            continue;
        };
        let provenance = get(factor_node, "provenance").and_then(string);
        let value_node = get(factor_node, "value");
        let value = value_node.and_then(string);
        if let (Some("unknown"), Some(value), Some(value_node)) = (provenance, value, value_node)
            && values.contains(&value)
            && value != worst
        {
            out.push(Violation::new(
                ErrorId::UnknownProvenanceRequiresWorstValue,
                format!("project_factors.{factor}.value"),
                Some(value_node.line),
                format!("provenance is unknown, so the value must be {worst}"),
            ));
        }
    }

    // Gap between adopted and recommended profile (§3.2).
    if let Some(profile) = get(root, "profile") {
        let level = |key| {
            get(profile, key)
                .and_then(string)
                .and_then(|text| schema::PROFILE_LEVELS.iter().position(|&l| l == text))
        };
        if let (Some(recommended), Some(adopted)) = (level("recommended"), level("adopted")) {
            match (adopted < recommended, get(profile, "gap_justification")) {
                (true, None) => out.push(Violation::new(
                    ErrorId::GapJustificationRequired,
                    "profile.gap_justification",
                    Some(profile.line),
                    "the adopted profile is lower than the recommended one and needs a justification",
                )),
                (false, Some(justification)) => out.push(Violation::new(
                    ErrorId::GapJustificationWithoutGap,
                    "profile.gap_justification",
                    Some(justification.line),
                    "there is no gap to justify: the adopted profile is not lower than the recommended one",
                )),
                _ => {}
            }
        }
    }

    // Permanent derogations: secret scanning is never derogable; one entry per activity.
    if let Some(Node {
        value: Value::Seq(items),
        ..
    }) = get(root, "permanent_derogations")
    {
        let mut seen: Vec<&str> = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let Some(activity_node) = get(item, "activity") else {
                continue;
            };
            let Some(activity) = string(activity_node) else {
                continue;
            };
            if !schema::ACTIVITIES.contains(&activity) {
                continue;
            }
            let path = format!("permanent_derogations[{index}].activity");
            if activity == schema::NON_DEROGABLE {
                out.push(Violation::new(
                    ErrorId::SecretScanningNotDerogable,
                    path,
                    Some(activity_node.line),
                    "secret scanning can never be derogated (§4.3, §6.3)",
                ));
            } else if seen.contains(&activity) {
                out.push(Violation::new(
                    ErrorId::DuplicateDerogation,
                    path,
                    Some(activity_node.line),
                    format!("{activity} already has a permanent derogation"),
                ));
            }
            seen.push(activity);
        }
    }

    // Adopted practices: each practice at most once.
    if let Some(Node {
        value: Value::Seq(items),
        ..
    }) = get(root, "adopted_practices")
    {
        let mut seen: Vec<&str> = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let Some(practice) = string(item) else {
                continue;
            };
            if !schema::PRACTICES.contains(&practice) {
                continue;
            }
            if seen.contains(&practice) {
                out.push(Violation::new(
                    ErrorId::DuplicatePractice,
                    format!("adopted_practices[{index}]"),
                    Some(item.line),
                    format!("{practice} is already listed"),
                ));
            }
            seen.push(practice);
        }
    }
}

/// Type of a scalar under the YAML 1.2 core schema, restricted to what schema v1 uses.
/// Only plain scalars can be null, boolean or number; quoted and block scalars are strings.
#[derive(Debug, PartialEq, Eq)]
enum ScalarType<'a> {
    Null,
    Bool,
    Number,
    String(&'a str),
}

fn scalar_type(node: &Node) -> Option<ScalarType<'_>> {
    let Value::Scalar { text, plain } = &node.value else {
        return None;
    };
    let text = text.as_str();
    if !plain {
        return Some(ScalarType::String(text));
    }
    Some(match text {
        "" | "~" | "null" | "Null" | "NULL" => ScalarType::Null,
        "true" | "True" | "TRUE" | "false" | "False" | "FALSE" => ScalarType::Bool,
        _ if is_number(text) => ScalarType::Number,
        _ => ScalarType::String(text),
    })
}

fn string(node: &Node) -> Option<&str> {
    match scalar_type(node) {
        Some(ScalarType::String(text)) => Some(text),
        _ => None,
    }
}

/// Integer or float of the YAML 1.2 core schema: `[-+]?[0-9]+`, `0o[0-7]+`, `0x[0-9a-fA-F]+`,
/// `[-+]?(\.[0-9]+|[0-9]+(\.[0-9]*)?)([eE][-+]?[0-9]+)?`, `[-+]?.inf` and `.nan` variants.
fn is_number(text: &str) -> bool {
    let digits = |s: &str, radix: u32| !s.is_empty() && s.chars().all(|c| c.is_digit(radix));
    if let Some(rest) = text.strip_prefix("0o") {
        return digits(rest, 8);
    }
    if let Some(rest) = text.strip_prefix("0x") {
        return digits(rest, 16);
    }
    if matches!(text, ".nan" | ".NaN" | ".NAN") {
        return true;
    }
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    if matches!(unsigned, ".inf" | ".Inf" | ".INF") {
        return true;
    }
    let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (unsigned, None),
    };
    let mantissa_ok = match mantissa.split_once('.') {
        None => digits(mantissa, 10),
        Some(("", fraction)) => digits(fraction, 10),
        Some((whole, fraction)) => {
            digits(whole, 10) && (fraction.is_empty() || digits(fraction, 10))
        }
    };
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['-', '+']).unwrap_or(e), 10));
    mantissa_ok && exponent_ok
}

/// A calendar date written exactly `YYYY-MM-DD`, Gregorian, with leap years.
fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| -> Option<u32> {
        bytes[range].iter().try_fold(0, |acc, &byte| {
            byte.is_ascii_digit()
                .then(|| acc * 10 + u32::from(byte - b'0'))
        })
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

fn get<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    match &node.value {
        Value::Map(entries) => entries
            .iter()
            .find(|(entry_key, _)| entry_key.text == key)
            .map(|(_, value)| value),
        _ => None,
    }
}

fn wrong_type(path: &str, node: &Node, expected: &str) -> Violation {
    Violation::new(
        ErrorId::WrongType,
        path,
        Some(node.line),
        format!("expected {expected}, found {}", describe(node)),
    )
}

/// Short description of a node for diagnostics.
fn describe(node: &Node) -> String {
    match &node.value {
        Value::Scalar { text, plain: true } => format!("plain scalar `{text}`"),
        Value::Scalar { text, plain: false } => format!("string \"{text}\""),
        Value::Seq(_) => "a list".to_owned(),
        Value::Map(_) => "a mapping".to_owned(),
    }
}
