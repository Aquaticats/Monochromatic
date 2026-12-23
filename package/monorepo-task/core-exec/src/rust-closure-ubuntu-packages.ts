/**
 The Ubuntu packages each Rust package of this repository needs installed before the closure rule
 `rust/avoidable-closure` of `monochromatic-lint` can check it, and the packages the rule cannot check on Linux at
 all.

 A plain Ubuntu machine with a C compiler, `pkg-config` and the repository's Rust toolchain covers every Rust package
 not named here. A package whose closure check needs an Ubuntu development package, a build tool or a cross compiler
 names it in {@link RUST_CLOSURE_UBUNTU_PACKAGES}; a package that cannot be checked on Linux is named with its reason
 in {@link RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX}.

 The list covers what the closure rule's `cargo check` needs, not what a release build or a running program needs.
 Some packages also need preparation no Ubuntu package provides, which is named here so a caller does not read their
 absence from the map below as "nothing to prepare":

 - `package/ide/app` needs the embedded runtime and license artifacts at `target/debug/runtime/manifest.json` and
   `target/crate-licenses.json`.
 - `package/terminal/app` needs `zig` on `PATH` and the fetched Ghostty inputs under `target/ghostty-offline`.
 - `package/windows-firewall/cli`, `package/windows-firewall/core-rust` and
   `package/windows-firewall/windows-service` need the `x86_64-pc-windows-gnu` Rust target installed.
 - `package/browser-selector/desktop-app`, `package/ide/app`, `package/music-player/desktop-app` and
   `package/terminal/app` build `skia-bindings` with its `binary-cache` feature, whose build script downloads prebuilt
   Skia binaries with `curl`, so the check needs `curl` and network access.

 @module
 */

//region Ubuntu packages a package's closure check needs

/**
 Ubuntu packages the closure rule needs installed before `cargo dylint` can check the named package, by repository
 package folder.

 The value of each entry is the apt package names passed to `apt-get install --no-install-recommends`. The keys are
 package folders relative to the repository root.
 */
export const RUST_CLOSURE_UBUNTU_PACKAGES: Readonly<Record<string, readonly string[]>> = {
  'package/browser-selector/desktop-app': [
    'libfontconfig-dev',
    'libfreetype-dev',
    'libglib2.0-dev',
    'libsqlite3-dev',
    'libudev-dev',
  ],
  'package/file-manager/app': [
    'libgtk-4-dev',
  ],
  'package/file-manager/variant-gtk-sticky': [
    'libgtk-4-dev',
  ],
  'package/file-manager/variant-qt': [
    'qt6-base-dev',
    'qt6-declarative-dev',
  ],
  'package/ide/app': [
    'libfontconfig-dev',
    'libfreetype-dev',
    'libudev-dev',
  ],
  'package/music-player/desktop-app': [
    'cmake',
    'libclang-dev',
    'libfontconfig-dev',
    'libfreetype-dev',
    'libpipewire-0.3-dev',
    'libspa-0.2-dev',
    'libudev-dev',
  ],
  'package/terminal/app': [
    'libfontconfig-dev',
    'libfreetype-dev',
    'libudev-dev',
  ],
  'package/windows-firewall/cli': [
    'gcc-mingw-w64-x86-64',
  ],
  'package/windows-firewall/core-rust': [
    'gcc-mingw-w64-x86-64',
  ],
  'package/windows-firewall/windows-service': [
    'gcc-mingw-w64-x86-64',
  ],
};

//endregion Ubuntu packages a package's closure check needs

//region Packages the closure rule cannot check on Linux

/**
 Rust package folders the closure rule cannot check on Linux, each with the reason it is left out.
 */
export const RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX: Readonly<Record<string, string>> = {
  'package/fy/cli-rust/tests/runner-registry-prefetch':
    'dependency-prefetch fixture crate with no tracked Cargo.lock; the offline --locked closure check refuses a '
      + 'package without a lockfile and no test runs it',
  'package/music-player/android-app/rust':
    'Android-only crate whose build needs the Android NDK and cargo-ndk, which Ubuntu packages do not provide',
};

//endregion Packages the closure rule cannot check on Linux
