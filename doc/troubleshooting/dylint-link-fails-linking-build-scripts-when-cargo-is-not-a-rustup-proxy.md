# Dylint 6.4.0's dylint-link fails linking build scripts when a non-proxy cargo is first on PATH: linking with dylint-link failed, environment variable not found: RUSTUP_TOOLCHAIN

Evidence date 2026-12-17,
from the kept logs of the container round of 2026-11-28
and Dylint at tag `v6.4.0`,
commit `703f588db3e50ca3519bc9abea2eac2a9308a70d`.

Issue 6739 records that the round
`pi-shared-subagent-driver-a-wrapper-that-answers-slowly-under-host-pressure-is-not-refused-as-no-wrapper-at-all-1`
met this failure and kept its evidence only in an expiring report.
The committed logs under
`package/linter/monochromatic-lint/doc/dylint-driver-proposal-evidence-2026-11-28/m1-f1-nonproxy-cargo/`
hold the failure this record quotes.
This run did not reproduce the failure again:
the 2026-11-28 instrumentation ran in a throwaway container with Dylint 6.4.0,
while the host now carries Dylint 6.6.0.

## Symptom

With the direct toolchain binaries `/opt/nonproxy/cargo` and `/opt/nonproxy/rustc` first on `PATH`,
`cargo dylint` exits `1` while building the lint library's build scripts.
The library is `package/linter/monochromatic-lint-closure`,
whose `.cargo/config.toml` sets `rustflags = ["-C", "linker=dylint-link"]`.

Each failed link ends with:

```text
error: linking with `dylint-link` failed: exit status: 1
...
 = note: some arguments are omitted. use `--verbose` to show all linker arguments
 = note: Error: environment variable not found: RUSTUP_TOOLCHAIN
```

The build then stops on the dependency build scripts:

```text
error: could not compile `serde_core` (build script) due to 1 previous error
error: could not compile `libc` (build script) due to 1 previous error
error: could not compile `proc-macro2` (build script) due to 1 previous error
```

The round recorded the last of those as `could not compile proc-macro2 (build script)`
and `linking with dylint-link failed`.
The failing link is in the lint library's own dependency build,
before the linted package is checked;
after the failure `/root/.dylint_drivers` does not exist,
so no Dylint driver was built either.

The complete failure is
`package/linter/monochromatic-lint/doc/dylint-driver-proposal-evidence-2026-11-28/m1-f1-nonproxy-cargo/log/warm.err.dylint-link-failure.txt`,
with the run transcript in the same folder's `run.txt`.

## Root cause

`dylint` removes `RUSTUP_TOOLCHAIN` from the environment of the library build.
At `internal/src/rustup.rs:15-21`:

