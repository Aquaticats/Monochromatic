# Where the tests of `git-policy-cli` spend their time

This record reads the push check of the package on GitHub,
names the modules and behaviours that take the most test-seconds,
and lists what this branch shortened and what still waits.

## The two runs

The old run is job `161455374687` of run `52211180476` (`run-52211180476-job-161455374687.log`):
`Starting 13834 tests`,
summary `[572.024s]`.
The new run is job `161749935264` of run `52299716029` (`run-52299716029-job-161749935264.log`):
`Starting 16106 tests`,
summary `[1572.425s]`.
The difference is the `native_binary` tests of the built program:
`2127` tests that came into the push check and take `3267.74s` of summed test durations,
beside `283` new library tests and a `21%` rise in the summed durations of the `13696` common names.
Summed test durations over wall time is `2282.313 / 572.024 = 3.990` in the old run.
The logs were extracted with `analyze.py` and `source_tags.py` under `${HOME}/temp/agent/git-policy-cli-native-timing-2026-12-28`.
Each test appears twice in nextest's output,
so durations are deduplicated by binary and test name.

## Modules

The largest modules of the new run,
by summed test duration:

- `checking_the_source_tree_against_the_rules`:
  316 tests,
  628.43s.
- `the_background_commit_helper`:
  1438 tests,
  563.99s.
- `fault_trace`:
  59 tests,
  382.15s.
- `pull_isolation`:
  16 tests,
  278.51s.
- `extra_working_folders_for_one_project`:
  2068 tests,
  249.81s.
- `merge_lock_after_the_clear`:
  9 tests,
  245.19s.
- `merge_never_fails`:
  37 tests,
  204.41s.
- `push_trigger`:
  37 tests,
  153.63s.

## Behaviours

Behaviour groups overlap because one test can carry several source tags:

- makes a repository or fixture:
  7718 tests,
  3559.1s.
- starts the built program:
  2127 tests,
  3267.7s.
- starts Git:
  2965 tests,
  1964.8s.
- any duration,
  sleep or wait tag:
  1545 tests,
  1534.1s.
- direct `sleep` call:
  439 tests,
  552.4s.
- event wait or `wait_until`:
  440 tests,
  495.2s.

Shipping-deadline waits:
`21` tests take at least `30s` (`1280.9s` together),
and `13` take at least `60s` (`1015.9s` together).

## What was mended on this branch

The shipping bound of a lock wait,
of the scratch ceiling and of the held reference lock is read through a test-only switch (`CLI_GIT_TEST_ONLY_MERGE_LOCK_CEILING_MS`,
`SCRATCH_CEILING_VARIABLE`,
`CLI_GIT_TEST_ONLY_REFERENCE_LOCK_WAIT_MS`),
compiled only with the `test-only-switches` feature.
A release build reads no switch and keeps the shipping constant.

The commit service's greeting wait has no switch.
A wait for a service this command started,
which has ended (nothing listens at its address any more),
ends at once as it ends at its bound;
a service that had greeted this command and then ended ends its wait the same way;
a service another command started that has not greeted keeps the bound.

The seven ceiling controls were measured on the rented machine `pl-lock`:
`424.476s` test-time before at `1fd48075317` (`122.444s` wall) against `19.108s` test-time after at `744a0f2b087` (`6.323s` wall).

The pull controls on this branch shortened `CLI_GIT_TEST_ONLY_REFERENCE_LOCK_WAIT_MS` to `200ms` and run the two repeated scenarios once,
because a phase marker holds each scenario at its decision point.
On the rented machine `perf-probe` at `a5c0c5525e9` they took:

- `a_pull_waits_behind_a_held_commit_and_lands_after_it`:
  0.820s (was 78.416s at job `161749935264`).
- `a_pull_whose_branch_moved_by_the_held_commit_lands_on_the_new_tip`:
  0.853s (was 159.165s).
- `a_pull_merge_landed_and_another_merge_of_its_work_leave_one_merge`:
  0.892s (was 8.021s).
- `a_saved_pull_lands_when_the_services_own_hold_on_the_index_ends`:
  2.808s (was 9.747s).
- `a_saved_pull_lands_while_the_service_finishes_its_own_hold_on_the_index`:
  2.712s (was 9.662s).

The fault controls on this branch count every call of a list in one traced commit instead of one commit per call.
On `perf-probe` at `8aa02a27b21`,
the three fault tests took `29.927s`,
`31.825s` and `0.844s` (`a_disk_that_fills_during_a_commit`,
`storage_that_fails_during_a_commit`,
`lock_without_links::a_service_killed_at_each_step_of_taking_the_lock_without_links`),
against `59.922s`,
`61.958s` and `20.977s` on the same machine at `a5c0c5525e9`.
What the fault cases of `perf-probe` at `a5c0c5525e9` spent their seconds on,
from the controls' own timing lines:

