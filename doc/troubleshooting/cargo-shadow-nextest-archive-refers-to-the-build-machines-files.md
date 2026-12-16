# Cargo shadow tests in a nextest 0.9.152 archive refer to the build machine's files

Note 2026-12-15T18:55:05-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`,
renamed on 2026-12-14 in `f6f0e0ef8b` (`doc/decision/chromapm-adoption.md`).
This record keeps the names of its time.

## Symptom

Codex reproduced the failures on Linux with an archive built by an OVH Kubernetes worker.
The worker passed the version test in `tests/shim.rs` and the pin test in `src/toolchain_tests.rs`.
Replaying them in another checkout on the workstation gave these errors.

```text
# package/cargo-shadow/cli tests at e8906af290
make the scratch root: Os { code: 13, kind: PermissionDenied, message: "Permission denied" }
read the repository's toolchain.lock.json: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

## Root cause

The tests compiled in paths from the machine that built the archive.
The shim test named both the scratch directory and the binary this way.

```rust
// package/cargo-shadow/cli/tests/shim.rs at e8906af290
const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_cargo-shadow");
const SCRATCH_ROOT: &str = env!("CARGO_TARGET_TMPDIR");
```

The pin test looked for the repository lock through the original workspace.

```rust
// package/cargo-shadow/cli/src/toolchain_tests.rs at e8906af290
std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../toolchain.lock.json");
```

Codex traced the test's `execve` environment with `strace`.
Nextest supplied the new `CARGO_MANIFEST_DIR`,
`NEXTEST_BIN_EXE_cargo-shadow` and `CARGO_BIN_EXE_cargo-shadow`.
It supplied no `CARGO_TARGET_TMPDIR`.
The runtime variables did not change the string literals already inside the tests.
The original error occurs before the shim launches its binary.

## Verification

At 2026-12-13T15:41:10+00:00 Codex ran the package's replay task against a transferred archive.
The pin test,
the version command through the real shim and the cross-package source comparison all passed.
The [release-profile run][result] accounts for the default suite and the failed comparison in the first run.

- `92fd057475` made library tests look up the crate directory at runtime.
- Pi on DeepSeek wrote the integration-test path changes in `3b7a653869`.
  The helper in `tests/paths_of_a_replayed_build/mod.rs` locates the extracted executable and a writable scratch root.
  The caller can still use the paths from an ordinary local Cargo build.
- `0a259b2428` synchronized the source of the identity comparison in mpm,
  pnpm and search with Cargo's copy.
  Codex ran the same compiled comparison under all four package roots
  and checked the manifest directories received by the processes.

## Verified workarounds

Use the [archive and replay tasks][replay] with matching sources,
the repository lock and the sibling packages available on the replay host.
The release archive in this check was built from `c663322d79`.
The corrected comparison also needed the synchronized sibling files from `0a259b2428`.
A host running the delegated scope tests needs a working user manager.
Check the [socket path length][socket] if `systemctl` reports `Argument list too long`.

## What does not work

Remapping the workspace alone did not repair the test binary built before the path changes.
Exporting only `package/cargo-shadow/cli` omitted the sibling sources needed by `tests/shadow_identity_copies.rs`.
Supplying only the Rust sources also omits the scripts and task files checked by `src/lean_records_wiring_tests.rs`.

## Upstream filing artifact

There is no upstream filing.
The tests chose the build-time paths.
This is a working diagnosis by Codex,
pending owner review.

[replay]: ../../package/cargo-shadow/cli/README.md#replay-a-test-archive-on-another-host
[result]:
  ../../package/cargo-shadow/cli/doc/reading-a-group-of-base-lockfiles-during-cargo-install-and-update-2026-12-13.md
[socket]: systemctl-user-reports-argument-list-too-long-for-a-long-runtime-directory.md
