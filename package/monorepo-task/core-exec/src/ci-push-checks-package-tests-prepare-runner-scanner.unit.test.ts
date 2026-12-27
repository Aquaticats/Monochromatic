/**
 The scanner output of the package tests prepare-runner step: a leg whose packages name the `scanner` runner need writes
 `scanner=yes`, so the workflow installs the released scanner, and a leg without such a package leaves it empty, so the
 workflow installs nothing.

 The program runs from source, as the workflow starts it, in a disposable runner whose `GITHUB_OUTPUT` the case reads.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { fileURLToPath, } from 'node:url';

import {
  createStepFixture,
  type StepFixture,
} from './github-actions-step-fixture.ts';

/**
 The prepare-runner program under test.
 */
const PROGRAM = fileURLToPath(new URL('ci-push-checks-package-tests-prepare-runner.ts', import.meta.url,),);

/**
 The repository root, where the program reads the packages' test files.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 A package of the repository whose tests name the scanner runner need.
 */
const SCANNER_PACKAGE = 'package/monorepo-task/core-exec';

/**
 A package of the repository whose tests need other things and not the scanner.
 */
const OTHER_PACKAGE = 'package/config/tofu';

/**
 Runs the prepare-runner step for one leg.

 @param fixture - Disposable runner

 @param packages - The leg's package list

 @returns What the step left

 @example
 ```ts
 const run = await prepare({ fixture, packages: SCANNER_PACKAGE });
 ```
 */
async function prepare({
  fixture,
  packages,
}: {
  readonly fixture: StepFixture;
  readonly packages: string;
},) {
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      PACKAGES: packages,
      SHARD: '1/1',
    },
    cwd: REPOSITORY_ROOT,
  },);
}

await describe({
  name: 'the package tests prepare-runner scanner output',
  children: [
    it({
      name: 'asks for the scanner when the leg has core-exec',
      fn: async function asksForScanner() {
        await using fixture = await createStepFixture();
        const run = await prepare({
          fixture,
          packages: SCANNER_PACKAGE,
        },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toContain('scanner=yes\n',);
        expect(run.githubOutput,).not.toContain('forbidden-strings/cli:build',);
      },
    },),
    it({
      name: 'asks for no scanner when the leg has no package that names the need',
      fn: async function asksForNoScanner() {
        await using fixture = await createStepFixture();
        const run = await prepare({
          fixture,
          packages: OTHER_PACKAGE,
        },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toContain('scanner=\n',);
        expect(run.githubOutput,).not.toContain('scanner=yes',);
      },
    },),
  ],
},);
