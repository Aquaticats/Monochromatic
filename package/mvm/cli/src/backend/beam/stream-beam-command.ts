/**
 Runs one streamed `beam vm exec` for a `run-commit` guest phase, and, for a
 phase with an exclusive start claim, watches for output or that claim after a
 bounded wait and sends a phase that never started again.

 After a resend both connections keep streaming, so output of the first sending
 that arrives late still reaches the caller. The sending that holds the claim
 is the one whose exit status is used; a duplicate ends at the claim-taken
 status and is told apart through the claim file's token, so its status is
 never taken for the command's own. When the machine's answer is lost or its
 question reaches its own bound, no conclusion is drawn from that bound.

 @module
 */

/* oxlint-disable eslint/max-lines -- the one streaming state machine keeps its start watch and exit rules beside each other */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- the sending array is read while callbacks mutate it */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- the timer handle has no other absence sentinel in Node's API */
/* oxlint-disable eslint/no-shadow, eslint/init-declarations, eslint/prefer-const -- callbacks name the sending they inspect */
/* oxlint-disable eslint/no-await-in-loop, eslint/no-magic-numbers -- the one watch loop waits for one machine answer at a time */
/* oxlint-disable tsdoc/require-param -- inner helpers explain themselves in prose beside each step */
import {
  type ChildProcess,
  spawn as startProcess,
} from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import {
  commandPhaseWithClaimToken,
  RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS,
} from '../run-commit/command-start-claim.ts';
import { RUN_COMMIT_COMMAND_STATUS_PATH, } from '../run-commit/run-commit-command-status.ts';
import { posixQuotedWord, } from '../run-report/guest-metrics-shell.ts';
import { fullBeamNameOf, } from '../run-commit/commit-source.ts';
import { isBeamOutputTooLarge, } from './beam-exec-answer.ts';
import {
  BEAM_REMEDY,
  beamCommand,
} from './config.ts';
import { beamExec, } from './exec.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest one streaming `beam vm exec` may run before mvm stops it.
 */
const STREAM_EXEC_TIMEOUT_MS = 3_600_000;

/**
 Characters of streamed standard error kept to recognise Beam's refusal, which
 is about 120 bytes and arrives at the client's end; sixteen kibibytes holds it
 with room for the text around it.
 */
const STREAMED_STDERR_TAIL_CHARS = 16_384;

/**
 Milliseconds to wait after sending a guest phase for output or its start
 claim before asking the machine whether the claim exists.

 Five real Beam `run-commit` starts measured on 2026-12-28 from the host send
 to the first question confirming the claim took 3539, 4010, 4256, 4938 and
 5048 ms for the command mark, and 4226, 4262, 4648, 6057 and 7245 ms for the
 setup mark. Twenty seconds is about four times the slowest command start and
 under three times the slowest setup start.
 */
const COMMAND_START_WAIT_MS = 20_000;

/**
 Environment variable overriding {@link COMMAND_START_WAIT_MS} for tests whose
 stand-in decides the wait's outcome without a real machine.
 */
export const COMMAND_START_WAIT_ENV: string = 'MVM_BEAM_COMMAND_START_WAIT_MS';

/**
 Milliseconds one short question to the machine may take, for a start-claim
 question or a lost-answer status read.

 A short `beam vm exec` answers in seconds, while the stuck call of issue 7333
 waited twenty-one minutes; this bound is short enough that such a wait ends
 here and long enough for an ordinary answer.
 */
const MACHINE_QUESTION_TIMEOUT_MS = 15_000;

/**
 Environment variable overriding {@link MACHINE_QUESTION_TIMEOUT_MS} for tests
 that make one question hang without waiting the production bound.
 */
export const MACHINE_QUESTION_TIMEOUT_ENV: string = 'MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS';

/**
 How many short questions a silent sending gets before mvm refuses to guess.

 One bound reached is no answer: it proves neither a start nor its absence. A
 second question gives a transient slow answer its chance, and after that mvm
 refuses rather than send the phase again and risk running it twice.
 */
