/**
 Tests for the `pacman` wrapper that retries a database refresh with another mirror when the mirror handed out a list
 whose signature is invalid.

 A stand-in `pacman` shell script records its calls and emits the pacman failure lines chosen for each test, so no test
 reaches the network or starts a container build.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PACMAN_MIRROR_RETRY_COUNT,
  pacmanMirrorRetryScript,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 `execFile` with a promise result.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Stand-in `pacman` script the wrapper runs in these tests. The failure lines are copied from the tool that emits them:
 the invalid signature line is built at `lib/libalpm/signing.c:966` of pacman commit `54d94116`, the synchronize line at
 `src/pacman/util.c:175`, and the pair was captured in push run 51976546105 on 2026-12-26T11:41-05:00.

 Its behaviour comes from `FAKE_PACMAN_MODE`, `FAKE_PACMAN_FAIL_TIMES` and `FAKE_PACMAN_STATE`.
 */
const FAKE_PACMAN_SCRIPT = String.raw`#!/bin/sh
count=0
if [ -f "$FAKE_PACMAN_STATE" ]; then
  count=$(cat "$FAKE_PACMAN_STATE")
fi
count=$((count + 1))
printf '%s' "$count" > "$FAKE_PACMAN_STATE"
if [ "$count" -le "$FAKE_PACMAN_FAIL_TIMES" ]; then
  if [ "$FAKE_PACMAN_MODE" = "other" ]; then
    printf '%s\n' 'error: failed to synchronize all databases (unable to lock database)' >&2
  else
    printf '%s\n' 'error: cachyos-extra-v4: signature from "CachyOS <admin@cachyos.org>" is invalid' >&2
    printf '%s\n' 'error: failed to synchronize all databases (unexpected error)' >&2
  fi
  exit 1
fi
printf '%s\n' 'fake pacman synchronized the databases'
exit 0
`;

/**
 Mirror list with three active servers, a comment and a trailing newline.
 */
const THREE_MIRROR_LIST = [
  '# CachyOS repository mirrorlist',
  'Server = https://first.invalid/repo/$arch_v4/$repo',
  'Server = https://second.invalid/repo/$arch_v4/$repo',
  'Server = https://third.invalid/repo/$arch_v4/$repo',
  '',
].join('\n',);

/**
 The three-server mirror list after the wrapper moved its first active server after the last one.
 */
const THREE_MIRROR_LIST_ROTATED = [
  '# CachyOS repository mirrorlist',
  'Server = https://second.invalid/repo/$arch_v4/$repo',
  'Server = https://third.invalid/repo/$arch_v4/$repo',
  'Server = https://first.invalid/repo/$arch_v4/$repo',
  '',
].join('\n',);

/**
 Mirror list with one active server, which has no other mirror to try.
 */
const ONE_MIRROR_LIST = [
  '# CachyOS repository mirrorlist',
  'Server = https://only.invalid/repo/$arch_v4/$repo',
  '',
].join('\n',);

/**
 Mirror list filename the wrapper rotates.
 */
const MIRROR_LIST_NAME = 'cachyos-v4-mirrorlist';

/**
 Output message the wrapper prints before retrying.
 */
const RETRY_MESSAGE = 'retrying with another mirror first';

/**
 Output message the wrapper prints when no mirror list holds another server.
 */
const NO_OTHER_MIRROR_MESSAGE = 'no mirror list has another server to try';

/**
 Result of one stand-in program run.
 */
type ProgramResult = {
  /**
   Process exit status, or -1 when none was reported.
   */
  readonly exitCode: number;
  /**
   What the process wrote to standard output.
   */
  readonly stdout: string;
  /**
   What the process wrote to standard error.
   */
  readonly stderr: string;
};

/**
 Runs one program and returns its exit status and both output streams.

 @param program - executable path

 @param programArguments - arguments after the program name

 @param environment - variables added to this process's environment

 @returns the exit status and output

 @throws Error when the program cannot be started
 */
