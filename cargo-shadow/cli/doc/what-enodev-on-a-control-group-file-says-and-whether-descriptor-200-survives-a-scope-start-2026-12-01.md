# `ENODEV` on a control-group file, and descriptor 200 through a scope start

Unapproved and non-final.
The owner declares completion.

Written on 2026-12-01 by one Pi run,
on branch
`docs/cargo-shadow-cli-issue-6847-what-enodev-on-a-control-group-file-says-and-whether-older-managers-keep-the-marks-descriptor-read-and-measured`,
from `main` at `62236615ed`,
which holds `monochromatic-cargo-shadow` `0.1.5-alpha.30`.
What it answers is issue 6847:
two things this tool relies on that no read had checked.

Every sentence about what code does here is either a reading of a source file,
named by path and line,
or a measurement made on a rented machine,
named by kernel,
manager and image.
No sentence rests on memory.

## What the tool relies on, file by file

### `src/control_group.rs`

- `members()` reads `<scope>/cgroup.procs` (`:503`),
  and answers an empty list for `ENOENT` and for `ENODEV` (`:510-516`).
  So a group the kernel has taken apart has no members,
  and the stop's second signal pass lists nothing to signal.
- `launcher()` builds the one command that starts a run in a scope (`:421-513`),
  and puts the marker program in front of the program when the start made a channel for it (`:476-487`).
- `populated_at` (`control_group.rs` re-exports it from
  `src/control_group_stop.rs:797`) opens `cgroup.events` afresh and reads the `populated` line.

### `src/control_group_stop.rs`

- `stop_reading` (`:473`) proves emptiness two ways (`:526-552`):
  the kernel's `populated 0` line read through an `cgroup.events` descriptor opened once,
  and,
  when that file or `cgroup.kill` answers `ENOENT`,
  an absence the process's own cgroup view confirms (`absence_is_verified`).
- `populated_through` (`:776-786`) re-reads that held descriptor from offset 0
  and answers "not populated" when the read answers `ENODEV` (`:780-782`).
  The read is of a descriptor opened before the removal,
  so `ENODEV` here is the kernel deactivating the file under a live descriptor,
  which is exactly the distinction `fs/kernfs/file.c` draws (`fs/kernfs/file.c` at `v7.3.5`,
  `:166-167` for the read of an open file,
  `:612-613` for the open).

### `src/control_group_retire.rs`

- `emptiness_now` (`:294`) reads `populated` (fresh open) first,
  and only then `pids.peak`.
- A read that answers `ENODEV` is `Emptiness::Drain` (`:554-573`),
  and `Drain` returns no warning and asks the manager nothing (`:787`).
- The doc of `Drain` (`:162-172`),
  and of `the_absence_is_the_scope_going_away` (`:447-478`),
  states the assumption this page was written to check:
  the kernel removes a group only after its last task left it,
  citing `kernel/cgroup/cgroup.c:6333` at `v7.3.5`
  (this tree's citation numbers;
  the same statement is at `:6331-6334` of the file as published at that tag).
- `is_the_group_being_gone` (`:394`) accepts `ENOENT` and `ENODEV`.
  `ENOENT` is read as a collection only when the group's directory is gone as well (`the_group_s_directory_is_gone`,
  `:253-276`);
  `ENODEV` is not asked for the directory,
  because a group being removed is measurably still there.

### `src/scope_start_mark.rs` and `src/bounded_run_start.rs`

- a pipe is made (`a_channel`,
  `scope_start_mark.rs:310`) and its write end is moved to the lowest free descriptor at or above 200
  (`THE_MARKERS_FIRST_DESCRIPTOR_NUMBER`,
  `:172`),
  still close-on-exec.
- `bounded_run_start.rs:437` makes the channel;
  `:446-467` clears the close-on-exec flag in the child between fork and exec,
  so exactly the launcher inherits it.
- the launcher's line is `/bin/sh -c 'printf x 1>&200 || exit 1; exec 200>&-; exec "$@"' sh <program> <args>`
  (`the_marker_script`,
  `scope_start_mark.rs:353` and `:363`),
  with `THE_MARKERS_PROGRAM = "/bin/sh"` (`:133`).