[internal/src/rustup.rs at v6.4.0](https://github.com/trailofbits/dylint/blob/703f588db3e50ca3519bc9abea2eac2a9308a70d/internal/src/rustup.rs#L15-L21)

```rust
// internal/src/rustup.rs (tag v6.4.0)
impl SanitizeEnvironment for Command {
    fn sanitize_environment(&mut self) -> &mut Self {
        self.env_remove(env::CARGO);
        self.env_remove(env::RUSTC);
        self.env_remove(env::RUSTUP_TOOLCHAIN);
        self
    }
}
```

The library build calls `sanitize_environment` before running `cargo build --release`
(`dylint/src/library_packages/mod.rs:501-520`):

[dylint/src/library_packages/mod.rs at v6.4.0](https://github.com/trailofbits/dylint/blob/703f588db3e50ca3519bc9abea2eac2a9308a70d/dylint/src/library_packages/mod.rs#L501-L520)

```rust
// dylint/src/library_packages/mod.rs (tag v6.4.0)
        dylint_internal::cargo::build(&format!("workspace metadata entry `{}`", package.id.name()))
            .quiet(opts.quiet)
            .build()
            .sanitize_environment()
            .env(env::DYLINT_BUILDING_LIBRARIES, "1")
            .env_remove(env::RUSTFLAGS)
            .current_dir(&package.root)
            .args(["--release", "--target-dir", &target_dir.to_string_lossy()])
            .success()?;
```

`dylint-link` reads `RUSTUP_TOOLCHAIN` directly
(`dylint-link/src/main.rs:44-65`):

[dylint-link/src/main.rs at v6.4.0](https://github.com/trailofbits/dylint/blob/703f588db3e50ca3519bc9abea2eac2a9308a70d/dylint-link/src/main.rs#L44-L65)

```rust
// dylint-link/src/main.rs (tag v6.4.0)
    if (!env::enabled(env::DYLINT_BUILDING_LIBRARIES)
        || env::enabled(env::DYLINT_LINK_ENABLE_COPY_LIBRARY))
        && let Some(plain_path) = output_path(args.iter())?
        && let Some(lib_name) = parse_plain_path(&plain_path)
        && let cargo_pkg_name = env::var(env::CARGO_PKG_NAME)?
        && lib_name == cargo_pkg_name.replace('-', "_")
        && let rustup_toolchain = env::var(env::RUSTUP_TOOLCHAIN)?
...
fn linker() -> Result<PathBuf> {
    let rustup_toolchain = env::var(env::RUSTUP_TOOLCHAIN)?;
```

The design assumes the `cargo` in `PATH` is a rustup proxy.
The proxy reads the library directory's `rust-toolchain.toml`
and puts `RUSTUP_TOOLCHAIN` back into the environment of `cargo build` and its children.
In this round `run.txt` lists `/opt/nonproxy/cargo` first,
and the trace shows the build executing `/opt/nonproxy/rustc` rather than a rustup proxy.
`cargo` therefore starts `rustc` and `dylint-link` without the removed variable,
and every build script that links with `dylint-link` fails.
`dylint-link` is the reporter,
not the program that removed the variable.

`doc/troubleshooting/dylint-library-build-needs-a-rustup-proxy-cargo.md`
records the same failure and a fuller source trace for Dylint 6.6.0,
including this workstation's `cargo-shadow` wrapper,
which also passes the inherited environment to the real cargo unchanged.

## Verification

Versions in the 2026-11-28 run:
the CachyOS image `localhost/dylint-probe-base:2026-11-28b`,
`cargo-dylint` and `dylint-link` 6.4.0,
`rustup` 1.29.3,
the floating nightly `rustc 1.102.0-nightly (c82ce1563 2026-11-27)`,
the dated nightly `nightly-2026-11-16` (`rustc 1.102.0-nightly (5f4effd57 2026-11-13)`),
and the components are `rustc-dev`,
`llvm-tools-preview` and `rust-src`.

Failing catalog:

- In `m1-f1-nonproxy-cargo`,
  `/opt/nonproxy/cargo` is first on `PATH`.
  `run.txt` records `warm status 1`,
  and `log/warm.err.dylint-link-failure.txt` records `error: linking with dylint-link failed: exit status: 1`,
  `Error: environment variable not found: RUSTUP_TOOLCHAIN`,
  and the failures of the `serde_core`,
  `libc` and `proc-macro2` build scripts.
  The trace shows `/opt/nonproxy/cargo` and `/opt/nonproxy/rustc`,
  with no rustup proxy `cargo` in the build.
- The same round's planted-driver check in `run.txt` also ends with
  `Error: environment variable not found: RUSTUP_TOOLCHAIN`.

Working catalog:

- On 2026-12-16,
  with Dylint 6.6.0 on this host,
  the same library build succeeds when the directory holding the rustup proxy is first on `PATH`,
  as the runnable harness under "Verification" in
  `doc/troubleshooting/dylint-library-build-needs-a-rustup-proxy-cargo.md` shows.
  That harness runs both arms;
  the failing arm ends with `linking with dylint-link failed` and the missing variable,
  and the working arm builds the tiny library and reaches the check step.
- In the 2026-11-28 container,
  the proxy-first arm `m7-k-with-minimal-floating-channel`
  built the library in 47.13 seconds and the driver in 1 minute 13 seconds,
  with run status `0`.

The 2026-11-28 round did not run a clean proxy-first control of the failing 6.4.0 library build:
the second-round proxy arms hit a missing `rustc-dev` or a separate
`ErrorOutputType is private` compile failure on that day's floating nightly.
The failing 6.4.0 build was not reproduced again by this record's run.

## Verified workarounds

### Put the rustup proxy directory first on `PATH`

What it changes:
the build starts the rustup proxy (`cargo` and `rustc` under `/usr/bin` or another directory holding `rustup`)
before the direct toolchain binary and before `cargo-shadow`.
The proxy reads the library's `rust-toolchain.toml` and restores `RUSTUP_TOOLCHAIN` for the build.

What it gives up:
when the non-proxy `cargo` is `cargo-shadow`,
that wrapper and its trust checks and lean containment do not cover the library build;
the workaround needs a `rustup` installation;
and a direct toolchain binary left first on `PATH` fails the same way.

### Let the linter put the rustup proxy first for its `cargo dylint` child

What it changes:
`package/linter/monochromatic-lint/src/closure_cargo.rs` computes a `PATH`
with the directory holding the first `rustup` first,
and sets that list on the `cargo dylint` child.
`mise run lint:monochromatic-lint` already uses this path.

What it gives up:
the library build bypasses `cargo-shadow` as in the first workaround,
it still needs `rustup` on the inherited `PATH`,
and a direct `cargo dylint` call made outside the linter still needs the proxy first on `PATH`.

The full description and the 2026-12-16 verification of the linter change are in
`doc/troubleshooting/dylint-library-build-needs-a-rustup-proxy-cargo.md`.

### Pants Cargo targets run through the lock-toolchain wrapper

Evidence date 2026-12-19,
`cargo-dylint` and `dylint-link` 6.7.0,
and `nightly-2026-12-19`.
Pants copies only the environment names a target declares,
so the `RUSTUP_TOOLCHAIN` Mise exported from the lock to package tasks does not reach a Pants target.
On `main`,
`pants --no-pantsd export-codegen //package/linter/monochromatic-lint-closure:build`,
`:lint.clippy` and `:test` failed with the symptom above;
the same three passed after the wrapper below was added.

What it changes:
the program every Cargo target of the crate starts through `node` is
`package/linter/monochromatic-lint-closure/bin/cargo-with-lock-toolchain.ts`
(until 2026-12-23 the root `BUILD` named it as the system binary `cargo-with-lock-toolchain`),
and the Cargo targets of `package/linter/monochromatic-lint-closure` and the `test` target of
`package/linter/monochromatic-lint` run it.
The wrapper takes the channel from the nearest `rust-toolchain.toml` or,
when a package has none,
from `chromapm.lock.json`,
sets `RUSTUP_TOOLCHAIN`,
puts the directory holding the first `rustup` first on `PATH`,
and starts Cargo through that proxy.
The closure package's `bless` and `run` targets spawn the wrapper by path,
and the `package/linter/monochromatic-lint` test target no longer copies a host `RUSTUP_TOOLCHAIN`.

The tradeoff:
these Cargo builds bypass `cargo-shadow`,
so its trust checks and lean containment do not cover them,
and the wrapper needs a `rustup` on `PATH`;
without one it runs the first `cargo` on `PATH` with the lock's channel in `RUSTUP_TOOLCHAIN`,
which still lacks the proxy Dylint's driver build needs.
A package whose own `rust-toolchain.toml` names another channel uses that file,
as rustup would.

## What does not work

- Exporting `RUSTUP_TOOLCHAIN` to `monochromatic-lint` or to `cargo dylint` alone:
  `sanitize_environment` removes it before the library's `cargo build`.
- Keeping the toolchain's direct `cargo` binary first on `PATH`:
  a direct binary does not read `rust-toolchain.toml`,
  so `rustc` starts `dylint-link` without `RUSTUP_TOOLCHAIN`.
  This is the failing arm of `m1-f1-nonproxy-cargo` and of the 2026-12-16 harness.
- Reusing a library built earlier for the same toolchain:
  it passes only until the toolchain changes;
  a daily lock update moves the dated toolchain and forces a fresh library build,
  which meets the same failure again.

## Upstream filing decision

Nothing is filed,
commented on,
or opened upstream by this record.

- `.out-of-scope/` holds no file naming Dylint,
  `cargo-dylint`,
  `dylint-link` or rustup proxies.
- Constraint 1 (is it really upstream's fault):
  no.
  Removing `CARGO`,
  `RUSTC` and `RUSTUP_TOOLCHAIN` is deliberate,
  so the library directory's `rust-toolchain.toml` selects the toolchain;
  the design assumes a rustup proxy `cargo`,
  and this round and this host put a non-proxy `cargo` first on `PATH`.
- Constraints 2 to 5:
  not walked for a filing,
  because constraint 1 fails;
  no filing artifact is kept.
- Constraint 6:
  not walked,
  for the same reason.
- Filing is the poster's decision in any case,
  and this record makes no filing.

## Status

Unapproved and non-final;
the owner declares completion.
