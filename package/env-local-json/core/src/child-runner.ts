/**
 Redacting child process runner for `env-local-json exec`.

 Standard output and standard error pass through streaming redactors before
 reaching the caller streams. The child inherits standard input, receives the
 resolved environment, and its exit status or terminating signal is returned to
 the CLI for propagation. Parent terminal signals are forwarded to the child.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import type { Readable, } from 'node:stream';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  createStreamingRedactor,
  type SecretToRedact,
  type StreamingRedactor,
} from './redaction.ts';
import { EnvLocalJsonExecError, } from './exec-errors.ts';

//region Constants

/**
 Signals forwarded to the child while it runs.
 */
const FORWARDED_SIGNALS = [
  'SIGINT',
  'SIGTERM',
  'SIGHUP',
] as const;

/**
 Signal name that can be forwarded to a child.
 */
type ForwardedSignal = typeof FORWARDED_SIGNALS[number];

//endregion Constants

//region Types

/**
 Normal child exit outcome.
 */
type ExitedChild = {
  /**
   Outcome discriminator.
   */
  readonly kind: 'exited';

  /**
   Exit status to pass through.
   */
  readonly code: number;
};

/**
 Signal termination child outcome.
 */
type SignaledChild = {
  /**
   Outcome discriminator.
   */
  readonly kind: 'signaled';

  /**
   Signal that terminated the child and must terminate the launcher.
   */
  readonly signal: NodeJS.Signals;
};

/**
 Outcome of one child process run.
 */
export type ChildExitOutcome = ExitedChild | SignaledChild;

/**
 Options for {@link runChild}.
 */
export type RunChildOptions = {
  /**
   Program to start without a shell.
   */
  readonly program: string;

  /**
   Arguments passed to the program.
   */
  readonly args: readonly string[];

  /**
   Environment passed to the child.
   */
  readonly env: Readonly<Record<string, string>>;

  /**
   Secret values to redact from the child's output.
   */
  readonly secrets: readonly SecretToRedact[];

  /**
   Stream that receives redacted standard output.
   */
  readonly stdout?: NodeJS.WriteStream;

  /**
   Stream that receives redacted standard error.
   */
  readonly stderr?: NodeJS.WriteStream;
};

/**
 Options for {@link pumpStream}.
 */
type PumpStreamOptions = {
  /**
   Child stream being read, when present.
   */
  readonly source?: Readable;

  /**
   Caller stream receiving masked text.
   */
  readonly target: NodeJS.WriteStream;

  /**
   Stateful redactor for this stream.
   */
  readonly redactor: StreamingRedactor;
};

//endregion Types

//region Helpers

/**
 Describes a spawn failure without reading unrelated fields.

 @param error - rejection or error event value from spawn

 @returns short failure detail

 @example
 ```ts
 const detail = spawnFailureDetail({ error });
 ```
 */
function spawnFailureDetail({
  error,
}: {
  readonly error: unknown;
},): string {
  if (Error.isError(error,)
    && ('code' in error)
    && ((typeof error.code) === 'string'))
    return error.code;
  return caughtValueText(error,);
}

/**
 Pumps one child output stream through its redactor into a caller stream.

 @param source - child output stream, or null when absent

 @param target - caller stream receiving redacted text

 @param redactor - stateful redactor for this stream

 @throws Error when the source stream reports a read failure

 @example
 ```ts
 await pumpStream({ source: child.stdout, target: process.stdout, redactor });
 ```
 */
async function pumpStream({
  source,
  target,
  redactor,
}: PumpStreamOptions,): Promise<void> {
  if (source === undefined) {
    return;
  }
  /**
   Non-null child stream captured for handlers.
   */
  const input: Readable = source;
  input.setEncoding('utf8',);
  input.on(
    'data',
    function onData(chunk: string,): void {
      /**
       Safe text from the redactor for this chunk.
       */
      const masked = redactor.push(chunk,);
      if (masked === '') {
        return;
      }
      /**
       Whether the caller stream accepted the chunk without buffering.
       */
      const writable = target.write(masked,);
      if (!writable) {
        input.pause();
        target.once(
          'drain',
          function resumeSource(): void {
            input.resume();
          },
        );
      }
    },
  );
  await once(
    input,
    'close',
  );
  /**
   Redacted remainder held back at the end of the stream.
   */
  const tail = redactor.finish();
  if (tail !== '') {
    target.write(tail,);
  }
}

/**
 Waits for queued writes on a caller stream to flush.

 @param stream - caller output stream

 @example
 ```ts
 await flushStream({ stream: process.stdout });
 ```
 */
async function flushStream({
  stream,
}: {
  readonly stream: NodeJS.WriteStream;
},): Promise<void> {
  if (stream.destroyed || (!stream.writable)) {
    return;
  }
  // oxlint-disable-next-line promise/avoid-new -- a stream write callback reports when queued output has flushed, and no promise-returning flush API exists; rule PP1 allows this callback bridge.
  await new Promise<void>(function waitForFlush(resolve,): void {
    stream.write(
      '',
      function flushed(): void {
        resolve();
      },
    );
  },);
}

