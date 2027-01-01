/**
 The Android app's check division: every task on exactly one measured matrix leg, the unmeasured default, the tools each
 leg needs, the Kotlin linter on the detekt leg, and one record only when both record parts succeeded.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ANDROID_APP_COMPOSE_FROM_SLINT_MILLISECONDS,
  ANDROID_APP_COMPOSE_FROM_SLINT_TOOLS,
  ANDROID_APP_LINTER_KOTLIN_MILLISECONDS,
  ANDROID_APP_LINTER_KOTLIN_SHARD_TASK,
  ANDROID_APP_MILLISECONDS,
  ANDROID_APP_TASK_DEPENDENCIES,
  ANDROID_APP_TASKS,
  ANDROID_APP_TOOLS,
  ANDROID_APP_TOOLS_OF_TASK,
  DEFAULT_ANDROID_APP_MILLISECONDS,
  androidAppMillisecondsOf,
  androidAppShardCountOf,
  androidAppShardMatrixOf,
  androidAppShardTasksOf,
  androidAppToolsOfTasks,
  type AndroidAppTask,
  ANDROID_APP_GRADLE_FAMILIES,
  ANDROID_APP_SHARED_GRADLE_FAMILY,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';
import {
  CHECK_CATALOGUE,
  recordEntriesInJobsOf,
  recordStepNameOf,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 The task address of the app's unit test task.
 */
const UNIT_APP_TASK = '//package/music-player/android-app:test:unit:app';

/**
 A matrix leg as the workflow reads it.
 */
type MatrixLeg = {
  readonly shard: number;
  readonly shards: number;
  readonly linter: boolean;
  readonly composeFromSlint: boolean;
  readonly tools: string;
  readonly savesGradleBuildCache: boolean;
  readonly gradleFamily: string;
};

/**
 The matrix legs of one plan call, parsed as the workflow's `fromJSON` does.

 @param runs - whether the app check runs

 @param linterKotlinRuns - whether the Kotlin linter check runs

 @returns the parsed legs

 @example
 ```ts
 matrixLegsOf({ runs: true, linterKotlinRuns: false });
 ```
 */
function matrixLegsOf({
  runs,
  linterKotlinRuns,
  composeFromSlintRuns = false,
}: {
  readonly runs: boolean;
  readonly linterKotlinRuns: boolean;
  readonly composeFromSlintRuns?: boolean;
},): readonly MatrixLeg[] {
  return JSON.parse(androidAppShardMatrixOf({
    runs,
    linterKotlinRuns,
    composeFromSlintRuns,
  },),) as readonly MatrixLeg[];
}

/**
 The task addresses of some tasks.

 @param tasks - the tasks

 @returns each task address

 @example
 ```ts
 addressesOf(ANDROID_APP_TASKS);
 ```
 */
function addressesOf(tasks: readonly AndroidAppTask[],): readonly string[] {
  return tasks.map(function addressOf(task: AndroidAppTask,): string {
    return task.task;
  },);
}

/**
 The tools a matrix leg names, split into its words.

 @param tools - the matrix leg's tools text

 @returns each tool id

 @example
 ```ts
 toolWordsOf('java android-sdk');
 ```
 */
function toolWordsOf(tools: string,): readonly string[] {
  return tools === '' ? [] : tools.split(' ',);
}

/**
 The Android app check in the catalogue.

 @returns the catalogue's entry for `music-player-android-app`

 @throws {@link Error} When the catalogue holds none

 @example
 ```ts
 androidAppCheck().id;
 ```
 */
function androidAppCheck(): PushCheck {
  const check = CHECK_CATALOGUE.find(function isAndroidApp(candidate: PushCheck,): boolean {
    return candidate.id === 'music-player-android-app';
  },);
  if (check === undefined) throw new Error('the catalogue holds no music-player-android-app check',);
  return check;
}

/**
 The tasks of every leg, for one count of legs.

 @param total - how many legs

 @returns each leg's task addresses

 @example
 ```ts
 everyLegOf(3);
 ```
 */
