# git-policy-cli's rented gate on Ubuntu 24.04's kernel 6.8.0-136 cannot answer three calls six controls ask, and Ubuntu 26.04's 7.0.0-28 still refuses a procfs in the gate container

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-18 from the measurements of the issue 6855 round of 2026-12-02
and from the later gate records named here.
It takes no new rented measurement and cites no owner acceptance.

## Symptom

The gate runs the wrapper's suite in containers on a rented machine,
so its containers share the machine's own kernel
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:2989`).
On the recipe's default `Ubuntu 24.04` image,
kernel `6.8.0-136-generic`,
the gate run issue 6855 reports passed 13,411 of 13,419 tests and failed eight;
six of the eight failures were the kernel's:

- `removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number`,
  `removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::the_pin_names_the_process_and_not_its_number`,
  `running_the_real_git_program::clearing_leftover_reference_locks::clearing_all_stale_reference_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`,
  and `service_commit::a_commit_from_a_pid_namespace_lands` failed at the kernel's procfs rule in a container;
- `removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::taskless_namespace_walk::tests::a_tasks_namespace_answers_its_id_or_this_kernel_has_none`
  read `ENOTTY` (errno 25) from `NS_GET_ID`;
- the standing-mount sweep control over `statmount(2)`'s source could not read a mount's source.

The issue text says the sweep control wanted `statmount(2)`,
which that kernel lacked.
That reading is wrong:
the 2026-12-02 probe on `6.8.0-136-generic` got an answer from `statmount(2)` with mask `0x8`,
and an empty source,
because `struct statmount` has the `sb_source` field only from Linux 6.13
(`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:46`).
The call was there and the field was not.

On the chosen `Ubuntu 26.04` image,
kernel `7.0.0-28-generic`,
the whole gate run of 2026-12-02 gave
`Summary [ 864.454s] 13488 tests run: 13480 passed (6 slow), 8 failed, 64 skipped`.
Two of the six controls passed inside the suite's container,
and four failed there at one mount
(`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:126`):

```text
a procfs of this PID namespace is mounted at /proc: Operation not permitted (os error 1)
```

The two that passed were:
`a_tasks_namespace_answers_its_id_or_this_kernel_has_none`
and `the_kernel_names_the_source_of_one_mount_by_its_unique_number`,
because `7.0.0-28-generic` answers an id to `NS_GET_ID`
and reports a mount's root and source with mask `0x208`.
The four that failed were the four named in the first bullet of `Symptom`.

Since `37661e06875`,
the gate's own program runs those four on the rented machine itself,
outside the suite's container,
before that container starts
(`package/git-policy/cli.container-tests/src/remote_prepare_pid_controls.rs`).
A whole gate on 2026-12-11 reported
`pid-namespace controls: 4 of 4 passed outside the containers on the machine, before the suite's container started`
(`package/git-policy/cli/doc/the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md:152`).
So the current gate answers all six on the chosen image:
two in the suite's container and four on the machine itself.

## Root cause

The gate's machine image decides which kernel its containers run on,
and its containers' configuration decides what the kernel is allowed to answer there.
Six controls read three things of the kernel:

- `NS_GET_ID` on a task's mount namespace entry.
  `the_ids_this_machines_tasks_hold` opens `/proc/<pid>/ns/mnt`
  and calls `unsafe { libc::ioctl(namespace.as_raw_fd(), NS_GET_ID, &raw mut id) }`
  (`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/taskless_namespace_walk.rs:361`).
  `ENOTTY` and `ENOSYS` from that ioctl are the walk's `TheKernelHasNoNamespaceCall`
  (`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/taskless_namespace_walk.rs:247`),
  which the control reports as `CONTROL NOT RUN`
  (`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/taskless_namespace_walk_tests.rs:254`).
