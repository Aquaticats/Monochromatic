/**
 How long each container task took on a hosted runner, which sizes the matrix jobs of the container tests check: the
 `container-test-time` lines of manual runs of `.github/workflows/push-checks.yml` on 2026-12-24 and 2026-12-25, each
 on a runner that had built nothing. The scanner's tasks and those of `zfs/request-to-openzfs-kernel-device` are from
 the nightly run 52099269565 of 2026-12-27. A task that was red when it was measured may take longer once it passes. A
 time covers the task and what was needed first that no earlier task of the same job had done, so the first task of a
 package carries its images, and `test.processors` carries the run of `test.processors.slice`. `inspect.language` was
 first of its package when it was measured and is not at night, so its time is that of its own work. A task no run has
 measured counts as {@link DEFAULT_CONTAINER_TEST_MILLISECONDS}.

 @module
 */

/**
 The time of a task no run has measured.
 */
export const DEFAULT_CONTAINER_TEST_MILLISECONDS = 600_000;

/**
 Each task's measured time, by its address.
 */
export const CONTAINER_TEST_MILLISECONDS: Readonly<Record<string, number>> = {
  '//package/dependency-catalog/cli-tighten.matrix:test.matrix': 45_690,
  '//package/forbidden-strings/cli:test.container': 689_300,
  '//package/forbidden-strings/cli:test.guards.container': 895_900,
  '//package/forbidden-strings/cli:test.guards.observe.container': 863_100,
  '//package/forbidden-strings/cli:test.release.container': 364_300,
  '//package/git-policy/cli:native.test.container': 1_939_296,
  '//package/git-policy/cli:test.download-control': 179_119,
  '//package/git-policy/cli:test.git-image': 62_153,
  '//package/ide/app:inspect.find-regex': 839_196,
  '//package/ide/app:inspect.language': 34_900,
  '//package/ide/app:inspect.language-confinement': 160_631,
  '//package/ide/app:inspect.language-lifecycle': 31_475,
  '//package/ide/app:inspect.search-runtime': 3_424,
  '//package/ide/app:lint.release': 199_755,
  '//package/ide/app:test.annotations': 1_103_712,
  '//package/ide/app:test.cli': 792_618,
  '//package/ide/app:test.find': 18_682,
  '//package/ide/app:test.fonts': 18_070,
  '//package/ide/app:test.ignored': 10_113,
  '//package/ide/app:test.language': 26_407,
  '//package/ide/app:test.minimap': 5_975,
  '//package/ide/app:test.nextest-config': 14_361,
  '//package/ide/app:test.open': 7_792,
  '//package/ide/app:test.reader-lifecycle': 9_514,
  '//package/ide/app:test.search': 10_513,
  '//package/ide/app:test.syntax': 7_179,
  '//package/ide/app:test.tree': 3_960,
  '//package/ide/app:test.wrap': 21_506,
  '//package/linter/monochromatic-lint:test.container': 470_055,
  '//package/linter/monochromatic-lint:test.inferred-constants': 234_541,
  '//package/linter/monochromatic-lint:test.layout.container': 188_859,
  '//package/linter/monochromatic-lint:test.markdown': 186_289,
  '//package/linter/monochromatic-lint:test.processors': 632_473,
  '//package/linter/monochromatic-lint:test.processors.anchor-control': 3_608,
  '//package/linter/monochromatic-lint:test.processors.slice': 0,
  '//package/linter/monochromatic-lint:test.rust-style': 187_054,
  '//package/music-player/desktop-app:test.alpine': 1_166_031,
  '//package/music-player/desktop-app:test.container': 573_247,
  '//package/music-player/desktop-app:test.release': 43_083,
  '//package/music-player/desktop-app:test.windows-gnu': 972_483,
  '//package/music-player/desktop-app:verify.container': 741_334,
  '//package/mutation-test/cli:test.integration': 294_758,
  '//package/nested-wayland-session/cli:test.all': 220_529,
  '//package/nested-wayland-session/cli:test.cli.container': 2_542,
  '//package/nested-wayland-session/cli:test.container': 30_868,
  '//package/nested-wayland-session/cli:verify.container': 274_173,
  '//package/search-shadow/cli:test.container': 24_176,
  '//package/terminal-recording/recorder:test.container': 157_888,
  '//package/upstream-fork/conf:test.container': 43_236,
  '//package/zfs/request-to-openzfs-kernel-device:test.gate-image': 270_100,
  '//package/zfs/request-to-openzfs-kernel-device:test.tooling': 183_200,
};
