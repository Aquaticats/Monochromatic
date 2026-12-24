/**
 Running one promptless, bounded host Git query and reading its answer.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

//region Constants

/**
 Longest one host Git query may take before the run treats it as unanswered.
 */
export const GIT_QUERY_TIMEOUT_MS = 60_000;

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
};

//endregion Shape

//region Query

/**
 Runs one promptless Git query in a checkout and answers its status and stdout.

 @param root - checkout the query runs in

 @param args - Git words after `-C <root>`

 @param input - text written to the command's standard input, or omitted for
 an input already at its end

 @returns the command's status and standard output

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
}: {
  readonly root: string;
  readonly args: readonly string[];
  readonly input?: string;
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
        child.kill('SIGKILL',);
      },
      GIT_QUERY_TIMEOUT_MS,
    );
    child.once(
      'close',
      function onClose(code: unknown,): void {
        timer[Symbol.dispose]();
        resolve({
          status: ((typeof code) === 'number') ? code : 1,
          stdout: Buffer.concat(chunks,)
            .toString('utf8',),
        },);
      },
    );
  },);
}

//endregion Query
