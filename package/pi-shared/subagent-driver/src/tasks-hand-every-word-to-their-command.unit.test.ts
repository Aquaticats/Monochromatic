/**
 Every task of this package hands every word it was given to its command, and a command answers `--help` with its usage line and a
 zero status.

 On 2026-11-11 `mise run //package/pi-shared/subagent-driver:start-reviews-of-finished-branches -- --help` printed a syntax error
 instead of help: mise appends a word its task's `usage` spec does not claim to the task's script text, `--help` is mise's own flag,
 and the task was a `node -e` script, so the word landed in the program. The same append, on a task that runs its command as a
 plain command line, hands the word to the command as an argument.

 Each test here runs a real `mise task`, which is the layer that was broken, so the words, the task body and the command are all
 the ones a coordinator runs.

 @module
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Every task of this package that runs one of its commands, named as `mise run` names it.
 */
const TASKS_RUNNING_A_COMMAND: readonly string[] = [
  'start-pi-run-in-a-worktree',
  'start-pi-run-when-a-pool-has-room',
  'retry-pi-run-start-until-a-pool-has-room',
  'start-pi-runs-from-a-batch-list',
  'save-the-final-message-of-a-review-that-wrote-no-review-file',
  'list-processes-whose-command-line-holds-text',
  'list-running-units-whose-worktree-is-gone',
  'print-the-final-report-of-the-newest-run-of-each-agent',
  'list-launchers-whose-unit-has-ended',
  'remove-finished-worktrees',
  'start-a-batch-in-its-own-unit',
  'write-a-brief-for-a-review',
  'start-reviews-of-finished-branches',
  'write-a-fix-brief-for-each-review',
  'print-the-whole-final-message-of-a-run',
  'list-unmerged-branches-of-finished-rounds',
  'send-a-note-to-each-run-named',
  'list-the-notes-a-run-was-sent-and-whether-pi-took-each',
  'resume-every-round-a-provider-error-ended',
  'resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes',
  'start-each-waiting-brief-the-moment-a-place-frees',
  'land-a-finished-branch-onto-main-one-at-a-time',
];

/**
 The package folder, which holds the `mise.toml` whose tasks these are and is where `mise run` is started.
 */
const PACKAGE_FOLDER = dirname(new URL(import.meta.url,).pathname,);

/**
 Seconds one task may take. Each of these commands answers help before it reads an option, so what it costs is mise reading its
 configuration and one Node start; the bound only keeps a task that hangs from holding the test.
 */
const TASK_SECONDS = 120;

/**
 A temporary folder a task test may write in, removed when the test ends.
 */
type TemporaryFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes one temporary folder for a task test.

 @returns the folder and its disposer

 @example
 ```ts
 await using folder = await makeTemporaryFolder();
 ```
 */
