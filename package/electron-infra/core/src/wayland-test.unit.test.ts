/**
 Unit tests for the reusable Wayland boundary-test runner.
 
 @module
 */

import {
  ChildProcess,
  spawn,
} from 'node:child_process';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Socket,
} from 'node:net';
import { once, } from 'node:events';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runBoundaryStep,
  waitForSuccessfulExit,
} from '../dist/final/node/index.mjs';

/**
 Commands of one step whose effect only holds when they arrive in this order.
 
 A compositor told to release the down key before pressing enter never
 activates the focused control, so the observed state would differ.
 */
const orderedStepCommands: readonly string[] = [
  'key down',
  'key enter',
];

/**
 Offset `String.prototype.indexOf` returns when it finds no match.
 */
const absentOffset = -1;

/**
 Stand-in child source written for these tests, not captured output of another
 program: it reports readiness over IPC and ignores SIGTERM while staying alive.
 */
const standInIgnoringTerminateSource = [
  "process.on('SIGTERM', function ignoreTerminate() {});",
  "process.send('ready');",
  'setInterval(function stayAlive() {}, 60_000);',
].join('\n',);

/**
 Deadline passed to waitForSuccessfulExit in tests so a hung stand-in fails fast.
 */
const standInShutdownDeadlineMs = 200;

/**
 Outer test bound long enough for waitForSuccessfulExit's escalation deadlines to pass.
 */
const standInWaitBoundMs = standInShutdownDeadlineMs * 8;

/**
 Deadline for a stand-in child that records signals and never emits an exit event.
 */
const unkillableStandInDeadlineMs = 20;

/**
 Delay before the fake compositor answers one control command, in milliseconds.
 
 Longer than the gap between two connections opened in the same tick, so a
 command sent while an earlier answer is still pending shows up as overlap; far
 below the control-socket reply deadline, so a sequential sender still finishes.
 */
const fakeCompositorReplyDelayMs = 50;

/**
 Command accounting of the fake compositor.
 */
type FakeCompositorCounters = {
  /** Commands received and not yet answered. */
  outstandingCommands: number;
  /** Highest number of commands ever received before any of them was answered. */
  peakOutstandingCommands: number;
};

/**
 Fixture serving the nested compositor control protocol.
 */
