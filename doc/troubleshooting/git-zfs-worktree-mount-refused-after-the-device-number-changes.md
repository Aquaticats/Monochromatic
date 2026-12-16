# Git wrapper 0.6.1-alpha.71 refuses ZFS worktrees when the checkout device number changes

## Symptom

Codex observed this in a disposable guest at 2026-12-12T09:21:51+00:00.
This is an unapproved record.
The workstation checkout has not moved.

After importing the same pool,
`reconcile-git-worktree-clone-mounts.service` exited with status 2.
Its journal said “the live folder's device differs from that record (recorded device 62 inode 42,
live device 63 inode 42).”
The checkout was mounted and private.
The key was available.
The clone still requested a mount,
but the service published no readiness and left the clone unmounted.

Check the identity of the underlying directory only when the clone is unmounted.
When the clone is mounted,
the path shows the root of the clone itself.

## Root cause

The kernel assigned the checkout a different device number.
The recorded and live numbers diverged without a change of pool GUID,
checkout GUID,
clone GUID,
parent inode,
slot inode,
owner or permissions.
The same device number is useful when comparing two live descriptors within one mount.
The guest shows why it can differ across two mounts of one dataset.

In the released sources,
`boot_reconcile_mode.rs:193` to `199` checks the parent before publishing readiness.
Look under `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/`
in `running_the_root_handler_and_the_sweep_it_begins/`.

```rust
// boot_reconcile_mode.rs:195
record_or_check_the_parent(facts.checkout.as_path(), places.store.as_path())
    .map_err(|reason| return format!("{said}\n{reason}"))?;
```

