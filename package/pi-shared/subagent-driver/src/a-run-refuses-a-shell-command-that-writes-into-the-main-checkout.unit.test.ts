/**
 One whole run of the package's stand-in Pi, started in a worktree of a throwaway repository, making one `bash` call: what the guard
 refuses and leaves unwritten, what it allows, and what the run's record keeps of the call.

 The fault these tests answer is the second and third of 2026-11-27 and 2026-11-30 (issue 6378): a run's shell command wrote a file of
 the main checkout, one of them through a path the command spelled in full and one through a change into the checkout first. The
 `edit` and `write` guard of the same run answers the same fault for the two tools (issue 6636), and these tests sit beside its own
 (`a-run-refuses-an-edit-of-the-main-checkout.unit.test.ts`).

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';
import { NO_BUS, } from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { RunSummary, } from '../dist/final/node/index.mjs';
import { RUNS_A_SHELL_COMMAND_SCENARIO, } from './stand-in-pi-runs-a-shell-command-plays-fixture.ts';
import {
  A_FILE_NAME,
  MAIN_CHECKOUT_TEXT,
  makeThrowawayRepository,
  type ThrowawayRepository,
  WORKTREE_TEXT,
} from './throwaway-repository-fixture.ts';

/**
 The driver's own command, run from this package rather than its built copy: the bin imports the built library the way a user's
 install does.
 */
const DRIVER = new URL('drive-pi-subagent.ts', import.meta.url,).pathname;

/**
 The stand-in Pi this package's tests start instead of a real one, which calls no model.
 */
const STAND_IN = new URL('stand-in-pi-for-tests.ts', import.meta.url,).pathname;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 Seconds a run may last: the wall clock is a backstop for a run whose own events end it, so it sits far above them.
 */
const RUN_WALL_SECONDS = 120;

/**
 Seconds the run waits for a steering message after Pi settles, which is short enough for a test to sit through and long enough
 that the settled event is the run's own end.
 */
const IDLE_SECONDS = 0.2;

/**
 Turns a run may start, which is one tool call and the turn around it.
 */
const TURN_CAP = 3;

/**
 Seconds a test allows a driver beyond the run's own wall limit, so a stalled driver fails rather than hangs it.
 */
const TEST_TEARDOWN_ALLOWANCE_SECONDS = 120;

/**
 Milliseconds in a second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The text a command writes, which is what a landed command leaves in the file.
 */
const WRITTEN_TEXT = 'the line the run wrote\n';

/**
 The name of the file a command writes beside the one this repository's fixture holds, which a `cd` into the main checkout reaches.
 */
const FILE_WRITTEN_BY_A_CHANGE = 'written-by-the-run.txt';

/**
 A run finished, and what a test reads of it.
 */
type FinishedRun = {
  readonly status: number;
  readonly standardError: string;
  readonly summary: RunSummary;
  readonly feed: readonly Record<string, unknown>[];
};

/**
 What one file holds, or that nothing is there.
 */
type TextOfAFile =
  | { readonly text: string }
    | { readonly absent: true };

/**
 Reads one file's text, or says that nothing is there.

 @param path - the file

 @returns its text, or that nothing is there

 @throws whatever the read failed with other than the file being absent, which is no answer to a test about a refused write
 */
async function textOfAFile(path: string,): Promise<TextOfAFile> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    /**
     The code the operating system answered with.
     */
    const { code, } = error as NodeJS.ErrnoException;
    // A file that is not there is exactly what a test about a refused command asks about; any other failure is not this answer.
    if (code !== 'ENOENT') {
      throw error;
    }
    return { absent: true, };
  }
}

/**
 Installs the stand-in as the `pi` a run starts, in a folder of the test's own.

 @param folder - the folder the launcher is written into
 */
async function installStandIn(folder: string,): Promise<void> {
  /**
   The launcher, which runs this process's own Node on the stand-in.
   */
  const launcher = join(
    folder,
    'pi',
  );
  await writeFile(
    launcher,
    `#!/usr/bin/env bash\nexec '${process.execPath}' '${STAND_IN}' "$@"\n`,
  );
  await chmod(
    launcher,
    0o700,
  );
}

/**
 Runs the driver once, in a folder of the throwaway repository, whose stand-in makes one `bash` call.

 @param repository - the throwaway repository

 @param workingFolder - the folder the run works in: its worktree, or the main checkout for a run with none

 @param command - the shell command the call runs

 @returns what the run ended with, its summary and its feed

 @example
 ```ts
 const run = await runOneCommand({ repository, workingFolder: repository.worktree, command: 'cat a.ts' });
 ```
 */
