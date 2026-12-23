/**
 The measured closure check time of each Rust package folder, used to estimate how long a matrix shard takes.

 The times come from the `closure-rust` job of GitHub Actions run 51386600701 on 2026-12-23. Five packages had no
 preparation on GitHub's machine in that run and ended at once; their times come from a rented machine of the same size
 (4 processors, 16 GiB) on the same day: `package/ide/app`, `package/terminal/app` and the three packages of
 `package/windows-firewall`. The time of `package/music-player/desktop-app` ended with findings, which does not shorten
 the check.

 @module
 */

//region The measured times

/**
 The estimated time of a Rust package folder no run has measured yet: most small packages took 24 to 60 seconds in that
 run.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS: number = 60_000;

/**
 The measured check time of each Rust package folder that has one, in milliseconds.

 A folder that is absent is estimated at {@link CLOSURE_MEASURED_PACKAGE_MILLISECONDS}.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER: Readonly<Record<string, number>> = {
  'package/async-prompt/cli': 115_000,
  'package/before-enter/cli': 151_000,
  'package/browser-selector/desktop-app': 303_000,
  'package/browserslist/core-rust': 42_000,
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
  'package/file-manager/app': 92_000,
  'package/file-manager/variant-gtk-sticky': 57_000,
  'package/file-manager/variant-qt': 226_000,
  'package/fix-packages-after-copying-a-folder/core-rust': 53_000,
  'package/forbidden-strings/cli': 110_000,
  'package/forbidden-strings/core': 42_000,
  'package/fs-id/c-library': 47_000,
  'package/fs-id/cli': 27_000,
  'package/fs-id/core-rust': 39_000,
  'package/fy/cli-rust': 53_000,
  'package/git-policy/cli': 198_000,
  'package/git-policy/cli.container-tests': 269_000,
  'package/git-policy/cli.e2e': 344_000,
  'package/git-policy/cli.mutation': 280_000,
  'package/ide/app': 392_000,
  'package/jsonc-edit/core-rust': 43_000,
  'package/linter/monochromatic-lint': 56_000,
  'package/linter/monochromatic-lint-closure': 60_000,
  'package/music-player/android-app/uniffi-bindgen': 82_000,
  'package/music-player/desktop-app': 125_000,
  'package/music-player/paired-text': 40_000,
  'package/music-player/search-core': 52_000,
  'package/music-player/truepeak-core': 27_000,
  'package/mutation-test/cli-cargo-mutants': 48_000,
  'package/nested-wayland-session/cli': 93_000,
  'package/parallel-work-within-a-budget/core-rust': 28_000,
  'package/pnpm-shadow/cli': 42_000,
  'package/search-shadow/cli': 46_000,
  'package/starting-and-watching-programs/core-rust': 29_000,
  'package/terminal/app': 293_000,
  'package/wg/cli-quicker-exempt': 1_000,
  'package/windows-firewall/cli': 52_000,
  'package/windows-firewall/core-rust': 46_000,
  'package/windows-firewall/windows-service': 51_000,
  'package/xml-edit/core-rust': 24_000,
  'package/zfs/request-to-openzfs-kernel-device': 40_000,
};

//endregion The measured times

//region Estimating one package

/**
 The estimated closure check time of one Rust package folder.

 @param folder - repository-relative package folder

 @returns estimated milliseconds, from the measured table or the small-package default

 @example
 ```ts
 closurePackageMillisecondsOf({ folder: 'package/git-policy/cli' }); // 198000
 ```
 */
export function closurePackageMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER[folder] ?? CLOSURE_MEASURED_PACKAGE_MILLISECONDS;
}

//endregion Estimating one package
