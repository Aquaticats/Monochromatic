/**
 How long each fuzz task took on a hosted runner, which sizes the matrix jobs of the fuzz check: the `fuzz-task-time`
 lines of run 51808412880 of `.github/workflows/push-checks.yml` on 2026-12-25, each machine having built nothing. A task
 that was red there may take longer once it passes. A task no run has measured counts as {@link DEFAULT_FUZZ_TASK_MILLISECONDS}.

 @module
 */

/**
 The time of a task no run has measured.
 */
export const DEFAULT_FUZZ_TASK_MILLISECONDS = 600_000;

/**
 Each task's measured time, by its address.
 */
export const FUZZ_TASK_MILLISECONDS: Readonly<Record<string, number>> = {
  '//package/css/core-edit.fuzz:fuzz': 4_876,
  '//package/css/core-edit.fuzz:fuzz.coverage': 2_999,
  '//package/forbidden-strings/cli.fuzz:smoke': 555_043,
  '//package/forbidden-strings/core.fuzz:smoke': 252_396,
  // On a rented machine of the same size on 2026-12-25 (package/git-policy/cli.fuzz/README.md, "Campaigns").
  '//package/git-policy/cli.fuzz:smoke': 2_340_000,
  '//package/git-policy/cli.fuzz:test.planted': 3_121_183,
  '//package/jsonc-edit/core-rust.fuzz:smoke': 154_902,
  '//package/jsonc-edit/core-ts.fuzz:fuzz': 5_063,
  '//package/jsonc-edit/core-ts.fuzz:fuzz.coverage': 3_025,
  '//package/linter/monochromatic-lint.fuzz:smoke': 1_623_198,
  '//package/linter/monochromatic-lint.fuzz:test.planted': 138_640,
  '//package/upstream-fork/conf.fuzz:fuzz': 67_121,
  '//package/upstream-fork/conf.fuzz:fuzz.coverage': 3_683,
  '//package/upstream-fork/make-asynchronous.fuzz:fuzz': 1_100_546,
  '//package/upstream-fork/make-asynchronous.fuzz:fuzz.coverage': 2_856,
  '//package/upstream-fork/matcher.fuzz:fuzz': 6_251,
  '//package/upstream-fork/matcher.fuzz:fuzz.coverage': 3_224,
  '//package/upstream-fork/p-limit.fuzz:fuzz': 109_772,
  '//package/upstream-fork/p-limit.fuzz:fuzz.coverage': 2_955,
  '//package/upstream-fork/p-map.fuzz:fuzz': 114_545,
  '//package/upstream-fork/p-map.fuzz:fuzz.coverage': 3_457,
  '//package/upstream-fork/p-memoize.fuzz:fuzz': 6_034,
  '//package/upstream-fork/p-memoize.fuzz:fuzz.coverage': 2_916,
  '//package/upstream-fork/pify.fuzz:fuzz': 6_398,
  '//package/upstream-fork/pify.fuzz:fuzz.coverage': 2_804,
  '//package/upstream-fork/quick-lru.fuzz:fuzz': 8_598,
  '//package/upstream-fork/quick-lru.fuzz:fuzz.coverage': 3_117,
  '//package/xml-edit/core-rust.fuzz:smoke': 120_080,
  '//package/zfs/request-to-openzfs-kernel-device.fuzz:smoke': 202_520,
};
