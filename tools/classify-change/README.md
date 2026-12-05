# classify-change

Minimal change classifier for step 2 of the field test (`docs/roadmap.md`, "Field test"). It
applies the thresholds of specification §3.3 and §3.4 to the factor values of one change,
following the roles and the input rules of §3.6. It does not meet the exit criterion of phase
3, and it is product code that does not yet govern this repository.

The agent proposes the values with their provenance, the owner confirms them, and the
classifier computes. The calculation does not prove that the declared values are true (§3.6).

## Use

    classify-change compute --block <file> --decisions <file>

- `--block`: a classification block (format below), without the code fence.
- `--decisions`: the project's decisions file, schema v1 (`../decisions-file/schema-v1.md`).

| Exit status | Meaning | Output |
| --- | --- | --- |
| 0 | Computed | The `result` section on standard output |
| 1 | Refused | One line per diagnostic on standard error: `<id> at <path> (line <n>): <message>` |
| 2 | Usage or read error | A message on standard error |

The classifier reads no environment variables, uses no network or clock and writes no files.
The same input always gives the same output.

A project installs it at a recorded commit of this repository:

    cargo install --locked --git https://github.com/epicfail/dev-methodology --rev <commit> classify-change

## Rules version

For the field test, the rules version is the full commit of this repository at which the
classifier is built. The rules table (`src/rules.rs`) is compiled into the binary, so that
commit identifies its content. The project records it in `rules_version` of its decisions file,
and the block repeats it. The format of `rules_version` in general is decided in phase 3
(`../decisions-file/schema-v1.md`).

`compute` refuses a block whose `rules_version` differs from the decisions file's. It compares
the two texts only: it does not check their format, and the binary does not know its own
commit. That the installed classifier is the recorded one is checked by whoever installs it.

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
| `commit` | No: a change is first classified before it has a commit | The full commit the block refers to: 40 lowercase hexadecimal digits |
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
| `result` | No | The output of `compute`. It is not read |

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
`control_artifact_requires_security`, `rules_version_mismatch`.

## Not covered

- The recommended profile from P1–P3 (§3.2): only the adopted profile is read.
- Automatic detection of factors and critical characteristics from the diff: every value is
  declared, with its provenance.
- Derogations, and the guarantees and activities of §6.3 that follow from the level.
- Review conditions (§3.5), the order of pull requests when the profile changes (§4.6), and
  the owner's confirmation, which the block does not record.
- Reading the block from a pull request, checking that `commit` is the pull request's latest
  commit, and comparing the published `result` with a new calculation. Nothing in this
  classifier stops a pull request whose block was altered: the binding gate is phase 4.
- The full scenario suite of phase 3. Linux only.
