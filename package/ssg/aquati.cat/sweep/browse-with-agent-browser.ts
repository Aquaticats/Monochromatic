/**
 Runs `agent-browser` commands and reads their answers, one command at a time.

 The browser client is a program this file starts, waits for, and ends at a deadline, and whose
 `--json` answer it hands back as text; nothing here decides what an answer means
 (`read-an-agent-browser-answer.ts` does that).

 @module
 */

import { spawn } from 'node:child_process';

/**
 How long one `agent-browser` command may take before the driver ends it.

 Measured 2026-12-03: one load with the probe took 204 to 285 ms across the survey's 120 pages
 (`page-measurements-width-320-scheme-light.jsonl`, its `ms` field), and launching a browser
 session is the slowest call at a few seconds, so a call that reaches ninety seconds is stuck
 rather than slow.
 */
export const DEFAULT_COMMAND_TIMEOUT_MILLISECONDS = 90_000;

/**
 How many characters of a failure's own message a record keeps.
 */
const FAILURE_TEXT_LIMIT = 300;

/**
 Tells a broken pipe apart from other errors writing a command's standard input.

 A broken pipe means the process ended before it read its input, which its own exit status and output already report,
 so it is no failure of the write; publish run 47505051987 lost a whole sweep to one that nothing listened for.

 @param writeFailure - What writing the standard input raised.

 @returns Whether the error is EPIPE.

 @example
 ```ts
 isBrokenPipe({ code: 'EPIPE' }); // true
 ```
 */
function isBrokenPipe(writeFailure: unknown,): boolean {
  if ((typeof writeFailure) !== 'object') return false;
  if (writeFailure === null) return false;
  if (!('code' in writeFailure)) return false;
  return writeFailure.code === 'EPIPE';
}

/**
 What one `agent-browser` call answered.

 @internal
 */
export type BrowserCommandResult = {
  /**
   Process exit status, or -1 when the process ended without one.
   */
  readonly exitCode: number;
  /**
   Everything the command wrote to standard output.
   */
  readonly stdout: string;
  /**
   Everything the command wrote to standard error.
   */
  readonly stderr: string;
  /**
   Whether the command was killed at its deadline.
   */
  readonly endedAtDeadline: boolean;
};

/**
 What one command is asked to do.

 @internal
 */
export type BrowserCommand = {
  /**
   The browser session the command drives.
   */
  readonly sessionName: string;
  /**
   The command and its arguments, after the session and `--json`.
   */
  readonly words: readonly string[];
  /**
   What the command reads on standard input, which carries a script for `eval`.
   */
  readonly standardInput: string;
  /**
   How long the command may take.
   */
  readonly timeoutMilliseconds: number;
};

/**
 Runs one `agent-browser` command to completion, or ends it at its deadline.

 @param command - Session, words, standard input and deadline.

 @returns Status and both output streams.

 @example
 ```ts
 const answer = await runBrowserCommand({
   sessionName: 'aquati-cat-sweep',
   words: ['open', 'http://127.0.0.1:4477/en'],
   standardInput: '',
   timeoutMilliseconds: DEFAULT_COMMAND_TIMEOUT_MILLISECONDS,
 });
 ```
 */
export async function runBrowserCommand(command: BrowserCommand,): Promise<BrowserCommandResult> {
  /**
   The browser client process.
   */
  const child = spawn(
    'agent-browser',
    [
      '--session',
      command.sessionName,
      '--json',
      ...command.words,
    ],
    { stdio: [
      'pipe',
      'pipe',
      'pipe',
    ], },
  );
  /**
   The process's standard output, which carries the JSON answer.
   */
  const childOutput = child.stdout;
  /**
   The process's standard error, which carries its warnings.
   */
  const childError = child.stderr;
  /**
   The process's standard input, which carries a script for `eval`.
   */
  const childInput = child.stdin;
  if ((childOutput === null) || (childError === null)
    || (childInput === null)) {
    throw new Error('agent-browser was started without its three streams',);
  }
  childOutput.setEncoding('utf8',);
  childError.setEncoding('utf8',);

  /**
   Standard output as it arrives.
   */
  const collectedOutput: string[] = [];
  /**
   Standard error as it arrives.
   */
  const collectedError: string[] = [];
  childOutput.on(
    'data',
    function collectStandardOutput(chunk: string,): void {
      collectedOutput.push(chunk,);
    },
  );
  childError.on(
    'data',
    function collectStandardError(chunk: string,): void {
      collectedError.push(chunk,);
    },
  );

  /**
   The process's exit status, which the answer is judged by, settled once the process ends.
   */
  const closed = Promise.withResolvers<number>();
  child.once(
    'close',
    function settle(exitCode,) {
      closed.resolve(exitCode ?? (-1),);
    },
  );
  /**
   Errors writing the standard input raised, kept until the process ends: a broken pipe is the process's own early end,
   and anything else is thrown then.
   */
  const inputErrors: unknown[] = [];
  childInput.on(
    'error',
    function keepInputError(writeFailure: unknown,): void {
      inputErrors.push(writeFailure,);
    },
  );
  /**
   The command's deadline, which ends the process when it passes.
   */
  const deadline = AbortSignal.timeout(command.timeoutMilliseconds,);
  deadline.addEventListener(
    'abort',
    function endTheChild(): void {
      child.kill('SIGKILL',);
    },
    { once: true, },
  );
  if (command.standardInput === '') childInput.end();
  else childInput.end(command.standardInput,);
  /**
   The process's exit status, read once it has ended.
   */
  const exitCode = await closed.promise;
  /**
   An error writing the standard input that is not the process's own early end.
   */
  const failureIndex = inputErrors.findIndex(function isNotBrokenPipe(writeFailure,) {
    return !isBrokenPipe(writeFailure,);
  },);
  if (failureIndex !== (-1)) {
    throw new Error(
      'writing the standard input of agent-browser failed',
      { cause: inputErrors[failureIndex], },
    );
  }
  return {
    exitCode,
    stdout: collectedOutput.join('',),
    stderr: collectedError.join('',),
    endedAtDeadline: deadline.aborted,
  };
}

/**
 Closes the browser session the arms drove, so a sweep leaves no browser behind.

 @param sessionName - The browser session to close.
 
 @param commandTimeoutMilliseconds - How long the close may take.

 @example
 ```ts
 await closeBrowserSession({ sessionName: 'aquati-cat-sweep', commandTimeoutMilliseconds: 90_000 });
 ```
 */
export async function closeBrowserSession({
  sessionName,
  commandTimeoutMilliseconds
}: {
  readonly sessionName: string;
  readonly commandTimeoutMilliseconds: number;
}): Promise<void> {
  /**
   The close's answer, whose status says whether a browser was left.
   */
  const result = await runBrowserCommand({
    sessionName,
    words: ['close',],
    standardInput: '',
    timeoutMilliseconds: commandTimeoutMilliseconds,
  },);
  if (result.exitCode === 0) return;
  process.stderr
    .write(
    `the browser session could not be closed: ${result.stderr
      .trim()
      .slice(
        0,
        FAILURE_TEXT_LIMIT,
      )}\n`,
    );
}
