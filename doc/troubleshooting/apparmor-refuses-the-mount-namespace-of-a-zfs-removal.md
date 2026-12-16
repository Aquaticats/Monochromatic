# Git wrapper 0.6.1-alpha.97 cannot read its mount namespace during confined ZFS removal

Codex reproduced this in a disposable encrypted CachyOS guest at 2026-12-13T17:12:47+00:00.
Kernel `7.3.5-1-cachyos`,
OpenZFS `2.4.4-1` and the `zed` AppArmor profile in enforce mode were in use.
This working record awaits owner review.
The installed release still has the original reader.

## Symptom

The event handler could attach a clone.
When the same account ran `git worktree remove`,
the unmount receipt identified the failing step.

```text
step=namespace: namespace: namespace answered Permission denied (os error 13) (errno 13).
Nothing later in the unmount ran, so the mount stays where it was and the receipt names this step.
```

The guest audit log at `/var/log/audit/audit.log` contained these fields for the confined handler.

```text
operation="getattr" class="file" info="Failed name lookup - disconnected path" error=-13 profile="zed" name=""
```

Check the receipt as well as the audit event.
The same audit text can occur when the handler inspects other processes.
A refusal to start the handler or to bind the staging folder has a different cause.

## Root cause and control

The handler must bind the staged record to the mount namespace in which it was written.
In the [unmount code][unmount] before `d2c1063856`,
`staging_calls.rs:340` asked for metadata on the namespace.

```rust
// staging_calls.rs
let facts: std::fs::Metadata = std::fs::metadata(MOUNT_NAMESPACE_PATH)
```

A guest probe read both the calling process's and PID 1's mount namespace.
Outside the profile,
`stat` gave device `7` and inode `4026531832` for both.
Inside it,
both calls returned `Permission denied`.
Reading the proc directory did not make the namespace object itself a connected pathname.
The installed `apparmor.d(5)` manual warns that `attach_disconnected` can introduce aliases.
The profile did not get that flag.

The same probe held the namespace with `O_PATH`,
checked the filesystem type,
read the filesystem ID and read the inode from the held descriptor's information.
Both arms gave the same device and inode as the unrestricted metadata call.
As a positive control the user namespace gave inode `4026531837` in each arm.
These values identify this guest run only.

## Correction

In the [unmount code][unmount] at `3767de8ef1`,
`staging_calls_the_handles.rs:80` keeps the descriptor open through both reads.

```rust
// staging_calls_the_handles.rs
let device: u64 = namespace_device(&held)?;
let path = std::path::Path::new("/proc/self/fdinfo").join(held.as_raw_fd().to_string());
let details: String = read_plain_text(&path)?;
let inode: u64 = descriptor_inode(&details)?;
```

The reader checks for a namespace filesystem and a single nonzero `ino:` field.
The mount ID in `fdinfo` is a different value.
The filesystem ID supplying the device is a Linux implementation detail.
Recheck it against the unrestricted metadata call on a new kernel.
Retain the boot and namespace checks on recovery.
The kernel comparison on this machine does not establish every platform's behavior.

## Verification and recovery

On the guest the patched handler at `d2c1063856` completed the interrupted removal.
A fresh add and removal also succeeded with the published client.
With a process holding the tracked file open,
the command refused and put the clone back.
After the file closed the retry removed the clone,
its origin snapshot and the worktree registration.
These tests also exposed an independent missing staging claim in the released client.

The Kubernetes controls deliberately removed the filesystem and duplicate-inode guards.
Both corresponding tests failed and then passed after restoration.
At `3767de8ef1` the Kubernetes selection passed 338 checks and Clippy.
On the workstation five controls passed in the namespace selection,
including a covered slot during reattachment and a real holder.
The unprivileged Kubernetes pod had refused `unshare` with `Operation not permitted`.

For an affected checkout,
keep the mounted worktree,
the claim and the handler's records.
Check the mount source and inspect `git monochromatic-git-policy-cli doctor`.
Retry through the normal wrapper after installing a verified handler containing the correction.
An old release can still report this refusal until the handler itself has been replaced.
Do not delete the staging folder by hand or unconfine the event daemon.

## Upstream filing decision

No upstream issue was filed.
The local code asked for information through an interface this confined process could not use.
The probe identified an alternative without relaxing the profile.
There is no demonstrated kernel or AppArmor defect in that result.

[unmount]: ../../package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/
