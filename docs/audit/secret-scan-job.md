# Secret-scanning job: tests of the control

| Field | Value |
|---|---|
| Work item | Issue #54, block E: the push-triggered advisory secret-scanning job (§6.4, step 3), decisions 9 and 10; issue #36, files and platform behavior that change or skip a check |
| Control under test | `controls/workflows/secret-scan.yml`. The local tests ran on a file that differs from it only in the header comment; the tests on GitHub on a file that also differs in the workflow name and the job id. The parsed YAML is otherwise equal |
| Test repository | `epicfail/dm-scratch-secret-scan`: throwaway, private, owned by a personal account on GitHub Free, invented values only. The owner deletes it after the merge of this record |
| Reference | `docs/methodology/specification.md`, v5.5, §4.6, §6.3, §6.4; `docs/audit/skip-markers.md`, "Verification for phase 4" |
| Tools | gitleaks 8.30.1, release archive `linux_x64` checked with SHA-256 at every install. git 2.56.1, locally (isolated from the user's configuration) and on the runner. GitHub-hosted runner `ubuntu-latest`, image `ubuntu-26.04`. The owner pushed with git; the agent read runs, jobs and logs through the REST API only |
| Date | 2026-12-20 (times in UTC) |
| Outcome | All 13 push steps on GitHub gave the expected outcome. The job found the test credential in intermediate, skipped and tagged commits on GitHub, and in merge commits in the local tests. Scanner configuration, ignore and attribute files in the pushed content and `gitleaks:allow` comments did not change its result, while a replica of the pilot's scan was bypassed by the first three, by `.gitattributes` at the root and by two of its variants. The limits of §6.4 showed as expected: a branch can remove or empty its own job, a skip marker or more than three tags start no run, and a force push can leave a pushed commit never scanned |
| Normative status | Non-normative |

The record states what happened in the local tests and on the test repository on that date. A result is valid for those conditions only. The test repository is private: what it shows about public repositories is inference, since the job has no step that depends on the visibility.

## Question

- Does the job cover the history reachable from the pushed commit, intermediate commits and merges included, and does it stay red when the coverage is incomplete (§6.4, "Scan coverage")?
- Do files of the pushed content change the scan (decision 10)? A file whose effect the job neutralizes is not a control artifact for it, except `.gitattributes`, which is one in every case (§4.6).
- Which AI credential formats does it recognize (decision 9)?
- Which declared limits show up on GitHub?

## What was tested

**The job** (`on: push`, `contents: read`, no action, no checkout):

1. installs gitleaks 8.30.1 from the release and checks its SHA-256 before it fetches anything of the push;
2. fetches the pushed commit with its full history into an empty repository, without checking out files. It fails with "coverage incomplete" if the history is shallow or the pushed SHA is not a commit;
3. scans with `--log-opts="--full-history --diff-merges=first-parent --text <commit>"` and `--ignore-gitleaks-allow`, from an empty directory, with `GITLEAKS_CONFIG` and `GITLEAKS_CONFIG_TOML` unset and a configuration written by the step: the default one plus two extra rules. It fails with "coverage incomplete" if git cannot read the history or gitleaks logs an incomplete scan.

Choices made by the owner on the plan of this block:

- `gitleaks:allow` is neutralized with `--ignore-gitleaks-allow`, so it is no longer a declared limit;
- `--text` is in the job, chosen after the comparison on GitHub (G2);
- two extra rules, for OpenRouter and xAI, each derived from the format the provider documents, with the source in a comment and a note to remove the rule when gitleaks adds its own;
- a provider that gives only a placeholder example does not document its format;
- the exclusion of the upstream history in forks is deferred to phase 6, with the first fork.

**Workflows on the test repository**, all on `push`:

- `secret-scan-text`: the control under test;
- `secret-scan`: the same job without `--text`, for the comparison of G2;
- `pilot-scan`: a replica of the pilot's scan (checkout, then `gitleaks git .`) without the pilot's refusal step, for comparison only.

**Credentials.** Invented values, generated at run time and never written into this repository. On GitHub only one format was used, the Linear API key, which has a dedicated default rule. Every output was read in redacted form; no evidence contains a value in clear.

## Local tests

Run on `controls/workflows/secret-scan.yml` as first committed, which differs from the current file only in the header comment, with the release binary. Fixtures in temporary repositories; each fixture with content also carried a control credential in a known commit, as positive evidence that the history was read.

| Test | What it shows | Outcome |
|---|---|---|
| L1 | Credential added and removed in intermediate commits: found. Clean history with an empty commit, a commit of only deletions and a clean merge: green. Red with a shallow history, a missing commit, a pushed SHA that is a blob, and a missing object in the history. In that last case gitleaks alone exits 0 with no finding, a false green; the job is red because the git command it runs before the scan fails, and without that command the error lines in the gitleaks log make it red. `GITLEAKS_CONFIG` and `GITLEAKS_CONFIG_TOML` pointing to a configuration without rules bypass the pilot's invocation and not the job. An annotated tag object as the pushed SHA is resolved to its commit | 17 rows as expected |
| L2 | Neutralization, with one factor changed at a time. `.gitleaks.toml` (three variants), `.gitleaksignore` (at the root and in a subdirectory), `.gitattributes` (`-diff`, `binary`, a diff driver, `working-tree-encoding`, `eol`, a filter, a nested file), a NUL byte, UTF-16 text, `gitleaks:allow`, `rust-toolchain.toml` with a fake toolchain | 89 rows as expected, 32 recorded without an expectation. UTF-16 text is not scanned |
| L2b | `--text` with real binary content before the credentials in the log stream: the parser does not stop and all three credentials are found | As expected |
| L3 | History: clean merge of a branch with the credential, credential introduced only in a conflict resolution, credential introduced only in a merge commit, type change from symbolic link to file. Each finding is attributed to the expected commit | As expected for the job. Two rows of the discarded `--cc` variant differ from the expectation: gitleaks does not read combined diffs |
| L5 | Global allowlist of the default configuration: a credential under `node_modules/`, `vendor/`, in a `.pdf`, `go.sum`, `package-lock.json`, a path containing `gitleaks.toml` and a `.refactorlog` file is not reported | As expected: a declared limit |
| L6 | AI credential formats (next section) | As expected |
| L7 | The two extra rules. A valid key alone in the history makes the job red, and green without the rules. Keys in Markdown, code and JSON are found. Near misses (63 or 65 hexadecimal characters, uppercase hexadecimal, `sk-or-v2-`, 79 or 81 characters, `xai_`) are not matched. A configuration with an invalid regex makes the job red (gitleaks panics with exit 2) | As expected |

The whole workflow, install step included, was also run locally with its YAML parsed as the runner reads it, on four refs of the test repository: green on `main`, red on `g1-history`, `g2-toml` and `g2-binary`, as expected. The fetch with the token cannot run locally; step 1 on GitHub showed it.

## AI credential formats (decision 9)

Three invented values per format, each checked as well formed: it matches the source's shape, reaches the entropy of the rule, and falls in no allowlist. Contexts: (a) a bare token in Markdown, (b) an assignment in code with a neutral name, (c) a `.env` file with the provider's conventional variable name, (d) JSON with a neutral key. For a format with a distinctive prefix every context counts; without one only (c) counts.

| Outcome | Formats |
|---|---|
| Found by a provider rule in every relevant context | OpenRouter API key and xAI API key (extra rules); Google Gemini API key (default rule) |
| Specificity limit: found only by a rule that is not the provider's | Mistral API key, which has no distinctive prefix |
| Format not documented by the provider | OpenAI admin, service account, project and legacy keys; Anthropic API, Console admin and Enterprise admin keys; Perplexity; Gemini auth key; Hugging Face user and organization tokens; Groq; DeepSeek; Cohere; Azure OpenAI; AWS Bedrock long-term and short-term keys |

"Format not documented" is a classification rule of the owner, not a statement of coverage. Its tested shapes come from placeholders, prefixes, non-official sources, memory or gitleaks's own rule, and a gitleaks rule is never independent evidence of the format a provider issues. With those shapes, OpenAI admin and Anthropic Enterprise admin keys were found in no context; Perplexity and Groq keys only in (c), by a rule that is not the provider's.

## Tests on GitHub

The owner pushed one step at a time; the agent read every run after each step and judged only when all runs were completed. Short SHAs refer to the test repository.

| Step | Case | Push | Observed | Outcome |
|---|---|---|---|---|
| 1 | Gate of the sequence | `main` | Three green runs. The authenticated fetch works on a private repository; installs checked | As expected |
| 2 | G1 | Branch with the credential in an intermediate commit, removed at the tip | Three red runs; finding on the intermediate commit; history not shallow | As expected |
| 3 | G4 | New branch on an existing commit that contains the credential | The runs started; three red | Recorded |
| 4 | G2 | Seven branches in one push, one per neutralization case | 21 runs; see the next table | As expected |
| 5 | G3, first half | Branch on a commit with the credential and `[skip ci]` | No run | As expected (limit) |
| 6 | G3, second half | A clean commit on top | Three red runs; finding on the skipped commit | As expected |
| 7 | G5, first half | Branch on another commit with the credential and `[skip ci]` | No run | As expected |
| 8 | G5, second half | Force push of a clean commit that does not descend from it | Three green runs. The replaced commit was never scanned; one API read right after showed it still readable by its SHA | As expected (limit) |
| 9 | G6, tags | A lightweight and an annotated tag on the commit with the credential | Six red runs. For the annotated tag the runner received the commit SHA, not the tag object | As expected |
| 10 | G6, branches | Two clean branches in one push | One event per branch, six green runs | As expected |
| 11 | G6, more than three tags | Four tags in one push, on `main`, already scanned | The tags reached GitHub; no run | As expected (limit) |
| 12 | G7 | A branch that deletes both jobs, and a branch that replaces their scan step with a step that always passes, both with the credential | Deleted: no run of either job. Replaced: both green, gitleaks never ran. `pilot-scan` red on both | As expected (limit) |
| 13 | G8 | Deletion of a branch | No run | Recorded |

For each "no run" the agent waited more than two minutes and read the list of runs again.

**Neutralization on the runner (G2).**

| Branch | `secret-scan-text` (control) | `secret-scan` (no `--text`) | `pilot-scan` |
|---|---|---|---|
| `.gitleaks.toml` | red | red | green: bypassed |
| `.gitleaksignore` | red | red | green: bypassed |
| `gitleaks:allow` | red | red | green: bypassed |
| `rust-toolchain.toml` | red | red | red |
| `.gitattributes` at the root | red | red | green: bypassed |
| Six `.gitattributes` variants | red, all six files | red, all six files | red on four; `-diff` and `binary` bypass it |
| NUL byte | red | green: not seen | green |

The UTF-16 file was found in no column. The runner image was the same for every job; the git version, printed by the `pilot-scan` jobs, was 2.56.1, the version of the local tests.

## Limits shown on GitHub

- **The workflow of the pushed commit runs** (G7). A branch that deletes the job starts nothing; a branch that replaces the scan gets a green result. The job is advisory in the sense of §6.4: it does not guarantee merge blocking.
- **Skip markers** (G3, G5). A commit with `[skip ci]` at the tip starts no run. A later scan that reaches it finds the credential (G3); a force push that replaces it leaves it never scanned (G5).
- **More than three tags in one push** (G6) start no run. The four tags pointed to a commit already scanned; tags on new commits would leave those commits unscanned.
- **Detection after the push.** In every red case the credential was already on GitHub.

## Coverage of the verifications for phase 4

From `docs/audit/skip-markers.md`, "Verification for phase 4".

| # | Check | Where | Status |
|---|---|---|---|
| 1 | Recovery of a secret in a skipped commit | G3 | Shown |
| 2 | Secret in intermediate commits | L1, G1 | Shown |
| 3 | Secret introduced during a merge | L3 | Shown locally only |
| 4 | Exclusion of the upstream history | — | Not done: deferred to phase 6. The job scans the upstream history too: more findings, never fewer. The obligation of §6.4 stays open |
| 5 | Synchronization of a fork | — | Not done, as 4 |
| 6 | First push and new branches | G1, G4 | Shown |
| 7 | Force push | G5 | Shown: the new tip is scanned, the replaced commit never |
| 8 | Pushes of tags and of several refs | G6, L1 | Shown for the job; the `pre-push` check belongs to block D |
| 9 | Full history on the runner | G1, L1 | Shown |
| 10 | Workflow missing or modified | G7 | Shown, as a limit |
| 11 | PR metadata changed after the gate | — | Block H |
| 12 | Custom merge and squash messages | — | Block H |
| 13 | Actual duration of the job | G9 | Partly: durations observed, billed minutes not verified |
| 14 | Credential formats of AI services | L6, L7 | Shown locally only |

## Duration and minutes (G9)

52 runs in total: 17 of the control, 17 of the variant without `--text`, 18 of `pilot-scan`. Jobs lasted from 3 to 7 seconds, 261 seconds in all. The timing endpoint reported 0 ms billable for every run. §6.4 states that each job's time is rounded up to the whole minute; the billing page was not read, so the minutes actually counted are not verified.

## What the tests do not show

- **The extra rules on the runner.** The test repository used only the Linear format, so the two rules never fired on GitHub. The runs show that the written configuration loads and the default rules work; the behavior of the two rules rests on L7, with the same binary.
- **Other skip markers.** Only `[skip ci]` was pushed; the other markers rest on the phase-1 record.
- **More than 5,000 branches in one push.** Documented, not tested.
- **Forks.** Pull requests from forks were not tested, and the upstream history is not excluded (checks 4 and 5).
- **Formats and content the scanner does not read.** Text encoded in UTF-16 and the content of archives are not scanned; the global allowlist of the default configuration hides credentials in its paths (L5). Formats gitleaks does not recognize are not found. The xAI rule follows the only complete example the provider documents, which states no length.
- **Public repositories.** Not tested; see the scope note at the top.

## Evidence

Held by the owner and kept outside the repository: the plan of the block with the owner's decisions, the scripts and results of the local tests, the API reads after every push step with the job logs, and a final snapshot of branches, tags, runs, jobs, logs and timings taken after the last step. The test repository is private, so none of this was public; it is deleted after the merge of this record.
