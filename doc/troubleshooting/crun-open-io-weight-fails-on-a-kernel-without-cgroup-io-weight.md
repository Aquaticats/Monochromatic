# crun fails opening io.weight on a kernel without cgroup io cost support

## Symptom

On a Beam microVM whose kernel is 6.18.64,
a container started with the gate's disk-weight bound exits 127 with:

```text
Error: crun: open `io.weight` for writing: No such file or directory: OCI runtime attempted to invoke a command that was not found
```

The same `podman run` without `--blkio-weight` and `--cgroup-conf=io.weight=10` succeeds.

## Root cause

The gate's started containers carry `--blkio-weight=10` and `--cgroup-conf=io.weight=10`
(`diskWeightArguments()` in `package/mutation-test/cli-cargo-mutants/src/container-limits.ts`).
`crun` opens the cgroup file `io.weight`,
which the kernel offers only with `CONFIG_BLK_CGROUP_IOCOST`.
The Beam guest kernel reports `io` in `/sys/fs/cgroup/cgroup.controllers` but has neither
`/sys/fs/cgroup/io.weight` nor `CONFIG_BLK_CGROUP_IOCOST`:

```sh
$ zcat /proc/config.gz | grep -E 'BLK_CGROUP|BFQ'
CONFIG_BLK_CGROUP=y
CONFIG_BLK_CGROUP_RWSTAT=y
# CONFIG_BLK_CGROUP_IOLATENCY is not set
# CONFIG_BLK_CGROUP_IOCOST is not set
# CONFIG_BLK_CGROUP_IOPRIO is not set
# CONFIG_IOSCHED_BFQ is not set
```

`crun` returns its "command not found" status 127 for this open failure,
and the gate reports the suite and Clippy stages
as status 127.

## Verification

Measured 2026-12-16 on Beam machine `rg-r1` (kernel 6.18.64,
podman 6.2.1,
crun 1.31):

```sh
podman run --rm --blkio-weight=10 docker.io/cachyos/cachyos-v4:latest true
# Error: crun: open `io.weight` for writing: No such file or directory: OCI runtime attempted to invoke a command that was not found
# podman-status:127

podman run --rm --network=none docker.io/cachyos/cachyos-v4:latest true
# no-weight-status:0
```

## Verified workarounds

`package/git-policy/cli.container-tests/src/remote_verdict_program.rs`
(`disk_weight_is_available`) probes one `podman run` with the test image and the disk-weight arguments before
starting the suite and Clippy.
When that probe exits nonzero,
it prints one line naming the missing kernel support and
starts both containers with `operations.container_bounds(disk_weight_available, &syscall_profile)`,
whose production path is `container_bounds_of` in
`package/git-policy/cli.container-tests/src/remote_verdict_program_bounds.rs`,
which drops only the arguments `diskWeightArguments()` returns.
The memory,
CPU and process bounds stay.

Tradeoff:
on a kernel without `CONFIG_BLK_CGROUP_IOCOST`,
the containers have no disk-weight bound.
The gate is the only workload on its rented machine,
and the bound exists so the gate's own containers do not starve the workstation when they share it.

## What does not work

- `podman run --rm --blkio-weight=10 ...` on the Beam kernel:
  exits 127 before the container starts.
- `--cgroup-conf=io.weight=10` alone:
  the same missing file,
  because the bound writes both.
- Reinflating the controller through `/sys/fs/cgroup/cgroup.subtree_control`:
  `io` is already listed;
  the file is absent
  because the kernel has no I/O cost controller.

## Upstream filing decision

Nothing to add upstream.
The failure is a kernel configuration limit of the guest image,
and the workaround keeps the gate's bounds wherever the kernel offers the file.
Constraint checks:
it is not a confirmed crun defect (1 no);
crun cannot create a cgroup file the kernel lacks (2 no);
this kernel configuration is not what crun supports for `io.weight` (3 no);
no upstream contribution was prepared or vetted (4 no);
no upstream issue was searched because nothing is filed (5 no);
the workaround lives in this repository,
not in crun's source (6 no).
Filing and posting are out of scope for this run.
