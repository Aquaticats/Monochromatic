/**
 Guards the `cache-workload.ts` TSDoc examples against the exported signatures.
 
 The examples call the object-parameter projection helpers as object calls, so
 copying them compiles and yields the documented text.
 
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
import type { FakeClock, } from '@monochromatic-dev/upstream-fork-quick-lru/ts/test-support.ts';

import {
  applyOp,
  type CacheAdapter,
  renderItem,
  renderPair,
} from './cache-workload.ts';

//region Compiled examples

/**
 Adapter the `applyOp` example needs, supplied by a caller.
 */
declare const adapter: CacheAdapter;

/**
 Controlled clock the `applyOp` example needs, supplied by a caller.
 */
declare const clock: FakeClock;

/**
 The documented projection calls, compiled against their declared signatures.
 
 @example
 ```ts
 documentedExamples();
 ```
 */
function documentedExamples(): void {
  renderPair({ key: 'a', value: 'b', },); // => 'a=b'
  renderItem({ key: 'a', value: 'b', expiry: 'undefined', },); // => 'a=b@none'
  applyOp({ adapter, op: { kind: 'clear', }, clock, },); // => 'void'
}

//endregion Compiled examples

await describe({
  name: 'cache-workload TSDoc examples',
  children: [
    it({
      name: 'calls renderPair, renderItem, and applyOp with object arguments',
      fn: async () => {
        expect(typeof documentedExamples,).toBe('function',);
        /**
         Source whose projection examples are guarded.
         */
        const source = await readFile(join(import.meta.dirname, 'cache-workload.ts',), 'utf8',);
        expect(source,).toContain("renderPair({ key: 'a', value: 'b', },); // => 'a=b'",);
        expect(source,).toContain("renderItem({ key: 'a', value: 'b', expiry: 'undefined', },); // => 'a=b@none'",);
        expect(source,).toContain("applyOp({ adapter, op: { kind: 'clear', }, clock, },); // => 'void'",);
        expect(source,).not.toContain("renderPair('a', 'b')",);
        expect(source,).not.toContain("renderItem('a', 'b', undefined,)",);
        expect(source,).not.toContain('applyOp(adapter,',);
      },
    },),
  ],
},);
