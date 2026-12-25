// The control for the whole way from a finding to the desktop, through the file the installed unit runs.
// `src/bin/watch.ts` is started as a process of its own, on a private bus with a recording notification
// service, with a stand-in journalctl and a recorded host, and each test reads the calls the service got.
//
// The watcher's home, data and config folders are disposable, and its bus address is the private bus's or one
// that leads nowhere, so nothing it posts reaches this account's desktop.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';
import {
  NO_BUS,
  startRecordingService,
  type RecordedCall,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import { buildRustPrograms, } from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { classifyRecord, } from './classify.ts';
import {
  BYTES_PER_KIBIBYTE,
  MICROSECONDS_PER_MILLISECOND,
} from './constants.ts';
import {
  CONTAINER_ABORT_RECORD,
  SEGFAULT_LINE,
} from './fixtures/journal-lines.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { JournalRecord, } from './types.ts';

/**
 The file the installed unit runs.
 */
const ENTRY = join(import.meta.dirname, 'bin', 'watch.ts',);

/**
 The unit that runs it, which holds the memory cap.
 */
const UNIT = join(import.meta.dirname, '..', 'systemd', 'hardware-error-watch.service',);

/**
 Findings the log of the owner's machine held on 2026-12-25 (`wc --lines` of `matches.jsonl`), so the control
 of an old log reads one of the size the watcher really meets.
 */
const LOGGED_FINDINGS = 5_785;

/**
 How long one wait for the watcher or the service may take before the test says what is missing.
 */
const WAIT_DEADLINE_MS = 30_000;

/**
 How long between two looks while waiting.
 */
const POLL_MS = 20;

/**
 How long one test may take: its waits, and the start of a watcher that reads a long log first.
 */
const TEST_TIMEOUT_MS = 120_000;

/**
 A machine check as `print_mce` writes it: a stand-in, because this machine has had none.
 */
const MACHINE_CHECK: JournalRecord = {
  message: 'mce: [Hardware Error]: CPU 3: Machine Check: 0 Bank 13: be00000000000000',
  transport: 'kernel',
  at: '2026-11-29T11:30:00.000Z',
};

/**
 A second machine check, on another CPU at a later moment, which no log holds.
 */
const LATER_MACHINE_CHECK: JournalRecord = {
  message: 'mce: [Hardware Error]: CPU 7: Machine Check: 0 Bank 5: bea0000000000108',
  transport: 'kernel',
  at: '2026-11-29T12:45:00.000Z',
};

/**
 The hints the watcher's notifications are told apart by.
 */
const HARDWARE_ERRORS = 'monochromatic-hardware-errors';

/**
 The channel of a symptom.
 */
const PROGRAM_CRASHES = 'monochromatic-program-crashes';

/**
 The Rust programs of the notification package's own tests, the recording service among them.
 */
const programs = await buildRustPrograms();

/**
 One line as `journalctl --output=json` prints a record.

 @param record - the record

 @returns the line

 @example
 ```ts
 journalLine(SEGFAULT_LINE,);
 ```
 */
function journalLine(record: JournalRecord,): string {
  return JSON.stringify({
    MESSAGE: record.message,
    _TRANSPORT: record.transport,
    __REALTIME_TIMESTAMP: String(Date.parse(record.at,) * MICROSECONDS_PER_MILLISECOND,),
  },);
}

/**
 One line of the matches log, as the watcher writes a finding it read from the journal.

 @param record - the journal record the finding was read from

 @param screen - what the finding did with the screen

 @returns the line

 @example
 ```ts
 loggedLine({ record: MACHINE_CHECK, screen: 'critical', },);
 ```
 */
function loggedLine({
  record,
  screen,
}: Readonly<{
  record: JournalRecord;
  screen: 'critical' | 'counted';
}>,): string {
  /**
   What the classifier makes of the record.
   */
  const classification = classifyRecord(record,);
  if (!classification.found) throw new Error(`the classifier reads no sign in: ${record.message}`,);
  return JSON.stringify({
    ...classification.value,
    at: new Date(record.at,).toISOString(),
    message: record.message,
    source: 'journal',
    screen,
  },);
}

/**
 Everything one watcher process reads and writes, under one disposable folder.
 */
type Machine = Readonly<{
  /**
   The folder.
   */
  folder: string;
  /**
   The matches log the watcher appends to.
   */
  matchesLog: string;
  /**
   The environment the watcher is given, bus address aside.
   */
  env: Readonly<Record<string, string>>;
  /**
   Lets the stand-in's follower print its records.
   */
  release: () => Promise<void>;
  /**
   Whether the watcher has started to follow the journal, which it does once its start is done.
   */
  isFollowing: () => Promise<boolean>;
}>;

/**
 Records a host and writes a stand-in journalctl under one folder.

 @param folder - the disposable folder

 @param since - records the start's read of the last two days gets

 @param followed - records the follower gets once it is released

 @returns the environment a watcher reads all of this from, and the stand-in's two controls

 @example
 ```ts
 const machine = await machineUnder({ folder, since: [MACHINE_CHECK,], followed: [], },);
 ```
 */
async function machineUnder({
  folder,
  since,
  followed,
}: Readonly<{
  folder: string;
  since: readonly JournalRecord[];
  followed: readonly JournalRecord[];
}>,): Promise<Machine> {
  /**
   Where each part of the recorded machine is.
   */
  const at = {
    home: join(folder, 'home',),
    data: join(folder, 'data',),
    config: join(folder, 'config',),
    state: join(folder, 'state',),
    machineCheck: join(folder, 'mc',),
    empty: join(folder, 'empty',),
    journal: join(folder, 'journalctl',),
  };
  await Promise.all(
    [at.home, at.data, at.config, at.state, join(at.machineCheck, 'machinecheck0',), at.empty,].map(
      async function make(path,) {
        await mkdir(path, { recursive: true, },);
      },
    ),
  );
  /**
   The files of the recorded machine, with their text.
   */
  const files: readonly (readonly [string, string,])[] = [
    ['interrupts', 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',],
    ['mc/machinecheck0/check_interval', '300\n',],
    ['mc/machinecheck0/ignore_ce', '0\n',],
    // The watcher only compares this text, so the test's own words stand for a boot id.
    ['boot_id', 'the-one-boot-of-this-test\n',],
    ['stat', 'cpu 1 2 3\nbtime 1795947535\n',],
    ['uptime', '2562.16 70941.80\n',],
    ['dmesg_restrict', '1\n',],
    ['since.jsonl', since.map((record,) => `${journalLine(record,)}\n`).join('',),],
    ['follow.jsonl', followed.map((record,) => `${journalLine(record,)}\n`).join('',),],
    [
      'journalctl',
      // A stand-in for journalctl: the start's read gets one file, and the follower gets the other once the
      // test has made the release file. Its own folder is read from its path, so no path is written into it.
      // It gives up after a minute, so a test that failed leaves no shell waiting.
      `#!/bin/sh
here=$(dirname -- "$0")
case "$*" in
  *--follow*)
    : > "$here/following"
    looks=0
    while [ ! -e "$here/release" ] && [ "$looks" -lt 600 ]; do
      sleep 0.1
      looks=$((looks + 1))
    done
    [ -e "$here/release" ] || exit 1
    cat "$here/follow.jsonl"
    exec sleep 30
    ;;
  *--since=*) cat "$here/since.jsonl" ;;
esac
`,
    ],
  ];
  await Promise.all(files.map(async function record([name, text,],) {
    await writeFile(join(folder, name,), text, 'utf8',);
  },),);
  await chmod(at.journal, 0o700,);
  return {
    folder,
    matchesLog: join(at.state, 'matches.jsonl',),
    env: {
      PATH: '/usr/local/bin:/usr/bin:/bin',
      HOME: at.home,
      XDG_DATA_HOME: at.data,
      XDG_CONFIG_HOME: at.config,
      HARDWARE_ERROR_WATCH_STATE_DIR: at.state,
      HARDWARE_ERROR_WATCH_INTERRUPTS_FILE: join(folder, 'interrupts',),
      HARDWARE_ERROR_WATCH_MACHINE_CHECK_ROOT: at.machineCheck,
      HARDWARE_ERROR_WATCH_PCI_ROOT: at.empty,
      HARDWARE_ERROR_WATCH_BTRFS_ROOT: at.empty,
      HARDWARE_ERROR_WATCH_EDAC_ROOT: join(folder, 'no-edac',),
      HARDWARE_ERROR_WATCH_ACPI_TABLES_ROOT: join(folder, 'no-acpi',),
      HARDWARE_ERROR_WATCH_BOOT_ID_FILE: join(folder, 'boot_id',),
      HARDWARE_ERROR_WATCH_PROC_STAT_FILE: join(folder, 'stat',),
      HARDWARE_ERROR_WATCH_UPTIME_FILE: join(folder, 'uptime',),
      HARDWARE_ERROR_WATCH_DMESG_RESTRICT_FILE: join(folder, 'dmesg_restrict',),
      HARDWARE_ERROR_WATCH_JOURNALCTL: at.journal,
      HARDWARE_ERROR_WATCH_ZPOOL_STATUS_COMMAND: '/bin/echo all pools are healthy',
    },
    release: async function release(): Promise<void> {
      await writeFile(join(folder, 'release',), '', 'utf8',);
    },
    isFollowing: async function isFollowing(): Promise<boolean> {
      return (await readdir(folder,)).includes('following',);
    },
  };
}

/**
 Waits until a question answers yes.

 @param what - what is waited for, which the failure names

 @param ask - the question

 @throws when the deadline passes first

 @example
 ```ts
 await until({ what: 'the follower', ask: machine.isFollowing, },);
 ```
 */
async function until({
  what,
  ask,
}: Readonly<{
  what: string;
  ask: () => Promise<boolean>;
}>,): Promise<void> {
  /**
   When to give up.
   */
  const deadline = performance.now() + WAIT_DEADLINE_MS;
  while (performance.now() < deadline) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- asking again is the loop's own step. */
    if (await ask()) return;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause between two questions is the loop's own step. */
    await delay(POLL_MS,);
  }
  throw new Error(`${what} did not happen within ${String(WAIT_DEADLINE_MS,)} ms`,);
}

/**
 Starts the watcher's entry point over a recorded machine, and ends it when its scope ends.

 @param machine - what the watcher reads and writes

 @param address - the bus it posts on, never the session's

 @returns the running watcher: what it has said, its process number, and its stop

 @example
 ```ts
 await using watcher = startWatcher({ machine, address: NO_BUS, },);
 ```
 */
function startWatcher({
  machine,
  address,
}: Readonly<{
  machine: Machine;
  address: string;
}>,): Readonly<{
  said: () => string;
  pid: number;
  stop: () => Promise<Found<number>>;
  [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The watcher's process, started the way the unit starts it: `node` and the file.
   */
  const child = spawn(
    process.execPath,
    [ENTRY,],
    {
      env: {
        ...machine.env,
        DBUS_SESSION_BUS_ADDRESS: address,
      },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  /**
   Settles with the status once the process has ended.
   */
  const ended = once(child, 'close',);
  /**
   Everything the watcher wrote, in a property so the handlers carry it without a function-root `let`.
   */
  const written = { text: '', };
  for (const stream of [child.stdout, child.stderr,]) {
    stream.setEncoding('utf8',);
    stream.on(
      'data',
      function collect(chunk: string,) {
        written.text += chunk;
      },
    );
  }
  if (child.pid === undefined) throw new Error('the watcher was not started',);
  return {
    said: () => written.text,
    pid: child.pid,
    stop: async function stop(): Promise<Found<number>> {
      child.kill('SIGTERM',);
      await until({
        what: `the watcher's end after SIGTERM; it said:\n${written.text}`,
        ask: async () => (child.exitCode !== null) || (child.signalCode !== null),
      },);
      await ended;
      return child.exitCode === null ? NOT_FOUND : found(child.exitCode,);
    },
    [Symbol.asyncDispose]: async function end(): Promise<void> {
      if ((child.exitCode === null) && (child.signalCode === null)) child.kill('SIGKILL',);
      await ended;
    },
  };
}

/**
 What the tests compare of each recorded call: what the desktop is told, the body aside.

 @param calls - the calls the service recorded

 @returns those fields, in the order of the titles so that the order of two posts does not matter

 @example
 ```ts
 expect(told(await service.calls(),),).toHaveLength(1,);
 ```
 */
function told(calls: readonly RecordedCall[],) {
  return calls
    .map(function fields(call,) {
      return {
        appName: call.appName,
        summary: call.summary,
        urgency: call.urgency,
        channel: call.channel,
        expireTimeout: call.expireTimeout,
      };
    },)
    .toSorted((first, second,) => first.summary.localeCompare(second.summary,));
}

/**
 What a machine check is posted as: critical, and never expiring.
 */
const POSTED_MACHINE_CHECK = {
  appName: 'Hardware error watch',
  summary: 'Hardware error: machine-check',
  urgency: 2,
  channel: HARDWARE_ERRORS,
  expireTimeout: 0,
} as const;

/**
 One field of a process's status, in kibibytes.

 @param pid - the process

 @param field - the field's name

 @returns the number the kernel gives

 @example
 ```ts
 await statusKibibytes({ pid, field: 'VmRSS', },);
 ```
 */
async function statusKibibytes({
  pid,
  field,
}: Readonly<{
  pid: number;
  field: 'VmRSS' | 'VmHWM';
}>,): Promise<number> {
  /**
   The status file's line for the field.
   */
  const line = (await readFile(`/proc/${String(pid,)}/status`, 'utf8',))
    .split('\n',)
    .find((candidate,) => candidate.startsWith(`${field}:`,));
  if (line === undefined) throw new Error(`no ${field} in the status of the watcher`,);
  // The kernel prints the field's name, spaces, the number and its unit.
  return Number(line.slice(field.length + 1, line.lastIndexOf('kB',),).trim(),);
}

/**
 The unit's memory cap, in kibibytes.

 @returns the number `MemoryMax=` gives in mebibytes, turned into kibibytes

 @example
 ```ts
 await unitCapKibibytes();
 ```
 */
async function unitCapKibibytes(): Promise<number> {
  /**
   The unit's line that sets the cap.
   */
  const line = (await readFile(UNIT, 'utf8',))
    .split('\n',)
    .find((candidate,) => candidate.startsWith('MemoryMax=',));
  if ((line === undefined) || (!line.endsWith('M',))) throw new Error('the unit sets no MemoryMax in mebibytes',);
  return Number(line.slice('MemoryMax='.length, -1,),) * BYTES_PER_KIBIBYTE;
}

await describe({
  name: 'the watcher\'s notifications, read on a private bus',
  // One watcher at a time: each test writes a stand-in program and starts it, and a program another process
  // still holds open for writing cannot be run.
  concurrency: 1,
  children: [
    it({
      name: 'posts hard evidence critical and staying on Hardware errors, a symptom on Program crashes, which is made without a pop-up, and nothing for a counted abort',
      timeout: TEST_TIMEOUT_MS,
      fn: async function posted() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'posts-',),);
        /**
         The recorded machine: a machine check the start reads, and an abort and a segfault the follower reads.
         */
        const machine = await machineUnder({
          folder: folder.path,
          since: [MACHINE_CHECK,],
          followed: [CONTAINER_ABORT_RECORD, SEGFAULT_LINE,],
        },);
        await machine.release();
        await using service = await startRecordingService({
          program: programs.recordingService,
          args: ['--plasma',],
        },);
        await using watcher = startWatcher({
          machine,
          address: service.address,
        },);
        await until({
          what: 'two notifications',
          ask: async () => (await service.calls()).length >= 2,
        },);
        expect(await watcher.stop(),).toEqual(found(0,),);
        /**
         Every call of the whole run, the watcher having ended.
         */
        const calls = await service.calls();
        expect(told(calls,),).toEqual([
          POSTED_MACHINE_CHECK,
          {
            appName: 'Hardware error watch',
            summary: 'Symptom: process-fault',
            urgency: 1,
            channel: PROGRAM_CRASHES,
            expireTimeout: -1,
          },
        ],);
        expect(calls.find((call,) => call.channel === HARDWARE_ERRORS)?.body,).toContain(MACHINE_CHECK.message,);
        expect(calls.find((call,) => call.channel === PROGRAM_CRASHES)?.body,).toContain(SEGFAULT_LINE.message,);
        expect(watcher.said(),).not.toContain('NOTIFY-FAILED',);
        // Both channels are there with the titles System Settings lists them by, and only the crashes' one is
        // made without a pop-up.
        expect(await readFile(join(folder.path, 'data', 'knotifications6', `${HARDWARE_ERRORS}.notifyrc`,), 'utf8',),)
          .toContain('Name=Hardware errors\n',);
        expect(await readFile(join(folder.path, 'data', 'knotifications6', `${PROGRAM_CRASHES}.notifyrc`,), 'utf8',),)
          .toContain('Name=Program crashes\n',);
        /**
         The switches Plasma reads.
         */
        const switches = await readFile(join(folder.path, 'config', 'plasmanotifyrc',), 'utf8',);
        expect(switches,).toContain(`[Services][${PROGRAM_CRASHES}]\nShowPopups=false`,);
        expect(switches,).not.toContain(HARDWARE_ERRORS,);
      },
    },),
    it({
      name: 'posts nothing a long log already holds, posts what is new, and stays under the unit\'s memory cap with the library loaded',
      timeout: TEST_TIMEOUT_MS,
      fn: async function oldLog() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'posts-old-log-',),);
        /**
         The recorded machine: the start reads a machine check the log holds as its oldest line, and the
         follower reads one the log does not hold.
         */
        const machine = await machineUnder({
          folder: folder.path,
          since: [MACHINE_CHECK,],
          followed: [LATER_MACHINE_CHECK,],
        },);
        /**
         The log an earlier watcher left: the machine check first, then aborts that were counted, each of its
         own moment.
         */
        const older = [
          loggedLine({
            record: MACHINE_CHECK,
            screen: 'critical',
          },),
          ...Array.from(
            { length: LOGGED_FINDINGS - 1, },
            function abort(_element, index,) {
              return loggedLine({
                record: {
                  ...CONTAINER_ABORT_RECORD,
                  at: new Date(Date.parse(CONTAINER_ABORT_RECORD.at,) + index,).toISOString(),
                },
                screen: 'counted',
              },);
            },
          ),
        ];
        await writeFile(machine.matchesLog, `${older.join('\n',)}\n`, 'utf8',);
        await using service = await startRecordingService({ program: programs.recordingService, },);
        await using watcher = startWatcher({
          machine,
          address: service.address,
        },);
        await until({
          what: 'the follower of the watcher',
          ask: machine.isFollowing,
        },);
        /**
         Resident memory before anything was posted, so before the library was opened.
         */
        const before = await statusKibibytes({
          pid: watcher.pid,
          field: 'VmRSS',
        },);
        await machine.release();
        await until({
          what: 'a notification',
          ask: async () => (await service.calls()).length > 0,
        },);
        /**
         Resident memory with the library loaded, and the most the process ever held.
         */
        const [loaded, peak,] = await Promise.all([
          statusKibibytes({
            pid: watcher.pid,
            field: 'VmRSS',
          },),
          statusKibibytes({
            pid: watcher.pid,
            field: 'VmHWM',
          },),
        ],);
        console.log(
          `the watcher over a log of ${String(LOGGED_FINDINGS,)} findings held ${String(before,)} KiB before its first notification and ${String(loaded,)} KiB with the notification library loaded, ${String(peak,)} KiB at most`,
        );
        expect(peak,).toBeLessThan(await unitCapKibibytes(),);
        expect(await watcher.stop(),).toEqual(found(0,),);
        /**
         Every call of the whole run, the watcher having ended.
         */
        const calls = await service.calls();
        expect(told(calls,),).toEqual([POSTED_MACHINE_CHECK,],);
        expect(calls[0]?.body,).toContain(LATER_MACHINE_CHECK.message,);
      },
    },),
    it({
      name: 'says why a finding was not shown when no bus answers, keeps it in the log and goes on',
      timeout: TEST_TIMEOUT_MS,
      fn: async function noBus() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'posts-no-bus-',),);
        /**
         The recorded machine, with one machine check for the start to read.
         */
        const machine = await machineUnder({
          folder: folder.path,
          since: [MACHINE_CHECK,],
          followed: [],
        },);
        await machine.release();
        await using watcher = startWatcher({
          machine,
          address: NO_BUS,
        },);
        await until({
          what: 'the line that says the notification was not shown',
          ask: async () => watcher.said().includes('NOTIFY-FAILED no-service',),
        },);
        await until({
          what: 'the follower of the watcher',
          ask: machine.isFollowing,
        },);
        expect(await watcher.stop(),).toEqual(found(0,),);
        expect(watcher.said(),).toContain(MACHINE_CHECK.message,);
        expect(await readFile(machine.matchesLog, 'utf8',),).toContain(MACHINE_CHECK.message,);
      },
    },),
  ],
},);