async function runProgram({
  program,
  programArguments,
  environment,
}: {
  readonly program: string;
  readonly programArguments: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
},): Promise<ProgramResult> {
  try {
    /**
     Finished run of the program.
     */
    const finished = await execFileAsync(program, programArguments, {
      encoding: 'utf8',
      env: {
        ...process.env,
        ...environment,
      },
    },);
    return {
      exitCode: 0,
      stdout: finished.stdout,
      stderr: finished.stderr,
    };
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    if (!('code' in error))
      throw error;
    if ((typeof error.code) !== 'number')
      throw error;
    if (!('stdout' in error))
      throw error;
    if (!('stderr' in error))
      throw error;
    if ((typeof error.stdout) !== 'string')
      throw error;
    if ((typeof error.stderr) !== 'string')
      throw error;
    return {
      exitCode: error.code,
      stdout: error.stdout,
      stderr: error.stderr,
    };
  }
}

/**
 Fixture files one wrapper test reads and changes.
 */
type PacmanWrapperFixture = {
  /**
   Absolute path of the wrapper script.
   */
  readonly wrapperPath: string;
  /**
   Absolute path of the mirror list the wrapper rotates.
   */
  readonly mirrorListPath: string;
  /**
   Absolute path of the file that records how often the stand-in `pacman` ran.
   */
  readonly statePath: string;
  /**
   Absolute path of the stand-in `pacman`.
   */
  readonly fakePacmanPath: string;
};

/**
 Writes the wrapper, its mirror list and the stand-in `pacman` into a disposable directory.

 @param directory - directory holding the fixture files

 @param mirrorList - text of the mirror list

 @returns the fixture paths

 @throws Error when a fixture file cannot be written
 */
async function writeFixture({
  directory,
  mirrorList,
}: {
  readonly directory: string;
  readonly mirrorList: string;
},): Promise<PacmanWrapperFixture> {
  /**
   Directory holding the mirror list files.
   */
  const mirrorDirectory = join(directory, 'etc-pacman-d',);
  await mkdir(mirrorDirectory, { recursive: true, },);
  /**
   Path of the mirror list file the wrapper edits.
   */
  const mirrorListPath = join(mirrorDirectory, MIRROR_LIST_NAME,);
  await writeFile(mirrorListPath, mirrorList, 'utf8',);
  /**
   Path of the stand-in `pacman` executable.
   */
  const fakePacmanPath = join(directory, 'fake-pacman',);
  await writeFile(fakePacmanPath, FAKE_PACMAN_SCRIPT, {
    encoding: 'utf8',
    mode: 0o755,
  },);
  /**
   Path of the wrapper executable under test.
   */
  const wrapperPath = join(directory, 'pacman',);
  await writeFile(wrapperPath, pacmanMirrorRetryScript({
    pacmanBinary: fakePacmanPath,
    mirrorDirectory,
  },), {
    encoding: 'utf8',
    mode: 0o755,
  },);
  return {
    wrapperPath,
    mirrorListPath,
    statePath: join(directory, 'fake-pacman-count',),
    fakePacmanPath,
  };
}

/**
 Reads how many times the stand-in `pacman` ran.

 @param statePath - file where the stand-in `pacman` appends each call count

 @returns the recorded call count
 */
async function pacmanCallCount(statePath: string,): Promise<number> {
  return Number(await readFile(statePath, 'utf8',),);
}

/**
 Runs the wrapper fixture with the chosen stand-in behavior.

 @param fixture - fixture paths

 @param options - wrapper arguments and stand-in behavior

 @returns the wrapper run's result
 */
async function runWrapper({
  fixture,
  wrapperArguments,
  mode,
  failTimes,
}: {
  readonly fixture: PacmanWrapperFixture;
  readonly wrapperArguments: readonly string[];
  readonly mode: 'signature' | 'other';
  readonly failTimes: number;
},): Promise<ProgramResult> {
  return await runProgram({
    program: fixture.wrapperPath,
    programArguments: wrapperArguments,
    environment: {
      FAKE_PACMAN_STATE: fixture.statePath,
      FAKE_PACMAN_MODE: mode,
      FAKE_PACMAN_FAIL_TIMES: String(failTimes,),
    },
  },);
}

//endregion Fixtures

