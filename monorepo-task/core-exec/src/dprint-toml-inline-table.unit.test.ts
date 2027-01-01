/**
 Checks the repository's dprint TOML configuration against TOML 1.1 inline tables.

 The cases run the real dprint binary with the shared configuration, so a plugin
 pin that refuses the authored syntax fails here before the formatter gate does.

 @module
 */

import {
  describe,
  expect,
  it,
  realHomePath,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  spawnSync,
  type SpawnSyncReturns,
} from 'node:child_process';
import { resolve, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/** Repository root, from this test file's location. */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/** The shared dprint configuration the repository formats TOML with. */
const configurationPath = resolve(repositoryRoot, 'package/config/dprint/index.json',);

/** Time bound for one dprint invocation, which may fetch its configured plugin. */
const DPRINT_TIMEOUT_MS = 60_000;

/** Status and streams of one dprint stdin format run. */
type FormatResult = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Formats TOML through dprint's stdin mode with the repository configuration.

 @param source - TOML text to format
 @returns dprint's exit status and captured streams
 @throws Error when dprint cannot start or ends without an exit status
 */
function formatToml(source: string,): FormatResult {
  const result: SpawnSyncReturns<string> = spawnSync(
    'dprint',
    ['fmt', '--stdin', 'inline-table.toml', '--config', configurationPath,],
    {
      cwd: repositoryRoot,
      encoding: 'utf8',
      // dprint keeps its downloaded plugins in this real cache folder, which the empty home does not hold, so it would fetch them at each run.
      env: {
        ...process.env,
        DPRINT_CACHE_DIR: realHomePath('.cache/dprint',),
      },
      input: source,
      timeout: DPRINT_TIMEOUT_MS,
    },
  );
  if (result.error !== undefined) {
    throw new Error(`dprint did not run: ${result.error.message}`,);
  }
  if (result.status === null) {
    throw new Error(`dprint ended on signal ${String(result.signal,)}`,);
  }
  return {
    status: result.status,
    stdout: result.stdout,
    stderr: result.stderr,
  };
}

/**
 One run before the cases, so a machine whose dprint plugin cache is empty downloads and compiles the plugins here:
 dprint announces each compile on standard error, which the cases read as a fault of the formatting.
 */
const warmUp = formatToml('key = 1\n',);
if (warmUp.status !== 0)
  throw new Error(`dprint could not format with the repository configuration: ${warmUp.stderr}`,);

await describe({
  name: 'TOML 1.1 inline tables',
  children: [
    it({
      name: 'formats an inline table written over several lines',
      fn: async () => {
        const source = 'key = {\n  a = 1,\n  b = 2,\n}\n';
        const result = formatToml(source,);
        expect(result.stderr,).toBe('',);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toBe(source,);
      },
    },),
    it({
      name: 'formats a single-line inline table with a trailing comma',
      fn: async () => {
        const result = formatToml('key = { y = 1, }\n',);
        expect(result.stderr,).toBe('',);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toBe('key = { y = 1 }\n',);
      },
    },),
    it({
      name: 'rejects an inline table with a doubled comma',
      fn: async () => {
        const result = formatToml('key = { y = 1,, }\n',);
        expect(result.status,).not.toBe(0,);
      },
    },),
  ],
},);
