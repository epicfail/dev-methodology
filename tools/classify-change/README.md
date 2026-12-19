# classify-change

Change classifier of the methodology. It applies the thresholds of specification §3.2, §3.3
and §3.4, following the roles and the input rules of §3.6: `profile` computes the recommended
profile of a project from its factors, `compute` the level of one change from its factor
values. It was written for step 2 of the field test (`docs/roadmap.md`, "Field test"); phase 3
added `profile`. It is product code that does not yet govern this repository.

The agent proposes the values with their provenance, the owner confirms them, and the
classifier computes. The calculation does not prove that the declared values are true (§3.6).

For step 3 of the field test, `verify` checks the block published in a pull request
description against the head of the pull request and a new calculation (see "Verify").

## Use

    classify-change profile --decisions <file>
    classify-change compute --block <file> --decisions <file>
    classify-change verify --description <file> --head <commit> --decisions <file>

- `--block`: a classification block (format below), without the code fence.
- `--description`: a pull request description that holds the block (rules in "Verify").
- `--head`: the head commit of the pull request, 40 lowercase hexadecimal digits; anything
  else is a usage error.
- `--decisions`: the project's decisions file, schema v1 (`../decisions-file/schema-v1.md`).

| Exit status | Meaning | Output |
| --- | --- | --- |
| 0 | Computed, or verified | On standard output: for `profile`, the recommended profile and its decisive factors; for `compute` and `verify`, the `result` section |
| 1 | Refused | One line per diagnostic on standard error: `<id> at <path> (line <n>): <message>` |
| 2 | Usage or read error | A message on standard error |

The classifier reads no environment variables, uses no network or clock and writes no files.
The same input always gives the same output.

A project installs it at a recorded commit of this repository:

    cargo install --locked --git https://github.com/epicfail/dev-methodology --rev <commit> classify-change

## Rules version

The rules version is the full commit of this repository at which the classifier is built, as
decided in phase 3. The rules table (`src/rules.rs`) is compiled into the binary, so that
commit identifies its content. The project records it in `rules_version` of its decisions file,
and the block repeats it.

`compute` refuses a block whose `rules_version` differs from the decisions file's. It compares
the two texts only: it does not check their format, and the binary does not know its own
commit. That the installed classifier is the recorded one is checked by whoever installs it.
`profile` reads no rules version.

## Profile

`profile` validates the decisions file with the schema v1 validator, computes the recommended
profile from `project_factors` and compares it with `profile.recommended`.

