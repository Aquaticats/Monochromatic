import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  copyFile,
  mkdir,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  DEFAULT_IO_WEIGHT,
  NOTIFICATION_LIBRARY_FILE_NAME,
  PERIOD_USEC,
  type Paths,
} from '../dist/final/node/index.mjs';
import {
  makeHost,
  TOOL_CGROUP_LEAF,
  writeMeminfo,
} from './test-fixture.ts';

/**
 Path of the watcher entry point.
 */
const WATCHER = join(import.meta.dirname, '..', 'dist', 'final', 'node', 'cpu-watch.mjs',);

/**
 Library the notification package's build made for this computer.
 */
const BUILT_LIBRARY = fileURLToPath(import.meta.resolve(
  `@monochromatic-dev/desktop-notification-core/native/${NOTIFICATION_LIBRARY_FILE_NAME}`,
),);

/**
 How long the smoke test lets the watcher run before stopping it, in milliseconds; two passes plus slack.
 */
const RUN_MS = 5_500;

/**
 How long a test waits for a line of the watcher: the memory alert takes three passes, two seconds apart.
 */
const LINE_DEADLINE_MS = 30_000;

/**
 Milliseconds between two looks for a line.
 */
const LOOK_EVERY_MS = 50;

/**
 How long one test that waits for an alert may take.
 */
const ALERT_TEST_TIMEOUT_MS = 90_000;

/**
 Thread count the smoke test's cap file asks for. The watcher refuses a count above the host's own, so this is one every
 host has; it also differs from the default, so the quota shows the watcher read the file.
 */
const CAP_THREADS = 1;

/**
 A bus address that leads nowhere. Every watcher a test starts gets it, and never the session's: without an address the
 notification library finds the person's real bus by itself.
 */
const NO_BUS = 'unix:path=/nonexistent/claude-cpu-cap-test-bus';

/**
 Total memory the alert tests' fixture host reports once its memory is short, in kB, and the sixteenth of it that stays
 available, so 93.75 percent is taken and the watcher's own limit is passed.
 */
const SHORT_MEMORY_TOTAL_KB = 67_108_864;

/**
 A running watcher and everything it has printed so far.
 */
type StartedWatcher = Readonly<{
  child: ChildProcess;
  printed: () => string;
}>;

/**
 The environment a watcher of a test gets: every path in the fixture, and a home, data and config folders of its own with a
 bus address that leads nowhere, so nothing it does reaches this computer's desktop or the person's settings.

 @param root - root of the fixture host
 
 @param paths - paths of the fixture host

 @returns environment of the watcher process
 */
function watcherEnvironment({
  root,
  paths,
}: Readonly<{
  root: string;
  paths: Paths;
}>,): Readonly<Record<string, string>> {
  /**
   Search path of this process, which the watcher needs no more than that of.
   */
  const { PATH: inheritedPath } = process.env;
  return {
    PATH: inheritedPath ?? '/usr/bin:/bin',
    HOME: join(root, 'home',),
    XDG_DATA_HOME: join(root, 'data',),
    XDG_CONFIG_HOME: join(root, 'config',),
    XDG_RUNTIME_DIR: join(root, 'runtime',),
    DBUS_SESSION_BUS_ADDRESS: NO_BUS,
    MONOCHROMATIC_LOG_FILE: 'off',
    CPU_WATCH_CAP_FILE: paths.capFile,
    CPU_WATCH_CGROUP_FILE: paths.cgroupFile,
    CPU_WATCH_IO_WEIGHT_FILE: paths.ioWeightFile,
    CPU_WATCH_IO_BFQ_WEIGHT_FILE: paths.ioBfqWeightFile,
    CPU_WATCH_HWMON_ROOT: paths.hwmonRoot,
    CPU_WATCH_PROC_ROOT: paths.procRoot,
    CPU_WATCH_SAMPLE_DIR: paths.sampleDir,
    CPU_WATCH_HOOK_CLAIMS_DIR: paths.hookClaimsDir,
  };
}

/**
 Starts a watcher and collects what it prints.

 @param watcher - bundle to run
 
 @param env - environment of the process

 @returns the process and a reader of its output
 */
function startWatcher({
  watcher,
  env,
}: Readonly<{
  watcher: string;
  env: Readonly<Record<string, string>>;
}>,): StartedWatcher {
  /**
   The watcher process.
   */
  const child = spawn(process.execPath, [watcher,], {
    env,
    stdio: ['ignore', 'pipe', 'pipe',],
  },);
  /**
   Everything the watcher printed, in arrival order.
   */
  const output: string[] = [];
  child.stdout?.on('data', function collectOut(chunk: Buffer,): void {
    output.push(chunk.toString(),);
  },);
  child.stderr?.on('data', function collectErr(chunk: Buffer,): void {
    output.push(chunk.toString(),);
  },);
  return {
    child,
    printed: function printed(): string {
      return output.join('',);
    },
  };
}

/**
 Waits for a line of a started watcher, with a deadline, so a line that never comes fails the test with what was printed
 instead of hanging it.

 @param started - the watcher
 
 @param words - words the line holds

 @throws Error when the deadline passes first
 */
async function waitForLine({
  started,
  words,
}: Readonly<{
  started: StartedWatcher;
  words: string;
}>,): Promise<void> {
  /**
   When to give up.
   */
  const end = performance.now() + LINE_DEADLINE_MS;
  while (!started.printed().includes(words,)) {
    if (performance.now() > end) {
      throw new Error(`no "${words}" within ${String(LINE_DEADLINE_MS,)} ms in ${started.printed()}`,);
    }
    // oxlint-disable-next-line no-await-in-loop -- each look has to come after the pause that follows the one before it
    await wait(LOOK_EVERY_MS,);
  }
}

