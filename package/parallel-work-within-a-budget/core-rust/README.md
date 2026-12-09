# monochromatic-parallel-work-within-a-budget

Runs independent jobs side by side on as many threads as the computer can spare.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it:
the four libraries round 11 lifts are registered together by the round after the last lift
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Which libraries are lifted").

## What it holds

One folder,
`src/running_independent_jobs_side_by_side/`,
holding the whole library.
It gives a caller four things:

- a place of a budget for work that blocks its thread,
  so at most a set number of blocking jobs run at once and the rest wait their turn
  (`blocking_jobs_within_the_budget`,
  `blocking_job`,
  `the_place_of_one_blocking_job`);
- one multi-thread runtime built lazily for the whole process,
  with a deadline on its build and a cap on the memory its arenas may take
  (`lazy_runtime`,
  `the_build_of_the_process_runtime`,
  `runtime_plan`,
  `runtime_limits`);
- a runner that starts independent jobs side by side,
  keeps one job's failure from ending the others,
  and reports what it collected and what each job said
  (`running_jobs_side_by_side`,
  `parallel_runner_on_the_runtime`,
  `parallel_runner_on_the_runtime_awaiting`);
- a wait within a ceiling,
  which gives a job no longer than the caller's bound and never leaves its answer to a clock
  (`work_awaited_within_a_ceiling`,
  `starting_a_job_on_a_helper_thread`,
  `call_catching_panics`).

The number of jobs a caller may run at once is read from the CPUs the process may use,
not from the machine's own count.
A caller that wants a number of its own asks for it
(`how_many_jobs_may_run_together`).

## Where the crate stands

It names `tokio`,
`rustix` and `libc`,
and no other crate of this repository except the test-folders library,
whose child processes and bounded waits its two test-support modules start.
Two of its modules are support other crates' tests call,
so they are release modules and not `#[cfg(test)]` ones:
a `#[cfg(test)]` module of a dependency is not compiled when the depending crate builds its tests.

## Where its files stand

Every file of this crate stands under `src/running_independent_jobs_side_by_side/`,
the one folder the placement data gives it.
The folder's index,
`src/running_independent_jobs_side_by_side/mod.rs`,
lists the files in the order each depends on the ones before it.
