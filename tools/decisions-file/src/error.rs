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
    BidiControlNotAllowed,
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
    pub const ALL: [ErrorId; 27] = [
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
        ErrorId::BidiControlNotAllowed,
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
            ErrorId::BidiControlNotAllowed => "bidi_control_not_allowed",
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

/// Writes text escaped by [`str::escape_debug`] (`\n`, `\u{a0}`, `\u{feff}`), so that keys
/// and values copied from the file cannot split or disguise an output line: control
/// characters, whitespace other than the space and format characters are escaped, while
/// letters, accented ones included, stay readable. `escape_debug` also escapes `"`, `'` and
/// `\`, and a combining mark at the start of the text.
struct Escaped<'a>(&'a str);

impl fmt::Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.escape_debug())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` as the validator prints it in a message.
    fn shown(text: &str) -> String {
        let line = Violation::new(ErrorId::UnknownKey, "key", None, text).to_string();
        line.strip_prefix("unknown_key at key: ")
            .unwrap()
            .to_owned()
    }

    fn assert_escaped(c: char) {
        let shown = shown(&c.to_string());
        assert!(
            shown.starts_with('\\') && !shown.contains(c),
            "U+{:04X} is shown as {shown}",
            u32::from(c)
        );
    }

    /// Issue #26: every whitespace character other than the space is escaped.
    #[test]
    fn whitespace_other_than_the_space_is_escaped() {
        let whitespace: Vec<char> = (char::MIN..=char::MAX)
            .filter(|&c| c.is_whitespace() && c != ' ')
            .collect();
        assert!(whitespace.contains(&'\u{a0}'));
        for c in whitespace {
            assert_escaped(c);
        }
        assert_eq!(shown(" "), " ");
    }

    /// Issue #26: format characters (category Cf) are escaped: one from each Unicode block that
    /// has them, the three allowed marks and the nine rejected bidirectional controls.
    #[test]
    fn format_characters_are_escaped() {
        let samples = [
            '\u{ad}',    // Latin-1 Supplement: soft hyphen
            '\u{600}',   // Arabic
            '\u{61c}',   // Arabic letter mark, allowed in values
            '\u{70f}',   // Syriac
            '\u{890}',   // Arabic Extended-B
            '\u{8e2}',   // Arabic Extended-A
            '\u{180e}',  // Mongolian
            '\u{200b}',  // General Punctuation: zero width space
            '\u{200e}',  // left-to-right mark, allowed in values
            '\u{200f}',  // right-to-left mark, allowed in values
            '\u{2060}',  // word joiner
            '\u{feff}',  // Arabic Presentation Forms-B: byte order mark
            '\u{fff9}',  // Specials
            '\u{110bd}', // Kaithi
            '\u{13430}', // Egyptian Hieroglyph Format Controls
            '\u{1bca0}', // Shorthand Format Controls
            '\u{1d173}', // Musical Symbols
            '\u{e0001}', // Tags
        ];
        let bidi = ('\u{202a}'..='\u{202e}').chain('\u{2066}'..='\u{2069}');
        for c in samples.into_iter().chain(bidi) {
            assert_escaped(c);
        }
    }

    /// Line breaks, quotes and the backslash are escaped too, so a line stays one line.
    #[test]
    fn line_breaks_quotes_and_backslash_are_escaped() {
        assert_eq!(shown("a\nb\rc\td"), r"a\nb\rc\td");
        assert_eq!(
            shown("\u{2028}\u{2029}\u{85}\0"),
            r"\u{2028}\u{2029}\u{85}\0"
        );
        assert_eq!(shown("\"it's\" \\"), r#"\"it\'s\" \\"#);
    }

    /// Letters stay readable, accented ones included, composed or decomposed.
    #[test]
    fn letters_stay_readable() {
        for text in [
            "caff\u{e8}",
            "cafe\u{301}",
            "\u{20ac}5 \u{2014} \u{3bb}\u{436}\u{6f22}\u{639}",
        ] {
            assert_eq!(shown(text), text);
        }
    }

    /// A combining mark at the start of a path is escaped, so it cannot join the text before it.
    #[test]
    fn combining_mark_at_the_start_of_a_path_is_escaped() {
        let line = Violation::new(ErrorId::UnknownKey, "\u{301}notes", Some(3), "m").to_string();
        assert_eq!(line, r"unknown_key at \u{301}notes (line 3): m");
    }
}
