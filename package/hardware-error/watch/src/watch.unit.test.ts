import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import { setTimeout as delay, } from 'node:timers/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CLOCKSOURCE_TIMEOUT_BUFFER_LINE,
  CLOCKSOURCE_TIMEOUT_LINE,
  CLOCKSOURCE_TIMEOUT_REPEATED_BUFFER_LINE,
  CONTAINER_ABORT_RECORD,
  CONTAINER_STRACE_ABORT_RECORD,
  OWNER_BROWSER_ABORT_RECORD,
  SEGFAULT_LINE,
} from './fixtures/journal-lines.ts';
import { SCREEN_COUNTED, } from './constants.ts';
import {
  found,
  isMissingFile,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { JournalReader, } from './journal-reader.ts';
import type { Notification, } from './notify.ts';
import { recordedHost, } from './test-host.ts';
import type { TreeReader, } from './read-tree.ts';
import { watch, } from './watch.ts';
import type {
  Finding,
  JournalRecord,
  WatchState,
} from './types.ts';

/**
 The machine as the watcher reads it: this boot's clocks, a quiet interrupt table and one CPU's
 machine-check tree, with the poller running and nothing else.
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
 A machine check as `print_mce` writes it: a stand-in, because this machine has had none.
 */
const MACHINE_CHECK: JournalRecord = {
  message: 'mce: [Hardware Error]: CPU 3: Machine Check: 0 Bank 13: be00000000000000',
  transport: 'kernel',
  at: '2026-11-29T11:30:00.000Z',
};

/**
 The boot id of the boot before the recorded one, a made-up identifier for the heartbeat a start reads.
 */
const EARLIER_BOOT_ID = '394a2b51-8a55-4761-bf64-adff704bdc08';

/**
 The userspace line the first watcher's positive control wrote, captured on this machine.
 */
const PLANTED_CLAIM: JournalRecord = {
  message: 'mce: [Hardware Error]: TEST ONLY, the watcher setup checking that it fires; not a real error',
  transport: 'stdout',
  at: '2026-11-29T11:30:01.000Z',
};

/**
 A journal reader that hands one fixed list back and then ends, as a journal that stopped would.
 
 @param records - the entries to hand back
 
 @returns the reader

 @example
 ```ts
 const journal = oneShotJournal([MACHINE_CHECK],);
 ```
 */
function oneShotJournal(records: readonly JournalRecord[],): JournalReader {
  return async function replay({ onRecord, },) {
    for (const record of records) onRecord(record,);
    return found(0,);
  };
}

/**
 A host whose MCE row rises between the start's baseline and its first counter pass, so the counter reader has
 a finding of its own to record.
 
 @param base - the recorded host to wrap
 
 @returns the reader, which answers every path from the recording and the interrupt table from a rising row

 @example
 ```ts
 const tree = risingMachineChecks(recordedHost(HOST,).tree,);
 ```
 */
function risingMachineChecks(base: TreeReader,): TreeReader {
  /**
   How many times the interrupt table has been read, in a property so the handler carries it without a
   function-root `let`.
   */
  const counted = { reads: 0, };
  return {
    exists: base.exists,
    list: base.list,
    read: async function read(path: string,): Promise<Found<string>> {
      if (path !== '/proc/interrupts') return await base.read(path,);
      counted.reads += 1;
      return await Promise.resolve(found(
        counted.reads === 1 ? 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n' : 'MCE: 1 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
      ),);
    },
  };
}

/**
 A logger that keeps every line a run logged, so a test reads what the watcher said.
 
 @param lines - the list the lines are appended to
 
 @returns the logger

 @example
 ```ts
 const said: string[] = [];
 await runWatch({ records: [], notifications, stateDir, log: said, },);
 ```
 */
function loggerInto(lines: string[],): Logger {
  /**
   Keeps one line, at whichever level the watcher logged it.
   
   @param message - the line
   
   @example
   ```ts
   keep('WATCHER-STARTED boot ...',);
   ```
   */
  function keep(message: string,): void {
    lines.push(message,);
  }

  return {
    debug: keep,
    error: keep,
    fatal: keep,
    info: keep,
    trace: keep,
    warn: keep,
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
  };
}

/**
 The state one run wrote, as the since-boot answer and the next start read it.
 
 @param stateDir - the state folder the run wrote to
 
 @returns the state the run wrote

 @example
 ```ts
 const state = await stateIn(stateDir,);
 ```
 */
async function stateIn(stateDir: string,): Promise<WatchState> {
  return JSON.parse(
    await readFile(join(stateDir, 'state.json',), 'utf8',),
  ) as WatchState;
}

/**
 The findings one run recorded, read out of the matches log it wrote.

 @param stateDir - the state folder the run wrote to

 @returns every recorded finding, in the order the log holds them

 @example
 ```ts
 expect(await recordingsIn(stateDir,),).toHaveLength(1,);
 ```
 */
async function recordingsIn(stateDir: string,): Promise<readonly Finding[]> {
  /**
   The log the run wrote, one JSON object per line.
   */
  const text = await readFile(join(stateDir, 'matches.jsonl',), 'utf8',);
  return text.trim()
    .split('\n',)
    .map(function parse(line,): Finding {
      return JSON.parse(line,) as Finding;
    },);
}

/**
 Runs the watcher over a recorded host for a moment, with a disposable state folder of its own.
 
 @param records - the journal entries the stand-in hands back
 
 @param notifications - the notifications the run sent, appended to
 
 @param kernelBufferCommand - the optional command the unit would name for the kernel's ring buffer
 
 @returns the state folder's path, for the assertions

 @example
 ```ts
 const stateDir = await runWatch({ records: [MACHINE_CHECK], notifications, },);
 ```
 */
async function runWatch({
  records,
  notifications,
  stateDir,
  journal,
  kernelBufferCommand,
  log,
}: Readonly<{
  records: readonly JournalRecord[];
  notifications: Notification[];
  stateDir: string;
  journal?: JournalReader;
  kernelBufferCommand?: string;
  log?: string[];
}>): Promise<void> {
  /**
   Ends the run after a moment, so the follower and the counter pass both stop.
   */
  const controller = new AbortController();
  /**
   The timer that ends the run, and clears itself when this function returns.
   */
  using ending = setTimeout(function stop() {
    controller.abort();
  }, 150,);
  await watch({
    env: {
      HOME: stateDir,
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
      ...(kernelBufferCommand === undefined ? {} : { HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND: kernelBufferCommand, }),
    },
    tree: recordedHost(HOST,).tree,
    signal: controller.signal,
    journal: journal ?? oneShotJournal(records,),
    notify: async function keep(notification: Notification,) {
      notifications.push(notification,);
    },
    counterIntervalMs: 60_000,
    ...(log === undefined ? {} : { l: loggerInto(log,), }),
  },);
  clearTimeout(ending,);
}

await describe({
  name: '',
  children: [
    describe({
      name: watch.name,
      children: [
        it({
          name: 'records a machine check as hard evidence, sends it at critical urgency, and never records a userspace claim as one',
          fn: async function recordsEvidence() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-evidence-',),);
            /**
             The notifications the run sent.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [MACHINE_CHECK, PLANTED_CLAIM,],
              notifications,
              stateDir: folder.path,
            },);
            /**
             The matches log the run wrote.
             */
            const log = await readFile(join(folder.path, 'matches.jsonl',), 'utf8',);
            expect(log.trim().split('\n',),).toHaveLength(1,);
            expect(log,).toContain('"kind":"machine-check"',);
            expect(log,).toContain('"verdict":"attested"',);
            expect(notifications,).toHaveLength(1,);
            expect(notifications[0]?.urgency,).toBe('critical',);
            expect(notifications[0]?.body,).toContain('mce: [Hardware Error]',);
          },
        },),
        it({
          name: 'shows nothing for the processes a test aborts on purpose or a program ends itself, and keeps every one of them in the log',
          fn: async function abortsCounted() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-aborts-',),);
            /**
             The notifications the run sent, which this control expects to stay empty: the notifier is the
             stand-in, so nothing reaches this machine's screen either way.
             */
            const notifications: Notification[] = [];
            /**
             What the run said on its own log, which a counted finding has to appear in.
             */
            const said: string[] = [];
            await runWatch({
              records: [
                CONTAINER_ABORT_RECORD,
                CONTAINER_STRACE_ABORT_RECORD,
                OWNER_BROWSER_ABORT_RECORD,
              ],
              notifications,
              stateDir: folder.path,
              log: said,
            },);
            /**
             The findings the run recorded.
             */
            const recorded = await recordingsIn(folder.path,);
            expect(notifications,).toEqual([],);
            expect(recorded,).toHaveLength(3,);
            expect(recorded.map(function screenOfRecord(finding,) {
              return finding.screen;
            },),).toEqual([
              SCREEN_COUNTED,
              SCREEN_COUNTED,
              SCREEN_COUNTED,
            ],);
            expect(recorded.every(function saysWhy(finding,) {
              return (finding.screenWhy ?? '') !== '';
            },),).toBe(true,);
            expect(said.filter((line,) => line.startsWith('SYMPTOM-COUNTED',),),).toHaveLength(3,);
            expect(said.filter((line,) => line.startsWith('SYMPTOM ',),),).toHaveLength(0,);
          },
        },),
        it({
          name: 'records a finding on a machine where the state folder does not exist yet, which is every machine before the watcher has run',
          fn: async function firstRun() {
            /**
             This test's own disposable folder, which holds a state folder that is not there yet.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-first-run-',),);
            /**
             The notifications the run sent, which this test does not read.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [MACHINE_CHECK,],
              notifications,
              stateDir: join(folder.path, 'not-created-yet',),
            },);
            /**
             The log the run wrote into the folder it had to create.
             */
            const log = await readFile(join(folder.path, 'not-created-yet', 'matches.jsonl',), 'utf8',);
            expect(log,).toContain('"kind":"machine-check"',);
          },
        },),
        it({
          name: 'does not record the same line twice when the watcher restarts inside the boot',
          fn: async function noRepeat() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-restart-',),);
            /**
             The notifications the runs sent.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [MACHINE_CHECK,],
              notifications,
              stateDir: folder.path,
            },);
            await runWatch({
              records: [MACHINE_CHECK,],
              notifications,
              stateDir: folder.path,
            },);
            /**
             The matches log both runs wrote.
             */
            const log = await readFile(join(folder.path, 'matches.jsonl',), 'utf8',);
            expect(log.trim().split('\n',),).toHaveLength(1,);
            expect(notifications,).toHaveLength(1,);
          },
        },),
        it({
          name: 'rewrites the heartbeat on its own cadence, so a machine that froze is dated by the heartbeat and not by the counter poll',
          fn: async function beats() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-heartbeat-',),);
            /**
             Reads one of the run's files as JSON, or answers the absence while the run has not written it.
             */
            async function readJsonFile<T>(name: string,): Promise<Found<T>> {
              try {
                return found(
                  JSON.parse(await readFile(join(folder.path, name,), 'utf8',),) as T,
                );
              } catch (error) {
                if (isMissingFile(error,)) return NOT_FOUND;
                throw error;
              }
            }
            /**
             Ends the run when the test is done with it, whatever happens in the loop.
             */
            const controller = new AbortController();
            /**
             The deadline, so a run that never writes the files still ends and the test fails on its own assertion.
             */
            using deadline = setTimeout(function stop() {
              controller.abort();
            }, 5_000,);
            /**
             The run, which is awaited once the heartbeat has moved past the start.
             */
            const run = watch({
              env: {
                HARDWARE_ERROR_WATCH_STATE_DIR: folder.path,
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
              tree: recordedHost(HOST,).tree,
              signal: controller.signal,
              journal: oneShotJournal([],),
              notify: async function keep() {},
              counterIntervalMs: 60_000,
              heartbeatIntervalMs: 20,
            },);
            /**
             The start time the run wrote, and the heartbeat's time once it moved past it.
             */
            const times = { start: '', heartbeat: '', };
            for (const _attempt of Array.from({ length: 500, },)) {
              /**
               The state the run has written, when it has.
               */
              /* oxlint-disable-next-line eslint/no-await-in-loop -- the loop polls two files and must see each read before the next. */
              const state = await readJsonFile<{ startedAt: string }>('state.json',);
              /**
               The heartbeat the run has written, when it has.
               */
              /* oxlint-disable-next-line eslint/no-await-in-loop -- the loop polls two files and must see each read before the next. */
              const heartbeat = await readJsonFile<{ at: string }>('heartbeat.json',);
              if (state.found && heartbeat.found) {
                times.start = state.value.startedAt;
                times.heartbeat = heartbeat.value.at;
                if (Date.parse(heartbeat.value.at,) > Date.parse(state.value.startedAt,)) break;
              }
              /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause is the loop's own step, and the next poll comes after it. */
              await delay(10,);
            }
            controller.abort();
            await run;
            clearTimeout(deadline,);
            // The counter interval is a minute, so only the heartbeat's own loop can have written a time
            // later than the start wrote.
            expect(times.start,).not.toBe('',);
            expect(Date.parse(times.heartbeat,),).toBeGreaterThan(Date.parse(times.start,),);
          },
        },),
        it({
          name: 'records a machine check the journal already held before this start, and asks for the boot lookback window',
          fn: async function readsBack() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-lookback-',),);
            /**
             The notifications the run sent, which this test does not read.
             */
            const notifications: Notification[] = [];
            /**
             The flag lists the run asked the journal for, in the order it asked.
             */
            const asked: (readonly string[])[] = [];
            /**
             A journal that hands the machine check back only when asked for a window (the start's lookback),
             and nothing to the boot-tail read or the follower, as a journal that holds no earlier boot would.
             
             @param read - the flags asked for, and where each record goes
             
             @returns how many records it handed back

             @example
             ```ts
             await windowOnlyJournal({ flags: ['--since=now'], onRecord, },);
             ```
             */
            async function windowOnlyJournal({
              flags,
              onRecord,
            }: Readonly<{
              flags: readonly string[];
              onRecord: (record: JournalRecord) => void;
            }>): Promise<Found<number>> {
              asked.push(flags,);
              if (!flags.some((flag,) => flag.startsWith('--since=',))) return found(0,);
              for (const record of [MACHINE_CHECK,]) onRecord(record,);
              return found(1,);
            }
            /**
             The reader the watcher takes, which is that journal.
             */
            const journal: JournalReader = windowOnlyJournal;
            await runWatch({
              records: [],
              notifications,
              stateDir: folder.path,
              journal,
            },);
            /**
             The log the run wrote.
             */
            const log = await readFile(join(folder.path, 'matches.jsonl',), 'utf8',);
            expect(log,).toContain('"kind":"machine-check"',);
            /**
             The flag list that asked for a window, when the run asked for one.
             */
            const window = asked.find((flags,) => flags.some((flag,) => flag.startsWith('--since=',)),);
            expect(window,).toBeDefined();
            expect(window,).toContain('--lines=5000',);
          },
        },),
        it({
          name: 'counts a userspace claim as a lookalike and leaves it out of the log and the screen',
          fn: async function countsLookalike() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-lookalike-',),);
            /**
             The notifications the run sent.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [PLANTED_CLAIM,],
              notifications,
              stateDir: folder.path,
            },);
            expect(notifications,).toEqual([],);
            /**
             The matches log the run wrote, which is absent when nothing was recorded.
             */
            const logged = await (async function readLog() {
              try {
                return found(await readFile(join(folder.path, 'matches.jsonl',), 'utf8',),);
              } catch (error) {
                if (isMissingFile(error,)) return NOT_FOUND;
                throw error;
              }
            })();
            expect(logged.found,).toBe(false,);
          },
        },),
        it({
          name: 'records a line the journal and the kernel buffer both hold as one finding, because both carry the kernel\'s own stamp of that record',
          fn: async function oneKernelLine() {
            /**
             This test's own disposable folder, which holds the recorded buffer text and the state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-one-kernel-line-',),);
            /**
             The recorded buffer output the optional command prints, as `dmesg` would.
             */
            const bufferText = join(folder.path, 'kernel-buffer.txt',);
            await writeFile(bufferText, `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n`, 'utf8',);
            /**
             The notifications the run sent.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [CLOCKSOURCE_TIMEOUT_LINE,],
              notifications,
              stateDir: join(folder.path, 'state',),
              kernelBufferCommand: `/usr/bin/cat ${bufferText}`,
            },);
            /**
             The findings the run recorded: the journal hands its record back twice (the start's lookback and
             the follower) and the buffer prints the same line, so three deliveries of one record.
             */
            const recordings = await recordingsIn(join(folder.path, 'state',),);
            expect(recordings,).toHaveLength(1,);
            expect(recordings[0]?.message,).toBe('clocksource: Watchdog remote CPU 2 read timed out',);
            // A lookback's symptom is recorded and never shown, and the buffer's copy of that record is not news
            // either, so nothing reached the screen.
            expect(notifications,).toEqual([],);
          },
        },),
        it({
          name: 'stamps a buffer line with the time its own stamp names and keeps the text after that stamp',
          fn: async function bufferLineTime() {
            /**
             This test's own disposable folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-buffer-line-',),);
            /**
             The recorded buffer output the optional command prints.
             */
            const bufferText = join(folder.path, 'kernel-buffer.txt',);
            await writeFile(bufferText, `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n`, 'utf8',);
            /**
             The notifications the run sent, which this test does not read.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [],
              notifications,
              stateDir: join(folder.path, 'state',),
              kernelBufferCommand: `/usr/bin/cat ${bufferText}`,
            },);
            /**
             The one finding the buffer held.
             */
            const recordings = await recordingsIn(join(folder.path, 'state',),);
            expect(recordings,).toHaveLength(1,);
            expect(recordings[0]?.source,).toBe('kernel-buffer',);
            expect(recordings[0]?.message,).toBe('clocksource: Watchdog remote CPU 2 read timed out',);
            // The recorded host's btime 1795947535 is 2026-11-29T10:18:55.000Z, and the buffer's stamp is
            // 2550.381148 s later.
            expect(recordings[0]?.at,).toBe('2026-11-29T11:01:25.381Z',);
            expect(recordings[0]?.kernelStampUsec,).toBe(2_550_381_148,);
          },
        },),
        it({
          name: 'keeps two lines of the same text at two different kernel stamps apart, so the identity of a line is its stamp and its text together',
          fn: async function twoMoments() {
            /**
             This test's own disposable folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-two-moments-',),);
            /**
             The recorded buffer output, which holds the same text a thousand seconds later than the journal's record.
             */
            const bufferText = join(folder.path, 'kernel-buffer.txt',);
            await writeFile(bufferText, `${CLOCKSOURCE_TIMEOUT_REPEATED_BUFFER_LINE}\n`, 'utf8',);
            /**
             The notifications the run sent, which this test does not read.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [CLOCKSOURCE_TIMEOUT_LINE,],
              notifications,
              stateDir: join(folder.path, 'state',),
              kernelBufferCommand: `/usr/bin/cat ${bufferText}`,
            },);
            /**
             The two findings: the journal's record of the line at 2550 s, and the buffer's of a line at 3000 s.
             */
            const recordings = await recordingsIn(join(folder.path, 'state',),);
            expect(recordings,).toHaveLength(2,);
            expect(recordings.map((recording,) => recording.at,)
              .toSorted(),).toEqual([
                '2026-11-29T11:01:25.715Z',
                '2026-11-29T11:08:55.000Z',
              ],);
          },
        },),
        it({
          name: 'names the kernel buffer among the sources it read when the command the unit named answered, on the start line and in the state',
          fn: async function bufferRead() {
            /**
             This test's own disposable folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-source-read-',),);
            /**
             The recorded buffer output the optional command prints.
             */
            const bufferText = join(folder.path, 'kernel-buffer.txt',);
            await writeFile(bufferText, `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n`, 'utf8',);
            /**
             What the run logged.
             */
            const said: string[] = [];
            /**
             The notifications the run sent, which this test does not read.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [],
              notifications,
              stateDir: join(folder.path, 'state',),
              kernelBufferCommand: `/usr/bin/cat ${bufferText}`,
              log: said,
            },);
            /**
             The start line naming the sources that were read.
             */
            const readLine = said.find((line,) => line.startsWith('SOURCES-READ',),);
            expect(readLine,).toContain('kernel-buffer',);
            /**
             The start line naming the sources this start was not given.
             */
            const withheldLine = said.find((line,) => line.startsWith('SOURCES-NOT-GIVEN',),);
            expect(withheldLine ?? '',).not.toContain('kernel-buffer',);
            /**
             The source inventory the run wrote, which the since-boot answer reads.
             */
            const state = await stateIn(join(folder.path, 'state',),);
            /**
             The buffer's report in that inventory.
             */
            const buffer = state.sources.find((source,) => source.id === 'kernel-buffer',);
            expect(buffer?.state,).toBe('read',);
          },
        },),
        it({
          name: 'names a command that failed as a source that failed, with the command\'s own words, on the start line and in the state',
          fn: async function bufferFailed() {
            /**
             This test's own disposable folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-source-failed-',),);
            /**
             What the run logged.
             */
            const said: string[] = [];
            /**
             The notifications the run sent, which this test does not read.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [],
              notifications,
              stateDir: join(folder.path, 'state',),
              // A command the account can run that cannot read the file it is pointed at, which is how a buffer
              // reader without the privilege to read the buffer answers.
              kernelBufferCommand: `/usr/bin/cat ${join(folder.path, 'no-such-buffer.txt',)}`,
              log: said,
            },);
            /**
             The start line naming the source whose command failed.
             */
            const failedLine = said.find((line,) => line.startsWith('SOURCES-FAILED',),);
            expect(failedLine,).toContain('kernel-buffer',);
            expect(failedLine,).toContain('exited 1',);
            /**
             The start line naming the sources this start was not given.
             */
            const withheldLine = said.find((line,) => line.startsWith('SOURCES-NOT-GIVEN',),);
            expect(withheldLine ?? '',).not.toContain('kernel-buffer',);
            /**
             The source inventory the run wrote.
             */
            const state = await stateIn(join(folder.path, 'state',),);
            /**
             The buffer's report in that inventory.
             */
            const buffer = state.sources.find((source,) => source.id === 'kernel-buffer',);
            expect(buffer?.state,).toBe('failed',);
            expect(buffer?.detail,).toContain('No such file or directory',);
          },
        },),
        it({
          name: 'reads the previous boot\'s shutdown lines when the journal returns them on a later read, and never attests a reset',
          fn: async function laterShutdownLines() {
            /**
             This test\'s own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-later-shutdown-',),);
            /**
             The state folder a start reads its heartbeat and writes its state to.
             */
            const stateDir = join(folder.path, 'state',);
            await mkdir(stateDir, { recursive: true, },);
            await writeFile(
              join(stateDir, 'heartbeat.json',),
              JSON.stringify({
                bootId: EARLIER_BOOT_ID,
                at: '2026-12-15T12:00:35.619Z',
                uptimeSeconds: 1_300,
              },),
              'utf8',
            );
            /**
             The short tail the journal returns first: the previous boot\'s last visible line is a Wi-Fi timeout.
             */
            const shortTail: readonly JournalRecord[] = [
              {
                message: 'ath12k_wifi7_pci 0000:09:00.0: time out while waiting for fw stats done',
                transport: 'journal',
                at: '2026-12-15T12:00:51.759Z',
              },
            ];
            /**
             The clean tail the journal returns once it shows the shutdown writer.
             */
            const cleanTail: readonly JournalRecord[] = [
              {
                message: 'systemd-shutdown[1]: Sending SIGTERM to remaining processes...',
                transport: 'journal',
                at: '2026-12-15T12:01:01.376Z',
              },
              {
                message: 'Journal stopped',
                transport: 'journal',
                at: '2026-12-15T12:01:01.376Z',
              },
            ];
            /**
             How many times the watcher asked for the previous boot\'s tail, in a property so the reader carries it.
             */
            const reads = { bootTail: 0, };
            /**
             A journal that returns the short tail first and the clean tail later, and nothing else.

             @param args - the flags asked for and where records go

             @returns how many records it handed back

             @example
             ```ts
             await journal({ flags: ['--boot=-1'], onRecord, signal, },);
             ```
             */
            async function laterClean({
              flags,
              onRecord,
            }: Parameters<JournalReader>[0],): Promise<Found<number>> {
              if (flags.some((flag,) => flag.startsWith('--boot=',))) {
                reads.bootTail += 1;
                /**
                 The tail this read returns: the short one first, and the clean one after.
                 */
                const records = reads.bootTail === 1 ? shortTail : cleanTail;
                for (const record of records) onRecord(record,);
                return found(records.length,);
              }
              return found(0,);
            }
            const journal: JournalReader = laterClean;
            /**
             The notifications the run sent.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [],
              notifications,
              stateDir,
              journal,
            },);
            expect(reads.bootTail,).toBeGreaterThanOrEqual(2,);
            /**
             The state the run wrote.
             */
            const state = await stateIn(stateDir,);
            expect(state.resetVerdict,).toBe('previous-boot-clean',);
            expect(state.resetDetail,).toContain('systemd\'s shutdown writer',);
            expect(notifications,).toEqual([],);
            /**
             Reads the matches log, or answers an empty string when the clean start wrote none.

             @returns the log's text, or an empty string when it does not exist

             @example
             ```ts
             await matchesLogOrEmpty();
             ```
             */
            async function matchesLogOrEmpty(): Promise<string> {
              try {
                return await readFile(join(stateDir, 'matches.jsonl',), 'utf8',);
              } catch (error) {
                if (isMissingFile(error,)) return '';
                throw error;
              }
            }
            /**
             Whether the run wrote a matches log, which a clean start does not need.
             */
            const logged = await matchesLogOrEmpty();
            expect(logged,).not.toContain('"verdict":"attested"',);
            expect(logged,).not.toContain('reset-without-clean-shutdown',);
          },
        },),
        it({
          name: 'says it could not judge a previous boot whose tail lacks shutdown lines, and records no attested reset',
          fn: async function couldNotJudge() {
            /**
             This test\'s own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-could-not-judge-',),);
            /**
             The state folder a start reads its heartbeat and writes its state to.
             */
            const stateDir = join(folder.path, 'state',);
            await mkdir(stateDir, { recursive: true, },);
            await writeFile(
              join(stateDir, 'heartbeat.json',),
              JSON.stringify({
                bootId: EARLIER_BOOT_ID,
                at: '2026-12-15T12:00:35.619Z',
                uptimeSeconds: 1_300,
              },),
              'utf8',
            );
            /**
             A tail that stops without the shutdown writer on every read.
             */
            const shortTail: readonly JournalRecord[] = [
              {
                message: 'ath12k_wifi7_pci 0000:09:00.0: time out while waiting for fw stats done',
                transport: 'journal',
                at: '2026-12-15T12:00:51.759Z',
              },
            ];
            /**
             A journal that always returns that short tail and nothing else.

             @param args - the flags asked for and where records go

             @returns how many records it handed back

             @example
             ```ts
             await journal({ flags: ['--boot=-1'], onRecord, signal, },);
             ```
             */
            async function alwaysShort({
              flags,
              onRecord,
            }: Parameters<JournalReader>[0],): Promise<Found<number>> {
              if (flags.some((flag,) => flag.startsWith('--boot=',))) {
                for (const record of shortTail) onRecord(record,);
                return found(shortTail.length,);
              }
              return found(0,);
            }
            const journal: JournalReader = alwaysShort;
            /**
             The notifications the run sent.
             */
            const notifications: Notification[] = [];
            await runWatch({
              records: [],
              notifications,
              stateDir,
              journal,
            },);
            /**
             The state the run wrote.
             */
            const state = await stateIn(stateDir,);
            expect(state.resetVerdict,).toBe('previous-boot-undetermined',);
            expect(state.resetDetail,).toContain('could not be judged',);
            /**
             The findings the run recorded.
             */
            const recorded = await recordingsIn(stateDir,);
            expect(recorded.every(function notAttested(finding,) {
              return finding.verdict !== 'attested';
            },),).toBe(true,);
            expect(recorded.map(function kindOf(finding,) {
              return finding.kind;
            },),).not.toContain('reset-without-clean-shutdown',);
            expect(recorded,).toHaveLength(1,);
            expect(recorded[0]?.verdict,).toBe('observed',);
            expect(recorded[0]?.kind,).toBe('previous-boot-tail-without-shutdown-writer',);
            expect(notifications[0]?.urgency,).toBe('normal',);
          },
        },),
        it({
          name: 'logs every finding whose append the state folder refused, whichever reader found it, and goes on watching',
          fn: async function refusedAppend() {
            /**
             This test's own disposable folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'watch-refused-append-',),);
            /**
             The state folder, whose log refuses the append: the file is the account's to read and not to write,
             which is what a full disk or a log on a read-only mount looks like to this code.
             */
            const stateDir = join(folder.path, 'state',);
            await mkdir(stateDir, { recursive: true, },);
            await writeFile(join(stateDir, 'matches.jsonl',), '', 'utf8',);
            await chmod(join(stateDir, 'matches.jsonl',), 0o400,);
            /**
             The recorded buffer output the optional command prints.
             */
            const bufferText = join(folder.path, 'kernel-buffer.txt',);
            await writeFile(bufferText, `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n`, 'utf8',);
            /**
             What the run logged.
             */
            const said: string[] = [];
            /**
             The notifications the run sent, which this test does not read.
             */
            const notifications: Notification[] = [];
            /**
             Ends the run, so a watcher that went on watching does not hold the test.
             */
            const controller = new AbortController();
            /**
             The deadline, so a run that never reaches its readers still ends and the test fails on its own
             assertion.
             */
            using deadline = setTimeout(function stop() {
              controller.abort();
            }, 2_000,);
            /**
             A journal that hands one record to the start's lookback and another to the live follower, so both
             readers are exercised by findings the run has not seen.
             
             @param read - the flags asked for, and where each record goes
             
             @returns how many records it handed back

             @example
             ```ts
             await twoReadJournal({ flags: ['--follow'], onRecord, },);
             ```
             */
            async function twoReadJournal({
              flags,
              onRecord,
            }: Readonly<{
              flags: readonly string[];
              onRecord: (record: JournalRecord) => void;
            }>): Promise<Found<number>> {
              if (flags.includes('--follow',)) {
                onRecord(SEGFAULT_LINE,);
                return found(1,);
              }
              if (flags.some((flag,) => flag.startsWith('--since=',))) onRecord(MACHINE_CHECK,);
              return found(0,);
            }
            await watch({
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
                HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND: `/usr/bin/cat ${bufferText}`,
              },
              tree: risingMachineChecks(recordedHost(HOST,).tree,),
              signal: controller.signal,
              journal: twoReadJournal,
              notify: async function keep(notification: Notification,) {
                notifications.push(notification,);
              },
              l: loggerInto(said,),
              counterIntervalMs: 60_000,
              heartbeatIntervalMs: 20,
            },);
            clearTimeout(deadline,);
            /**
             The lines the watcher said about findings it could not append.
             */
            const failures = said.filter((line,) => line.startsWith('RECORD-FAILED',),);
            // One for the lookback's machine check, one for the follower's segfault, one for the counter pass's
            // rise, and two for the buffer's line: the start's read and the first counter pass's read of the
            // same line, which retries the append the refused log dropped, as the recorder is meant to do.
            expect(failures,).toHaveLength(5,);
            /**
             Everything the watcher said about the refused appends, which names each line it could not record.
             */
            const refused = failures.join('\n',);
            expect(refused,).toContain('mce: [Hardware Error]',);
            expect(refused,).toContain('traps:',);
            expect(refused,).toContain('clocksource: Watchdog remote CPU 2 read timed out',);
            expect(refused,).toContain('MCE: 0 -> 1',);
            /**
             The log the state folder refused, which the run must have left as it found it.
             */
            const log = await stat(join(stateDir, 'matches.jsonl',),);
            expect(log.size,).toBe(0,);
            /**
             The state and heartbeat the run went on writing after each refusal.
             */
            const state = await stateIn(stateDir,);
            const heartbeat = JSON.parse(
              await readFile(join(stateDir, 'heartbeat.json',), 'utf8',),
            ) as { at: string };
            expect(Date.parse(heartbeat.at,),).toBeGreaterThan(Date.parse(state.startedAt,),);
          },
        },),
      ],
    },),
  ],
},);
