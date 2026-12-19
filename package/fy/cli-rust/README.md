# rust-cli-fy

Calls a function of a local Rust library crate from the command line,
by compiling a small Cargo script and running it.

It is the Rust counterpart of [`cli-fy`](../cli/README.md).
This piece implements the plain-word call only;
an expression form and a function-listing form are not built yet.

## Use

Build the command from the repository root.

```bash
# Monochromatic/
task-run //package/fy/cli-rust:build
```

The built binary is `package/fy/cli-rust/target/release/rust-cli-fy`.

```sh
# run from the repository root
rust-cli-fy package/fs-id/core-rust/Cargo.toml resolve_fs_id /
```

The printed answer has the library value's own `Debug` or `Display` text;
the identity above is not quoted here.
Run the same call on this checkout to print a real identity.

`--release` builds and runs Cargo's release profile.
The default is Cargo's debug profile.

```text
rust-cli-fy [--release] <CRATE> <FUNCTION> [WORD]...
```

### Finding the crate

`<CRATE>` is one of:

- a path to a crate's `Cargo.toml`;
- a path to a crate folder holding `Cargo.toml`;
- a bare package name found by `cargo metadata` in the current folder's Cargo workspace.

A bare package name works only inside a Cargo workspace that contains that package;
the repository root has no `Cargo.toml`,
so calls from there name a path.
The Rust path in generated code comes from the library target name in Cargo metadata,
not from the package name,
so a crate whose library name differs from its package name still works.

`<FUNCTION>` is the function path inside that library,
such as `resolve_fs_id` or `module::function`.
It must be identifier segments separated by `::`;
anything else is refused before Cargo runs.

### Argument words

Unlike `cli-fy`,
words are not parsed as JSON.
Each word is converted to the type the called function's parameter declares,
and the compiler infers that type from the function signature.

Supported word types are `&str`,
`&Path`,
`String`,
`PathBuf`,
`bool`,
`char`,
`i8`,
`i16`,
`i32`,
`i64`,
`i128`,
`isize`,
`u8`,
`u16`,
`u32`,
`u64`,
`u128`,
`usize`,
`f32` and `f64`.
A word that does not parse prints an error on standard error and exits nonzero.
An unsupported parameter type or a wrong argument count is a compiler error,
printed on standard error with a failing status.

### Output and errors

A returned value prints with `Display` when its type implements it,
otherwise with `Debug`.
A returned `Result::Ok` prints its payload the same way.
A returned `Result::Err` prints the error on standard error,
with `Display` when the error implements it and `Debug` otherwise,
and the command exits nonzero.
The launched program's exit status is passed back to the shell.

A tool failure prints one line starting `rust-cli-fy:` on standard error and exits 1.
A command-line usage error is reported by `clap` and exits 2.

### Builds and the crate's lockfile

The command runs nightly Cargo with `-Zscript` and `-Zunstable-options`.
It copies the called crate's workspace `Cargo.lock` into the generated call's entry,
lets `cargo metadata` add only the generated root package `rust_cli_fy_call`,
checks that no dependency version differs from the called crate's lock,
and then runs every build with `--locked`.
A crate without a `Cargo.lock` is refused.

All generated files and build output stay under the called crate's Cargo target directory,
the `target_directory` from `cargo metadata`:

- the entry sits at `<target_directory>/rust-cli-fy/<sha256 of the canonical manifest path>/`;
- the target and build directories come from Cargo metadata's `target_directory` and `build_directory`,
  so build output already present for the called crate is shared with the first call;
- `cargo clean` in the called crate removes the generated entries with its own build output.

The called crate's source is never modified.

## Measurements on this machine

Measured on 2026-12-19 on this machine with the release binary built from this tree.
The called crate was a copy of `package/fs-id/core-rust` without its `target/` folder.
The prebuilt arm ran `cargo build --lib --offline` in the copy before its first `rust-cli-fy` call.
Each arm took 3 first-call trials,
alternating which arm ran first,
and each trial made 5 repeated calls of `resolve_fs_id /`.
All calls ran with `CARGO_NET_OFFLINE=true`;
the elapsed time covers the whole `rust-cli-fy` process,
including its Cargo child.

- First call,
  crate not prebuilt:
  median 2953.9 ms,
  range 2550.2 to 3180.4 ms (3 trials).
- First call,
  crate prebuilt:
  median 563.9 ms,
  range 415.3 to 564.0 ms (3 trials).
- Repeated call,
  crate not prebuilt:
  median 71.0 ms,
  range 51.8 to 108.9 ms (15 calls).
- Repeated call,
  crate prebuilt:
  median 67.5 ms,
  range 52.3 to 102.7 ms (15 calls).
- Preparation build in the prebuilt arm:
  median 2792.7 ms,
  range 2679.6 to 3595.5 ms (3 builds).

The prebuilt crate's shared target and build directories made its first call about five times faster
than the first call of the same crate without a prior build;
the repeated calls were within one another's spread.

## Checks

```text
task-run //package/fy/cli-rust:lint:types
task-run //package/fy/cli-rust:test
mise run lint:monochromatic-lint -- package/fy/cli-rust
```

The tests run the built command against `package/fs-id/core-rust` and disposable fixture crates,
covering string,
number,
`Display`,
`Debug`-only and `Result` returns,
a renamed library target,
workspace package lookup,
release builds and refusal paths.

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-19;
no reviewer from another vendor has read it.
Built,
linted and tested on Linux;
macOS and Windows were not run here.
