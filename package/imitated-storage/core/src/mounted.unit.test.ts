/**
 Tests for the programs a storage keeps running beside the run. The server is a made-up stand-in in this computer's
 `sh` that does at its end what `smbd` does: it sends `SIGTERM` to its own process group.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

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
            const folder = await mkdtemp(join(
              tmpdir(),
              'imitated-storage-background-',
            ),);
            try {
              // In a process group of its own, so that a server signalling its group cannot end this test run.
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
              let said = '';
              run.stdout
                .on(
                  'data',
                  function hear(chunk,): void {
                    said += String(chunk,);
                  },
                );
              const [code, signal,] = await once(
                run,
                'close',
              );
              expect({
                code,
                signal,
                said,
              },).toEqual({
                code: 0,
                signal: null,
                said: 'went on',
              },);
            }
            finally {
              await rm(
                folder,
                {
                  recursive: true,
                  force: true,
                },
              );
            }
          },
        },),
      ],
    },),
  ],
},);
