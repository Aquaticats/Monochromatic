# A clone holder still in `/` on systemd `262.2-1-arch`

Codex checked this on 2026-12-11T19:32:11-05:00 in a disposable CachyOS guest.
The repair affects the guest test.
This account is unapproved pending owner review.

## Symptom

`zfs_removal_force_guest_a_holder_the_command_may_end_arm` printed `holder-word=(sleep)`.
Its saved working directory was `/` when the test expected
`/root/removal-force-arm-17/checkout/.claude/worktrees/fix-flaky-test`.
The test captured that sample before it invoked removal and asserted it after cleanup.
The actual removal with two forces returned zero,
ended the holder,
spared the bystander and destroyed the test clone.

## Cause

At `90cd4eb6c4`,
`binary_zfs_removal_force_guest_holders_tests.rs:1926` to `:1931` accepted a process as soon as it appeared in the unit.
It then waited for the manager client to exit.
The guest's service type was the default `simple`.

```rust
//! `binary_zfs_removal_force_guest_holders_tests.rs` at `90cd4eb6c4`.
held = the_units_processes(THE_ENDABLE_HOLDERS_UNIT)
    .first()
    .copied();
if held.is_some() {
    break;
}
```

At line 2070 this read could catch the child before it entered the requested folder.

```rust
//! `binary_zfs_removal_force_guest_holders_tests.rs` at `90cd4eb6c4`.
let holder_at: Option<PathBuf> = std::fs::read_link(format!("/proc/{held}/cwd")).ok();
```

The systemd `v262.2` source explains the ordering in `man/systemd-run.xml:92` to `:100`.
The service manager can acknowledge a simple service once it creates the child.
With `--service-type=exec` it waits for the child to execute the program.
The guest's `systemd-run --help` lists that option.
The working directory is set by the time the program starts.

## Verification and remedy

In an isolated guest of its own,
with the checkout test's mount namespace and working directory available,
the test now waits for successful execution,
then reads the sole process from the service's control group.
The same assertion still requires the process's actual working directory to equal the clone slot.
The guest test still checks who was stopped and which process number the command reported.
It also checks that the bystander survived and the clone was removed.

The following probe uses the same guest manager.
Run it only in a disposable guest with `/root/checked-slots` present.
Its temporary service exits on its own if the probe is interrupted.

```sh
# package/git-policy/cli/doc/when-the-guest-reports-a-holder-before-it-enters-the-clone.md
systemd-run --quiet --unit=holding-a-test-folder --collect --service-type=exec \
  --working-directory=/root/checked-slots /usr/bin/sleep 60
pid=$(systemctl show --value --property=MainPID holding-a-test-folder.service)
readlink "/proc/$pid/cwd"
cat "/proc/$pid/comm"
systemctl stop holding-a-test-folder.service
```

The working directory was `/root/checked-slots` and the name was `sleep`.
Giving the same service type a missing working directory and `/usr/bin/true` returned status 1.
The corrected Nextest case at `5a1e117b36` reported `holder-word=sleep` and passed.
The unit ended with `ActiveState=inactive` and `MainPID=0`.
No pool remained imported.

## Limits

The holder can still exit after startup.
The removal and cleanup checks are necessary.
Waiting only for a control group entry or adding a delay gives no proof that the executable started.
There is no systemd defect to report.
The test had assumed a stronger guarantee than the default service type provides.
