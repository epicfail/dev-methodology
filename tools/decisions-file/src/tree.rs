//! Builds this crate's own tree from the `yaml-rust2` event stream.
//!
//! `yaml-rust2` is used only as an event parser. The tree is built here, iteratively and
//! with a depth limit, so that the YAML features the schema forbids are seen and rejected
//! instead of being resolved by a library: anchors, aliases, tags, merge keys, duplicate
//! keys and more than one document. Scalars keep their text and whether they were plain;
//! types are resolved by the schema check, not here.

use std::collections::HashSet;

use yaml_rust2::parser::{Event, Parser, Tag};
use yaml_rust2::scanner::TScalarStyle;

use crate::error::{ErrorId, Violation};

/// Maximum nesting of mappings and sequences. Schema v1 needs 3; deeper input is rejected
/// before it can exhaust memory or the stack.
pub const MAX_DEPTH: usize = 32;

/// A node of the parsed document, with the 1-based line where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub value: Value,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// `plain` is true only for plain (unquoted, non-block) scalars: only those can be
    /// read as null, boolean or number.
    Scalar {
        text: String,
        plain: bool,
    },
    Seq(Vec<Node>),
    /// Entries in document order; keys are unique.
    Map(Vec<(Key, Node)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub text: String,
    pub line: usize,
}

/// Parses `input` into a tree with a mapping at the root.
///
/// A UTF-8 byte order mark at the start of `input` is removed; one anywhere else is a
/// syntax error.
///
/// On failure returns the violations of the document group. A violation that prevents
/// building the tree (encoding, no document, syntax, several documents, depth) is returned
/// alone; a root that is not a mapping and the forbidden features (anchors, aliases, tags,
/// merge keys, duplicate and non-scalar keys, bidirectional controls) are all collected and
/// returned together.
pub fn parse(input: &[u8]) -> Result<Node, Vec<Violation>> {
    let text = std::str::from_utf8(input).map_err(|error| {
        let valid = &input[..error.valid_up_to()];
        let line = 1 + valid.iter().filter(|&&byte| byte == b'\n').count();
        vec![Violation::new(
            ErrorId::InvalidUtf8,
            "",
            Some(line),
            "the file is not valid UTF-8",
        )]
    })?;
    // yaml-rust2 does not remove a byte order mark: only one at the very start is removed
    // here, and any other U+FEFF in the file is rejected. The BOM is on line 1, so line
    // numbers do not change.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if let Some(offset) = text.find('\u{feff}') {
        let line = 1 + text[..offset].matches('\n').count();
        return Err(vec![Violation::new(
            ErrorId::SyntaxError,
            "",
            Some(line),
            "a byte order mark (U+FEFF) is allowed only at the start of the file",
        )]);
    }

    let mut parser = Parser::new_from_str(text);
    let mut builder = Builder::default();
    loop {
        let (event, mark) = parser.next_token().map_err(|error| {
            vec![Violation::new(
                ErrorId::SyntaxError,
                "",
                Some(error.marker().line()),
                format!("YAML syntax error: {}", error.info()),
            )]
        })?;
        if event == Event::StreamEnd {
            break;
        }
        builder
            .push(event, mark.line())
            .map_err(|fatal| vec![fatal])?;
    }
    builder.finish()
}

enum Frame {
    Seq {
        line: usize,
        items: Vec<Node>,
    },
    Map {
        line: usize,
        entries: Vec<(Key, Node)>,
        /// Key texts seen so far, for the duplicate check without a quadratic scan.
        seen: HashSet<String>,
        key: Option<Key>,
    },
}

#[derive(Default)]
struct Builder {
    stack: Vec<Frame>,
    root: Option<Node>,
    documents: usize,
    violations: Vec<Violation>,
}

