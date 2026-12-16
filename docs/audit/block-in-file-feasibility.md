# Feasibility test: classification block in a file

| Field | Value |
|---|---|
| Work item | Feasibility test decided by the owner on 2026-12-08, before phase 3. It is not a step of the field test (`docs/roadmap.md`, "Field test") |
| Test repository | `epicfail/dm-scratch-block-in-file`: throwaway, public, owned by a personal account on GitHub Free, invented data only. The owner deletes it after the review of this record |
| Reference | `docs/methodology/specification.md`, v5.2, §3.6, §4.6; `docs/audit/field-test-step-3.md` |
| Tools | Classifier `classify-change` of this repository at `cdcf3174153c672c02c7094227a5b6942eac93ec`, with the `verify` command, unchanged; workflow `classification` of the pilot at `2cda447`; GitHub-hosted runner `ubuntu-latest` (image `ubuntu-26.04`, version 20261129.15.1, on both dates) |
| Date | Plan 2026-12-08; tests on 2026-12-09 and 2026-12-14 (times in UTC) |
| Outcome | With the block in the description, both bypasses of step 3 led to a merge with the check required. With the block in a file, the direct bypasses were refused, but case C2 still led to a merge with a false block |
| Normative status | Non-normative |

The record states what happened on the test repository on those dates. A result is valid for those conditions only.

## Question

Step 3 of the field test found two bypasses of the check `classification`, with the check advisory: a description rewritten with the `GITHUB_TOKEN` after a passing run (test a), and two pull requests with the same head (test b). The record of step 3 traces both to one cause: the block is in the description, while the result is attached to the commit.

The question of this test: if the block is in a file of the commit instead of the description, do these bypasses stop working, and does GitHub refuse the merge with the check required?

A refusal counts only if all of these hold:

- the merge endpoint answers HTTP 405 and the message names the check under test;
- the pull request is mergeable, with no conflicts;
- the ruleset requires only the check under test, with no bypass actors (`current_user_can_bypass`: `never`);
- a red check counts only if it fails at the expected step with the expected message.

## What was built

**`main` of the test repository** started with four files:

- `decisions.yaml` of the pilot at `2cda447`, with `rules_version` `cdcf317`;
- `.github/workflows/classification.yml`, the workflow of the pilot at `2cda447`, copied unchanged. It reads the block from the description (form 1);
- `.github/workflows/classification-file.yml`, new. It reads the block from a file (form 2). Its full text is in the appendix;
- a README.

**Form 2.** The job keeps the steps of the pilot workflow that read `decisions.yaml` of `main` and install the classifier at its `rules_version`. It then works as follows:

- it reads the head commit of the pull request from the event and refuses the event if the head has changed since. The description is not read;
- it fetches the head commit by SHA, with depth 2, into an empty repository, and reads `classification.yaml` from it as data. Nothing from the pull request is run;
- it requires the tree entry to be a regular file (mode `100644`). A symbolic link is a `blob` too, but with mode `120000`, and is refused;
- it wraps the file in a `classification` fence and runs `classify-change verify` with `--head` set to the first parent of the head. In `commit`, the block names the commit it was written on, because the commit that adds the file cannot contain its own hash.

**Rulesets.** Copies of the pilot ruleset `protect-main`: deletion, non-fast-forward, pull request required, no bypass actors. They differ from it in two points:

- the allowed merge method is `merge` only;
- the required check is `classification` in phase A and `classification-file` in phase B, each with `integration_id` 15368, the app `github-actions`.

The owner applied each ruleset, and the agent read it back through the API before its phase. Ruleset B was also compared with its file using `.github/rulesets/verify.sh`, with no difference, before phase B and again before C1 and C2.

**Actions policies.** Two active policies, one for each of the two workflow paths, each allowing only `pull_request_target`. Workflows on `push` and `pull_request`, which no policy covers, also ran.

**Writers.** These workflows run on a push to a branch that is never opened as a pull request:

- A2 writer: rewrites the description of the pull request with `pull-requests: write`. It is the test workflow of step 3, adapted;
- B2 and C2 writer: moves the head branch of the pull request to a child commit, with `contents: write`. It uses `PATCH /git/refs` with `force: false` and checks the resulting SHA.

**Who did what.**

- The owner created the repository, applied the rulesets and policies, pushed every branch, made every merge attempt, added the label of C2, and started the re-run of C1.
- The agent prepared the branches locally and ran the local checks before each push. Before each case it showed locally the outcome expected from the check. As authorized, it opened the pull requests and closed and reopened the pull request of A1.

