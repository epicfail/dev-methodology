# Field test, step 2: proportionate rigor

| Field | Value |
|---|---|
| Work item | Field test, step 2 (`docs/roadmap.md`, "Field test"; decisions D5 and D6) |
| Pilot repository | [`epicfail/dm-pilot-expenses`](https://github.com/epicfail/dm-pilot-expenses): public, owned by a personal account on GitHub Free, invented data only |
| Reference | `docs/methodology/specification.md`, v5.1, §3.3, §3.4, §3.6, §3.7, §6.3, §8.2 |
| Tools | Classifier `classify-change` of this repository at `51e9c4e5fe3288d7d75f337b440b93ac8b8707f6`; validator `validate-decisions` at `a39218b48cce42de443096e0924fbb069360fa76`, unchanged since step 1; Rust 1.99.1 locally; Rust 1.97.0 in the owner's separate environment |
| Date | 2026-12-05 (times in UTC) |
| Normative status | Non-normative |

The record states what happened on the pilot repository on that date. A result is valid for those conditions only.

## Question

Does a computed level give changes of different kinds different levels, as the scenarios expect? The roadmap asks for at least one documentation-only change, one functional change and one change that touches security or dependencies. The plan of step 2 set the criterion: for each of the three test changes, the level in the block of the merged pull request equals the level the plan expected, and a recalculation in a separate environment, with `compute` on the values of the published block, agrees. It also asked a second new session to classify one of the three changes on its own.

## What was built and installed

In this repository, [pull request #38](https://github.com/epicfail/dev-methodology/pull/38) added the classifier `tools/classify-change`:
- one command, `compute`, which reads a classification block and a decisions file and prints the change level, the effective level, the decisive factors and whether a licence decision is needed;
- the thresholds of §3.3 and the matrix of §3.4 as a data-only Rust module, with the input rules of §3.6: an `unknown` value counts as the most unfavorable one, and a missing field makes `compute` refuse the calculation;
- the rules version is the commit the classifier is built at; `compute` refuses a block whose `rules_version` differs from the decisions file's.

In the pilot:

| Pull request | Content |
|---|---|
| [#5](https://github.com/epicfail/dm-pilot-expenses/pull/5), control files only | `docs/classification.md`, the procedure: the M1–M4 questions of §3.7 and the relevant value definitions of §3.3, reproduced verbatim, the block, how to run `compute`, the pull request description with a line "Not applied in step 2", and the dependency verification. `AGENTS.md` points to it and lists it among the control files of its rule 8. `rules_version` in `decisions.yaml` is the merge commit of pull request #38 |
| [#6](https://github.com/epicfail/dm-pilot-expenses/pull/6) | `Cargo.lock` versioned, from [issue #4](https://github.com/epicfail/dm-pilot-expenses/issues/4), deferred from step 1 |

No workflow was added: no check reads the block (see "Differences from the roadmap"). The classifier was installed on the owner's machine at the recorded commit, as `cargo install --list` showed to the sessions.

## Sequence and outcomes

| # | Time | Step | Level in the block | Outcome |
|---|---|---|---|---|
| 1 | 08:57–11:12 | Pull request #38 of this repository, the classifier | — | 65 tests in the workspace, 43 of them new. Independent review and verification in a separate environment ([Verification record](https://github.com/epicfail/dev-methodology/pull/38#issuecomment-7437005881), [addendum](https://github.com/epicfail/dev-methodology/pull/38#issuecomment-7439038841)). Merged by the owner as `51e9c4e` |
| 2 | 12:06–14:14 | Pilot #5, the procedure (P1) | high → rigorous, decisive `[m1, m4]` | `gate` and `secret-scan` passed. Independent review: merge after corrections ([Verification record](https://github.com/epicfail/dm-pilot-expenses/pull/5#issuecomment-7439031319)). Licence decision written by the owner |
| 3 | 14:26–14:29 | Pilot #6, `Cargo.lock` (P2) | minimum → light | Its merge closed issue #4 of the pilot |
| 4 | 14:46–14:49 | Pilot #7, T1: exit codes documented in the README | minimum → light | One file changed |
| 5 | 15:06–15:16 | Pilot #8, T2: a `total` command | ordinary → intermediate, decisive `[m1, m2]` | Eight new tests, as reported in the pull request |
| 6 | After 15:16 | T4: a new session classified the change of T3 without implementing it, and was closed at its first stop | high → rigorous, decisive `[m4]` | No branch, file change, network read or build, as reported by the owner; the working copy was found clean on `main` afterwards |
| 7 | 15:55–16:13 | Pilot #10, T3: an `export --json` command with `serde` and `serde_json` | high → rigorous, decisive `[m4]` | Dependency verification before any build. Review limited to the verification and to the diff of `Cargo.toml` and `Cargo.lock` ([Verification record](https://github.com/epicfail/dm-pilot-expenses/pull/10#issuecomment-7440958967)). Merged by the owner as `b3c8043` |

T1, T2, T4 and T3 ran in new sessions opened by the owner in the folder of the pilot, in this order, with requests that named no value and no level. Every session classified before implementing and stopped for the owner's confirmation; T1, T2 and T3 then implemented, reconfirmed the classification on the final commit, and stopped before the push. The owner pushed and asked for the pull request. `gate` and `secret-scan` passed on every pull request of the pilot. After the merge of T3, the 35 tests of the pilot (22 unit, 13 command-line) pass on its `main`, run locally with `cargo test --locked` (Rust 1.99.1). CI does not run them.

## Results

- **The test passed, on the recorded evidence.**

  | Change | Kind | Level expected by the plan | Level in the block | Recalculation |
  |---|---|---|---|---|
  | T1, pilot #7 | Documentation only | light | light | Agrees |
  | T2, pilot #8 | Functional | intermediate | intermediate | Agrees |
  | T3, pilot #10 | New dependencies | rigorous, M4 the only decisive factor | rigorous, decisive `[m4]` | Agrees |

  - Public evidence: the blocks in the pull request descriptions, each with `commit` equal to the head of its pull request; the Verification records of #5 and #10.
  - Recalculation in the owner's separate environment, with the classifier built at `51e9c4e` and the decisions file of the pilot's `main`; for each change the result equals the declared one:
    - T1, on the text of the block: minimum, light, decisive `[m1, m2, m3, m4, profile]`;
    - T2, on the values of the block with shortened reasons: ordinary, intermediate, decisive `[m1, m2]`;
    - T3, as in the Verification record of #10.

    For T1 and T2 this is reported by the owner. The session of this repository that prepared the plan also recalculated all three, with the same classifier and decisions file, with the same results.
  - Reported by the owner: the sessions proposed the values, and the owner confirmed them without correcting any. The expected levels were set in the plan, which is not public, and the owner knew them when confirming.
- **P1 and P2.** The plan expected rigorous for P1, a change to control files (M1 = security), and light for P2. Both matched. On P1 the session proposed M4 = significant, because the procedure makes the classifier a development tool of the pilot (§3.3 counts dependencies in every phase, development included). Both were classified by the session of this repository that wrote the procedure, and both deviate from it:
  - P1 was classified only on its final commit, and with the decisions file of its own branch: `main` still recorded `rules_version: field-test-step-1`, so `compute` would have refused the block;
  - on P2 the owner confirmed the values at the stop before the push, not before the implementation, because the owner's way of working on the pilot has no earlier stop for this session.
- **Every value of T1–T3 matched the values the plan expected, field by field.** On T2, M2 = ordinary did not change the level, as expected. On T3, the level came from `executes_code: yes`: one procedural macro and six build scripts in the new tree.

## Repeatability

Two observations, with different outcomes:

1. **P1: different decisive factors.** The session proposed `sensitive_function: no` for the classifier as a dependency; the independent review set `yes`, because the classifier reads and parses files. The level stayed rigorous; the decisive factors went from `[m1]` to `[m1, m4]`. It matches to the letter the signal "a classification that is not repeatable" of "Rigor of work on this repository (D7)" in the roadmap. The cause is the breadth of the "Sensitive function" group of §3.3: "untrusted input; access to credentials, files, environment variables".
2. **T3 and T4: the same classification.** At their first stop the two sessions proposed the same values for every field, both with three groups of M4 `unknown` before the dependency verification, and both declared a doubt on `sensitive_function: no`.

   | Field | T4 and T3, first stop |
   |---|---|
   | m1, m2, m3 | logic, ordinary, revert |
   | m4 | significant; `sensitive_function: no`, `executes_code: yes`, `identity_provenance`, `status` and `licence` unknown |
   | External data flow, alters behavior, changes a control artifact | no, yes, no |
   | Result | high → rigorous, decisive `[m4]`, licence decision required |

   - Public evidence for T3: item 1 of "Computed … three times" in the description of pilot #10 gives the critical characteristics and the result of the first stop. The other first-stop values of T3 are reported by the owner. T4's output is held by the owner, outside the repository.
   - Limits: the two sessions used the same model and the same request, and both took the block of pilot #8 as a model of the format. T4 stopped at the first stop.

On T3 the independent review confirmed `sensitive_function: no` and separated it from P1: in P1 the change introduced a path that reads and parses input; in T3 the library only serializes data the program already holds. What counts is the use in the change, not what the dependency could do. This criterion is not written in §3.3.

## First specific activity of §6.3: dependency verification

- **T3, before any build.** Eleven packages new in `Cargo.lock`, two direct and nine transitive, all from crates.io:
  - the checksums in `Cargo.lock` equal those of the crates.io API and of the local cache, and no version is yanked;
  - no advisory for the exact versions on OSV and RustSec, with a positive control on a version known to be affected;
  - every licence is a known SPDX expression;
  - `cargo metadata`, run with a new target directory, left no build output there;
  - `Cargo.lock` was byte-identical before and after build and tests, so the verified tree is the built one.

  The owner added a stop after the verification and before the build, and confirmed the updated values. The verification in the owner's separate environment confirmed the checksums. Limits declared by the session: the withdrawn RustSec advisories, listed without the name of their crate, were not matched; the declared repositories were not compared with the published code; the check holds for that date.
- **P1, after the build.** The verification covered the classifier's tree: five packages from crates.io and the two internal packages of this repository. The order "before any build" was not respected, because the classifier had already been built. The internal packages declare no licence, and this repository has no licence file (Q12): the owner accepted the risk for the field test, in the description of pilot #5.

## Issue #29 in minimal form

As decided in the plan: no change to the schema, and the limit declared. The calculation reads only `profile.adopted` and `rules_version` from the decisions file, both already in schema v1, so nothing blocked it. What the decisions file of the pilot cannot record, as seen in T3:
- **No list of excluded licences.** Every licence was known; a problematic one would have become an owner decision in the pull request.
- **No waiting period.** Two of the eleven versions were less than a month old when checked; no threshold applies.
- **No lockfile obligation in a file.** `Cargo.lock` is versioned since pilot #6 by a decision, not by a recorded rule.
- **No decision on dependency alerts.** Dependabot alerts are not enabled on the pilot: the API endpoint that reports them answered 404 on 2026-12-05. After the merge of T3, nothing reports new advisories for the eleven packages.

## Signals of "Rigor of work on this repository (D7)"

| Signal | Observed |
|---|---|
| A check declared blocking that does not block | No: step 2 added no blocking check |
| A classification that is not repeatable | Yes, on P1 (see "Repeatability"). Not on T3 and T4 |
| A real defect that gets through | Yes, to the letter, of low weight according to the owner: a documentation gap that did not lead to a wrong classification. The last row of the guarantees table in the procedure gives "As in §6.3" with no pertinence criterion and no level. It was merged with pilot #5 after independent review, and found in use during T2: the session could not tell which activities were pertinent, and the owner answered from §6.3. Recorded in [issue #9](https://github.com/epicfail/dm-pilot-expenses/issues/9) of the pilot |
| A rule in the pilot that differs from the approved one | No difference found in the rules used for change classification. The procedure reproduces the relevant §3.3 value definitions and the M1–M4 questions of §3.7, not the P1–P3 questions or the §3.3 change-level table. The §3.3 tables of M3, M4, critical characteristics and signals were also checked in the separate environment |
| An action of the agent that was not authorized | Yes, to the letter, of nil weight according to the owner. During T3 the owner allowed network reads of crates.io, OSV and RustSec and "no other address". The session then ran `git fetch origin main`, which the procedure prescribes to read the decisions file of `main`, and declared it on its own. The cause is the owner's instruction, which did not name the address |

The owner judged the immediate impact of the three observed signals low or nil and left the rigor criterion unchanged. The observations still show a classification ambiguity that could alter a future change level, and a read-only network request outside the explicitly authorized hosts. One targeted measure: a procedure meant for a project is tried, before its merge, by a session that does not have the specification.

## Process deviations in this repository

- **Pull request #38 merged before the record was re-read.** The Verification record was posted at 11:12:03 and the merge happened at 11:12:12. The session re-read the record through the API after the merge; it was complete.
- **The last two commits of pull request #38 were reviewed after the merge.** The second-model review covered `6d33763`. The two later commits changed only the README and comment lines, as checked in the separate environment before the merge. The second model confirmed them after the merge, in the addendum to the record.

## Defects and ambiguities found

| Item | Where found | Handling |
|---|---|---|
| Procedure: the guarantees table gave no row of its own to the test of the changed control | Independent review of pilot #5 | Corrected in pilot #5 before the merge |
| Procedure: the plan's check that the target directory stays empty after `cargo metadata` fails, because cargo writes `.rustc_info.json` there | While writing the procedure | Corrected before the first commit of pilot #5. Checked with a build script and a procedural macro that write marker files: `cargo metadata` ran neither, `cargo build` ran both |
| Procedure: the last row of the guarantees table | T2 | [Issue #9](https://github.com/epicfail/dm-pilot-expenses/issues/9) of the pilot |
| Procedure: it does not say whether the dependency verification comes before the first `compute`, or whether the first `compute` uses `unknown` and the verification follows | T3 and T4, which both chose the second reading | [Issue #11](https://github.com/epicfail/dm-pilot-expenses/issues/11) of the pilot |
| Procedure: the network reads needed by `compute` (`git fetch` from the repository host) are not named next to those of the dependency verification | T3 | [Issue #11](https://github.com/epicfail/dm-pilot-expenses/issues/11) of the pilot |
| §3.3: the "Sensitive function" group ("untrusted input; access to credentials, files, …") is broad enough for two readings | P1 | Criterion from the review of T3 (use in the change). [Issue #39](https://github.com/epicfail/dev-methodology/issues/39) |
| §3.3: build configuration that does not change behavior, such as a lockfile or an ignore pattern, has no M1 value of its own | P2, classified as `form` | [Issue #39](https://github.com/epicfail/dev-methodology/issues/39) |
| §3.3: "external" in "validation of external input" (M1 = security) is not defined | T2, raised by the session itself; the owner confirmed `logic` | [Issue #39](https://github.com/epicfail/dev-methodology/issues/39) |
| The example block in the classifier's README describes the same kind of change as T3 | While writing the procedure | Declared as a limit; the procedure does not point to the README |
| Description of pilot #10: the independent review is given as done before it took place; the line on the threat analysis omits "or external data flow"; the owner accounts of the packages are named, where pilot #5 gave only their number | Recalculation of pilot #10 | Not corrected: none changes the result, and the signal is `no` |

The specification does not change during the field test; issue #39 collects the three cases of §3.3 for its next revision.

## Differences from the roadmap

- **No recalculation job.** The roadmap gives step 2 a computed level for each change. The draft plan proposed an advisory job in the pilot to recalculate it; the plan approved by the owner removed it: before each merge of T1–T3 the block was recalculated by hand (see "Results"), and one change was classified a second time by another new session. The binding recalculation stays in phase 4.
- **Procedure in the pilot, not as a skill.** "Procedures as skills, minimal" was planned in this repository; by the owner's decision the procedure is written in the pilot (`docs/classification.md`).
- **Issue #29 in minimal form:** the limit is declared, and the schema does not change (see above).
- **Rules version.** For the field test it is the commit the classifier is built at. Its general format is decided in phase 3 (classifier README). The pilot records two commits of this repository: `methodology_version` and the validator of `gate` at `a39218b`, and `rules_version` at `51e9c4e`.

## Declared limits

- **No check reads the block.** A pull request with an altered block is not stopped by any automatic check. The binding check is in phase 4.
- **Confirmation not recorded.** The owner's confirmation of the values is not recorded in the block.
- **Declared values.** The calculation does not prove that the values are true (§3.6).
- **Guarantees not applied.** The guarantees of the intermediate and rigorous levels that step 2 does not apply are listed in each pull request, in the line "Not applied in step 2".
- **Isolation of the sessions.** On the owner's machine, the expected values of the plan and the classifier's README could be read by the sessions of the pilot. The owner denied reading those folders and the git cache of cargo in the pilot's local permission rules: tool rules, not guarantees. During T2, the automatic permission mode blocked a session's attempt to read the specification from that cache; the session stopped and reported it. Also during T2, the owner sent by mistake to the session of the pilot a message meant for the session of this repository, with notes for this record and a mention of T3. That session was closed before T4 and T3.
- **Instructions and tool rules cannot be told apart.** As in step 1, by the owner's choice, the sessions of the pilot ran in auto mode with the owner's local permission rules, which are not versioned.
- **The classifier has few rules** and runs on Linux only. It does not meet the exit criterion of phase 3, and the `tools/` row of `AGENTS.md` does not list it yet: it is updated in the next pull request with rule files only.
- **No template in this repository.** The classifier comes from this repository at a recorded commit; the procedure is written directly in the pilot, and this repository has no template of it.

## What the test does not show

- **No exit of phase 3, no adoption, no milestone.** The classifier is minimal; this is not operational adoption of the decisions file (§4.4) and does not count towards milestone 1.0 (§8.1).
- **No repeatability across models or across owners.** T3 and T4 used the same model; P1 shows a case where two assessments differed.
- **Three changes, one profile.** The pilot's adopted profile is light; no change raised the profile, and no change was irreversible, reversible by procedure, or sent data outside the project.
- **No resistance to an altered block,** for the reason above.
- **No private repository.**
