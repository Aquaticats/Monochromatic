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

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runBoundaryStep,
  runWaylandElectronBoundaryTest,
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
 Stand-in Node source for a compositor that answers every command successfully and exits
 after the quit reply.
 */
const successfulCompositorStandInSource = [
  "const { createServer } = await import('node:net');",
  "const socketIndex = process.argv.indexOf('--socket');",
  'const socketPath = process.argv[socketIndex + 1];',
  "const server = createServer(function handleConnection(connection) {",
  "  connection.setEncoding('utf8');",
  "  connection.once('data', function handleCommand(chunk) {",
  '    const command = String(chunk).trim();',
  "    if (command === 'quit') {",
  String.raw`      connection.end('ok\n', function exitAfterReply() {`,
  '        process.exit(0);',
  '      });',
  '      return;',
  '    }',
  String.raw`    connection.end('ok\n');`,
  '  });',
  '});',
  'server.listen(socketPath);',
].join('\n',);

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
 Ensures the host preconditions of the boundary runner hold for one test and returns a
 guard that puts the two environment variables back.

 @returns Disposable guard restoring the host environment.

 @example
 ```ts
 await using _hostEnvironment = provideWaylandHostEnvironment();
 ```
 */
function provideWaylandHostEnvironment(): { readonly [Symbol.asyncDispose]: () => Promise<void>; } {
  /**
   Value the process held before this test changed it.
   */
  const previousWaylandDisplay = process.env.WAYLAND_DISPLAY;
  /**
   Value the process held before this test changed it.
   */
  const previousXdgRuntimeDir = process.env.XDG_RUNTIME_DIR;

  if (previousWaylandDisplay === undefined)
    process.env.WAYLAND_DISPLAY = 'wayland-test';
  if (previousXdgRuntimeDir === undefined)
    process.env.XDG_RUNTIME_DIR = scratchRoot();

  return {
    [Symbol.asyncDispose](): Promise<void> {
      if (previousWaylandDisplay === undefined)
        delete process.env.WAYLAND_DISPLAY;
      else
        process.env.WAYLAND_DISPLAY = previousWaylandDisplay;
      if (previousXdgRuntimeDir === undefined)
        delete process.env.XDG_RUNTIME_DIR;
      else
        process.env.XDG_RUNTIME_DIR = previousXdgRuntimeDir;
      return Promise.resolve();
    },
  };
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
          source: successfulCompositorStandInSource,
        },);
        /**
         Restores the host environment after the runner reads it.
         */
        await using _hostEnvironment = provideWaylandHostEnvironment();
        await runWaylandElectronBoundaryTest({
          packageRoot,
          statePathEnvironmentVariable: 'ELECTRON_INFRA_TEST_STATE',
          steps: [],
        },);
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
         Restores the host environment after the runner reads it.
         */
        await using _hostEnvironment = provideWaylandHostEnvironment();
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
         Restores the host environment after the runner reads it.
         */
        await using _hostEnvironment = provideWaylandHostEnvironment();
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
