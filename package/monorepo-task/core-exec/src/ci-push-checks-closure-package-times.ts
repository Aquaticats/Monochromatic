/**
 The measured closure check time of each Rust package folder, used to estimate how long a matrix shard takes.

 The packages of one shard build into one Cargo target folder, so a package's time is what it added after the packages
 of its shard that ran before it: the dependencies not built yet, and its own crates. The times are the intervals
 between the `Checking ... with the closure rule:`, `Passed <folder>:` and failed-package lines of the `closure-rust`
 job, renewed by `ci-push-checks-renew-measured-times.ts` from the newest finished whole runs of `main`; the first
 figures came from run 51794114335 on 2026-12-25.

 @module
 */

//region The measured times

/**
 The estimated time of a Rust package folder no run has measured yet: most packages added a few seconds to a shard, and
 one that brings dependencies of its own adds tens of seconds.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS: number = 20_000;

/**
 The measured check time of each Rust package folder that has one, in milliseconds.

 A folder that is absent is estimated at {@link CLOSURE_MEASURED_PACKAGE_MILLISECONDS}.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER: Readonly<Record<string, number>> = {
  'package/async-prompt/cli': 17_000,
  'package/before-enter/cli': 49_000,
  'package/browser-selector/desktop-app': 144_000,
  'package/browserslist/core-rust': 28_000,
  'package/cargo-shadow/cli': 33_000,
  'package/catalog-specifier/core-rust': 1_000,
  'package/chromapm/cli': 10_000,
  'package/codex-plugin/bash-limit': 1_000,
  'package/common-folder/core-rust': 1_000,
  'package/cpu-temperature/cli': 2_000,
  'package/debounced-folder-watch/core-rust': 4_000,
  'package/dependency-catalog/core-native': 2_000,
  'package/dependent-version-bump-check/core-rust': 1_000,
  'package/desktop-notification/c-library': 14_000,
  'package/desktop-notification/core-rust': 1_000,
  'package/disposable-test-folders/core-rust': 2_000,
  'package/drive-answer/core-rust': 1_000,
  'package/drive-unmount-notice/core-rust': 5_000,
  'package/file-enforcer/cli': 16_000,
  'package/file-enforcer/core-rust': 2_000,
  'package/file-manager/app': 50_000,
  'package/file-manager/variant-gtk-sticky': 1_000,
  'package/file-manager/variant-qt': 235_000,
  'package/file-read-ahead/core-rust': 1_000,
  'package/fix-packages-after-copying-a-folder/core-rust': 7_000,
  'package/forbidden-strings/cli': 139_000,
  'package/forbidden-strings/core': 5_000,
  'package/fs-id/c-library': 1_000,
  'package/fs-id/cli': 1_000,
  'package/fs-id/core-rust': 1_000,
  'package/fy/cli-rust': 4_000,
  'package/git-policy/cli': 235_000,
  'package/git-policy/cli.container-tests': 133_000,
  'package/git-policy/cli.e2e': 13_000,
  'package/git-policy/cli.mutation': 381_000,
  'package/ide/app': 493_000,
  'package/installing-a-user-unit/core-rust': 1_000,
  'package/jsonc-edit/core-rust': 1_000,
  'package/linter/monochromatic-lint': 48_000,
  'package/linter/monochromatic-lint-closure': 22_000,
  'package/media-controls/core-rust': 5_000,
  'package/mounted-volumes/core-rust': 1_000,
  'package/music-player/android-app/uniffi-bindgen': 36_000,
  'package/music-player/desktop-app': 101_000,
  'package/music-player/paired-text': 5_000,
  'package/music-player/search-core': 8_000,
  'package/music-player/sound-output-recovery': 1_000,
  'package/music-player/truepeak-core': 1_000,
  'package/mutation-test/cli-cargo-mutants': 4_000,
  'package/nested-wayland-session/cli': 38_000,
  'package/nested-wayland-session/starting-a-program-in-a-test-rust': 1_000,
  'package/old-leftover-removal/core-rust': 1_000,
  'package/parallel-work-within-a-budget/core-rust': 5_000,
  'package/pnpm-shadow/cli': 1_000,
  'package/podman/lean': 6_000,
  'package/search-shadow/cli': 1_000,
  'package/secret-store/cli': 39_000,
  'package/speed-comparison-in-turns/core-rust': 1_000,
  'package/starting-and-watching-programs/core-rust': 1_000,
  'package/terminal/app': 219_000,
  'package/time-growth-with-input-size/core-rust': 1_000,
  'package/trash-and-put-back/core-rust': 1_000,
  'package/wg/cli-quicker-exempt': 1_000,
  'package/windows-firewall/command-app': 4_000,
  'package/windows-firewall/pop-up-app': 61_000,
  'package/windows-firewall/rule-core-rust': 2_000,
  'package/windows-firewall/service-app': 3_000,
  'package/windows-firewall/service-messages-rust': 2_000,
  'package/windows-firewall/windows-access-rust': 1_000,
  'package/xml-edit/core-rust': 1_000,
  'package/zfs/request-to-openzfs-kernel-device': 1_000,
};

//endregion The measured times

//region Estimating one package

/**
 The estimated closure check time of one Rust package folder.

 @param folder - repository-relative package folder

 @returns estimated milliseconds, from the measured table or the small-package default

 @example
 ```ts
 closurePackageMillisecondsOf({ folder: 'package/git-policy/cli' }); // 235000
 ```
 */
export function closurePackageMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER[folder] ?? CLOSURE_MEASURED_PACKAGE_MILLISECONDS;
}

//endregion Estimating one package