| Rule | Content | Source |
| --- | --- | --- |
| Table | `data` (rows) by `exposure` (columns), the table of §3.2 | §3.2 |
| Impact | `impact` `severe` makes the profile `rigorous`, whatever the table gives. The other values change nothing | §3.2 |
| Unknown | A factor with `unknown` provenance must have the most unfavorable value: `sensitive`, `internet` or `severe`. Otherwise the validator refuses the file: the value is refused, not corrected | §3.6; schema v1, O4; owner decision (issue #49) |
| Decisive factors | `data` and `exposure` when the table sets the profile, then `impact` when it is `severe`. This follows the rule of the change level: the inputs that reach the result | §3.6; owner decision (issue #49) |
| Recorded profile | A `profile.recommended` different from the computed one, in either direction, is refused with `recommended_profile_mismatch`. A project that wants more rigor raises `profile.adopted` | §3.6; owner decision (issue #49) |

Output, for the project factors of the §4.4 example (`ordinary`, `local`, `recoverable`):

    recommended_profile: light
    decisive: [data, exposure]

`compute` and `verify` do not run this check. They read only the adopted profile, which is the
one that enters the effective level (§3.2).

The scenarios are in `tests/profile.rs`. The owner approved their expected results row by row,
each with the sentence of the specification it comes from (issue #49).

## Block

In a pull request description the block is a fenced code block with the info string
`classification`. Example, with invented values:

```yaml
commit: "89abcdef0123456789abcdef0123456789abcdef"
rules_version: "0123456789abcdef0123456789abcdef01234567"
factors:
  m1: {value: logic, provenance: declared, reason: "Adds an export command"}
  m2: {value: ordinary, provenance: declared, reason: "Shows the recorded expenses in a new format"}
  m3: {value: revert, provenance: declared, reason: "Nothing outside the repository changes"}
  m4:
    value: significant
    provenance: detected
    reason: "New direct dependency"
    critical: {sensitive_function: no, executes_code: yes, identity_provenance: no, status: no, licence: no}
signals:
  external_data_flow: {value: no, provenance: declared, reason: "Output goes to the terminal only"}
conditions:
  alters_behavior: {value: yes, provenance: declared, reason: "New command"}
  changes_control_artifact: {value: no, provenance: detected, reason: "No control file in the diff"}
result:
  change_level: high
  effective_level: rigorous
  decisive: [m4]
  licence_decision_required: no
```

| Path | Required | Allowed values |
| --- | --- | --- |
| `commit` | For `compute`, no: a change is first classified before it has a commit. For `verify`, yes | The full commit the block refers to: 40 lowercase hexadecimal digits |
| `rules_version` | Yes | Equal to `rules_version` of the decisions file |
| `factors.m1.value` | Yes | `form`, `logic`, `security`, `unknown` |
| `factors.m2.value` | Yes | `none`, `ordinary`, `sensitive`, `unknown` |
| `factors.m3.value` | Yes | `revert` (reversible by revert), `procedure` (reversible by procedure), `irreversible`, `unknown` |
| `factors.m4.value` | Yes | `none`, `existing` (change to existing dependencies), `significant` (significant introduction or change), `unknown` |
| `factors.m4.critical` | Exactly when `m4` is `significant` | The five groups of §3.3 — `sensitive_function`, `executes_code`, `identity_provenance`, `status`, `licence` — each `yes` (present), `no` or `unknown` |
| `signals.external_data_flow.value` | Yes | `yes`, `no`, `unknown` |
| `conditions.alters_behavior.value` | Yes | `yes`, `no`, `unknown`. Used by the guarantees of §6.3, not by the calculation |
| `conditions.changes_control_artifact.value` | Yes | `yes`, `no`, `unknown` |
| `….provenance` | Yes, for every factor, signal and condition | `detected` or `declared` (§3.7); `unknown` values are always `declared` |
| `….reason` | Yes | Free text |
| `result` | For `compute`, no, and it is not read. For `verify`, yes, with its four fields | The output of `compute` |

- **Missing and unknown (§3.6).** A field that is absent or not filled in (empty, `null`, `~`)
  makes the calculation refused. An `unknown` value counts as the most unfavorable one; an
  `unknown` answer counts as yes.
- **YAML.** The block uses the decisions-file parser and its UTF-8, document and structural
  restrictions: one document, no anchors, aliases, tags, merge keys, duplicate keys or
  bidirectional controls. It does not apply the decisions-file schema's scalar-type checks:
  unquoted YAML numbers and booleans in `rules_version` and `reason` are accepted as scalar
  text. `yes` and `no` are strings.
- **Unknown fields** are refused at every level, so that a misspelled field cannot drop a value.

## Calculation

| Rule | Content | Source |
| --- | --- | --- |
| Factor levels | M1, M2, M3, M4 each give a level, from the table of §3.3 | §3.3 |
| M4 critical characteristics | `significant` is high when a group other than `licence` is `yes` or `unknown`, ordinary otherwise | §3.3 |
| Licence | `licence` `yes` or `unknown`, or `m4` `unknown`, sets `licence_decision_required: yes`. It does not raise the level | §3.3 |
| External data flow | `yes` or `unknown` raises the level to at least ordinary | §3.3 |
| Change level | The highest level among the factors and the signal | §3.3 |
| Effective level | The higher of the adopted profile (`profile.adopted`) and the change level, as in the table of §3.4 | §3.4 |
| Decisive factors | The factors, and the signal when present, that reach the change level, if the change level sets the effective level; then `profile`, if the adopted profile sets it | §3.6 |
| Control artifacts | `changes_control_artifact` `yes` or `unknown` with `m1` `form` or `logic` is refused: such a change is always M1 = security | §3.6 |

Diagnostic identifiers: `invalid_decisions_file`, `invalid_yaml`, `missing_field`,
`unknown_field`, `invalid_value`, `unknown_requires_declared`, `critical_not_allowed`,
`control_artifact_requires_security`, `rules_version_mismatch`; for `verify` also
`missing_block`, `invalid_description`, `commit_mismatch`, `result_mismatch`. `profile` uses
`invalid_decisions_file` and `recommended_profile_mismatch`.

## Verify

`verify` extracts the block from the description, reads it as `compute` does with `commit` and
`result` required, computes the result and compares. It accepts the description only when all
of the following hold.

**Extraction.** What `verify` extracts must be what a person reads in the rendered
description. The description is refused rather than interpreted:

| Rule | Refused with |
| --- | --- |
| The description is UTF-8 text. A carriage return is accepted only before a line feed | `invalid_description` |
| It contains no HTML: no `<` followed by an ASCII letter, `/`, `!` or `?`, anywhere, code spans included. These start every HTML tag of CommonMark: open and closing tags, comments, declarations, CDATA sections and processing instructions. HTML can hide text, as a comment does, or collapse it, as `<details>` does | `invalid_description`, at the line of the first one |
| At least one line contains ```` ``` ```` or `~~~` | `missing_block` when none does |
| Exactly two lines contain ```` ``` ```` or `~~~`, anywhere in the line: the first is exactly ```` ```classification ```` and the second exactly ```` ``` ````. The block is the text between them | `invalid_description`, at the first line out of place |

So a second block, a block never closed, a fence with tildes, with more than three backticks,
indented, with text after the info string, inside a quote or a list item, and any other fenced
code block in the description, are all refused. So is a placeholder such as `<commit>`, even in
a code span: write it otherwise, for example `COMMIT`. So is `$$` anywhere, with its line, which
GitHub uses to delimit math. This is an extra defence: on 2026-12-07, in the preview of a GitHub
comment, a fenced code block between two `$$` lines, between two `$` lines, and between
`` $` `` and `` `$ `` showed as code, with the dollar signs as text. That was a comment preview,
not a published pull request description. Text around the block is not read.

**Comparison.**

- `commit` must be equal to `--head` (`commit_mismatch`).
- `result` must have its four fields, with the values of the calculation (`result_mismatch`).
  Values are compared, not text: quoting and flow or block style do not matter. `decisive` is
  a list compared in order, the order of the output of `compute`. The diagnostic shows the
  computed values only, not the published ones.
- Both differences are reported when both are present.

**Line numbers.** For `missing_block` and `invalid_description` they are lines of the
description. For every other diagnostic they are lines of the block, the first being the line
after the opening fence.

**Limits.**

- Text that imitates a block without a fence, such as an indented code block, is not detected.
  A person sees it next to the block and may read it as the block; `verify` ignores it.
- `verify` checks one description at one moment. Re-running it when the description or the
  head changes belongs to the workflow that calls it (step 3 of the field test), not to the
  classifier. On GitHub Free that result is advisory, not binding, on both repository types
  (specification v5.3, §3.6 and §6.4).

## Not covered

- The presumptive indicators of "severe" (§3.2): `impact` is declared, not recomputed (§3.6).
- Automatic detection of factors and critical characteristics from the diff: every value is
  declared, with its provenance.
- Derogations, and the guarantees and activities of §6.3 that follow from the level. They are
  not computed in phase 3, by decision of the owner (issue #49).
- Review conditions (§3.5), the order of pull requests when the profile changes (§4.6), and
  the owner's confirmation, which the block does not record.
- Running on pull requests, and running `profile` automatically. `verify` checks a description
  it is given; nothing in this classifier stops a pull request whose block was altered. The
  check of step 3 of the field test runs `verify` and is advisory (see "Limits" above); hooks,
  CI and the gate are phase 4.
- The scenarios of §8.2 that belong to phase 4 (a private repository without merge blocking, a
  decisions file changed together with code), and the scenario of this repository itself,
  deferred to phase 6.
- Linux only.
