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

The commit service's greeting wait has no switch and is unchanged:
a shorter one in the controls would also cut a healthy service that is slow under the tracer.

The seven ceiling controls were measured on the rented machine `pl-lock`:
`424.476s` test-time before at `1fd48075317` (`122.444s` wall) against `19.108s` test-time after at `744a0f2b087` (`6.323s` wall).

The pull controls shorten `CLI_GIT_TEST_ONLY_REFERENCE_LOCK_WAIT_MS` to `200ms`.
Measured on 2026-12-28 with the arm `AlreadyLanded` of `settle_a_failed_step` taken out,
the repeated control of the moved branch was red twice in 314 rounds with the shortened wait
and once in 54 with the shipping one.
That race is now brought about on purpose by `a_pull_whose_merge_another_command_lands_succeeds`,
and the control of the moved branch runs one round for what else it shows.
The pull-behind-a-held-commit control keeps its ten rounds,
because it was kept at ten to meet a race between two writers of one merge record.
On the rented machine `perf-probe` at `a5c0c5525e9` they took:

- `a_pull_waits_behind_a_held_commit_and_lands_after_it`:
  0.820s for one round (ten rounds were 78.416s at job `161749935264`).
- `a_pull_whose_branch_moved_by_the_held_commit_lands_on_the_new_tip`:
  0.853s for one round (twenty rounds were 159.165s).
- `a_pull_merge_landed_and_another_merge_of_its_work_leave_one_merge`:
  0.892s (was 8.021s).
- `a_saved_pull_lands_when_the_services_own_hold_on_the_index_ends`:
  2.808s (was 9.747s).
- `a_saved_pull_lands_while_the_service_finishes_its_own_hold_on_the_index`:
  2.712s (was 9.662s).

The fault controls on this branch count every call of a list in one traced commit instead of one commit per call.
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

## Before and after

Before at `728eb0cb94c` on the rented machine `perf-before`,
after at `929303f58e8` on one of the same size (8 vCPUs,
16 GiB),
with twenty and ten rounds:

- `a_pull_whose_branch_moved_by_the_held_commit_lands_on_the_new_tip`:
  146.958s before,
  15.498s after.
- `a_pull_waits_behind_a_held_commit_and_lands_after_it`:
  73.070s before,
  7.400s after.

The fault lists count all calls in one trace:
`the_service_kill_list_names_only_calls_the_flow_makes` and `the_worktree_copy_kill_list_names_only_calls_the_flow_makes`
took 24.989s and 14.977s before,
and under 3.4s after.
The two whole modules (`pull_isolation` and `fault_trace`) ran 80 tests:
80 passed,
`Summary [80.053s]`.

On 2027-01-01,
on one rented Beam machine (8 vCPUs,
16 GiB),
the control of the moved branch took `43.288s` with sixty rounds at `9233cb1e170`
and `0.724s` with one round at `2c92076c993`.
The guard `a_pull_whose_merge_another_command_lands_succeeds` took `0.209s` green with the mend
and `0.301s` red with the arm `AlreadyLanded` of `settle_a_failed_step` taken out,
where the pull refused the merge as not applied and Git exited 128;
the one-round control still passed without the mend.

## What is not mended

A command waits the shipping ten seconds for a service that died before or during its commit,
because it cannot tell that from a service another command is just starting.
A first change ended that wait at the first connection nothing answered.
It was taken out again on 2026-12-28 (**Written by Claude**):
it stood before the step that replaces a retired service of an older release,
and two commands that start the service together would have failed one of the two commits.
The gain was about six seconds of a run of 343 s.

## What is left

- The source-tree scan tests (`628.4s`,
  316 tests) still read the same source tree per test;
  the repeated fraction was not measured.
  A measured option not taken is below.
- The built-program tests (`3267.7s`,
  2127 tests) run the program and Git under test;
  their own work is not removable.
- The fault cases of the two storage tests wait the shipping greeting bound,
  as the section "What is not mended" says.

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
  The number of tests at once was measured apart,
  as the section "More tests at once" says.

## More tests at once

Measured on 2026-12-28 on Beam machines with 16 processors and 32 GiB,
each run of all 16,120 tests on a machine of its own:

- 16 at once,
  nextest's default there:
  345.6 s,
  343.1 s and 341.3 s.
- 32 at once:
  254.2 s and 247.5 s.

The last run of each kind used one script and one commit (`e2e1eabce40`),
and the same 18 tests were red in both,
all of them on the list of tests a bare machine cannot pass.
A third run with 16 at once met a machine that was several times slower
(1,196.9 s,
2.1 of 16 processors busy);
ten more tests were red there.
The push check ran two tests for each processor for a few hours that day.
On a Namespace machine with 16 processors all 16,128 tests passed in 263.1 s (run 52378232822),
in place of 366.5 s with nextest's default (run 52363648640),
but the next run on `main` had one red test (run 52379576314),
and rounds of the service tests alone at 32 had two others.
The results are not the same,
so the push check is back at nextest's default
until the tests that depend on which of two threads comes first are mended
and ten whole runs at 32 are green.
The change to bring back is `0da5256cad1`.

It came back at 20:31 the same day (`0ad46878bb3`),
after the known tests were mended and ten whole rounds on bare machines were green but for the tests such a machine cannot pass.
That evening it went back to nextest's default again:
the 16,161 tests took 253 s to 284 s,
and three of the runs were red in four tests that depend on who is quicker.

- `a_request_line_whose_newline_never_arrived_is_refused_and_lands_nothing` read its log once;
  mended in `ec7480a52a6`.
- `a_service_killed_at_each_point_of_an_amend_lands_it_exactly_once` met a killed service's address that was still taken;
  mended in `a2d9f0572ad`.
- `every_pointer_is_found_beside_large_files_in_every_form` asked for deltas that Git chooses by thread timing;
  the fixture now packs with one thread.
- `a_taker_stays_when_the_makers_branch_is_deleted_before_another_landing` removed a worktree
  that the landing may have removed on the spot;
  it now removes only what stands.

The last two do not need 32 tests at once to be red,
only a moment of bad luck,
which comes more often then.
Two for each processor was to come back when ten whole runs at it are green on a machine like GitHub's,
with 16 processors and 32 GiB.

### Two for each processor since 2026-12-31

The owner decided on 2026-12-31 that the two steps left open here are made together:
the control `a_merge_lands_after_an_earlier_held_commit_of_its_branch` gets the short wait for a held reference lock
that the pull controls have,
and keeps its twenty rounds;
and two tests run for each processor once ten whole runs are green.

In twelve of fourteen runs of 2026-12-30 that control was the last test to end.
It took 147 s to 151 s there and takes 20 s now.
The four tests that still take a minute start first,
by the priority in `.config/nextest.toml`.

A first round of ten runs was green eight times and showed two causes that need no 32 tests at once,
only a moment of bad luck:

- `a_removal_beside_the_copy_of_many_package_folders_goes_through_and_the_copy_starts_no_further_folder` was red twice.
  It found a defect of the wrapper itself:
  a process that ended after the listing counted as a foreign program,
  so the removal was refused.
  Mended by `WhoseProcess::EndedMeanwhile`.
- `the_abandon_frees_the_answered_map_off_the_adding_thread` was red once.
  The size read noted its answer before it sent it;
  the note now follows the send.

The ten runs after both repairs were green,
each with 16,462 tests in 165.9 s to 177.5 s
(runs 52989948086 to 52991818411).
Two runs of the same day with one test for each processor took 368.7 s and 373.2 s
(runs 52983124824 and 52979239801),
and all of these runs start each test with an empty home.
