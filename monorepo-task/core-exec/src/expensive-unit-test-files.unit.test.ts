/**
 The explicit list of expensive unit test files the nightly-capable `expensive-unit-tests` check runs, and the reason each
 active expensive file left out is left out.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';
import { fileURLToPath, } from 'node:url';

import {
  EXPENSIVE_UNIT_TESTS_LEFT_OUT,
  EXPENSIVE_UNIT_TEST_FILES,
} from '../dist/final/node/testing.mjs';

/**
 The repository root, where the active expensive unit test files live.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Every active-tree expensive unit test file Git tracks.
 */
const ACTIVE_EXPENSIVE_UNIT_TEST_FILES: readonly string[] = await listFilesWithGit({
  repositoryRoot: REPOSITORY_ROOT,
  filesAskedFor: 'tracked',
  pathspecs: [':(glob)package/*/*/src/**/*.expensive.unit.test.ts',],
},);

await describe({
  name: 'the expensive unit test files that run together',
  children: [
    it({
      name: 'accounts for every active expensive unit test file exactly once, with a reason for each one left out',
      fn: async () => {
        expect(ACTIVE_EXPENSIVE_UNIT_TEST_FILES.length,).toBeGreaterThan(0,);
        /**
         One entry for every active expensive unit test file, from the run list and the left-out list together.
         */
        const accounted = [
          ...EXPENSIVE_UNIT_TEST_FILES,
          ...EXPENSIVE_UNIT_TESTS_LEFT_OUT.map(function pathOf(entry,) {
            return entry.path;
          },),
        ];
        expect(accounted.toSorted(),).toStrictEqual([...ACTIVE_EXPENSIVE_UNIT_TEST_FILES,].toSorted(),);
        for (const entry of EXPENSIVE_UNIT_TESTS_LEFT_OUT)
          expect(entry.reason.trim().length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'never names a file that rents a machine or calls a paid service, though a pattern could',
      fn: async () => {
        for (const path of EXPENSIVE_UNIT_TEST_FILES) {
          expect(path.startsWith('package/mvm/',),).toBe(false,);
          expect(path,).not.toBe('package/llm/image-diff/src/client.expensive.unit.test.ts',);
          expect(ACTIVE_EXPENSIVE_UNIT_TEST_FILES,).toContain(path,);
        }
      },
    },),
  ],
},);
