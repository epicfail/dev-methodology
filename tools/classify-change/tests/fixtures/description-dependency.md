A pull request description with invented values: adds an export command with a new dependency.

```classification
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

Tests: `cargo test`.
