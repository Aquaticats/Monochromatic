# GitHub Actions: a repeated matrix leg's outputs replace that leg's old outputs

Note 2026-12-30T00:45:55-05:00:
unapproved and non-final record written by Claude.
Checked against GitHub documentation and hosted runs of a temporary workflow.
Open:
nothing in this repository changed for the branch that prompted the measurement.

## Symptom

A `push-checks` run can look red in `one status for this commit` even after a person repeats
the matrix leg whose check failed.
The repeated leg's job can show a green conclusion while its check step failed again:

- in run `52683410806` attempt 2,
  job `163049154643` (`Rust crate tests (1/2)`) ended with conclusion `success`,
  because the check step has `continue-on-error: true`
  and the Namespace gate step has `continue-on-error: ${{ matrix.namespace == true }}`;

- the same job's log says:
  `05:25:00.6325462Z ##[error]rust-tests (run the tests of the changed Rust crates) did not pass: its step ended "failure".`;

- the log of `one status for this commit` in attempt 2
  (`163052898999`) says:
  `Its Namespace leg 1 ended "failure"`;

- the failing test in attempt 2 was the same test as in attempt 1:
  `making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::tests::the_capture_from_one_worker_and_from_several_is_the_same_bytes_in_the_same_order`,
  reported `FAIL ...` at `05:24:53.0884776Z` in attempt 2 and at `05:11:34.9468284Z` in attempt 1.

So the status job was not reading the first attempt's output again in that run.
The repeated leg wrote `failure` again.

## Root cause

A matrix leg on a Namespace machine hides its check step's failure from the job conclusion
by keeping the gate step's error off the job,
and publishes the check's own outcome under a shard-numbered output:

```yaml
# .github/workflows/push-checks.yml
rust-tests-outcome-1: ${{ matrix.namespace == true && matrix.shard == 1 && steps.rust-tests.outcome || '' }}
rust-tests-outcome-2: ${{ matrix.namespace == true && matrix.shard == 2 && steps.rust-tests.outcome || '' }}
```

The status job receives those outputs through `needs`:

```yaml
# .github/workflows/push-checks.yml
RUST_TESTS_RESULT: ${{ needs.rust-tests.result }}
RUST_TESTS_OUTPUTS: ${{ toJSON(needs.rust-tests.outputs) }}
```

`ci-push-checks-status-logic.ts` requires `success` for every Namespace leg the plan's matrix names,
for all four checks whose job can hide a red:

- `LEG_OUTCOME_CHECKS` at `package/monorepo-task/core-exec/src/ci-push-checks-status-logic.ts:88-93`
  lists `oxlint-packages`,
  `package-tests`,
  `rust-lint` and `rust-tests`;
- the loop at `package/monorepo-task/core-exec/src/ci-push-checks-status-logic.ts:445-457`
  fails a leg whose outcome is neither `success` nor absent.

