use std::fmt;

/// Stable, language-independent identifier of a violation.
///
/// The string form ([`ErrorId::as_str`]) is part of the validator's interface: it does not
/// change when the English diagnostic text changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorId {
    // Document, stages 1 and 2 of the reference: they stop validation before any schema check.
    InvalidUtf8,
    EmptyDocument,
    SyntaxError,
    MultipleDocuments,
    TooDeep,
    RootNotMapping,
    NonScalarKey,
    DuplicateKey,
    AnchorNotAllowed,
    AliasNotAllowed,
    TagNotAllowed,
    MergeKeyNotAllowed,
    // Version: checked before the schema, reported alone.
    UnsupportedSchemaVersion,
    // Schema.
    UnknownKey,
    MissingField,
    NullValue,
    EmptyString,
    WrongType,
    InvalidValue,
    InvalidDate,
    // Cross-field rules.
    GapJustificationRequired,
    GapJustificationWithoutGap,
    UnknownProvenanceRequiresWorstValue,
    SecretScanningNotDerogable,
    DuplicateDerogation,
    DuplicatePractice,
}

impl ErrorId {
    /// Every identifier, in the order of the schema reference.
    pub const ALL: [ErrorId; 26] = [
        ErrorId::InvalidUtf8,
        ErrorId::EmptyDocument,
        ErrorId::SyntaxError,
        ErrorId::MultipleDocuments,
        ErrorId::TooDeep,
        ErrorId::RootNotMapping,
        ErrorId::NonScalarKey,
        ErrorId::DuplicateKey,
        ErrorId::AnchorNotAllowed,
        ErrorId::AliasNotAllowed,
        ErrorId::TagNotAllowed,
        ErrorId::MergeKeyNotAllowed,
        ErrorId::UnsupportedSchemaVersion,
        ErrorId::UnknownKey,
        ErrorId::MissingField,
        ErrorId::NullValue,
        ErrorId::EmptyString,
        ErrorId::WrongType,
        ErrorId::InvalidValue,
        ErrorId::InvalidDate,
        ErrorId::GapJustificationRequired,
        ErrorId::GapJustificationWithoutGap,
        ErrorId::UnknownProvenanceRequiresWorstValue,
        ErrorId::SecretScanningNotDerogable,
        ErrorId::DuplicateDerogation,
        ErrorId::DuplicatePractice,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ErrorId::InvalidUtf8 => "invalid_utf8",
            ErrorId::EmptyDocument => "empty_document",
            ErrorId::SyntaxError => "syntax_error",
            ErrorId::MultipleDocuments => "multiple_documents",
            ErrorId::RootNotMapping => "root_not_mapping",
            ErrorId::TooDeep => "too_deep",
            ErrorId::NonScalarKey => "non_scalar_key",
            ErrorId::DuplicateKey => "duplicate_key",
            ErrorId::AnchorNotAllowed => "anchor_not_allowed",
            ErrorId::AliasNotAllowed => "alias_not_allowed",
            ErrorId::TagNotAllowed => "tag_not_allowed",
            ErrorId::MergeKeyNotAllowed => "merge_key_not_allowed",
            ErrorId::UnsupportedSchemaVersion => "unsupported_schema_version",
            ErrorId::UnknownKey => "unknown_key",
            ErrorId::MissingField => "missing_field",
            ErrorId::NullValue => "null_value",
            ErrorId::EmptyString => "empty_string",
            ErrorId::WrongType => "wrong_type",
            ErrorId::InvalidValue => "invalid_value",
            ErrorId::InvalidDate => "invalid_date",
            ErrorId::GapJustificationRequired => "gap_justification_required",
            ErrorId::GapJustificationWithoutGap => "gap_justification_without_gap",
            ErrorId::UnknownProvenanceRequiresWorstValue => {
                "unknown_provenance_requires_worst_value"
            }
            ErrorId::SecretScanningNotDerogable => "secret_scanning_not_derogable",
            ErrorId::DuplicateDerogation => "duplicate_derogation",
            ErrorId::DuplicatePractice => "duplicate_practice",
        }
    }
}

/// One reason why a file is not a valid decisions file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub id: ErrorId,
    /// Field path such as `profile.adopted` or `permanent_derogations[1].activity`;
    /// empty for violations of the whole document.
    pub path: String,
    /// 1-based line in the file, when the violation has a position.
    pub line: Option<usize>,
    /// English technical diagnostic; not part of the stable interface.
    pub message: String,
}

impl Violation {
    pub(crate) fn new(
        id: ErrorId,
        path: impl Into<String>,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Violation {
            id,
            path: path.into(),
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for Violation {
    /// `<id> at <path> (line <n>): <message>` on one line; the whole document is shown as
    /// `(document)`. Text copied from the file is escaped.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = if self.path.is_empty() {
            "(document)"
        } else {
            &self.path
        };
        write!(f, "{} at {}", self.id.as_str(), Escaped(path))?;
        if let Some(line) = self.line {
            write!(f, " (line {line})")?;
        }
        write!(f, ": {}", Escaped(&self.message))
    }
}

/// Writes text with control and invisible formatting characters escaped (`\n`, `\u{feff}`),
/// so that keys and values copied from the file cannot split or disguise an output line.
struct Escaped<'a>(&'a str);

impl fmt::Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.0.chars() {
            match c {
                '\n' => f.write_str("\\n")?,
                '\r' => f.write_str("\\r")?,
                '\t' => f.write_str("\\t")?,
                c if c.is_control() || is_invisible_format(c) => {
                    write!(f, "\\u{{{:x}}}", u32::from(c))?;
                }
                c => write!(f, "{c}")?,
            }
        }
        Ok(())
    }
}

/// Line and paragraph separators, zero-width characters, bidirectional controls and the
/// byte order mark.
fn is_invisible_format(c: char) -> bool {
    matches!(
        c,
        '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{feff}'
    )
}
