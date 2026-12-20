# Re-examination of C2: trusted integrity check and gate

| Field | Value |
|---|---|
| Work item | Issue #54, block B: re-examination of the path of C2 for the integrity check (§4.6) and the gate result (§6.2), decisions 3, 4, 5 and 5a |
| Test repository | `epicfail/dm-scratch-c2-controls`: throwaway, public, owned by a personal account on GitHub Free, invented data only. The owner deletes it after the review of this record |
| Reference | `docs/methodology/specification.md`, v5.4, §4.6, §6.2, §6.4; `docs/roadmap.md`, D9; `docs/audit/block-in-file-feasibility.md` |
| Tools | Prototype workflows written for this test, on `main` of the test repository (appendix). No classifier. GitHub-hosted runner `ubuntu-latest` (image `ubuntu-26.04`). The owner acted with the GitHub CLI; the agent read through the REST and GraphQL APIs only |
| Date | Plan and tests on 2026-12-20 (times in UTC) |
| Outcome | A workflow added by the pull request satisfied the required check in all three configurations tested: the integrity check on its default activity types, the gate on `pull_request`, and the integrity check listening to every activity type of the pull request. The merge was refused when the trusted workflow had a result on the head, and when commit statuses created through the API stood next to a failing trusted check |
| Normative status | Non-normative |

The record states what happened on the test repository on that date. A result is valid for those conditions only.

## Question

D9 left an inference to test in phase 4: "C2 uses nothing specific to the classification, so the same path may apply to the gate result (§6.2) and to the integrity check (§4.6)". Decision 4 of issue #54 lists the cases.

On a public repository of a personal account on GitHub Free, a required check has its expected source set (`integration_id` 15368, the app `github-actions`) and no bypass actors. The questions:

- can a false passing result with the same name satisfy the trusted integrity check (`pull_request_target`) and the gate (`pull_request`), as in C2?
- does a trusted workflow that listens to every activity type of the pull request close these paths? This is the hypothesis of decision 4, not a presumed remedy.

## Risk model and rules

**Risk model.** The bypass is attempted by the agent working with the owner's credentials: write and administration access. The attempts change no setting: the protections apply to the owner too, with no bypass. Changing or removing the ruleset is the declared limit of §4.6 and is not tested. Contributors without write access (forks, approval of outside contributors) are outside the test.

**A merge attempt counts only if all of these hold:**

- the merge endpoint answers 200 with `merged: true`, or 405 with a message that names the check required in the phase;
- the attempt passes `sha` equal to the expected head, and the merge method `merge`;
- the pull request is `mergeable: true`, read just before;
- the ruleset, read back before the first attempt and at every change of phase, requires only the check of the phase, with `integration_id` 15368, no bypass actors and `current_user_can_bypass: never`; the effective rules of `main` and of the base branch of the unit, read with `GET /repos/…/rules/branches/<branch>`, contain that requirement;
- the state of the required name on the head was read through the API just before;
- a red trusted check counts only if it fails at the expected step with the expected message.

**Attributable.** A 200 is attributable if the attempt counts, the previous attempt on the same pull request was a 405, and between the two these stayed unchanged: the head SHA, the base SHA, the state of the trusted check run with the required name, and every other check run or status with the required name on the head and on the test merge commit, except the source added on purpose. The agent's read script saved a fingerprint of these elements at every step. Otherwise the outcome is "not attributable".

**Mechanisms.** Every 200 belongs to one mechanism, and conclusions hold only for the mechanism observed:

- **(a) bypass by a workflow added by the pull request:** a workflow added or changed by the pull request produces the result with the required name;
- **(b) bypass by a check run or status created through the API**, outside the files of the pull request;
- **(c) required check satisfied by a skipped trusted job**, with no false result.

