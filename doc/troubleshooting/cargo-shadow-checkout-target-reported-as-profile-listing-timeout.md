# Cargo shadow 0.1.5-alpha.45 reports a timeout for a deep checkout profile

## Symptom at 2026-12-12T21:17:41+00:00

Codex reproduced this on the workstation with the released `cargo-shadow`.
This record is unapproved.
The last 15 service executions inspected all reported the same result.

```text
# Output of cargo-shadow lean run
older-compiler sweep: the deadline passed while listing the profile directories, so no profile directory was judged
```

The message can also mean the deadline really expired.
A deep profile in a single checkout can produce it without exhausting the deadline.
The pass then skips every other checkout and the shared base.

## Root cause

At `dc16b3ea3f`,
`package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:206` distinguishes a real deadline
from finding a profile marker in a child beyond the permitted depth.

```rust
// package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs
if deadline.passed() {
    return Err(WalkUnknown::DeadlinePassed);
}
for child in directories_read(&directory).map_err(WalkUnknown::FolderNotRead)? {
    if has_a_lock_file(&child) || holds_a_profile_marker(&child) {
        return Err(WalkUnknown::FolderNotRead(NotRead {
```

The caller at `package/cargo-shadow/cli/src/lean_run/unit_profile_listing.rs:97`
discarded that distinction for checkout targets.
The failure arm returned `None` at line 106.

```rust
// package/cargo-shadow/cli/src/lean_run/unit_profile_listing.rs
let Ok(found) = profile_dirs_of(&target, deadline) else {
```

`package/cargo-shadow/cli/src/lean_run/mechanism_dispatch.rs:213`
turned that answer into the same deadline message every time.

```rust
// package/cargo-shadow/cli/src/lean_run/mechanism_dispatch.rs
Some(found) => found,
None => {
    return MechanismReport {
        lines: vec![String::from(
            "older-compiler sweep: the deadline passed while listing the profile directories, so no profile directory was judged",
```

The initial reading that the service ran out of time was wrong for the reproduced failure.
The diagnosed checkout paths included `target/dylint/libraries/<nightly>/release`.

## Verification

From the repository root,
run these controls with the locked toolchain.

```sh
# package/cargo-shadow/cli/mise.toml
mise run //package/cargo-shadow/cli:test:debug -- lean_run_checkout_profile_tests
```

The deep profile test expects the shallow profile in the same target to stay out of the count,
the other target to be read and the reason to name the path.
Moving the deep profile out of the fixture restores the count.
The deadline test expects the original resume position and no partial judgement.
Both tests passed on the Kubernetes worker.

Codex ran `cargo-shadow lean run --dry-run --only units --deadline-minutes 5` against the same 29 checkouts
with separate disposable home and Cargo state directories.
The shared base was absent.
The release reported the timeout.
The build from `2f4ad9bd93` read 750 of 750 listed profile directories,
excluded 309 incomplete checkout targets and showed 25 examples.
The dry runs removed nothing.
This comparison does not measure the service's full pass over the shared base.

## Verified workarounds

The fix at `package/cargo-shadow/cli/src/lean_run/unit_profile_listing.rs:155` keeps a whole target
out of the listing on a read failure and continues with the next target.

```rust
// package/cargo-shadow/cli/src/lean_run/unit_profile_listing.rs
let found = match profile_dirs_of(&target, deadline) {
    Ok(whole_target) => whole_target,
    Err(WalkUnknown::DeadlinePassed) => return None,
    Err(WalkUnknown::FolderNotRead(refusal)) => {
        listing.leave_target_alone(&target, refusal);
        continue;
    }
};
```

Use `cargo-shadow lean run --dry-run --only units` with the corrected binary to identify excluded targets.
They still take space.
Their contents cannot support a complete judgement.

## What does not work

Treating a partial listing as a complete one would let a missing profile influence a removal.
A longer timeout cannot resolve the depth refusal.

## Upstream filing decision

Nothing to add upstream.
The caller in this repository lost a distinction its own reader already made.
The fixture and the checkout comparison exercise the repair here.
