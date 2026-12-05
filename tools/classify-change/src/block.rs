//! Reads the classification block (format in `README.md`).
//!
//! The YAML is parsed with the tree parser of the decisions-file crate, so the block has its
//! UTF-8, document and structural restrictions: one document, a mapping at the root, no
//! anchors, aliases, tags, merge keys, duplicate keys or bidirectional controls. The scalar-type
//! checks of the decisions-file schema do not apply: every scalar is read as text. Every
//! problem found is reported, not only the first one.

use decisions_file::{Key, Node, Value};

use crate::{Answer, Diagnostic, ErrorId, M1, M2, M3, M4, shown};

/// The declared input of the calculation.
pub(crate) struct Input {
    pub(crate) rules_version: String,
    pub(crate) rules_version_line: usize,
    pub(crate) m1: M1,
    pub(crate) m2: M2,
    pub(crate) m3: M3,
    pub(crate) m4: M4,
    /// Present exactly when M4 is `significant`.
    pub(crate) critical: Option<Critical>,
    pub(crate) external_data_flow: Answer,
}

/// Critical characteristics of M4 (§3.3). Licence is kept apart because it does not raise
/// the level.
#[derive(Clone, Copy)]
pub(crate) struct Critical {
    pub(crate) sensitive_function: Answer,
    pub(crate) executes_code: Answer,
    pub(crate) identity_provenance: Answer,
    pub(crate) status: Answer,
    pub(crate) licence: Answer,
}

/// `result` is accepted and not read: it is the output of the calculation, kept in the
/// published block. Comparing it with a new calculation is up to whoever runs the classifier.
const ROOT_KEYS: &[&str] = &[
    "commit",
    "rules_version",
    "factors",
    "signals",
    "conditions",
    "result",
];
const ENTRY_KEYS: &[&str] = &["value", "provenance", "reason"];
const M4_KEYS: &[&str] = &["value", "provenance", "reason", "critical"];
const CRITICAL_KEYS: [&str; 5] = [
    "sensitive_function",
    "executes_code",
    "identity_provenance",
    "status",
    "licence",
];

const M1_VALUES: &[(&str, M1)] = &[
    ("form", M1::Form),
    ("logic", M1::Logic),
    ("security", M1::Security),
    ("unknown", M1::Unknown),
];
const M2_VALUES: &[(&str, M2)] = &[
    ("none", M2::None),
    ("ordinary", M2::Ordinary),
    ("sensitive", M2::Sensitive),
    ("unknown", M2::Unknown),
];
const M3_VALUES: &[(&str, M3)] = &[
    ("revert", M3::Revert),
    ("procedure", M3::Procedure),
    ("irreversible", M3::Irreversible),
    ("unknown", M3::Unknown),
];
const M4_VALUES: &[(&str, M4)] = &[
    ("none", M4::None),
    ("existing", M4::Existing),
    ("significant", M4::Significant),
    ("unknown", M4::Unknown),
];
const ANSWERS: &[(&str, Answer)] = &[
    ("yes", Answer::Yes),
    ("no", Answer::No),
    ("unknown", Answer::Unknown),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Provenance {
    Detected,
    Declared,
}

const PROVENANCES: &[(&str, Provenance)] = &[
    ("detected", Provenance::Detected),
    ("declared", Provenance::Declared),
];

/// Reads the block. Returns `None`, with diagnostics added, when it is not valid.
pub(crate) fn read(input: &[u8], diagnostics: &mut Vec<Diagnostic>) -> Option<Input> {
    let root = match decisions_file::parse(input) {
        Ok(root) => root,
        Err(violations) => {
            for violation in violations {
                diagnostics.push(Diagnostic::new(
                    ErrorId::InvalidYaml,
                    "",
                    violation.line,
                    violation.to_string(),
                ));
            }
            return None;
        }
    };
    let before = diagnostics.len();
    let mut reader = Reader { diagnostics };
    let input = reader.root(&root);
    if reader.diagnostics.len() > before {
        return None;
    }
    input
}

/// The entries of a mapping, with its path and line.
struct Fields<'a> {
    path: String,
    line: usize,
    entries: &'a [(Key, Node)],
}

impl<'a> Fields<'a> {
    fn get(&self, key: &str) -> Option<&'a Node> {
        self.entries
            .iter()
            .find(|(k, _)| k.text == key)
            .map(|(_, node)| node)
    }

    fn child(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.path)
        }
    }
}

