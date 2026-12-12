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

## Verified workarounds

Keep Git's own batch check.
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
