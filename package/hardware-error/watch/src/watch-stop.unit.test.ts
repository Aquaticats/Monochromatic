// The control for the watcher's answer to SIGTERM: it starts the watcher as a process of its own, whose
// handle it holds, sends that process the stop, and reads the last line the watcher says and the status it
// exits with. The watcher's stop path is the one place the unit depends on and no other control runs, and a
// process left behind would hold this machine's test scratch folder.
//
// The program it starts is `src/fixtures/watcher-as-a-child.ts`, which runs this package's watcher over a
// recorded host and a quiet journal, so this control reads no real machine and puts no notification on the
// screen.

import { spawn, } from 'node:child_process';
import {
  access,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { createInterface, } from 'node:readline';
import { setTimeout as delay, } from 'node:timers/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  found,
  isMissingFile,
  NOT_FOUND,
  type Found,
} from './found.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The child program this control starts, beside this test in the package.
 */
const CHILD = join(import.meta.dirname, 'fixtures', 'watcher-as-a-child.ts',);

/**
 The machine the child's watcher reads: this boot's clocks, a quiet interrupt table and one CPU's
 machine-check tree, with the poller running.
 */
const HOST: Readonly<Record<string, string>> = {
  '/proc/sys/kernel/random/boot_id': '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f\n',
  '/proc/stat': 'cpu 1 2 3\nbtime 1795947535\n',
  '/proc/uptime': '2562.16 70941.80\n',
  '/proc/interrupts': 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
  '/sys/mc/machinecheck0/check_interval': '300\n',
  '/sys/mc/machinecheck0/ignore_ce': '0\n',
  '/sys/mc/machinecheck0/umc_0/dram_ecc/error_count': '0\n',
};

/**
 The last line the watcher says before it ends, which is the line the control reads.
 */
const STOPPED_LINE = 'WATCHER-STOPPED received SIGTERM; nothing is watching until it restarts';

/**
 How long the control waits for the watcher to write its start lines before it ends the process it started.
 */
const START_DEADLINE_MS = 20_000;

/**
 How long the control waits for the watcher to end after its stop before it kills the process it started.
 */
const STOP_DEADLINE_MS = 20_000;

/**
 How often the control looks for the file a running command makes.
 */
const APPEAR_POLL_MS = 20;

/**
 What a watcher said and how it ended after the control stopped it.
 */
type StoppedWatcher = Readonly<{
  /** Every line it said, in order. */
  said: readonly string[];
  /** What it wrote to its standard error. */
  complaints: string;
  /** Status it exited with, or the absence when a signal ended it. */
  status: Found<number>;
  /** Whether a signal ended it. */
  signalEnded: boolean;
}>;

/**
 Waits until a file is there, which says the command that makes it is running.

 @param path - file the command makes

 @throws when the file is not there within the start deadline

 @example
 ```ts
 await appeared('/var/tmp/running',);
 ```
 */
async function appeared(path: string,): Promise<void> {
  /**
   When to give up looking.
   */
  const deadline = performance.now() + START_DEADLINE_MS;
  while (performance.now() < deadline) {
    try {
      /* oxlint-disable-next-line eslint/no-await-in-loop -- looking again for the file is the loop's own step. */
      await access(path,);
      return;
    } catch (error) {
      if (!isMissingFile(error,)) throw error;
    }
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause between two looks is the loop's own step. */
    await delay(APPEAR_POLL_MS,);
  }
  throw new Error(`the watcher never ran the command that makes ${path}`,);
}

/**
 Starts a watcher as a process of its own, stops it with SIGTERM and says how that went.

 @param folderPath - disposable folder for the watcher's config and state

 @param poolStatusCommand - command the watcher reads the pool's health with

 @param runningMarker - file that command makes once it runs; with it, the stop is sent while the command runs

 @returns what the watcher said and how it ended

 @example
 ```ts
 await stopAWatcher({ folderPath, poolStatusCommand: '/bin/echo all pools are healthy', },);
 ```
 */
