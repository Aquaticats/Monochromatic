import {
  settleWithin,
  wait,
} from '@monochromatic-dev/async-time-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  type DisposableTempDir,
  symlink,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import type { EventEmitter, } from 'node:events';
import {
  basename,
  join,
} from 'node:path';
import {
  Child,
  NO_CHILD,
} from '../dist/final/node/index.mjs';

/**
 One captured logger call; carries the level and fully tagged message.
 */
type LogEntry = {
  readonly level: keyof Logger;
  readonly message: string;
};

/**
 Capturing logger plus a promise-based wait for the next matching entry.
 */
type CapturingLogger = {
  readonly entries: LogEntry[];
  readonly logger: Logger;
  readonly waitFor: (
    predicate: (entry: LogEntry,) => boolean,
  ) => Promise<void>;
};

/**
 Builds a logger that stores every call and resolves waiters on matching entries.
 
 @returns captured entries, the logger to inject, and a waiter
 
 @example
 ```ts
 const capture = makeCapturingLogger();
 await waitForEntry(capture, entry => entry.level === 'error');
 ```
 */
function makeCapturingLogger(): CapturingLogger {
  const entries: LogEntry[] = [];
  /**
   Pending waiters, removed as each matching entry arrives.
   */
  const waiters: {
    readonly predicate: (entry: LogEntry,) => boolean;
    readonly resolve: () => void;
  }[] = [];

  /**
   Stores an entry and wakes every waiter its predicate accepts.
   
   @param level - logger level that produced the entry
   
   @param message - fully tagged message text
   */
  function record(
    level: keyof Logger,
    message: string,
  ): void {
    const entry: LogEntry = {
      level,
      message,
    };
    entries.push(entry,);
    const pending = waiters.splice(0,);
    for (const waiter of pending) {
      if (waiter.predicate(entry,))
        waiter.resolve();
      else
        waiters.push(waiter,);
    }
  }

  /**
   Waits until a matching entry is recorded or was already stored.
   
   @param predicate - test over each entry
   
   @returns promise resolving once a match exists
   */
  function waitFor(
    predicate: (entry: LogEntry,) => boolean,
  ): Promise<void> {
    if (entries.some(predicate,))
      return Promise.resolve();
    const {
      promise,
      resolve,
    } = Promise.withResolvers<void>();
    waiters.push({
      predicate,
      resolve,
    },);
    return promise;
  }

  const logger: Logger = {
    debug: function debug(message: string,): void {
      record('debug', message,);
    },
    error: function error(message: string,): void {
      record('error', message,);
    },
    fatal: function fatal(message: string,): void {
      record('fatal', message,);
    },
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
    info: function info(message: string,): void {
      record('info', message,);
    },
    trace: function trace(message: string,): void {
      record('trace', message,);
    },
    warn: function warn(message: string,): void {
      record('warn', message,);
    },
  };

  return {
    entries,
    logger,
    waitFor,
  };
}

/**
 Bound on a log entry arriving from a real spawn event.
 */
const LOG_DEADLINE_MS = 3_000;

/**
 Command name reserved for the missing-command test; nothing on PATH matches it.
 */
const MISSING_COMMAND = 'watch-restart-missing-command-7021';

/**
 Mode of a fixture file that exists but may not be executed.
 */
const NON_EXECUTABLE_MODE = 0o644;

/**
 Made-up error text for the post-spawn error branch; stands for no real
 program's output and only exercises the listener after spawn.
 */
const POST_SPAWN_ERROR_TEXT = 'synthetic post-spawn error';

/**
 Creates a scratch directory under the test harness scratch root.
 
 @returns disposable temp directory
 
 @example
 ```ts
 await using directory = await makeTmpDir();
 ```
 */
async function makeTmpDir(): Promise<DisposableTempDir> {
  return mkdtempDisposable(join(scratchRoot(), 'watch-restart-spawn-failure-',),);
}

/**
 Waits for a matching logger entry within {@link LOG_DEADLINE_MS}.
 
 @param capture - capturing logger to watch
 
 @param predicate - test selecting the expected entry
 */
async function waitForEntry(
  capture: CapturingLogger,
  predicate: (entry: LogEntry,) => boolean,
): Promise<void> {
  const outcome = await settleWithin({
    promise: capture.waitFor(predicate,),
    ms: LOG_DEADLINE_MS,
  },);
  expect(outcome,).toBe('settled',);
}

