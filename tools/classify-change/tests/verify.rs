//! `verify`: extraction of the block from a pull request description, required `commit` and
//! `result`, and comparison with the head of the pull request and a new calculation.
//! Invented values only.

use classify_change::{Decisive, Diagnostic, ErrorId, Outcome, compute, verify};

const DECISIONS: &str = include_str!("fixtures/decisions-light.yaml");
/// A block with `commit` and without `result`.
const BLOCK: &str = include_str!("fixtures/block-dependency.yaml");
const HEAD: &str = "89abcdef0123456789abcdef0123456789abcdef";
const RESULT: &str = "result:
  change_level: high
  effective_level: rigorous
  decisive: [m4]
  licence_decision_required: no
";

/// The published block: the fixture followed by its result.
fn published() -> String {
    format!("{BLOCK}{RESULT}")
}

/// A description with the block between other text.
fn description(block: &str) -> String {
    format!("Adds an export command.\n\n```classification\n{block}```\n\nTests: cargo test.\n")
}

fn accepted(description: &str) -> Outcome {
    match verify(description.as_bytes(), HEAD, DECISIONS.as_bytes()) {
        Ok(outcome) => outcome,
        Err(diagnostics) => panic!("refused: {diagnostics:#?}\n{description}"),
    }
}

fn refused(description: &str) -> Vec<Diagnostic> {
    match verify(description.as_bytes(), HEAD, DECISIONS.as_bytes()) {
        Ok(outcome) => panic!("accepted: {outcome:?}\n{description}"),
        Err(diagnostics) => diagnostics,
    }
}

fn ids(diagnostics: &[Diagnostic]) -> Vec<ErrorId> {
    diagnostics.iter().map(|d| d.id).collect()
}

// --- Accepted -----------------------------------------------------------------------------

#[test]
fn valid_description_gives_the_outcome_of_compute() {
    let outcome = accepted(&description(&published()));
    assert_eq!(
        Ok(outcome),
        compute(published().as_bytes(), DECISIONS.as_bytes())
    );
}

#[test]
fn crlf_line_endings_are_accepted() {
    accepted(&description(&published()).replace('\n', "\r\n"));
}

#[test]
fn closing_fence_on_the_last_line_without_newline_is_accepted() {
    accepted(&format!("```classification\n{}```", published()));
}

#[test]
fn result_is_compared_by_value_not_by_text() {
    let result = "result:
  change_level: \"high\"
  effective_level: 'rigorous'
  decisive:
    - m4
  licence_decision_required: \"no\"
";
    accepted(&description(&format!("{BLOCK}{result}")));
}

// --- Description refused ------------------------------------------------------------------

#[test]
fn description_without_a_block_is_refused() {
    let diagnostics = refused("Adds an export command.\n");
    assert_eq!(ids(&diagnostics), [ErrorId::MissingBlock]);
    assert_eq!(diagnostics[0].path, "(description)");
}

/// Every description that does not hold exactly one block in the accepted form, with the
/// line of the description reported.
#[test]
fn other_fences_are_refused_not_interpreted() {
    let block = published();
    // A block opened on line 1 is closed on line `n + 2`; the next line is `n + 3`.
    let n = block.lines().count();
    let cases = [
        // Duplicate block.
        (
            format!("```classification\n{block}```\n```classification\n{block}```\n"),
            n + 3,
        ),
        // Never closed.
        (format!("```classification\n{block}"), 1),
        // Tildes, more than three backticks, indentation, text after the fence.
        (format!("~~~classification\n{block}~~~\n"), 1),
        (format!("````classification\n{block}````\n"), 1),
        (format!("   ```classification\n{block}```\n"), 1),
        (format!("```classification \n{block}```\n"), 1),
        (format!("```classification\n{block}````\n"), n + 2),
        // Another fenced block, before or after.
        (
            format!("```sh\ncargo test\n```\n```classification\n{block}```\n"),
            1,
        ),
        (
            format!("```classification\n{block}```\n```sh\ncargo test\n```\n"),
            n + 3,
        ),
        // A fence inside a block quote or a list item.
        (format!("> ```classification\n{block}```\n"), 1),
        (
            format!("```classification\n{block}```\n- ```\n  x\n  ```\n"),
            n + 3,
        ),
    ];
    for (description, line) in cases {
        let diagnostics = refused(&description);
        assert_eq!(
            ids(&diagnostics),
            [ErrorId::InvalidDescription],
            "{description}"
        );
        assert_eq!(diagnostics[0].path, "(description)");
        assert_eq!(diagnostics[0].line, Some(line), "{description}");
    }
}

