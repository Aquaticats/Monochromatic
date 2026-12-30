/**
 Unit tests for what this package's diagnostic logger writes while frames are written.

 The fixture logs at `info` through the built settings logger while the transport
 hands a JSON-RPC frame to standard output. Standard output must hold only the frame
 and parse back as that response, while standard error holds the `info` record.
 */

import {
  spawnSync,
} from 'node:child_process';
import process from 'node:process';
import {
  fileURLToPath,
} from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fixtures and helpers

/**
 Fixture program the test runs.
 */
const PROGRAM_PATH = fileURLToPath(
  new URL('diagnostic-logger-frames-child-program.ts', import.meta.url,),
);

/**
 Text only the info record carries.
 */
const INFO_MARKER = 'advisor diagnostic info while a frame is written';

/**
 Request id the single frame carries.
 */
const REQUEST_ID = 'advisor-diagnostic-fixture-request';

/**
 Marker only the response result carries.
 */
const RESULT_MARKER = 'advisor-diagnostic-fixture-result';

/**
 Number of frames standard output must hold, one per request.
 */
const EXPECTED_FRAME_COUNT = 1;

/**
 Deadline for the fixture run.
 */
const PROGRAM_TIMEOUT_MS = 30_000;

/**
 One response frame read back from standard output.
 */
type Frame = {
  readonly id?: unknown;
  readonly result?: {
    readonly marker?: unknown;
  };
};

/**
 Runs the fixture process and reports its two output streams.

 @returns standard output and standard error text

 @throws Error when the fixture exits nonzero
 */
function runFixture(): { readonly stdout: string; readonly stderr: string; } {
  /**
   Finished fixture process with both streams captured.
   */
  const run = spawnSync(
    process.execPath,
    [PROGRAM_PATH,],
    {
      encoding: 'utf8',
      env: { MONOCHROMATIC_LOG_FILE: 'off', },
      timeout: PROGRAM_TIMEOUT_MS,
    },
  );
  if (run.status !== 0)
    throw new Error(`fixture program exited with ${String(run.status,)}: ${run.stderr}`,);
  return {
    stderr: run.stderr,
    stdout: run.stdout,
  };
}

//endregion

await describe({
  name: 'advisor MCP diagnostic logger',
  children: [
    it({
      name: 'keeps an info record off standard output while a frame is written',
      fn: async () => {
        /**
         Streams the fixture left behind.
         */
        const { stderr, stdout, } = runFixture();
        /**
         Non-empty lines standard output held.
         */
        const outputLines = stdout
          .split('\n',)
          .filter(function isNonEmpty(line,): boolean {
            return line.length > 0;
          },);
        expect(outputLines.length,).toBe(EXPECTED_FRAME_COUNT,);
        /**
         Parsed frame standard output carried.
         */
        const frame = JSON.parse(outputLines[0] ?? '',) as Frame;
        expect(frame.id,).toBe(REQUEST_ID,);
        expect(frame.result?.marker,).toBe(RESULT_MARKER,);
        expect(stderr,).toContain(INFO_MARKER,);
        expect(stderr,).toContain('[info]',);
        expect(stdout,).not.toContain(INFO_MARKER,);
      },
    },),
  ],
},);