async function stopAWatcher({
  folderPath,
  poolStatusCommand,
  runningMarker,
}: Readonly<{
  folderPath: string;
  poolStatusCommand: string;
  runningMarker?: string;
}>,): Promise<StoppedWatcher> {
  /**
   The state folder the child's watcher writes.
   */
  const stateDir = join(folderPath, 'state',);
  /**
   The config file the child reads: the watcher's own environment, and the recorded host.
   */
  const configPath = join(folderPath, 'config.json',);
  await writeFile(
    configPath,
    JSON.stringify({
      env: {
        HOME: folderPath,
        HARDWARE_ERROR_WATCH_STATE_DIR: stateDir,
        HARDWARE_ERROR_WATCH_INTERRUPTS_FILE: '/proc/interrupts',
        HARDWARE_ERROR_WATCH_MACHINE_CHECK_ROOT: '/sys/mc',
        HARDWARE_ERROR_WATCH_PCI_ROOT: '/sys/pci',
        HARDWARE_ERROR_WATCH_EDAC_ROOT: '/sys/edac',
        HARDWARE_ERROR_WATCH_ACPI_TABLES_ROOT: '/sys/acpi',
        HARDWARE_ERROR_WATCH_BOOT_ID_FILE: '/proc/sys/kernel/random/boot_id',
        HARDWARE_ERROR_WATCH_PROC_STAT_FILE: '/proc/stat',
        HARDWARE_ERROR_WATCH_UPTIME_FILE: '/proc/uptime',
        HARDWARE_ERROR_WATCH_DMESG_RESTRICT_FILE: '/proc/restrict',
        HARDWARE_ERROR_WATCH_JOURNALCTL: '/bin/true',
        HARDWARE_ERROR_WATCH_BTRFS_ROOT: '/sys/btrfs',
        HARDWARE_ERROR_WATCH_ZPOOL_STATUS_COMMAND: poolStatusCommand,
      },
      files: HOST,
    },),
    'utf8',
  );
  /**
   The watcher's process, which this control started and therefore owns.
   */
  const child = spawn(
    process.execPath,
    [
      CHILD,
      configPath,
    ],
    {
      // A disposable home and no session bus: the child asks no service manager for anything, and it
      // must not inherit the run's own address for one.
      env: {
        HOME: folderPath,
        PATH: '/usr/local/bin:/usr/bin:/bin',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Every line the child's watcher said, in the order it said them.
   */
  const said: string[] = [];
  /**
   Resolves once the watcher has written its start lines, which include the reset verdict, the last of
   them.
   */
  const started = Promise.withResolvers<void>();
  /**
   The child's standard output, one line at a time.
   */
  const lines = createInterface({
    input: child.stdout,
    crlfDelay: Infinity,
  },);
  lines.on(
    'line',
    function keep(line: string,) {
      said.push(line,);
      if (line.startsWith('RESET ',)) started.resolve();
    },
  );
  /**
   What the child wrote to its standard error, in a property so its handler carries it without a
   function-root `let`.
   */
  const complaints = { text: '', };
  child.stderr.setEncoding('utf8',);
  child.stderr.on(
    'data',
    function collect(chunk: string,) {
      complaints.text += chunk;
    },
  );
  /**
   The status and signal the child ends with, resolved once it has ended.
   */
  const ended = Promise.withResolvers<Readonly<{
    /**
     The status the child exited with, or the absence when a signal ended it.
     */
    status: Found<number>;
    /**
     Whether a signal ended it, which a clean exit is not.
     */
    signalEnded: boolean;
  }>>();
  child.once(
    'close',
    function closed(code, signal,) {
      // Node hands a signal's own name here when a signal ended the child, and nothing when it exited
      // on its own, which is what this control asks about.
      ended.resolve({
        status: code === null ? NOT_FOUND : found(code,),
        signalEnded: signal !== null,
      },);
    },
  );
  /**
   Ends the process this control started and closes its output on every path, so a failed assertion
   leaves no watcher running.
   */
  await using _owned = {
    async [Symbol.asyncDispose](): Promise<void> {
      if ((child.exitCode === null) && (child.signalCode === null)) {
        child.kill('SIGKILL',);
        await ended.promise;
      }
      lines.close();
    },
  };
  /**
   The wait for the watcher's start lines, bounded so a child that never starts does not hold this test.
   */
  const start = await Promise.race([
    started.promise,
    delay(START_DEADLINE_MS,).then(function timedOut() {
      return 'timeout';
    },),
  ],);
  expect(start,).not.toBe('timeout',);
  expect(child.exitCode,).toBeNull();
  if (runningMarker !== undefined) await appeared(runningMarker,);
  child.kill('SIGTERM',);
  /**
   Whether the watcher ended inside the deadline, or the control has to kill it.
   */
  const stopped = await Promise.race([
    ended.promise.then(function settled() {
      return 'ended';
    },),
    delay(STOP_DEADLINE_MS,).then(function stillRunning() {
      return 'running';
    },),
  ],);
  if (stopped === 'running') {
    // A watcher that does not answer its stop is killed here, so the deadline names a process the
    // control still owns and the assertion below says what happened.
    child.kill('SIGKILL',);
    await ended.promise;
  }
  expect(stopped,).toBe('ended',);
  /**
   How the child ended.
   */
  const status = await ended.promise;
  return {
    said,
    complaints: complaints.text,
    status: status.status,
    signalEnded: status.signalEnded,
  };
}

/**
 Asserts that a stopped watcher ended on its own with status 0, and that its stop line was the last it said.

 @param stopped - what the watcher said and how it ended

 @example
 ```ts
 expectStoppedCleanly(await stopAWatcher({ folderPath, poolStatusCommand, },),);
 ```
 */
function expectStoppedCleanly(stopped: StoppedWatcher,): void {
  expect(stopped.signalEnded,).toBe(false,);
  expect(stopped.status,).toEqual(found(0,),);
  // The last line the watcher said is its stop line, and nothing it logged after the stop put a line after it.
  expect(stopped.said
    .at(-1,),).toBe(STOPPED_LINE,);
  expect(stopped.complaints,).toBe('',);
}

await describe({
  name: 'the watcher\'s answer to SIGTERM',
  children: [
    it({
      name: 'says its last line and exits 0 when the process its parent owns is told to stop, and the control ends that process on every path',
      fn: async function stops() {
        /**
         This test's own disposable folder, which holds the child's config and its state folder.
         */
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-stop-',),);
        expectStoppedCleanly(await stopAWatcher({
          folderPath: folder.path,
          poolStatusCommand: '/bin/echo all pools are healthy',
        },),);
      },
      timeout: 60_000,
    },),
    it({
      name: 'says nothing of a failed source when the stop ends a command that was running',
      fn: async function stopsWhileRunning() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-stop-running-',),);
        /**
         The file the pool command makes once it runs.
         */
        const runningMarker = join(folder.path, 'pool-command-runs',);
        /**
         A pool command that says it runs and then never answers, so the stop finds it running.
         */
        const script = join(folder.path, 'pool-command.sh',);
        await writeFile(script, ': > "$1"\nexec sleep 30\n', 'utf8',);
        expectStoppedCleanly(await stopAWatcher({
          folderPath: folder.path,
          poolStatusCommand: `/bin/sh ${script} ${runningMarker}`,
          runningMarker,
        },),);
      },
      timeout: 60_000,
    },),
  ],
},);
