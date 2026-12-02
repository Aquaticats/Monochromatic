# The threads a two-force removal has at its hand-over fork, measured on 2026-12-01

Unapproved and non-final:
a round wrote this record,
the probe it rests on and its two controls,
and the owner declares completion.
What stands is the readings below,
taken by the release's own fork on a rented machine,
and the two controls that assert them.
What is open is everything under "What this record did not measure".

## What the question was

A gate read of the page on which process carries a two-force removal's rest
found that nobody had counted the threads the removal command has at the line
where it forks its hand-over child,
and that the page's one reason for ranking a fresh image above a plain fork
rests on `fork(2)`'s rule about a process with several threads.
The same read found a second hole:
this crate builds its runtime once and lazily,
so a fork made before that first runtime would be of a one-thread process,
and the hazard would not be reachable at all.

## What was read

Every file below was read whole,
in this branch's own tree.

- `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_detached_child.rs`,
  the fork,
  everything the child does after it,
  and the controls beside them.
- `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_childs_act.rs`,
  the act's caller,
  which the removal's order calls at the hand-over.
- `package/git-policy/cli/src/native/foundation/the_build_of_the_process_runtime.rs`,
  the build of the one runtime a process makes.
- `package/git-policy/cli/src/native/foundation/lazy_runtime.rs`,
  the call that makes that build,
  and the one it never drops.
- `package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/unmount_request.rs`,
  the removal's unmount step,
  which is that build's caller on the removal's path.
- `package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs`,
  `removal_command_path.rs` and `removal_entry_unmount_and_plan.rs`,
  the order's steps and the seams the release hands them.
- `package/git-policy/cli/src/native/worktree_copying/worktree_removal_of_a_bound_clone.rs`,
  which is the route a typed removal takes.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  its sections "Show that a guard works",
  "One round's check,
  clippy and tests run on a rented machine",
  "Own every child,
  end it on every path",
  "A filtered run counts only when it ran the tests you meant",
  "Format with the root `rustfmt.toml` before each commit",
  and "Run the whole `source_guard` module before you report".
- `fork(2)` and `signal-safety(7)`,
  read from the two files `/usr/share/man/man2/fork.2.gz`
  and `/usr/share/man/man7/signal-safety.7.gz`,
  whose `TH` lines both name 2026-06-05 and "Linux man-pages 6.20".

The gate read itself is `gate-read-of-2026-12-01-a-second-pass-read.md`,
in this record's own folder.
This record rests on its correction C1,
and on its section "Alternatives the page left out (rule YKZ)".

## The probe

The probe is compiled for tests only.

`the_detached_child.rs` gains a thread-local file path a control plants,
and one call immediately before `libc::fork()`,
inside `#[cfg(test)]`,
which writes this process's thread count and thread names,
read from `/proc/self/task`,
into that file.
A release build holds neither the cell nor the call,
so a shipped binary reads no `/proc` for this.

The reading is taken by the release's own fork,
and not by a control around it,
because a count taken a moment before or after the call is another moment's count.

Each thread's name is read through `crate::plain_file::read_plain_text`,
which opens without blocking and reads to a bound,
so the probe keeps the rule the crate's source guard makes of every release file.

## The two arms

Each arm drives one whole two-force removal through release code.
The order is `complete_the_removal`,
and the arm is `TheForcedArmThisBuildHas`,
both the release's own.
The holder is a task of the removal's own control group,
which is the state in which the weighing asks for a child at all.
The control reads this process's threads the moment before it calls the order,
so the removal's own contribution is the difference of two readings of one process.

The arms differ in one thing:
whether the removal's unmount step runs its wait on the process's runtime,
which is what the release's `LiveRemovalUnmount` does.

- The arm without the runtime answers the unmount with the crate's own `ADoneUnmount`,
  the fixture seam the crate already has.
- The arm with the runtime makes the release's own last call,
  `LiveRemovalUnmount::request_the_unmount`
  (`unmount_request.rs`):

  ```text
  run_on_runtime(wait_for_answer(&folder, &request, self.deadline))
  ```

  That third line is the last of `request_the_unmount`.
  The receipts folder is the control's own and no handler files in it,
  so the wait ends at its own 200-millisecond deadline.
  What that seam does not do is the property write before the wait
  (`CloneIntentWriter`),
  which opens a real dataset.

Both arms run inside a child process of the test binary's own,
because a runtime belongs to the whole process,
and this crate's tests run as threads of one process
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"Tests hold as threads of one process").

## The count at the fork

