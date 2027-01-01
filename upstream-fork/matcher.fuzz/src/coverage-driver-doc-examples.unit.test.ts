/**
 Guards the `coverage-driver.ts` swallow example against the matcher signature.
 
 The example passes the fork's object-shaped matcher call with documented string
 inputs and patterns, so copying it compiles.
 
 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { matcher, } from '@monochromatic-dev/upstream-fork-matcher/ts';

//region Compiled example

/**
 Runs a thunk, swallowing a thrown `Error` as the coverage driver does.
 
 @param thunk - operation to run
 
 @example
 ```ts
 swallow(function noop() {});
 ```
 */
function swallow(thunk: () => void,): void {
  thunk();
}

/**
 The documented matcher call, compiled against the fork's signature.
 
 @example
 ```ts
 documentedExample();
 ```
 */
function documentedExample(): void {
  swallow(function bad() {
    matcher({
      inputs: 'a',
      patterns: '1',
    },);
  },);
}

//endregion Compiled example

await describe({
  name: 'coverage-driver TSDoc example',
  children: [
    it({
      name: 'calls matcher with object-shaped string inputs and patterns',
      fn: async () => {
        expect(typeof documentedExample,).toBe('function',);
        /**
         Source whose swallow example is guarded.
         */
        const source = await readFile(join(import.meta.dirname, 'coverage-driver.ts',), 'utf8',);
        expect(source,).toContain("inputs: 'a',",);
        expect(source,).toContain("patterns: '1',",);
        expect(source,).not.toContain('inputs: 1,\n',);
      },
    },),
  ],
},);