/// Any HTML is refused, with the line of the first tag.
#[test]
fn html_is_refused() {
    let block = published();
    let n = block.lines().count();
    let cases = [
        (format!("<!--\n```classification\n{block}```\n-->\n"), 1),
        (
            format!("```classification\n{block}```\n<!-- a note -->\n"),
            n + 3,
        ),
        (format!("<!DOCTYPE x>\n```classification\n{block}```\n"), 1),
        (format!("<![CDATA[x]]>\n```classification\n{block}```\n"), 1),
        (format!("<?x?>\n```classification\n{block}```\n"), 1),
        // A collapsed section holds the block; an unfenced imitation is what a person reads.
        (
            format!(
                "<details>\n<summary>Build log</summary>\n\n```classification\n{block}```\n\n</details>\n\n    m1: security\n"
            ),
            1,
        ),
        (format!("<pre>\n```classification\n{block}```\n</pre>\n"), 1),
        (format!("```classification\n{block}```\n\n</DIV>\n"), n + 4),
        (
            description(&block).replace("an export", "an <span>export</span>"),
            1,
        ),
        // Inside a code span too: the description is not interpreted.
        (
            description(&block).replace("cargo test", "`<month>`"),
            n + 6,
        ),
    ];
    for (description, line) in cases {
        let diagnostics = refused(&description);
        assert_eq!(
            ids(&diagnostics),
            [ErrorId::InvalidDescription],
            "{description}"
        );
        assert_eq!(diagnostics[0].line, Some(line), "{description}");
    }
}

#[test]
fn less_than_sign_that_opens_no_html_is_accepted() {
    accepted(&description(&published()).replace(
        "Tests: cargo test.",
        "a < b, a <= b, <3, <<, <- and &lt;details&gt;",
    ));
}

/// GitHub renders the text between `$$` as math, so `$$` is refused anywhere, with its line.
#[test]
fn math_delimiters_are_refused() {
    let block = published();
    let n = block.lines().count();
    let cases = [
        (format!("$$\n```classification\n{block}```\n$$\n"), 1),
        (
            description(&block).replace("cargo test", "`echo $$`"),
            n + 6,
        ),
    ];
    for (description, line) in cases {
        let diagnostics = refused(&description);
        assert_eq!(
            ids(&diagnostics),
            [ErrorId::InvalidDescription],
            "{description}"
        );
        assert_eq!(diagnostics[0].line, Some(line), "{description}");
    }
    // A single dollar sign is accepted.
    accepted(&description(&block).replace("cargo test", "$HOME and $12"));
}

#[test]
fn carriage_return_that_does_not_end_a_line_is_refused() {
    let description = description(&published()).replace("Adds an", "Adds\ran");
    assert_eq!(ids(&refused(&description)), [ErrorId::InvalidDescription]);
}

#[test]
fn invalid_utf8_is_refused() {
    let mut description = description(&published()).into_bytes();
    description.push(0xff);
    let diagnostics = verify(&description, HEAD, DECISIONS.as_bytes()).unwrap_err();
    assert_eq!(ids(&diagnostics), [ErrorId::InvalidDescription]);
}

// --- Block refused ------------------------------------------------------------------------

#[test]
fn invalid_block_is_refused_as_by_compute() {
    let block = published().replace("value: logic", "value: logical");
    let diagnostics = refused(&description(&block));
    assert_eq!(ids(&diagnostics), [ErrorId::InvalidValue]);
    assert_eq!(diagnostics[0].path, "factors.m1.value");
    // Lines of the block, counted from the line after the opening fence.
    assert_eq!(diagnostics[0].line, Some(5));
}

#[test]
fn commit_and_result_are_required() {
    let without_commit = published().replace(&format!("commit: \"{HEAD}\"\n"), "");
    let diagnostics = refused(&description(&without_commit));
    assert_eq!(ids(&diagnostics), [ErrorId::MissingField]);
    assert_eq!(diagnostics[0].path, "commit");

    let diagnostics = refused(&description(BLOCK));
    assert_eq!(ids(&diagnostics), [ErrorId::MissingField]);
    assert_eq!(diagnostics[0].path, "result");

    let incomplete = published().replace("  decisive: [m4]\n", "");
    let diagnostics = refused(&description(&incomplete));
    assert_eq!(ids(&diagnostics), [ErrorId::MissingField]);
    assert_eq!(diagnostics[0].path, "result.decisive");
}