- `a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository` (61.958s):
  47 fault cases;
  48 of the 94 cases of both storage sweeps took `8s` or more,
  `610.5s` together,
  in `case commit`,
  each reaching the shipping ten-second greeting wait once or twice (`10.15s` to `20.24s`),
  while the other 46 took `0.13s` to `2.26s` (`19.5s` together).
- `storage_that_fails_during_a_commit_leaves_a_recoverable_repository` (59.922s):
  the other half of those 94 cases,
  with the same greeting-wait cause.
- `the_service_kill_list_names_only_calls_the_flow_makes` (25.653s):
  12 separate counting commits,
  each about `2.1s` under the tracer.
- `lock_without_links::a_service_killed_at_each_step_of_taking_the_lock_without_links_leaves_a_recoverable_repository` (20.977s):
  10 cases,
  each `10.15s` to `10.20s` in `lockcase run`,
  the shipping greeting wait.
- `the_worktree_copy_kill_list_names_only_calls_the_flow_makes` (15.847s):
  13 separate counting runs,
  each `1.01s` to `1.05s` in `flowcount setup` and `0.06s` to `0.13s` in `flowcount run`.

A green run at `8aa02a27b21` on `perf-probe` ran the ten tests:
10 passed,
`Summary [31.837s]`.

## Before and after on the same machine

The ten tests ran on the same rented Beam size (8 vCPUs,
16 GiB),
before at `728eb0cb94c` on `perf-before` and after at `8aa02a27b21` on `perf-probe`:

- `a_pull_whose_branch_moved_by_the_held_commit_lands_on_the_new_tip`:
  146.958s before,
  0.926s after.
- `a_pull_waits_behind_a_held_commit_and_lands_after_it`:
  73.070s before,
  0.971s after.
- `storage_that_fails_during_a_commit_leaves_a_recoverable_repository`:
  78.045s before,
  31.825s after.
- `a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository`:
  58.016s before,
  29.927s after.
- `the_service_kill_list_names_only_calls_the_flow_makes`:
  24.989s before,
  2.158s after.
- `lock_without_links::a_service_killed_at_each_step_of_taking_the_lock_without_links_leaves_a_recoverable_repository`:
  20.745s before,
  0.844s after.
- `the_worktree_copy_kill_list_names_only_calls_the_flow_makes`:
  14.977s before,
  1.107s after.
- `a_saved_pull_lands_while_the_service_finishes_its_own_hold_on_the_index`:
  9.353s before,
  2.692s after.
- `a_saved_pull_lands_when_the_services_own_hold_on_the_index_ends`:
  9.339s before,
  2.761s after.
- `a_pull_merge_landed_and_another_merge_of_its_work_leave_one_merge`:
  7.436s before,
  0.955s after.

The whole filter took `146.975s` before and `31.837s` after.
The two whole modules (`pull_isolation` and `fault_trace`,
with the four new reach controls) ran 79 tests:
79 passed,
`Summary [42.558s]`.

## What is left

- The source-tree scan tests (`628.4s`,
  316 tests) still read the same source tree per test;
  the repeated fraction was not measured.
  A measured option not taken is below.
- The built-program tests (`3267.7s`,
  2127 tests) run the program and Git under test;
  their own work is not removable.
- The fault cases themselves are expected to be bounded by their fixture,
  commit,
  recovery and removal work rather than by the greeting wait;
  the two storage tests took `29.927s` and `31.825s` after,
  against `59.922s` and `61.958s` before.

## Measured options not taken

- One prepared form of the source tree on disk for the 316 source rule tests
  (`perf/git-policy-cli-source-rule-tests-read-the-tree-once`,
  `44019cad2e4`):
  on a Beam machine the module took 17 s instead of 31 to 35 s.
  On the Namespace machines the push check normally gets,
  the module is 148 s of 5,026 s (run 52323118299) and 274 s of 5,497 s (run 52330877565) of test time,
  3 to 5 %,
  so half of it saves 5 to 10 s of a run of more than six minutes;
  on a GitHub machine with four processors it is 628 s of 6,284 s.
  It costs about 1,200 lines and a cache that must never be stale.
  Decided by Claude on 2026-12-28:
  not worth it.
- With sixteen slots on a sixteen-processor machine the processors are busy 4.4 to 4.7 of 16 on average,
  so the tests mostly wait.
  The seven shortened minute tests changed the whole from 345.6 s to 343.1 s there,
  which is within the noise.
  The number of tests at once is being measured apart (32 instead of 16).