impl Builder {
    /// Handles one event. Returns `Err` only for violations that stop parsing.
    fn push(&mut self, event: Event, line: usize) -> Result<(), Violation> {
        match event {
            Event::DocumentStart => {
                self.documents += 1;
                if self.documents > 1 {
                    return Err(Violation::new(
                        ErrorId::MultipleDocuments,
                        "",
                        Some(line),
                        "the file contains more than one YAML document",
                    ));
                }
            }
            Event::Alias(_) => {
                let path = self.child_path(None);
                self.violations.push(Violation::new(
                    ErrorId::AliasNotAllowed,
                    path,
                    Some(line),
                    "aliases are not allowed",
                ));
                // Placeholder so that the tree stays well formed; the file is already invalid.
                self.add(scalar(String::new(), true, line), line)?;
            }
            Event::Scalar(text, style, anchor, tag) => {
                let plain = style == TScalarStyle::Plain;
                let path = self.child_path(Some(&text));
                self.forbid_anchor_and_tag(&path, anchor, tag.as_ref(), line);
                if let Some(control) = text.chars().find(|&c| is_bidi_control(c)) {
                    self.violations.push(Violation::new(
                        ErrorId::BidiControlNotAllowed,
                        path,
                        Some(line),
                        format!(
                            "bidirectional control U+{:04X} is not allowed",
                            u32::from(control)
                        ),
                    ));
                }
                self.add(scalar(text, plain, line), line)?;
            }
            Event::SequenceStart(anchor, tag) => {
                let path = self.child_path(None);
                self.forbid_anchor_and_tag(&path, anchor, tag.as_ref(), line);
                self.open(
                    Frame::Seq {
                        line,
                        items: Vec::new(),
                    },
                    line,
                )?;
            }
            Event::MappingStart(anchor, tag) => {
                let path = self.child_path(None);
                self.forbid_anchor_and_tag(&path, anchor, tag.as_ref(), line);
                self.open(
                    Frame::Map {
                        line,
                        entries: Vec::new(),
                        seen: HashSet::new(),
                        key: None,
                    },
                    line,
                )?;
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let node = match self.stack.pop() {
                    Some(Frame::Seq { line, items }) => Node {
                        value: Value::Seq(items),
                        line,
                    },
                    Some(Frame::Map { line, entries, .. }) => Node {
                        value: Value::Map(entries),
                        line,
                    },
                    None => return Err(unbalanced(Some(line))),
                };
                self.add(node, line)?;
            }
            Event::Nothing | Event::StreamStart | Event::StreamEnd | Event::DocumentEnd => {}
        }
        Ok(())
    }

    fn finish(self) -> Result<Node, Vec<Violation>> {
        if !self.stack.is_empty() {
            return Err(vec![unbalanced(None)]);
        }
        let Some(root) = self.root else {
            return Err(vec![Violation::new(
                ErrorId::EmptyDocument,
                "",
                None,
                "the file contains no YAML document",
            )]);
        };
        let mut violations = self.violations;
        if !matches!(root.value, Value::Map(_)) {
            violations.insert(
                0,
                Violation::new(
                    ErrorId::RootNotMapping,
                    "",
                    Some(root.line),
                    "the root of the document must be a mapping",
                ),
            );
        }
        if violations.is_empty() {
            Ok(root)
        } else {
            Err(violations)
        }
    }

    fn open(&mut self, frame: Frame, line: usize) -> Result<(), Violation> {
        if let Some(Frame::Map { key: None, .. }) = self.stack.last() {
            // A mapping or sequence where a key is expected.
            self.violations.push(Violation::new(
                ErrorId::NonScalarKey,
                self.path(),
                Some(line),
                "mapping keys must be plain or quoted scalars",
            ));
        }
        if self.stack.len() >= MAX_DEPTH {
            return Err(Violation::new(
                ErrorId::TooDeep,
                "",
                Some(line),
                format!("nesting deeper than {MAX_DEPTH} levels"),
            ));
        }
        self.stack.push(frame);
        Ok(())
    }

