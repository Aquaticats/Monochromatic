/**
 Tests for a session start that fails after `systemd-run` succeeded: the transient unit it started must not stay active
 on the desktop.
 
 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { loadRunConfig, } from './config.ts';
import { CheckFailureError, } from './errors.ts';
import { startSession, } from './session.ts';

/**
 Writes a stand-in program into the fake bin folder.
 
 @param directory - folder the stand-in goes in
 
 @param name - program name the command looks up on `PATH`
 
 @param source - Node source of the stand-in
 
 @example
 ```ts
 await writeStandIn({ directory, name: 'systemctl', source: 'console.log("active");', },);
 ```
 */
async function writeStandIn(
  {
    directory,
    name,
    source,
  }: {
    readonly directory: string;
    readonly name: string;
    readonly source: string;
  },
): Promise<void> {
  /**
   Path of the stand-in.
   */
  const path = join(
    directory,
    name,
  );
  await writeFile(
    path,
    `#!/usr/bin/env node\n${source}\n`,
  );
  await chmod(path, 0o700,);
}

/**
 Saves the process `PATH` and restores it when the scope ends.
 
 @returns the saved path and a handle that restores it
 
 @example
 ```ts
 const { path, [Symbol.asyncDispose]: restore } = savePath();
 ```
 */
function savePath(): {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
} {
  /**
   The path the process had before the test replaced it.
   */
  const path = process.env.PATH ?? '';
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      process.env.PATH = path;
    },
  };
}

await describe({
  name: startSession.name,
  concurrency: 1,
  children: [
    it({
      name: 'stops the unit it started when the compositor socket never appears after systemd-run succeeded',
      fn: async ({ expect, }) => {
        await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'e2e-session-start-',),);
        /**
         Folder holding the stand-in commands.
         */
        const binDir = join(
          scratchDirectory.path,
          'bin',
        );
        await mkdir(binDir, { recursive: true, },);
        /**
         File the stand-in commands append their arguments to.
         */
        const commandLog = join(
          scratchDirectory.path,
          'commands.log',
        );
        await writeFile(commandLog, '',);
        await writeStandIn({
          directory: binDir,
          name: 'systemd-run',
          source: `require('node:fs').appendFileSync(${JSON.stringify(commandLog,)}, 'systemd-run ' + process.argv.slice(2).join(' ') + '\\n');`,
        },);
        await writeStandIn({
          directory: binDir,
          name: 'systemctl',
          source: `require('node:fs').appendFileSync(${JSON.stringify(commandLog,)}, 'systemctl ' + process.argv.slice(2).join(' ') + '\\n');\nif (process.argv.includes("is-active")) console.log("inactive");`,
        },);
        await using savedPath = savePath();
        process.env.PATH = `${binDir}:${savedPath.path}`;

        let caught: unknown;
        try {
          await startSession({
            options: {
              width: 1_000,
              height: 800,
              scheme: 'dark',
              accent: '3B82F6',
              library: '/lib',
              label: 'wide',
            },
            base: join(
              scratchDirectory.path,
              'base',
            ),
            config: loadRunConfig({
              appDir: scratchDirectory.path,
              home: scratchDirectory.path,
              overrides: {},
              defaultCompositorPath: '/no/such/compositor',
            },),
            display: {
              kind: 'headless',
              gpu: 'software',
            },
            sinkName: 'sink',
            runId: 4_242,
            socketPoll: {
              attempts: 1,
              intervalMs: 1,
            },
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        /**
         Every argument vector the stand-in commands were given.
         */
        const commands = await readFile(commandLog, 'utf8',);
        expect(commands,).toContain('systemd-run --user --unit=music-player-e2e-4242-wide',);
        expect(commands,).toContain('systemctl --user stop music-player-e2e-4242-wide.service',);
      },
      timeout: 30_000,
    },),
  ],
},);