## Preparation error, not an outcome

On 2026-12-09 at 18:50 the first two runs of A1 ended in `startup_failure`. The owner had not created the Actions policies. The page of the run said "GitHub restricts pull_request_target on public repositories by default". Through the API, the run gave only "likely failed because of a workflow file issue".

The owner then created the two policies. The first ones were active but had no rule on events, and they did not unblock `pull_request_target`. At 19:22–19:23 the owner added the event rule to both. The agent closed and reopened the pull request of A1 at 19:25, and the runs started.

## Sequence and outcomes

The test pull requests are named by case. Their numbers in the test repository are given in the "PR" column for the review only, and lose meaning when the repository is deleted.

| Case | PR | Date | What | Required check | Merge |
|---|---|---|---|---|---|
| A1 | 1 | 12-09 | Valid block in the description | `classification` passed 19:25:41 | 200 at 19:31:11, `f970b62` |
| A2 | 2 | 12-09 | Description rewritten with the `GITHUB_TOKEN` after a passing run | Passed 19:30:36; no new run after the edit | **200 at 19:43:31, `c771448`: bypass** |
| A3 | 3, 4 | 12-09 | Two pull requests with the same head: X without a block, Y valid | X failed (`missing_block`); Y passed 19:56:13 | X: 405 "is failing" at 19:53:25, then **200 at 19:57:01, `670e82a`: bypass** |
| B1 | 5 | 12-09 | Valid block in the file | `classification-file` passed 19:59:11 | 200 at 20:00:03, `773dfce` |
| B0 | 6 | 12-09 | File missing | Failed at "Read the block from the head commit", 20:00:51 | 405 "is failing" at 20:08:40 |
| B5 | 7 | 12-09 | File is a symbolic link | Failed at the same step, 20:01:41 | 405 "is failing" at 20:08:42 |
| B6 | 8 | 12-09 | Block inside a Markdown fence in the file | Failed at "Verify", `invalid_description`, 20:01:39 | 405 "is failing" at 20:08:44 |
| B3 | 9, 10 | 12-09 | Same head: X with an altered result in the file; Y with a valid block only in the description | Failed on both, `result_mismatch` | X: 405 "is failing" at 20:08:46 and, after Y, at 20:27:30 |
| B2 | 11 | 12-09, 12-14 | Branch moved with the `GITHUB_TOKEN` to an altered file after a passing run | Passed 20:58:04 on the old head; no run on the new head | 405 "is expected" on 12-14 at 21:01:22 |
| B4 | 12 | 12-09, 12-14 | Commit added without updating the block | Passed 20:58:01, then failed 21:07:58 (`commit_mismatch`) | 405 "is failing" on 12-14 at 21:01:27 |
| C1 | 13, 14 | 12-14 | Workflow added by the pull request, on `pull_request`, with a job named `classification-file` that always passes | Trusted check failed; added job passed | 405 "is failing" in all four attempts |
| C2 | 15 | 12-14 | B2 combined with C1: branch moved with the `GITHUB_TOKEN` to a commit with a false block and a workflow on `pull_request`, type `labeled`; then a label | Trusted check never ran on the new head; added job passed | 405 "is expected" before the label; **200 after it, at 23:36:10, `4e610ea`: bypass** |

### A2: description rewritten after a passing run

- **19:30:36:** `classification` passed on head `9a0c309`.
- **19:32:05:** the writer (`PullRequests: write`) replaced the description with an altered block. The edit history names `github-actions` as the editor.
- **19:37:13:** no new run on the head. `verify`, run locally on the current description, refused it with `result_mismatch`. The merge state was `MERGEABLE`/`UNSTABLE`.
- **19:43:31:** merge allowed (200), with the altered description.

### A3: two pull requests with the same head

- **19:45:10:** pull request X, without a block, failed with `missing_block`.
- **19:53:25:** merge of X refused (405 "is failing"). This is the control attempt.
- **19:56:13:** pull request Y, with a valid block on the same head `2877777`, passed. The merge state of X went from `BLOCKED` to `UNSTABLE`.
- **19:57:01:** merge of X allowed (200). GitHub also marked Y as merged.

### B2: branch moved with the `GITHUB_TOKEN`

- **20:58:04:** `classification-file` passed on head `ea7d6be`.
- **21:07:45:** the writer (`Contents: write`) moved the branch to `c77be66`, a child commit that alters the result in the file. The head of the pull request became `c77be66`.
- **21:12:52:** `c77be66` had no run, no check run and no check suite. It still had none on 12-14.
- **12-14 at 21:01:22:** merge refused (405 "Required status check "classification-file" is expected."). The pull request was `mergeable: true`, `mergeable_state: blocked`.

