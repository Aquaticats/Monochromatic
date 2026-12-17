/**
 Checks the `image:build` task starts podman with the command line main gives it, except the
 staged build folder, using stand-ins for `sudo` and `podman`, and still refuses forwarded
 words.
 */

import {
  chmodSync,
  existsSync,
} from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import spawn, { SubprocessError, } from 'nano-spawn';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { imageBuildArguments, } from '../dist/final/node/container-arguments.mjs';

/**
 Repository root, derived from this test file's location.
 */
const REPO_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Package directory, derived from the repository root.
 */
const PACKAGE_DIRECTORY = join(
  REPO_ROOT,
  'package',
  'vm-builder',
  'cli',
);

/**
 Stand-in `sudo`: records its arguments and runs the command after `--non-interactive`.
 */
const FAKE_SUDO = `#!/usr/bin/env node
const { appendFileSync } = require('node:fs');
const { spawnSync } = require('node:child_process');
const args = process.argv.slice(2);
appendFileSync(process.env.FAKE_SUDO_LOG, JSON.stringify(args) + '\\n');
const command = args[0] === '--non-interactive' ? args.slice(1) : args;
const result = spawnSync(command[0], command.slice(1), { stdio: 'inherit', env: process.env });
process.exit(result.status ?? 1);
`;

/**
 Stand-in `podman`: records its arguments and changes nothing.
 */
const FAKE_PODMAN = `#!/usr/bin/env node
const { appendFileSync } = require('node:fs');
const args = process.argv.slice(2);
appendFileSync(process.env.FAKE_PODMAN_LOG, JSON.stringify(args) + '\\n');
`;

/**
 Makes a disposable folder with executable stand-ins for `sudo` and `podman`.

 @returns Disposable folder with its `bin` path and two record paths

 @example
 ```ts
 await using tools = await makeStandIns();
 ```
 */
