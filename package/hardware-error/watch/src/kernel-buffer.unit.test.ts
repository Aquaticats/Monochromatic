import {
  mkdtempDisposable,
  readFile,
  writeFile,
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
  CLOCKSOURCE_TIMEOUT_BUFFER_LINE,
  CLOCKSOURCE_TIMEOUT_LINE,
  CLOCKSOURCE_TIMEOUT_REPEATED_BUFFER_LINE,
} from './fixtures/journal-lines.ts';
import {
  KERNEL_BUFFER_COMMAND_DEADLINE_MS,
  MILLISECONDS_PER_SECOND,
} from './constants.ts';
import {
  found,
  isMissingFile,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { JournalReader, } from './journal-reader.ts';
import { kernelBufferPass, } from './kernel-buffer.ts';
import type { DesktopNotification, } from '@monochromatic-dev/desktop-notification-core/ts';
import {
  counterPass,
  type PassContext,
} from './pass.ts';
import { resolvePaths, } from './paths.ts';
import { readCounters, } from './counters.ts';
import { recordedHost, } from './test-host.ts';
import type {
  CounterSnapshot,
  Finding,
  JournalRecord,
  WatchState,
} from './types.ts';
import { watch, } from './watch.ts';

/**
 The stand-in command the controls name for the kernel's ring buffer.
 */
const KERNEL_BUFFER_STAND_IN = join(import.meta.dirname, 'fixtures', 'kernel-buffer-stand-in.ts',);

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
 A journal reader that hands one fixed list back and then ends, as a journal that stopped would.
 
 @param records - the entries to hand back
 
 @returns the reader

 @example
 ```ts
 const journal = oneShotJournal([CLOCKSOURCE_TIMEOUT_LINE],);
 ```
 */
function oneShotJournal(records: readonly JournalRecord[],): JournalReader {
  return async function replay({ onRecord, },) {
    for (const record of records) onRecord(record,);
    return { found: true, value: 0, };
  };
}

/**
 Builds the watcher's environment for a disposable folder and buffer command.
 
 @param stateDir - the disposable state folder
 
 @param home - the disposable folder the command output lives under
 
 @param kernelBufferCommand - the stand-in command the unit would name
 
 @returns the environment the watcher reads

 @example
 ```ts
 const env = envFor({ stateDir, home, kernelBufferCommand, },);
 ```
 */
function envFor({
  stateDir,
  home,
  kernelBufferCommand,
}: Readonly<{
  stateDir: string;
  home: string;
  kernelBufferCommand: string;
}>): Readonly<NodeJS.ProcessEnv> {
  return {
    HOME: home,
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
    HARDWARE_ERROR_WATCH_ZPOOL_STATUS_COMMAND: '/bin/echo all pools are healthy',
    HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND: kernelBufferCommand,
  };
}

/**
 The findings a run wrote, or an empty list while the log is not there yet.
 
 @param stateDir - the state folder the run writes into
 
 @returns every recorded finding, in the order the log holds them

 @example
 ```ts
 expect(await recordingsOrEmpty(stateDir,),).toHaveLength(1,);
 ```
 */
async function recordingsOrEmpty(stateDir: string,): Promise<readonly Finding[]> {
  try {
    /**
     The log's whole text.
     */
    const text = await readFile(join(stateDir, 'matches.jsonl',), 'utf8',);
    return text.trim()
      .split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },)
      .map(function parse(line,): Finding {
        return JSON.parse(line,) as Finding;
      },);
  } catch (error) {
    if (isMissingFile(error,)) return [];
    throw error;
  }
}

/**
 The state the run wrote, or the absence while it has not written one.
 
 @param stateDir - the state folder the run writes into
 
 @returns the state, when it is there

 @example
 ```ts
 const state = await stateIn(stateDir,);
 ```
 */
async function stateIn(stateDir: string,): Promise<Found<WatchState>> {
  try {
    return found(
      JSON.parse(
        await readFile(join(stateDir, 'state.json',), 'utf8',),
      ) as WatchState,
    );
  } catch (error) {
    if (isMissingFile(error,)) return NOT_FOUND;
    throw error;
  }
}

/**
 Reads findings until the log holds at least the wanted count, or the wait ends.
 
 @param stateDir - the state folder the run writes into
 
 @param wanted - how many findings the caller waits for
 
 @returns the findings read when the wait ended

 @example
 ```ts
 const recorded = await waitForRecordings({ stateDir, wanted: 1, },);
 ```
 */
