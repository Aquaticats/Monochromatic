# The wrapper's unit-test watchdog ended tests that were waiting for the disk

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/foundation/private_storage.rs` is now `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/saving_private_files.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `681e11f752`.
`package/git-policy/cli/src/native/lfs/lfs_upload_tests.rs` is now `package/git-policy/cli/src/uploading_large_files/running_the_large_file_upload_before_a_push/lfs_upload_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `b0740795c2`.
`package/git-policy/cli/src/native/lock/single_owner_claim.rs` is now `package/git-policy/cli/src/converting_the_main_checkout/single_owner_claim.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `ee1be08262`.
`package/git-policy/cli/src/native/process/signal_relay.rs` is now `package/starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-09 in `b5e650de3c`.
`package/git-policy/cli/src/native/process/signal_relay_tests.rs` is now `package/starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-09 in `b5e650de3c`.
`package/git-policy/cli/src/native/push/push_progress.rs` is now `package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/measuring_progress_of_a_program_and_what_it_started.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-09 in `b5e650de3c`.
`package/git-policy/cli/src/native/subvolume/fs_btrfs_ioctl.rs` is now `package/git-policy/cli/src/linux_file_and_disk_calls/fast_copies_and_swaps_on_linux/btrfs_folder_copy_calls.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `d675b8ba5f`.
`package/git-policy/cli/src/native/subvolume/subvolume_index_files.rs` is now `package/git-policy/cli/src/converting_the_main_checkout/subvolume_index_files.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `d675b8ba5f`.
`package/git-policy/cli/src/native/testing/run_progress.rs` left the tree on 2026-12-08 in `0438c730a8`.
`package/git-policy/cli/src/native/testing/test_process_owner.rs` left the tree on 2026-12-08 in `0438c730a8`.
`package/git-policy/cli/src/native/testing/test_support.rs` is now `package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `dcea34460e`.
`package/git-policy/cli/src/native/testing/test_support_tests.rs` is now `package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `dcea34460e`.
`package/git-policy/cli/src/native/worktree/worktree_convert_journal.rs` is now `package/git-policy/cli/src/converting_the_main_checkout/worktree_convert_journal.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `3bfda14f60`.
`package/git-policy/cli/src/native/worktree_copying/worktree_copy_lifecycle_tests.rs` is now `package/git-policy/cli/src/running_the_real_git_program/what_one_ignored_file_copy_is_handed_and_answers/worktree_copy_lifecycle_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `9cc7df8f05`.

`package/git-policy/cli`'s unit tests run one process per test (`cargo nextest`),
and the first fixture a test makes arms a watchdog
(`package/git-policy/cli/src/native/testing/test_support.rs`).
Until 2026-11-09 that watchdog was a wall clock:
it slept 120 s from the moment it was armed and ended the process with
`the unit-test run exceeded 120s: a test is stuck`
(`SIGABRT`),
whatever the test was doing.
The tests that copy a checkout into btrfs subvolumes spend almost all of their time waiting in the kernel,
so the wall clock ended tests that were working,
and which tests it ended followed the host's load.

Note 2026-11-25:
`cargo-nextest` is absent from these worktrees,
so this module runs as threads of one `cargo test` process.
A guard that is process-wide,
or a test that signals that process,
then reaches every control of the module;
the section section `A control that signalled the test binary itself` is the measured case.

## Symptom

Two host runs of the library suite on 2026-11-08:

- one ran 4,842 tests,
  4,821 passed,
  18 failed and 3 timed out.
  Every failure was the abort named in section `Symptom`,
  and every one of them was in the `subvolume::*` and `worktree::worktree_convert*` families;
  the three timeouts were `subvolume_migrate` tests stopped at the runner's own per-test limit
  (`.config/nextest.toml`,
  `slow-timeout` 60 s times `terminate-after` 5,
  310 s in the log).
  The same families passed 84 of 84 alone in 42 s.
- the other aborted 4 tests with the same line,
  while the wrapper logged a `git index-pack` that showed no sign of work for 50 s.

## What was measured

Method:
`mise run //package/git-policy/cli:native:test:host -- --no-fail-fast subvolume:: worktree::worktree_convert`
in a scope of four processors,
with a scratch sampler reading every task's `stat`,
`io` and `wchan` for the whole process tree every 250 ms
(not part of the repository).
Host:
btrfs on dm-crypt with `compress=zstd:3`,
8 processors,
load average 62 to 107 from other sessions,
the fixture root on the build volume
(`<target>/debug/build/monochromatic-git-policy-cli/test-fixtures`).

- 347 tests matched the two families,
  193 s of wall time,
  exit 0:
  at that load no test reached the wall clock,
  so the run is the shape of the failure without the failure.
  The durations of the 347 add up to 729.5 s across eight test processes.
- Of the 9,050 thread-samples of the test processes themselves,
  2,820 (31.2 percent) were state `D`,
  223 (2.5 percent) runnable and 6,005 (66.4 percent) sleeping.
- The disk waits,
  as shares of those 2,820 samples:
  `wait_log_commit` 52.5 percent,
  `wait_for_commit` 12.6,
  `wait_current_trans` 11.6,
  `btrfs_btree_wait_writeback_range` 7.5,
  `folio_wait_bit_common` 5.5,
  `blk_mq_get_tag` 2.9,
  `btrfs_commit_transaction` 2.4,
  `btrfs_sync_log` 1.4,
  `barrier_all_devices` 1.3,
  and under one percent each for `btrfs_mksubvol`,
  `btrfs_delete_subvolume`,
  `btrfs_tree_read_lock_nested`,
  `read_extent_buffer_pages`,
  `switch_commit_roots` and `kernel_clone`.
- Per test,
  the duration and the share of its life in `D`:

  - `subvolume::subvolume_btrfs_tests::a_real_migration_resumes_after_a_kill_on_each_side_of_the_exchange` 69.01 s,
    98 percent;
  - `subvolume::subvolume_migrate::tests::a_rerun_after_a_simulated_kill_at_every_step_completes` 64.00 s,
    94 percent;
  - `subvolume::subvolume_btrfs_tests::a_real_rollback_removes_the_subvolumes_whatever_the_mount_option_is` 31.80 s,
    98 percent;
  - `subvolume::subvolume_command::ownership_tests::a_second_command_on_one_checkout_is_refused_whatever_its_mode`
    31.14 s,
    99 percent;
  - `subvolume::subvolume_migrate::tests::the_new_checkout_holds_the_index_locks_until_the_indexes_are_rewritten`
    28.86 s,
    96 percent;
  - three more `subvolume_btrfs_tests` at 26.33 s,
    26.19 s and 26.08 s,
    97 to 99 percent;
  - `worktree::worktree_convert::ownership_tests::a_conversion_an_older_release_left_unfinished_is_finished` 19.95 s,
    88 percent.

- Alone in the same tree,
  the heaviest test took 47 s,
  43.25 of them in `D`,
  and the longest stretch in which it showed no sign of work at all was 0.0 s.
- The longest stretch any process of the family showed nothing
  (no bytes,
  no processor time,
  no task runnable and none in `D`) was 8.0 s,
  of one test and the `git` it waited for;
  every test that the disk made slow showed 0.0 s.
- The longest uninterrupted disk wait of one process was 24.5 s,
  in that 69 s test;
  next came 20.0 s,
  20.0 s and 17.0 s.

What the waits are:
the migration writes its journal and flushes the file and its directory at each phase
(`package/git-policy/cli/src/native/worktree/worktree_convert_journal.rs`),
the index rewrite flushes the file it installs
(`package/git-policy/cli/src/native/subvolume/subvolume_index_files.rs`),
and the real-platform controls create,
exchange and destroy subvolumes
(`package/git-policy/cli/src/native/subvolume/fs_btrfs_ioctl.rs`).
Each flush waits for a btrfs log commit and each of those ioctls for a transaction commit,
which is what `wait_log_commit` and `wait_current_trans` name.
A `strace --follow-forks -yy -e trace=fsync` of the heaviest migration control shows 90 flushes:
28 journal files,
10 claim files,
8 index locks and 39 directories.

## Root cause

The watchdog judged the wall clock:

```rust
const RUN_LIMIT: std::time::Duration = std::time::Duration::from_secs(120);

pub(crate) fn arm_watchdog() {
    static ARMED: std::sync::Once = std::sync::Once::new();
    ARMED.call_once(|| {
        let _armed = std::thread::Builder::new().spawn(|| {
            std::thread::sleep(RUN_LIMIT);
            eprintln!("the unit-test run exceeded {RUN_LIMIT:?}: a test is stuck");
            std::process::abort();
        });
    });
}
```

`cargo nextest` runs each test in a process of its own,
so this clock is one test's clock,
and a wall clock cannot tell a test that waits for the disk from one that waits for something that never happens.
A test that is 98 percent disk wait needs 120 s when the disk is about a hundred times slower than in an idle minute,
which is what the two reported runs met.
The three tests that reached the runner's own per-test limit instead are the same family:
a process whose task sits in one uninterrupted disk wait cannot finish its exit until that wait returns,
and the longest single uninterrupted disk wait measured here was 24.5 s.

## The watchdog now

`package/git-policy/cli/src/native/testing/run_progress.rs` reads the signs the wrapper already reads for the child
processes it waits for (`package/git-policy/cli/src/native/push/push_progress.rs`):

- the state of every task of the test process and of every process it started
  (`R` can run,
  `D` waits for the disk),
- their processor ticks,
- the bytes each moved,
- and how many tasks and processes there are,
  so a run that starts or ends an entity counts as work.

A run that shows none of them for `QUIET_WINDOW` ends the process;
a run that is moving is left alone however long it takes.

A look that cannot be read (a task that ended while it was read,
or a process out of file descriptors) is neither a sign of work nor proof that the run stopped:
the quiet clock keeps running through it,
so a run whose counters never come back ends and does not wait for a reading that never comes,
and a later look that reads the run counts again.
The judge says which of the three endings it reached:
`Quiet` (signs read,
nothing moved),
`Unreadable` (no counters could be read for the window,
though earlier looks read them),
and `Unmeasurable` (no look ever read them,
so the wall clock is the bound).

```rust
pub(crate) fn observe(&mut self, elapsed: Duration, look: Option<Look>) -> Option<Ending> {
    let Some(current): Option<Look> = look else {
        return self.ending_without_a_look(elapsed);
    };
    self.last_read = Some(elapsed);
    let moved: bool = self.previous.is_none_or(|before: Look| {
        return before.bytes != current.bytes || before.ticks != current.ticks || before.members != current.members;
    });
    if moved || current.working {
        self.last_change = elapsed;
    }
    self.previous = Some(current);
    return self.ending_after_the_quiet_stretch(elapsed);
}
```

The window stays at 120 s,
which is fifteen times the longest quiet stretch these families showed (8.0 s)
and four times the longest single disk wait (24.5 s),
and the runner's own per-test limit stays above it.
Where a system counts no task's work,
the window is a fixed deadline as it was before,
and the ending says so instead of claiming the run showed nothing.

The line a stuck test leaves names the figure and the signs:

```text
the unit-test run showed no sign of work for 120.1 s (no task able to run or waiting for the disk, no processor time, no bytes moved, and no process or task started or ended): a test is stuck
```

Since 2026-11-11 the line ends `and no process or task started`:
a figure that fell is a task that ended or one the look could not read,
and neither is the run working,
so only a task whose own figures grew counts (`Judge::observe`,
amended later that day by the review of pass 9 below:
the totals a look adds up fall when a task ends,
so the tasks themselves are compared).

A test that hangs from its start ends after the window plus up to the runner's own 60-second line:
libtest prints `has been running for over 60 seconds` at 60 s,
which is a write and therefore a sign of work,
and the quiet stretch then begins again.
Measured on a planted stuck test:
`SIGABRT [ 180.905s]` with `no sign of work for 120.1 s`.

## The flushes the controls did not need

With the wall clock gone,
the migration controls still took minutes under load and one of them reached the runner's own 300 s limit
(`TIMEOUT [ 305.127s]`),
so the remaining bound was the next wall clock in line.
The flushes above are not what those controls claim:
a control that simulates a kill in the process loses no page cache,
so its journal and index flushes prove nothing there.

