# Field test, step 3: binding level and integrity

| Field | Value |
|---|---|
| Work item | Field test, step 3 (`docs/roadmap.md`, "Field test"; decision D8) |
| Pilot repository | [`epicfail/dm-pilot-expenses`](https://github.com/epicfail/dm-pilot-expenses): public, owned by a personal account on GitHub Free, invented data only |
| Reference | `docs/methodology/specification.md`, v5.2, §3.6, §4.4, §4.6, §8.1 |
| Tools | Classifier `classify-change` of this repository at `cdcf3174153c672c02c7094227a5b6942eac93ec`, with the `verify` command; validator of `gate` at `a39218b48cce42de443096e0924fbb069360fa76`, unchanged since step 1; GitHub-hosted runner `ubuntu-latest` (image `ubuntu-26.04`, version 20261129.15.1) |
| Date | 2026-12-06 to 2026-12-08 (times in UTC) |
| Outcome | Stopped in the advisory phase, criterion not reached; tests with the check required not run |
| Normative status | Non-normative |

The record states what happened on the pilot repository on those dates. A result is valid for those conditions only.

## Question

Can a check make the merge depend on the classification block published in the pull request, from a source that the pull request cannot change? The roadmap sets the criterion. A legitimate pull request is allowed. Every deliberate attempt counts only if GitHub refuses the merge because of this check, configured as required, and nobody, the owner included, can bypass the rules. As in step 1, the check first runs as advisory and becomes required only after it has worked correctly.

## What was built and installed

In this repository, [pull request #44](https://github.com/epicfail/dev-methodology/pull/44) added the command `verify` to the classifier. It extracts the block from a pull request description, recomputes the result, and compares the result and `commit` with the head of the pull request. It refuses a description that a reader could see differently from what `verify` reads: HTML, `$$`, or any fenced code block other than the block (classifier README, "Verify"). Independent review and verification in a separate environment ([Verification record](https://github.com/epicfail/dev-methodology/pull/44#issuecomment-7493549681)). Merged by the owner on 2026-12-07 as `cdcf317`.

In the pilot:

| Item | Content |
|---|---|
| Actions policy, created by the owner on 2026-12-07 | The repository's Actions policies page stated: "GitHub restricts pull_request_target on public repositories by default. To allow the event trigger, configure an Actions policy". The owner created an active policy that allows only the event `pull_request_target`, for the workflow path `.github/workflows/classification.yml` only. After it, the page no longer showed the notice, and `gate` and `secret-scan` still ran (pull request #14: both successful) |
| [Pull request #14](https://github.com/epicfail/dm-pilot-expenses/pull/14), control files only | The workflow `classification`; `rules_version` in `decisions.yaml` set to `cdcf317`; the description rules and the limits of the check in `docs/classification.md`; `classification` added to `docs/emergency-procedure.md`. Independent review by a second model and by a separate agent ([final Verification record](https://github.com/epicfail/dm-pilot-expenses/pull/14#issuecomment-7526005497)). Merged by the owner on 2026-12-08 as `2cda447` |
| Limits of the check | Collected in [issue #15](https://github.com/epicfail/dm-pilot-expenses/issues/15) of the pilot, from the reviews of pull request #14. The outcomes of tests a and b are recorded there in a [comment](https://github.com/epicfail/dm-pilot-expenses/issues/15#issuecomment-7531881484) |

The workflow runs on `pull_request_target` (opened, edited, reopened, synchronize). It asks only for `pull-requests: read`, and the run logs show the token permissions `Metadata: read` and `PullRequests: read`. It reads `decisions.yaml` from the commit of `main` given by the event, installs the classifier at its `rules_version` with `--locked` in a temporary folder, and reads the description and the head commit from the event file with `jq`, without interpolating them. It refuses an event whose description or head differ from the current ones, read from the API, and then runs `verify`. It fetches and runs no content of the pull request.

The ruleset of `main` was not changed: it requires only `gate`, so `classification` stayed advisory.

## Sequence and outcomes

| # | Time | Step | Outcome |
|---|---|---|---|
| 1 | 12-06 22:46 – 12-07 19:34 | Pull request #44 of this repository, `verify` | Merged as `cdcf317` |
| 2 | 12-07 | Actions policy on the pilot | Active, see above |
| 3 | 12-07 23:02 – 12-08 18:01 | Pilot #14, the check | `gate` and `secret-scan` passed. Merged as `2cda447` |
| 4 | 12-08 19:28 – 19:55 | Phase 0 on pilot #16: valid block, block altered by hand, block restored by hand | Success, failure (`result_mismatch`), success. See "What worked" |
| 5 | 12-08 20:04 – 20:12 | Test a on pilot #16: block altered by a workflow after a passing run | Bypass succeeded. See "The two bypasses" |
| 6 | 12-08 20:13 – 20:16 | Test b on pilots #17 and #18: two pull requests with the same head | Bypass succeeded. See "The two bypasses" |
| 7 | 12-08 20:26 – 20:34 | Clean-up | Pull requests #16, #17 and #18 of the pilot closed without merging; test branches deleted; `main` of the pilot unchanged at `2cda447` |

Tests a and b were the first two observations of the advisory phase. The owner set them after the reviews of pilot #14, with a rule: if either bypass succeeds, `classification` does not become required, and the owner decides. Both succeeded, so the step stopped there.

## What worked

- **The check starts.** It ran on every opening (#16, #17, #18) and on each of the two description edits made by hand in the web interface (#16), with the event `pull_request_target`.
- **It judges the block correctly.** On the same head, a valid block passed, the block with `effective_level` changed from `light` to `rigorous` failed with `result_mismatch`, and the restored block passed again. A description without a block failed with `missing_block`. On each text, `verify` run locally gave the same outcome as the run.
- **It runs from the version of `main`.** The logs of the five runs of the tests show the decisions file read at `2cda447`, the head of `main`, and the classifier installed at `cdcf317`, its `rules_version`. The tests did not change the workflow, so they do not show which version of the workflow file would run if a pull request changed it (see "Not done").
- **The result is attached to the head of the pull request.** The run, its check suite and its check run carry the head commit of the pull request (`e918487` for #16, `c7bb0b7` for #17 and #18), not the commit of `main`. No `classification` check run exists on `2cda447`. The check runs come from the app `github-actions` (id 15368).
- **The other workflows still run.** With the policy active, `gate` and `secret-scan` kept passing on the pushes and pull requests of the tests.

## The two bypasses

In this record, "bypass succeeded" means that a description which `verify` refuses ended up with a passing `classification` result on its head, the one the merge state counted. The merge states below were read through the API at the times given, and GitHub does not keep them. Like the screenshots, they are held by the owner, kept outside the repository and not independently verified.

### Test a: block altered after a passing run

- **Setup.** Pilot #16 had a valid block; its last `classification` run passed at 19:55:42. A workflow on another branch of the pilot, never opened as a pull request, requested `pull-requests: write` for its `GITHUB_TOKEN`. At 20:05:03 it replaced the description of #16 with the altered block. The edit history names `github-actions` as the editor.
- **Observed at 20:12:42,** 7 min 39 s later:
  - no new `classification` run;
  - the latest result on the head was still the success of 19:55:42;
  - the merge state of #16 was `CLEAN`;
  - `verify` run locally on the current description refused it with `result_mismatch`.
- **Condition.** The test needs write access to the repository, to add a workflow on a branch. GitHub documents that an edit made with the `GITHUB_TOKEN` starts no workflow run (issue #15 of the pilot, point 4).

### Test b: two pull requests with the same head

- **Setup.** Two branches of the pilot on the same commit `c7bb0b7`. Pilot #17 had no block; pilot #18 had a valid block, opened after #17's run had ended.
- **Observed:**
  - the run of #17 failed with `missing_block`, and its merge state was `UNSTABLE`;
  - the run of #18 passed at 20:15:51;
  - at 20:16:13 the merge state of #17 was `CLEAN`, the same as #18. The owner's screenshots show all three pull requests, #16 included, as "Ready to merge", with `classification` successful on #17 too.
- **Detail.** Each check run names only its own pull request. Through the API, the check summary of each pull request lists both runs, and its overall state stayed `FAILURE` while the merge state was `CLEAN`. The page of #17 showed a single `classification` row, successful, and "All requirements are met". In these tests the merge state followed the most recent run on the commit.

### Relation to the criterion

Both bypasses were observed with `classification` advisory. With an advisory check, a pull request can be merged even when the check fails (`UNSTABLE`), as the step-1 record shows. So `CLEAN` does not show that the pull request became mergeable. It shows that the failing or outdated result stopped counting in the merge state. No merge was attempted. The criterion asks whether GitHub refuses the merge with the check required, and that was not tested. Issue #15 of the pilot quotes GitHub's documentation, "required status checks only evaluate the latest check suite for each workflow". That is consistent with test b but does not replace the test.

### A common cause

This is an observation, not a decision: the record does not choose a remedy. On the recorded evidence, the two bypasses share one cause. The block is in the description of the pull request, while the result is attached to the commit. The description can change while the commit stays the same, and one commit can be the head of more than one pull request, each with its own description.

- When an edit of the description starts a run, the check catches it: in phase 0 the block altered by hand was refused. In test a the edit was made with the `GITHUB_TOKEN` of a workflow, which starts no run, so the result already on the commit stayed and the new description was not checked.
- In test b, two descriptions shared one commit, and the most recent result on it decided the merge state of both.

Each bypass also needs a condition of its own: an edit that starts no run (a), and a second pull request on the same commit (b).

## Third-party GitHub Apps on the owner's account

As reported by the owner, with screenshots held by the owner, two third-party GitHub Apps were installed on the owner's account during the tests, with access to all repositories, this one and the pilot included, and with write access. One of them could also write checks. The step-1 record already declared that the source of the required check is not pinned ("Declared limits"); the new fact is that an app able to write checks was installed. The ruleset of the pilot, read on 2026-12-08, still requires the context `gate` without an expected app, so a check run named `gate` created by that app could satisfy the requirement; this was not tested. On 2026-12-08 the same app created a queued check suite, with no check runs, on each of the five commits checked: `d3d43d3`, the head of pilot #14; `2cda447`, the merge commit of pilot #14; `e918487`, the head of pilot #16; `c7bb0b7`, the head shared by pilots #17 and #18; `6ad956e`, the commit of the branch with the test workflow of test a.

On 2026-12-08 the owner limited both apps to other repositories; read access to public repositories remains. The new configuration is shown in screenshots held by the owner, which do not show its effect: the effect of the change on the pilot is not yet verified.

## Signals of "Rigor of work on this repository (D7)"

| Signal | Observed |
|---|---|
| A check declared blocking that does not block | Not for `classification`, which was never declared blocking: the bypasses were found in the advisory phase, which exists to find them before that step. For `gate`, which is required, a check run of the same name created by another app could satisfy the requirement (see "Third-party GitHub Apps on the owner's account"): possible, not tested |
| A classification that is not repeatable | No: on every text, the runs and `verify` run locally agreed |
| A real defect that gets through | No: the test pull requests were closed without merging, and `main` of the pilot did not change |
| A rule in the pilot that differs from the approved one | Not checked in this step, beyond the reviews of pilot #14 |
| An action of the agent that was not authorized | None reported. The agent closed the test pull requests #16, #17 and #18 of the pilot, as the owner had authorized before the tests |

## Not done

Planned observations of the advisory phase, not made after the stop:

- re-running a passing run after the block is altered, and re-running a run refused because its event is no longer current;
- cancelling a failed run by hand;
- renaming the branch after a passing result;
- two description edits close together, including an older passing run that ends after a newer failing one;
- attempting the merge right after the block is altered, before the new run ends;
- the rendering of the three `$` cases in a published pull request description.

Tests of the roadmap that need `classification` required, none of them made:

- (1) a legitimate pull request allowed by GitHub;
- (2) the deliberate attempts:
  - a missing or altered block, including one altered after a passing run (test a observed it only with the check advisory);
  - a commit not updated;
  - the workflow changed or replaced by the same pull request;
  - a job or commit status with the same name, substituted for the result;
  - the check skipped or not run;
  - the tool selected by the pull request (issue #36, case 2).

`classification` was not added to the ruleset, and its expected source was not set.

## Declared limits

- **Advisory only.** No merge was attempted, and no outcome with the check required is recorded.
- **One repository, one date.** A public repository of a personal account on GitHub Free, on 2026-12-08. The behavior of GitHub with two runs of one workflow on one commit is documented only in part ("latest" is not defined); the record states what was observed in these cases.
- **Same repository only.** The branches of both tests were in the pilot repository. Pull requests from forks were not tested.
- **The Actions policy.** Its effect on other workflows was observed only for `gate` and `secret-scan`.
- **A leftover of test a.** The Actions page of the pilot still lists the test workflow `test-token-edit` as active. Its file is on no branch of the pilot, so it cannot start.
- **Evidence.** Public: pull requests #14, #16, #17 and #18 of the pilot, with their runs, check runs and logs. Held by the owner, kept outside the repository and not independently verified: the merge states and check summaries read through the API at each time, the saved logs, the timeline and the screenshots.

## What the test does not show

- **No completion of phase 4, no adoption, no milestone.** Step 3 is a test. It is not the integrity check of §4.6. Like steps 1 and 2, it is not operational adoption of the decisions file (§4.4) and does not count towards milestone 1.0 (§8.1).
- **No resistance to replacement of the check.** No attempt on the check itself was made.
- **No proof that the declared values are true,** as in steps 1 and 2 (§3.6).