await describe({
  name: pacmanMirrorRetryScript.name,
  children: [
    it({
      name: 'retries once with the next mirror first and succeeds when the first mirror answers an invalid signature',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pacman-mirror-retry-', },);
        /**
         Fixture with three mirrors.
         */
        const fixture = await writeFixture({
          directory: directory.path,
          mirrorList: THREE_MIRROR_LIST,
        },);
        /**
         Result of the wrapper's run.
         */
        const result = await runWrapper({
          fixture,
          wrapperArguments: ['--sync', '--refresh', '--sysupgrade', '--noconfirm',],
          mode: 'signature',
          failTimes: 1,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(2,);
        expect(`${result.stdout}${result.stderr}`,).toContain(RETRY_MESSAGE,);
        expect(await readFile(fixture.mirrorListPath, 'utf8',),).toBe(THREE_MIRROR_LIST_ROTATED,);
      },
    },),
    it({
      name: 'stops with the failure after the fixed number of retries when every mirror answers an invalid signature',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pacman-mirror-retry-', },);
        /**
         Fixture with three mirrors.
         */
        const fixture = await writeFixture({
          directory: directory.path,
          mirrorList: THREE_MIRROR_LIST,
        },);
        /**
         Result of the wrapper's run.
         */
        const result = await runWrapper({
          fixture,
          wrapperArguments: ['--sync', '--refresh', '--noconfirm',],
          mode: 'signature',
          failTimes: Number.MAX_SAFE_INTEGER,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(PACMAN_MIRROR_RETRY_COUNT + 1,);
        expect(`${result.stdout}${result.stderr}`,).toContain(RETRY_MESSAGE,);
        expect(result.stdout,).toContain('is invalid',);
      },
    },),
    it({
      name: 'does not retry a refresh failure that is not an invalid signature',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pacman-mirror-retry-', },);
        /**
         Fixture with three mirrors.
         */
        const fixture = await writeFixture({
          directory: directory.path,
          mirrorList: THREE_MIRROR_LIST,
        },);
        /**
         Result of the wrapper's run.
         */
        const result = await runWrapper({
          fixture,
          wrapperArguments: ['--sync', '--refresh', '--noconfirm',],
          mode: 'other',
          failTimes: Number.MAX_SAFE_INTEGER,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(1,);
        expect(`${result.stdout}${result.stderr}`,).not.toContain(RETRY_MESSAGE,);
        expect(await readFile(fixture.mirrorListPath, 'utf8',),).toBe(THREE_MIRROR_LIST,);
      },
    },),
    it({
      name: 'does not retry when the mirror list has only one server',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pacman-mirror-retry-', },);
        /**
         Fixture with one mirror.
         */
        const fixture = await writeFixture({
          directory: directory.path,
          mirrorList: ONE_MIRROR_LIST,
        },);
        /**
         Result of the wrapper's run.
         */
        const result = await runWrapper({
          fixture,
          wrapperArguments: ['--sync', '--refresh', '--noconfirm',],
          mode: 'signature',
          failTimes: Number.MAX_SAFE_INTEGER,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(1,);
        expect(`${result.stdout}${result.stderr}`,).toContain(NO_OTHER_MIRROR_MESSAGE,);
        expect(`${result.stdout}${result.stderr}`,).not.toContain(RETRY_MESSAGE,);
        expect(await readFile(fixture.mirrorListPath, 'utf8',),).toBe(ONE_MIRROR_LIST,);
      },
    },),
    it({
      name: 'does not retry when the command asks for no refresh',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pacman-mirror-retry-', },);
        /**
         Fixture with three mirrors.
         */
        const fixture = await writeFixture({
          directory: directory.path,
          mirrorList: THREE_MIRROR_LIST,
        },);
        /**
         Result of the wrapper's run.
         */
        const result = await runWrapper({
          fixture,
          wrapperArguments: ['--sync', '--noconfirm', 'some-package',],
          mode: 'signature',
          failTimes: Number.MAX_SAFE_INTEGER,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(1,);
        expect(`${result.stdout}${result.stderr}`,).not.toContain(RETRY_MESSAGE,);
        expect(await readFile(fixture.mirrorListPath, 'utf8',),).toBe(THREE_MIRROR_LIST,);
      },
    },),
    it({
      name: 'recognizes a short -y refresh flag inside a combined option',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pacman-mirror-retry-', },);
        /**
         Fixture with three mirrors.
         */
        const fixture = await writeFixture({
          directory: directory.path,
          mirrorList: THREE_MIRROR_LIST,
        },);
        /**
         Result of the wrapper's run.
         */
        const result = await runWrapper({
          fixture,
          wrapperArguments: ['-Syu', '--noconfirm',],
          mode: 'signature',
          failTimes: 1,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(2,);
        expect(`${result.stdout}${result.stderr}`,).toContain(RETRY_MESSAGE,);
      },
    },),
  ],
},);
