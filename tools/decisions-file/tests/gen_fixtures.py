"""Generates the derived fixtures of tools/decisions-file/tests/fixtures (issue #24).

Usage, from tools/decisions-file: python3 -I tests/gen_fixtures.py tests/fixtures

A regeneration tool, not part of `cargo test`; standard library only.

Reads the hand-written valid fixtures V1, V2 and V3 from <fixtures-dir>/valid and writes:
- the derived valid fixtures (V6 pair, leading byte order mark, escaped U+FEFF);
- every invalid fixture, each one defect away from V1, V2 or V3.
Every text substitution must match exactly once. Prints the INVALID table for
tests/fixtures.rs on standard output (to be formatted with rustfmt).
"""

import pathlib
import sys

root = pathlib.Path(sys.argv[1])
valid = root / "valid"
invalid = root / "invalid"

V1_SOURCE = (valid / "v1-minimal.yaml").read_text(encoding="utf-8")
# Written with chr(): this source contains no raw byte order mark.
BOM = chr(0xFEFF)
ESCAPE = chr(92) + "uFEFF"  # the six characters of the YAML escape
# Issue #26: bidirectional controls (rejected), marks (allowed), characters shown escaped.
RLO, LRI, PDI = chr(0x202E), chr(0x2066), chr(0x2069)
LRM, RLM, ALM = chr(0x200E), chr(0x200F), chr(0x061C)
NBSP, SHY = chr(0xA0), chr(0xAD)


def body(name):
    """A valid fixture without its leading comment lines."""
    lines = (valid / name).read_text(encoding="utf-8").splitlines(keepends=True)
    while lines and lines[0].startswith("#"):
        lines.pop(0)
    return "".join(lines)


V1, V2, V3 = (
    body("v1-minimal.yaml"),
    body("v2-full.yaml"),
    body("v3-adopted-higher.yaml"),
)


def sub(text, *pairs):
    for old, new in pairs:
        count = text.count(old)
        if count != 1:
            raise SystemExit(f"{old!r} occurs {count} times")
        text = text.replace(old, new)
    return text


def wrap_in_list(text):
    lines = text.splitlines(keepends=True)
    return "".join(["- " + lines[0]] + ["  " + line for line in lines[1:]])


V1_HEADER = V1_SOURCE.splitlines(keepends=True)[0]
DERIVED_VALID = {
    "v6-date-plain.yaml": sub(
        V1_SOURCE,
        (
            V1_HEADER,
            "# V6 (plain): the leap day 2028-02-29 written without quotes; same result as the quoted form. Invented values.\n",
        ),
        ("last_declared_check: 2026-11-30", "last_declared_check: 2028-02-29"),
    ),
    "v6-date-quoted.yaml": sub(
        V1_SOURCE,
        (
            V1_HEADER,
            "# V6 (quoted): the leap day 2028-02-29 written in quotes; same result as the plain form. Invented values.\n",
        ),
        ("last_declared_check: 2026-11-30", 'last_declared_check: "2028-02-29"'),
    ),
    "bom-leading.yaml": BOM
    + sub(
        V1_SOURCE,
        (
            V1_HEADER,
            "# A UTF-8 byte order mark at the start of the file is removed before parsing. Invented values.\n",
        ),
    ),
    "bom-escaped.yaml": sub(
        V1_SOURCE,
        (
            V1_HEADER,
            "# The escape "
            + ESCAPE
            + " in a double-quoted string is accepted: the file contains no byte order mark. Invented values.\n",
        ),
        (
            "reason: No network listener is configured.",
            'reason: "No network list' + ESCAPE + 'ener is configured."',
        ),
    ),
    "bidi-marks.yaml": sub(
        V1_SOURCE,
        (
            V1_HEADER,
            "# The marks U+200E, U+200F and U+061C in free text are accepted; only embeddings, overrides and isolates are rejected. Invented values.\n",
        ),
        (
            "only invented sample records.",
            "only invented" + LRM + " sample" + RLM + " records" + ALM + ".",
        ),
    ),
    "nbsp-soft-hyphen.yaml": sub(
        V1_SOURCE,
        (
            V1_HEADER,
            "# A no-break space (U+00A0) and a soft hyphen (U+00AD) in free text are accepted; diagnostics only show them escaped. Invented values.\n",
        ),
        (
            "No network listener is configured.",
            "No network" + NBSP + "listener is con" + SHY + "figured.",
        ),
    ),
}

