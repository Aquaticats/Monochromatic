/**
 When the checks whose machine is fixed end, by the job that runs them, with the longest shard and setup included.

 A job with measured check times sums them in the order it runs them. A job whose checks the plan has no measured time
 for counts at the assumption named here, and the plan's log line names the checks and the assumption.

 @module
 */

import {
  ANDROID_APP_SETUP_MILLISECONDS,
  ANDROID_APP_LINTER_KOTLIN_SHARD_TASK,
  androidAppMillisecondsOf,
  androidAppShardCountOf,
  androidAppShardTasksOf,
} from './ci-push-checks-android-app-shards.ts';
import { ANDROID_APP_LINTER_KOTLIN_MILLISECONDS, } from './ci-push-checks-android-app-times.data.ts';
import {
  BROWSER_TESTS_SETUP_MILLISECONDS,
  browserSuiteMillisecondsOf,
  browserTestsShardFoldersOf,
  browserTestsShardCountOf,
} from './ci-push-checks-browser-tests-shards.ts';
import {
  BROWSER_SUITE_MILLISECONDS,
  DEFAULT_BROWSER_SUITE_MILLISECONDS,
} from './ci-push-checks-browser-tests-times.data.ts';
import {
  HEAVY_LINUX_CHECK_MILLISECONDS,
  HEAVY_LINUX_SETUP_MILLISECONDS,
} from './ci-push-checks-heavy-linux-times.data.ts';
import {
  listedFoldersOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';

/**
 The quick job's assumed end when none of its checks has a measured time: about five minutes, the 4.0 to 6.6 minutes its
 jobs took in the push runs of `main` on 2026-12-28.
 */
export const QUICK_JOB_ASSUMED_MILLISECONDS: number = 300_000;

/**
 The Linux host-evidence job's assumed end: 3.4 minutes in run 52244705429, rounded up.
 */
export const HOST_EVIDENCE_JOB_ASSUMED_MILLISECONDS: number = 210_000;

/**
 The guard inspections job's assumed end, which runs at night alone.
 */
export const GUARD_INSPECTIONS_ASSUMED_MILLISECONDS: number = 300_000;

/**
 The Windows firewall tests job's assumed end: 6 minutes 5 seconds for all six crates built cold in run 51689005249.
 */
export const WINDOWS_FIREWALL_ASSUMED_MILLISECONDS: number = 365_000;

/**
 The Windows crate tests job's assumed end: 15.5 minutes for the three crates in run 52242294300, rounded up.
 */
export const WINDOWS_CRATE_TESTS_ASSUMED_MILLISECONDS: number = 930_000;

/**
 One selected check of a fixed job.
 */
export type FixedJobCheck = {
  /**
   The check's id.
   */
  readonly id: string;
  /**
   The job that runs it.
   */
  readonly job: string;
  /**
   The packages or tasks the plan selected for it.
   */
  readonly packages: string;
};

/**
 One fixed job's end and the assumptions it rests on.
 */
export type FixedJobEnd = {
  /**
   When the job ends, longest shard and setup included.
   */
  readonly endMilliseconds: number;
  /**
   What the plan assumed for a time no measured list holds.
   */
  readonly assumptions: readonly string[];
};

/**
 How many legs a matrix's JSON names.

 @param matrix - the matrix text

 @returns the number of legs

 @example
 ```ts
 legCountOf('[{"shard":1,"shards":1}]'); // 1
 ```
 */
function legCountOf(matrix: string,): number {
  return (JSON.parse(matrix,) as readonly unknown[]).length;
}

/**
 The assumption line of a check or job with no measured time.

 @param id - the check's id or the job's id

 @param assumedMilliseconds - the time assumed

 @returns the one assumption line

 @example
 ```ts
 unmeasuredLineOf({ id: 'quick', assumedMilliseconds: 300_000 });
 ```
 */
function unmeasuredLineOf({
  id,
  assumedMilliseconds,
}: {
  readonly id: string;
  readonly assumedMilliseconds: number;
},): string {
  return `${id}: no measured time, assumed ${String(assumedMilliseconds,)} ms`;
}

/**
 The end of the Android app job, whose checks share its matrix legs.

 @param entries - the selected checks of the job

 @returns the job's end and assumptions

 @example
 ```ts
 androidJobEndOf({ entries: [{ id: 'music-player-android-app', job: 'music-player-android-app', packages: '' }] });
 ```
 */
function androidJobEndOf({ entries, }: { readonly entries: readonly FixedJobCheck[]; },): FixedJobEnd {
  /**
   Whether the Android app's tasks run.
   */
  const runs = entries.some(function isApp(entry: FixedJobCheck,): boolean {
    return entry.id === 'music-player-android-app';
  },);
  /**
   Whether the Kotlin linter's test runs beside them.
   */
  const linterKotlinRuns = entries.some(function isLinter(entry: FixedJobCheck,): boolean {
    return entry.id === 'linter-kotlin';
  },);
  /**
   How many legs the job starts.
   */
  const shards = androidAppShardCountOf({
    runs,
    linterKotlinRuns,
  },);
  /**
   The latest leg end seen so far.
   */
  let latest = 0;
  for (let index = 1; index <= shards; index += 1) {
    /**
     The leg's shard number.
     */
    const shard: PackageShard = {
      index,
      total: shards,
    };
    /**
     The app tasks this leg runs.
     */
    const tasks = runs ? androidAppShardTasksOf({ shard, },) : [];
    /**
     What the leg's tasks take.
     */
    let work = tasks.reduce(
      function addTask(
        total: number,
        task,
      ): number {
        return total + androidAppMillisecondsOf({ task: task.task, },);
      },
      0,
    );
    /**
     Whether the linter's test runs on this leg.
     */
    const linterKotlin = linterKotlinRuns
      && tasks.some(function isDetekt(task,): boolean {
        return task.task === ANDROID_APP_LINTER_KOTLIN_SHARD_TASK;
      },);
    if (linterKotlin || ((!runs) && linterKotlinRuns)) work += ANDROID_APP_LINTER_KOTLIN_MILLISECONDS;
    /**
     This leg's end beside its setup.
     */
    const end = ANDROID_APP_SETUP_MILLISECONDS + work;
    if (end > latest) latest = end;
  }
  return {
    endMilliseconds: latest,
    assumptions: [],
  };
}

/**
 The end of the browser tests check.

 @param packages - the plan's package list

 @returns the check's end and assumptions

 @example
 ```ts
 browserTestsJobEndOf({ packages: 'package/dom/core' });
 ```
 */
function browserTestsJobEndOf({ packages, }: { readonly packages: string; },): FixedJobEnd {
  /**
   The selected suites.
   */
  const folders = listedFoldersOf({ packages, },);
  /**
   How many shards the check starts.
   */
  const shards = browserTestsShardCountOf({ packages, },);
  /**
   The latest shard end seen so far.
   */
  let latest = 0;
  for (let index = 1; index <= shards; index += 1) {
    /**
     This shard's suites.
     */
     const shardFolders = browserTestsShardFoldersOf({
      packages,
      shard: {
        index,
        total: shards,
      },
    },);
    /**
     This shard's end beside its setup.
     */
    const end = BROWSER_TESTS_SETUP_MILLISECONDS + shardFolders.reduce(
      function addSuite(
        total: number,
        folder: string,
      ): number {
        return total + browserSuiteMillisecondsOf(folder,);
      },
      0,
    );
    if (end > latest) latest = end;
  }
  /**
   The selected suites with no measured time.
   */
  const missing = folders.filter(function hasNoTime(folder: string,): boolean {
    return !BROWSER_SUITE_MILLISECONDS.has(folder,);
  },);
  return {
    endMilliseconds: latest,
    assumptions: missing.length === 0
      ? []
      : [`browser-tests: ${String(missing.length,)} of ${String(folders.length,)} selected suites have no measured time, assumed ${String(DEFAULT_BROWSER_SUITE_MILLISECONDS,)} ms each`],
  };
}

/**
 When every fixed job of this run ends.

 @param entries - the selected checks of fixed jobs

 @returns one end and its assumptions per job id

 @example
 ```ts
 fixedJobEndsOf({ entries: [{ id: 'lint', job: 'quick', packages: '' }] });
 ```
 */
export function fixedJobEndsOf({
  entries,
}: {
  readonly entries: readonly FixedJobCheck[];
},): ReadonlyMap<string, FixedJobEnd> {
  /**
   The selected checks by job.
   */
  const byJob = Map.groupBy(
    entries,
    function jobOf(entry: FixedJobCheck,): string {
      return entry.job;
    },
  );
  /**
   Each job's answer.
   */
  const ends = new Map<string, FixedJobEnd>();
  for (const [job, selected,] of byJob) {
    /**
     The selected check ids of the job.
     */
    const ids = selected.map(function idOf(entry: FixedJobCheck,): string {
      return entry.id;
    },);
    if (job === 'browser-tests') {
      ends.set(
        job,
        browserTestsJobEndOf({ packages: selected[0]?.packages ?? '', },),
      );
      continue;
    }
    if (job === 'music-player-android-app') {
      ends.set(
        job,
        androidJobEndOf({ entries: selected, },),
      );
      continue;
    }
    if (job === 'windows-firewall-tests') {
      ends.set(
        job,
        {
          endMilliseconds: WINDOWS_FIREWALL_ASSUMED_MILLISECONDS,
          assumptions: [unmeasuredLineOf({
            id: ids.join(' ',),
            assumedMilliseconds: WINDOWS_FIREWALL_ASSUMED_MILLISECONDS,
          },),],
        },
      );
      continue;
    }
    if (job === 'windows-crate-tests') {
      ends.set(
        job,
        {
          endMilliseconds: WINDOWS_CRATE_TESTS_ASSUMED_MILLISECONDS,
          assumptions: [unmeasuredLineOf({
            id: ids.join(' ',),
            assumedMilliseconds: WINDOWS_CRATE_TESTS_ASSUMED_MILLISECONDS,
          },),],
        },
      );
      continue;
    }
    if (job === 'quick') {
      ends.set(
        job,
        {
          endMilliseconds: QUICK_JOB_ASSUMED_MILLISECONDS,
          assumptions: [unmeasuredLineOf({
            id: ids.join(' ',),
            assumedMilliseconds: QUICK_JOB_ASSUMED_MILLISECONDS,
          },),],
        },
      );
      continue;
    }
    if (job === 'host-evidence-linux') {
      ends.set(
        job,
        {
          endMilliseconds: HOST_EVIDENCE_JOB_ASSUMED_MILLISECONDS,
          assumptions: [unmeasuredLineOf({
            id: ids.join(' ',),
            assumedMilliseconds: HOST_EVIDENCE_JOB_ASSUMED_MILLISECONDS,
          },),],
        },
      );
      continue;
    }
    if (job === 'guard-inspections') {
      ends.set(
        job,
        {
          endMilliseconds: GUARD_INSPECTIONS_ASSUMED_MILLISECONDS,
          assumptions: [unmeasuredLineOf({
            id: ids.join(' ',),
            assumedMilliseconds: GUARD_INSPECTIONS_ASSUMED_MILLISECONDS,
          },),],
        },
      );
      continue;
    }
    /**
     Whether every selected check of this job has a measured time in the heavy Linux table.
     */
    const allMeasured = selected.every(function hasTime(entry: FixedJobCheck,): boolean {
      return HEAVY_LINUX_CHECK_MILLISECONDS[entry.id] !== undefined;
    },);
    if (allMeasured) {
      ends.set(
        job,
        {
          endMilliseconds: HEAVY_LINUX_SETUP_MILLISECONDS + selected.reduce(
            function addCheck(
              total: number,
              entry: FixedJobCheck,
            ): number {
              return total + (HEAVY_LINUX_CHECK_MILLISECONDS[entry.id] ?? 0);
            },
            0,
          ),
          assumptions: [],
        },
      );
      continue;
    }
    ends.set(
      job,
      {
        endMilliseconds: GUARD_INSPECTIONS_ASSUMED_MILLISECONDS,
        assumptions: [unmeasuredLineOf({
          id: ids.join(' ',),
          assumedMilliseconds: GUARD_INSPECTIONS_ASSUMED_MILLISECONDS,
        },),],
      },
    );
  }
  return ends;
}
