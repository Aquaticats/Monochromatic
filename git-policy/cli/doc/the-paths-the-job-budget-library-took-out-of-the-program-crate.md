# The paths the job budget library took out of the program crate

Unapproved and non-final:
round 11 of the crate split moved 55 files out of `package/git-policy/cli/src/`,
and this page sends a reader of an old path to the one that stands now.

The library is `monochromatic-parallel-work-within-a-budget`,
at `package/parallel-work-within-a-budget/core-rust/`,
and every file of it stands in one folder:
`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/`.
A record written before the move still names the old path under `package/git-policy/cli/src/`,
and the crate name it reached by `crate::foundation` or `crate::testing`
is now `monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side`.
Those records keep their text (`AGENTS.md` rule `WR6`),
so this page is where a reader is sent.

## Each old path, and the path that stands now

A file whose name changed takes the name the placement data gives it,
and its sidecar follows it.

- `foundation/a_panic_that_ends_one_item.rs`:
  `src/running_independent_jobs_side_by_side/a_panic_that_ends_one_item.rs`.
- `foundation/a_panic_that_ends_one_item_tests.rs`:
  `src/running_independent_jobs_side_by_side/a_panic_that_ends_one_item_tests.rs`.
- `foundation/blocking_job.rs`:
  `src/running_independent_jobs_side_by_side/blocking_job.rs`.
- `foundation/blocking_job_tests.rs`:
  `src/running_independent_jobs_side_by_side/blocking_job_tests.rs`.
- `foundation/blocking_jobs_within_the_budget.rs`:
  `src/running_independent_jobs_side_by_side/blocking_jobs_within_the_budget.rs`.
- `foundation/blocking_jobs_within_the_budget_tests.rs`:
  `src/running_independent_jobs_side_by_side/blocking_jobs_within_the_budget_tests.rs`.
- `foundation/call_catching_panics.rs`:
  `src/running_independent_jobs_side_by_side/call_catching_panics.rs`.
- `foundation/call_catching_panics_awaiting.rs`:
  `src/running_independent_jobs_side_by_side/call_catching_panics_awaiting.rs`.
- `foundation/call_catching_panics_awaiting_tests.rs`:
  `src/running_independent_jobs_side_by_side/call_catching_panics_awaiting_tests.rs`.
- `foundation/call_catching_panics_tests.rs`:
  `src/running_independent_jobs_side_by_side/call_catching_panics_tests.rs`.
- `foundation/collected_elements_looked_at.rs`:
  `src/running_independent_jobs_side_by_side/collected_elements_looked_at.rs`.
- `foundation/collected_elements_looked_at_tests.rs`:
  `src/running_independent_jobs_side_by_side/collected_elements_looked_at_tests.rs`.
- `foundation/jobs_waiting_for_a_place.rs`:
  `src/running_independent_jobs_side_by_side/jobs_waiting_for_a_place.rs`.
- `foundation/lazy_runtime.rs`:
  `src/running_independent_jobs_side_by_side/lazy_runtime.rs`.
- `foundation/lazy_runtime_tests.rs`:
  `src/running_independent_jobs_side_by_side/lazy_runtime_tests.rs`.
- `foundation/line_sink.rs`:
  `src/running_independent_jobs_side_by_side/line_sink.rs`.
- `foundation/line_sink_tests.rs`:
  `src/running_independent_jobs_side_by_side/line_sink_tests.rs`.
- `foundation/parallel_budget.rs`:
  `src/running_independent_jobs_side_by_side/how_many_jobs_may_run_together.rs`.
- `foundation/parallel_budget_tests.rs`:
  `src/running_independent_jobs_side_by_side/how_many_jobs_may_run_together_tests.rs`.
- `foundation/parallel_runner.rs`:
  `src/running_independent_jobs_side_by_side/running_jobs_side_by_side.rs`.
- `foundation/parallel_runner_on_the_runtime.rs`:
  `src/running_independent_jobs_side_by_side/parallel_runner_on_the_runtime.rs`.
- `foundation/parallel_runner_on_the_runtime_awaiting.rs`:
  `src/running_independent_jobs_side_by_side/parallel_runner_on_the_runtime_awaiting.rs`.
- `foundation/parallel_runner_on_the_runtime_awaiting_tests.rs`:
  `src/running_independent_jobs_side_by_side/parallel_runner_on_the_runtime_awaiting_tests.rs`.
- `foundation/parallel_runner_on_the_runtime_tests.rs`:
  `src/running_independent_jobs_side_by_side/parallel_runner_on_the_runtime_tests.rs`.
- `foundation/parallel_runner_tests.rs`:
  `src/running_independent_jobs_side_by_side/running_jobs_side_by_side_tests.rs`.
- `foundation/room_for_blocking_jobs_in_a_control.rs`:
  `src/running_independent_jobs_side_by_side/room_for_blocking_jobs_in_a_control.rs`.
