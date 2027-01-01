/**
 How fast the readable-stream shim is loaded, against node:stream's own Readable loaded the plain way.

 The shim does no work of its own after it is loaded: its export is node:stream's Readable itself, so making a stream
 through either costs the same call and would read 1.00 however slow the shim became. What the shim adds is its module
 evaluation, which copies every name node:stream answers to onto that constructor for importers of the package name, so
 each turn loads the module afresh with require's cache entry emptied before every load: the subject the shim, the
 control a one-line CommonJS module that answers node:stream's Readable, the least any module standing in for
 node:stream does. Requiring the builtin itself is not the control, because Node keeps builtins in its own loader and
 never compiles one twice.

 This thread's processor time is compared and not time on the clock, which a busy computer stretches.

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import { createRequire, } from 'node:module';
import { join, } from 'node:path';
import {
  Readable,
  Writable,
} from 'node:stream';

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Bound

/**
 Most the shim's fastest turn may take of the plain module's fastest turn. The bound is one and a half times the
 highest ratio measured on unchanged code, rounded up to a half: five Google Cloud runs on 2026-12-25 on an
 n4-standard-2 (2 vCPUs, 8 GiB) measured 3.44 to 3.72, the shim's fastest turn 452 to 461 ms against the plain
 module's 124 to 132 ms.
 */
const MOST_TIMES_CONTROL = 6;

/**
 Fresh loads one turn makes, chosen so a turn takes many milliseconds of processor time, well above the millisecond
 step in which this thread's processor time is accounted.
 */
const LOADS_PER_TURN = 20_000;

/**
 Microseconds in one millisecond, the unit the thread's processor time is read in.
 */
const MICROSECONDS_PER_MILLISECOND = 1_000;

/**
 File name of the stand-in module the control loads in place of the shim.
 */
const PLAIN_MODULE_NAME = 'plain-node-stream.cjs';

/**
 Source of that stand-in module: a hand-written stand-in for node:stream loaded the plain way, holding the least any
 CommonJS module answering node:stream's Readable does, and claiming no other program's output.
 */
const PLAIN_MODULE_SOURCE = "'use strict';\n\nmodule.exports = require('node:stream',).Readable;\n";

//endregion Bound

/**
 Milliseconds of processor time this thread has used.

 @returns user and system time together

 @example
 ```ts
 const startedAt = threadMilliseconds();
 ```
 */
function threadMilliseconds(): number {
  /**
   This thread's use in microseconds.
   */
  const usage = process.threadCpuUsage();
  return (usage.user + usage.system) / MICROSECONDS_PER_MILLISECOND;
}

await describe({
  name: 'how fast the readable-stream shim is loaded',
  concurrency: 1,
  children: [
    it({
      name: `loads within ${String(MOST_TIMES_CONTROL,)} times node:stream's Readable loaded through a plain module`,
      fn: async () => {
        await using fixture = await usingTempDirectory({ prefix: 'readable-stream-shim-plain-', },);
        /**
         Loads a module by path, with the loader's cache shared with every other require in this process.
         */
        const requireFromHere = createRequire(import.meta.url,);
        /**
         Resolved path of the shim, which is also its key in require's cache.
         */
        const shimPath = requireFromHere.resolve('./index.cjs',);
        /**
         Absolute path of the stand-in module the control loads.
         */
        const plainPath = join(fixture.path, PLAIN_MODULE_NAME,);
        await writeFile(plainPath, PLAIN_MODULE_SOURCE, 'utf8',);
        /**
         Loads one turn of the shim, emptying its cache entry before every load so each one runs its code again.

         @returns milliseconds of processor time the turn took

         @example
         ```ts
         const ms = await loadShimMilliseconds();
         ```
         */
        async function loadShimMilliseconds(): Promise<number> {
          /**
           When the turn started.
           */
          const startedAt = threadMilliseconds();
          /**
           Loads that answered a constructor.
           */
          let loaded = 0;
          for (let load = 0; load < LOADS_PER_TURN; load += 1) {
            requireFromHere.cache[shimPath] = undefined;
            /**
             What one fresh load of the shim exported.
             */
            const exported: unknown = requireFromHere(shimPath);
            if ((typeof exported) === 'function')
              loaded += 1;
          }
          /**
           What the turn took, read before its own checks run.
           */
          const elapsed = threadMilliseconds() - startedAt;
          expect(loaded,).toBe(LOADS_PER_TURN,);
          expect(requireFromHere.cache[shimPath],).toBeDefined();
          return elapsed;
        }
        /**
         Loads one turn of the stand-in module, emptying its cache entry before every load so each one runs its code
         again.

         @returns milliseconds of processor time the turn took

         @example
         ```ts
         const ms = await loadPlainMilliseconds();
         ```
         */
        async function loadPlainMilliseconds(): Promise<number> {
          /**
           When the turn started.
           */
          const startedAt = threadMilliseconds();
          /**
           Loads that answered a constructor.
           */
          let loaded = 0;
          for (let load = 0; load < LOADS_PER_TURN; load += 1) {
            requireFromHere.cache[plainPath] = undefined;
            /**
             What one fresh load of the stand-in exported.
             */
            const exported: unknown = requireFromHere(plainPath);
            if ((typeof exported) === 'function')
              loaded += 1;
          }
          /**
           What the turn took, read before its own checks run.
           */
          const elapsed = threadMilliseconds() - startedAt;
          expect(loaded,).toBe(LOADS_PER_TURN,);
          expect(requireFromHere.cache[plainPath],).toBeDefined();
          return elapsed;
        }
        // An emptied cache entry makes the next require load the file again, so the turns time loads and not a cache
        // hit: a fresh load makes a new cache entry, and the shim's own copying ran in it.
        /**
         Cache entry of one load, before the next load replaces it.
         */
        const firstEntry = requireFromHere.cache[shimPath];
        requireFromHere.cache[shimPath] = undefined;
        /**
         What the shim exported on a fresh load, on which the copying it does of its own ran.
         */
        const freshShim = requireFromHere(shimPath) as Record<string, unknown>;
        expect(requireFromHere.cache[shimPath],).not.toBe(firstEntry,);
        expect(freshShim,).toBe(Readable,);
        expect(freshShim.Writable,).toBe(Writable,);
        /**
         Timings of the shim and the stand-in.
         */
        const measurement: TimeAgainstControl = await expectWithinTimesOfControl({
          what: 'the processor time of loading the readable-stream shim',
          mostTimes: MOST_TIMES_CONTROL,
          subject: loadShimMilliseconds,
          control: loadPlainMilliseconds,
        },);
        console.log(
          `readable-stream shim load: subject ${measurement.subjectMs.toFixed(1,)} ms, control ${
            measurement.controlMs.toFixed(1,)
          } ms, ratio ${measurement.ratio.toFixed(2,)}`,
        );
      },
      timeout: 120_000,
    },),
  ],
},);
