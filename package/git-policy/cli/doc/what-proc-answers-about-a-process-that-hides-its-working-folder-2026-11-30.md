# What `/proc` answers about a process that hides its working folder, measured 2026-11-30

Status:
written by an agent round for issue 6321,
unapproved and non-final.
The owner settles what the wrapper does with what it says.
A later round added the section measured 2026-12-01 that names the two tables,
for issue 6824,
and it is unapproved and non-final in the same way.

This record holds what each file of `/proc/<pid>` answers for a process this account may not look into,
in the shapes the wrapper's own reading meets,
so the rule in `src/native/worktree/worktree_process_inside.rs` and
`src/native/worktree/worktree_process_mount_namespace.rs` rests on a measurement and not on `/proc`'s reputation.

## How it was measured

One Python process of this account started every process this record describes,
read each of them,
and ended each one,
on a CachyOS host whose kernel has Yama at `ptrace_scope` 1.
`PR_SET_DUMPABLE` is reset by `execve`,
so a child became non-dumpable by calling `prctl(PR_SET_DUMPABLE, 0, 0, 0, 0)` itself after its start,
which is what `kscreenlocker_greet` does
(the KDE commit `88a497e4c6b7` "Disable ptrace for kcheckpass and the greeter",
and the same call in the crate's own
`binary/binary_killed_holder_lock_tests.rs::a_non_dumpable_writer_holds_the_lock_for_the_control`).
Every read was also taken from a second process of the account,
a sibling unrelated to the child,
and it was refused the same reads,
so a refusal below is the target's own state and not the reader's relation to it.

The shapes were:
a process standing in the worktree (dumpable and hidden),
one standing elsewhere (dumpable and hidden),
one that started outside and changed into the worktree before hiding,
one in a mount and user namespace of its own (dumpable and hidden),
one behind a `chroot` (dumpable and hidden),
and one whose working folder was deleted while it stood in it (dumpable and hidden).

The crate's own controls re-measure the parts the rule rests on:
`worktree::worktree_process_inside::tests::a_real_hidden_process_answers_every_read_and_keeps_the_worktree_with_its_program_named`
starts a non-dumpable child of the test binary and reads its own entry,
and `worktree::worktree_process_mount_namespace::tests::a_real_process_in_another_mount_namespace_is_outside`
starts a real mount namespace and compares the two tables.
Note added in place 2026-12-01T18:12:21-05:00,
because the name above is not the control's name now:
`a36690771e` (2026-12-01T13:10:29-05:00) renamed it to `a_real_process_in_a_copied_mount_namespace_is_not_outside`,
and where the name above answers that such a process is outside,
the control now answers that it is not,
because the namespace its child makes is a copy of this command's,
which is the reading under `What the two tables name, measured 2026-12-01 (issue 6824)`.

## What a non-dumpable process answers

Each line below held in every hidden shape this round measured:
the hidden process in the worktree,
the hidden process elsewhere,
the hidden one that changed into the worktree,
the hidden one in a namespace of its own,
the hidden one behind a `chroot`,
and the hidden one whose folder was deleted.

Refused with `EACCES`,
for every hidden shape:

- `cwd`,
  the working folder the whole rule is about.
- `root`,
  so a process behind a root of its own cannot be told apart from one standing here.
- `exe`,
  so the program's path is not readable,
  only its name.
- `fd` and `fdinfo`,
  so the files it holds open cannot be seen,
  which is what the crate met before with a password manager at login.
- `ns/mnt`,
  `ns/pid`,
  `ns/user`,
  `ns/net`,
  `ns/uts`,
  `ns/ipc`,
  `ns/cgroup`,
  `ns/time` and `ns/pid_for_children`,
  so the namespace a process stands in is not readable as a link either.
- `maps`,
  `smaps`,
  `smaps_rollup`,
  `io`,
  `pagemap`,
  `personality`,
  `stack` and `syscall`.
- `stat` of the paths `cwd`,
  `root`,
  `exe` and `ns/mnt`,
  which follows the link and is refused like the link itself.
  `lstat` of `ns/mnt` is answered with the inode of the link,
  which says nothing about the namespace behind it.

Answered,
for every hidden shape:

- `mountinfo` and `mounts`,
  the mount table of the process's own namespace,
  which is the only answer left that is about where it stands.
  Behind a `chroot` whose root holds no mount of its own it is an empty file,
  which the rule reads as nothing proved.
- `stat` and `statm`,
  its state and its start time.
- `status`,
  its name,
  its state,
  its identifiers and its capabilities.
- `comm`,
  the kernel's name for the program,
  at most 16 bytes and never its arguments.
- `cmdline`,
  the words it was started with,
  which name folders a person typed.
- `sched`,
  `schedstat`,
  `wchan`,
  `timers`,
  `cgroup`,
  `uid_map`,
  `gid_map`,
  `oom_score`,
  `oom_score_adj` and `loginuid`.
- `timerslack_ns` only inside a user namespace the process owns,
  and `EPERM` outside one.

