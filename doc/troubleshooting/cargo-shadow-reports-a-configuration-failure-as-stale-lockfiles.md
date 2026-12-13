# Cargo-shadow 0.1.5-alpha.48 can report a configuration error as stale lockfiles on a frozen install

## Symptom

Codex reproduced this with source `c663322d79` and Cargo `1.102.0-nightly`.
A shared `.cargo/config.toml` set `build-dir = "{misprint}"` under `[build]`.
`cargo-shadow install --frozen-lockfile` exited with status 1 and listed all 44 workspace roots.

```text
# Standard error from cargo-shadow in the disposable checkout
cargo-shadow: frozen install: 44 stale lockfiles, nothing written
Frozen install failed: 44 Cargo.lock file(s) are present but need an update to satisfy their manifests.
```

The same lockfiles passed when the directory setting was valid.
A user following the advice to regenerate them would still have the configuration error.

## Root cause

In `c663322d79`,
`package/cargo-shadow/cli/src/install_stale_roots.rs:319` discarded the message from Cargo.
A nonzero exit answered the question of whether a lock was stale.

```rust
// package/cargo-shadow/cli/src/install_stale_roots.rs:319
return Ok(!run_cargo(request, crate_dir, &CHECK_ARGS)?.ok);
```

The collection in `package/cargo-shadow/cli/src/install_stale_roots.rs:429` kept just the paths.

```rust
// package/cargo-shadow/cli/src/install_stale_roots.rs:429
if is_stale(request, crate_dir)? {
    // Collect the rejected root.
    stale.push(crate_dir.clone());
}
```

The frozen branch in `package/cargo-shadow/cli/src/install.rs:390` used that list.
`package/cargo-shadow/cli/src/install_error.rs:120` inferred that every manifest needed a lockfile update.
Cargo had stopped at the invalid variable before it could answer that question.

```rust
// package/cargo-shadow/cli/src/install.rs:390
let stale: Vec<String> = stale_roots(request)?;
```

```rust
// package/cargo-shadow/cli/src/install_error.rs:120
"Frozen install failed: {} Cargo.lock file(s) are present but need an update to satisfy their manifests.",
```

At `8847e0cd20` the frozen branch carries the first command and its answer with the list.
See `package/cargo-shadow/cli/src/install.rs:389` and `package/cargo-shadow/cli/src/install_stale_roots.rs:443`.

```rust
// package/cargo-shadow/cli/src/install.rs:389
let (stale, reason) = crate::install_stale_roots::check_lockfiles(request)?;
```

```rust
// package/cargo-shadow/cli/src/install_stale_roots.rs:443
reason = format!("cargo-shadow: `cargo {command}` failed in {crate_dir}.");
let reply = outcome.output.trim();
if !reply.is_empty() {
    reason.push('\n');
    reason.push_str(reply);
}
```

## Verification

Use a disposable checkout with a valid catalog and lockfiles.
Keep the checkout's existing registry settings.
Place the following in its `.cargo/config.toml`,
with any environment overrides of the build directory unset.

```toml
# .cargo/config.toml
[build]
build-dir = "{misprint}"
```

Set `REAL_CARGO` to the underlying Cargo executable.
Compare the frozen command with the same check from a listed workspace.

```sh
# Disposable checkout with the compiler toolchain and the package cache available
CI=true cargo-shadow install --frozen-lockfile
(cd package/browser-selector/desktop-app && "$REAL_CARGO" update --workspace --locked)
```

Direct Cargo stopped with status 101.
The wrapper at `8847e0cd20` returned 1 as before and wrote no verification records.
It printed this cause once while retaining the list of failed checks.

```text
# Standard error from the frozen install in the disposable checkout
cargo-shadow: `cargo update --workspace --locked` failed in package/browser-selector/desktop-app.
error: unexpected variable `misprint` in build.build-dir path `{misprint}`
Frozen install failed. Cargo could not verify the lockfile in 44 workspace(s).
```

The strengthened `tests/shim.rs` regression failed on the older answer at `352d63efbe`.
It passed among 50 selected checks replayed from the optimized archive at 2026-12-13T16:09:07+00:00.

A real directory in that setting and a checkout without a build directory choice both passed.
The [compiler probe controls][controls] describe the isolation and process counts.

## Verified workarounds

Correct the setting or remove the faulty override when the default location is acceptable.
A dedicated build directory puts the compiler cache there and requires write access.
For a disposable checkout,
replace the failing entry with the absolute path of a writable folder.
Supply the actual path in place of the example.

```toml
# .cargo/config.toml
[build]
build-dir = "/path/to/private-build"
```

Start another frozen install to establish whether any workspace still has a lockfile problem.
If several projects have distinct failures the first diagnostic only explains its named project.

## What does not work

Forcing `CARGO_BUILD_BUILD_DIR` in the wrapper made the invalid configuration succeed.
It concealed the error and ignored the project's choice.
Counting the rejected workspaces cannot distinguish a single shared problem from stale lockfiles.

## Upstream filing artifact

Nothing to add upstream.
The underlying Cargo supplied the diagnostic.
The wrapper owns the inference and the fix.
This is a working record by Codex and remains open for owner review.

[controls]:
  ../../package/cargo-shadow/cli/doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md