- `the_verdict` (`:278-288`) reads one byte:
  a byte is `Ran`,
  an empty channel is `DidNotRun`,
  anything else is `Unknown`.
- the whole second-run rule rests on that verdict
  (`src/bounded_run_fallback.rs:219-239`):
  only `DidNotRun` may run the command again.

The two questions of issue 6847 are therefore:

1. Does `ENODEV` on a control-group file mean the group holds no task,
   on the kernels this tool meets?
2. Does every manager from 244 on keep descriptor 200 open into the marker,
   and what does the marker's line do where it does not?

## What the kernel says, at `v7.3.5`

Read from the kernel's own repository through `gh`
(`repos/gregkh/linux`,
tag `v7.3.5`,
commit `753f54c32085b30df045344d0bae91433864dd96`);
the files read are `fs/kernfs/file.c`,
`fs/kernfs/dir.c` and `kernel/cgroup/cgroup.c`.

### How a read of a kernfs file answers `ENODEV`

- `fs/kernfs/dir.c:32-36`:
  a node is active while `atomic_read(&kn->active) >= 0`.
- `fs/kernfs/dir.c:462-473`:
  `kernfs_get_active` takes a reference with `atomic_inc_unless_negative(&kn->active)`,
  so it fails once the counter has gone negative.
- `fs/kernfs/dir.c:1557-1565` (`__kernfs_remove`):
  every node of the removed subtree is marked `KERNFS_REMOVING`,
  and has `KN_DEACTIVATED_BIAS` added to its `active` counter.
  That is the deactivation.
- `fs/kernfs/file.c:156-167` (`kernfs_seq_start`):
  a read of an already open file whose node is no longer active answers `ERR_PTR(-ENODEV)`,
  which the read iterator turns into `-ENODEV` (`:245-255`).
- `fs/kernfs/file.c:603-613` (`kernfs_fop_open`):
  an open of a node that is no longer active answers `-ENODEV`.
- `fs/kernfs/file.c:304-341`:
  a write answers `-ENODEV` the same way.
- `fs/kernfs/dir.c:786-796`:
  a name lookup refuses a node that `__kernfs_active` says is not active,
  so a fresh open after the node left the name's tree answers `ENOENT` instead.

So `ENODEV` says one thing and only one thing:
the file's node has been deactivated,
which for a cgroup's own files means the group is being removed or one of its controllers is being torn down.
`ENOENT` says something else:
no such name,
either because the group's directory is gone or because the file was never there.

### What removing a group requires of its tasks

- `kernel/cgroup/cgroup.c:6397-6405` (`cgroup_rmdir`) takes the group with `cgroup_kn_lock_live`,
  which answers `NULL` for a group that is already dead
  (`:1697-1726`,
  `:1721-1725`),
  and then calls `cgroup_destroy_locked`.
- `kernel/cgroup/cgroup.c:6319-6362` (`cgroup_destroy_locked`):
  - `:6329-6334` walks the group's tasks,
    and answers `-EBUSY` if one is there;
  - `:6342` answers `-EBUSY` if an online child is there;
  - `:6351` clears `CSS_ONLINE`;
  - `:6361` clears the group's files (`css_clear_dir`),
    which is where the base files (`cgroup.events`,
    `cgroup.procs`,
    `cgroup.stat`) are removed from the name's tree;
  - `:6362` removes the directory's node (`kernfs_remove`),
    which deactivates every remaining node of the subtree.
