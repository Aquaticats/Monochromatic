# A Windows program cross-built with Ubuntu 24.04's MinGW-w64 crashes at its start

## Symptom

On 2026-12-25 the desktop music player was built on Ubuntu 24.04
for `x86_64-pc-windows-gnu` with the distribution's `gcc-mingw-w64-x86-64` (the `posix` variant)
and Rust `nightly-2026-12-24`.
The build succeeded.
In a Windows Server 2025 guest every program of it,
the player with `--licenses` and the unit tests with `--list` included,
ended with `0xC0000005` (access violation) and printed nothing.

## Cause

Not looked into.

## What works

Build for `x86_64-pc-windows-gnullvm` with [llvm-mingw](https://github.com/mstorsjo/llvm-mingw) (release `20261215`,
the `ucrt` archive for Ubuntu):

- `CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER` and `CC_x86_64_pc_windows_gnullvm`
  name its `x86_64-w64-mingw32-clang`;
- `CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS` is `-C target-feature=+crt-static`.

The programs ran in the guest.
The releases are built with another toolchain,
so such a build shows behavior and is not a release.
