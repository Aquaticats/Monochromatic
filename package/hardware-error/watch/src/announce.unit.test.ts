import { startLines, } from './announce.ts';
import type { ResetConclusion, } from './reset.ts';
import type {
  CounterSnapshot,
  SourceReport,
} from './types.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 This boot's clock, as a start reads it.
 */
const CLOCK = {
  bootId: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
  bootTimeSeconds: 1_795_947_535,
  uptimeSeconds: 5_449,
};

/**
 Every counter at start, with the kernel reporting corrected errors.
 */
const COUNTERS: CounterSnapshot = {
  interrupts: { MCE: 0, MCP: 544, THR: 0, DFR: 0, },
  interruptRowsAbsent: [],
  blockCounters: { 'cpu0/umc_0/dram_ecc': 0, },
  aerCounters: { '0000:01:00.0/corrected/TOTAL_ERR_COR': 0, },
  aerUncorrectableCounters: { '0000:01:00.0/fatal/TOTAL_ERR_FATAL': 0, },
  machineCheck: {
    cpus: 32,
    checkIntervalSeconds: 0x3_00,
    banksFullyDisabled: [],
    ignoreCorrected: false,
    dontLogCorrected: false,
    printAll: false,
  },
};

/**
 The reset verdict a first start reaches.
 */
const RESET: ResetConclusion = {
  verdict: 'first-run',
  detail: 'no heartbeat yet, so this watcher has not run in an earlier boot',
  lastWords: '',
};

/**
 One source, as a start's inventory reports it.
 
 @param id - the source's name
 
 @param privilege - who may read it
 
 @param state - what this start found
 
 @returns the report

 @example
 ```ts
 report({ id: 'drive-error-log', privilege: 'root', state: 'not-given', },);
 ```
 */
function report({
  id,
  privilege,
  state,
}: Readonly<{
  id: string;
  privilege: 'account' | 'root';
  state: SourceReport['state'];
}>): SourceReport {
  return {
    id,
    what: `${id} reports something`,
    reader: `a read for ${id}`,
    privilege,
    state,
    detail: `${id} says what this start found`,
  };
}

await describe({
  name: startLines.name,
  children: [
    it({
      name: 'names every source it read on one line, and the sources it was not given and the ones this machine does not have on lines of their own',
      fn: async function names() {
        const lines = startLines({
          clock: CLOCK,
          counters: COUNTERS,
          reports: [
            report({ id: 'journal-kernel', privilege: 'account', state: 'read', },),
            report({ id: 'drive-error-log', privilege: 'root', state: 'not-given', },),
            report({ id: 'rasdaemon', privilege: 'root', state: 'absent', },),
          ],
          reset: RESET,
          journalFrom: '2026-11-27T12:00:00.000Z',
        },);
        /**
         The line naming what was read.
         */
        const read = lines.find((line,) => line.text.startsWith('SOURCES-READ',),);
        expect(read?.text,).toBe('SOURCES-READ journal-kernel',);
        /**
         The line naming what this start was not given.
         */
        const withheld = lines.find((line,) => line.text.startsWith('SOURCES-NOT-GIVEN',),);
        expect(withheld?.level,).toBe('warn',);
        expect(withheld?.text,).toContain('drive-error-log',);
        expect(withheld?.text,).not.toContain('rasdaemon',);
        /**
         The line naming what this machine does not have, which is a different fact from not being given it.
         */
        const absent = lines.find((line,) => line.text.startsWith('SOURCES-ABSENT',),);
        expect(absent?.text,).toContain('rasdaemon',);
      },
    },),
    it({
      name: 'names a source whose command failed with what the command said, at warn, and never as one it was not given',
      fn: async function failed() {
        const lines = startLines({
          clock: CLOCK,
          counters: COUNTERS,
          reports: [
            {
              ...report({ id: 'kernel-buffer', privilege: 'root', state: 'failed', },),
              detail: 'the command the unit named did not answer: the command exited 1: read kernel buffer failed: Operation not permitted',
            },
          ],
          reset: RESET,
          journalFrom: '2026-11-27T12:00:00.000Z',
        },);
        /**
         The line naming the source whose command failed.
         */
        const failedLine = lines.find((line,) => line.text.startsWith('SOURCES-FAILED',),);
        expect(failedLine?.level,).toBe('warn',);
        expect(failedLine?.text,).toContain('kernel-buffer',);
        expect(failedLine?.text,).toContain('read kernel buffer failed: Operation not permitted',);
        /**
         The line naming what this start was not given, which this failed source does not belong to.
         */
        const withheld = lines.find((line,) => line.text.startsWith('SOURCES-NOT-GIVEN',),);
        expect(withheld?.text ?? '',).not.toContain('kernel-buffer',);
      },
    },),
    it({
      name: 'says a start that cannot read an ECC count is left with the effects of a memory error, in the report\'s own words',
      fn: async function ecc() {
        const lines = startLines({
          clock: CLOCK,
          counters: COUNTERS,
          reports: [report({ id: 'edac', privilege: 'account', state: 'absent', },),],
          reset: RESET,
          journalFrom: '2026-11-27T12:00:00.000Z',
        },);
        /**
         The line about memory errors.
         */
        const eccLine = lines.find((line,) => line.text.startsWith('MEMORY-ECC',),);
        expect(eccLine?.text,).toBe('MEMORY-ECC edac says what this start found',);
      },
    },),
    it({
      name: 'says which switches decide whether corrected errors are reported, and warns when the kernel is told not to report them',
      fn: async function switches() {
        const lines = startLines({
          clock: CLOCK,
          counters: { ...COUNTERS, machineCheck: { ...COUNTERS.machineCheck, ignoreCorrected: true, }, },
          reports: [report({ id: 'edac', privilege: 'account', state: 'absent', },),],
          reset: RESET,
          journalFrom: '2026-11-27T12:00:00.000Z',
        },);
        /**
         The line about corrected errors.
         */
        const corrected = lines.find((line,) => line.text.startsWith('CORRECTED-ERRORS-NOT-REPORTED',),);
        expect(corrected?.level,).toBe('warn',);
        expect(corrected?.text,).toContain('ignore_ce=1',);
      },
    },),
  ],
},);