Measured on the round's rented machine,
a `c3-16-flex` whose guest answered `6.8.0-136-generic` to `uname --kernel-release`,
and `8` to `nproc`,
with

```sh
# package/git-policy/cli
MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex \
  mise run //package/git-policy/cli:native:rented:test -- <the round's machine> \
  'worktree_clone_removal_proof_and_plan::removal_completion_forced_arm' \
  --run-ignored=all --success-output=final
```

The measurement printed these lines from the child's own output:

```text
the-threads-at-the-start-of-the-body count=2 names=["git_policy_cli-", "worktree_clone-"]
without-the-removals-unmount before count=3 names=["git_policy_cli-", "unit-test-watch", "worktree_clone-"]
without-the-removals-unmount at-the-fork count=3 names=["git_policy_cli-", "unit-test-watch", "worktree_clone-"]
with-the-removals-unmount before count=3 names=["git_policy_cli-", "unit-test-watch", "worktree_clone-"]
with-the-removals-unmount at-the-fork count=11
names=["git-policy-work" x8, "git_policy_cli-", "unit-test-watch", "worktree_clone-"]
the-runtime-this-process-built the multi-thread runtime with 7 workers
```

The three names of a control's process are these.
`git_policy_cli-` is the process's own thread,
named after the test binary and cut by the kernel to fifteen bytes.
`worktree_clone-` is the thread libtest runs the one test on,
cut the same way.
`unit-test-watch` is this crate's test watchdog
(`testing/run_progress_watchdog.rs`,
`.name(String::from("unit-test-watchdog"))`,
cut the same way),
which belongs to the harness and to no removal command.

The arm without the runtime reaches its fork with the threads the process had before it,
so the removal added no thread at all.
The arm with the runtime reaches it with eight more,
all named `git-policy-work`,
which is fifteen bytes of `git-policy-worker`,
the name `multi_thread` gives every thread of the process's runtime
(`the_build_of_the_process_runtime.rs`,
`.thread_name("git-policy-worker")`).

The eight are seven workers and one blocking-pool thread.
Tokio names a blocking-pool thread with the builder's own `thread_name`
(`tokio-1.54.1`,
 `src/runtime/blocking/pool.rs:514`,
`thread::Builder::new().name((self.inner.thread_name)())`),
and the wait's receipt read is a `spawn_blocking` job
(`foundation/blocking_job.rs`,
 `run_blocking_job`).
What tells the seven from the eight is the plan's own words,
which the runtime printed as "the multi-thread runtime with 7 workers";
a count alone would not.

On this machine a typed removal therefore has ten threads at that line:
its own thread,
the runtime's seven workers,
the runtime's one blocking-pool thread,
and the thread that writes its standard error.
The last of those is read from the source and not from a reading,
because a control's removal writes no opening line.
`foundation/diagnostic_lines_off_the_calling_thread.rs` sets that thread's name,
and the thread starts on the first line handed to the queue,
and `worktree_removal_of_a_bound_clone.rs` hands the removal's opening line
over before it calls `complete_the_bound_clones_removal`.

That ten is arithmetic over measured parts and one source fact,
and not one reading of a typed removal:
a control's process has three threads where a command's has two.

## What each thread is

- The command's own thread,
  which is the process the person typed the command as.
