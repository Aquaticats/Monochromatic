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
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  PACMAN_MIRROR_RETRY_COUNT,
  PACMAN_MIRROR_RETRY_MOUNT_DESTINATION,
  PACMAN_MIRROR_RETRY_WRAPPER_FILE_NAME,
  pacmanMirrorRetryScript,
  pacmanMirrorRetryVolumeArgument,
  writePacmanMirrorRetryWrapper,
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
 The package retrieval lines are captured from push run 52752546254 on 2026-12-30, with their format built at
 `lib/libalpm/dload.c:535` and `lib/libalpm/sync.c:869` of the CachyOS fork commit `663941f6`.

 Its behaviour comes from `FAKE_PACMAN_ARGUMENTS`, `FAKE_PACMAN_FAIL_TIMES`, `FAKE_PACMAN_FAILURE_OUTPUT` and
 `FAKE_PACMAN_STATE`.
 */
const FAKE_PACMAN_SCRIPT = String.raw`#!/bin/sh
count=0
if [ -f "$FAKE_PACMAN_STATE" ]; then
  count=$(cat "$FAKE_PACMAN_STATE")
fi
count=$((count + 1))
printf '%s' "$count" > "$FAKE_PACMAN_STATE"
if [ -n "$FAKE_PACMAN_ARGUMENTS" ]; then
  printf '%s\n' "$*" >> "$FAKE_PACMAN_ARGUMENTS"
fi
if [ "$count" -le "$FAKE_PACMAN_FAIL_TIMES" ]; then
  printf '%s\n' "$FAKE_PACMAN_FAILURE_OUTPUT" >&2
  exit 1
fi
printf '%s\n' 'fake pacman synchronized the databases'
exit 0
`;

/**
 Failure output of a refresh whose database signature does not match its database list, captured in push run 51976546105
 on 2026-12-26T11:41-05:00. The lines are built at `lib/libalpm/signing.c:966` and `src/pacman/util.c:175`.
 */
const INVALID_SIGNATURE_SYNC_FAILURE = [
  'error: cachyos-extra-v4: signature from "CachyOS <admin@cachyos.org>" is invalid',
  'error: failed to synchronize all databases (unexpected error)',
].join('\n',);

/**
 Failure output of a refresh that cannot lock the database directory, built at `src/pacman/util.c:175`.
 */
const LOCKED_DATABASE_SYNC_FAILURE = 'error: failed to synchronize all databases (unable to lock database)';

/**
 Failure output when the first mirror answers 404 for a package file, captured from push run 52752546254 on 2026-12-30.
 The first line is built at `lib/libalpm/dload.c:535`, the warnings at `lib/libalpm/dload.c:200` and
 `lib/libalpm/sync.c:869`, and the commit line at `src/pacman/sync.c:856`.
 */
const PACKAGE_FILE_RETRIEVAL_FAILURE = [
  'error: failed retrieving file \'glibc-2.44+r98+gdbfe61f146a2-2-x86_64_v4.pkg.tar.zst\' from cdn77.cachyos.org : The requested URL returned error: 404',
  'warning: too many errors from cdn77.cachyos.org, skipping for the remainder of this transaction',
  'warning: failed to retrieve some files',
  'error: failed to commit transaction (unexpected error)',
].join('\n',);

/**
 Failure output when the first mirror answers 572 for a package signature, captured from push run 52752546254 on
 2026-12-30. The first line is built at `lib/libalpm/dload.c:535`, the warnings at `lib/libalpm/dload.c:200` and
 `lib/libalpm/sync.c:869`, and the commit line at `src/pacman/sync.c:856`.
 */
const PACKAGE_SIGNATURE_RETRIEVAL_FAILURE = [
  'error: failed retrieving file \'libgit2-1:1.9.8-1.1-x86_64_v4.pkg.tar.zst.sig\' from cdn77.cachyos.org : The requested URL returned error: 572',
  'warning: too many errors from cdn77.cachyos.org, skipping for the remainder of this transaction',
  'warning: failed to retrieve some files',
  'error: failed to commit transaction (unexpected error)',
].join('\n',);

/**
 Failure output of a package retrieval when the mirror works and the disk is full, built from
 `lib/libalpm/sync.c:1332`, `lib/libalpm/error.c:52` and `src/pacman/sync.c:856`.
 */
