/**
 How long each container task took on a hosted runner, which sizes the matrix jobs of the container tests check: the
 `container-test-time` lines of manual runs of `.github/workflows/push-checks.yml` on 2026-12-24 and 2026-12-25, each on a
 runner that had built nothing. A time covers the task and what it alone needed first. A task no run has measured counts
 as {@link DEFAULT_CONTAINER_TEST_MILLISECONDS}.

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
  '//package/dependency-catalog/cli-tighten.matrix:test.matrix': 44_113,
  '//package/mutation-test/cli:test.integration': 294_758,
  '//package/nested-wayland-session/cli:test.all': 220_355,
  '//package/nested-wayland-session/cli:test.cli.container': 2_542,
  '//package/nested-wayland-session/cli:test.container': 56_376,
  '//package/nested-wayland-session/cli:verify.container': 254_321,
  '//package/search-shadow/cli:test.container': 24_176,
  '//package/terminal/app:test.container': 642_527,
  '//package/terminal/app:verify.container': 48_801,
  '//package/terminal-recording/recorder:test.container': 157_888,
  '//package/upstream-fork/conf:test.container': 43_236,
  '//package/zfs/request-to-openzfs-kernel-device:test.tooling': 284_806,
};
