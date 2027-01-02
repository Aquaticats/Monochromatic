// Running one command and keeping every byte it writes, including its last newline.
//
// What:  starts a command with both streams piped and collects their text unchanged. `nano-spawn`'s own `stdout` and
//        `stderr` strings drop one trailing newline, so a caller that forwards a command's bytes cannot use them.

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  CommandArgumentTooLongError,
  isArgumentTooLong,
} from '../spawn-errors.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Types

/**
 What one finished command answered.

 @example
 ```ts
 const answer: CommandRunAnswer = { stderr: '', status: 0, stdout: 'done\n', timedOut: false };
 ```
 */
export type CommandRunAnswer = {
  /**
   Exit status, absent when a signal ended the command.
   */
  readonly status?: number;
  /**
   Signal that ended the command, absent when it ended by itself.
   */
  readonly signalName?: string;
  /**
   Everything the command wrote on standard output.
   */
  readonly stdout: string;
  /**
   Everything the command wrote on standard error.
   */
  readonly stderr: string;
  /**
   Whether the deadline passed or the abort signal fired.
   */
  readonly timedOut: boolean;
};

/**
 How one command is started and bounded.

 @example
 ```ts
 const options: RunCommandOptions = { args: ['-e', 'echo done'], executable: 'sh' };
 ```
 */
export type RunCommandOptions = {
  /**
   Executable to start.
   */
  readonly executable: string;
  /**
   Words after the executable's own.
   */
  readonly args: readonly string[];
  /**
   Whether the command stands in a process group of its own.
   */
  readonly detached?: boolean;
  /**
   Variables laid over this process's own environment, one set to `undefined` left out. Node's own `env`
   would replace the whole environment, and the command would have no `PATH`.
   */
  readonly env?: NodeJS.ProcessEnv;
  /**
   Whether the command reads this process's own standard input.
   */
  readonly forwardStdin?: boolean;
  /**
   Text handed to standard input, which the command then reads instead of this process's own.
   */
  readonly input?: string | Uint8Array;
  /**
   Signal sent when the deadline passes or the abort signal fires.
   */
  readonly killSignal?: NodeJS.Signals;
  /**
   Abort signal that stops the command.
   */
  readonly signal?: AbortSignal;
  /**
   Milliseconds the command may run before it is stopped.
   */
  readonly timeoutMs?: number;
  /**
   Folder the command runs in, or this process's own when absent.
   */
  readonly cwd?: string;
};

//endregion Types

//region Collecting a stream

/**
 Reads one stream to its end as UTF-8 text without dropping its last byte.

 @param stream - readable stream to collect

 @returns everything the stream wrote

 @throws Error when the stream gives a chunk that is neither text nor bytes

 @example
 ```ts
 const text = await textOfStream(child.stdout);
 ```
 */
