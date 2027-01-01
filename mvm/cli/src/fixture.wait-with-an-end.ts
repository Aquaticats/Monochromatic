/**
 Ends for the waits of this package's tests that would otherwise have none.

 A case's own limit fails the case, but it closes nothing: a child that never ends, a pipe a process of the child's
 keeps open and a listener whose client never leaves each keep the test file's process running after every case has
 ended.

 @module
 */

import type { ChildProcess, } from 'node:child_process';
import { once, } from 'node:events';
import {
  createServer,
  type Socket,
} from 'node:net';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { LAST_RESORT_MS, } from './fixture.test-limits-values.ts';

/**
 Milliseconds between two looks at what a child has done.
 */
const LOOK_MS = 100;

//region A child that must end

/**
 What bounds one child.
 */
export type LastResort = {
  /**
   Fails when the child had to be ended, so that no case reads its end as the program's own.

   @throws Error naming the child that was ended
   */
  readonly throwIfEnded: () => void;
};

/**
 Ends a started child that has not closed by the last resort: the process is killed and its pipes are dropped, so that
 every wait for its `exit` or `close` comes back even when a process it started still holds them.

 @param child - the child, just started

 @param afterMilliseconds - how long it may take to close

 @returns how a case learns that the child was ended

 @example
 ```ts
 const bound = endAtTheLastResort({ child, });
 const closed = await once(child, 'close',);
 bound.throwIfEnded();
 ```
 */
export function endAtTheLastResort({
  child,
  afterMilliseconds = LAST_RESORT_MS,
}: {
  readonly child: ChildProcess;
  readonly afterMilliseconds?: number;
},): LastResort {
  /**
   What was said when the child was ended, empty while it was not.
   */
  const said = { ended: '', };
  /**
   What ends the child at its limit. It keeps nothing running by itself: the child and its pipes do, while they last.
   */
  const timer = setTimeout(
    function end(): void {
      said.ended = `the child ${child.spawnargs
        .join(' ',)} had not closed after ${String(afterMilliseconds,)} ms and was ended`;
      console.error(said.ended,);
      child.kill('SIGKILL',);
      for (const stream of [
        child.stdin,
        child.stdout,
        child.stderr,
      ]) {
        stream?.destroy();
      }
    },
    afterMilliseconds,
  );
  timer.unref();
  child.once(
    'close',
    function inTime(): void {
      clearTimeout(timer,);
    },
  );
  return {
    throwIfEnded(): void {
      if (said.ended !== '')
        throw new Error(said.ended,);
    },
  };
}

/**
 Awaits a run of `nano-spawn` that {@link endAtTheLastResort} bounds.

 @param running - the run, just started

 @param afterMilliseconds - how long it may take

 @returns what the run returns

 @throws Error when the run had to be ended, and whatever the run throws otherwise

 @example
 ```ts
 const result = await finishedInTime({ running: spawn(MVM_UNDER_TEST.program, [...MVM_UNDER_TEST.words, 'list',],), });
 ```
 */
export async function finishedInTime<const Result,>({
  running,
  afterMilliseconds = LAST_RESORT_MS,
}: {
  readonly running: Promise<Result> & { readonly nodeChildProcess: Promise<ChildProcess>; };
  readonly afterMilliseconds?: number;
},): Promise<Result> {
  /**
   Puts the bound on the child once it has started.

   @returns the bound put on it
   */
  async function bounded(): Promise<LastResort> {
    return endAtTheLastResort({
      child: await running.nodeChildProcess,
      afterMilliseconds,
    },);
  }
  /**
   How the run and the bounding of it ended; both fail together when nothing could be started.
   */
  const [run, bound,] = await Promise.allSettled([
    running,
    bounded(),
  ],);
  if (bound.status === 'fulfilled')
    bound.value
      .throwIfEnded();
  if (run.status === 'rejected')
    throw run.reason;
  return run.value;
}

/**
 Waits for what a running child does, such as a file it writes.

 @param child - the child that brings it about

 @param seen - whether it has happened

 @param afterMilliseconds - how long to look

 @throws Error when the child ended first, or nothing happened in time

 @example
 ```ts
 await untilTheChildHasDone({ child, seen: async () => await pathExists(marker,), });
 ```
 */
export async function untilTheChildHasDone({
  child,
  seen,
  afterMilliseconds = LAST_RESORT_MS,
}: {
  readonly child: ChildProcess;
  readonly seen: () => Promise<boolean>;
  readonly afterMilliseconds?: number;
},): Promise<void> {
  /**
   When this wait gives up.
   */
  const deadline = performance.now() + afterMilliseconds;
  for (;;) {
    // Read before the look, so what a child did just before it ended is still seen.
    /**
     Whether the child had ended before this look.
     */
    const ended = (child.exitCode !== null) || (child.signalCode !== null);
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    if (await seen())
      return;
    if (ended)
      throw new Error('the child ended before it did what this case waits for',);
    if (performance.now() >= deadline)
      throw new Error(`what this case waits for had not happened after ${String(afterMilliseconds,)} ms`,);
    // oxlint-disable-next-line no-await-in-loop -- the pause between two looks is the wait itself
    await wait(LOOK_MS,);
  }
}

//endregion A child that must end

//region A listener that closes

/**
 A listener on a socket path whose closing does not wait for its clients.
 */
export type ListenerThatCloses = AsyncDisposable & {
  /**
   Stops listening, which removes the bound name, and drops every connection.
   */
  readonly close: () => Promise<void>;
};

/**
 Listens on a socket path. A plain server's `close` waits until every client has left, and a connection nothing reads
 from never ends here once its client sent something, so a case that only closed would wait without an end.

 @param path - socket path

 @returns the bound listener

 @example
 ```ts
 await using listener = await listenThatCloses(path,);
 ```
 */
export async function listenThatCloses(path: string,): Promise<ListenerThatCloses> {
  /**
   Connections taken and not yet gone.
   */
  const open = new Set<Socket>();
  /**
   The listening server.
   */
  const server = createServer(function keep(socket,): void {
    open.add(socket,);
    socket.once(
      'close',
      function gone(): void {
        open.delete(socket,);
      },
    );
  },);
  server.listen(path,);
  await once(
    server,
    'listening',
  );
  /**
   Closes once, however often it is asked.
   */
  async function close(): Promise<void> {
    if (!server.listening)
      return;
    /**
     Settles when the listener and every connection are gone.
     */
    const gone = once(
      server,
      'close',
    );
    server.close();
    for (const socket of open)
      socket.destroy();
    await gone;
  }
  return {
    close,
    [Symbol.asyncDispose]: close,
  };
}

//endregion A listener that closes
