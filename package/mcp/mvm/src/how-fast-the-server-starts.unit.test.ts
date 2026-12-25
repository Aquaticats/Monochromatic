/**
 What the built server takes of the processor from its start to its tool list, which a session waits for when it starts.

 @module
 */

import { expectToolListWithinTimesOfAnEmptyServer, } from '@monochromatic-dev/mcp-stdio/ts/time-a-started-server.ts';
import { describe, it, } from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fileURLToPath, } from 'node:url';

/**
 Built command a client starts.
 */
const SERVER_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/**
 Most processor time the server may take to its tool list, as a multiple of a server that does nothing,
 the two taking turns.

 One and a half times the highest measured ratio, rounded up.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average 68 to 140 on 30 threads): 24.08 to 38.42
 over sixteen runs of five turns each.
 Ten runs of this file alone read 24.08 to 27.33; six through the three server test tasks at once,
 each beside the rest of its package's tests, read 24.15 to 38.42.
 */
const MOST_TIMES_AN_EMPTY_SERVER = 58;

/**
 Longest the case may run. The mvm server's, the slowest of the three, took 60 s at most,
 on 2026-12-24 at a load of 137 on 30 threads.
 */
const CASE_DEADLINE_MS = 300_000;

await describe({
  name: 'how fast the mvm MCP server starts',
  concurrency: 1,
  children: [
    it({
      name: `lists its tools within ${String(MOST_TIMES_AN_EMPTY_SERVER,)} times the processor time of a server that does nothing`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-a-server-', },);
        await expectToolListWithinTimesOfAnEmptyServer({
          serverPath: SERVER_PATH,
          env: {
            HOME: folder.path,
            TMPDIR: folder.path,
            PATH: '/usr/bin:/bin',
          },
          cwd: folder.path,
          mostTimes: MOST_TIMES_AN_EMPTY_SERVER,
        },);
      },
      timeout: CASE_DEADLINE_MS,
    },),
  ],
},);
