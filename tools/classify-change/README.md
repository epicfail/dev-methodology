# classify-change

Change classifier of the methodology. It applies the thresholds of specification §3.2, §3.3
and §3.4, following the roles and the input rules of §3.6: `profile` computes the recommended
profile of a project from its factors, `compute` the level of one change from its factor
values, and the general guarantees and specific activities that §6.3 requires for that change.
It was written for step 2 of the field test (`docs/roadmap.md`, "Field test"); phase 3 added
`profile`, and phase 4 the activities of §6.3. It is product code that does not yet govern this
repository.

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
| 0 | Computed, or verified | On standard output: for `profile`, the recommended profile and its decisive factors; for `compute` and `verify`, the `result` section, then the `activities` section (see "Activities"), which the block does not hold |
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

`compute` and `verify` do not run this check. Of the two profiles they read only the adopted
one, which is the one that enters the effective level (§3.2).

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
| `conditions.alters_behavior.value` | Yes | `yes`, `no`, `unknown`. Used by the activities of §6.3 (see "Activities"), not by the levels |
| `conditions.changes_control_artifact.value` | Yes | `yes`, `no`, `unknown`. Used by the activities of §6.3 |
| `….provenance` | Yes, for every factor, signal and condition | `detected` or `declared` (§3.7); `unknown` values are always `declared` |
| `….reason` | Yes | Free text |
| `result` | For `compute`, no, and it is not read. For `verify`, yes, with its four fields | The `result` section of the output of `compute`, without the `activities` section |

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
| Behavior change | `alters_behavior` `yes` or `unknown` with `m1` `form` is refused: form is "without effects on behavior" and changes "neither the program's behavior, the execution or effectiveness of tests, nor a control". Whoever does not know whether a change alters behavior declares `m1` `unknown`, or `logic` | §3.3; owner decision I-6 (issue #54) |

Diagnostic identifiers: `invalid_decisions_file`, `invalid_yaml`, `missing_field`,
`unknown_field`, `invalid_value`, `unknown_requires_declared`, `critical_not_allowed`,
`control_artifact_requires_security`, `behavior_change_excludes_form`,
`rules_version_mismatch`; for `verify` also `missing_block`, `invalid_description`,
`commit_mismatch`, `result_mismatch`. `profile` uses `invalid_decisions_file` and
`recommended_profile_mismatch`.

## Activities

After the `result` section, `compute` and `verify` print the general guarantees and specific
activities that §6.3 requires for the change, with the identifiers of the decisions file
(`../decisions-file/schema-v1.md`, "Activity identifiers"), in the order of that list. For the
block of "Block" above:

```yaml
activities:
  required: [branch_and_pr, main_branch_protection, secret_scanning, classification_block, described_tests, local_tests, work_item, ci_checks, test_verification, owner_review, specification_and_plan, independent_review, dependency_verification]
  derogated: []
```

- `required`: the general guarantees that apply and the specific activities that are pertinent
  at the effective level, without those with a permanent derogation.
- `derogated`: those that apply or are pertinent and have an entry in `permanent_derogations`
  of the decisions file. A permanent derogation of an activity that does not apply to the
  change is not listed: a choice of the owner, not a rule of the specification (scenario D2,
  issue #54). The decisions file is read as decision I-3 sets.
- The section is not part of the block: `verify` compares only `result`, and a block that
  holds an `activities` section is refused with `unknown_field`. The lists follow from the
  inputs of the block, the effective level and the decisions file, so a new calculation gives
  them again.
- `result.decisive` does not change: it names the inputs of the levels. The inputs of each
  entry of the lists are in the tables below (owner decision I-2, issue #54).

"From level" is the lowest effective level at which the entry applies; "All" in §6.3 is
`light`. An `unknown` value counts as the most unfavorable one (§3.6).

| General guarantee | From level | Condition | Source |
| --- | --- | --- | --- |
| `branch_and_pr`, `main_branch_protection`, `secret_scanning`, `classification_block`, `local_tests` | `light` | — | §6.3 |
| `described_tests` | `light` | `alters_behavior` `yes` or `unknown` | §6.3 |
| `work_item`, `ci_checks`, `owner_review` | `intermediate` | — | §6.3 |
| `test_verification` | `intermediate` | `alters_behavior` `yes` or `unknown` | §6.3 |
| `specification_and_plan`, `independent_review` | `rigorous` | — | §6.3 |

| Specific activity | From level | Pertinent when | Source |
| --- | --- | --- | --- |
| `dependency_verification` | `light` | `m4` `significant` or `unknown` | §6.3 |
| `restoration_test` | `light` | `m3` `procedure` | §6.3 |
| `irreversibility_confirmation` | `light` | `m3` `irreversible` or `unknown`: an unknown reversibility counts as irreversible, not as reversible by procedure | §6.3, §3.1; owner decision I-5 (issue #54) |
| `external_flow_sheet` | `light` | `external_data_flow` `yes` or `unknown` | §6.3 |
| `control_change_test` | `light` | `changes_control_artifact` `yes` or `unknown` | §6.3 |
| `threat_analysis` | `rigorous` | `m1` `security` or `unknown`, `m2` `sensitive` or `unknown`, or `external_data_flow` `yes` or `unknown` | §6.3 |
| `security_checks` | `intermediate` | `m1` `security` or `unknown`, or `m2` `sensitive` or `unknown` | §6.3 |

Consequences of these rules, not choices of the classifier:

- A change to a control artifact is always M1 = security (§3.6), so its level is rigorous and
  `threat_analysis` and `security_checks` are pertinent too.
- The criteria of `security_checks` always give the high level, so its "From level" never
  decides.
- `compute` never gives `described_tests` at `light`: a change that alters behavior, or may
  alter it, is not `form` (see "Calculation"), so its effective level is at least
  `intermediate`. The rules table still holds the row of §6.3.

The lists say what §6.3 requires, not what was done, nor whether the platform can enforce it.
See "Not covered".

The scenarios are in `tests/activities.rs`. The owner approved their expected results on
2026-12-20, each with the sentence of the specification it comes from (plan of block I,
issue #54).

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
- Whether the guarantees and activities of §6.3 were carried out: automated checks belong to
  the gate, tests in CI, test verification and the checks of the tech package to phase 5,
  process activities to the owner. Proportion ("for a typo, one sentence in the work item") and
  the "not verifiable" outcome of §6.1 are not computed either.
- Whether a protection is available or blocking on the platform. Visibility and plan "change
  which protections can be enabled, not the risk" (§3.1): the control summary states it
  (§6.4).
- Single derogations, the required decisions (irreversible change, licence, external flow)
  and the record of non-pertinence. The classifier determines from the confirmed factors which
  activities are not pertinent, but does not record the reason and the confirmation of
  non-pertinence that §6.3 requires for each activity; that record stays outside the
  calculation. An activity derogated for one pull request only stays in `required` (owner
  decision I-4, issue #54). `licence_decision_required` stays in `result`.
- Whether a file is a control artifact: `changes_control_artifact` is declared.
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
