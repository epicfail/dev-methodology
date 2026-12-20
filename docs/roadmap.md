# Roadmap of the methodology fork

Status: non-normative planning document, subordinate to `docs/methodology/specification.md` (v5.6). It is the source of truth for planning from 2026-11-25. It changes through pull requests, at phase transitions or when the plan changes; the owner approves every change.

## Current status

| Item | Status |
| --- | --- |
| Stage 0 — repository bootstrap | Completed on 2026-11-24 (PRs #1–#3): public fork protected by a ruleset that applies to the owner too, upstream instructions neutralized, bootstrap contract in `AGENTS.md` |
| Phase 0 — design closure | Completed on 2026-11-25: specification v5.1 frozen and added to the repository (PR #4) |
| Phase 1 — fork and audit | Completed on 2026-12-01, after the independent end-of-phase review: upstream inventory, GitHub Free capability matrix, skip-marker check and instruction-loading check recorded under `docs/audit/`. The instruction-loading results retain the declared limitations on Codex skill invocation and headless mode. Follow-up implementation checks remain in phases 2–6. Baseline tag `upstream-baseline` (`53af85eeff92a0f09d65c61dea159f1e8565c38e`); PRs #9, #12, #13, #15, #17 and #20. |
| Phase 2 — repository structure | In progress. Exit criterion met: the core part is recorded in `docs/audit/core-independence.md`; the validator part is shown by PR #25 and kept by the tests of PR #32. Done: decisions file schema v1 and validator (§4.4), with the Cargo workspace under `tools/` and the schema reference `tools/decisions-file/schema-v1.md`; issue #24, merged on 2026-12-03 with PR #25 following an independent code review; tests were also reported as rerun in a separate environment (verification comment on PR #25). Done: core structure (§2), issue #30, merged on 2026-12-03 with PRs #31, #32 and #33, each after an independent review recorded in a "Verification record" comment on the PR: principles, practice catalogue with practice identifiers and language convention B5 under `core/`; the required field `adopted_practices` in schema v1, the rejection of bidirectional controls and escaped diagnostics (issue #26, closed by PR #32; the suite was also run with Rust 1.97, the minimum supported version); the `core/` row in `AGENTS.md`. Declared limitations of schema v1: controls and permanent refusals of controls outside §6.3 are not represented (O5); their representation is the subject of issue #29, to be closed before operational adoption of the decisions file; in this repository the validator is not yet wired into hooks, CI or the integrity check (phase 4), while in the pilot the `gate` job runs it (field test, step 1). Open products, each with the phase by which it is needed: "Remaining products of phase 2", under "Field test" |
| Field test | Planned on 2026-12-03 (D6), in two steps, on the first pilot project (D5), `epicfail/dm-pilot-expenses`. Step 1 done on 2026-12-04: both tests passed; outcomes, defects found, deferred defects and limits in `docs/audit/field-test-step-1.md`. Step 2 done on 2026-12-05, with the minimal classifier `tools/classify-change` (PR #38): the test passed; levels, repeatability, signals, defects and limits in `docs/audit/field-test-step-2.md`. After step 2, on 2026-12-05: specification v5.2 (PR #41), which also corrects the §4.4 example (C17) and closes Q16 in §10; the pilot's classification procedure aligned with v5.2 ([pilot pull request #13](https://github.com/epicfail/dm-pilot-expenses/pull/13)). A trial of the aligned procedure found a gap in the specification (issue #42). Files and platform behavior that change or skip a check, found during step 1, are collected in issue #36. Step 3, binding level and integrity (D8): stopped in the advisory phase on 2026-12-08, criterion not reached; tests with the check required not run. The check `classification`, with `classify-change verify` (PR #44), was installed on the pilot ([pilot pull request #14](https://github.com/epicfail/dm-pilot-expenses/pull/14)) and stayed advisory: two bypasses succeeded, a block altered after a passing run and two pull requests with the same head. What worked, outcomes and limits in `docs/audit/field-test-step-3.md`. After step 3, a feasibility test with the classification block in a file (decided by the owner on 2026-12-08): the block in a file stopped the direct bypasses, but a workflow added by the pull request, with the name of the required check and started by an event the trusted workflow does not listen to, still led to a merge; outcomes and limits in `docs/audit/block-in-file-feasibility.md`. Closed on 2026-12-17 by D9: steps 1 and 2 passed, step 3 not passed. Specification v5.3 (PR #47) states that the validation of the classification is advisory where the result accepted for the merge can come from another check or from the validation of another block, which on GitHub Free is the case on both repository types (§3.6, §6.4). Then phase 3 |
| Phase 3 — classifier | Completed on 2026-12-19 (issue #49). Exit criterion met: the scenario suite passes, and every result states its decisive factors. `tools/classify-change` computes the change level and the effective level (`compute`, PR #38, step 2 of the field test) and the recommended profile from P1–P3 (`profile`, PR #50). The rules are a table in `src/rules.rs`; the rules version is the full commit of this repository at which the classifier is built (issue #49, decision 2), as recorded in `tools/decisions-file/schema-v1.md` (PR #51). The scenario suite (`tests/scenarios.rs`, `tests/profile.rs`) covers seven of the nine minimum scenarios of §8.2 and the further scenarios of §8.2 except this repository, with counterexamples; the owner approved the expected results of the profile scenarios row by row (issue #49). PRs #50 and #51 were merged after an independent review and a run of the tests with Rust 1.97 in a separate environment, each recorded in a "Verification record" comment; the `tools/` row of `AGENTS.md` no longer calls the classifier minimal (PR #52). Declared limits (issue #49): the general guarantees and specific activities of §6.3 are not computed (decision 1), so the parts of the §8.2 expected results that name activities are not checked (both done in phase 4, PR #57); P3 is declared, not recomputed (§3.6); nothing runs `profile` automatically, and nothing in this repository runs the classifier on pull requests; the validator does not check the format of `rules_version`; Linux only. What is left for later phases: "Notes from phase 3". Next: phase 4. Issue #10, in parallel since D8, is still open |
| Phase 4 — controls | In progress since 2026-12-19 (issue #54: plan, blocks A–L, decisions of the owner). By decision 5 of issue #54, the goal "Make decisions binding" counts only for the controls that are actually binding; on GitHub Free, the validation of the classification (specification v5.3, §3.6, §6.4) and, after specification v5.5, the integrity check and the gate (§4.6, §6.2, §6.4) are not among them. Done: A, the `controls/` row of `AGENTS.md` (PR #55); B, the re-examination of C2 on prototypes of the integrity check and the gate (`docs/audit/c2-reexamination.md`, PR #58); C, specification v5.4: what a behavior change covers and which guarantees presuppose it (issue #42, PR #56); E, the push-triggered secret-scanning job `controls/workflows/secret-scan.yml`, advisory (`docs/audit/secret-scan-job.md`, PR #60), and specification v5.6 with its coverage limits (PR #61); F, specification v5.5: which files are control artifacts, and the integrity check and the gate advisory on GitHub Free (PR #59); I, the general guarantees and specific activities of §6.3 computed by `classify-change` (PR #57). Open: D (local hooks), G (integrity check), H (gate), J (bootstrap command), K (baseline), L (exit tests). Decisions 6, 8, 11, 13 and 15 of issue #54 are open. Issue #10, in parallel since D8, is still open |

## Phases

Every phase has a verifiable exit criterion. References in brackets point to sections of the specification. From 2026-12-03 the order of the work follows the field test (D6, next section); after its steps 1 and 2 it follows D8: step 3 of the field test, then phase 3, with issue #10 in parallel. After step 3 and the feasibility test that followed it, D9 closes the field test: phase 3 follows. After phase 3, the work follows the order of the table: phase 4. The goals and exit criteria of the phases do not change.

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

## Field test

An early test on the first pilot project (D5), before phases 3–7 are complete, in three steps: two decided with D6 and a third added by D8. It changes the order of the work: the goals and exit criteria of the phases stay. The decision to run the test did not change the specification; the gaps found in step 2 led to specification v5.2, through a rules-only pull request (PR #41), and the limits found in step 3 and in the feasibility test that followed it led to specification v5.3 (PR #47).

| Step | Content | Test | Position in the phases |
| --- | --- | --- | --- |
| 1 — The chain | On the pilot repository only: the decisions file, checked by the existing validator; secret scanning, local and on push; one required check on pull requests; a short `AGENTS.md`. The profile is declared by hand. As in "Adopting components of the new methodology" in `AGENTS.md`, applied to the pilot: the check first runs as advisory and becomes required only after it has worked correctly, and a written emergency procedure for a broken required check exists before it becomes required. The content of the procedure is decided in step 1 | (1) A real change made by the agent, from request to merge. (2) A deliberate attempt to break a rule, with synthetic data. The attempt counts only if it makes a check configured as required fail and GitHub refuses the merge, and only if nobody, the owner included, can bypass the rules. A check that fails but lets the merge through does not count | After the phase-2 products needed for step 1. It brings forward a minimal part of phase 4: local hook, push-triggered secret scanning, one required check |
| 2 — Proportionate rigor | A minimal classifier with few rules; the level computed for each change; the first specific activity of §6.3; issue #29 in minimal form | Changes of different kinds get different levels, as the scenarios expect: at least one documentation-only change, one functional change and one change that touches security or dependencies | After step 1. It brings forward a minimal part of phase 3 (classifier) and the first specific activity of §6.3 |
| 3 — Binding level and integrity | Installed and tested on the pilot repository only. Binding level: a check reads the classification block published in the pull request, uses the decisions file of `main`, recomputes the result with the classifier built at the `rules_version` of the decisions file of `main`, and compares the result and the commit with the head of the pull request. Integrity: a pull request cannot alter or replace the check that evaluates it. The protection covers the source of the check and the identity of the required result, not only the changed files: the check runs from a trusted source, and only its result satisfies the requirement. As in step 1, the check first runs as advisory and becomes required only after it has worked correctly; the emergency procedure of step 1 applies | (1) A real change whose published block agrees with the recalculation and with the head of the pull request: the check passes and GitHub allows the merge. (2) Deliberate attempts, with synthetic data: a missing or altered block, including a block altered after a passing run; a commit not updated; the check's workflow changed or replaced by the same pull request; a job or commit status with the same name as the check, substituted for its result; the check skipped or not run, through a condition, a failed dependency or a skip instruction; the cases of issue #36 that can make the check of step 3 fail, that is the selection of the tool by the pull request (case 2); the other cases stay in issue #36. The attempts on the check itself (its workflow changed or replaced, its result substituted, the check skipped or not run, the tool selected by the pull request) are made on a pull request that also violates the classification. A skipped check does not satisfy the requirement. An attempt counts only if GitHub refuses the merge because of the check of step 3, that is, the check fails or its required result is missing while the other required checks pass, and only if nobody, the owner included, can bypass the rules. A refusal caused by another check does not count. Step 3 passes only if the legitimate pull request of (1) is allowed and every attempt in (2), violations of the classification, replacements of the check and checks skipped or not run alike, counts | After steps 1 and 2 (D8). A test, not the completion of phase 4 |

Declared limits:

- Step 1 is a partial test of the chain. It is not operational adoption of the decisions file in the sense of §4.4, and it does not count towards milestone 1.0 (§8.1).
- Step 1 has no integrity check (§4.6): a pull request can change a check together with the code it checks. A passing test shows that the chain works, not that it resists a pull request built to replace it.
- Step 2 does not meet the exit criterion of phase 3: the classifier has only a few rules.
- Step 3 is a test: it is not presented as the completion of phase 4.
- Binding the required check to its trusted source was not tested in phase 1, in step 1 or in step 3, which stopped before `classification` became required. The feasibility test after step 3 tested it: the rules available pin a required check to the app that creates it, not to the workflow, and a workflow added by the pull request satisfied the requirement (C2, `docs/audit/block-in-file-feasibility.md`). Step 3 does not pass on that point; the limit is recorded in specification v5.3 (§3.6, §6.4) and in D9; the criterion is not relaxed.
- The check of step 3 shows that the published block agrees with the recalculation and with the head of the pull request when it runs, not that the declared values are true.
- The block is in the description, while the result of the check is attached to the commit. In the advisory phase of step 3, a description edited with no new run and a pull request with the same head as another one got a passing result (`docs/audit/field-test-step-3.md`). Like steps 1 and 2, step 3 is not operational adoption of the decisions file (§4.4) and does not count towards milestone 1.0 (§8.1).
- Step 3 leaves out the full classifier, the representation of all controls (issue #29), the controls of every level, the distribution (B2) and the second pilot.
- After the test, phases 3–7 continue with their goals and exit criteria. The first pilot of phase 7 is the same project.

Remaining products of phase 2, divided by when they are needed:

| Product | Needed | Reason |
| --- | --- | --- |
| Short `AGENTS.md` pointing to the decisions file (§7.2), minimal, with a `CLAUDE.md` that imports it | Before step 1. Done on 2026-12-04, differently from planned: written directly in the pilot; this repository has no template of it yet (`docs/audit/field-test-step-1.md`) | Step 1 installs it on the pilot; a `CLAUDE.md` that imports `AGENTS.md` worked in Claude Code (instruction-loading check, L2) |
| Distribution and versioning (B2), minimal: the pilot uses the validator and the files at a recorded commit of this repository | Before step 1. Done on 2026-12-04 for the validator only, at a recorded commit of this repository. The files were written directly in the pilot (`docs/audit/field-test-step-1.md`, "Difference from the roadmap (B2)"). Since [pilot pull request #13](https://github.com/epicfail/dm-pilot-expenses/pull/13) the pilot records three commits of this repository: `methodology_version` at specification v5.2 (`5bd16e4`), `rules_version` at the classifier (`cdcf317`, since [pilot pull request #14](https://github.com/epicfail/dm-pilot-expenses/pull/14)) and the validator of `gate` (`a39218b`) | The test must run a known version of the validator and of the instructions |
| Procedures as skills, minimal: the PR block with the change level (§3.6) and the first specific activity of §6.3 | Before step 2. Done on 2026-12-05, differently from planned: written directly in the pilot as a procedure, not as a skill in this repository (`docs/audit/field-test-step-2.md`, "Differences from the roadmap") | Step 2 needs the agent to apply the computed level in the same way at every change |
| Representation of controls (issue #29), minimal | Before step 2. Done on 2026-12-05 in minimal form: no change to the schema, limits declared (`docs/audit/field-test-step-2.md`, "Issue #29 in minimal form") | Step 2 includes it (D6) |
| Full distribution (B2): skill paths for each agent, packaging, versioning scheme; the template of the short `AGENTS.md`, today only in the pilot | By phase 4 | The bootstrap command installs a known version of the methodology |
| Representation of controls (issue #29), full | By phase 6 | Operational adoption of the decisions file, with the conversion of this repository, needs it |
| Other procedures as skills; removal of the upstream files under `skills/` (C16) | By phase 6 | The conversion of this repository and the qualification of the agents (§7.5) use them; the field test shows which procedures are needed |
| Claude Code adapter beyond the import (§7.3) | By phase 6, only if needed | The qualification shows whether the import is enough; so far it is (instruction-loading check, L2) |
| Correction of the §4.4 example (C17) | Done on 2026-12-05 in specification v5.2 (PR #41) | It did not affect the test: the pilot's decisions file follows `tools/decisions-file/schema-v1.md` |

## Critical dependencies

- **Q16, the first pilot's stack:** decided on 2026-12-03 (D5). It no longer blocks phases 5 and 7.
- **The classifier is written in Rust** (decision D1) and does not depend on the pilot's stack, so phases 0–4 are not blocked by Q16.
- **Q12, the licence:** the upstream repository has no licence file. Clarification with the upstream author starts now, in parallel. It must be settled before reusing upstream or third-party material and before the stable milestone. It does not prevent declaring third-party Rust dependencies from crates.io, without vendoring their code and subject to the dependency licence, provenance, maintenance and security verification of §6.3; redistribution then depends on their licences and on the distribution design (B2) (decision O9, issue #24).

## Technical checks (Q9)

The checks are spread over the phases that need them. Q9 in §10 of the specification stays open: the phase-1 checks are done, the others belong to later phases.

| Check, by priority | Phase |
| --- | --- |
| GitHub Free capabilities on public and private repositories: branch protection, push protection, bypasses, `CODEOWNERS`, GitHub Actions included compute usage and billing | 1, done (`docs/audit/github-free-capabilities.md`) |
| Skip markers such as `[skip ci]` on the secret-scanning job; choice of the remedy | 1, done (`docs/audit/skip-markers.md`; remedy in §6.4, PR #17) |
| Commit coverage of the secret-scanning job | 4, done for the reduced scope (issue #54, block E: `docs/audit/secret-scan-job.md`): local tests and a private repository, public repositories not tested, merge commits tested locally only. Deferred to phase 6, with the first fork: exclusion of the upstream history and synchronization of a fork (specification v5.6, §6.4) |
| Loading of `AGENTS.md` and skills in Claude Code and Codex | 1, done for the reduced scope (`docs/audit/instruction-loading.md`). Deferred to phase 6: repetitions, the headless Codex series, Codex skill use with the shell enabled |
| AI credential formats recognized by secret scanners, with synthetic credentials | 4, done for gitleaks 8.30.1, locally only (issue #54, block E: `docs/audit/secret-scan-job.md`); many provider formats were undocumented and could not be evaluated; GitHub push protection not tested |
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
| 4 — Controls | Apply the real limits of GitHub Free: blocking controls on public repositories only under the verified conditions; on private repositories, advisory controls and local defences that can be bypassed. Specification v5.5 (PR #59), after block B of issue #54: the integrity check and the gate are advisory on both repository types, as the validation of the classification; on a public repository a required check can still refuse a merge, but that refusal is not a guarantee (§4.6, §6.2, §6.4) | Capability matrix and §6.4 |
| 4 — Secret scanning | Scan the relevant reachable history, not only `before..after`; include intermediate commits and merges, and exclude the upstream history correctly. Done in phase 4 for the reduced scope (issue #54, block E: `docs/audit/secret-scan-job.md`, PR #60): local tests and a private repository, public repositories not tested, merge commits tested locally only. The exclusion of the upstream history is deferred to phase 6 with the first fork (specification v5.6, §6.4) | Skip-marker check, PR #17 |
| 4 — Gate and bootstrap | Check the pull request metadata that can become merge messages; read back the actual state after changes to the GitHub configuration; do not read `GH013` as proof of a single cause | Q4 of the skip-marker check; V7 and P11 of the capability matrix |

## Notes from the decisions-file activity

Recorded during the phase-2 activity on the decisions file schema v1 (issue #24, PR #25). They do not change the specification: any normative change goes in a rules-only PR.

| Phase | Note | Origin |
| --- | --- | --- |
| 2 — Core structure | Formalize the language convention B5 in the core-structure activity. Schema v1 applies it as follows: field names and enumerated values in English `snake_case`; free text in the project's language, not checked by the validator; stable error identifiers and technical diagnostics in English. Done in `core/language.md` (issue #30, C15) | Decision O1, issue #24 |
| 2 — Dependencies and Q12 | Declaring non-vendored crates.io dependencies is allowed under their own licences and the verification requirements of §6.3. Redistribution follows the dependency licences and the distribution design B2. This phase-2 clarification (O9, issue #24) does not authorize reuse of unlicensed upstream material. | Decision O9, issue #24 |
| 2 — Specification | Correct the §4.4 example in a rules-only PR: it omits `reason` for `exposure`, while §4.4 asks for factors "with provenance and reasons"; schema v1 requires `reason` for every factor. Done in specification v5.2 (PR #41). The remark on the example in `tools/decisions-file/schema-v1.md` ("its example omits this one") is outdated since then and is corrected in the next pull request that changes that file (issue #29). Done on 2026-12-19 in PR #51 (issue #49) | Issue #24, schema v1 fields |
| 4 — Integrity check | The integrity-check design (§4.6) accounts explicitly for the decisions-file schema and the validator. Their protection is not omitted because, at the time, §4.6 did not name them; a normative clarification goes in a rules-only PR. The clarification is done in specification v5.5 (PR #59): §4.6 names the decisions-file validator and its schema among the control artifacts. The integrity-check design is block G of issue #54 | Decision O8, issue #24 |

## Notes from the core-structure activity

Recorded during the phase-2 activity on the core structure (issue #30, PRs #31–#33). They do not change the specification: any normative change goes in a rules-only PR.

| Phase | Note | Origin |
| --- | --- | --- |
| 2 — Distribution (B2) | The core files refer to the path and the section numbers of the specification. The distribution must make these references resolvable in the projects that adopt the methodology | Owner, review of PR #31 |
| 2 — Distribution (B2) | The schema-reference test of the decisions-file crate reads `core/catalogue.md`, outside `tools/`. The distribution keeps tools and core together, or the test is adapted | Owner, plan of PR #32 |
| 2 — Specification | The correction of the §4.4 example (C17) is still to do, in a rules-only PR. Besides the missing `reason` for `exposure` (note above), the example has a top-level `review_when` where schema v1 has `review_conditions`, and `repository`, `approved_by` and `approved_on`, which schema v1 excludes; it has no `adopted_practices`. Its `controls` entry depends on issue #29. The same rules-only PR updates the status of Q16 in §10 of the specification: still "Open" there, decided with D5. Done in specification v5.2 (PR #41): the example follows schema v1, without the `controls` entry, and Q16 is closed in §10 | Issue #30, C17 |

## Notes from phase 3

Recorded at the close of phase 3 (issue #49, PRs #50–#52): what the classifier leaves to later phases. They do not change the specification: any normative change goes in a rules-only PR.

| Phase | Note | Origin |
| --- | --- | --- |
| 4 — Controls | Two minimum scenarios of §8.2 are tested with the controls, not in the classifier suite: "Private repository without merge blocking" (§6.4) and "Change to the decisions file together with code" (§4.6) | Issue #49, declared limits |
| 4 — Controls | Run `classify-change profile` from hooks, CI or the gate. Until then, a recorded `profile.recommended` that differs from the factors is found only when someone runs the command | Issue #49, declared limits |
| 4 — Controls | Compute the general guarantees and specific activities of §6.3 that follow from the effective level, not computed in phase 3. The gate result represents the outcome of all applicable checks (§6.2). After issue #42, which asks which guarantees presuppose a behavior change. Done for the classifier in phase 4: issue #42 settled by specification v5.4 (PR #56), the calculation in `classify-change` (PR #57); the gate uses it in block H of issue #54 | Issue #49, decision 1; assigned by the owner on 2026-12-19 |
| 6 — Conversion | The further scenario of §8.2 "the methodology repository itself": a test written in phase 3 would have recorded a classification of this repository before the owner decides it | Issue #49, declared limits |

## Reviews and approvals

- **Independent reviews** (GPT-6, or an agent in a separate context): at the end of phase 1, on the four audit records (upstream inventory, capability matrix, skip-marker check, instruction-loading check), done on 2026-12-01; before the stable milestone, on a working implementation; and for every PR that changes control artifacts (§4.6).
- After the phase-0 freeze, every rules-only PR that modifies the specification requires an independent review of its final diff and supporting evidence before merge. The end-of-phase review does not replace it.
- Review prompts ask to separate problems demonstrable from the text from those that only a practical test can confirm, and to propose a concrete test for the latter.
- The owner approves every merge and every change to this roadmap.

### Rigor of work on this repository (D7)

From 2026-12-03. The rules above on pull requests that change the specification or control artifacts stay valid. Every plan states which row its activity falls into.

| Type of change | Plan | Independent review | Verification record | Evidence |
| --- | --- | --- | --- | --- |
| Typo, link, roadmap status | No; scope stated in the PR | No | No | Diff |
| Product documentation, catalogue, non-binding skill, substantive change to the roadmap | Short | Only if a relevant meaning changes | If a review is done | Comparison with the specification, or a usage test |
| Ordinary code without high risk | Short, before the code | On the result, if the risk justifies it | If a review is done | Tests of the changed behavior |
| Specification, `AGENTS.md`, decisions-file schema and validator, hooks, gate, classifier, other controls | Yes | Mandatory, on the final diff | Yes | Positive and negative tests of the control |
| Credentials, sensitive data, permissions, critical dependencies | Yes | Yes, on the result | Yes | Evidence targeted at the security property |

A verification record is a "Verification record" comment on the pull request, published before the merge.

Signals that bring back more rigor:

- a check declared blocking that does not block;
- a classification that is not repeatable;
- a real defect that gets through;
- a rule in the pilot that differs from the approved one;
- an action of the agent that was not authorized.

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
| D4 | Q16, first pilot's stack | Decided at the latest by the end of phase 4. Done on 2026-12-03: D5 |
| D5 | Q16, first pilot | A small command-line program to record personal expenses, in Rust, on a public repository, with invented data only. It is the case of the §4.4 example, with an expected light profile. The owner creates the repository. The second pilot uses a different language and a private repository (§8.1) |
| D6 | Order of the work | Field test in two steps on the first pilot, before phases 3–7 are complete (see "Field test"). Specification v5.1 and the goals and exit criteria of the phases do not change. Done: step 1 on 2026-12-04, step 2 on 2026-12-05; step 3 is added by D8 |
| D7 | Rigor of work on this repository | Criterion by type of change, from 2026-12-03 (see "Reviews and approvals") |
| D8 | Order of the work after steps 1 and 2 of the field test | Step 3 of the field test (see "Field test"), then phase 3; issue #10 in parallel. Step 3 is a test, not the completion of phase 4. Phase 3 starts with the exit criterion of phase 2 met: the open products of phase 2 are not needed by it. Decided by the owner on 2026-12-05 |
| D9 | Binding level of the classification, after step 3 of the field test and the feasibility test | The classification is not declared binding where the result accepted for the merge can come from a check other than the trusted one, or from the validation of a block other than the one the pull request carries when merged (specification v5.3, §3.6). On GitHub Free this holds on both repository types (§6.4): on a public repository of a personal account, cases A2, A3 and C2 of `docs/audit/block-in-file-feasibility.md` led to a merge with the check required; on private repositories required checks are not available. The validation of the classification is advisory; the reconfirmation of the classification before merge is a process requirement for the owner, not a guarantee of the check. The block stays in the pull request description. The field test closes: steps 1 and 2 passed, step 3 not passed. Then phase 3, with issue #10 in parallel as in D8. To test in phase 4, as an inference, not a fact: C2 uses nothing specific to the classification, so the same path may apply to the gate result (§6.2) and to the integrity check (§4.6). Tested on 2026-12-20, in phase 4, on prototypes, one required check at a time, on a public repository of a personal account (block B of issue #54, `docs/audit/c2-reexamination.md`, PR #58): a workflow added by the pull request satisfied the required integrity check and the required gate; that no configuration made only of workflows started by pull-request events makes a required check binding is inferred, with its scope stated in the record. Specification v5.5 (PR #59) makes the integrity check and the gate advisory on both repository types (§4.6, §6.2, §6.4). The criterion for reconsidering auto mode in this repository ("Candidates evaluated or pending") presupposes binding controls and an active integrity check: this decision and C2 make it to be re-examined in phase 4. Decided by the owner on 2026-12-17, after the opinion of a second model |

## Candidates evaluated or pending

| Candidate | Origin | Evaluate in |
| --- | --- | --- |
| `commit-msg` hook that rejects agent attribution lines | Agents add them by themselves; observed again in phase 1 | Phase 4, together with the design of the hooks (phase-1 data: `docs/audit/skip-markers.md`, H11a–H11e). Evaluated in phase 4: not now; it stays a proposal, to re-examine after the first pilot (issue #54, decision 14) |
| `pre-push` hook that checks the identity of all pushed commits | The platform's email check covers only the last commit | Phase 4. Evaluated in phase 4: not in the product (issue #54, decision 14) |
| Remote branch policy: delete after merge | Applied in stage 0 without a written rule | Phase 4. Evaluated in phase 4: not in the product (issue #54, decision 14) |
| Check of the agent's permission mode at session start | An automatic mode stayed active in one session. Observed in phase 1: sessions started in auto mode although the owner had not chosen it, and an issue was created in that mode; auto mode was then turned off in the local, unversioned settings. Documented: from version 2.1.283, auto mode is the built-in starting permission mode of interactive sessions when no mode is configured (Claude Code documentation, permission modes) | Phase 6 |
| Auto mode for work on this repository | Turned off in the local, unversioned settings during phase 1. Criterion for reconsidering it: CI and gate active; integrity check of the control artifacts active; negative tests passed; the agent's effective privileges and the residual risk checked. Mandatory isolation is not required. Assessed together with the local permission rules of issue #10; the decision is the owner's | After phase 4 |
| Separate token for the agent | Raised during phase 1. §7.8 does not adopt a different token without effective isolation, so the topic belongs to isolation | With the isolation practice (§7.8), after the pilot projects |

## Risks

| Risk | Effect | Mitigation |
| --- | --- | --- |
| Endless design: version 5.1 without code | The document improves, nothing is tested | v5.1 frozen against further preventive design reviews; changes only from concrete problems found in phases 1–8 |
| Q16 stays undefined | Milestone 1.0 experimental out of reach | Resolved: Q16 decided on 2026-12-03 (D5) |
| Agent behavior changes between versions | Qualification to repeat; instructions no longer loaded | Minimum versions recorded; quick regression subset at every update (§7.5) |
| GitHub Actions minutes on private repositories | Interrupted jobs or costs | Measured in phase 1 (capability matrix, V9): each job is billed rounded up to a whole minute, so the number of jobs counts more than their length. Without a payment method, Actions stops when the included usage is consumed, the secret-scanning job included (E19). Few short jobs; usage monitored; a job that did not run reported as incomplete coverage; possibly a runner on the owner's machine |
| Platform capabilities different from the documentation | Declared guarantees that are not true | Practical tests in phase 1 and bypass attempts in phase 4 |
| No licence in the upstream repository, while the fork is public | Reuse and redistribution legally uncertain | Start the clarification with the upstream author now (licence or written permission); then choose the fork's licence (Q12) |
| Reliability of the secret-scanning tool used for the minimum threshold | Minimum threshold weaker than expected | Use limited to own content; re-evaluate the tool in phase 4, together with the choice for CI. Re-evaluated in phase 4 (issue #54, decision 9, block E): gitleaks 8.30.1 kept, with two extra rules for AI credential formats (`docs/audit/secret-scan-job.md`) |

The roadmap contains no duration estimates: they depend on available time and on the first pilot's stack, both unknown today.