type FakeCompositorFixture = {
  /** Socket path the boundary step connects to. */
  readonly socketPath: string;
  /** State file path the boundary step polls after sending commands. */
  readonly statePath: string;
  /** Commands in the order this compositor received them. */
  readonly receivedCommands: string[];
  /** Command accounting, mutated while the server runs. */
  readonly counters: FakeCompositorCounters;
  /** Closes the server and removes the fixture directory. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Records one command per received control line and answers it after a delay.
 
 @param connection - Accepted control-socket connection.
 
 @param counters - Command accounting shared by every connection.
 
 @param receivedCommands - Commands in arrival order.
 
 @example
 ```ts
 server.on('connection', (connection) => recordControlCommands({ connection, counters, receivedCommands }));
 ```
 */
function recordControlCommands(
  {
    connection,
    counters,
    receivedCommands,
  }: {
    readonly connection: Socket;
    readonly counters: FakeCompositorCounters;
    readonly receivedCommands: string[];
  },
): void {
  connection.setEncoding('utf8',);

  /**
   Receive buffer for this connection, wrapped so its contents advance without
   a function-root binding.
   */
  const buffer = { pendingText: '', };

  connection.on('data', function receiveCommand(chunk: Buffer | string,): void {
    buffer.pendingText += chunk.toString();

    /**
     Offset of the line terminator that ends the first complete command.
     */
    const lineEnd = buffer.pendingText.indexOf('\n',);

    if (lineEnd === absentOffset)
      return;

    /**
     Command text without its line terminator.
     */
    const command = buffer.pendingText.slice(
      0,
      lineEnd,
    );
    buffer.pendingText = buffer.pendingText.slice(lineEnd + 1,);
    receivedCommands.push(command,);
    counters.outstandingCommands += 1;
    counters.peakOutstandingCommands = Math.max(
      counters.peakOutstandingCommands,
      counters.outstandingCommands,
    );

    setTimeout(function answerCommand(): void {
      counters.outstandingCommands -= 1;
      connection.end('ok\n',);
    }, fakeCompositorReplyDelayMs,);
  },);
}

/**
 Starts a fake nested compositor in a disposable fixture directory.
 
 @returns Fixture whose socket speaks the control protocol the runner expects.
 
 @example
 ```ts
 await using compositor = await makeFakeCompositor();
 ```
 */
async function makeFakeCompositor(): Promise<FakeCompositorFixture> {
  /**
   Fixture directory holding the control socket and the state file.
   */
  const fixtureRoot = await mkdtemp(join(
    scratchRoot(),
    'electron-infra-wayland-',
  ),);

  /**
   Socket path the boundary step connects to.
   */
  const socketPath = join(
    fixtureRoot,
    'control.sock',
  );

  /**
   State file the boundary step polls, pre-written so the step only exercises
   the command path.
   */
  const statePath = join(
    fixtureRoot,
    'state.json',
  );

  /**
   Commands in the order this compositor received them.
   */
  const receivedCommands: string[] = [];

  /**
   Command accounting shared by every connection.
   */
  const counters: FakeCompositorCounters = {
    outstandingCommands: 0,
    peakOutstandingCommands: 0,
  };

  /**
   Server accepting control-socket connections.
   */
  const server = createServer();

  /**
   Accepted connections still open, so shutdown releases them instead of
   waiting for a peer that never sends a line.
   */
  const openConnections = new Set<Socket>();

  server.on('connection', function serveConnection(connection: Socket,): void {
    openConnections.add(connection,);
    connection.on('close', function forgetConnection(): void {
      openConnections.delete(connection,);
    },);
    recordControlCommands({
      connection,
      counters,
      receivedCommands,
    },);
  },);

  server.listen(socketPath,);
  await once(server, 'listening',);

  await writeFile(
    statePath,
    `${JSON.stringify({ ready: true, },)}\n`,
    'utf8',
  );

  return {
    socketPath,
    statePath,
    receivedCommands,
    counters,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      /**
       Settlement of the server shutdown that must finish before the socket
       file disappears with its directory.
       */
      const closed = once(server, 'close',);
      server.close();
      for (const connection of openConnections)
        connection.destroy();
      await closed;
      await rm(
        fixtureRoot,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

await describe({
  name: runBoundaryStep.name,
  children: [
    it({
      name: 'sends a step\'s commands in listed order without overlapping them',
      fn: async () => {
        await using compositor = await makeFakeCompositor();

        await runBoundaryStep({
          socketPath: compositor.socketPath,
          statePath: compositor.statePath,
          step: {
            commands: orderedStepCommands,
            expected: { ready: true, },
          },
        },);

        expect(compositor.receivedCommands,).toEqual(orderedStepCommands,);
        expect(compositor.counters.peakOutstandingCommands,).toBe(1,);
      },
    },),
    it({
      name: 'waits for observed state alone when a step lists no commands',
      fn: async () => {
        await using compositor = await makeFakeCompositor();

        await runBoundaryStep({
          socketPath: compositor.socketPath,
          statePath: compositor.statePath,
          step: { expected: { ready: true, }, },
        },);

        expect(compositor.receivedCommands,).toEqual([],);
      },
    },),
  ],
},);

/**
 Stand-in child process with its own shutdown cleanup.
 */
type StandInChild = {
  /** Running stand-in process. */
  readonly child: ChildProcess;
  /** Kills and reaps the process if it is still running. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Spawns a stand-in child and waits until it reports ready over IPC.
 
 @param source - JavaScript source the stand-in evaluates.
 
 @returns Stand-in child fixture.
 
 @example
 ```ts
 await using standIn = await spawnStandInChild({ source: standInIgnoringTerminateSource });
 ```
 */
async function spawnStandInChild(
  { source, }: { readonly source: string; },
): Promise<StandInChild> {
  /**
   Child running the stand-in source.
   */
  const child = spawn(
    process.execPath,
    ['--eval', source,],
    {
      stdio: [
        'ignore',
        'ignore',
        'inherit',
        'ipc',
      ],
    },
  );
  await once(
    child,
    'message',
  );

  return {
    child,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      if ((child.exitCode !== null) || (child.signalCode !== null))
        return;
      /**
       Exit event settlement before the fixture is removed.
       */
      const exited = once(
        child,
        'exit',
      );
      child.kill('SIGKILL',);
      await exited;
    },
  };
}

/**
 Settles a promise into its error, or the supplied marker when it resolves.
 
 @param promise - Promise whose outcome is recorded.
 
 @param resolved - Marker returned on a resolved promise.
 
 @returns The rejection reason or the resolved marker.
 
 @example
 ```ts
 const outcome = await settledOutcome({ promise, resolved: 'ok' });
 ```
 */
async function settledOutcome(
  {
    promise,
    resolved,
  }: {
    readonly promise: Promise<void>;
    readonly resolved: string;
  },
): Promise<unknown> {
  try {
    await promise;
    return resolved;
  }
  catch (error: unknown) {
    return error;
  }
}

await describe({
  name: waitForSuccessfulExit.name,
  children: [
    it({
      name: 'resolves when the child exits successfully',
      fn: async () => {
        await using standIn = await spawnStandInChild({
          source: "process.on('message', function exitNow() { process.exit(0); }); process.send('ready');",
        },);
        /**
         Completion of the wait, which settles once the child exits.
         */
        const waiting = waitForSuccessfulExit({ child: standIn.child, },);
        standIn.child.send('exit',);
        await waiting;
      },
    },),
    it({
      name: 'rejects naming the exit status of a child that fails',
      fn: async () => {
        await using standIn = await spawnStandInChild({
          source: "process.on('message', function exitNow() { process.exit(3); }); process.send('ready');",
        },);
        /**
         Completion of the wait, which rejects once the child exits.
         */
        const waiting = waitForSuccessfulExit({ child: standIn.child, },);
        standIn.child.send('exit',);

        /**
         Error raised for the nonzero exit.
         */
        let caught: unknown;
        try {
          await waiting;
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('exited with code 3 signal null',);
      },
    },),
    it({
      name: 'kills a child that ignores SIGTERM and fails within its deadline',
      timeout: 10_000,
      fn: async () => {
        await using standIn = await spawnStandInChild({
          source: standInIgnoringTerminateSource,
        },);
        /**
         Marker returned when the test's own bound elapses first.
         */
        const testBoundElapsed = Symbol('test bound elapsed');
        /**
         Abort signal cancelling the test-bound timer once the wait settles.
         */
        const testBoundAbort = new AbortController();
        /**
         Resolves with the marker when the test bound elapses, or after cancellation.
         */
        async function testBoundOutcome(): Promise<symbol> {
          try {
            await wait(
              standInWaitBoundMs,
              undefined,
              { signal: testBoundAbort.signal, },
            );
          }
          catch (error: unknown) {
            if (testBoundAbort.signal.aborted)
              return testBoundElapsed;
            throw error;
          }
          return testBoundElapsed;
        }
        /**
         Either the wait's error or the test-bound marker.
         */
        const outcome = await Promise.race([
          settledOutcome({
            promise: waitForSuccessfulExit({
              child: standIn.child,
              deadlineMs: standInShutdownDeadlineMs,
            },),
            resolved: 'resolved',
          },),
          testBoundOutcome(),
        ],);
        testBoundAbort.abort();

        expect(outcome,).toBeInstanceOf(Error,);
        expect((outcome as Error).message,).toContain('signal SIGKILL',);
        /**
         Exit payload of the killed stand-in, awaited if the signal just landed.
         */
        const exit = ((standIn.child.exitCode !== null)
          || (standIn.child.signalCode !== null))
          ? [standIn.child.exitCode, standIn.child.signalCode,]
          : await once(
            standIn.child,
            'exit',
          );
        expect(exit[1],).toBe('SIGKILL',);
      },
    },),
    it({
      name: 'fails even when a child records signals and never emits exit',
      timeout: 1_000,
      fn: async () => {
        /**
         Signals the stand-in child received in order.
         */
        const signals: string[] = [];
        /**
         Child process stand-in that never exits and records the signals sent to it.
         */
        const fakeChild = new ChildProcess();
        fakeChild.kill = function recordSignal(signal: NodeJS.Signals | number,): boolean {
          signals.push(String(signal,),);
          return true;
        };

        /**
         Error raised once the final deadline elapses with no exit event.
         */
        let caught: unknown;
        try {
          await waitForSuccessfulExit({
            child: fakeChild,
            deadlineMs: unkillableStandInDeadlineMs,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('did not exit after SIGKILL',);
        expect(signals,).toEqual([
          'SIGTERM',
          'SIGKILL',
        ],);
      },
    },),
  ],
},);