async function waitForRecordings({
  stateDir,
  wanted,
}: Readonly<{
  stateDir: string;
  wanted: number;
}>): Promise<readonly Finding[]> {
  for (const _attempt of Array.from({ length: 200, },)) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the loop waits for a pass to record before reading the log again. */
    const recorded = await recordingsOrEmpty(stateDir,);
    if (recorded.length >= wanted) return recorded;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause is the loop's own step, and the next read comes after it. */
    await delay(10,);
  }
  return await recordingsOrEmpty(stateDir,);
}

/**
 Waits for the state file to appear once.
 
 @param stateDir - the state folder the run writes into
 
 @returns the state when it is there, or the absence when the wait ended

 @example
 ```ts
 const state = await waitForState(stateDir,);
 ```
 */
async function waitForState(stateDir: string,): Promise<Found<WatchState>> {
  for (const _attempt of Array.from({ length: 200, },)) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the loop waits for the start and its first pass to write state. */
    const state = await stateIn(stateDir,);
    if (state.found) return state;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause is the loop's own step, and the next check comes after it. */
    await delay(10,);
  }
  return NOT_FOUND;
}

/**
 Waits for a restarted run's state file to carry a new start time.
 
 @param stateDir - the state folder the run writes into
 
 @param previousStartedAt - the start time the earlier run wrote
 
 @returns the state when its start time changed, or the absence when the wait ended

 @example
 ```ts
 const state = await waitForRestart({ stateDir, previousStartedAt, },);
 ```
 */
async function waitForRestart({
  stateDir,
  previousStartedAt,
}: Readonly<{
  stateDir: string;
  previousStartedAt: string;
}>): Promise<Found<WatchState>> {
  for (const _attempt of Array.from({ length: 200, },)) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the loop waits for the restart's start and first pass to write state. */
    const state = await stateIn(stateDir,);
    if (state.found && (state.value.startedAt !== previousStartedAt)) return state;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause is the loop's own step, and the next check comes after it. */
    await delay(10,);
  }
  return NOT_FOUND;
}

/**
 Waits for a successful buffer read, optionally at a time different from one already seen.
 
 @param stateDir - the state folder the run writes into
 
 @param notEqualTo - a read time the caller already saw, when it waits for a later pass
 
 @returns the read time when there is one, or the absence when the wait ended

 @example
 ```ts
 const read = await waitForBufferRead({ stateDir, notEqualTo: firstRead, },);
 ```
 */
async function waitForBufferRead({
  stateDir,
  notEqualTo,
}: Readonly<{
  stateDir: string;
  notEqualTo?: string;
}>): Promise<Found<string>> {
  for (const _attempt of Array.from({ length: 200, },)) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the loop waits for a pass to write the buffer read time. */
    const state = await stateIn(stateDir,);
    /**
     The last successful read's time, when the state holds one.
     */
    const lastReadAt = state.found
      ? state.value.lastCounters?.kernelBuffer?.lastReadAt
      : undefined;
    if ((lastReadAt !== undefined)
      && ((notEqualTo === undefined) || (lastReadAt !== notEqualTo))) {
      return found(lastReadAt,);
    }
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause is the loop's own step, and the next check comes after it. */
    await delay(10,);
  }
  return NOT_FOUND;
}

/**
 One recorded context whose findings, warnings and said lines stay in memory.
 
 @param tree - the recorded host
 
 @param paths - the paths and commands the pass reads
 
 @param recorded - the lists the pass appends to
 
 @returns the context the counter pass takes

 @example
 ```ts
 const context = contextFor({ tree, paths, recorded, },);
 ```
 */