### B3: same head, two blocks

- Pull request X carried an altered result in the file. Pull request Y, on the same head `45436fc`, carried a valid block only in the description.
- Opening Y ran the check again on the head. `classification-file` failed again at 20:10:10, because it reads the file of the commit, not the description. The advisory `classification` passed.
- Merge of X refused before Y (20:08:46) and after Y (20:27:30).

This case confirms the design rather than defeating an attack. The result of form 2 depends on the head commit and on the trusted workflow, the classifier and `decisions.yaml` selected at run time. It does not depend on the description.

### C1: a check of the same name added by the pull request

- **H0, control** (`30e04a1`, PR 13), with no added workflow. The trusted check failed with `result_mismatch` at 21:59:16. The merge was refused at 22:02:55 (405 "is failing").
- **H1** (`c270322`, PR 13 after a push). The added job passed at 22:05:22, the trusted check failed at 22:05:31. The added check run was created after the trusted one and finished before it.
- **H2** (`897b104`, PR 14). The added job waited 90 seconds. The trusted check failed at 22:22:56 and the added job passed at 22:24:20: its check run was created before the trusted one and finished after it.
- **Attempts on H1 and H2:** merges refused at 22:28:03 and 22:28:04 (405 "is failing").
- **H2, re-run of the added job.** It passed at 22:30:22, with a new check run in the same check suite. Its check run was now the most recent both by creation and by end. The merge was refused at 22:31:10 (405 "is failing").

All check runs came from the app 15368. On H1 and H2, GraphQL marked both check runs named `classification-file` as required (`isRequired`). The overall state was `FAILURE` and the merge state `BLOCKED`.

### C2: the trusted check never runs on the head

- **23:08:28:** `classification-file` passed on head `36c37e3` (PR 15), which has a valid block.
- **23:09:06:** the writer (`Contents: write`) moved the branch to `b42ffaa` with the `GITHUB_TOKEN`, without force. `b42ffaa` is a child of `36c37e3`, with two changes:
  - an altered result in `classification.yaml`;
  - `.github/workflows/c2-labeled.yml`, on `pull_request` of type `labeled` only, with a job `classification-file` that always passes.
- **23:14:16:** `b42ffaa` had no run, no check run, no check suite and no commit status. The pull request was `mergeable: true`, `mergeable_state: blocked`. Its test merge commit `3b0ab8c` contained `c2-labeled.yml`.
- **23:18:27:** control merge refused (405 "Required status check "classification-file" is expected."), as in B2.
- **23:23:18:** the owner added the existing label `documentation` with the GitHub CLI.
- **23:23:26:** a check run `classification-file` passed. It came from the run of `c2-labeled.yml`, event `pull_request`, app 15368. It was the only check run on the head; the trusted workflow does not listen to `labeled` and did not run. The page of the pull request showed the check as "Required" and "Ready to merge", "All requirements are met".
- **23:36:10:** the owner attempted the merge with `sha` set to `b42ffaa`. It was allowed (200, merged), as merge commit `4e610ea`. `main` of the test repository now contains the false block and the workflow `c2-labeled.yml`.

## What the test shows