async function makeStandIns(): Promise<{
  readonly path: string;
  readonly bin: string;
  readonly sudoLog: string;
  readonly podmanLog: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const folder = await mkdtempDisposable(
    join(
      scratchRoot(),
      'vm-builder-image-build-stand-ins-',
    ),
  );
  const bin = join(
    folder.path,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  await writeFile(
    join(
      bin,
      'sudo',
    ),
    FAKE_SUDO,
  );
  await writeFile(
    join(
      bin,
      'podman',
    ),
    FAKE_PODMAN,
  );
  chmodSync(
    join(
      bin,
      'sudo',
    ),
    0o755,
  );
  chmodSync(
    join(
      bin,
      'podman',
    ),
    0o755,
  );
  return {
    path: folder.path,
    bin,
    sudoLog: join(
      folder.path,
      'sudo.log',
    ),
    podmanLog: join(
      folder.path,
      'podman.log',
    ),
    [Symbol.asyncDispose]: folder[Symbol.asyncDispose].bind(folder,),
  };
}

/**
 Reads one stand-in program's JSON-lines record.

 @param path - File path the stand-in appended to

 @returns Parsed argument lists in call order

 @example
 ```ts
 const calls = await parseStandInLog('/tmp/sudo.log');
 ```
 */
async function parseStandInLog(path: string,): Promise<readonly (readonly string[])[]> {
  if (!existsSync(path,))
    return [];
  return (await readFile(path, 'utf8',))
    .split('\n',)
    .filter(function nonEmpty(line: string,): boolean {
      return line !== '';
    },)
    .map(function parseLine(line: string,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Runs the real `image:build` task once with stand-ins ahead of the account's programs.

 @param tools - Stand-ins whose records are read after the run

 @param extraWords - Words passed after `--` to the task

 @returns Status and combined output

 @example
 ```ts
 const run = await runTaskOnce({ tools, extraWords: [] });
 ```
 */
async function runTaskOnce({
  tools,
  extraWords,
}: {
  readonly tools: Awaited<ReturnType<typeof makeStandIns>>;
  readonly extraWords: readonly string[];
}): Promise<{ readonly status: number; readonly output: string }> {
  try {
    const result = await spawn(
      'mise',
      [
        'run',
        '//package/vm-builder/cli:image:build',
        ...(extraWords.length === 0 ? [] : ['--', ...extraWords,]),
      ],
      {
        cwd: PACKAGE_DIRECTORY,
        env: {
          ...process.env,
          PATH: `${tools.bin}:${dirname(process.execPath,)}:${process.env.PATH ?? ''}`,
          FAKE_SUDO_LOG: tools.sudoLog,
          FAKE_PODMAN_LOG: tools.podmanLog,
        },
      },
    );
    return { status: 0, output: result.output, };
  }
  catch (error) {
    if (!(error instanceof SubprocessError))
      throw error;
    return { status: error.exitCode ?? (-1), output: error.output, };
  }
}

/**
 Removes the file option, the ignore-file option and the final build folder from one command line.

 @param args - Podman arguments after the program name or after sudo

 @returns Arguments with the three allowed differences removed

 @example
 ```ts
 const core = normalizedBuildArguments(['build', '--memory=12g', '--file', '/Containerfile', '--ignorefile', '/.containerignore', '/context']);
 ```
 */
function normalizedBuildArguments(args: readonly string[],): readonly string[] {
  const kept: string[] = [];
  for (let index = 0; index < args.length; index += 1) {
    const argument = args[index];
    if ((argument === '--file') || (argument === '--ignorefile')) {
      index += 1;
      continue;
    }
    kept.push(argument ?? '',);
  }
  return kept.slice(0, -1,);
}

/**
 Runs the real `image:build` task and collects its stand-in records.

 @param tools - Stand-ins whose records are read after the run

 @param extraWords - Words passed after `--` to the task

 @returns Status, combined output, and sudo and podman argument lists

 @example
 ```ts
 const run = await runTaskWithStandIns({ tools });
 ```
 */
async function runTaskWithStandIns({
  tools,
  extraWords = [],
}: {
  readonly tools: Awaited<ReturnType<typeof makeStandIns>>;
  readonly extraWords?: readonly string[];
}): Promise<{
  readonly status: number;
  readonly output: string;
  readonly sudoCalls: readonly (readonly string[])[];
  readonly podmanCalls: readonly (readonly string[])[];
}> {
  const run = await runTaskOnce({ tools, extraWords, },);
  return {
    ...run,
    sudoCalls: await parseStandInLog(tools.sudoLog,),
    podmanCalls: await parseStandInLog(tools.podmanLog,),
  };
}

await describe({
  name: 'image:build task',
  children: [
    it({
      name: 'starts main\'s podman build command line except for the staged build folder',
      fn: async () => {
        await using tools = await makeStandIns();
        const run = await runTaskWithStandIns({ tools, },);
        expect(run.status,).toBe(0,);
        expect(run.sudoCalls.length,).toBe(1,);
        expect(run.podmanCalls.length,).toBe(1,);
        const podmanArgs = run.podmanCalls[0] ?? [];
        const mainArgs = imageBuildArguments({
          imageTag: 'localhost/monochromatic-dev:latest',
          containerfile: join(
            PACKAGE_DIRECTORY,
            'Containerfile',
          ),
          ignorefile: join(
            PACKAGE_DIRECTORY,
            '.containerignore',
          ),
          contextDirectory: REPO_ROOT,
        },);
        expect(run.sudoCalls[0],).toEqual(['--non-interactive', 'podman', ...podmanArgs,],);
        /**
         Podman arguments with the file, ignore-file and build-folder differences removed.
         */
        const recordedCore = normalizedBuildArguments(podmanArgs,);
        /**
         Main's podman arguments with the same three differences removed.
         */
        const mainCore = normalizedBuildArguments(mainArgs.slice(1,),);
        expect(recordedCore,).toEqual(mainCore,);
        expect(podmanArgs.at(-1,),).not.toBe(REPO_ROOT,);
        expect(podmanArgs.at(-1,),).toContain(join('node_modules', '.monochromatic', 'vm-builder-image', 'vm-builder-image-',),);
      },
    },),
    it({
      name: 'refuses forwarded words before sudo or podman runs',
      fn: async () => {
        await using tools = await makeStandIns();
        const run = await runTaskWithStandIns({
          tools,
          extraWords: ['unexpected'],
        },);
        expect(run.status,).not.toBe(0,);
        expect(run.output,).toContain('takes no arguments',);
        expect(run.sudoCalls,).toEqual([],);
        expect(run.podmanCalls,).toEqual([],);
      },
    },),
  ],
},);
