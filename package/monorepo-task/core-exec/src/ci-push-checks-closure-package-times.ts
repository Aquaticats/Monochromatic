/**
 The measured closure check time of each Rust package folder, used to estimate how long a matrix shard takes.

 The times come from the `closure-rust` job of GitHub Actions run 51378725186 on 2026-12-23, read from the job logs of
 its shards 1 and 2, whose packages finished:
 `package/git-policy/cli.mutation` took 282 seconds,
 `package/git-policy/cli.container-tests` 231,
 `package/git-policy/cli` 201,
 `package/file-manager/variant-qt` 187,
 `package/before-enter/cli` 133,
 `package/music-player/desktop-app` 130 until it failed,
 `package/async-prompt/cli` 120,
 `package/forbidden-strings/cli` 112,
 and the rest between 0 and 58 seconds.
 Shard 3's package checks were cancelled after its Ubuntu download took 26 minutes, so its packages have no measured
 time yet and fall back to the small-package default, except `package/git-policy/cli.e2e`, which the coordinating
 session asked to estimate like `package/git-policy/cli.container-tests` (231 seconds) until it is measured.

 @module
 */

//region The measured times

/**
 The estimated time of a Rust package folder no run has measured yet, taken from the 26 to 60 seconds most small
 packages took on run 51378725186.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS: number = 60_000;

/**
 The measured check time of each Rust package folder that has one, in milliseconds.

 A folder that is absent is estimated at {@link CLOSURE_MEASURED_PACKAGE_MILLISECONDS}.
 */
export const CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER: Readonly<Record<string, number>> = {
  'package/async-prompt/cli': 120_000,
  'package/before-enter/cli': 133_000,
  'package/browserslist/core-rust': 42_000,
  'package/cargo-shadow/cli': 56_000,
  'package/chromapm/cli': 45_000,
  'package/codex-plugin/bash-limit': 32_000,
  'package/dependency-catalog/core-native': 26_000,
  'package/dependent-version-bump-check/core-rust': 30_000,
  'package/file-enforcer/cli': 47_000,
  'package/file-enforcer/core-rust': 38_000,
  'package/file-manager/variant-gtk-sticky': 58_000,
  'package/file-manager/variant-qt': 187_000,
  'package/forbidden-strings/cli': 112_000,
  'package/forbidden-strings/core': 35_000,
  'package/fs-id/cli': 28_000,
  'package/fs-id/core-rust': 33_000,
  'package/git-policy/cli': 201_000,
  'package/git-policy/cli.container-tests': 231_000,
  'package/git-policy/cli.e2e': 231_000,
  'package/git-policy/cli.mutation': 282_000,
  'package/ide/app': 4_000,
  'package/linter/monochromatic-lint': 56_000,
  'package/linter/monochromatic-lint-closure': 50_000,
  'package/music-player/desktop-app': 130_000,
  'package/music-player/paired-text': 33_000,
  'package/music-player/truepeak-core': 28_000,
  'package/mutation-test/cli-cargo-mutants': 40_000,
  'package/parallel-work-within-a-budget/core-rust': 29_000,
  'package/pnpm-shadow/cli': 35_000,
  'package/starting-and-watching-programs/core-rust': 30_000,
  'package/terminal/app': 1_000,
  'package/windows-firewall/cli': 0,
  'package/windows-firewall/core-rust': 0,
  'package/xml-edit/core-rust': 25_000,
  'package/zfs/request-to-openzfs-kernel-device': 33_000,
};

//endregion The measured times

//region Estimating one package

/**
 The estimated closure check time of one Rust package folder.

 @param folder - repository-relative package folder

 @returns estimated milliseconds, from the measured table or the small-package default

 @example
 ```ts
 closurePackageMillisecondsOf({ folder: 'package/git-policy/cli' }); // 201000
 ```
 */
export function closurePackageMillisecondsOf({ folder, }: { readonly folder: string; },): number {
  return CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER[folder] ?? CLOSURE_MEASURED_PACKAGE_MILLISECONDS;
}

//endregion Estimating one package
