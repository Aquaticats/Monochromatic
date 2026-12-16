import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  countersThatFell,
  counterFindings,
  readCounters,
} from './counters.ts';
import { recordedHost, } from './test-host.ts';
import type { CounterSnapshot, } from './types.ts';

/**
 A cycle's boot baseline: no machine check, the poller at 6 per CPU, and a memory controller counter at zero.
 */
const BEFORE: CounterSnapshot = {
  interrupts: { MCE: 0, MCP: 18, THR: 0, DFR: 0, },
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
};

/**
 The time one pass stamps its findings with.
 */
const AT = '2026-11-29T06:00:00-05:00';

await describe({
  name: '',
  children: [
    describe({
      name: readCounters.name,
      children: [
        it({
          name: 'reads the interrupt table, the bank blocks and the PCIe counters through one host',
          fn: async function reads() {
            const host = recordedHost({
              '/proc/interrupts': 'MCE: 0 0 x\nMCP: 6 6 y\nTHR: 0 0 z\nDFR: 0 0 w\n',
              '/sys/mc/machinecheck0/check_interval': '300\n',
              '/sys/mc/machinecheck0/umc_0/dram_ecc/error_count': '2\n',
              '/sys/pci/0000:01:00.0/aer_dev_correctable': 'RxErr 0\nTOTAL_ERR_COR 1\n',
              '/sys/pci/0000:01:00.0/aer_dev_fatal': 'Undefined 0\nTOTAL_ERR_FATAL 0\n',
            },);
            const counters = await readCounters({
              tree: host.tree,
              paths: {
                interrupts: '/proc/interrupts',
                machineCheckRoot: '/sys/mc',
                pciRoot: '/sys/pci',
                btrfsRoot: '/sys/btrfs',
                zpoolStatus: ['zpool', 'status', '-x',],
                edacRoot: '/sys/edac',
                pstoreRoot: '/sys/pstore',
                acpiTablesRoot: '/sys/acpi',
                bootId: '/proc/boot_id',
                stat: '/proc/stat',
                uptime: '/proc/uptime',
                dmesgRestrict: '/proc/restrict',
                stateDir: '/state',
                matchesLog: '/state/matches.jsonl',
                stateFile: '/state/state.json',
                heartbeat: '/state/heartbeat.json',
                journalProgram: 'journalctl',
                optional: {},
              },
            },);
            expect(counters.interrupts.MCP,).toBe(12,);
            expect(counters.blockCounters,).toEqual({ 'cpu0/umc_0/dram_ecc': 2, },);
            expect(counters.aerCounters,).toEqual({ '0000:01:00.0/corrected/TOTAL_ERR_COR': 1, },);
            expect(counters.aerUncorrectableCounters,).toEqual({ '0000:01:00.0/fatal/TOTAL_ERR_FATAL': 0, },);
          },
        },),
      ],
    },),
    describe({
      name: counterFindings.name,
      children: [
        it({
          name: 'never makes a finding of a rise in MCP, the polling timer',
          fn: async function pollingTimer() {
            const findings = counterFindings({
              before: BEFORE,
              after: { ...BEFORE, interrupts: { ...BEFORE.interrupts, MCP: 24, }, },
              at: AT,
            },);
            expect(findings,).toEqual([],);
          },
        },),
        it({
          name: 'reads a rise in MCE as hard evidence',
          fn: async function machineCheckRow() {
            const findings = counterFindings({
              before: BEFORE,
              after: { ...BEFORE, interrupts: { ...BEFORE.interrupts, MCE: 2, }, },
              at: AT,
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.verdict,).toBe('attested',);
            expect(findings[0]?.message,).toBe('MCE: 0 -> 2',);
          },
        },),
        it({
          name: 'reads a rise in the memory controller\'s block counter as hard evidence',
          fn: async function memoryController() {
            const findings = counterFindings({
              before: BEFORE,
              after: { ...BEFORE, blockCounters: { 'cpu0/umc_0/dram_ecc': 3, }, },
              at: AT,
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.kind,).toBe('machine-check-counter',);
            expect(findings[0]?.reason,).toContain('memory controller',);
          },
        },),
        it({
          name: 'reads a rise in a PCIe corrected-error counter as hard evidence',
          fn: async function pcie() {
            const findings = counterFindings({
              before: BEFORE,
              after: { ...BEFORE, aerCounters: { '0000:01:00.0/corrected/TOTAL_ERR_COR': 4, }, },
              at: AT,
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.kind,).toBe('pcie-aer-counter',);
          },
        },),
        it({
          name: 'reads a rise in a PCIe uncorrectable-error counter as hard evidence of a transfer the link lost',
          fn: async function uncorrectable() {
            const findings = counterFindings({
              before: BEFORE,
              after: {
                ...BEFORE,
                aerUncorrectableCounters: { '0000:01:00.0/fatal/TOTAL_ERR_FATAL': 2, },
              },
              at: AT,
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.kind,).toBe('pcie-aer-uncorrectable-counter',);
            expect(findings[0]?.reason,).toContain('could not deliver',);
          },
        },),
        it({
          name: 'answers nothing when no counter moved',
          fn: async function unchanged() {
            expect(counterFindings({
              before: BEFORE,
              after: BEFORE,
              at: AT,
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: countersThatFell.name,
      children: [
        it({
          name: 'names a counter that went backwards, which means it restarted',
          fn: async function fell() {
            expect(countersThatFell({
              before: { ...BEFORE, blockCounters: { 'cpu0/umc_0/dram_ecc': 4, }, },
              after: BEFORE,
            },),).toEqual([['cpu0/umc_0/dram_ecc', 4, 0,],],);
          },
        },),
        it({
          name: 'answers nothing when every counter held or rose',
          fn: async function held() {
            expect(countersThatFell({
              before: BEFORE,
              after: BEFORE,
            },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