async function textOfStream(stream: NodeJS.ReadableStream,): Promise<string> {
  /**
   Bytes read so far, in order.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of stream) {
    if (Buffer.isBuffer(chunk,))
      chunks.push(chunk,);
    else if ((typeof chunk) === 'string')
      chunks.push(Buffer.from(
        chunk,
        'utf8',
      ),);
    else
      throw new Error('a command stream gave a chunk that is neither text nor bytes',);
  }
  return Buffer.concat(chunks,)
    .toString('utf8',);
}

//endregion Collecting a stream

//region Running one command

/**
 Runs one command, keeping both output streams byte for byte and answering its status.

 @param args - words after the executable's own

 @param cwd - folder the command runs in, or this process's own when absent

 @param detached - whether the command stands in a process group of its own

 @param env - variables laid over this process's own environment

 @param executable - executable to start

 @param forwardStdin - whether the command reads this process's own standard input

 @param input - text or bytes handed to standard input, which the command then reads instead of this process's own

 @param killSignal - signal sent when the deadline passes or the abort signal fires

 @param signal - abort signal that stops the command

 @param timeoutMs - milliseconds the command may run before it is stopped

 @returns the command's status, signal, streams and whether time ended it

 @throws Error when the executable cannot be started

 @example
 ```ts
 await runCommandKeepingItsOutput({ args: ['-e', 'printf "done\\n"'], executable: 'sh' });
 ```
 */
export async function runCommandKeepingItsOutput({
  args,
  cwd,
  detached = false,
  env,
  executable,
  forwardStdin = false,
  input,
  killSignal = 'SIGTERM',
  signal,
  timeoutMs,
}: RunCommandOptions,): Promise<CommandRunAnswer> {
  /**
   Standard input mode handed to Node's spawn.
   */
  const stdinMode = (input === undefined)
    ? (forwardStdin ? ('inherit' as const) : ('ignore' as const))
    : ('pipe' as const);
  /**
   The started command.
   */
  const child: ChildProcess = (function startChild(): ChildProcess {
    try {
      return spawn(
        executable,
        args,
        {
          detached,
          ...(cwd === undefined ? {} : { cwd, }),
          env: {
            ...process.env,
            ...env,
          },
          stdio: [
            stdinMode,
            'pipe',
            'pipe',
          ],
        },
      );
    }
    catch (error: unknown) {
      if (isArgumentTooLong(error,))
        throw new CommandArgumentTooLongError();
      throw error;
    }
  })();
  try {
    await once(
      child,
      'spawn',
    );
  }
  catch (error: unknown) {
    child.kill(killSignal,);
    if (isArgumentTooLong(error,))
      throw new CommandArgumentTooLongError();
    throw error;
  }
  if ((child.stdout === null) || (child.stderr === null))
    throw new Error('the command was started without both output streams',);
  /**
   Signal that fires when the command outlives its deadline.
   */
  const deadline = (timeoutMs === undefined) ? undefined : AbortSignal.timeout(timeoutMs,);
  /**
   Signal that stops the command, from the caller or the deadline.
   */
  const stopSignal = (deadline === undefined)
    ? signal
    : ((signal === undefined) ? deadline : AbortSignal.any([
      signal,
      deadline,
    ],));
  /**
   Handler that stops the command when the caller's signal or the deadline fires.
   */
  function onAbort(): void {
    child.kill(killSignal,);
  }
  stopSignal?.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  if (stopSignal?.aborted === true)
    onAbort();
  /**
   Handler that removes the abort listener when this call returns.
   */
  using _listener = {
    [Symbol.dispose](): void {
      stopSignal?.removeEventListener(
        'abort',
        onAbort,
      );
    },
  };
  /**
   Logger scoped to this call so an input pipe error is attributable.
   */
  const rl = tagged({
    tag: runCommandKeepingItsOutput.name,
    l,
  },);
  if ((input !== undefined) && (child.stdin !== null)) {
    child.stdin
      .on(
      'error',
      function inputClosed(error: unknown,): void {
        rl.debug(`the command's input closed before it was written: ${caughtValueText(error,)}`,);
      },
      );
    child.stdin
      .end(input,);
  }
  /**
   Both streams, read to their ends alongside the close event.
   */
  const [closed, stderr, stdout] = await Promise.all([
    once(
      child,
      'close',
    ),
    textOfStream(child.stderr,),
    textOfStream(child.stdout,),
  ],);
  /**
   Exit status Node reported, when the command ended by itself.
   */
  const code: unknown = closed[0];
  /**
   Signal Node reported, when a signal ended the command.
   */
  const signalName: unknown = closed[1];
  return {
    stderr,
    stdout,
    ...((typeof code) === 'number' ? { status: code, } : {}),
    ...((typeof signalName) === 'string' ? { signalName, } : {}),
    timedOut: (timeoutMs === undefined)
      ? (signal?.aborted === true)
      : (deadline?.aborted === true),
  };
}

//endregion Running one command