The attachment sources are in
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/attaching_a_zfs_clone_folder/`.
The parent comparison returns a refusal for any difference.

```rust
// slot_identity_store_publication.rs:336
let fields: Vec<CloneFolderField> = recorded.differences(walked);
if fields.is_empty() {
    return Ok(());
}
```

The recorded device contributes a difference even when all the other fields agree.

```rust
// clone_folder_identity.rs:185
if self.device != other.device {
    moved.push(CloneFolderField::Device);
}
```

The attach also compares the retained parent and slot separately.
The two calls are in `clone_slot_walk_to_the_slot.rs:162` and `174`.

```rust
// clone_slot_walk_to_the_slot.rs:162
let parent_fields = recorded_parent.differences(&parent_identity);
```

```rust
// clone_slot_walk_to_the_slot.rs:174
let slot_fields = recorded_slot.differences(&slot_identity);
```

## Verification

Use a disposable encrypted guest with the [boot setup][setup],
a separate cache dataset and one mounted managed worktree.
The measured guest ran CachyOS kernel `7.3.8-1-cachyos`,
ZFS module `2.4.5-1` and the released Linux `x86_64` wrapper.
These read-only checks use the paths and names of that fixture.

```bash
# Guest only. Read a parent, an unmounted slot and the records of both.
checkout=/home/ubuntu/zed-release/checkout
slots=/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities
slot=autostart71
zpool get -H -o name,value guid zfsrelease
zfs get -H -o name,property,value guid,mounted,keystatus zfsrelease/ROOT/home/monochromatic-git-checkout
container=zfsrelease/ROOT/home/monochromatic-git-worktree-clone-datasets
zfs get -H -o name,property,value guid,mounted,keystatus "$container/$slot"
stat --format='%n %d:%i:%u:%a' "$checkout" "$checkout/.claude/worktrees" "$checkout/.claude/worktrees/$slot"
cat "$slots/.parent" "$slots/$slot"
journalctl --boot --no-pager --unit=reconcile-git-worktree-clone-mounts.service
```

### Cases that passed

- A service stop uncovered the fresh slot at `62:757`.
  Starting the service attached it.
  The tracked file and ignored cache file matched the checkout by SHA-256.
- Exporting and importing the pool with the checkout mounted first preserved device 62.
  The gate attached the clone.
  Mounting the cache first instead produced the refusal,
  and repeating the original order recovered the same clone.
- A full power cycle changed the guest boot ID.
  Manual import,
  key loading and mounting the checkout before the cache restored device 62.
  The clone reattached and its files matched.
  The event daemon had skipped its module check before the import.
  Starting it after import allowed an ordinary removal,
  which deleted the clone and its snapshot even though the cache pin held device 64 and the cache was on 63.

### Cases that failed

- With the cache mounted first after import,
  the checkout had device 63.
  Parent inode 42 and slot inode 757 were unchanged.
  The checkout record,
  parent record,
  slot record,
  binding and cache pin passed checksum verification.
- On two new boots a disposable system service supplied the same exported pool image and key before
  `zfs-mount.service` ran `zfs mount -a`.
  ZED was active.
  The cache received device 54 and the checkout 55.
  A startup probe timeout came first on each boot.
  A new start on each passed the probe,
  then refused device 55 against 62.
  The parent inode was still 42 and the new slot inode still 257.
  The expected dataset GUIDs and the hashes of the saved records matched.
- The [earlier reuse refusal][reuse] is distinct.
  In that case device 62 was unchanged but the slot inode changed from 89 to 280.
  The guard must continue refusing a replaced folder.

## Verified recovery and limits

The following sequence recovered the original mount order in the idle disposable guest.
It assumes a cleanly exported pool with the fixture's backing file present,
a file key and a dedicated cache.
Do not export a workstation pool to try it.

```bash
# Disposable guest after clean export. The saved GUID belongs to that guest's file pool.
zpool import -N -d /opt/zfs-release-fixture -o cachefile=none "$(cat /root/disposable-before-export-guid)"
zfs load-key zfsrelease/ROOT/home/monochromatic-git-checkout
zfs mount zfsrelease/ROOT/home/monochromatic-git-checkout
mount --make-rprivate /home/ubuntu/zed-release/checkout
zfs mount zfsrelease/user-cache
systemctl start reconcile-git-worktree-clone-mounts.service
```

This recovered one fixture.
It does not guarantee a device number.
The automatic provider used another order and other numbers.

### Distinguish a change of device on 2026-12-12T09:54:15+00:00

After the [startup probe](git-zfs-start-probe-timeout-reports-no-step.md) passed on retry,
Codex ran the release and the build at `4edf28c304` against the same checkout.
Device 62 became 55 with the parent inode still 42.
The release advised running setup again.
The newer build said “only the device number changed” and explained why setup still refuses.
Both returned 2.
The worktree remained unmounted and the recorded identities and probe result retained their hashes.
The control for another inode still named the administrator's adoption command.

### Repeat the boot with the release at 2026-12-12T10:33:19+00:00

Codex verified the published x86-64 executable `0.6.1-alpha.72` on both guests.
The freshly recorded checkout kept device 55 and inode 162 for the parent.
At 10:28:44 UTC one passing probe led to an automatic attachment on the original clone.
The parent on the older checkout kept inode 42 while its device changed from 62 to 55.
One passing probe led to a refusal with exit status 2.
This time the journal named both pairs and explained why a repeated setup cannot resolve the difference.
The parent and slot records,
checkout GUID and clone GUID stayed intact.
The device policy remains unchanged.

## What does not work

A restart with the checkout still on the changed device never changed that device or repaired the records.
An available key alone did not produce readiness.
Do not replace a parent or remove a slot record on this evidence.
The [accepted store design][store] keeps the slots across a parent adoption.
A [cache pin][pin] already treats the saved device as diagnostic,
but its source and root inode establish a different boundary.

The refusal belongs to the wrapper.
There is no upstream filing.

## What a changed device should mean at 2026-12-12T09:33:43+00:00

The owner was asked about the behavior of an unchanged checkout across a new mount.
The question concerns only the comparison against a saved record.
Two live observations within one mount must still agree on device.
A different folder or dataset and any change of owner,
permissions or access lists must still refuse.

Codex recommended accepting a different device only with a trusted association between the recorded folders
and the same live ZFS dataset identity.
That requires proof of the mount and its root,
the other folder checks,
and an upgrade path that leaves older records blocked whenever the old evidence cannot prove continuity.
Keeping the present device check and improving the error preserves the current boundary
but prevents automatic attachment on the measured boots.
On 2026-12-12T11:57:43+00:00 the owner chose the [trusted dataset check][store] with a record upgrade.
Keep refusing an older record which cannot prove the association.
The live records have not been rewritten.

## Disposable boot checks at 2026-12-12T12:28:25+00:00

Codex ran the published `0.6.1-alpha.73` and a build of `b9fb6c55d6` without test switches.
The guest used CachyOS `7.3.8-1-cachyos` and OpenZFS `2.4.5-1`.
A fresh copy of the same encrypted pool image was imported on each boot.
Mounting the checkout before the cache changed the device from 55 to 42.
Both executables refused the older parent record from device 55 on device 42.
All three saved record checksums matched,
the clone still requested a mount and it remained unmounted.

A separate fresh installation on the disposable guest let the new writer see the uncovered folders on device 42.
The test archived the old store intact and kept its checksums.
This does not authorize hiding or discarding a real store to get past a refusal.
The new writer recorded inode 162 for the parent and 147 for the slot.
Both files bound the folders to checkout GUID `13020232660654581157`.
Changing the order back brought up device 55 on the next kernel boot.
The startup probe passed,
the service attached the intended clone and the boot published readiness.
The trusted records and the mounted Git pointer,
tracked file and ignore file matched their saved checksums.
The ignored cache file matched the checkout.
The wrapper listed the locked worktree and reported a clean detached checkout.
Stopping the service withdrew readiness and unmounted the clone.
The uncovered slot again had inode 147.

On device 55 the following controls left the clone unmounted and its requested state,
underlying Git pointer and each test's input record bytes unchanged.

- Replacing the directory while preserving its Git pointer and mode changed the inode to 145.
- Changing only the owner or only the mode failed the corresponding comparison.
- An access ACL and a default ACL each failed their own comparison with mode `0755` unchanged.
  The fixture enabled POSIX ACLs for those checks and restored the inherited setting.
- A different recorded GUID for the parent or slot was refused even with device 55 in the record.
  A version 2 slot from device 42 was refused under a proven version 3 parent.
- A bind mount of either folder onto itself preserved its inode but crossed a mount boundary.
- A real ZFS copy of the checkout with the same two inodes and Git pointer failed the live mount source check.

A refusal for one slot can accompany exit status zero and a published readiness record.
Inspect the sweep's per-slot result and the actual mount.
After restoring the original fixtures,
starting the service mounted the clone again.
The checkout and slot passed the same checksum and Git checks.
A separate [doctor start failure](git-doctor-cannot-leave-an-inaccessible-starting-directory.md)
depended on the invoking account's starting directory.
The follow-up private mount tests found that a slave mount could pass a shared-group-only check.
Commit `0fb19ae8a3` also excludes slave and unbindable mounts from the dataset proof.
## Published reboot and propagation checks at 2026-12-12T12:53:23+00:00

Codex installed the same verified x86-64 release `0.6.1-alpha.74` as the service and the Git command.
The guest reimported the original pool image.
The root records still named device 42 while the checkout mounted on device 55.
The startup probe passed and the service attached the intended clone with no failures or refusals.
The parent and slot records were byte-identical.
The clone's tracked file,
Git pointer,
ignore file and ignored cache matched the saved contents.

With the clone unmounted and ZED stopped,
Codex made only the checkout mount unbindable in that disposable guest.
`findmnt` reported `private,unbindable`.
The published root command exited 2 without publishing readiness or changing the pointer,
records or clone's requested state.
The failure named the propagation field,
then suggested unrelated ACL and key checks.
Restoring private propagation and starting the services reattached the clone.
The same file and record checks passed.
The workstation remains on the shared home dataset.

## Check the remedy at 2026-12-12T13:11:41+00:00

Codex repeated the unbindable mount case with the Kubernetes build of `67dc8a58f2`.
The diagnostic named the checkout once,
showed the mount root and `unbindable` field,
and advised restoring a private mount.
It kept the recorded identities and gave no unrelated key or ACL advice.
Exit 2 left readiness absent.
The requested state,
pointer and trusted records still matched.
Restoring the private mount let the service attach the intended clone again.
The tracked and ignored files matched.
This experiment used the development binary for the refusal and the installed release for recovery.
Codex repeated the refusal with the published `0.6.1-alpha.76` service at 2026-12-12T13:30:50+00:00.
The checkout mount marked unbindable stopped the service with exit 2.
It identified the checkout once and gave no advice to change folder permissions or load an encryption key.
The readiness file was absent until the private mount was restored and reconciliation succeeded.
The trusted records for the parent and the original slot,
the cloned files and the pointer matched their checksums.
This is a guest observation and remains unapproved.

[setup]: ../runbook/zfs-checkout-migration-and-boot-setup.md
[reuse]: git-zfs-first-mount-and-repeated-worktree-name.md
[store]: ../decision/cli-git-zfs-slot-identity-store-format.md
[pin]: ../decision/cli-git-zfs-staging-under-cache.md