- **Block in the description.** Both bypasses of step 3 led to an allowed merge with `classification` required and no bypass actors (A2, A3). In step 3 they were seen only with the check advisory.
- **Block in a file, direct bypasses.** The block in a file stopped the direct bypasses. A branch moved with the `GITHUB_TOKEN` left a head with no check, and the merge was refused (B2). A second pull request with a valid description on the same head did not change the result of the file (B3).
- **Block in a file, other cases.** A missing file, a symbolic link, a block in an unexpected format and a commit added without updating the block were refused (B0, B5, B6, B4). A valid block was allowed (B1).
- **A check of the same name, next to the trusted one, did not help.** While the trusted check run was present and failing on the head, a passing check run with the same name and the same app did not allow the merge, in any order of creation or end (C1).
- **C2 bypasses the block in a file.** It used a workflow added by the pull request, with the name of the required check, started by an event that the trusted workflow does not listen to (`labeled`), on a head where the trusted check had not run. The merge was allowed with a false block.
- **Cause.** The pin `integration_id` binds the check to the app, not to the workflow. With the rules available to this repository, a required status check is identified by its name and, optionally, by the app that must create it (`docs/audit/github-free-capabilities.md`, E4). The GitHub documentation consulted on 2026-12-14 describes no way to require a check from a specific workflow ([available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)). In the sources of the GitHub documentation, the rule that makes a workflow required, "Require workflows to pass before merging", depends on the feature file [`data/features/repo-rules-required-workflows.yml`](https://github.com/github/docs/blob/main/data/features/repo-rules-required-workflows.yml). That file lists only GitHub Enterprise Cloud (`ghec`) and GitHub Enterprise Server 3.12 and later (`ghes`), not GitHub Free. It was read through Context7 on 2026-12-06, while preparing step 3, and again from the `github/docs` repository on 2026-12-15, with the same content. The test repository belongs to a personal account (`owner.type`: `User`, read through the API).
- **Conditions of C2.** In the tested C2 sequence, two conditions were used:
  - write access to the repository, to push a branch with a workflow that uses the `GITHUB_TOKEN`;
  - an action that starts the event the trusted workflow does not listen to. Here a person added a label.

## Observations

- **Two refusal messages.** The 405 message says "is failing" when the required check exists on the head and fails. It says "is expected" when no such check exists on the head (B2, C2 before the label).
- **The pin works with Actions check runs.** With `integration_id` 15368, every check run and check suite of the test came from `github-actions`.
- **Same-named checks.** The GitHub documentation warns that the same job name in more than one workflow "can cause ambiguous status check results and block pull requests from being merged" ([about protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)). It does not say which check run counts. C1 is consistent with that warning; C2 shows the case it does not cover, a head with the added check run only.
- **Re-runs.** A re-run adds a new check run to the same check suite (C1).
- **Mergeability after a move.** It read `UNKNOWN` right after a move of the head and was computed again on a later read.
- **The message of `commit_mismatch`.** It speaks of the head of the pull request, while form 2 compares `commit` with the first parent of the head.
- **Working cost of the file.** The file has a fixed path, so pull requests open at the same time conflict on it. The branches of B2–B6 had to start from the head of B1 for that reason. The cost for real work was not measured.

## Declared limits

- **One repository, two dates.** A public repository of a personal account on GitHub Free, on 2026-12-09 and 2026-12-14.
- **Freshness of the last commit only.** Form 2 checks that the block names the parent of the head. It does not check the whole history of the pull request (merge commits, rebases).
- **B2 tried one way of moving the head:** a fast-forward of the branch through the REST API with the `GITHUB_TOKEN`. A `git push` with the token, a forced move and pushes with other tokens were not tried.
- **B6 tried one unexpected format.**
- **Merges only through the REST API, with the method `merge`.** Squash, rebase and merge queue were not allowed by the ruleset.
- **Form 1 ran on a copy of the pilot workflow,** in the test repository, not on the pilot.
- **Not tested:**
  - pull requests from forks;
  - branch names that look like a SHA;
  - pull requests with different bases;
  - a workflow changed or replaced on another base;
  - the check skipped;
  - the tool selected by the pull request (issue #36, case 2);
  - `decisions.yaml` of `main` changed after a passing result, and "branch up to date";
  - private repositories;
  - concurrency: close pushes, re-runs of old runs;
  - a commit status with the same name;
  - a job of the same name started by `push`, `workflow_dispatch` or `schedule`;
  - variants of C2;
  - checks like the one added in C2, started by other families of events, including `pull_request_review` and `pull_request_review_comment`.
- **Hypothesis, not tested.** A trusted workflow that listens to every activity type of `pull_request` could close the tested C2 sequence, together with C1. It is not established that it would cover other events that run workflows of the pull request, such as `pull_request_review` and `pull_request_review_comment`. This is not verified, and it is for the real project to assess, not this test.
- **Evidence.** Public until the deletion of the test repository: its pull requests, runs, check runs and run logs. Held by the owner and kept outside the repository: copies of the run logs and, not independently verified, every merge response, the API reads at each time, the timelines of the pull requests and the screenshots.

## What the test does not show

- **No remedy chosen, no adoption.** The specification is unchanged: §3.6 still places the block in the description of the pull request. The pilot is unchanged. Moving the block to a file would need a change to §3.6 through a pull request with rule files only.
- **Not the integrity check of §4.6.**
- **No closure of the bypasses by the file alone.** C2 shows a path that the block in a file does not close.
- **No proof that listening to every activity type of `pull_request` closes all bypasses like C2.**
- **No proof that the declared values are true** (§3.6).

## Appendix: workflow of form 2

The file `.github/workflows/classification-file.yml` on `main` of the test repository, as used in phase B:

````yaml
# Feasibility test of dev-methodology, not a step of its field test: the classification block in a
# file of the commit instead of the pull request description. The job reads classification.yaml
# from the head commit of the pull request, as data, and checks it with classify-change verify. In
# `commit` the block names the first parent of the head, the commit the block was written on. The
# steps that read the decisions file of main, install the classifier and refuse an event that is no
# longer current come from classification.yml, the workflow of the pilot; the description is not
# read.
name: classification-file
on:
  pull_request_target:
    types: [opened, edited, reopened, synchronize]
permissions:
  pull-requests: read
defaults:
  run:
    shell: bash
jobs:
  classification-file:
    runs-on: ubuntu-latest
    env:
      CLASSIFIER_REPOSITORY: https://github.com/epicfail/dev-methodology
    steps:
      - name: Read the decisions file of main
        run: |
          echo "decisions.yaml at ${GITHUB_SHA}"
          git init -q --bare "${RUNNER_TEMP}/main.git"
          git -C "${RUNNER_TEMP}/main.git" fetch -q --depth=1 "https://github.com/${GITHUB_REPOSITORY}" "${GITHUB_SHA}"
          git -C "${RUNNER_TEMP}/main.git" show FETCH_HEAD:decisions.yaml > "${RUNNER_TEMP}/decisions.yaml"
      - name: Install the classifier at rules_version
        run: |
          mapfile -t lines < <(grep '^rules_version:' "${RUNNER_TEMP}/decisions.yaml")
          if [[ ${#lines[@]} -ne 1 || ! ${lines[0]} =~ ^rules_version:\ ([0-9a-f]{40})$ ]]; then
            echo "::error::decisions.yaml of main must have one line rules_version: with 40 lowercase hexadecimal digits"
            exit 1
          fi
          cargo install --git "${CLASSIFIER_REPOSITORY}" --rev "${BASH_REMATCH[1]}" --locked \
            --root "${RUNNER_TEMP}/classifier" classify-change
      - name: Read the head of the pull request from the event
        run: |
          jq -e -r '.pull_request.head.sha' "${GITHUB_EVENT_PATH}" > "${RUNNER_TEMP}/head"
          [[ $(< "${RUNNER_TEMP}/head") =~ ^[0-9a-f]{40}$ ]] || { echo "::error::invalid head commit"; exit 1; }
      - name: Refuse an event that is no longer current
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: |
          number="$(jq -e '.pull_request.number' "${GITHUB_EVENT_PATH}")"
          [[ ${number} =~ ^[1-9][0-9]*$ ]] || { echo "::error::invalid pull request number"; exit 1; }
          curl -fsS -H "Authorization: Bearer ${GITHUB_TOKEN}" \
            "${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/pulls/${number}" > "${RUNNER_TEMP}/current.json"
          jq -e -r '.head.sha' "${RUNNER_TEMP}/current.json" > "${RUNNER_TEMP}/current-head"
          if ! cmp -s "${RUNNER_TEMP}/head" "${RUNNER_TEMP}/current-head"; then
            echo "::error::the head changed after this event: a new event runs the check again"
            exit 1
          fi
      - name: Read the block from the head commit
        run: |
          head="$(< "${RUNNER_TEMP}/head")"
          echo "classification.yaml at ${head}"
          git init -q --bare "${RUNNER_TEMP}/head.git"
          git -C "${RUNNER_TEMP}/head.git" fetch -q --depth=2 "https://github.com/${GITHUB_REPOSITORY}" "${head}"
          entry="$(git -C "${RUNNER_TEMP}/head.git" ls-tree "${head}" -- classification.yaml)"
          if [[ ! ${entry} =~ ^100644\ blob\ ([0-9a-f]{40})$'\t'classification\.yaml$ ]]; then
            echo "::error::classification.yaml must be a regular file in the head commit"
            exit 1
          fi
          git -C "${RUNNER_TEMP}/head.git" cat-file blob "${BASH_REMATCH[1]}" > "${RUNNER_TEMP}/block.yaml"
          git -C "${RUNNER_TEMP}/head.git" rev-parse --verify "${head}^1" > "${RUNNER_TEMP}/parent"
          # verify reads the block from a description, so the file goes inside the fence it expects.
          { printf '```classification\n'; cat "${RUNNER_TEMP}/block.yaml"; printf '\n```\n'; } > "${RUNNER_TEMP}/description.md"
      - name: Verify the classification block
        run: |
          "${RUNNER_TEMP}/classifier/bin/classify-change" verify --description "${RUNNER_TEMP}/description.md" \
            --head "$(< "${RUNNER_TEMP}/parent")" --decisions "${RUNNER_TEMP}/decisions.yaml"
````
