/**
 The driver waits beside one run for the whole of it, so what it imports stays in memory while Pi waits for its model. Importing
 `@earendil-works/pi-coding-agent` for its small argument reader alone held 72 MB of proportional memory there, and removing that
 import is what this control holds: a Node process that imports the driver's supervising module stays under 70 MB of proportional
 memory, where importing Pi's package made it about 102 MB (measured 2026-12-16, issue 6991).

 The child imports the module from source, as the driver runs from a checkout, and reads its own proportional memory once the import
 has finished.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { promisify, } from 'node:util';

/**
 The proportional memory in megabytes a Node process that imported the driver's supervising module may hold.
 */
const MOST_PSS_MEGABYTES = 70;

/**
 The driver's supervising module, which the built driver entry imports.
 */
const SUPERVISING_MODULE = new URL('./supervise-pi-run.ts', import.meta.url,).href;

/**
 The program the child runs: imports the module, then prints its own Pss in megabytes from `/proc/self/smaps_rollup`.
 */
const READ_PSS_PROGRAM = `
import { readFileSync } from 'node:fs';
await import(process.argv[1]);
const shown = readFileSync('/proc/self/smaps_rollup', 'utf8');
const found = /^Pss:\\s+(\\d+)\\s+kB/m.exec(shown);
if (found === null) throw new Error('the kernel printed no Pss line');
process.stdout.write(String(Math.round(Number(found[1]) / 1024)));
`;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

await describe({
  name: 'the driver imports no Pi package',
  children: [
    it({
      name: `importing the supervisor holds less than ${String(MOST_PSS_MEGABYTES,)} MB of proportional memory`,
      fn: async () => {
        /**
         What the child printed.
         */
        const ended = await execFileAsync(process.execPath, [
          '--input-type=module-typescript',
          '--eval',
          READ_PSS_PROGRAM,
          SUPERVISING_MODULE,
        ], {
          encoding: 'utf8',
          timeout: 30_000,
          killSignal: 'SIGKILL',
        },);
        /**
         The Pss the child read, in megabytes.
         */
        const pssMegabytes = Number(ended.stdout,);
        expect(Number.isFinite(pssMegabytes,),).toBe(true,);
        expect(pssMegabytes,).toBeLessThan(MOST_PSS_MEGABYTES,);
      },
    },),
  ],
},);
