# Namespace Ubuntu 26.04 puts every process in the root control group with a read-only mount

## Symptom

A job on a Namespace machine whose kernel is 7.1.4 runs with its runner account uid 1001.
`/proc/self/cgroup` and `/proc/1/cgroup` both answer `0::/`.
`/proc/self/mountinfo` shows `/sys/fs/cgroup` mounted `ro,nosuid,nodev,noexec,relatime - cgroup2 cgroup rw`.

Without the `namespace-features:container.privileged=true` label:

- `sudo mkdir /sys/fs/cgroup/<name>` prints `mkdir: Read-only file system`.
- A rootless Podman container whose systemd tries to create `/init.scope` fails with
  `Failed to create /init.scope control group: Permission denied.`
  `Failed to allocate manager object: Permission denied.`
  (run 52132549303 of `main`,
  job "Rust crate tests (1/2)").

With the label the mount is `rw` and `sudo` has effective capabilities `000001ffffffffff`.
Writing controllers at the root still fails while the root group holds processes:

```text
sh: 1: echo: echo: I/O error
```

## Root cause

Measured on 2026-12-27 after checkout,
before any step of the job (runs 52136771986 and 52137047583):
the Namespace Ubuntu 26.04 image starts no systemd and delegates no control-group subtree.
Every process stands in the root group `/`,
which is owned by root.
The kernel's cgroup v2 rule that a group can enable controllers for its children only while it holds no
process is therefore enforced on every non-root folder,
and a job that tries to write
`cgroup.subtree_control` at the root while `/` holds processes gets `EIO`.
`/sys/fs/cgroup` is mounted read-only unless the job carries
`namespace-features:container.privileged=true`.

The kernel offers `cpuset cpu io memory hugetlb pids` in `cgroup.controllers` but has no `io.weight`
in the root or in a non-root cgroup with `io` enabled (run 52137644178).
That is the same kernel limitation recorded for Beam's 6.18.64 in
[`crun fails opening io.weight`](crun-open-io-weight-fails-on-a-kernel-without-cgroup-io-weight.md).
A rootless Podman container started with `--blkio-weight=10` therefore fails once crun can create its cgroup:

```text
Error: crun: opening file `io.weight` for writing: No such file or directory
```

## Verification

Runs 52136771986,
52137047583 and 52137644178 printed:

- `0::/` for the step process and its parent.
- `/sys/fs/cgroup ro,...` without the label,
  and `rw,...` with it.
- `sudo -n mkdir /sys/fs/cgroup/agent-look` failing with `Read-only file system` without the label and
  succeeding with it.
- Writing `+cpu +memory +io +pids` to `/sys/fs/cgroup/cgroup.subtree_control` failing with
  `I/O error` while the root group held processes,
  and succeeding once every process had been moved
  into `/sys/fs/cgroup/agent-look/worker`.
- Writing `+cpu +memory +io +pids` to `/sys/fs/cgroup/agent-look/worker/cgroup.subtree_control` failing
  with `Device or resource busy` while `worker` held processes.

## Verified workaround

`.github/actions/namespace-machine-setup` has an input `control-group` (default `false`).
With `control-group: 'true'` on a Namespace machine it makes `/sys/fs/cgroup/github-job` and its child
`worker`,
moves every process of the root group into `worker`,
enables `cpu io memory pids` at the root
and for `github-job`,
and gives both folders and their `cgroup.procs`,
`cgroup.threads` and
`cgroup.subtree_control` files to the job's account.
The job's process then reads `/proc/self/cgroup` as `0::/github-job/worker`,
and a container runtime
that creates cgroup folders as the job's account can enter them.
The `rust-tests` job of `push-checks.yml` turns it on.

Tradeoff:
the job's processes leave the root group,
so every later process of the job is capped by the
controllers the action enabled,
and the action requires the privileged container label for the mount to
be writable.

Trial run 52143429590 on Namespace machines logged for `rust-tests` and,
with the privileged label,
for `package-tests`:

```text
namespace-machine-setup: moved this job's processes into the control group /sys/fs/cgroup/github-job/worker, with controllers cpu io memory pids turned on for the job's group /sys/fs/cgroup/github-job
```

In that run `package/mvm/cli` passed the files that read `/proc/<pid>/cgroup`:
`session-daemon-placement.unit.test.ts` (9 tests) and
`a-local-create-or-a-clone-refuses-a-name-a-machine-holds.unit.test.ts` (10 tests).
`package/podman-shadow/cli` test `automatic_cleaning_in_a_real_manager` got past the `/init.scope`
permission refusal and failed at `crun: opening file io.weight ... No such file or directory`,
because
the Namespace kernel has no `io.weight` and the test started Podman with `--blkio-weight=10`.
The test leaves the weight out since then where `CONTAINER_LIMIT_DISK_WEIGHT` is `off`,
and the job sets that.

`package/mvm/cli` stays on GitHub's machines all the same:
five of its test files were red in that run for reasons of their own
(process numbers that another program holds,
and time limits on two processors).

## What does not work

- Writing the root's `cgroup.subtree_control` while `/` still holds processes:
  the kernel returns `EIO`.
- Enabling controllers in a folder that still holds the job's processes:
  the kernel returns `Device or resource busy`.
- Podman with `--blkio-weight=10` on this kernel once crun can create the container cgroup:
  crun opens `io.bfq.weight`,
  then `io.weight`,
  and both are absent.

## Upstream filing decision

The control-group layout and the missing `io.weight` belong to the Namespace machine image and its kernel,
not to this repository.
No upstream issue or comment is filed.
