// Reads the machine-check rows of /proc/interrupts.
//
// The rows exist because `irq_stat_info` in arch/x86/kernel/irq.c registers a counter per interrupt
// vector, and `arch_show_interrupts` prints one line per registered counter:
//   MCE  Machine check exceptions        (CONFIG_X86_MCE)
//   MCP  Machine check polls             (CONFIG_X86_MCE)
//   THR  Threshold APIC interrupts       (CONFIG_X86_MCE_THRESHOLD)
//   DFR  Deferred Error APIC interrupts  (CONFIG_X86_MCE_AMD, AMD and Hygon only)
// A line reads `LABEL:` then one count per CPU, then loose text; the counts are per CPU, so a total is
// their sum.
//
// MCP is not an error counter. The kernel raises that vector on its own polling timer, whether or not a
// bank held anything, so a machine with MCP 6 per CPU and MCE 0 has found nothing: the poll ran. MCP is
// printed beside the others so a reader can tell "the poller ran and found nothing" from "the poller never
// ran", which is what a wrong `check_interval` or `ignore_ce` would produce.

import {
  DECIMAL_RADIX,
  MACHINE_CHECK_INTERRUPTS,
} from '../constants.ts';
import {
  DECIMAL_TOKEN,
  WHITESPACE,
} from '../classify-patterns.ts';
import type { InterruptCounts, } from '../types.ts';

/**
 The sum of one row's counts and whether the row was printed at all.
 */
type RowCount = {
  /**
   Whether /proc/interrupts held the row.
   */
  readonly present: boolean;
  /**
   Sum over every CPU column; zero when the row was absent.
   */
  readonly total: number;
};

/**
 Adds up the numeric fields of one row.
 
 @param fields - the row's fields after its label
 
 @returns the sum of the fields that are counts

 @example
 ```ts
 sumCounts(['0', '0', 'Machine', 'check'],); // 0
 ```
 */
function sumCounts(fields: readonly string[],): number {
  /**
   The sum gathered so far.
   */
  let total = 0;
  for (const field of fields) {
    if (!DECIMAL_TOKEN.test(field,)) break;
    total += Number.parseInt(
      field,
      DECIMAL_RADIX,
    );
  }
  return total;
}

/**
 Sums one row of /proc/interrupts.
 
 The counts end where the loose text begins; a row's text never starts with a digit, so the first
 non-numeric field ends the counts. A row whose label the file does not hold is reported absent rather than
 as zero, because "no machine checks" and "no counter to count them" are different facts.
 
 @param text - the whole file, or the lines a test recorded
 
 @param label - row label, e.g. `MCE`
 
 @returns whether the row was there, and the sum of its counts

 @example
 ```ts
 readRow({ text: 'MCE: 0 0 Machine check exceptions\n', label: 'MCE', },); // { present: true, total: 0 }
 ```
 */
export function readRow({
  text,
  label,
}: Readonly<{
  text: string;
  label: string;
}>): RowCount {
  /**
   The row's prefix, which the line starts with.
   */
  const prefix = `${label}:`;
  for (const line of text.split('\n',)) {
    /**
     The line without its leading spaces, which the table pads to one width.
     */
    const trimmed = line.trimStart();
    if (!trimmed.startsWith(prefix,)) continue;
    /**
     The row's fields after its label.
     */
    const fields = trimmed.slice(prefix.length,)
      .trim()
      .split(WHITESPACE,);
    return {
      present: true,
      total: sumCounts(fields,),
    };
  }
  return {
    present: false,
    total: 0,
  };
}

/**
 Sums the four machine-check rows.
 
 @param text - the whole /proc/interrupts
 
 @returns the counts, plus the labels whose rows this kernel does not print

 @example
 ```ts
 readMachineCheckRows('MCE: 0 0 x\nMCP: 6 6 y\n',).counts.MCP; // 12
 ```
 */
export function readMachineCheckRows(text: string,): Readonly<{
  counts: InterruptCounts;
  absent: readonly string[];
}> {
  /**
   One reading per row, in the order the constant lists them.
   */
  const readings: {
    MCE: number;
    MCP: number;
    THR: number;
    DFR: number;
  } = {
    MCE: 0,
    MCP: 0,
    THR: 0,
    DFR: 0,
  };
  /**
   The rows this kernel does not print.
   */
  const absent: string[] = [];
  for (const entry of MACHINE_CHECK_INTERRUPTS) {
    /**
     The row's label, as the kernel prints it.
     */
    const [label,] = entry;
    /**
     That row's reading.
     */
    const row = readRow({
      text,
      label,
    },);
    if (!row.present) absent.push(label,);
    readings[label] = row.total;
  }
  return {
    counts: readings,
    absent,
  };
}

/**
 Names the rows that went up between two reads, so a pass can be silent when nothing moved.
 
 @param before - counts at boot, or at the previous pass
 
 @param after - counts now
 
 @returns the labels whose total grew, with both numbers

 @example
 ```ts
 risenRows({ before: boot, after: now, },); // [['MCP', 6, 12]]
 ```
 */
export function risenRows({
  before,
  after,
}: Readonly<{
  before: InterruptCounts;
  after: InterruptCounts;
}>): readonly (readonly [
  string,
  number,
  number
])[] {
  /**
   The rows that rose, with both readings.
   */
  const risen: (readonly [
    string,
    number,
    number
  ])[] = [];
  for (const entry of MACHINE_CHECK_INTERRUPTS) {
    /**
     The row's label, as the kernel prints it.
     */
    const [label,] = entry;
    if (after[label] <= before[label]) continue;
    risen.push([
      label,
      before[label],
      after[label],
    ],);
  }
  return risen;
}
