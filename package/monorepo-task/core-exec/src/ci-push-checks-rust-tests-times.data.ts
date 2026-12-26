/**
 The measured time of each crate's test, fetch included, on a hosted runner.

 Each crate was compiled from nothing, as a push that changed it alone compiles it. A time is the middle one of the up to
 three newest that the runs of `main` on 2026-12-25 measured (run 51824601376 to run 51897793452), from their
 `rust-test-time` lines, and only where the crate passed: a red one stops early. A crate those runs did not test keeps its
 time of 2026-12-24. A crate no run has measured takes the default.

 A crate with a window test holds that test's time too, from the `rust-window-test-time` lines. The compositor's build,
 which a leg with a window test pays once, is in no crate's time.

 A time that is far too small puts the crate beside others and makes one leg long: the music player stood here with a tenth
 of its time, from a run that was red, and its leg took twice as long as the others.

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
  'package/before-enter/cli': 243_415,
  'package/browser-selector/desktop-app': 553_968,
  'package/browserslist/core-rust': 66_946,
  'package/catalog-specifier/core-rust': 6_609,
  'package/chromapm/cli': 198_559,
  'package/codex-plugin/bash-limit': 28_201,
  'package/cpu-temperature/cli': 10_501,
  'package/debounced-folder-watch/core-rust': 18_700,
  'package/dependency-catalog/core-native': 7_186,
  'package/dependent-version-bump-check/core-rust': 4_642,
  'package/desktop-notification/c-library': 15_808,
  'package/desktop-notification/core-rust': 21_368,
  'package/disk-stored-names/core-rust': 2_303,
  'package/disposable-test-folders/core-rust': 8_840,
  'package/drive-answer/core-rust': 5_792,
  'package/drive-unmount-notice/core-rust': 24_322,
  'package/file-enforcer/cli': 108_249,
  'package/file-enforcer/core-rust': 89_260,
  'package/file-manager/app': 136_248,
  'package/file-manager/variant-gtk-sticky': 158_683,
  'package/file-manager/variant-qt': 281_668,
  'package/file-read-ahead/core-rust': 9_519,
  'package/fix-packages-after-copying-a-folder/core-rust': 12_970,
  'package/forbidden-strings/cli.fuzz': 124_246,
  'package/forbidden-strings/core': 31_785,
  'package/forbidden-strings/core.bench': 382_589,
  'package/forbidden-strings/core.fuzz': 19_386,
  'package/fs-id/c-library': 5_524,
  'package/fs-id/cli': 14_887,
  'package/fs-id/core-rust': 6_135,
  'package/git-policy/cli.bench': 328_172,
  'package/git-policy/cli.fuzz': 410_851,
  'package/hidden-kwin-session/starting-a-program-in-a-test-rust': 10_881,
  'package/ide/app': 1_162_547,
  'package/jsonc-edit/core-rust': 10_521,
  'package/jsonc-edit/core-rust.fuzz': 14_837,
  'package/linter/monochromatic-lint-closure': 96_800,
  'package/linter/monochromatic-lint.fuzz': 102_332,
  'package/media-controls/core-rust': 27_032,
  'package/mounted-volumes/core-rust': 3_137,
  'package/music-player/desktop-app': 812_487,
  'package/music-player/paired-text': 5_249,
  'package/music-player/search-core': 29_913,
  'package/music-player/sound-output-recovery': 2_887,
  'package/music-player/truepeak-core': 70_621,
  'package/music-player/truepeak-core.bench': 7_478,
  'package/nested-wayland-session/cli': 50_867,
  'package/nested-wayland-session/starting-a-program-in-a-test-rust': 12_591,
  'package/old-leftover-removal/core-rust': 3_312,
  'package/opened-files/core-rust': 20_107,
  'package/parallel-work-within-a-budget/core-rust': 9_922,
  'package/pnpm-shadow/cli': 82_697,
  'package/podman/lean': 16_385,
  'package/search-shadow/cli': 64_985,
  'package/sound-engine/core-rust': 9_944,
  'package/starting-and-watching-programs/core-rust': 44_323,
  'package/terminal/app': 509_786,
  'package/trash-and-put-back/core-rust': 13_100,
  'package/wg/cli-quicker-exempt': 7_931,
  'package/windows-firewall/pop-up-app': 56_248,
  'package/xml-edit/core-rust': 2_633,
  'package/xml-edit/core-rust.fuzz': 16_589,
  'package/zfs/request-to-openzfs-kernel-device': 353_079,
};
