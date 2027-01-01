# musicplayer-kotlin-bindgen

Status:
unapproved and non-final.
This crate holds the binary that generates the Kotlin side of the Android music player's UniFFI JNI binding.
The crate was added and its own build,
lint and clippy checks ran on the host;
the Gradle task `:app:generateUniffiKotlin` now calls it and the generated Kotlin compiles in the Android app.
With UniFFI's `loader_function` setting,
the Robolectric host test that loads the unmodified generated Kotlin passes
(`doc/troubleshooting/uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.md`).

## What the binary is for

`musicplayer-kotlin-bindgen` wraps the `uniffi-bindgen-kotlin-jni` crate's `main()` function,
which is UniFFI's Kotlin generator for the JNI backend (`src/main.rs` of this crate).
UniFFI expects a downstream crate to own a small bindgen executable that calls its library's `main()`;
this crate is that executable for the music player:
its `src/main.rs` returns `uniffi_bindgen_kotlin_jni::main()` unchanged.
The dependency is pinned in `[catalogs.pinned]` in `rust-catalog.toml` to the newest
`mozilla/uniffi-rs` main revision for its `loader_function` setting,
merged upstream as `2e66b4d8e031` (pull request 3130),
because the Kotlin generator,
the JNI runtime and the `uniffi` crate must agree on one version:
the generated Kotlin and the generated Rust scaffolding call each other by name.
No release contains the setting yet;
move the three entries back to crates.io exact pins together when 0.34 or a later release has it.
Each entry carries only `git` and `rev`;
the daily update's `update-catalog-branch-revisions.ts` holds `mozilla/uniffi-rs` and its `main` branch;
it asks `git ls-remote` for the branch's newest commit,
writes it as `rev`,
and lets the manifests and locks follow,
and returns to crates.io exact pins by hand when 0.34 or a later release has `loader_function`.
The crate is private (`publish = false`) and licensed `LGPL-3.0-or-later` like its sibling crates.

## How a build calls it

Build the binary with `cargo build --locked --release` in this directory,
or through its Pants target:

```sh
# package/music-player/android-app/uniffi-bindgen
pants --no-pantsd export-codegen //package/music-player/android-app/uniffi-bindgen:build
```

Then run the built `target/release/musicplayer-kotlin-bindgen` (or `cargo run --locked --`)
from the Cargo workspace root of the Android Rust crate with the `bindings` command:

```sh
# run from the workspace root holding the Rust crate that exports the UniFFI interface
musicplayer-kotlin-bindgen bindings src:<crate-name> <out-dir>
```

The form `src:<crate-name>` takes a Rust crate and generates from its Rust sources instead of from a
compiled library or a UDL file (`src/lib.rs` of `uniffi_bindgen`).
The generator runs `cargo metadata` in the current directory to find the named crate,
its dependency graph and its `uniffi.toml`,
then parses the Rust sources of the named crate and its transitive dependencies that depend on `uniffi`
(`src/cargo_metadata.rs` of `uniffi_bindgen`).
It writes the shared `uniffi/Uniffi.kt` and one `Uniffi.kt` plus `uniffi/Uniffi.kt` per generated package
under `<out-dir>` (`src/bindings/mod.rs` of `uniffi-bindgen-kotlin-jni`).
The shared Kotlin calls `System.loadLibrary("<cdylib>")` (`src/bindings/templates/ffi/Shared.kt` there),
unless `bindings.kotlin.loader_function` names a function it calls instead.
The cdylib name comes from the named crate's `cdylib` Cargo target through `cargo metadata`,
or from `bindings.kotlin.cdylib_name` in a `uniffi.toml`;
when neither names one,
the generator refuses with `Unknown cdylib name`
(`src/pipeline/root.rs` there).
The Gradle task `:app:generateUniffiKotlin` in `package/music-player/android-app/app/build.gradle.kts`
runs this call from `package/music-player/android-app/rust` over the crate's Rust sources and `search-core`'s
UniFFI surface,
writes under `app/build/generated/uniffi/kotlin`,
and registers that directory as a generated Kotlin source directory for every variant.

## What `main()` accepts

From `src/lib.rs`,
`src/cli.rs` and `src/main.rs` of `uniffi-bindgen-kotlin-jni` 0.33.0 in the cargo registry:

- The library function `uniffi_bindgen_kotlin_jni::main() -> anyhow::Result<()>` parses arguments with
  `clap` and runs one subcommand.
  The package's own binary unwraps that result.