## What the mount table says, and what it cannot

`proc_pid_mountinfo(5)` gives a mount's number as "a unique ID for the mount (may be reused after `umount(2)`)".
Two mounts that stand at once therefore never share a number,
so two processes whose tables share no number stand in different mount namespaces.
Two mount namespaces are not by themselves two folders at one path,
which the reading of 2026-12-01 below records.
Measured:
a process in a mount namespace of its own (`unshare --user --map-root-user --mount --propagation private`)
shows the same file systems under numbers none of this command's table holds,
and a process that never unshares shows this command's numbers.

That is the one fact this rule lets a removal go on past a hidden process on:
a mount of another filesystem,
or of another root within it,
at the worktree's path.

### What the two tables name, measured 2026-12-01 (issue 6824)

A namespace copied from this command's holds every one of the command's mounts under a number of its own,
so the two tables share no number while the folder at the worktree's path is this worktree.
The rule therefore reads,
where no number is shared,
the mount that covers the worktree's path in each table:
the device that mount is on,
which is field 3 and is written `major:minor`,
and the root within that filesystem,
which is field 4.
Only a different device or a different root puts the process outside.
One rented `c3-16-flex` machine,
Ubuntu 24.04.4,
kernel `6.8.0-136-generic`,
running as the machine's own account (`ubuntu`),
with a worktree on a file-backed ZFS pool and one on a file-backed btrfs image's subvolume,
each beside a child that made a copy of the command's namespace,
became non-dumpable and parked in the worktree:

- on the pool,
  the command's table covers the worktree with mount `121` (`0:43`,
  root `/`) and the copy's with mount `383`
  (`0:43`,
  root `/`):
  the same device and the same root,
  and the two tables share no mount number;
- on the subvolume,
  mount `345` (`0:49`,
  root `/`) and mount `384` (`0:49`,
  root `/`),
  again with no shared number;
- a child that mounted a tmpfs over the worktree's parent in its copy covers the path with `0:52` there,
  which is a different device:
  that is the shape the rule answers "outside" on.

Two things that machine also measured about who can read such a process:
a child that made its own user namespace (`unshare --user --map-root-user --mount`) and then became non-dumpable
still answers `cwd`,
`root`,
`exe` and `ns/mnt` to its own account,
because that account owns the namespace it made,
while `fd`,
`status` and `mountinfo` are refused;
the same child under a second,
nested user namespace answers none of those reads.
So the fixture a control of the sweep can start is the one outside a user namespace the account owns,
and the control of the rule itself starts a copy of the mounts and reads the tables,
which is the fact it is about.

What it cannot say is anything about a hidden process in this command's own namespace,
which is where every desktop program that hides its folder stands
(measured the same day,
the five such processes of this account on this host:
`systemd --user`,
`(sd-pam)`,
`kwin_wayland`,
`polkit-kde-authentication-agent-1` and `keepassxc`).
The screen locker of 2026-11-20 is one of those,
so it keeps the worktree still,
and the miss the module doc leaves open stays open.

A `chroot` is not a mount,
so a process behind a root of its own shows a table of the mounts inside that root,
which measured as an empty file for a root with no mount of its own:
the rule reads an empty table as nothing proved and keeps the worktree,
which is a safe answer and not a proof that the process is outside
(`proc_pid_mountinfo(5)`:
"mounts that lie outside the process's root directory are not shown in mountinfo").

## The cost

The added reading is one pair of mount tables per process that would otherwise keep the worktree,
and one `comm` read for that process.
Measured in one round,
both arms alternating in one binary,
fifteen readings of each arm per worktree age,
on a host table of 1,434 processes and 41 mounts:

- a worktree a minute old,
  at which the age rule answers every hidden process before the mount table is read:
  the scan as it stands took 42.4 ms at the median and the scan with the reading 40.2 ms,
  a ratio of 0.95,
  inside the arms' own spread (37.4 ms to 52.3 ms).
- a worktree made this instant,
  at which every hidden process reaches the reading:
  the scan as it stands took 39.5 ms at the median and the scan with the reading 40.3 ms,
  a ratio of 1.02,
  inside the arms' own spread (37.4 ms to 49.1 ms).
- one pair of mount tables read and compared costs 0.33 ms at the median
  (0.33 ms to 1.83 ms over fifteen readings).

So the reading costs a share of one scan smaller than the spread between two scans of the same code.

## Where each reading lives

- The rule and the words:
  `src/native/worktree/worktree_process_inside.rs`.
- The mount table comparison:
  `src/native/worktree/worktree_process_mount_namespace.rs`,
  which reads the tables through `foundation/plain_file.rs`,
  parses them with `subvolume/fs_mount_options.rs::parse_mount_table`,
  finds the mount covering a path with `mount_holding`,
  and reads that mount's device from the same bytes.
- The record of the rule:
  `doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md`,
  the amendments measured 2026-11-30 and measured 2026-12-01.
