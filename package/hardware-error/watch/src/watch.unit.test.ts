import {
  mkdtempDisposable,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  found,
  isMissingFile,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { JournalReader, } from './journal-reader.ts';
import type { Notification, } from './notify.ts';
import { recordedHost, } from './test-host.ts';
import { watch, } from './watch.ts';
import type { JournalRecord, } from './types.ts';

/**
 The machine as the watcher reads it: this boot's clocks, a quiet interrupt table and one CPU's
 machine-check tree, with the poller running and nothing else.
 */
const HOST: Readonly<Record<string, string>> = {
  '/proc/sys/kernel/random/boot_id': 'e3a5152b-aa5c-4ebc-be74-921bb86ea809\n',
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
 Runs the watcher over a recorded host for a moment, with a disposable state folder of its own.
 
 @param records - the journal entries the stand-in hands back
 
 @param notifications - the notifications the run sent, appended to
 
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
}: Readonly<{
  records: readonly JournalRecord[];
  notifications: Notification[];
  stateDir: string;
  journal?: JournalReader;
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
    },
    tree: recordedHost(HOST,).tree,
    signal: controller.signal,
    journal: journal ?? oneShotJournal(records,),
    notify: async function keep(notification: Notification,) {
      notifications.push(notification,);
    },
    counterIntervalMs: 60_000,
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
      ],
    },),
  ],
},);
