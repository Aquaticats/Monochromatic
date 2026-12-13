# Git wrapper tests in nextest `0.9.152` still use the build host's path after extraction

## Symptom

Codex saw this at 2026-12-13T10:28:04+00:00 on Linux.
The record and fix await owner review.

Nextest extracted the archive and started the tests.
The library controls ran.
The command controls printed `fixture wrapper: no hard link of` followed by
`/work/reused-test-builds/debug/monochromatic-git-policy-cli`.
They failed with `fixture copy failed` and named the same source.
The receiving computer had no `/work` directory.

## Root cause

All paths in this section start at `package/git-policy/cli/src/`
inside `the_fixtures_and_controls_a_test_of_the_built_program_uses/`.
At `1ad76c486e`,
`binary_support_program_names_and_time_bound.rs:16` embedded a build path in the test program.

```rust
// binary_support_program_names_and_time_bound.rs
pub const WRAPPER: &str = env!("CARGO_BIN_EXE_monochromatic-git-policy-cli");
```

At that revision `binary_support_fixture_directories.rs:237` used the constant.
Lines 124 to 136 tried the same source for both operations.

```rust
// binary_support_fixture_directories.rs
link_built_wrapper(Path::new(WRAPPER), wrapper.as_path(), store_root);
```

```rust
// binary_support_fixture_directories.rs
if let Err(error) = std::fs::hard_link(built, to) {
```

```rust
// binary_support_fixture_directories.rs
copy_executable(built, to);
```

The archive member `target/debug/monochromatic-git-policy-cli` matched the worker's executable.
An `execve` trace of the failing control showed both `NEXTEST_BIN_EXE_monochromatic-git-policy-cli` and
`CARGO_BIN_EXE_monochromatic-git-policy-cli` pointing into the extracted archive.
Rust's `env!` had already supplied a different string at compile time.

At `51b0d85298`,
`binary_support_program_names_and_time_bound.rs:21` to line 31 resolve that choice once per test process.
The fixture links,
service launches and guest checks share the result.

```rust
// binary_support_program_names_and_time_bound.rs
match std::env::var("NEXTEST_BIN_EXE_monochromatic-git-policy-cli") {
    Ok(path) => return path,
    Err(std::env::VarError::NotPresent) => {
        return env!("CARGO_BIN_EXE_monochromatic-git-policy-cli").to_owned();
    }
    Err(error) => panic!("cannot read the Git wrapper path from nextest: {error}"),
}
```

## Verification

Use the [archive task](git-wrapper-nextest-archive-with-an-external-target-directory.md)
in a disposable checkout on the builder.
Copy the archive and the matching package source to a separate computer without the original target directory.
Run from the copy of the package containing `Cargo.toml`.
Set `ARCHIVE` to the absolute path of the downloaded archive.
Give the fixture a private runtime directory with enough space in the socket path.

```sh
# package/git-policy/cli/mise.toml
cargo-nextest nextest run --archive-file "$ARCHIVE" --workspace-remap . --no-fail-fast \
  a_dead_holder_only_clears_the_reference_lock_beside_a_saved_pair \
  a_start_that_takes_a_lock_still_runs_the_pass \
  a_start_that_takes_no_lock_reads_no_record_and_lists_no_rerere_entry
```

- Before the fix the nominated tests failed while preparing a fixture.
  Four library tests from the same archive passed with real namespaces and tracing.
- With the new lookup all three command tests passed without creating the build path.
  The extracted program also answered help and version,
  passed the library linkage check and started the service with real Git.
- A separate failure named `no folder this account offers leaves room for a runtime directory's name`.
  The length check includes the generated child.
  A 36-byte candidate failed.
  A 35-byte candidate let the same four affected tests run.

## Replaying the release sources at 2026-12-13T10:42:35+00:00

Codex checked the fixtures at `aec053fe2a` on top of release `0.6.1-alpha.94`.
Clippy passed with the test switches enabled.
The archive held 42 files and its SHA-256 matched after the transfer.

The worker passed 62 of 66 selected tests.
All four failures reported that the run needed `strace`.
With the same archive and a private runtime directory on the host,
all 17 selected tests passed.
Codex matched each failed name with its passing host result.
The two lists shared 13 names and covered 70 distinct tests.
The worker's executable path was absent on the host.
This check did not run every archived test or simulate a missing tracer by declaring it unavailable.

## Verified workarounds

The [Btrfs guest run](../../package/git-policy/cli/doc/btrfs-controls-in-a-guest-2026-11-30.md)
extracted the executable at the original absolute path on a disposable guest.
That required the same layout.
Never place a different program at that path to make a check run.

## What does not work

Remapping an empty directory first produced `workspace root manifest` followed by a missing `Cargo.toml`.
Providing the manifest let the controls start.
It did not change the compiled path.
A working library test alone did not establish that any command test ran.

## Upstream filing artifact

No upstream filing.
The launch environment supplied an extracted executable.
The package fixtures had selected the build path.