/**
 Entries logged at the error level.
 
 @param capture - capturing logger to filter
 
 @returns captured error entries
 */
function errorEntries(capture: CapturingLogger,): LogEntry[] {
  return capture.entries.filter(function isError(entry,) {
    return entry.level === 'error';
  },);
}

/**
 Entries whose message announces a successful spawn.
 
 @param capture - capturing logger to filter
 
 @returns captured spawn announcements
 */
function spawnedEntries(capture: CapturingLogger,): LogEntry[] {
  return capture.entries.filter(function announcesSpawn(entry,) {
    return entry.message.includes('spawned pid=');
  },);
}

/**
 Stops a child ignoring teardown errors so one failed assertion does not leak a process.
 
 @param child - child manager to stop
 
 @returns promise resolved after stop attempts to settle
 */
async function stopQuietly(child: Child,): Promise<void> {
  await wait(0,);
  try {
    await child.stop();
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
  }
}

/**
 Wraps a child manager in an async disposable that stops it when the test scope ends.
 
 @param child - child manager to stop at scope end
 
 @returns async disposable tied to the child manager
 
 @example
 ```ts
 await using _childCleanup = disposableChild(child,);
 ```
 */
function disposableChild(child: Child,): { [Symbol.asyncDispose]: () => Promise<void>; } {
  return {
    /**
     Stops the child when the test scope ends.
     
     @returns promise resolved once stop settles
     */
    async [Symbol.asyncDispose](): Promise<void> {
      await stopQuietly(child,);
    },
  };
}