- A procfs of the control's own PID namespace.
  `mount_the_proc_of_this_pid_namespace` mounts `proc` at `/proc` with the option `subset=pid`
  (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/mounting_the_proc_of_this_pid_namespace.rs:56`),
  inside a child started with `unshare --user --map-root-user --pid --fork --mount --propagation private`
  (`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/blocker_end_tests.rs:759`).
  The two `blocker_end` controls call it at lines 810 and 970 of
  `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/blocker_end_tests.rs`,
  the stale-reference-lock writer control calls it through its inner half
  (`package/git-policy/cli/src/running_the_real_git_program/clearing_leftover_reference_locks/clearing_all_stale_reference_locks_tests.rs:1639`),
  and the service commit control mounts it in its inner half
  (`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_commit_tests.rs:934`).
- `statmount(2)`'s source for one mount.
  `KernelMountSource::source_of` sends `STATMOUNT_MNT_ROOT | STATMOUNT_SOURCE` (masks `0x8` and `0x200`) to syscall 457,
  and answers no source when the returned mask lacks `0x200`
  (`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_standing_mount_source.rs:193`).
  The control is `the_kernel_names_the_source_of_one_mount_by_its_unique_number`
  (`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_standing_mount_source_tests.rs:169`).

### The kernel Ubuntu 24.04 boots lacks the two header answers

`NS_GET_ID` is not in the Linux 6.8 uapi header.
Linux v6.8's `include/uapi/linux/nsfs.h` stops at `NS_GET_OWNER_UID`
([`include/uapi/linux/nsfs.h` at v6.8](https://github.com/torvalds/linux/blob/e8f897f4afef0031fe618a8e94127a0934896aba/include/uapi/linux/nsfs.h#L9-L17)):

```c
/* Returns a file descriptor that refers to an owning user namespace */
#define NS_GET_USERNS		_IO(NSIO, 0x1)
/* Returns a file descriptor that refers to a parent namespace */
#define NS_GET_PARENT		_IO(NSIO, 0x2)
/* Returns the type of namespace (CLONE_NEW* value) referred to by
   file descriptor */
#define NS_GET_NSTYPE		_IO(NSIO, 0x3)
/* Get owner UID (in the caller's user namespace) for a user namespace */
#define NS_GET_OWNER_UID	_IO(NSIO, 0x4)
```

Linux v6.18's header defines `NS_GET_ID` beside `NS_GET_MNTNS_ID`
([`include/uapi/linux/nsfs.h` at v6.18](https://github.com/torvalds/linux/blob/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/include/uapi/linux/nsfs.h#L43-L45)):

```c
/* Retrieve namespace identifiers. */
#define NS_GET_MNTNS_ID		_IOR(NSIO, 5,  __u64)
#define NS_GET_ID		_IOR(NSIO, 13, __u64)
```

On kernel `6.8.0-136-generic` the ioctl is therefore an unknown request,
and the kernel answers `ENOTTY` (errno 25).
The crate reads that errno as a kernel with no namespace ids
(`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/taskless_namespace_walk.rs:254`).

`statmount(2)` itself is in Linux 6.8,
but the source field is not.
Linux v6.8's `struct statmount` holds `__spare1` where the newer uapi holds `sb_source`
([`include/uapi/linux/mount.h` at v6.8](https://github.com/torvalds/linux/blob/e8f897f4afef0031fe618a8e94127a0934896aba/include/uapi/linux/mount.h#L155-L175)):

```c
struct statmount {
	__u32 size;		/* Total size, including strings */
	__u32 mnt_opts;		/* [str] Options (comma separated, escaped) */
	__u64 mask;		/* What results were written */
...
	__u32 __spare1;
...
	__u64 __spare2[50];
```

Linux v6.13 defines the field and its mask
([`include/uapi/linux/mount.h` at v6.13](https://github.com/torvalds/linux/blob/ffd294d346d185b70e28b1a28abe367bbfe53c04/include/uapi/linux/mount.h#L176-L177)):

```c
	__u32 fs_subtype;	/* [str] Subtype of fs_type (if any) */
	__u32 sb_source;	/* [str] Source string of the mount */
```

and [`STATMOUNT_SB_SOURCE`](https://github.com/torvalds/linux/blob/ffd294d346d185b70e28b1a28abe367bbfe53c04/include/uapi/linux/mount.h#L217)
as `0x00000200U`.
On `6.8.0-136-generic` the call answers mask `0x8`
(the mount's root alone) and an empty source.
The control's release path returns no source when the mask lacks `0x200`
(`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_standing_mount_source.rs:219`),
and the control prints `STATMOUNT SOURCE CONTROL NOT RUN`
(`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_standing_mount_source_tests.rs:207`).

### The image the gate machine boots

On 2026-12-02 one small machine per catalogue image read the three calls
(`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:32`):

- `Ubuntu 22.04` booted `5.15.0-186-generic`:
  `NS_GET_ID` answered `ENOTTY (25)`,
  and `statx(2)` reported no unique mount number,
  so `statmount(2)` could not be asked.
- `Ubuntu 24.04` booted `6.8.0-136-generic`:
  `NS_GET_ID` answered `ENOTTY (25)`,
  and `statmount(2)` answered without the source field,
  with mask `0x8` and an empty source.
- `Ubuntu 26.04` booted `7.0.0-28-generic`:
  `NS_GET_ID` answered an id,
  and `statmount(2)` answered mask `0x208`,
  the mount's root,
  and its source.

A gate's containers run on the machine's kernel,
so the machine is made from the catalogue image whose kernel answers those calls:
`RENTED_GATE_GUEST_IMAGE = 'Ubuntu 26.04'`
(`package/git-policy/cli.container-tests/src/rented_options_machine_image.rs`).
The recipe receives it as `--guest-image` on the cloud backend in
`gate_machine_create_words` in the same file,
which is a catalogue image name and not the custom template `--image` names.
`Beam` and `libvirt` boot their own default `Ubuntu 24.04` image instead,
and the four everyday rented actions keep the recipe's default image
because their controls read none of the three calls
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:2984`).
Every gate call prints the image it chose
and the kernel release the machine answered through `uname --kernel-release`
(`package/git-policy/cli.container-tests/src/remote_verdict_gate.rs`),
because the provider moves a catalogue image without asking.

### The container's `/proc` meets a kernel without the `subset=pid` exemption

On `7.0.0-28-generic` the kernel has the two calls,
and inside the gate's container the four procfs controls still fail.
The container engine overmounts parts of `/proc`
(`/proc/sys` among them),
so the procfs instance a control would mount is not fully visible,
and the kernel's `mount_too_revealing` check refuses it in a user namespace with `VFS: Mount too revealing`.
The `subset=pid` exemption is a later vfs series that Ubuntu 26.04's `7.0.0-28-generic` does not carry;
the full source trace,
the quoted `proc(5)` rule,
and the arms measured on `7.0.0-28-generic` are in
[the procfs record](a-procfs-of-its-own-is-refused-in-the-gates-container.md),
under its section `A kernel without the subset=pid exemption refuses both views, and the gate's Ubuntu 26.04 is one`.

Two layers meet to make the procfs controls fail in the suite's container,
and the second is the container's own:
the kernel's rule on a non-initial user namespace,
and the engine's masking of the container's `/proc`.
On the machine itself,
outside the container,
that `/proc` carries none of the engine's overmounts,
and the four controls mount their restricted procfs and pass
(`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:147`).

A separate container layer hides `statmount(2)` from any caller:
Podman 6.2's default seccomp profile answers `ENOSYS` to unlisted `statmount(2)` and `listmount(2)`.
That is the same errno an old kernel answers,
which is why the gate derives its own profile and states the allowance;
[the statmount seccomp record](podman-default-seccomp-blocks-statmount-in-a-container.md)
holds the source lines and the derived profile.
The gate's own history with that control,
including the fix `ada7a937b0`,
is in [the gate record](git-policy-cli-container-gate-on-a-zfs-host.md).

## Verification

Versions under test:
`Ubuntu 22.04.5 LTS` with kernel `5.15.0-186-generic`,
`Ubuntu 24.04.4 LTS` with kernel `6.8.0-136-generic`,
`Ubuntu 26.04 LTS` with kernel `7.0.0-28-generic`
and `podman version 6.2.1` from the static release the gate preparation installs.
The whole gate ran on a rented machine of the gate's size and was destroyed after.
The package record gives its stage lengths,
test counts,
memory high-water mark,
and cost
(`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:88`),
and the later whole gate of 2026-12-11 gives its own counts and the four controls' count
(`package/git-policy/cli/doc/the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md:134`).

The harness for the three kernel reads is one C program.
It names its own constants so it compiles on the older images' headers,
and it reads `NS_GET_ID` on `/proc/self/ns/mnt`,
the unique mount number of `/` through `statx(2)`,
and `statmount(2)` with the root and source masks:

```c
// three-kernel-reads.c
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/syscall.h>
#include <unistd.h>

#define NSIO 0xb7
#define NS_GET_ID _IOR(NSIO, 13, uint64_t)
#define STATX_MNT_ID_UNIQUE 0x00004000U
#define MNT_ID_REQ_SIZE_VER0 24U
#define STATMOUNT_MNT_ROOT 0x00000008U
#define STATMOUNT_SB_SOURCE 0x00000200U

#ifndef SYS_statmount
#define SYS_statmount 457
#endif

struct mnt_id_req {
  uint32_t size;
  uint32_t spare;
  uint64_t mnt_id;
  uint64_t param;
};

static uint32_t u32_at(const unsigned char *bytes, size_t offset) {
  uint32_t value;
  memcpy(&value, bytes + offset, sizeof(value));
  return value;
}

static uint64_t u64_at(const unsigned char *bytes, size_t offset) {
  uint64_t value;
  memcpy(&value, bytes + offset, sizeof(value));
  return value;
}

int main(void) {
  int fd = open("/proc/self/ns/mnt", O_RDONLY);
  uint64_t id = 0;
  int ret = ioctl(fd, NS_GET_ID, &id);
  printf("NS_GET_ID ret=%d errno=%d (%s) id=%llu\n", ret, ret < 0 ? errno : 0,
         ret < 0 ? strerror(errno) : "ok", (unsigned long long)id);
  close(fd);

  unsigned char stx[256] = {0};
  long answered = syscall(SYS_statx, AT_FDCWD, "/", 0, STATX_MNT_ID_UNIQUE, stx);
  if (answered < 0) {
    printf("statx ret=%ld errno=%d (%s)\n", answered, errno, strerror(errno));
    return 0;
  }
  if ((u32_at(stx, 0) & STATX_MNT_ID_UNIQUE) == 0) {
    printf("statx mask=0x%x has no unique mount number\n", u32_at(stx, 0));
    return 0;
  }
  struct mnt_id_req req;
  memset(&req, 0, sizeof(req));
  req.size = MNT_ID_REQ_SIZE_VER0;
  req.mnt_id = u64_at(stx, 144);
  req.param = STATMOUNT_MNT_ROOT | STATMOUNT_SB_SOURCE;
  unsigned char buf[512 + 1024] = {0};
  long mounted = syscall(SYS_statmount, &req, buf, sizeof(buf), 0);
  if (mounted < 0) {
    printf("statmount ret=%ld errno=%d (%s)\n", mounted, errno, strerror(errno));
    return 0;
  }
  uint64_t mask = u64_at(buf, 8);
  const char *str = (const char *)buf + 512;
  const char *root = (mask & STATMOUNT_MNT_ROOT) ? str + u32_at(buf, 104) : "";
  const char *source = (mask & STATMOUNT_SB_SOURCE) ? str + u32_at(buf, 124) : "";
  printf("statmount mask=0x%llx root=\"%s\" source=\"%s\"\n",
         (unsigned long long)mask, root, source);
  return 0;
}
```

Run the harness on the machine under test with:

```sh
# three-kernel-reads.c, compiled and run on the machine whose kernel is being read
cc -O2 -o three-kernel-reads three-kernel-reads.c
./three-kernel-reads
```

On this workstation,
kernel `7.3.8-1-cachyos`,
the harness answered `NS_GET_ID ret=0 errno=0 (ok)`
and `statmount mask=0x208 root="/"` with a source string.
In a default Podman container on the same host,
the same binary answered `NS_GET_ID ret=0 errno=0 (ok)`
and `statmount ret=-1 errno=38 (Function not implemented)`,
which is the seccomp layer of
[the statmount seccomp record](podman-default-seccomp-blocks-statmount-in-a-container.md),
not the kernel.

The procfs arm is one shell line inside a container of the gate's image and bounds
(`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`):

```sh
# the restricted procfs arm of container-procfs-arms.sh
unshare --user --map-root-user --pid --fork --mount --propagation private \
  sh -c 'mount -t proc -o subset=pid proc /proc'
```

### Patterns that work

- On this workstation's kernel `7.3.8-1-cachyos`,
  `NS_GET_ID` returned an id,
  `statmount(2)` returned mask `0x208` with the mount's root and source,
  and the tmpfs arm of the procfs script answered `TMPFS_MOUNTED` with exit 0.
- On the chosen `Ubuntu 26.04` image,
  kernel `7.0.0-28-generic`,
  `NS_GET_ID` returned an id and `statmount(2)` returned mask `0x208` with source,
  so `a_tasks_namespace_answers_its_id_or_this_kernel_has_none` and
  `the_kernel_names_the_source_of_one_mount_by_its_unique_number` passed in the suite's container
  (`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:128`).
- On a rented machine made from `Ubuntu 26.04`,
  the four procfs controls ran on the machine outside the containers
  and answered `4 of 4 passed`
  (`package/git-policy/cli/doc/the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md:152`).

### Patterns that fail

- `Ubuntu 22.04` with kernel `5.15.0-186-generic`:
  `ioctl(NS_GET_ID)` on `/proc/self/ns/mnt` answered `ENOTTY (25)`,
  and `statx(2)` reported no unique mount number,
  so `statmount(2)` could not be asked
  (`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:42`).
- `Ubuntu 24.04` with kernel `6.8.0-136-generic`:
  `NS_GET_ID` answered `ENOTTY (25)`,
  and `statmount(2)` answered mask `0x8` with an empty source
  (`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:46`).
- `Ubuntu 26.04` with kernel `7.0.0-28-generic`,
  inside a container of the gate's bounds:
  `mount -t proc -o subset=pid proc /proc` answered
  `mount: /proc: fsmount() failed: VFS: Mount too revealing.` and exit 32,
  and a full procfs mount was refused the same way.
  The four procfs controls' child exits 101 at
  `a procfs of this PID namespace is mounted at /proc: Operation not permitted (os error 1)`
  (`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:139`).
- Any kernel with `statmount(2)` in a default Podman container:
  `statmount(2)` answers `ENOSYS` (errno 38) under the default seccomp profile
  (`doc/troubleshooting/podman-default-seccomp-blocks-statmount-in-a-container.md`).

## Verified workarounds

### 1. Make the gate machine from the catalogue image whose kernel answers the calls

The gate chooses `RENTED_GATE_GUEST_IMAGE = 'Ubuntu 26.04'`
and passes it as `--guest-image` on the cloud backend
(`package/git-policy/cli.container-tests/src/rented_options_machine_image.rs`).
Every gate call prints the image and the kernel release it read from the machine
(`package/git-policy/cli.container-tests/src/remote_verdict_gate.rs`).

Tradeoffs:
- The provider moves a catalogue image without asking,
  so the image name is a choice and the kernel release read after preparation is the measurement.
- Only the cloud catalogue takes the name.
  `Beam` and `libvirt` boot their own default `Ubuntu 24.04` image,
  whose kernel `NS_GET_ID` and `statmount(2)`'s source may lack;
  the kernel line says what that machine runs,
  and controls written for an absent call print `CONTROL NOT RUN`.
- The four everyday rented actions keep the recipe's default image,
  because their controls read none of the three calls;
  moving them would change a measured preparation for no answer they lack.

### 2. Run the four procfs controls on the rented machine itself

The gate's own program runs the four controls on the machine,
outside the suite's container,
before that container starts
(`package/git-policy/cli.container-tests/src/remote_prepare_pid_controls.rs`).
It runs each control as the machine's ordinary account through one `cargo nextest` call
with the control's name as its only filter,
and counts it as passed only when nextest's own `PASS` line names it exactly once
and nothing failed
(`outcome_of` in the same file).
The suite's image states that the four ran there with `CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE=1`
(`package/git-policy/cli/bin/native-test-containerfile.ts:134`),
and the crate covers exactly the four names
(`package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/the_statements_of_the_run.rs:49`).
The gate's verdict reads the step's `PID NAMESPACE CONTROLS RAN: 4 of 4` line,
and a gate whose log holds no such line or a count below four is not green
(`pid_namespace_controls_ran` in `package/git-policy/cli.container-tests/src/rented_options_summary.rs`).

Tradeoffs:
- The four controls no longer run inside the container's bounds,
  seccomp profile or network namespace.
  They run on the machine itself,
  so they prove the product path there and not a container's.
- The step runs before the suite's container,
  and cost 306 s before the gate program wrote its first line on 2026-12-11
  (`package/git-policy/cli/doc/the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md:162`).
- The suite's container prints four `PID NAMESPACE CONTROL NOT RUN` lines,
  each naming the step on the machine as the place the control ran
  (`package/git-policy/cli/doc/the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md:233`).
- Only those four names are covered,
  so a fifth control that asks to mount a procfs is not acknowledged and runs as it would anywhere else.

### 3. Derive the container seccomp profile with `statmount(2)` and `listmount(2)` allowed

The gate derives its container seccomp profile from the host's own profile,
adds `statmount` and `listmount` to the mount allow rule,
and states the allowance with `CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1`
([the statmount seccomp record](podman-default-seccomp-blocks-statmount-in-a-container.md)).

Tradeoffs:
- The gate needs the host's profile file to be readable.
- The derived profile lives in the run's evidence folder and goes when that evidence goes.
- A host whose profile already allows both calls is given its own file unchanged.
- The profile belongs to the host's container-common package;
  the gate copies it and does not own it.

### 4. State the absence on a kernel without the calls

Where a machine's kernel lacks `NS_GET_ID`,
`a_tasks_namespace_answers_its_id_or_this_kernel_has_none` reports `CONTROL NOT RUN`,
with the refusal
(`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/taskless_namespace_walk_tests.rs:280`),
and where `statmount(2)` reports no source,
`the_kernel_names_the_source_of_one_mount_by_its_unique_number` reports `STATMOUNT SOURCE CONTROL NOT RUN`
(`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_standing_mount_source_tests.rs:207`).

Tradeoffs:
- The control then proves the refusal path and not the kernel call;
  the gate on the chosen image is where the call is proved.
- On a machine of the recipe's default image the walk control names `ENOTTY`,
  while the gate's machine on `Ubuntu 26.04` prints no such line.

## What does not work

- Capabilities,
  `--privileged`,
  `--security-opt seccomp=unconfined`,
  `--security-opt apparmor=unconfined` and `--security-opt label=disable`
  do not let a user namespace mount a full or a restricted procfs in the container:
  the kernel's check is about the mount namespace's user namespace and the masked paths.
  `--pid=host` refuses the start with `Error: cannot add init binary as PID 1 (PID namespace isn't private)`.
  The full arms are in [the procfs record](a-procfs-of-its-own-is-refused-in-the-gates-container.md).
- `--cap-add=SYS_ADMIN` and `--cap-add=ALL` leave `VFS: Mount too revealing` in place.
- Unmounting the engine's overmounts in a namespace of the process's own fails with `umount: /proc/sys: not mounted.`,
  because those mounts are locked.
- Writing the namespace counter `/proc/sys/kernel/ns_last_pid` meets `Read-only file system`;
  it is the container's counter and not the new namespace's.
- `set_tid` in the container's PID namespace with only a user namespace of the process's own
  answers `Operation not permitted`,
  because the capability is asked of the user namespace that owns that PID namespace.
- `--security-opt unmask=ALL` makes the procfs mount succeed,
  but it hands the container's root the machine's writable `/proc/sys`,
  `/proc/kcore`,
  `/proc/keys`,
  `/proc/timer_list`,
  `/proc/sched_debug` and `/proc/scsi`,
  while the engine stays rootful.
  The round on issue 6839 measured it and did not take it,
  and the issue 6855 record leaves it untaken and names it for the project's owner
  (`package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:152`).
- A newer catalogue image with the `subset=pid` exemption was not available on 2026-12-02:
  this workstation's `7.3.6-3-cachyos` has it,
  while the catalogue's newest Ubuntu image booted `7.0.0-28-generic`.
  Waiting for a newer image or building a kernel into an image of the project's own is laid out in the issue record.
- A rootless engine on `7.0.0-28-generic` was not measured:
  the exemption is the kernel's and not the engine's mode,
  so a rootless container meets the same rule over the same masked paths.
  A rootless engine also needs `uidmap`,
  an `io`-controller delegation and a login session before `--blkio-weight` is accepted.
- Selecting `Ubuntu 22.04` or `Ubuntu 24.04` as the gate image cannot answer `NS_GET_ID`,
  and `Ubuntu 22.04` cannot even ask `statmount(2)`
  because its `statx(2)` reports no unique mount number.

## Upstream filing decision

Nothing is filed and no draft is kept.
`.out-of-scope/` was read:
no file there exempts the Linux kernel,
Ubuntu images,
or Podman container profiles.
Its only Podman mention,
`.out-of-scope/cargo-workspace.md:17`,
is about building an app package inside a Fedora Podman container.

1. Is it really upstream's fault?
   No.
   Each answer is the version's documented behavior:
   Linux 6.8 predates `NS_GET_ID` and `STATMOUNT_SB_SOURCE`,
   Linux 7.0.0-28 predates the `subset=pid` visibility exemption,
   Podman's default profile lists neither `statmount` nor `listmount`,
   and the provider's catalogue image is the provider's.
   The workaround is the gate's choice of image and of where its four procfs controls run.
2. Can upstream fix it?
   The kernel and Podman already have later releases or series that add the calls,
   the field,
   the exemption,
   and the two names.
   No upstream defect is claimed.
3. Are they supporting this use case?
   The kernel documentation names `subset=pid` as the way in,
   and this workstation's later kernel carries the exemption.
   No request to support the older kernel is made.
4. Would the repo welcome our contribution?
   Not reached,
   because no filing or patch is proposed.
5. Will they likely fix it?
   Not reached;
   no tracking search was run because no draft exists.
6. Have we prototyped a minimal upstream fix?
   Not reached.
   The change is a configuration choice at this repository's boundary:
   the gate image,
   the four controls' step on the machine,
   and the derived seccomp profile.

The Podman seccomp profile's own filing audit,
including the LLM-policy constraint that keeps its draft unfileable,
is in [the statmount seccomp record](podman-default-seccomp-blocks-statmount-in-a-container.md).
