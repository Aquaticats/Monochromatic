/**
 The measured time of each crate's test, fetch included, on a hosted runner.

 Each crate was compiled from nothing, as a push that changed it alone compiles it. The times come from run 51689012866 of
 2026-12-24, on the toolchain nightly-2026-12-24; a crate red in that run stopped at its first failing test, so its time is
 a lower bound. Two crates are from later runs of the same day, the first that ran their test targets to the end:
 package/zfs/request-to-openzfs-kernel-device from run 51715573653 and package/ide/app, with the terminal image it builds
 first, from run 51719161868. A crate no run has measured takes the default.

 A crate with a window test holds that test's time too, added from run 51723767836 of the same day: the crate's time of
 the first run plus its `rust-window-test-time` line. The starting library, which the first run did not hold, has both from
 the second. The compositor's build, which a leg with a window test pays once, is in no crate's time.

 @module
 */

/**
 The time of a crate no run has measured: near the median of the measured ones.
 */
export const DEFAULT_CRATE_TEST_MILLISECONDS = 30_000;

/**
 The measured times, by crate folder.
 */
export const CRATE_TEST_MILLISECONDS: Readonly<Record<string, number>> = {
  'package/async-prompt/cli': 230_287,
  'package/before-enter/cli': 156_402,
  'package/browser-selector/desktop-app': 389_376,
  'package/browserslist/core-rust': 56_338,
  'package/catalog-specifier/core-rust': 6_609,
  'package/chromapm/cli': 245_873,
  'package/codex-plugin/bash-limit': 28_201,
  'package/cpu-temperature/cli': 11_289,
  'package/debounced-folder-watch/core-rust': 18_700,
  'package/dependency-catalog/core-native': 7_186,
  'package/dependent-version-bump-check/core-rust': 4_642,
  'package/desktop-notification/core-rust': 21_748,
  'package/disposable-test-folders/core-rust': 8_840,
  'package/drive-answer/core-rust': 5_792,
  'package/drive-unmount-notice/core-rust': 21_530,
  'package/file-enforcer/cli': 54_688,
  'package/file-enforcer/core-rust': 55_279,
  'package/file-manager/app': 98_228,
  'package/file-manager/variant-gtk-sticky': 157_375,
  'package/file-manager/variant-qt': 231_428,
  'package/file-read-ahead/core-rust': 9_519,
  'package/fix-packages-after-copying-a-folder/core-rust': 12_970,
  'package/forbidden-strings/cli.fuzz': 199_723,
  'package/forbidden-strings/core': 19_970,
  'package/forbidden-strings/core.bench': 219_908,
  'package/forbidden-strings/core.fuzz': 39_097,
  'package/fs-id/c-library': 5_524,
  'package/fs-id/cli': 14_887,
  'package/fs-id/core-rust': 6_135,
  'package/git-policy/cli.bench': 344_688,
  'package/git-policy/cli.fuzz': 242_459,
  'package/ide/app': 901_236,
  'package/jsonc-edit/core-rust': 10_521,
  'package/jsonc-edit/core-rust.fuzz': 14_837,
  'package/linter/monochromatic-lint-closure': 91_002,
  'package/linter/monochromatic-lint.fuzz': 83_692,
  'package/mounted-volumes/core-rust': 3_137,
  'package/music-player/desktop-app': 84_284,
  'package/music-player/paired-text': 5_249,
  'package/music-player/search-core': 53_470,
  'package/music-player/sound-output-recovery': 2_434,
  'package/music-player/truepeak-core': 49_870,
  'package/music-player/truepeak-core.bench': 11_198,
  'package/nested-wayland-session/cli': 104_357,
  'package/nested-wayland-session/starting-a-program-in-a-test-rust': 11_736,
  'package/old-leftover-removal/core-rust': 3_312,
  'package/parallel-work-within-a-budget/core-rust': 9_922,
  'package/pnpm-shadow/cli': 82_697,
  'package/podman/lean': 16_385,
  'package/search-shadow/cli': 64_985,
  'package/starting-and-watching-programs/core-rust': 44_323,
  'package/terminal/app': 807_514,
  'package/trash-and-put-back/core-rust': 13_313,
  'package/xml-edit/core-rust': 2_633,
  'package/xml-edit/core-rust.fuzz': 16_589,
  'package/zfs/request-to-openzfs-kernel-device': 444_339,
};