async function makeTemporaryFolder(): Promise<TemporaryFolder> {
  /**
   The folder's path.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-task-stdin-',),);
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
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Runs one `mise` task with text on standard input and answers what it printed.

 @param task - the task's name

 @param words - the task's arguments after `--`

 @param input - the text written to standard input

 @returns its status and both streams

 @throws Error when the task ended without a status or missed its bound

 @example
 ```ts
 const ended = await taskWithInput({ task: 'a-task', words: ['--check'], input: '{}', });
 ```
 */
async function taskWithInput({
  task,
  words,
  input,
}: {
  readonly task: string;
  readonly words: readonly string[];
  readonly input: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await new Promise(function run(resolve, reject,) {
    /**
     The `mise` child.
     */
    const child = spawn(
      'mise',
      [
        'run',
        task,
        '--',
        ...words,
      ],
      {
        cwd: PACKAGE_FOLDER,
        stdio: [
          'pipe',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     What standard output printed.
     */
    const stdout: string[] = [];
    /**
     What standard error printed.
     */
    const stderr: string[] = [];
    /**
     The bound that ends a task that never answers.
     */
    const timer = setTimeout(function stop() {
      child.kill('SIGKILL',);
      reject(new Error(`the mise task ${task} did not end within ${String(TASK_SECONDS,)} seconds`,),);
    }, TASK_SECONDS * 1_000,);
    child.stdout.on('data', function take(chunk: Buffer) {
      stdout.push(String(chunk,),);
    },);
    child.stderr.on('data', function take(chunk: Buffer) {
      stderr.push(String(chunk,),);
    },);
    child.on('error', function failed(error: Error) {
      clearTimeout(timer,);
      reject(error,);
    },);
    child.on('close', function ended(code,) {
      clearTimeout(timer,);
      resolve({
        status: ((typeof code) === 'number') ? code : 1,
        stdout: stdout.join('',),
        stderr: stderr.join('',),
      },);
    },);
    child.stdin.end(input,);
  },);
}

/**
 What asking a task for help answered.

 @param task - the task's name

 @returns its status and both streams

 @throws Error when `mise` could not be started at all, which names what to put on `PATH`

 @example
 ```ts
 const ended = await helpOfTask('start-pi-run-in-a-worktree');
 ```
 */
async function helpOfTask(task: string,): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string
}> {
  try {
    /**
     What the task answered.
     */
    const ended = await execFileAsync('mise', [
      'run',
      task,
      '--',
      '--help',
    ], {
      cwd: PACKAGE_FOLDER,
      encoding: 'utf8',
      timeout: TASK_SECONDS * 1_000,
      killSignal: 'SIGKILL',
    },);
    return {
      status: 0,
      stdout: ended.stdout,
      stderr: ended.stderr,
    };
  }
  catch (caught) {
    /**
     What a task that failed reported, read field by field because a failure carries the status it exited with.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly message?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    const status = ((typeof failure.code) === 'number') ? failure.code : (-1);
    // A task whose program was never found is the one failure the message explains, and it is worth saying so rather than
    // reporting a status with nothing behind it.
    if (status === (-1)) {
      throw new Error(
        `mise could not be run for ${task}: ${String(failure.message,)}`,
        { cause: caught, },
      );
    }
    return {
      status,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

await describe({
  name: 'a task of this package',
  children: [
    ...TASKS_RUNNING_A_COMMAND.map(function testOf(task,) {
      return it({
        name: `${task} hands --help to its command, which prints its usage line and exits zero`,
        fn: async () => {
          /**
           What the task answered.
           */
          const ended = await helpOfTask(task,);
          expect(ended.status,).toBe(0,);
          expect(ended.stdout,).toContain('Usage: ',);
          // A word that never reached the command would end as a syntax error in the task's own text, which is what this test
          // exists to catch; the message names the failure rather than leaving a bare status.
          expect(ended.stderr,).not.toContain('ERR_INVALID_TYPESCRIPT_SYNTAX',);
        },
      },);
    },),
    it({
      name: 'the landing task connects standard input to its command',
      fn: async () => {
        await using folder = await makeTemporaryFolder();
        /**
         What the task answered for settings that reach the command and then fail to find a branch.
         */
        const ended = await taskWithInput({
          task: 'land-a-finished-branch-onto-main-one-at-a-time',
          words: [
            `--checkout-folder=${folder.path}`,
            `--runs-folder=${folder.path}`,
            `--state-folder=${folder.path}`,
            `--lock-file=${join(folder.path, 'land.lock',)}`,
          ],
          input: JSON.stringify({
            find: 'no-branch-here',
            subject: 'a subject',
            body: 'a body',
          },),
        },);
        expect(ended.status,).toBe(1,);
        expect(ended.stderr,).not.toContain('settings file is not JSON',);
        expect(ended.stderr,).not.toContain('Unexpected end of JSON input',);
        expect(ended.stderr,).toContain('git for-each-ref did not answer',);
      },
    },),
  ],
},);
