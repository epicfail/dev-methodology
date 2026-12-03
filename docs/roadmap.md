# Roadmap of the methodology fork

Status: non-normative planning document, subordinate to `docs/methodology/specification.md` (v5.1). It is the source of truth for planning from 2026-11-25. It changes through pull requests, at phase transitions or when the plan changes; the owner approves every change.

## Current status

| Item | Status |
| --- | --- |
| Stage 0 — repository bootstrap | Completed on 2026-11-24 (PRs #1–#3): public fork protected by a ruleset that applies to the owner too, upstream instructions neutralized, bootstrap contract in `AGENTS.md` |
| Phase 0 — design closure | Completed on 2026-11-25: specification v5.1 frozen and added to the repository (PR #4) |
| Phase 1 — fork and audit | Completed on 2026-12-01, after the independent end-of-phase review: upstream inventory, GitHub Free capability matrix, skip-marker check and instruction-loading check recorded under `docs/audit/`. The instruction-loading results retain the declared limitations on Codex skill invocation and headless mode. Follow-up implementation checks remain in phases 2–6. Baseline tag `upstream-baseline` (`53af85eeff92a0f09d65c61dea159f1e8565c38e`); PRs #9, #12, #13, #15, #17 and #20. |
| Phase 2 — repository structure | In progress. Done: decisions file schema v1 and validator (§4.4), with the Cargo workspace under `tools/` and the schema reference `tools/decisions-file/schema-v1.md`; issue #24, merged on 2026-12-03 with PR #25 following an independent code review; tests were also reported as rerun in a separate environment (verification comment on PR #25). Done: core structure (§2), issue #30, merged on 2026-12-03 with PRs #31, #32 and #33, each after an independent review recorded in a "Verification record" comment on the PR: principles, practice catalogue with practice identifiers and language convention B5 under `core/`; the required field `adopted_practices` in schema v1, the rejection of bidirectional controls and escaped diagnostics (issue #26, closed by PR #32; the suite was also run with Rust 1.97, the minimum supported version); the `core/` row in `AGENTS.md`. The core part of the exit criterion is recorded in `docs/audit/core-independence.md`. Declared limitations of schema v1: controls and permanent refusals of controls outside §6.3 are not represented (O5); their representation is the subject of issue #29, to be closed before operational adoption of the decisions file; the validator is not yet wired into hooks, CI or the integrity check (phase 4). Remaining: short `AGENTS.md` pointing to the decisions file (§7.2); procedures as skills; Claude Code adapter only if needed (§7.3); distribution and versioning (B2); representation of controls (issue #29); correction of the §4.4 example (C17) |

## Phases

Every phase has a verifiable exit criterion. References in brackets point to sections of the specification.

| Phase | Goal | Products | Depends on | Exit criterion |
| --- | --- | --- | --- | --- |
| **0. Design closure** | Make the rigor model executable | Classification criteria (Q1), combination rules (Q2), level → activities (Q3), expected scenarios; specification v5.1 | — | Done |
| **1. Fork and audit** | Know what exists and what the platform really offers | Baseline tag; classified inventory of the upstream repository; GitHub Free capability matrix tested on `epicfail/dm-test-public` and `epicfail/dm-test-private` (the public case is partly proven on the fork); loading of `AGENTS.md` and skills in Claude Code and Codex, with a canary rule (§7.5) in a clone of the public test repository; skip-marker check on the secret-scanning job and choice of the remedy | Phase 0 | Every element of the upstream repository classified; platform capabilities proven, not only read in the documentation; results recorded under `docs/audit/` |
| **2. Repository structure** | Turn the three levels into files | Principles and catalogue (§2); short `AGENTS.md` pointing to the decisions file (§7.2); procedures as skills; decisions file schema v1 with validator (§4.4); Claude Code adapter only if needed (§7.3); distribution and versioning (inventory open point B2); language convention for distributed artifacts (B5) | Phase 1 | No reference to specific languages or tools in the core; the validator rejects invalid files |
| **3. Classifier** | Compute profile and change level repeatably | Rust script for Linux (§3.6); rules table; scenario suite with counterexamples (§8.2) | Phases 0 and 2 | Scenario suite passes; every result states the decisive factors |
| **4. Controls** | Make decisions binding | Local hooks; push-triggered secret-scanning job, with the coverage and limits defined in §6.4; CI gate with one always-evaluated result and recomputation of the classification (§3.6, §6.2); integrity check from a trusted source (§4.6); push protection and Dependabot alerts; generated control summary; bootstrap command, including the initial-commit sequence without bypass (inventory B4); baseline for existing projects (§5.5) | Phases 2 and 3 | Deliberate bypass attempts tested and documented on a public and a private repository, including skipped or failed jobs, the secrets job and the identity of the integrity check |
| **5. First tech package** | Apply the methodology to the first pilot's stack | Gate commands; independent verification of test effectiveness (for example mutation testing) with a declared selection level; alteration outcomes and "not verifiable" (§6.1); CI template for the stack | Phase 4; **Q16** | Test verification working on real changes in the stack, including "not verifiable" cases |
| **6. Conversion and qualification** | Apply the methodology to this repository | This repository converted to the methodology; Claude Code and Codex qualified with observable evidence (§7.5) | Phases 4 and 5 | Repository converted; qualification outcomes recorded with agent versions |
| **7. First pilot** | Test the full cycle on a real project | At least one real feature from request to merge; anomaly log; new scenarios from unexpected events | Phase 6; Q16 | **Milestone 1.0 experimental** (§8.1) |
| **8. Second pilot and stabilization** | Test portability and extension | Second pilot in a different language and with a different visibility from the first; procedure for new tech packages, tested by creating the second package; documented limitations | Phase 7 | **Stable milestone** (§8.1); licence decided (Q12) |

## Critical dependencies

- **Q16, the first pilot's stack,** blocks phases 5 and 7. It is decided at the latest by the end of phase 4. Fallback: a small project created for the purpose.
- **The classifier is written in Rust** (decision D1) and does not depend on the pilot's stack, so phases 0–4 are not blocked by Q16.
- **Q12, the licence:** the upstream repository has no licence file. Clarification with the upstream author starts now, in parallel. It must be settled before reusing upstream or third-party material and before the stable milestone. It does not prevent declaring third-party Rust dependencies from crates.io, without vendoring their code and subject to the dependency licence, provenance, maintenance and security verification of §6.3; redistribution then depends on their licences and on the distribution design (B2) (decision O9, issue #24).

## Technical checks (Q9)

The checks are spread over the phases that need them. Q9 in §10 of the specification stays open: the phase-1 checks are done, the others belong to later phases.

| Check, by priority | Phase |
| --- | --- |
| GitHub Free capabilities on public and private repositories: branch protection, push protection, bypasses, `CODEOWNERS`, GitHub Actions included compute usage and billing | 1, done (`docs/audit/github-free-capabilities.md`) |
| Skip markers such as `[skip ci]` on the secret-scanning job; choice of the remedy | 1, done (`docs/audit/skip-markers.md`; remedy in §6.4, PR #17) |
| Commit coverage of the secret-scanning job | 4 |
| Loading of `AGENTS.md` and skills in Claude Code and Codex | 1, done for the reduced scope (`docs/audit/instruction-loading.md`). Deferred to phase 6: repetitions, the headless Codex series, Codex skill use with the shell enabled |
| AI credential formats recognized by secret scanners, with synthetic credentials | 4 |
| Dependabot alerts on a private repository | 4 |
| Integrity check security against PRs built to replace it | 4 |
| Skipped or failed jobs and the aggregate gate result | 4 |
| Expected source of required status checks | 4 |
| Verification of test effectiveness in the first pilot's stack | 5 |

## Consequences of phase 1 for phases 2–4

From the independent end-of-phase review of 2026-12-01. They make decisions already planned more precise; they are not new requirements.

| Phase | Change or decision needed | Phase-1 evidence |
| --- | --- | --- |
| 2 — Structure | Choose a skill distribution that keeps one canonical source and produces the paths each agent needs, `.claude/skills/` and `.agents/skills/`, without diverging copies | The inventory leaves B2 open; the two agents document different paths |
| 2 — Adapter | Keep `AGENTS.md` as the shared format; create a `CLAUDE.md` with the import when needed. Do not introduce a Codex adapter for reading `AGENTS.md` in the supported conditions | L1, L2, L4 and CX-I2 of the instruction-loading check |
| 2 — Codex skills | State explicitly that a skill being available does not imply that its body can be read. Do not promise that procedures work without considering the tools the agent is allowed | CX-I2: skill name deduced, invocation not observed, token absent |
| 2 — Upstream reuse | Do not incorporate upstream text or third-party material before Q12 is settled; apply the language convention B5 | Upstream inventory, points B5 and Q12 |
| 3 — Classifier | No change required by the loading tests | The classifier stays deterministic and independent of the agents |
| 4 — Controls | Apply the real limits of GitHub Free: blocking controls on public repositories only under the verified conditions; on private repositories, advisory controls and local defences that can be bypassed | Capability matrix and §6.4 |
| 4 — Secret scanning | Scan the relevant reachable history, not only `before..after`; include intermediate commits and merges, and exclude the upstream history correctly | Skip-marker check, PR #17 |
| 4 — Gate and bootstrap | Check the pull request metadata that can become merge messages; read back the actual state after changes to the GitHub configuration; do not read `GH013` as proof of a single cause | Q4 of the skip-marker check; V7 and P11 of the capability matrix |

## Notes from the decisions-file activity

Recorded during the phase-2 activity on the decisions file schema v1 (issue #24, PR #25). They do not change the specification: any normative change goes in a rules-only PR.

| Phase | Note | Origin |
| --- | --- | --- |
| 2 — Core structure | Formalize the language convention B5 in the core-structure activity. Schema v1 applies it as follows: field names and enumerated values in English `snake_case`; free text in the project's language, not checked by the validator; stable error identifiers and technical diagnostics in English. Done in `core/language.md` (issue #30, C15) | Decision O1, issue #24 |
| 2 — Dependencies and Q12 | Declaring non-vendored crates.io dependencies is allowed under their own licences and the verification requirements of §6.3. Redistribution follows the dependency licences and the distribution design B2. This phase-2 clarification (O9, issue #24) does not authorize reuse of unlicensed upstream material. | Decision O9, issue #24 |
| 2 — Specification | Correct the §4.4 example in a rules-only PR: it omits `reason` for `exposure`, while §4.4 asks for factors "with provenance and reasons"; schema v1 requires `reason` for every factor | Issue #24, schema v1 fields |
| 4 — Integrity check | The integrity-check design (§4.6) accounts explicitly for the decisions-file schema and the validator. Their protection is not omitted because §4.6 does not yet name them; a normative clarification goes in a rules-only PR | Decision O8, issue #24 |

## Notes from the core-structure activity

Recorded during the phase-2 activity on the core structure (issue #30, PRs #31–#33). They do not change the specification: any normative change goes in a rules-only PR.

| Phase | Note | Origin |
| --- | --- | --- |
| 2 — Distribution (B2) | The core files refer to the path and the section numbers of the specification. The distribution must make these references resolvable in the projects that adopt the methodology | Owner, review of PR #31 |
| 2 — Distribution (B2) | The schema-reference test of the decisions-file crate reads `core/catalogue.md`, outside `tools/`. The distribution keeps tools and core together, or the test is adapted | Owner, plan of PR #32 |
| 2 — Specification | The correction of the §4.4 example (C17) is still to do, in a rules-only PR. Besides the missing `reason` for `exposure` (note above), the example has a top-level `review_when` where schema v1 has `review_conditions`, and `repository`, `approved_by` and `approved_on`, which schema v1 excludes; it has no `adopted_practices`. Its `controls` entry depends on issue #29 | Issue #30, C17 |

## Reviews and approvals

- **Independent reviews** (GPT-6, or an agent in a separate context): at the end of phase 1, on the four audit records (upstream inventory, capability matrix, skip-marker check, instruction-loading check), done on 2026-12-01; before the stable milestone, on a working implementation; and for every PR that changes control artifacts (§4.6).
- After the phase-0 freeze, every rules-only PR that modifies the specification requires an independent review of its final diff and supporting evidence before merge. The end-of-phase review does not replace it.
- Review prompts ask to separate problems demonstrable from the text from those that only a practical test can confirm, and to propose a concrete test for the latter.
- The owner approves every merge and every change to this roadmap.

## How work proceeds

- **Session start:** read `AGENTS.md`, this roadmap and the open issues; propose the next activity and a plan; list the decisions that need the owner.
- **Work items:** an issue is created when an activity becomes concretely plannable (§5.3). No milestones are created in advance.
- **Branches and PRs:** one branch and one PR per activity. The agent stops before committing changes to control artifacts and whenever a decision is needed; the owner pushes and merges.
- **Working materials:** drafts, review texts and intermediate evidence are kept in a separate, unpublished folder outside the repository; the repository holds the results and the records.
- **Specification:** frozen. It changes only for concrete problems found in phases 1–8, through rules-only PRs.

## Decisions taken

| # | Decision | Outcome |
| --- | --- | --- |
| D1 | Language of the classification script | Rust for the classifier and the decisions-file validator; Bash for hooks. Phases 0–4 are not blocked by Q16 |
| D2 | v4 draft items | Reviewed in phase 0; v5.1 contains only approved or open items |
| D3 | Start of the fork | In parallel with phase 0: public fork with baseline tag, two test repositories (public and private), loading test in Claude Code and Codex |
| D4 | Q16, first pilot's stack | Decided at the latest by the end of phase 4 |

## Candidates to evaluate (not decided)

| Candidate | Origin | Evaluate in |
| --- | --- | --- |
| `commit-msg` hook that rejects agent attribution lines | Agents add them by themselves; observed again in phase 1 | Phase 4, together with the design of the hooks (phase-1 data: `docs/audit/skip-markers.md`, H11a–H11e) |
| `pre-push` hook that checks the identity of all pushed commits | The platform's email check covers only the last commit | Phase 4 |
| Remote branch policy: delete after merge | Applied in stage 0 without a written rule | Phase 4 |
| Check of the agent's permission mode at session start | An automatic mode stayed active in one session. Observed in phase 1: sessions started in auto mode although the owner had not chosen it, and an issue was created in that mode; auto mode was then turned off in the local, unversioned settings. Documented: from version 2.1.283, auto mode is the built-in starting permission mode of interactive sessions when no mode is configured (Claude Code documentation, permission modes) | Phase 6 |
| Auto mode for work on this repository | Turned off in the local, unversioned settings during phase 1. Criterion for reconsidering it: CI and gate active; integrity check of the control artifacts active; negative tests passed; the agent's effective privileges and the residual risk checked. Mandatory isolation is not required. Assessed together with the local permission rules of issue #10; the decision is the owner's | After phase 4 |
| Separate token for the agent | Raised during phase 1. §7.8 does not adopt a different token without effective isolation, so the topic belongs to isolation | With the isolation practice (§7.8), after the pilot projects |

## Risks

| Risk | Effect | Mitigation |
| --- | --- | --- |
| Endless design: version 5.1 without code | The document improves, nothing is tested | v5.1 frozen against further preventive design reviews; changes only from concrete problems found in phases 1–8 |
| Q16 stays undefined | Milestone 1.0 experimental out of reach | Decide Q16 by phase 4 (D4); fallback: a small project created for the purpose |
| Agent behavior changes between versions | Qualification to repeat; instructions no longer loaded | Minimum versions recorded; quick regression subset at every update (§7.5) |
| GitHub Actions minutes on private repositories | Interrupted jobs or costs | Measured in phase 1 (capability matrix, V9): each job is billed rounded up to a whole minute, so the number of jobs counts more than their length. Without a payment method, Actions stops when the included usage is consumed, the secret-scanning job included (E19). Few short jobs; usage monitored; a job that did not run reported as incomplete coverage; possibly a runner on the owner's machine |
| Platform capabilities different from the documentation | Declared guarantees that are not true | Practical tests in phase 1 and bypass attempts in phase 4 |
| No licence in the upstream repository, while the fork is public | Reuse and redistribution legally uncertain | Start the clarification with the upstream author now (licence or written permission); then choose the fork's licence (Q12) |
| Reliability of the secret-scanning tool used for the minimum threshold | Minimum threshold weaker than expected | Use limited to own content; re-evaluate the tool in phase 4, together with the choice for CI |

The roadmap contains no duration estimates: they depend on available time and on the first pilot's stack, both unknown today.
