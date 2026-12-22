# cargo-shadow 0.1.5-alpha.61 adds `--locked` to `cargo fetch`, so the advised fetch of an uncached crate fails

## Symptom

After adding a new crates.io dependency to a manifest,
a crate with a stale lockfile on a machine without that crate in its Cargo cache
meets a refusal whose remedy cannot run.

The first command is the advice from the offline install failure:

```text
# stderr from cargo fetch in package/nested-wayland-session/cli
cargo-shadow: snapshotted 1 lockfiles
cargo-shadow: package/nested-wayland-session/cli: lockfile is stale, updating the workspace offline
cargo-shadow: restoring every lockfile that this run changed
`cargo metadata --locked --offline --format-version 1` failed in package/nested-wayland-session/cli; every lockfile this run changed was put back (a file another process wrote meanwhile is kept and named in the warnings).
Cargo output:
error: failed to download `tungstenite v0.30.0`

Caused by:
  attempting to make an HTTP request, but --offline was specified
The install runs cargo offline, so it can pick only releases the local registry index and cache already hold.
When cargo says an index entry or package is missing, fetch it once with network access (`cargo fetch` in the crate)
and run the install again, or run `cargo update`, which resolves online under the release-age and trust policy.
cargo-shadow: warning: the install step did not complete, so `--locked` is added to your cargo command; cargo stops with its own lock error where it would have changed Cargo.lock
    Updating crates.io index
error: cannot update the lock file /home/user/Monochromatic/.claude/worktrees/nested-wayland-orca-tungstenite/package/nested-wayland-session/cli/Cargo.lock because --locked was passed to prevent it
```

The same wrapper also answers `cargo metadata --offline`,
which is the remedy printed by `monochromatic-lint` when the lockfile no longer matches the manifest,
with the same offline failure and the same added `--locked`.

## Root cause

`cargo-shadow` runs its install step offline before a dependency-resolving Cargo command.
When the install step fails for an uncached crate,
`package/cargo-shadow/cli/src/install_error.rs:168-176` prints the advice to fetch the crate with network access.

```rust
// package/cargo-shadow/cli/src/install_error.rs:168-176
writeln!(
    formatter,
    "When cargo says an index entry or package is missing, fetch it once with network access (`cargo fetch` in the crate)"
)?;
writeln!(
    formatter,
    "and run the install again, or run `cargo update`, which resolves online under the release-age and trust policy."
)?;
```

After any preflight failure that does not already assert a lock,
`package/cargo-shadow/cli/src/shim.rs:399-404` warns and adds `--locked` to the user's command line.

```rust
// package/cargo-shadow/cli/src/shim.rs:399-404
if !asserts_lock(&arguments) {
    eprintln!(
        "{WARNING_LEAD}the install step did not complete, so `--locked` is added to your cargo command; cargo stops with its own lock error where it would have changed Cargo.lock"
    );
}
arguments = with_locked(&arguments);
```

`package/cargo-shadow/cli/src/shadow_step_offline_and_locked.rs:58-69` documents the intent:
the added `--locked` is the Cargo counterpart of running a pnpm command after its install failed,
because Cargo would otherwise rewrite a stale lockfile without the shadow's policy check.

For `cargo fetch` on a stale lockfile that names an uncached crate,
the two rules contradict each other:
the fetch needs to rewrite the lockfile and download the crate,
while the added `--locked` forbids both.

## Verification

Versions under test:

- `cargo-shadow` `0.1.5-alpha.61`,
  shadowing Cargo at `/home/user/Monochromatic/.cache/chromapm-bin/cargo`.
- Cargo `1.103.0-nightly (27b02cce6 2026-12-18)`.
- `tungstenite` `0.30.0` added to `package/nested-wayland-session/cli/Cargo.toml`,
  with the lockfile at the base revision lacking it.

Failing catalog:

```sh
# In package/nested-wayland-session/cli with a stale lockfile and no cached tungstenite 0.30.0
cargo fetch
```

It exited 101 with the output quoted in "Symptom".

Working catalog:

```sh
# The Cargo binary in the same directory as the cargo-shadow launcher, run directly for one fetch
"$(dirname "$(command -v cargo-shadow)")/cargo" fetch
```

It exited 0 and printed:

```text
# Output from the direct Cargo fetch
    Updating crates.io index
     Locking 7 packages to highest Rust 1.103.0-nightly compatible versions
      Adding chacha20 v0.10.2
      Adding data-encoding v2.11.1
      Adding http v1.6.0
      Adding httparse v1.10.1
      Adding rand v0.10.5
      Adding rand_core v0.10.1
      Adding tungstenite v0.30.0
 Downloading crates ...
  Downloaded tungstenite v0.30.0
```

After that fetch,
the normal shadowed path passed:
`cargo-shadow` saw a lockfile that satisfies its manifests,
checked the trust policy for seven newly locked versions,
and `cargo check` succeeded.

## Verified workarounds

Run the underlying Cargo binary directly once for `cargo fetch`,
using the binary in the directory beside the `cargo-shadow` launcher,
as in section "Verification".
Then run the normal shadowed Cargo command again.

Tradeoff:
the direct fetch writes the lockfile before the shadow's release-age and trust policy judges those versions.
The next shadowed command does judge them,
but a policy refusal after the fetch leaves the lockfile already changed until it is reverted.
Treat the fetch as preparation and require the next shadowed command to pass before building or publishing.

## What does not work

- Running `cargo fetch` through the shadow fails as shown in "Symptom".
- Running `cargo metadata --offline` through the shadow fails the same way,
  because its install step is offline and adds `--locked` too.

## Upstream filing decision

Nothing to file upstream.

1. Is it really upstream's fault?
   No:
   `cargo-shadow` is a repository-owned tool in `package/cargo-shadow/cli`,
   not a third-party project.
2. Can upstream fix it?
   Yes:
   the shim could leave `cargo fetch` without the added `--locked`,
   or its advice could name the underlying Cargo executable.
3. Are they supporting this use case?
   The tool's own advice names `cargo fetch` in the crate,
   so the tool promises this path.
4. Would the repo welcome our contribution?
   This is our repository;
   the fix belongs in the tool's own package.
5. Will they likely fix it?
   No external maintainer decision applies.
6. Have we prototyped a minimal fix compatible with their architecture?
   No,
   because this record covers the defect met during the tungstenite adoption,
   not a change to `cargo-shadow`;
   any fix must keep the policy guarantee for commands that can rewrite a lockfile.