- `kernel/cgroup/cgroup.c:5481-5492` (`__cgroup_procs_write`,
  the write into a group's `cgroup.procs`):
  the destination is taken with `cgroup_kn_lock_live` and answers `-ENODEV` for a dead group.
  So once destruction has begun,
  no task can be written into the group,
  and the task check made at `:6329` cannot be undone afterwards.

That is the whole of the assumption:
the files of a group go away only on the destruction path,
and the destruction path refuses to start while a task is in the group,
and refuses a later attach after it has started.

### The one other way a controller's own file goes away

`pids.peak` and `pids.current` are controller files,
not base files,
and there is a second path that removes them:
`kernel/cgroup/cgroup.c:3491-3519` (`cgroup_apply_control_disable`) takes a controller's
files away for a controller whose enable mask was cleared in a subtree:
it calls `kill_css_sync` at `:3509`,
whose `css_clear_dir(css)` is at `:6238`,
and it calls `css_clear_dir(css)` itself at `:3513` for a css that is merely hidden.
Neither asks whether the group is populated.
`cgroup_subtree_control_write` refuses a disable only where a live child still
has the controller enabled (`:3673-3679`);
it has no task check.
So a controller's own file can be taken away from a group that still holds a task,
and it is taken away by the same deactivation that makes a read answer `ENODEV`.

This does not weaken the reading of `cgroup.events`:
its file is created and cleared by the group's own css
(`css_is_self`,
`:1752-1775`),
`cgroup_apply_control_disable` walks subsystems only,
with `for_each_subsys` at `:3499`,
so it never reaches the group's own css,
and the one call that clears that css is `css_clear_dir(&cgrp->self)` at `:6361`,
on the destruction path.

## What a group's files answer while it is removed, measured

Five rented machines,
one at a time,
all deleted by this run:

- AlmaLinux 8.10,
  kernel `4.18.0-553.148.1.el8_10.x86_64`,
  systemd 239 (`239-82.el8_10.17`),
  cgroup v1 (`tmpfs` on `/sys/fs/cgroup`,
  no `0::` line in `/proc/self/cgroup`),
  `/bin/sh` is bash;
- Ubuntu 24.04.4 LTS,
  kernel `6.8.0-136-generic`,
  systemd 255 (`255.4-1ubuntu8.16`),
  cgroup v2,
  `/bin/sh` is dash;
- Fedora Linux 44 (Cloud Edition),
  kernel `7.1.5-201.fc44.x86_64`,
  systemd 259 (`259.8-1.fc44`),
  cgroup v2,
  `/bin/sh` is bash;
- Ubuntu 26.04 LTS,
  kernel `7.0.0-28-generic`,
  systemd 259 (`259.5-0ubuntu3`),
  cgroup v2,
  `/bin/sh` is dash;
- a second Ubuntu 24.04.4 machine (`6.8.0-136-generic`,
  systemd 255) for the refined probe.

The probe is a real invocation,
run inside `systemd-run --user --scope --property=Delegate=yes`,
reading a real delegated scope's own files.
It moves its own process into a child group first,
so the scope's subtree may enable the pids controller
(the kernel refuses `subtree_control` on a group that holds a task,
`kernel/cgroup/cgroup.c:3607-3609`),
and then it makes groups below that scope and reads them.

### A group with a live task

On the second Ubuntu 24.04 machine (kernel `6.8.0-136-generic`):

- the group read `populated 0`,
  `pids.current 0`,
  `pids.peak 0` before the task was written into its `cgroup.procs`;
- the write into `cgroup.procs` answered ok,
  and the group then read `populated 1`,
  `pids.current 1`,
  `pids.peak 1`;
- 200 rounds,
  with a 10 ms sleep between rounds:
  each round read `cgroup.events`,
  `cgroup.procs`,
  `cgroup.stat`,
  `pids.current` and `pids.peak` with a fresh open,
  then asked `rmdir`.
  That is 1,000 file reads.
  Every one answered ok.
  The `cgroup.events` read said `populated 1` in 200 of 200 rounds.
  `rmdir` answered `EBUSY` in 200 of 200 rounds;
- the task was then ended:
  `cgroup.events` read `populated 0`,
  `rmdir` answered ok,
  and all five files then answered `ENOENT`.

So a file of a group with a live task never answered `ENODEV`:
not once in 1,000 reads,
and the group refused to be removed in all 200 rounds.

The same arm on the first-form probe,
on Ubuntu 24.04.4 and on Fedora 44,
read `cgroup.events`,
`cgroup.procs` and `cgroup.stat` fresh 200 times each with a task in the group,
every read ok and the events line `populated 1`,
and `rmdir` answered `EBUSY` 200 times out of 200 on both kernels.
In that form the group had no `pids.current` or `pids.peak` at all
(`ENOENT` 200 times each),
because the scope's subtree had not enabled the pids controller for the child group.
That is the state the README names for a group whose parent does not enable the pids controller.

### An empty group removed under a held descriptor

Ubuntu 24.04.4,
kernel `6.8.0-136-generic`,
60 rounds;
Fedora 44,
kernel `7.1.5-201.fc44.x86_64`,
60 rounds:

- `cgroup.events` was opened,
  and read ok,
  before the removal (60 of 60);
- `rmdir` answered ok (60 of 60);
- a read through the held descriptor then answered `ENODEV` (60 of 60);
- a fresh open of the same name answered `ENOENT` (60 of 60);
- the directory was gone after the removal (60 of 60).

So a fresh open never meets `ENODEV`,
and a held descriptor always does.

### Fresh opens raced against removals

Ubuntu 24.04.4,
kernel `6.8.0-136-generic`,
three runs of 300 removal rounds each
(the counts are of the reads,
which run as fast as the loop can go):

- run one:
  22 ok,
  331 `ENOENT`,
  114 `ENODEV`;
  of the 114 `ENODEV` readings the directory was still there in 0;
- run two:
  11 ok,
  228 `ENOENT`,
  48 `ENODEV`,
  and 0 with the directory there;
- run three,
  on the second machine:
  32 ok,
  226 `ENOENT`,
  71 `ENODEV`,
  and 20 of the 71 `ENODEV` readings found the directory still there.

Fedora 44,
kernel `7.1.5-201.fc44.x86_64`,
two runs:
11 ok,
326 `ENOENT`,
43 `ENODEV`,
0 with the directory there;
and,
on the first-form probe,
the same shape with 214 and then 22 ok.

So `ENODEV` on a fresh open of `cgroup.events` happens in the removal race,
and whether the directory is still there right afterwards is a coin toss:
0 to 20 of 43 to 114 readings.
That is why the crate does not ask the directory for `ENODEV`
(`src/control_group_retire.rs:253-276`,
`:572-573`),
and the reading of the kernel's own code
(`cgroup_destroy_locked` clears the files at `:6361` and removes the directory's
node at `:6362`) is that the files go first.

### A controller disabled under a live task

Ubuntu 24.04.4,
kernel `6.8.0-136-generic`,
the second machine:

- a group `leaf` under `mid` held one live task:
  `populated 1`,
  `pids.current 1`,
  `pids.peak 1`,
  and `pids.peak` was also held open;
- `-pids` written into `mid/cgroup.subtree_control` answered ok
  while that task lived;
- then `leaf` read `populated 1` and `cgroup.procs` still named the task,
  the directory was still there,
  and the task was still alive;
- `pids.current` and `pids.peak` read with a fresh open answered `ENOENT`;
- `pids.peak` read through the descriptor held from before answered `ENODEV`.

So `ENODEV` on a controller's own file can be read while a task of that group lives,
and it is the only state found in which that happens.

### What the readings say about the crate's reading

- `cgroup.events`,
  which the crate's emptiness check reads
  (`populated_at`,
  and the held descriptor of `populated_through`),
  is deactivated only by the destruction path,
  which cannot run while a task is in the group and cannot be given one afterwards
  (`kernel/cgroup/cgroup.c:5481-5492`).
  So `ENODEV` there means the group held no task when its destruction started,
  and no task can have entered it since.
  The crate's reading holds,
  measured on kernels `6.8.0-136` and `7.1.5-201`,
  and in the kernel's code at `v7.3.5`.
- `cgroup.procs`,
  which `members()` reads,
  is a base file for the same reason,
  and the readings agree.
- `pids.peak` is a controller file,
  and `ENODEV` on it can also mean the controller was disabled in an ancestor while the group holds a task.
  The crate reaches that read only after `populated 0` was read from `cgroup.events` (`emptiness_now`,
  `src/control_group_retire.rs:294`,
  with the peak read at `:357`),
  and it reads the file with a fresh open each time (`pids_peak_at`),
  which in that state answers `ENOENT` rather than `ENODEV`
  (`the_group_s_directory_is_gone` then answers false,
  so the answer is `EmptiedWithoutAProcess`,
  which asks the manager once:
  the safe side).
  The one state where the crate can see `ENODEV` on `pids.peak` is therefore the removal itself,
  which is what its doc says.
  The doc's sentence that "the kernel has taken the group's own files away" is true of the state the crate can see,
  and false of the controller-disable state,
  where a person could see the same error by hand.

## What a scope start does with descriptor 200

### The managers measured, and the marker's line

The exact line the crate builds was run against each manager,
with descriptor 200 opened by the calling shell (bash) and `systemd-run --user --scope` asked for
a scope containing `/bin/sh -c '<the line>' sh /bin/sh -c 'echo MARKER_RAN; cat /proc/self/cgroup'`.
The program the line is given is `/bin/sh`,
the crate's own choice
(`THE_MARKERS_PROGRAM`).

- AlmaLinux 8.10,
  systemd 239:
  `/bin/sh` is bash;
  the command ran (`MARKER_RAN`),
  the mark file held one byte `x`,
  the command's status was 0,
  and the command's cgroup was the scope's
  (`/user.slice/.../run-r7fdd027d91644e9389cb3c9196525b1f.scope`).
- Ubuntu 24.04.4,
  systemd 255:
  `/bin/sh` is dash;
  no `MARKER_RAN`,
  the mark file held 0 bytes,
  the status was 2,
  and the shell wrote `sh: 1: Syntax error: Bad fd number`.
  The same line given `/bin/bash` instead ran the command,
  wrote one byte `x`,
  and answered 0.
- Fedora Linux 44,
  systemd 259:
  `/bin/sh` is bash;
  the command ran,
  one byte `x`,
  status 0,
  and the cgroup was the scope's
  (`/user.slice/.../app.slice/run-p1383-i629.scope`).
- Ubuntu 26.04,
  systemd 259:
  `/bin/sh` is dash;
  the same failure as Ubuntu 24.04.4 (status 2,
  0 bytes,
  `sh: 1: Syntax error: Bad fd number`),
  and the same line given `/bin/bash` ran the command,
  wrote one byte `x`,
  and answered 0.

So no manager measured,
from 239 to 259,
closes descriptor 200:
on every one of them a bash given that line wrote its byte on it.
Every failure found is the shell's grammar,
not the manager's descriptor table.

### The crate's own start, on a binary built on the machine

The binary was built on the AlmaLinux 8 machine
(`cargo build`,
rustc 1.100.1,
after `dnf install gcc`),
and the same binary was run on each machine,
placed on `PATH` as `cargo` with a stand-in `cargo` beside it that is the real cargo the shadow finds.
The stand-in records the control groups it runs in,
which is what shows the crate's own scope was the containment.

- Fedora Linux 44,
  systemd 259:
  the install step's bounded call
  (`cargo update --workspace --locked --offline`) ran inside `cargo-shadow-a5f4a0b3da1fd38c87310582fc6ddb30.scope`,
  the scope the crate's own launcher made,
  and its status was 0.
  Descriptor 200 reached the marker through `systemd-run --user --scope`,
  the byte arrived,
  and the command's own status was the run's answer.
- Ubuntu 24.04.4,
  systemd 255,
  and Ubuntu 26.04,
  systemd 259:
  the crate's scoped call failed with `sh: 1: Syntax error: Bad fd number` and status 2,
  the shadow reported "the install step did not complete",
  and the user's own cargo was run with `--locked` outside any scope.
- AlmaLinux 8.10,
  systemd 239:
  the crate takes its weaker path here and makes no scope at all,
  because `/sys/fs/cgroup` is not a cgroup v2 mount on that kernel,
  and the sentence the run printed is `no delegated control group (/sys/fs/cgroup is not a cgroup v2 mount)`.
  So the crate's own start has no scope to mark on that machine,
  and the marker was measured there with the exact line through a real `systemd-run --user --scope`,
  which is the first entry of the list above.

## A manager that closes descriptor 200: measured on none of the three versions

No manager measured closes it,
so there is nothing to mend for a version that does.
What was found instead is a fault of the same line,
on a shell rather than on a manager,
and it is the more serious of the two.

## The mark's line is not a portable shell line

`printf x 1>&200` is a redirection to a descriptor above 9,
and the shell the crate picks is `/bin/sh`.
bash accepts it;
dash does not,
and answers `Bad fd number` and exits 2 before the byte is written.

Measured on two of the provider's current images
(Ubuntu 24.04.4 with systemd 255 and Ubuntu 26.04 with systemd 259,
both with `/bin/sh` a link to dash):

- the marker's line fails with status 2 and writes no byte;
- the channel therefore ends with no byte,
  which the crate's own reading calls `DidNotRun` (`scope_start_mark.rs:278-288`);
- the crate's bounded call returns that failing status and its text,
  and the shadow prints `the install step did not complete` and adds `--locked`
  (`src/shim.rs:344-350`),
  so a lockfile the install step would have updated is never updated on those machines;
- a command whose own text is a refused-deadline sentence is not the case here,
  so no re-run happens and no process group is used in its place;
  the user's own cargo command does still run,
  outside any scope.

What the tool does there,
in one sentence:
on a host whose `/bin/sh` is dash,
every bounded call this tool makes fails
before its program starts,
and the tool reports the shell's `Bad fd number`
as the install step's failure.
A run of `cargo-shadow` on such a host cannot update a stale `Cargo.lock`.

This is filed as issue 6849,
because this round changes no code of the crate:
the repair has to choose how the byte is written
(a lower descriptor number,
a helper program that takes the number as an argument,
or a shell whose grammar is known),
and that is a design change,
not a wording one.

## What the README now says

The README's two passages on these subjects were corrected to what was read and measured here:

- the passage on the retire step's reading of `ENODEV`
  (`README.md`,
  the `Limits` bullet that begins "Only a group that never held a process is the leftover this step exists for")
  now names the kernel's files and lines at `v7.3.5`,
  the two kernels the state was measured on,
  and the one state in which a controller's own file answers `ENODEV` while a task lives;
- the passage on the start's mark now says which managers were measured
  (239,
  255 and 259),
  that no manager closed the descriptor,
  and that the line fails on dash.

## What was not verified

- No manager older than 239 was measured:
  the provider's current images offer 239 as the oldest,
  and 244 is named by the README only as the version where `RuntimeMaxSec=` arrived.
- The kernel's code was read at `v7.3.5` and the state was measured on kernels `6.8.0-136` and `7.1.5-201`,
  not on `v7.3.5` itself:
  no machine of the provider runs that release.
- The controller-disable state (`-pids` under a live task) was measured on Ubuntu 24.04.4 only.
- Whether the crate's own scope can ever meet the controller-disable state was not measured:
  a person disabling a controller on the slice that holds a running scope is outside the contract's model of other processes.
- The install step's behaviour on dash was measured with a stand-in cargo,
  because the machines' own registries and caches are not this repository's.
  What the stand-in showed is the status and the text the crate reports,
  which is what a real cargo would receive.
- The paths of the start that cannot be staged from outside (`Unknown`,
  a channel that cannot be made) were not measured on any machine;
  they are read only.

## What changed in this round

No line of the crate's code changed.
This page was added,
the README's two passages were corrected,
and one issue was filed for the dash fault.

## The descriptor moved, 2026-12-02

Recorded 2026-12-02T02:45:00Z,
by the round of issue 6849.

The fault this page filed as issue 6849 is repaired in the branch
`fix/cargo-shadow-cli-issue-6849-the-scope-starts-mark-is-written-whatever-shell-bin-sh-is-and-a-control-holds-it-under-dash`,
whose commits are `51f0b020f3` (the two controls,
red),
`00c5afcdbe` (the mend,
and the controls green),
`b49c9f1d88` (one clause per line) and `1f94fbee22` (one control for each way a mark cannot be written).
The coordinating session makes the merge that carries it after that run ends,
so this page names the branch and not a merge commit,
and it is corrected by whichever session merges it.

What changed:
the mark is written on descriptor 9 rather than 200,
because a POSIX shell names a descriptor in a redirection with one digit and dash refuses the rest,
and `a_channel` answers a start with no mark when the descriptor it gets is not the number the line names.
The read of the kernel's `ENODEV` on a control-group file,
which is the other half of this page,
is untouched.

What this page's own readings still say,
and what the mend relies on:
the four managers measured here (systemd 239,
255 and 259 twice) each kept the calling shell's inherited descriptor open into the marker,
so what the manager does with a decorated descriptor is not what failed.

The mend's own record,
with the reproduction and the two machines,
is `doc/the-scope-starts-mark-and-the-descriptor-a-posix-shell-can-name-2026-12-01.md`.
