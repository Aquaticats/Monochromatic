# monochromatic-disposable-test-folders

Makes disposable folders,
helper child processes and output sinks for tests,
and runs a child under a file-size limit.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

A test that is written once and run by more than one program needs a folder no other test reads,
a helper process that dies with the test that started it,
and a place to keep what a child printed.
This crate is that half of a test suite and nothing else:
it reads no repository,
it names no part of any program
that uses it,
and it takes every value a caller would otherwise read from a program as an argument.

## What it holds

Its one folder is `folders_child_processes_and_sinks_a_test_throws_away`,
and each file of it is one job:

- `disposable_test_folders` makes the folder of one test,
  registers it for removal when the test ends however it ends,
  and arms the watchdog that ends a run which stops making work of any kind.
- `run_progress`,
  `run_progress_one_look`,
  `run_progress_readers`,
  `run_progress_watchdog`,
  `run_progress_judge`,
  `run_progress_ending` and `run_progress_look_figures` are that watchdog:
  what a look at this process and the processes under it found,
  which threads are reading,
  and the clock that decides a run that shows nothing is stuck.
- `test_process_owner`,
  `child_test_process`,
  `helper_process_test_support`,
  `a_child_that_reports_itself`,
  `no_threads_child_test_support`,
  `umask_child_test_support`,
  `descriptor_limit_child_test_support` and `argument_limit` start a helper process,
  own it,
  and end it on every path out of the test.
- `file_size_limit_child_test_support` runs a child under a file-size limit,
  which is the one job the README names first of the two that need a system call.
- `fixture_root_taking_any_name`,
  `fixture_inode`,
  `root_namespace_test_support`,
  `mounting_the_proc_of_this_pid_namespace` and `pid_namespace_controls_that_ran_elsewhere` are the
  folder and namespace facts a fixture is chosen by.
- `test_alive`,
  `signal_disposition_of_the_process`,
  `text_without_the_paths_a_fixture_chose`,
  `ticker_beside_a_wait` and `the_bounds_a_controls_wait_gives_up_under` are the small services a control needs:
  whether its folder is still worked in,
  how a signal was disposed of,
  a page of text with the run's own paths taken out,
  a future awaited beside a counter,
  and the two waits a control gives up under.

## The two dependencies, and why each is one

`libc` for the calls a test's fixture cannot make through `std`:
`clone3`'s `set_tid`,
a helper's process group,
a child's umask,
and the number of the thread that reads a run.

`tokio` for one current-thread runtime,
so a control can await a wait and count beside it:
a wait that holds its thread leaves the counter no turn,
and a count above zero is what shows the wait was awaited rather than slept.

`cargo tree --depth 1` lists those two and nothing else.
The crate uses no other crate of this repository,
which is what lets every library lifted after it take it as a dev-dependency.

## What a caller's own tests reach, and how

This crate is test-only.
The program's test support re-exports the names its tests already wrote,
so a path such as `crate::testing::test_support::fixture` still names the same function:

```text
monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::
    <file>::<item>
```

## Self-starting tests

`child_test_process::finished` and `passed` require the child's output to show that one test ran and passed,
because a name that matches no test ends successfully and runs nothing.
Fifteen language tests of `package/ide/app` ran nothing from 2026-11-26 until their names were fixed on 2026-12-27;
every other place that starts itself was looked at then and runs a test,
except that the names `async-prompt` takes from a variable were not compared,
and the Git wrapper's remaining places still use helpers of their own.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
