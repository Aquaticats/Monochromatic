# `PR_SET_PDEATHSIG` fires when the spawning thread ends, not the process

Note 2026-11-04T22:23:58-05:00:
the program `cli-git-native` is renamed `monochromatic-git-policy-cli`,
the command word `git cli-git` becomes `git monochromatic-git-policy-cli`,
the settings file `cli-git.config.jsonc` becomes `monochromatic-git-policy-cli.config.jsonc`,
and the folders,
logs and service units that carry `cli-git` carry `monochromatic-git-policy-cli`
(the list is in `doc/planning/git-policy-cli-program-rename.md`).
The new names arrive with the first release after this date;
this repository switches its installed program and its settings file when it installs that release.
This record keeps the names of its time.

The binary controls of `package/git-policy/cli` start each fixture's commit service with `PR_SET_PDEATHSIG` set to `SIGKILL`
(`FixtureService::serve` in `src/native/binary_support.rs`),
so a control that panics or is killed leaves no service behind.
`lfs_hang::two_worktrees_committing_at_once_with_a_slow_upload_both_finish_without_waiting_for_each_other` failed after 60
seconds in gate 26 with "the service never settled the after-commit work in .../repo/.git/cli-git/work",
having passed in twelve earlier gates in under 2.4 seconds.

A third recorded failure of the same control is not this one:
the wait after its second worktree's commit returned at once because that worktree's `.git` is a file,
so the control read the origin before that push landed
(issue 6336,
fixed in `ddd3ade4e4`,
which follows that file to the administrative directory).
The 60-second settle failure in section `PR_SET_PDEATHSIG fires when the spawning thread ends, not the process` is this document's,
and that fix leaves it as it is.

## What was measured

- Run alone,
  one after another,
  in a unit capped at 100 to 200 percent of a CPU:
  the control failed 3 times in 22 runs
  (run 3,
  run 12 and run 7 of three series),
  each after 60 s.
  The failure message now lists the work directory:
  both items,
  `push-<oid>` and `maintenance-<oid>`,
  were in `claimed`,
  `pending` and `done` were empty,
  and the two claim file names
  (which carry the holder's last renewal) were unchanged for the whole minute.
  A live holder renews three times per 120-second lease,
  so the holder was gone,
  not slow.
- The control starts its two commits on two threads.
  The first wrapped command of the fixture starts the services of every worktree,
  from whichever thread gets there first.
  `man 2 PR_SET_PDEATHSIG` says the signal is "sent upon subsequent termination of the parent thread".
  When that thread's commit finished first,
  the kernel killed every service it had spawned,
  including the one the other thread's commit was still waiting on.
- `a_fixture_service_outlives_the_thread_that_started_it` (`src/native/binary_fixture_tests.rs`) starts a service from a
  thread that then ends,
  and fails on that behavior deterministically (the socket refuses after the thread ends).

## Fix

The services are spawned by one thread that lives as long as the test process (`spawn_for_the_process_lifetime`),
so the signal still fires when the process ends and no longer when a control's worker thread does.
Production is not affected:
the real service is started by the user manager and sets no parent-death signal.

## The service that "answers nothing in a group of its own", measured 2026-12-10

Unapproved and non-final:
the owner declares completion.
Measured by the round for issue 6474 on a rented OVH machine (`c3-16-flex`,
Ubuntu 24.04),
with `package/git-policy/cli` 0.6.1-alpha.67 and the toolchain `chromapm.lock.json` pins.

Three starts of this crate's fixture commit service were still bare starts,
and `package/git-policy/cli/src/source_guard/test_children_not_yet_owned.txt` recorded each of them with the same
reason:
the service "answers nothing when it leads a process group of its own",
because a plain start was green on a rented machine and the same start leading a group of its own was red.
The group was not the cause,
and the arm below is what says so.

### The arms

Each arm starts the built executable's service mode
(`monochromatic-git-policy-cli service run --journal <dir> --path <sock> --idle-seconds 60`)
with a control's cleared environment,
asks whether a connection to the socket is taken,
waits 1.5 s,
and asks whether the service still runs.
The arms differ in two settings and in one thread:
a process group of the child's own (`setpgid(0, 0)`,
what `Command::process_group(0)` asks),
a parent-death signal (`prctl(PR_SET_PDEATHSIG, SIGKILL)`),
and whether the thread that starts the child is the program's main thread or a thread that returns at once.

```text
arm                                         listened   listen_ms   alive after the starting thread ended
plain                                       yes       10          yes
pgroup-only                                 yes       10          yes
pdeathsig-only                              yes       10          yes
both                                        yes       10          yes
pgroup-only-from-a-returning-thread         yes       10          yes
pdeathsig-only-from-a-returning-thread      yes       10          no, killed by signal 9
both-from-a-returning-thread                yes       10          no, killed by signal 9
```

The second arm set is the shape the failing control takes:
one service of another release (`--release 0.0.0-sgprobe-older`) is asked to leave with `SIGTERM`,
a thread waits for it to end and stands the current release in its place,
and the arm then tries the socket.
Both arms start every service with a group of its own and the parent-death signal.

```text
arm                                     answered   wait_ms   successor        its own log lines
successor-on-a-returning-thread         no         20007     killed by 9      none written
successor-on-a-thread-that-stays        yes        10        running          started, ready
```

### What the arms say

- A group of its own is not what the service minds:
  `pgroup-only` listens in 10 ms and is still running after the thread that started it ended,
  and so is every arm whose starting thread lives.
  The fixture service start asked for the group by hand until this round (`command.process_group(0)` in
  `binary_support_fixture_services_of_the_worktrees.rs`),
  which is why that folder's own controls were green whatever this defect did.
- The parent-death signal is what ends a service started from a worker thread:
  the two arms that hold it and start from a returning thread are gone within 1.5 s,
  killed by signal 9 and not stopped by any handler of their own.
- The service binds and says `ready` before it dies,
  so the truth the ledger recorded is real and only its reason was wrong:
  a client that arrives after the thread returned is refused (`ECONNREFUSED`),
  and the wrapper says nothing has answered at the socket and that the service did not start.
  In the racing case the successor is killed between its `ready` line and the client's connection,
  and then no log line at all says why.

### The repair

`binary_commit_timing_tests.rs` and `binary_service_commit_tests.rs` started their services with `Command::spawn`,
so a service that a control's thread only stood in was parented to that thread.
Both now start through `spawn_for_the_process_lifetime`,
which starts every service with `spawn_owned` from the one thread that lives as long as the test process,
so the death signal is the process's and the service leads a group of its own.
`binary_support_fixture_service_start.rs` was the third site,
and `spawn_owned` replaces its bare start.
The two controls that failed under the naive move are
`commit_timing::a_commit_that_meets_another_release_records_the_update_and_both_services_log_it` and
`commit_timing::a_client_that_updates_the_service_never_takes_the_real_index_lock_and_the_new_service_finds_it_free`:
each ends 1 where it expects 0,
with the wrapper saying the commit service did not start.
The standing control of the same rule is `fixture_guard::a_fixture_service_outlives_the_thread_that_started_it`,
which starts a service from a thread that ends and proves the socket still answers.