- Seven `git-policy-worker` threads,
  the process's multi-thread runtime,
  sized by the budget and bounded by the process's limits
  (`runtime_plan::workers_for_this_process`,
  `budgeted_workers`),
  and never dropped for the life of the process
  (`lazy_runtime.rs`,
  "The process's runtime,
  built by the first call that needs it").
  Eight CPUs gave seven workers here.
- One more `git-policy-worker` thread,
  the runtime's blocking pool,
  whose thread the unmount step's receipt read put to work.
- `cli-git-diagnostic-lines`,
  the thread that writes this process's standard error,
  started by the first line the removal says.

A machine with another CPU count gives another worker count,
which the probe reads rather than assumes,
and the shape the source fixes is that count,
one blocking thread,
and the notice writer.

## What a typed removal does before that line that a control cannot do

The first four of these are read from the source and not measured here.
The fifth is the one that changes the count.

- It reads the pool through `/dev/zfs`
  (`ZfsDatasetReader::open`,
  `ZfsDevice::open`) and proves the clone's identity,
  its lineage and its registration.
  Those are ioctls and file reads,
  and no reading named a thread of theirs.
- It writes the durable `unmount` intent on the real clone,
  through `CloneIntentWriter`
  (`unmount_request.rs`,
  `request_the_unmount`),
  which opens a dataset where the control's seam answers without one.
  It opens,
  writes and closes a file,
  starts no thread,
  and so changes no count.
- It waits for a real handler's receipt,
  where the control's wait finds no folder and ends at its deadline.
  The wait is the same release function and the same runtime call either way.
- It reads the tasks of every holder namespace from the kernel's own `/proc`,
  which the control reads too;
  what differs is which holders stand there.
- It writes the removal's opening line through the notice queue,
  which starts `cli-git-diagnostic-lines`.
  That is the one thread a typed removal has that the count above leaves out.

Its invocation may also have built the runtime before the removal began.
Every invocation reads repository facts before it runs a command
(`invocation/entry.rs`,
`git_facts(...)`),
a fact Git must answer runs Git through `run_metadata_git`,
in `repo_read/git_metadata.rs`,
which reaches `attach_pipes`,
which calls `run_on_runtime`
(`process/step_output_pipes_attached_before_the_child_starts.rs`).
A plain repository layout is read from the file system and costs no Git process
(`repo_read/repository_facts.rs`,
`location`),
so whether a `git worktree remove` invocation asks such a fact is not settled here,
and this record does not measure it.

## What the child calls between the fork and its end

The child is `makes_its_own_session`,
which never returns.
In the order the source makes them,
from `the_detached_child.rs`:

1.
 `libc::setsid`,
 which is async-signal-safe (`signal-safety(7)`,
 `setsid(2)`).
2.
 `std::ffi::CString::new`,
 which allocates and is not:
   no allocation function is in the manual's table.
3.
 `libc::chdir`,
 which is async-signal-safe (`chdir(2)`).
4.
 `libc::signal(SIGHUP, SIG_IGN)`,
 which is async-signal-safe (`signal(2)`).
5.
 `take_claim_over` (`single_owner_claim.rs`),
   which opens,
   reads,
   writes,
   renames and flushes a claim file and builds strings.
   Its syscalls are async-signal-safe
   (`open`,
    `write`,
    `close`,
    `rename` and `fsync` are all in the table),
   and what the Rust wrappers do around them allocates and locks,
   which is not.
6.
 `writes_the_session_it_started`
   (`the_line_the_child_says_its_session_in.rs`),
   which calls `getpid`,
   `getpgrp` and `getcwd` (all async-signal-safe),
   then `format!` and `String` (allocating,
    therefore not),
   then `write` (which is).
7.
 `close(report)`,
 which is async-signal-safe (`close(2)`).
8.
 `makes_the_act`,
   which rereads the plan from its file (`std::fs::read`,
   `std::fs::read_to_string`,
   both allocating),
   reads this process's own `/proc` record
   (`the_requester_of_this_process`),
   opens and writes the progress file,
   and calls the act.
9.
 The act's `end_here`,
   which signals the holders the weighing spared
   (`kill` is async-signal-safe,
   the reads that decide whom to signal are not),
   and then the rest of the removal.
10.
 That rest:
    the plan's last steps,
    the pool's destroys,
    the settle,
    the registration's removal,
    and the two files a person reads
    (`forced_receipt.rs`:
     `open`,
     `write`,
     `fsync` and `rename`,
    async-signal-safe as calls,
    over allocating wrappers).
    Every one of those steps allocates,
    and none of them is async-signal-safe.
11.
 `end_now`,
 which is `libc::_exit` and is async-signal-safe (`_exit(3)`).

`fork(2)`'s own words,
 at Linux man-pages 6.20,
are these:
"After a fork() in a multithreaded program,
the child can safely call only async-signal-safe functions
(see signal-safety(7)) until such time as it calls execve(2)."

The child calls no `execve`,
so the rule covers all eleven steps.
Of those the manual names unsafe the allocations the child makes (steps 2,
5,
6,
8,
9 and 10),
every `std::fs` and `String` call it makes,
and the whole of the act and the rest of the removal.

The crate already carries this rule twice.
`mount_namespace_child.rs` forks one single-threaded child per holder namespace,
because `setns` is refused from a thread of a multithreaded process,
and this child forks for the hand-over.
No failure of either has been observed.

What the manuals do not say,
and what this record does not measure,
is whether glibc's own fork handling makes the allocator safe in the child.
The gate read marks that as a guess to verify and not as a finding,
and this record read no glibc source and rests on none of it.

## Does the path to the hand-over need a runtime before the fork

Yes,
 at the removal's own unmount step,
and the controls show it from both ends.

The order is `complete_the_removal` over `the_ordered_removal`
(`removal_completion.rs`),
which calls `start_the_removal_with_force`,
which unmounts the clone and writes the plan
(`removal_entry_unmount_and_plan.rs`,
`unmount_and_write_the_plan`),
and only then asks the act,
which reaches `detach_the_act` and its fork.
The unmount step is `LiveRemovalUnmount::request_the_unmount`
(`unmount_request.rs`),
whose last call is the `run_on_runtime` of the wait quoted above,
which builds the process's runtime on its first use
(`lazy_runtime.rs`,
`run_on_runtime` over `RUNTIME.get_or_init`).
The release hands that seam to the order in `removal_command_path.rs`
(`LiveRemovalUnmount::open`),
so a typed removal always makes that call before it reaches the fork.

The controls are the same thing measured.
The arm that answers the unmount without the runtime reaches its fork with
exactly the threads the process had before the removal,
and the arm that makes the release's call reaches it with eight more.

A fork of a one-thread process is therefore not reachable on this path today,
and no control can show one,
because that state does not exist on the path a removal takes.

### The ways to move the fork ahead of the runtime

Each of the four is a finding for the page.
This round moved no fork.

#### Make the receipt wait synchronous

`wait_for_answer` polls with `tokio::time::sleep`,
and reads through `run_blocking_job`,
so it needs a runtime.
A plain function that sleeps on the calling thread would need none,
and the removal's unmount step would then build no runtime.
The wait would gain a second spelling,
or the existing one would be made plain and every caller would change with it,
which includes the cancel route's `the_reversing_request.rs`.
The fork would still be made by a process with the notice writer,
so the count would be two and not one.
The cost is one more spelling of a bounded wait,
and a decision about which callers may block the thread that polls.

#### Move the fork before the unmount step

The child would ask the unmount and write the plan,
and being single-threaded when it was forked,
it would build its own runtime for its own wait.
The weighing that decides a child is needed would move before the unmount,
the command could no longer print the unmount's answer,
and every refusal the reads can make before the unmount would be the child's to file.
The cost is that the order's steps are reordered,
and that a class of refusals now a terminal sentence would become a receipt.

#### Keep the runtime and start a new program in the child

`fork(2)`'s rule ends at `execve`,
so a child that execs may call anything after it.
That needs a path to the file to start and a guard that refuses a second start,
which is the page's way B,
or a second shipped program,
which is way C.
The cost is the owner's rule that the wrapper never starts itself,
or the decision that the release ships one program.

#### Fork at the invocation's first act, before any runtime

A two-force removal could fork where the command learns it must remove a clone,
and let the child make the whole removal.
The command's whole removal output would move into the child,
and the command would keep only the hand-over line and the status.
The cost is that every two-force removal loses what it prints today,
and that a refusal the reads can make before the unmount stops being a sentence.

## What the controls assert

Two controls run in every run of the module,
each in a child process of the test binary's own.

- `a_fork_after_the_removals_own_unmount_is_a_fork_of_a_process_with_more_threads`
  asserts that the arm which makes the release's unmount call reaches its fork
  with threads the process did not have before that removal,
  and that every one of those threads carries one name.
  The name is not written into the control,
  so a rename of the runtime's threads does not fail it.
- `a_fork_before_the_first_runtime_names_no_thread_the_removal_added` asserts
  that the arm which answers the unmount without the runtime reaches its fork
  with exactly the threads the process had before the removal.
  It is the control that shows the probe can see a difference at all.

Neither control writes a thread count into itself.
Both compare two readings of one process,
and the reading the arm with the runtime compares is the release's own fork's,
so a worker count that changed with the machine's CPU count would fail neither,
and a rename of the runtime's threads would fail only the one about their shape.

The measurement `the_threads_at_the_hand_over_fork` is `#[ignore]`d,
as a measurement for the record is in this crate,
and it prints the four readings and the runtime's own words.

## What this record did not measure

- A typed `git worktree remove --force --force` on a real clone.
  It needs a ZFS pool,
  a mount handler and a plan,
  and the rented machine has no pool.
  The release's own unmount line is made by a control's seam,
  which is what the `RemovalUnmount` trait exists for,
  and the property write before it is not made.
- Whether the wrapper's startup fact read builds the runtime before the removal begins.
- The `cli-git-diagnostic-lines` thread at the fork,
  which is read from the source and in no reading,
  because a control's removal writes no opening line.
- Whether glibc's fork handlers make the allocator safe in a forked child.
- Whether any of the child's calls is unsafe in practice.
  No failure of this kind has been observed,
  and this record produces none.
  The crate's own hold (`the_detached_child.rs`,
  `THE_HOLD_A_CONTROL_PLANTS`) plants a stand-in for a held lock's wait,
  which is not the fault.
