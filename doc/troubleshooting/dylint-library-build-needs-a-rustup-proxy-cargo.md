# cargo-dylint 6.6.0 removes RUSTUP_TOOLCHAIN before building its library, so dylint-link fails under a non-rustup cargo: environment variable not found: RUSTUP_TOOLCHAIN

Evidence date 2026-12-16,
host with `cargo-dylint` and `dylint-link` 6.6.0 (`chromapm.lock.json`,
the `cargo:cargo-dylint` and `cargo:dylint-link` rows),
`cargo-shadow` 0.1.5-alpha.54 and `monochromatic-lint` 0.5.2-alpha.32,
under `nightly-2026-12-16` and `nightly-2026-12-15`.
Upstream tag `v6.6.0` is commit `181d810680137a1831802e78f7c89adde408de36`;
every citation of upstream source in this file is pinned to that commit.

## Symptom

`monochromatic-lint` reports `rust/avoidable-closure` as a processing failure on every Rust package when its closure library has to be built for the active toolchain:

```text
rust/avoidable-closure could not check this package: `cargo dylint` exited with 1. The result is incomplete, so the run cannot be trusted. The end of cargo's messages was:

error: linking with `dylint-link` failed: exit status: 1
...
 = note: Error: environment variable not found: RUSTUP_TOOLCHAIN
```

The same failure comes from `cargo dylint` when the closure library's `Cargo.toml` is built directly with the repository's `cargo-shadow` first on `PATH`,
including when `RUSTUP_TOOLCHAIN` is exported to `cargo dylint` itself.
The failure is in the library build,
not in the linted package's own `cargo check`:
`dylint-link` is the linker configured by the library's `.cargo/config.toml`,
and the build scripts of its dependencies fail first.

## Root cause