- `foundation/runtime_limits.rs`:
  `src/running_independent_jobs_side_by_side/runtime_limits.rs`.
- `foundation/runtime_limits_tests.rs`:
  `src/running_independent_jobs_side_by_side/runtime_limits_tests.rs`.
- `foundation/runtime_plan.rs`:
  `src/running_independent_jobs_side_by_side/runtime_plan.rs`.
- `foundation/runtime_plan_tests.rs`:
  `src/running_independent_jobs_side_by_side/runtime_plan_tests.rs`.
- `foundation/runtime_probe.rs`:
  `src/running_independent_jobs_side_by_side/runtime_probe.rs`.
- `foundation/scoped_start.rs`:
  `src/running_independent_jobs_side_by_side/starting_a_job_on_a_helper_thread.rs`.
- `foundation/scoped_start_tests.rs`:
  `src/running_independent_jobs_side_by_side/starting_a_job_on_a_helper_thread_tests.rs`.
- `foundation/side_by_side_on_the_current_task.rs`:
  `src/running_independent_jobs_side_by_side/side_by_side_on_the_current_task.rs`.
- `foundation/side_by_side_on_the_current_task_tests.rs`:
  `src/running_independent_jobs_side_by_side/side_by_side_on_the_current_task_tests.rs`.
- `foundation/side_by_side_on_the_runtime.rs`:
  `src/running_independent_jobs_side_by_side/side_by_side_on_the_runtime.rs`.
- `foundation/side_by_side_on_the_runtime_tests.rs`:
  `src/running_independent_jobs_side_by_side/side_by_side_on_the_runtime_tests.rs`.
- `foundation/side_by_side_threads.rs`:
  `src/running_independent_jobs_side_by_side/side_by_side_threads.rs`.
- `foundation/side_by_side_threads_tests.rs`:
  `src/running_independent_jobs_side_by_side/side_by_side_threads_tests.rs`.
- `foundation/the_answer_a_control_states.rs`:
  `src/running_independent_jobs_side_by_side/the_answer_a_control_states.rs`.
- `foundation/the_build_of_the_process_runtime.rs`:
  `src/running_independent_jobs_side_by_side/the_build_of_the_process_runtime.rs`.
- `foundation/the_claim_a_job_takes_before_running_it.rs`:
  `src/running_independent_jobs_side_by_side/the_claim_a_job_takes_before_running_it.rs`.
- `foundation/the_claim_a_job_takes_before_running_it_tests.rs`:
  `src/running_independent_jobs_side_by_side/the_claim_a_job_takes_before_running_it_tests.rs`.
- `foundation/the_place_of_one_blocking_job.rs`:
  `src/running_independent_jobs_side_by_side/the_place_of_one_blocking_job.rs`.
- `foundation/the_place_of_one_blocking_job_tests.rs`:
  `src/running_independent_jobs_side_by_side/the_place_of_one_blocking_job_tests.rs`.
- `foundation/time_spent_outside_the_phases.rs`:
  `src/running_independent_jobs_side_by_side/time_spent_outside_the_phases.rs`.
- `foundation/time_spent_outside_the_phases_tests.rs`:
  `src/running_independent_jobs_side_by_side/time_spent_outside_the_phases_tests.rs`.
- `foundation/what_a_built_runtime_is.rs`:
  `src/running_independent_jobs_side_by_side/what_a_built_runtime_is.rs`.
- `foundation/what_a_failed_run_says_to_a_person.rs`:
  `src/running_independent_jobs_side_by_side/what_a_failed_run_says_to_a_person.rs`.
- `foundation/work_awaited_within_a_ceiling.rs`:
  `src/running_independent_jobs_side_by_side/work_awaited_within_a_ceiling.rs`.
- `foundation/work_awaited_within_a_ceiling_tests.rs`:
  `src/running_independent_jobs_side_by_side/work_awaited_within_a_ceiling_tests.rs`.
- `foundation/worst_delay_seen_on_this_host.rs`:
  `src/running_independent_jobs_side_by_side/worst_delay_seen_on_this_host.rs`.
- `testing/parallel_test_support.rs`:
  `src/running_independent_jobs_side_by_side/parallel_test_support.rs`.
- `testing/process_wide_state_child_test_support.rs`:
  `src/running_independent_jobs_side_by_side/process_wide_state_child_test_support.rs`.
- `testing/process_wide_state_child_test_support_tests.rs`:
  `src/running_independent_jobs_side_by_side/process_wide_state_child_test_support_tests.rs`.

## What the move left in the program

The program keeps the folder `foundation/` and the folder `testing/`,
and every other file of them stays where it stood.
The 30 `mod` lines that declared the moved files into the program's tree are gone,
as is the crate root's `#[path]` line for `room_for_blocking_jobs_in_a_control`.

The program names the library by a dependency in its `Cargo.toml`,
pinned `=0.1.0-alpha.1`,
and its dev-dependency on the same crate turns on the `test-only-switches` feature that compiles
the four test-support modules and the three terms a control states.
