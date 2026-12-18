# What disk weight a Beam machine's work carries

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-18T14:33:21-05:00,
and its report cites no owner acceptance.
What is done:
`mvm --backend beam run-commit` runs its whole guest script inside a quiet
systemd transient scope with `--property=IOWeight=10`,
the shared `LOWEST_DISK_WEIGHT` from `@monochromatic-dev/container-limit-core`.
What is checked:
a real `run-commit` run on a Beam spot machine under the run's `dw` prefix,
the machine image's init,
cgroup hierarchy and kernel configuration,
the kernel's cgroup v2 documentation and `systemd.resource-control(5)`,
`systemd-run(1)`,
and the built `mvm` with the Beam stand-in in `src/run-commit.unit.test.ts`.
What is open:
Beam's kernel has no `io.weight` file,
so systemd records `IOWeight=10` on the command's scope unit without kernel
enforcement;
whether a later Beam image enables `CONFIG_BLK_CGROUP_IOCOST` or
`CONFIG_IOSCHED_BFQ` is the provider's,
and `mvm exec`,
`mvm push` and `mvm pull` still run their commands without that scope.

## What the machine is

Probed on 2026-12-18 on a Beam spot machine made by `run-commit`:

- `/etc/os-release` names Ubuntu 24.04.5 LTS;
- PID 1 is `/usr/lib/systemd/systemd --unit=multi-user.target`,
  systemd 255 (255.4-1ubuntu8.19) with `default-hierarchy=unified`;
- `/sys/fs/cgroup` is one `cgroup2` mount with options
  `rw,nosuid,nodev,noexec,relatime,nsdelegate`;
- the root `cgroup.controllers` and `cgroup.subtree_control` list
  `cpuset cpu io memory hugetlb pids misc`;
- the kernel is 6.18.64,
  and `/proc/config.gz` holds
  `# CONFIG_BLK_CGROUP_IOCOST is not set`,
  `# CONFIG_IOSCHED_BFQ is not set` and
  `# CONFIG_BLK_CGROUP_IOPRIO is not set`;
- no cgroup directory holds an `io.weight` or `io.bfq.weight` file,
  only `io.max` and `io.stat` where the `io` controller reaches;
- every block device's scheduler is `[none]`.

The kernel's cgroup v2 documentation (`Documentation/admin-guide/cgroup-v2.rst`,
"IO Interface Files") says `io.weight` is the weight file,
provided by the iocost controller (`CONFIG_BLK_CGROUP_IOCOST`) and,
for a device using it,
by BFQ.
`systemd.resource-control(5)` says `IOWeight=` takes a value between 1 and 10000
and controls the `io.weight` cgroup attribute on the unified hierarchy;
`systemd-run(1)` says `--scope` runs the command synchronously in a transient
scope unit,
and `--expand-environment=no` turns off systemd's own variable
expansion.
So the kernel exposes no weight file to read or write,
while systemd accepts and records `IOWeight=` on the scope unit that owns the
command's cgroup.
That is the weight mechanism this machine's system supports,
and the probe below shows it set on the running command's scope.

## What the backend runs

`run-commit` builds the full guest script (checkout,
toolchain preparation and
the caller's command line) and hands it to `beam vm exec` as:

```sh
# package/mvm/cli/src/backend/beam/run-commit-guest-command.ts
systemd-run --scope --quiet --expand-environment=no --property=IOWeight=10 -- sh -c <script>
```

`LOWEST_DISK_WEIGHT` is the one shared limit:
`IOWeight=10` matches the repository's run unit weight and container floor.
`--quiet` keeps `systemd-run`'s `Running as unit` line out of the command's
output,
and `--expand-environment=no` keeps systemd from reading `$` variables in the
script as its own.
The scope returns the guest command's exit status,
so a failing command keeps its status through the wrapper.

## What the real machine answered

A real `run-commit` run of the pushed commit on a machine under the run's `dw`
prefix ran a command that read its own cgroup and its scope unit while it ran:

```text
===cgroup===
0::/control.slice/workload.slice/run-<id>.scope
===unit===
run-<id>.scope
===systemd-show===
/control.slice/workload.slice/run-<id>.scope
10
```

The command exited `7`,
`run-commit` returned `7`,
and its output carried no `systemd-run` information line.
The `===cgroup-files===` probe listed only `io.max` and `io.stat` in that
cgroup,
and the kernel configuration lines above were read from the same machine.
`<id>` stands for the identifier systemd chose in that run.

## What holds it

`src/run-commit.unit.test.ts` has two controls:

- `runCommitGuestCommandOf` returns the exact `systemd-run` words,
  including `--property=IOWeight=10` from the shared constant,
  ahead of the command words;
- the built `run-commit` for the stand-in Beam command records its `beam vm exec`
  call with those words around `sh -c`,
  so a run that leaves the scope or the weight out fails.

Removing `--property=IOWeight=10` from the helper turned both red:
the helper comparison failed with `only in expected: "--property=IOWeight=10"`,
and the built-command case failed the same way.
Restoring the line and rebuilding made both pass.

The kernel has no `io.weight`,
so no cgroup file holds `10` on that machine;
the unit property `IOWeight=10` read through `systemctl show` of the scope whose
`ControlGroup` is the command's cgroup is what this machine can carry.
