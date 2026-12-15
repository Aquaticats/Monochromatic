import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  found,
  type Found,
} from './found.ts';
import { resolvePaths, } from './paths.ts';
import {
  sinceBoot,
} from './since-boot.ts';
import type { JournalReader, } from './journal-reader.ts';
import type { JournalRecord, } from './types.ts';
import { recordedHost, } from './test-host.ts';

/**
 The machine as the answer reads it: this boot's clocks, one interrupt table with the poller running, a
 machine-check tree and a PCIe device with a corrected-error counter.
 */
const HOST: Readonly<Record<string, string>> = {
  '/proc/sys/kernel/random/boot_id': '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f\n',
  '/proc/stat': 'cpu 1 2 3\nbtime 1795947535\n',
  '/proc/uptime': '2562.16 70941.80\n',
  '/proc/interrupts': 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
  '/sys/mc/machinecheck0/check_interval': '300\n',
  '/sys/mc/machinecheck0/umc_0/dram_ecc/error_count': '0\n',
  '/sys/pci/0000:01:00.0/aer_dev_correctable': 'RxErr 0\nTOTAL_ERR_COR 0\n',
};

/**
 Builds the paths one test's disposable state folder takes.

 @param stateDir - the folder this test owns

 @returns every path, pointed at the recorded host and that folder

 @example
 ```ts
 pathsIn('/tmp/state',);
 ```
 */