const START_QUESTION_ATTEMPTS = 2;

/**
 How many sendings one guest phase may take: the first and one sent again.
 */
const PHASE_SENDING_LIMIT = 2;

/**
 Sentinel saying the guest left no readable command status file.
 */
const NO_COMMAND_STATUS: unique symbol = Symbol('NO_COMMAND_STATUS: guest left no readable command status file',);

/**
 What a long-output run says when the machine left no status file to recover the
 command's exit status from.
 */
const BEAM_COMMAND_STATUS_LOST_MESSAGE =
  'the command at Beam printed output larger than Beam passes on, and the machine left no exit status file, so its exit status was lost; write its output to a file in the guest and bring that back with `--pull` of `mvm run-commit`';

//endregion Constants

//region Helpers

/**
 Reads a positive millisecond bound from an environment variable, keeping the
 default on unset, empty or unusable values.

 @param name - environment variable name

 @param fallback - default bound

 @returns the bound in milliseconds
 */
function millisecondsFromEnv({
  fallback,
  name,
}: {
  readonly fallback: number;
  readonly name: string;
},): number {
  /**
   Value parsed from the variable.
   */
  const parsed = Number(process.env[name] ?? '',);
  return (Number.isFinite(parsed,) && (parsed > 0)) ? parsed : fallback;
}

/**
 Converts one error from starting the beam command to the error mvm throws.

 @param error - the spawn refusal

 @param executable - configured beam command executable

 @returns the error to throw
 */
function beamStartError({
  error,
  executable,
}: {
  readonly error: unknown;
  readonly executable: string;
},): Error {
  if (isMissingExecutable(error,)) {
    return new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy: BEAM_REMEDY,
    },);
  }
  if (Error.isError(error,))
    return error;
  return new Error(`the beam command could not be started: ${caughtValueText(error,)}`,);
}

/**
 One short question to the machine, or the reason no answer came.

 @param deadlineMs - this question's own bound

 @param name - machine name without mvm's prefix

 @param words - guest question words

 @returns the guest answer or the reason no answer arrived
 */
async function askMachine({
  deadlineMs,
  name,
  words,
}: {
  readonly deadlineMs: number;
  readonly name: string;
  readonly words: readonly string[];
},): Promise<
  | {
    readonly kind: 'answered';
    readonly result: Awaited<ReturnType<typeof beamExec>>
  }
    | {
      readonly detail: string;
      readonly kind: 'no-answer'
    }
  > {
  try {
    return {
      kind: 'answered',
      result: await beamExec({
        deadlineMs,
        name,
        words,
      },),
    };
  }
  catch (error: unknown) {
    if (error instanceof ExecutableNotFoundError)
      throw error;
    return {
      detail: caughtValueText(error,),
      kind: 'no-answer',
    };
  }
}

/**
 Reads the token written in a claim file, or says the file is absent or no
 answer arrived within the question's bound.

 @param deadlineMs - this question's own bound

 @param name - machine name without mvm's prefix

 @param path - guest claim file path

 @returns the claimed token, absence, or no answer
 */
async function claimTokenOf({
  deadlineMs,
  name,
  path,
}: {
  readonly deadlineMs: number;
  readonly name: string;
  readonly path: string;
},): Promise<
  | { readonly kind: 'absent'; }
    | {
      readonly detail: string;
      readonly kind: 'no-answer'
    }
    | {
      readonly kind: 'token';
      readonly token: string
    }
  > {
  /**
   Answer to the short question reading the claim file.
   */
  const answer = await askMachine({
    deadlineMs,
    name,
    words: [`cat -- ${posixQuotedWord(path,)}`,],
  },);
  if (answer.kind === 'no-answer')
    return answer;
  if (answer.result
    .exitCode
    === 0) {
    return {
      kind: 'token',
      token: answer.result
        .stdout
        .trim(),
    };
  }
  if (answer.result
    .exitCode
    === 1)
    return { kind: 'absent', };
  return {
    detail: `cat exited ${String(answer.result
      .exitCode,)}`,
    kind: 'no-answer',
  };
}

