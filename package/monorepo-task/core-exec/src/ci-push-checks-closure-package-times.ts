/**
 The measured closure check time of each Rust package folder, used to estimate how long a matrix shard takes.

 The packages of one shard build into one Cargo target folder, so a package's time is what it adds after the packages
 that ran before it: the dependencies not built yet, and its own crates. The times were taken on 2026-12-25 on a rented
 machine of the size of GitHub's (4 processors, 16 GiB), every package in path order into one folder, without the rule
 library's own build, which a shard does once. The packages from `package/terminal/app` on, which that machine did not
 reach, have the times of the `closure-rust` job of GitHub Actions run 51772888643 on the same day.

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
  'package/async-prompt/cli': 11_000,
  'package/before-enter/cli': 15_000,
  'package/browser-selector/desktop-app': 90_000,
  'package/browserslist/core-rust': 18_000,
  'package/cargo-shadow/cli': 11_000,
  'package/catalog-specifier/core-rust': 1_000,
  'package/chromapm/cli': 6_000,
  'package/codex-plugin/bash-limit': 1_000,
  'package/cpu-temperature/cli': 1_000,
  'package/debounced-folder-watch/core-rust': 1_000,
  'package/dependency-catalog/core-native': 1_000,
  'package/dependent-version-bump-check/core-rust': 1_000,
  'package/desktop-notification/c-library': 4_000,
  'package/desktop-notification/core-rust': 1_000,
  'package/disposable-test-folders/core-rust': 1_000,
  'package/drive-answer/core-rust': 1_000,
  'package/drive-unmount-notice/core-rust': 3_000,
  'package/file-enforcer/cli': 10_000,
  'package/file-enforcer/core-rust': 1_000,
  'package/file-manager/app': 34_000,
  'package/file-manager/variant-gtk-sticky': 1_000,
  'package/file-manager/variant-qt': 142_000,
  'package/file-read-ahead/core-rust': 1_000,
  'package/fix-packages-after-copying-a-folder/core-rust': 5_000,
  'package/forbidden-strings/cli': 115_000,
  'package/forbidden-strings/core': 4_000,
  'package/fs-id/c-library': 1_000,
  'package/fs-id/cli': 1_000,
  'package/fs-id/core-rust': 1_000,
  'package/fy/cli-rust': 3_000,
  'package/git-policy/cli': 224_000,
  'package/git-policy/cli.container-tests': 136_000,
  'package/git-policy/cli.e2e': 14_000,
  'package/git-policy/cli.mutation': 342_000,
  'package/ide/app': 351_000,
  'package/installing-a-user-unit/core-rust': 1_000,
  'package/jsonc-edit/core-rust': 1_000,
  'package/linter/monochromatic-lint': 25_000,
  'package/linter/monochromatic-lint-closure': 14_000,
  'package/media-controls/core-rust': 1_000,
  'package/mounted-volumes/core-rust': 1_000,
  'package/music-player/android-app/uniffi-bindgen': 23_000,
  'package/music-player/desktop-app': 67_000,
  'package/music-player/paired-text': 3_000,
  'package/music-player/search-core': 5_000,
  'package/music-player/sound-output-recovery': 1_000,
  'package/music-player/truepeak-core': 1_000,
  'package/mutation-test/cli-cargo-mutants': 3_000,
  'package/nested-wayland-session/cli': 23_000,
  'package/nested-wayland-session/starting-a-program-in-a-test-rust': 1_000,
  'package/old-leftover-removal/core-rust': 1_000,
  'package/parallel-work-within-a-budget/core-rust': 1_000,
  'package/pnpm-shadow/cli': 1_000,
  'package/podman/lean': 3_000,
  'package/search-shadow/cli': 1_000,
  'package/secret-store/cli': 25_000,
  'package/starting-and-watching-programs/core-rust': 2_000,
  'package/terminal/app': 192_000,
  'package/time-growth-with-input-size/core-rust': 1_000,
  'package/trash-and-put-back/core-rust': 2_000,
  'package/wg/cli-quicker-exempt': 1_000,
  'package/windows-firewall/command-app': 4_000,
  'package/windows-firewall/pop-up-app': 39_000,
  'package/windows-firewall/rule-core-rust': 5_000,
  'package/windows-firewall/service-app': 6_000,
  'package/windows-firewall/service-messages-rust': 2_000,
  'package/windows-firewall/windows-access-rust': 5_000,
  'package/xml-edit/core-rust': 1_000,
  'package/zfs/request-to-openzfs-kernel-device': 2_000,
};

//endregion The measured times

//region Estimating one package

/**
 The estimated closure check time of one Rust package folder.

 @param folder - repository-relative package folder

 @returns estimated milliseconds, from the measured table or the small-package default

 @example
 ```ts
 closurePackageMillisecondsOf({ folder: 'package/git-policy/cli' }); // 224000
 ```
 */
export function closurePackageMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER[folder] ?? CLOSURE_MEASURED_PACKAGE_MILLISECONDS;
}

//endregion Estimating one package