function pathsIn(stateDir: string,): ReturnType<typeof resolvePaths> {
  return resolvePaths({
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
    },
    home: stateDir,
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: sinceBoot.name,
      children: [
        it({
          name: 'says nothing was seen, naming every counter it looked at and every source it was not given',
          fn: async function nothingSeen() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'since-boot-',),);
            /**
             The paths that folder and the recorded host live at.
             */
            const paths = pathsIn(folder.path,);
            await mkdir(paths.stateDir, { recursive: true, },);
            const report = await sinceBoot({
              tree: recordedHost(HOST,).tree,
              paths,
              lookUp: async function noCommand() {
                return { found: false, };
              },
            },);
            expect(report.findings,).toEqual([],);
            expect(report.lines.join('\n',),).toContain('nothing was seen since the boot began',);
            expect(report.lines.join('\n',),).toContain('MCP 12 -> 12 (unchanged) (the polling timer, not errors)',);
            /**
             The whole answer, which the assertions read.
             */
            const answer = report.lines.join('\n',);
            expect(answer,).toContain('sources not given to the watcher:',);
            // This answer read no previous boot's journal, so it must not claim the journal holds none.
            expect(answer,).toContain('reset-heartbeat (not-configured): this answer read no previous boot',);
            expect(answer,).not.toContain('the journal holds no previous boot on this machine',);
            expect(report.lines.join('\n',),).toContain('zfs-pool-errors',);
            expect(report.lines.join('\n',),).toContain('mcelog-device',);
          },
        },),
        it({
          name: 'counts a recorded finding as something seen, and names it beside the counters',
          fn: async function somethingSeen() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'since-boot-seen-',),);
            /**
             The paths that folder and the recorded host live at.
             */
            const paths = pathsIn(folder.path,);
            await mkdir(paths.stateDir, { recursive: true, },);
            await writeFile(
              paths.matchesLog,
              `${JSON.stringify({
                verdict: 'attested',
                kind: 'machine-check',
                at: '2026-11-29T11:30:00.000Z',
                message: 'mce: [Hardware Error]: CPU 3: Machine Check: 0 Bank 13: be00000000000000',
                reason: 'the kernel decoded a machine check',
                source: 'journal',
              },)}\n`,
              'utf8',
            );
            /**
             The state a watcher would have left in this boot.
             */
            const state = {
              bootId: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
              bootTimeSeconds: 1_795_947_535,
              startedAt: '2026-11-29T10:19:40.000Z',
              bootCounters: {
                interrupts: { MCE: 0, MCP: 12, THR: 0, DFR: 0, },
                interruptRowsAbsent: [],
                blockCounters: { 'cpu0/umc_0/dram_ecc': 0, },
                aerCounters: { '0000:01:00.0/corrected/TOTAL_ERR_COR': 0, },
                aerUncorrectableCounters: { '0000:01:00.0/fatal/TOTAL_ERR_FATAL': 0, },
                machineCheck: {
                  cpus: 1,
                  checkIntervalSeconds: 0x3_00,
                  banksFullyDisabled: [],
                  ignoreCorrected: false,
                  dontLogCorrected: false,
                  printAll: false,
                },
              },
              lookalikes: { 'machine-check-vocabulary': 2, },
              sources: [],
              resetVerdict: 'previous-boot-clean',
              resetDetail: 'the previous boot ended with systemd-shutdown',
            };
            await writeFile(
              paths.stateFile,
              JSON.stringify(state,),
              'utf8',
            );
            const report = await sinceBoot({
              tree: recordedHost(HOST,).tree,
              paths,
              lookUp: async function noCommand() {
                return found('/usr/bin/none',);
              },
            },);
            expect(report.findings,).toHaveLength(1,);
            expect(report.findings[0]?.verdict,).toBe('attested',);
            expect(report.lines.join('\n',),).toContain('1 attested machine-check',);
            expect(report.lines.join('\n',),).toContain('2 machine-check-vocabulary',);
            expect(report.lines.join('\n',),).toContain('something was seen: 1 lines of hard evidence, 0 symptoms shown on the screen, and 0 symptoms counted and not shown',);
          },
        },),
        it({
          name: 'counts what the screen showed beside what it only counted, and says where the counted ones are',
          fn: async function countedBesideShown() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'since-boot-counted-',),);
            /**
             The paths that folder and the recorded host live at.
             */
            const paths = pathsIn(folder.path,);
            await mkdir(paths.stateDir, { recursive: true, },);
            /**
             A record of one process a test aborted on purpose, as a watcher that decided the screen keeps.
             */
            const countedAbort = {
              verdict: 'observed',
              kind: 'fatal-signal',
              at: '2026-11-29T22:46:36.560015Z',
              message: 'Process 3761929 (strace) of user 100999 terminated abnormally with signal 6/ABRT, processing...',
              reason: 'systemd-coredump recorded a process ending on a fatal signal',
              source: 'journal',
              screen: 'counted',
              screenWhy: 'the record names signal 6/ABRT, which no hardware exception delivers',
            };
            /**
             A record of a fault of the owner's own program, which the screen showed.
             */
            const shownFault = {
              verdict: 'observed',
              kind: 'fatal-signal',
              at: '2026-11-29T23:00:01.000000Z',
              message: 'Process 424242 (node) of user 1000 terminated abnormally with signal 11/SEGV, processing...',
              reason: 'systemd-coredump recorded a process ending on a fatal signal',
              source: 'journal',
              screen: 'normal',
            };
            await writeFile(
              paths.matchesLog,
              [
                countedAbort,
                countedAbort,
                shownFault,
              ].map(function toLine(finding,) {
                return `${JSON.stringify(finding,)}\n`;
              },)
                .join('',),
              'utf8',
            );
            /**
             The state a watcher would have left in this boot.
             */
            const state = {
              bootId: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
              bootTimeSeconds: 1_795_947_535,
              startedAt: '2026-11-29T10:19:40.000Z',
              bootCounters: {
                interrupts: { MCE: 0, MCP: 12, THR: 0, DFR: 0, },
                interruptRowsAbsent: [],
                blockCounters: {},
                aerCounters: {},
                aerUncorrectableCounters: {},
                machineCheck: {
                  cpus: 1,
                  checkIntervalSeconds: 0x3_00,
                  banksFullyDisabled: [],
                  ignoreCorrected: false,
                  dontLogCorrected: false,
                  printAll: false,
                },
              },
              lookalikes: {},
              sources: [],
              resetVerdict: 'previous-boot-clean',
              resetDetail: 'the previous boot ended with systemd-shutdown',
            };
            await writeFile(
              paths.stateFile,
              JSON.stringify(state,),
              'utf8',
            );
            /**
             The answer the command prints.
             */
            const report = await sinceBoot({
              tree: recordedHost(HOST,).tree,
              paths,
              lookUp: async function noCommand() {
                return { found: false, };
              },
            },);
            /**
             The whole answer, which the assertions read.
             */
            const answer = report.lines.join('\n',);
            expect(report.findings,).toHaveLength(3,);
            expect(answer,).toContain('2 observed fatal-signal (counted, not shown)',);
            expect(answer,).toContain('1 observed fatal-signal',);
            expect(answer,).toContain(`something was seen: 0 lines of hard evidence, 1 symptoms shown on the screen, and 2 symptoms counted and not shown; each counted one is in ${paths.matchesLog} and listed above with its line`,);
            // Every counted record is listed with its own line, so a reader reaches the line and not only the count.
            expect(answer.split('observed fatal-signal (counted, not shown): ',).length - 1,).toBe(2,);
          },
        },),
        it({
          name: 'says the same as the start about a source whose command failed: its own line, and its reason beside it',
          fn: async function sourceFailed() {
            /**
             This test's own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'since-boot-failed-',),);
            /**
             The paths that folder and the recorded host live at.
             */
            const paths = pathsIn(folder.path,);
            await mkdir(paths.stateDir, { recursive: true, },);
            /**
             The state a watcher would have left in this boot, with one source read and one whose command failed.
             */
            const state = {
              bootId: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
              bootTimeSeconds: 1_795_947_535,
              startedAt: '2026-11-29T10:19:40.000Z',
              bootCounters: {
                interrupts: { MCE: 0, MCP: 12, THR: 0, DFR: 0, },
                interruptRowsAbsent: [],
                blockCounters: {},
                aerCounters: {},
                aerUncorrectableCounters: {},
                machineCheck: {
                  cpus: 1,
                  checkIntervalSeconds: 0x3_00,
                  banksFullyDisabled: [],
                  ignoreCorrected: false,
                  dontLogCorrected: false,
                  printAll: false,
                },
              },
              lookalikes: {},
              sources: [
                {
                  id: 'journal-kernel',
                  what: 'the kernel own log lines',
                  reader: 'journalctl',
                  privilege: 'account',
                  state: 'read',
                  detail: 'read',
                },
                {
                  id: 'kernel-buffer',
                  what: 'the kernel ring buffer',
                  reader: 'the command the unit names',
                  privilege: 'root',
                  state: 'failed',
                  detail: 'the command the unit named did not answer: the command exited 1: read kernel buffer failed: Operation not permitted',
                },
              ],
              resetVerdict: 'previous-boot-clean',
              resetDetail: 'the previous boot ended with systemd-shutdown',
            };
            await writeFile(
              paths.stateFile,
              JSON.stringify(state,),
              'utf8',
            );
            const report = await sinceBoot({
              tree: recordedHost(HOST,).tree,
              paths,
              lookUp: async function noCommand() {
                return { found: false, };
              },
            },);
            /**
             The whole answer, which the assertions read.
             */
            const answer = report.lines.join('\n',);
            expect(answer,).toContain('sources read: journal-kernel',);
            expect(answer,).toContain('sources whose command failed: kernel-buffer',);
            expect(answer,).toContain('kernel-buffer (failed): the command the unit named did not answer',);
            expect(answer,).toContain('read kernel buffer failed: Operation not permitted',);
          },
        },),
        it({
          name: 'stops counting a recorded reset line once the journal shows the previous boot\'s clean ending',
          fn: async function dropsSupersededReset() {
            /**
             This test\'s own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'since-boot-clean-reset-',),);
            /**
             The paths that folder and the recorded host live at.
             */
            const paths = pathsIn(folder.path,);
            await mkdir(paths.stateDir, { recursive: true, },);
            await writeFile(
              paths.matchesLog,
              `${JSON.stringify({
                verdict: 'attested',
                kind: 'reset-without-clean-shutdown',
                at: '2026-11-29T10:18:55.000Z',
                message: 'ath12k_wifi7_pci 0000:09:00.0: time out while waiting for fw stats done',
                reason: 'the previous boot ended without systemd\'s shutdown writer',
                source: 'reset',
                screen: 'critical',
              },)}\n`,
              'utf8',
            );
            await writeFile(
              paths.stateFile,
              JSON.stringify({
                bootId: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
                bootTimeSeconds: 1_795_947_535,
                startedAt: '2026-11-29T10:19:40.000Z',
                bootCounters: {
                  interrupts: { MCE: 0, MCP: 12, THR: 0, DFR: 0, },
                  interruptRowsAbsent: [],
                  blockCounters: {},
                  aerCounters: {},
                  aerUncorrectableCounters: {},
                  machineCheck: {
                    cpus: 1,
                    checkIntervalSeconds: 0x3_00,
                    banksFullyDisabled: [],
                    ignoreCorrected: false,
                    dontLogCorrected: false,
                    printAll: false,
                  },
                },
                lookalikes: {},
                sources: [],
                resetVerdict: 'previous-boot-unclean',
                resetDetail: 'the previous boot ended without systemd\'s shutdown writer',
              },),
              'utf8',
            );
            /**
             The previous boot\'s tail as the journal now returns it: a clean shutdown.
             */
            const cleanTail: readonly JournalRecord[] = [
              {
                message: 'systemd-shutdown[1]: Sending SIGTERM to remaining processes...',
                transport: 'journal',
                at: '2026-11-29T10:18:34.000Z',
              },
              {
                message: 'Journal stopped',
                transport: 'journal',
                at: '2026-11-29T10:18:34.000Z',
              },
            ];
            /**
             A journal that returns the clean tail for the previous boot.

             @param args - the flags asked for and where records go

             @returns how many records it handed back

             @example
             ```ts
             await journal({ flags: ['--boot=-1'], onRecord, signal, },);
             ```
             */
            async function nowClean({
              flags,
              onRecord,
            }: Parameters<JournalReader>[0],): Promise<Found<number>> {
              if (flags.some((flag,) => flag.startsWith('--boot=',))) {
                for (const record of cleanTail) onRecord(record,);
                return found(cleanTail.length,);
              }
              return found(0,);
            }
            const journal: JournalReader = nowClean;
            const report = await sinceBoot({
              tree: recordedHost(HOST,).tree,
              paths,
              lookUp: async function noCommand() {
                return { found: false, };
              },
              journal,
            },);
            const answer = report.lines.join('\n',);
            expect(report.findings,).toEqual([],);
            expect(answer,).toContain('findings since the boot began: 0',);
            expect(answer,).toContain('no longer counted',);
            expect(answer,).not.toContain('1 attested reset-without-clean-shutdown',);
          },
        },),
        it({
          name: 'keeps counting a recorded reset line when the previous boot\'s tail still lacks the shutdown writer',
          fn: async function keepsUnconfirmedReset() {
            /**
             This test\'s own disposable state folder.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'since-boot-short-reset-',),);
            /**
             The paths that folder and the recorded host live at.
             */
            const paths = pathsIn(folder.path,);
            await mkdir(paths.stateDir, { recursive: true, },);
            await writeFile(
              paths.matchesLog,
              `${JSON.stringify({
                verdict: 'attested',
                kind: 'reset-without-clean-shutdown',
                at: '2026-11-29T10:18:55.000Z',
                message: 'ath12k_wifi7_pci 0000:09:00.0: time out while waiting for fw stats done',
                reason: 'the previous boot ended without systemd\'s shutdown writer',
                source: 'reset',
                screen: 'critical',
              },)}\n`,
              'utf8',
            );
            await writeFile(
              paths.stateFile,
              JSON.stringify({
                bootId: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
                bootTimeSeconds: 1_795_947_535,
                startedAt: '2026-11-29T10:19:40.000Z',
                bootCounters: {
                  interrupts: { MCE: 0, MCP: 12, THR: 0, DFR: 0, },
                  interruptRowsAbsent: [],
                  blockCounters: {},
                  aerCounters: {},
                  aerUncorrectableCounters: {},
                  machineCheck: {
                    cpus: 1,
                    checkIntervalSeconds: 0x3_00,
                    banksFullyDisabled: [],
                    ignoreCorrected: false,
                    dontLogCorrected: false,
                    printAll: false,
                  },
                },
                lookalikes: {},
                sources: [],
                resetVerdict: 'previous-boot-unclean',
                resetDetail: 'the previous boot ended without systemd\'s shutdown writer',
              },),
              'utf8',
            );
            /**
             The previous boot\'s tail as the journal returns it: still without a shutdown writer.
             */
            const shortTail: readonly JournalRecord[] = [
              {
                message: 'ath12k_wifi7_pci 0000:09:00.0: time out while waiting for fw stats done',
                transport: 'journal',
                at: '2026-11-29T10:18:34.000Z',
              },
            ];
            /**
             A journal that returns that short tail for the previous boot.

             @param args - the flags asked for and where records go

             @returns how many records it handed back

             @example
             ```ts
             await journal({ flags: ['--boot=-1'], onRecord, signal, },);
             ```
             */
            async function stillShort({
              flags,
              onRecord,
            }: Parameters<JournalReader>[0],): Promise<Found<number>> {
              if (flags.some((flag,) => flag.startsWith('--boot=',))) {
                for (const record of shortTail) onRecord(record,);
                return found(shortTail.length,);
              }
              return found(0,);
            }
            const journal: JournalReader = stillShort;
            const report = await sinceBoot({
              tree: recordedHost(HOST,).tree,
              paths,
              lookUp: async function noCommand() {
                return { found: false, };
              },
              journal,
            },);
            const answer = report.lines.join('\n',);
            expect(report.findings,).toHaveLength(1,);
            expect(answer,).toContain('1 attested reset-without-clean-shutdown',);
            expect(answer,).not.toContain('no longer counted',);
          },
        },),
      ],
    },),
  ],
},);
