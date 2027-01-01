/**
 A kept host connection opened by one program outlives that program's process
 group, so a call of another program over it goes on. The host and the scope
 maker are stand-ins; no user manager and no real host is reached.
 */

import { spawn, } from 'node:child_process';
import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { runOnHost, } from '../../../dist/final/node/index.mjs';
import {
  envOf,
  makeWorld,
  waitForFile,
  withEnv,
} from './fixture.host-note-stand-in.ts';

/**
 Path of the built package entry.
 */
const BUILT_ENTRY = pathToFileURL(join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'dist',
  'final',
  'node',
  'index.mjs',
),).href;

await describe({
  name: 'a kept host connection outlives its opener',
  concurrency: 1,
  children: [
    it({
      name: 'a call over the connection goes on after the opener\'s process group is killed',
      fn: async () => {
        const { root, state, } = await makeWorld();
        const bin = join(root, 'scope-maker',);
        await mkdir(bin, { recursive: true, },);
        const scopeLog = join(state, 'systemd-run-calls.jsonl',);
        const systemdRun = join(bin, 'systemd-run',);
        await writeFile(
          systemdRun,
          `#!${process.execPath}
const { spawn } = require('node:child_process');
const { appendFileSync } = require('node:fs');
const args = process.argv.slice(2);
appendFileSync(${JSON.stringify(scopeLog,)}, JSON.stringify(args) + '\\n');
const separator = args.indexOf('--');
const command = args.slice(separator + 1);
if ((command[0] === 'true') && (command.length === 1)) {
  process.exit(0);
}
const child = spawn(command[0], command.slice(1), { stdio: 'inherit' });
child.on('exit', (code) => { process.exitCode = code ?? 1; });
child.on('error', () => { process.exitCode = 1; });
`,
        );
        await chmod(systemdRun, 0o700,);
        const pauseReached = join(root, 'pause-reached',);
        const pauseRelease = join(root, 'pause-release',);
        await writeFile(
          join(state, 'mac-host.json',),
          JSON.stringify({
            holder: true,
            pauseContains: 'sleep 2',
            pauseReached,
            pauseRelease,
          },),
        );
        const env = {
          ...envOf({
            alias: 'mac-host',
            root,
            state,
          },),
          PATH: `${bin}:${process.env.PATH ?? ''}`,
        };
        await withEnv({
          env,
          fn: async () => {
            const first = spawnDetached(
              `import { runOnHost } from ${JSON.stringify(BUILT_ENTRY,)};
const answer = await runOnHost({ alias: 'mac-host', words: ['sh', '-c', "'true'"] });
process.exit(answer.status ?? 1);`,
            );
            const firstPid = first.pid;
            expect(await first.ended,).toBe(0,);
            const holders = (await readFile(
              join(state, 'holders.jsonl',),
              'utf8',
            )).trim()
              .split('\n',)
              .filter(Boolean,)
              .map(Number,);
            const [holder = 0,] = holders;
            expect(holder,).toBeGreaterThan(0,);
            const call = runOnHost({
              alias: 'mac-host',
              words: ['sh', '-c', "'sleep 2; echo late'",],
            });
            await waitForFile(pauseReached,);
            try {
              process.kill(-firstPid, 'SIGKILL',);
            }
            catch (error: unknown) {
              if (!Error.isError(error,))
                throw error;
            }
            await writeFile(pauseRelease, '',);
            const answer = await call;
            const scopeCalls = await readFile(scopeLog, 'utf8');
            try {
              process.kill(holder, 'SIGKILL',);
            }
            catch (error: unknown) {
              if (!Error.isError(error,))
                throw error;
            }
            expect(answer.status,).toBe(0,);
            expect(answer.stdout.trim(),).toBe('late',);
            expect(scopeCalls,).toContain('--unit=mvm-host-ssh-',);
          },
        },);
      },
      timeout: 30_000,
    },),
  ],
},);

/**
 Starts a Node program in a process group of its own.

 @param source - program text

 @returns its process number and exit status

 @example
 ```ts
 const { ended } = spawnDetached('process.exit(0)');
 ```
 */
function spawnDetached(source: string,): {
  readonly pid: number;
  readonly ended: Promise<number>
} {
  const child = spawn(
    process.execPath,
    [
      '--input-type=module',
      '-e',
      source,
    ],
    {
      detached: true,
      env: process.env,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  const ended = new Promise<number>(function track(resolve,) {
    child.once(
      'exit',
      function closed(code: unknown,) {
        resolve((typeof code) === 'number' ? code : 1,);
      },
    );
  },);
  return {
    ended,
    pid: child.pid ?? 0,
  };
}