DOC = ""  # whole-document path
CASES = [
    # (file, description, content (str or bytes), [(ErrorId, path)])
    (
        "document/empty.yaml",
        "an empty file contains no decisions file",
        b"",
        [("EmptyDocument", DOC)],
    ),
    (
        "document/comments-only.yaml",
        "a file with only comments contains no document",
        "# Only a comment.\n",
        [("EmptyDocument", DOC)],
    ),
    (
        "document/not-utf8.yaml",
        "input that is not UTF-8 is rejected before parsing",
        sub(
            V1,
            ("only invented sample records.", "only invented sample records \udcff."),
        ).encode("utf-8", "surrogateescape"),
        [("InvalidUtf8", DOC)],
    ),
    (
        "document/syntax-error.yaml",
        "an unterminated quoted string is a syntax error, reported alone",
        sub(
            V1,
            (
                "reason: No network listener is configured.",
                'reason: "No network listener is configured.',
            ),
        ),
        [("SyntaxError", DOC)],
    ),
    (
        "document/root-list.yaml",
        "a root that is a list, not a mapping, is rejected",
        wrap_in_list(V1),
        [("RootNotMapping", DOC)],
    ),
    (
        "document/two-documents.yaml",
        "a second document could carry conflicting decisions",
        V1 + "---\n" + V1,
        [("MultipleDocuments", DOC)],
    ),
    (
        "document/duplicate-key-top.yaml",
        "a repeated top-level key would let one value silently override the other",
        sub(
            V1,
            ("agent_trailer: false\n", "agent_trailer: false\nagent_trailer: true\n"),
        ),
        [("DuplicateKey", "agent_trailer")],
    ),
    (
        "document/duplicate-key-nested.yaml",
        "a repeated nested key is rejected like a top-level one",
        sub(V1, ("  adopted: light\n", "  adopted: light\n  adopted: rigorous\n")),
        [("DuplicateKey", "profile.adopted")],
    ),
    (
        "document/duplicate-key-quoted.yaml",
        "a quoted key equal to a plain key is the same key",
        sub(
            V1,
            ("agent_trailer: false\n", 'agent_trailer: false\n"agent_trailer": true\n'),
        ),
        [("DuplicateKey", "agent_trailer")],
    ),
    (
        "document/anchor.yaml",
        "anchors are rejected even when no alias uses them",
        sub(V1, ("reason: The tool stores", "reason: &why The tool stores")),
        [("AnchorNotAllowed", "project_factors.data.reason")],
    ),
    (
        "document/alias.yaml",
        "an alias reuses a value invisibly; anchor and alias are both reported",
        sub(
            V1,
            ("reason: The tool stores", "reason: &why The tool stores"),
            ("reason: No network listener is configured.", "reason: *why"),
        ),
        [
            ("AnchorNotAllowed", "project_factors.data.reason"),
            ("AliasNotAllowed", "project_factors.exposure.reason"),
        ],
    ),
    (
        "document/merge-key.yaml",
        "a merge key could hide an override of a decision",
        sub(V1, ("  recommended: light\n", "  <<: {recommended: light}\n")),
        [("MergeKeyNotAllowed", "profile.<<")],
    ),
    (
        "document/tag-bool.yaml",
        "an explicit tag is rejected, not interpreted",
        sub(V1, ("agent_trailer: false", "agent_trailer: !!bool false")),
        [("TagNotAllowed", "agent_trailer")],
    ),
    (
        "document/tag-str.yaml",
        "a !!str tag cannot turn an unquoted number into accepted text",
        sub(V1, ('methodology_version: "5.0"', "methodology_version: !!str 5.1")),
        [("TagNotAllowed", "methodology_version")],
    ),
    (
        "document/non-scalar-key.yaml",
        "a list used as a mapping key is rejected",
        sub(V1, ("agent_trailer: false\n", "? [agent_trailer]\n: false\n")),
        [("NonScalarKey", DOC)],
    ),
    (
        "document/too-deep.yaml",
        "nesting beyond the depth limit is rejected before it exhausts resources",
        V1 + "notes: " + "[" * 40 + "]" * 40 + "\n",
        [("TooDeep", DOC)],
    ),
    (
        "document/unknown-key-top.yaml",
        "an unknown top-level key is rejected, not ignored",
        V1 + "notes: kept for the example\n",
        [("UnknownKey", "notes")],
    ),
    (
        "document/unknown-key-nested.yaml",
        "a misspelled required key is reported as unknown and the real key as missing",
        sub(V1, ("  adopted: light\n", "  adoptd: light\n")),
        [("UnknownKey", "profile.adoptd"), ("MissingField", "profile.adopted")],
    ),
    (
        "document/anchor-on-mapping.yaml",
        "an anchor on a mapping is rejected like one on a scalar",
        sub(V1, ("profile:\n", "profile: &p\n")),
        [("AnchorNotAllowed", "profile")],
    ),
    (
        "document/tag-on-sequence.yaml",
        "an explicit tag on a list is rejected like one on a scalar",
        sub(V1, ("permanent_derogations: []", "permanent_derogations: !!seq []")),
        [("TagNotAllowed", "permanent_derogations")],
    ),
    (
        "document/newline-in-key.yaml",
        "a key containing a newline is reported, escaped on one output line",
        V1 + '"notes\\nmore": kept for the example\n',
        [("UnknownKey", "notes\\nmore")],
    ),
    (
        "document/bom-in-value.yaml",
        "a byte order mark inside a value is rejected",
        sub(V1, ("only invented sample", "only in" + BOM + "vented sample")),
        [("SyntaxError", DOC)],
    ),
    (
        "document/bom-at-line-start.yaml",
        "a byte order mark at the start of a later line is rejected",
        sub(V1, ("agent_trailer: false", BOM + "agent_trailer: false")),
        [("SyntaxError", DOC)],
    ),
    (
        "document/bom-twice.yaml",
        "only the first of two leading byte order marks is removed",
        BOM + BOM + V1,
        [("SyntaxError", DOC)],
    ),
    (
        "document/bom-in-quoted-value.yaml",
        "a byte order mark inside a quoted value is rejected",
        sub(
            V1,
            (
                "reason: No network listener is configured.",
                'reason: "No network list' + BOM + 'ener is configured."',
            ),
        ),
        [("SyntaxError", DOC)],
    ),
    (
        "document/bidi-in-value.yaml",
        "a right-to-left override in a value is rejected (#26)",
        sub(V1, ("only invented sample", "only in" + RLO + "vented sample")),
        [("BidiControlNotAllowed", "project_factors.data.reason")],
    ),
    (
        "document/bidi-in-key.yaml",
        "isolates make a key look like agent_trailer; rejected (#26)",
        sub(V1, ("agent_trailer: false", LRI + "agent_trailer" + PDI + ": false")),
        [("BidiControlNotAllowed", "\\u{2066}agent_trailer\\u{2069}")],
    ),
    (
        "document/bidi-escaped.yaml",
        "an escaped bidirectional control is rejected too: the check reads the parsed value",
        sub(
            V1,
            (
                "reason: No network listener is configured.",
                'reason: "No network list' + chr(92) + 'u202Eener is configured."',
            ),
        ),
        [("BidiControlNotAllowed", "project_factors.exposure.reason")],
    ),
    (
        "document/bidi-before-version.yaml",
        "a bidirectional control is reported alone, before an unsupported version",
        sub(
            V1,
            ("schema_version: 1", "schema_version: 2"),
            ("only invented sample", "only in" + RLO + "vented sample"),
        ),
        [("BidiControlNotAllowed", "project_factors.data.reason")],
    ),
    (
        "document/nbsp-after-key.yaml",
        "a no-break space after a key makes another key, shown escaped (#26)",
        sub(V1, ("agent_trailer: false", "agent_trailer" + NBSP + ": false")),
        [("UnknownKey", "agent_trailer\\u{a0}"), ("MissingField", "agent_trailer")],
    ),
    (
        "document/nbsp-before-key.yaml",
        "a no-break space before a key makes another key, shown escaped (#26)",
        sub(V1, ("agent_trailer: false", NBSP + "agent_trailer: false")),
        [("UnknownKey", "\\u{a0}agent_trailer"), ("MissingField", "agent_trailer")],
    ),
    (
        "document/soft-hyphen-in-key.yaml",
        "a soft hyphen inside a key makes another key, shown escaped (#26)",
        sub(V1, ("agent_trailer: false", "agent_" + SHY + "trailer: false")),
        [("UnknownKey", "agent_\\u{ad}trailer"), ("MissingField", "agent_trailer")],
    ),
    (
        "version/missing.yaml",
        "a file without schema_version is never read with defaults",
        sub(V1, ("schema_version: 1\n", "")),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/zero.yaml",
        "version 0 is not supported",
        sub(V1, ("schema_version: 1", "schema_version: 0")),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/two.yaml",
        "a future version 2 is not read as version 1",
        sub(V1, ("schema_version: 1", "schema_version: 2")),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/string.yaml",
        'the string "1" is not the integer 1',
        sub(V1, ("schema_version: 1", 'schema_version: "1"')),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/float.yaml",
        "the float 1.0 is not the integer 1",
        sub(V1, ("schema_version: 1", "schema_version: 1.0")),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/leading-zero.yaml",
        "01 is read as 1 by YAML but is not the canonical spelling",
        sub(V1, ("schema_version: 1", "schema_version: 01")),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/plus-sign.yaml",
        "+1 is read as 1 by YAML but is not the canonical spelling",
        sub(V1, ("schema_version: 1", "schema_version: +1")),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/hexadecimal.yaml",
        "0x1 is read as 1 by YAML but is not the canonical spelling",
        sub(V1, ("schema_version: 1", "schema_version: 0x1")),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "version/with-other-defect.yaml",
        "an unsupported version is the only error reported, even with a semantic defect",
        sub(
            V1,
            ("schema_version: 1", "schema_version: 2"),
            ("rules_version: r1-example\n", ""),
        ),
        [("UnsupportedSchemaVersion", "schema_version")],
    ),
    (
        "completeness/missing-rules-version.yaml",
        "a missing required top-level field is reported at its path",
        sub(V1, ("rules_version: r1-example\n", "")),
        [("MissingField", "rules_version")],
    ),
    (
        "completeness/null-explicit.yaml",
        "null is never a value",
        sub(V1, ("rules_version: r1-example", "rules_version: null")),
        [("NullValue", "rules_version")],
    ),
    (
        "completeness/null-tilde.yaml",
        "~ is null too",
        sub(V1, ('methodology_version: "5.0"', "methodology_version: ~")),
        [("NullValue", "methodology_version")],
    ),
    (
        "completeness/null-empty.yaml",
        "a key with no value is null",
        sub(V1, ("reason: No network listener is configured.", "reason:")),
        [("NullValue", "project_factors.exposure.reason")],
    ),
    (
        "completeness/empty-string.yaml",
        "an empty string is not a value",
        sub(V1, ("rules_version: r1-example", 'rules_version: ""')),
        [("EmptyString", "rules_version")],
    ),
    (
        "completeness/whitespace-string.yaml",
        "a whitespace-only string is empty after trimming",
        sub(V1, ("rules_version: r1-example", 'rules_version: "   "')),
        [("EmptyString", "rules_version")],
    ),
    (
        "values/data-outside.yaml",
        "a data value outside the enumeration",
        sub(V1, ("value: ordinary", "value: public")),
        [("InvalidValue", "project_factors.data.value")],
    ),
    (
        "values/exposure-outside.yaml",
        "an exposure value outside the enumeration",
        sub(V1, ("value: local", "value: cloud")),
        [("InvalidValue", "project_factors.exposure.value")],
    ),
    (
        "values/impact-outside.yaml",
        "an impact value outside the enumeration",
        sub(V1, ("value: recoverable", "value: catastrophic")),
        [("InvalidValue", "project_factors.impact.value")],
    ),
    (
        "values/provenance-outside.yaml",
        "a provenance outside the enumeration",
        sub(V1, ("provenance: detected", "provenance: guessed")),
        [("InvalidValue", "project_factors.exposure.provenance")],
    ),
    (
        "values/profile-outside.yaml",
        "a profile level outside the enumeration",
        sub(V1, ("  recommended: light", "  recommended: maximum")),
        [("InvalidValue", "profile.recommended")],
    ),
    (
        "values/wrong-case.yaml",
        "enumerated values are case-sensitive",
        sub(V1, ("  adopted: light", "  adopted: Light")),
        [("InvalidValue", "profile.adopted")],
    ),
    (
        "values/spelling-with-space.yaml",
        "the specification's spelling with a space is not the identifier",
        sub(V1, ("value: local", "value: private network")),
        [("InvalidValue", "project_factors.exposure.value")],
    ),
    (
        "values/bool-as-string.yaml",
        'the string "false" is not a boolean',
        sub(V1, ("agent_trailer: false", 'agent_trailer: "false"')),
        [("WrongType", "agent_trailer")],
    ),
    (
        "values/bool-no.yaml",
        "no is not a boolean (YAML 1.1 reading not applied)",
        sub(V1, ("agent_trailer: false", "agent_trailer: no")),
        [("WrongType", "agent_trailer")],
    ),
    (
        "values/bool-capitalized.yaml",
        "booleans are only true and false",
        sub(V1, ("agent_trailer: false", "agent_trailer: False")),
        [("WrongType", "agent_trailer")],
    ),
    (
        "values/scalar-for-list.yaml",
        "a scalar where a list is required",
        sub(V1, ("  allowed_providers: []", "  allowed_providers: example-provider-a")),
        [("WrongType", "agent_data_policy.allowed_providers")],
    ),
    (
        "values/list-for-mapping.yaml",
        "a list where a mapping is required",
        sub(V1, ("  recommended: light\n  adopted: light\n", "  - light\n  - light\n")),
        [("WrongType", "profile")],
    ),
    (
        "values/number-for-string.yaml",
        "an unquoted number in a string field is rejected, not converted",
        sub(V1, ('methodology_version: "5.0"', "methodology_version: 5.1")),
        [("WrongType", "methodology_version")],
    ),
    (
        "values/date-invalid-day.yaml",
        "February 30 is not a calendar date",
        sub(V1, ("last_declared_check: 2026-11-30", "last_declared_check: 2026-02-30")),
        [("InvalidDate", "review_conditions.last_declared_check")],
    ),
    (
        "values/date-invalid-day-quoted.yaml",
        "the quoted form of an invalid date gives the same result",
        sub(
            V1, ("last_declared_check: 2026-11-30", 'last_declared_check: "2026-02-30"')
        ),
        [("InvalidDate", "review_conditions.last_declared_check")],
    ),
    (
        "values/date-not-leap.yaml",
        "February 29 of a non-leap year is not a calendar date",
        sub(V1, ("last_declared_check: 2026-11-30", "last_declared_check: 2027-02-29")),
        [("InvalidDate", "review_conditions.last_declared_check")],
    ),
    (
        "values/date-with-time.yaml",
        "a timestamp with a time is not a date",
        sub(
            V1,
            (
                "last_declared_check: 2026-11-30",
                "last_declared_check: 2026-11-30T10:00:00",
            ),
        ),
        [("InvalidDate", "review_conditions.last_declared_check")],
    ),
    (
        "values/date-slashes.yaml",
        "a date in another format is rejected",
        sub(V1, ("last_declared_check: 2026-11-30", "last_declared_check: 01/12/2026")),
        [("InvalidDate", "review_conditions.last_declared_check")],
    ),
    (
        "values/practice-outside.yaml",
        "a practice outside the catalogue",
        sub(V2, ("  - threat_modeling\n", "  - pair_programming\n")),
        [("InvalidValue", "adopted_practices[1]")],
    ),
    (
        "values/nbsp-after-value.yaml",
        "a no-break space after an enumerated value makes it invalid, shown escaped (#26)",
        sub(V1, ("  adopted: light", "  adopted: light" + NBSP)),
        [("InvalidValue", "profile.adopted")],
    ),
    (
        "values/practices-not-a-list.yaml",
        "a single practice is still written as a list",
        sub(V1, ("adopted_practices: []", "adopted_practices: tdd")),
        [("WrongType", "adopted_practices")],
    ),
    (
        "values/practice-as-mapping.yaml",
        "a list item that is a mapping is not a practice identifier",
        sub(V2, ("  - tdd\n", "  - tdd: adopted\n")),
        [("WrongType", "adopted_practices[0]")],
    ),
    (
        "cross-field/gap-without-justification.yaml",
        "an adopted profile lower than recommended needs a justification",
        sub(
            V2,
            (
                "  gap_justification: The example team has one maintainer; the gap is reviewed each quarter.\n",
                "",
            ),
        ),
        [("GapJustificationRequired", "profile.gap_justification")],
    ),
    (
        "cross-field/justification-without-gap.yaml",
        "a stale justification without a gap is rejected",
        sub(
            V1,
            (
                "  adopted: light\n",
                "  adopted: light\n  gap_justification: Kept from an earlier review.\n",
            ),
        ),
        [("GapJustificationWithoutGap", "profile.gap_justification")],
    ),
    (
        "cross-field/justification-adopted-higher.yaml",
        "an adopted profile higher than recommended has no gap to justify",
        sub(
            V3,
            (
                "  adopted: rigorous\n",
                "  adopted: rigorous\n  gap_justification: Kept from an earlier review.\n",
            ),
        ),
        [("GapJustificationWithoutGap", "profile.gap_justification")],
    ),
    (
        "cross-field/secret-scanning-derogation.yaml",
        "secret scanning can never be derogated",
        sub(V2, ("activity: restoration_test", "activity: secret_scanning")),
        [("SecretScanningNotDerogable", "permanent_derogations[0].activity")],
    ),
    (
        "cross-field/duplicate-derogation.yaml",
        "at most one derogation per activity",
        sub(V2, ("activity: external_flow_sheet", "activity: restoration_test")),
        [("DuplicateDerogation", "permanent_derogations[1].activity")],
    ),
    (
        "cross-field/duplicate-practice.yaml",
        "a practice is listed at most once",
        sub(V2, ("  - threat_modeling\n", "  - tdd\n")),
        [("DuplicatePractice", "adopted_practices[1]")],
    ),
    (
        "cross-field/derogation-missing-field.yaml",
        "every derogation field is required",
        sub(
            V2,
            (
                "    risk_accepted: A new integration could be added without a flow sheet.\n",
                "",
            ),
        ),
        [("MissingField", "permanent_derogations[1].risk_accepted")],
    ),
    (
        "cross-field/derogation-empty-field.yaml",
        "every derogation field is non-empty",
        sub(
            V2,
            (
                "review_when: A database or persistent volume is added.",
                'review_when: ""',
            ),
        ),
        [("EmptyString", "permanent_derogations[0].review_when")],
    ),
    (
        "cross-field/activity-outside-list.yaml",
        "a derogation names only an activity of the closed list (O5)",
        sub(V2, ("activity: restoration_test", "activity: code_review")),
        [("InvalidValue", "permanent_derogations[0].activity")],
    ),
    (
        "cross-field/unknown-provenance-data.yaml",
        "unknown data provenance requires sensitive (O4)",
        sub(
            V1,
            (
                "    value: ordinary\n    provenance: declared",
                "    value: ordinary\n    provenance: unknown",
            ),
        ),
        [("UnknownProvenanceRequiresWorstValue", "project_factors.data.value")],
    ),
    (
        "cross-field/unknown-provenance-exposure.yaml",
        "unknown exposure provenance requires internet (O4)",
        sub(V1, ("provenance: detected", "provenance: unknown")),
        [("UnknownProvenanceRequiresWorstValue", "project_factors.exposure.value")],
    ),
    (
        "cross-field/unknown-provenance-impact.yaml",
        "unknown impact provenance requires severe (O4)",
        sub(
            V1,
            (
                "    value: recoverable\n    provenance: declared",
                "    value: recoverable\n    provenance: unknown",
            ),
        ),
        [("UnknownProvenanceRequiresWorstValue", "project_factors.impact.value")],
    ),
]

names = [case[0] for case in CASES]
assert len(names) == len(set(names)), "duplicate fixture name"

for name, text in DERIVED_VALID.items():
    (valid / name).write_bytes(text.encode("utf-8"))
for name, why, content, expected in CASES:
    path = invalid / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(content if isinstance(content, bytes) else content.encode("utf-8"))

print("const INVALID: &[Case] = &[")
for name, why, content, expected in CASES:
    pairs = ", ".join(f'({e}, "{p}")' for e, p in expected)
    why_rust = why.replace('"', '\\"')
    print(f'    case("{name}", "{why_rust}", &[{pairs}]),')
print("];")
print(f"// {len(DERIVED_VALID)} derived valid, {len(CASES)} invalid", file=sys.stderr)