/**
 Reads the exit status the command phase left in the guest with one short exec,
 or answers {@link NO_COMMAND_STATUS} when the file is absent, not a status, or
 the short question got no answer within its bound.

 @param name - machine name without mvm's prefix

 @param questionTimeoutMs - bound of the short exec

 @returns the guest command's exit status, or the no-status sentinel
 */
async function streamedCommandStatusOnBeam({
  name,
  questionTimeoutMs,
}: {
  readonly name: string;
  readonly questionTimeoutMs: number;
},): Promise<number | typeof NO_COMMAND_STATUS> {
  /**
   What the short exec answered.
   */
  const answer = await askMachine({
    deadlineMs: questionTimeoutMs,
    name,
    words: [`cat -- '${RUN_COMMIT_COMMAND_STATUS_PATH}'`,],
  },);
  if (answer.kind === 'no-answer')
    return NO_COMMAND_STATUS;
  if (answer.result
    .exitCode
    !== 0)
    return NO_COMMAND_STATUS;
  /**
   Status text the guest file holds, trimmed of its line ending.
   */
  const text = answer.result
    .stdout
    .trim();
  if (text === '')
    return NO_COMMAND_STATUS;
  /**
   Numeric status read from the file.
   */
  const status = Number(text,);
  /**
   Whether the parsed number is a whole status.
   */
  const isInteger = Number.isInteger(status,);
  /**
   Whether the parsed number fits one exit status.
   */
  const inRange = (status >= 0) && (status <= 255);
  /**
   Whether the text held only that status's digits, with no sign or decimal.
   */
  const sameDigits = String(status,) === text;
  if (
    (!isInteger)
      || (!inRange)
      || (!sameDigits)
  )
    return NO_COMMAND_STATUS;
  return status;
}

/**
 Words for one sending, with its claim token exported before the phase script.

 @param sendingNumber - zero-based index of this sending

 @param words - phase words the port built

 @returns words whose script carries the sending's token
 */
function sendingWordsOf({
  sendingNumber,
  startClaimPath,
  words,
}: {
  readonly sendingNumber: number;
  readonly startClaimPath?: string;
  readonly words: readonly string[];
},): readonly string[] {
  if (startClaimPath === undefined)
    return words;
  /**
   First three words of a POSIX `sh -c <script>` invocation.
   */
  const [shell, option, script, ...rest] = words;
  if ((shell === undefined) || (option !== '-c')
    || (script === undefined))
    return words;
  if (!((shell === 'sh') || shell.endsWith('/sh',)))
    return words;
  return [
    shell,
    '-c',
    commandPhaseWithClaimToken({
      script,
      token: `sending-${String(sendingNumber,)}`,
    },),
    ...rest,
  ];
}

//endregion Helpers

//region Streaming exec