const DISK_FULL_FAILURE = [
  'error: not enough free disk space',
  'error: failed to commit transaction (not enough free disk space)',
].join('\n',);

/**
 Failure output of a package conflict, captured in `doc/research/building-the-pcloud-console-client-from-source-on-cachyos-2026-12-15.md`
 under "Attempt 1: zlib package conflict"; the lines are built at `src/pacman/sync.c:778` and `lib/libalpm/sync.c:624`.
 */
const CONFLICT_FAILURE = [
  'error: unresolvable package conflicts detected',
  'error: failed to prepare transaction (conflicting dependencies)',
].join('\n',);

/**
 Failure output for a package name no repository holds, built from `src/pacman/sync.c:577`.
 */
const MISSING_PACKAGE_FAILURE = 'error: target not found: no-such-package';

/**
 The package retrieval failures the wrapper retries, with a name for each test and the pacman line that shows it.
 */
const PACKAGE_RETRIEVAL_FAILURES = [
  {
    name: 'a package file answers 404',
    output: PACKAGE_FILE_RETRIEVAL_FAILURE,
    errorLine: 'The requested URL returned error: 404',
  },
  {
    name: 'a package signature answers 572',
    output: PACKAGE_SIGNATURE_RETRIEVAL_FAILURE,
    errorLine: 'The requested URL returned error: 572',
  },
] as const;

/**
 Failures another mirror cannot mend, each with a name for its test and the pacman output it printed.
 */
const NON_MIRROR_FAILURES = [
  {
    name: 'a full disk',
    output: DISK_FULL_FAILURE,
  },
  {
    name: 'a package conflict',
    output: CONFLICT_FAILURE,
  },
  {
    name: 'a package name no repository holds',
    output: MISSING_PACKAGE_FAILURE,
  },
] as const;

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
   Absolute path of the file that records the arguments of each stand-in `pacman` run.
   */
  readonly argumentsPath: string;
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
    argumentsPath: join(directory, 'fake-pacman-arguments',),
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
 Reads the argument list of every stand-in `pacman` run.

 @param argumentsPath - file where the stand-in `pacman` appended each call's arguments

 @returns one line of space-joined arguments per call, in run order
 */
async function pacmanCalls(argumentsPath: string,): Promise<readonly string[]> {
  return (await readFile(argumentsPath, 'utf8',))
    .split('\n',)
    .filter((line,) => line !== '',);
}

/**
 Counts how often one option appears in a recorded argument list.

 @param arguments - space-joined arguments of one stand-in `pacman` run

 @param option - exact option word to count

 @returns the number of occurrences of the option
 */