Measured,
the same control twice on each fixture root,
alternating:

- on the btrfs fixture root:
  35.433 s and 32.199 s;
- with `CLI_GIT_TEST_ROOT` on a tmpfs (`/run/user/1000`):
  2.149 s and 2.381 s.

So 94 percent of the test was the flushes.
`Platform::flushes_to_disk` now answers whether a platform's writes are flushed:
`LinuxPlatform` flushes,
and a stand-in platform says no.
`subvolume_command::execute` and `worktree_convert::convert_worktree` install the answer of the platform whose call is
running for that call's whole extent (`subvolume_file_write_steps::WritesKeptInMemory`,
whose first name,
`without_flushing_for_this_thread`,
this record keeps as its original text and which the code renamed on 2026-11-09):
a stand-in that keeps its writes in the page cache turns the flushes off,
and a platform that flushes turns them back on,
which is what keeps a real-platform call nested inside a control's simulated run durable.
The switch is a thread-local value that goes back however the run ends.
The same control then took 15.4 s.
The rest of its flushes were the claim publishes of `package/git-policy/cli/src/native/foundation/private_storage.rs`
and of `package/git-policy/cli/src/native/lock/single_owner_claim.rs`,
which the migration did not reach through the platform.
Those two were measured on 2026-11-09T15:44:00-05:00 and are the switch's as well now:

- one migration command took 79 s at a load average of 119,
  of which `take_claim` was 23.9 s (a record write of 16.2 s and its directory flush of 7.7 s) and its release 22.2 s;
- the two index installs took 6.9 s each,
  because a rewrite is a job of the blocking pool and never inherited the calling thread's answer,
  so the run's answer about the disk now travels with the job.

After the change the same claim took 1.0 ms and the same index rewrite 5.0 ms,
the twelve kill points of `subvolume::subvolume_migrate::tests::a_rerun_after_a_simulated_kill_at_every_step_completes`
fell from 384 s to 110 s one after another and 25.2 s side by side,
and the whole `worktree::worktree_convert::ownership_tests` module from 193.1 s to 55.4 s.
What a crash leaves is still the real platform's question:
`LinuxPlatform` flushes,
and only a stand-in that says otherwise keeps its writes in the page cache.

## The flushes two worktree-copy controls did not need (2026-11-10)

Two controls of `package/git-policy/cli/src/native/worktree_copying/worktree_copy_lifecycle_tests.rs`,
`a_creation_recovers_a_dead_journal_first` and
`a_refused_add_leaves_no_record_for_the_worktree_another_command_completed`,
were ended by the runner's per-test limit at 300 s in a 344-test run and passed alone.
What the time went to was unmeasured then;
this is the measurement.

### Symptom

`nextest` ends a test after `slow-timeout` 60 s times `terminate-after` 5
(`package/git-policy/cli/.config/nextest.toml`),
which reads as `TIMEOUT [ 305.127s]`.
The first control took 0.7 s to 27.3 s alone before this change,
and the second passed alone in 0.67 s.

### What was measured

On this host (btrfs on dm-crypt with `compress=zstd:3`,
the fixture root under the build volume,
load average 20 to 70 from other sessions),
2026-11-10:

- `strace -f -c -w -e trace=fsync` around the control alone:
  35 flushes and 0.67 s of a 1.36 s run for the first control,
  51 flushes and 0.32 s of a 0.67 s run for the second.
- `strace -f -y -e trace=fsync` shows where they go:
  15 of the 35 flush the journal root directory (`<git dir>/monochromatic-git-policy-cli-worktree-copy/v1`),
  the rest are the journal's and the claims' record files,
  4 are the install log,
  and 1 is a registration's owner file.
- With the same control on a tmpfs fixture root (`CLI_GIT_TEST_ROOT=/run/user/1000/...`),
  the same 35 flushes took 0.47 ms in total and the run took 0.31 s:
  the work is not what costs the time.
- A probe writing what the journal writes (one 35-byte record,
  the file flush,
  then the directory flush) every 200 ms on the fixture root,
  sampling the flushing task's `wchan`:
  at a load average of 20 to 33 the record flush was p50 6.7 ms,
  p95 640 ms and max 3,863 ms in one minute,
  and p50 17.6 ms,
  p95 3,996 ms and max 20,038 ms in the next;
  the waits named were `btrfs_btree_wait_writeback_range` (500 samples),
  `lock_extent_buffer_for_io` (247),
  `read_extent_buffer_pages` (63),
  `btrfs_commit_transaction` (51),
  `handle_reserve_ticket` (49),
  `folio_wait_bit_common` (33),
  `barrier_all_devices` (13) and `blk_mq_get_tag` (11).

So 35 to 51 commits at this disk's worst minutes is the 300 s:
8.6 s per flush at the limit is inside the measured 20.0 s maximum.

### Root cause

A `git worktree add` through the wrapper publishes a stage claim,
a journal,
an install log and a registration's owner file,
and removes the journal when the copy completes,
and each of those publishes and removals flushes its file and its directory
(`worktree_copy_journal.rs:411`,
`worktree_copy_journal_removal.rs:111`,
`worktree_copy_stage_claim.rs:124,235,295`,
`worktree_copy_install_log.rs:257`,
`private_storage.rs`).
The control checks nothing about what a crash leaves,
so none of those flushes proves anything there,
and a filesystem commit is what every other process of the machine is waiting for at the same time.

### The controls now

The three controls of that file whose subject is neither a crash nor the flush itself call
`keep_the_durability_writes_in_the_page_cache()`,
which is `private_storage::skip_the_durability_syncs_here()`:
the answer the migration and conversion controls already give `Platform::flushes_to_disk`.
Two writers keep a handle of their own,
the install log and a registration's owner file,
so they flush through `private_storage::flush_file_when_faithful`,
which reads the same answer.
Every sync is still recorded (`record_file_sync`,
`record_directory_sync`),
so a control whose subject is the order of the flushes reads them as before.

The first control then made no flush at all and ran in 0.22 s,
the second in 0.26 s on the same host,
and 0.092 s and 0.095 s inside the whole library suite.

### Verification

- The new control `a_settlement_whose_control_checks_no_crash_keeps_its_writes_in_the_page_cache`
  reads the process's answer in the middle of a settlement and reads the recorded syncs after it.
  Before the change it failed with
  `assertion `left == right` failed: the settlement's durability writes stay in the page cache for a control that checks nothing about a crash: left: [true], right: [false]`,
  and after it passes.
- `strace -f -c -w -e trace=fsync` then reported no `fsync` line for either control,
  where it had reported 35 and 51.
- The 464 tests of `worktree_copying::`,
  `private_storage`,
  `install_log`,
  `worktree_add_binding`,
  `worktree_ladder`,
  `conclusion_copy`,
  `merge_isolation_journal` and `shadow_refs`:
  `464 tests run: 464 passed` in 12.4 s,
  which is the same set that reads the sync records.
- The whole library suite (`mise run //package/git-policy/cli:native:test:host -- --no-fail-fast`),
  on the tree of `8e6e326c8e`:
  `6080 tests run: 6080 passed (1 slow), 14 skipped` in 156.762 s,
  the slow one the push control that is slow on purpose
  (`push::push_slow_server_tests::a_push_over_http_waits_past_the_old_low_speed_cutoff_and_lands`),
  run while another session was using the host.
  The pipe control in section `Verification` was added after that run;
  its own run and the 405 tests of `private_storage`,
  `worktree_copying::`,
  `worktree_add_binding` and `install_log`
  (`405 tests run: 405 passed`) are the runs it had.
- `cargo build --bin monochromatic-git-policy-cli` (`native:build`),
  which compiles the `#[cfg(not(test))]` arm where `syncing_is_faithful` is the constant `true`.
- The two branches of `private_storage::flush_file_when_faithful` are told apart by the flush itself,
  not by its record:
  `the_durability_answer_decides_whether_a_file_is_flushed` flushes a pipe's write end,
  which `fsync` refuses with `EINVAL` (`Err(Os { code: 22, kind: InvalidInput, ... })`),
  and asserts the refusal is an error while the answer is faithful and no error once the answer skips it.
  With the helper's skip branch removed (`if false && !syncing_is_faithful()`),
  the control failed with `the answer skips the flush the pipe refuses: Err(Os { code: 22, ... })`;
  restored,
  it passes.
  That closes the reading a reviewer of another vendor made of an earlier tree:
  a record cannot tell a kept flush from one that happened.
  The install log's flush of a torn tail (`worktree_copy_install_log.rs:253`) is still not exercised under the skip
  answer,
  because the controls that open a log always open a whole one.

### The whole library suite on this host

`mise exec -- cargo nextest run --locked --offline --lib --no-fail-fast` in one 600% CPU,
12 GiB cgroup took 1311 s and printed `6607 tests run: 6603 passed (10 slow), 3 failed, 1 timed out, 19 skipped`.

Four problems came out of it.

- `testing::run_progress::tests::a_stuck_run_ends_its_process` hit nextest's `300.010 s` timeout,
  because it waited for its child with `run_child`,
  which had no bound at all.
  Every control's child is now waited for inside `CHILD_DEADLINE`
  (both `run_child` callers use `run_child_with_stderr_until`).
  With that child arming no watcher the control fails after `45.123 s` with
  `the watchdog ended the child that stopped moving`,
  where the same runaway child held the test to the runner's limit before.
- `a_stuck_run_ends_its_process_though_its_report_cannot_be_written` failed at 45.071 s
  and `a_wait_does_not_keep_the_watchdog_alive` at 45.068 s:
  both waited out `CHILD_DEADLINE`,
  so no watcher ended those children in 45 s.
  The same controls pass alone (1.61 s each),
  in the `testing::` family (`31 tests run: 31 passed`),
  and beside the `subvolume::` family at 2 CPUs and at 6 CPUs,
  where six traced children all ended at 1.5 s with `working: false` and one unchanged figure.
  What held them in that one run is not measured.
  A look that is never taken cannot end anything,
  so a child the host never schedules is one candidate;
  the accounting change cannot be the cause,
  because it removes one term from the figure judged and leaves every other read where it was,
  so a run can only be judged quiet sooner than before.
- `repair::package_repair_prewarm::tests::a_worktree_added_again_at_the_same_path_gets_its_own_filling`
  failed in 0.028 s and belongs to another family.

### What is not claimed

- The switch is a control's process,
  not its test:
  a run that puts several tests in one process (libtest,
  as an `strace` probe does) carries it from one test to the next.
  Every task of this package runs the binary through `nextest`,
  which is one test per process.
- The records of the syncs are per thread (`private_storage_syncs_test_support.rs`),
  so a sync site that moved onto a worker thread would move its record with it and the record assertions here would
  have to follow.