//endregion Helpers

//region Child execution

/**
 Runs one child process with streaming output redaction and signal forwarding.

 @param program - program to start without a shell

 @param args - arguments passed to the program

 @param env - environment passed to the child

 @param secrets - secret values to redact from output

 @param stdout - stream receiving redacted standard output, defaults to `process.stdout`

 @param stderr - stream receiving redacted standard error, defaults to `process.stderr`

 @returns child exit status or terminating signal

 @throws EnvLocalJsonExecError when the child cannot be started

 @throws Error when a caller output pipe fails

 @example
 ```ts
 const outcome = await runChild({
   program: 'node',
   args: ['--version'],
   env: process.env,
   secrets: [],
 });
 ```
 */
export async function runChild({
  program,
  args,
  env,
  secrets,
  stdout = process.stdout,
  stderr = process.stderr,
}: RunChildOptions,): Promise<ChildExitOutcome> {
  /**
   Child process started with inherited stdin and piped output streams.
   */
  const child: ChildProcess = spawn(
    program,
    [...args,],
    {
      env: { ...env, },
      stdio: [
        'inherit',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Redactor for standard output.
   */
  const stdoutRedactor = createStreamingRedactor({
    secrets,
  },);
  /**
   Redactor for standard error.
   */
  const stderrRedactor = createStreamingRedactor({
    secrets,
  },);
  /**
   Pump for standard output.
   */
  const stdoutPump = child.stdout === null
    ? Promise.resolve()
    : pumpStream({
      redactor: stdoutRedactor,
      source: child.stdout,
      target: stdout,
    },);
  /**
   Pump for standard error.
   */
  const stderrPump = child.stderr === null
    ? Promise.resolve()
    : pumpStream({
      redactor: stderrRedactor,
      source: child.stderr,
      target: stderr,
    },);
  /**
   Both pumps settled without risking an unhandled rejection before exit.
   */
  const pumps = Promise.allSettled([
    stdoutPump,
    stderrPump,
  ],);
  /**
   Handlers installed for parent terminal signals.
   */
  const listeners = new Map<ForwardedSignal, () => void>();

  /**
   Disposable guard that removes installed signal listeners on every exit path.
   */
  using _signalCleanup = {
    [Symbol.dispose]: function removeSignalListeners(): void {
      for (const [signal, handler,] of listeners) {
        process.off(
          signal,
          handler,
        );
      }
    },
  };

  /**
   Builds a listener that forwards one signal to a still-running child.

   @param signal - parent signal to forward

   @returns event listener for that signal

   @example
   ```ts
   const listener = makeForwardSignal({ signal: 'SIGTERM' });
   ```
   */
  function makeForwardSignal({
    signal,
  }: {
    readonly signal: ForwardedSignal;
  },): () => void {
    return function forwardSignal(): void {
      if ((child.exitCode === null) && (child.signalCode === null)) {
        child.kill(signal,);
      }
    };
  }

  for (const signal of FORWARDED_SIGNALS) {
    /**
     Listener forwarding this parent signal to the child.
     */
    const listener = makeForwardSignal({ signal, },);
    process.on(
      signal,
      listener,
    );
    listeners.set(
      signal,
      listener,
    );
  }

  /**
   Promise resolving when the child closes or rejecting when spawn fails.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through events, so a promise settling once is the callback bridge rule PP1 allows.
  const outcomePromise = new Promise<ChildExitOutcome>(
    function waitForChild(
      resolve,
      reject,
    ): void {
      child.once(
        'error',
        function onSpawnError(error: Error,): void {
          reject(new EnvLocalJsonExecError({
            cause: error,
            message: `could not start ${program}: ${spawnFailureDetail({ error, },)}`,
          },),);
        },
      );
      child.once(
        'close',
        function onClose(
          code,
          signal,
        ): void {
          if ((typeof code) === 'number') {
            resolve({
              code,
              kind: 'exited',
            },);
            return;
          }
          if ((typeof signal) === 'string') {
            resolve({
              kind: 'signaled',
              signal,
            },);
            return;
          }
          resolve({
            code: 1,
            kind: 'exited',
          },);
        },
      );
    },
  );

  try {
    /**
     Child exit status or signal outcome.
     */
    const outcome = await outcomePromise;
    /**
     Settlement results of both output pumps.
     */
    const pumpResults = await pumps;
    for (const result of pumpResults) {
      if (result.status === 'rejected') {
        throw result.reason;
      }
    }
    await Promise.all([
      flushStream({ stream: stdout, },),
      flushStream({ stream: stderr, },),
    ],);
    return outcome;
  }
  catch (error) {
    /**
     Standard output stream of the child, destroyed on failure cleanup.
     */
    const stdoutStream = child.stdout;
    if (stdoutStream !== null) {
      stdoutStream.destroy();
    }
    /**
     Standard error stream of the child, destroyed on failure cleanup.
     */
    const stderrStream = child.stderr;
    if (stderrStream !== null) {
      stderrStream.destroy();
    }
    await pumps;
    throw error;
  }
}

//endregion Child execution
