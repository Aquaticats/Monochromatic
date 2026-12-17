/**
 Tests for the stand-in executable fixture: it removes its scratch directory
 on disposal, restores an absent `PATH` as absent, and removes a directory it
 created when installing the stand-in fails.

 @module
 */

import {
  existsSync,
} from 'node:fs';
import { readdir, } from 'node:fs/promises';
import { delimiter, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { withEnvironmentVariable, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { installFakeCommand, } from './fake-command-fixture.ts';

//region Tests

await describe({
  name: installFakeCommand.name,
  concurrency: 1,
  children: [
    it({
      name: 'removes the executable directory when the stand-in is disposed',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'key-helper-fixture-test-', },);
        using _scratchVariable = withEnvironmentVariable({
          name: 'MONOCHROMATIC_TEST_SCRATCH',
          value: scratch.path,
        },);
        /**
         Directory the stand-in was installed in, read from the leading `PATH`
         entry while the scope is open.
         */
        let directory = '';
        {
          await using _fake = await installFakeCommand({
            name: 'ydotool',
            exitCode: 0,
            standardError: '',
          },);
          /**
           First `PATH` entry, which is the fixture directory.
           */
          const firstEntry = (process.env.PATH ?? '').split(delimiter,)[0] ?? '';
          directory = firstEntry;
          expect(directory.startsWith(scratch.path,),).toBe(true,);
          expect(existsSync(directory,),).toBe(true,);
        }
        expect(existsSync(directory,),).toBe(false,);
      },
    },),
    it({
      name: 'restores PATH as absent when it was not set before installation',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'key-helper-fixture-path-test-', },);
        using _scratchVariable = withEnvironmentVariable({
          name: 'MONOCHROMATIC_TEST_SCRATCH',
          value: scratch.path,
        },);
        /**
         `PATH` before the test, restored even when an assertion fails.
         */
        const previousPath = process.env.PATH;
        using _restore = {
          [Symbol.dispose](): void {
            if (previousPath === undefined)
              Reflect.deleteProperty(
                process.env,
                'PATH',
              );
            else
              process.env.PATH = previousPath;
          },
        };
        Reflect.deleteProperty(
          process.env,
          'PATH',
        );
        {
          await using _fake = await installFakeCommand({
            name: 'kstart',
            exitCode: 0,
            standardError: '',
          },);
          expect(process.env.PATH,).toContain(scratch.path,);
        }
        expect(Object.hasOwn(process.env, 'PATH',),).toBe(false,);
      },
    },),
    it({
      name: 'removes the directory it created when installing the stand-in fails',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'key-helper-fixture-failure-test-', },);
        using _scratchVariable = withEnvironmentVariable({
          name: 'MONOCHROMATIC_TEST_SCRATCH',
          value: scratch.path,
        },);
        /**
         Failure raised while installing a stand-in whose path has a missing
         parent directory.
         */
        let failure: unknown;
        try {
          await using _fake = await installFakeCommand({
            name: 'missing/ydotool',
            exitCode: 0,
            standardError: '',
          },);
        }
        catch (error) {
          failure = error;
        }
        expect(failure,).toBeInstanceOf(Error,);
        expect(await readdir(scratch.path,),).toEqual([],);
      },
    },),
  ],
},);

//endregion Tests