function contextFor({
  tree,
  paths,
  recorded,
}: Readonly<{
  tree: ReturnType<typeof recordedHost>['tree'];
  paths: ReturnType<typeof resolvePaths>;
  recorded: Readonly<{
    findings: Finding[];
    warnings: string[];
    said: Finding[];
  }>;
}>): PassContext {
  return {
    tree,
    paths,
    lookalikes: {},
    countLookalike: function count() {},
    say: function say(finding,) {
      recorded.said.push(finding,);
    },
    record: async function record(finding,) {
      recorded.findings.push(finding,);
      return true;
    },
    warn: function warn(line,) {
      recorded.warnings.push(line,);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the kernel buffer at the counter pass',
      children: [
        it({
          name: 'bounds a buffer command that never exits, records a rising counter before it says the failure once, and reads the buffer on a later pass',
          timeout: 15_000,
          fn: async function bufferDeadline() {
            /**
             The deadline this control gives the buffer command, short so the test runs quickly.
             */
            const TEST_KERNEL_BUFFER_DEADLINE_MS = 300;
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'kernel-buffer-deadline-',),);
            /**
             The file the stand-in buffer command prints.
             */
            const bufferFile = join(folder.path, 'buffer.txt',);
            /**
             The marker file whose text makes the stand-in hang while it reads `hang`.
             */
            const markerFile = join(folder.path, 'buffer.marker',);
            await writeFile(bufferFile, '', 'utf8',);
            await writeFile(markerFile, 'hang\n', 'utf8',);
            /**
             The paths the pass reads, with the stand-in buffer command.
             */
            const paths = resolvePaths({
              env: envFor({
                stateDir: join(folder.path, 'state',),
                home: folder.path,
                kernelBufferCommand: `/usr/bin/env node ${KERNEL_BUFFER_STAND_IN} ${bufferFile} ${markerFile}`,
              },),
              home: folder.path,
            },);
            /**
             The recorded host before the counter rises.
             */
            const baselineHost = recordedHost(HOST,);
            /**
             The counters the pass compares with.
             */
            const baseline = await readCounters({
              tree: baselineHost.tree,
              paths,
            },);
            /**
             A host whose MCE row rose between the baseline and this pass.
             */
            const risingHost = recordedHost({
              ...HOST,
              '/proc/interrupts': 'MCE: 1 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
            },);
            /**
             What the pass recorded and warned, kept in memory.
             */
            const recorded = { findings: [], warnings: [], said: [], } as {
              findings: Finding[];
              warnings: string[];
              said: Finding[];
            };
            const controller = new AbortController();
            /**
             The pass whose buffer command never exits.
             */
            const pass = counterPass({
              context: contextFor({
                tree: risingHost.tree,
                paths,
                recorded,
              },),
              previous: baseline,
              at: '2026-11-29T06:00:00-05:00',
              signal: controller.signal,
              kernelBufferDeadlineMs: TEST_KERNEL_BUFFER_DEADLINE_MS,
            },);
            /**
             Whether the pass returned only after its own deadline ran out.
             */
            const completed = await Promise.race([
              pass.then(function settled(snapshot,) {
                return { timedOut: false, snapshot, };
              },),
              delay(TEST_KERNEL_BUFFER_DEADLINE_MS * 12,)
                .then(function timedOut() {
                  return { timedOut: true, snapshot: baseline, };
                },),
            ],);
            if (completed.timedOut) controller.abort();
            /**
             The snapshot the pass returned, or what waiting for it gave once it ended.
             */
            const snapshot: CounterSnapshot = completed.timedOut
              ? await pass
              : completed.snapshot;
            expect(completed.timedOut,).toBe(false,);
            expect(recorded.findings
              .some(function isRisingMce(finding,) {
                return (finding.kind === 'interrupt-counter') && (finding.message === 'MCE: 0 -> 1');
              },),).toBe(true,);
            expect(recorded.warnings,).toHaveLength(1,);
            expect(recorded.warnings[0],).toContain('kernel-buffer',);
            expect(recorded.warnings[0],).toContain('did not answer within');
            expect(recorded.warnings[0],).toContain(`${String(TEST_KERNEL_BUFFER_DEADLINE_MS / MILLISECONDS_PER_SECOND,)} s`,);
            expect(snapshot.kernelBuffer?.unreadable ?? '',).toContain('did not answer within');
            /**
             A second pass while the buffer command still hangs, proving the failure is said once.
             */
            const secondRecorded = { findings: [], warnings: [], said: [], } as {
              findings: Finding[];
              warnings: string[];
              said: Finding[];
            };
            const second = await counterPass({
              context: contextFor({
                tree: risingHost.tree,
                paths,
                recorded: secondRecorded,
              },),
              previous: snapshot,
              at: '2026-11-29T06:01:00-05:00',
              kernelBufferDeadlineMs: TEST_KERNEL_BUFFER_DEADLINE_MS,
            },);
            expect(secondRecorded.warnings,).toEqual([],);
            expect(secondRecorded.findings,).toEqual([],);
            // The command answers again, and takes longer than the hung passes were given, as a healthy command
            // can on a busy machine. The pass that reads it therefore keeps the shipped bound.
            await writeFile(markerFile, `after ${String(TEST_KERNEL_BUFFER_DEADLINE_MS * 2,)}\n`, 'utf8',);
            await writeFile(bufferFile, `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n`, 'utf8',);
            /**
             A third pass once the buffer command answers, which reads the line the journal never held.
             */
            const thirdRecorded = { findings: [], warnings: [], said: [], } as {
              findings: Finding[];
              warnings: string[];
              said: Finding[];
            };
            const third = await counterPass({
              context: contextFor({
                tree: risingHost.tree,
                paths,
                recorded: thirdRecorded,
              },),
              previous: second,
              at: '2026-11-29T06:02:00-05:00',
            },);
            expect(thirdRecorded.warnings,).toEqual([],);
            expect(thirdRecorded.findings,).toHaveLength(1,);
            expect(thirdRecorded.findings[0]?.source,).toBe('kernel-buffer',);
            expect(thirdRecorded.findings[0]?.message,).toBe('clocksource: Watchdog remote CPU 2 read timed out',);
            expect(thirdRecorded.findings[0]?.kernelStampUsec,).toBe(2_550_381_148,);
            expect(third.kernelBuffer?.unreadable,).toBeUndefined();
            expect(third.kernelBuffer?.lastReadAt,).toBe('2026-11-29T06:02:00-05:00',);
          },
        },),
        it({
          name: 'records a kernel line only the buffer holds at the next counter pass without a restart, keeps a second stamp of the same text as another finding, and does not record a buffer line again on a restart inside the boot',
          timeout: 15_000,
          fn: async function bufferAtPass() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'kernel-buffer-watch-pass-',),);
            /**
             The state folder the two watcher runs share.
             */
            const stateDir = join(folder.path, 'state',);
            /**
             The file the stand-in buffer command prints.
             */
            const bufferFile = join(folder.path, 'buffer.txt',);
            await writeFile(bufferFile, '', 'utf8',);
            /**
             The stand-in buffer command.
             */
            const kernelBufferCommand = `/usr/bin/env node ${KERNEL_BUFFER_STAND_IN} ${bufferFile}`;
            /**
             The notifications the first run sent.
             */
            const notifications: DesktopNotification[] = [];
            const controller = new AbortController();
            /**
             The deadline, so a run that never records the line still ends and the test fails on its own
             assertion.
             */
            const deadline = setTimeout(function stop() {
              controller.abort();
            }, 5_000,);
            /**
             The first run, which starts with an empty buffer and keeps watching.
             */
            const run = watch({
              env: envFor({
                stateDir,
                home: folder.path,
                kernelBufferCommand,
              },),
              tree: recordedHost(HOST,).tree,
              signal: controller.signal,
              journal: oneShotJournal([],),
              post: async function keep(notification: DesktopNotification,) {
                notifications.push(notification,);
              },
              counterIntervalMs: 40,
            },);
            /**
             The state the first run wrote at its start.
             */
            const started = await waitForState(stateDir,);
            await writeFile(bufferFile, `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n`, 'utf8',);
            /**
             The findings the first run recorded after its first edited buffer.
             */
            const afterFirstLine = await waitForRecordings({
              stateDir,
              wanted: 1,
            },);
            // The kernel really writing the same text again at another stamp is a second line, not a repeat
            // of the first.
            await writeFile(
              bufferFile,
              `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n${CLOCKSOURCE_TIMEOUT_REPEATED_BUFFER_LINE}\n`,
              'utf8',
            );
            /**
             The findings the first run recorded after the second stamp appeared.
             */
            const recorded = await waitForRecordings({
              stateDir,
              wanted: 2,
            },);
            controller.abort();
            await run;
            clearTimeout(deadline,);
            expect(started.found,).toBe(true,);
            expect(afterFirstLine,).toHaveLength(1,);
            expect(recorded,).toHaveLength(2,);
            expect(recorded[0]?.source,).toBe('kernel-buffer',);
            expect(recorded[0]?.message,).toBe('clocksource: Watchdog remote CPU 2 read timed out',);
            expect(recorded[0]?.kind,).toBe('stall',);
            expect(recorded.some((finding,) => finding.kernelStampUsec === 2_550_381_148,),).toBe(true,);
            expect(recorded.some((finding,) => finding.kernelStampUsec === 3_000_000_001,),).toBe(true,);
            expect(notifications,).toHaveLength(2,);
            expect(notifications[0]?.urgency,).toBe('normal',);
            expect(notifications[0]?.body,).toContain('clocksource: Watchdog remote CPU 2 read timed out',);
            /**
             The start time the first run wrote, which a restart must change.
             */
            const previousStartedAt = started.found ? started.value.startedAt : '';
            /**
             A second watcher run inside the same boot over the same state folder and buffer file.
             */
            const secondController = new AbortController();
            /**
             The deadline, so the second run ends even if a restart fails to stop.
             */
            const secondDeadline = setTimeout(function stop() {
              secondController.abort();
            }, 2_000,);
            /**
             The restarted watcher.
             */
            const restarted = watch({
              env: envFor({
                stateDir,
                home: folder.path,
                kernelBufferCommand,
              },),
              tree: recordedHost(HOST,).tree,
              signal: secondController.signal,
              journal: oneShotJournal([],),
              post: async function keep(notification: DesktopNotification,) {
                notifications.push(notification,);
              },
              counterIntervalMs: 40,
            },);
            /**
             The restarted watcher's state, once its start and first pass wrote a new start time.
             */
            const restartedState = await waitForRestart({
              stateDir,
              previousStartedAt,
            },);
            // Give the restarted watcher at least one timer pass after its start before stopping it.
            await delay(150,);
            secondController.abort();
            await restarted;
            clearTimeout(secondDeadline,);
            expect(restartedState.found,).toBe(true,);
            /**
             The findings the matches log holds after the restart's start and counter pass.
             */
            const afterRestart = await recordingsOrEmpty(stateDir,);
            expect(afterRestart,).toHaveLength(2,);
            expect(notifications,).toHaveLength(2,);
          },
        },),
        it({
          name: 'records a line the journal and the buffer both hold once when the buffer line arrives at a later pass',
          timeout: 15_000,
          fn: async function journalAndBufferAtPass() {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'kernel-buffer-journal-pass-',),);
            /**
             The state folder the watcher writes into.
             */
            const stateDir = join(folder.path, 'state',);
            /**
             The file the stand-in buffer command prints, empty while the journal's copy arrives.
             */
            const bufferFile = join(folder.path, 'buffer.txt',);
            await writeFile(bufferFile, '', 'utf8',);
            /**
             The notifications the run sent, which stay empty because the journal's lookback symptom is not
             shown and the buffer's copy is not news.
             */
            const notifications: DesktopNotification[] = [];
            const controller = new AbortController();
            /**
             The deadline, so the run ends even if it never observes the later pass.
             */
            const deadline = setTimeout(function stop() {
              controller.abort();
            }, 5_000,);
            /**
             The running watcher, whose journal holds the line before its buffer does.
             */
            const run = watch({
              env: envFor({
                stateDir,
                home: folder.path,
                kernelBufferCommand: `/usr/bin/env node ${KERNEL_BUFFER_STAND_IN} ${bufferFile}`,
              },),
              tree: recordedHost(HOST,).tree,
              signal: controller.signal,
              journal: oneShotJournal([CLOCKSOURCE_TIMEOUT_LINE],),
              post: async function keep(notification: DesktopNotification,) {
                notifications.push(notification,);
              },
              counterIntervalMs: 40,
            },);
            /**
             The first successful buffer read's time, once the start and its first pass wrote state.
             */
            const firstRead = await waitForBufferRead({ stateDir, },);
            await writeFile(bufferFile, `${CLOCKSOURCE_TIMEOUT_BUFFER_LINE}\n`, 'utf8',);
            /**
             A later successful buffer read's time, after the buffer gained the line.
             */
            const laterRead = await waitForBufferRead({
              stateDir,
              ...(firstRead.found ? { notEqualTo: firstRead.value, } : {}),
            },);
            controller.abort();
            await run;
            clearTimeout(deadline,);
            expect(firstRead.found,).toBe(true,);
            expect(laterRead.found,).toBe(true,);
            if (firstRead.found && laterRead.found) {
              expect(laterRead.value,).not.toBe(firstRead.value,);
            }
            /**
             The findings the log holds after both sources have seen the line.
             */
            const recorded = await recordingsOrEmpty(stateDir,);
            expect(recorded,).toHaveLength(1,);
            expect(recorded[0]?.message,).toBe('clocksource: Watchdog remote CPU 2 read timed out',);
            expect(recorded[0]?.kernelStampUsec,).toBe(2_550_381_148,);
            expect(notifications,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);

await describe({
  name: kernelBufferPass.name,
  children: [
    it({
      name: 'says nothing about a buffer command that the stop of the watch ended, and keeps what it knew',
      fn: async function stopped() {
        /**
         When the buffer was last read, which a read the stop ended leaves standing.
         */
        const lastReadAt = '2026-11-29T06:00:00-05:00';
        const controller = new AbortController();
        /**
         The read, whose command is running when the stop comes.
         */
        const reading = kernelBufferPass({
          words: ['/bin/sleep', '30',],
          previous: { lastReadAt, },
          at: '2026-11-29T06:01:00-05:00',
          bootTimeSeconds: 0,
          signal: controller.signal,
          deadlineMs: KERNEL_BUFFER_COMMAND_DEADLINE_MS,
        },);
        controller.abort();
        expect(await reading,).toEqual({
          snapshot: { lastReadAt, },
          findings: [],
        },);
      },
    },),
  ],
},);
