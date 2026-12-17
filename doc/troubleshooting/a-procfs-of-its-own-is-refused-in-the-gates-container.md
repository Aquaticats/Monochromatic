# A procfs of its own is refused inside the git wrapper's gate container, on podman 6.2.1 and kernel 7.3.6-3-cachyos, when the container's /proc carries podman's overmounts

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/testing/a_task_of_a_number_the_control_asks_for.rs` left the tree on 2026-12-08 in `0438c730a8`.
`package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end_tests.rs` is now `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/blocker_end_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `f6244fb0e1`.

## Symptom

The gate on `main` at `9d32bf07f7` (2026-11-29) failed one test of 12,983:
the forced act's pin control,
which wants a PID namespace with a `/proc` of its own
(`package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end_tests.rs`),
with this line:

```text
unshare: mount /proc failed: Operation not permitted
```

The same control passes on the host.
Any request for a full procfs in the gate's container answers one of two ways,
and both are the kernel's refusal of the same mount:

```text
== a full procfs, the way unshare --mount-proc asks for one
unshare: mount /proc failed: Operation not permitted
mount-proc exit=1
== a full procfs at a directory of the process own
mount: /home/tester/proc: fsmount() failed: VFS: Mount too revealing.
       dmesg(1) may have more information after failed mount system call.
proc exit=32
```

`strace` names the call and its answer,
so the refusal is the kernel's and not the tool's:

```text
31    mount("proc", "/proc", "proc", MS_NOSUID|MS_NODEV|MS_NOEXEC, NULL) = -1 EPERM (Operation not permitted)
```

## Root cause

Two facts of this kernel and this container meet.

### The kernel restricts a procfs mount in a user namespace

The kernel's own header names the rule on the file system type
(`/usr/src/linux-cachyos/include/linux/fs.h:2301`):

```c
#define FS_USERNS_MOUNT_RESTRICTED 512	/* Restrict mount in userns if not already visible */
```