    /// Attaches a finished node to the enclosing collection, or makes it the root.
    fn add(&mut self, node: Node, line: usize) -> Result<(), Violation> {
        let path = self.path();
        match self.stack.last_mut() {
            None => {
                if self.root.is_some() {
                    return Err(unbalanced(Some(line)));
                }
                self.root = Some(node);
            }
            Some(Frame::Seq { items, .. }) => items.push(node),
            Some(Frame::Map {
                entries, seen, key, ..
            }) => match key.take() {
                Some(key) => entries.push((key, node)),
                None => {
                    // `node` is a key. Non-scalar keys were reported when they were opened.
                    let Value::Scalar { text, plain } = node.value else {
                        *key = Some(Key {
                            text: String::new(),
                            line: node.line,
                        });
                        return Ok(());
                    };
                    let key_path = join(&path, &text);
                    if plain && text == "<<" {
                        self.violations.push(Violation::new(
                            ErrorId::MergeKeyNotAllowed,
                            key_path,
                            Some(node.line),
                            "merge keys (<<) are not allowed",
                        ));
                    } else if !seen.insert(text.clone()) {
                        self.violations.push(Violation::new(
                            ErrorId::DuplicateKey,
                            key_path,
                            Some(node.line),
                            "the key appears more than once in the same mapping",
                        ));
                    }
                    *key = Some(Key {
                        text,
                        line: node.line,
                    });
                }
            },
        }
        Ok(())
    }

    fn forbid_anchor_and_tag(&mut self, path: &str, anchor: usize, tag: Option<&Tag>, line: usize) {
        // yaml-rust2 numbers anchors from 1; 0 means no anchor.
        if anchor != 0 {
            self.violations.push(Violation::new(
                ErrorId::AnchorNotAllowed,
                path,
                Some(line),
                "anchors are not allowed",
            ));
        }
        if let Some(tag) = tag {
            self.violations.push(Violation::new(
                ErrorId::TagNotAllowed,
                path,
                Some(line),
                format!(
                    "explicit tags are not allowed (found {}{})",
                    tag.handle, tag.suffix
                ),
            ));
        }
    }

    /// Path of the collection currently open, such as `permanent_derogations[1]`.
    fn path(&self) -> String {
        let mut path = String::new();
        // Each frame but the innermost is the parent of the next one, which sits at the
        // parent's pending key or at the parent's next item index.
        for parent in &self.stack[..self.stack.len().saturating_sub(1)] {
            match parent {
                Frame::Map { key: Some(key), .. } => path = join(&path, &key.text),
                // A collection used as a key: already reported as non_scalar_key.
                Frame::Map { key: None, .. } => {}
                Frame::Seq { items, .. } => path = format!("{path}[{}]", items.len()),
            }
        }
        path
    }

    /// Path of the node about to be added: the value of the pending key, the next item of a
    /// sequence, or the key itself when `key_text` is given and a key is expected.
    fn child_path(&self, key_text: Option<&str>) -> String {
        let path = self.path();
        match self.stack.last() {
            Some(Frame::Map { key: Some(key), .. }) => join(&path, &key.text),
            Some(Frame::Map { key: None, .. }) => match key_text {
                Some(text) => join(&path, text),
                None => path,
            },
            Some(Frame::Seq { items, .. }) => format!("{path}[{}]", items.len()),
            None => path,
        }
    }
}

/// Bidirectional embeddings, overrides and isolates (U+202A–U+202E, U+2066–U+2069): they can
/// make a key or value display differently from what the validator reads. The marks U+200E,
/// U+200F and U+061C are allowed.
fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn scalar(text: String, plain: bool, line: usize) -> Node {
    Node {
        value: Value::Scalar { text, plain },
        line,
    }
}

fn unbalanced(line: Option<usize>) -> Violation {
    Violation::new(
        ErrorId::SyntaxError,
        "",
        line,
        "unbalanced YAML event stream",
    )
}

pub(crate) fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}
