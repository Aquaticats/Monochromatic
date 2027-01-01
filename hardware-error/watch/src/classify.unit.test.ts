import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { classifyRecord, } from './classify.ts';
import {
  BAD_PAGE_LINE,
  BOOT_INFO_MCE_DECODING,
  BTRFS_CHECKSUM_LINE,
  BTRFS_SPACE_LINE,
  CLOCKSOURCE_TIMEOUT_LINE,
  CONTAINER_ABORT_COMPANION,
  CONTAINER_ABORT_RECORD,
  CORRECTED_MACHINE_CHECK,
  DECODED_MACHINE_CHECK,
  MEMORY_FAILURE_LINE,
  PCIE_CORRECTED_LINE,
  QUOTED_COMMAND_LINE_RECORD,
  SEGFAULT_LINE,
  TEST_NAME_HOLDING_FALSE_POSITIVES,
  TEST_NAME_HOLDING_OOPS,
  USERS_HANDS_MACHINE_CHECK_CLAIM,
} from './fixtures/journal-lines.ts';

await describe({
  name: '',
  children: [
    describe({
      name: classifyRecord.name,
      children: [
        //region Hard evidence: the kernel or firmware recording the fault itself

        ...([
          ['a decoded machine check', DECODED_MACHINE_CHECK, 'machine-check',],
          ['a corrected machine check', CORRECTED_MACHINE_CHECK, 'machine-check',],
          ['a memory failure', MEMORY_FAILURE_LINE, 'memory-failure',],
          ['a bad page state', BAD_PAGE_LINE, 'bad-page-state',],
          ['a filesystem checksum failure', BTRFS_CHECKSUM_LINE, 'filesystem-checksum',],
          ['a PCIe corrected error', PCIE_CORRECTED_LINE, 'pcie-aer-record',],
        ] as const).map(function toCase(entry,) {
          const [name, record, kind,] = entry;
          return it({
            name: `reads ${name} as hard evidence`,
            fn: async function classifies() {
              const classification = classifyRecord(record,);
              expect(classification.found,).toBe(true,);
              if (!classification.found) return;
              expect(classification.value.verdict,).toBe('attested',);
              expect(classification.value.kind,).toBe(kind,);
            },
          },);
        },),

        //endregion Hard evidence

        //region Symptoms: an effect a faulty CPU or memory could cause, and other causes explain as well

        ...([
          ['a process segfault', SEGFAULT_LINE,],
          ['a test container abort recorded by systemd-coredump', CONTAINER_ABORT_RECORD,],
        ] as const).map(function toCase(entry,) {
          const [name, record,] = entry;
          return it({
            name: `reads ${name} as a symptom, never as evidence`,
            fn: async function classifies() {
              const classification = classifyRecord(record,);
              expect(classification.found,).toBe(true,);
              if (!classification.found) return;
              expect(classification.value.verdict,).toBe('observed',);
            },
          },);
        },),

        it({
          name: 'reads a clocksource watchdog timeout as a symptom, because a CPU that answered its handshake late is a sign of a stall',
          fn: async function classifies() {
            const classification = classifyRecord(CLOCKSOURCE_TIMEOUT_LINE,);
            expect(classification.found,).toBe(true,);
            if (!classification.found) return;
            expect(classification.value.verdict,).toBe('observed',);
            expect(classification.value.kind,).toBe('stall',);
          },
        },),

        //endregion Symptoms

        //region Lines that only look like signs, each measured on this machine

        it({
          name: 'counts the kernel\'s MCE boot-info line as a lookalike, not a machine check',
          fn: async function classifies() {
            const classification = classifyRecord(BOOT_INFO_MCE_DECODING,);
            expect(classification.found,).toBe(true,);
            if (!classification.found) return;
            expect(classification.value.verdict,).toBe('lookalike',);
            expect(classification.value.kind,).toBe('machine-check-vocabulary',);
            expect(classification.value.reason,).toContain('not a record of an error',);
          },
        },),
        it({
          name: 'counts a userspace unit\'s machine-check text as a lookalike, naming the transport it came from',
          fn: async function classifies() {
            const classification = classifyRecord(USERS_HANDS_MACHINE_CHECK_CLAIM,);
            expect(classification.found,).toBe(true,);
            if (!classification.found) return;
            expect(classification.value.verdict,).toBe('lookalike',);
            expect(classification.value.kind,).toBe('machine-check-from-stdout',);
          },
        },),
        it({
          name: 'answers nothing for a test name whose `loops` and `redacted` held the naive pattern\'s `oops` and `edac`',
          fn: async function classifies() {
            expect(classifyRecord(TEST_NAME_HOLDING_OOPS,).found,).toBe(false,);
            expect(classifyRecord(TEST_NAME_HOLDING_FALSE_POSITIVES,).found,).toBe(false,);
          },
        },),
        it({
          name: 'counts systemd-coredump\'s companion line as a lookalike so the record is not counted twice',
          fn: async function classifies() {
            const classification = classifyRecord(CONTAINER_ABORT_COMPANION,);
            expect(classification.found,).toBe(true,);
            if (!classification.found) return;
            expect(classification.value.verdict,).toBe('lookalike',);
            expect(classification.value.kind,).toBe('coredump-companion',);
          },
        },),
        it({
          name: 'counts a Btrfs line about a full disk as a lookalike, because it names no checksum',
          fn: async function classifies() {
            const classification = classifyRecord(BTRFS_SPACE_LINE,);
            expect(classification.found,).toBe(false,);
          },
        },),

        it({
          name: 'answers nothing for a systemd unit-start line, because everything after it is the command line that unit quoted',
          fn: async function classifies() {
            const classification = classifyRecord(QUOTED_COMMAND_LINE_RECORD,);
            expect(classification.found,).toBe(false,);
          },
        },),

        //endregion Lines that only look like signs

        it({
          name: 'answers nothing at all for a routine line',
          fn: async function classifies() {
            const classification = classifyRecord({
              message: 'systemd[1]: Started Daily apt download activities.',
              transport: 'journal',
              at: '2026-11-29T05:30:00-05:00',
            },);
            expect(classification.found,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
