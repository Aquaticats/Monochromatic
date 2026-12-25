/**
 Running one promptless, bounded host Git query and reading its answer.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { excerptOfCommandOutput, } from '../command-output-excerpt.ts';

//region Constants

/**
 Longest one host Git query may take before the run treats it as unanswered.
 */
export const GIT_QUERY_TIMEOUT_MS = 60_000;

/**
 Longest `git status` may take before the run treats it as never ending.

 A status looks at every file of the worktree, so its time follows the worktree
 and the disk. On 2026-12-25 it passed 60 s right after a merge, on a disk that
 work waited for more than half of the time, and the whole run was refused; a
 few minutes later it took 4 to 5 s. A slow disk is to cost time and not the
 run, so this is a last resort, as long as the one an `aws` call gets.
 */
export const GIT_STATUS_TIMEOUT_MS = 1_800_000;

/**
 Milliseconds in a second, for the words a person reads.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region Shape

/**
 What one host Git query answered.
 */
export type GitAnswer = {
  /**
   Exit status the child reported, or 1 when a signal ended it.
   */
  readonly status: number;
  /**
   Standard output the child printed.
   */
  readonly stdout: string;

  /**
   Standard error the child printed.
   */
  readonly stderr: string;

  /**
   Limit the query passed, absent when Git ended by itself.
   */
  readonly endedAfterMs?: number;
};

//endregion Shape

//region Words

/**
 Why a query gave no answer, in words for a message.

 @param answer - what the failed query answered

 @returns that the limit passed, or the exit status with what Git said

 @example
 ```ts
 gitFailureWordsOf({ status: 128, stderr: 'fatal: not a git repository', stdout: '', },);
 // 'Git exited 128: fatal: not a git repository'
 ```
 */
export function gitFailureWordsOf(answer: GitAnswer,): string {
  if (answer.endedAfterMs !== undefined)
    return `Git had not answered after ${String(answer.endedAfterMs / MILLISECONDS_PER_SECOND,)} seconds and was ended`;
  /**
   What Git wrote to standard error.
   */
  const said = answer.stderr
    .trim();
  return `Git exited ${String(answer.status,)}${(said === '') ? ' and said nothing' : `: ${excerptOfCommandOutput(said,)}`}`;
}

//endregion Words

//region Query

/**
 Runs one promptless Git query in a checkout and answers its status and stdout.

 @param root - checkout the query runs in

 @param args - Git words after `-C <root>`

 @param input - text written to the command's standard input, or omitted for
 an input already at its end

 @param longestMs - longest the query may take; {@link GIT_QUERY_TIMEOUT_MS} unless named

 @returns the command's status and both its streams

 @throws Error when no `git` can be started

 @example
 ```ts
 await gitQueryOf({ root: '/work', args: ['rev-parse', 'HEAD'] });
 ```
 */
export function gitQueryOf({
  root,
  args,
  input,
  longestMs = GIT_QUERY_TIMEOUT_MS,
}: {
  readonly root: string;
  readonly args: readonly string[];
  readonly input?: string;
  readonly longestMs?: number;
},): Promise<GitAnswer> {
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  return new Promise(function answerWhenClosed(
    resolve,
    reject,
  ) {
    /**
     Child process running Git.
     */
    const child = startProcess(
      'git',
      [
        '-C',
        root,
        ...args,
      ],
      {
        env: {
          ...process.env,
          GIT_ASKPASS: '',
          GIT_CONFIG_NOSYSTEM: '1',
          GIT_TERMINAL_PROMPT: '0',
        },
        stdio: [
          (input === undefined) ? 'ignore' : 'pipe',
          'pipe',
          'pipe',
        ],
      },
    );
    // A program that cannot start reports it as an error, which would end the whole process unheard.
    child.once(
      'error',
      reject,
    );
    /**
     The child's streams, which exist because both were piped.
     */
    const {
      stderr,
      stdin,
      stdout,
    } = child;
    if ((input !== undefined) && (stdin !== null))
      stdin.end(input,);
    /**
     Standard output collected from the child.
     */
    const chunks: Buffer[] = [];
    if (stdout !== null)
      stdout.on(
        'data',
        function collect(chunk: Buffer,): void {
          chunks.push(chunk,);
        },
      );
    /**
     Standard error collected from the child: a pipe nobody reads fills up and
     holds Git still until its limit.
     */
    const errorChunks: Buffer[] = [];
    if (stderr !== null)
      stderr.on(
        'data',
        function collectError(chunk: Buffer,): void {
          errorChunks.push(chunk,);
        },
      );
    /**
     Whether the limit ended the child.
     */
    const limit = { passed: false, };
    /**
     Timer that kills a query that never answers, cleared when the child closes.
     */
    const timer: Disposable = {
      [Symbol.dispose](): void {
        clearTimeout(timeout,);
      },
    };
    /**
     Timeout handle the timer clears.
     */
    const timeout = setTimeout(
      function stopStuckQuery(): void {
        limit.passed = true;
        child.kill('SIGKILL',);
      },
      longestMs,
    );
    child.once(
      'close',
      function onClose(code: unknown,): void {
        timer[Symbol.dispose]();
        resolve({
          ...(limit.passed ? { endedAfterMs: longestMs, } : {}),
          status: ((typeof code) === 'number') ? code : 1,
          stderr: Buffer.concat(errorChunks,)
            .toString('utf8',),
          stdout: Buffer.concat(chunks,)
            .toString('utf8',),
        },);
      },
    );
  },);
}

//endregion Query
