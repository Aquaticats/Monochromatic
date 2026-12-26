/**
 Unit tests for the reusable Wayland boundary-test runner.
 
 @module
 */

import {
  ChildProcess,
  spawn,
} from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Socket,
} from 'node:net';
import { once, } from 'node:events';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import { withEnvironmentVariables, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runBoundaryStep,
  runWaylandElectronBoundaryTest,
  waitForListedWindow,
  waitForSuccessfulExit,
  type WaylandFixturePlace,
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
 Deadline given to the wait for a window in the case that fails at it, long enough for more than one look.
 */
const listedWindowDeadlineMs = fakeCompositorReplyDelayMs * 4;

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
  name: waitForListedWindow.name,
  children: [
    it({
      name: 'fails at its deadline while the compositor lists no window',
      fn: async () => {
        await using compositor = await makeFakeCompositor();
        /**
         Error raised by the wait.
         */
        let caught: unknown;
        try {
          await waitForListedWindow({
            child: {
              exitCode: null,
              signalCode: null,
            },
            socketPath: compositor.socketPath,
            deadlineMs: listedWindowDeadlineMs,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect((caught as Error).message,).toContain('opened no window within',);
        expect(compositor.receivedCommands,).toContain('windows',);
      },
    },),
  ],
},);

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

/**
 Delay before a failing stand-in compositor exits after SIGTERM, in milliseconds.

 Longer than one event-loop turn so a failure path that does not await exit rejects while
 the stand-in still lives.
 */
const failingCompositorExitDelayMs = 300;

/**
 Timeout for one boundary-test run in these tests, in milliseconds.
 */
const boundaryTestTimeoutMs = 20_000;

/**
 Timeout for a child process that imports the built package entry, in milliseconds.
 */
const indexImportTimeoutMs = 10_000;

/**
 Signal number Node uses to check whether a process exists without delivering a signal.
 */
const existenceProbeSignal = 0;

/**
 Disposable directory fixture.
 */
type TestDirectory = {
  /** Directory path created for one test. */
  readonly root: string;
  /** Removes the directory recursively. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable directory under the scratch root.

 @param prefix - Directory name prefix.

 @returns Disposable directory fixture.

 @example
 ```ts
 await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-' });
 ```
 */
async function makeTestDirectory(
  { prefix, }: { readonly prefix: string; },
): Promise<TestDirectory> {
  /**
   Temporary root directory.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    prefix,
  ),);

  return {
    root,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      await rm(
        root,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Writes an executable Node stand-in script.

 @param path - File path to write and mark executable.

 @param source - JavaScript source the stand-in runs.

 @example
 ```ts
 await writeExecutableScript({ path: '/tmp/bin', source: 'console.log(1);' });
 ```
 */
async function writeExecutableScript(
  {
    path,
    source,
  }: {
    readonly path: string;
    readonly source: string;
  },
): Promise<void> {
  await writeFile(
    path,
    `#!${process.execPath}\n${source}`,
    'utf8',
  );
  await chmod(path, 0o755,);
}

/**
 What the stand-in compositor answers `windows` when its client has a window: `ok`, the count, then the windows, as the
 compositor's `format_records` writes them. The window's words are a stand-in.
 */
const ONE_WINDOW_LISTED = 'ok 1 stand-in window';

/**
 What the compositor answers `windows` when no client has a window.
 */
const NO_WINDOW_LISTED = 'ok 0';

/**
 Builds stand-in Node source for a compositor. It records the words and the environment it was started with and each
 command it gets, answers `windows` with the given line, refuses a command that starts with the given words, answers every
 other command `ok`, and exits after the reply to `quit`, or after its reply to `windows` when it is told to end there.

 @param recordPath - File the stand-in writes what it was started with to; commands go to the same path with
   `.commands` appended.

 @param windows - What it answers `windows`.

 @param refused - How a command it answers `no` starts, empty for none.

 @param endsAfterWindows - Whether it ends once it has answered `windows`, as a compositor does whose app ended.

 @returns JavaScript source the stand-in runs.

 @example
 ```ts
 standInCompositorSource({ recordPath: '/tmp/record.json', windows: ONE_WINDOW_LISTED });
 ```
 */
function standInCompositorSource(
  {
    recordPath,
    windows = ONE_WINDOW_LISTED,
    refused = '',
    endsAfterWindows = false,
  }: {
    readonly recordPath: string;
    readonly windows?: string;
    readonly refused?: string;
    readonly endsAfterWindows?: boolean;
  },
): string {
  return [
    "const { appendFileSync, writeFileSync } = await import('node:fs');",
    "const { createServer } = await import('node:net');",
    `const recordPath = ${JSON.stringify(recordPath,)};`,
    'writeFileSync(recordPath, JSON.stringify({ args: process.argv.slice(2), env: process.env }));',
    "const socketIndex = process.argv.indexOf('--socket');",
    'const socketPath = process.argv[socketIndex + 1];',
    "const server = createServer(function handleConnection(connection) {",
    "  connection.setEncoding('utf8');",
    "  connection.once('data', function handleCommand(chunk) {",
    '    const command = String(chunk).trim();',
    String.raw`    appendFileSync(recordPath + '.commands', command + '\n');`,
    "    if (command === 'quit') {",
    String.raw`      connection.end('ok\n', function exitAfterReply() {`,
    '        process.exit(0);',
    '      });',
    '      return;',
    '    }',
    "    if (command === 'windows') {",
    String.raw`      connection.end(${JSON.stringify(windows,)} + '\n', function exitAfterList() {`,
    `        if (${String(endsAfterWindows,)}) process.exit(0);`,
    '      });',
    '      return;',
    '    }',
    String.raw`    connection.end(${JSON.stringify(refused,)} !== '' && command.startsWith(${JSON.stringify(refused,)}) ? 'no\n' : 'ok\n');`,
    '  });',
    '});',
    'server.listen(socketPath);',
  ].join('\n',);
}

/**
 Builds stand-in Node source for a compositor whose ping answer is not ok and whose exit is
 delayed after SIGTERM.

 @param pidFilePath - File the stand-in writes its process id to.

 @returns JavaScript source the stand-in runs.

 @example
 ```ts
 failingCompositorStandInSource({ pidFilePath: '/tmp/stand-in.pid' });
 ```
 */
function failingCompositorStandInSource(
  { pidFilePath, }: { readonly pidFilePath: string; },
): string {
  return [
    "const { writeFileSync } = await import('node:fs');",
    "const { createServer } = await import('node:net');",
    `writeFileSync(${JSON.stringify(pidFilePath)}, String(process.pid));`,
    "const socketIndex = process.argv.indexOf('--socket');",
    'const socketPath = process.argv[socketIndex + 1];',
    `process.on('SIGTERM', function delayExit() { setTimeout(function exitAfterDelay() { process.exit(0); }, ${failingCompositorExitDelayMs}); });`,
    "const server = createServer(function handleConnection(connection) {",
    "  connection.setEncoding('utf8');",
    "  connection.once('data', function refuseCommand() {",
    String.raw`    connection.end('no\n');`,
    '  });',
    '});',
    'server.listen(socketPath);',
  ].join('\n',);
}

/**
 How long the app a stopped stand-in compositor leaves behind goes on writing, in milliseconds.
 */
const leftWriterMs = 600;

/**
 How many files the left app's folder holds before the writing starts, so that removing it takes long enough for new
 ones to arrive meanwhile.
 */
const leftWriterFiles = 2_000;

/**
 Builds stand-in Node source for a compositor that refuses the ping after it started an app of its own, which writes a
 new file into its home folder every millisecond for a while, as Electron does between losing its compositor and ending.

 @param homeRecordPath - File the stand-in writes the home folder it was given into.

 @returns JavaScript source the stand-in runs.

 @example
 ```ts
 compositorLeavingAWriterSource({ homeRecordPath: '/tmp/home.path' });
 ```
 */
function compositorLeavingAWriterSource(
  { homeRecordPath, }: { readonly homeRecordPath: string; },
): string {
  /**
   The app left behind: it fills a folder of its home, says so, and goes on writing into it.
   */
  const writer = [
    "const { mkdirSync, writeFileSync } = require('node:fs');",
    "const folder = process.env.HOME + '/.config/app';",
    'mkdirSync(folder, { recursive: true });',
    `for (let at = 0; at < ${String(leftWriterFiles,)}; at += 1) writeFileSync(folder + '/' + at, '');`,
    "process.send('writing');",
    'process.disconnect();',
    'let more = 0;',
    "const timer = setInterval(() => { try { writeFileSync(folder + '/more-' + (more += 1), ''); } catch {} }, 1);",
    `setTimeout(() => clearInterval(timer), ${String(leftWriterMs,)});`,
  ].join('\n',);
  return [
    "const { writeFileSync } = await import('node:fs');",
    "const { createServer } = await import('node:net');",
    "const { spawn } = await import('node:child_process');",
    `writeFileSync(${JSON.stringify(homeRecordPath,)}, process.env.HOME);`,
    `const app = spawn(process.execPath, ['--eval', ${JSON.stringify(writer,)}], { detached: true, stdio: ['ignore', 'ignore', 'inherit', 'ipc'] });`,
    'app.unref();',
    "await new Promise((resolve) => app.once('message', resolve));",
    "const socketIndex = process.argv.indexOf('--socket');",
    'const socketPath = process.argv[socketIndex + 1];',
    "const server = createServer(function handleConnection(connection) {",
    "  connection.setEncoding('utf8');",
    "  connection.once('data', function refuseCommand() {",
    String.raw`    connection.end('no\n');`,
    '  });',
    '});',
    'server.listen(socketPath);',
  ].join('\n',);
}

/**
 Reports whether a process id still names a live process.

 @param pid - Process id to probe.

 @returns Whether the process exists.

 @example
 ```ts
 childIsAlive({ pid: 1 });
 ```
 */
function childIsAlive({ pid, }: { readonly pid: number; }): boolean {
  try {
    process.kill(pid, existenceProbeSignal,);
    return true;
  }
  catch (error: unknown) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ESRCH')
    )
      return false;
    throw error;
  }
}

/**
 What a stand-in compositor records of how it was started.
 */
type StartedWith = {
  /** The words it was given. */
  readonly args: readonly string[];
  /** Its environment. */
  readonly env: Readonly<Record<string, string>>;
};

/**
 A staged app folder and a stand-in compositor in a fixture folder.

 @param root - Fixture folder.

 @param windows - What the stand-in answers `windows`.

 @param refused - How a command it refuses starts.

 @param endsAfterWindows - Whether it ends once it has answered `windows`.

 @returns The app folder, the stand-in's path and the file it records into.

 @example
 ```ts
 await boundaryStandIn({ root: '/tmp/fixture' });
 ```
 */
async function boundaryStandIn(
  {
    root,
    windows = ONE_WINDOW_LISTED,
    refused = '',
    endsAfterWindows = false,
  }: {
    readonly root: string;
    readonly windows?: string;
    readonly refused?: string;
    readonly endsAfterWindows?: boolean;
  },
): Promise<{
  readonly appDir: string;
  readonly binaryPath: string;
  readonly recordPath: string;
}> {
  /**
   Existing staged app directory.
   */
  const appDir = join(root, 'app',);
  await mkdir(appDir, { recursive: true, },);
  /**
   Where the stand-in records what it was started with.
   */
  const recordPath = join(root, 'record.json',);
  /**
   The stand-in compositor.
   */
  const binaryPath = join(root, 'monochromatic-nested-wayland-session',);
  await writeExecutableScript({
    path: binaryPath,
    source: standInCompositorSource({
      recordPath,
      windows,
      refused,
      endsAfterWindows,
    },),
  },);
  return {
    appDir,
    binaryPath,
    recordPath,
  };
}

await describe({
  name: runWaylandElectronBoundaryTest.name,
  concurrency: 1,
  children: [
    it({
      name: 'finds the nested compositor under package/nested-wayland-session/cli by default',
      timeout: boundaryTestTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-default-', },);
        /**
         Package directory used as the boundary runner's working directory.
         */
        const packageRoot = join(
          fixture.root,
          'package',
          'electron-infra',
          'app-counter',
        );
        await mkdir(
          join(
            packageRoot,
            'dist',
            'app',
          ),
          { recursive: true, },
        );
        /**
         The compositor path the repository layout places the binary at.
         */
        const binaryPath = join(
          fixture.root,
          'package',
          'nested-wayland-session',
          'cli',
          'target',
          'release',
          'monochromatic-nested-wayland-session',
        );
        await mkdir(dirname(binaryPath,), { recursive: true, },);
        await writeExecutableScript({
          path: binaryPath,
          source: standInCompositorSource({ recordPath: join(fixture.root, 'record.json',), },),
        },);
        await runWaylandElectronBoundaryTest({
          packageRoot,
          statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
          steps: [],
        },);
      },
    },),
    it({
      name: 'starts a headless compositor with the app offline and none of the desktop\'s variables, waits for its window and says it passed',
      timeout: boundaryTestTimeoutMs,
      fn: async ctx => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-headless-', },);
        /**
         Staged app, compositor stand-in and what the stand-in records.
         */
        const {
          appDir,
          binaryPath,
          recordPath,
        } = await boundaryStandIn({ root: fixture.root, },);
        /**
         The variables a desktop session would give the test process, for this test.
         */
        using _desktop = withEnvironmentVariables({
          changes: [
            {
              name: 'DISPLAY',
              value: 'desktop',
            },
            {
              name: 'WAYLAND_DISPLAY',
              value: 'desktop',
            },
            {
              name: 'DBUS_SESSION_BUS_ADDRESS',
              value: 'desktop',
            },
          ],
        },);
        /**
         The lines the runner writes to standard output.
         */
        const written = ctx.sinon
          .spy(
          process.stdout,
          'write',
          );
        await runWaylandElectronBoundaryTest({
          appDir,
          appEnvironment: {
            ELECTRON_INFRA_TEST_APP_SETTING: 'for the app',
            ELECTRON_INFRA_TEST_STATE: 'cannot replace the harness\'s',
          },
          nestedWaylandBinary: binaryPath,
          packageRoot: fixture.root,
          statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
          steps: [],
        },);
        /**
         What the stand-in was started with.
         */
        const started = JSON.parse(await readFile(recordPath, 'utf8',),) as StartedWith;
        expect(started.args
          .slice(
          0,
          started.args
            .indexOf('--socket',),
          ),).toEqual([
            '--headless',
            '--gpu',
            'software',
            '--color-scheme',
            'light',
          ],);
        expect(started.args
          .slice(-2,),).toEqual([
            '--proxy-server=http://127.0.0.1:9',
            appDir,
          ],);
        expect([
          'DISPLAY',
          'WAYLAND_DISPLAY',
          'DBUS_SESSION_BUS_ADDRESS',
        ].filter(function isHandedOn(name: string,): boolean {
          return started.env[name] !== undefined;
        },),).toEqual([],);
        expect(started.env
          .HOME,).not
          .toBe(process.env
            .HOME,);
        expect(started.env
          .ELECTRON_INFRA_TEST_STATE,).toContain('state.json',);
        expect(started.env
          .ELECTRON_INFRA_TEST_APP_SETTING,).toBe('for the app',);
        expect((await readFile(`${recordPath}.commands`, 'utf8',)).split('\n',)
          .filter(function isBeforeThePicture(command: string,): boolean {
            return (!command.startsWith('screenshot ',)) && (command !== '');
          },),).toEqual([
            'ping',
            'windows',
            'quit',
          ],);
        expect(written.getCalls()
          .some(function saysItPassed(call,): boolean {
            return String(call.args[0],).startsWith('Window boundary test passed: 0 observed state(s)',);
          },),).toBe(true,);
      },
    },),
    it({
      name: 'gives the app variables and steps the throwaway fixture place it made',
      timeout: boundaryTestTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-place-', },);
        /**
         Staged app, compositor stand-in and what the stand-in records.
         */
        const {
          appDir,
          binaryPath,
          recordPath,
        } = await boundaryStandIn({ root: fixture.root, },);
        /**
         The fixture place the steps received.
         */
        let seenPlace: WaylandFixturePlace | undefined;
        await runWaylandElectronBoundaryTest({
          appDir,
          appEnvironment: async function appEnvironmentOfPlace(place,) {
            await writeFile(join(place.homePath, 'marker.txt',), 'made in the throwaway home\n', 'utf8',);
            return { ELECTRON_INFRA_TEST_APP_SETTING: place.homePath, };
          },
          nestedWaylandBinary: binaryPath,
          packageRoot: fixture.root,
          statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
          steps: async function stepsOfPlace(place,) {
            seenPlace = place;
            return [];
          },
        },);
        /**
         What the stand-in was started with.
         */
        const started = JSON.parse(await readFile(recordPath, 'utf8',),) as StartedWith;
        expect(seenPlace,).toBeDefined();
        expect(started.env
          .HOME,).toBe(seenPlace?.homePath,);
        expect(started.env
          .ELECTRON_INFRA_TEST_APP_SETTING,).toBe(seenPlace?.homePath,);
        expect(existsSync(seenPlace?.homePath ?? '',),).toBe(false,);
      },
    },),
    it({
      name: 'fails when the compositor ends before the app opens a window, though every state would match',
      timeout: boundaryTestTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-windowless-', },);
        /**
         A stand-in whose client never has a window.
         */
        const {
          appDir,
          binaryPath,
        } = await boundaryStandIn({
          root: fixture.root,
          windows: NO_WINDOW_LISTED,
          endsAfterWindows: true,
        },);
        /**
         Error raised by the boundary runner.
         */
        let caught: unknown;
        try {
          await runWaylandElectronBoundaryTest({
            appDir,
            nestedWaylandBinary: binaryPath,
            packageRoot: fixture.root,
            repoRoot: fixture.root,
            statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
            steps: [],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('before the app opened a window',);
      },
    },),
    it({
      name: 'asks for a picture of the screen under the repository when a step fails',
      timeout: boundaryTestTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-picture-', },);
        /**
         A stand-in that refuses the step's key press.
         */
        const {
          appDir,
          binaryPath,
          recordPath,
        } = await boundaryStandIn({
          root: fixture.root,
          refused: 'key x',
        },);
        /**
         Error raised by the boundary runner.
         */
        let caught: unknown;
        try {
          await runWaylandElectronBoundaryTest({
            appDir,
            nestedWaylandBinary: binaryPath,
            packageRoot: join(fixture.root, 'package', 'electron-infra', 'app-counter',),
            repoRoot: fixture.root,
            statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
            steps: [
              {
                commands: ['key x',],
                expected: {},
              },
            ],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect((caught as Error).message,).toContain('Control command failed: key x: no',);
        expect(await readFile(`${recordPath}.commands`, 'utf8',),).toContain(`screenshot ${join(
          fixture.root,
          'target',
          'window-test-evidence',
          'from-the-tests',
          `app-counter-${String(process.pid,)}`,
          'window.png',
        )}`,);
      },
    },),
    it({
      name: 'keeps the test\'s own error when the app still writes into its home as the folders are removed',
      timeout: boundaryTestTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-writing-', },);
        /**
         Existing staged app directory.
         */
        const appDir = join(fixture.root, 'app',);
        await mkdir(appDir, { recursive: true, },);
        /**
         File the stand-in writes the home folder it was given into.
         */
        const homeRecordPath = join(fixture.root, 'home.path',);
        /**
         Stand-in compositor that refuses the ping and leaves behind an app that goes on writing.
         */
        const binaryPath = join(fixture.root, 'monochromatic-nested-wayland-session',);
        await writeExecutableScript({
          path: binaryPath,
          source: compositorLeavingAWriterSource({ homeRecordPath, },),
        },);
        /**
         Error raised by the boundary runner.
         */
        let caught: unknown;
        try {
          await runWaylandElectronBoundaryTest({
            appDir,
            nestedWaylandBinary: binaryPath,
            packageRoot: fixture.root,
            repoRoot: fixture.root,
            statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
            steps: [],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect((caught as Error).message,).toContain('Control command failed: ping: no',);
        /**
         The home folder the harness gave the stand-in, which the harness removes.
         */
        const home = await readFile(homeRecordPath, 'utf8',);
        expect(existsSync(home,),).toBe(false,);
      },
    },),
    it({
      name: 'rejects a compositor binary that exists without execute permission',
      timeout: boundaryTestTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-nonexecutable-', },);
        /**
         Existing staged app directory.
         */
        const appDir = join(fixture.root, 'app',);
        await mkdir(appDir, { recursive: true, },);
        /**
         Present but non-executable compositor binary.
         */
        const binaryPath = join(fixture.root, 'monochromatic-nested-wayland-session',);
        await writeFile(binaryPath, 'not executable\n', 'utf8',);
        /**
         Error raised by the boundary runner.
         */
        let caught: unknown;
        try {
          await runWaylandElectronBoundaryTest({
            appDir,
            nestedWaylandBinary: binaryPath,
            packageRoot: fixture.root,
            statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
            steps: [],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('nested Wayland compositor binary',);
        expect((caught as Error).message,).toContain(binaryPath,);
      },
    },),
    it({
      name: 'waits for the nested compositor it signalled to exit before rejecting a failed step',
      timeout: boundaryTestTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-wayland-failure-exit-', },);
        /**
         Existing staged app directory.
         */
        const appDir = join(fixture.root, 'app',);
        await mkdir(appDir, { recursive: true, },);
        /**
         File the stand-in compositor writes its process id into.
         */
        const pidFilePath = join(fixture.root, 'child.pid',);
        /**
         Stand-in compositor that refuses the ping command and delays its own exit.
         */
        const binaryPath = join(fixture.root, 'monochromatic-nested-wayland-session',);
        await writeExecutableScript({
          path: binaryPath,
          source: failingCompositorStandInSource({ pidFilePath, },),
        },);
        /**
         Error raised by the boundary runner.
         */
        let caught: unknown;
        try {
          await runWaylandElectronBoundaryTest({
            appDir,
            nestedWaylandBinary: binaryPath,
            packageRoot: fixture.root,
            repoRoot: fixture.root,
            statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
            steps: [],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('Control command failed: ping: no',);
        /**
         Process id of the stand-in compositor the runner signalled.
         */
        const pid = Number(await readFile(pidFilePath, 'utf8',),);
        expect(pid,).toBeGreaterThan(0,);
        expect(childIsAlive({ pid, },),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: 'importing the package index',
  children: [
    it({
      name: 'creates no scratch directory before a fixture is requested',
      timeout: indexImportTimeoutMs,
      fn: async () => {
        await using fixture = await makeTestDirectory({ prefix: 'electron-infra-index-import-', },);
        /**
         Scratch path the child would create if importing the package had that side effect.
         */
        const scratchPath = join(fixture.root, 'test-scratch',);
        /**
         Built package entry the child imports.
         */
        const builtEntryUrl = new URL(
          '../dist/final/node/index.mjs',
          import.meta.url,
        ).href;
        /**
         Child program that imports the package entry and exits.
         */
        const child = spawn(
          process.execPath,
          [
            '--input-type=module',
            '--eval',
            `await import(${JSON.stringify(builtEntryUrl)});`,
          ],
          {
            env: {
              ...process.env,
              MONOCHROMATIC_TEST_SCRATCH: scratchPath,
            },
            stdio: [
              'ignore',
              'ignore',
              'inherit',
            ],
          },
        );
        /**
         Cleanup guard stopping the child if the import never ends.
         */
        await using childGuard = {
          async [Symbol.asyncDispose](): Promise<void> {
            if ((child.exitCode !== null) || (child.signalCode !== null))
              return;
            /**
             Exit event settlement before the guard ends.
             */
            const exited = once(
              child,
              'exit',
            );
            child.kill('SIGKILL',);
            await exited;
          },
        };
        /**
         Exit event payload of the importing child: code and signal.
         */
        const exitEvent = await once(
          child,
          'exit',
          { signal: AbortSignal.timeout(indexImportTimeoutMs,), },
        ) as readonly unknown[];

        expect(exitEvent[0],).toBe(0,);
        expect(existsSync(scratchPath,),).toBe(false,);
      },
    },),
  ],
},);
