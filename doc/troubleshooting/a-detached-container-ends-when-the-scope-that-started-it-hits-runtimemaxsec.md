# podman 6.2.1: a container started with `podman run --detach` inside a `systemd-run --user --scope` ends when that scope's `RuntimeMaxSec` fires

## Symptom

A container is started detached from a capped scope,
runs for minutes,
and then dies at the second the scope's `RuntimeMaxSec` runs out.
Its own logs are empty,
and the one record that names the cause is the host user manager's own journal
(read with `--no-hostname`,
window 23:19:00 to 23:27:00 on 2026-12-04;
the first line is shortened here):

```text
Dec 04 23:20:16.760455 systemd[2588]: Started [systemd-run] /usr/bin/podman run --detach --name mpm-shadow-prune-path-proof-1796444409 ...
Dec 04 23:25:17.009560 systemd[2588]: run-p1752303-i60435106.scope: Scope reached runtime time limit. Stopping.
Dec 04 23:25:17.089140 systemd[2588]: libpod-1ab434f5....scope: Consumed 1.684s CPU time over 4min 59.718s wall clock time, 142.4M memory peak, 56K read from disk.
Dec 04 23:25:17.152894 systemd[2588]: run-p1752303-i60435106.scope: Failed with result 'timeout'.
```

Those lines are the whole of the cause:
the scope reached its runtime limit at 23:25:17.009560,
`podman` logged `container died` for the container at 23:25:17.108101,
and the scope failed with the result `timeout` at 23:25:17.152894.

```sh
# the scope that starts the container, as every run of this repository starts one
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no --quiet --collect \
  --property=RuntimeMaxSec=300 -- podman run --detach --name <name> ... <image>
```

The container ran from 23:20:16 to 23:25:17,
and `podman inspect` said:

```text
exited exit=255 oom=false error= finished=2026-12-04 23:25:17.087148546 -0500 EST
```

`podman logs` was empty,
because a container whose init is a system manager writes to the journal its own `systemd-journald` keeps,
and that journal goes with the container.

## Root cause

`podman run --detach` leaves the container's **monitor** (`conmon`) in the cgroup it was started in,
while the container's own init moves to a scope podman creates for it.
Read from the running container,
not inferred.
This read is of the **second** container of the round that found this,
named `mpm-shadow-prune-path-proof-1796444800`;
the cgroups of the first container,
the one that died,
were never read,
and no kept log of that round reads them.

```text
container init pid: 1768178, its parent pid: 1768066
the parent's command name: conmon
the parent's cgroup: 0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p1768036-i60483568.scope
the init's cgroup: 0::/user.slice/user-1000.slice/user@1000.service/user.slice/libpod-aaadef86....scope/container/init.scope
```

The scope's cgroup therefore still holds a member when the `systemd-run --scope` command itself has long exited,
and `systemd.scope(5)` says what happens to it
(host pages,
`systemd 262.2-1-arch`,
`/usr/share/man/man5/systemd.scope.5.gz`):

```text
     RuntimeMaxSec=
	 Configures a maximum time for the scope to run. If this is used and the scope has been ac‐
	 tive for longer than the specified time it is terminated and put  into	 a  failure  state.
```

The scope was still `active (running)` with the monitor in its cgroup,
so the timer that ran out belonged to a live scope and the kill reached what that scope held.
Measured on a container started for this question and removed after it
(named `mpm-shadow-prune-scope-state-proof-1796447119`,
`--cpus=1 --memory=512m --pids-limit=256`,
in a scope of the same name with `RuntimeMaxSec=10min`):

```text
Id=mpm-shadow-prune-scope-state-proof-1796447119.scope
ActiveState=active
SubState=running
RuntimeMaxUSec=10min
ControlGroup=/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/mpm-shadow-prune-scope-state-proof-1796447119.scope
container init pid 1867276 cgroup: 0::/user.slice/user-1000.slice/user@1000.service/user.slice/libpod-9d17d9f3....scope/container
monitor pid 1867273 command conmon cgroup: 0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/mpm-shadow-prune-scope-state-proof-1796447119.scope
  pid 1867271 fuse-overlayfs
  pid 1867273 conmon
```

