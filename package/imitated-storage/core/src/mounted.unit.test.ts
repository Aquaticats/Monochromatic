/**
 Tests for the programs a storage keeps running beside the run. The server is a made-up stand-in in this computer's
 `sh` that does at its end what `smbd` does: it sends `SIGTERM` to its own process group.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { background, } from './mounted.ts';

/**
 What the run does: it starts the server, stops it, and goes on to say so. It is given the module to start it with and a
 folder for the two files the server leaves.
 */
const RUN = `
const [module, folder] = process.argv.slice(1);
const { background } = await import(module);
const { access } = await import('node:fs/promises');
const { setTimeout: pause } = await import('node:timers/promises');
const until = async (name) => {
  for (;;) {
    try { await access(folder + '/' + name); return; } catch { await pause(10); }
  }
};
const stop = background({ command: 'sh', args: ['-c',
  'trap "trap \\'\\' TERM; kill -s TERM 0; : > $0/signalled; exit 0" TERM; : > $0/ready; sleep 30 & wait', folder] });
await until('ready');
stop();
await until('signalled');
process.stdout.write('went on');
process.exit(0);
`;

/**
 How the run ended and what it said.
 */
type Ending = {
  readonly code: unknown;
  readonly signal: unknown;
  readonly said: string;
};

/**
 A folder of its own, removed at the end of the test.
 */
async function scratchFolder(): Promise<{ readonly path: string } & AsyncDisposable> {
  /**
   The new folder.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'imitated-storage-background-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Runs {@link RUN} in a process group of its own, so that a server signalling its group cannot end this test run.
 */
async function runBeside(folder: string,): Promise<Ending> {
  /**
   The program that stands for the run.
   */
  const run = spawn(
    process.execPath,
    [
      '--input-type=module',
      '--eval',
      RUN,
      new URL(
        'mounted.ts',
        import.meta.url,
      ).href,
      folder,
    ],
    {
      detached: true,
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   What it printed, in the pieces it arrived in.
   */
  const pieces: string[] = [];
  run.stdout
    .on(
    'data',
    function hear(piece: Readonly<Uint8Array>,): void {
      pieces.push(String(piece,),);
    },
    );
  return await new Promise<Ending>(function ended(resolve,): void {
    run.on(
      'close',
      function closed(
        code,
        signal,
      ): void {
        resolve({
          code,
          signal,
          said: pieces.join('',),
        },);
      },
    );
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: background.name,
      children: [
        it({
          name: 'lets the run go on past a server that signals its process group as it stops',
          timeout: 20_000,
          fn: async ({ expect, }) => {
            await using folder = await scratchFolder();
            expect(await runBeside(folder.path,),).toEqual({
              code: 0,
              signal: null,
              said: 'went on',
            },);
          },
        },),
      ],
    },),
  ],
},);