/**
 Stops a started watcher the way its unit does.

 @param started - the watcher

 @returns its exit status
 */
async function stopWatcher(started: StartedWatcher,): Promise<unknown> {
  /**
   Settles when the watcher has ended.
   */
  const ended = once(started.child, 'exit',);
  started.child.kill('SIGTERM',);
  return (await ended)[0];
}

/**
 Copies the built watcher into a folder of the fixture host, which is how it stands outside the checkout.

 @param root - root of the fixture host

 @returns the copied bundle and the folder it stands in
 */
async function copyWatcher(root: string,): Promise<Readonly<{
  folder: string;
  watcher: string;
}>> {
  /**
   Folder holding the copy.
   */
  const folder = join(root, 'release',);
  await mkdir(folder, { recursive: true, },);
  /**
   The copied bundle.
   */
  const watcher = join(folder, 'cpu-watch.mjs',);
  await copyFile(WATCHER, watcher,);
  return {
    folder,
    watcher,
  };
}

await describe({
  name: 'cpu-watch',
  children: [
    it({
      name: 'starts on fixture paths, applies the cap, samples, and stops cleanly on SIGTERM',
      fn: async function runsAndStops() {
        /**
         Disposable host the watcher is pointed at.
         */
        await using host = await makeHost({ threads: String(CAP_THREADS,), cpuPressure: 0, },);
        const { root, paths, } = host;
        /**
         The watcher process with every path overridden to the fixture.
         */
        const started = startWatcher({
          watcher: WATCHER,
          env: watcherEnvironment({ root, paths, },),
        },);
        await wait(RUN_MS,);
        expect(await stopWatcher(started,),).toBe(0,);
        /**
         All output joined for substring checks.
         */
        const text = started.printed();
        expect(text,).toContain('WATCHER-STARTED',);
        expect(text,).toContain('CAP-APPLIED',);
        expect(text,).toContain('IO-WEIGHT-APPLIED',);
        expect(text,).toContain('WATCHER-STOPPED',);
        expect(await readFile(join(root, 'cgroup', TOOL_CGROUP_LEAF, 'cpu.max',), 'utf8',),).toBe(`${CAP_THREADS * PERIOD_USEC} ${PERIOD_USEC}`,);
        // Both weight files of the fixture were written; the live cgroup is never touched by this test.
        expect(await readFile(paths.ioBfqWeightFile, 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
        expect(await readFile(paths.ioWeightFile, 'utf8',),).toBe(`default ${DEFAULT_IO_WEIGHT}`,);
      },
    },),
    it({
      name: 'a watcher with no library beside it still watches, and its journal says why nothing is shown',
      timeout: ALERT_TEST_TIMEOUT_MS,
      fn: async function watchesWithoutTheLibrary() {
        await using host = await makeHost({ threads: String(CAP_THREADS,), cpuPressure: 0, },);
        const { root, paths, } = host;
        const { folder, watcher, } = await copyWatcher(root,);
        /**
         The watcher, told that any memory at all is short.
         */
        const started = startWatcher({
          watcher,
          env: {
            ...watcherEnvironment({ root, paths, },),
            CPU_WATCH_LIMIT_MEMORY_TAKEN_PERCENT: '0',
          },
        },);
        await waitForLine({ started, words: 'NOTIFICATION-NOT-SENT', },);
        expect(await stopWatcher(started,),).toBe(0,);
        /**
         Where the library would have to stand.
         */
        const libraryFile = join(folder, NOTIFICATION_LIBRARY_FILE_NAME,);
        expect(started.printed(),).toContain('NOTIFICATION-LIBRARY-NOT-OPENED',);
        expect(started.printed(),).toContain(`the library file ${libraryFile} cannot be opened`,);
        expect(started.printed(),).toContain('ALERT memory-taken-percent',);
        expect(started.printed(),).toContain('CAP-APPLIED',);
      },
    },),
    it({
      name: 'a started watcher keeps its library when an install removes its release, and still posts through it to the bus',
      timeout: ALERT_TEST_TIMEOUT_MS,
      fn: async function keepsItsLibrary() {
        await using host = await makeHost({ threads: String(CAP_THREADS,), cpuPressure: 0, },);
        const { root, paths, } = host;
        const { folder, watcher, } = await copyWatcher(root,);
        /**
         The library beside the copy.
         */
        const libraryFile = join(folder, NOTIFICATION_LIBRARY_FILE_NAME,);
        await copyFile(BUILT_LIBRARY, libraryFile,);
        /**
         The watcher, on a host whose memory is not short yet.
         */
        const started = startWatcher({
          watcher,
          env: watcherEnvironment({ root, paths, },),
        },);
        // The first pass comes after the library was opened.
        await waitForLine({ started, words: 'CAP-APPLIED', },);
        await rm(libraryFile,);
        await writeMeminfo({
          root,
          totalKb: SHORT_MEMORY_TOTAL_KB,
          availableKb: SHORT_MEMORY_TOTAL_KB / 16,
        },);
        await waitForLine({ started, words: 'NOTIFICATION-NOT-SENT', },);
        expect(await stopWatcher(started,),).toBe(0,);
        // The library answered, so it was still there: what failed is the bus, whose address leads nowhere.
        expect(started.printed(),).toContain('no notification service',);
        expect(started.printed(),).not.toContain('cannot be opened',);
        expect(started.printed(),).not.toContain('NOTIFICATION-LIBRARY-NOT-OPENED',);
      },
    },),
  ],
},);
