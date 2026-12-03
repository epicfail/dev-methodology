# Phase 2 core independence check

| Field | Value |
|---|---|
| Work item | Issue #30, decisions C4 and C5 |
| Reference | `docs/roadmap.md`, exit criterion of phase 2; `docs/methodology/specification.md`, v5.1, §2.1–§2.3 |
| Scope | `core/**` on `main` at `3f37871`: `README.md`, `principles.md`, `catalogue.md`, `language.md` |
| Tools | GNU grep 3.12 |
| Date | 2026-12-03 |
| Normative status | Non-normative |

## Question

The exit criterion of phase 2 has two parts. This record covers "no reference to specific languages or tools in the core". The other part, "the validator rejects invalid files", is shown by PR #25 and kept by the tests of PR #32.

## Method

- The core is `core/**` (C4).
- Names are matched as whole words, in two lists:
  - `CI`, case-insensitive. Some of its names are also English words (`rust`, `cargo`, `ruby`, `azure`): any such word in the core is reported and reviewed, so the list errs towards false matches, not misses.
  - `CS`, case-sensitive, for names that in lower case are common English words or single letters (`Go`, `Swift`, `Cursor`, `React`, `C`, `R`, …): only the proper form is matched.
- The lists include the programming languages, agents and models, model providers, platforms, scanners and other tools named in §6.3 and §7, and the upstream tools found in the inventory by a search for known names. Left out: `specify` (the spec-kit command, also an ordinary verb; `spec-kit` is listed), `node` (an ordinary word; `node.js` and `nodejs` are listed), `json` (a data format), and the open file formats of §7 (`AGENTS.md`, `SKILL.md`).
- Allowed names (C4): the techniques that §2.3 already cites, such as Gherkin and STRIDE. Other names that the core files use, justified in PR #31:
  - `ADRs` (P9, verbatim): a kind of decision record, not a tool.
  - "pull request" and "PR" (P12 and the catalogue, verbatim): the integration of a change, as the specification names it throughout.
  - English and `snake_case` (language convention): a natural language and a naming style.

The lists, as published in PR #31:

```sh
CI='rust|python|java|javascript|typescript|kotlin|ruby|php|scala|haskell|perl|lua|zig|elixir|erlang|clojure|golang|node\.js|nodejs|bash|zsh|powershell|claude|codex|copilot|gemini|aider|windsurf|cline|chatgpt|gpt|llama|anthropic|openai|google|mistral|deepseek|ollama|qwen|github|gitlab|bitbucket|gitea|forgejo|azure|vscode|vs code|linux|macos|git|gitleaks|osv-scanner|trivy|dependency-track|dependabot|sonarqube|semgrep|checkov|syft|cyclonedx|bmad|spec-kit|ponytail|superpowers|graphify|penpot|cargo|clippy|rustfmt|npm|npx|docker|playwright'
CS='Go|Swift|Dart|Julia|Crystal|R|C|C\+\+|C#|F#|Cursor|Zed|Opus|Sonnet|Haiku|ZAP|React|Windows'
```

## Command and outcome on `main`

Run from the repository root. The check passes when both searches find nothing (exit status 1).

```sh
grep -rniwE "$CI" core/; echo "exit $?"
grep -rnwE "$CS" core/; echo "exit $?"
```

Outcome at `3f37871`:

```
exit 1
exit 1
```

## Negative test

A temporary copy of a core file with one added line that names a platform and a language:

```sh
( t=$(mktemp -d) && cp core/principles.md "$t"/ && cd "$t" &&
  printf 'Push to GitHub, then build with Go.\n' >> principles.md &&
  { grep -rniwE "$CI" .; echo "exit $?"; grep -rnwE "$CS" .; echo "exit $?"; } )
```

Outcome:

```
./principles.md:20:Push to GitHub, then build with Go.
exit 0
./principles.md:20:Push to GitHub, then build with Go.
exit 0
```

## Review of the content

The search does not replace reading the content. As recorded in the [verification record on PR #31](https://github.com/epicfail/dev-methodology/pull/31#issuecomment-7386700371), commit `057ccb6` of PR #31 was verified in a separate environment and reviewed by a second model against this criterion. The review asked for one correction, made in `5c18b43`; the separate environment checked that it is the only change from `057ccb6`. `core/` has not changed since the merge of PR #31 (`eaf0301`).

## Limits

- A denylist cannot prove absence: a name outside the lists is not found. The review of the content completes the check.
- The check is a documented local search (C5): there is no CI yet, so it runs only when someone runs it.
