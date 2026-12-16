# Cargo shadow 0.1.5-alpha.45 deletes a replacement when ext4 reuses an inode

## Symptom at 2026-12-12T21:24:59+00:00

Codex reproduced this with disposable files on an ext4 Kubernetes volume.
This record is unapproved.
No loss of actual user files was observed.
The cleanup tests expected a refusal when another entry took the place of one in the trash.
The old deletion path returned success.

```text
# package/cargo-shadow/cli/src/lean_removal_tests.rs
Ok(Deleted { bytes: 9, modes_added: [], remaining: [] })
Ok(Deleted { bytes: 31, modes_added: [], remaining: [] })
```

A later sweep also deleted a new fixture under a legacy claim with matching file numbers.
A run on ZFS alone did not reproduce the immediate inode reuse.

## Root cause

At `2f4ad9bd93`,
`package/cargo-shadow/cli/src/lean_identity.rs:53` identified entries using two numbers.

```rust
// package/cargo-shadow/cli/src/lean_identity.rs
let metadata: fs::Metadata = fs::symlink_metadata(path)?;
return Ok(Identity {
    device: metadata.dev(),
    inode: metadata.ino(),
});
```

The trash name encoded those numbers.
The reader at `package/cargo-shadow/cli/src/lean_removal/claim_into_trash.rs:143` recovered them.

```rust
// package/cargo-shadow/cli/src/lean_removal/claim_into_trash.rs
let device: u64 = u64::from_str_radix(numbers[3], 16).ok()?;
let inode: u64 = u64::from_str_radix(numbers[4], 16).ok()?;
```

The immediate deletion and `package/cargo-shadow/cli/src/lean_removal/trash_sweep.rs:211` shared a check.

```rust
// package/cargo-shadow/cli/src/lean_removal/trash_sweep.rs
match delete_claimed(&path, judged, allocated_bytes_of) {
```

The comparison at `package/cargo-shadow/cli/src/lean_removal/deletion_walk.rs:325` could not detect a replacement
that reused both numbers.
It reached the deletion at line 332.

```rust
// package/cargo-shadow/cli/src/lean_removal/deletion_walk.rs
if found != judged {
    return Err(Refusal::Changed {
        path: claimed.to_path_buf(),
        judged,
        found,
    });
}
return delete_within(claimed, found.device, this_uid, count_bytes);
```

## Verification

Run the replacement controls with the locked toolchain.

```sh
# package/cargo-shadow/cli/mise.toml
mise run //package/cargo-shadow/cli:test:debug -- --no-fail-fast \
  a_claimed_entry_that_changed_before_the_unlink_is_not_deleted \
  a_trash_entry_the_identity_check_refused_is_left_by_the_next_passs_sweep \
  a_legacy_claim_matching_the_live_inode_does_not_authorize_the_next_sweep \
  an_item_is_claimed_and_deleted_and_its_bytes_are_reported
```

At `49bc27b38f` the replacement cases failed on ext4 and the unchanged entry passed.
All four passed at `982215c7c6`.
Additional tests at `3763b2ff3a` changed only one digit of the recorded fingerprint,
used a maximum length name and distinguished an unreadable path from one that vanished.
All passed on ext4 and ZFS.

For each filesystem Codex checked 16 directories,
16 symlinks and 16 regular files.
All 48 replacements reused inode numbers on ext4.
None did on ZFS.
Both filesystems distinguished all replacements by file handle.
Rename and writing the original file preserved its handle.
The probe used `O_PATH | O_NOFOLLOW` and asked `name_to_handle_at` about that descriptor.

## Verified workarounds

The correction in `package/cargo-shadow/cli/src/lean_removal/claim_identity.rs:111`
records the handle type and returned bytes as a fixed length fingerprint.

```rust
// package/cargo-shadow/cli/src/lean_removal/claim_identity.rs
let mut digest = Sha256::new();
digest.update(buffer.header.handle_type.to_le_bytes());
digest.update(&buffer.bytes[..length]);
return Ok(digest.finalize());
```

The wrapper compares that fingerprint as well as the file numbers.
The versioned name travels with the rename.
Older claims require manual inspection.
A filesystem that cannot supply a handle cannot participate in this cleanup.
The check does not prove the contents stayed unchanged,
authenticate a name someone constructed or exclude a change after the last path lookup.

## What does not work

Keeping the original descriptor open prevented inode reuse during the live ext4 probe.
It cannot carry the identity through process exit.
An old record cannot acquire that proof by reading the current entry.

## Upstream filing decision

Nothing to add upstream.
The filesystem reused a number after removal.
This repository treated the number as a durable identity and now tests the distinction on both filesystems.
