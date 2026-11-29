import { mkdtempDisposable,writeFile } from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  bootTailFlags,
  followFlags,
  parseJournalLine,
  readJournal,
  sinceFlags,
} from './journal-reader.ts';
import type { JournalRecord, } from './types.ts';

/**
 One journalctl JSON line, captured from this machine's system journal at 2026-11-29T05:50: the kernel's
 `clocksource` line, with the fields journald attaches to a kernel record: the receive time in
 `__REALTIME_TIMESTAMP`, and the kernel's own stamp of the record in `_SOURCE_MONOTONIC_TIMESTAMP`.
 */
const KERNEL_JSON = JSON.stringify({
  __REALTIME_TIMESTAMP: '1795950085715344',
  _SOURCE_MONOTONIC_TIMESTAMP: '2550381148',
  MESSAGE: 'clocksource: Watchdog remote CPU 2 read timed out',
  _TRANSPORT: 'kernel',
  SYSLOG_IDENTIFIER: 'kernel',
  PRIORITY: '6',
},);

/**
 One journalctl JSON line for a container's abort, captured from the same boot: no `_TRANSPORT` field beyond
 journald's own `journal`, and the container's name in `CONTAINER_NAME`.
 */
const CONTAINER_JSON = JSON.stringify({
  __REALTIME_TIMESTAMP: '1795950108000000',
  MESSAGE: 'Process 217359 (git_policy_cli-) of user 100999 terminated abnormally with signal 6/ABRT, processing...',
  _TRANSPORT: 'journal',
  _COMM: 'systemd-coredum',
  _PID: '217360',
  CONTAINER_NAME: 'gpc-gate-native',
},);

await describe({
  name: '',
  children: [
    describe({
      name: parseJournalLine.name,
      children: [
        it({
          name: 'reads the fields the classifier uses out of a kernel record',
          fn: async function kernel() {
            const parsed = parseJournalLine(KERNEL_JSON,);
            expect(parsed.found,).toBe(true,);
            if (!parsed.found) return;
            expect(parsed.value.transport,).toBe('kernel',);
            // journald's microsecond stamp 1795950085715344 is 2026-11-29T11:01:25.715Z, which `date`
            // and the conversion agree on.
            expect(parsed.value.at,).toBe('2026-11-29T11:01:25.715Z',);
            // The kernel's own stamp of the same record, which is the number a ring-buffer line carries as
            // its `[ 2550.381148 ]` prefix.
            expect(parsed.value.kernelStampUsec,).toBe(2_550_381_148,);
          },
        },),
        it({
          name: 'keeps the container name and the process identity of a userspace record',
          fn: async function container() {
            const parsed = parseJournalLine(CONTAINER_JSON,);
            expect(parsed.found,).toBe(true,);
            if (!parsed.found) return;
            expect(parsed.value.container,).toBe('gpc-gate-native',);
            expect(parsed.value.comm,).toBe('systemd-coredum',);
            expect(parsed.value.pid,).toBe('217360',);
            // A userspace record carries no kernel stamp, so it keys on its time and text alone.
            expect(parsed.value.kernelStampUsec,).toBeUndefined();
          },
        },),
        it({
          name: 'answers nothing for a line that is not JSON',
          fn: async function notJson() {
            expect(parseJournalLine('-- No entries --',).found,).toBe(false,);
          },
        },),
        it({
          name: 'answers nothing for a JSON line without a message',
          fn: async function noMessage() {
            expect(parseJournalLine('{"_TRANSPORT":"kernel"}',).found,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: readJournal.name,
      children: [
        it({
          name: 'hands every record of the file its program prints to the callback',
          fn: async function reads() {
            /**
             A disposable folder holding the recorded journal output.
             */
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'journal-reader-',),);
            /**
             The recorded output, one JSON line per record.
             */
            const capture = join(folder.path, 'capture.jsonl',);
            await writeFile(capture, `${KERNEL_JSON}\n${CONTAINER_JSON}\n`, 'utf8',);
            /**
             The records the reader handed back.
             */
            const records: JournalRecord[] = [];
            const status = await readJournal({
              flags: [capture,],
              onRecord: function keep(record,) {
                records.push(record,);
              },
              signal: new AbortController().signal,
              program: '/bin/cat',
            },);
            expect(status.found,).toBe(true,);
            expect(records,).toHaveLength(2,);
            expect(records[1]?.container,).toBe('gpc-gate-native',);
          },
        },),
      ],
    },),
    describe({
      name: 'flag builders',
      children: [
        it({
          name: 'asks for the system journal, bounded lines and JSON output',
          fn: async function flags() {
            expect(sinceFlags({ since: '2026-11-27T05:49:00-05:00', lines: 5, },),).toEqual([
              '--system',
              '--lines=5',
              '--since=2026-11-27T05:49:00-05:00',
              '--output=json',
              '--no-pager',
            ],);
            expect(followFlags(),).toContain('--follow',);
            expect(bootTailFlags({ boot: -1, lines: 40, },),).toContain('--boot=-1',);
          },
        },),
      ],
    },),
  ],
},);
