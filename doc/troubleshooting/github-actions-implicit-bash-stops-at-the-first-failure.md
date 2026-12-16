# GitHub Actions: an implicit `bash -e` run step stops at its first failing command

Note 2026-12-06T15:30:00-05:00:
both places named in the next note were deleted this day,
when `.github/workflows/push-checks.yml` replaced `advisory-core.yml`.
The fix lives on as the task loop `package/monorepo-task/core-exec/src/ci-push-checks-heavy-linux.ts`,
which starts every selected task after one fails,
and its control is the case "starts every selected task after one fails"
of `ci-push-checks-heavy-linux-logic.unit.test.ts` beside it.
The suite this record named,
`advisory-core-fast-subsets-start-every-task.unit.test.ts`,
read the deleted workflow's step text and went with it.

Note 2026-11-29T19:43:28-05:00:
the fix and its control are in `.github/workflows/advisory-core.yml`,
and in `package/monorepo-task/core-exec/src/advisory-core-fast-subsets-start-every-task.unit.test.ts`.
This is documented runner behavior,
not a runner defect,
so "Upstream filing decision" records that nothing goes upstream.

## Symptom

A `run:` step that names no `shell:` and runs several independent commands reports only the commands before the first
failure.
The step's log holds the lifecycle lines of those commands and nothing about the rest,
so a reader cannot tell a task that passed from a task that never started.

`.github/workflows/advisory-core.yml` ran its `Unit fast subset` step as six `task-run` lines in one body.
Hosted run `46257259129`,
read with `gh run view 46257259129 --log`,
holds four `task-run [started]` lines in that step:

```text
task-run [started] "//package/logger/core:test:unit"
task-run [started] "//package/upstream-fork/p-map:test:unit"
task-run [started] "//package/toml-edit/core:test:unit"
task-run [started] "//package/container-limit/core:test:unit"
```

The fourth task failed,
the shell ended there,
and `//package/forbidden-strings/cli:test` and `//package/linter/monochromatic-lint:test` never started:
five of that step's six tasks are absent from its log,
and the step's conclusion was `failure`.

A count of `task-run [started]` lines in a whole step is not a count of the tasks that step names:
some task bodies start child tasks of their own and print a lifecycle line for each,
so run `46257259129`'s `Build fast subset` step holds 13 such lines for its own five tasks.

## Root cause

The runner picks a step's shell from the step's `shell:` key,
else the job's `defaults.run.shell`,
else the workflow's,
else the platform default.
The `jobs.<job_id>.defaults.run.shell` table of
[Workflow syntax for GitHub Actions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_iddefaultsrunshell)
gives the two rows this repository's Linux steps meet:

- `unspecified` is the default shell on non-Windows platforms,
  whose row says "Note that this runs a different command to when `bash` is specified explicitly.
  If `bash` is not found in the path,
  this is treated as `sh`.",
  and it runs internally as `bash -e {0}`;
- `bash` runs internally as `bash --noprofile --norc -eo pipefail {0}`.

Both rows are cells of a table,
which a `#:~:text=` fragment cannot target,
so the link in section `Root cause` lands on the table's heading.

`-e` is the whole cause.
[Exit codes and error action preference](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=You%20can%20take%20full%20control%20over%20shell%20parameters)
says of `bash` and `sh`:

```text
By default, fail-fast behavior is enforced using `set -e` for both `sh` and `bash`. When `shell: bash` is specified,
`-o pipefail` is also applied to enforce early exit from pipelines that generate a non-zero exit status. You can take
full control over shell parameters by providing a template string to the shell options. For example, `bash {0}`.
```

The step then fails because the runner reads the script's exit status
([the same section](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=The%20runner%20will%20report%20the%20status%20of%20the%20step%20as%20fail%2Fsucceed)):

```text
`sh`-like shells exit with the exit code of the last command executed in a script, which is also the default behavior
for actions. The runner will report the status of the step as fail/succeed based on this exit code.
```

