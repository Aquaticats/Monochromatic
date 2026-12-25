/**
 The measured time of each crate's Clippy and rustfmt check, used to size and fill the Rust lint job's shards.

 The crates of run 51689544824 on 2026-12-24 carry what their targets took there; `package/ide/app` carries a guess that
 puts it first in a shard. The others carry the figure of the closure rule check for the same crate, run 51386600701 on
 2026-12-23, which compiles each crate too.

 @module
 */

/**
 The estimated time of a crate no run has measured.
 */
export const DEFAULT_RUST_LINT_MILLISECONDS: number = 60_000;

/**
 The estimated time of each crate that has a figure, in milliseconds.
 */
export const RUST_LINT_MILLISECONDS: Readonly<Record<string, number>> = {
  'package/async-prompt/cli': 115_000,
  'package/before-enter/cli': 22_000,
  'package/browser-selector/desktop-app': 123_000,
  'package/browserslist/core-rust': 60_000,
  'package/cargo-shadow/cli': 67_000,
  'package/catalog-specifier/core-rust': 43_000,
  'package/chromapm/cli': 45_000,
  'package/codex-plugin/bash-limit': 37_000,
  'package/cpu-temperature/cli': 47_000,
  'package/dependency-catalog/core-native': 26_000,
  'package/dependent-version-bump-check/core-rust': 35_000,
  'package/disposable-test-folders/core-rust': 46_000,
  'package/file-enforcer/cli': 45_000,
  'package/file-enforcer/core-rust': 44_000,
  'package/file-manager/app': 47_000,
  'package/file-manager/variant-gtk-sticky': 57_000,
  'package/file-manager/variant-qt': 226_000,
  'package/fix-packages-after-copying-a-folder/core-rust': 53_000,
  'package/forbidden-strings/cli': 242_000,
  'package/forbidden-strings/core': 42_000,
  'package/fs-id/c-library': 47_000,
  'package/fs-id/cli': 27_000,
  'package/fs-id/core-rust': 7_000,
  'package/fy/cli-rust': 53_000,
  'package/git-policy/cli': 310_000,
  'package/git-policy/cli.container-tests': 269_000,
  'package/git-policy/cli.e2e': 344_000,
  'package/git-policy/cli.mutation': 280_000,
  'package/ide/app': 1_500_000,
  'package/jsonc-edit/core-rust': 43_000,
  'package/linter/monochromatic-lint': 67_000,
  'package/linter/monochromatic-lint-closure': 40_000,
  'package/music-player/android-app/uniffi-bindgen': 82_000,
  'package/music-player/desktop-app': 125_000,
  'package/music-player/paired-text': 40_000,
  'package/music-player/search-core': 52_000,
  'package/music-player/truepeak-core': 27_000,
  'package/mutation-test/cli-cargo-mutants': 48_000,
  'package/nested-wayland-session/cli': 54_000,
  'package/parallel-work-within-a-budget/core-rust': 28_000,
  'package/pnpm-shadow/cli': 42_000,
  'package/search-shadow/cli': 46_000,
  'package/starting-and-watching-programs/core-rust': 29_000,
  'package/terminal/app': 412_000,
  'package/wg/cli-quicker-exempt': 1_000,
  'package/xml-edit/core-rust': 24_000,
  'package/zfs/request-to-openzfs-kernel-device': 40_000,
  'package/windows-firewall/pop-up-app': 101_000,
};
