# Pool identity in Git worktree records on OpenZFS `2.4.5-1`

Codex reproduced this on 2026-12-11T19:28:52-05:00 in a disposable Linux guest.
This report is unapproved.
The owner decides whether to release the changes or move the checkout.
No workstation record was changed.

## How to recognize the problem

An add can succeed and leave the root dataset's GUID in `poolGuid`.
The storage pool and that dataset share a name.
Their GUIDs can differ.
On the affected build,
`doctor` printed `zfs: pool: pass` and kept reporting the dataset's GUID after the pool's GUID changed.

The pool comparison in removal could then accept a changed pool.
With the user cache pinned,
a single force on the unmounted test clone reached the unmount request.
It stopped because the fixture supplied no receipt within the wrapper's wait.
The clone survived.
This did not demonstrate a deletion.

## Check the identities

On a checkout that already uses the ZFS route,
substitute the pool name shown by `doctor` for `zfsstep10` in this guest example.

```sh
# package/git-policy/cli/doc/zfs-pool-and-root-dataset-identities.md
git monochromatic-git-policy-cli doctor
zpool get -H -o value guid zfsstep10
zfs get -H -p -o value guid zfsstep10
```

Compare the pool check and the worktree binding's `poolGuid` with the first OpenZFS answer.
The separate checkout record stores a dataset GUID and the pool's name.
The second identifies the root dataset.
Keep a mismatched worktree and its registration while verifying the pool and the work in the clone.
Do not rewrite the record from a matching name.
A second force can authorize destruction from live evidence.
It is unsafe as a diagnostic.

## Where the wrong value came from

At `d8bfe67e3b`,
`add_preflight.rs` lines 225 to 227 used the same identity reader for the pool as for a dataset.
Line 271 copied that object's GUID.
The file is in `what_one_zfs_add_asks_the_pool_proves_and_writes_down`.

```rust
//! `add_preflight.rs` at `d8bfe67e3b`.
let pool: ObjectIdentity = device
    .identity_of(route.pool.as_str())
    .map_err(StepRefusal::refused)?;
```

The check in `lineage_proof.rs` lines 174 to 175 and the live reading at line 339 made the same choice.
The removal proof now asks the pool for its persistent GUID on both paths.

```rust
//! `lineage_proof.rs` at `d8bfe67e3b`.
let pool: ObjectIdentity = identity_of(reads, recorded.pool.as_str())?;
if pool.guid != recorded.pool_guid {
```

The report's copy came from `the_device_the_gate_and_the_pool.rs` lines 116 to 117 in
`the_facts_of_this_machine_the_zfs_route_report_reads`.

```rust
//! `the_device_the_gate_and_the_pool.rs` at `d8bfe67e3b`.
let identity: Reading<u64> = match pool.one_datasets_facts(name.as_str()) {
    Reading::Read(facts) => Reading::Read(facts.guid),
```

OpenZFS `zfs-2.4.5` names the read in `include/sys/fs/zfs.h:1526`.
In `module/zfs/zfs_ioctl.c:7746` to `:7747` it registers the operation with `zfs_secpolicy_read`.
The storage pool supplies the persistent value.

```c
// OpenZFS zfs-2.4.5, module/zfs/spa.c:536
spa_prop_add_list(nv, ZPOOL_PROP_GUID, NULL, spa_guid(spa), src);
```

The [typed binding](../../../zfs/request-to-openzfs-kernel-device/src/kernel_device/read_requests.rs)
reads `guid.value` with `ZFS_IOC_POOL_GET_PROPS`.
It accepts a nonzero unsigned 64-bit value.
A missing GUID,
a zero or a value of another type leads to refusal.
`load_guid` can change on import and cannot substitute for `guid`.
The compatibility check covers the request number.
No pool administration operation was added.

## Verification on the disposable guest

Codex used Linux `7.3.8-1-cachyos`,
module `2.4.5-1` and user tools `2.4.4-1`.
Only disposable file-backed pools in that guest were given new identities.
The OpenZFS release archive matched its published SHA-256.

- At `f480ba14fa` the add test failed with `poolGuid must match zpool get guid for zfsstep10`.
  It read `12619356707540038065` from the binding and `12835023768353455204` from the pool.
- The live binding test compared the device's answer against both OpenZFS commands.
  Its name is `listing_the_clone_parent_returns_every_child_and_then_its_end`.
  The [crate](../../../zfs/request-to-openzfs-kernel-device/README.md) also passed its device-free tests.
- The wrapper at `90cd4eb6c4` refused single-force removal of the mounted clone with the old record.
  It named both GUIDs.
  The filesystem and snapshot names matched across the refusal.
  So did the GUIDs,
  mount states,
  Git registrations and the checked registration file digests.
- A fresh add stored `12847044093750891330`.
  The root dataset answered `10322243004752072205`.
  The duplicate add was refused.
  The saved records retained the pool identity through the
  [restart and reset checks](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md).
- After changing the fresh pool's GUID to `11301956169835263412`,
  the root dataset's GUID stayed the same.
  `doctor` followed the new pool GUID.
  A single force on the unmounted clone refused with both pool identities.
  The same comparisons passed and `zpool status -x` reported `all pools are healthy`.

## Doctor and add checks at 2026-12-11T20:01:35-05:00

The scripted machine also answered the pool question from the dataset.
At `432ecaee2b`,
making only the root dataset unreadable made the pool reading change from `Read(7)` to `Unreadable`.
The fixture now holds the pool answer separately.
The test checks that the identifiers differ and that losing the dataset reply leaves the pool readable.
It also exercises a missing pool,
a denied pool read and a different pool name.
The printed report is compared with the scripted pool's answer.
At `57f7927029` all 513 selected host checks passed,
including the report,
the gather and the list of public names.
Formatting and Clippy passed.

Codex also ran the device tests on an Ubuntu 24.04 guest with kernel `6.8.0-136-generic` and OpenZFS `2.4.4-1`.
The compatibility check accepted that kernel.
The root run passed 255 tests and the delegated account passed nine.
The pool properties test distinguished the two reads.
The malformed replies test rejected a load identifier in place of the pool identifier.
The live directory walk reached the end of the clone container's children.

On the encrypted add fixture,
`zpool` returned `5071434449335707047` and the root dataset reported `12676339667032305055`.
The guest wrapper at `0dc12232f3` exercised seven add cases as root and one as the delegated account.
The root run listed ten passes,
but its own output labelled the account and both restart cases `UNRUN`.
The account ran separately.
The [startup record](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
covers the restarts on the CachyOS kernel.

## Recovery limits and filing

The corrected build reads the current pool identity and refuses an unproved ordinary removal.
It leaves historical records in place.
No automatic conversion was tested or authorized.
Reloading the pool or comparing two consumers of the old reader cannot validate the record.
This is a wrapper defect.
OpenZFS returned the requested values.
There is no upstream report.