The running kernel's own build carries the check that answers for that flag:
the symbol `mount_too_revealing` is in `/usr/src/linux-cachyos/System.map`,
and `/usr/src/linux-cachyos/vmlinux` holds the message `Mount too revealing`,
which is the text `mount(8)` printed in section `The kernel restricts a procfs mount in a user namespace`.
The kernel's documentation says what "not already visible" means
([proc(5)](https://docs.kernel.org/filesystems/proc.html#mount-restrictions),
"4.2 Mount restrictions"):

```text
If user namespaces are in use, the kernel additionally checks the instances of
procfs available to the mounter and will not allow procfs to be mounted if:

  1. This mount is not fully visible unless the new procfs is going to be
     mounted with subset=pid option.

     a. Its root directory is not the root directory of the filesystem.
     b. If any file or non-empty procfs directory is hidden by another mount.
```

The rule holds for a mount namespace whose user namespace is not the initial one,
which is every mount namespace a rootless container gives a test.

### The container's /proc is not fully visible, and cannot be made so

podman overmounts paths inside the gate suite's `/proc`,
to hide kernel files and to hold part of it read-only,
so files and non-empty directories of the container's procfs are hidden by other mounts:

```text
== the mounts over /proc in this container
/proc proc
/proc/acpi tmpfs
/proc/scsi tmpfs
/proc/kcore devtmpfs
/proc/keys devtmpfs
/proc/timer_list devtmpfs
/proc/interrupts devtmpfs
/proc/asound proc
/proc/bus proc
/proc/fs proc
/proc/irq proc
/proc/sys proc
/proc/sysrq-trigger proc
```

`/proc/sys` is one of them and is mounted read-only,
so a write of the namespace's own counter is refused before any capability is asked about:

```text
== the container counter written from a namespace of the process own
sh: line 1: /proc/sys/kernel/ns_last_pid: Read-only file system
counter exit=1
```

Those overmounts are locked,
so a process cannot take them down in a namespace of its own,
and a full procfs stays refused after the attempt:

```text
== the overmounts taken down, then a full procfs
umount: /proc/sys: not mounted.
mount: /home/tester/full: fsmount() failed: VFS: Mount too revealing.
       dmesg(1) may have more information after failed mount system call.
unmount-then-full exit=32
```

The one view the kernel still allows here is the restricted variant the documentation names,
and it shows the process entries alone:

```text
== the restricted procfs at /proc
1
3
self
thread-self
ls: cannot access '/proc/sys': No such file or directory
subset exit=2
```

So a control that wants a PID namespace of its own in the gate's container
can read the records of that namespace's processes,
and cannot read or write `/proc/sys`,
which is where the namespace's pid counter lives.

## Verification

Versions under test:
kernel `7.3.6-3-cachyos`,
`podman version 6.2.1`,
`container-libs 0.70.0` (`/usr/share/containers/container-libs.version`,
which owns `/usr/share/containers/seccomp.json`),
rootless podman,
and the git wrapper's gate image
`localhost/git-policy-native-test:gpc-gate-wrapper-next-alpha-on-9d32bf07f7-20261129T173054-0500`
started with the gate's own options
(`package/git-policy/cli/bin/test-native-container.ts`:
`--rm --init --network=none`,
the derived seccomp profile,
`--memory=2g --cpus=2 --pids-limit=256 --blkio-weight=10`).
This host sets no restriction of its own on user namespaces:
`kernel.unprivileged_userns_clone` reads `1` and `user.max_user_namespaces` reads `2147483647`.

The harness is one shell script of one arm per question,
run in that container;
every quotation above and below is one block of its output:

```sh
#!/bin/sh
# What this container answers for a /proc of a namespace of the process's own.
set -u

echo '== the mounts over /proc in this container'
awk '$2 ~ /^\/proc/ {print $2, $3}' /proc/self/mounts

echo '== the container counter written from a namespace of the process own'
unshare --user --map-root-user --pid --fork sh -c 'echo 100 > /proc/sys/kernel/ns_last_pid'; echo "counter exit=$?"

echo '== a full procfs, the way unshare --mount-proc asks for one'
unshare --user --map-root-user --pid --fork --mount-proc /bin/true; echo "mount-proc exit=$?"

echo '== a tmpfs in a user and mount namespace of the process own'
unshare --user --map-root-user --mount --propagation private \
  sh -c 'mkdir -p /home/tester/tmpfs && mount -t tmpfs none /home/tester/tmpfs && echo TMPFS_MOUNTED'; echo "tmpfs exit=$?"

echo '== a full procfs at a directory of the process own'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  sh -c 'mkdir -p /home/tester/proc && mount -t proc proc /home/tester/proc && echo PROC_MOUNTED'; echo "proc exit=$?"

echo '== the restricted procfs at /proc'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  sh -c 'mount -t proc -o subset=pid proc /proc && ls /proc && ls /proc/sys'; echo "subset exit=$?"

echo '== binding the container procfs into a namespace of the process own'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  sh -c 'mkdir -p /home/tester/bind && mount --bind /proc /home/tester/bind && echo PROC_BOUND'; echo "bind exit=$?"

echo '== the overmounts taken down, then a full procfs'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  sh -c 'umount /proc/sys; mkdir -p /home/tester/full && mount -t proc proc /home/tester/full'; echo "unmount-then-full exit=$?"

echo '== the two calls one unshare --mount-proc makes, and what each answered'
strace -f -e trace=mount,unshare,clone,clone3 -o /home/tester/trace.txt \
  unshare --user --map-root-user --pid --fork --mount-proc /bin/true 2>/dev/null
cat /home/tester/trace.txt
```

### Patterns that work

A tmpfs in a user and mount namespace of the process's own:

```text
== a tmpfs in a user and mount namespace of the process own
TMPFS_MOUNTED
tmpfs exit=0
```

The restricted procfs,
`subset=pid`,
mounted at `/proc` for a PID namespace of the process's own:

```text
== the restricted procfs at /proc
1
3
self
thread-self
ls: cannot access '/proc/sys': No such file or directory
subset exit=2
```

### Patterns that fail

A full procfs,
at `/proc` or at a directory of the process's own,
the two blocks of the symptom above.

Binding the container's `/proc` into a namespace of the process's own:

```text
== binding the container procfs into a namespace of the process own
mount: /home/tester/bind: wrong fs type, bad option, bad superblock on /proc, missing codepage or helper program, or other error.
       dmesg(1) may have more information after failed mount system call.
bind exit=32
```

The counter of the container's PID namespace,
from a PID namespace of the process's own,
the block of the root cause above.

## Verified workarounds

### 1. The control mounts subset=pid and asks for the number at a task's creation

The kernel lets a user namespace mount the restricted variant even where a full instance is refused,
and `clone3(2)`'s `set_tid` gives a task the number the caller names.
That call wants `CAP_CHECKPOINT_RESTORE` in the user namespace that owns the PID namespace
(`clone3(2)`,
"set_tid"),
the same capability `/proc/sys/kernel/ns_last_pid` wants,
and the root of a user namespace the control made itself holds it.

`package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end_tests.rs` does exactly that
since `7f343aad7d`:
the child half runs under the one `unshare` line this control had,
`--user --map-root-user --pid --fork --mount --propagation private`,
mounts `proc -o subset=pid` at `/proc`,
and starts the task that takes the pinned child's number with `set_tid`.
Measured in the gate's container:
the module's fourteen controls pass,
where the pin's control failed before,
and the same module answers `14 passed; 0 failed; 1 ignored` in a threaded run on this host.

The stale reference lock writer's control does the same since this round
(`lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`):
its writer is a task of that namespace,
given its number by `set_tid`,
and the control judges this process's table while the writer holds the number.
Everything the two controls share is written once,
in `package/git-policy/cli/src/native/testing/`:
`a_task_of_a_number_the_control_asks_for.rs` (the `clone3(2)` call and the task that holds the number),
`mounting_the_proc_of_this_pid_namespace.rs` (the `subset=pid` mount),
`a_child_that_reports_itself.rs` (the child that says what it has done and waits to be ended),
and `a_writer_a_nested_namespace_gives_its_number.rs` (the two halves of the writer control).
Measured in the gate's own image,
narrowed to that one control:
it passes there,
and the line the container's log holds instead of the skip this section used to name is
`this process's own table answers for no process of number=3000000`.
The same image also answered the pin control,
whose code moved into `testing/a_task_of_a_number_the_control_asks_for.rs`
and `testing/mounting_the_proc_of_this_pid_namespace.rs` in the same round,
with its own passing test.

Tradeoffs:
- The namespace's counter is not what hands the number out,
  so the control proves the hazardous state
  (a number that named an ended and waited-on task names another task)
  by asking for it rather than by waiting for the counter to come round.
- The records the control reads are the restricted view,
  which holds every process entry and no `/proc/sys`;
  a control that needs a sysctl of its own namespace has no route in this container.
- `rustix` binds neither `clone3` nor `set_tid`,
  so that call is written against `libc` in
  `package/git-policy/cli/src/native/testing/a_task_of_a_number_the_control_asks_for.rs`,
  which is the one place this crate's tests do that.

### 2. The gate's container stops masking the paths under /proc

One start option makes a full procfs mountable again:

```sh
podman run --rm --init --network=none --security-opt unmask=ALL ... \
  /usr/bin/unshare --user --map-root-user --pid --fork --mount-proc /bin/true
```

```text
mount-proc exit=0
```

Tradeoffs:
- It changes what every one of the gate's tests may do:
  `/proc/kcore`,
  `/proc/keys`,
  `/proc/timer_list`,
  `/proc/sched_debug`,
  `/proc/scsi` and the rest exist again,
  and `/proc/sys`,
  `/proc/bus`,
  `/proc/fs`,
  `/proc/irq` and `/proc/sysrq-trigger` lose the read-only remount.
  What an account without capabilities can then reach is what those files' own permissions allow,
  and every test of the suite may attempt it.
- Two other controls of this package that want a full `/proc` of their own met this refusal,
  measured in the gate's container:
  `lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`
  printed `skipped: this host does not let an unprivileged process make a PID namespace`
  until this round changed it to mount `subset=pid` and take its number with `set_tid` (workaround 1),
  and `service_commit::a_commit_from_a_pid_namespace_lands`
  still prints `skipped: this system does not allow the namespace: unshare: mount /proc failed: Operation not permitted`.
  This option is the one change that would let that last control run too.
- The change belongs to the package's container start sites,
  which `package/container-limit/core/src/container-start-sites.unit.test.ts` lists,
  and to the gate's manifest,
  so it is a recorded change of the gate's environment rather than of one control.

`--privileged` answers the same way and gives away far more
(all capabilities,
no seccomp,
no masking),
so it is not named as a workaround.

## What does not work

Each was tried in the gate's container and answered a refusal,
measured as the harness does:

- `--cap-add=SYS_ADMIN`,
  `--cap-add=ALL`:
  a full procfs mount stays `VFS: Mount too revealing.`,
  because the kernel's check is about the mount namespace's user namespace and not about a capability.
  The arm reads `CapEff: 000001ffffffffff` with every capability present.
- `--security-opt seccomp=unconfined`:
  the same refusal.
  The gate's own seccomp profile already allows `mount` and `unshare`,
  so the filter was never the deciding layer.
- `--security-opt apparmor=unconfined`,
  `--security-opt label=disable`:
  the same refusal.
- `--pid=host`:
  `Error: cannot add init binary as PID 1 (PID namespace isn't private)`,
  a refusal of the start itself.
- Unmounting the overmounts in a namespace of the process's own:
  `umount: /proc/sys: not mounted.`,
  because they are locked.
- Writing the container's own counter from inside a new PID namespace:
  `Read-only file system`,
  and it is the container's counter and not the new namespace's.
- `set_tid` in the container's PID namespace,
  with only a user namespace of the process's own:
  `Operation not permitted`,
  because the capability is asked of the user namespace that owns that PID namespace.

## A kernel without the `subset=pid` exemption refuses both views, and the gate's Ubuntu 26.04 is one

Recorded 2026-12-02,
on a rented machine of the image the gate's machine is now made from
(issue 6855):
Ubuntu 26.04 LTS,
kernel `7.0.0-28-generic`,
`podman version 6.2.1` from the static release the gate's preparation installs,
the engine rootful,
and the gate's own bounds plus `--security-opt apparmor=unconfined`.

The rule in section `A kernel without the subset=pid exemption refuses both views, and the gate's Ubuntu 26.04 is one` has an exemption,
and it is a change of its own rather than a property of the rule:
a procfs mounted with `subset=pid` skips the visibility check,
which `fs/proc/root.c` asks for by setting the context's `skip_visibility` when `pidonly` is on,
and `fs/namespace.c`'s `mount_too_revealing` then answers false for it.
The series that adds it is Alexey Gladkov's `proc: subset=pid: Relax check of mount visibility`,
whose tenth revision is dated 2026-04-27,
and it is also what adds the documentation section this record quotes.
Ubuntu 26.04's `7.0.0-28-generic` does not carry it;
this workstation's `7.3.6-3-cachyos` does.

One container of a slim Debian image,
one arm per line,
each arm a namespace of its own and nothing changed on the machine
(the whole script is `container-procfs-arms.sh`,
and the machine's answers are in the round's own log):

```sh
unshare --user --map-root-user --pid --fork --mount --propagation private \
  sh -c 'mount -t proc -o subset=pid proc /proc'
```

What `7.0.0-28-generic` answered:

```text
== the crate's own line: user+pid+mount, subset=pid at /proc
mount: /proc: fsmount() failed: VFS: Mount too revealing.
       dmesg(1) may have more information after failed mount system call.
exit=32
== user+pid+mount, subset=pid at a folder of its own
mount: /mnt/p: fsmount() failed: VFS: Mount too revealing.
exit=32
== pid+mount only, subset=pid at /proc (no user namespace)
unshare: unshare failed: Operation not permitted
exit=1
== mount only, subset=pid at /proc
unshare: unshare failed: Operation not permitted
exit=1
== the crate's own line: user+pid+mount, a full procfs at /proc
mount: /proc: fsmount() failed: VFS: Mount too revealing.
exit=32
== user+pid+mount, a full procfs at a folder of its own
mount: /mnt/f: fsmount() failed: VFS: Mount too revealing.
exit=32
```

and a tmpfs in a user and mount namespace of the process's own mounted in the same container,
which answered `TMPFS_MOUNTED` and exit 0,
so the refusal is the procfs rule over the engine's masking and not the namespace.

So on a kernel that predates the exemption the restricted view is refused exactly as the full one is,
and the three controls of this crate that mount `subset=pid` cannot run there,
nor can the service commit's,
which mounts a full procfs.
The mends that moved them onto `subset=pid` were measured on this workstation's kernel,
which has the exemption,
and they do not reach a machine whose kernel is older than the series.

A mount namespace without a user namespace is no route either:
the engine drops `CAP_SYS_ADMIN`,
so `unshare --pid` and `unshare --mount` alone answer `Operation not permitted`
before any mount is asked about.

## Upstream filing decision

Nothing to file.
The kernel's refusal is its documented rule,
podman's overmounts are its documented masking,
and the workaround belongs to the caller:

1. Is it upstream's fault?
   No.
   The kernel applies a rule written in its own documentation,
   and podman masks paths it documents.
2. Can upstream fix it?
   Not without loosening a security rule for a caller's convenience.
3. Are they supporting this use case?
   The kernel's documentation names `subset=pid` as the way in,
   which is the workaround this package took.
4. Does the repository welcome contributions?
   Not reached:
   constraints 1 to 3 already answer no.
5. Will they likely fix it?
   No signal either way,
   and none is needed.
6. Is a minimal fix prototyped?
   Not reached.

`.out-of-scope/` was not consulted,
because no filing is drafted.
