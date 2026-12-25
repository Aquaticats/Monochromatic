/**
 Starts the `task-pnpm` command as a person or a task does, with a stand-in `pnpm` as the only program on its
 `PATH`, so no package is installed and no registry is reached.

 The command judges a cycle warning by the manifests of the repository that holds its own file, so the warnings here
 name this repository's packages and one pair that does not exist.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

//region Constants

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('pnpm-filter.ts', import.meta.url,),);

/**
 This repository's root, with its closing separator.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Warning prefix pnpm 12.29.0 wrote to standard output on 2026-12-16, as `pnpm-filter.unit.test.ts` records it.
 */
const WARNING_PREFIX = '[WARN] There are cyclic workspace dependencies: ';

/**
 Cycle warning the command leaves out: each loop passes through a development dependency of this repository.
 */
const ALLOWED_CYCLE_WARNING = `${WARNING_PREFIX}${REPOSITORY_ROOT}package/async-time/core, `
  + `${REPOSITORY_ROOT}package/test-harness/core, ${REPOSITORY_ROOT}package/logger/core`;

/**
 Cycle warning the command keeps: neither named package has a manifest.
 */
const KEPT_CYCLE_WARNING = `${WARNING_PREFIX}${REPOSITORY_ROOT}package/no-such/one, `
  + `${REPOSITORY_ROOT}package/no-such/two`;

/**
 Line a stand-in writes to standard output beside the warnings. It stands for no particular line of pnpm.
 */
const ORDINARY_LINE = 'Done in 1.2s';

/**
 Line a stand-in writes to standard error beside the warnings. It stands for no particular line of pnpm.
 */
const ERROR_LINE = 'stand-in: a line on standard error';

/**
 Arguments given to the command, with a space and a quote that must reach pnpm as they are.
 */
const ARGUMENTS = ['install', '--frozen-lockfile', 'a b', "it's",] as const;

/**
 Exit status of the failing stand-in, chosen to differ from the status Node gives an uncaught error.
 */
const FAILING_STATUS = 3;

/**
 Bound of one command run.
 */
const COMMAND_DEADLINE_MS = 60_000;

//endregion Constants

//region Helpers

/**
 Stand-in `pnpm` that records its arguments, writes the two warnings and a line on each stream, then ends as told.

 @param askedPath - file receiving one JSON line of arguments per start

 @param ending - last statement of the program

 @returns program body

 @example
 ```ts
 standInPnpm({ askedPath: '/a/asked.jsonl', ending: 'process.exitCode = 0' });
 ```
 */
function standInPnpm({
  askedPath,
  ending,
}: {
  readonly askedPath: string;
  readonly ending: string;
},): string {
  return `const { appendFileSync, writeSync } = require('node:fs')
appendFileSync(${JSON.stringify(askedPath,)}, \`\${JSON.stringify(process.argv.slice(2))}\\n\`)
writeSync(1, ${JSON.stringify(`${ALLOWED_CYCLE_WARNING}\n${KEPT_CYCLE_WARNING}\n${ORDINARY_LINE}\n`,)})
writeSync(2, ${JSON.stringify(`${ALLOWED_CYCLE_WARNING}\n${ERROR_LINE}\n`,)})
${ending}
`;
}

/**
 Start the command in a folder whose only reachable program is what `programs` holds.

 @param folder - disposable folder the command is started in, and its home

 @param programs - stand-in programs by name

 @returns exit status and both streams

 @example
 ```ts
 await startCommand({ folder: '/a/disposable/folder', programs: {} });
 ```
 */
async function startCommand({
  folder,
  programs,
}: {
  readonly folder: string;
  readonly programs: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   Folder holding the stand-ins, the whole of the command's `PATH`.
   */
  const programsFolder = join(folder, 'programs',);
  await writeStandInNodePrograms({
    folder: programsFolder,
    programs,
  },);
  /**
   The started command.
   */
  const child = spawn(process.execPath, [COMMAND_PATH, ...ARGUMENTS,], {
    cwd: folder,
    env: {
      HOME: folder,
      PATH: programsFolder,
      TMPDIR: folder,
    },
    stdio: ['ignore', 'pipe', 'pipe',],
    timeout: COMMAND_DEADLINE_MS,
  },);
  /**
   Arguments of the close event, of which the first is the exit status.
   */
  const closed: Promise<readonly unknown[]> = once(child, 'close',);
  /**
   What it printed and how it ended, read together so a full pipe never holds it.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
  };
}

//endregion Helpers

await describe({
  name: 'the started task-pnpm command',
  children: [
    it({
      name: 'hands pnpm its arguments and drops only the cycle warning a development dependency explains',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'task-pnpm-started-', },);
        /**
         Record of the stand-in's starts.
         */
        const askedPath = join(folder.path, 'pnpm-was-asked.jsonl',);
        const { status, stdout, stderr, } = await startCommand({
          folder: folder.path,
          programs: { pnpm: standInPnpm({ askedPath, ending: 'process.exitCode = 0', },), },
        },);
        expect(stderr,).toBe(`${ERROR_LINE}\n`,);
        expect(stdout,).toBe(`${KEPT_CYCLE_WARNING}\n${ORDINARY_LINE}\n`,);
        expect(status,).toBe(0,);
        expect(await readFile(askedPath, 'utf8',),).toBe(`${JSON.stringify(ARGUMENTS,)}\n`,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'ends with the status pnpm ended with, after printing what pnpm printed',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'task-pnpm-started-', },);
        const { status, stdout, stderr, } = await startCommand({
          folder: folder.path,
          programs: {
            pnpm: standInPnpm({
              askedPath: join(folder.path, 'pnpm-was-asked.jsonl',),
              ending: `process.exitCode = ${String(FAILING_STATUS,)}`,
            },),
          },
        },);
        expect(stderr,).toBe(`${ERROR_LINE}\n`,);
        expect(stdout,).toBe(`${KEPT_CYCLE_WARNING}\n${ORDINARY_LINE}\n`,);
        expect(status,).toBe(FAILING_STATUS,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'fails naming the signal when pnpm is killed, after printing what pnpm printed',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'task-pnpm-started-', },);
        const { status, stdout, stderr, } = await startCommand({
          folder: folder.path,
          programs: {
            pnpm: standInPnpm({
              askedPath: join(folder.path, 'pnpm-was-asked.jsonl',),
              ending: "process.kill(process.pid, 'SIGKILL')",
            },),
          },
        },);
        expect(stderr,).toContain('[task-pnpm] pnpm terminated by signal: SIGKILL',);
        expect(stdout,).toBe(`${KEPT_CYCLE_WARNING}\n${ORDINARY_LINE}\n`,);
        expect(status,).toBe(1,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'fails naming pnpm when no pnpm is on the PATH',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'task-pnpm-started-', },);
        const { status, stdout, stderr, } = await startCommand({
          folder: folder.path,
          programs: {},
        },);
        expect(stderr,).toContain('ToolNotStartedError: [task-pnpm] failed to execute pnpm: Command failed: pnpm install',);
        expect(stdout,).toBe('',);
        expect(status,).toBe(1,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
