import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readMachineCheckRows,
  readRow,
  risenRows,
} from './interrupt-counters.ts';

/**
 The first lines of this machine's /proc/interrupts at 2026-11-29T05:50, captured whole: the CPU header
 followed by the six machine-check rows, with MCP at 6 per CPU and every other row at zero.
 */
const CAPTURED_ROWS = [
  '           CPU0       CPU1       CPU2',
  ' NMI:          0          0          0   Non-maskable interrupts',
  ' TRM:          0          0          0   Thermal event interrupts',
  ' THR:          0          0          0   Threshold APIC interrupts',
  ' DFR:          0          0          0   Deferred Error APIC interrupts',
  ' MCE:          0          0          0   Machine check exceptions',
  ' MCP:          6          6          6   Machine check polls',
  '',
].join('\n',);

await describe({
  name: '',
  children: [
    describe({
      name: readRow.name,
      children: [
        it({
          name: 'sums one row over every CPU and stops at the loose text',
          fn: async function sums() {
            expect(readRow({ text: CAPTURED_ROWS, label: 'MCP', },),).toEqual({
              present: true,
              total: 18,
            },);
          },
        },),
        it({
          name: 'reports a row the file does not hold as absent rather than zero',
          fn: async function absent() {
            expect(readRow({ text: 'MCE: 0 0 0 x\n', label: 'THR', },),).toEqual({
              present: false,
              total: 0,
            },);
          },
        },),
        it({
          name: 'counts a row whose per-CPU columns are all zero as a row',
          fn: async function zeroes() {
            expect(readRow({ text: CAPTURED_ROWS, label: 'MCE', },),).toEqual({
              present: true,
              total: 0,
            },);
          },
        },),
      ],
    },),
    describe({
      name: readMachineCheckRows.name,
      children: [
        it({
          name: 'sums MCP over the CPUs and names the rows the kernel prints',
          fn: async function sumsAll() {
            const reading = readMachineCheckRows(CAPTURED_ROWS,);
            expect(reading.counts,).toEqual({
              MCE: 0,
              MCP: 18,
              THR: 0,
              DFR: 0,
            },);
            expect(reading.absent,).toEqual([],);
          },
        },),
        it({
          name: 'names THR and DFR as rows the kernel does not print',
          fn: async function absentRows() {
            const reading = readMachineCheckRows('MCE: 0 0 x\nMCP: 1 1 y\n',);
            expect(reading.absent,).toEqual(['THR', 'DFR',],);
          },
        },),
      ],
    },),
    describe({
      name: risenRows.name,
      children: [
        it({
          name: 'names a row whose total grew, with both numbers',
          fn: async function rose() {
            expect(risenRows({
              before: { MCE: 0, MCP: 6, THR: 0, DFR: 0, },
              after: { MCE: 0, MCP: 12, THR: 3, DFR: 0, },
            },),).toEqual([
              ['MCP', 6, 12,],
              ['THR', 0, 3,],
            ],);
          },
        },),
        it({
          name: 'answers nothing when no row moved',
          fn: async function unchanged() {
            expect(risenRows({
              before: { MCE: 0, MCP: 6, THR: 0, DFR: 0, },
              after: { MCE: 0, MCP: 6, THR: 0, DFR: 0, },
            },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
