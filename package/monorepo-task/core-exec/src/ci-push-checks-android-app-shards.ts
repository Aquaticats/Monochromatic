/**
 How the Android music player's host checks split over the matrix legs of their job: how many legs the measured task
 times need, which tasks each leg runs, and which tools and checks that leg carries.

 `test.instrumented.build` stays with its Pants dependency `build.native`: its measured time includes that dependency and
 Pants starts the dependency in the same leg. The Kotlin linter's test stays with `lint.detekt`, because both build
 `package/linter/kotlin` and the detekt check then reuses the linter build output the tests left. The remaining tasks
 are assigned longest first, each to the leg with the least work so far, as the other sharded checks fill theirs.

 Imports only `node:` modules and sibling files that do, because the check chooser runs in the quick job with the
 runner's own Node.

 @module
 */

import {
  ANDROID_APP_TASKS,
  type AndroidAppTask,
} from './ci-push-checks-android-app-tasks.ts';
import {
  ANDROID_APP_COMPOSE_FROM_SLINT_MILLISECONDS,
  ANDROID_APP_LINTER_KOTLIN_MILLISECONDS,
  ANDROID_APP_MILLISECONDS,
  ANDROID_APP_TASK_DEPENDENCIES,
  DEFAULT_ANDROID_APP_MILLISECONDS,
} from './ci-push-checks-android-app-times.data.ts';
import { androidAppToolsOfTasks, } from './ci-push-checks-android-app-tools.ts';
import {
  longestFirstShardFoldersOf,
  shardCountOfWork,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import type { CheckDecision, } from './ci-push-checks-types.ts';

//region The measured shard sizing

/**
 The wall time one leg aims for: 15 minutes, which makes three legs of the app's tasks. The longest task, `test.unit.app`,
 fills one of them. With two legs the other one ended last, after 16 minutes to that task's 12 in run 51965270788 on
 2026-12-26.
 */
export const ANDROID_APP_SHARD_TARGET_MILLISECONDS: number = 900_000;

/**
 The time one leg spends before its first task starts: checkout, the Gradle restore, Pants setup, chromapm and the locked
 toolchain took about 138 s in run 51766965007 on 2026-12-25.
 */
export const ANDROID_APP_SETUP_MILLISECONDS: number = 140_000;

/**
 The task whose Gradle build output the Kotlin linter's test shares, so the linter runs on the leg that runs this task.
 */
export const ANDROID_APP_LINTER_KOTLIN_SHARD_TASK: string = '//package/music-player/android-app:lint:detekt';

/**
 The task whose leg also runs the compose-from-slint Kotlin suites, whose leg already installs the Rust toolchain, the JDK
 and the Android SDK and restores the Gradle caches.
 */
export const ANDROID_APP_COMPOSE_FROM_SLINT_SHARD_TASK: string = '//package/music-player/android-app:test:unit:app';

/**
 The cache family of the leg whose build fills the Gradle build cache with the two Rust codegen entries. A leg that keeps no
 results of its own, and one whose own family is still empty, start from it.
 */
export const ANDROID_APP_SHARED_GRADLE_FAMILY: string = 'music-player-gradle-build-v1';

/**
 The tasks whose Gradle results are kept between runs, each with the cache family its leg saves them in.

 Every such leg has a family of its own, because the legs run at the same time and one entry holds what one leg used. Until
 2026-12-31 only the unit tests' leg saved, and no lint runs there, so the Android lint analysed the unchanged app again in
 each of ten runs of `main`, three to four minutes every time. Its results take 0.1 MB.

 The first one a leg runs names its family. `test.unit.app` runs `buildHeadingHost` beside `generateUniffiKotlin`, while each
 other leg runs at most `generateUniffiKotlin`.
 */
export const ANDROID_APP_GRADLE_FAMILIES: readonly {
  readonly task: string;
  readonly family: string;
}[] = [
  {
    task: '//package/music-player/android-app:test:unit:app',
    family: ANDROID_APP_SHARED_GRADLE_FAMILY,
  },
  {
    task: '//package/music-player/android-app:lint:android',
    family: 'music-player-gradle-lint-v1',
  },
  {
    task: '//package/music-player/android-app:test:instrumented:build',
    family: 'music-player-gradle-device-tests-v1',
  },
];

/**
 The id of the Android music player's check, whose job runs the Kotlin linter's check in the same matrix.
 */
const ANDROID_APP_CHECK_ID = 'music-player-android-app';

/**
 The id of the Kotlin linter's check, which the Android app's job runs on one matrix leg.
 */
const LINTER_KOTLIN_CHECK_ID = 'linter-kotlin';

/**
 The id of the compose-from-slint Kotlin tests check, which the Android app's job runs on one matrix leg.
 */
const COMPOSE_FROM_SLINT_CHECK_ID = 'compose-from-slint-kotlin-tests';

//endregion The measured shard sizing

//region The measured task time

/**
 The measured time of one task and every Pants dependency it starts, or the default for a task no run has measured.

 @param task - the Pants task address

 @returns the time in milliseconds

 @example
 ```ts
 androidAppMillisecondsOf({ task: '//package/music-player/android-app:test.native' }); // 106000
 ```
 */
export function androidAppMillisecondsOf({
  task,
}: {
  readonly task: string;
},): number {
  /**
   The task's own measured time, or the default.
   */
  const own = ANDROID_APP_MILLISECONDS[task] ?? DEFAULT_ANDROID_APP_MILLISECONDS;
  /**
   The tasks Pants starts as this task's dependencies.
   */
  const dependencies = ANDROID_APP_TASK_DEPENDENCIES[task] ?? [];
  return dependencies.reduce(
    function addDependency(
      total: number,
      dependency: string,
    ): number {
      return total + (ANDROID_APP_MILLISECONDS[dependency] ?? DEFAULT_ANDROID_APP_MILLISECONDS);
    },
    own,
  );
}

//endregion The measured task time

//region Sizing and filling the legs

/**
 How many matrix legs one run needs: three when the app check runs, one when only the linter check or neither runs.

 @param runs - whether the check chooser selected the app check

 @param linterKotlinRuns - whether the check chooser selected the Kotlin linter's check

 @returns at least one leg, and never more legs than the app's tasks

 @example
 ```ts
 androidAppShardCountOf({ runs: true, linterKotlinRuns: true }); // 3
 ```
 */
export function androidAppShardCountOf({
  runs,
  linterKotlinRuns,
  composeFromSlintRuns = false,
}: {
  readonly runs: boolean;
  readonly linterKotlinRuns: boolean;
  readonly composeFromSlintRuns?: boolean;
},): number {
  /**
   The time every app task takes, plus each task's Pants dependencies.
   */
  const taskMilliseconds = runs
    ? ANDROID_APP_TASKS.reduce(
      function addTask(
        total: number,
        task: AndroidAppTask,
      ): number {
        return total + androidAppMillisecondsOf({ task: task.task, },);
      },
      0,
    )
    : 0;
  /**
   The Kotlin linter's test time, when that check runs.
   */
  const linterMilliseconds = linterKotlinRuns ? ANDROID_APP_LINTER_KOTLIN_MILLISECONDS : 0;
  /**
   The compose-from-slint suites' time, when that check runs.
   */
  const composeMilliseconds = composeFromSlintRuns ? ANDROID_APP_COMPOSE_FROM_SLINT_MILLISECONDS : 0;
  /**
   What the job's work takes altogether, in milliseconds.
   */
  const estimatedMilliseconds = taskMilliseconds
    + linterMilliseconds
    + composeMilliseconds;
  return shardCountOfWork({
    estimatedMilliseconds,
    targetMilliseconds: ANDROID_APP_SHARD_TARGET_MILLISECONDS,
    setupMilliseconds: ANDROID_APP_SETUP_MILLISECONDS,
    packageCount: ANDROID_APP_TASKS.length,
  },);
}

/**
 The measured time of one task address, as the assignment reads it.

 @param task - the Pants task address

 @returns the time in milliseconds

 @example
 ```ts
 millisecondsOfTask('//package/music-player/android-app:test:native');
 ```
 */
function millisecondsOfTask(task: string,): number {
  return androidAppMillisecondsOf({ task, },);
}

/**
 The tasks one matrix leg runs: the measured assignment, longest first, in the app's own order.

 @param shard - the matrix leg

 @returns the leg's tasks

 @example
 ```ts
 androidAppShardTasksOf({ shard: { index: 1, total: 2 } });
 ```
 */
export function androidAppShardTasksOf({
  shard,
}: {
  readonly shard: PackageShard;
},): readonly AndroidAppTask[] {
  /**
   The task addresses assigned to this leg.
   */
  const addresses = longestFirstShardFoldersOf({
    folders: ANDROID_APP_TASKS.map(function addressOf(task: AndroidAppTask,): string {
      return task.task;
    },),
    shard,
    millisecondsOf: millisecondsOfTask,
  },);
  /**
   The assigned addresses, which keeps the app's original task order below.
   */
  const assigned = new Set(addresses,);
  return ANDROID_APP_TASKS.filter(function isAssigned(task: AndroidAppTask,): boolean {
    return assigned.has(task.task,);
  },);
}

/**
 The matrix a workflow's `fromJSON` reads for the Android app's legs: each leg names its shard, whether the Kotlin
 linter's test runs there, the tools its tasks need, and whether it saves the Gradle build cache.

 @param runs - whether the check chooser selected the app check

 @param linterKotlinRuns - whether the check chooser selected the Kotlin linter's check

 @returns one JSON line holding the matrix's legs as an array

 @example
 ```ts
 androidAppShardMatrixOf({ runs: false, linterKotlinRuns: false });
 ```
 */
export function androidAppShardMatrixOf({
  runs,
  linterKotlinRuns,
  composeFromSlintRuns = false,
}: {
  readonly runs: boolean;
  readonly linterKotlinRuns: boolean;
  readonly composeFromSlintRuns?: boolean;
},): string {
  /**
   How many legs the run's measured work needs.
   */
  const shards = androidAppShardCountOf({
    runs,
    linterKotlinRuns,
    composeFromSlintRuns,
  },);
  return JSON.stringify(Array.from(
    { length: shards, },
    function legAt(
      _value: unknown,
      index: number,
    ) {
      /**
       The leg's one-based index and total.
       */
      const shard: PackageShard = {
        index: index + 1,
        total: shards,
      };
      /**
       The app tasks assigned to this leg.
       */
      const tasks = androidAppShardTasksOf({ shard, },);
      /**
       Whether the Kotlin linter's test runs on this leg, beside the detekt task whose Gradle output it shares.
       */
      const linterKotlin = linterKotlinRuns
        && tasks.some(function isDetekt(task: AndroidAppTask,): boolean {
          return task.task === ANDROID_APP_LINTER_KOTLIN_SHARD_TASK;
        },);
      /**
       Whether the compose-from-slint Kotlin suites run on this leg, beside the app suite whose leg has the toolchain and
       the warm Gradle they need.
       */
      const composeFromSlint = composeFromSlintRuns
        && ((!runs)
          || tasks.some(function isUnitApp(task: AndroidAppTask,): boolean {
            return task.task === ANDROID_APP_COMPOSE_FROM_SLINT_SHARD_TASK;
          },));
      /**
       The tools this leg installs for its app tasks, the linter and the compose-from-slint suites.
       */
      const tools = androidAppToolsOfTasks({
        tasks: runs
          ? tasks.map(function addressOf(task: AndroidAppTask,): string {
            return task.task;
          },)
          : [],
        linterKotlin,
        composeFromSlint,
      },);
      /**
       The kept Gradle results of this leg, when it runs a task that has some.
       */
      const kept = runs
        ? ANDROID_APP_GRADLE_FAMILIES.find(function isOfThisLeg(candidate,): boolean {
          return tasks.some(function isCandidate(task: AndroidAppTask,): boolean {
            return task.task === candidate.task;
          },);
        },)
        : undefined;
      return {
        shard: shard.index,
        shards: shard.total,
        linter: linterKotlin,
        composeFromSlint,
        tools: tools.join(' ',),
        savesGradleBuildCache: kept !== undefined,
        gradleFamily: kept === undefined ? ANDROID_APP_SHARED_GRADLE_FAMILY : kept.family,
      };
    },
  ),);
}

/**
 The plan's decisions with the Android app's matrix filled in, so the workflow can expand its legs.

 @param decisions - every check's plan decision

 @returns the decisions with the Android app's matrix when the catalogue has that check

 @example
 ```ts
 withAndroidAppShardMatrix({ decisions });
 ```
 */
export function withAndroidAppShardMatrix({
  decisions,
}: {
  readonly decisions: readonly CheckDecision[];
},): readonly CheckDecision[] {
  /**
   Where the Android app check's decision stands.
   */
  const index = decisions.findIndex(function isAndroidApp(decision: CheckDecision,): boolean {
    return decision.id === ANDROID_APP_CHECK_ID;
  },);
  /**
   The Android app check's decision.
   */
  const androidApp = decisions[index];
  if (androidApp === undefined) return decisions;
  /**
   Whether the Kotlin linter's check runs in the same job.
   */
  const linterKotlinRuns = decisions.some(function isLinterKotlin(decision: CheckDecision,): boolean {
    return (decision.id === LINTER_KOTLIN_CHECK_ID) && decision.run;
  },);
  /**
   Whether the compose-from-slint Kotlin tests check runs in the same job.
   */
  const composeFromSlintRuns = decisions.some(function isComposeFromSlint(decision: CheckDecision,): boolean {
    return (decision.id === COMPOSE_FROM_SLINT_CHECK_ID) && decision.run;
  },);
  /**
   The decisions with the app check's matrix replaced.
   */
  const next = [...decisions,];
  next[index] = {
    ...androidApp,
    matrix: androidAppShardMatrixOf({
      runs: androidApp.run,
      linterKotlinRuns,
      composeFromSlintRuns,
    },),
  };
  return next;
}

//endregion Sizing and filling the legs
