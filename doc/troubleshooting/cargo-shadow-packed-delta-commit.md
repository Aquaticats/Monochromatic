# `cargo-shadow 0.1.5-alpha.44` reports a packed commit as unseen when deciding what to compare

## Symptom

Codex captured this warning in the Git wrapper's Btrfs generation test.
The message from `cargo-shadow` included both of these statements.

- `the repository's files cannot say which commit to compare with, so git is asked`
- `9ca0007f7a9bbd08f30357afe82225220a6a7e94 was not seen as a commit in the object files`

Git read that object as a commit with 574 bytes.
Its delta base was `2e686cc225e6e84536001f25330592b580905e91`.
An object stored as differences from another object needs Git to check its final type.
The warning alone says nothing about corruption.

## Root cause

The following paths in the Cargo shadow are relative to `package/cargo-shadow/cli/`.
At the failing control `f00316052d`,
the native reference reader passed the resolved object name to `src/git_native.rs:139`.

```rust
// package/cargo-shadow/cli/src/git_native.rs
confirm_commit(&layout.common_dir, &object)?;
```

The pack reader in `src/git_objects/packed_commit.rs:188` gave one answer for all entries other than a complete commit.

```rust
// package/cargo-shadow/cli/src/git_objects/packed_commit.rs
let kind: u8 = (byte >> 4) & 0x7;
if kind != PACK_TYPE_COMMIT {
    return Ok(false);
}
```

The caller at `src/git_objects.rs:579` therefore gave a real delta the same explanation as a missing object.

```rust
// package/cargo-shadow/cli/src/git_objects.rs
if packed_commit(&objects, &name)? {
    return Ok(());
}
return Err(format!(
    "{object} was not seen as a commit in the object files"
));
```

The warning at `src/git_base_resolution.rs:148` passed the reason to the terminal.

```rust
// package/cargo-shadow/cli/src/git_base_resolution.rs
return format!(
    "the repository's files cannot say which commit to compare with, so git is asked: {reason}"
);
```

## Verification at 2026-12-12T17:18:17+00:00

Run the control from the repository root in the failing checkout or on the fixed source.

```console
# package/cargo-shadow/cli/mise.toml
mise run //package/cargo-shadow/cli:test:debug -- a_packed_delta_names_the_commit_and_why_git_must_check_it
```

- On `f00316052d` the chosen upstream was correct,
  the Git call count was one and the reason omitted the pack and its offset.
- On `f0f9720873` both offset and object name references passed.
  Each test repository has real commits with shared bodies,
  repacked by Git.
  The control finds a commit with a nonzero `%(deltabase)` instead of presuming pack order.
  It requires the same chosen commit and a single Git process for the choice,
  and checks both warnings in the child process's standard error.
- The same group includes a truncated pack control.
  Passing that control means the reader refused to certify the damaged entry.

## Installed release at 2026-12-12T17:33:32+00:00

Codex ran `cargo metadata --offline --locked --format-version=1`
through the installed project launcher at `0.1.5-alpha.45`.
The disposable repository contained a whole commit and commits packed against a base by offset or by object ID.
Git's own object listing identified each arrangement.
For each uncached base,
the launcher compared the lockfile with the commit that Git resolved as the upstream.
The delta warnings identified `OFS_DELTA` and `REF_DELTA` respectively.
All invocations preserved the lockfile and returned identical metadata.

Repacking the same commit reused its previous check.
Moving the upstream to a previously unchecked delta required a new comparison.
Repeating that command reused verification.
These controls used a disposable runtime without a user manager.
They exercised object reading and caching only.
Codex's checks remain unapproved.

## A direct offset delta at 2026-12-13T19:35:00+00:00

The release at `0.1.5-alpha.48` asked Git to verify the packed upstream during a real wrapper test.
At `c946409251` Pi on DeepSeek implemented the case where one offset leads to a complete commit in that pack.
The reader inflates both streams within the existing size bound,
applies the instructions and checks the result against the object name.
At `086504d7ce` Codex also checked distances and the remaining byte budget before copying.
The oversized distance control had returned a wrapped value at `33d37f7d03`.

The proof in `package/cargo-shadow/cli/src/git_objects/one_offset_delta_commit.rs:397` includes both checks.

```rust
// package/cargo-shadow/cli/src/git_objects/one_offset_delta_commit.rs
if !looks_like_commit(&body) || crate::git_sha1::object_name("commit", &body) != *name {
    return Err(delta_delegation(PACK_TYPE_OFS_DELTA, offset));
}
```

Codex copied the pack and index containing `e8020f6619` into a disposable repository.
`git cat-file --batch-check` identified its base as `7b82abc7b8` and that base had no delta of its own.
The fixture used a catalog,
a local package with no dependencies and its own lockfile.
Without the catalog the shadow passed through to Cargo without testing the reader.
With the catalog and an empty shadow cache on every run,
`strace` counted the successful Git starts for `cargo metadata --offline --format-version 1`.

- The release started Git four times in all three controls.
  The commands were `var`,
  `cat-file --batch-check`,
  `show` and `ls-tree`.
- The candidate built at `3242f11d42` started Git three times in both runs.
  It omitted the batch type query and the delta warning.
  Both binaries selected the same upstream,
  wrote identical metadata and left the manifest,
  catalog and lockfile unchanged.

The release controls ran on either side of the candidate runs.
This checks the number of processes for that pack.
It establishes no elapsed time gain.
An indirect base,
a base named by object ID and an incomplete proof still go to Git.
The optimized test archive at `8e06d43e36` passed all 1,593 selected tests on the workstation.
The default selection excluded 30.
Owner review remains open.

```console
# package/cargo-shadow/cli/mise.toml
mise run //package/cargo-shadow/cli:test:debug -- one_offset_delta_commit a_packed_delta_names a_commit_stored_as_one_offset_delta
```

## Verified workarounds

Keep Git available for cases the reader cannot prove.
At `f0f9720873`,
`src/git_objects/packed_commit.rs:193` identifies the on-disk encoding before decoding a complete commit.

```rust
// package/cargo-shadow/cli/src/git_objects/packed_commit.rs
PACK_TYPE_OFS_DELTA | PACK_TYPE_REF_DELTA => {
    let encoding = if kind == PACK_TYPE_OFS_DELTA {
        "OFS_DELTA"
    } else {
        "REF_DELTA"
    };
    return Err(format!(
        "the entry at byte offset {offset} is stored as a delta ({encoding}). \
         Git must reconstruct the object to check whether it is a commit"
    ));
}
```

For an older install,
check the reported object in the affected checkout with the following read-only command.
It asks Git to reconstruct the object.
A usable commit prints `commit`.
This costs a Git invocation and checks only the named object.

```console
# Example from the Btrfs generation run
git cat-file -t 9ca0007f7a9bbd08f30357afe82225220a6a7e94
```

## What does not work

The pack type alone cannot certify the reconstructed object's type.
Returning a negative result just from that type lost the reason for delegating in the failing control.
Changing how often the checkout is repacked would leave the next delta unexplained.

## Upstream filing

Nothing to add upstream.
The loss of diagnostic detail occurred inside this repository.
The observations are Codex's and remain open to review.
