/**
 Tests for `recall-packaging`'s `RECALL_NPM_DIR` guard: an unset or empty
 variable fails naming the variable through `RecallTypesError` before any
 copy runs.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fixtures

/**
 `recall-packaging` entry point under test.
 */
const SCRIPT = join(import.meta.dirname, 'recall-packaging.ts',);

/**
 Package root the script runs in.
 */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/**
 Environment variable the packaging script requires.
 */
const NPM_DIRECTORY_VARIABLE = 'RECALL_NPM_DIR';

/**
 Release version the probe asks the script to install.
 */
const PROBE_RELEASE = '8.0.2';

/**
 Environment override to install for one probe.
 */
type Override =
  | { readonly set: false; }
    | { readonly set: true; readonly value: string; };

/**
 Result of one CLI probe.
 */
type ProbeResult = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs the packaging script in a child Node process under one environment
 override.

 @param override - Whether to unset the variable or set it to a value.

 @returns Exit status and both streams.

 @example
 ```ts
 const run = runPackaging({ set: false, });
 ```
 */
function runPackaging(override: Override,): ProbeResult {
  /**
   Child environment with only the recall variable changed.
   */
  const env: NodeJS.ProcessEnv = { ...process.env, };
  if (override.set)
    env[NPM_DIRECTORY_VARIABLE] = override.value;
  else
    Reflect.deleteProperty(env, NPM_DIRECTORY_VARIABLE,);
  /**
   Child process running the packaging script for one release.
   */
  const result = spawnSync(
    process.execPath,
    [SCRIPT, PROBE_RELEASE,],
    {
      cwd: PACKAGE_ROOT,
      encoding: 'utf8',
      env,
    },
  );
  return {
    status: result.status ?? (-1),
    stderr: result.stderr,
    stdout: result.stdout,
  };
}

//endregion Fixtures

await describe({
  name: 'recall-packaging RECALL_NPM_DIR guard',
  children: [
    it({
      name: 'refuses an unset RECALL_NPM_DIR through RecallTypesError naming the variable',
      fn: async () => {
        /**
         Packaging run with the variable absent.
         */
        const result = runPackaging({ set: false, },);
        expect(result.status,).not.toBe(0,);
        expect(result.stderr,).toContain(NPM_DIRECTORY_VARIABLE,);
        expect(result.stderr,).toContain('RecallTypesError',);
      },
    },),
    it({
      name: 'refuses an empty RECALL_NPM_DIR through RecallTypesError naming the variable',
      fn: async () => {
        /**
         Packaging run with the variable exported empty.
         */
        const result = runPackaging({ set: true, value: '', },);
        expect(result.status,).not.toBe(0,);
        expect(result.stderr,).toContain(NPM_DIRECTORY_VARIABLE,);
        expect(result.stderr,).toContain('RecallTypesError',);
      },
    },),
  ],
},);
