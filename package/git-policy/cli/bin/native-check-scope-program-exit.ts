/**
 One scoped command's client, started without a shell and watched so the check's own command ending is told apart from
 its streams closing.

 A scope started with `--scope` runs the check as a child of `systemd-run`, and the check's descendants inherit the
 client's standard output and standard error. A descendant that outlives the check therefore holds those streams open,
 and a wait on the streams closing would wait for the descendant too: a check that ended in a second would read as one
 stopped at its fifteen-minute deadline. This waits for the client's own exit, hands the caller a way to end what the
 check left in its scope, and only then waits for the streams, bounded so a process outside the scope that holds them
 cannot hold the runner.
 */
import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import type { Readable, } from 'node:stream';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { stoppedGraceMilliseconds, } from '@monochromatic-dev/test-container-core/ts/command-deadline.ts';
import type { ScopeProgramExit, } from './native-check-scope-command-outcome.ts';

/**
 Largest output one scoped command may print on either stream before that stream stops being read: 16 MiB, the same
 bound every gate command carries (`bin/native-gate-run.ts`).
 */
const captureLimitBytes = 16_777_216;

/**
 What one captured stream read.
 */
type CapturedStream = {
  /**
   What the stream printed.
   */
  readonly text: string;
};

/**
 Read one piped stream to text, dropping what comes after the capture limit.

 @param stream - the stream to read

 @param child - the program, stopped when the stream passes the capture limit

 @returns its text

 @example
 ```ts
 const captured = await capturedStreamOf({ stream: child.stdout, child });
 ```
 */
async function capturedStreamOf({
  stream,
  child,
}: {
  readonly stream: Readable;
  readonly child: ChildProcess;
},): Promise<CapturedStream> {
  /**
   Chunks kept until the stream ends or passes the limit.
   */
  const chunks: Buffer[] = [];
  /**
   Bytes seen so far, counted before a chunk is kept so the overflowing chunk is never buffered.
   */
  const seen = { receivedBytes: 0, };
  try {
    for await (const chunk of stream) {
      if (!Buffer.isBuffer(chunk))
        continue;
      seen.receivedBytes += chunk.length;
      if (seen.receivedBytes > captureLimitBytes) {
        child.kill('SIGKILL',);
        break;
      }
      chunks.push(chunk,);
    }
  }
  catch (error) {
    // A stream the grace destroys after its scope ended has no more bytes to read: what was kept is the check's own
    // output, and a failure that is no error at all is not a read this caller can ignore.
    if (!Error.isError(error,))
      throw error;
  }
  return {
    text: Buffer.concat(chunks,)
      .toString('utf8',),
  };
}

/**
 Start one scoped command's client and answer when its own process has exited, or at its deadline.

 The returned `output` function settles once both streams close; a caller ends what the check left in its scope before it
 calls that, so descendants that held the streams are gone by then. A process outside the scope holding them cannot hold
 the caller past the grace the repository's own stopped commands carry (`stoppedGraceMilliseconds`).

 @param program - the `systemd-run` to start

 @param args - its complete argument array

 @param deadlineMilliseconds - how long the check may run before its client is stopped

 @param environment - the client's environment

 @param workingDirectory - where the client runs

 @returns how the client exited, why it never ran when it never did, and the function that reads its captured output

 @example
 ```ts
 const exited = await startScopeClient({ program: 'systemd-run', args, deadlineMilliseconds: 900_000 });
 ```
 */
export async function startScopeClient({
  program,
  args,
  deadlineMilliseconds,
  environment = process.env,
  workingDirectory = process.cwd(),
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly deadlineMilliseconds: number;
  readonly environment?: NodeJS.ProcessEnv;
  readonly workingDirectory?: string;
}): Promise<ScopeProgramExit> {
  /**
   The client, with both streams captured so the check's own words are read.
   */
  const child = spawn(
    program,
    [...args],
    {
      cwd: workingDirectory,
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard output as it is read, or empty when the process never piped it.
   */
  const stdout = child.stdout === null
    ? Promise.resolve({
      text: '',
    },)
    : capturedStreamOf({
      stream: child.stdout,
      child,
    },);
  /**
   Standard error as it is read, or empty when the process never piped it.
   */
  const stderr = child.stderr === null
    ? Promise.resolve({
      text: '',
    },)
    : capturedStreamOf({
      stream: child.stderr,
      child,
    },);
  /**
   Whether the client's streams have closed already.
   */
  const state = { closed: false, };
  /**
   When the client's own process closes, which follows its exit and both streams closing.
   */
  const closed = Promise.withResolvers<void>();
  child.once(
    'close',
    function closedNow() {
      state.closed = true;
      closed.resolve();
    },
  );
  // A client that could not start may report only its error and never a close, which is no stream still open.
  child.once(
    'error',
    function failedToStart() {
      state.closed = true;
      closed.resolve();
    },
  );
  /**
   What the client printed, once its streams close or the grace after it was stopped passes.

   @returns the text the client printed on both streams
   */
  async function outputOf(): Promise<{
    readonly stdout: string;
    readonly stderr: string;
  }> {
    /**
     The grace timer, absent once the streams close.
     */
    const timers: { grace?: NodeJS.Timeout; } = {};
    /**
     The wait that settles after the stop's grace even when a process outside the scope still holds a stream.
     */
    const released = Promise.withResolvers<void>();
    if (state.closed) {
      released.resolve();
    }
    else {
      timers.grace = setTimeout(
        function releaseTheWait() {
          /**
           Standard output as the client piped it, when it piped one.
           */
          const out = child.stdout;
          if (out !== null)
            out.destroy();
          /**
           Standard error as the client piped it, when it piped one.
           */
          const err = child.stderr;
          if (err !== null)
            err.destroy();
          released.resolve();
        },
        stoppedGraceMilliseconds,
      );
    }
    await Promise.race([
      closed.promise,
      released.promise,
    ],);
    if (timers.grace !== undefined)
      clearTimeout(timers.grace,);
    /**
     Finished standard output.
     */
    const out = await stdout;
    /**
     Finished standard error.
     */
    const err = await stderr;
    return {
      stdout: out.text,
      stderr: err.text,
    };
  }
  /**
   When the client's own process exits, or fails to start.
   */
  const exited = Promise.withResolvers<ScopeProgramExit>();
  /**
   Whether the deadline has stopped this client.
   */
  const stopped = { timedOut: false, };
  /**
   The deadline timer, cleared once the client exits so a finished check leaves no timer behind.
   */
  const timer = setTimeout(
    function stopTheClient() {
      stopped.timedOut = true;
      child.kill('SIGKILL',);
      // A client that is being stopped must not hold the runner while the scope is ended by its own name: what matters
      // now is the manager ending the scope, not this client's exit.
      exited.resolve({
        status: -1,
        timedOut: true,
        output: outputOf,
      },);
    },
    deadlineMilliseconds,
  );
  child.once(
    'exit',
    function clientExited(code,) {
      if (stopped.timedOut)
        return;
      clearTimeout(timer,);
      exited.resolve({
        status: (code ?? (-1)),
        timedOut: false,
        output: outputOf,
      },);
    },
  );
  child.once(
    'error',
    function clientFailed(cause: unknown,) {
      if (stopped.timedOut)
        return;
      clearTimeout(timer,);
      exited.resolve({
        status: -1,
        timedOut: false,
        problem: caughtValueText(cause,),
        output: outputOf,
      },);
    },
  );
  return await exited.promise;
}
