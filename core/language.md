# Language convention

Extends §5.4 of the specification (`docs/methodology/specification.md`) to the methodology's own artifacts; where this text and the specification differ, the specification prevails.

1. The methodology's distributed artifacts are written in English: core documents, procedures, templates, the schema reference and tool diagnostics.
2. Identifiers are in English, `snake_case`, stable and language-independent: decisions-file field names, enumerated values, activity, control, practice and error identifiers.
3. Content written for people in a project is in the project's language (§5.4); the validator never checks its language. This covers free text in the decisions file, documentation, comments, specifications and messages for people.
4. Tool diagnostics give a stable identifier and an English technical message. Messages shown to a project's users by project-facing integrations follow §5.4. Localization is not in the first version.
