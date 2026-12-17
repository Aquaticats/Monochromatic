/**
 Tests that entering a throwaway package leaves process state alone when setup
 fails before the package is entered.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { withEnvironmentVariable, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { exerciseNodeSinks, } from './coverage-node-sinks.ts';
import { enterThrowawayPackage, } from './sink-boundary-harness.ts';

/**
 Creates a regular file where the scratch root would be, so entering a
 throwaway package fails before creating its directory.

 @returns Path of the file that blocks scratch-root creation.
 */
async function createBlockedScratchRoot(): Promise<{ readonly holder: AsyncDisposable; readonly blocker: string; }> {
  /**
   Directory holding the blocking file, removed by the caller's scope.
   */
  const holder = await usingTempDirectory({ prefix: 'logger-throwaway-failure-', },);
  /**
   Regular file that cannot be made into a directory.
   */
  const blocker = join(holder.path, 'blocker',);
  await writeFile(
    blocker,
    'not a directory\n',
    'utf8',
  );
  return {
    holder,
    blocker,
  };
}

//region Tests

await describe({
  name: 'throwaway package setup failure',
  concurrency: 1,
  children: [
    it({
      name: 'leaves the log-directory override and working directory alone when entering the package fails',
      fn: async () => {
        const { holder, blocker, } = await createBlockedScratchRoot();
        await using _holder = holder;
        using _logDirectory = withEnvironmentVariable({
          name: 'MONOCHROMATIC_LOG_DIRECTORY',
          value: 'keep-me',
        },);
        using _scratchRoot = withEnvironmentVariable({
          name: 'MONOCHROMATIC_TEST_SCRATCH',
          value: blocker,
        },);
        /**
         Working directory before the failed attempt.
         */
        const original = process.cwd();
        /**
         Failure raised while creating the throwaway package.
         */
        let failure: unknown;
        try {
          await using _package = await enterThrowawayPackage();
        }
        catch (error) {
          failure = error;
        }
        expect(failure,).toBeInstanceOf(Error,);
        expect(process.env.MONOCHROMATIC_LOG_DIRECTORY,).toBe('keep-me',);
        expect(process.cwd(),).toBe(original,);
      },
    },),
    it({
      name: 'leaves the log-directory override and working directory alone when the file-sink scenarios cannot create their package',
      fn: async () => {
        const { holder, blocker, } = await createBlockedScratchRoot();
        await using _holder = holder;
        using _logDirectory = withEnvironmentVariable({
          name: 'MONOCHROMATIC_LOG_DIRECTORY',
          value: 'keep-me',
        },);
        using _scratchRoot = withEnvironmentVariable({
          name: 'MONOCHROMATIC_TEST_SCRATCH',
          value: blocker,
        },);
        /**
         Working directory before the failed attempt.
         */
        const original = process.cwd();
        /**
         Failure raised by the first file-sink scenario.
         */
        let failure: unknown;
        try {
          await exerciseNodeSinks();
        }
        catch (error) {
          failure = error;
        }
        expect(failure,).toBeInstanceOf(Error,);
        expect(process.env.MONOCHROMATIC_LOG_DIRECTORY,).toBe('keep-me',);
        expect(process.cwd(),).toBe(original,);
      },
    },),
  ],
},);

//endregion Tests