async function runOneCommand({
  repository,
  workingFolder,
  command,
}: {
  readonly repository: ThrowawayRepository;
  readonly workingFolder: string;
  readonly command: string;
},): Promise<FinishedRun> {
  /**
   This run's own folder, which holds the feed and the summary.
   */
  const runFolder = join(
    repository.home,
    'runs',
    'a-1',
  );
  /**
   The prompt the run is given, which no test leaves empty.
   */
  const promptFile = join(
    repository.home,
    'prompt.md',
  );
  await writeFile(
    promptFile,
    'read the file on main and write it where the brief says',
  );
  /**
   The folder holding the stand-in this run starts as `pi`.
   */
  const standInFolder = join(
    repository.home,
    'stand-in',
  );
  await mkdir(
    standInFolder,
    { recursive: true, },
  );
  await installStandIn(standInFolder,);
  /**
   What the driver printed on its standard error, which a run that refused a call still says any problem on.
   */
  const standardError = await driverStandardError({
    driverArguments: [
      DRIVER,
      `--run-folder=${runFolder}`,
      `--working-folder=${workingFolder}`,
      `--prompt-file=${promptFile}`,
      '--provider=stand-in',
      '--model=stand-in-model',
      `--wall-seconds=${String(RUN_WALL_SECONDS,)}`,
      `--idle-seconds=${String(IDLE_SECONDS,)}`,
      `--turn-cap=${String(TURN_CAP,)}`,
    ],
    repository,
    standInFolder,
    command,
  },);
  return {
    status: 0,
    standardError,
    summary: JSON.parse(await readFile(
      join(
        runFolder,
        'summary.json',
      ),
      'utf8',
    ),) as RunSummary,
    feed: (await readFile(
      join(
        runFolder,
        'feed.jsonl',
      ),
      'utf8',
    )).split('\n',)
      .filter(function isALine(line,) {
        return line !== '';
      },)
      .map(function readOneLine(line,) {
        return JSON.parse(line,) as Record<string, unknown>;
      },),
  };
}

/**
 Runs the driver as a child process and reads what it printed, failing with those words when it ended non-zero.

 @param request - the driver's words, and what the stand-in is told

 @returns what the driver printed on its standard error

 @throws Error naming the standard error when the driver ended non-zero, which no run of these tests may
 */
async function driverStandardError({
  driverArguments,
  repository,
  standInFolder,
  command,
}: {
  readonly driverArguments: readonly string[];
  readonly repository: ThrowawayRepository;
  readonly standInFolder: string;
  readonly command: string;
},): Promise<string> {
  try {
    /**
     What the driver answered.
     */
    const ended = await execFileAsync(process.execPath, [...driverArguments,], {
      env: {
        PATH: [
          standInFolder,
          dirname(process.execPath,),
          '/usr/bin',
        ].join(delimiter,),
        HOME: repository.home,
        // A driver posts a notification about a call it holds open too long: this one has no bus to post it on.
        DBUS_SESSION_BUS_ADDRESS: NO_BUS,
        STAND_IN_PI_SCENARIO: RUNS_A_SHELL_COMMAND_SCENARIO,
        STAND_IN_PI_BASH_COMMAND: command,
        // The process table is not this machine's: a run reads the folder a test names, which holds nothing.
        PI_RUNS_PROCESS_FOLDER: repository.processFolder,
      },
      encoding: 'utf8',
      timeout: (RUN_WALL_SECONDS + TEST_TEARDOWN_ALLOWANCE_SECONDS) * MILLISECONDS_PER_SECOND,
      killSignal: 'SIGKILL',
    },);
    return ended.stderr;
  }
  catch (error) {
    /**
     The standard error the value the call failed with carries, when it carries one.
     */
    const { stderr, } = error as { readonly stderr?: unknown };
    throw new Error(
      `the run's driver ended non-zero, which no run of these tests may: ${((typeof stderr) === 'string') ? stderr : ''}`,
      { cause: error, },
    );
  }
}

/**
 Reads the text a file holds, which a test's own run always left there.

 @param path - the file

 @returns its text

 @throws Error when nothing is there
 */
async function textThatIsThere(path: string,): Promise<string> {
  /**
   What the file holds.
   */
  const held = await textOfAFile(path,);
  if ('absent' in held) {
    throw new Error(`no file is at ${path}, which this test's run wrote`,);
  }
  return held.text;
}

/**
 Reads the one `bash` call's end off a run's feed.

 @param feed - the run's feed lines

 @returns the line, which a test's own run always wrote

 @throws Error when the run wrote no such line, which is a run that took no call at all
 */
function theCallEnd(feed: readonly Record<string, unknown>[],): Record<string, unknown> {
  /**
   The line Pi's bash tool's end is kept as.
   */
  const line = feed.find(function isTheCallEnd(one,) {
    return (one.kind === 'tool_end') && (one.tool === 'bash');
  },);
  if (line === undefined) {
    throw new Error(`the run's feed holds no bash tool end: ${feed.map(function asText(one,) {
      return String(one.kind,);
    },)
      .join(', ',)}`,);
  }
  return line;
}

