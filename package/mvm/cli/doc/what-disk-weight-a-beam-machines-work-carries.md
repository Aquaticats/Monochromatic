# What disk weight a Beam machine's work carries

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-18T14:33:21-05:00,
and its report cites no owner acceptance.
What is done:
`run-commit` sends its guest script as `sh -c <script>` with no disk weight,
because a Beam machine's current kernel cannot carry one;
this page records the probe and the reason.
What is checked:
real Beam spot probes on the default image,
the machine image's init,
cgroup hierarchy and kernel configuration,
the kernel's cgroup v2 documentation and `systemd.resource-control(5)`,
`systemd-run(1)`,
and the package's built unit tests and lints.
What is open:
whether a later Beam image ships a kernel with iocost or BFQ and enables the
`io` controller for the workload's cgroup;
this page names the readings that decide it.

## Why no disk weight is set

On Beam's current default Ubuntu 24.04.5 image,
the kernel has no `io.weight` file in any cgroup and no I/O scheduler that
reads a weight:
`CONFIG_BLK_CGROUP_IOCOST` is not set,
`CONFIG_IOSCHED_BFQ` is not set,
`CONFIG_BLK_CGROUP_IOPRIO` is not set,
and every block device's scheduler is `[none]`.
The kernel's cgroup v2 documentation
(`Documentation/admin-guide/cgroup-v2.rst`,
"IO Interface Files") says `io.weight` is provided by the iocost controller
(`CONFIG_BLK_CGROUP_IOCOST`) and,
for a device using it,
by BFQ.
`systemd.resource-control(5)` says `IOWeight=` controls the `io.weight` cgroup
attribute on the unified hierarchy,
and `systemd-run(1)` says `--scope` creates a transient scope unit.
A probe tried a transient scope with `--property=IOWeight=10`:
systemd accepted it,
the scope unit read back `IOWeight=10` through `systemctl show`,
and the running command's cgroup was `/control.slice/workload.slice/run-<id>.scope`.
The same probe found only `io.max` and `io.stat` in that cgroup,
no `io.weight` file,
and the same kernel configuration above.
So the scope property changed nothing the kernel could read:
the weight was recorded by systemd alone,
and a kernel without iocost or BFQ never applies it.
Rule `EC4` forbids keeping a feature that cannot do what it is for,
so the scope and weight code were removed and `run-commit` sends its guest
script as before.

## What the machine is

Probed on 2026-12-18 on a Beam spot machine made by `run-commit`:

- `/etc/os-release` names Ubuntu 24.04.5 LTS;
- PID 1 is `/usr/lib/systemd/systemd --unit=multi-user.target`,
  systemd 255 (255.4-1ubuntu8.19) with `default-hierarchy=unified`;
- `/sys/fs/cgroup` is one `cgroup2` mount with options
  `rw,nosuid,nodev,noexec,relatime,nsdelegate`;
- the root `cgroup.controllers` and `cgroup.subtree_control` list
  `cpuset cpu io memory hugetlb pids misc`;
- `workload.slice/cgroup.subtree_control` enables only `memory`,
  so the `exec` cgroup the guest command ran in before the trial had no `io`
  controller files;
- the kernel is 6.18.64,
  and `/proc/config.gz` holds
  `# CONFIG_BLK_CGROUP_IOCOST is not set`,
  `# CONFIG_IOSCHED_BFQ is not set` and
  `# CONFIG_BLK_CGROUP_IOPRIO is not set`;
- no cgroup directory holds an `io.weight` or `io.bfq.weight` file,
  only `io.max` and `io.stat` where the `io` controller reaches;
- every block device's scheduler is `[none]`.

## What the probes read

Before the trial,
the guest command ran in cgroup:

```text
0::/workload.slice/exec
```

The trial ran the whole guest script through:

```sh
# the removed trial wrapper, not a current command
systemd-run --scope --quiet --expand-environment=no --property=IOWeight=10 -- sh -c <script>
```

Inside that scope the command read:

```text
===cgroup===
0::/control.slice/workload.slice/run-<id>.scope
===unit===
run-<id>.scope
===systemd-show===
/control.slice/workload.slice/run-<id>.scope
10
===cgroup-files===
io.max
io.stat
```

The command exited `7`,
`run-commit` returned `7`,
and the kernel configuration lines above were read from the same machine.
`<id>` stands for the identifier systemd chose in that run.
The weight `10` was visible only as the scope unit's recorded property;
no cgroup file held a weight and the kernel had no file to enforce one.

## What would change it

A Beam machine could carry a disk weight when all of these hold:

- its kernel is built with `CONFIG_BLK_CGROUP_IOCOST` (iocost),
  or with `CONFIG_IOSCHED_BFQ` and BFQ selected for the block device;
- the `io` controller is listed in `cgroup.controllers` and enabled through
  `cgroup.subtree_control` from the root down to the cgroup that runs the
  command;
- the cgroup then exposes `io.weight` (or BFQ's weight file),
  and a probe reads back the set value from that cgroup while the command runs.

`mvm` can then give the guest command the repository's lowest weight through a
systemd scope property or the cgroup file the kernel exposes,
and test that the value reads back from the command's cgroup.
The current image meets none of these conditions for `io.weight`:
`workload.slice` does not enable `io` for its child and the kernel has no
iocost or BFQ to expose the file.
