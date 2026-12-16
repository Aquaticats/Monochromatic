# Whether our work on Beam runs in a sandbox or a container

Status:
unapproved and non-final.
The owner asked on 2026-12-16 whether the work we rent on Beam can run in a
container or a sandbox instead of a virtual machine.
A run wrote this page on 2026-12-16;
the owner declares completion.
What is done:
the five steps of this package were measured on Beam's three ways,
on the same commit (`271520d426d`) and the same tier (spot, 8 vCPUs, 16 GiB),
and the failures of each way were compared with the virtual machine's.
What is checked:
real Beam machines and sandboxes made by the run,
the logs of every step,
and the source of the package where a failure is named.
What is open:
the warm prepared state of the virtual-machine way,
the whole gate of the plain container way,
and the recommendation between the three ways.
Section "Next measurements" lists what this page still omits.

## The three ways

Beam's three ways were asked for on the spot tier first, then shared, then
performance; every create the run made was accepted on spot at 8 vCPUs and
16 GiB. The virtual machine is the way this package uses today:
`beam vm new --cpu 8 --memory 16384 --cpu-tier spot --no-desktop --no-ssh`.
The plain sandbox is a container (`Sandbox(use_vm=False)`), and the virtual
sandbox is `Sandbox(use_vm=True)`. The two sandboxes were created with
`Image(base_image="ubuntu:24.04")` so that their distribution matches the
virtual machine's Ubuntu 24.04.5, and with 8 CPUs and 16 GiB. The virtual
machine boots kernel 6.18.64 and Ubuntu 24.04.5. The virtual sandbox boots
the same kernel 6.18.64 on Ubuntu 24.04.5, but its `/dev` lacks
`stdin`, `stdout`, `stderr` and `fd`. The plain sandbox boots gVisor's kernel
`4.19.0-gvisor` on Ubuntu 24.04.5, and its root filesystem is 9p.

The sandboxes run as root only, with no `ubuntu` account, `curl` or `nft`.
The shared preparation this package runs on a rented machine needed four
extra lines on both sandboxes: create the `ubuntu` account, install `curl`
and `nftables` before the preparation, and link
`/dev/{stdin,stdout,stderr,fd,core}` to `/proc/self/fd/*` and `/proc/kcore`.
Without `/dev/stdin`, `nft` fails and `podman build` cannot set up its
network; without `/dev/stderr`, one executable test fails;
without `/dev/stdin` on the container way a test that reads `Git`'s standard
error fails as well. Those links and packages are preparation a virtual
machine image already carries.

## What ran, and what failed

All five steps were run on the commit named in the status on the three ways,
with the package's own preparation and its own cargo and nextest lines.
The cold figures below are the step's own log, before any prepared image or
snapshot was used. The virtual-machine way is the comparison arm.

### On the virtual machine

- `check` passed; total 115.5 s, cargo's check 29.6 s and the sidecar check
  that follows it included in the total.
- `clippy` passed; total 104.1 s, cargo's compile 98 s.
- `test` ran 12,562 tests: 12,350 passed, 212 failed, 55 skipped.
  The run took 314.4 s, of which nextest's own summary took 203.4 s.
- `test:binary` ran 1,616 tests: 1,566 passed, 50 failed, 10 skipped.
  The run took 324.0 s, nextest's summary 236.9 s.
- Of the 212 library failures, 210 name a btrfs fixture root the Beam kernel
  does not offer (it has no btrfs support); the other two are timing tests
  (`maintenance_run::the_awaited_face_answers_what_the_synchronous_face_answers`
  and `add_fill_conversion_write::a_converted_path_holds_gits_bytes_after_the_conversion_write`)
  that a bounded rerun over the four disputed names passed on the virtual
  machine. All 50 executable failures name the same missing btrfs root.
- The four PID-namespace controls that the gate runs on the machine itself
  passed: 4 of 4.

### On the virtual sandbox (`use_vm=True`)

- `check` passed; total 119.1 s, cargo's check 84 s and the sidecar 29.9 s.
- `clippy` passed; total 62.4 s, cargo's compile 61 s.
- `test` ran 12,562 tests: 12,348 passed, 214 failed, 55 skipped.
  The run took 359.6 s, nextest's summary 240.0 s.
- `test:binary` ran 1,616 tests: 1,566 passed, 50 failed, 10 skipped.
  The run took 319.6 s, nextest's summary 267.4 s.
- The 50 executable failures are exactly the virtual machine's 50.
  The library failures are the virtual machine's 212 plus three that a
  filtered rerun reproduced:
  `worktree_removal_leftover_folder::a_replaced_folder_is_not_the_recorded_leftover`,
  `worktree_removal_leftover_folder::a_folder_replaced_after_the_second_look_is_not_removed`
  and
  `typed_configuration_values::a_configured_trace2_target_declines_and_an_inactive_one_does_not`.
  The first two fail because the filesystem reuses the removed directory's
  inode at once, so the recorded device and inode match the person's new
  folder and the removal treats it as the old leftover. The third fails
  because `/dev/stderr` is missing; its failure names
  `normalTarget = /dev/stderr: Git's standard error is ""`.
