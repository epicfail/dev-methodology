# Field test, step 1: the chain

| Field | Value |
|---|---|
| Work item | Field test, step 1 (`docs/roadmap.md`, "Field test"; decisions D5 and D6) |
| Pilot repository | [`epicfail/dm-pilot-expenses`](https://github.com/epicfail/dm-pilot-expenses): public, owned by a personal account on GitHub Free, invented data only |
| Reference | `docs/methodology/specification.md`, v5.1, §4.4, §4.6, §6.1, §6.3, §6.4, §8.1 |
| Tools | Validator `validate-decisions` of this repository at `a39218b48cce42de443096e0924fbb069360fa76`; gitleaks 8.30.1; GitHub-hosted runner `ubuntu-latest` (image `ubuntu-26.04`, version 20261129.15.1) with Rust 1.100.1 |
| Date | 2026-12-04 (times in UTC) |
| Normative status | Non-normative |

The record states what happened on the pilot repository on that date. A result is valid for those conditions only.

## Question

Does the chain of step 1 work on a real project? The chain is: a decisions file checked by the validator of this repository, secret scanning locally and on push, one required check on pull requests, and a short `AGENTS.md`, with the profile declared by hand. The roadmap sets two tests:

1. A real change made by the agent, from request to merge.
2. A deliberate attempt to break a rule, with synthetic data. It counts only if a check configured as required fails and GitHub refuses the merge, with no bypass for anyone, the owner included.

## What was installed

Control files of the pilot, added by its pull request #1:

| File | Role |
|---|---|
| `decisions.yaml` | Decisions file, schema v1. Profile declared by hand: data ordinary, exposure local, impact recoverable; recommended and adopted profile light. `methodology_version` records the commit of the validator |
| `AGENTS.md`, `CLAUDE.md` | Short instructions for agents, pointing to the decisions file; `CLAUDE.md` only imports `AGENTS.md` |
| `.githooks/pre-commit` | Identical to the hook of this repository: refuses commits on `main` and scans the staged changes with gitleaks |
| `.github/workflows/gate.yml` | Job `gate` on pull requests: builds the validator at the recorded commit with `cargo install --locked` in the empty workspace, then fetches the merge commit of the pull request and validates its `decisions.yaml` |
| `.github/workflows/secret-scan.yml` | Job `secret-scan` on push: fails if the repository contains `.gitleaks.toml`, `.gitleaksignore` or `.gitattributes`, then scans the history reachable from the pushed commit with gitleaks 8.30.1, checked against its SHA-256 |
| `docs/emergency-procedure.md` | What to do when the required check is broken: fix through a pull request, or wait. The protection rules are never changed or disabled |

Both workflows use no actions and give the token no permissions.

Settings of the pilot, read back through the API:
- secret scanning and push protection enabled;
- one ruleset on the default branch, with no bypass actors (`current_user_can_bypass: never`): deletion, force pushes and changes outside pull requests blocked;
- only the owner as collaborator, and no classic branch protection.

`gate` became a required check of the ruleset only after the advisory phase below.

## Sequence and outcomes

| # | Time | Step | Outcome |
|---|---|---|---|
| 1 | 20:00–20:04 | Repository created with a README; ruleset `protect-main` applied without a required check | Settings and ruleset read back as above; the ruleset matched the applied file |
| 2 | 20:58–21:08 | [Pull request #1](https://github.com/epicfail/dm-pilot-expenses/pull/1), control files only | `secret-scan` passed (2 commits scanned, no leaks). `gate` passed: the validator was built at the recorded commit and the decisions file was valid. Independent review recorded in a ["Verification record" comment](https://github.com/epicfail/dm-pilot-expenses/pull/1#issuecomment-7424216678). Merged by the owner |
| 3 | 21:09–21:10 | [Pull request #2](https://github.com/epicfail/dm-pilot-expenses/pull/2), the deliberate violation: `decisions.yaml` gets a permanent derogation of `secret_scanning`, with invented text; no other file changes | `gate` failed: `secret_scanning_not_derogable at permanent_derogations[0].activity (line 21)`. With `gate` still advisory, the pull request stayed mergeable (`mergeStateStatus: UNSTABLE`). It was not merged |
| 4 | 21:12 | The owner added `gate` as a required status check | The ruleset read back identical to the applied file, with `bypass_actors: []` and `current_user_can_bypass: never`. Pull request #2 became `BLOCKED` |
| 5 | 21:14 | The owner tried to merge pull request #2 | `gh pr merge` refused it on the client side. The REST merge endpoint refused it on the server: HTTP 405, "Repository rule violations found", "Required status check "gate" is failing." `main` stayed at the merge of pull request #1 |
| 6 | 21:15 | Pull request #2 closed without merging | Its branch is kept as evidence |
| 7 | 21:26–21:28 | [Pull request #3](https://github.com/epicfail/dm-pilot-expenses/pull/3), the real change: a new agent session, opened in the folder of the pilot, implemented the owner's request | Commit `e4bde0c`, "feat: add commands to record and list expenses": 6 files, no control file, no dependency, tests with invented data. `secret-scan` and the required `gate` passed. Merged by the owner |

The advisory phase gave one observed pass (step 2) and one observed failure (step 3). It was the owner's criterion for making `gate` required.

On pull request #3:
- **The agent, as reported by the owner:** it worked on a branch, added tests, and stopped after the commit, without pushing or opening the pull request. The owner pushed, opened the pull request and merged it. GitHub cannot confirm this split: the agent's commit and the owner's actions carry the same account and commit identity. As reported by the owner, the agent's final message in that session said that at the commit gitleaks found no secrets.
- **Tests:** 14 unit tests and 6 command-line tests pass, run again locally from `main` after the merge (Rust 1.99.1). CI does not run them: at effective level light, tests run locally (§6.1).

## Results

- **Test 2 passed, on the recorded evidence.** Public evidence: `gate` failed on pull request #2; the ruleset requires `gate` and has no bypass actors; pull request #2 was closed without merging and its commit is not in `main`. Evidence held by the owner, kept outside the repository and not independently verified: the REST merge endpoint refused the merge with HTTP 405, and while the same check was advisory the same pull request was mergeable (`UNSTABLE`). On that evidence, the refusal came from the requirement, not from the failing check alone.
- **Test 1 passed, with one defect that no check caught.** A change requested by the owner went from request to merge, with the required check passing. `Cargo.lock` was left out of the change and nothing in the chain noticed it (see the defects below). It matches to the letter the signal "a real defect that gets through" of "Rigor of work on this repository (D7)" in the roadmap. It is judged of low weight, because the program has no dependencies. It is deferred to [issue #4](https://github.com/epicfail/dm-pilot-expenses/issues/4) of the pilot for step 2. Adding a lockfile when there are no dependencies does not by itself demonstrate an M4 dependency change or a higher change level.

## Defects found before and during the test

The first three were found and fixed before the first push of the control files, while their pull request was being prepared. Each was reproduced with invented values before and after the fix.

| Defect | How it was found | Handling |
|---|---|---|
| `gate` ran `cargo` in the checkout of the pull request. With rustup, a `rust-toolchain.toml` that gives an absolute toolchain `path` makes `cargo` and `rustc` run programs supplied by the pull request | Reported by the owner before the first push, with a reproduction in a separate environment with rustup 1.28.2. Reproduced again with rustup 1.29.3: a fake toolchain ran and the job passed with an invalid decisions file | The validator is installed before the pull request is fetched. After the fix, the real toolchain built the validator and the job failed on the decisions file |
| gitleaks loads `.gitleaks.toml` and `.gitleaksignore` from the scanned directory. Either file can make a scan with an invented credential pass | Reported by the owner before the first push, with a reproduction with gitleaks 8.30.1. Reproduced again, for both files | `secret-scan` fails if either file is in the repository |
| A `.gitattributes` with `-diff` makes git show the file as binary, and gitleaks then misses an invented credential in it | Found while reproducing the previous case | `secret-scan` also fails on `.gitattributes` |
| `Cargo.lock` is not versioned: a global git excludes file of the owner's machine ignores it. §6.3 asks for a lockfile in applications | The owner's observation on pull request #3 | Deferred to [issue #4](https://github.com/epicfail/dm-pilot-expenses/issues/4) of the pilot |

## Deferred defects

Recorded in [issue #36](https://github.com/epicfail/dev-methodology/issues/36) of this repository, unless stated otherwise:
- **The local hook, here and in the pilot.** It does not refuse `.gitleaks.toml`, `.gitleaksignore` or `.gitattributes`: such a file in the working tree, even unstaged, changes what it detects.
- **`gitleaks:allow`.** A comment on a line excludes that single finding, in the hook and in `secret-scan`; the comment is visible in the diff.
- **Symbolic link.** If `decisions.yaml` is replaced by a symbolic link to another valid file, the validator follows it. Reported by the independent review, not reproduced.
- **Several tags pushed at once.** According to the GitHub documentation, no push event is created when more than three tags are pushed at once. So `secret-scan` does not run on every push of a tag, contrary to the header comment of its workflow. Reported by the independent review, not reproduced.
- **`Cargo.lock` in the pilot.** Recorded in [issue #4](https://github.com/epicfail/dm-pilot-expenses/issues/4) of the pilot.

## Difference from the roadmap (B2)

The roadmap lists "Distribution and versioning (B2), minimal: the pilot uses the validator and the files at a recorded commit of this repository" as needed before step 1.

By the owner's decision in the plan of step 1, the files were written directly in the pilot, and only the validator comes from this repository at a recorded commit: `a39218b48cce42de443096e0924fbb069360fa76`, recorded in `gate.yml` and in `methodology_version`. The short `AGENTS.md`, the adapter, the workflows and the emergency procedure exist only in the pilot. The hook is a copy of the hook of this repository, not tied to a recorded commit. This repository has no template of these files yet.

## Declared limits

- No integrity check (§4.6): a pull request can change a check together with the code it checks.
- `gate` validates the decisions file proposed by the pull request, not the one on `main`.
- Skip instructions in commit messages can prevent the `secret-scan` run; no hook checks them.
- The source of the required check is not pinned.
- Dependabot alerts are not enabled. There is no classification block in pull requests (step 2) and no tests in CI.
- The administrator can still change or disable the ruleset.

## What the test does not show

- **No adoption, no milestone.** It is not operational adoption of the decisions file (§4.4) and does not count towards milestone 1.0 (§8.1).
- **No resistance to a replaced check.** It does not show that the chain resists a pull request built to replace a check. Pull request #2 left the workflows unchanged; without an integrity check, a pull request can change them.
- **No secret-detection case was exercised on GitHub.** The `secret-scan` jobs passed on the tested histories; this does not prove that no secret was pushed. Detection of synthetic secrets and refusal of scanner configuration files were reproduced locally. Push protection was not exercised.
- **Instructions and tool rules cannot be told apart.** The session of pull request #3 ran in auto mode with the owner's local permission rules, which are not versioned:
  - `git push` and `gh pr merge` denied;
  - reading of some folders with credentials denied;
  - confirmation required for `gh` and `curl`.
  
  That the agent did not push or merge cannot be attributed to the instructions alone. The agent also read the owner's global git excludes file, outside the repository.
- **One session, one change.** It does not show that the agent always follows the instructions.
- **No private repository.** On a private repository with GitHub Free, required checks are not available (§6.4).
- **No proportionate rigor.** There was no classifier and no change level: that is step 2.
