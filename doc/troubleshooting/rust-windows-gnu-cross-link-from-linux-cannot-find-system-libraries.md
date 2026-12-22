# Rust on Linux cannot link a `x86_64-pc-windows-gnu` program: system libraries not found

## Symptom

`cargo check --target x86_64-pc-windows-gnu` passes,
and `cargo build` for the same target fails.
Seen on 2026-12-21 with the nightly toolchain and `rustup target add x86_64-pc-windows-gnu`,
in two steps.

With the default settings:

```text
# build output
error: error calling dlltool 'x86_64-w64-mingw32-dlltool': No such file or directory (os error 2)
```

With `-C dlltool=/usr/bin/llvm-dlltool -C linker=rust-lld -C linker-flavor=ld.lld -C link-self-contained=yes`:

```text
# build output
lld: error: unable to find library -lkernel32
lld: error: unable to find library -lmsvcrt
```

## Cause

A Windows GNU program links against MinGW import libraries and tools that are not part of this machine.
The target's `self-contained` folder here held only `crt2.o` and `dllcrt2.o`,
and `rustup component add rust-mingw-x86_64-pc-windows-gnu` answered that the toolchain
`does not contain component` for a Linux host.

## Workaround

Link with `zig`,
which ships those libraries,
through [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild),
and keep `llvm-dlltool` for the `raw-dylib` imports.
Verified with `cargo-zigbuild` 0.25.1 and `zig` 0.17.1.

```bash
# inside the crate folder; cargo-zigbuild installed into a scratch root
RUSTFLAGS='-C dlltool=/usr/bin/llvm-dlltool' cargo zigbuild --release --target x86_64-pc-windows-gnu
RUSTFLAGS='-C dlltool=/usr/bin/llvm-dlltool' cargo-zigbuild test --no-run --target x86_64-pc-windows-gnu
```

The resulting programs and test programs ran in a Windows 11 virtual machine.
Tradeoff:
this produces GNU-ABI programs,
not the MSVC ones a build on Windows makes.

## What does not work

- `rust-lld` with `link-self-contained=yes`:
  the libraries are still missing.
- `cargo check` as proof of a build:
  it does not link.

## Upstream filing decision

Nothing to file.
Cross-linking needing a MinGW toolchain is how the GNU targets work,
so the first filing constraint (upstream is at fault) does not hold,
and the others were not examined.
