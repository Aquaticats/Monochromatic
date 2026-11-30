<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-process-limit-fault-control-that-failed-once-names-its-cause
KIND: test
ISSUES: 6404
TITLE: The process-limit fault control that failed once in a gate is reproduced, its cause is named, and its claim follows the cause
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/binary/binary_fault_limits_tests.rs :: A process limit that is exhausted for the commit service: the commit fails with a message and ends; once the limit is raised in place (the service is not restarted), the next commit lands through the same service and nothing is left behind.
QUOTE: package/git-policy/cli/src/native/binary/binary_fault_limits_tests.rs :: A failure of these controls carries what the service itself logged.
QUOTE: package/git-policy/cli/src/native/binary/binary_fault_run_a_sweep_of_fault_cases.rs :: the log the fixture keeps says which service said what
QUOTE: package/git-policy/cli/.config/nextest.toml :: so a hang ends the run with the test named instead of holding it
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: A test that passes alone and fails threaded is a defect of that test until a measurement shows otherwise (`AGENTS.md`'s SUF); report its cause, never host load.
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
REPORT: whether the failure reproduced and the shape that made it common, the commands and the scope's values, the cause with the service's own line, each change and each control's red and green with its test-result line, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`:
it forwards a command to Git,
guards what Git would destroy,
and commits through a commit service of its own.
Its binary-level controls start the built wrapper as a real child process and drive it,
and `src/native/binary/binary_fault_limits_tests.rs` is the family that lowers a real resource limit for a fixture's commit service and asserts what the wrapper does at the limit.
The control the issue names is
`a_commit_service_at_its_process_limit_fails_plainly_and_serves_again_when_it_is_raised`,
line 913 of that file,
and its own doc states its claim:
"A process limit that is exhausted for the commit service:
the commit fails with a message and ends;
once the limit is raised in place (the service is not restarted),
the next commit lands through the same service and nothing is left behind."

What the issue saw,
in its own words:

> The control `fault_limits::a_commit_service_at_its_process_limit_fails_plainly_and_serves_again_when_it_is_raised` ... failed once in a container gate of the repository lint branch,
> and passed on a rerun.
> Nobody measured why.
>
> The service logged "cannot start the thread for the after-commit work:
> Resource temporarily unavailable (os error 11)" and the next commit found no service.
> The service ends with status 4 on that error by design.

and its own re-check found no cause:

> The failure was not reproduced (0 of 60 services lowered after the start ended early,
> at full CPU and at a 15% quota),
> so the cause is not shown.

The fixture now keeps what the service said:
`src/native/binary/binary_support_fixture_service_log.rs` copies the service's standard error into `service.log` in the fixture root and keeps its last 8 KiB (`SERVICE_LOG_KEPT_BYTES`),
and a failing fault case carries that text (`with_service_log`,
`binary/binary_fault_run_a_sweep_of_fault_cases.rs:61`),
because "the log the fixture keeps says which service said what" when several fault cases run at once.
The fixture's service starts through `service_runtime` (`binary/binary_support_fixture_service_start.rs:191`).
So the next failure can be settled from what it carries,
and this task is the measurement that has not been made.

The repository's rule for this shape is the suite's own:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
report the measured cause,
never host load."
A test that hangs cannot even fail here:
`.config/nextest.toml` ends a test at five minutes,
and "a hang ends the run with the test named instead of holding it".

## Your task

One thing:
the cause of that one failure,
measured,
and the change the measured cause calls for.

1. Read,
   in your worktree:
   the control and its neighbours in `binary_fault_limits_tests.rs` (`process_limit_bites`,
   `limited_commit`,
   `check_limited_run`,
   `verify_recovery`),
   the fixture's service start and log
  (`binary/binary_support_fixture_service_start.rs`,
   `binary/binary_support_fixture_service_log.rs`,
   `binary/binary_fault_run_a_sweep_of_fault_cases.rs`),
  and where the service starts its work thread and what it answers when that start fails (the service's own start path under `src/native/`,
   and `SPEC.md`'s account of the status it ends with).
2. Reproduce it with the starvation a scope imposes and never with a load generator:
   one process of the package's test binary in a scope of its own whose quota starves it,
   the shape `doc/troubleshooting/git-policy-cli-worktree-copy-stamp-control-wait-on-order-not-time.md` gives with its `CPUQuota`,
   `MemoryMax`,
   `TasksMax` and `IOWeight` values.
   A few runs of each arm and not dozens,
   as the rules of this round say;
   when the failure is too rare to see in a few runs,
   find the run shape that makes it common instead of repeating runs.
3. Where the failure needs a common shape,
   build one:
   a stop placed between the fixture service's socket and its work thread,
   a limit lowered by one more thread than the fixture's own count,
   or a second thread start made to fail;
   say which you chose and show it is the same cause and not a new one.
4. If it reproduces:
   keep the service's log and the failing output,
   name the cause in one sentence with the line that shows it,
   and change the control's claim or the product,
   whichever the cause lies in.
   A claim that is a window where the failure was a window is rewritten as an order the fixture can prove,
   by the guide's section "Every wait has a deadline";
   a product cause is fixed where it is and the person's line at the limit says what it now says.
5. If it does not reproduce:
   write into the control's comment what you ran,
   the scope's values,
   the number of runs and the time,
   and what the fixture would have to keep to settle it next time.
   Change nothing else in the product.
6. Where your change reaches a sentence `SPEC.md`,
   `README.md` or a module doc already states,
   that sentence follows the code in the same commit.

## What the build has to meet

- Every control you add or change is shown red first,
  and the red output is in your report:
  with the claim,
  the guard or the fix removed,
  the control must fail (`GFP`);
  a control that only ever goes green proves nothing.
- The claim the control then makes is what the fixture itself can show:
  which limit was in place,
  that the service answered,
  what it said,
  that it ended,
  and that the next commit landed through it once the limit was raised.
- A person at the limit reads one plain line and gets a nonzero exit,
  and the next commit after the limit is raised lands through the same service.
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  and the family once through `mise run //package/git-policy/cli:native:test:host -- fault_limits` (or the module path libtest prints),
  naming its `test result` line.
  The guide's rules this keeps:
  the module runs threaded,
  a filter names the module path libtest prints and never a file name,
  and the module of every control that asserts a sentence you changed runs beside it.
- A test that starts the wrapper's service runs with a runtime directory of the round's own and no session bus address
  (`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`),
  and every scope of yours carries the slice and bounds the rules of this round name.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.

## What your report must say

- whether it reproduced,
  the shape that made it common,
  the commands and the scope's values,
  and the number of runs of each arm;
- the cause in one sentence,
  with the service's own line quoted,
  and whether it is the control's or the product's;
- each file you changed and why,
  with each control's red and then green and both `test result` lines;
- what a person at the limit now reads,
  if the product changed;
- what you did not verify,
  and why.