struct Reader<'d> {
    diagnostics: &'d mut Vec<Diagnostic>,
}

impl Reader<'_> {
    fn report(&mut self, id: ErrorId, path: &str, line: usize, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::new(id, path, Some(line), message));
    }

    fn root(&mut self, root: &Node) -> Option<Input> {
        let root = self.fields(root, "", ROOT_KEYS)?;

        if let Some(node) = root.get("commit") {
            self.commit(node, &root.child("commit"));
        }
        let rules_version = self.required(&root, "rules_version");
        let rules_version =
            rules_version.and_then(|node| Some((self.text(node, "rules_version")?, node.line)));

        let factors = self.required(&root, "factors");
        let factors =
            factors.and_then(|node| self.fields(node, "factors", &["m1", "m2", "m3", "m4"]));
        let (mut m1, mut m2, mut m3, mut m4, mut critical) = (None, None, None, None, None);
        if let Some(factors) = &factors {
            m1 = self.entry(factors, "m1", M1_VALUES, ENTRY_KEYS);
            m2 = self.entry(factors, "m2", M2_VALUES, ENTRY_KEYS);
            m3 = self.entry(factors, "m3", M3_VALUES, ENTRY_KEYS);
            m4 = self.entry(factors, "m4", M4_VALUES, M4_KEYS);
            if let Some((value, fields)) = &m4 {
                critical = self.critical(*value, fields);
            }
        }

        let signals = self.required(&root, "signals");
        let signals =
            signals.and_then(|node| self.fields(node, "signals", &["external_data_flow"]));
        let external_data_flow = signals
            .as_ref()
            .and_then(|signals| self.entry(signals, "external_data_flow", ANSWERS, ENTRY_KEYS));

        let conditions = self.required(&root, "conditions");
        let conditions = conditions.and_then(|node| {
            self.fields(
                node,
                "conditions",
                &["alters_behavior", "changes_control_artifact"],
            )
        });
        let mut control_artifact = None;
        if let Some(conditions) = &conditions {
            // Required by §3.6 for the guarantees of §6.3; the calculation does not use it.
            self.entry(conditions, "alters_behavior", ANSWERS, ENTRY_KEYS);
            control_artifact =
                self.entry(conditions, "changes_control_artifact", ANSWERS, ENTRY_KEYS);
        }

        if let (Some((m1, _)), Some((answer, fields))) = (&m1, &control_artifact)
            && answer.counts_as_yes()
            && matches!(m1, M1::Form | M1::Logic)
        {
            self.report(
                ErrorId::ControlArtifactRequiresSecurity,
                &fields.path,
                fields.line,
                "a change to a control artifact, or an unknown answer, requires m1 = security",
            );
        }

        let (rules_version, rules_version_line) = rules_version?;
        let critical = match m4 {
            Some((M4::Significant, _)) => Some(critical?),
            _ => None,
        };
        Some(Input {
            rules_version: rules_version.to_owned(),
            rules_version_line,
            m1: m1?.0,
            m2: m2?.0,
            m3: m3?.0,
            m4: m4?.0,
            critical,
            external_data_flow: external_data_flow?.0,
        })
    }

    /// A mapping whose keys are all in `allowed`. Unknown keys are reported; the mapping is
    /// still returned so that its other problems are found too.
    fn fields<'a>(&mut self, node: &'a Node, path: &str, allowed: &[&str]) -> Option<Fields<'a>> {
        let Value::Map(entries) = &node.value else {
            self.report(ErrorId::InvalidValue, path, node.line, "expected a mapping");
            return None;
        };
        let fields = Fields {
            path: path.to_owned(),
            line: node.line,
            entries,
        };
        for (key, _) in entries {
            if !allowed.contains(&key.text.as_str()) {
                self.report(
                    ErrorId::UnknownField,
                    &fields.child(&key.text),
                    key.line,
                    format!("unknown field; expected one of {}", allowed.join(", ")),
                );
            }
        }
        Some(fields)
    }

    /// A field that must be present and filled in.
    fn required<'a>(&mut self, fields: &Fields<'a>, key: &str) -> Option<&'a Node> {
        let path = fields.child(key);
        let Some(node) = fields.get(key) else {
            self.report(
                ErrorId::MissingField,
                &path,
                fields.line,
                "required field is absent",
            );
            return None;
        };
        if unfilled(node) {
            self.report(
                ErrorId::MissingField,
                &path,
                node.line,
                "required field is not filled in",
            );
            return None;
        }
        Some(node)
    }

    fn text<'a>(&mut self, node: &'a Node, path: &str) -> Option<&'a str> {
        let Value::Scalar { text, .. } = &node.value else {
            self.report(ErrorId::InvalidValue, path, node.line, "expected a string");
            return None;
        };
        Some(text)
    }

    fn choice<T: Copy>(&mut self, node: &Node, path: &str, options: &[(&str, T)]) -> Option<T> {
        let text = self.text(node, path)?;
        if let Some(&(_, value)) = options.iter().find(|(name, _)| *name == text) {
            return Some(value);
        }
        let names: Vec<&str> = options.iter().map(|&(name, _)| name).collect();
        self.report(
            ErrorId::InvalidValue,
            path,
            node.line,
            format!(
                "expected one of {}; found {}",
                names.join(", "),
                shown(text)
            ),
        );
        None
    }

    /// A factor, signal or condition: `value`, `provenance` and `reason`, plus the keys in
    /// `keys` beyond those three. Returns the value and the entry's fields.
    fn entry<'a, T: Copy>(
        &mut self,
        parent: &Fields<'a>,
        key: &str,
        options: &[(&str, T)],
        keys: &[&str],
    ) -> Option<(T, Fields<'a>)> {
        let node = self.required(parent, key)?;
        let fields = self.fields(node, &parent.child(key), keys)?;
        let value_node = self.required(&fields, "value");
        let value = value_node.and_then(|node| self.choice(node, &fields.child("value"), options));
        let provenance = self
            .required(&fields, "provenance")
            .and_then(|node| self.choice(node, &fields.child("provenance"), PROVENANCES));
        if let Some(reason) = self.required(&fields, "reason") {
            self.text(reason, &fields.child("reason"));
        }
        if let (Some(node), Some(Provenance::Detected)) = (value_node, provenance)
            && matches!(&node.value, Value::Scalar { text, .. } if text == "unknown")
        {
            self.report(
                ErrorId::UnknownRequiresDeclared,
                &fields.child("provenance"),
                node.line,
                "an unknown value is a declaration, not a detected fact",
            );
        }
        Some((value?, fields))
    }

    /// `critical` is required when M4 is `significant` and rejected otherwise, so that the
    /// block cannot keep characteristics of a dependency change that is no longer there.
    fn critical(&mut self, m4: M4, fields: &Fields<'_>) -> Option<Critical> {
        let path = fields.child("critical");
        if m4 != M4::Significant {
            if let Some(node) = fields.get("critical") {
                self.report(
                    ErrorId::CriticalNotAllowed,
                    &path,
                    node.line,
                    "critical characteristics are given only when m4 is significant",
                );
            }
            return None;
        }
        let node = self.required(fields, "critical")?;
        let critical = self.fields(node, &path, &CRITICAL_KEYS)?;
        // All five are read before any is required, so that every problem is reported.
        let [
            sensitive_function,
            executes_code,
            identity_provenance,
            status,
            licence,
        ] = CRITICAL_KEYS.map(|key| {
            let node = self.required(&critical, key)?;
            self.choice(node, &critical.child(key), ANSWERS)
        });
        Some(Critical {
            sensitive_function: sensitive_function?,
            executes_code: executes_code?,
            identity_provenance: identity_provenance?,
            status: status?,
            licence: licence?,
        })
    }

    /// `commit` is optional, because a change is first classified before it has a commit.
    /// When present it is a full commit identifier: 40 lowercase hexadecimal digits.
    fn commit(&mut self, node: &Node, path: &str) {
        if unfilled(node) {
            self.report(
                ErrorId::MissingField,
                path,
                node.line,
                "commit is present but not filled in",
            );
            return;
        }
        let Some(text) = self.text(node, path) else {
            return;
        };
        let full = text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if !full {
            self.report(
                ErrorId::InvalidValue,
                path,
                node.line,
                format!(
                    "expected 40 lowercase hexadecimal digits; found {}",
                    shown(text)
                ),
            );
        }
    }
}

/// Null in any spelling, or a string that is empty after trimming whitespace: §3.6 "missing".
fn unfilled(node: &Node) -> bool {
    match &node.value {
        Value::Scalar { text, plain } => {
            (*plain && matches!(text.as_str(), "~" | "null" | "Null" | "NULL"))
                || text.trim().is_empty()
        }
        _ => false,
    }
}