and after `podman rm --force` the same scope answered `ActiveState=inactive`,
`SubState=dead`.
The scope stays active while the monitor and the container's `fuse-overlayfs` stand in it,
even though the `systemd-run` command itself has long exited;
those two processes are what the timer's stop then ends.
Which signal podman's monitor gets,
and how the container's init then ends with 255 rather than 137,
was **not** measured:
`podman inspect` on 6.2.1 reports no `ConmonPid`,
and the container was gone.
What is measured is the placement above,
the scope's state,
and the timing below.

## Verification

Version under test:
`podman version 6.2.1`,
`systemd 262 (262.2-1-arch)` on the host,
container image `localhost/git-policy-native-test-base:b46f4fc3ea37-f3e4511027e0`.

The failing case is the one above:
a scope with `RuntimeMaxSec=300` and a detached container.
The first container's own start,
from `step-3-start-container.log`:

```text
# the start of the first container (...409) inside its scope
1ab434f53cde67932ad516e8708a704d77b5c88ea5fb1274d2a3eca781168e8e
start status: 0
```

```text
# step-3-container-ready.log, two seconds later, of the same container
mpm-shadow-prune-path-proof-1796444409 Up 3 seconds
```

```text
# step-4b-diagnose-the-killed-exec.log, that container after it died
mpm-shadow-prune-path-proof-1796444409 Exited (255) 4 seconds ago
```

The passing case is the same command with the scope's own limit outlasting the container:
`--property=RuntimeMaxSec=1800` held a container for the whole of a round's measurements,
and it was still running
when `podman rm --force` removed it.
The monitor's cgroup and the init's were read from `/proc/<pid>/cgroup`,
on that round's second container.

## Verified workarounds

- **Give the starting scope a `RuntimeMaxSec` longer than the container's whole life.**
  `--property=RuntimeMaxSec=1800` held one container through eleven measurement steps.
  Tradeoff:
  the scope,
  and its `MemoryMax`,
  `CPUQuota` and `TasksMax`,
  then cap the container for that whole time,
  which is what those limits are for;
  a round that forgets to remove the container leaves it capped but alive until the timer ends it.
  A container whose work outgrows the number is killed mid-step,
  which is the same failure with a longer fuse.
- **Bound the work instead of the container**:
  start the container in a scope with a short `RuntimeMaxSec` and remove the container before that timer fires.
  Tradeoff:
  the scope's lifetime becomes the round's own deadline,
  and a step that runs long still ends the container.

## What does not work

- **Reading the container's own logs after it dies.**
  `podman logs` is empty for a container whose init is a system manager,
  and its `/run/log/journal` goes with it.
  A diagnosis needs a `--log-target=file` or an outside copy;
  this round had neither and lost the cause.
- **Assuming `podman run --detach` detaches the monitor too.**
  It does not;
  the monitor stays in the caller's cgroup.
- **Not tried**:
  `podman run --cgroups=split`,
  which `podman run --help` documents
  (`--cgroups string   control container cgroup configuration ("enabled"|"disabled"|"no-conmon"|"split")`).
  It may put the monitor in a cgroup of its own and so out of the scope's kill;
  nobody has run it here.

## Upstream filing decision

Nothing is filed,
and this is a walk of the six constraints for the record:

1. **Is it really podman's fault?**
   No. The placement follows from a documented design:
   the monitor stays with the job that started it.
   The surprise is in how this repository starts containers,
   not in podman's wording.
2. **Can upstream fix it?**
   It could,
   but there is nothing broken to fix;
   `--cgroups=split` is the documented knob.
3. **Are they supporting this use case?**
   Yes:
   `--systemd=always` and `--cgroups` exist for exactly this,
   a container with a service manager inside.
4. **Would the repo welcome our contribution?**
   Not reached:
   no contribution is proposed.
5. **Will they likely fix it?**
   Not reached,
   for the same reason.
6. **Have we prototyped a minimal fix?**
   Not reached.
   No tracker search was run,
   because no filing is proposed.

What this repository should change is its own habit,
and it has:
the run that met this gives the starting scope a `RuntimeMaxSec` longer than its container's life.
