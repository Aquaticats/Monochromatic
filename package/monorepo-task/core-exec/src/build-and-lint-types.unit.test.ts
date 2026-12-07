/** Exercise the combined build-then-type-check task through real mise processes. @module */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BUILD_FAILURE_STATUS,
  BUILD_TASK_NAME,
  COMBINED_TASK_NAME,
  TYPE_CHECK_TASK_NAME,
  runBuildAndLintTypesFixture,
} from './build-and-lint-types-fixture.ts';

/**
 The steps a successful combined run records, in the order it must record them.

 Read from the task names the fixture declares, so a renamed step breaks the expectation rather than passing it.
 */
const combinedSteps: readonly string[] = [`${BUILD_TASK_NAME} start`, `${BUILD_TASK_NAME} end`, `${TYPE_CHECK_TASK_NAME} start`, `${TYPE_CHECK_TASK_NAME} end`,];

/**
 The steps a build records before the type check starts, which is every step up to the type check's first one.
 */
const buildSteps: readonly string[] = combinedSteps.slice(
  0,
  combinedSteps.indexOf(`${TYPE_CHECK_TASK_NAME} start`,),
);

/**
 The steps a package's own type check records, which hold no build step.
 */
const typeCheckSteps: readonly string[] = [`${TYPE_CHECK_TASK_NAME} start`, `${TYPE_CHECK_TASK_NAME} end`,];

/**
 The package-relative name of one fixture task, as mise lists and runs it.

 @param task - the task name without its package

 @returns the name mise answers for the fixture package's task

 @example
 ```ts
 fixtureTask('build'); // '//package/fixture/demo:build'
 ```
 */
function fixtureTask(task: string,): string {
  return `//package/fixture/demo:${task}`;
}

await describe({
  name: `root ${COMBINED_TASK_NAME} task`,
  concurrency: 1,
  timeout: 60_000,
  children: [
    it({
      name: 'is a task of a package that declares only a build and a type check',
      fn: async (): Promise<void> => {
        /** The listing is mise's own answer, so the declaration must reach the root template to appear here. */
        const result = await runBuildAndLintTypesFixture({ buildFails: false, },);
        expect(result.taskNames,).toContain(fixtureTask(COMBINED_TASK_NAME,),);
        expect(result.taskNames,).toContain(fixtureTask(TYPE_CHECK_TASK_NAME,),);
        expect(result.taskNames,).toContain(fixtureTask(BUILD_TASK_NAME,),);
      },
    },),
    it({
      name: 'runs the build to its end before the type check starts',
      fn: async (): Promise<void> => {
        /** Both steps are recorded, so a concurrent shape shows the type check's start before the build's end. */
        const result = await runBuildAndLintTypesFixture({ buildFails: false, },);
        expect(result.combined.exitCode,).toBe(0,);
        expect(result.combined.events,).toEqual(combinedSteps,);
      },
    },),
    it({
      name: 'never starts the type check when the build fails, and ends with the build status',
      fn: async (): Promise<void> => {
        /** A failing build is the run's result: nothing may read what it did not write. */
        const result = await runBuildAndLintTypesFixture({ buildFails: true, },);
        expect(result.combined.events,).toEqual(buildSteps,);
        expect(result.combined.exitCode,).toBe(BUILD_FAILURE_STATUS,);
      },
    },),
    it({
      name: 'records no build step when the package type check runs alone',
      fn: async (): Promise<void> => {
        /** `lint:types` says what it does on the tin: the type check, and no build of its own. */
        const result = await runBuildAndLintTypesFixture({ buildFails: false, },);
        expect(result.typeCheck.exitCode,).toBe(0,);
        expect(result.typeCheck.events,).toEqual(typeCheckSteps,);
      },
    },),
  ],
},);
