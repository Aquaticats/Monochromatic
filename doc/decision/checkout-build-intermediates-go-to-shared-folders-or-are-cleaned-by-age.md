# Checkout build intermediates go to shared folders or are cleaned by age

Recorded 2026-12-28 from the owner's request.
The main checkout's `package/ide/app/target` held about 19,000 folders
(`debug` 8,117,
`dylint` 5,116,
`release` 3,389,
`runtime-config` 2,414)
written between 2026-12-16 and 2026-12-27,
with smaller copies under `package/music-player` and `package/nested-wayland-session`.

## Cause

- `package/ide/app/target/debug/build` and `target/release/build` are Cargo build-dir output.
  Its `.rustc_info.json` names `/rustup/toolchains/nightly-2026-12-15-x86_64-unknown-linux-gnu`,
  the path inside the container image (`Containerfile` sets `ENV RUSTUP_HOME=/rustup`),
  so the IDE container tasks wrote them because the image has no host `~/.cargo/config.toml` build-dir setting.
- Host `package/ide/app` tasks (`runtime`,
  `test.wayland`,
  `lint.clippy`) explicitly set
  `CARGO_BUILD_BUILD_DIR` to the package `target`,
  and the linter's `ide-runtime-artifacts` prerequisite set it to
  `target/dylint` so the IDE `build.rs` could find `target/debug/runtime` and `target/crate-licenses.json`.
- `package/ide/app/target/dylint` has `.rustc_info.json` naming
  `/home/user/.rustup/toolchains/nightly-2026-12-27-x86_64-unknown-linux-gnu`,
  so it came from host runs.
  Dylint builds its libraries in `target/dylint/libraries/<hash>/release` and
  its check target in `target/dylint/target/<toolchain>/debug`;
  the linter's override placed the whole
  package build-dir there too.
- `package/music-player/desktop-app/target/windows-gnu` and
  `package/nested-wayland-session/cli/target` have `.rustc_info.json` naming `/rustup/...`,
  from their container branches.
  The Windows GNU container task passes
  `CARGO_TARGET_DIR=/package/music-player/desktop-app/target/windows-gnu`.
- `package/ide/app/target/runtime-config` is the private XDG state the `runtime` task gave `ide-runtime`
  besides its published `target/<profile>/runtime` artifacts.

## Decision

- The IDE `build.rs` reads `target/<profile>/runtime` and `target/crate-licenses.json` from the package's
  own `target` directory.
- The host IDE tasks stop overriding `CARGO_BUILD_BUILD_DIR`,
  and the linter stops linking artifacts into
  `target/dylint` and stops overriding its build dir.
- The IDE,
  nested-wayland and music-player container images set `CARGO_BUILD_BUILD_DIR=/cargo/build`
  in their Cargo volume.
- The linter gives `cargo dylint` `DYLINT_LIBRARIES_DIR` and `CARGO_TARGET_DIR` under the per-user cache
  directory `monochromatic-lint` under `$XDG_CACHE_HOME` or `~/.cache`.
- The `runtime` task keeps its private XDG state beside the user's cache,
  not in the checkout.
- The standing `cargo-shadow lean` units pass applies its age rule to checkout target profiles as well as the
  shared build folder,
  using the same access times,
  build locks and process scan.
  It removes only Cargo unit paths,
  never a final artifact beside them or a running program's file.
  The checkout profile walk reaches four levels so a Dylint library profile is listed.

## Rejected

- Leaving the standing folders to grow:
  any new worktree copies them.
- Letting the cleanup delete whole checkout `target` directories:
  those hold the programs and task outputs people
  start,
  including `target/release/monochromatic-ide` and `target/debug/runtime`.
- Deleting the standing folders by hand in this change:
  the owner asked that the standing cleanup decide them,
  under its locks,
  by age and use.

## Standing folders not removed here

The standing folders are left in place.
`cargo-shadow lean run --dry-run --only units` judges them and lists the old unit paths it would remove in
`package/ide/app/target`,
`package/music-player/desktop-app/target` and
`package/nested-wayland-session/cli/target`.
It leaves final artifacts (`target/release/monochromatic-ide`,
`target/debug/runtime`,
`target/crate-licenses.json`,
`target/release/monochromatic-nested-wayland-session`,
`target/windows-gnu/x86_64-pc-windows-gnu/release/music-player.exe`) and the non-Cargo
`target/runtime-config` folder.
That folder needs `rm --recursive target/runtime-config` once the runtime task
has moved its new state out of the checkout.