- `bindings <source> <out-dir>` generates Kotlin bindings for `<source>` into `<out-dir>`.
  `<source>` is a path to a UDL file,
  a path to a compiled library,
  or `src:<crate-name>`.
  Its options are `--crate <name>` (limit output to one crate,
  or `uniffi` for the shared package only),
  `--config <path>` (global config file),
  `--metadata-no-deps`,
  `--features <feature>` (repeatable;
  enables features on the source crate),
  `--all-features`,
  `--no-default-features`,
  and `--target <triple>`.
- `pipeline <source>` prints the binding pipeline passes for inspection,
  with `--pass <name>`,
  `--no-diff`,
  `--type <filter>`,
  `--name <filter>` and the same source options.
- `--help` and `--version` come from `clap`;
  the declared name is `uniffi-bindgen` (so `--version` prints `uniffi-bindgen 0.33.0`),
  while the usage line of `--help` prints the name of the executable that was invoked.

## Configuration keys the generator reads

The generator merges configuration for each crate from three places
(`src/global_config.rs` and `src/cargo_metadata.rs` of `uniffi_bindgen`):
the `--config` file's `[defaults]` table,
the crate's own `uniffi.toml`,
and the `--config` file's `[crates.<name>]` override,
with later sources winning.
A `--config` file may also carry `[crate-roots]` mapping crate names to directories.
Each namespace's merged config table is passed to `Config::from_toml` (`src/pipeline/context.rs`).

`Config::from_toml` (`src/config.rs` of `uniffi-bindgen-kotlin-jni`) reads only the `[bindings.kotlin]` table:

- `package_name`:
  Kotlin package name for the namespace;
  defaults to `uniffi.<namespace>` and also names its output directory
  (`src/pipeline/context.rs`).
- `cdylib_name`:
  library name passed to `System.loadLibrary`;
  overrides the `cdylib` Cargo target name,
  and conflicting values between packages are refused (`src/pipeline/root.rs`).
- `loader_function`:
  optional fully qualified Kotlin function the generated `Scaffolding` initializer calls instead
  of `System.loadLibrary`;
  absent keeps `System.loadLibrary`;
  conflicting values between packages are refused.
  The relevant code is in `src/config.rs`,
  `src/pipeline/root.rs` and `src/bindings/templates/ffi/Shared.kt`.
  Upstream commit `2e66b4d8e031` adds this key.
- `generate_immutable_records`:
  boolean,
  makes records immutable by default (`src/config.rs`).
- `mutable_records`:
  list of record names that stay mutable (`src/config.rs`).
- `omit_checksums`:
  boolean accepted by the config struct;
  the field is not referenced elsewhere in the crate's source at this version.
- `custom_types`:
  map of type name to a table with `imports`,
  `type_name`,
  `into_custom` or `lift`,
  and `from_custom` or `lower`
  (`src/config.rs`,
  `src/pipeline/custom.rs`).
- `android`:
  boolean;
  default for the Android cleaner choice.
- `android_cleaner`:
  optional boolean;
  defaults to `android`,
  and selects the Android cleaner in the generated code
  (`src/config.rs`,
  `src/pipeline/root.rs`).
- `kotlin_target_version`:
  string of one to three numeric components;
  from 1.9.0 it enables enum `entries` (`src/config.rs`,
  `src/pipeline/enums.rs`).
- `java_8_compatible`:
  boolean,
  changes generated cleanup and reachability code (`src/config.rs`,
  `src/pipeline/root.rs`).
- `exclude`:
  list of strings accepted by the config struct;
  the field is not referenced elsewhere in the crate's source at this version.

The `cargo metadata` crate-discovery layer also reads two Cargo package metadata keys in the
source crate (`src/cargo_metadata.rs` of `uniffi_bindgen`):
`[package.metadata.uniffi] skip_parsing = true` skips a crate,
and `exclude_packages = [ ... ]` excludes named crates from source parsing.

## Checks

Run from the repository root:

```sh
# package/music-player/android-app/uniffi-bindgen
pants --no-pantsd export-codegen //package/music-player/android-app/uniffi-bindgen:build
pants --no-pantsd export-codegen //package/music-player/android-app/uniffi-bindgen:lint
pants --no-pantsd export-codegen //package/music-player/android-app/uniffi-bindgen:lint.clippy
```