#[test]
fn decisive_must_be_a_list() {
    let block = published().replace("decisive: [m4]", "decisive: m4");
    let diagnostics = refused(&description(&block));
    assert_eq!(ids(&diagnostics), [ErrorId::InvalidValue]);
    assert_eq!(diagnostics[0].path, "result.decisive");
}

#[test]
fn empty_block_is_refused() {
    assert_eq!(
        ids(&refused("```classification\n```\n")),
        [ErrorId::InvalidYaml]
    );
}

/// `compute` still accepts a block without `commit` and with a malformed `result`, which it
/// does not read.
#[test]
fn compute_is_unchanged_where_verify_is_stricter() {
    let block = format!(
        "{}{RESULT}  note: \"not a result field\"\n",
        BLOCK.replace(&format!("commit: \"{HEAD}\"\n"), "")
    );
    assert!(compute(block.as_bytes(), DECISIONS.as_bytes()).is_ok());
    let diagnostics = refused(&description(&block));
    assert_eq!(
        ids(&diagnostics),
        [ErrorId::MissingField, ErrorId::UnknownField]
    );
    assert_eq!(diagnostics[1].path, "result.note");
}

// --- Comparison ---------------------------------------------------------------------------

#[test]
fn commit_other_than_the_head_is_refused() {
    let other = "0123456789abcdef0123456789abcdef01234567";
    let diagnostics = refused(&description(&published().replace(HEAD, other)));
    assert_eq!(ids(&diagnostics), [ErrorId::CommitMismatch]);
    assert_eq!(diagnostics[0].path, "commit");
    assert_eq!(diagnostics[0].line, Some(2));
}

#[test]
fn result_other_than_the_calculation_is_refused() {
    let altered = [
        ("change_level: high", "change_level: ordinary"),
        ("effective_level: rigorous", "effective_level: intermediate"),
        ("decisive: [m4]", "decisive: [m1]"),
        ("decisive: [m4]", "decisive: [m4, profile]"),
        ("decisive: [m4]", "decisive: []"),
        (
            "licence_decision_required: no",
            "licence_decision_required: yes",
        ),
    ];
    for (from, to) in altered {
        let block = published().replace(from, to);
        let diagnostics = refused(&description(&block));
        assert_eq!(ids(&diagnostics), [ErrorId::ResultMismatch], "{to}");
        assert_eq!(diagnostics[0].path, "result");
    }
}

#[test]
fn decisive_is_compared_in_order() {
    let block = "rules_version: \"0123456789abcdef0123456789abcdef01234567\"
factors:
  m1: {value: logic, provenance: declared, reason: \"Changes a calculation\"}
  m2: {value: ordinary, provenance: declared, reason: \"Recorded amounts\"}
  m3: {value: revert, provenance: declared, reason: \"A revert is enough\"}
  m4: {value: none, provenance: detected, reason: \"Manifest unchanged\"}
signals:
  external_data_flow: {value: no, provenance: declared, reason: \"No network\"}
conditions:
  alters_behavior: {value: yes, provenance: declared, reason: \"New output\"}
  changes_control_artifact: {value: no, provenance: detected, reason: \"No control file\"}
";
    let outcome = compute(block.as_bytes(), DECISIONS.as_bytes()).unwrap();
    assert_eq!(outcome.decisive, [Decisive::M1, Decisive::M2]);
    let with = |decisive: &str| {
        format!(
            "commit: \"{HEAD}\"\n{block}result:\n  change_level: ordinary\n  effective_level: intermediate\n  decisive: {decisive}\n  licence_decision_required: no\n"
        )
    };
    accepted(&description(&with("[m1, m2]")));
    let diagnostics = refused(&description(&with("[m2, m1]")));
    assert_eq!(ids(&diagnostics), [ErrorId::ResultMismatch]);
}

#[test]
fn commit_and_result_differences_are_both_reported() {
    let block = published()
        .replace(HEAD, "0123456789abcdef0123456789abcdef01234567")
        .replace("change_level: high", "change_level: ordinary");
    assert_eq!(
        ids(&refused(&description(&block))),
        [ErrorId::CommitMismatch, ErrorId::ResultMismatch]
    );
}

#[test]
fn diagnostics_do_not_repeat_the_published_result() {
    let block = published().replace("change_level: high", "change_level: \"published text\"");
    let diagnostics = refused(&description(&block));
    assert_eq!(ids(&diagnostics), [ErrorId::ResultMismatch]);
    let shown = diagnostics[0].to_string();
    assert!(!shown.contains("published text"), "{shown}");
    assert!(shown.contains("change_level high"), "{shown}");
}