function everyLegOf(total: number,): readonly (readonly string[])[] {
  return Array.from(
    { length: total, },
    function legAt(
      _value: unknown,
      index: number,
    ): readonly string[] {
      return addressesOf(androidAppShardTasksOf({ shard: {
        index: index + 1,
        total,
      }, },),);
    },
  );
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the measured task times',
      children: [
        it({
          name: 'names every check task and the native build dependency, and falls back to the default for an unmeasured task',
          fn: async () => {
            for (const task of ANDROID_APP_TASKS) {
              expect(ANDROID_APP_MILLISECONDS[task.task],).toBeDefined();
            }
            for (const dependency of Object.values(ANDROID_APP_TASK_DEPENDENCIES,).flat()) {
              expect(ANDROID_APP_MILLISECONDS[dependency],).toBeDefined();
            }
            expect(androidAppMillisecondsOf({ task: '//package/a:unmeasured', },),).toBe(DEFAULT_ANDROID_APP_MILLISECONDS,);
          },
        },),
        it({
          name: 'counts the Pants build.native dependency in the instrumented APK task time',
          fn: async () => {
            const instrumented = '//package/music-player/android-app:test:instrumented:build';
            const dependency = '//package/music-player/android-app:build:native';
            const own = ANDROID_APP_MILLISECONDS[instrumented] ?? 0;
            const dependencyMilliseconds = ANDROID_APP_MILLISECONDS[dependency] ?? 0;
            expect(ANDROID_APP_TASK_DEPENDENCIES[instrumented],).toContain(dependency,);
            expect(androidAppMillisecondsOf({ task: instrumented, },),).toBe(own + dependencyMilliseconds,);
          },
        },),
      ],
    },),
    describe({
      name: 'the task division',
      children: [
        it({
          name: 'puts test.unit.app alone on one leg, and no other leg takes longer than that one',
          fn: async () => {
            const total = androidAppShardCountOf({ runs: true, linterKotlinRuns: false, },);
            expect(total,).toBeGreaterThan(2,);
            expect(androidAppShardCountOf({ runs: true, linterKotlinRuns: true, },),).toBe(total,);
            const legs = everyLegOf(total,);
            expect(legs[0],).toStrictEqual([UNIT_APP_TASK,],);
            /**
             The families the matrix legs save their Gradle results in.
             */
            const families = matrixLegsOf({ runs: true, linterKotlinRuns: true, },)
              .filter(function savesCache(leg: MatrixLeg,): boolean {
                return leg.savesGradleBuildCache;
              },)
              .map(function familyOf(leg: MatrixLeg,): string {
                return leg.gradleFamily;
              },);
            // Two legs with one family would replace each other's results. Each kept task has a leg of its own today.
            expect(families[0],).toBe(ANDROID_APP_SHARED_GRADLE_FAMILY,);
            expect(families.toSorted(),).toStrictEqual(ANDROID_APP_GRADLE_FAMILIES.map(function nameOf({ family, },): string {
              return family;
            },)
              .toSorted(),);
            const unitAppTasks = androidAppShardTasksOf({ shard: { index: 1, total, }, },);
            const unitAppAddresses = addressesOf(unitAppTasks,);
            expect(unitAppAddresses,).toStrictEqual([UNIT_APP_TASK,],);
            /**
             What each leg's tasks take together.
             */
            const milliseconds = legs.map(function timeOf(tasks: readonly string[],): number {
              return tasks.reduce(function add(sum: number, task: string,): number {
                return sum + androidAppMillisecondsOf({ task, },);
              }, 0,);
            },);
            expect(Math.max(...milliseconds,),).toBe(milliseconds[0],);
            expect(ANDROID_APP_LINTER_KOTLIN_MILLISECONDS,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'leaves no task out and runs no task twice across the legs, or over the one leg',
          fn: async () => {
            const all = addressesOf(ANDROID_APP_TASKS,);
            const together = everyLegOf(androidAppShardCountOf({ runs: true, linterKotlinRuns: true, },),).flat();
            expect(together.toSorted(),).toStrictEqual(all.toSorted(),);
            expect(new Set(together,).size,).toBe(all.length,);
            expect(addressesOf(androidAppShardTasksOf({ shard: { index: 1, total: 1, }, },),).toSorted(),).toStrictEqual(all.toSorted(),);
          },
        },),
        it({
          name: 'gives every task tools only for what it needs, and a new task the whole set',
          fn: async () => {
            expect(androidAppToolsOfTasks({ tasks: [], linterKotlin: false, },),).toStrictEqual([],);
            expect(ANDROID_APP_TOOLS_OF_TASK[UNIT_APP_TASK],).not.toContain('cargo:cargo-ndk',);
            expect(ANDROID_APP_TOOLS_OF_TASK[UNIT_APP_TASK],).not.toContain('cargo:cargo-nextest',);
            expect(androidAppToolsOfTasks({ tasks: ['//package/a:new',], linterKotlin: false, },),).toStrictEqual(ANDROID_APP_TOOLS,);
          },
        },),
      ],
    },),
    describe({
      name: androidAppShardMatrixOf.name,
      children: [
        it({
          name: 'gives the detekt leg the Kotlin linter and each leg only its tasks\' tools',
          fn: async () => {
            const legs = matrixLegsOf({ runs: true, linterKotlinRuns: true, },);
            expect(legs,).toHaveLength(androidAppShardCountOf({ runs: true, linterKotlinRuns: true, },),);
            expect(legs.map(function shardOf(leg: MatrixLeg,): number {
              return leg.shard;
            },),).toStrictEqual(legs.map(function placeOf(_leg: MatrixLeg, index: number,): number {
              return index + 1;
            },),);
            const linterLegs = legs.filter(function runsLinter(leg: MatrixLeg,): boolean {
              return leg.linter;
            },);
            expect(linterLegs,).toHaveLength(1,);
            const [linterLeg] = linterLegs;
            if (linterLeg === undefined) throw new Error('no matrix leg runs the Kotlin linter',);
            const detektLeg = legs.find(function hasDetekt(leg: MatrixLeg,): boolean {
              return addressesOf(androidAppShardTasksOf({ shard: { index: leg.shard, total: leg.shards, }, },),)
                .includes(ANDROID_APP_LINTER_KOTLIN_SHARD_TASK,);
            },);
            expect(linterLeg.shard,).toBe(detektLeg?.shard,);
            for (const leg of legs) {
              const tasks = addressesOf(androidAppShardTasksOf({ shard: { index: leg.shard, total: leg.shards, }, },),);
              expect(toolWordsOf(leg.tools,),).toStrictEqual(androidAppToolsOfTasks({
                tasks,
                linterKotlin: leg.linter,
              },),);
            }
            expect(toolWordsOf(legs[0]?.tools ?? '',),).not.toContain('cargo:cargo-ndk',);
            expect(toolWordsOf(legs[0]?.tools ?? '',),).not.toContain('cargo:cargo-nextest',);
            /**
             Every tool some leg installs.
             */
            const installed = new Set(legs.flatMap(function toolsOf(leg: MatrixLeg,): readonly string[] {
              return toolWordsOf(leg.tools,);
            },),);
            expect([...installed,].toSorted(),).toStrictEqual([...ANDROID_APP_TOOLS,].toSorted(),);
          },
        },),
        it({
          name: 'runs the Kotlin linter on no leg when its check is not selected, and alone on one leg with only the JDK when only its check is selected',
          fn: async () => {
            const appOnly = matrixLegsOf({ runs: true, linterKotlinRuns: false, },);
            expect(appOnly.some(function runsLinter(leg: MatrixLeg,): boolean {
              return leg.linter;
            },),).toBe(false,);
            const linterOnly = matrixLegsOf({ runs: false, linterKotlinRuns: true, },);
            expect(linterOnly,).toHaveLength(1,);
            expect(linterOnly[0]?.linter,).toBe(true,);
            expect(linterOnly[0]?.savesGradleBuildCache,).toBe(false,);
            expect(toolWordsOf(linterOnly[0]?.tools ?? '',),).toStrictEqual(['java',],);
            const neither = matrixLegsOf({ runs: false, linterKotlinRuns: false, },);
            expect(neither,).toHaveLength(1,);
            expect(neither[0]?.linter,).toBe(false,);
            expect(neither[0]?.savesGradleBuildCache,).toBe(false,);
            expect(neither[0]?.gradleFamily,).toBe(ANDROID_APP_SHARED_GRADLE_FAMILY,);
            expect(toolWordsOf(neither[0]?.tools ?? '',),).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs the compose-from-slint Kotlin suites beside the app suite leg, keeps three legs, and gives a run of only that check one leg with the tools it needs',
          fn: async () => {
            const withApp = matrixLegsOf({ runs: true, linterKotlinRuns: false, composeFromSlintRuns: true, },);
            expect(withApp,).toHaveLength(androidAppShardCountOf({ runs: true, linterKotlinRuns: false, },),);
            const composeLegs = withApp.filter(function runsCompose(leg: MatrixLeg,): boolean {
              return leg.composeFromSlint;
            },);
            expect(composeLegs,).toHaveLength(1,);
            const [composeLeg] = composeLegs;
            const composeTasks = androidAppShardTasksOf({ shard: { index: composeLeg?.shard ?? 0, total: composeLeg?.shards ?? 0, }, },);
            expect(addressesOf(composeTasks,),).toStrictEqual([UNIT_APP_TASK,],);
            expect(toolWordsOf(composeLeg?.tools ?? '',),).toStrictEqual(androidAppToolsOfTasks({
              tasks: [UNIT_APP_TASK,],
              linterKotlin: false,
              composeFromSlint: true,
            },),);
            expect(composeLeg?.savesGradleBuildCache,).toBe(true,);
            const alone = matrixLegsOf({ runs: false, linterKotlinRuns: false, composeFromSlintRuns: true, },);
            expect(alone,).toHaveLength(1,);
            expect(alone[0]?.composeFromSlint,).toBe(true,);
            expect(alone[0]?.savesGradleBuildCache,).toBe(false,);
            expect(toolWordsOf(alone[0]?.tools ?? '',),).toStrictEqual(ANDROID_APP_TOOLS.filter(function isComposeTool(tool: string,): boolean {
              return ANDROID_APP_COMPOSE_FROM_SLINT_TOOLS.includes(tool,);
            },),);
            expect(ANDROID_APP_COMPOSE_FROM_SLINT_MILLISECONDS,).toBeGreaterThan(0,);
            const appOnly = matrixLegsOf({ runs: true, linterKotlinRuns: false, },);
            expect(appOnly.some(function runsCompose(leg: MatrixLeg,): boolean {
              return leg.composeFromSlint;
            },),).toBe(false,);
          },
        }),
      ],
    },),
    describe({
      name: 'the Android record parts',
      children: [
        it({
          name: 'holds one record only when both matrix legs wrote their part, so one red leg leaves it unrecorded',
          fn: async () => {
            const check = androidAppCheck();
            const base = recordStepNameOf({ check, },);
            function partOf(index: number, total: number,) {
              return {
                name: `${base} part=${String(index,)}/${String(total,)} state=0`,
                succeeded: true,
              };
            }
            const one = recordEntriesInJobsOf({
              jobs: [[partOf(1, 2,),],],
              checks: CHECK_CATALOGUE,
            },);
            expect(one.has(check.id,),).toBe(false,);
            const both = recordEntriesInJobsOf({
              jobs: [[partOf(1, 2,),], [partOf(2, 2,),],],
              checks: CHECK_CATALOGUE,
            },);
            expect(both.get(check.id,)?.state,).toBe('state=0',);
          },
        },),
      ],
    },),
  ],
},);