/**
 Runs one command line inside a running Beam machine, streaming both of its
 output streams unchanged as they arrive.

 For a guest phase with an exclusive start claim, an mvm that sees neither
 output nor the claim after a short bound asks the machine whether the claim
 exists, sends the phase once more when the answer is that it does not, and
 refuses with the reason when the last sending does not start either. A phase
 that started is left alone however long it is silent.

 When Beam's client refuses an answer larger than its message ceiling, the
 command's status is read with one short exec from the file the shared command
 script leaves in the guest; without that file the refusal says what was lost
 and how to avoid it.

 @param name - machine name without mvm's prefix

 @param startClaimPath - guest file the phase claims exclusively, omitted when the phase has no claim to watch

 @param signal - abort signal that stops the command when the run is interrupted

 @param words - guest command words

 @returns the guest command's exit code

 @throws Error when Beam refused the output and the guest left no exit status file, or when the phase did not start

 @throws {@link ExecutableNotFoundError} when the configured `beam` command cannot be started

 @example
 ```ts
 const exitCode = await streamBeamCommand({ name: 'dev-01', words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamBeamCommand({
  name,
  signal,
  startClaimPath,
  words,
}: {
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly startClaimPath?: string;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: streamBeamCommand.name,
    l,
  },);
  /**
   Beam command executable and any leading arguments.
   */
  const [executable, ...leading] = beamCommand();
  if (executable === undefined)
    throw new Error('beamCommand answered no executable',);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = fullBeamNameOf(name,);
  /**
   How long a silent sending waits before mvm asks whether it started.
   */
  const startWaitMs = millisecondsFromEnv({
    fallback: COMMAND_START_WAIT_MS,
    name: COMMAND_START_WAIT_ENV,
  },);
  /**
   Bound of one short question to the machine.
   */
  const questionTimeoutMs = millisecondsFromEnv({
    fallback: MACHINE_QUESTION_TIMEOUT_MS,
    name: MACHINE_QUESTION_TIMEOUT_ENV,
  },);
  /**
   One sending of the phase and what it has told the watch so far.
   */
  type Sending = {
    readonly child: ChildProcess;
    code?: number;
    exited: boolean;
    readonly token: string;
  };
  /**
   Sendings begun so far, oldest first.
   */
  const sendings: Sending[] = [];
  /**
   Waiters sleeping for any change or for their own bound.
   */
  const waiters = new Set<(outcome: 'changed' | 'elapsed',) => void>();
  /**
   Whether this call has its answer or failure already.
   */
  const settled = { done: false, };
  /**
   The call's final answer.
   */
  const result = Promise.withResolvers<number>();
  /**
   Last characters of the streamed standard error, kept to recognise Beam's
   output-too-large refusal after the client ends.
   */
  let stderrTail = '';
  /**
   Whether any sending printed output.
   */
  let sawOutput = false;
  /**
   Whether the phase is known to have started, by output or the claim.
   */
  let started = false;
  /**
   Number of sendings begun so far.
   */
  let sendingCount = 0;
  /**
   Wakes every wait for a change.
   */
  function wakeWaiters(): void {
    // The set's entries remove themselves while they run, so the loop iterates a snapshot.
    // oxlint-disable-next-line no-restricted-syntax/no-useless-spread -- the set shrinks while each waiter runs
    for (const finish of [...waiters,])
      finish('changed',);
  }
  /**
   Waits for any change or for the given bound.

   @param milliseconds - bound of this wait

   @returns which ended the wait
   */
  function waitForChange(milliseconds: number,): Promise<'changed' | 'elapsed'> {
    if (settled.done)
      return Promise.resolve('changed',);
    /**
     Promise of this wait.
     */
    const waiting = Promise.withResolvers<'changed' | 'elapsed'>();
    /**
     Timer ending the wait at its bound.
     */
    let timer: NodeJS.Timeout | undefined;
    /**
     Ends this wait once and clears its timer.
     */
    function finish(outcome: 'changed' | 'elapsed',): void {
      if (!waiters.delete(finish,))
        return;
      if (timer !== undefined)
        clearTimeout(timer,);
      waiting.resolve(outcome,);
    }
    timer = setTimeout(
      function boundReached(): void {
        finish('elapsed',);
      },
      milliseconds,
    );
    waiters.add(finish,);
    return waiting.promise;
  }
  /**
   Kills a sending that has not exited yet.
   */
  function stopSending(sending: Sending,): void {
    if (sending.exited)
      return;
    sending.child
      .kill('SIGKILL',);
  }
  /**
   Resolves this call with one exit status and stops the other sendings.
   */
  function resolveResult(code: number,): void {
    if (settled.done)
      return;
    settled.done = true;
    wakeWaiters();
    for (const sending of sendings)
      stopSending(sending,);
    result.resolve(code,);
  }
  /**
   Rejects this call with one error and stops every sending.
   */
  function failResult(error: unknown,): void {
    if (settled.done)
      return;
    settled.done = true;
    wakeWaiters();
    for (const sending of sendings)
      stopSending(sending,);
    result.reject(error,);
  }
  /**
   Forwards one stream and notes whether any output arrived.

   @param stream - child's readable stream

   @param target - process stream to write it to

   @param keepTail - whether this stream is standard error whose tail is kept
   */
  function forwardStream({
    keepTail,
    stream,
    target,
  }: {
    readonly keepTail: boolean;
    readonly stream: ChildProcess['stdout'];
    readonly target: NodeJS.WriteStream;
  },): void {
    if (stream === null)
      return;
    stream.on(
      'data',
      function forwardChunk(chunk: Buffer,): void {
        if (chunk.length > 0) {
          sawOutput = true;
          wakeWaiters();
        }
        if (keepTail) {
          stderrTail = (stderrTail + chunk.toString('utf8',))
            .slice(-STREAMED_STDERR_TAIL_CHARS,);
        }
        target.write(chunk,);
      },
    );
  }
  /**
   Interprets one sending's exit, telling a duplicate's claim-taken status from
   a command that itself ended with that status.
   */
  async function interpretSendingExit(sending: Sending,): Promise<void> {
    if (settled.done)
      return;
    /**
     Exit status the sending reported.
     */
    const code = sending.code ?? 1;
    if ((startClaimPath === undefined) || (sendings.length === 1)) {
      resolveResult(code,);
      return;
    }
    if (code !== RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS) {
      resolveResult(code,);
      return;
    }
    /**
     Who holds the claim, read from the claim file with one bounded question.
     */
    const claim = await claimTokenOf({
      deadlineMs: questionTimeoutMs,
      name,
      path: startClaimPath,
    },);
    if (settled.done)
      return;
    if (claim.kind === 'token') {
      if (claim.token === sending.token) {
        resolveResult(code,);
        return;
      }
      if (sendings.every(function hasExited(sending,) {
        return sending.exited;
      },)) {
        resolveResult(code,);
      }
      return;
    }
    if (claim.kind === 'absent') {
      resolveResult(code,);
      return;
    }
    // No answer proves neither: take this status only when no other sending can
    // still be the one that holds the claim.
    if (sendings.every(function hasExited(other,) {
      return other.exited;
    },)) {
      resolveResult(code,);
    }
  }
  /**
   Spawns one sending and attaches its streams and end handlers.

   @returns the sending just started
   */
  function spawnSending(): Sending {
    /**
     Zero-based index of this sending.
     */
    const sendingNumber = sendingCount;
    sendingCount += 1;
    /**
     Token this sending writes into its claim file.
     */
    const token = `sending-${String(sendingNumber,)}`;
    /**
     Child process running the beam command.
     */
    const child = startProcess(
      executable,
      [
        ...leading,
        '--no-input',
        'vm',
        'exec',
        '--cwd',
        '/root',
        fullName,
        '--',
        ...sendingWordsOf({
          sendingNumber,
          ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
          words,
        },),
      ],
      {
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     This sending's record.
     */
    const sending: Sending = {
      child,
      exited: false,
      token,
    };
    sendings.push(sending,);
    /**
     Timer that kills a sending that outlives its bound.
     */
    const timeout = setTimeout(
      function stopStuckCommand(): void {
        child.kill('SIGKILL',);
      },
      STREAM_EXEC_TIMEOUT_MS,
    );
    /**
     Handler that kills the child when this run is interrupted.
     */
    function onAbort(): void {
      child.kill('SIGKILL',);
    }
    signal?.addEventListener(
      'abort',
      onAbort,
      { once: true, },
    );
    if (signal?.aborted === true)
      onAbort();
    forwardStream({
      keepTail: false,
      stream: child.stdout,
      target: process.stdout,
    },);
    forwardStream({
      keepTail: true,
      stream: child.stderr,
      target: process.stderr,
    },);
    child.once(
      'error',
      function onStartError(error: unknown,): void {
        clearTimeout(timeout,);
        signal?.removeEventListener(
          'abort',
          onAbort,
        );
        sending.exited = true;
        failResult(beamStartError({
          error,
          executable,
        },),);
      },
    );
    child.once(
      'close',
      function onClose(code: unknown,): void {
        clearTimeout(timeout,);
        signal?.removeEventListener(
          'abort',
          onAbort,
        );
        sending.exited = true;
        sending.code = ((typeof code) === 'number') ? code : 1;
        wakeWaiters();
        void (async function reportExit(): Promise<void> {
          try {
            await interpretSendingExit(sending,);
          }
          catch (error: unknown) {
            failResult(error,);
          }
        })();
      },
    );
    return sending;
  }
  /**
   Watches the current sending for output or its start claim, asks the machine
   when neither came, and sends the phase again when the claim is absent.
   */
  async function watchStart(claimPath: string,): Promise<void> {
    /**
     Short questions that reached their bound without an answer.
     */
    let unansweredQuestions = 0;
    while ((!settled.done) && (!started)) {
      if (!sendings.some(function stillRunning(sending,) {
        return !sending.exited;
      },)) {
        return;
      }
      /**
       Whether a change or the wait's bound ended this look.
       */
      const wait = await waitForChange(startWaitMs,);
      if (settled.done || started)
        return;
      if (sawOutput) {
        started = true;
        return;
      }
      if (wait === 'changed') {
        continue;
      }
      /**
       The machine's answer whether the start claim file exists.
       */
      const mark = await askMachine({
        deadlineMs: questionTimeoutMs,
        name,
        words: [`test -e ${posixQuotedWord(claimPath,)}`,],
      },);
      if (settled.done || started
        || sawOutput) {
        if (sawOutput)
          started = true;
        return;
      }
      if ((mark.kind === 'answered') && (mark.result
        .exitCode
        === 0)) {
        started = true;
        return;
      }
      if ((mark.kind === 'answered') && (mark.result
        .exitCode
        === 1)) {
        unansweredQuestions = 0;
        if (sendings.length >= PHASE_SENDING_LIMIT) {
          failResult(new Error(
            `the command did not start in the beam machine after ${String(PHASE_SENDING_LIMIT,)} sendings: `
              + `the machine answered that its start mark was absent after each ${String(startWaitMs / 1_000,)} seconds without output or the mark`,
          ),);
          return;
        }
        rl.info(`the command did not start within ${String(startWaitMs / 1_000,)} seconds, so it is sent again`,);
        spawnSending();
        continue;
      }
      unansweredQuestions += 1;
      if (unansweredQuestions >= START_QUESTION_ATTEMPTS) {
        failResult(new Error(
          `could not tell whether the command started in the beam machine: the question whether its start mark exists reached its ${String(questionTimeoutMs / 1_000,)}-second bound without an answer ${String(unansweredQuestions,)} times`,
        ),);
        return;
      }
    }
  }
  spawnSending();
  if (startClaimPath !== undefined) {
    void (async function watchPhase(): Promise<void> {
      try {
        await watchStart(startClaimPath,);
      }
      catch (error: unknown) {
        failResult(error,);
      }
    })();
  }
  /**
   Exit status the winning sending reported.
   */
  const exitCode = await result.promise;
  if ((signal?.aborted !== true) && isBeamOutputTooLarge(stderrTail,)) {
    /**
     Exit status the guest left in its status file, when it finished.
     */
    const status = await streamedCommandStatusOnBeam({
      name,
      questionTimeoutMs,
    },);
    if ((typeof status) === 'number')
      return status;
    throw new Error(BEAM_COMMAND_STATUS_LOST_MESSAGE,);
  }
  return exitCode;
}

//endregion Streaming exec
