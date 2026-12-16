# Git 0.6.1-alpha.78 cleanup can mistake an earlier Btrfs snapshot for a failed add

## Symptom

After an interrupted `git worktree add`,
recovery can accept a snapshot someone took before the add left a record.
A matching parent and a private staging name can hide the error.
The next cleanup can remove the only copy of the older contents.

Codex observed a false acceptance in a real Btrfs fixture.
The same check passed when repeated.
No workstation checkout data was used for the reproduction.

## Root cause

Git writes the add binding,
records the source identity and an ordering limit,
then requests a snapshot.
The older limit at `0077e3c33e` used the journal's tree generation alone.
In `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/`,
`worktree_copy_stage_snapshot_origin.rs:88` shows how the record was built.

```rust
// worktree_copy_stage_snapshot_origin.rs
    return Some(SnapshotOrigin {
        parent: source.uuid,
        after: journal.generation,
    });
```

In a separate control,
a snapshot of an unchanged source committed at transaction 382073.
After other filesystem commits,
another snapshot of that source committed at 382076.
A journal write and `fsync` left the reported generation at 382073.
The last change transaction had already advanced to 382077.
The next snapshot was also created at 382077.
Those values came from `BTRFS_IOC_GET_SUBVOL_INFO` on the test filesystem.

A comparison with 382073 therefore admitted both snapshots.
Using 382077 as a strict lower bound would reject the one the wrapper had just made.
Commit `ea34d0a8f0` kept the generation and excluded transactions strictly before the journal change.
The new limit appears in `worktree_copy_stage_snapshot_origin.rs:89` at `c142c96687`.

```rust
// worktree_copy_stage_snapshot_origin.rs
    return Some(SnapshotOrigin {
        parent: source.uuid,
        after: journal.generation.max(change.checked_sub(1)?),
    });
```

Versions through `0.6.1-alpha.80` assumed the source and journal shared one transaction history.
The filesystem check at `18b3e87989` now verifies that premise.
The comparison establishes order and parentage only.
Another party could create and place a matching snapshot after the journal observation.

## Verification at 2026-12-12T16:34:05+00:00

Codex reproduced the failed ordering check at `2e686cc225`.
The earlier snapshot had transaction 382081 and the record said 382079.
Commit `b511dbd7e5` also reproduced removal with an old `after=` record.
At `ba53f3a94f` the host passed all 11 selected checks,
including both controls and successful recovery of a real interrupted add.

Use an empty private test directory on Btrfs.
Set `CLI_GIT_TEST_ROOT` to it and unset `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`.
Confirm the named tests ran.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- \
  a_snapshot_made_before_the_record_is_not_proved \
  a_snapshot_made_after_the_record_is_proved \
  btrfs_an_old_tree_generation_does_not_authorise_removing_a_snapshot
```

## Journal on a different filesystem at 2026-12-12T17:47:38+00:00

Git can keep the common directory for a linked checkout on a different filesystem.
A small transaction number from that directory cannot rule out an older snapshot on the source filesystem.
At `4d659a4453` Codex confirmed cleanup removed a disposable snapshot whose record lacked a filesystem ID.
This was an otherwise matching snapshot on one real Btrfs filesystem.
The test did not reproduce loss of a user's work or a two-filesystem checkout.

Commit `18b3e87989` reads the filesystem UUID with `BTRFS_IOC_FS_INFO` on the directory descriptor
that supplies the subvolume data.
It records `snapshotFilesystem=` alongside the parent and transaction when the source and journal agree.
If cleanup has no object identity,
it requires all three and checks the filesystem on the snapshot before comparing transactions.
Both a record without its filesystem and a record with a different valid ID left the snapshot and ignored file intact.
An interrupted add with matching evidence was cleaned up.
The fixture also checked two subvolumes on the same filesystem and distinct filesystem IDs
in otherwise equivalent records.

Only one Btrfs filesystem was mounted on the workstation.
The differing ID was supplied by a test.
The real mount controls passed in the 262 host checks at `46877c6a93`.
The Kubernetes worker passed 53 portable checks and both Clippy configurations.
Codex's checks remain unapproved.

## Verified workarounds

Use the patched reader and writer together.
For a creation record without an object ID,
`0.6.1-alpha.81` requires `snapshotFilesystem=`,
`snapshotParent=` and `afterJournalChange=` before using the transaction order.
An earlier `after=` record keeps the folder for inspection.
This can leave an abandoned stage taking up space.
The protocol is described in the [Git specification][spec].

## What does not work

A passing repeat on an unchanged source missed the fault.
A full filesystem commit between writes also masked the interval under test.
The new regression advances the filesystem without rewriting the source's contents.

## Upstream filing artifact

The wrapper used the wrong evidence.
There is no upstream filing.
Codex's verification is unapproved.
The separate-filesystem case still needs a control.

[spec]: ../../package/git-policy/cli/SPEC.md