`continue-on-error: true` changes none of that.
[The workflow-syntax entry for a step's `continue-on-error`](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#:~:text=Prevents%20a%20job%20from%20failing%20when%20a%20step%20fails)
says it "Prevents a job from failing when a step fails.
Set to `true` to allow a job to pass when this step fails.",
and the `steps` context table of
[Contexts reference](https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#steps-context)
calls a step's outcome "The result of a completed step before `continue-on-error` is applied",
and says "When a `continue-on-error` step fails,
the `outcome` is `failure`,
but the final `conclusion` is `success`."
So the step still stops at its first failing command,
its `steps.<id>.outcome` is still `failure`,
and only its `conclusion` changes.

That is why an enforcement step has to read `steps.<id>.outcome`:
after the fix,
the `Enforce advisory result` step reads it exactly as it read it before.

The runner-side mapping from a non-zero exit status to a failed step is
`src/Runner.Worker/Handlers/ScriptHandler.cs:352-355`,
quoted in this repository's own [GitHub Actions shell selection](github-actions-shell-selection.md) record,
which was written from a clone of `actions/runner`.
This record quotes that trace instead of cloning the runner again.

## Verification

Read from GitHub's documentation on 2026-11-30,
and from hosted runs of `.github/workflows/advisory-core.yml`:

- **Before**,
  run `46257259129`,
  job `advisory core`,
  step `Unit fast subset`:
  four `task-run [started]` lines,
  the step's conclusion `failure`,
  and `Enforce advisory result` `failure`;
- **After**,
  run `46328522201`,
  job `advisory core`,
  step `Unit fast subset`:
  six `task-run [started]` lines,
  the step's conclusion `failure`,
  and `Enforce advisory result` `failure`.

The durable harness is
[`advisory-core-fast-subsets-start-every-task.unit.test.ts`](../../package/monorepo-task/core-exec/src/advisory-core-fast-subsets-start-every-task.unit.test.ts),
which takes each step's own `run:` text out of the workflow,
runs it in `bash -e` with a stand-in `task-run` on `PATH`,
and makes one task at a time fail.
Run on the commit before the fix it failed eight of its eight arms,
and the first of the eight reported:

```text
AssertionError: expected [ '//package/logger/core:test:unit' ] to deeply equal [ …(6) ]
```

Run on the fix and it passes all eight.

The same harness,
run by hand outside any test framework on both workflow revisions,
recorded these call counts:

- for a failure of the first,
  a middle and the last task,
  then no failure at all:
  `1, 3, 5, 5` calls of the build step's five before the fix,
  and `5, 5, 5, 5` after it;
- for the same four cases on the unit step's six tasks:
  `1, 4, 6, 6` before and `6, 6, 6, 6` after;
- the script's exit status was `1` in each failing case and `0` with no failure,
  before and after;
- the step summary file was empty in every case before the fix,
  and after it holds one line per task,
  naming the task and whether it passed or failed.

## Verified workaround

Name the tasks to one loop and let the loop carry the verdict:

```yaml
# .github/workflows/advisory-core.yml, the shape of each fast-subset step
- name: Unit fast subset
  id: unit
  run: |
    set -uo pipefail
    failed=()
    for task in \
      //package/logger/core:test:unit \
      //package/linter/monochromatic-lint:test
    do
      if task-run "$task"; then
        echo "- passed: $task" >> "$GITHUB_STEP_SUMMARY"
      else
        echo "::error::$task failed"
        echo "- failed: $task" >> "$GITHUB_STEP_SUMMARY"
        failed+=("$task")
      fi
    done
    if [ "${#failed[@]}" -ne 0 ]; then
      echo "${#failed[@]} of the fast subset's tasks failed: ${failed[*]}"
      exit 1
    fi
```

A command in an `if` condition is exempt from `set -e`,
so every task starts whatever the task before it did;
`::error::` names each failure where GitHub shows annotations,
the summary names every task,
and the final `exit 1` is what keeps the step's `outcome` a failure when anything failed.

Its tradeoffs:

- the step holds more shell than the two-line budget of
  [the workflow shell line limit](../planning/workflow-shell-line-limit.md),
  measured at 21 and 22 code lines in this workflow,
  whose `shell/max-lines` ratchet of 37 this change leaves unchanged;
- the tasks run one after another inside one step,
  so a task after a failure waits for the ones before it instead of starting at once;
- the step writes one summary line per task,
  which is more than one pass or fail line for the whole step.

## What does not work

- **`continue-on-error: true` alone**:
  it changes the step's `conclusion` and never how far its script gets,
  and the outcome it leaves behind is already `failure`.
- **`set +e` at the top of the body**:
  the later commands then run,
  and the body's status becomes the last command's,
  so the step reports `success` with failures inside it and the run goes green.
- **`task-run ... || true` on each line**:
  the same failure one line at a time;
  nothing fails the step,
  and nothing in the log says which task failed.
- **One step per task**:
  every task starts and each step gets its own annotation,
  but no single step id carries the verdict any more,
  so an enforcement step reading `steps.build.outcome` would have to read one step per task.
- **`shell: bash`**:
  it adds `-o pipefail` and still fails fast,
  which is the opposite of what a multi-task body needs.

## Upstream filing decision

Nothing to add upstream.

1.  **Upstream fault:**
    no.
    The behavior is documented in the shell table and in the fail-fast sentence quoted under "Root cause",
    and the runner reports the status the script gives it.
2.  **Upstream fixability:**
    not applicable,
    because the mechanism that avoids it already exists:
    an `if` around each command,
    or `bash {0}` as the step's shell.
3.  **Supported use:**
    yes,
    because the documentation itself offers `bash {0}` as the way to take full control of the shell's parameters.
4.  **Contribution welcome:**
    not evaluated,
    because no contribution is proposed.
5.  **Likely upstream action:**
    not applicable.
6.  **Fix prototype:**
    not applicable,
    because the fix belongs in this repository's workflow and is committed there.
