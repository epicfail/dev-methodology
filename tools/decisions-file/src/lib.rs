//! Decisions file of the methodology (specification §4.4): parser and schema v1 validator.
//!
//! [`validate`] is the whole check. [`parse`] and [`check`] are its two stages, exposed for
//! other tools of this workspace that need to read a decisions file.
//!
//! The schema reference for people is `schema-v1.md` next to this crate; [`schema`] is the
//! same schema as data.

mod check;
mod error;
pub mod schema;
mod tree;

pub use check::check;
pub use error::{ErrorId, Violation};
pub use tree::{Key, MAX_DEPTH, Node, Value, parse};

/// Validates a decisions file. The file is valid if and only if the result is empty.
pub fn validate(input: &[u8]) -> Vec<Violation> {
    match parse(input) {
        Ok(root) => check(&root),
        Err(violations) => violations,
    }
}
