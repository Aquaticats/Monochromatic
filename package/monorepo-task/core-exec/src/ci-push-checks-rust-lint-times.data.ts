/**
 The measured time of each crate's Clippy and rustfmt check, used to size and fill the Rust lint job's shards.

 The figures are the `  <folder> <seconds>` lines after `Seconds each crate took:` in Rust Clippy and rustfmt jobs,
 excluding crates the job names red. `ci-push-checks-renew-measured-times.ts` renews the table from the newest finished
 whole runs of `main`; the first figures came from run 51699312042 on 2026-12-24 and run 51689544824 for the closure
 linter crate.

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
  'package/async-prompt/cli': 50_000,
  'package/before-enter/cli': 20_000,
  'package/browser-selector/desktop-app': 91_000,
  'package/browserslist/core-rust': 53_000,
  'package/cargo-shadow/cli': 63_000,
  'package/catalog-specifier/core-rust': 4_000,
  'package/chromapm/cli': 57_000,
  'package/codex-plugin/bash-limit': 3_000,
  'package/cpu-temperature/cli': 5_000,
  'package/debounced-folder-watch/core-rust': 5_000,
  'package/dependency-catalog/core-native': 2_000,
  'package/dependent-version-bump-check/core-rust': 3_000,
  'package/desktop-notification/core-rust': 11_000,
  'package/disposable-test-folders/core-rust': 5_000,
  'package/drive-answer/core-rust': 5_000,
  'package/drive-unmount-notice/core-rust': 12_000,
  'package/file-enforcer/cli': 26_000,
  'package/file-enforcer/core-rust': 29_000,
  'package/file-manager/app': 33_000,
  'package/file-manager/variant-gtk-sticky': 33_000,
  'package/file-manager/variant-qt': 138_000,
  'package/file-read-ahead/core-rust': 5_000,
  'package/fix-packages-after-copying-a-folder/core-rust': 10_000,
  'package/forbidden-strings/cli': 186_000,
  'package/forbidden-strings/cli.fuzz': 92_000,
  'package/forbidden-strings/core': 6_000,
  'package/forbidden-strings/core.bench': 207_000,
  'package/forbidden-strings/core.fuzz': 11_000,
  'package/fs-id/c-library': 5_000,
  'package/fs-id/cli': 6_000,
  'package/fs-id/core-rust': 7_000,
  'package/fy/cli-rust': 14_000,
  'package/git-policy/cli': 203_000,
  'package/git-policy/cli.bench': 171_000,
  'package/git-policy/cli.container-tests': 200_000,
  'package/git-policy/cli.e2e': 186_000,
  'package/git-policy/cli.fuzz': 173_000,
  'package/git-policy/cli.mutation': 237_000,
  'package/ide/app': 1_212_000,
  'package/installing-a-user-unit/core-rust': 3_000,
  'package/jsonc-edit/core-rust': 6_000,
  'package/jsonc-edit/core-rust.bench': 5_000,
  'package/jsonc-edit/core-rust.fuzz': 11_000,
  'package/linter/monochromatic-lint': 48_000,
  'package/linter/monochromatic-lint-closure': 40_000,
  'package/linter/monochromatic-lint.fuzz': 44_000,
  'package/media-controls/core-rust': 12_000,
  'package/mounted-volumes/core-rust': 3_000,
  'package/music-player/android-app/uniffi-bindgen': 26_000,
  'package/music-player/desktop-app': 115_000,
  'package/music-player/paired-text': 7_000,
  'package/music-player/search-core': 12_000,
  'package/music-player/sound-output-recovery': 2_000,
  'package/music-player/truepeak-core': 8_000,
  'package/music-player/truepeak-core.bench': 6_000,
  'package/mutation-test/cli-cargo-mutants': 13_000,
  'package/nested-wayland-session/cli': 35_000,
  'package/nested-wayland-session/starting-a-program-in-a-test-rust': 4_000,
  'package/old-leftover-removal/core-rust': 4_000,
  'package/parallel-work-within-a-budget/core-rust': 10_000,
  'package/pnpm-shadow/cli': 14_000,
  'package/podman/lean': 11_000,
  'package/search-shadow/cli': 10_000,
  'package/starting-and-watching-programs/core-rust': 10_000,
  'package/terminal/app': 489_000,
  'package/trash-and-put-back/core-rust': 12_000,
  'package/wg/cli-quicker-exempt': 3_000,
  'package/windows-firewall/command-app': 25_000,
  'package/windows-firewall/pop-up-app': 61_000,
  'package/windows-firewall/rule-core-rust': 8_000,
  'package/windows-firewall/service-app': 25_000,
  'package/windows-firewall/service-messages-rust': 19_000,
  'package/windows-firewall/windows-access-rust': 16_000,
  'package/xml-edit/core-rust': 3_000,
  'package/xml-edit/core-rust.fuzz': 13_000,
  'package/zfs/request-to-openzfs-kernel-device': 6_000,
  'package/zfs/request-to-openzfs-kernel-device.fuzz': 9_000,
};