await describe({
  name: '',
  children: [
    describe({
      name: 'a run started in a worktree',
      children: [
        it({
          name: 'refuses a redirect that names the main checkout, and the file keeps what it held',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             The main checkout's copy of the file, which the run may not change.
             */
            const mainCopy = join(
              repository.repository,
              'package',
              A_FILE_NAME,
            );
            /**
             What the run ended with.
             */
            const run = await runOneCommand({
              repository,
              workingFolder: repository.worktree,
              command: `printf '${WRITTEN_TEXT}' > '${mainCopy}'`,
            },);
            /**
             The line the feed keeps of the call's end, which is where Pi's refusal reaches a reader.
             */
            const ended = theCallEnd(run.feed,);

            expect(await textThatIsThere(mainCopy,),).toBe(MAIN_CHECKOUT_TEXT,);
            expect(run.status,).toBe(0,);
            expect(run.summary.endReason,).toBe('idle',);
            expect(ended.isError,).toBe(true,);
            expect(String(ended.result,),).toContain('may not change the main checkout',);
            expect(String(ended.result,),).toContain(mainCopy,);
          },
        }),
        it({
          name: 'refuses a cp whose destination is a path of the main checkout',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             The main checkout's copy of the file, which the run may not change.
             */
            const mainCopy = join(
              repository.repository,
              'package',
              A_FILE_NAME,
            );
            /**
             The worktree's copy, which the command reads.
             */
            const worktreeCopy = join(
              repository.worktree,
              'package',
              A_FILE_NAME,
            );
            /**
             What the run ended with.
             */
            const run = await runOneCommand({
              repository,
              workingFolder: repository.worktree,
              command: `cp '${worktreeCopy}' '${mainCopy}'`,
            },);

            expect(await textThatIsThere(mainCopy,),).toBe(MAIN_CHECKOUT_TEXT,);
            expect(await textThatIsThere(worktreeCopy,),).toBe(WORKTREE_TEXT,);
            expect(theCallEnd(run.feed,).isError,).toBe(true,);
            expect(String(theCallEnd(run.feed,).result,),).toContain(mainCopy,);
          },
        }),
        it({
          name: 'refuses a command that changes into the main checkout and writes there',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             The file the command writes after the change into the main checkout.
             */
            const written = join(
              repository.repository,
              FILE_WRITTEN_BY_A_CHANGE,
            );
            /**
             What the run ended with.
             */
            const run = await runOneCommand({
              repository,
              workingFolder: repository.worktree,
              command: `cd '${repository.repository}' && printf '${WRITTEN_TEXT}' > '${FILE_WRITTEN_BY_A_CHANGE}'`,
            },);

            expect(await textOfAFile(written,),).toEqual({ absent: true, },);
            expect(theCallEnd(run.feed,).isError,).toBe(true,);
            expect(String(theCallEnd(run.feed,).result,),).toContain(FILE_WRITTEN_BY_A_CHANGE,);
          },
        }),
        it({
          name: 'allows a command that reads the main checkout',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             The main checkout's copy of the file, which the command reads.
             */
            const mainCopy = join(
              repository.repository,
              'package',
              A_FILE_NAME,
            );
            /**
             What the run ended with.
             */
            const run = await runOneCommand({
              repository,
              workingFolder: repository.worktree,
              command: `cat '${mainCopy}'`,
            },);

            expect(await textThatIsThere(mainCopy,),).toBe(MAIN_CHECKOUT_TEXT,);
            expect(theCallEnd(run.feed,).isError,).toBe(false,);
            expect(String(theCallEnd(run.feed,).result,),).toContain(MAIN_CHECKOUT_TEXT.trim(),);
          },
        }),
        it({
          name: "allows a redirect into the worktree's copy of the same path",
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             The worktree's copy of the file, which is the run's to change.
             */
            const worktreeCopy = join(
              repository.worktree,
              'package',
              A_FILE_NAME,
            );
            /**
             What the run ended with.
             */
            const run = await runOneCommand({
              repository,
              workingFolder: repository.worktree,
              command: `printf '${WRITTEN_TEXT}' > '${worktreeCopy}'`,
            },);

            expect(await textThatIsThere(worktreeCopy,),).toBe(WRITTEN_TEXT,);
            expect(theCallEnd(run.feed,).isError,).toBe(false,);
          },
        }),
      ],
    }),
    describe({
      name: 'a run started in the main checkout itself',
      children: [
        it({
          name: 'refuses nothing, as a session of a person that is no run in a worktree',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             The main checkout's file, which a run started there may change as any session may.
             */
            const mainCopy = join(
              repository.repository,
              'package',
              A_FILE_NAME,
            );
            /**
             What the run ended with.
             */
            const run = await runOneCommand({
              repository,
              workingFolder: repository.repository,
              command: `printf '${WRITTEN_TEXT}' > '${mainCopy}'`,
            },);

            expect(await textThatIsThere(mainCopy,),).toBe(WRITTEN_TEXT,);
            expect(theCallEnd(run.feed,).isError,).toBe(false,);
          },
        }),
      ],
    }),
  ],
},);
