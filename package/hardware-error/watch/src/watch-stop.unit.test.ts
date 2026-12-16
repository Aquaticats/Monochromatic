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
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { createInterface, } from 'node:readline';
import { setTimeout as delay, } from 'node:timers/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  found,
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
        /**
         The state folder the child's watcher writes.
         */
        const stateDir = join(folder.path, 'state',);
        /**
         The config file the child reads: the watcher's own environment, and the recorded host.
         */
        const configPath = join(folder.path, 'config.json',);
        await writeFile(
          configPath,
          JSON.stringify({
            env: {
              HOME: folder.path,
              HARDWARE_ERROR_WATCH_STATE_DIR: stateDir,
              HARDWARE_ERROR_WATCH_INTERRUPTS_FILE: '/proc/interrupts',
              HARDWARE_ERROR_WATCH_MACHINE_CHECK_ROOT: '/sys/mc',
              HARDWARE_ERROR_WATCH_PCI_ROOT: '/sys/pci',
              HARDWARE_ERROR_WATCH_EDAC_ROOT: '/sys/edac',
              HARDWARE_ERROR_WATCH_PSTORE_ROOT: '/sys/pstore',
              HARDWARE_ERROR_WATCH_ACPI_TABLES_ROOT: '/sys/acpi',
              HARDWARE_ERROR_WATCH_BOOT_ID_FILE: '/proc/sys/kernel/random/boot_id',
              HARDWARE_ERROR_WATCH_PROC_STAT_FILE: '/proc/stat',
              HARDWARE_ERROR_WATCH_UPTIME_FILE: '/proc/uptime',
              HARDWARE_ERROR_WATCH_DMESG_RESTRICT_FILE: '/proc/restrict',
              HARDWARE_ERROR_WATCH_JOURNALCTL: '/bin/true',
              HARDWARE_ERROR_WATCH_BTRFS_ROOT: '/sys/btrfs',
              HARDWARE_ERROR_WATCH_ZPOOL_STATUS_COMMAND: '/bin/echo all pools are healthy',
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
              HOME: folder.path,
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
        expect(status.signalEnded,).toBe(false,);
        expect(status.status,).toEqual(found(0,),);
        // The last line the watcher said is its stop line, and nothing it logged after the stop put a line
        // after it.
        expect(said.at(-1,),).toBe(STOPPED_LINE,);
        expect(complaints.text,).toBe('',);
      },
      timeout: 60_000,
    },),
  ],
},);