- The flush count after the change is measured by `strace`;
  no control counts them,
  because nothing in the process sees a flush that happened.
  The records are what the controls read,
  and the new control asserts the records of all three writers that keep one (the journal root directory,
  the install log,
  and the registration's owner file).

### What does not work

- Raising `slow-timeout` or `terminate-after`:
  it moves the load at which a working control is ended,
  which is the argument this record already makes against a wall clock.
- Running the controls against a tmpfs fixture root:
  it hides the cost instead of removing it,
  and the fixture root stays on the build volume so a control sees the file system the shipped code meets.
- Leaving the flushes to the controls that keep them:
  with the page-cache switch in place but the install log and the registration's owner file flushing through their
  own handles,
  the first control still took 87.7 s and 42.0 s in two of five runs,
  of which its five remaining flushes were 73.6 s and 39.8 s.

## Verification

- Controls for the judgment,
  the look and the ending (`testing/run_progress.rs`,
  sidecar `run_progress_tests.rs`):
  a run that keeps moving is left alone;
  a run that stops moving is ended at the first look the window covers and the ending counts from the last look that
  moved;
  a task waiting for the disk is work;
  a run whose tasks come and go is left alone;
  a system that counts nothing is bounded by the clock;
  the first look is work;
  the ending names the figure and the signs;
  the look sees the processes the run started;
  and two child-process controls,
  one stuck (the process really ends with `SIGABRT` and the message) and one moving three windows past a one-second
  window (it ends on its own).
  `10 tests run: 10 passed`.
  (The controls of the 2026-11-09 review named in section `Verification` add three;
  the set now runs 13.)
- Controls for the flush switch (`subvolume/subvolume_file_write_steps_tests.rs`,
  4 tests) and for the platform answer
  (`subvolume/subvolume_platform_tests.rs`,
  `the_real_platform_flushes_its_writes_and_a_stand_in_does_not`).
  (The controls of the 2026-11-09 review named in section `Verification` add three;
  the set now runs 7.)
- The guard was shown to fail before it was kept,
  by planting the wall clock back at the top of `Judge::observe`,
  rebuilding and running the controls:
  `10 tests run: 5 passed, 5 failed`,
  with `a_run_that_keeps_moving_is_left_alone` failing
  (`left: Some(Quiet(2s))`),
  `a_run_that_keeps_moving_past_its_window_is_not_ended` failing on the child it starts
  (`the unit-test run showed no sign of work for 1.0 s ...: a test is stuck`,
  in a child that wrote 4 KiB every 100 ms),
  `a_run_waiting_for_the_disk_is_left_alone` and `a_run_whose_tasks_come_and_go_is_left_alone` failing with
  `left: Some(Quiet(1s))`,
  and `the_first_look_is_work` failing with `left: Some(Quiet(10s))`.
  Restoring the guard returned `10 tests run: 10 passed`.
- A moving run that the old wall clock ended,
  planted as a test that writes 4 KiB every 200 ms:

  - with the wall clock:
    `SIGABRT [ 120.192s]`,
    `the unit-test run exceeded 120s: a test is stuck`;
  - with the judge:
    `PASS [ 236.473s]`.

- A stuck run,
  planted as a test that waits for a message nobody sends:
  `SIGABRT [ 180.905s]`,
  `no sign of work for 120.1 s`,
  and the planted test was removed again.
- The two families and the new controls after both changes:
  `362 tests run: 362 passed (5 slow)`,
  4479 skipped,
  235.327 s,
  no timeout and no abort.
  The heaviest tests of that run were the conversion ones
  (`worktree::worktree_convert::tests::a_kill_at_every_phase_is_finished_by_a_rerun` 168.89 s and three
  `worktree_convert_command::parallel_tests` at 114 to 128 s),
  which still flush through `worktree_copying/worktree_copy_install_log.rs` and through the `Watched` platform of
  those controls,
  and the real-platform control at 43.74 s.
  None of them is near the runner's limit.

## Runs after the changes

- `mise run //package/git-policy/cli:native:test:host -- --no-fail-fast subvolume:: worktree::worktree_convert`
  before the flush change:
  347 tests,
  520 s of wall time,
  every test passed except `subvolume_migrate::tests::a_rerun_after_a_simulated_kill_at_every_step_completes`,
  which the runner ended at 305.127 s while the host ran three other sessions' suites;
  that test took 223.20 s,
  234.37 s and 161.81 s in the same family for its siblings,
  against 64 s and less in the run before.
- The same control after the flush change:
  15.423 s.
- The whole library suite,
  `mise run //package/git-policy/cli:native:test:host -- --no-fail-fast`,
  while another session ran the same suite:
  `4831 tests run: 4831 passed (1 slow), 10 skipped` in 197.5 s,
  and again on the last tree of the branch:
  `4831 tests run: 4831 passed (1 slow), 10 skipped` in 215.443 s,
  the same deliberately slow push test.
  The one slow test is `push::push_slow_server_tests::a_push_over_http_waits_past_the_old_low_speed_cutoff_and_lands`,
  which is slow on purpose.
- `mise run //package/git-policy/cli:native:clippy`:
  clean.
  The package's lint first failed on two of its own rules,
  which were fixed rather than suppressed:
  `rust/avoidable-closure` on the closures the two entry points passed to the switch,
  now a `WritesKeptInMemory` guard whose `Drop` puts it back,
  and 13 `markdown/semantic-line-breaks` findings in the new comments,
  fixed by `mise run //:format:monochromatic-lint -- package/git-policy/cli`.
  `mise run //package/git-policy/cli:lint` then passed:
  Clippy clean,
  `monochromatic-lint` 0 warnings and 0 errors,
  Oxlint 0 warnings and 0 errors.

## The cross-vendor review of 2026-11-09 and what it found

A reviewer of another vendor read this branch and found five defects.
All five held,
each was shown by a control that failed before its fix,
and each is fixed or guarded here.

- `Judge::observe` returned before any deadline when a look could not be read
  (`let current: Look = look?`),
  so a test that exhausted its file descriptors and then blocked was never ended.
  It now keeps the clock running through a look that reads nothing,
  and ends as `Unreadable` when the window passes without a reading.
- the first look decided whether the system counts work at all,
  so one unreadable first sample made every later readable look irrelevant and the wall clock ended a working run.
  Whether a look has ever read the system is now `last_read`,
  and a look that reads again counts again.
- a nested call on the real platform inherited a stand-in's skipped flushes,
  because the entry points installed the switch only for a platform that does not flush.
  Both entry points now install the platform's answer for every call,
  so a call that flushes turns the flushes back on for its own extent.
- two watchers of one process kept each other alive:
  `look` left out only the reading thread,
  so the other watcher's `/proc` reads moved the run's byte counter.
  Every watcher now lists its own thread in `WATCHING_THREADS` when it starts,
  and `look` leaves out every thread in it.
- the file-write control proved only that the bytes arrived,
  and a read of a page-cached file does not flush,
  so it stayed green with the durable flush removed.
  `the_switch_decides_whether_a_write_is_flushed` writes to `/dev/null`,
  whose flush the kernel refuses with `EINVAL`,
  so the branch that skips the flush and the branch that makes it give different answers.

The controls fail as the reviewer predicted when their fix is planted out.
Measured on this host on 2026-11-09:

- with the pre-fix judgment:
  `a_run_whose_counters_stop_being_readable_is_ended` panicked with
  `the run ends rather than wait for a reading that never comes`,
  and `a_first_look_that_cannot_be_read_leaves_the_later_ones_to_judge` failed with
  `assertion left == right failed: step 4 moved`,
  `left: Some(Unmeasurable(2s))`,
  `right: None`;
- with the entry points installing the switch only when the platform says no,
  both flush-scope controls failed with `left: Some(false)`,
  `right: Some(true)`;
- with `look` leaving out the reading thread alone,
  `two_watchers_do_not_keep_each_other_alive` failed with
  `assertion left == right failed: a watcher ended the process:`,
  `left: None`,
  `right: Some(6)`,
  after the child ran its whole five seconds;
- with the durable file flush removed,
  `the_switch_decides_whether_a_write_is_flushed` failed with
  `the write made the flush and the kernel refused it: Ok(())`,
  and with the skip branch removed it failed with
  `the switch skipped the flush, so the refusal was never met: Err(Os { code: 22, kind: InvalidInput, message: "Invalid argument" })`.

The judge and flush controls after the fixes:
`20 tests run: 20 passed`
(`run_progress` 13,
`subvolume_file_write_steps` 7;
the later controls named in the next subsection make it 21).

The moving-run control was then asked the question the review said it could not answer.
With the child's 4 KiB write removed and its sleeps kept,
`a_run_that_keeps_moving_past_its_window_is_not_ended` fails as it must:
`the moving child ended on its own:` and
`the unit-test run showed no sign of work for 1.0 s (no task able to run or waiting for the disk, no processor time, no bytes moved, and no process or task started or ended): a test is stuck`.
Before the fix the same control passed with the write removed,
which is the finding.
The write was restored and the control passed again (`PASS [ 3.031s]`).

What the review did not measure:
no test in this crate was run with an exhausted descriptor table,
so both judge findings are shown by made-up looks and times,
not by a real stuck process without descriptors.

### The later review rounds of 2026-11-09

A second cross-vendor review of the same branch found two more,
and both held.

- `end` wrote its line with `eprintln!`,
  which panics when the write fails,
  so on a stderr that refuses writes (a full disk,
  a closed pipe) only the watcher thread died
  and the test it watched stayed blocked without a watcher.
  The line now goes through `writeln!` on a locked stderr whose error is ignored,
  and the abort follows unconditionally:
  reporting is never a precondition for ending the process.
- `two_watchers_do_not_keep_each_other_alive` passed with the fixture's watcher disconnected,
  because its child arms a one-second watcher of its own,
  which ends the sleeping child either way.
  The child now prints how many watchers it registered,
  and the parent asserts that count beside the ending and the message.

Measured on this host on 2026-11-09:

- `a_stuck_run_ends_its_process_though_its_report_cannot_be_written` runs the stuck child with its stderr on `/dev/full`,
  bounded by `CHILD_DEADLINE` so a child that never ends fails the control instead of hanging it.
  With `eprintln!` it failed after `Summary [  45.040s] 2 tests run: 1 passed, 1 failed` with
  `the watchdog ended the process though its report could not be written`;
  with the fix it passes in 1.911 s;
- with the fixture's `watch(QUIET_WINDOW)` removed from `arm_watchdog`,
  the two-watchers control failed after 6.123 s with `watchers: 1` in the child's output,
  where it passed before that change;
  with the arming restored it passes in 2.374 s.

The watchdog controls after both fixes:
`14 tests run: 14 passed`.

## The two-watchers control in the alpha.10 gate (2026-11-11)

### Symptom

The wrapper's 0.6.1-alpha.10 release gate failed one test of 7574.
The unit is `gpc-gate-wrapper-alpha-10-on-b96767962c-20261111T053330-0500`:
the suite in a 2-CPU container of 2 GiB beside other sessions' builds.

```text
FAIL [   5.214s] (5603/7574) monochromatic-git-policy-cli testing::run_progress::tests::two_watchers_do_not_keep_each_other_alive
thread 'testing::run_progress::tests::two_watchers_do_not_keep_each_other_alive' (89663) panicked at src/native/testing/run_progress_tests.rs:386:5:
assertion `left == right` failed: a watcher ended the process:

  left: None
 right: Some(6)
```

That quoted line is `run_progress_tests.rs:386` of the gate's own commit;
on this branch the same assertion sits at `run_progress_tests.rs:455`.

`left: None` is a child that ended with no signal,
so the control's first two assertions had already passed:
the child had printed `watchers: 2`
and then slept its five seconds to the end,
and neither of its two watchers ended it in time.

### What was measured

A standalone probe repeated the same reads:
a thread read its own `/proc/self/task/<tid>/stat` and then `io` every 500 ms,
and took the second figure off the first as the look did.
Its judged figure moved 4 times in 20 looks of a thread doing nothing,
every move exactly one byte,
and every move at a look where that stat line's own length changed:
330 to 331 bytes,
with `minflt` and `utime` gaining a digit.

The arithmetic says why.
Every file a look reads has its length taken off the next look
(`Tally::read_bytes` and `note_a_reader_s_own_readings`),
so the figure a look judged was `R0 + s_k + sum(R_j - a_j)`,
where `s_k` is the length of the caller's own stat line.
That line was read before the `io` read that measures the caller,
so it was the one length that never cancelled.
`R_j - a_j` measured 0:
an admitted read's length equals the bytes the read returned.

The real child ran ten times on this host,
in a 2-CPU cgroup capped at 3 GiB beside the package's own `subvolume::` family,
and never under synthetic load.
A trace of every look named each ending:

```text
abort times: 1.5 1.5 2.0 2.0 2.0 2.5 2.5 2.5 2.7 s
the tenth run exited normally after 5.0 s
```

A passing run's trace,
cut to the figures that matter:

```text
watch tid=2005277 window_ms=1000 own_stat_len=332
look tid=2005277 ms=500 taken=Some(Look { bytes: 8738, ticks: 0, working: false, members: 2 }) own_stat_len=333
look tid=2005277 ms=1001 taken=Some(Look { bytes: 8739, ticks: 0, working: false, members: 2 }) own_stat_len=333
look tid=2005277 ms=1501 taken=Some(Look { bytes: 8739, ticks: 0, working: false, members: 2 }) own_stat_len=333
look tid=2005277 ms=2001 taken=Some(Look { bytes: 8739, ticks: 0, working: false, members: 2 }) ending=Some(Quiet(1.000698561s))
```

The judged figure moved by a byte between two looks of a run that did nothing,
and the probe shows such a move is the stat line's own length change.
Each move restarted the one-second quiet clock.

The run that exited normally shows the rest,
verbatim:

```text
watch tid=1986573 window_ms=1000 own_stat_len=333
look tid=1986573 ms=4108 taken=Some(Look { bytes: 8739, ticks: 0, working: false, members: 2 }) previous=Some(Look { bytes: 8739, ticks: 0, working: false, members: 2 }) ending=None readers=[1986572, 1986573] own_stat_len=333
look tid=1986573 ms=4609 taken=Some(Look { bytes: 8739, ticks: 0, working: false, members: 2 }) previous=Some(Look { bytes: 8739, ticks: 0, working: false, members: 2 }) ending=None readers=[1986572, 1986573] own_stat_len=333
look tid=1986573 ms=5109 taken=Some(Look { bytes: 8738, ticks: 0, working: false, members: 2 }) previous=Some(Look { bytes: 8738, ticks: 0, working: false, members: 2 }) ending=None readers=[1986572, 1986573] own_stat_len=332
```

Both watchers' first look came at 4108 ms,
so the process was not scheduled for four seconds of its five.
Of the two looks that followed,
the last one moved:
the figure 8739 to 8738,
with that thread's stat line 333 to 332.
Without that move the look at 5109 ms would have judged 1.502 s quiet and ended the child.

### Root cause

Two defects,
and the control needed both removed.

- The look judged the length of the reader's own stat line.
  `package/git-policy/cli/src/native/testing/run_progress.rs` read the caller's stat first
  and its `io` second,
  so the stat read sat inside the figure the `io` read measured and was never taken off:

  ```rust
  let Ok(stat) = std::fs::read_to_string(task.join("stat")) else { return 0 };
  self.read_bytes = self.read_bytes.saturating_add(stat.len() as u64);
  ...
  let io: String = std::fs::read_to_string(task.join("io")).unwrap_or_default();
  let work: u64 = bytes_in(io.as_str()).saturating_sub(own_reads);
  ```

  A reader's counters gain digits as it works,
  so the figure moved more often the more loaded the box was,
  and a sleeping run looked like it kept moving.
  `look` now reads the caller's own `io` before anything else it reads
  (`run_progress.rs:381`,
  through `look`'s first call at `run_progress.rs:573`).
  `add_the_callers_own_work` sat at `run_progress.rs:319` on this branch;
  the merge of this branch with the one-reader-per-thread fix left the same accounting in
  `add_the_readers_own_counters` (`run_progress.rs:380`).
  That is the only moment its counters hold the reader's work with none of its readings,
  and every other read of the look is a known length taken off the next look.
- The control raced its own child.
  `child_that_sleeps_under_two_watchers` slept five seconds and then returned,
  and the parent ran it with `run_child`,
  which has no deadline.
  So the control passed or failed on whether a watcher judged the run quiet inside those five seconds,
  never on whether two watchers can keep each other alive.
  The child now waits for ever on a channel nothing sends to,
  and the parent runs it with `run_child_with_stderr_until`,
  whose `CHILD_DEADLINE` (45 s in `run_progress_tests.rs:254`) turns a watcher that never ends it
  into the control's failure.

### The controls now

- `a_readers_own_stat_line_is_not_the_runs_work` (`run_progress_tests.rs:494`) asks the
  accounting directly and needs no load.
  The test thread registers as a reader,
  takes a look,
  renames itself with `prctl(PR_SET_NAME)` (a known shorter `comm` and no read or write at all),
  takes a second look,
  and requires the judged bytes not to move.
  The stat line's own shrink is asserted beside it,
  so a rename that changed nothing cannot pass the control.
- `two_watchers_do_not_keep_each_other_alive` (`run_progress_tests.rs:448`) asks what it always asked,
  and only a watcher can answer it now.

### Verification

With the old read order planted back in `look`:

```text
thread 'testing::run_progress::tests::a_readers_own_stat_line_is_not_the_runs_work' panicked at src/native/testing/run_progress_tests.rs:454:5:
assertion `left == right` failed: the reader's own stat line shrank from 333 to 320 bytes between the two looks and the run showed nothing, so the figures judged must not move
  left: 17907
 right: 17920
Summary [   0.015s] 1 test run: 0 passed, 1 failed, 6625 skipped
```

13 bytes were the `comm` field.
The run showed nothing at all.

With `look` leaving out only the calling reader,
so that two watchers count each other's readings:

```text
thread 'testing::run_progress::tests::two_watchers_do_not_keep_each_other_alive' (2830503) panicked at src/native/testing/run_progress_tests.rs:392:46:
a watcher ended the child waiting under two of them
FAIL [  45.057s] (1/1) monochromatic-git-policy-cli testing::run_progress::tests::two_watchers_do_not_keep_each_other_alive
Summary [  45.069s] 1 test run: 0 passed, 1 failed, 6625 skipped
```

Restored and run on the branch:
`16 tests run: 16 passed` (`testing::run_progress`),
`31 tests run: 31 passed` (`testing::`),
and the two-watchers control in 1.610 to 1.615 s.
The same ten runs in the same loaded cgroup aborted 10 of 10 (`status 134`) after the fix,
against 9 of 10 before it.

### What is not claimed

- Which of the two ingredients tipped the gate's own run is not measured.
  The reproduction's failing run had both:
  four seconds without a look,
  and a one-byte move at the look that could still have ended the child.
- A thread that takes a look without registering is judged with its whole `rchar`,
  so its own readings move the figure at every look.
  Every reader in the wrapper registers before it looks:
  a watcher in `watch`,
  and a wait in `test_support`.
  and no control exercises that path's figures.
- The loaded family run also failed
  `subvolume::fs_beneath_directory_chain::tests::a_path_deeper_than_a_chain_may_keep_is_walked_one_descriptor_at_a_time`
  once with `Os { code: 24, kind: TooManyOpenFiles, message: "Too many open files" }`.
  It passed alone in 1.650 s and in a repeat of the same 331-test family (`331 passed`).
  It measures its own descriptor budget while the fixture's watchdog reads `/proc`,
  and that race belongs to whoever owns that test.

### The read-error accounting audit, 2026-11-11T09:15:03-05:00

A cross-vendor audit read the source of `426c4022f4` and `bbee0cd9e8`
in a worktree of its own and confirmed the read order:
everything before the caller's `io` read is memory work.
`the_readers` clones the mutex-protected vector (`run_progress.rs:216`),
and `look` formats paths and copies reader identifiers (`run_progress.rs:561` to `572`)
before the first filesystem read (`run_progress.rs:381`,
through `look`'s call at `run_progress.rs:573`).
It found two gaps on read-error paths,
and both held.

#### Root cause

A read whose text cannot be decoded delivered bytes that the decode threw away,
so those bytes were never taken off the next look.
The caller's stat read was written this way (`run_progress.rs:349` as it stood before this fix,
which is the commit the audit read;
the file has moved since):

```rust
let Ok(stat) = std::fs::read_to_string(task.join("stat")) else { return };
self.read_bytes = self.read_bytes.saturating_add(stat.len() as u64);
```

A Linux task name may hold a byte that is not UTF-8 (`prctl(PR_SET_NAME)` takes any bytes),
and `read_to_string` then returns an error after consuming the whole stat line.
The same shape sat in `add_a_readers_disk_wait` and in `add_task`,
and in `children_of`.
The second gap was the same family:
a look that judged nothing returned before `note_a_reader_s_own_readings`,
so the reads it had already made were never booked.

#### The fixes

- `read_a_tasks_file` (`run_progress.rs:236`) reads the bytes and decodes them lossily,
  and the length booked is the length of the read,
  including what a read delivered before it failed.
  Every `/proc` read of the look goes through it
  (`run_progress.rs:381`
  and `385`
  and `407`
  and `417`
  and `425`
  and `523`).
- The booking moved before the look is judged readable (`run_progress.rs:591`),
  so no look leaves its own readings behind,
  whatever it could read.

#### Verification

- `a_task_name_that_is_not_utf8_is_still_the_readers_own_reading`
  (`run_progress_tests.rs:529`) renames the reader's own thread to `reader` plus a byte that no UTF-8 sequence holds,
  takes two looks,
  renames it back,
  and requires the judged bytes not to move.
  With `read_to_string` planted back for the caller's stat it failed in 0.011 s with
  `both looks read the same undecodable stat line and the run showed nothing, so the figures judged must not move`,
  `left: 17579`,
  `right: 17254`:
  325 bytes were the stat line it could not decode.
  With the byte read it passes.
- `testing::run_progress` after both fixes:
  `17 tests run: 17 passed`.
  `testing::`:
  `32 tests run: 32 passed`.
- The audit's own probe patch,
  which it had kept beside this record,
  is deleted:
  its two controls asserted the behaviour of the two defects,
  so applying it after the fixes would have failed for the right reason and been read as a regression.
  Its measured outputs are quoted in section `Verification` and its findings live here.

## What does not work
- Raising the wall clock:
  it only moves the load at which a working test dies.
  At load 70 the heaviest test took 69 s,
  and at load 100 or more its siblings took 223 s,
  so no fixed number separates slow from stuck.
- Judging only the test process's own tasks:
  the `git` it runs is where much of the work is
  (one `git` of the family spent 8.25 s of its 8 s life in `D`),
  so a rule that watched only the test's threads would end a test whose Git is working.
  The judge counts the processes the test started.
- Counting the reading thread's own reads:
  they grow the process's `rchar` by about 855 bytes per look,
  so the reading thread is left out (`Look` never includes it),
  and so is every other watcher of the same process (`WATCHING_THREADS`),
  because two watchers would otherwise keep each other alive.
- A per-run processor budget:
  a suite legitimately uses minutes of processor time,
  and a budget no loop could exceed would end working tests.

## What is not claimed

- The two reported runs were not re-run with a sampler;
  their counts are quoted from the report of that day,
  and what was measured here is the same shape at a lower load.
- Why the three tests of the reported run reached 310 s is not measured.
  The mechanism named in section `What is not claimed` (one uninterrupted disk wait holding the exit) is consistent with the 24.5 s longest wait
  measured here,
  but no log of that run shows it.
- The 8.0 s quiet stretch of one test and its `git` child is not explained,
  and it is not what this change is about.
- The claim publishes' flushes are still real for these controls,
  and the real-platform controls keep every flush by design.

## Two watchers under a starved processor

Measured on this host on 2026-11-11.
The two-watchers control fails again when the run gets one processor,
with the signature this record already gives for the judgement before every reader's own reads were taken off.

### Symptom

In one run of the whole library suite on this host,
the only failure of `6612 tests run: 6611 passed, 1 failed, 19 skipped` was
`testing::run_progress::tests::two_watchers_do_not_keep_each_other_alive`,
and that control passed alone:
`1 test run: 1 passed`.

### What was measured

- The control failed with `assertion left == right failed: a watcher ended the process:`,
  `left: None`,
  `right: Some(6)`,
  so the child ran its whole five seconds and no watcher ended it.
- The control's own module passed in `30 tests run: 30 passed` when the run had the whole host.
- The same module failed the control with the same three lines in `30 tests run: 29 passed, 1 failed`
  when it ran inside `systemd-run --user --scope -p CPUQuota=100% -p MemoryMax=6G -p TasksMax=512 -p IOWeight=1` around
  `mise run //package/git-policy/cli:native:test:host -- testing:: --no-fail-fast`,
  and passed in `30 tests run: 30 passed` with `CPUQuota=700%`.
  So the control's answer follows how much processor the run gets.

### What is not claimed

The cause is not measured to a line.
`look` takes the bytes each reader recorded for its own readings off the counters
(`Reader::own_readings`,
`note_a_reader_s_own_readings`),
so a reading by another reader that lands between the two counter readings of one look is not taken off,
and two readers can then look like work at every window.
That reading of `package/git-policy/cli/src/native/testing/run_progress.rs` is a hypothesis
this record leaves to a measurement.
What is measured is the failure,
its signature,
and its dependence on the processor the run is given.

Note,
2026-11-11:
the hypothesis did not hold when it was measured.
Two readers' looks read the same byte figure window after window,
and the two-watcher control of this crate did not show the leftover the paragraph in section `What is not claimed` predicts
(see "The reading thread's own work,
measured" below).

## The reading thread's own work, measured (2026-11-11)

### Symptom

Two release gates on this host left these controls unended:

- the gate on `82829a1696`'s successor `6cfc399d09` failed
  `a_stuck_run_ends_its_process_though_its_report_cannot_be_written` and
  `a_wait_does_not_keep_the_watchdog_alive` at 45 s each,
  and sat 1158 s and 1251 s in `two_watchers_do_not_keep_each_other_alive` and
  `a_stuck_run_ends_its_process` until the gate's own SIGTERM ended the run,
  with `2072/7707 tests were not run due to signal`;
- the gate on alpha-10 failed `two_watchers_do_not_keep_each_other_alive` with
  `assertion left == right failed: a watcher ended the process:`,
  `left: None`,
  `right: Some(6)`,
  after its child ran its whole five seconds.

Neither gate's children can be read afterwards:
the parent test captures its child's standard error,
and the two controls that ended by SIGTERM printed nothing,
so whether a watcher judged at all is not in either log.

### What was measured

The look,
with a temporary trace of every look kept in memory
(so the trace itself was not work the run could see),
taken from the two-watcher child (`child_that_sleeps_under_two_watchers`,
two registered readers):

```text
look reader=2482853 bytes=16225 ticks=0 members=2 working=false read_bytes=1617
look reader=2482852 bytes=15892 ticks=0 members=2 working=false read_bytes=1616
look reader=2482852 bytes=15892 ticks=0 members=2 working=false read_bytes=1618
look reader=2482853 bytes=16225 ticks=0 members=2 working=false read_bytes=1618
look reader=2482852 bytes=15892 ticks=0 members=2 working=false read_bytes=1618
look reader=2482853 bytes=16225 ticks=0 members=2 working=false read_bytes=1618
```

Each reader's figure is constant across its looks,
so the accounting took every reading off,
with one reader and with two.
The same probe written to standard error instead,
one line per look,
kept the child alive for its whole five seconds (`finished in 5.01s`,
no abort),
and the byte figure grew about 104 per look.
That is by design and not the hole:
what a look leaves over is the reader's work that is not a reading,
which is the run's work while a wait's predicate does it,
so the trace has to stay in memory and a watcher must not write while it watches.

Two further holes were then measured at the control level,
against the watchdog of `6cfc399d09`:

- a thread inside two registrations of one wait
  (`Reading::begin` twice,
  as a wait whose event another wait reports) is two entries in `READING_THREADS`,
  and the second entry's `own_reads` was never advanced,
  so it counted the thread's whole counter as the run's work:
  `a_thread_inside_two_waits_is_left_out_of_the_run_once` failed with `left: 20966`,
  `right: 19680`,
  a figure that grew by 1286 between two looks of a thread that did nothing;
- a figure that fell was work to the judge,
  so ten looks with one task fewer and less moved at each never ended:
  `a_run_whose_figures_only_fall_is_ended` failed with `left: None`,
  `right: Some(Quiet(2s))`.

What did not reproduce the gate:
the same image,
the same container limits and the same family passed `15 tests run: 15 passed` at `--cpus 2`,
`32 tests run: 32 passed` at `--cpus 1`,
`30 tests run: 30 passed` three times under `CPUQuota=100%` on this host,
and the two-watcher child was ended by a watcher in 24 of 24 runs at eight at once under `CPUQuota=100%`,
its control passing 24 of 24.
So the trigger of that gate is not measured,
and nothing here claims it.

### The judgment and the controls now

- one thread is one reader,
  however many waits it is inside (`Reader::waits`),
  so no entry of a thread can be read with its readings uncounted;
- each look counts every reading it takes of the reading thread,
  including the one whose own bytes cannot be in the counter it yields,
  so the next look takes exactly them off (`Tally::add_the_readers_own_counters`);
- only a figure that grew is work,
  so a count that fell at every look cannot keep a run alive;
- every control waits on its child through `CHILD_DEADLINE` (45 s),
  and the child controls start their watcher with `expect`,
  so a watcher that cannot start fails its control in 0.1 s instead of leaving a child blocked;
- `child_that_sleeps_under_two_watchers` waits for a message nobody sends instead of sleeping five seconds,
  so a starved scheduler cannot beat its watcher to it.

### The controls, before and after

Measured on this host on 2026-11-11,
each with the watchdog file it guards put back:

- `a_thread_inside_two_waits_is_left_out_of_the_run_once`:
  `left: 20966`,
  `right: 19680` before,
  `Summary [3.283s] 17 tests run: 17 passed` after,
  that control among them;
- `a_run_whose_figures_only_fall_is_ended`:
  `left: None`,
  `right: Some(Quiet(2s))` before,
  `Summary [3.283s] 17 tests run: 17 passed` after;
- with `run` planted to start and never judge,
  every child control failed in 45 s and the run finished:
  `Summary [45.073s] 3 tests run: 0 passed, 3 failed`,
  where the same plant before this change would have held the run for ever;
- with `watch` planted to answer nothing,
  `a_stuck_run_ends_its_process` failed in 0.108 s with `the watchdog thread starts` from the child and `left: None`,
  `right: Some(6)`;
- with the fixes in place the family is `Summary [3.283s] 17 tests run: 17 passed`,
  the module `Summary [3.816s] 32 tests run: 32 passed`,
  and the touched families together `Summary [3.246s] 21 tests run: 21 passed`.

### What is not claimed

- The trigger of the gate on `6cfc399d09` is not measured.
  The controls pass in that gate's own image and at a quarter of the processors it had,
  so the cause is either host state this record cannot see or the accounting holes above
  meeting conditions not reproduced here.
- Why the runner's own per-test limit (`slow-timeout` 60 s times `terminate-after` 5)
  did not end the two tests that ran 1158 s and 1251 s is not measured.
  What this change fixes is that a control no longer depends on it to end a hung child.
- The two falling-figure and two-registration controls are driven by made-up looks and by a real thread,
  not by a task that vanished under a load average of 100.

## The cross-vendor review of pass 9 and what it found (2026-11-11T14:18:00-05:00)

A reviewer of another vendor read the watchdog of this tree
(`package/git-policy/cli/src/native/testing/run_progress.rs` and its sidecar) and reported three defects.
All three held on `fc9f7f5f4b`,
each was shown by a control that failed before its fix,
and each is fixed here.
Nothing of the shipped wrapper changes:
all three are in the test-only module that arms the watchdog and in the controls that start a child of their own.

### The judgment read the totals, so a task that ended hid one that moved

`Judge::observe` compared the totals of the look
(`run_progress.rs`,
the `moved` line of `observe`).
A total is a sum over the tasks one look found,
and a task that ends takes every byte and tick it moved out of that sum,
so a worker that moves less than the task the look before found makes every total smaller than the one before it.
Only growth counted,
so such a worker was never movement,
and the run was ended once the window passed.

Measured on this host on 2026-11-11 through the real look of that tree,
with a worker task that wrote 64 KiB and then waited for its next order
and a task that wrote 3 MB,
2.2 MB and 1.4 MB and was then let go:

```text
look 0: bytes=3093960 ticks=0 members=2 working=false | the worker moved 65536 bytes of its own
look 1: bytes=2374539 ticks=0 members=2 working=false | the worker moved 65630 bytes of its own
look 2: bytes=1655121 ticks=0 members=2 working=false | the worker moved 65632 bytes of its own
judgment over a 1 s window: Some(Quiet(1s))
```

No task was able to run or waiting for the disk at any of those looks,
and that state is the only other sign the judge reads,
so the run that moved 64 KiB between every pair of looks was judged quiet.
At the shipped 120 s window the same shape aborts a test that never stopped working.

`Look` now carries what each task had moved (`TaskFigures`,
`testing/run_progress_look_figures.rs`),
and `Judge::observe` compares every task with the figures that task showed in the look before:

- a task whose own bytes or ticks grew is work;
- a task a look finds where the look before found none is a task that started;
- a task that ended is not work,
  so the totals may fall without ending the run.

Both directions are controlled:

- `a_run_whose_figures_only_fall_is_ended` still ends a run whose tasks each moved less;
- `a_task_that_keeps_moving_keeps_the_run_alive_though_the_totals_fall` is the new control.
  With the totals read back (planted in `observe`),
  it failed with `assertion left == right failed: step 5: the worker moved`,
  `left: Some(Quiet(2s))`,
  `right: None`;
  with the tasks read it passes.

The totals stay in `Look` because the report and the controls name them,
and one place adds a task's figures to the totals and to the tasks (`Tally::note_task`),
so the two cannot disagree.
The shipped wait for a push already judged this way,
by process number and start time
(`push/push_progress.rs`,
`Meter::observe`),
so the two judges read the same evidence again.

### A look without a registration forgot its own readings

`look_now` registered the calling thread for the look it took,
and the registration carried the bytes that look read
(`Reader::own_readings` before this change).
The registration was dropped when `look_now` returned,
so its readings were forgotten,
and the next look counted the bytes of the look before as the run's work.
Every look then grew the run's figure,
so a run that only reads it was never judged quiet,
which is a wait with no bound of its own.

Measured on 2026-11-11 on the tree of `fc9f7f5f4b`,
with the control `a_look_without_a_registration_does_not_count_its_own_readings_as_work`:

```text
assertion `left == right` failed: the readings the look before took are the run's work, so an idle thread looks busy at every look
  left: 19013
 right: 18156
```

857 bytes is what one look of this host reads from `/proc`.

The readings are a thread-local figure now (`OWN_READINGS`),
so they belong to the thread and not to a registration,
and a look taken with no registration of its own is taken off the next look of that thread.
The control passes,
and so does `a_thread_inside_two_waits_is_left_out_of_the_run_once`,
which is the registration's own case.

### A control's output collection waited for a process it never started

`run_child_with_stderr_until` waited for its child through `CHILD_DEADLINE`
and then read the child's output with `wait_with_output`
(`run_progress_tests.rs`).
`wait_with_output` reads a pipe to its end,
and a pipe ends only when every process holding its write end lets go:
a process the child started inherits the child's standard output and keeps that end open after the child ends,
so the collection waited for that process's whole life,
and for one that never ends it waited for ever.
The deadline bound the child and not the collection.

Measured on 2026-11-11 on the tree of `fc9f7f5f4b`,
with the old collection planted back in the helper
and a child that leaves a `sleep 60` holding its output:

```text
FAIL [  60.026s] (1/1) monochromatic-git-policy-cli testing::run_progress::tests::a_child_that_leaves_a_pipe_holder_does_not_hold_the_collection_of_its_output
thread '...' panicked at src/native/testing/run_progress_tests.rs:628:5:
the collection of a child's output waited for a process that holds the pipe after the child ended: it returned after 60.009529093s, its whole life being 60s
```

A probe of the same call outside the crate showed the mechanism without the module:
`wait_with_output` returned after `5.002007565s` for a child that ended in `1.709804ms`
and left a `sleep 5` holding its standard output.

The pipes are read once the child has ended and with `O_NONBLOCK` set
(`read_a_pipe_until_it_ends`),
so the read takes every byte that is already there,
stops at the first moment there is nothing more,
and never waits for a holder.
The control passes in 0.12 s,
and it ends the holder by the number the child printed,
so nothing of the run outlives the control.

### The runs after the three fixes

- `mise run //package/git-policy/cli:native:test:host -- --no-fail-fast testing::run_progress`:
  `Summary [3.426s] 20 tests run: 20 passed, 6852 skipped`.
- The controls of the fixtures and of the conversion that judge a wait on the same evidence
  (`testing::test_support::`,
  `worktree::worktree_convert::safety_tests`):
  `Summary [36.711s] 38 tests run: 38 passed, 6834 skipped`.
- `mise run //package/git-policy/cli:native:clippy`:
  clean.
- `mise run //package/git-policy/cli:native:check` (`--all-targets`):
  clean.
- `monochromatic-lint` on the three files of this module:
  no findings.
- `mise run //package/git-policy/cli:lint` reports findings that were on the branch before this change
  (39 in files of `worktree/` and `worktree_copying/`),
  and none in the files this change touches.
- The whole library suite,
  `mise run //package/git-policy/cli:native:test:host -- --no-fail-fast`,
  while other sessions ran suites of their own:
  `Summary [2091.162s] 6852 tests run: 6851 passed (7 slow), 1 failed, 20 skipped`.
  The one failure is `landing::service_work::tests::a_retryable_answer_keeps_the_record_for_a_later_round`
  (`assertion left == right failed: snapshot-ahead: the record waits for the next round`,
  `left: []`),
  and it fails the same way with this module's two files put back to `fc9f7f5f4b`,
  so it does not come from this change and is left where it is.

### What is not claimed

- The aborted run of the first finding was not produced by the whole suite:
  it is three real looks of a real task set,
  judged by the module's own `Judge`.
- The holder of the third finding wrote nothing while it held the pipe,
  and a descendant that writes into a child's output after the child ends is not collected,
  because the read stops when the pipe has nothing more at that moment.
  Nothing the child itself wrote is lost,
  because a child writes its report before it ends.
- The 39 findings of the last run are outside this change and are left where they are.

## A control that signalled the test binary itself (2026-11-25T15:39:15-05:00)

### Symptom

`cargo test --locked --offline --lib lfs::lfs_upload` in `package/git-policy/cli` sometimes ends with no `test result`
line and

```text
process didn't exit successfully: ... (signal: 15, SIGTERM: termination signal)
```

after two or three tests had printed `ok`.
The same module passes when it is run alone.
A `/usr/bin/sleep 3000` that one control started stayed alive after the run,
re-parented to the user manager and holding the run's output pipe open,
so a caller that piped the output waited for a process the run had already lost.

### Root cause

`package/git-policy/cli/src/native/lfs/lfs_upload_tests.rs`'s `a_signal_sent_to_the_wrapper_stops_the_upload` sent
`libc::kill(libc::getpid(), libc::SIGTERM)`.
`libc::getpid()` is the test binary.
The wrapper's guard installs its handlers process-wide,
and the first `SignalGuard` of a process owns them (`package/git-policy/cli/src/native/process/signal_relay.rs`),
so the signal reached every control of the threaded run.
A guard made while another owns the handlers relays nothing,
and the owner's drop restores the default disposition,
so wherever no guard was installed at the instant the signal arrived,
its default action ended every thread of the test binary.
The control's stand-in,
`exec /usr/bin/sleep 3000`,
was in the same process group and outlived the binary,
because nothing that survives the process reaps it.

The module was written for one process per test,
where signalling that process is exactly "the wrapper" the control meant to stop;
a threaded `cargo test` run has no such process of its own.

### What was measured

- Three threaded runs before the change:
two ended with `test result: ok. 53 passed`,
and one ended with `signal: 15, SIGTERM` and no `test result` line after eight tests had printed `ok`.
That run left a `sleep 3000` whose working directory was its own `native-unit-<pid>-lfs-upload-relay` fixture,
which names the relay control.
- One run under `strace -f -e trace=kill,pidfd_send_signal` recorded a thread of the test binary sending the signal to
that same process (`kill(<binary pid>, SIGTERM)`),
and the kernel recorded the delivery with `si_code=SI_USER` and `si_pid` equal to the binary's pid.
Every thread then reported `killed by SIGTERM`,
and the stand-in was ended only by the scope's own `RuntimeMaxSec` ten minutes later.
- The only place in the module that signals the process itself is the control named in section `What was measured`.

### The control now

The wrapper runs in a helper process started from the test binary with `test_support::spawn_owned`,
the way `package/git-policy/cli/src/native/process/signal_relay_tests.rs` runs its guard scenarios,
and the control signals only `helper.id()`.
`spawn_owned` puts the helper in a process group of its own,
which the test thread's fixtures kill when the thread ends,
panic included,
so the stand-in cannot outlive the test.
The stall control runs the same way,
for the same reason.

### Verification

- Three threaded runs after the change each end with `test result: ok. 54 passed; 0 failed`,
and no `sleep 3000` of this worktree's fixtures is alive afterwards.
- A planted panic after the stand-in recorded its number fails the control and leaves no stand-in behind,
so the group kill was shown to work rather than assumed.
- `native:check`,
  `native:clippy` and the whole `source_guard` module pass on the changed tree.
- Issue 6463 records the symptom and the cause.

### What is not claimed

- Five `sleep 3000` processes were already alive on this host when the round started,
from an earlier round's unit whose runs were still going;
this round left them alone and did not prove their ownership.
- A test binary ended by `SIGKILL` still cannot clean up after itself:
the group kill runs when the test thread ends,
not after the whole process is gone.

## Records this changes

- `doc/troubleshooting/git-policy-cli-landing-controls-wait-on-order-not-time.md` names the old `RUN_LIMIT` in its
  root cause;
  the constant is now `QUIET_WINDOW` and the record carries a note saying so.
- The open question in `doc/handover/cli-git-rust-implementation.md` about the shape of a fix for a control that
  reached the old `RUN_LIMIT` is answered by this record;
  the handover itself is left to its own session.

## Another module's process-wide state, and a threaded run that hung (2026-11-25T22:40:00-05:00)

### Symptom

`cargo test --locked --offline --lib process::signal_relay` in `package/git-policy/cli`,
run as threads of one process
(the way these worktrees run without `cargo-nextest`),
reported

```text
test result: FAILED. 11 passed; 9 failed; 0 ignored; 0 measured; 10106 filtered out; finished in 0.35s
```

and a later threaded run of the same module then hung for 31 minutes,
ignoring `SIGTERM`,
until the coordinating session sent `SIGKILL`.
Measured by the LFS round on `main` plus its own fix branch,
which touches nothing under `process/`,
in that round's `keep/premerge-check-on-main.log` under `${HOME}/temp/agent`.

### Root cause

Two pieces of process-wide state,
not one signal.

- The stop record.
  `stop_of_the_service_noticed_by_its_children` records a service stop in the process,
  and `a_commit_step_running_when_the_service_is_stopped_is_ended_by_the_stop` set it in the test process itself.
  Every later `run_relayed` of the same process then refused its child with
  `EndedByStop("a Git step of a commit was not started because the service is stopping")`,
  which is what `waiting_ends_at_the_childs_exit_and_reports_it`,
  `an_interrupted_wait_continues_until_the_child_exits` and
  `the_child_of_a_guard_without_handlers_is_never_published` failed with.
- The guards and the lock.
  Five controls called `SignalGuard::install()` or changed a disposition in the test process,
  and one of them panicked while holding `RELAY_STATICS`,
  so every later control of the module failed with `PoisonError { .. }` whatever it measured.
- The hang.
  A control that installed the relay handlers and failed before dropping its guard left those handlers in place.
  A relay handler does not end the process by the signal it catches,
  so the `SIGTERM` a person sends is swallowed,
  and the binary waits.

### What was measured

- Threaded,
  before the change:
  9 of 20 failed in 0.35 s,
  with `EndedByStop` in three tests,
  `PoisonError` in six,
  and three tests still running after 60 s.
- `--test-threads=1` still failed 7 of them:
  the poison is what serial order removes,
  and the stop record outlives every test of the process.
- After the change:
  `test result: ok. 20 passed; 0 failed` in 1.08 s,
  three runs in a row.

### The controls now

`testing/helper_process_test_support.rs` holds one shape for a control whose state is process-wide:
a fresh fixture,
this test binary re-started on exactly that control with a variable naming the fixture,
a verdict file the helper writes the sentences it failed with,
and a 60 s step timeout on both the verdict and the helper's own end.
`spawn_owned` owns the helper's group,
so a control that fails kills it with the test thread.
`process/signal_relay_tests.rs` runs seven bodies that way,
and `service/service_client_interrupted_tests.rs` runs five,
including the one that used to signal the test binary itself.
The controls of the stop word that stay in the process take a module lock,
taken through the poison.

### What is not claimed

- A threaded pass does not prove the container gate's one-process-per-test run still passes;
  it passes module by module here,
  and the gate stays the authority.
- The 31 minute hang is attributed to a relay handler left installed,
  from the shape of the failure and the swallowed `SIGTERM`;
  no run of this round reproduced the hang itself,
  because every run after the change ends in about a second.

## `PR_SET_PDEATHSIG` ended a helper but not `/bin/sleep` here (2026-11-25T23:00:00-05:00)

### Symptom

`test_support::spawn_owned` asks the kernel for `PR_SET_PDEATHSIG` with `SIGKILL` in a `pre_exec`,
the way the binary target's copy does,
so that a child ends when the test process is killed outright,
which no `Drop` can arrange.
A control that kills the process which started such a child and waits for the child to go
(`testing/test_support_tests.rs`,
`a_child_dies_with_the_test_process_that_started_it`) passes with the `pre_exec` and fails without it,
so the mechanism works for a child that runs this crate's own test binary,
which is the shape of every helper a control starts.

### What was measured

Probes in the round's scratch folder,
each starting a middle process that starts one child with the `pre_exec`,
then ending the middle with `SIGKILL` and asking whether the child is still running:

- a child that runs this crate's test binary:
  gone within 10 ms;
- `/usr/bin/tail -f /dev/null`:
  gone within 100 ms;
- `/bin/sleep 600`:
  still running two seconds later,
  in state `S`,
  reparented;
- `/bin/sh -c 'exec /bin/sleep 600'` and `/bin/sh -c '/bin/sleep 600'`:
  still running two seconds later.

A file written from the `pre_exec` proves the closure ran in every case,
so the difference is not the start path.
`/bin/sleep` is a regular file of GNU coreutils 9.12 with no set-user-ID bit and no extended attributes,
and `strace -f -e trace=prctl /bin/sleep 0.1` shows no `prctl` call of its own.

### What the crate does about it

Nothing depends on the parent-death signal alone for a stand-in:
a stand-in a control starts is in the group `spawn_owned` made,
which `ThreadFixtures::drop` kills,
and `spawn_owned_quiet` gives a stand-in whose output nobody reads all three streams on the null device,
so it holds no pipe open even if it somehow survives.
The forced-removal fixture of issue 6471 uses it.
On this machine that group kill is also the only thing that ends a profiled stand-in,
because the parent-death signal never reaches one:
`/bin/sleep` runs under the enforced AppArmor profile `sleep`,
and an `exec` that enters a profile clears the signal
(the part section `Why `/bin/sleep` outlived the parent-death signal here` measures the four arms and the cause).

### What is not claimed

- The cause of `/bin/sleep` outliving the parent-death signal was not established by this part.
  The measurement in section `What is not claimed` is what the part
  section `Why `/bin/sleep` outlived the parent-death signal here (2026-11-30T12:37:10-05:00)` starts from,
  and its answer is the enforced AppArmor profile of that path.
  The probe sources this part names are gone:
  it kept them in its `scratch/pdeath` folder under `${HOME}/temp/agent`,
  which expires a day after its last change.
  The measurement is now a `#[ignore]`d test of the package,
  named in that part with the command that repeats it.

## Why `/bin/sleep` outlived the parent-death signal here (2026-11-30T12:37:10-05:00)

UNAPPROVED and NON-FINAL:
this part states what one round measured,
and only the project's owner approves it.

### The answer

`/bin/sleep` on this host is `exec`ed into an enforced AppArmor profile,
and an `exec` that enters a profile is a secure `exec`,
which the kernel answers by zeroing the parent-death signal the `pre_exec` asked for
(`fs/exec.c`,
`begin_new_exec()`,
lines 1240 to 1244 of upstream commit `8d7fe9885c62fc9a95bf55d9db244d9672a8aadc`,
quoted with the two other rules in `doc/troubleshooting/pdeathsig-is-cleared-by-a-confined-exec.md`).
Nothing of that signal is left to deliver when the middle process dies,
so the `sleep` child outlives it.

Correction 2026-12-10T12:24:45-05:00:
the exec this part measured is not a secure exec,
and `begin_new_exec()` is not what zeroes the signal for it.
AppArmor's own `apparmor_bprm_committing_creds()` zeroes it on any exec that moves a task into a confined label,
which leaves `AT_SECURE` at 0 where a secure exec leaves it at 1,
and the part section `Why a profiled child keeps no parent-death signal` measures both and quotes the code.
The arms,
the profiles and the group kill this part records stand as measured,
and that part answers the two items under its "What is not established" here.
Every arm that outlives the middle ran under a profile and nothing else did:

- `/usr/bin/sleep` is profiled,
  as `/etc/apparmor.d/sleep` attaches the `sleep` profile to `/{,usr/}bin/sleep`,
  and `/proc/<number>/attr/current` of that arm's child read `sleep (enforce)`.
- The same bytes at a copy under the fixture,
  and the same file reached through a link under the fixture,
  ran unprofiled and profiled respectively;
  the copy died with the middle and the link outlived it.
- `tail` and a copy of `tail` and this crate's test binary carry no profile on this machine,
  ran as `unconfined`,
  and died with the middle.

The two facts that make this the answer and not a coincidence:

- The program is not the difference.
  Two paths held the same bytes of GNU coreutils 9.12 `sleep`:
  the copy died with the middle and the profiled file outlived it.
- The `SIGKILL` is not refused.
  A `SIGKILL` from an unconfined process to the group that surviving child led ended it in 5,079 to 11,498 µs,
  and once in 2,917,808 µs while this host was busy,
  so a profiled `sleep` does receive a `SIGKILL` on this machine.
  What it does not have is the parent-death signal,
  which the kernel sends to the child itself and not through a sender's profile.

### What was measured

One `#[ignore]`d measurement of this package,
`testing::test_support::tests::measure_which_child_keeps_the_parent_death_signal`
in `package/git-policy/cli/src/native/testing/test_support_tests.rs`,
taken in a scope of three processors on this host,
kernel `7.3.6-3-cachyos`,
with the command a reader repeats:

```sh
# run in package/git-policy/cli
cargo test --locked --offline --lib --features test-only-switches \
  measure_which_child_keeps_the_parent_death_signal -- --ignored --nocapture
```

Each arm starts a middle process of its own:
this test binary running that same test,
which starts the arm's child with `spawn_owned`
and writes the child's number into the arm's fixture.
The probe reads that number,
then kills only the middle,
by the number `spawn` answered,
with `SIGKILL`,
and watches the child every 5 ms for two seconds,
then ends what the middle left with a `SIGKILL` to the group the child leads.

The command printed this in one run of four:

```text
running 1 test
/bin/sleep resolves to /usr/bin/sleep, device 32, inode 20484, links 1, size 59704, mode 100755
/usr/bin/sleep resolves to /usr/bin/sleep, device 32, inode 20484, links 1, size 59704, mode 100755
/usr/bin/tail resolves to /usr/bin/tail, device 32, inode 20493, links 1, size 104792, mode 100755
/bin/sh resolves to /usr/bin/bash, device 32, inode 426150, links 1, size 1273072, mode 100755
/home/user/.cargo/build/b6/19b43535ac8fea/debug/build/monochromatic-git-policy-cli/test-fixtures/process-2349062/native-unit-2349062-0-parent-death-arms/sleep-copy resolves to /home/user/.cargo/build/b6/19b43535ac8fea/debug/build/monochromatic-git-policy-cli/test-fixtures/process-2349062/native-unit-2349062-0-parent-death-arms/sleep-copy, device 64, inode 135002824, links 1, size 59704, mode 100755
the profile list could not be read: Permission denied (os error 13)
the sleep profile says: @{exec_path} = @{bin}/sleep
the sleep profile says: profile sleep /{,usr/}bin/sleep flags=(attach_disconnected,attach_disconnected.path=@{att}) {
the arm this-test-binary:
  the middle 2349076 forked the child on its own test thread and kept 2 threads
  the child 2349078 ran as git_policy_cli- under the profile `unconfined`, state S (sleeping), running true just before the middle was killed
  after the middle was killed: gone within the watch of the middle's death
  the watch ran 31 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
  disposition-of-SIGKILL-after-the-exec=SIG_DFL
  profile-after-the-exec=unconfined
the arm tail:
  the middle 2349106 forked the child on its own test thread and kept 2 threads
  the child 2349108 ran as tail under the profile `unconfined`, state S (sleeping), running true just before the middle was killed
  after the middle was killed: gone within the watch of the middle's death
  the watch ran 15 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
the arm sleep:
  the middle 2349125 forked the child on its own test thread and kept 2 threads
  the child 2349127 ran as sleep under the profile `sleep (enforce)`, state S (sleeping), running true just before the middle was killed
  after the middle was killed: still running in state S (sleeping), reparented to 2588, and a `SIGKILL` to the group it leads ended it in 5079 us
  the watch ran 2000425 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
the arm sh-exec-sleep:
  the middle 2349396 forked the child on its own test thread and kept 2 threads
  the child 2349398 ran as sleep under the profile `sleep (enforce)`, state S (sleeping), running true just before the middle was killed
  after the middle was killed: still running in state S (sleeping), reparented to 2588, and a `SIGKILL` to the group it leads ended it in 5097 us
  the watch ran 2000475 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
the arm sleep-copy:
  the middle 2349977 forked the child on its own test thread and kept 2 threads
  the child 2349982 ran as sleep-copy under the profile `unconfined`, state S (sleeping), running true just before the middle was killed
  after the middle was killed: gone within the watch of the middle's death
  the watch ran 18 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
the arm tail-copy:
  the middle 2350158 forked the child on its own test thread and kept 2 threads
  the child 2350160 ran as tail-copy under the profile `unconfined`, state S (sleeping), running true just before the middle was killed
  after the middle was killed: gone within the watch of the middle's death
  the watch ran 17 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
the arm sleep-by-a-link:
  the middle 2350180 forked the child on its own test thread and kept 2 threads
  the child 2350183 ran as sleep-link under the profile `sleep (enforce)`, state S (sleeping), running true just before the middle was killed
  after the middle was killed: still running in state S (sleeping), reparented to 2588, and a `SIGKILL` to the group it leads ended it in 5100 us
  the watch ran 2001861 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
the arm sleep-copy-from-a-thread-that-ends:
  the middle 2350918 forked the child on a thread that ended, and 2 threads are left; the middle was running true
  the child 2350921 ran as sleep-copy under the profile `unconfined`, state Z (zombie), running false just before the middle was killed
  after the middle was killed: gone before the middle was killed, so the middle's death sent it nothing
  the watch ran 23 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
the arm sleep-from-a-thread-that-ends:
  the middle 2350930 forked the child on a thread that ended, and 2 threads are left; the middle was running true
  the child 2350933 ran as sleep under the profile `sleep (enforce)`, state Z (zombie), running false just before the middle was killed
  after the middle was killed: gone before the middle was killed, so the middle's death sent it nothing
  the watch ran 16 us
  disposition-of-SIGKILL-in-the-middle=SIG_DFL
  profile-of-the-middle=unconfined
test testing::test_support::tests::measure_which_child_keeps_the_parent_death_signal ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11749 filtered out; finished in 7.97s
```

Four other runs of the same probe,
the first three written by the round's own copy before this shape was final and the last one after it,
answered the same for every arm:
the test binary's child went within the probe's first look in every one of them,
`tail` likewise,
the copy of `sleep` likewise,
and the copy of `tail` likewise,
and the two `sleep` arms and the link were still running in state `S` two seconds after the middle died,
reparented to the same process,
which is this session's subreaper and the account's `systemd --user` (`2588` in the log).
The spread of the "gone" arms is how often this host woke the probe's thread,
not a property of the arm:
the watch's first look after the kill is 5 ms apart at the least.

### Each candidate, one at a time

The path is not a different file.
`/bin` is a link to `usr/bin` on this machine,
and `/bin/sleep` and `/usr/bin/sleep` resolve to the same file,
the same device 32 and inode 20484,
59704 bytes of GNU coreutils 9.12 with mode `100755`
(the probe's `say_what_a_path_is` lines in section `Each candidate, one at a time`).
`/bin/sh` resolves to `/usr/bin/bash`.

The action of `SIGKILL` does not change.
This is refused as the mechanism and confirmed as a reading:
the middle read `SIG_DFL` before it forked,
and the child that is this test binary read `SIG_DFL` after its `exec`,
with the profile `unconfined` on both sides.
A parent-death signal is not one of the three actions that file reads:
the kernel holds it in the task's own `pdeath_signal` beside its credentials,
so no read of an action can see it being cleared,
and the arms that compare two paths of one program are what measure the clearing.
`sleep` and `tail` answer nothing of their own here,
and `strace -f -e trace=prctl /bin/sleep 0.1` showed no `prctl` call of theirs
(the earlier part of this record in section `Each candidate, one at a time`).

AppArmor confines the `exec` of the `sleep` path and of no other arm.
`/etc/apparmor.d/sleep` holds `@{exec_path} = @{bin}/sleep` and
`profile sleep /{,usr/}bin/sleep flags=(attach_disconnected,attach_disconnected.path=@{att}) {`
(the probe read those two lines out of that file),
and each child's `profile` line names what confined it:
`sleep (enforce)` in every arm whose child was that file or a link to it,
and `unconfined` in every other arm.
There is no `/etc/apparmor.d/tail` and no `/etc/apparmor.d/bash` on this machine.
The profile follows the file and not the name typed:
the link under the fixture ran as `sleep (enforce)` and outlived the middle,
and the copy of the same bytes ran `unconfined` and died.
The profile list of the whole machine is not readable here:
`cat /sys/kernel/security/apparmor/profiles` answered this:
`Permission denied` at 2026-11-30T08:54:56-05:00,
and `/proc/<number>/attr/current` answered per process without any privilege.
AppArmor does not refuse the signal:
the `SIGKILL` the probe sent to the surviving children's groups ended each of them,
so a profiled `sleep` receives a `SIGKILL` here and only lacks the one the kernel would have sent.

The parent thread that forked the middle is the same in every arm.
The probe starts every middle through `child_test_process::started`,
so one thread of the probe forks all of them,
and each middle forked its child on its own test thread,
which the probe read as two threads of every middle.
`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md` is about a child of a worker thread
that the kernel ends when that thread ends;
the two arms `*from-a-thread-that-ends` were measured for it,
and they answer for the crate rather than for the profile:
each child was already a zombie before its middle was killed,
for the profiled `sleep` as well as for the unprofiled copy,
and the parent-death signal is not what ended the profiled one,
because that arm above shows it is not delivered for that program at all.
What ends a child when the thread that started it ends is `spawn_owned`'s own group kill:
`OwnedGroups::drop` runs `killpg` on every group the ending thread registered
(`package/git-policy/cli/src/native/testing/test_process_owner.rs`),
and the probe's own `SIGKILL` to such a group ended the children of the arms that outlived their middle
in the same few milliseconds.

The child's own state at the kill is the same in every arm.
Every child was in state `S` (sleeping) just before the middle was killed,
the three that died with the middle and the four that outlived it alike,
so the state is no difference between them.
Both `sleep` arms and the link were in state `S` two seconds after the middle died,
reparented to this session's subreaper,
the account's `systemd --user` (`2588` in this log),
which is a process with nothing waiting for its end.

### What a stand-in may trust

- The group kill is the guard a stand-in relies on,
  and it is not optional here.
  On this machine the parent-death signal does not reach a child whose `exec` enters an enforced profile,
  and `git` and `sleep` and every other profiled program is such a child.
- The parent-death signal does reach a child that runs this crate's test binary,
  `/usr/bin/tail`,
  or any other program with no profile on this machine,
  so it still covers the shape every helper of a control has.
- A stand-in that must not outlive its test must be in the group `spawn_owned` made,
  which `ThreadFixtures::drop` kills,
  and a control that starts a child of its own with `process_group(0)` must hand the number to
  `own_group` or `own_group_of_number`,
  as the guide's section on owning every child and ending it on every path says.
- Nothing may be added to a control that rests on the parent-death signal alone for a profiled stand-in:
  it is not delivered,
  and the arm that proves the mechanism works is the one whose child is this test binary.

### What is not established

- The kernel's source was not read on this machine this round:
  its `7.3.6-3-cachyos` source is not installed,
  so the clearing is upstream's code at the commit quoted in section `What is not established`,
  and what this round measured is the host applying it.
- No `prctl(PR_GET_PDEATHSIG)` reading is possible from `sleep` or `tail`,
  and no program on this machine is both profiled and able to print what it reads,
  so the value the kernel holds after the `exec` was not read directly.
  The two paths of the same bytes are what stands in its place.
- `aa-exec` cannot make this point without another profile:
  `aa-exec -p sleep -- /bin/cat /proc/self/attr/current` answered
  `cat: /proc/self/attr/current: Permission denied` at 2026-11-30T12:20:50-05:00,
  which shows the profile attaching to a program of the round's choosing and refusing that program's read,
  and no profile was edited or loaded by this round.
- No other profiled program was measured this round.
  The earlier part of this record measured `/usr/bin/git hash-object --stdin` alive under `git (enforce)`
  and a copy of Git at an unprofiled path gone
  (`doc/troubleshooting/pdeathsig-is-cleared-by-a-confined-exec.md`),
  and this round's `/usr/bin/git` arm was not run:
  this repository's Git guard refuses that spelling of `hash-object`,
  and a profiled program that waits and can be started here through the wrapper was not found.

## Why a profiled child keeps no parent-death signal (2026-12-10T12:24:45-05:00)

UNAPPROVED and NON-FINAL:
this part states what one round measured and read,
and only the project's owner approves it.

### The rule the two named parts named wrongly

Two records name the right effect with the wrong rule:
the part "Why `/bin/sleep` outlived the parent-death signal here (2026-11-30T12:37:10-05:00)",
and the page `doc/troubleshooting/pdeathsig-is-cleared-by-a-confined-exec.md`.
an `exec` that enters an AppArmor profile is measured here to leave `AT_SECURE` at 0,
so it is not a secure `exec`,
and `begin_new_exec()` never clears the signal for it.
AppArmor zeroes the signal itself,
in its own exec hook.
What those pages say about the arms,
the profiles and the group kill stands.

### The answer

`security/apparmor/lsm.c`,
`apparmor_bprm_committing_creds()`,
lines 953 to 973 of upstream commit `15e8f9651c2027eaee7a0db01a8a219876f47287`,
read on 2026-12-10:

```c
static void apparmor_bprm_committing_creds(const struct linux_binprm *bprm)
{
	struct aa_label *label = aa_current_raw_label();
	struct aa_label *new_label = cred_label(bprm->cred);

	/* bail out if unconfined or not changing profile */
	if ((new_label->proxy == label->proxy) ||
	    (unconfined(new_label)))
		return;

	aa_inherit_files(bprm->cred, current->files);

	current->pdeath_signal = 0;
```

So the rule is the label's:
an `exec` that moves a task into a confined label of a security module zeroes the parent-death signal,
while an `exec` that keeps the label the task had,
or that ends in the unconfined label,
keeps it.
SELinux clears it by the same rule and for the same reason
(`security/selinux/hooks.c`,
`selinux_bprm_committing_creds()`,
"Always clear parent death signal on SID transitions",
line 2549 of the same commit).

A secure `exec` is a different clearing with a marker of its own:
`fs/exec.c` clears the signal under `if (bprm->secureexec)`
(lines 1240 to 1242 of the same commit),
and `fs/binfmt_elf.c` hands that same flag to the program as `AT_SECURE`
(line 262 of the same commit),
so a child can say which of the two clearings happened.

An attachment from an unconfined parent never sets that flag:
The attachment is decided by `profile_transition()`,
in `security/apparmor/domain.c`,
which returns the attached label at the branch for an unconfined parent,
before the `*secure_exec = true;` at line 783.
So the exec of `/bin/sleep` is not a secure exec,
its `AT_SECURE` is 0,
and `apparmor_bprm_committing_creds()` zeroes the signal anyway.

### What was measured on this host

Kernel `7.3.8-1-cachyos`,
`/bin/sleep` a link to `/usr/bin/sleep`,
device 32 and inode 20484,
59704 bytes of GNU coreutils 9.12 with mode `100755` and no file capability,
`/proc/sys/fs/suid_dumpable` 2,
`/etc/apparmor.d/sleep` attaching the profile to `/{,usr/}bin/sleep`,
and `/sys/kernel/security/apparmor/profiles` naming `sleep (enforce)` and `git (enforce)`.

The probe is `pdeath_arms.py` with `pdeath_reader.c` in this round's scratch folder,
`${HOME}/temp/agent/git-policy-cli-explain-and-fix-why-bin-sleep-outlives-pr-set-pdeathsig-scratch/keep/`
(scratch under `${HOME}/temp` expires a day after its last change,
so the arms are restated here).
Every arm starts a middle process of its own,
which forks a child that sets `PR_SET_PDEATHSIG` to the arm's signal,
leads a process group of its own,
and `exec`s the arm's program;
the probe reads the child's profile and state,
kills only the middle with `SIGKILL`,
and looks at the child every 5 ms for two seconds.
The `#[ignore]`d test the part above names,
in `src/native/testing/test_support_tests.rs`,
went with the lift that moved the test helpers out of the crate,
so no test repeats that measurement now:
the arms below are what a reader repeats,
and each names the program it starts.

```text
arm                             signal   profile of the child   after the middle was killed
this-test-binary-shape-python   SIGKILL  unconfined             gone before the second look (5087 us)
tail                            SIGKILL  unconfined             gone before the second look (5092 us)
sleep                           SIGKILL  sleep (enforce)        still running 2 s later
sleep-copy                      SIGKILL  unconfined             gone before the second look (5093 us)
sleep-link                      SIGKILL  sleep (enforce)        still running 2 s later
sleep-term                      SIGTERM  sleep (enforce)        still running 2 s later
sleep-copy-term                 SIGTERM  unconfined             gone before the second look (5088 us)
sleep-usr1                      SIGUSR1  sleep (enforce)        still running 2 s later
sleep-copy-usr1                 SIGUSR1  unconfined             gone before the second look (5086 us)
no-signal                       none     sleep (enforce)        still running 2 s later
stopped-before-exec             SIGKILL  unconfined, no exec    gone before the second look (5096 us)
sh-exec-sleep                   SIGKILL  sleep (enforce)        still running 2 s later
git-hash-object                 SIGKILL  git (enforce)          still running 2 s later
git-copy-hash-object            SIGKILL  unconfined             gone before the second look (5091 us)
reader-bare                     SIGKILL  unconfined             gone before the second look (5094 us)
reader-file-capability          SIGKILL  unconfined             still running 2 s later
reader-under-sleep-profile      SIGKILL  sleep (enforce)        still running 2 s later
reader-under-unconfined-profile SIGKILL  unconfined             gone before the second look (5095 us)
reader-under-git-profile        SIGKILL  git (enforce)          still running 2 s later
sleep-via-aa-exec-unconfined    SIGKILL  unconfined             gone before the second look (5085 us)
sleep-via-aa-exec-sleep         SIGKILL  sleep (enforce)        still running 2 s later
```

The reader arms are the round's own program:
it prints what its own `prctl(PR_GET_PDEATHSIG)` answers after its `exec`,
and `getauxval(AT_SECURE)` beside it,
then pauses.
The same task prints both,
so the value and the flag belong to one exec:

```text
arm                              what the child printed after its exec
reader-bare                      pdeath=9  dumpable=1  getauxval_at_secure=0  profile=unconfined
reader-file-capability           pdeath=0  dumpable=2  getauxval_at_secure=1  profile=unconfined
reader-under-sleep-profile       pdeath=0  dumpable=1  getauxval_at_secure=0  profile=unreadable
reader-under-unconfined-profile  pdeath=9  dumpable=1  getauxval_at_secure=0  profile=unconfined
reader-under-git-profile         pdeath=0  dumpable=1  getauxval_at_secure=0  profile=unreadable
```

What the arms say,
one at a time:

- The program is not the difference.
  `sleep-copy` holds the same bytes as `/usr/bin/sleep` at a path no profile attaches to,
  and it died with the middle,
  while `/usr/bin/sleep` and a link to it that still resolves under the profile outlived it.
- The signal is not what AppArmor refuses.
  The profiled child outlived a parent-death `SIGKILL`,
  `SIGTERM` and `SIGUSR1`,
  and `/var/log/audit/audit.log` holds no AppArmor signal denial at all,
  while it does hold the file opens that these profiles deny,
  so a refusal at delivery is not what happened and the reader reading 0 is.
  A `SIGKILL` from this account to the group a survivor led did end every survivor,
  in 1053 to 1112 us.
- The signal was set before the exec and the watch sees it delivered.
  The arm that stops the child before its `exec` kept the signal and died with the middle,
  and the arm that asks for no signal at all outlived it.
- `aa-exec` is not the cause and the label is.
  The same `aa-exec -p unconfined` route kept the signal where it landed unconfined,
  while `-p sleep` and `-p git` lost it,
  and that route's bytes are the same in both.
- The value the kernel holds agrees with the outcome on the same task:
  the reader under either profile reads 0 and outlives its middle,
  and the reader on the plain route reads 9 and dies with it.
- A secure exec is the other clearing and it is marked twice over.
  A copy of the reader given `cap_net_raw+ep` by `setcap` read 0 with `AT_SECURE` at 1
  and `PR_GET_DUMPABLE` at 2,
  which is `suid_dumpable`'s value on this machine,
  and its `/proc/<number>/auxv` was unreadable to this account.
  The profiled reader kept `AT_SECURE` at 0,
  `PR_GET_DUMPABLE` at 1,
  and a readable `auxv`.

### The host's own kernel, read as code

This machine ships headers and a `vmlinux`,
not the kernel's sources,
so the round read the running kernel's code out of its binary,
using the types the kernel publishes in `/sys/kernel/btf/vmlinux`:

- `pahole -C linux_binprm /sys/kernel/btf/vmlinux` reports `secureexec:1` at byte 56,
  bit 2,
  and `pahole -C task_struct` reports `pdeath_signal` at byte 2844.
- In `begin_new_exec`,
  the store of zero to `pdeath_signal` is guarded by `testb $0x4, 0x38(%rbx)`,
  which is that bit of `bprm->secureexec`,
  so the binary reads the condition exactly as `fs/exec.c` does.
- `apparmor_bprm_committing_creds` in the same binary compares the two labels' `proxy`,
  tests the new label's unconfined flag,
  and then stores zero to the task's `pdeath_signal`,
  which is the clear this part measured.
- `begin_new_exec` sets the task's dumpability from `suid_dumpable` under that same bit,
  which is why the file-capability reader read 2 and the profiled reader read 1.
- `commit_creds` stores zero to `pdeath_signal` only after comparing the effective and filesystem ids,
  the user namespace and the permitted capabilities,
  so it cannot be the clear of the profiled arms:
  they change none of them,
  and those children's `CapEff` and `CapPrm` read `0000000000000000` before and after.
  The file-capability arm is the one whose credentials do change,
  and its `AT_SECURE` of 1 marks the secure-exec clear.

The commands that find each line are `pahole -C <type> /sys/kernel/btf/vmlinux`,
and `objdump -d --no-show-raw-insn` over the address `System.map` gives `<function>`.

### What a stand-in may trust

- The group kill `spawn_owned` makes and `ThreadFixtures::drop` runs is the guard,
  and a stand-in must be in that group,
  whoever started it and whatever it runs.
- The parent-death signal does reach a child whose `exec` keeps its label:
  this crate's test binary,
  `/usr/bin/tail`,
  and a copy of any program at a path no profile attaches to.
- It does not reach a child whose `exec` enters a confined label,
  which on this machine is `/bin/sleep`,
  `git`,
  and every other program with a profile,
  and nothing this library starts ends such a child when the test process itself is killed outright.
- Nothing may rest on the parent-death signal alone for a profiled stand-in,
  and the clearing belongs to the `exec`:
  a child keeps no signal when its own `exec` changed its label,
  and a child that only inherited a label keeps the signal it set.

### What is not established

- The host's kernel sources are not installed,
  so the C text in section `What is not established` is upstream's at the commit named,
  and the host applying it is read from its own `vmlinux` as disassembly,
  never from its C.
- No program that both waits and prints what the kernel holds is on this machine:
  `/bin/sleep` prints nothing,
  and the profile denies a program it confines the read of `/proc/self/attr/current`.
  The reader is the round's own program started under the same label through `aa-exec -p sleep`,
  so the label is what carries its answer to `/bin/sleep`.
- Only AppArmor is loaded on this machine;
  the SELinux rule is read here,
  not measured.
- The arms were measured on this host alone,
  kernel `7.3.8-1-cachyos`,
  and a "gone" time is when the probe's look found the child gone,
  never a delivery time.