- A fourth difference, `an_overflowing_number_over_every_documented_key_declines_or_equals_git`,
  failed in the whole run and passed in the filtered rerun.
- The four PID-namespace controls passed, 4 of 4.

### On the plain container sandbox (`use_vm=False`)

The plain sandbox is gVisor, and it refuses three system calls this package's
code and controls use: `openat2(2)` answers `ENOSYS` (`Function not
implemented`, errno 38), `mount_setattr(2)` answers `ENOSYS`, and mounting a
tmpfs as root without a user namespace answers `EACCES` (a tmpfs inside a
user and mount namespace works). Its root is 9p, which its own controls name
when they refuse a lock on it. The run's positive control was the same probe
on the virtual machine and the virtual sandbox, where `openat2(2)` returned
a file descriptor and `mount_setattr(2)` returned `EINVAL` rather than
`ENOSYS`.

- `check` passed; total 153.2 s, cargo's check 40.1 s and the sidecar check
  included. No control ran in this step.
- `clippy` passed; total 71.0 s, cargo's compile 69 s.
- `test` ran 12,562 tests: 11,555 passed, 1,007 failed, 55 skipped.
  The run took 519.8 s, nextest's summary 416.1 s. The virtual machine's 210
  btrfs failures are among them; 797 further tests fail only in the plain
  sandbox. The extra failures cluster on `openat2`: every operation that
  walks a folder below a held directory (`openat2` with `RESOLVE_BENEATH`)
  answers `Function not implemented`. The failing controls include the
  worktree conversion, trash, removal and ignored-file copy families, the
  stale reference-lock and service-commit controls, the held-folder removal
  arms and the hook and lock-holder controls. Controls that start a child or
  make a mount namespace also fail where gVisor refuses the call or its
  timing differs; the plain sandbox's log names every failing test.
- `test:binary` ran 1,616 tests: 1,402 passed, 211 failed, 3 timed out,
  10 skipped. The run took 1,267.6 s, nextest's summary 990.3 s. The virtual
  machine's 50 btrfs failures are among them; 160 further executable tests
  fail only in the plain sandbox, and 3 more time out. They include the
  `a_start_that_takes_no_lock`, `commit_timing`, `commit_when_the_service_stops`,
  `convert`, `discard`, `fault_limits`, `fault_remote`, `fault_trace` and
  `worktree_*` families; the failure names the same `openat2` refusal, a 9p
  lock refusal, signal and child-process timing differences, and in one
  control an out-of-memory exit (`Cannot allocate memory`).
- The four PID-namespace controls passed, 4 of 4, as they run on the machine
  outside any container.

## How one would notice a skipped test

The package has one shape for a missing facility: a control fails unless the
run sets an acknowledgement variable, and with the acknowledgement the control
prints one line naming itself and passes. The plain container sandbox cannot
honestly acknowledge `openat2`, `mount_setattr` or tmpfs, because the
package's code depends on them: 797 library controls and 160 executable
controls fail, rather than skip, which is the loud shape. A future container
runtime that hides a refusal as a skip would still print the control's own
`NOT RUN` line only when the gate runs with `--success-output=final`; without
that flag a skipped control is invisible in a green run. The three ways were
all run with the package's own `--no-fail-fast`; nextest's summary prints
the skipped count, and the gate's `native-rented-gate-summary.ts` turns a
control that printed `NOT RUN` into a red line only when the log holds the
success output. The virtual sandbox's three extra failures are loud failures,
not skips; the missing `/dev/stderr` and inode reuse would be silent only if
a control stopped asserting them.

## What a prepared image, snapshot or volume keeps

The plain container and the virtual sandbox can both be saved as an image
from the sandbox filesystem; the virtual machine keeps its disk across a
stop and its memory across a pause, and can fork a snapshot. The cold
preparation measured 202.0 s on the virtual machine, 258.0 s on the virtual
sandbox and 182.1 s on the plain container (a second cold preparation on
the plain container took 264.4 s, and a first one 124.2 s, so the container
preparation varies with the machine's network and processor). The
preparation is the same install of packages, Git, OpenSSH, the Rust
toolchain and `cargo-nextest`; the sandboxes paid the extra lines named in
"The three ways". The warm figures and the cost of each persistence
mechanism are still being measured.

## Recommendation

The recommendation for each of the five steps, with the reason between each
pair of neighbours, is being written after the warm and gate measurements.
The plain container sandbox is not a candidate for `test`, `test:binary` or
the gate while gVisor lacks `openat2(2)` and cannot run containers of its own;
the virtual sandbox is a candidate beside the virtual machine, with the two
filesystem and `/dev` differences named in its section. The gate had not yet
run to its containers on either sandbox when this draft was written.

## Next measurements

- Run the whole gate on the virtual machine and on the plain container, and
  run the virtual sandbox's gate again after its preparation supplies the
  missing `/dev` links and `nftables`.
- Measure warm starts and warm steps from a prepared image, a snapshot and a
  volume on each way, and the start until the first command repeatedly in
  turns, so the ratios carry their ranges.
- Record the recommendation for each of the five steps, the reason between
  each two neighbours, and the size of the change `mvm` and the gate would
  need if a sandbox way were chosen.
