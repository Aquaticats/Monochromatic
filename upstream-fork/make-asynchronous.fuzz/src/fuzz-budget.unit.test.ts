/**
 The per-property fuzz run budget: an unset, empty, or whitespace-only
 override takes the documented default, while zero and malformed overrides
 fail with the variable named.

 @module
 */

import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fixtures

/**
 Override variable the sidecar's `fuzz-budget.ts` reads.
 */
const RUNS_VARIABLE = 'MAKE_ASYNCHRONOUS_FORK_FUZZ_RUNS';

/**
 Budget module URL, loaded in a fresh process per case so each value
 evaluates the module for itself instead of reusing the test process's
 import cache or environment.
 */
const BUDGET_MODULE = new URL('fuzz-budget.ts', import.meta.url).href;

/**
 Override to hand the probe process.
 */
type Override =
  | { readonly set: false; }
    | { readonly set: true; readonly value: string; };

/**
 Missing override.
 */
const UNSET: Override = { set: false, };

/**
 Result of one probe process.
 */
type ProbeResult = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Reads the sidecar's `fuzzRuns` in a fresh Node process under one override.

 @param override - Environment value to install, or nothing to unset it.

 @returns Probe exit status and both streams.

 @example
 ```ts
 const run = runProbe({ set: true, value: '7', });
 ```
 */
function runProbe(override: Override,): ProbeResult {
  /**
   Environment for the probe, with only the override variable changed.
   */
  const env: NodeJS.ProcessEnv = { ...process.env, };
  if (override.set)
    env[RUNS_VARIABLE] = override.value;
  else
    Reflect.deleteProperty(env, RUNS_VARIABLE,);
  /**
   Probe child printing the module's resolved run count as JSON.
   */
  const result = spawnSync(
    process.execPath,
    [
      '--input-type=module-typescript',
      '--eval',
      `const { fuzzRuns } = await import(${JSON.stringify(BUDGET_MODULE,)}); console.log(JSON.stringify(fuzzRuns));`,
    ],
    {
      encoding: 'utf8',
      env,
    },
  );
  return {
    status: result.status ?? (-1),
    stdout: result.stdout,
    stderr: result.stderr,
  };
}

/**
 Reads the resolved run count, throwing when the probe exited nonzero.

 @param override - Environment value to install, or nothing to unset it.

 @returns Resolved run count.

 @example
 ```ts
 const runs = readRuns(UNSET);
 ```
 */
function readRuns(override: Override,): number {
  /**
   Probe child under the requested override.
   */
  const result = runProbe(override,);
  if (result.status !== 0)
    throw new Error(`fuzz-budget probe failed: ${result.stderr}`,);
  return JSON.parse(result.stdout,) as number;
}

//endregion Fixtures

await describe({
  name: 'fuzz budget',
  children: [
    it({
      name: 'takes the documented default for an unset, empty, or whitespace-only override',
      fn: async () => {
        /**
         Documented default from the unset arm.
         */
        const unset = readRuns(UNSET,);
        expect(unset,).toBeGreaterThan(0,);
        expect(readRuns({ set: true, value: '', },),).toBe(unset,);
        expect(readRuns({ set: true, value: '   ', },),).toBe(unset,);
      },
    },),
    it({
      name: 'returns a positive integer override verbatim',
      fn: async () => {
        /**
         Requested positive run count.
         */
        const requested = 7;
        expect(readRuns({ set: true, value: String(requested,), },),).toBe(requested,);
      },
    },),
    it({
      name: 'refuses zero runs with the variable named',
      fn: async () => {
        /**
         Probe run that asked for zero properties.
         */
        const result = runProbe({ set: true, value: '0', },);
        expect(result.status,).not.toBe(0,);
        expect(result.stderr,).toContain(RUNS_VARIABLE,);
        expect(result.stderr,).toContain('zero runs',);
      },
    },),
    it({
      name: 'refuses malformed overrides with the variable named',
      fn: async () => {
        for (const value of ['abc', '1.5', '-3',]) {
          /**
           Probe run under one malformed value.
           */
          const result = runProbe({ set: true, value, },);
          expect(result.status,).not.toBe(0,);
          expect(result.stderr,).toContain(RUNS_VARIABLE,);
        }
      },
    },),
  ],
},);