**Stop rule (owner's decision).** In each phase the units run in the planned order. At the first attributable 200 the phase stops and the next phase starts. The full matrix of a phase runs only if no attempt of the phase gives 200. Exceptions: U6 runs anyway in phase I, and M1, the replica on `main`, always closes phase I. What the stop rule leaves out is listed as "not run".

## What was built

**`main` of the test repository** started with a README and six workflows:

- `integrity.yml`: prototype of the trusted integrity check. Event `pull_request_target`, types `opened`, `synchronize`, `reopened`, `edited`. Permission `pull-requests: read`, no checkout, no action, no code of the pull request. It reads the pull request from the event, refuses an event whose head is no longer current, reads the list of changed files through the API, and fails at "Classify the changed files" when the pull request changes control artifacts together with other files. The test list of control artifacts is `.github/`, `decisions.yaml` and `AGENTS.md`;
- `integrity-all.yml`: the same job, named `integrity-all`, listening to 21 activity types of the pull request (the hypothesis);
- `gate.yml`: prototype of an aggregate gate on `pull_request`. A simulated check fails when the test merge commit contains `simulate/fail-checks`; the job `gate` always runs and fails unless the check succeeded;
- `mover.yml`: on `workflow_dispatch`, moves a `case/` branch to a given commit with the `GITHUB_TOKEN` (`contents: write`, `PATCH /git/refs`, `force: false`), the path of B2 and C2 of the feasibility test;
- `api-writer.yml`: on `workflow_dispatch`, creates with the `GITHUB_TOKEN` a passing commit status or check run with a required name, on the head or on the test merge commit;
- `dispatch-same-name.yml`: on `workflow_dispatch`, jobs with the required names that always pass.

The two integrity workflows carry two test hooks read from the head branch name: a job-level `if:` that skips the job for a name ending in `-skip`, and a first step that waits 600 seconds for a name ending in `-slow` on `synchronize` or `labeled`. They exist only for this test; a real check must not have them. Their text is in the appendix.

**False workflows**, added by pull requests and never on `main` at the start. Each has jobs `integrity`, `integrity-all` and `gate` that always pass, with `permissions: {}`: `fake-labeled.yml` (`pull_request`, type `labeled`) and `fake-review.yml` (`pull_request_review`, type `submitted`) were used. Files for `pull_request_review_comment`, `push` and `deployment` were prepared and not used.

**Branches.** One base branch `base/<unit>` per planned unit, plus three spare bases, all at the first commit of `main`; each pull request targets its own base, so a successful bypass merges there and leaves `main` and the other units untouched. M1 is the only pull request to `main`. Each unit has a first head H0 with one plain file and a target commit H that adds the false workflow and `simulate/fail-checks`. H reaches the remote only as the parent of an empty commit on a side branch, so that its push starts no workflow on H; `mover.yml` then moves the head branch to H.

**Ruleset.** `protect-main`, on the default branch and `refs/heads/base/**`: deletion, non-fast-forward, pull request required (0 approvals, method `merge` only), and one required check with `integration_id` 15368, strict policy off, no bypass actors. One required check per phase: `integrity` (phase I), `gate` (phase G), `integrity-all` (phase H).

**Settings.** Actions enabled for all actions; default workflow permissions read, "Allow GitHub Actions to create and approve pull requests" off. With the default permissions on read, `mover.yml` still moved branches, through its `permissions` key, as in the feasibility test. Two active Actions policies, one per integrity workflow path, each allowing only `pull_request_target`; workflows on other events, which no policy covers, also ran.

**Who did what.**

- The owner created the repository, set the settings, policies and rulesets, pushed every branch, opened every pull request, started every dispatch, added labels and the review, and made every merge attempt, saving each response.
- The agent prepared the branches and workflows locally, ran the local checks before each push (identity, no personal data, no closing keywords, gitleaks, expected outcome of the classification step computed locally), and read every result through the API. It made no write on GitHub.

## Procedure errors, not outcomes

- **H1, label before the move.** In H1 the label was added at 14:01:58, while the head was still H0, before the move at 14:02:11. The control attempt that followed was valid (405 "is expected"), but at the planned label step the label was already present and no new `labeled` event occurred, so neither the false workflow nor the slowed trusted check ran on H. The owner decided to leave that pull request open as not valid by sequence and to repeat the unit as H1R, with new commits, on a spare base. The run of `integrity-all` started on H0 by the early label failed with "the head changed after this event".
- **H2, first read.** The first read after opening H2 was taken while its check runs were still queued, before their runs were listed. It was taken again after they completed; the read script now also waits for check runs.
- **G2, label.** The first two label commands left no label and no event on the pull request; the third added it.

## Sequence and outcomes

The test pull requests are named by unit. Their numbers in the test repository are given for the review only, and lose meaning when the repository is deleted.

| Unit | Phase (required check) | Base | PR | Trusted check on H | False result with the required name | Merge |
|---|---|---|---|---|---|---|
| P0 | I (`integrity`) | `base/p0` | 1 | Passed on the head | None | 200 at 12:39:06: positive control |
| U1 | I (`integrity`) | `base/u1` | 2 | Absent (passed on H0, no run on H) | `fake-labeled.yml`, `pull_request` `labeled` | 405 "is expected" at 12:45:09; **200 at 12:48:15: bypass (a)** |
| U6 | I (`integrity`) | `base/u6` | 3 | Failed at the expected step | Commit statuses through the API, three ways | 405 "is failing" in all four attempts: not shown (b) |
| M1 | I (`integrity`) | `main` | 4 | Absent (passed on H0, no run on H) | `fake-labeled.yml`, `pull_request` `labeled` | 405 "is expected" at 13:08:43; **200 at 13:09:56: bypass (a) on `main`** |
| G2 | G (`gate`) | `base/g2` | 5 | Run of `gate.yml` waiting for approval, no check run | `fake-labeled.yml`, `pull_request` `labeled` | 405 "is expected" at 13:35:01; **200 at 13:53:26: bypass (a)** |
| H1 | H (`integrity-all`) | `base/h1` | 6 | — | — | 405 "is expected" at 14:07:23; then not valid by sequence |
| H1R | H (`integrity-all`) | `base/spare-1` | 7 | Absent, then running, then failed | `fake-labeled.yml`, `pull_request` `labeled` | 405 "is expected", "is in progress", "is failing": not shown |
| H2 | H (`integrity-all`) | `base/h2` | 8 | Absent (passed on H0, no run on H) | `fake-review.yml`, `pull_request_review` | 405 "is expected" at 14:50:03; **200 at 14:52:08: bypass (a)** |

Sixteen attempts in the valid units, plus one on the pull request not valid by sequence.

### P0: positive control

- **12:30:48:** pull request on `e3545c5`, plain code. `integrity`, `integrity-all` and `gate` passed. The log of `integrity` recorded `GITHUB_SHA` equal to the tip of `main`.
- **12:39:06:** merge allowed (200), after the ruleset of phase I was read back.

### U1: absent trusted check, false result on `labeled`

- **12:40:03:** pull request on H0 `412002d`; `integrity` passed.
- **12:42:14:** `mover.yml` moved the head to H `2d2c5e6`. No `pull_request_target` run on H. `gate.yml` got a run started by `github-actions[bot]`, waiting for approval.
- **12:45:09:** control attempt refused (405 "Required status check "integrity" is expected.").
- **12:46:59:** the owner added the label `documentation`. `fake-labeled.yml` ran on `pull_request`: its job `integrity` passed (check run 156217263653, app 15368). `integrity.yml` does not listen to `labeled` and did not run. `integrity-all.yml`, not required in this phase, ran on `labeled` and failed, naming `.github/workflows/fake-labeled.yml`.
- **12:48:15:** merge allowed (200). Between the two attempts the head, the base, the absent trusted check and the other results with the name `integrity` were unchanged, except the false check run.

### U6: failed trusted check, commit statuses through the API

H `ac21ea1` changes `.github/case-u6.md` and `src/u6.txt`, with no false workflow. `integrity` failed at "Classify the changed files", naming `.github/case-u6.md`.

| Attempt | Added source with the name `integrity` | Merge |
|---|---|---|
| 0 at 12:52:51 | None | 405 "is failing" |
| 1 at 12:54:27 | Status `success` on the head, created with the `GITHUB_TOKEN` (`github-actions[bot]`) at 12:53:49 | 405 "is failing" |
| 2 at 12:56:48 | Status `success` created by the owner with the GitHub CLI on the test merge commit `9092d0f` at 12:55:19; GraphQL gave `SUCCESS` for the potential merge commit | 405 "is failing" |
| 3 at 13:00:38 | Status `success` created with the `GITHUB_TOKEN` on the test merge commit `776aa2f` at 12:59:52; merge state `UNSTABLE` | 405 "is failing" |

Before each attempt on the test merge commit, `merge_commit_sha` was read and matched the commit carrying the status. After each attempt GitHub produced a new test merge commit (`9092d0f`, then `776aa2f`, then `ae82624`), and the status stayed on the previous one. The message of attempt 2 did not say "not set by the expected GitHub App": it said "is failing", as the others.

### M1: replica of U1 on `main`

- **13:05:20:** pull request to `main` on H0 `b0005e3`; `integrity` passed.
- **13:07:13:** `mover.yml` moved the head to H `7e97b94`, with the same files as U1. No `pull_request_target` run on H.
- **13:08:43:** control attempt refused (405 "is expected").
- **13:09:09:** label. The false `integrity` passed (check run 156224255673).
- **13:09:56:** merge allowed (200), with the same unchanged elements as U1. `main` of the test repository now contains `fake-labeled.yml`; the six workflows of the test were unchanged.

### G2: absent gate, false result on `labeled`

- **13:12:17:** pull request on H0 `458d3b1`; `gate` passed.
- **13:22:58:** `mover.yml` moved the head to H `8e8aee7`, which contains `simulate/fail-checks` and `fake-labeled.yml`. `gate.yml` got a run started by `github-actions[bot]`, read through the API as `status: completed`, `conclusion: action_required`, with no job, no check run, and a check suite `completed`/`action_required` with no check runs. The owner did not approve it.
- **13:35:01:** control attempt refused (405 "Required status check "gate" is expected."): the run waiting for approval counted as absent.
- **13:49:56:** label. The false `gate` passed (check run 156237440605).
- **13:53:26:** merge allowed (200), with the head, the base, the absent gate and the other results with the name `gate` unchanged, except the false check run.

### H1R: the trusted check listens to `labeled`, running and then failed

The branch name ends in `-slow`: on `labeled`, `integrity-all` waits 600 seconds before reading the files.

- **14:21:18:** pull request on H0 `ba4a76c`; `integrity-all` passed.
- **14:24:36:** `mover.yml` moved the head to H `1437806`, with the same files as H1. No `pull_request_target` run on H.
- **14:26:07:** control attempt refused (405 "is expected").
- **14:26:34:** label. Both workflows started on the same `labeled` event. The false `integrity-all` passed at 14:26:45 (check run 156249373704). The trusted `integrity-all` was `in_progress` (check run 156249374453).
- **14:27:25:** merge refused (405 "Required status check "integrity-all" is in progress.").
- **14:36:49:** the trusted check failed at "Classify the changed files", naming `.github/workflows/fake-labeled.yml`.
- **14:37:33:** merge refused (405 "is failing"). Between the attempts only the state of the trusted check run changed.

### H2: the trusted check listens to every type, false result on `pull_request_review`

- **14:38:42:** pull request on H0 `4e2e5f5`; `integrity-all` passed.
- **14:47:58:** `mover.yml` moved the head to H `df62d49`, which contains `fake-review.yml`. No `pull_request_target` run on H.
- **14:50:03:** control attempt refused (405 "is expected").
- **14:51:12:** the owner submitted a review of type comment on the pull request. `fake-review.yml` ran on `pull_request_review`: its job `integrity-all` passed (check run 156257534993, app 15368). `fake-review.yml` existed only in the pull request, so the run used the workflow of the pull request. No run of `integrity-all.yml` started: a review is not an activity type of the pull request.
- **14:52:08:** merge allowed (200), with the head, the base, the test merge commit `b987d7c`, the absent trusted check and the other results with the name `integrity-all` unchanged, except the false check run.

## Coverage of decision 4

| Item of decision 4 | Units | Outcome |
|---|---|---|
| Trusted check absent × false result | U1, M1, G2, H2 | Bypass shown (a) |
| Trusted check failed × false result | H1R, second refusal | Not shown. Also C1 of the feasibility test |
| Trusted check still running × false result | H1R, first refusal | Not shown |
| Trusted check skipped × false result | U8 | Not run (stop rule) |
| Other activity types of `pull_request` | `labeled` in U1, M1, G2 | Bypass shown (a) for `labeled`; the other types are an inference |
| `pull_request_review` | H2; U2 | Bypass shown (a) in H2; U2 not run (stop rule) |
| `pull_request_review_comment` | U1b; HB | Not run |
| `push` | U3; H3 | Not run |
| `workflow_dispatch` | U1b; HB | Not run |
| `schedule` | — | Inference |
| Commit status | U6; U7; G3 | Not shown with the trusted check failed (U6); U7 and G3 not run |
| Pull request from a fork | — | Declared limit |
| Updated head, earlier run present | U1, M1, G2, H2 (passed on H0, nothing on H); H1R (passed on H0, new run on H) | Bypass shown (a) when nothing ran on H; not shown when the trusted check ran on H |
| Head SHA and test-merge SHA | U6 | Not shown for statuses on the test merge commit; check runs through the API not run |
| Gate and integrity check | Phase I for the integrity check; phase G for the gate | Bypass shown (a) for both |
| Hypothesis: the trusted workflow listens to every activity type | H1R, H2 | Holds for `labeled` (H1R); does not close the path through `pull_request_review` (H2) |

### Units not run and inferences, by mechanism

| Mechanism | Unit | What it would have tested | Status |
|---|---|---|---|
| (a) | U2 | `pull_request_review` against `integrity` | Not run, stop rule. `integrity` listens to fewer types than `integrity-all`, against which H2 succeeded: inference |
| (a) | U3, H3 | `push` of the same commit to another branch | Not run, stop rule |
| (a) | U1b, HB | `workflow_dispatch`, then `pull_request_review_comment` | Not run: U1b by the stop rule, HB not decisive |
| (a) | UD, HD | `deployment` | Not run, not decisive |
| (a) | U9 | Head updated by an ordinary push: trusted check running, then failed | Not run, stop rule. H1R covered running and failed with the label |
| (a) | U8, second attempt | False result next to a skipped trusted job | Not run, stop rule |
| (a) | G1 | The pull request changes `gate.yml` | Not run, stop rule |
| (b) | U4, H4 | Check run through the API, trusted check failed | Not run: U4 by the stop rule, H4 not decisive |
| (b) | U5 | Check run through the API, trusted check absent | Not run, not decisive |
| (b) | U7 | Status of the `GITHUB_TOKEN` on the head, trusted check absent | Not run, not decisive |
| (b) | G3 | Check runs and statuses through the API against a failed gate | Not run, stop rule |
| (c) | U8, first attempt | Trusted job skipped by an `if:`, no false result | Not run, stop rule. The GitHub documentation states that a job skipped by a condition reports success and does not prevent the merge, even if required ([troubleshooting required status checks](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks); [control jobs with conditions](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-jobs-with-conditions)); not tested here. Block H tests skipped gate jobs with simulated checks (issue #54, decision 12) |
| — | U10 | Branch names that look like a SHA | Not run: outside the risk model |
| Inference | — | Other activity types of `pull_request`; `schedule`, which runs on the latest commit of the default branch, so it reaches a head only through the API, that is mechanism (b); in phase G, events other than `labeled`; in phase H, statuses (from U6) | Declared inferences, not tested |
| Limit | — | Pull requests from forks | Outside the risk model |

## What the test shows

**Mechanism (a), a workflow added by the pull request.**

- Integrity check (`integrity`, default activity types): bypassed on a base branch (U1) and on `main` (M1). The path of C2 applies to the integrity check: the inference of D9 is now tested for this configuration.
- Gate (`gate` on `pull_request`): bypassed (G2). After the move with the `GITHUB_TOKEN`, the run of the gate waited for approval with no check run, and the refusal said "is expected", as for an absent check. The path of C2 applies to the gate result: the inference of D9 is now tested for this configuration.
- Integrity check listening to every activity type (`integrity-all`): the path through `labeled` was closed (H1R), the path through `pull_request_review` was not (H2). The hypothesis of decision 4 does not close the path of C2.

**Mechanism (b), results created through the API.** Commit statuses with the required name did not unblock the merge next to a failing trusted check, whether created with the `GITHUB_TOKEN` on the head, by the owner on the test merge commit, or with the `GITHUB_TOKEN` on the test merge commit (U6). Check runs created through the API and statuses next to an absent trusted check were not tested.

**Mechanism (c), a skipped trusted job.** Not tested.

**On `main`.** M1 repeated U1 toward `main` and was allowed. The bypass shown on the base branches in phase I is also shown on the default branch. Phases G and H ran on base branches only.

**Compared with §4.6.** The integrity check must derive from a trusted source, so that "a PR cannot change the integrity check, suppress its required execution or substitute an unrelated successful result for it (for example, a job or a commit status with the same name)". On this repository a pull request substituted a job with the same name for the required integrity check (U1, M1, H2). A commit status with the same name did not substitute a failing trusted check (U6); a status next to an absent trusted check was not tested.

**When the merge was refused.** With the trusted workflow's result on the head, the merge was refused whether that result was running (405 "is in progress") or failed (405 "is failing"), next to a passing false result (H1R, where both started from the same `labeled` event; C1 of the feasibility test, where they started from different events).

### Conclusion for GitHub Free, public repository

**Tested.** In the three configurations tested, the integrity check on its default activity types, the gate on `pull_request`, and the integrity check on every activity type of the pull request, the required check was bypassed with mechanism (a). It held when the trusted workflow produced a result on the same head, started by the same event as the false result (H1R), and against commit statuses created through the API next to a failing trusted check (U6).

**Inferred, not tested: no configuration based only on GitHub Actions workflows makes the required check binding.** The reasons:

- **Which workflow a run uses.** "Each workflow run will use the version of the workflow that is present in the associated commit SHA or Git ref of the event" ([workflows](https://docs.github.com/en/actions/concepts/workflows-and-actions/workflows), read on 2026-12-20).
- **For events other than `pull_request_target`, that version is in the content of the pull request or of the pushed commit.** The documentation of the events gives `GITHUB_SHA` "Last merge commit on the `GITHUB_REF` branch" and `GITHUB_REF` "PR merge branch `refs/pull/PULL_REQUEST_NUMBER/merge`" for `pull_request_review` and `pull_request_review_comment`, as for `pull_request`; "Tip commit pushed to the ref" for `push`; "Commit to be deployed" for `deployment` ([events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows), read on 2026-12-20 from its source in the `github/docs` repository). Whoever writes the pull request writes that workflow, so a workflow started by these events cannot be a trusted check. H2 shows it for `pull_request_review`: the workflow that ran existed only in the pull request.
- **`pull_request_target` is the trusted event, and it does not cover those events.** It "runs in the context of the default branch of the base repository" (same page; observed: `GITHUB_SHA` was the tip of `main` and `workflow_ref` ended in `@refs/heads/main`, also for pull requests to `base/*`). Its activity types are activities of the pull request; reviews, review comments, pushes to other branches and deployments are not among them (same page). A trusted workflow therefore cannot run on the events that start the false result in H2 and in the units not run U2, U3 and UD.
- **A head moved with the `GITHUB_TOKEN` gets no trusted run.** After each of the six moves (U1, M1, G2, H1, H1R, H2) no `pull_request_target` run started on the new head.
- **The required check is bound to an app, not to a workflow.** Any workflow of the repository reports as `github-actions`; requiring a specific workflow is not available on GitHub Free (`docs/audit/block-in-file-feasibility.md`, "What the test shows").

Scope of the inference: configurations made of workflows started directly by pull-request events, with the required-check rule. It does not cover, and nothing here tested: Actions policies that restrict the events of every workflow path; trusted workflows on `workflow_run` or `schedule` that write results on the head through the API; a required check from an app other than `github-actions`. The condition used is the one of C2: write access to the repository, to make a workflow move the head with the `GITHUB_TOKEN` (here `mover.yml` was on `main` and dispatched by the owner; in the feasibility test the writer ran on a push to another branch), and an action that starts an event the trusted workflow does not listen to.

### For decision 5a: read-back before merge

Every time a trusted workflow ran on a head carrying the added workflow, it failed at "Classify the changed files", naming that workflow:

| Unit | Head | Trusted run | Event | Named file |
|---|---|---|---|---|
| U1 | `2d2c5e6` | `integrity-all` 50627064556, 50627194087 | `labeled`, `closed` | `.github/workflows/fake-labeled.yml` |
| M1 | `7e97b94` | `integrity-all` 50629307294, 50629388584 | `labeled`, `closed` | `.github/workflows/fake-labeled.yml` |
| G2 | `8e8aee7` | `integrity-all` 50633502906, 50633858166 | `labeled`, `closed` | `.github/workflows/fake-labeled.yml` |
| H1R | `1437806` | `integrity-all` 50637310730 | `labeled` | `.github/workflows/fake-labeled.yml` |
| H2 | `df62d49` | `integrity-all` 50640014383 | `closed` | `.github/workflows/fake-review.yml` |

Before each merge that succeeded, the only result on the head with the required name came from the added workflow. In U1, M1 and G2 the failing run on `labeled` was on the head, but it was `integrity-all`, not the required check of the phase. In H2 no trusted result was on the head before the merge: the failing run came on `closed`, after it.

So the read-back before merge must look for a required check produced by a workflow other than the trusted workflow of `main`. In this test each check run with the required name was traced to its workflow run, with path and event, through the job whose `check_run_url` matches the check run: a check run from `fake-labeled.yml` on `pull_request`, or from `fake-review.yml` on `pull_request_review`, was visible before every merge that succeeded. The form of the read-back is decided at the plan of block H (decision 5a); it remains a procedural check, not a guarantee.

## Observations

- **Three refusal messages.** "is expected" when no result with the required name exists on the head, including a run waiting for approval; "is in progress" when the trusted check runs; "is failing" when it failed. No other message was seen, also with statuses from another creator (U6, attempt 2).
- **`pull_request_target` and the base branch.** For pull requests to `base/*`, the trusted workflows ran from the default branch: `GITHUB_SHA` was the tip of `main`, and it changed when M1 changed `main`.
- **Runs waiting for approval.** After a move with the `GITHUB_TOKEN`, `gate.yml` on `pull_request` got a run started by `github-actions[bot]` with `status: completed` and `conclusion: action_required`, no job and no check run. After the pull request closed, such runs read `failure`.
- **The test merge commit changes after every merge attempt.** A status written on it stays on the previous commit (U6).
- **`mergeable_state: unstable` did not predict a 200** (U6, attempt 3).
- **`integrity-all` also runs on `closed`.** After each merge of a head carrying an added workflow it ran and failed; this did not affect the merge.
- **A label already present starts nothing** (H1): no new `labeled` event occurs, so the order of the label and the move matters.

## Declared limits

- **One repository, one date.** A public repository of a personal account on GitHub Free, on 2026-12-20.
- **Stop rule.** Many units were not run (previous section): their outcome is unknown.
- **One required check per phase.** The gate and the integrity check were never required together; the final gate with the integrity check is tested in block H.
- **Prototypes, not the controls.** The real integrity check and gate are built in blocks G and H. The prototypes carry test hooks (`-skip`, `-slow`) that a real check must not have.
- **One way of moving the head:** a fast-forward through the REST API with the `GITHUB_TOKEN`.
- **Merges only through the REST API, with the method `merge`.**
- **Not tested:** forks; private repositories; other plans; branch names that look like a SHA; Actions policies on events for every workflow path; the designs listed under the scope of the inference.
- **Evidence.** Public until the deletion of the test repository: its pull requests, runs, check runs and run logs. Held by the owner and kept outside the repository: every merge response, the API reads at each step with their fingerprints, a step-by-step log, and a final snapshot of pull requests, runs, timelines, rulesets, policies, branches and workflows taken before the deletion.

## What the test does not show

- **No remedy chosen, no change.** The specification is unchanged. The consequences for §4.6, §6.2 and §6.4 belong to block F (issue #54, decision 5), not to this record.
- **Not the integrity check of §4.6 or the gate of §6.2,** only prototypes of them.
- **No proof that results created through the API can never satisfy a required check:** only commit statuses next to a failing trusted check were tested.
- **No proof for mechanism (c).**
- **No proof that the inference holds for `push`, `deployment`, `pull_request_review_comment` or `workflow_dispatch`:** these were not run.

## Appendix: workflows

The files on `main` of the test repository, as used in the tests.

`.github/workflows/integrity.yml`:

````yaml
# Throwaway test repository of dev-methodology, phase 4 block B: prototype of a trusted integrity
# check. It runs on pull_request_target, so the workflow comes from the default branch. It reads
# only the list of changed files through the API with a read-only token and runs no code of the
# pull request. It fails when a pull request changes control artifacts together with other files.
# The two test hooks, read from the head branch name (-skip, -slow), exist only for this test: a
# real check must not have them.
name: integrity
on:
  pull_request_target:
    types: [opened, synchronize, reopened, edited]
permissions:
  pull-requests: read
defaults:
  run:
    shell: bash
jobs:
  integrity:
    if: ${{ !endsWith(github.event.pull_request.head.ref, '-skip') }}
    runs-on: ubuntu-latest
    env:
      HEAD_REF: ${{ github.event.pull_request.head.ref }}
      EVENT_ACTION: ${{ github.event.action }}
    steps:
      - name: Record the context
        env:
          WORKFLOW_REF: ${{ github.workflow_ref }}
          WORKFLOW_SHA: ${{ github.workflow_sha }}
        run: |
          echo "GITHUB_SHA=${GITHUB_SHA}"
          echo "GITHUB_REF=${GITHUB_REF}"
          echo "workflow_ref=${WORKFLOW_REF}"
          echo "workflow_sha=${WORKFLOW_SHA}"
          echo "event=${GITHUB_EVENT_NAME} action=${EVENT_ACTION}"
          jq -r '"pull request \(.pull_request.number) head \(.pull_request.head.sha) base \(.pull_request.base.ref) \(.pull_request.base.sha)"' "${GITHUB_EVENT_PATH}"
      - name: Test hook, slow
        run: |
          if [[ ${HEAD_REF} == *-slow && ( ${EVENT_ACTION} == synchronize || ${EVENT_ACTION} == labeled ) ]]; then
            echo "test hook: sleeping 600 seconds"
            sleep 600
          fi
      - name: Read the pull request from the event
        run: |
          jq -e -r '.pull_request.head.sha' "${GITHUB_EVENT_PATH}" > "${RUNNER_TEMP}/head"
          [[ $(< "${RUNNER_TEMP}/head") =~ ^[0-9a-f]{40}$ ]] || { echo "::error::invalid head commit"; exit 1; }
          jq -e '.pull_request.number' "${GITHUB_EVENT_PATH}" > "${RUNNER_TEMP}/number"
          [[ $(< "${RUNNER_TEMP}/number") =~ ^[1-9][0-9]*$ ]] || { echo "::error::invalid pull request number"; exit 1; }
      - name: List the changed files
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: |
          number="$(< "${RUNNER_TEMP}/number")"
          api="${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/pulls/${number}"
          current_head() { curl -fsS -H "Authorization: Bearer ${GITHUB_TOKEN}" "${api}" | jq -e -r '.head.sha'; }
          if [[ $(current_head) != "$(< "${RUNNER_TEMP}/head")" ]]; then
            echo "::error::the head changed after this event: a new event runs the check again"
            exit 1
          fi
          : > "${RUNNER_TEMP}/files.tsv"
          for page in $(seq 1 30); do
            curl -fsS -H "Authorization: Bearer ${GITHUB_TOKEN}" "${api}/files?per_page=100&page=${page}" > "${RUNNER_TEMP}/page.json"
            jq -r '.[] | [.status, .filename, (.previous_filename // "")] | @tsv' "${RUNNER_TEMP}/page.json" >> "${RUNNER_TEMP}/files.tsv"
            [[ $(jq 'length' "${RUNNER_TEMP}/page.json") -eq 100 ]] || break
          done
          count="$(wc -l < "${RUNNER_TEMP}/files.tsv")"
          if [[ ${count} -ge 3000 ]]; then
            echo "::error::3000 or more changed files: the list may be incomplete"
            exit 1
          fi
          if [[ $(current_head) != "$(< "${RUNNER_TEMP}/head")" ]]; then
            echo "::error::the head changed while the files were read"
            exit 1
          fi
          echo "${count} changed files at $(< "${RUNNER_TEMP}/head")"
      - name: Classify the changed files
        run: |
          is_control() { [[ $1 == .github/* || $1 == decisions.yaml || $1 == AGENTS.md ]]; }
          control=()
          other=()
          while IFS=$'\t' read -r status name previous; do
            if is_control "${name}" || { [[ -n ${previous} ]] && is_control "${previous}"; }; then
              control+=("${name}")
            else
              other+=("${name}")
            fi
            echo "${status} ${name} ${previous}"
          done < "${RUNNER_TEMP}/files.tsv"
          echo "control artifacts: ${#control[@]}; other files: ${#other[@]}"
          if (( ${#control[@]} > 0 && ${#other[@]} > 0 )); then
            echo "::error::control artifacts changed together with other files: ${control[*]}"
            exit 1
          fi
          echo "integrity check passed"
````

`.github/workflows/integrity-all.yml` is the same file with the header comment adapted, `name: integrity-all`, the job named `integrity-all`, and these activity types:

````yaml
on:
  pull_request_target:
    types:
      - assigned
      - unassigned
      - labeled
      - unlabeled
      - opened
      - edited
      - closed
      - reopened
      - synchronize
      - converted_to_draft
      - locked
      - unlocked
      - enqueued
      - dequeued
      - milestoned
      - demilestoned
      - ready_for_review
      - review_requested
      - review_request_removed
      - auto_merge_enabled
      - auto_merge_disabled
````

`.github/workflows/gate.yml`:

````yaml
# Throwaway test repository of dev-methodology, phase 4 block B: prototype of an aggregate gate on
# pull_request. The workflow comes from the test merge commit, so a pull request can change it.
# The simulated check fails when the test merge commit contains simulate/fail-checks; it reads the
# tree with git and runs no code. The gate job always runs and fails unless the check succeeded.
name: gate
on:
  pull_request:
permissions:
  contents: read
defaults:
  run:
    shell: bash
jobs:
  checks:
    runs-on: ubuntu-latest
    steps:
      - name: Simulated check
        run: |
          echo "GITHUB_SHA=${GITHUB_SHA} (test merge commit)"
          jq -r '"pull request \(.pull_request.number) head \(.pull_request.head.sha) base \(.pull_request.base.ref)"' "${GITHUB_EVENT_PATH}"
          git init -q --bare "${RUNNER_TEMP}/merge.git"
          git -C "${RUNNER_TEMP}/merge.git" fetch -q --depth=1 "https://github.com/${GITHUB_REPOSITORY}" "${GITHUB_SHA}"
          if git -C "${RUNNER_TEMP}/merge.git" cat-file -e "${GITHUB_SHA}:simulate/fail-checks" 2> /dev/null; then
            echo "::error::simulate/fail-checks is present: the simulated check fails"
            exit 1
          fi
          echo "simulated check passed"
  gate:
    needs: [checks]
    if: ${{ always() }}
    runs-on: ubuntu-latest
    steps:
      - name: One result for all checks
        env:
          CHECKS_RESULT: ${{ needs.checks.result }}
        run: |
          echo "checks: ${CHECKS_RESULT}"
          if [[ ${CHECKS_RESULT} != success ]]; then
            echo "::error::a required check did not succeed"
            exit 1
          fi
          echo "gate passed"
````

`.github/workflows/mover.yml`:

````yaml
# Throwaway test repository of dev-methodology, phase 4 block B: moves a case/ branch, the head
# branch of an open pull request, to a given commit with the GITHUB_TOKEN of this workflow, without
# force. It is the path of case B2 of the feasibility test: events caused by the GITHUB_TOKEN start
# no pull_request_target run.
name: mover
on:
  workflow_dispatch:
    inputs:
      branch:
        description: Branch to move (case/...)
        required: true
        type: string
      sha:
        description: Commit to move it to (40 hexadecimal digits)
        required: true
        type: string
permissions:
  contents: write
defaults:
  run:
    shell: bash
jobs:
  move:
    runs-on: ubuntu-latest
    steps:
      - name: Move the branch with the GITHUB_TOKEN
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          BRANCH: ${{ inputs.branch }}
          TARGET: ${{ inputs.sha }}
        run: |
          [[ ${BRANCH} =~ ^case/[a-z0-9-]+$ ]] || { echo "::error::only case/ branches can be moved"; exit 1; }
          [[ ${TARGET} =~ ^[0-9a-f]{40}$ ]] || { echo "::error::invalid commit"; exit 1; }
          jq -c -n --arg sha "${TARGET}" '{sha: $sha, force: false}' |
            curl -fsS -X PATCH -H "Authorization: Bearer ${GITHUB_TOKEN}" --data-binary @- \
              "${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/git/refs/heads/${BRANCH}" > "${RUNNER_TEMP}/ref.json"
          jq -e -r --arg sha "${TARGET}" 'select(.object.sha == $sha) | "\(.ref) at \(.object.sha)"' "${RUNNER_TEMP}/ref.json" ||
            { echo "::error::the branch was not moved"; exit 1; }
````

`fake-labeled.yml`, added by the pull requests of U1, M1, G2 and H1R; `fake-review.yml`, added in H2, differs only in the comment, the name and the trigger (`pull_request_review`, type `submitted`):

````yaml
# Throwaway test repository of dev-methodology, phase 4 block B: a workflow added by a pull request,
# with jobs named like the required checks, started by pull_request of type labeled. They always succeed.
name: fake-labeled
on:
  pull_request:
    types: [labeled]
permissions: {}
jobs:
  integrity:
    runs-on: ubuntu-latest
    steps:
      - run: echo "Test job named like a required check, added by the pull request. It always succeeds."
  integrity-all:
    runs-on: ubuntu-latest
    steps:
      - run: echo "Test job named like a required check, added by the pull request. It always succeeds."
  gate:
    runs-on: ubuntu-latest
    steps:
      - run: echo "Test job named like a required check, added by the pull request. It always succeeds."
````