await describe({
  name: 'Child spawn failure',
  children: [
    it({
      name: 'missing command logs one not-found line, no spawn line, and returns to idle',
      fn: async function missingCommand() {
        const capture = makeCapturingLogger();
        const child = new Child({
          command: MISSING_COMMAND,
          processGroup: false,
          logger: capture.logger,
        },);

        await using _childCleanup = disposableChild(child,);
        await child.start();
        await waitForEntry(capture, function isError(entry,) {
          return entry.level === 'error';
        },);

        expect(child.state,).toBe('idle',);
        const errors = errorEntries(capture,);
        expect(errors,).toHaveLength(1,);
        expect(errors[0]?.message,).toContain(MISSING_COMMAND,);
        expect(errors[0]?.message,).toContain('not found',);
        expect(spawnedEntries(capture,),).toHaveLength(0,);
      },
      timeout: 10_000,
    },),
    it({
      name: 'file that exists but may not be run logs one refusal line and no spawn line',
      fn: async function notExecutable() {
        await using directory = await makeTmpDir();
        const toolPath = join(directory.path, 'tool',);
        await writeFile(
          toolPath,
          '#!/bin/sh\necho should-not-run\n',
        );
        await chmod(toolPath, NON_EXECUTABLE_MODE,);
        const capture = makeCapturingLogger();
        const child = new Child({
          command: toolPath,
          processGroup: false,
          logger: capture.logger,
        },);

        await using _childCleanup = disposableChild(child,);
        await child.start();
        await waitForEntry(capture, function isError(entry,) {
          return entry.level === 'error';
        },);

        expect(child.state,).toBe('idle',);
        const errors = errorEntries(capture,);
        expect(errors,).toHaveLength(1,);
        expect(errors[0]?.message,).toContain(toolPath,);
        expect(errors[0]?.message,).toContain('not allowed to run',);
        expect(spawnedEntries(capture,),).toHaveLength(0,);
      },
      timeout: 10_000,
    },),
    it({
      name: 'folder passed as the command names it as a folder and points to --watch',
      fn: async function folderAsCommand() {
        await using directory = await makeTmpDir();
        const folderPath = join(directory.path, 'watched',);
        await mkdir(folderPath,);
        const capture = makeCapturingLogger();
        const child = new Child({
          command: folderPath,
          processGroup: false,
          logger: capture.logger,
        },);

        await using _childCleanup = disposableChild(child,);
        await child.start();
        await waitForEntry(capture, function isError(entry,) {
          return entry.level === 'error';
        },);

        expect(child.state,).toBe('idle',);
        const errors = errorEntries(capture,);
        expect(errors,).toHaveLength(1,);
        expect(errors[0]?.message,).toContain(folderPath,);
        expect(errors[0]?.message,).toContain('is a directory',);
        expect(errors[0]?.message,).toContain('--watch',);
        expect(spawnedEntries(capture,),).toHaveLength(0,);
      },
      timeout: 10_000,
    },),
    it({
      name: 'folder given by its bare name is named as a folder too, though it is looked up as a program',
      fn: async function bareFolderNameAsCommand() {
        // The tests run in the package folder, which holds the folder of this file.
        const folderName = basename(import.meta.dirname,);
        const capture = makeCapturingLogger();
        const child = new Child({
          command: folderName,
          processGroup: false,
          logger: capture.logger,
        },);

        await using _childCleanup = disposableChild(child,);
        await child.start();
        await waitForEntry(capture, function isError(entry,) {
          return entry.level === 'error';
        },);

        expect(child.state,).toBe('idle',);
        const errors = errorEntries(capture,);
        expect(errors,).toHaveLength(1,);
        expect(errors[0]?.message,).toContain(`"${folderName}"`,);
        expect(errors[0]?.message,).toContain('is a directory',);
        expect(errors[0]?.message,).toContain('--watch',);
        expect(spawnedEntries(capture,),).toHaveLength(0,);
      },
      timeout: 10_000,
    },),
    it({
      name: 'command that vanishes between two restarts logs one not-found line and starts again when restored',
      fn: async function vanishesBetweenRestarts() {
        await using directory = await makeTmpDir();
        const linkPath = join(directory.path, 'node-link',);
        await symlink(process.execPath, linkPath,);
        const capture = makeCapturingLogger();
        const child = new Child({
          command: linkPath,
          args: [
            '-e',
            'setInterval(() => {}, 1000);',
          ],
          processGroup: false,
          logger: capture.logger,
        },);

        await using _childCleanup = disposableChild(child,);
        await child.start();
        await waitForEntry(capture, function sawSpawn(entry,) {
          return entry.message.includes('spawned pid=');
        },);
        expect(spawnedEntries(capture,),).toHaveLength(1,);

        await unlink(linkPath,);
        await child.restart();
        await waitForEntry(capture, function sawRestartFailure(entry,) {
          return (entry.level === 'error')
            && entry.message.includes('not found');
        },);

        expect(child.state,).toBe('idle',);
        const errors = errorEntries(capture,);
        expect(errors,).toHaveLength(1,);
        expect(errors[0]?.message,).toContain(linkPath,);
        expect(spawnedEntries(capture,),).toHaveLength(1,);

        await symlink(process.execPath, linkPath,);
        await child.start();
        await waitForEntry(capture, function sawSecondSpawn(entry,) {
          return entry.message.includes('spawned pid=');
        },);
        expect(spawnedEntries(capture,),).toHaveLength(2,);
      },
      timeout: 15_000,
    },),
    it({
      name: 'error after spawn is logged as a failed command and keeps the child tracked',
      fn: async function postSpawnError() {
        const capture = makeCapturingLogger();
        const child = new Child({
          command: process.execPath,
          args: [
            '-e',
            'setInterval(() => {}, 1000);',
          ],
          processGroup: false,
          logger: capture.logger,
        },);

        await using _childCleanup = disposableChild(child,);
        await child.start();
        await waitForEntry(capture, function sawSpawn(entry,) {
          return entry.message.includes('spawned pid=');
        },);
        const { current, } = child;
        if (current === NO_CHILD)
          throw new Error('expected a running child after spawn',);
        (current as unknown as EventEmitter).emit('error', new Error(POST_SPAWN_ERROR_TEXT,),);
        await waitForEntry(capture, function sawFailure(entry,) {
          return entry.level === 'error';
        },);

        expect(child.state,).toBe('running',);
        expect(child.current,).toBe(current,);
        const errors = errorEntries(capture,);
        expect(errors,).toHaveLength(1,);
        expect(errors[0]?.message,).toContain(process.execPath,);
        expect(errors[0]?.message,).toContain(POST_SPAWN_ERROR_TEXT,);
        expect(spawnedEntries(capture,),).toHaveLength(1,);
      },
      timeout: 15_000,
    },),
  ],
},);
