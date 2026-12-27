/**
 The guard inspection scripts of the source navigator and their case lists, read from a commit's own files.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

//region Constants

/**
 The id of the guard inspections check in the catalogue.
 */
export const GUARD_INSPECTIONS_CHECK_ID = 'guard-inspections';

/**
 The shared runner every guard script uses: a change to it runs one case of every script.
 */
export const GUARD_INSPECTION_SHARED_RUNNER = 'package/ide/app/bin/guard-inspection-container.ts';

/**
 One guard inspection script: its Pants task, its script and the file holding its cases.
 */
export type GuardInspection = {
  /**
   The Pants task address.
   */
  readonly task: string;
  /**
   The script file, repository-relative.
   */
  readonly scriptFile: string;
  /**
   The case list file, repository-relative.
   */
  readonly casesFile: string;
};

/**
 The eleven guard inspection scripts of the source navigator.
 */
export const GUARD_INSPECTIONS: readonly GuardInspection[] = [
  {
    task: '//package/ide/app:inspect.annotation-guards',
    scriptFile: 'package/ide/app/bin/inspect-annotation-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-annotation-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.find-guards',
    scriptFile: 'package/ide/app/bin/inspect-find-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-find-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.ignored-guards',
    scriptFile: 'package/ide/app/bin/inspect-ignored-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-ignored-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.language-guards',
    scriptFile: 'package/ide/app/bin/inspect-language-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-language-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.language-lifecycle-guards',
    scriptFile: 'package/ide/app/bin/inspect-language-lifecycle-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-language-lifecycle-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.language-navigation-guards',
    scriptFile: 'package/ide/app/bin/inspect-language-navigation-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-language-navigation-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.search-guards',
    scriptFile: 'package/ide/app/bin/inspect-search-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-search-guards.cases.ts',
  },
  {
    task: '//package/ide/app:inspect.sidebar-guards',
    scriptFile: 'package/ide/app/bin/inspect-sidebar-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-sidebar-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.source-guards',
    scriptFile: 'package/ide/app/bin/inspect-source-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-source-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.theme-guards',
    scriptFile: 'package/ide/app/bin/inspect-theme-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-theme-guards.cases.data.ts',
  },
  {
    task: '//package/ide/app:inspect.watch-guards',
    scriptFile: 'package/ide/app/bin/inspect-watch-guards.ts',
    casesFile: 'package/ide/app/bin/inspect-watch-guards.cases.data.ts',
  },
];

/**
 The Pants task addresses this check runs, which the task-list check counts as run by a job.
 */
export const GUARD_INSPECTION_TASK_ADDRESSES: readonly string[] = GUARD_INSPECTIONS
  .map(function taskOf(inspection: GuardInspection,): string {
    return inspection.task;
  },);

/**
 The inputs that select every case: the check's own programs and the shared container helpers they load.
 */
export const GUARD_INSPECTIONS_SHARED_INPUT_PATTERNS: readonly string[] = [
  'package/monorepo-task/core-exec/src/ci-push-checks-guard-inspections.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-guard-inspections-cases.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-guard-inspections-run.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-guard-inspections-shards.ts',
  'package/container-limit/core/src/disk-weight*',
  'package/container-limit/core/src/index.ts',
  'package/container-limit/core/src/crate-path-dependency-mounts.ts',
  'package/test-harness/core-matrix/src/bin/',
  'package/test-harness/core-matrix/src/container-image-rebuild-on-changed-inputs.ts',
  'package/test-harness/core-matrix/src/locked-*',
  'pants.toml',
  'rustfmt.toml',
];

/**
 Seconds from a leg's start until its first case has run. In run 52076219147 a GitHub machine took 1,605: 640 for the
 source navigator's runtime, 635 for the first build of the tests, the rest for the image, the notices and the setup.
 */
const FIRST_CASE_SECONDS = 1_600;
/**
 Seconds one case takes at the slow end of the measured range: 15 to 40 seconds.
 */
const CASE_SECONDS = 40;
/**
 Seconds one leg aims to take. Nobody waits for the night, and each further leg costs the preparation again, so four legs,
 which is what the job runs at once, take all 580 cases of 2026-12-27; the job's own limit is three hours.
 */
const LEG_TARGET_SECONDS = 7_500;

/**
 Cases one leg takes: what is left of its time after the preparation, at the slow end of a case's time.
 */
export const GUARD_INSPECTIONS_CASES_PER_LEG: number = Math.floor(
  (LEG_TARGET_SECONDS - FIRST_CASE_SECONDS) / CASE_SECONDS,
);

//endregion Constants

//region Reading the cases

/**
 One guard case, with the script and file it belongs to.
 */
export type GuardInspectionCase = {
  /**
   The Pants task address.
   */
  readonly task: string;
  /**
   The script file, repository-relative.
   */
  readonly scriptFile: string;
  /**
   The case list file, repository-relative.
   */
  readonly casesFile: string;
  /**
   The case's name, unique within its script.
   */
  readonly name: string;
  /**
   The source file the guard removes its safeguard from, relative to `package/ide/app`.
   */
  readonly file?: string;
  /**
   The Rust test filter that must notice the removed safeguard.
   */
  readonly test: string;
  /**
   The case's full name, as `task#name`.
   */
  readonly token: string;
  /**
   The case entry's whole value, compared against its earlier version.
   */
  readonly canonical: string;
};

//endregion Reading the cases