`monochromatic-lint` starts `cargo dylint` with `RUSTUP_TOOLCHAIN` in the environment
(`package/linter/monochromatic-lint/src/closure_cargo.rs`,
`run_dylint`).
`cargo-dylint` then computes the library's toolchain,
and `dylint`'s `library_packages::build_library` starts `cargo build --release` after `sanitize_environment`:
[dylint/src/library_packages/mod.rs:507-524](https://github.com/trailofbits/dylint/blob/181d810680137a1831802e78f7c89adde408de36/dylint/src/library_packages/mod.rs#L507-L524).

```rust
// dylint/src/library_packages/mod.rs (tag v6.6.0)
pub fn build_library(opts: &opts::Dylint, package: &Package) -> Result<PathBuf> {
    let path = package.library_path_with_toolchain();

    if !opts.library_selection().no_build {
        // smoelius: Clear `RUSTFLAGS` so that changes to it do not cause workspace metadata entries
        // to be rebuilt.
        cargo::build(&format!("workspace metadata entry `{}`", package.id.name()))
            .quiet(opts.quiet)
            .build()
            .sanitize_environment()
            .env_remove(env::RUSTFLAGS)
            .current_dir(&package.root)
            .args([
                "--release",
                "--target-dir",
                &package.target_directory.to_string_lossy(),
            ])
            .success()?;
```

Sanitizing removes `CARGO`,
`RUSTC` and `RUSTUP_TOOLCHAIN`:
[internal/src/rustup.rs:15-22](https://github.com/trailofbits/dylint/blob/181d810680137a1831802e78f7c89adde408de36/internal/src/rustup.rs#L15-L22).

```rust
// internal/src/rustup.rs (tag v6.6.0)
impl SanitizeEnvironment for Command {
    fn sanitize_environment(&mut self) -> &mut Self {
        self.env_remove(env::CARGO);
        self.env_remove(env::RUSTC);
        self.env_remove(env::RUSTUP_TOOLCHAIN);
        self
    }
}
```

The library's `.cargo/config.toml` sets `rustflags = ["-C", "linker=dylint-link"]`,
so the `cargo build` runs `dylint-link` as the linker.
`dylint-link` reads `RUSTUP_TOOLCHAIN` in `linker()` and in its `main`:
[dylint-link/src/main.rs:18-56](https://github.com/trailofbits/dylint/blob/181d810680137a1831802e78f7c89adde408de36/dylint-link/src/main.rs#L18-L56).

```rust
// dylint-link/src/main.rs (tag v6.6.0)
fn main() -> Result<()> {
...
        && let rustup_toolchain = env::var(env::RUSTUP_TOOLCHAIN)?
...
fn linker() -> Result<PathBuf> {
    let rustup_toolchain = env::var(env::RUSTUP_TOOLCHAIN)?;
```

The design assumes the `cargo` in `PATH` is a rustup proxy:
the proxy reads the library directory's `rust-toolchain.toml` and puts `RUSTUP_TOOLCHAIN` into the environment of `cargo build` and its children.
This workstation's `cargo` on `PATH` is the repository's `cargo-shadow` wrapper,
whose real `cargo` is `.cache/toolchain-bin/cargo`,
a direct symbolic link to the toolchain's `cargo` binary rather than to `rustup`.
`cargo-shadow` passes the inherited environment to the real `cargo` unchanged,
so the removed `RUSTUP_TOOLCHAIN` is not restored,
and `rustc` starts `dylint-link` without the variable.

The variable is present in the linter's own process and when `cargo-dylint` starts,
is removed by `dylint` before the library's `cargo build`,
and is absent at `dylint-link`.
`dylint-link` is the reporter,
not the program that removed it.

## Verification

Versions under test:

- `cargo-dylint` 6.6.0 and `dylint-link` 6.6.0,
  from `chromapm.lock.json`;
- `cargo-shadow` 0.1.5-alpha.54 and `monochromatic-lint` 0.5.2-alpha.32;
- `rustc 1.102.0-nightly (2c3183f9c 2026-12-15)` from `nightly-2026-12-16` (and the day before's `nightly-2026-12-15`,
  which is still installed);
- a throwaway `cdylib` library whose `.cargo/config.toml` sets `rustflags = ["-C", "linker=dylint-link"]`,
  and a throwaway package with a `Cargo.lock`.

The failing catalog,
each arm in its own `systemd-run --user --scope`:

- `PATH` starts with a directory holding `cargo-shadow` as `cargo`,
  followed by a directory holding the toolchain's direct `cargo` binary,
  with `/usr/bin` later.
  `RUSTUP_TOOLCHAIN=nightly-2026-12-16` is exported to the linter.
  `monochromatic-lint --config <config> <package>/src/lib.rs` ends `2`,
  and the `cargo dylint` message names `linking with dylint-link failed` and `Error: environment variable not found: RUSTUP_TOOLCHAIN`.
  The same happens with `RUSTUP_TOOLCHAIN=nightly-2026-12-15`,
  with `cargo-dylint` and `dylint-link` 6.4.0 or 6.5.0,
  with `cargo-shadow` 0.1.5-alpha.53,
  and with `monochromatic-lint` 0.5.2-alpha.31.
- A direct `cargo-dylint` run of the same form,
  with `cargo shadow` first on `PATH` and `RUSTUP_TOOLCHAIN=nightly-2026-12-16`,
  fails in the same library build,
  even though `cargo-dylint` received the variable.

The working catalog:

- The same command with the directory holding `rustup` and its proxy `cargo` first on `PATH`
  (for example `/usr/bin` before `.cache/cargo-shadow-bin` and `.cache/toolchain-bin`)
  builds the library and proceeds to the check step.
  The linter's own process still sees `RUSTUP_TOOLCHAIN` exported,
  and Dylint's internal `cargo build` starts the rustup proxy,
  which restores the variable for `rustc` and `dylint-link`.
- The linter built from `package/linter/monochromatic-lint` after the change below
  puts the directory holding `rustup` first in the `PATH` of its `cargo dylint` child
  and builds the library with `cargo-shadow` first in the caller's `PATH`.

A runnable reproduction of the failing library build,
from the repository root of a checkout whose lock has the tools above:

```sh
# Build a tiny library whose linker is dylint-link and a tiny package with a lock file.
d=$(mktemp --directory "${HOME}/temp/agent/dylint-library-build-repro.XXXXXXXX")
mkdir -p "$d/lib/src" "$d/lib/.cargo" "$d/pkg/src"
printf '%s\n' '[package]' 'name = "tiny-lint-library"' 'version = "0.1.0"' 'edition = "2024"' '' '[lib]' 'crate-type = ["cdylib"]' '' '[workspace]' > "$d/lib/Cargo.toml"
printf '%s\n' 'pub fn one() -> u32 { return 1; }' > "$d/lib/src/lib.rs"
printf '%s\n' '[toolchain]' 'channel = "nightly-2026-12-16"' 'components = ["llvm-tools-preview", "rustc-dev"]' > "$d/lib/rust-toolchain.toml"
printf '%s\n' "[target.'cfg(all())']" 'rustflags = ["-C", "linker=dylint-link"]' > "$d/lib/.cargo/config.toml"
printf '%s\n' '[package]' 'name = "tiny-lint-target"' 'version = "0.1.0"' 'edition = "2024"' '' '[workspace]' > "$d/pkg/Cargo.toml"
printf '%s\n' 'pub fn one() -> u32 { return 1; }' > "$d/pkg/src/lib.rs"
(cd "$d/pkg" && /home/user/.rustup/toolchains/nightly-2026-12-16-x86_64-unknown-linux-gnu/bin/cargo generate-lockfile --offline)
# Failing arm: cargo-shadow first on PATH.
PATH="$PWD/.cache/cargo-shadow-bin:$PWD/.cache/toolchain-bin:$PATH" \
RUSTUP_TOOLCHAIN=nightly-2026-12-16 RUSTUP_AUTO_INSTALL=0 \
cargo dylint --path "$d/lib" --manifest-path "$d/pkg/Cargo.toml" -- --locked
# Working arm: the rustup proxy first on PATH.
PATH="/usr/bin:$PWD/.cache/cargo-shadow-bin:$PWD/.cache/toolchain-bin:$PATH" \
RUSTUP_TOOLCHAIN=nightly-2026-12-16 RUSTUP_AUTO_INSTALL=0 \
cargo dylint --path "$d/lib" --manifest-path "$d/pkg/Cargo.toml" -- --locked
```

The failing arm prints `error: linking with dylint-link failed` and ends with `Error: environment variable not found: RUSTUP_TOOLCHAIN`.
The working arm builds the tiny library and then stops at the check step,
because the stand-in is not a Dylint library and exports no `dylint_version` symbol;
that is after the library build this page concerns.

## Verified workarounds

### The linter puts the rustup proxy directory first for its `cargo dylint` child

What it changes:
`package/linter/monochromatic-lint/src/closure_cargo.rs` computes
`path_with_rustup_proxy_first` from the inherited `PATH` and sets that list on the `cargo dylint` child,
after the package setup's variables.
The directory holding the first executable `rustup` on `PATH` goes first,
and every other entry stays in order.
`run_dylint` takes the inherited search path from the closure step.
The directory holding the rustup proxy is the one `dylint_internal` assumes holds `cargo`;
the child's other variables are inherited unchanged.

What it gives up:
Dylint's library build no longer runs through `cargo-shadow`,
so the shadow's trust checks and lean containment do not cover that build.
It needs a `rustup` on the inherited `PATH`;
when none is found,
the child keeps the inherited `PATH`.

### Run the linter or `cargo dylint` with the proxy first on `PATH`

What it changes:
nothing in the repository;
a person or task puts `/usr/bin` (or another rustup proxy directory) before `.cache/cargo-shadow-bin` and `.cache/toolchain-bin` on `PATH`
and exports `RUSTUP_TOOLCHAIN` to the lock's toolchain.

What it gives up:
the same bypass of `cargo-shadow` for the build,
and a remembered environment step.
`mise run lint:monochromatic-lint` already does this in `package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts`;
a direct call to `monochromatic-lint` did not.

## What does not work

- Exporting `RUSTUP_TOOLCHAIN` to `monochromatic-lint` or to `cargo dylint` alone:
  `dylint`'s `sanitize_environment` removes it before the library's `cargo build`.
- Keeping the toolchain's direct `cargo` binary first on `PATH`:
  `cargo-shadow` finds it as the real cargo,
  but a direct `cargo` binary does not read `rust-toolchain.toml`,
  so it starts `rustc` and `dylint-link` without `RUSTUP_TOOLCHAIN`.
  Measured with `nightly-2026-12-15` and `nightly-2026-12-16`,
  and with `cargo-dylint`/`dylint-link` 6.4.0,
  6.5.0 and 6.6.0.
- Reusing a library built earlier for the same toolchain passes until the toolchain changes:
  a daily lock update moves the dated toolchain and forces a fresh library build,
  which exposes the failure again.
  This is why the failure appeared for every package after the 2026-12-16 move,
  although the code of `cargo-dylint`,
  `dylint-link`,
  `cargo-shadow` and `monochromatic-lint` had already had the same behavior on 2026-12-15.

## Upstream filing decision

Nothing is filed,
commented on,
or opened upstream by this round.

- `.out-of-scope/` holds `bun-install.md`,
  `cargo-workspace.md`,
  `claude-code-upstream-bugs.md`,
  `codeberg.md`,
  `codex-harness.md`,
  `jsr.md`,
  `lightningcss.md`,
  `low-impact-typescript-formatting.md`,
  `module-es-monolith.md`,
  `pi-gpt55-long-context.md`,
  `terminal-title-fork-parity-tests.md` and `typescript-project-references.md`.
  None names Dylint,
  cargo-dylint,
  dylint-link or rustup proxies.
- Constraint 1 (really upstream's fault):
  no.
  Removing `CARGO`,
  `RUSTC` and `RUSTUP_TOOLCHAIN` is deliberate,
  so the directory's `rust-toolchain.toml` selects the toolchain;
  the design assumes the `cargo` on `PATH` is a rustup proxy,
  and the trigger is this host's `cargo-shadow` wrapper first on `PATH`.
  `doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md`
  records the same conclusion for `dylint_testing`.
- Constraints 2 to 5:
  not walked for a filing,
  because constraint 1 fails;
  no filing artifact is kept.
  Filing is the poster's decision in any case,
  and this run makes no filing.

## Status

Unapproved and non-final;
the owner declares completion.
The linter change is tested in `package/linter/monochromatic-lint/src/closure_cargo_tests.rs`,
and the harness above was run on this host on 2026-12-16.
