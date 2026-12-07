//! Extracts the classification block from a pull request description (rules in `README.md`).
//!
//! What is extracted must be what a person reads in the rendered description, so the reader
//! refuses rather than interprets Markdown: one block in one exact form, no other line that
//! could open or close a fenced code block, no HTML, which can hide text, and no `$$`, which
//! GitHub uses to delimit math.

use crate::{Diagnostic, ErrorId};

const OPENING: &str = "```classification";
const CLOSING: &str = "```";

/// The lines of the block, each ending with a newline, or the reason for refusing the
/// description. Line numbers in the diagnostic are lines of the description.
pub(crate) fn block(description: &[u8]) -> Result<String, Diagnostic> {
    let refuse =
        |id, line, message: &str| Diagnostic::new(id, "(description)", line, message.to_owned());
    let Ok(text) = std::str::from_utf8(description) else {
        return Err(refuse(
            ErrorId::InvalidDescription,
            None,
            "the description is not valid UTF-8",
        ));
    };
    // Every raw HTML tag of CommonMark starts with `<` and one of these: a letter (open tag),
    // `/` (closing tag), `!` (comment, declaration, CDATA) or `?` (processing instruction).
    // Some hide text, such as comments, or collapse it, such as `<details>`.
    let html = |pair: &[u8]| {
        pair[0] == b'<' && (pair[1].is_ascii_alphabetic() || b"/!?".contains(&pair[1]))
    };
    let line_of = |at: usize| Some(text[..at].matches('\n').count() + 1);
    if let Some(at) = text.as_bytes().windows(2).position(html) {
        return Err(refuse(
            ErrorId::InvalidDescription,
            line_of(at),
            "the description contains HTML (< followed by a letter, /, ! or ?), which can hide text from the rendered description",
        ));
    }
    // An extra defence: a comment preview showed a block between `$$` lines as code (README).
    if let Some(at) = text.find("$$") {
        return Err(refuse(
            ErrorId::InvalidDescription,
            line_of(at),
            "the description contains $$, which GitHub uses to delimit math",
        ));
    }
    let text = text.replace("\r\n", "\n");
    if text.contains('\r') {
        return Err(refuse(
            ErrorId::InvalidDescription,
            None,
            "the description contains a carriage return that does not end a line",
        ));
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let fences: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].contains("```") || lines[i].contains("~~~"))
        .collect();
    match fences[..] {
        [] => Err(refuse(
            ErrorId::MissingBlock,
            None,
            "no ```classification block",
        )),
        [open, close] if lines[open] == OPENING && lines[close] == CLOSING => Ok(lines
            [open + 1..close]
            .iter()
            .map(|line| format!("{line}\n"))
            .collect()),
        _ => {
            // The first fence out of place, or the opening one when it is never closed.
            let line = fences
                .iter()
                .enumerate()
                .find(|&(n, &i)| n >= 2 || lines[i] != [OPENING, CLOSING][n])
                .map_or(fences[0], |(_, &i)| i);
            Err(refuse(
                ErrorId::InvalidDescription,
                Some(line + 1),
                "expected exactly one block, from a line ```classification to a line ```, and no other line containing ``` or ~~~",
            ))
        }
    }
}
