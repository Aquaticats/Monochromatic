# Git 0.6.1-alpha.72 doctor mistakes a mounted ZFS worktree for a misplaced folder

## Symptom

At 2026-12-12T10:29:18+00:00,
Codex ran `git monochromatic-git-policy-cli doctor` on an encrypted guest after an unattended boot.
It printed `zfs: slot-identity: finding` and advised “attach the clone to a folder on the checkout's own filesystem”.
The clone was already attached at its recorded slot.
This record is unapproved.

## Root cause

At release commit `970a3037e5`,
the doctor report under `package/git-policy/cli/src/the_doctor_report_of_your_setup/`
checked the folder with the same walk used to hold an uncovered slot.
The source under `the_facts_of_this_machine_the_zfs_route_report_reads` retained the refusal.

```rust
// the_store_and_the_identities.rs:511
let refusal: Option<CloneSlotRefusal> = hold_clone_slot_under_root_control(&request).err();
```

The check in `the_doctor_report_of_the_zfs_route` used the walk's advice for the mount boundary.

```rust
// identity_checks.rs:245
finding(walk.component.clone(), walk.message())
```

The live mount covers the recorded folder.
A walk that refuses to cross mounts cannot check the covered inode by reading the visible clone.

## Verification

The service attached the expected clone under a private checkout.
Codex checked its GUID,
mount source,
Git registration,
binding and files before the report.
After unmount,
the same slot passed and had its original device and inode.
A second clone with all nine grants triggered the same finding while mounted.
The [removal refusal](git-zfs-removal-suggests-a-holder-for-a-permission-error.md) is a separate issue.

## Mounted slot check on 2026-12-12T11:13:40+00:00

The released `0.6.1-alpha.72` and the candidate at `15dc79f23b` inspected the same guest mount.
Only the candidate reported the underlying directory as unknown and named the verified clone.
Commit `2348ce3d18` repeated that result with a held snapshot.
The report left the file and snapshot intact.
The controls keep a finding for incomplete evidence,
an unexpected dataset or more than one mount at the slot.
No attachment check changed.

## Verified workarounds

In the guest,
`findmnt --mountpoint` and `zfs get guid` identified the visible clone.
The uncovered slot was checked separately after unmount.
A mount source alone cannot verify the directory it covers.

## What does not work

Giving the user both missing checkout grants and the missing clone grant did not clear this diagnostic.
Replacing a slot record without proving what is under the mount risks adopting the wrong folder.
