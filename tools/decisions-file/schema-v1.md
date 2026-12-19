# Decisions file: schema v1

Reference for the decisions file checked by `validate-decisions` (specification §4.4,
issue #24). The specification is normative; this page documents the product (decision O8).
The same schema is encoded as data in `src/schema.rs`, and a test checks that every path,
value and error identifier below matches it.

## Scope

Schema v1 covers the phase-2 decision fields listed under [Fields](#fields). Some elements
are deliberately absent:

- `repository` (platform, plan, visibility): read from the platform, since a copy can diverge.
- Controls with class and status (§4.2, §4.8), the controls of adopted practices included:
  their representation is deferred to issue #29.
- Critical parts (§6.1): only with full mutation testing, phase 5.
- Per-project settings without a stated home: cadence (§5.3), commit and version conventions
  and project language (§5.4), dependency waiting period (§6.3).
- `approved_by` and `approved_on`: approval is the owner's merge of the rules-only PR (§4.4).

The deferred controls representation is required before operational adoption of the decisions
file. Its absence from v1 is a phase-2 implementation boundary, not a decision to omit
adopted, reduced or refused controls from project records.

## Whole-file rules

- One YAML document, encoded in UTF-8, with a mapping at the root.
- Unknown keys are rejected at every level: a misspelled key would otherwise drop a decision
  silently.
- Every required key is present, also when its value is an empty list.
- `null` is never a value, in any spelling: `null`, `Null`, `NULL`, `~`, or a key with no value.
- Strings are non-empty after trimming whitespace.
- Duplicate keys are rejected; a quoted key and the same key unquoted are the same key.
- Design choice: anchors, aliases, merge keys (`<<`) and explicit tags are rejected. The file
  is short and written by hand, and these features can hide overrides.
- Booleans are only `true` and `false`; enumerated values are case-sensitive.

## Lexical rules

Types follow the YAML 1.2 core schema, read conservatively.

- **Encoding.** The file is UTF-8. A byte order mark (U+FEFF) at the very start of the file is
  removed before parsing. A U+FEFF written anywhere else in the file, including a second one at
  the start and one inside a quoted string, is a `syntax_error`. The escape `\uFEFF` in a
  double-quoted string is accepted: it puts the character in the value, and the file itself
  contains no byte order mark.
- **Bidirectional controls.** The embeddings, overrides and isolates U+202A–U+202E and
  U+2066–U+2069 are rejected in every key and value (`bidi_control_not_allowed`): they can make
  text display in an order different from the one the validator reads. The check reads the
  value after parsing, so the escape `\u202E` in a double-quoted string is rejected too. The
  marks U+200E, U+200F and U+061C are allowed.
- **Keys.** Keys are plain or quoted scalars; a mapping or list used as a key is rejected
  (`non_scalar_key`). A quoted key and the same key unquoted are the same key. Only the plain
  key `<<` is a merge key; a quoted `"<<"` is an ordinary, unknown key.
- **Strings.** A quoted (`'…'`, `"…"`) or block (`|`, `>`) scalar is always a string.
- **Plain scalars.** A plain scalar is null (`null`, `Null`, `NULL`, `~`, or empty), a boolean
  (`true`, `false` and their capitalized forms `True`, `TRUE`, `False`, `FALSE`), a number
  (`5`, `-3`, `0o17`, `0x1F`, `5.1`, `1.`, `1e3`, `.inf`, `.nan`), or otherwise a string.
  YAML 1.1-only forms are strings: `yes`, `no`, `on`, `off`, `1_000`, `0b101`.
- **No conversion.** A plain number or boolean is never converted to a string: where a string
  is required, `methodology_version: 5.1` is rejected and `methodology_version: "5.1"` is
  accepted.
- **Booleans.** Only the plain scalars `true` and `false` are accepted where a boolean is
  required: `"true"`, `True` and `no` are rejected.
- **Enumerated values** are compared exactly, case included; a quoted value (`"light"`) is the
  same as the plain one.
- **Dates** are written `YYYY-MM-DD`, quoted or not, with the same result. The date must exist
  in the Gregorian calendar, leap years included; a time, a time zone or another format is
  rejected.
- **`schema_version`** must be exactly the plain scalar `1`. Every other spelling is
  `unsupported_schema_version`, including spellings that YAML reads as the integer 1: `01`,
  `+1`, `0o1`, `0x1`; and also `"1"` and `1.0`. A tagged `!!int 1` is rejected earlier, as
  `tag_not_allowed`.

## Limits

- One YAML document per file.
- Nesting deeper than 32 levels is rejected (`too_deep`). This is an implementation limit
  against resource exhaustion; the schema needs 3 levels.
- Positions are reported as lines only; column numbers are not reported.
- The file size is not limited by the validator.
- YAML comments are not checked, because the parser discards them. A bidirectional control in
  a comment can make the comment text display differently from its bytes; it cannot change
  what the validator reads.

## Fields

"Basis" says where the specification places the element in the decisions file. Paths use
`[]` for the entries of a list.

| Path | Basis | Required | Allowed values | Rules |
| --- | --- | --- | --- | --- |
| `schema_version` | §4.4 | Yes | Exactly the plain scalar `1` (see [Lexical rules](#lexical-rules)) | Checked once the document is structurally valid and before any semantic check. Absent, another value or another type (`"1"`, `1.0`): only `unsupported_schema_version` is reported |
| `rules_version` | §3.6, §4.4 | Yes | Non-empty string | The full commit of this repository at which `classify-change` is built, as decided in phase 3 (§3.6, issue #49). The validator checks neither the format nor the commit |
| `project_factors` | §3.2, §3.6, §4.4 | Yes | Mapping of the three factors | |
| `project_factors.data` | §3.2 (P1) | Yes | Mapping: `value`, `provenance`, `reason` | |
| `project_factors.data.value` | §3.2 | Yes | `none`, `ordinary`, `sensitive` | |
| `project_factors.data.provenance` | §3.6 | Yes | `detected`, `declared`, `unknown` | `unknown` requires `sensitive` (O4) |
| `project_factors.data.reason` | §4.4 | Yes | Non-empty string | |
| `project_factors.exposure` | §3.2 (P2) | Yes | Mapping: `value`, `provenance`, `reason` | |
| `project_factors.exposure.value` | §3.2 | Yes | `local`, `private_network`, `internet` | The specification's "Private network" is written `private_network` |
| `project_factors.exposure.provenance` | §3.6 | Yes | `detected`, `declared`, `unknown` | `unknown` requires `internet` (O4) |
| `project_factors.exposure.reason` | §4.4 | Yes | Non-empty string | |
| `project_factors.impact` | §3.2 (P3) | Yes | Mapping: `value`, `provenance`, `reason` | |
| `project_factors.impact.value` | §3.2 | Yes | `negligible`, `recoverable`, `severe` | |
| `project_factors.impact.provenance` | §3.6 | Yes | `detected`, `declared`, `unknown` | `unknown` requires `severe` (O4) |
| `project_factors.impact.reason` | §4.4 | Yes | Non-empty string | |
| `profile` | §3.2, §3.6, §4.4 | Yes | Mapping | |
| `profile.recommended` | §3.2, §3.6 | Yes | `light`, `intermediate`, `rigorous` | Not recomputed by the validator (O3). `classify-change profile` recomputes it from `project_factors` and refuses a different value (issue #49) |
| `profile.adopted` | §3.2, §4.4 | Yes | `light`, `intermediate`, `rigorous` | |
| `profile.gap_justification` | §3.2, §4.4 | Only when `adopted` is lower than `recommended` | Non-empty string | Design choice: rejected when there is no gap, so that a stale justification cannot remain |
| `permanent_derogations` | §4.4, §6.3 | Yes; `[]` when there are none | List of mappings | At most one entry per activity (design choice) |
| `permanent_derogations[].activity` | §6.3 | Yes | An [activity identifier](#activity-identifiers) | `secret_scanning` is rejected (§4.3, §6.3) |
| `permanent_derogations[].reason` | §4.4 | Yes | Non-empty string | |
| `permanent_derogations[].risk_accepted` | §4.4 | Yes | Non-empty string | |
| `permanent_derogations[].review_when` | §4.4 | Yes | Non-empty string | |
| `adopted_practices` | §2.3, §6.3 | Yes; `[]` when there are none | List of [practice identifiers](#practice-identifiers) | `[]` is valid: no practice is mandatory (§2.3). Each practice at most once. Records adoption only: the practices' controls are not represented (see [Scope](#scope)) |
| `agent_data_policy` | §4.4, §6.3 | Yes | Mapping | |
| `agent_data_policy.allowed_providers` | §6.3 | Yes; may be empty | List of non-empty strings | |
| `agent_data_policy.excluded_paths` | §6.3 | Yes; may be empty | List of non-empty strings | Pattern syntax is not checked: it belongs to the tools that apply the policy |
| `review_conditions` | §3.5, §4.4 | Yes | Mapping | |
| `review_conditions.last_declared_check` | §3.5, §4.4 | Yes | Date `YYYY-MM-DD` | No comparison with the current date (O3) |
| `review_conditions.observable` | Example only (§3.5 describes the two types) | Yes; may be empty | List of non-empty strings | O2 |
| `review_conditions.declared` | Example only (§3.5) | Yes; may be empty | List of non-empty strings | O2 |
| `agent_trailer` | §7.7 | Yes | `true`, `false` | No default: §7.7 "off by default" is satisfied by writing `false` at bootstrap (O2) |
| `methodology_version` | §8.5 (the place is not stated) | Yes | Non-empty string | Format follows B2 (O2) |

Free text (reasons, justifications, list items) is in the project's language and is never
checked beyond being a non-empty string. Field names and enumerated values are English
`snake_case` identifiers (O1).

## Cross-field rules

These rules run on the parts of the file that are well formed. For example, the gap rule is
skipped when `profile.adopted` is not a valid level, because that error is already reported.

- **Profile gap (§3.2).** Levels are ordered `light` < `intermediate` < `rigorous`. When
  `profile.adopted` is lower than `profile.recommended`, `profile.gap_justification` is
  required (`gap_justification_required`); otherwise it is rejected
  (`gap_justification_without_gap`).
- **Unknown provenance (O4).** When a factor's `provenance` is `unknown`, its `value` must be
  the most unfavorable one: `sensitive`, `internet` or `severe`
  (`unknown_provenance_requires_worst_value`). This conservative v1 rule is stricter than the
  general §3.1 wording; partial knowledge supporting a lower value is recorded with
  `declared` provenance and a reason.
- **Permanent derogations (§4.3, §6.3).** `secret_scanning` is never derogable
  (`secret_scanning_not_derogable`); an activity appears in at most one entry
  (`duplicate_derogation`).
- **Adopted practices (§2.3).** A practice appears at most once in `adopted_practices`
  (`duplicate_practice`).

## Activity identifiers

The closed list for `permanent_derogations[].activity`, derived only from the general
guarantees and specific activities of §6.3 (O5). It does not define or replace the practice
catalogue.

- General guarantees: `branch_and_pr`, `main_branch_protection`, `secret_scanning` (never
  derogable), `classification_block`, `described_tests`, `local_tests`, `work_item`,
  `ci_checks`, `test_verification`, `owner_review`, `specification_and_plan`,
  `independent_review`.
- Specific activities: `dependency_verification`, `restoration_test`,
  `irreversibility_confirmation`, `external_flow_sheet`, `control_change_test`,
  `threat_analysis`, `security_checks`.

A permanent refusal of another control, such as SCA notifications or the dependency policy
(§6.3), cannot be recorded in v1: representing it is deferred to issue #29.

## Practice identifiers

The closed list for `adopted_practices`: the identifiers of the practice catalogue,
`core/catalogue.md` (§2.3). A test checks that the catalogue and the validator list the same
identifiers.

`bdd`, `tdd`, `full_mutation_testing`, `domain_driven_design`, `hexagonal_architecture`,
`fitness_function`, `walking_skeleton`, `spike_before_stub`, `immutable_migrations`,
`threat_modeling`, `agent_isolation`, `sbom`, `dast`.

No practice is mandatory (§2.3): `adopted_practices: []` is valid. The field records which
practices the project has adopted; it does not make their controls enforceable.

## Validator

    validate-decisions <decisions-file>

- Exit status `0`: valid, nothing printed. `1`: invalid, including an unsupported schema
  version; one line per violation on standard output. `2`: usage or read error (no argument,
  more than one, a path that does not exist or cannot be read, a directory), on standard error.
- Line format: `<id> at <path> (line <n>): <message>`. The whole document is shown as
  `(document)`. The identifier and path are stable; the English message is not.
- Escaping (issue #26): the path and the message are written with Rust's `str::escape_debug`,
  so a violation is always one line and an invisible character in a key or value shows.
  Escaped: control characters, every whitespace character other than the space (U+0020) and
  every format character (category Cf), such as U+00AD, U+200E, U+200F, U+061C and U+FEFF
  (`\n`, `\u{a0}`, `\u{feff}`). Letters stay readable, accented ones included. `escape_debug`
  also escapes the double quote (`\"`), the apostrophe (`\'`) and the backslash (`\\`), and a
  combining mark at the start of a path. Escaping is a presentation rule: a character is not
  rejected because it is shown escaped. Character categories come from the Unicode tables of
  the Rust standard library the validator is built with; `rust-version` 1.97 is the minimum.
- Order: for each mapping, unknown keys in file order, then fields in the order of the table
  above; then the cross-field rules. The same input always gives the same output.
- Stages: the first stage that fails is the only one reported. Syntax and structural errors,
  duplicate keys included, take precedence over `schema_version`: the version is checked once
  the document is structurally valid, and before any semantic check.
  1. Encoding, byte order mark, YAML syntax, number of documents, depth: the first such error
     is reported alone.
  2. Root not a mapping, anchors, aliases, tags, merge keys, duplicate and non-scalar keys,
     bidirectional controls: all reported together.
  3. `schema_version`: reported alone when absent or unsupported, whatever semantic defects the
     file also has.
  4. Fields and cross-field rules (semantic checks): all violations.
- No option relaxes the checks and there is no warning-only mode. The validator reads no
  environment variables, uses no network or clock and writes no files.

## Error identifiers

| Identifier | Stage | Meaning |
| --- | --- | --- |
| `invalid_utf8` | 1 | The file is not valid UTF-8 |
| `empty_document` | 1 | No YAML document (empty file, or comments only) |
| `syntax_error` | 1 | YAML syntax error, or a byte order mark other than at the start of the file |
| `multiple_documents` | 1 | More than one YAML document |
| `too_deep` | 1 | Nesting deeper than 32 levels |
| `root_not_mapping` | 2 | The root is not a mapping |
| `non_scalar_key` | 2 | A mapping or list used as a key |
| `duplicate_key` | 2 | A key repeated in the same mapping |
| `anchor_not_allowed` | 2 | An anchor (`&name`) |
| `alias_not_allowed` | 2 | An alias (`*name`) |
| `tag_not_allowed` | 2 | An explicit tag (`!!str`, `!name`) |
| `merge_key_not_allowed` | 2 | A merge key (`<<`) |
| `bidi_control_not_allowed` | 2 | A key or value contains a bidirectional control (U+202A–U+202E, U+2066–U+2069), written raw or as an escape |
| `unsupported_schema_version` | 3 | `schema_version` absent, or not the plain integer `1` |
| `unknown_key` | 4 | A key that the schema does not define at that level |
| `missing_field` | 4 | A required field is absent |
| `null_value` | 4 | A value is null |
| `empty_string` | 4 | A string is empty or whitespace only |
| `wrong_type` | 4 | A value of the wrong type (string for boolean, scalar for list, list for mapping, plain number for string) |
| `invalid_value` | 4 | A value outside its enumeration, including wrong case, or an activity or practice outside its closed list |
| `invalid_date` | 4 | Not a calendar date written `YYYY-MM-DD` |
| `gap_justification_required` | 4 | Adopted profile lower than recommended, without justification |
| `gap_justification_without_gap` | 4 | Justification present without a gap |
| `unknown_provenance_requires_worst_value` | 4 | `provenance: unknown` with a value other than the most unfavorable |
| `secret_scanning_not_derogable` | 4 | A permanent derogation of `secret_scanning` |
| `duplicate_derogation` | 4 | A second permanent derogation of the same activity |
| `duplicate_practice` | 4 | A practice listed more than once in `adopted_practices` |

## Parsing

The file is parsed with `yaml-rust2`, used only as an event parser with default features off.
This crate builds its own tree from the events, iteratively and with the depth limit above,
and resolves scalar types itself. The library's document loader is not used.

## Changes to schema v1 (O6)

Schema v1 may be revised during its initial implementation. Once another merged component
depends on its published structure, incompatible changes require coordinated updates and
explicit compatibility handling; after operational adoption, incompatible changes require a
new `schema_version` and migration guidance (§8.5). Adding a check of the format of
`rules_version` (decided in phase 3, not checked) or of `methodology_version` (B2) follows the
same criterion.

Revisions during the initial implementation, each incompatible with files accepted before it;
`schema_version` stays `1`:

- Issue #30 added the required field `adopted_practices`: a file without it is rejected with
  `missing_field`.
- Issue #26 rejects bidirectional controls in keys and values (`bidi_control_not_allowed`): a
  file that contains one is rejected.
