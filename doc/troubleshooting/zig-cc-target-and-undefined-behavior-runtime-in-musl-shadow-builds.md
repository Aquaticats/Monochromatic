# Zig 0.17.1 rejects a second musl target or leaves undefined symbols in Rust shadow builds

Codex reproduced this on an x86-64 OVH Kubernetes worker at 2026-12-13T00:54:38+00:00.
The cross-build workaround passed a disposable test.
Release settings remain undecided.

## Symptom

With `zig cc -target x86_64-linux-musl` as the target compiler,
both `mpm-shadow` and `cargo-shadow` reported this while compiling the locked `aws-lc-sys` 0.47.0.

```text
# compile-shadows-linked-to-rustls-with-musl-mpm.log
warning: aws-lc-sys@0.47.0: error: unable to parse target query 'x86_64-unknown-linux-musl': UnknownOperatingSystem
```

Suppressing the extra target got as far as the debug link.
The linker reported `undefined reference to` for `__ubsan_handle_type_mismatch_v1` in `crypto/bn_extra/convert.c`.
The failed links also named `__ubsan_handle_pointer_overflow` and `__ubsan_handle_out_of_bounds`.

## Root cause

These are separate failures.
The failed compiler command in the build log had an additional `--target=x86_64-unknown-linux-musl`.
That spelling is the Rust target.
Zig rejects it even when the invocation already carries its own target spelling.

With only the Zig target,
the default debug C object contains a call to a runtime handler that the Rust link could not resolve.
The controlled object comparison isolates the handler from the Rust crate and its build script.

## Verification

Use an empty scratch directory.
The worker used Zig 0.17.1 and Rust `1.102.0-nightly (e25a27c33 2026-12-10)`.
The two caller lockfiles at `87c16a7cd8` resolve `cc` 1.13.0 and `aws-lc-sys` 0.47.0.

```sh
# load.c in a disposable directory
printf '%s\n' 'int load(int *p) { return *p; }' >load.c
if zig cc -target x86_64-linux-musl --target=x86_64-unknown-linux-musl -O0 -c load.c -o bad.o
then exit 3
fi
zig cc -target x86_64-linux-musl -O0 -c load.c -o default.o
zig cc -target x86_64-linux-musl -O0 -fsanitize-trap=undefined -c load.c -o trapped.o
nm --undefined-only default.o
nm --undefined-only trapped.o
objdump -d trapped.o
```

- The command with both target spellings reports `UnknownOperatingSystem`.
- With only `-target x86_64-linux-musl`,
  `nm` shows `U __ubsan_handle_type_mismatch_v1` in `default.o`.
- With `-fsanitize-trap=undefined`,
  `nm` lists no undefined symbol in `trapped.o`.
  The disassembly shows `ud1` where the default build calls the handler.

## Verified workarounds

In an isolated x86-64 Linux checkout with the locked Rust nightly,
both musl targets installed and the workspace tools on `PATH`,
use this environment only for the experiment.

```sh
# package/mpm-shadow/cli/mise.toml and the sibling shadow build tasks
export CC_x86_64_unknown_linux_musl='zig cc -target x86_64-linux-musl'
export CC_aarch64_unknown_linux_musl='zig cc -target aarch64-linux-musl'
export AR_x86_64_unknown_linux_musl=ar AR_aarch64_unknown_linux_musl=ar
export CRATE_CC_NO_DEFAULTS=1
export CFLAGS_x86_64_unknown_linux_musl='-O2 -ffunction-sections -fdata-sections -fPIC -fsanitize-trap=undefined'
export CFLAGS_aarch64_unknown_linux_musl="$CFLAGS_x86_64_unknown_linux_musl"
host_bin="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="$host_bin/rust-lld"
export CARGO_PROFILE_RELEASE_STRIP=symbols
for target in x86_64-unknown-linux-musl aarch64-unknown-linux-musl
do
  for tool in mpm cargo pnpm search
  do
    mise run "//package/$tool-shadow/cli:build" -- --locked --target "$target" || exit 1
  done
done
```

Both optimized targets built for each tool.
The debug runs used `-O0` and the `build:debug` tasks.
Disabling compiler defaults affects every C compilation in the process.
Review required flags anew if dependencies change.
A failed check traps without a detailed sanitizer report.
A native release runner can use the repository's existing `musl-tools` approach if its rehearsal passes.

## What does not work

- Merely setting the target compiler leaves the second target spelling in the failed command.
- Dropping defaults and supplying optimization,
  section flags and position independent code alone still left the runtime references in the debug link.

## Upstream filing artifact

Nothing to add upstream.
The two failures combine caller choices of target spelling,
instrumentation and link inputs.
The isolated commands reproduce both effects without evidence of an upstream regression.
