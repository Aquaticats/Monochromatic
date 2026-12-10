# A soft `RLIMIT_NOFILE` set from the count of open descriptors leaves every gap of an inherited sparse descriptor table free, so a control that meant to sweep a named room sweeps a wider one

Read on 2026-12-10 on this workstation,
whose kernel is `7.3.8-1-cachyos`,
and on a rented machine made from the recipe's `Ubuntu 24.04` image,
against the `getrlimit(2)` and `open(2)` pages `man-pages` installs here,
while mending the descriptor-room controls of `package/git-policy/cli`
and of `package/disposable-test-folders/core-rust`.

## Symptom

A control lowers its soft descriptor limit to the descriptors the process holds plus a named `room`,
and then counts the opens that limit allows.
On a table with gaps that count is larger than `room`,
and it is the same on every run on that machine:

```text
assertion `left == right` failed: a limit paired with `leave_free` leaves exactly the room it names, whatever the table it inherited
  left: 7
 right: 3
```

The left figure is the opens the limit allowed with no `leave_free` call,
and the right one is the room the control asked for.
On a machine whose test process inherited no gaps the two are equal,
which is why the same control passed there.

The second symptom is quieter,
and it is the harm the room exists for:
a walk given that wider room proves a shape it could not prove on a machine with no gaps,
so a guard meant to fail a walk one descriptor short passes instead.

## Root cause

### The limit bounds descriptor numbers, not the number of open ones

`getrlimit(2)` on `RLIMIT_NOFILE`:

```text
RLIMIT_NOFILE
    This specifies a value one greater than the maximum file descriptor
    number that can be opened by this process.  Attempts (open(2),
    pipe(2), dup(2), etc.)  to exceed this limit yield the error EM-
    FILE.
```

An open takes the lowest free number (`open(2)`):

```text
The  file descriptor returned by a successful call will be the lowest-num-
bered file descriptor not currently open for the process.
```

So a table of `n` open descriptors numbered up to `m` holds `m + 1 - n` gaps,
and a limit of `n + room` leaves every gap numbered below `n + room` free
besides the `room` places the caller meant to leave:

```text
places free below the limit = (n + room) - (descriptors numbered below n + room)
                            = room + (descriptors numbered at or above n + room)
```

Both terms of that sum are the caller's to know,
and neither of them is in the count.

### A process started from an editor's terminal inherits such a table

Electron and the terminal of an IDE hold descriptors they opened early and closed later,
and `execve(2)` keeps the numbers of the descriptors that survive it.
The shape a round recorded while it mended `package/starting-and-watching-programs/core-rust`
is 68 open descriptors numbered up to 103,
with 26 gaps below 68
(`git log --grep='fill sparse inherited descriptors'`).
A limit of `68 + 33` there leaves 33 places plus one for each of the descriptors numbered 101 to 103
that is open,
which is up to 36.

The child a control lowers the limit in inherits that table too:
the child test process is a `Command` of the test binary,
and it keeps every descriptor the binary holds without `FD_CLOEXEC`,
number and all.

### The sites this reached

Two controls of `package/git-policy/cli` set the limit this way:
`package/git-policy/cli/src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/worktree_clean_tests.rs` in `the_deep_walk_verdict`,
and `package/git-policy/cli/src/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_beneath_directory_chain_tests.rs` in both of its controls,
which then swept the walk under that limit.
`package/starting-and-watching-programs/core-rust/src/holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/child_awaited_through_a_pidfd_descriptor_limit_tests.rs` had the same shape and was mended first.

## Verification

### The harness this repository keeps

`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/descriptor_limit_child_test_support_tests.rs`
holds the control.
It runs in a child of its own process (`issue 6492`),
opens a batch of `/dev/null` descriptors,
closes the lowest of them so the kept ones are numbered above the limit it sets,
and then measures both arms:

- the arm that sets the limit from `open_descriptors() + ROOM` alone,
  whose opens are counted until `EMFILE`;
- the arm that sets the same limit and calls `leave_free(ROOM)`,
  whose opens are counted the same way.

It derives every figure it asserts from the table it made,
and its constants say why the batch is shaped that way:
`KEPT_ABOVE_THE_LIMIT = ROOM + 1`,
and `HOLES = KEPT_ABOVE_THE_LIMIT + ROOM`.

```sh
# package/disposable-test-folders/core-rust: the control alone
mise run //package/disposable-test-folders/core-rust:test -- a_sparse_table_leaves_more_than_the_room_a_limit_names_until_leave_free_fills_the_gaps
```

### Patterns that fail

- A limit set from the count alone on a table with gaps:
  red,
  `left: 7` against `right: 3` for `ROOM = 3`
  (the round's log is `red-first-control-without-leave-free.log`).

### Patterns that work

- The same limit paired with `leave_free(ROOM)`:
  green,
  the control passes and prints nothing
  (the round's log is `green-control-with-leave-free.log`).
- The same control on a machine whose test process inherited no gaps:
  green,
  because both arms then leave exactly `ROOM` and there is nothing to fill.

### A whole test binary under a table of that shape

A small launcher opens 104 descriptors on `/dev/null`,
closes the lowest 36,
and marks the rest inheritable before it executes a program,
so the program and every child it starts hold 68 descriptors numbered up to `baseline + 103`.
Measured on the rented machine this round used,
four execs deep,
which is the depth of that machine's own chain:
the build tool,
its runner,
the test binary,
and the child that binary starts.
That process held 72 descriptors numbered 0 to 106,
with the numbers 4 to 38 free.
The round ran the two descriptor-room modules of `package/git-policy/cli` behind the launcher and without it,
and their 25 controls passed in both runs.

## Verified workarounds

- **Pair every limit with `leave_free(room)`.**
  `leave_free` opens until `EMFILE`,
  which fills every gap below the limit,
  then gives `room` of them back and probes that the next open is refused.
  It therefore makes the room exactly `room`,
  whatever the table held before it,
  and it reports a limit set from a stale count at the point that limit was set.
  Its tradeoff:
  the descriptors it holds stay open for as long as the step runs,
  so a step that needs more room than the fill leaves must be given a larger `room`.
- **Drop the held descriptors before `restore_limit`.**
  `restore_limit` only raises the soft limit back,
  so a control that restored it while still holding the fill's descriptors would keep them across the restore.
  The sites this round mended drop them first.
- **Set the limit from the highest descriptor number instead of the count.**
  `highest + 1 + room` is also exact and needs no fill.
  The cost is a second helper that reads `/proc/self/fd` for the highest number,
  and it proves nothing about the room it set,
  where `leave_free` refuses an `EMFILE` that did not come from the limit.

## What does not work

- **Counting only the open descriptors on a table with gaps.**
  It is what this doc is about:
  the count says nothing about the numbers.
- **Relying on the child test process starting with a full table.**
  The child keeps every descriptor the test binary holds without `FD_CLOEXEC`,
  and the binary gets its own table from whatever started it,
  which on an editor's terminal is sparse.

## Upstream filing decision

Nothing to file.
The behaviour is the kernel's documented contract and not a defect:
`getrlimit(2)` states that the limit bounds a file descriptor number,
and `open(2)` states that an open takes the lowest free number.
The `getrlimit(2)` and `open(2)` quotations are the whole record a reader needs,
and the mending is this repository's own call at its own boundary.
