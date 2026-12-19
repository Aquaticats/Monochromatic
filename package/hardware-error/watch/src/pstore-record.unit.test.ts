import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { classifyRecord, } from './classify.ts';
import {
  SYSTEMD_PSTORE_JOURNAL_LINE,
} from './fixtures/systemd-pstore-journal-entry.ts';
import {
  found,
  NOT_FOUND,
} from './found.ts';
import {
  parseJournalLine,
} from './journal-reader.ts';
import {
  handleJournalRecord,
  type PassContext,
} from './pass.ts';
import { resolvePaths, } from './paths.ts';
import { NO_OPTIONAL_READS, } from './sources/optional-source-reports.ts';
import { surveySources, } from './sources/survey.ts';
import { recordedHost, } from './test-host.ts';
import type {
  Finding,
  JournalRecord,
} from './types.ts';

/**
 The journal line parsed into the fields the watcher reads.
 
 @returns the record, failing the test when the fixture is not a journal record

 @example
 ```ts
 const record = pstoreRecord();
 ```
 */
function pstoreRecord(): JournalRecord {
  const parsed = parseJournalLine(SYSTEMD_PSTORE_JOURNAL_LINE,);
  expect(parsed.found,).toBe(true,);
  if (!parsed.found) {
    throw new Error('the systemd-pstore fixture did not parse as a journal record',);
  }
  return parsed.value;
}

await describe({
  name: '',
  children: [
    describe({
      name: parseJournalLine.name,
      children: [
        it({
          name: 'keeps the unit, identifier and FILE contents of a systemd-pstore record',
          fn: async function reads() {
            const record = pstoreRecord();
            expect(record.unit,).toBe('systemd-pstore.service',);
            expect(record.syslogIdentifier,).toBe('systemd-pstore',);
            expect(record.file,).toBe('Kernel panic - not syncing: Fatal machine check\n',);
          },
        },),
      ],
    },),
    describe({
      name: classifyRecord.name,
      children: [
        it({
          name: 'reports a systemd-pstore record as a possible sign, not a lookalike',
          fn: async function classifies() {
            const classification = classifyRecord(pstoreRecord(),);
            expect(classification.found,).toBe(true,);
            if (!classification.found) return;
            expect(classification.value.verdict,).toBe('observed',);
            expect(classification.value.kind,).toBe('pstore-record',);
          },
        },),
        it({
          name: 'does not read a PStore message from another unit as a pstore record',
          fn: async function otherUnit() {
            const classification = classifyRecord({
              message: 'PStore dmesg-erst-1797721500 moved to /var/lib/systemd/pstore/1797721500/dmesg-erst-1797721500',
              transport: 'journal',
              at: '2026-12-19T02:00:00.000Z',
              unit: 'another.service',
              syslogIdentifier: 'another',
            },);
            expect(classification.found,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: handleJournalRecord.name,
      children: [
        it({
          name: 'carries the pstore message and its FILE contents into the recorded finding',
          fn: async function records() {
            const recorded: Finding[] = [];
            const context: PassContext = {
              tree: recordedHost({},).tree,
              paths: resolvePaths({
                env: { HARDWARE_ERROR_WATCH_STATE_DIR: '/state', },
                home: '/state',
              },),
              lookalikes: {},
              countLookalike: function count() {},
              say: function say() {},
              record: async function record(finding,) {
                recorded.push(finding,);
                return true;
              },
            };
            const handled = await handleJournalRecord({
              record: pstoreRecord(),
              context,
            },);
            expect(handled.found,).toBe(true,);
            expect(recorded,).toHaveLength(1,);
            expect(recorded[0]?.source,).toBe('journal',);
            expect(recorded[0]?.message,).toContain('PStore dmesg-erst-1797721500',);
            expect(recorded[0]?.message,).toContain('Kernel panic - not syncing: Fatal machine check',);
          },
        },),
      ],
    },),
    describe({
      name: surveySources.name,
      children: [
        it({
          name: 'lists pstore as read from the journal by this account, not as a root-only source it cannot read',
          fn: async function pstoreSource() {
            const stateDir = join(scratchRoot(), 'hardware-error-watch-state',);
            const reports = await surveySources({
              tree: recordedHost({
                '/proc/interrupts': 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
                '/sys/mc/machinecheck0/check_interval': '300\n',
                '/sys/restrict': '1\n',
              },).tree,
              paths: resolvePaths({
                env: {
                  HARDWARE_ERROR_WATCH_STATE_DIR: stateDir,
                  HARDWARE_ERROR_WATCH_INTERRUPTS_FILE: '/proc/interrupts',
                  HARDWARE_ERROR_WATCH_MACHINE_CHECK_ROOT: '/sys/mc',
                  HARDWARE_ERROR_WATCH_PCI_ROOT: '/sys/pci',
                  HARDWARE_ERROR_WATCH_EDAC_ROOT: '/sys/edac',
                  HARDWARE_ERROR_WATCH_ACPI_TABLES_ROOT: '/sys/acpi',
                  HARDWARE_ERROR_WATCH_BOOT_ID_FILE: '/proc/boot_id',
                  HARDWARE_ERROR_WATCH_PROC_STAT_FILE: '/proc/stat',
                  HARDWARE_ERROR_WATCH_UPTIME_FILE: '/proc/uptime',
                  HARDWARE_ERROR_WATCH_DMESG_RESTRICT_FILE: '/sys/restrict',
                },
                home: stateDir,
              },),
              commandPath: async function installed(name: string,) {
                return name === 'journalctl' ? found('/usr/bin/journalctl',) : NOT_FOUND;
              },
              machineCheckCpus: found(1,),
              bootTailLines: found(0,),
              optional: NO_OPTIONAL_READS,
            },);
            const pstore = reports.find((report,) => report.id === 'pstore',);
            expect(pstore,).toBeDefined();
            if (pstore === undefined) return;
            expect(pstore.privilege,).toBe('account',);
            expect(pstore.state,).toBe('read',);
            expect(pstore.reader,).toContain('journal',);
            expect(pstore.detail,).toContain('systemd-pstore.service',);
          },
        },),
      ],
    },),
  ],
},);