- A machine with a CPU count other than eight.
- Whether the child's own last steps call the runtime after the fork.
  The controls' rest is scripted and reaches no pool,
  handler or settle.
  The child inherits the parent's built runtime through the copied memory
  (`lazy_runtime.rs`,
  `RUNTIME`,
  a `OnceLock`) and the fork copies none of its workers,
  so a `run_on_runtime` in the child would block on a runtime with no workers.
  Which steps of the rest call it is not measured here,
  and the page's way D puts the whole rest in that child.

## The runs this record rests on

The library's controls run with `--run-ignored=all`,
so the measurement in the module runs beside the two controls:

```sh
# package/git-policy/cli
MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex \
  mise run //package/git-policy/cli:native:rented:test -- <the round's machine> \
  'worktree_clone_removal_proof_and_plan::removal_completion_forced_arm' \
  --run-ignored=all --success-output=final
```

The suite nextest named is `monochromatic-git-policy-cli`,
and its summary line read:

```text
Summary [   4.492s] 24 tests run: 24 passed, 12107 skipped
```

The twenty-four tests it named are these,
each of them a member of the module named above:

- `a_clear_scan_at_two_forces_asks_the_act_nothing_and_goes_on`,
- `a_command_whose_line_names_no_unit_refuses_before_the_unmount`,
- `a_detached_removal_files_the_report_of_what_it_destroyed_beside_its_endings`,
- `a_fork_after_the_removals_own_unmount_is_a_fork_of_a_process_with_more_threads`,
- `a_fork_before_the_first_runtime_names_no_thread_the_removal_added`,
- `a_holder_in_the_commands_own_session_takes_the_detach_and_stops_the_removal`,
- `a_holder_of_a_kind_this_build_cannot_end_refuses_before_the_unmount`,
- `a_removal_that_finished_in_the_command_prints_the_same_report`,
- `a_removal_that_goes_on_prints_how_many_reads_of_its_scans_were_unfinished`,
- `a_scan_that_sees_the_holder_again_stops_the_destroy`,
- `a_task_the_kernel_refuses_to_describe_refuses_the_read_of_holders`,
- `an_arm_that_answers_no_re_ask_bound_stops_the_removal_before_its_destroy`,
- `an_arm_that_refuses_stops_the_removal_with_its_own_sentence`,
- `an_unfinished_read_after_the_plan_does_not_stop_the_act`,
- `an_unfinished_read_before_the_unmount_does_not_stop_a_two_force_removal`,
- `an_unmount_the_slot_refuses_stops_the_removal_before_the_act_is_asked`,
- `an_unreadable_holders_record_refuses_before_the_unmount`,
- `one_force_and_no_force_end_nothing`,
- `the_act_is_handed_the_plans_own_nonce_and_the_accounts_own_folder`,
- `the_body_no_reader_may_look_into_waits`,
- `the_threads_at_the_hand_over_fork`,
- `two_forces_hand_a_holder_of_the_removal_s_own_unit_to_the_child`,
- `two_forces_refuse_an_object_the_origin_side_recorded_before_the_act`,
- `two_forces_refuse_the_snapshot_a_clone_inherited_before_the_act`.

The whole `source_guard` module,
which reads the release code for the patterns no module test sees:

```sh
# package/git-policy/cli
MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex \
  mise run //package/git-policy/cli:native:rented:test -- <the round's machine> \
  'source_guard' --success-output=final
```

Its suite is the same `monochromatic-git-policy-cli`,
and its summary line read:

```text
Summary [  19.878s] 267 tests run: 267 passed, 11864 skipped
```

The names begin `source_guard::`,
under fifty-two modules,
and the three the probe's own read answers to are these:

- `source_guard::raw_file_reads_tests::no_release_file_outside_the_plain_file_reader_makes_a_call_that_can_wait`,
  which refused the probe's first reading of a thread's name,
- `source_guard::raw_file_reads_tests::every_listed_file_is_a_release_source`,
- and `source_guard::test_children_owned_tests::no_test_file_starts_a_child_it_does_not_own`.

## Revisions

- The reading was first taken at commit `c7a51e6a79` (2026-12-01T22:12:59-05:00).
- The record was written at 2026-12-01T23:05:00-05:00.
