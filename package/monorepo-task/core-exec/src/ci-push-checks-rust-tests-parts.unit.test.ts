/**
 Exercises `ci-push-checks-rust-tests-changed.ts` through a subprocess for its two parts: a release gives the crates' own
 tests and their window tests a runner each, and together the two legs have to run what one leg without a part runs.

 `cargo` and `pants` are stand-ins that record their arguments; no crate is compiled.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createStepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 A crate folder of the throwaway checkout.
 */
const CRATE = 'package/example/app';

/**
 The task of the crate's own tests.
 */
const OWN_TESTS = `//${CRATE}:test`;

/**
 The task of its window test.
 */
const WINDOW_TESTS = `//${CRATE}:test.wayland`;

/**
 Runs the step for one crate that has both kinds of tests.

 @param part - the `TEST_PART` of the leg

 @returns what the step left, and which of the two tasks it ran

 @example
 ```ts
 const { tasks, } = await runPart('unit');
 ```
 */
async function runPart(part: string,): Promise<{
  readonly run: StepRun;
  readonly tasks: readonly string[];
}> {
  await using fixture = await createStepFixture();
  for (const folder of [CRATE, 'package/nested-wayland-session/cli',]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- two folders of a throwaway checkout
    await mkdir(join(fixture.checkout, folder,), { recursive: true, },);
  }
  await writeFile(
    join(fixture.checkout, CRATE, 'BUILD',),
    'adhoc_tool(\n    name="test",\n)\n\nadhoc_tool(\n    name="test.wayland",\n)\n',
  );
  await writeFile(join(fixture.checkout, CRATE, 'Cargo.toml',), '[package]\nname = "example"\n',);
  await writeRecorder({ fixture, name: 'cargo', },);
  // A test task that names no test counts as red, so the stand-in prints one.
  await writeRecorder({ fixture, name: 'pants', body: "console.log('     Summary [   0.001s] 1 test run: 1 passed, 0 skipped');", },);
  const run = await runStepProgram({
    fixture,
    program: 'ci-push-checks-rust-tests-changed.ts',
    env: {
      GITHUB_ACTIONS: 'false',
      PACKAGES: CRATE,
      TEST_PART: part,
    },
  },);
  /**
   Every word handed to `pants`.
   */
  const words = new Set((await callsOf({ fixture, name: 'pants', },)).flat(),);
  return {
    run,
    tasks: [OWN_TESTS, WINDOW_TESTS,].filter(function wasRun(task: string,): boolean {
      return words.has(task,);
    },),
  };
}

await describe({
  name: 'the parts of the Rust tests of a release',
  children: [
    it({
      name: 'runs the own tests and the window tests in one leg when no part is named',
      fn: async () => {
        expect((await runPart('',)).tasks,).toEqual([OWN_TESTS, WINDOW_TESTS,],);
      },
    },),
    it({
      name: 'runs the own tests alone, and says that another leg has the rest',
      fn: async () => {
        const { run, tasks, } = await runPart('unit',);
        expect(tasks,).toEqual([OWN_TESTS,],);
        expect(run.stdout,).toContain('This leg runs the unit tests alone; another leg runs the rest.',);
      },
    },),
    it({
      name: 'runs the window tests alone',
      fn: async () => {
        expect((await runPart('window',)).tasks,).toEqual([WINDOW_TESTS,],);
      },
    },),
    it({
      name: 'refuses a part it does not know, before any test',
      fn: async () => {
        const { run, tasks, } = await runPart('windows',);
        expect(run.status,).toBe(1,);
        expect(run.stdout + run.stderr,).toContain('::error::TEST_PART is "windows"',);
        expect(tasks,).toEqual([],);
      },
    },),
  ],
},);