GitHub's documentation for
[Re-running workflows and jobs](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs#:~:text=Jobs%20that%20aren%27t%20included%20keep%20their%20outputs%20from%20the%20previous%20attempt%2C%20which%20the%20newly%20run%20jobs%20can%20use.)
says:

```text
When you re-run failed jobs or a specific job, GitHub also re-runs the jobs that depend on them.
Jobs that aren't included keep their outputs from the previous attempt,
which the newly run jobs can use.
```

That means a repeated leg's new outputs replace its old outputs in `needs`,
while a leg not repeated keeps its previous attempt's outputs.
The earlier reading that `needs` kept the first attempt's value for a repeated leg was wrong:
the temporary measurement below shows the repeated leg's new value arriving in the dependent job.

## Verification

Measured on GitHub-hosted runners on 2026-12-30 with a temporary workflow
at `.github/workflows/tmp-repeat-matrix-output-measurement.yml` on the task branch.
The workflow was removed before the branch was left.
Its matrix job had two shards and two job outputs:

```yaml
# .github/workflows/tmp-repeat-matrix-output-measurement.yml (removed after the measurement)
matrix-fail:
  strategy:
    fail-fast: false
    matrix:
      shard: [1, 2]
  outputs:
    out-1: ${{ matrix.shard == 1 && steps.check.outcome || '' }}
    out-2: ${{ matrix.shard == 2 && steps.check.outcome || '' }}
  runs-on: ubuntu-latest
  steps:
    - id: check
      env:
        SHARD: ${{ matrix.shard }}
      run: node -e "process.exit(Number(process.env.SHARD == 1) * Number(process.env.GITHUB_RUN_ATTEMPT == 1))"
```

A downstream job with `needs: matrix-fail` and `if: ${{ always() }}` printed
`needs.matrix-fail.result` and `toJSON(needs.matrix-fail.outputs)`.

- Run `52688630571` attempt 1:
  shard 1 failed,
  shard 2 passed.
  `consumer-of-failing-job` (`163059823825`) printed:

  ```text
  # log of job 163059823825, attempt 1
  matrix-fail failure {
    "out-2": "success",
    "out-1": "failure"
  }
  ```

- `gh run rerun 52688630571 --job 163059758561` repeated shard 1 in attempt 2.
  Shard 2 was not repeated and kept its `out-2` value.
  The repeated shard started fresh,
  saw `GITHUB_RUN_ATTEMPT=2`,
  passed,
  and `consumer-of-failing-job` (`163060255882`) printed:

  ```text
  # log of job 163060255882, attempt 2
  matrix-fail success {
    "out-2": "success",
    "out-1": "success"
  }
  ```

  The matrix job's result and the repeated leg's output both changed to `success`.

- A second matrix job with `continue-on-error: true` on its check step behaved the same way as the Namespace job:
  in attempt 1 its shard 1 had job conclusion `success` while `out-1` was `failure`.
  This is the shape that makes a red check look green in the job list.

- Run `52679266057` showed the same result in the real workflow:
  `TypeScript package type checks and tests (2/2)` had job conclusion `failure` in attempt 1,
  was repeated in attempt 2,
  ended `success`,
  and `one status for this commit` (`163039253804`) ended `success`.
  The status job read the repeated leg's new output.

The existing status comparison already covers the required cases:

- a repeated leg that writes `success` passes because `needs` carries its new output;
- a leg that was red and not repeated keeps `failure`,
  and `ci-push-checks-status-logic.unit.test.ts:634` checks that the status stays red;
- a leg that never reported fails as `unreported`,
  and `ci-push-checks-status-logic.unit.test.ts:662` checks that the status stays red;
- a Namespace leg keeps the job conclusion green while the check outcome is `failure`,
  so that Namespace keeps its cache;
- all four checks with Namespace legs use the same shard-numbered output reading
  (`LEG_OUTCOME_CHECKS` in `ci-push-checks-status-logic.ts:88-93`).

## Verified workarounds

To repeat a red check so that its commit can turn green:

1. Find the matrix leg's job number in the run's current attempt.
   On a Namespace leg the job's own conclusion can already be `success` while the check outcome is `failure`.
2. Run `gh run rerun <run-id> --job <job-id>` with that leg's job number.
   GitHub reruns the leg and the jobs that depend on it,
   including the status job.
   In run `52688630571`,
   this form reran shard 1 and the dependent consumer job.
3. If the repeated check passes,
   its shard output becomes `success`,
   and the status job runs again and reads the new output.
   If the check fails again,
   the job conclusion can still be green on a Namespace leg,
   and the status job correctly stays red.

Tradeoff:
rerunning only the status job does not change a red leg's output,
because a job not in the rerun keeps its output from the previous attempt
(GitHub documentation quoted in `Root cause`).

## What does not work

- Treating the green job conclusion as proof that the check passed on a Namespace leg.
  In run `52683410806` attempt 2,
  job `163049154643` was green but its check step failed again,
  and the status job correctly stayed red.
- Reading the first attempt's output as the cause in that run.
  The attempt 2 output was fresh and was `failure`,
  matching the failing test in the attempt 2 log.

## Upstream filing decision

This is GitHub's documented rerun and `needs` behavior,
and the workflow and status program match it;
nothing is filed upstream.