function optionCount(arguments_: string, option: string,): number {
  return arguments_
    .split(' ',)
    .filter((word,) => word === option,)
    .length;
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
  failureOutput,
  failTimes,
}: {
  readonly fixture: PacmanWrapperFixture;
  readonly wrapperArguments: readonly string[];
  readonly failureOutput: string;
  readonly failTimes: number;
},): Promise<ProgramResult> {
  return await runProgram({
    program: fixture.wrapperPath,
    programArguments: wrapperArguments,
    environment: {
      FAKE_PACMAN_STATE: fixture.statePath,
      FAKE_PACMAN_ARGUMENTS: fixture.argumentsPath,
      FAKE_PACMAN_FAILURE_OUTPUT: failureOutput,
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
          failureOutput: INVALID_SIGNATURE_SYNC_FAILURE,
          failTimes: 1,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(2,);
        expect(`${result.stdout}${result.stderr}`,).toContain(RETRY_MESSAGE,);
        expect(await readFile(fixture.mirrorListPath, 'utf8',),).toBe(THREE_MIRROR_LIST_ROTATED,);
        /**
         Arguments of the two stand-in `pacman` runs.
         */
        const calls = await pacmanCalls(fixture.argumentsPath,);
        expect(calls,).toHaveLength(2,);
        expect(optionCount(calls[0] ?? '', '--refresh',),).toBe(1,);
        expect(optionCount(calls[1] ?? '', '--refresh',),).toBe(3,);
      },
    },),
    ...PACKAGE_RETRIEVAL_FAILURES.map(function packageRetrievalTest(testCase,) {
      return it({
        name: `retries once with the next mirror first and forces a fresh database read when the first mirror answers ${
          testCase.name
        }`,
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
            failureOutput: testCase.output,
            failTimes: 1,
          },);
          expect(result.exitCode,).toBe(0,);
          expect(await pacmanCallCount(fixture.statePath,),).toBe(2,);
          expect(`${result.stdout}${result.stderr}`,).toContain(RETRY_MESSAGE,);
          expect(result.stdout,).toContain(testCase.errorLine,);
          expect(await readFile(fixture.mirrorListPath, 'utf8',),).toBe(THREE_MIRROR_LIST_ROTATED,);
          /**
           Arguments of the two stand-in `pacman` runs.
           */
          const calls = await pacmanCalls(fixture.argumentsPath,);
          expect(calls,).toHaveLength(2,);
          expect(optionCount(calls[0] ?? '', '--refresh',),).toBe(1,);
          expect(optionCount(calls[1] ?? '', '--refresh',),).toBe(3,);
        },
      },);
    },),
    ...NON_MIRROR_FAILURES.map(function nonMirrorFailureTest(testCase,) {
      return it({
        name: `does not retry when another mirror cannot mend ${testCase.name} and keeps pacman's own words`,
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
            failureOutput: testCase.output,
            failTimes: Number.MAX_SAFE_INTEGER,
          },);
          expect(result.exitCode,).toBe(1,);
          expect(await pacmanCallCount(fixture.statePath,),).toBe(1,);
          expect(`${result.stdout}${result.stderr}`,).not.toContain(RETRY_MESSAGE,);
          expect(result.stdout,).toContain(testCase.output,);
          expect(await readFile(fixture.mirrorListPath, 'utf8',),).toBe(THREE_MIRROR_LIST,);
        },
      },);
    },),

    it({
      name: 'retries a package retrieval failure without a refresh request and makes the retry download databases again',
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
          failureOutput: PACKAGE_SIGNATURE_RETRIEVAL_FAILURE,
          failTimes: 1,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(2,);
        expect(`${result.stdout}${result.stderr}`,).toContain(RETRY_MESSAGE,);
        /**
         Arguments of the two stand-in `pacman` runs.
         */
        const calls = await pacmanCalls(fixture.argumentsPath,);
        expect(calls,).toHaveLength(2,);
        expect(optionCount(calls[0] ?? '', '--refresh',),).toBe(0,);
        expect(optionCount(calls[1] ?? '', '--refresh',),).toBe(2,);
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
          failureOutput: INVALID_SIGNATURE_SYNC_FAILURE,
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
          failureOutput: LOCKED_DATABASE_SYNC_FAILURE,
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
          failureOutput: INVALID_SIGNATURE_SYNC_FAILURE,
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
          failureOutput: INVALID_SIGNATURE_SYNC_FAILURE,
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
          failureOutput: INVALID_SIGNATURE_SYNC_FAILURE,
          failTimes: 1,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await pacmanCallCount(fixture.statePath,),).toBe(2,);
        expect(`${result.stdout}${result.stderr}`,).toContain(RETRY_MESSAGE,);
      },
    },),
  ],
},);

await describe({
  name: writePacmanMirrorRetryWrapper.name,
  children: [
    it({
      name: 'writes the wrapper script into the given directory and names its file and mount destination',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pacman-mirror-retry-', },);
        /**
         File name and mount destination the wrapper writer answered.
         */
        const placement = await writePacmanMirrorRetryWrapper({ directory: directory.path, },);
        expect(placement.fileName,).toBe(PACMAN_MIRROR_RETRY_WRAPPER_FILE_NAME,);
        expect(placement.mountDestination,).toBe(PACMAN_MIRROR_RETRY_MOUNT_DESTINATION,);
        /**
         Path of the written wrapper file.
         */
        const scriptPath = join(directory.path, placement.fileName,);
        expect(await readFile(scriptPath, 'utf8',),).toBe(pacmanMirrorRetryScript(),);
        expect((await stat(scriptPath,)).mode & 0o777,).toBe(0o755,);
        expect(pacmanMirrorRetryVolumeArgument(scriptPath,),).toBe(
          `${scriptPath}:${PACMAN_MIRROR_RETRY_MOUNT_DESTINATION}:ro`,
        );
      },
    },),
  ],
},);
