# Rootless Podman 6.2.1 cannot see a ZFS worktree that was mounted after its pause process started

Unapproved and non-final:
written by a Claude Code session on 2026-12-15,
which met this while starting the Git wrapper's release gate.

## Symptom

A command that runs `podman` from a worktree just added on the managed ZFS route stops at once:

```text
# the wrapper's gate, 2026-12-15T16:35:31-05:00
NativeVerificationError: podman info failed (status 1, signal none).
cannot chdir to <checkout>/.claude/worktrees/gate-wrapper-next-alpha/package/git-policy/cli:
No such file or directory
```

The folder is there for every other program.
`podman unshare ls` of the same path says `No such file or directory` as well.

## Root cause

Rootless Podman keeps one small process,
`catatonit -P`,
that holds its user and mount namespaces from the first `podman` command after a boot on.
Every later command joins those namespaces,
so it sees the mounts that stood then,
and later ones only where the host's mount passes them on.

The host's mounts do pass them on for `/home`,
which is `shared`.
The checkout's own mount is `private`,
and that is the wrapper's doing and wanted:
a clone mounted under a shared checkout would be copied into every other mount namespace
(`package/git-policy/cli/README.md`,
"The private-propagation step,
reached by both sweeps").
So a worktree mounted under the checkout after Podman's process started never reaches Podman.

Read on 2026-12-15 with `findmnt --output TARGET,FSTYPE,PROPAGATION`,
once on the host and once under `podman unshare`:
the checkout is `private` in both,
and the new worktree's mount is in the first list only.

## Verification

Version under test:
Podman 6.2.1,
OpenZFS 2.4.5-1,
the Git wrapper `0.6.1-alpha.106`.

Works:
a path in the checkout itself,
and a worktree mounted before Podman's process started.
Fails:
a worktree mounted after it.

## Verified workaround

Give Podman a new process,
from the host and with no container running:

```sh
# prints nothing when no container runs
podman ps --quiet
podman system migrate
```

`podman unshare ls` then listed the worktree's files.
Tradeoff:
`podman system migrate` stops every running container of the account,
so it waits until none runs.
Two stopped containers were still there after it.
The next worktree needs the same step again.

**An agent never runs `podman system migrate`.**
Other agents' containers run at almost any time.
On 2026-12-17T03:41:44-05:00 one agent ran it for a browser test
and it sent the stop signals to the container in which another agent was measuring.
That one lived on by luck:
its first process did not react to the signal.
A runtime folder of its own (`XDG_RUNTIME_DIR`) does not help,
because the list of containers is the account's.

Where a check needs a container and Podman does not see the worktree,
do one of these:

- run it on a machine at Beam,
  which has a Podman of its own
  (`package/mvm/cli/README.md`,
  `run-commit`);
- leave it to whoever lands the branch,
  who runs it in the main checkout,
  which Podman sees;
- say in the report that the check did not run,
  and not that it failed.

The new process then holds every worktree that is mounted at that moment,
for as long as it stands.
`git worktree remove` of each of them cancels itself:

```text
# git worktree remove, 2026-12-15T17:20:14-05:00
removal of `<slot>` cancelled itself: the service's scan for this unmount did not clear the clone for deletion
namespace mnt:[<number>] holds it at <checkout>/.claude/worktrees/<slot> (mount <number>, read through task /proc/<pid>/task/<pid>)
```

`ps -o args= -p <pid>` names that task `catatonit -P`.
Nine finished worktrees stood that way after the gate of 2026-12-15.
So run the same command once more when the Podman work is done,
and no other `podman` command after it:

```sh
# with no container running; the next podman command starts a new process
podman system migrate
```

The removals may still refuse for a short while after it.
On 2026-12-15 the old process held sixteen finished worktrees.
In one pass right after `podman system migrate`,
which ended at 2026-12-15T18:25:24-05:00,
the first ten removals were refused and the other six went through.
Each of the ten went through when it was run once more,
with no other step between.

## Why the first ten removals after the migrate still refused once

Found on 2026-12-15 in the `zfs-zed` journal of that window.
The root handler's scan refusals at 18:23:09 to 18:23:37 named the pause process
and no later refusal named any mount namespace.
What ran after the migrate was the clone-mount sweep,
and its admission charges each pass to a budget of 1,000 ms per 60-second window
(`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/pass_budget.rs`,
`ACTIVE_LIMIT`).
Every removal files its unmount intent and waits up to 30 seconds for the sweep's receipt
(`PROVISIONAL_MOUNT_REQUEST_DEADLINE`).
The burst of removals after `podman system migrate` raised ZFS history events whose passes spent the window's allowance,
and many later triggers were held with:

```text
held: the pass budget is spent for this window (1147 ms spent, 1000 ms allowed in 60 s from 2026-12-15T23:23:54.348Z).
The mark /run/git-worktree-clone-mount-sweeps/another-pass-is-due asks the next trigger to sweep.
```

A held trigger runs no pass,
so a removal whose unmount was behind it waited past its deadline and cancelled itself
with `the service's scan for this unmount did not clear the clone for deletion`.
The next trigger after the removal had run,
or after a window rolled over,
ran a pass and unmounted the clone,
and the rerun went through.
The journal also shows the first unmount each of the ten worktrees got in the burst
(a pass unmounted one at 18:24:47 to 18:25:11,
while another request of the same clone was held in the same second and the cancellation did not restore the clone);
none of those refusals named a holder,
and the root handler named no mount namespace after 18:23:37.
So the first ten refusals were the sweep's pass budget and the waits it starved,
not a remaining Podman holder.

The wrapper now names a holder whose namespace holds only Podman's idle pause process,
and prints `podman system migrate` with the warning that it stops every running container of the account.
A namespace with a running container or any second process keeps the refusal it had before.
Podman's `Runtime.Migrate` stops every running container of the account first,
and then `stopPauseProcess` removes the namespace handles and `pause.pid`
and sends `SIGKILL` to the PID that file names
(`containers/podman` `libpod/runtime_migrate.go` and `libpod/runtime_migrate_linux.go`,
version 6.2.1).

## What does not work

- Waiting:
  the mount never arrives in the old namespace.
- Making the checkout's mount shared:
  it undoes the step the wrapper takes on purpose.

## Upstream filing decision

Nothing to file.
Podman documents that its commands join the pause process's namespaces,
and the private mount is this repository's own choice.
